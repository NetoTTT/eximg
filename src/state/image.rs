//! Loading images (file, clipboard) into textures.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui;

use super::AppState;
use super::view::ViewState;
use crate::persist::Store;
use crate::persist::history::add_history_entry;

pub(crate) const MIN_SIZE: f32 = 60.0;
const MAX_START_FRACTION: f32 = 0.85;

pub(crate) struct LoadedImage {
    pub(crate) texture: egui::TextureHandle,
    /// Kept around so a flipped / grayscale copy can be baked into a second
    /// texture on demand; egui's texture UVs don't support a reversed
    /// (flipped) rect (it degenerates into a solid-color fill instead).
    pub(crate) rgba: image::RgbaImage,
    /// Baked (mirrored, grayscale) variant and the flags it was made for.
    pub(crate) variant: Option<((bool, bool), egui::TextureHandle)>,
    pub(crate) size: egui::Vec2,
}

impl LoadedImage {
    /// The texture to draw for the given mirror/grayscale flags (falls
    /// back to the plain one until the variant is baked).
    pub(crate) fn texture_for(&self, mirrored: bool, gray: bool) -> egui::TextureId {
        match &self.variant {
            Some((key, tex)) if *key == (mirrored, gray) && (mirrored || gray) => tex.id(),
            _ => self.texture.id(),
        }
    }
}

/// Lazily bakes the mirrored and/or grayscale copy of the current image
/// into a second texture (only while one of them is on).
pub(crate) fn ensure_variant_texture(state: &mut AppState, ctx: &egui::Context) {
    let key = (state.mirrored, state.grayscale);
    if key == (false, false) {
        return;
    }
    let Some(img) = &mut state.image else { return };
    if img.variant.as_ref().is_some_and(|(k, _)| *k == key) {
        return;
    }
    let mut baked = if key.0 {
        image::imageops::flip_horizontal(&img.rgba)
    } else {
        img.rgba.clone()
    };
    if key.1 {
        to_luminance(&mut baked);
    }
    let (w, h) = (baked.width() as usize, baked.height() as usize);
    let color_image = egui::ColorImage::from_rgba_unmultiplied([w, h], baked.as_raw());
    let tex = ctx.load_texture("current_image_variant", color_image, egui::TextureOptions::LINEAR);
    img.variant = Some((key, tex));
}

/// Rec. 601 luma in place, alpha kept.
fn to_luminance(img: &mut image::RgbaImage) {
    for p in img.pixels_mut() {
        let [r, g, b, _] = p.0;
        let y = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32).round() as u8;
        p.0[0] = y;
        p.0[1] = y;
        p.0[2] = y;
    }
}

/// An image being decoded on a worker thread (folder navigation).
pub(crate) struct PendingLoad {
    path: PathBuf,
    rx: Receiver<Result<image::DynamicImage, String>>,
}

/// Starts decoding `path` off the UI thread. A newer request replaces an
/// older one (its result is simply dropped).
pub(crate) fn load_in_background(state: &mut AppState, path: PathBuf) {
    let (tx, rx) = mpsc::channel();
    let p = path.clone();
    std::thread::spawn(move || {
        let _ = tx.send(image::open(&p).map_err(|e| e.to_string()));
    });
    state.pending_load = Some(PendingLoad { path, rx });
}

/// Applies a finished background decode, if any. Returns true if the
/// state changed.
pub(crate) fn poll_background_load(
    state: &mut AppState,
    view: &mut ViewState,
    store: &Store,
    ctx: &egui::Context,
) -> bool {
    let Some(pending) = &state.pending_load else { return false };
    let result = match pending.rx.try_recv() {
        Ok(r) => r,
        Err(mpsc::TryRecvError::Empty) => return false,
        Err(mpsc::TryRecvError::Disconnected) => Err("decoder thread stopped".to_string()),
    };
    let path = state.pending_load.take().map(|p| p.path).unwrap_or_default();
    let monitor = ctx.input(|i| i.viewport().monitor_size);
    apply_loaded(state, view, store, ctx, &path, result, monitor, false);
    true
}

pub(crate) fn set_image_from_dynamic(
    state: &mut AppState,
    view: &mut ViewState,
    ctx: &egui::Context,
    img: image::DynamicImage,
    max_monitor_size: Option<egui::Vec2>,
    resize_window: bool,
) {
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width() as usize, rgba.height() as usize);
    let color_image = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba.as_raw());
    let texture = ctx.load_texture("current_image", color_image, egui::TextureOptions::LINEAR);

    let img_size = egui::vec2(w as f32, h as f32);
    state.image = Some(LoadedImage { texture, rgba, variant: None, size: img_size });
    view.reset_for_new_image();
    state.rotation = 0;

    // Compute the window size we want: the image size, capped to a
    // fraction of the monitor so huge references still fit on screen.
    let cap = max_monitor_size.unwrap_or(egui::vec2(1600.0, 1000.0)) * MAX_START_FRACTION;
    let mut target = img_size;
    if target.x > cap.x || target.y > cap.y {
        let scale = (cap.x / target.x).min(cap.y / target.y);
        target *= scale;
    }
    target.x = target.x.max(MIN_SIZE);
    target.y = target.y.max(MIN_SIZE);

    if resize_window {
        state.pending_resize = Some(target);
        state.original_size_offer = None;
    } else {
        state.pending_resize = None;
        state.original_size_offer = Some(target);
    }
}

pub(crate) fn load_from_path(
    state: &mut AppState,
    view: &mut ViewState,
    store: &Store,
    ctx: &egui::Context,
    path: &Path,
    max_monitor_size: Option<egui::Vec2>,
    resize_window: bool,
) {
    state.pending_load = None;
    let result = image::open(path).map_err(|e| e.to_string());
    apply_loaded(state, view, store, ctx, path, result, max_monitor_size, resize_window);
}

#[allow(clippy::too_many_arguments)]
fn apply_loaded(
    state: &mut AppState,
    view: &mut ViewState,
    store: &Store,
    ctx: &egui::Context,
    path: &Path,
    result: Result<image::DynamicImage, String>,
    max_monitor_size: Option<egui::Vec2>,
    resize_window: bool,
) {
    match result {
        Ok(img) => {
            set_image_from_dynamic(state, view, ctx, img, max_monitor_size, resize_window);
            state.current_path = Some(path.to_path_buf());
            state.status = None;
            state.folder.select(path);
            let owned = path.starts_with(&store.pastes_dir);
            add_history_entry(store, &mut state.history, path.to_path_buf(), owned);
        }
        Err(e) => {
            state.status = Some(
                state
                    .tr()
                    .err_could_not_open
                    .replace("{path}", &path.display().to_string())
                    .replace("{err}", &e),
            );
        }
    }
}

pub(crate) fn try_paste_clipboard(
    state: &mut AppState,
    view: &mut ViewState,
    store: &Store,
    ctx: &egui::Context,
    max_monitor_size: Option<egui::Vec2>,
    resize_window: bool,
) {
    let t = state.tr();
    let mut clipboard = match arboard::Clipboard::new() {
        Ok(c) => c,
        Err(e) => {
            state.status = Some(t.err_no_clipboard_access.replace("{err}", &e.to_string()));
            return;
        }
    };
    match clipboard.get_image() {
        Ok(img_data) => {
            let w = img_data.width as u32;
            let h = img_data.height as u32;
            let buf = img_data.bytes.into_owned();
            let Some(rgba) = image::RgbaImage::from_raw(w, h, buf) else {
                state.status = Some(t.err_clipboard_not_image.to_string());
                return;
            };
            let dyn_img = image::DynamicImage::ImageRgba8(rgba);

            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let save_path = store.pastes_dir.join(format!("paste_{stamp}.png"));
            if let Err(e) = dyn_img.save(&save_path) {
                state.status = Some(t.err_paste_save_failed.replace("{err}", &e.to_string()));
            } else {
                add_history_entry(store, &mut state.history, save_path.clone(), true);
                state.status = Some(t.msg_pasted.to_string());
            }

            set_image_from_dynamic(state, view, ctx, dyn_img, max_monitor_size, resize_window);
            state.current_path = Some(save_path);
            state.folder = Default::default();
            state.pending_load = None;
        }
        Err(e) => {
            state.status = Some(t.err_no_clipboard_image.replace("{err}", &e.to_string()));
        }
    }
}

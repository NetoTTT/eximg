use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::geometry::{save_geometry, WindowGeometry};
use crate::history::{load_history, save_history, HistoryEntry, MAX_HISTORY, THUMB_SIZE};
use crate::hotkeys::register_click_through_hotkey;
use crate::i18n::{load_language, save_language, tr, Language, Tr};
use crate::settings::{load_settings, save_settings, Settings};

pub(crate) const MIN_SIZE: f32 = 60.0;
pub(crate) const MAX_START_FRACTION: f32 = 0.85;

pub(crate) struct LoadedImage {
    pub(crate) texture: egui::TextureHandle,
    /// Kept around so a horizontal flip can be baked into a second texture
    /// on demand; egui's texture UVs don't support a reversed (flipped)
    /// rect (it degenerates into a solid-color fill instead of the image).
    pub(crate) rgba: image::RgbaImage,
    pub(crate) mirrored_texture: Option<egui::TextureHandle>,
    pub(crate) size: egui::Vec2,
}

pub(crate) struct ExImgApp {
    pub(crate) image: Option<LoadedImage>,
    pub(crate) zoom: f32,
    pub(crate) pan: egui::Vec2,
    pub(crate) always_on_top: bool,
    pub(crate) status: Option<String>,
    pub(crate) pending_resize: Option<egui::Vec2>,
    pub(crate) current_path: Option<PathBuf>,
    pub(crate) history: Vec<HistoryEntry>,
    pub(crate) show_history: bool,
    pub(crate) data_dir: PathBuf,
    pub(crate) pastes_dir: PathBuf,
    pub(crate) thumbnails: HashMap<PathBuf, Option<egui::TextureHandle>>,
    /// Set after loading an image from history without resizing the window,
    /// so we can offer a one-click "open at original size" action.
    pub(crate) original_size_offer: Option<egui::Vec2>,
    pub(crate) last_saved_geometry: Option<WindowGeometry>,
    /// True while the window ignores the mouse entirely, letting clicks fall
    /// through to whatever app is behind it (e.g. a drawing canvas).
    pub(crate) click_through: bool,
    /// Kept alive for the lifetime of the app; dropping it unregisters the
    /// hotkey. Toggling click-through needs a *global* hotkey because once
    /// the mouse passes through, our window may no longer have focus.
    _hotkey_manager: Option<GlobalHotKeyManager>,
    pub(crate) click_through_hotkey_id: u32,
    pub(crate) language: Language,
    /// Horizontal-flip the displayed image (a classic trick for spotting
    /// proportion/anatomy mistakes in a drawing).
    pub(crate) mirrored: bool,
    /// Which of R/F was last applied without the user touching zoom/pan
    /// afterwards, so pressing the same one again toggles back to whatever
    /// view was active before it, instead of just re-applying itself.
    pub(crate) last_zoom_action: Option<ZoomAction>,
    pub(crate) zoom_before_action: (f32, egui::Vec2),
    pub(crate) settings: Settings,
    /// The renderer backend this running process actually launched with,
    /// so we can tell when a Settings change to it is pending a restart
    /// (as opposed to just comparing against itself every frame).
    pub(crate) launched_with_backend: crate::settings::RendererBackend,
    /// Tracks the last `MousePassthrough` state we sent, so we only send
    /// the viewport command when it actually changes.
    pub(crate) passthrough_active: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZoomAction {
    Reset,
    Fit,
}

impl ExImgApp {
    pub(crate) fn new(initial_path: Option<PathBuf>) -> Self {
        let data_dir = dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("ExImg");
        let pastes_dir = data_dir.join("pastes");
        let _ = std::fs::create_dir_all(&pastes_dir);
        let history = load_history(&data_dir);
        let language = load_language(&data_dir);
        let settings = load_settings(&data_dir);

        let (hotkey_manager, click_through_hotkey_id) = register_click_through_hotkey();

        Self {
            image: None,
            zoom: 1.0,
            pan: egui::Vec2::ZERO,
            always_on_top: false,
            status: None,
            pending_resize: None,
            current_path: initial_path,
            history,
            show_history: false,
            data_dir,
            pastes_dir,
            thumbnails: HashMap::new(),
            original_size_offer: None,
            last_saved_geometry: None,
            click_through: false,
            _hotkey_manager: hotkey_manager,
            click_through_hotkey_id,
            language,
            mirrored: false,
            last_zoom_action: None,
            zoom_before_action: (1.0, egui::Vec2::ZERO),
            launched_with_backend: settings.renderer_backend,
            passthrough_active: false,
            settings,
        }
    }

    pub(crate) fn set_alt_override_enabled(&mut self, enabled: bool) {
        if self.settings.alt_override_enabled != enabled {
            self.settings.alt_override_enabled = enabled;
            save_settings(&self.data_dir, self.settings);
        }
    }

    pub(crate) fn set_renderer_backend(&mut self, backend: crate::settings::RendererBackend) {
        if self.settings.renderer_backend != backend {
            self.settings.renderer_backend = backend;
            save_settings(&self.data_dir, self.settings);
        }
    }

    /// Called once per frame with whether the cursor is currently over a
    /// non-transparent pixel of the image (`None` if unknown yet), so it
    /// can toggle `MousePassthrough` accordingly: interactive over the
    /// image, click-through everywhere else while pinned. Only sends the
    /// viewport command when the desired state actually changes.
    #[cfg(windows)]
    pub(crate) fn apply_click_through(&mut self, ctx: &egui::Context, hovering_image: Option<bool>) {
        if !self.always_on_top {
            if self.passthrough_active {
                ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
                self.passthrough_active = false;
            }
            return;
        }
        if self.click_through {
            // The manual override forces click-through everywhere.
            self.set_passthrough(ctx, true);
            return;
        }
        // Holding Alt forces the whole window interactive, regardless of
        // hover/alpha, matching PureRef's "hold Alt to interact with
        // everything" convention (handy for reaching the toolbar/history
        // button, or any part of the image that's mostly transparent).
        // Queried straight from the OS, not egui's modifiers: once
        // click-through is active the window isn't focused, so it never
        // receives the key event egui's modifiers would rely on.
        if self.settings.alt_override_enabled && crate::hittest::alt_is_held() {
            self.set_passthrough(ctx, false);
            return;
        }
        let want_passthrough = !hovering_image.unwrap_or(true);
        self.set_passthrough(ctx, want_passthrough);
    }

    #[cfg(windows)]
    fn set_passthrough(&mut self, ctx: &egui::Context, passthrough: bool) {
        if passthrough != self.passthrough_active {
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(passthrough));
            self.passthrough_active = passthrough;
        }
    }

    pub(crate) fn tr(&self) -> Tr {
        tr(self.language)
    }

    pub(crate) fn set_language(&mut self, language: Language) {
        if self.language != language {
            self.language = language;
            save_language(&self.data_dir, language);
        }
    }

    pub(crate) fn set_click_through(&mut self, enabled: bool) {
        self.click_through = enabled;
    }

    pub(crate) fn toggle_mirrored(&mut self) {
        self.mirrored = !self.mirrored;
    }

    /// Lazily bakes a horizontally-flipped copy of the current image into a
    /// second texture. egui's `Image::uv()` can't just be given a
    /// reversed rect to flip it: a reversed uv rect degenerates into a
    /// solid-color fill instead of the (mirrored) image, so the flip has to
    /// happen in the pixel data instead.
    pub(crate) fn ensure_mirrored_texture(&mut self, ctx: &egui::Context) {
        if !self.mirrored {
            return;
        }
        if let Some(img) = &mut self.image {
            if img.mirrored_texture.is_none() {
                let flipped = image::imageops::flip_horizontal(&img.rgba);
                let (w, h) = (flipped.width() as usize, flipped.height() as usize);
                let color_image =
                    egui::ColorImage::from_rgba_unmultiplied([w, h], flipped.as_raw());
                img.mirrored_texture = Some(ctx.load_texture(
                    "current_image_mirrored",
                    color_image,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
    }

    /// Loads (and caches) a small preview texture for a history entry.
    /// Decoding happens once per path and is cached forever after that,
    /// including failures (so a broken file isn't retried every frame).
    pub(crate) fn get_or_load_thumbnail(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
    ) -> Option<egui::TextureHandle> {
        if let Some(cached) = self.thumbnails.get(path) {
            return cached.clone();
        }
        let texture = image::open(path).ok().map(|img| {
            let thumb = img.thumbnail(THUMB_SIZE, THUMB_SIZE).to_rgba8();
            let (w, h) = (thumb.width() as usize, thumb.height() as usize);
            let color_image = egui::ColorImage::from_rgba_unmultiplied([w, h], thumb.as_raw());
            ctx.load_texture(
                format!("thumb:{}", path.display()),
                color_image,
                egui::TextureOptions::LINEAR,
            )
        });
        self.thumbnails.insert(path.to_path_buf(), texture.clone());
        texture
    }

    pub(crate) fn add_history_entry(&mut self, path: PathBuf, owned: bool) {
        self.history.retain(|e| e.path != path);
        let label = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        self.history.insert(0, HistoryEntry { path, label, owned });
        while self.history.len() > MAX_HISTORY {
            if let Some(removed) = self.history.pop() {
                if removed.owned {
                    let _ = std::fs::remove_file(&removed.path);
                }
            }
        }
        save_history(&self.data_dir, &self.history);
    }

    pub(crate) fn set_image_from_dynamic(
        &mut self,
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
        self.image = Some(LoadedImage {
            texture,
            rgba,
            mirrored_texture: None,
            size: img_size,
        });
        self.zoom = 1.0;
        self.pan = egui::Vec2::ZERO;
        self.forget_zoom_toggle();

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
            self.pending_resize = Some(target);
            self.original_size_offer = None;
        } else {
            self.pending_resize = None;
            self.original_size_offer = Some(target);
        }
    }

    pub(crate) fn load_from_path(
        &mut self,
        ctx: &egui::Context,
        path: &PathBuf,
        max_monitor_size: Option<egui::Vec2>,
        resize_window: bool,
    ) {
        match image::open(path) {
            Ok(img) => {
                self.set_image_from_dynamic(ctx, img, max_monitor_size, resize_window);
                self.current_path = Some(path.clone());
                self.status = None;
                let owned = path.starts_with(&self.pastes_dir);
                self.add_history_entry(path.clone(), owned);
            }
            Err(e) => {
                self.status = Some(
                    self.tr()
                        .err_could_not_open
                        .replace("{path}", &path.display().to_string())
                        .replace("{err}", &e.to_string()),
                );
            }
        }
    }

    pub(crate) fn try_paste_clipboard(
        &mut self,
        ctx: &egui::Context,
        max_monitor_size: Option<egui::Vec2>,
        resize_window: bool,
    ) {
        let mut clipboard = match arboard::Clipboard::new() {
            Ok(c) => c,
            Err(e) => {
                self.status = Some(
                    self.tr()
                        .err_no_clipboard_access
                        .replace("{err}", &e.to_string()),
                );
                return;
            }
        };
        match clipboard.get_image() {
            Ok(img_data) => {
                let w = img_data.width as u32;
                let h = img_data.height as u32;
                let buf = img_data.bytes.into_owned();
                let Some(rgba) = image::RgbaImage::from_raw(w, h, buf) else {
                    self.status = Some(self.tr().err_clipboard_not_image.to_string());
                    return;
                };
                let dyn_img = image::DynamicImage::ImageRgba8(rgba);

                let stamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let save_path = self.pastes_dir.join(format!("paste_{stamp}.png"));
                if let Err(e) = dyn_img.save(&save_path) {
                    self.status = Some(
                        self.tr()
                            .err_paste_save_failed
                            .replace("{err}", &e.to_string()),
                    );
                } else {
                    self.add_history_entry(save_path.clone(), true);
                    self.status = Some(self.tr().msg_pasted.to_string());
                }

                self.set_image_from_dynamic(ctx, dyn_img, max_monitor_size, resize_window);
                self.current_path = Some(save_path);
            }
            Err(e) => {
                self.status = Some(
                    self.tr()
                        .err_no_clipboard_image
                        .replace("{err}", &e.to_string()),
                );
            }
        }
    }

    pub(crate) fn fit_to_window(&mut self, avail: egui::Vec2) {
        if self.last_zoom_action == Some(ZoomAction::Fit) {
            self.restore_zoom_before_action();
            return;
        }
        if let Some(img) = &self.image {
            let scale = (avail.x / img.size.x).min(avail.y / img.size.y);
            self.zoom_before_action = (self.zoom, self.pan);
            self.zoom = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
            self.pan = egui::Vec2::ZERO;
            self.last_zoom_action = Some(ZoomAction::Fit);
        }
    }

    pub(crate) fn reset_zoom(&mut self) {
        if self.last_zoom_action == Some(ZoomAction::Reset) {
            self.restore_zoom_before_action();
            return;
        }
        self.zoom_before_action = (self.zoom, self.pan);
        self.zoom = 1.0;
        self.pan = egui::Vec2::ZERO;
        self.last_zoom_action = Some(ZoomAction::Reset);
    }

    fn restore_zoom_before_action(&mut self) {
        (self.zoom, self.pan) = self.zoom_before_action;
        self.last_zoom_action = None;
    }

    /// Call whenever the user manually changes zoom/pan (scroll, drag),
    /// so a later R/F press starts a fresh toggle instead of "restoring"
    /// to a now-stale pre-R/F view.
    pub(crate) fn forget_zoom_toggle(&mut self) {
        self.last_zoom_action = None;
    }

    /// Pinning (always-on-top) also switches the window to a borderless,
    /// transparent mode so only the image itself is visible over whatever
    /// is behind it. Unpinning restores a normal decorated window.
    pub(crate) fn toggle_always_on_top(&mut self, ctx: &egui::Context) {
        self.always_on_top = !self.always_on_top;
        let level = if self.always_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!self.always_on_top));
    }
}

impl eframe::App for ExImgApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if self.always_on_top {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            egui::Color32::from_gray(30).to_normalized_gamma_f32()
        }
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let monitor_size = ctx.input(|i| i.viewport().monitor_size);

        // Keep polling for the global click-through hotkey even when the
        // window is idle/unfocused/passed-through, since that's exactly
        // when we need it to still work. While pinned we also poll the
        // cursor position for the auto-hover passthrough, so repaint a
        // little faster then to keep that feeling responsive.
        let poll_interval = if self.always_on_top { 40 } else { 150 };
        ctx.request_repaint_after(std::time::Duration::from_millis(poll_interval));
        if let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.id == self.click_through_hotkey_id && event.state == HotKeyState::Pressed {
                self.set_click_through(!self.click_through);
            }
        }

        // Apply any pending window resize (after loading a new image).
        if let Some(size) = self.pending_resize.take() {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }

        // Remember the window's position and size so the next launch can
        // restore them, matching where the app was left last time.
        let current_rect = ctx.input(|i| i.viewport().outer_rect.or(i.viewport().inner_rect));
        if let Some(rect) = current_rect {
            let geometry = WindowGeometry {
                pos: [rect.min.x, rect.min.y],
                size: [rect.width(), rect.height()],
            };
            if self.last_saved_geometry != Some(geometry) {
                save_geometry(&self.data_dir, geometry);
                self.last_saved_geometry = Some(geometry);
            }
        }

        // Handle files dropped onto the window.
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(path) = dropped.into_iter().next() {
            self.load_from_path(ctx, &path, monitor_size, false);
        }

        // V (with or without Ctrl) pastes an image from the clipboard,
        // same as clicking the "Colar" button. Keeps the window's current
        // size (use "Abrir tamanho original" to snap to the image's size).
        let paste_pressed = ctx.input(|i| i.key_pressed(egui::Key::V));
        if paste_pressed {
            self.try_paste_clipboard(ctx, monitor_size, false);
        }

        // Toggle always-on-top with the T key.
        let toggle_top_key = ctx.input(|i| i.key_pressed(egui::Key::T) && !i.modifiers.ctrl);
        if toggle_top_key {
            self.toggle_always_on_top(ctx);
        }

        // H opens/closes the history in its own separate window, so it
        // never touches the main window's size.
        let toggle_history_key = ctx.input(|i| i.key_pressed(egui::Key::H) && !i.modifiers.ctrl);
        if toggle_history_key {
            self.show_history = !self.show_history;
        }

        // M horizontally flips (mirrors) the displayed image.
        let toggle_mirror_key = ctx.input(|i| i.key_pressed(egui::Key::M) && !i.modifiers.ctrl);
        if toggle_mirror_key {
            self.toggle_mirrored();
        }

        self.show_toolbar(ctx, monitor_size);
        self.show_history_window(ctx, monitor_size);
        self.show_viewer(ctx, frame);
    }
}

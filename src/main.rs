#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use serde::{Deserialize, Serialize};

const MIN_SIZE: f32 = 60.0;
const MAX_START_FRACTION: f32 = 0.85;
const MAX_HISTORY: usize = 100;
const THUMB_SIZE: u32 = 48;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Language {
    En,
    Pt,
}

impl Default for Language {
    fn default() -> Self {
        Language::En
    }
}

impl Language {
    fn display_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Pt => "Portugues",
        }
    }
}

fn language_file(data_dir: &Path) -> PathBuf {
    data_dir.join("language.json")
}

fn load_language(data_dir: &Path) -> Language {
    std::fs::read_to_string(language_file(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_language(data_dir: &Path, language: Language) {
    if let Ok(s) = serde_json::to_string_pretty(&language) {
        let _ = std::fs::write(language_file(data_dir), s);
    }
}

/// All user-facing strings, in one place, so every label has both an
/// English and a Portuguese version side by side instead of scattering
/// `match self.language` calls through the UI code.
struct Tr {
    pin: &'static str,
    paste: &'static str,
    fit: &'static str,
    reset: &'static str,
    history: &'static str,
    ignore_mouse: &'static str,
    ignore_mouse_hover: &'static str,
    mirror: &'static str,
    mirror_hover: &'static str,
    history_window_title: &'static str,
    history_heading: &'static str,
    delete: &'static str,
    delete_hover: &'static str,
    drop_hint: &'static str,
    settings: &'static str,
    language: &'static str,
    open_original_short: &'static str,
    err_could_not_open: &'static str,
    err_no_clipboard_access: &'static str,
    err_clipboard_not_image: &'static str,
    err_paste_save_failed: &'static str,
    msg_pasted: &'static str,
    err_no_clipboard_image: &'static str,
    msg_loaded_current_size: &'static str,
}

fn tr(language: Language) -> Tr {
    match language {
        Language::En => Tr {
            pin: "\u{1F4CC} Pin to top (T)",
            paste: "Paste (Ctrl+V)",
            fit: "Fit (F)",
            reset: "100% (R)",
            history: "History (H)",
            ignore_mouse: "Click-through (Ctrl+Alt+P)",
            ignore_mouse_hover: "Let clicks pass through to whatever is behind this window. Press Ctrl+Alt+P again to get control back (works even without focus).",
            mirror: "Mirror (M)",
            mirror_hover: "Flip the image horizontally, useful for spotting drawing mistakes.",
            history_window_title: "ExImg - History",
            history_heading: "History",
            delete: "\u{1F5D1}",
            delete_hover: "Remove from history (and delete the file, if it's a pasted image)",
            drop_hint: "Drag an image onto this window or paste with Ctrl+V",
            settings: "Settings",
            language: "Language",
            open_original_short: "Open at original size",
            err_could_not_open: "Failed to open {path}: {err}",
            err_no_clipboard_access: "Could not access the clipboard: {err}",
            err_clipboard_not_image: "Could not read the clipboard image",
            err_paste_save_failed: "Pasted, but failed to save to history: {err}",
            msg_pasted: "Pasted image from clipboard",
            err_no_clipboard_image: "No image on the clipboard ({err})",
            msg_loaded_current_size: "Loaded at the window's current size ({w}x{h}).",
        },
        Language::Pt => Tr {
            pin: "\u{1F4CC} Sempre no topo (T)",
            paste: "Colar (Ctrl+V)",
            fit: "Ajustar (F)",
            reset: "100% (R)",
            history: "Historico (H)",
            ignore_mouse: "Ignorar mouse (Ctrl+Alt+P)",
            ignore_mouse_hover: "Deixa os cliques passarem por baixo da imagem, direto pro app atras dela. Use Ctrl+Alt+P de novo pra recuperar o controle (funciona mesmo sem foco na janela).",
            mirror: "Espelhar (M)",
            mirror_hover: "Inverte a imagem horizontalmente, util pra notar erros de desenho.",
            history_window_title: "ExImg - Historico",
            history_heading: "Historico",
            delete: "\u{1F5D1}",
            delete_hover: "Remover do historico (e apagar o arquivo, se for uma imagem colada)",
            drop_hint: "Arraste uma imagem para esta janela ou cole com Ctrl+V",
            settings: "Configuracoes",
            language: "Idioma",
            open_original_short: "Abrir tamanho original",
            err_could_not_open: "Falha ao abrir {path}: {err}",
            err_no_clipboard_access: "Nao foi possivel acessar o clipboard: {err}",
            err_clipboard_not_image: "Nao foi possivel interpretar a imagem do clipboard",
            err_paste_save_failed: "Imagem colada, mas falhou ao salvar no historico: {err}",
            msg_pasted: "Imagem colada da area de transferencia",
            err_no_clipboard_image: "Sem imagem no clipboard ({err})",
            msg_loaded_current_size: "Carregado no tamanho atual da janela ({w}x{h}).",
        },
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
struct WindowGeometry {
    pos: [f32; 2],
    size: [f32; 2],
}

fn geometry_file(data_dir: &Path) -> PathBuf {
    data_dir.join("window.json")
}

fn load_geometry(data_dir: &Path) -> Option<WindowGeometry> {
    std::fs::read_to_string(geometry_file(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
}

fn save_geometry(data_dir: &Path, geometry: WindowGeometry) {
    if let Ok(s) = serde_json::to_string_pretty(&geometry) {
        let _ = std::fs::write(geometry_file(data_dir), s);
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct HistoryEntry {
    path: PathBuf,
    label: String,
    /// true if the file lives inside our own pasted-images folder and we
    /// therefore own it (and must delete it when it's removed from history).
    owned: bool,
}

struct LoadedImage {
    texture: egui::TextureHandle,
    /// Kept around so a horizontal flip can be baked into a second texture
    /// on demand; egui's texture UVs don't support a reversed (flipped)
    /// rect (it degenerates into a solid-color fill instead of the image).
    rgba: image::RgbaImage,
    mirrored_texture: Option<egui::TextureHandle>,
    size: egui::Vec2,
}

struct ExImgApp {
    image: Option<LoadedImage>,
    zoom: f32,
    pan: egui::Vec2,
    always_on_top: bool,
    status: Option<String>,
    pending_resize: Option<egui::Vec2>,
    current_path: Option<PathBuf>,
    history: Vec<HistoryEntry>,
    show_history: bool,
    data_dir: PathBuf,
    pastes_dir: PathBuf,
    thumbnails: HashMap<PathBuf, Option<egui::TextureHandle>>,
    /// Set after loading an image from history without resizing the window,
    /// so we can offer a one-click "open at original size" action.
    original_size_offer: Option<egui::Vec2>,
    last_saved_geometry: Option<WindowGeometry>,
    /// True while the window ignores the mouse entirely, letting clicks fall
    /// through to whatever app is behind it (e.g. a drawing canvas).
    click_through: bool,
    /// Kept alive for the lifetime of the app; dropping it unregisters the
    /// hotkey. Toggling click-through needs a *global* hotkey because once
    /// the mouse passes through, our window may no longer have focus.
    _hotkey_manager: Option<GlobalHotKeyManager>,
    click_through_hotkey_id: u32,
    language: Language,
    /// Horizontal-flip the displayed image (a classic trick for spotting
    /// proportion/anatomy mistakes in a drawing).
    mirrored: bool,
}

fn history_file(data_dir: &Path) -> PathBuf {
    data_dir.join("history.json")
}

fn load_history(data_dir: &Path) -> Vec<HistoryEntry> {
    std::fs::read_to_string(history_file(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_history(data_dir: &Path, history: &[HistoryEntry]) {
    if let Ok(s) = serde_json::to_string_pretty(history) {
        let _ = std::fs::write(history_file(data_dir), s);
    }
}

impl ExImgApp {
    fn new(initial_path: Option<PathBuf>) -> Self {
        let data_dir = dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("ExImg");
        let pastes_dir = data_dir.join("pastes");
        let _ = std::fs::create_dir_all(&pastes_dir);
        let history = load_history(&data_dir);
        let language = load_language(&data_dir);

        let click_through_hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP);
        let click_through_hotkey_id = click_through_hotkey.id();
        let hotkey_manager = GlobalHotKeyManager::new().ok();
        if let Some(manager) = &hotkey_manager {
            let _ = manager.register(click_through_hotkey);
        }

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
        }
    }

    fn tr(&self) -> Tr {
        tr(self.language)
    }

    fn set_language(&mut self, language: Language) {
        if self.language != language {
            self.language = language;
            save_language(&self.data_dir, language);
        }
    }

    fn set_click_through(&mut self, ctx: &egui::Context, enabled: bool) {
        self.click_through = enabled;
        ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(enabled));
    }

    fn toggle_mirrored(&mut self) {
        self.mirrored = !self.mirrored;
    }

    /// Lazily bakes a horizontally-flipped copy of the current image into a
    /// second texture. egui's `Image::uv()` can't just be given a
    /// reversed rect to flip it: a reversed uv rect degenerates into a
    /// solid-color fill instead of the (mirrored) image, so the flip has to
    /// happen in the pixel data instead.
    fn ensure_mirrored_texture(&mut self, ctx: &egui::Context) {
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
    fn get_or_load_thumbnail(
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

    fn add_history_entry(&mut self, path: PathBuf, owned: bool) {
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

    fn set_image_from_dynamic(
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

    fn load_from_path(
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

    fn try_paste_clipboard(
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

    fn fit_to_window(&mut self, avail: egui::Vec2) {
        if let Some(img) = &self.image {
            let scale = (avail.x / img.size.x).min(avail.y / img.size.y);
            self.zoom = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
            self.pan = egui::Vec2::ZERO;
        }
    }

    fn reset_zoom(&mut self) {
        self.zoom = 1.0;
        self.pan = egui::Vec2::ZERO;
    }

    /// Pinning (always-on-top) also switches the window to a borderless,
    /// transparent mode so only the image itself is visible over whatever
    /// is behind it. Unpinning restores a normal decorated window.
    fn toggle_always_on_top(&mut self, ctx: &egui::Context) {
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

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let monitor_size = ctx.input(|i| i.viewport().monitor_size);

        // Keep polling for the global click-through hotkey even when the
        // window is idle/unfocused/passed-through, since that's exactly
        // when we need it to still work.
        ctx.request_repaint_after(std::time::Duration::from_millis(150));
        if let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.id == self.click_through_hotkey_id && event.state == HotKeyState::Pressed {
                self.set_click_through(ctx, !self.click_through);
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

        if !self.always_on_top {
        egui::TopBottomPanel::top("toolbar")
            .exact_height(28.0)
            .show(ctx, |ui| {
                let t = self.tr();
                ui.horizontal_centered(|ui| {
                    if ui.selectable_label(self.always_on_top, t.pin).clicked() {
                        self.toggle_always_on_top(ctx);
                    }

                    if ui.button(t.paste).clicked() {
                        self.try_paste_clipboard(ctx, monitor_size, false);
                    }

                    if ui.button(t.fit).clicked() {
                        let avail = ui.available_size();
                        self.fit_to_window(avail);
                    }
                    if ui.button(t.reset).clicked() {
                        self.reset_zoom();
                    }

                    if ui.selectable_label(self.show_history, t.history).clicked() {
                        self.show_history = !self.show_history;
                    }

                    if ui
                        .selectable_label(self.click_through, t.ignore_mouse)
                        .on_hover_text(t.ignore_mouse_hover)
                        .clicked()
                    {
                        let new_state = !self.click_through;
                        self.set_click_through(ctx, new_state);
                    }

                    if ui
                        .selectable_label(self.mirrored, t.mirror)
                        .on_hover_text(t.mirror_hover)
                        .clicked()
                    {
                        self.toggle_mirrored();
                    }

                    if let Some(target) = self.original_size_offer {
                        ui.separator();
                        if ui
                            .button(format!(
                                "{} ({}x{})",
                                t.open_original_short, target.x as i32, target.y as i32
                            ))
                            .clicked()
                        {
                            self.pending_resize = Some(target);
                            self.original_size_offer = None;
                        }
                    }

                    ui.separator();
                    ui.menu_button(t.settings, |ui| {
                        ui.label(t.language);
                        for lang in [Language::En, Language::Pt] {
                            if ui
                                .radio(self.language == lang, lang.display_name())
                                .clicked()
                            {
                                self.set_language(lang);
                                ui.close_menu();
                            }
                        }
                    });

                    if let Some(img) = &self.image {
                        ui.label(format!(
                            "{}x{}  {:.0}%",
                            img.size.x as i32,
                            img.size.y as i32,
                            self.zoom * 100.0
                        ));
                    }
                    if let Some(status) = &self.status {
                        ui.separator();
                        ui.label(status);
                    }
                });
            });
        }

        if self.show_history {
            let mut to_load: Option<PathBuf> = None;
            let mut to_remove: Option<usize> = None;
            let mut open_original_size = false;
            let mut close_history = false;

            let t = self.tr();
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("eximg_history"),
                egui::ViewportBuilder::default()
                    .with_title(t.history_window_title)
                    .with_inner_size([260.0, 480.0])
                    .with_min_inner_size([180.0, 200.0]),
                |ctx, _class| {
                    if ctx.input(|i| i.viewport().close_requested()) {
                        close_history = true;
                    }

                    egui::CentralPanel::default().show(ctx, |ui| {
                        if let Some(target) = self.original_size_offer {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    t.msg_loaded_current_size
                                        .replace("{w}", &(target.x as i32).to_string())
                                        .replace("{h}", &(target.y as i32).to_string()),
                                );
                                if ui.button(t.open_original_short).clicked() {
                                    open_original_size = true;
                                }
                            });
                            ui.separator();
                        }

                        ui.heading(t.history_heading);
                        ui.separator();
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            let paths: Vec<PathBuf> =
                                self.history.iter().map(|e| e.path.clone()).collect();
                            for (i, path) in paths.iter().enumerate() {
                                let thumb = self.get_or_load_thumbnail(ctx, path);
                                let entry = &self.history[i];
                                let is_current = self.current_path.as_ref() == Some(&entry.path);
                                // The filename doesn't matter much once you have the
                                // thumbnail, so keep it short and always show the
                                // delete button rather than letting a long name push
                                // it out of view.
                                let short_label: String = {
                                    let chars: Vec<char> = entry.label.chars().collect();
                                    if chars.len() > 14 {
                                        let mut s: String = chars[..14].iter().collect();
                                        s.push_str("...");
                                        s
                                    } else {
                                        entry.label.clone()
                                    }
                                };
                                let row = ui.horizontal(|ui| {
                                    let size = egui::vec2(THUMB_SIZE as f32, THUMB_SIZE as f32);
                                    if let Some(tex) = &thumb {
                                        ui.add(egui::Image::new(tex).fit_to_exact_size(size));
                                    } else {
                                        ui.allocate_ui(size, |ui| {
                                            ui.centered_and_justified(|ui| ui.label("?"));
                                        });
                                    }
                                    let removed = ui
                                        .button(t.delete)
                                        .on_hover_text(t.delete_hover)
                                        .clicked();
                                    let clicked = ui
                                        .selectable_label(is_current, &short_label)
                                        .on_hover_text(&entry.label)
                                        .clicked();
                                    (clicked, removed)
                                });
                                let (clicked, removed) = row.inner;
                                if clicked {
                                    to_load = Some(path.clone());
                                }
                                if removed {
                                    to_remove = Some(i);
                                }
                                ui.separator();
                            }
                        });
                    });
                },
            );

            if close_history {
                self.show_history = false;
            }
            if let Some(path) = to_load {
                // Loaded from history: keep the window size the user already
                // fixed instead of resizing to fit the picked image.
                self.load_from_path(ctx, &path, monitor_size, false);
            }
            if open_original_size {
                if let Some(target) = self.original_size_offer.take() {
                    self.pending_resize = Some(target);
                }
            }
            if let Some(i) = to_remove {
                let entry = self.history.remove(i);
                self.thumbnails.remove(&entry.path);
                if entry.owned {
                    let _ = std::fs::remove_file(&entry.path);
                }
                save_history(&self.data_dir, &self.history);
            }
        }

        let panel_fill = if self.always_on_top {
            egui::Color32::TRANSPARENT
        } else {
            egui::Color32::from_gray(30)
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(panel_fill))
            .show(ctx, |ui| {
                let fit_key = ui.input(|i| i.key_pressed(egui::Key::F));
                let reset_key = ui.input(|i| i.key_pressed(egui::Key::R));
                let avail = ui.available_size();
                if fit_key {
                    self.fit_to_window(avail);
                }
                if reset_key {
                    self.reset_zoom();
                }

                self.ensure_mirrored_texture(ctx);

                let Some(img) = &self.image else {
                    if !self.always_on_top {
                        let hint = self.tr().drop_hint;
                        ui.centered_and_justified(|ui| {
                            ui.label(hint);
                        });
                    }
                    return;
                };

                let response = ui.allocate_response(avail, egui::Sense::click_and_drag());
                let rect = response.rect;

                // With decorations hidden (pinned mode) there's no title
                // bar to drag, so right-click-drag moves the window instead.
                if response.hovered()
                    && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary))
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }

                // Zoom with the scroll wheel, keeping the point under the
                // cursor stationary.
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll != 0.0 {
                    if let Some(pointer) = response.hover_pos() {
                        let old_zoom = self.zoom;
                        let factor = (1.0 + scroll * 0.0015).clamp(0.5, 1.5);
                        let new_zoom = (old_zoom * factor).clamp(0.02, 40.0);
                        let center = rect.center() + self.pan;
                        let pointer_offset = pointer - center;
                        let scale_ratio = new_zoom / old_zoom;
                        self.pan += pointer_offset - pointer_offset * scale_ratio;
                        self.zoom = new_zoom;
                    }
                }

                if response.dragged() {
                    self.pan += response.drag_delta();
                }

                let draw_size = img.size * self.zoom;
                let center = rect.center() + self.pan;
                let image_rect = egui::Rect::from_center_size(center, draw_size);
                let display_texture = if self.mirrored {
                    img.mirrored_texture.as_ref().unwrap_or(&img.texture)
                } else {
                    &img.texture
                };
                egui::Image::new(display_texture).paint_at(ui, image_rect);
            });
    }
}

fn main() -> eframe::Result<()> {
    let initial_path = std::env::args().nth(1).map(PathBuf::from);

    let data_dir = dirs::data_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("ExImg");
    let saved_geometry = load_geometry(&data_dir);

    let icon = {
        const ICON_BYTES: &[u8] = include_bytes!("../assets/icon_256.png");
        image::load_from_memory(ICON_BYTES).ok().map(|img| {
            let img = img.to_rgba8();
            let (width, height) = (img.width(), img.height());
            egui::IconData {
                rgba: img.into_raw(),
                width,
                height,
            }
        })
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_min_inner_size([MIN_SIZE, MIN_SIZE])
        .with_drag_and_drop(true)
        .with_resizable(true)
        .with_transparent(true)
        .with_title("ExImg");
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    if let Some(geom) = saved_geometry {
        viewport = viewport
            .with_inner_size(geom.size)
            .with_position(geom.pos);
    } else {
        viewport = viewport.with_inner_size([640.0, 480.0]);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "ExImg",
        options,
        Box::new(move |cc| {
            let mut app = ExImgApp::new(initial_path.clone());
            if let Some(path) = &initial_path {
                let monitor_size = cc.egui_ctx.input(|i| i.viewport().monitor_size);
                app.load_from_path(&cc.egui_ctx, path, monitor_size, true);
            }
            Ok(Box::new(app))
        }),
    )
}

//! Everything the user can ask the app to do. Keyboard shortcuts, the
//! global hotkey, dropped files and UI widgets all produce `Action`s, and
//! `dispatch` is the single place that mutates app state in response.

use std::path::PathBuf;

use eframe::egui;

use crate::app::ExImgApp;
use crate::i18n::Language;
use crate::input::keymap::{Binding, Keymap};
use crate::persist::history::remove_history_entry;
use crate::persist::settings::{RendererBackend, restart_app, save_language, save_settings};
use crate::state::RebindHint;
use crate::state::image::{load_from_path, try_paste_clipboard};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LoadMode {
    /// Resize the window to fit the image (launch with a file argument).
    ResizeWindow,
    /// Keep the window's current size (drop, history, paste).
    KeepWindow,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Action {
    Paste,
    TogglePin,
    ToggleHistory,
    CloseHistory,
    ToggleMirror,
    ToggleClickThrough,
    /// Fit into the given area, or into the viewer area when `None`.
    FitToWindow(Option<egui::Vec2>),
    ResetZoom,
    OpenOriginalSize,
    LoadPath(PathBuf, LoadMode),
    RemoveHistoryEntry(usize),
    SetLanguage(Language),
    SetAltOverride(bool),
    SetRenderer(RendererBackend),
    RestartApp,
    /// Multiply the zoom around the viewer centre (+/- keys).
    ZoomStep(f32),
    /// Load the previous (-1) / next (+1) history entry.
    HistoryStep(i32),
    /// Load the previous (-1) / next (+1) image in the current folder (or
    /// in the set of files dropped together).
    FileStep(i32),
    /// Rotate by 90 degrees: +1 clockwise, -1 counter-clockwise.
    Rotate(i8),
    ToggleGrayscale,
    /// Change the image opacity by this amount (keyboard, saved).
    OpacityStep(f32),
    /// Set the image opacity; `bool` = persist now (slider release).
    SetOpacity(f32, bool),
    CycleGrid,
    /// Several files dropped at once: browse them as a set.
    LoadMany(Vec<PathBuf>),
    ToggleHelp,
    /// Esc: closes the topmost overlay (help, shortcut editor, history).
    CloseOverlay,
    Quit,
    ToggleShortcuts,
    /// Start waiting for a key press to rebind keymap entry `usize`.
    StartCapture(usize),
    CancelCapture,
    /// A key captured by the rebind editor, and whether Shift was held.
    CapturedKey(Binding, bool),
    /// Accept the pending "already used" conflict by swapping bindings.
    ConfirmSwap,
    ResetKeymap,
}

pub(crate) fn dispatch(app: &mut ExImgApp, ctx: &egui::Context, action: Action) {
    let monitor_size = ctx.input(|i| i.viewport().monitor_size);
    let state = &mut app.state;
    let view = &mut app.view;
    let store = &app.store;
    let platform = &mut app.platform;
    match action {
        Action::Paste => try_paste_clipboard(state, view, store, ctx, monitor_size, false),
        Action::TogglePin => {
            // Pinning also switches the window to a borderless, transparent
            // mode so only the image itself is visible over whatever is
            // behind it. Unpinning restores a normal decorated window.
            state.always_on_top = !state.always_on_top;
            let level = if state.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!state.always_on_top));
        }
        Action::ToggleHistory => state.show_history = !state.show_history,
        Action::CloseHistory => state.show_history = false,
        Action::ToggleMirror => state.mirrored = !state.mirrored,
        Action::ToggleClickThrough => state.click_through = !state.click_through,
        Action::FitToWindow(avail) => {
            let avail = avail.unwrap_or(app.viewer_avail);
            view.fit(state.display_size(), avail);
        }
        Action::ResetZoom => view.reset(),
        Action::OpenOriginalSize => {
            if let Some(target) = state.original_size_offer.take() {
                state.pending_resize = Some(target);
            }
        }
        Action::LoadPath(path, mode) => load_from_path(
            state,
            view,
            store,
            ctx,
            &path,
            monitor_size,
            mode == LoadMode::ResizeWindow,
        ),
        Action::RemoveHistoryEntry(i) => {
            if let Some(entry) = remove_history_entry(store, &mut state.history, i) {
                app.thumbnails.forget(&entry.path);
            }
        }
        Action::SetLanguage(language) => {
            if state.language != language {
                state.language = language;
                save_language(store, language);
            }
        }
        Action::SetAltOverride(enabled) => {
            if state.settings.alt_override_enabled != enabled {
                state.settings.alt_override_enabled = enabled;
                save_settings(store, &state.settings);
            }
        }
        Action::SetRenderer(backend) => {
            if state.settings.renderer_backend != backend {
                state.settings.renderer_backend = backend;
                save_settings(store, &state.settings);
            }
        }
        Action::RestartApp => restart_app(),
        Action::ZoomStep(factor) => view.zoom_by(factor),
        Action::HistoryStep(step) => {
            let n = state.history.len() as i32;
            if n > 0 {
                let current = state
                    .current_path
                    .as_ref()
                    .and_then(|p| state.history.iter().position(|h| &h.path == p));
                let next = match current {
                    Some(i) => (i as i32 + step).rem_euclid(n),
                    None => 0,
                } as usize;
                let path = state.history[next].path.clone();
                load_from_path(state, view, store, ctx, &path, monitor_size, false);
            }
        }
        Action::FileStep(step) => {
            if let Some(path) = state.folder.step(step) {
                crate::state::image::load_in_background(state, path);
            }
        }
        Action::LoadMany(paths) => {
            let files = crate::state::folder::FolderList::from_files(paths);
            if let Some(first) = files.current().cloned() {
                state.folder = files;
                load_from_path(state, view, store, ctx, &first, monitor_size, false);
            }
        }
        Action::Rotate(step) => {
            state.rotation = (state.rotation as i8 + step).rem_euclid(4) as u8;
            view.forget_toggle();
        }
        Action::ToggleGrayscale => state.grayscale = !state.grayscale,
        Action::OpacityStep(delta) => {
            let v = state.settings.opacity + delta;
            set_opacity(state, store, v, true);
            let pct = (state.settings.opacity * 100.0).round() as i32;
            state.status = Some(state.tr().msg_opacity.replace("{pct}", &pct.to_string()));
        }
        Action::SetOpacity(v, save) => set_opacity(state, store, v, save),
        Action::CycleGrid => {
            state.settings.grid = state.settings.grid.next();
            save_settings(store, &state.settings);
            let t = state.tr();
            state.status = Some(t.msg_grid.replace("{mode}", t.grid_mode(state.settings.grid)));
        }
        Action::ToggleHelp => state.show_help = !state.show_help,
        Action::CloseOverlay => {
            if state.show_help {
                state.show_help = false;
            } else if state.rebind.is_busy() {
                state.rebind = Default::default();
            } else if state.show_shortcuts {
                state.show_shortcuts = false;
            } else if state.show_history {
                state.show_history = false;
            }
        }
        Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        Action::ToggleShortcuts => {
            state.show_shortcuts = !state.show_shortcuts;
            state.rebind = Default::default();
        }
        Action::StartCapture(index) => {
            state.rebind = Default::default();
            state.rebind.capturing = Some(index);
        }
        Action::CancelCapture => state.rebind = Default::default(),
        Action::CapturedKey(binding, shift) => {
            let Some(index) = state.rebind.capturing else { return };
            let keymap = &state.settings.keymap;
            let is_global = keymap.entries[index].command.is_global();
            if shift {
                state.rebind.hint = Some(RebindHint::ShiftRejected);
            } else if binding == Binding::new(egui::Key::Escape, false, false) {
                state.rebind = Default::default();
            } else if is_global && !binding.ctrl && !binding.alt {
                state.rebind.hint = Some(RebindHint::GlobalNeedsModifier);
            } else {
                match keymap.find(binding) {
                    Some(other) if other != index => {
                        state.rebind = Default::default();
                        state.rebind.conflict = Some((index, binding, other));
                    }
                    _ => {
                        let mut new_map = keymap.clone();
                        new_map.entries[index].binding = binding;
                        state.rebind = Default::default();
                        set_keymap(state, store, platform, new_map);
                    }
                }
            }
        }
        Action::ConfirmSwap => {
            let Some((index, binding, other)) = state.rebind.conflict.take() else { return };
            let mut new_map = state.settings.keymap.clone();
            let old = new_map.entries[index].binding;
            new_map.entries[index].binding = binding;
            new_map.entries[other].binding = old;
            let global_ok = new_map
                .global_binding()
                .is_none_or(|b| b.ctrl || b.alt);
            state.rebind = Default::default();
            if global_ok {
                set_keymap(state, store, platform, new_map);
            } else {
                state.rebind.hint = Some(RebindHint::GlobalNeedsModifier);
            }
        }
        Action::ResetKeymap => {
            state.rebind = Default::default();
            set_keymap(state, store, platform, Keymap::default());
        }
    }
}

fn set_opacity(state: &mut crate::state::AppState, store: &crate::persist::Store, v: f32, save: bool) {
    // Rounded to whole percent so repeated 10% steps land on exact values.
    state.settings.opacity = ((v * 100.0).round() / 100.0).clamp(MIN_OPACITY, 1.0);
    if save {
        save_settings(store, &state.settings);
    }
}

pub(crate) const MIN_OPACITY: f32 = 0.1;

/// Saves a new shortcut table and re-registers the global hotkey if its
/// binding changed.
fn set_keymap(
    state: &mut crate::state::AppState,
    store: &crate::persist::Store,
    platform: &mut crate::platform::Platform,
    keymap: Keymap,
) {
    let old_global = state.settings.keymap.global_binding();
    state.settings.keymap = keymap;
    save_settings(store, &state.settings);
    let new_global = state.settings.keymap.global_binding();
    if new_global != old_global {
        register_global_hotkey(state, platform);
    }
}

/// Registers the keymap's global hotkey, reporting failure in the status.
pub(crate) fn register_global_hotkey(
    state: &mut crate::state::AppState,
    platform: &mut crate::platform::Platform,
) {
    let binding = state.settings.keymap.global_binding();
    if !platform.set_global_hotkey(binding) {
        let key = binding.map(|b| b.label()).unwrap_or_default();
        state.status = Some(state.tr().err_hotkey_taken.replace("{key}", &key));
    }
}

use std::path::PathBuf;
use std::time::Instant;

use eframe::egui;

use crate::action::{Action, LoadMode, dispatch};
use crate::input::keymap;
use crate::persist::Store;
use crate::persist::geometry::{GeometrySaver, WindowGeometry};
use crate::persist::history::load_history;
use crate::persist::settings::{Settings, load_language};
use crate::platform::Platform;
use crate::state::AppState;
use crate::state::view::ViewState;
use crate::thumbnails::Thumbnails;
use crate::ui;

pub(crate) struct ExImgApp {
    pub(crate) state: AppState,
    pub(crate) view: ViewState,
    pub(crate) store: Store,
    pub(crate) thumbnails: Thumbnails,
    pub(crate) platform: Platform,
    geometry: GeometrySaver,
    /// Size of the image viewer area as of the last drawn frame; used by
    /// the F key, which is dispatched before the UI is laid out.
    pub(crate) viewer_avail: egui::Vec2,
}

impl ExImgApp {
    pub(crate) fn new(store: Store, settings: Settings, initial_path: Option<PathBuf>) -> Self {
        let state = AppState::new(load_history(&store), load_language(&store), settings, initial_path);
        let mut app = Self {
            state,
            view: ViewState::default(),
            store,
            thumbnails: Thumbnails::default(),
            platform: Platform::new(),
            geometry: GeometrySaver::default(),
            viewer_avail: egui::Vec2::ZERO,
        };
        crate::action::register_global_hotkey(&mut app.state, &mut app.platform);
        app
    }

    fn remember_geometry(&mut self, ctx: &egui::Context) {
        let rect = ctx.input(|i| i.viewport().outer_rect.or(i.viewport().inner_rect));
        if let Some(rect) = rect {
            let geometry = WindowGeometry {
                pos: [rect.min.x, rect.min.y],
                size: [rect.width(), rect.height()],
            };
            self.geometry.observe(&self.store, geometry, Instant::now());
        }
    }
}

impl eframe::App for ExImgApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if self.state.always_on_top {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            ui::theme::BG.to_normalized_gamma_f32()
        }
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // Keep polling for the global click-through hotkey even when the
        // window is idle/unfocused/passed-through, since that's exactly
        // when we need it to still work. While pinned we also poll the
        // cursor position for the auto-hover passthrough, so repaint a
        // little faster then to keep that feeling responsive.
        let poll_interval = if self.state.always_on_top { 40 } else { 150 };
        ctx.request_repaint_after(std::time::Duration::from_millis(poll_interval));
        if self.viewer_avail == egui::Vec2::ZERO {
            self.viewer_avail = ctx.screen_rect().size();
        }

        let mut actions: Vec<Action> = self.platform.poll_hotkey();

        // Apply any pending window resize (after loading a new image).
        if let Some(size) = self.state.pending_resize.take() {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }
        self.remember_geometry(ctx);

        // Files dropped onto the window: one opens it (and browses its
        // folder); several become the set Left/Right browses.
        let mut dropped: Vec<PathBuf> =
            ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        match dropped.len() {
            0 => {}
            1 => actions.push(Action::LoadPath(dropped.remove(0), LoadMode::KeepWindow)),
            _ => actions.push(Action::LoadMany(dropped)),
        }
        if self.state.pending_load.is_some() {
            if crate::state::image::poll_background_load(&mut self.state, &mut self.view, &self.store, ctx) {
                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(10));
            }
        }
        if self.state.rebind.capturing.is_some() {
            // The shortcut editor is waiting for a key: it gets the press
            // instead of the keymap.
            if let Some((binding, shift)) = keymap::capture(ctx) {
                actions.push(Action::CapturedKey(binding, shift));
            }
        } else {
            actions.extend(self.state.settings.keymap.collect(ctx));
        }
        for action in actions {
            dispatch(self, ctx, action);
        }

        // Draw the UI; widgets only emit actions, applied right after.
        let mut ui_actions = Vec::new();
        ui::history_window::show(ctx, &self.state, &mut self.thumbnails, &mut ui_actions);
        ui::shortcuts::show_editor(ctx, &self.state, &mut ui_actions);
        crate::state::image::ensure_variant_texture(&mut self.state, ctx);
        self.viewer_avail = ui::viewer::show(
            ctx,
            frame,
            &self.state,
            &mut self.view,
            &mut self.platform,
        );
        // Overlays after the viewer so they float above the image.
        let toolbar_visible = ui::toolbar::show(ctx, &self.state, &mut ui_actions);
        ui::toolbar::show_status_chip(ctx, &self.state, &self.view, toolbar_visible);
        ui::shortcuts::show_help(ctx, &self.state, &mut ui_actions);
        if !ui_actions.is_empty() {
            for action in ui_actions {
                dispatch(self, ctx, action);
            }
            // State changed after drawing; redraw now instead of waiting
            // for the next poll.
            ctx.request_repaint();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.geometry.flush(&self.store);
    }
}

//! Auto-hiding overlay toolbar (icon buttons) and the fading status chip.
//! Both float over the image instead of taking space from it.

use eframe::egui::{self, RichText};

use super::hover_with_shortcut;
use super::theme;
use crate::action::Action;
use crate::i18n::{Tr, command_name};
use crate::input::keymap::{Command, Keymap};
use crate::persist::settings::GridMode;
use crate::state::AppState;
use crate::state::view::ViewState;

/// Pointer within this many points of the top edge reveals the toolbar.
const REVEAL_ZONE: f32 = 48.0;
/// The toolbar stays this long after the pointer leaves the top edge.
const LINGER_SECS: f64 = 1.0;
const BUTTON: f32 = 26.0;
/// The status chip shows for this long after its text changes.
const CHIP_SECS: f64 = 2.0;
const CHIP_STATUS_SECS: f64 = 4.0;

fn menu_flag_id() -> egui::Id {
    egui::Id::new("eximg_menu_open_frame")
}

/// Called from inside an open menu so the toolbar doesn't hide under it.
pub(crate) fn mark_menu_open(ctx: &egui::Context) {
    let frame = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(menu_flag_id(), frame));
}

fn icon_button(ui: &mut egui::Ui, glyph: &str, selected: bool) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(glyph).size(15.0))
            .min_size(egui::vec2(BUTTON, BUTTON))
            .selected(selected),
    )
}

struct Bar<'a> {
    t: &'a Tr,
    keymap: &'a Keymap,
    state: &'a AppState,
    out: &'a mut Vec<Action>,
}

impl Bar<'_> {
    /// An icon button for `action`; its tooltip names the command and the
    /// key bound to it, so hovering teaches the shortcuts.
    fn action(&mut self, ui: &mut egui::Ui, glyph: &str, selected: bool, extra: Option<&str>, action: Action) {
        let name = Command::for_action(&action).map(|c| command_name(self.state.language, c));
        let hover = match (name, extra) {
            (Some(n), Some(e)) => Some(format!("{n}\n{e}")),
            (Some(n), None) => Some(n.to_string()),
            (None, e) => e.map(str::to_string),
        };
        let r = icon_button(ui, glyph, selected);
        let r = match hover_with_shortcut(self.t, self.keymap, hover.as_deref(), &action) {
            Some(text) => r.on_hover_text(text),
            None => r,
        };
        if r.clicked() {
            self.out.push(action);
        }
    }
}

/// Draws the toolbar if it should be visible; returns whether it is.
pub(crate) fn show(ctx: &egui::Context, state: &AppState, out: &mut Vec<Action>) -> bool {
    let id = egui::Id::new("eximg_toolbar");
    let (now, pointer, alt) = ctx.input(|i| (i.time, i.pointer.hover_pos(), i.modifiers.alt));
    let near_top = pointer.is_some_and(|p| p.y <= REVEAL_ZONE);
    let last_near_id = id.with("last_near");
    if near_top {
        ctx.data_mut(|d| d.insert_temp(last_near_id, now));
    }
    let last_near: f64 = ctx.data(|d| d.get_temp(last_near_id)).unwrap_or(f64::NEG_INFINITY);
    let menu_open = ctx
        .data(|d| d.get_temp::<u64>(menu_flag_id()))
        .is_some_and(|f| f + 1 >= ctx.cumulative_pass_nr());
    let lingering = now - last_near < LINGER_SECS;
    let empty = state.image.is_none() && !state.always_on_top;
    // Alt is the "interact while pinned" key, so it also reveals the
    // toolbar there: Settings and History stay reachable without unpinning.
    let want = empty || near_top || lingering || menu_open || (state.always_on_top && alt);
    if lingering {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
    let alpha = ctx.animate_bool_with_time(id, want, 0.15);
    if alpha <= 0.01 {
        return false;
    }

    let t = state.tr();
    let screen = ctx.screen_rect();
    egui::Area::new(id)
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 6.0))
        .show(ctx, |ui| {
            ui.multiply_opacity(alpha);
            egui::Frame::none()
                .fill(theme::OVERLAY)
                .rounding(theme::ROUNDING + 2.0)
                .inner_margin(4.0)
                .show(ui, |ui| {
                    ui.set_max_width((screen.width() - 20.0).max(BUTTON * 2.0));
                    ui.spacing_mut().item_spacing = egui::vec2(3.0, 3.0);
                    ui.horizontal_wrapped(|ui| {
                        let mut bar = Bar { t: &t, keymap: &state.settings.keymap, state, out };
                        bar.action(ui, "\u{1F4CC}", state.always_on_top, None, Action::TogglePin);
                        bar.action(ui, "\u{1F4CB}", false, None, Action::Paste);
                        bar.action(ui, "\u{1F558}", state.show_history, None, Action::ToggleHistory);
                        if state.folder.position_label().is_some() {
                            bar.action(ui, "\u{23F4}", false, None, Action::FileStep(-1));
                            bar.action(ui, "\u{23F5}", false, None, Action::FileStep(1));
                        }
                        ui.separator();
                        bar.action(ui, "\u{26F6}", false, None, Action::FitToWindow(None));
                        bar.action(ui, "1:1", false, None, Action::ResetZoom);
                        bar.action(ui, "\u{27F3}", state.rotation != 0, None, Action::Rotate(1));
                        bar.action(ui, "\u{2B0C}", state.mirrored, Some(t.mirror_hover), Action::ToggleMirror);
                        bar.action(ui, "\u{25D1}", state.grayscale, Some(t.values_hover), Action::ToggleGrayscale);
                        let grid = state.settings.grid;
                        let grid_hover = t.msg_grid.replace("{mode}", t.grid_mode(grid));
                        bar.action(ui, "\u{25A6}", grid != GridMode::Off, Some(&grid_hover), Action::CycleGrid);
                        ui.separator();
                        bar.action(
                            ui,
                            "\u{1F5B1}",
                            state.click_through,
                            Some(t.ignore_mouse_hover),
                            Action::ToggleClickThrough,
                        );
                        if let Some(target) = state.original_size_offer {
                            let label = format!("{}x{}", target.x as i32, target.y as i32);
                            let r = ui
                                .add(egui::Button::new(label).min_size(egui::vec2(0.0, BUTTON)))
                                .on_hover_text(t.open_original_short);
                            if r.clicked() {
                                out.push(Action::OpenOriginalSize);
                            }
                        }
                        super::settings_menu::show(ui, state, &t, out);
                        let mut bar = Bar { t: &t, keymap: &state.settings.keymap, state, out };
                        bar.action(ui, "\u{2753}", state.show_help, None, Action::ToggleHelp);
                    });
                });
        });
    true
}

/// Small chip at the bottom-left with size, zoom, folder position and the
/// latest status message. Fades out a couple of seconds after it changes
/// (and shows again whenever the toolbar is visible).
pub(crate) fn show_status_chip(ctx: &egui::Context, state: &AppState, view: &ViewState, toolbar_visible: bool) {
    let mut lines: Vec<String> = Vec::new();
    if let Some(img) = &state.image {
        let mut info = format!("{}x{}  {:.0}%", img.size.x as i32, img.size.y as i32, view.zoom * 100.0);
        if let Some(pos) = state.folder.position_label() {
            info.push_str("  ");
            info.push_str(&pos);
        }
        if state.settings.opacity < 1.0 {
            info.push_str(&format!("  \u{25D0} {:.0}%", state.settings.opacity * 100.0));
        }
        lines.push(info);
    }
    if let Some(status) = &state.status {
        lines.push(status.clone());
    }
    if lines.is_empty() {
        return;
    }
    let text = lines.join("\n");

    let id = egui::Id::new("eximg_status_chip");
    let now = ctx.input(|i| i.time);
    let changed_at = match ctx.data(|d| d.get_temp::<(String, f64)>(id)) {
        Some((prev, at)) if prev == text => at,
        _ => {
            ctx.data_mut(|d| d.insert_temp(id, (text.clone(), now)));
            now
        }
    };
    let hold = if state.status.is_some() { CHIP_STATUS_SECS } else { CHIP_SECS };
    let fresh = now - changed_at < hold;
    if fresh {
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }
    let alpha = ctx.animate_bool_with_time(id.with("alpha"), fresh || toolbar_visible, 0.3);
    if alpha <= 0.01 {
        return;
    }
    let max_w = (ctx.screen_rect().width() - 16.0).max(60.0);
    egui::Area::new(id)
        .order(egui::Order::Foreground)
        .interactable(false)
        .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(8.0, -8.0))
        .show(ctx, |ui| {
            ui.multiply_opacity(alpha);
            egui::Frame::none()
                .fill(theme::OVERLAY)
                .rounding(theme::ROUNDING)
                .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                .show(ui, |ui| {
                    ui.set_max_width(max_w);
                    ui.add(egui::Label::new(RichText::new(text).size(12.5)).wrap());
                });
        });
}

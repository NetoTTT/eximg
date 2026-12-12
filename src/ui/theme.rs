//! One look for the whole app: dark neutral surfaces, a single accent and
//! translucent panels so the toolbar reads as an overlay on the image.

use eframe::egui::{self, Color32, FontId, Rounding, Stroke, TextStyle};

/// Window/viewer background when not pinned.
pub(crate) const BG: Color32 = Color32::from_gray(26);
/// Translucent fill for overlay panels (toolbar, chip, help).
pub(crate) const OVERLAY: Color32 = Color32::from_rgba_premultiplied(18, 18, 20, 215);
/// The single accent colour (toggles, current history item).
pub(crate) const ACCENT: Color32 = Color32::from_rgb(86, 156, 214);
pub(crate) const ROUNDING: f32 = 6.0;

pub(crate) fn apply_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = Color32::from_gray(30);
    v.extreme_bg_color = Color32::from_gray(18);
    v.window_rounding = Rounding::same(ROUNDING);
    v.menu_rounding = Rounding::same(ROUNDING);
    v.selection.bg_fill = ACCENT.linear_multiply(0.55);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = ACCENT;
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = Rounding::same(ROUNDING);
    }
    v.widgets.inactive.weak_bg_fill = Color32::from_gray(44);
    v.widgets.hovered.weak_bg_fill = Color32::from_gray(60);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT.linear_multiply(0.7));
    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(6.0, 6.0);
    style.spacing.button_padding = egui::vec2(6.0, 4.0);
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.0));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(14.0));
    ctx.set_style(style);
}

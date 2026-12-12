use eframe::egui;

use crate::persist::settings::GridMode;
use crate::platform::{self, ClickThroughInputs, Platform};
use crate::state::AppState;
use crate::state::view::ViewState;

/// Draws the image and handles continuous zoom/pan (edited directly on
/// `view`). Returns the viewer area's size, used by the F key next frame.
pub(crate) fn show(
    ctx: &egui::Context,
    frame: &eframe::Frame,
    state: &AppState,
    view: &mut ViewState,
    platform: &mut Platform,
) -> egui::Vec2 {
    let click_inputs = ClickThroughInputs {
        pinned: state.always_on_top,
        forced: state.click_through,
        alt_override_enabled: state.settings.alt_override_enabled,
    };
    let panel_fill = if state.always_on_top {
        egui::Color32::TRANSPARENT
    } else {
        super::theme::BG
    };
    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(panel_fill))
        .show(ctx, |ui| {
            let avail = ui.available_size();

            let Some(img) = &state.image else {
                platform.apply_click_through(ctx, click_inputs, Some(false));
                if !state.always_on_top {
                    let hint = state.tr().drop_hint;
                    ui.centered_and_justified(|ui| {
                        ui.label(hint);
                    });
                }
                return avail;
            };
            let display_texture_id = img.texture_for(state.mirrored, state.grayscale);

            let response = ui.allocate_response(avail, egui::Sense::click_and_drag());
            let rect = response.rect;

            // With decorations hidden (pinned mode) there's no title bar
            // to drag, so right-click-drag moves the window instead.
            if response.hovered()
                && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary))
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }

            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0
                && let Some(pointer) = response.hover_pos() {
                    view.zoom_at(rect.center(), pointer, scroll);
                }
            if response.dragged() {
                view.pan_by(response.drag_delta());
            }

            let center = rect.center() + view.pan;
            // `image_rect` is the unrotated quad the texture is painted in;
            // `shown_rect` is what is visible after the quarter-turn rotation.
            let image_rect = egui::Rect::from_center_size(center, img.size * view.zoom);
            let shown_size = state.display_size().unwrap_or(img.size) * view.zoom;
            let shown_rect = egui::Rect::from_center_size(center, shown_size);

            let ppp = ctx.pixels_per_point();
            let rect_phys = egui::Rect::from_min_max(
                egui::pos2(shown_rect.min.x * ppp, shown_rect.min.y * ppp),
                egui::pos2(shown_rect.max.x * ppp, shown_rect.max.y * ppp),
            );
            let hovering = platform::cursor_hits_image(
                frame,
                rect_phys,
                &img.rgba,
                state.mirrored,
                state.rotation,
            );
            platform.apply_click_through(ctx, click_inputs, hovering);

            let sized_texture = egui::load::SizedTexture::new(display_texture_id, img.size);
            let alpha = (state.settings.opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
            egui::Image::new(sized_texture)
                .rotate(state.rotation as f32 * std::f32::consts::FRAC_PI_2, egui::Vec2::splat(0.5))
                .tint(egui::Color32::from_white_alpha(alpha))
                .paint_at(ui, image_rect);
            draw_grid(ui.painter(), shown_rect, state.settings.grid);
            avail
        })
        .inner
}

/// Composition overlay over the displayed image. Each line is drawn twice
/// (dark outline, then light core) so it reads on any image.
fn draw_grid(painter: &egui::Painter, r: egui::Rect, mode: GridMode) {
    let mut lines: Vec<[egui::Pos2; 2]> = Vec::new();
    let mut divide = |n: u32| {
        for i in 1..n {
            let f = i as f32 / n as f32;
            let x = egui::lerp(r.min.x..=r.max.x, f);
            let y = egui::lerp(r.min.y..=r.max.y, f);
            lines.push([egui::pos2(x, r.min.y), egui::pos2(x, r.max.y)]);
            lines.push([egui::pos2(r.min.x, y), egui::pos2(r.max.x, y)]);
        }
    };
    match mode {
        GridMode::Off => return,
        GridMode::Thirds => divide(3),
        GridMode::Grid4 => divide(4),
        GridMode::Diagonals => {
            lines.push([r.left_top(), r.right_bottom()]);
            lines.push([r.right_top(), r.left_bottom()]);
        }
    }
    let outline = egui::Stroke::new(3.0_f32, egui::Color32::from_black_alpha(140));
    let core = egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(200));
    for stroke in [outline, core] {
        for seg in &lines {
            painter.line_segment(*seg, stroke);
        }
    }
}

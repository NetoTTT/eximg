use eframe::egui;

use crate::app::ExImgApp;

impl ExImgApp {
    pub(crate) fn show_viewer(&mut self, ctx: &egui::Context) {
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

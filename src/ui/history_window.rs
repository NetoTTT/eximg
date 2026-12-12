use eframe::egui::{self, RichText};

use super::theme;
use crate::action::{Action, LoadMode};
use crate::persist::history::THUMB_SIZE;
use crate::state::AppState;
use crate::thumbnails::Thumbnails;

const CARD_PAD: f32 = 4.0;
const LABEL_H: f32 = 18.0;

/// Shows the history in its own OS window, so opening it never touches
/// the main window's size. Entries are a wrapped grid of thumbnail cards.
pub(crate) fn show(
    ctx: &egui::Context,
    state: &AppState,
    thumbnails: &mut Thumbnails,
    out: &mut Vec<Action>,
) {
    if !state.show_history {
        return;
    }

    let t = state.tr();
    ctx.show_viewport_immediate(
        egui::ViewportId::from_hash_of("eximg_history"),
        egui::ViewportBuilder::default()
            .with_title(t.history_window_title)
            .with_inner_size([340.0, 480.0])
            .with_min_inner_size([140.0, 160.0]),
        |ctx, _class| {
            if ctx.input(|i| i.viewport().close_requested()) {
                out.push(Action::CloseHistory);
            }
            // Esc closes this window too (it has its own keyboard focus).
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                out.push(Action::CloseHistory);
            }

            egui::CentralPanel::default().show(ctx, |ui| {
                if state.history.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.weak(t.history_empty);
                    });
                    return;
                }
                let thumb = THUMB_SIZE as f32;
                let card = egui::vec2(thumb + CARD_PAD * 2.0, thumb + LABEL_H + CARD_PAD * 2.0);
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                        for (i, entry) in state.history.iter().enumerate() {
                            let is_current = state.current_path.as_ref() == Some(&entry.path);
                            let (rect, resp) = ui.allocate_exact_size(card, egui::Sense::click());
                            let hovered = resp.hovered();
                            let visuals = ui.visuals();
                            let fill = if hovered {
                                visuals.widgets.hovered.weak_bg_fill
                            } else {
                                visuals.widgets.inactive.weak_bg_fill
                            };
                            let painter = ui.painter_at(rect);
                            painter.rect_filled(rect, theme::ROUNDING, fill);
                            if is_current {
                                painter.rect_stroke(rect.shrink(1.0), theme::ROUNDING, egui::Stroke::new(2.0_f32, theme::ACCENT));
                            }

                            let thumb_rect = egui::Rect::from_min_size(
                                rect.min + egui::vec2(CARD_PAD, CARD_PAD),
                                egui::vec2(thumb, thumb),
                            );
                            match thumbnails.get_or_load(ctx, &entry.path) {
                                Some(tex) => {
                                    // Keep the aspect ratio inside the square.
                                    let size = tex.size_vec2();
                                    let scale = (thumb / size.x).min(thumb / size.y);
                                    let fitted = egui::Rect::from_center_size(thumb_rect.center(), size * scale);
                                    egui::Image::new(&tex).paint_at(ui, fitted);
                                }
                                None => {
                                    painter.text(
                                        thumb_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "?",
                                        egui::FontId::proportional(20.0),
                                        visuals.weak_text_color(),
                                    );
                                }
                            }

                            let label_rect = egui::Rect::from_min_max(
                                egui::pos2(rect.min.x + CARD_PAD, thumb_rect.max.y),
                                egui::pos2(rect.max.x - CARD_PAD, rect.max.y),
                            );
                            ui.put(
                                label_rect,
                                egui::Label::new(RichText::new(&entry.label).size(11.5))
                                    .truncate()
                                    .selectable(false),
                            );

                            // Small remove "x" in the corner, only on hover,
                            // so it is hard to hit by accident.
                            let mut removed = false;
                            if hovered || ui.rect_contains_pointer(rect) {
                                let x_rect = egui::Rect::from_min_size(
                                    egui::pos2(rect.max.x - 20.0, rect.min.y + 2.0),
                                    egui::vec2(18.0, 18.0),
                                );
                                let x = ui
                                    .put(x_rect, egui::Button::new(RichText::new(t.delete).size(10.0)).small())
                                    .on_hover_text(t.delete_hover);
                                removed = x.clicked();
                            }

                            let resp = resp.on_hover_text(&entry.label);
                            if resp.clicked() && !removed {
                                // Loaded from history: keep the window size
                                // the user already fixed.
                                out.push(Action::LoadPath(entry.path.clone(), LoadMode::KeepWindow));
                            }
                            resp.context_menu(|ui| {
                                if ui.button(t.history_open).clicked() {
                                    out.push(Action::LoadPath(entry.path.clone(), LoadMode::KeepWindow));
                                    ui.close_menu();
                                }
                                if ui.button(t.open_original_short).clicked() {
                                    out.push(Action::LoadPath(entry.path.clone(), LoadMode::ResizeWindow));
                                    ui.close_menu();
                                }
                                ui.separator();
                                if ui.button(t.history_remove).on_hover_text(t.delete_hover).clicked() {
                                    removed = true;
                                    ui.close_menu();
                                }
                            });
                            if removed {
                                out.push(Action::RemoveHistoryEntry(i));
                            }
                        }
                    });
                });
            });
        },
    );
}

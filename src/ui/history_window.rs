use std::path::PathBuf;

use eframe::egui;

use crate::app::ExImgApp;
use crate::history::{save_history, THUMB_SIZE};

impl ExImgApp {
    pub(crate) fn show_history_window(
        &mut self,
        ctx: &egui::Context,
        monitor_size: Option<egui::Vec2>,
    ) {
        if !self.show_history {
            return;
        }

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
}

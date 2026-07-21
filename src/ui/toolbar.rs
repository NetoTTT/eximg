use eframe::egui;

use crate::app::ExImgApp;
use crate::i18n::Language;
use crate::settings::RendererBackend;

impl ExImgApp {
    pub(crate) fn show_toolbar(&mut self, ctx: &egui::Context, monitor_size: Option<egui::Vec2>) {
        if self.always_on_top {
            return;
        }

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
                        self.set_click_through(new_state);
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

                        ui.separator();
                        let mut alt_override = self.settings.alt_override_enabled;
                        if ui
                            .checkbox(&mut alt_override, t.alt_override_setting)
                            .on_hover_text(t.alt_override_setting_hover)
                            .changed()
                        {
                            self.set_alt_override_enabled(alt_override);
                        }

                        ui.separator();
                        ui.label(t.renderer_label);
                        let selected_backend = self.settings.renderer_backend;
                        if ui
                            .radio(selected_backend == RendererBackend::Glow, t.renderer_glow)
                            .on_hover_text(t.renderer_glow_hover)
                            .clicked()
                        {
                            self.set_renderer_backend(RendererBackend::Glow);
                        }
                        if ui
                            .radio(selected_backend == RendererBackend::Wgpu, t.renderer_wgpu)
                            .on_hover_text(t.renderer_wgpu_hover)
                            .clicked()
                        {
                            self.set_renderer_backend(RendererBackend::Wgpu);
                        }
                        if self.settings.renderer_backend != self.launched_with_backend
                            && ui.button(t.renderer_restart_button).clicked()
                        {
                            crate::settings::restart_app();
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
}

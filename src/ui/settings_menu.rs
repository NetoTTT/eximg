use eframe::egui;

use crate::action::Action;
use crate::i18n::{Language, Tr};
use crate::persist::settings::RendererBackend;
use crate::state::AppState;

pub(crate) fn show(ui: &mut egui::Ui, state: &AppState, t: &Tr, out: &mut Vec<Action>) {
    let menu = ui.menu_button(egui::RichText::new("\u{2699}").size(15.0), |ui| {
        super::toolbar::mark_menu_open(ui.ctx());
        ui.label(t.language);
        for lang in [Language::En, Language::Pt] {
            if ui.radio(state.language == lang, lang.display_name()).clicked() {
                out.push(Action::SetLanguage(lang));
                ui.close_menu();
            }
        }

        ui.separator();
        let mut alt_override = state.settings.alt_override_enabled;
        if ui
            .checkbox(&mut alt_override, t.alt_override_setting)
            .on_hover_text(t.alt_override_setting_hover)
            .changed()
        {
            out.push(Action::SetAltOverride(alt_override));
        }

        ui.separator();
        ui.label(t.opacity);
        let mut opacity = state.settings.opacity;
        let r = ui.add(
            egui::Slider::new(&mut opacity, crate::action::MIN_OPACITY..=1.0)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
        );
        if r.changed() {
            out.push(Action::SetOpacity(opacity, false));
        }
        if r.drag_stopped() || (r.changed() && !r.dragged()) {
            out.push(Action::SetOpacity(opacity, true));
        }

        ui.separator();
        if ui.button(t.shortcuts_button).clicked() {
            out.push(Action::ToggleShortcuts);
            ui.close_menu();
        }

        ui.separator();
        ui.label(t.renderer_label);
        let selected = state.settings.renderer_backend;
        for (backend, label, hover) in [
            (RendererBackend::Glow, t.renderer_glow, t.renderer_glow_hover),
            (RendererBackend::Wgpu, t.renderer_wgpu, t.renderer_wgpu_hover),
        ] {
            if ui.radio(selected == backend, label).on_hover_text(hover).clicked() {
                out.push(Action::SetRenderer(backend));
            }
        }
        if state.settings.renderer_backend != state.launched_with_backend
            && ui.button(t.renderer_restart_button).clicked()
        {
            out.push(Action::RestartApp);
        }

        ui.separator();
        let quit = crate::i18n::command_name(state.language, crate::input::keymap::Command::Quit);
        let hover = crate::ui::hover_with_shortcut(t, &state.settings.keymap, None, &Action::Quit);
        let r = ui.button(quit);
        let r = match hover {
            Some(h) => r.on_hover_text(h),
            None => r,
        };
        if r.clicked() {
            out.push(Action::Quit);
            ui.close_menu();
        }
    });
    menu.response.on_hover_text(t.settings);
}

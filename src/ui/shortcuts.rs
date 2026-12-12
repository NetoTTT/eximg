//! The help overlay (F1 / ?) and the shortcut editor window. Both are
//! built from the live keymap, so they reflect any rebinding.

use eframe::egui;

use crate::action::Action;
use crate::i18n::command_name;
use crate::input::keymap::Command;
use crate::state::{AppState, RebindHint};

pub(crate) fn show_help(ctx: &egui::Context, state: &AppState, out: &mut Vec<Action>) {
    if !state.show_help {
        return;
    }
    let t = state.tr();
    let keymap = &state.settings.keymap;
    let area = egui::Area::new(egui::Id::new("eximg_help"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(super::theme::OVERLAY)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.heading(t.help_title);
                    ui.add_space(4.0);
                    egui::Grid::new("eximg_help_grid")
                        .num_columns(2)
                        .spacing([16.0, 4.0])
                        .show(ui, |ui| {
                            for c in Command::ALL {
                                if let Some(label) = keymap.label(c) {
                                    ui.label(command_name(state.language, c));
                                    ui.monospace(label);
                                    ui.end_row();
                                }
                            }
                            for (what, how) in [
                                (t.help_zoom, t.help_mouse_wheel),
                                (t.help_pan, t.help_left_drag),
                                (t.help_move_window, t.help_right_drag),
                                (t.help_interact, t.help_hold_alt),
                            ] {
                                ui.label(what);
                                ui.monospace(how);
                                ui.end_row();
                            }
                        });
                    ui.add_space(4.0);
                    ui.weak(t.help_close_hint);
                });
        });
    if area.response.interact(egui::Sense::click()).clicked() {
        out.push(Action::ToggleHelp);
    }
}

pub(crate) fn show_editor(ctx: &egui::Context, state: &AppState, out: &mut Vec<Action>) {
    if !state.show_shortcuts {
        return;
    }
    let t = state.tr();
    let keymap = &state.settings.keymap;
    let rebind = &state.rebind;
    let mut open = true;
    egui::Window::new(t.shortcuts_title)
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                egui::Grid::new("eximg_keymap_grid")
                    .num_columns(3)
                    .spacing([12.0, 4.0])
                    .striped(true)
                    .show(ui, |ui| {
                        for (i, entry) in keymap.entries.iter().enumerate() {
                            let mut name = command_name(state.language, entry.command).to_string();
                            if entry.command.is_global() {
                                name = format!("{name} ({})", t.global_tag);
                            }
                            ui.label(name);
                            if rebind.capturing == Some(i) {
                                ui.colored_label(ui.visuals().warn_fg_color, t.capture_prompt);
                                if ui.button(t.cancel).clicked() {
                                    out.push(Action::CancelCapture);
                                }
                            } else {
                                ui.monospace(entry.binding.label());
                                if ui.button(t.change).clicked() {
                                    out.push(Action::StartCapture(i));
                                }
                            }
                            ui.end_row();
                        }
                    });
            });

            if let Some(hint) = rebind.hint {
                let text = match hint {
                    RebindHint::ShiftRejected => t.shift_rejected,
                    RebindHint::GlobalNeedsModifier => t.global_needs_modifier,
                };
                ui.colored_label(ui.visuals().warn_fg_color, text);
            }
            if let Some((_, binding, other)) = rebind.conflict {
                let other_name = command_name(state.language, keymap.entries[other].command);
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    t.key_in_use
                        .replace("{key}", &binding.label())
                        .replace("{action}", other_name),
                );
                ui.horizontal(|ui| {
                    if ui.button(t.swap).clicked() {
                        out.push(Action::ConfirmSwap);
                    }
                    if ui.button(t.cancel).clicked() {
                        out.push(Action::CancelCapture);
                    }
                });
            }

            ui.separator();
            if ui.button(t.restore_defaults).clicked() {
                out.push(Action::ResetKeymap);
            }
        });
    if !open {
        out.push(Action::ToggleShortcuts);
    }
}

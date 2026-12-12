//! Free functions that read state and emit `Action`s. The only exception
//! is the viewer's continuous zoom/pan, which edits `ViewState` directly.

pub(crate) mod history_window;
pub(crate) mod settings_menu;
pub(crate) mod shortcuts;
pub(crate) mod theme;
pub(crate) mod toolbar;
pub(crate) mod viewer;

use crate::action::Action;
use crate::i18n::Tr;
use crate::input::keymap::{Command, Keymap};

/// Tooltip text for a control: its own hover text (if any) plus the
/// keyboard shortcut bound to `action` (if any).
pub(crate) fn hover_with_shortcut(
    t: &Tr,
    keymap: &Keymap,
    hover: Option<&str>,
    action: &Action,
) -> Option<String> {
    let shortcut = Command::for_action(action)
        .and_then(|c| keymap.label(c))
        .map(|k| t.shortcut_hint.replace("{key}", &k));
    match (hover, shortcut) {
        (Some(h), Some(s)) => Some(format!("{h}\n{s}")),
        (Some(h), None) => Some(h.to_string()),
        (None, s) => s,
    }
}

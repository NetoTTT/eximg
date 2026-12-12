use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::action::Action;
use crate::input::keymap::Binding;

/// Owns the global (OS-level) hotkey used to toggle click-through mode. It
/// has to be a *global* hotkey rather than a normal egui keybind, because
/// once the mouse passes through the window it may no longer have focus,
/// so a regular keybind would never fire. Dropping it unregisters it.
pub(crate) struct Hotkeys {
    manager: Option<GlobalHotKeyManager>,
    current: Option<HotKey>,
}

impl Hotkeys {
    pub(crate) fn new() -> Self {
        Self { manager: GlobalHotKeyManager::new().ok(), current: None }
    }

    /// Replaces the registered click-through hotkey. Returns false if the
    /// OS refused it (usually: another app already owns that shortcut).
    pub(crate) fn set(&mut self, binding: Option<Binding>) -> bool {
        let Some(manager) = &self.manager else {
            return false;
        };
        if let Some(old) = self.current.take() {
            let _ = manager.unregister(old);
        }
        let Some(binding) = binding else {
            return true;
        };
        let Ok(hotkey) = binding.label().parse::<HotKey>() else {
            return false;
        };
        if manager.register(hotkey).is_ok() {
            self.current = Some(hotkey);
            true
        } else {
            false
        }
    }

    /// Drains every pending hotkey event; returns how many times the
    /// click-through hotkey was pressed, as actions.
    pub(crate) fn poll(&self) -> Vec<Action> {
        let mut out = Vec::new();
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if self.current.is_some_and(|h| h.id() == event.id) && event.state == HotKeyState::Pressed {
                out.push(Action::ToggleClickThrough);
            }
        }
        out
    }
}

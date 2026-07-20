use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::GlobalHotKeyManager;

/// Registers the global (OS-level) hotkey used to toggle click-through
/// mode. It has to be a *global* hotkey rather than a normal egui keybind,
/// because once the mouse passes through the window it may no longer have
/// focus, so a regular keybind would never fire.
pub(crate) fn register_click_through_hotkey() -> (Option<GlobalHotKeyManager>, u32) {
    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP);
    let id = hotkey.id();
    let manager = GlobalHotKeyManager::new().ok();
    if let Some(manager) = &manager {
        let _ = manager.register(hotkey);
    }
    (manager, id)
}

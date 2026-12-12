//! The keyboard shortcut table. One `Keymap` (persisted in settings, user
//! rebindable) maps `Command`s to key `Binding`s. Shift is never part of a
//! binding: Shift combos clash with drawing apps, so only single keys,
//! Ctrl+ and Alt+ are allowed.

use eframe::egui::{self, Key};
use serde::{Deserialize, Deserializer, Serialize};

use crate::action::Action;

/// A rebindable command. Unlike `Action` it carries no payload, so it can
/// be persisted and listed in the help overlay / shortcut editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum Command {
    Paste,
    Pin,
    History,
    Mirror,
    Fit,
    ResetZoom,
    ZoomIn,
    ZoomOut,
    PrevHistory,
    NextHistory,
    PrevFile,
    NextFile,
    RotateCcw,
    RotateCw,
    Grayscale,
    OpacityUp,
    OpacityDown,
    Grid,
    /// Global (OS-level) hotkey, works without focus.
    ClickThrough,
    Help,
    CloseOverlay,
    Quit,
}

impl Command {
    pub(crate) const ALL: [Command; 22] = [
        Command::Paste,
        Command::Pin,
        Command::History,
        Command::Mirror,
        Command::Fit,
        Command::ResetZoom,
        Command::ZoomIn,
        Command::ZoomOut,
        Command::PrevHistory,
        Command::NextHistory,
        Command::PrevFile,
        Command::NextFile,
        Command::RotateCcw,
        Command::RotateCw,
        Command::Grayscale,
        Command::OpacityUp,
        Command::OpacityDown,
        Command::Grid,
        Command::ClickThrough,
        Command::Help,
        Command::CloseOverlay,
        Command::Quit,
    ];

    /// Registered with the OS instead of matched against egui input.
    pub(crate) fn is_global(self) -> bool {
        self == Command::ClickThrough
    }

    /// Holding the key repeats the command.
    fn repeats(self) -> bool {
        matches!(
            self,
            Command::ZoomIn
                | Command::ZoomOut
                | Command::PrevHistory
                | Command::NextHistory
                | Command::PrevFile
                | Command::NextFile
                | Command::OpacityUp
                | Command::OpacityDown
        )
    }

    pub(crate) fn action(self) -> Action {
        match self {
            Command::Paste => Action::Paste,
            Command::Pin => Action::TogglePin,
            Command::History => Action::ToggleHistory,
            Command::Mirror => Action::ToggleMirror,
            Command::Fit => Action::FitToWindow(None),
            Command::ResetZoom => Action::ResetZoom,
            Command::ZoomIn => Action::ZoomStep(ZOOM_STEP),
            Command::ZoomOut => Action::ZoomStep(1.0 / ZOOM_STEP),
            Command::PrevHistory => Action::HistoryStep(-1),
            Command::NextHistory => Action::HistoryStep(1),
            Command::PrevFile => Action::FileStep(-1),
            Command::NextFile => Action::FileStep(1),
            Command::RotateCcw => Action::Rotate(-1),
            Command::RotateCw => Action::Rotate(1),
            Command::Grayscale => Action::ToggleGrayscale,
            Command::OpacityUp => Action::OpacityStep(OPACITY_STEP),
            Command::OpacityDown => Action::OpacityStep(-OPACITY_STEP),
            Command::Grid => Action::CycleGrid,
            Command::ClickThrough => Action::ToggleClickThrough,
            Command::Help => Action::ToggleHelp,
            Command::CloseOverlay => Action::CloseOverlay,
            Command::Quit => Action::Quit,
        }
    }

    /// The command a toolbar action corresponds to (for tooltips).
    pub(crate) fn for_action(action: &Action) -> Option<Command> {
        Command::ALL.into_iter().find(|c| c.action() == *action)
    }
}

const ZOOM_STEP: f32 = 1.25;
const OPACITY_STEP: f32 = 0.1;

/// A key plus exact Ctrl/Alt state. Stored by key name so the settings
/// file doesn't depend on egui's serde feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Binding {
    pub(crate) key: Key,
    pub(crate) ctrl: bool,
    pub(crate) alt: bool,
}

impl Binding {
    pub(crate) const fn new(key: Key, ctrl: bool, alt: bool) -> Self {
        Self { key, ctrl, alt }
    }

    /// Symbol keys that need Shift on common layouts (US `?` and `+`);
    /// for these Shift is ignored instead of rejected.
    fn shift_insensitive(&self) -> bool {
        matches!(self.key, Key::Questionmark | Key::Plus)
    }

    fn matches(&self, key: Key, m: egui::Modifiers) -> bool {
        key == self.key
            && m.ctrl == self.ctrl
            && m.alt == self.alt
            && (!m.shift || self.shift_insensitive())
    }

    /// "Ctrl+Alt+P". Also parseable by `global_hotkey::HotKey::from_str`.
    pub(crate) fn label(&self) -> String {
        let mut s = String::new();
        if self.ctrl {
            s.push_str("Ctrl+");
        }
        if self.alt {
            s.push_str("Alt+");
        }
        s.push_str(self.key.symbol_or_name());
        s
    }
}

#[derive(Serialize, Deserialize)]
struct BindingRepr {
    key: String,
    #[serde(default)]
    ctrl: bool,
    #[serde(default)]
    alt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) command: Command,
    pub(crate) binding: Binding,
}

#[derive(Serialize, Deserialize)]
struct EntryRepr {
    command: Command,
    #[serde(flatten)]
    binding: BindingRepr,
}

/// The user's shortcut table. A command may have several entries
/// (aliases such as V and Ctrl+V for paste).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Keymap {
    pub(crate) entries: Vec<Entry>,
}

const fn e(command: Command, key: Key, ctrl: bool, alt: bool) -> Entry {
    Entry { command, binding: Binding::new(key, ctrl, alt) }
}

static DEFAULTS: &[Entry] = &[
    e(Command::Paste, Key::V, false, false),
    e(Command::Paste, Key::V, true, false),
    e(Command::Pin, Key::T, false, false),
    e(Command::History, Key::H, false, false),
    e(Command::Mirror, Key::M, false, false),
    e(Command::Fit, Key::F, false, false),
    e(Command::ResetZoom, Key::R, false, false),
    e(Command::ZoomIn, Key::Plus, false, false),
    e(Command::ZoomIn, Key::Equals, false, false),
    e(Command::ZoomOut, Key::Minus, false, false),
    e(Command::PrevHistory, Key::ArrowLeft, true, false),
    e(Command::NextHistory, Key::ArrowRight, true, false),
    e(Command::PrevFile, Key::ArrowLeft, false, false),
    e(Command::PrevFile, Key::PageUp, false, false),
    e(Command::NextFile, Key::ArrowRight, false, false),
    e(Command::NextFile, Key::PageDown, false, false),
    e(Command::RotateCcw, Key::Q, false, false),
    e(Command::RotateCw, Key::E, false, false),
    e(Command::RotateCw, Key::R, true, false),
    e(Command::Grayscale, Key::G, false, false),
    e(Command::OpacityUp, Key::ArrowUp, true, false),
    e(Command::OpacityDown, Key::ArrowDown, true, false),
    e(Command::Grid, Key::G, true, false),
    e(Command::ClickThrough, Key::P, true, true),
    e(Command::Help, Key::F1, false, false),
    e(Command::Help, Key::Questionmark, false, false),
    e(Command::CloseOverlay, Key::Escape, false, false),
    e(Command::Quit, Key::W, true, false),
];

impl Default for Keymap {
    fn default() -> Self {
        Self { entries: DEFAULTS.to_vec() }
    }
}

impl Keymap {
    /// Adds the default bindings of any command the saved map lacks (e.g.
    /// commands added in a newer version), so old settings keep working.
    fn merge_missing_defaults(&mut self) {
        for d in DEFAULTS {
            if !self.entries.iter().any(|e| e.command == d.command)
                && self.find(d.binding).is_none()
            {
                self.entries.push(*d);
            }
        }
        // Keep table order stable (grouped by command) for the UI.
        self.entries
            .sort_by_key(|e| Command::ALL.iter().position(|c| *c == e.command));
    }

    /// Index of the entry using `binding`, if any.
    pub(crate) fn find(&self, binding: Binding) -> Option<usize> {
        self.entries.iter().position(|e| e.binding == binding)
    }

    pub(crate) fn global_binding(&self) -> Option<Binding> {
        self.entries
            .iter()
            .find(|e| e.command.is_global())
            .map(|e| e.binding)
    }

    /// All bindings of `command`, joined for display ("V / Ctrl+V").
    pub(crate) fn label(&self, command: Command) -> Option<String> {
        let labels: Vec<String> = self
            .entries
            .iter()
            .filter(|e| e.command == command)
            .map(|e| e.binding.label())
            .collect();
        (!labels.is_empty()).then(|| labels.join(" / "))
    }

    /// Consumes this frame's key presses that match a local (non-global)
    /// binding and returns their actions. Nothing fires while a text field
    /// has focus.
    pub(crate) fn collect(&self, ctx: &egui::Context) -> Vec<Action> {
        if ctx.wants_keyboard_input() {
            return Vec::new();
        }
        ctx.input_mut(|i| {
            let mut out = Vec::new();
            i.events.retain(|ev| {
                let egui::Event::Key { key, pressed: true, repeat, modifiers, .. } = ev else {
                    return true;
                };
                let hit = self.entries.iter().find(|e| {
                    !e.command.is_global()
                        && e.binding.matches(*key, *modifiers)
                        && (!*repeat || e.command.repeats())
                });
                match hit {
                    Some(e) => {
                        out.push(e.command.action());
                        false
                    }
                    None => true,
                }
            });
            out
        })
    }
}

impl Serialize for Keymap {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let repr: Vec<EntryRepr> = self
            .entries
            .iter()
            .map(|e| EntryRepr {
                command: e.command,
                binding: BindingRepr {
                    key: e.binding.key.name().to_string(),
                    ctrl: e.binding.ctrl,
                    alt: e.binding.alt,
                },
            })
            .collect();
        repr.serialize(s)
    }
}

impl<'de> Deserialize<'de> for Keymap {
    /// Tolerant: unknown commands or key names are dropped one by one
    /// instead of failing the whole settings file.
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = Vec::<serde_json::Value>::deserialize(d)?;
        let entries = raw
            .into_iter()
            .filter_map(|v| serde_json::from_value::<EntryRepr>(v).ok())
            .filter_map(|r| {
                Some(Entry {
                    command: r.command,
                    binding: Binding::new(Key::from_name(&r.binding.key)?, r.binding.ctrl, r.binding.alt),
                })
            })
            .collect();
        let mut map = Keymap { entries };
        map.merge_missing_defaults();
        Ok(map)
    }
}

/// Reads one key press for the rebind editor. Returns the pressed binding
/// and whether Shift was held (which the editor rejects).
pub(crate) fn capture(ctx: &egui::Context) -> Option<(Binding, bool)> {
    ctx.input_mut(|i| {
        let mut got = None;
        i.events.retain(|ev| {
            if got.is_some() {
                return true;
            }
            if let egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } = ev {
                got = Some((Binding::new(*key, modifiers.ctrl, modifiers.alt), modifiers.shift));
                return false;
            }
            true
        });
        got
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_have_no_duplicate_bindings() {
        let map = Keymap::default();
        for (i, a) in map.entries.iter().enumerate() {
            for b in &map.entries[i + 1..] {
                assert_ne!(a.binding, b.binding, "{:?} and {:?} share a binding", a.command, b.command);
            }
        }
    }

    #[test]
    fn defaults_cover_every_command() {
        let map = Keymap::default();
        for c in Command::ALL {
            assert!(map.label(c).is_some(), "{c:?} has no default binding");
        }
    }

    #[test]
    fn exact_modifiers() {
        let b = Binding::new(Key::R, false, false);
        let ctrl = egui::Modifiers { ctrl: true, ..Default::default() };
        let shift = egui::Modifiers { shift: true, ..Default::default() };
        assert!(b.matches(Key::R, egui::Modifiers::NONE));
        assert!(!b.matches(Key::R, ctrl), "Ctrl+R must not trigger R");
        assert!(!b.matches(Key::R, shift), "Shift+R must not trigger R");
        let q = Binding::new(Key::Questionmark, false, false);
        assert!(q.matches(Key::Questionmark, shift), "? needs Shift on US layouts");
    }

    #[test]
    fn roundtrip_and_merge_missing() {
        let json = r#"[{"command":"Pin","key":"Y"},{"command":"Bogus","key":"Z"},{"command":"Mirror","key":"NotAKey"}]"#;
        let map: Keymap = serde_json::from_str(json).unwrap();
        assert_eq!(map.label(Command::Pin).as_deref(), Some("Y"));
        assert_eq!(map.label(Command::Mirror).as_deref(), Some("M"));
        let back: Keymap = serde_json::from_str(&serde_json::to_string(&map).unwrap()).unwrap();
        assert_eq!(back, map);
    }

    #[test]
    fn global_label_parses_as_hotkey() {
        let b = Keymap::default().global_binding().unwrap();
        assert_eq!(b.label(), "Ctrl+Alt+P");
        assert!(b.label().parse::<global_hotkey::hotkey::HotKey>().is_ok());
    }
}

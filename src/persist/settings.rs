//! Small persisted user preferences that aren't big enough to deserve their
//! own module (unlike history/geometry/language), including the user's
//! keyboard shortcut table.

use serde::{Deserialize, Serialize};

use super::{Store, load_json, save_json};
use crate::i18n::Language;
use crate::input::keymap::Keymap;

/// Which graphics backend eframe renders with. Chosen at startup (it can't
/// be swapped while running), so changing it requires a restart.
///
/// Counterintuitively, wgpu (DirectX/Vulkan/Metal) is *not* the safer
/// choice for the pinned overlay's transparency: on at least one real
/// machine we tested, the wgpu surface refused to support any
/// `CompositeAlphaMode` with transparency at all (logged a warning and
/// silently fell back to opaque), so the "invisible" areas rendered solid
/// black. Plain OpenGL (glow) worked correctly on that same hardware. This
/// is apparently GPU/driver-dependent, so both are kept as options, with
/// glow as the default since it's the one we've actually confirmed works.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[derive(Default)]
pub(crate) enum RendererBackend {
    /// OpenGL. The default: confirmed to composite the pinned overlay's
    /// transparency correctly, at least on the hardware we've tested.
    #[default]
    Glow,
    /// DirectX/Vulkan/Metal via wgpu. Try this if you want to use less
    /// power on a laptop or need it for another reason, but if the pinned
    /// overlay's "invisible" areas render solid black instead of
    /// see-through, switch back to OpenGL.
    Wgpu,
}


#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    /// Whether holding Alt forces the pinned window fully interactive,
    /// overriding the hover/alpha-based auto click-through.
    pub(crate) alt_override_enabled: bool,
    pub(crate) renderer_backend: RendererBackend,
    pub(crate) keymap: Keymap,
    /// Image opacity, 0.1-1.0 (tracing over another app).
    pub(crate) opacity: f32,
    pub(crate) grid: GridMode,
}

/// Composition overlay drawn over the image (Ctrl+G cycles).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum GridMode {
    #[default]
    Off,
    Thirds,
    Grid4,
    Diagonals,
}

impl GridMode {
    pub(crate) fn next(self) -> Self {
        match self {
            GridMode::Off => GridMode::Thirds,
            GridMode::Thirds => GridMode::Grid4,
            GridMode::Grid4 => GridMode::Diagonals,
            GridMode::Diagonals => GridMode::Off,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            alt_override_enabled: true,
            renderer_backend: RendererBackend::default(),
            keymap: Keymap::default(),
            opacity: 1.0,
            grid: GridMode::Off,
        }
    }
}

const SETTINGS_FILE: &str = "settings.json";
/// The UI language still lives in its own file (as before the refactor),
/// so existing installs keep their choice without any migration.
const LANGUAGE_FILE: &str = "language.json";

pub(crate) fn load_settings(store: &Store) -> Settings {
    let mut s: Settings = load_json(&store.file(SETTINGS_FILE)).unwrap_or_default();
    s.opacity = if s.opacity.is_finite() { s.opacity.clamp(crate::action::MIN_OPACITY, 1.0) } else { 1.0 };
    s
}

pub(crate) fn save_settings(store: &Store, settings: &Settings) {
    save_json(&store.file(SETTINGS_FILE), settings);
}

pub(crate) fn load_language(store: &Store) -> Language {
    load_json(&store.file(LANGUAGE_FILE)).unwrap_or_default()
}

pub(crate) fn save_language(store: &Store, language: Language) {
    save_json(&store.file(LANGUAGE_FILE), &language);
}

/// Relaunches the app (a fresh process) and exits this one. Used after
/// changing settings, like the renderer backend, that only take effect at
/// startup and can't be swapped while eframe is already running.
pub(crate) fn restart_app() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).spawn();
    }
    std::process::exit(0);
}

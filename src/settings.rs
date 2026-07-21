//! Small persisted user preferences that aren't big enough to deserve their
//! own module (unlike history/geometry/language). Grows over time as more
//! toggles show up in the Settings menu; eventually the keybindings
//! themselves should live in something like this too (see the
//! "configurable keybindings" backlog item) instead of being hardcoded
//! `egui::Key` checks.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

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
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum RendererBackend {
    /// OpenGL. The default: confirmed to composite the pinned overlay's
    /// transparency correctly, at least on the hardware we've tested.
    Glow,
    /// DirectX/Vulkan/Metal via wgpu. Try this if you want to use less
    /// power on a laptop or need it for another reason, but if the pinned
    /// overlay's "invisible" areas render solid black instead of
    /// see-through, switch back to OpenGL.
    Wgpu,
}

impl Default for RendererBackend {
    fn default() -> Self {
        RendererBackend::Glow
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    /// Whether holding Alt forces the pinned window fully interactive,
    /// overriding the hover/alpha-based auto click-through.
    pub(crate) alt_override_enabled: bool,
    pub(crate) renderer_backend: RendererBackend,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            alt_override_enabled: true,
            renderer_backend: RendererBackend::default(),
        }
    }
}

fn settings_file(data_dir: &Path) -> PathBuf {
    data_dir.join("settings.json")
}

pub(crate) fn load_settings(data_dir: &Path) -> Settings {
    std::fs::read_to_string(settings_file(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub(crate) fn save_settings(data_dir: &Path, settings: Settings) {
    if let Ok(s) = serde_json::to_string_pretty(&settings) {
        let _ = std::fs::write(settings_file(data_dir), s);
    }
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

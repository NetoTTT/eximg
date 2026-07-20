use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
pub(crate) struct WindowGeometry {
    pub(crate) pos: [f32; 2],
    pub(crate) size: [f32; 2],
}

fn geometry_file(data_dir: &Path) -> PathBuf {
    data_dir.join("window.json")
}

pub(crate) fn load_geometry(data_dir: &Path) -> Option<WindowGeometry> {
    std::fs::read_to_string(geometry_file(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
}

pub(crate) fn save_geometry(data_dir: &Path, geometry: WindowGeometry) {
    if let Ok(s) = serde_json::to_string_pretty(&geometry) {
        let _ = std::fs::write(geometry_file(data_dir), s);
    }
}

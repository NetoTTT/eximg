//! Everything that touches disk: one `Store` owns the data folder, and the
//! submodules each persist one small JSON file inside it.

pub(crate) mod geometry;
pub(crate) mod history;
pub(crate) mod settings;

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

/// The app's data folder (`%APPDATA%/ExImg` on Windows) plus the folder
/// pasted images are saved into.
pub(crate) struct Store {
    pub(crate) data_dir: PathBuf,
    pub(crate) pastes_dir: PathBuf,
}

impl Store {
    pub(crate) fn open() -> Self {
        let data_dir = dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("ExImg");
        let pastes_dir = data_dir.join("pastes");
        let _ = std::fs::create_dir_all(&pastes_dir);
        Self { data_dir, pastes_dir }
    }

    pub(crate) fn file(&self, name: &str) -> PathBuf {
        self.data_dir.join(name)
    }
}

pub(crate) fn load_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
}

pub(crate) fn save_json<T: Serialize + ?Sized>(path: &Path, value: &T) {
    if let Ok(s) = serde_json::to_string_pretty(value) {
        let _ = std::fs::write(path, s);
    }
}

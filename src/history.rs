use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub(crate) const MAX_HISTORY: usize = 100;
pub(crate) const THUMB_SIZE: u32 = 48;

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct HistoryEntry {
    pub(crate) path: PathBuf,
    pub(crate) label: String,
    /// true if the file lives inside our own pasted-images folder and we
    /// therefore own it (and must delete it when it's removed from history).
    pub(crate) owned: bool,
}

fn history_file(data_dir: &Path) -> PathBuf {
    data_dir.join("history.json")
}

pub(crate) fn load_history(data_dir: &Path) -> Vec<HistoryEntry> {
    std::fs::read_to_string(history_file(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub(crate) fn save_history(data_dir: &Path, history: &[HistoryEntry]) {
    if let Ok(s) = serde_json::to_string_pretty(history) {
        let _ = std::fs::write(history_file(data_dir), s);
    }
}

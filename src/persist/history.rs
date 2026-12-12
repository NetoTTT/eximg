use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{Store, load_json, save_json};

pub(crate) const MAX_HISTORY: usize = 100;
pub(crate) const THUMB_SIZE: u32 = 96;
const FILE: &str = "history.json";

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct HistoryEntry {
    pub(crate) path: PathBuf,
    pub(crate) label: String,
    /// true if the file lives inside our own pasted-images folder and we
    /// therefore own it (and must delete it when it's removed from history).
    pub(crate) owned: bool,
}

pub(crate) fn load_history(store: &Store) -> Vec<HistoryEntry> {
    load_json(&store.file(FILE)).unwrap_or_default()
}

pub(crate) fn save_history(store: &Store, history: &[HistoryEntry]) {
    save_json(&store.file(FILE), history);
}

/// Moves/inserts `path` to the top of the history, trimming the oldest
/// entries (and deleting their files if we own them), then saves.
pub(crate) fn add_history_entry(
    store: &Store,
    history: &mut Vec<HistoryEntry>,
    path: PathBuf,
    owned: bool,
) {
    history.retain(|e| e.path != path);
    let label = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned());
    history.insert(0, HistoryEntry { path, label, owned });
    while history.len() > MAX_HISTORY {
        if let Some(removed) = history.pop()
            && removed.owned {
                let _ = std::fs::remove_file(&removed.path);
            }
    }
    save_history(store, history);
}

/// Removes entry `i` (deleting its file if we own it), then saves.
pub(crate) fn remove_history_entry(
    store: &Store,
    history: &mut Vec<HistoryEntry>,
    i: usize,
) -> Option<HistoryEntry> {
    if i >= history.len() {
        return None;
    }
    let entry = history.remove(i);
    if entry.owned {
        let _ = std::fs::remove_file(&entry.path);
    }
    save_history(store, history);
    Some(entry)
}

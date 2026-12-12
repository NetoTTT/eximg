use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::{Store, load_json, save_json};

const FILE: &str = "window.json";
/// How long the window rect must stay unchanged before it's written to
/// disk, so dragging/resizing doesn't write the file every frame.
const DEBOUNCE: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq)]
pub(crate) struct WindowGeometry {
    pub(crate) pos: [f32; 2],
    pub(crate) size: [f32; 2],
}

pub(crate) fn load_geometry(store: &Store) -> Option<WindowGeometry> {
    load_json(&store.file(FILE))
}

fn save_geometry(store: &Store, geometry: WindowGeometry) {
    save_json(&store.file(FILE), &geometry);
}

/// Debounced writer for the window geometry.
#[derive(Default)]
pub(crate) struct GeometrySaver {
    saved: Option<WindowGeometry>,
    pending: Option<(WindowGeometry, Instant)>,
}

impl GeometrySaver {
    /// Feed the current rect every frame; it's saved once it has been
    /// stable for `DEBOUNCE`.
    pub(crate) fn observe(&mut self, store: &Store, geometry: WindowGeometry, now: Instant) {
        if self.saved == Some(geometry) {
            self.pending = None;
            return;
        }
        match self.pending {
            Some((g, since)) if g == geometry => {
                if now.duration_since(since) >= DEBOUNCE {
                    save_geometry(store, geometry);
                    self.saved = Some(geometry);
                    self.pending = None;
                }
            }
            _ => self.pending = Some((geometry, now)),
        }
    }

    /// Writes any not-yet-saved rect immediately (on exit).
    pub(crate) fn flush(&mut self, store: &Store) {
        if let Some((g, _)) = self.pending.take() {
            save_geometry(store, g);
            self.saved = Some(g);
        }
    }
}

//! App state that the UI reads and `action::dispatch` mutates.

pub(crate) mod folder;
pub(crate) mod image;
pub(crate) mod view;

use std::path::PathBuf;

use eframe::egui;

use crate::i18n::Language;
use crate::input::keymap::Binding;
use crate::persist::history::HistoryEntry;
use crate::persist::settings::{RendererBackend, Settings};

pub(crate) use self::image::LoadedImage;

pub(crate) struct AppState {
    pub(crate) image: Option<LoadedImage>,
    pub(crate) current_path: Option<PathBuf>,
    pub(crate) history: Vec<HistoryEntry>,
    pub(crate) status: Option<String>,
    /// Window resize to apply at the end of this frame.
    pub(crate) pending_resize: Option<egui::Vec2>,
    /// Set after loading an image without resizing the window (history,
    /// paste, drop), so we can offer a one-click "open at original size".
    pub(crate) original_size_offer: Option<egui::Vec2>,
    pub(crate) always_on_top: bool,
    pub(crate) show_history: bool,
    /// True while the window is forced to ignore the mouse entirely.
    pub(crate) click_through: bool,
    /// Horizontal-flip the displayed image (a classic trick for spotting
    /// proportion/anatomy mistakes in a drawing).
    pub(crate) mirrored: bool,
    /// Quarter turns clockwise (0-3). Reset when a new image loads.
    pub(crate) rotation: u8,
    /// Show the image in grayscale (value check).
    pub(crate) grayscale: bool,
    /// The images next to the current one (its folder, or a dropped set).
    pub(crate) folder: folder::FolderList,
    /// A background decode started by folder navigation.
    pub(crate) pending_load: Option<image::PendingLoad>,
    pub(crate) show_help: bool,
    pub(crate) show_shortcuts: bool,
    pub(crate) rebind: RebindState,
    pub(crate) language: Language,
    pub(crate) settings: Settings,
    /// The renderer backend this running process actually launched with,
    /// so we can tell when a Settings change to it is pending a restart.
    pub(crate) launched_with_backend: RendererBackend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RebindHint {
    ShiftRejected,
    GlobalNeedsModifier,
}

/// The shortcut editor's in-progress rebind.
#[derive(Default)]
pub(crate) struct RebindState {
    /// Keymap entry waiting for its new key.
    pub(crate) capturing: Option<usize>,
    /// (entry, wanted binding, entry already using it), awaiting a swap.
    pub(crate) conflict: Option<(usize, Binding, usize)>,
    pub(crate) hint: Option<RebindHint>,
}

impl RebindState {
    pub(crate) fn is_busy(&self) -> bool {
        self.capturing.is_some() || self.conflict.is_some() || self.hint.is_some()
    }
}

impl AppState {
    pub(crate) fn new(
        history: Vec<HistoryEntry>,
        language: Language,
        settings: Settings,
        current_path: Option<PathBuf>,
    ) -> Self {
        Self {
            image: None,
            current_path,
            history,
            status: None,
            pending_resize: None,
            original_size_offer: None,
            always_on_top: false,
            show_history: false,
            click_through: false,
            mirrored: false,
            rotation: 0,
            grayscale: false,
            folder: folder::FolderList::default(),
            pending_load: None,
            show_help: false,
            show_shortcuts: false,
            rebind: RebindState::default(),
            language,
            launched_with_backend: settings.renderer_backend,
            settings,
        }
    }

    /// The image size as displayed (width/height swapped when rotated a
    /// quarter turn).
    pub(crate) fn display_size(&self) -> Option<egui::Vec2> {
        let size = self.image.as_ref()?.size;
        Some(if self.rotation % 2 == 1 { egui::vec2(size.y, size.x) } else { size })
    }

    pub(crate) fn tr(&self) -> crate::i18n::Tr {
        crate::i18n::tr(self.language)
    }
}

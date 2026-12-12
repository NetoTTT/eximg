//! OS integration: the global hotkey, and the pinned window's automatic
//! click-through (Win32 only; no-op stubs elsewhere).

pub(crate) mod hotkeys;
#[cfg(windows)]
mod windows;

use eframe::egui;

use crate::action::Action;

pub(crate) struct Platform {
    hotkeys: hotkeys::Hotkeys,
    /// Tracks the last `MousePassthrough` state we sent, so we only send
    /// the viewport command when it actually changes.
    passthrough_active: bool,
}

/// Inputs `apply_click_through` needs from the app state.
#[derive(Clone, Copy)]
pub(crate) struct ClickThroughInputs {
    pub(crate) pinned: bool,
    pub(crate) forced: bool,
    pub(crate) alt_override_enabled: bool,
}

impl Platform {
    pub(crate) fn new() -> Self {
        Self { hotkeys: hotkeys::Hotkeys::new(), passthrough_active: false }
    }

    /// (Re)registers the global click-through hotkey; false if the OS
    /// refused it.
    pub(crate) fn set_global_hotkey(&mut self, binding: Option<crate::input::keymap::Binding>) -> bool {
        self.hotkeys.set(binding)
    }

    pub(crate) fn poll_hotkey(&self) -> Vec<Action> {
        self.hotkeys.poll()
    }

    /// Called once per frame with whether the cursor is currently over a
    /// non-transparent pixel of the image (`None` if unknown yet), so it
    /// can toggle `MousePassthrough` accordingly: interactive over the
    /// image, click-through everywhere else while pinned. Only sends the
    /// viewport command when the desired state actually changes.
    pub(crate) fn apply_click_through(
        &mut self,
        ctx: &egui::Context,
        inputs: ClickThroughInputs,
        hovering_image: Option<bool>,
    ) {
        if !cfg!(windows) {
            return;
        }
        if !inputs.pinned {
            if self.passthrough_active {
                ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
                self.passthrough_active = false;
            }
            return;
        }
        if inputs.forced {
            // The manual override forces click-through everywhere.
            self.set_passthrough(ctx, true);
            return;
        }
        // Holding Alt forces the whole window interactive, regardless of
        // hover/alpha, matching PureRef's "hold Alt to interact with
        // everything" convention. Queried straight from the OS, not egui's
        // modifiers: once click-through is active the window isn't
        // focused, so it never receives the key event.
        if inputs.alt_override_enabled && alt_is_held() {
            self.set_passthrough(ctx, false);
            return;
        }
        let want_passthrough = !hovering_image.unwrap_or(true);
        self.set_passthrough(ctx, want_passthrough);
    }

    fn set_passthrough(&mut self, ctx: &egui::Context, passthrough: bool) {
        if passthrough != self.passthrough_active {
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(passthrough));
            self.passthrough_active = passthrough;
        }
    }
}

#[cfg(windows)]
pub(crate) use windows::{alt_is_held, cursor_hits_image};

#[cfg(not(windows))]
pub(crate) fn alt_is_held() -> bool {
    false
}

#[cfg(not(windows))]
pub(crate) fn cursor_hits_image(
    _frame: &eframe::Frame,
    _rect_phys: egui::Rect,
    _rgba: &image::RgbaImage,
    _mirrored: bool,
    _rotation: u8,
) -> Option<bool> {
    None
}

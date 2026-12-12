//! Zoom/pan of the displayed image. Pure logic (no egui::Context), so it's
//! unit-testable.

use eframe::egui::{Pos2, Vec2};

/// Maps a point given relative to the *displayed* (rotated) image,
/// (u, v) in 0..1, back to relative coordinates in the unrotated texture.
/// `rotation` is quarter turns clockwise.
pub(crate) fn unrotate(u: f32, v: f32, rotation: u8) -> (f32, f32) {
    match rotation % 4 {
        1 => (v, 1.0 - u),
        2 => (1.0 - u, 1.0 - v),
        3 => (1.0 - v, u),
        _ => (u, v),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ZoomAction {
    Reset,
    Fit,
}

pub(crate) struct ViewState {
    pub(crate) zoom: f32,
    pub(crate) pan: Vec2,
    /// Which of R/F was last applied without the user touching zoom/pan
    /// afterwards, so pressing the same one again toggles back to whatever
    /// view was active before it, instead of just re-applying itself.
    last_zoom_action: Option<ZoomAction>,
    zoom_before_action: (f32, Vec2),
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
            last_zoom_action: None,
            zoom_before_action: (1.0, Vec2::ZERO),
        }
    }
}

impl ViewState {
    /// Back to 100%, centered (used when a new image is loaded).
    pub(crate) fn reset_for_new_image(&mut self) {
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
        self.forget_toggle();
    }

    /// F: fit `image_size` into `avail`, or toggle back if F was the last
    /// thing applied. No-op without an image (`None`).
    pub(crate) fn fit(&mut self, image_size: Option<Vec2>, avail: Vec2) {
        if self.last_zoom_action == Some(ZoomAction::Fit) {
            self.restore();
            return;
        }
        if let Some(size) = image_size {
            let scale = (avail.x / size.x).min(avail.y / size.y);
            self.zoom_before_action = (self.zoom, self.pan);
            self.zoom = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
            self.pan = Vec2::ZERO;
            self.last_zoom_action = Some(ZoomAction::Fit);
        }
    }

    /// R: 100%, or toggle back if R was the last thing applied.
    pub(crate) fn reset(&mut self) {
        if self.last_zoom_action == Some(ZoomAction::Reset) {
            self.restore();
            return;
        }
        self.zoom_before_action = (self.zoom, self.pan);
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
        self.last_zoom_action = Some(ZoomAction::Reset);
    }

    fn restore(&mut self) {
        (self.zoom, self.pan) = self.zoom_before_action;
        self.last_zoom_action = None;
    }

    /// Call whenever the user manually changes zoom/pan (scroll, drag),
    /// so a later R/F press starts a fresh toggle instead of "restoring"
    /// to a now-stale pre-R/F view.
    pub(crate) fn forget_toggle(&mut self) {
        self.last_zoom_action = None;
    }

    /// Scroll-wheel zoom keeping the point under `pointer` stationary.
    /// `view_center` is the center of the viewer area (before panning).
    pub(crate) fn zoom_at(&mut self, view_center: Pos2, pointer: Pos2, scroll: f32) {
        let old_zoom = self.zoom;
        let factor = (1.0 + scroll * 0.0015).clamp(0.5, 1.5);
        let new_zoom = (old_zoom * factor).clamp(0.02, 40.0);
        let center = view_center + self.pan;
        let pointer_offset = pointer - center;
        let scale_ratio = new_zoom / old_zoom;
        self.pan += pointer_offset - pointer_offset * scale_ratio;
        self.zoom = new_zoom;
        self.forget_toggle();
    }

    /// Keyboard zoom: multiply by `factor` around the viewer centre.
    pub(crate) fn zoom_by(&mut self, factor: f32) {
        let new_zoom = (self.zoom * factor).clamp(0.02, 40.0);
        self.pan *= new_zoom / self.zoom;
        self.zoom = new_zoom;
        self.forget_toggle();
    }

    pub(crate) fn pan_by(&mut self, delta: Vec2) {
        self.pan += delta;
        self.forget_toggle();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unrotate_corners() {
        // Clockwise quarter turn: the texture's top-left ends up top-right.
        assert_eq!(unrotate(1.0, 0.0, 1), (0.0, 0.0));
        assert_eq!(unrotate(0.0, 0.0, 3), (1.0, 0.0));
        assert_eq!(unrotate(1.0, 1.0, 2), (0.0, 0.0));
        assert_eq!(unrotate(0.25, 0.5, 0), (0.25, 0.5));
    }
    use eframe::egui::{pos2, vec2};

    #[test]
    fn reset_toggles_back() {
        let mut v = ViewState { zoom: 2.0, pan: vec2(5.0, 6.0), ..Default::default() };
        v.reset();
        assert_eq!((v.zoom, v.pan), (1.0, Vec2::ZERO));
        v.reset();
        assert_eq!((v.zoom, v.pan), (2.0, vec2(5.0, 6.0)));
    }

    #[test]
    fn fit_toggles_back_and_manual_change_forgets() {
        let mut v = ViewState::default();
        v.fit(Some(vec2(200.0, 100.0)), vec2(100.0, 100.0));
        assert_eq!(v.zoom, 0.5);
        v.fit(Some(vec2(200.0, 100.0)), vec2(100.0, 100.0));
        assert_eq!(v.zoom, 1.0);

        v.fit(Some(vec2(200.0, 100.0)), vec2(100.0, 100.0));
        v.pan_by(vec2(1.0, 0.0));
        v.fit(Some(vec2(200.0, 100.0)), vec2(100.0, 100.0));
        assert_eq!(v.zoom, 0.5, "after a manual pan, F re-fits instead of restoring");
    }

    #[test]
    fn fit_without_image_is_noop() {
        let mut v = ViewState::default();
        v.fit(None, vec2(100.0, 100.0));
        assert_eq!(v.zoom, 1.0);
        v.reset();
        v.reset();
        assert_eq!(v.zoom, 1.0);
    }

    #[test]
    fn zoom_keeps_pointer_anchored() {
        let mut v = ViewState::default();
        let center = pos2(100.0, 100.0);
        let pointer = pos2(150.0, 120.0);
        // Image-space point under the pointer before zooming.
        let before = (pointer - (center + v.pan)) / v.zoom;
        v.zoom_at(center, pointer, 200.0);
        assert!(v.zoom > 1.0);
        let after = (pointer - (center + v.pan)) / v.zoom;
        assert!((before - after).length() < 1e-3);
    }
}

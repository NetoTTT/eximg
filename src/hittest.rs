//! Smart hover for the pinned overlay window.
//!
//! Instead of hooking the window's native message procedure (tried once,
//! reverted: it fought with egui's GPU-composited transparent window and
//! made things janky), this just polls the OS cursor position once per
//! frame with the same plain Win32 calls a lot of apps use for this
//! (`GetCursorPos` + `ScreenToClient`) and feeds the result into the
//! already-working `ViewportCommand::MousePassthrough` toggle: interactive
//! while the cursor is over the image, click-through everywhere else.

use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

fn hwnd_from_frame(frame: &eframe::Frame) -> Option<HWND> {
    let handle = frame.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut core::ffi::c_void)),
        _ => None,
    }
}

/// Returns whether the OS cursor is currently within `rect_phys` (given in
/// physical-pixel client coordinates), or `None` if that can't be
/// determined yet (no window handle, or the Win32 calls failed).
pub(crate) fn cursor_in_rect(frame: &eframe::Frame, rect_phys: egui::Rect) -> Option<bool> {
    let hwnd = hwnd_from_frame(frame)?;
    let mut pt = POINT::default();
    unsafe {
        GetCursorPos(&mut pt).ok()?;
        if !ScreenToClient(hwnd, &mut pt).as_bool() {
            return None;
        }
    }
    let x = pt.x as f32;
    let y = pt.y as f32;
    Some(x >= rect_phys.min.x && x < rect_phys.max.x && y >= rect_phys.min.y && y < rect_phys.max.y)
}

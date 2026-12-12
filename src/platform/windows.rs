//! Smart hover for the pinned overlay window.
//!
//! Every frame, plain Win32 calls (`GetCursorPos` + `ScreenToClient`) find
//! out whether the cursor is over a non-transparent pixel of the image.
//! That result drives `ViewportCommand::MousePassthrough`: interactive
//! while the cursor is over the image, click-through everywhere else.
//!
//! (A window-procedure hook answering `WM_NCHITTEST` directly was tried as
//! an alternative, to avoid touching the native `WS_EX_TRANSPARENT` style
//! at all. It turned out Windows only honors per-pixel hit-test answers
//! like that when the style is *not* set, and ignores them entirely once
//! it is - so there's no way to get selective click-through without
//! toggling the style dynamically anyway. `MousePassthrough` already does
//! exactly that, so we just use it directly.)

use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_MENU};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

fn hwnd_from_frame(frame: &eframe::Frame) -> Option<HWND> {
    let handle = frame.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut core::ffi::c_void)),
        _ => None,
    }
}

/// Whether Alt is physically held down right now, queried directly from
/// the OS (`GetAsyncKeyState`) rather than egui's own modifier state.
/// This matters because once the window is click-through/unfocused, it
/// stops receiving keyboard input entirely, so egui's `Modifiers` would
/// never see the Alt press while drawing in another (focused) app.
pub(crate) fn alt_is_held() -> bool {
    // The high bit is set when the key is currently down.
    (unsafe { GetAsyncKeyState(VK_MENU.0 as i32) } as u16 & 0x8000) != 0
}

const ALPHA_THRESHOLD: u8 = 10;

/// Returns whether the OS cursor is currently over a non-transparent pixel
/// of the image within `rect_phys` (its on-screen, rotated bounding rect, in physical-pixel
/// client coordinates), or `None` if that can't be determined yet (no
/// window handle, or the Win32 calls failed).
///
/// Checking the source pixel's alpha (not just the bounding rect) means
/// holes in a PNG reference let clicks fall through too, not just the area
/// strictly outside the image's rectangle.
pub(crate) fn cursor_hits_image(
    frame: &eframe::Frame,
    rect_phys: egui::Rect,
    rgba: &image::RgbaImage,
    mirrored: bool,
    rotation: u8,
) -> Option<bool> {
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
    if x < rect_phys.min.x || x >= rect_phys.max.x || y < rect_phys.min.y || y >= rect_phys.max.y {
        return Some(false);
    }

    let (rel_x, rel_y) = crate::state::view::unrotate(
        (x - rect_phys.min.x) / rect_phys.width(),
        (y - rect_phys.min.y) / rect_phys.height(),
        rotation,
    );
    let w = rgba.width() as i32;
    let h = rgba.height() as i32;
    let mut sx = (rel_x * w as f32).floor() as i32;
    let sy = ((rel_y * h as f32).floor() as i32).clamp(0, h - 1);
    sx = sx.clamp(0, w - 1);
    if mirrored {
        sx = w - 1 - sx;
    }
    let alpha = rgba.get_pixel(sx as u32, sy as u32).0[3];
    Some(alpha > ALPHA_THRESHOLD)
}

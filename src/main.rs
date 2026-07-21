#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod geometry;
mod history;
#[cfg(windows)]
mod hittest;
mod hotkeys;
mod i18n;
mod settings;
mod ui;

use std::path::PathBuf;

use eframe::egui;

use app::{ExImgApp, MIN_SIZE};
use geometry::load_geometry;
use settings::{load_settings, RendererBackend};

fn main() -> eframe::Result<()> {
    let initial_path = std::env::args().nth(1).map(PathBuf::from);

    let data_dir = dirs::data_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("ExImg");
    let saved_geometry = load_geometry(&data_dir);
    let renderer_backend = load_settings(&data_dir).renderer_backend;

    let icon = {
        const ICON_BYTES: &[u8] = include_bytes!("../assets/icon_256.png");
        image::load_from_memory(ICON_BYTES).ok().map(|img| {
            let img = img.to_rgba8();
            let (width, height) = (img.width(), img.height());
            egui::IconData {
                rgba: img.into_raw(),
                width,
                height,
            }
        })
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_min_inner_size([MIN_SIZE, MIN_SIZE])
        .with_drag_and_drop(true)
        .with_resizable(true)
        .with_transparent(true)
        .with_title("ExImg");
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    if let Some(geom) = saved_geometry {
        viewport = viewport
            .with_inner_size(geom.size)
            .with_position(geom.pos);
    } else {
        viewport = viewport.with_inner_size([640.0, 480.0]);
    }

    let options = eframe::NativeOptions {
        viewport,
        // glow (OpenGL) is lighter, but doesn't composite per-pixel window
        // transparency correctly on Windows: the pinned overlay's
        // "invisible" areas render solid black instead of see-through.
        // wgpu (DirectX/Vulkan/Metal) integrates properly with the
        // desktop compositor. User-selectable in Settings; takes effect on
        // next launch since the backend can't be swapped while running.
        renderer: match renderer_backend {
            RendererBackend::Wgpu => eframe::Renderer::Wgpu,
            RendererBackend::Glow => eframe::Renderer::Glow,
        },
        ..Default::default()
    };

    eframe::run_native(
        "ExImg",
        options,
        Box::new(move |cc| {
            let mut app = ExImgApp::new(initial_path.clone());
            if let Some(path) = &initial_path {
                let monitor_size = cc.egui_ctx.input(|i| i.viewport().monitor_size);
                app.load_from_path(&cc.egui_ctx, path, monitor_size, true);
            }
            Ok(Box::new(app))
        }),
    )
}

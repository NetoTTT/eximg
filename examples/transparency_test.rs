// Minimal eframe transparency test, independent of any ExImg logic.
// Run with: cargo run --example transparency_test
//
// This mirrors ExImg's actual pattern: the window is created transparent
// (with_transparent(true)) but *decorated and opaque-looking*, and only
// switches to borderless + see-through at runtime (press T), exactly like
// ExImg's pin (T) does. If this reproduces the black background, the bug
// is in that runtime toggle, not in ExImg's app-specific code.
use eframe::egui;

struct TestApp {
    pinned: bool,
    texture: Option<egui::TextureHandle>,
    show_second_window: bool,
}

impl eframe::App for TestApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if self.pinned {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            egui::Color32::from_gray(30).to_normalized_gamma_f32()
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::T)) {
            self.pinned = !self.pinned;
            let level = if self.pinned {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!self.pinned));
        }

        if self.texture.is_none() {
            let bytes = include_bytes!("../assets/icon_source.png");
            if let Ok(img) = image::load_from_memory(bytes) {
                let rgba = img.to_rgba8();
                let (w, h) = (rgba.width() as usize, rgba.height() as usize);
                let color_image = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba.as_raw());
                self.texture =
                    Some(ctx.load_texture("test_img", color_image, egui::TextureOptions::LINEAR));
            }
        }

        if !self.pinned {
            egui::TopBottomPanel::top("toolbar")
                .exact_height(28.0)
                .show(ctx, |ui| {
                    ui.label("Toolbar (hidden while pinned, just like ExImg)");
                    if ui.button("Open second window (H)").clicked() {
                        self.show_second_window = true;
                    }
                });
        }
        if ctx.input(|i| i.key_pressed(egui::Key::H)) {
            self.show_second_window = !self.show_second_window;
        }
        if self.show_second_window {
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("second_window"),
                egui::ViewportBuilder::default()
                    .with_title("Second window (like ExImg's history)")
                    .with_inner_size([250.0, 300.0]),
                |ctx, _class| {
                    if ctx.input(|i| i.viewport().close_requested()) {
                        self.show_second_window = false;
                    }
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.label("Second native viewport, like ExImg's history window.");
                    });
                },
            );
        }

        let fill = if self.pinned {
            egui::Color32::TRANSPARENT
        } else {
            egui::Color32::from_gray(30)
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(fill))
            .show(ctx, |ui| {
                if let Some(tex) = &self.texture {
                    let rect = egui::Rect::from_center_size(
                        ui.available_rect_before_wrap().center(),
                        egui::vec2(160.0, 160.0),
                    );
                    egui::Image::new(tex).paint_at(ui, rect);
                }
                ui.centered_and_justified(|ui| {
                    ui.label("Press T to pin/unpin. Pinned + see-through around the image = OK.");
                });
            });
    }
}

fn main() -> eframe::Result<()> {
    let icon = {
        let bytes = include_bytes!("../assets/icon_256.png");
        image::load_from_memory(bytes).ok().map(|img| {
            let img = img.to_rgba8();
            let (width, height) = (img.width(), img.height());
            egui::IconData {
                rgba: img.into_raw(),
                width,
                height,
            }
        })
    };

    // Same saved position/size ExImg is currently using, restored the same
    // way (with_inner_size + with_position at creation).
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([441.0, 457.0])
        .with_position([413.0, 276.0])
        .with_transparent(true)
        .with_title("Transparency test");
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "transparency_test",
        options,
        Box::new(|_cc| {
            Ok(Box::new(TestApp {
                pinned: false,
                texture: None,
                show_second_window: false,
            }))
        }),
    )
}

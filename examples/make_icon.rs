// One-off helper to turn assets/icon_source.png into assets/icon.ico
// (multi-resolution, with a near-white background made transparent).
// Run with: cargo run --example make_icon
use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::imageops::FilterType;
use image::GenericImageView;

fn main() {
    let src = image::open("assets/icon_source.png")
        .expect("assets/icon_source.png not found")
        .to_rgba8();

    // Make near-white pixels transparent so the icon doesn't show a big
    // white square on the taskbar/title bar.
    let mut cleaned = src.clone();
    for px in cleaned.pixels_mut() {
        let [r, g, b, _] = px.0;
        if r > 235 && g > 235 && b > 235 {
            px.0[3] = 0;
        }
    }
    let cleaned_dyn = image::DynamicImage::ImageRgba8(cleaned);

    let sizes = [16u32, 32, 48, 64, 128, 256];
    let mut frames = Vec::new();
    for &size in &sizes {
        let resized = cleaned_dyn.resize_exact(size, size, FilterType::Lanczos3);
        let (w, h) = resized.dimensions();
        let rgba = resized.to_rgba8();
        let frame = IcoFrame::as_png(rgba.as_raw(), w, h, image::ExtendedColorType::Rgba8)
            .expect("failed to build ico frame");
        frames.push(frame);
    }

    let out = std::fs::File::create("assets/icon.ico").expect("create icon.ico");
    IcoEncoder::new(out)
        .encode_images(&frames)
        .expect("failed to encode icon.ico");

    // Also keep a plain 256x256 RGBA PNG around to embed at runtime for the
    // window/taskbar icon (egui wants raw RGBA, not an .ico container).
    cleaned_dyn
        .resize_exact(256, 256, FilterType::Lanczos3)
        .save("assets/icon_256.png")
        .expect("write icon_256.png");

    println!("wrote assets/icon.ico and assets/icon_256.png");
}

//! Cache of small preview textures for the history window.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use eframe::egui;

use crate::persist::history::THUMB_SIZE;

#[derive(Default)]
pub(crate) struct Thumbnails {
    cache: HashMap<PathBuf, Option<egui::TextureHandle>>,
}

impl Thumbnails {
    /// Decoding happens once per path and is cached forever after that,
    /// including failures (so a broken file isn't retried every frame).
    pub(crate) fn get_or_load(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
    ) -> Option<egui::TextureHandle> {
        if let Some(cached) = self.cache.get(path) {
            return cached.clone();
        }
        let texture = image::open(path).ok().map(|img| {
            let thumb = img.thumbnail(THUMB_SIZE, THUMB_SIZE).to_rgba8();
            let (w, h) = (thumb.width() as usize, thumb.height() as usize);
            let color_image = egui::ColorImage::from_rgba_unmultiplied([w, h], thumb.as_raw());
            ctx.load_texture(
                format!("thumb:{}", path.display()),
                color_image,
                egui::TextureOptions::LINEAR,
            )
        });
        self.cache.insert(path.to_path_buf(), texture.clone());
        texture
    }

    pub(crate) fn forget(&mut self, path: &Path) {
        self.cache.remove(path);
    }
}

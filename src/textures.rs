use eframe::egui::{self, TextureHandle, TextureId};
use std::collections::HashMap;

#[derive(Default)]
pub struct PlanetTextures {
    loaded: HashMap<String, TextureHandle>,
}
impl PlanetTextures {
    pub fn get(&mut self, ctx: &egui::Context, name: &str) -> Option<TextureId> {
        let (key, bytes): (&str, &[u8]) = match name {
            "太阳" => ("sun", include_bytes!("../assets/textures/sun.png")),
            "水星" => ("mercury", include_bytes!("../assets/textures/mercury.png")),
            "金星" => ("venus", include_bytes!("../assets/textures/venus.png")),
            "地球" => ("earth", include_bytes!("../assets/textures/earth.png")),
            "火星" => ("mars", include_bytes!("../assets/textures/mars.png")),
            "木星" => ("jupiter", include_bytes!("../assets/textures/jupiter.png")),
            "土星" => ("saturn", include_bytes!("../assets/textures/saturn.png")),
            "天王星" => ("uranus", include_bytes!("../assets/textures/uranus.png")),
            "海王星" => ("neptune", include_bytes!("../assets/textures/neptune.png")),
            "月球" => ("moon", include_bytes!("../assets/textures/moon.png")),
            _ => return None,
        };
        if !self.loaded.contains_key(key) {
            let image = image::load_from_memory(bytes).ok()?.to_rgba8();
            let color = egui::ColorImage::from_rgba_unmultiplied(
                [image.width() as usize, image.height() as usize],
                image.as_raw(),
            );
            self.loaded.insert(
                key.into(),
                ctx.load_texture(key, color, egui::TextureOptions::LINEAR),
            );
        }
        Some(self.loaded[key].id())
    }
}

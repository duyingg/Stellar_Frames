use eframe::egui;

pub fn icon(size: u32) -> egui::IconData {
    let pixels = image::load_from_memory(include_bytes!("../assets/branding/app.png"))
        .expect("embedded application icon")
        .resize_exact(size, size, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    egui::IconData {
        width: pixels.width(),
        height: pixels.height(),
        rgba: pixels.into_raw(),
    }
}

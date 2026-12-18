mod app;
mod domain;
mod services;
mod ui;

use app::TahucchiDashboardApp;
use eframe::egui;

// --- DESKTOP ENTRYPOINT ---
fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Tahu")
        .with_inner_size([1140.0, 740.0])
        .with_min_inner_size([880.0, 560.0]);
    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Tahu",
        native_options,
        Box::new(|cc| Ok(Box::new(TahucchiDashboardApp::new(cc)))),
    )
}

/// Decodes the bundled app icon PNG into a 256x256 RGBA payload for the runtime window and dock.
fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/app_icon.png");
    let decoded = image::load_from_memory(bytes).ok()?;
    let resized = decoded.resize_exact(256, 256, image::imageops::FilterType::Triangle);
    let rgba = resized.to_rgba8();
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width: 256,
        height: 256,
    })
}

#[cfg(test)]
mod tests {
    use super::load_app_icon;

    #[test]
    fn app_icon_decodes_to_256_rgba() {
        let icon = load_app_icon().expect("bundled app_icon.png should decode cleanly");
        assert_eq!(icon.width, 256);
        assert_eq!(icon.height, 256);
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
    }
}

// --- FILE PURPOSE ---
// Thin entrypoint for the Tahu desktop app.
// Sets up the window size, title, runtime icon, and hands control over to eframe.

mod app;
mod domain;
mod services;
mod ui;

use app::TahucchiDashboardApp;
use eframe::egui;

// --- DESKTOP ENTRYPOINT ---
fn main() -> eframe::Result<()> {
    // Configure the main window title, starting size, and minimum resize bounds
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Tahu")
        .with_inner_size([1140.0, 740.0])
        .with_min_inner_size([880.0, 560.0]);
    // Attach the bundled Tahu icon if it decoded cleanly
    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    // Start the native GUI event loop and build our main app state
    eframe::run_native(
        "Tahu",
        native_options,
        Box::new(|cc| Ok(Box::new(TahucchiDashboardApp::new(cc)))),
    )
}

/// Decodes the bundled app icon PNG into a 256x256 RGBA payload for the runtime window and dock.
fn load_app_icon() -> Option<egui::IconData> {
    // Embed the PNG bytes right inside the binary so no external file is needed at runtime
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

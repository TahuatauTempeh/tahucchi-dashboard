// --- FILE PURPOSE ---
// Thin entrypoint for the Tahu desktop app.
// Sets up the window size, title, runtime icon, and hands control over to eframe.

mod app;
mod domain;
mod services;
mod ui;

use app::TahucchiDashboardApp;
use eframe::egui;

/* ---------- ENTRYPOINT ---------- */

// main() -> eframe::Result<()>
// └── sets up the desktop window (title, size, icon) and starts the eframe loop
fn main() -> eframe::Result<()> {
    // build the starting window properties
    let mut viewport = egui::ViewportBuilder::default()
        // title shown in the window bar
        .with_title("Tahu")
        // default width and height when opened
        .with_inner_size([1140.0, 740.0])
        // prevent shrinking so small that layouts clip
        .with_min_inner_size([880.0, 560.0]);
    // attach the bundled icon if it decoded fine
    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    // pack the viewport into eframe's native options struct
    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    // launch the app and construct TahucchiDashboardApp once the window is ready
    eframe::run_native(
        "Tahu",
        native_options,
        Box::new(|cc| Ok(Box::new(TahucchiDashboardApp::new(cc)))),
    )
}

/* ---------- APP ICON ---------- */

// load_app_icon() -> Option<egui::IconData>
// └── decodes the embedded app_icon.png and resizes it to 256x256 rgba pixels
// └── returns None if the bytes somehow fail to decode
fn load_app_icon() -> Option<egui::IconData> {
    // bake the png bytes right into the exe so we don't depend on external files
    let bytes = include_bytes!("../assets/app_icon.png");
    // decode png bytes into an image
    let decoded = image::load_from_memory(bytes).ok()?;
    // resize cleanly to 256x256 for dock / taskbar sharpness
    let resized = decoded.resize_exact(256, 256, image::imageops::FilterType::Triangle);
    // convert to raw rgba bytes (4 bytes per pixel)
    let rgba = resized.to_rgba8();
    // wrap it into egui's IconData format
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

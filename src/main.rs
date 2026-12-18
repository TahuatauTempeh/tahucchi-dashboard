mod app;
mod domain;
mod services;
mod ui;

use app::TahucchiDashboardApp;
use eframe::egui;

// --- DESKTOP ENTRYPOINT ---
fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Tahu")
            .with_inner_size([1140.0, 740.0])
            .with_min_inner_size([880.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Tahu",
        native_options,
        Box::new(|cc| Ok(Box::new(TahucchiDashboardApp::new(cc)))),
    )
}

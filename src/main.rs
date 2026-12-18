mod app;
mod config;
mod db;
mod runner;
mod theme;

use app::TahucchiDashboardApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Tahucchi Dashboard")
            .with_inner_size([1140.0, 740.0])
            .with_min_inner_size([880.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Tahucchi Dashboard",
        native_options,
        Box::new(|cc| Ok(Box::new(TahucchiDashboardApp::new(cc)))),
    )
}

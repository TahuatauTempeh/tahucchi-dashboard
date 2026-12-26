// allow camelCase function names and lowercase constants to match project style
#![allow(non_snake_case, non_upper_case_globals)]

// module declarations
mod app;
mod app_icon;
mod domain;
mod services;
mod ui;

// imports for the root application struct, icon helper, and egui viewport builder
use app::TahucchiDashboardApp;
use app_icon::loadAppIcon;
use eframe::egui;

// desktop entrypoint

// fn main() -> eframe::Result<()>
// └── configures the native window title, size, and icon, then starts the eframe event loop
fn main() -> eframe::Result<()> {
    // build the starting window properties
    let mut viewport_builder = egui::ViewportBuilder::default()
        // set the title shown in the window bar
        .with_title("Tahu")
        // set the initial window width and height
        .with_inner_size([1140.0, 740.0])
        // keep the window large enough that ui layouts never collapse
        .with_min_inner_size([880.0, 560.0]);

    // attach the bundled tahu icon when decoding succeeds
    if let Some(window_icon) = loadAppIcon() {
        viewport_builder = viewport_builder.with_icon(window_icon);
    }

    // wrap the viewport inside eframe's native options struct
    let native_options = eframe::NativeOptions {
        viewport: viewport_builder,
        ..Default::default()
    };

    // launch the desktop gui loop and construct the main app state
    eframe::run_native(
        "Tahu",
        native_options,
        Box::new(|creation_context| Ok(Box::new(TahucchiDashboardApp::new(creation_context)))),
    )
}

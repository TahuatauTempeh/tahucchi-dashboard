// app icon loader

// imports for egui icon data
use eframe::egui;

// fn loadAppIcon() -> Option<egui::IconData>
// └── decodes the bundled app_icon.png and resizes it to 256x256 rgba pixels for the window and dock
pub fn loadAppIcon() -> Option<egui::IconData> {
    // bake the png bytes right into the executable so no external file is needed at runtime
    let icon_bytes = include_bytes!("../assets/app_icon.png");

    // decode the png bytes into a dynamic image
    let decoded_image = image::load_from_memory(icon_bytes).ok()?;

    // resize to 256x256 so macos dock and windows taskbar stay crisp
    let resized_image =
        decoded_image.resize_exact(256, 256, image::imageops::FilterType::Triangle);

    // convert the resized image into raw rgba bytes (4 bytes per pixel)
    let rgba_image = resized_image.to_rgba8();

    // return the icon struct expected by eframe's viewport builder
    Some(egui::IconData {
        rgba: rgba_image.into_raw(),
        width: 256,
        height: 256,
    })
}

// unit tests

#[cfg(test)]
mod tests {
    // bring loadAppIcon into the test module
    use super::loadAppIcon;

    // fn appIconDecodesTo256Rgba()
    // └── verifies the bundled png decodes into an exact 256x256 rgba buffer
    #[test]
    fn app_icon_decodes_to_256_rgba() {
        // decode the embedded icon file
        let icon_data = loadAppIcon().expect("bundled app_icon.png should decode cleanly");

        // check width, height, and total byte length (4 bytes per pixel)
        assert_eq!(icon_data.width, 256);
        assert_eq!(icon_data.height, 256);
        assert_eq!(icon_data.rgba.len(), 256 * 256 * 4);
    }
}

// custom font installation

// imports for egui font definitions and cross-platform font paths
use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::path::PathBuf;

// fn installFonts(context: &egui::Context)
// └── loads monocraft as primary ui/monospace font and attaches a system cjk fallback
// └── without the cjk fallback, japanese usernames render as missing-glyph boxes
pub fn installFonts(context: &egui::Context) {
    // try loading monocraft and a cjk fallback font from disk
    let monocraft_bytes = findMonocraftBytes();
    let cjk_fallback_bytes = findCjkFallbackBytes();

    // keep egui's built-in font untouched when neither custom font is found
    if monocraft_bytes.is_none() && cjk_fallback_bytes.is_none() {
        return;
    }

    // start from egui defaults so built-in symbols remain available
    let mut font_definitions = FontDefinitions::default();

    // insert monocraft at index 0 so it takes top priority
    if let Some(bytes) = monocraft_bytes {
        // wrap raw font bytes for egui
        let mut font_data = FontData::from_owned(bytes);
        // always select face 0 inside .ttc font collections
        font_data.index = 0;

        // store monocraft in the font map
        font_definitions
            .font_data
            .insert("Monocraft".to_owned(), font_data.into());

        // prioritize monocraft for proportional ui text
        if let Some(family) = font_definitions.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "Monocraft".to_owned());
        }

        // prioritize monocraft for monospace text as well
        if let Some(family) = font_definitions.families.get_mut(&FontFamily::Monospace) {
            family.insert(0, "Monocraft".to_owned());
        }
    }

    // append the cjk fallback font at the end so latin stays monocraft
    if let Some(bytes) = cjk_fallback_bytes {
        // wrap raw cjk font bytes for egui
        let mut font_data = FontData::from_owned(bytes);
        // select the primary face inside the font collection
        font_data.index = 0;

        // store the cjk font in the font map
        font_definitions
            .font_data
            .insert("SystemCJK".to_owned(), font_data.into());

        // attach fallback to proportional text
        if let Some(family) = font_definitions.families.get_mut(&FontFamily::Proportional) {
            family.push("SystemCJK".to_owned());
        }

        // attach fallback to monospace text
        if let Some(family) = font_definitions.families.get_mut(&FontFamily::Monospace) {
            family.push("SystemCJK".to_owned());
        }
    }

    // register the completed font setup with egui
    context.set_fonts(font_definitions);
}

// fn install_fonts(context: &egui::Context)
// └── compatibility alias during incremental refactor phases
#[allow(unused_imports)]
pub use installFonts as install_fonts;

// system font lookup

// fn findMonocraftBytes() -> Option<Vec<u8>>
// └── searches user and system font folders across macos, linux, and windows for monocraft
fn findMonocraftBytes() -> Option<Vec<u8>> {
    // collect candidate font directories
    let mut font_directories: Vec<PathBuf> = Vec::new();

    // check user-level font folders first when home is set
    if let Ok(home_directory) = std::env::var("HOME") {
        font_directories.push(PathBuf::from(&home_directory).join("Library/Fonts"));
        font_directories.push(PathBuf::from(&home_directory).join(".local/share/fonts"));
    }

    // then check standard system-wide font locations
    font_directories.push(PathBuf::from("/Library/Fonts"));
    font_directories.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
    font_directories.push(PathBuf::from("C:\\Windows\\Fonts"));

    // try common font file extensions inside each folder
    for directory in font_directories {
        for file_name in ["Monocraft.ttc", "Monocraft.ttf", "Monocraft.otf"] {
            let font_path = directory.join(file_name);
            // return raw bytes from the first readable match
            if font_path.is_file() {
                if let Ok(bytes) = std::fs::read(&font_path) {
                    return Some(bytes);
                }
            }
        }
    }

    // monocraft is not installed on this system
    None
}

// fn findCjkFallbackBytes() -> Option<Vec<u8>>
// └── picks the first available system font containing japanese/cjk glyphs
fn findCjkFallbackBytes() -> Option<Vec<u8>> {
    // known cjk font paths across macos, windows, and linux
    let candidate_paths = [
        "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "C:\\Windows\\Fonts\\YuGothR.ttc",
        "C:\\Windows\\Fonts\\meiryo.ttc",
        "C:\\Windows\\Fonts\\msgothic.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    ];

    // return the first candidate file that exists and reads cleanly
    for raw_path in candidate_paths {
        let font_path = PathBuf::from(raw_path);
        if font_path.is_file() {
            if let Ok(bytes) = std::fs::read(&font_path) {
                return Some(bytes);
            }
        }
    }

    // no cjk fallback font found
    None
}

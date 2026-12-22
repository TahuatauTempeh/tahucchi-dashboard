// --- FILE PURPOSE ---
// Custom font loader for egui.
// Loads Monocraft as the primary UI/monospace font when available and attaches a system CJK
// fallback font so Japanese/Chinese/Korean text renders cleanly.

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::path::PathBuf;

/* ---------- FONT INSTALLATION ---------- */

// install_fonts(ctx)
// └── loads monocraft as the main font (if installed) and adds a system cjk fallback
// └── without the cjk fallback, japanese usernames would show up as empty boxes
pub fn install_fonts(ctx: &egui::Context) {
    // try reading monocraft and a cjk font from the user's system folders
    let monocraft = find_monocraft_bytes();
    let cjk = find_cjk_fallback_bytes();

    // if neither was found, just keep egui's built-in font
    if monocraft.is_none() && cjk.is_none() {
        return;
    }

    // start from egui's default font definitions so we don't lose fallback symbols
    let mut defs = FontDefinitions::default();

    // register monocraft at position 0 (highest priority) for both ui and monospace text
    if let Some(bytes) = monocraft {
        let mut font_data = FontData::from_owned(bytes);
        font_data.index = 0;
        defs.font_data
            .insert("Monocraft".to_owned(), font_data.into());

        if let Some(fam) = defs.families.get_mut(&FontFamily::Proportional) {
            fam.insert(0, "Monocraft".to_owned());
        }
        if let Some(fam) = defs.families.get_mut(&FontFamily::Monospace) {
            fam.insert(0, "Monocraft".to_owned());
        }
    }

    // push the cjk font to the end so latin stays monocraft and japanese falls back cleanly
    if let Some(bytes) = cjk {
        let mut font_data = FontData::from_owned(bytes);
        font_data.index = 0;
        defs.font_data
            .insert("SystemCJK".to_owned(), font_data.into());

        if let Some(fam) = defs.families.get_mut(&FontFamily::Proportional) {
            fam.push("SystemCJK".to_owned());
        }
        if let Some(fam) = defs.families.get_mut(&FontFamily::Monospace) {
            fam.push("SystemCJK".to_owned());
        }
    }

    // apply the updated font table to egui
    ctx.set_fonts(defs);
}

/* ---------- FONT FILE LOOKUP ---------- */

// find_monocraft_bytes() -> Option<Vec<u8>>
// └── checks common macos, linux, and windows font directories for Monocraft
fn find_monocraft_bytes() -> Option<Vec<u8>> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    // check the current user's personal font folders first
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(&home).join("Library/Fonts"));
        dirs.push(PathBuf::from(&home).join(".local/share/fonts"));
    }
    // then check system-wide font folders
    dirs.push(PathBuf::from("/Library/Fonts"));
    dirs.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
    dirs.push(PathBuf::from("C:\\Windows\\Fonts"));

    // try ttc, ttf, and otf extensions in each folder
    for dir in dirs {
        for filename in ["Monocraft.ttc", "Monocraft.ttf", "Monocraft.otf"] {
            let path = dir.join(filename);
            if path.is_file() {
                if let Ok(bytes) = std::fs::read(&path) {
                    return Some(bytes);
                }
            }
        }
    }
    None
}

// find_cjk_fallback_bytes() -> Option<Vec<u8>>
// └── picks the first available system font that supports japanese/cjk glyphs
fn find_cjk_fallback_bytes() -> Option<Vec<u8>> {
    let candidates = [
        "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "C:\\Windows\\Fonts\\YuGothR.ttc",
        "C:\\Windows\\Fonts\\meiryo.ttc",
        "C:\\Windows\\Fonts\\msgothic.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    ];

    // return the raw bytes of the first file that exists and reads cleanly
    for raw in candidates {
        let path = PathBuf::from(raw);
        if path.is_file() {
            if let Ok(bytes) = std::fs::read(&path) {
                return Some(bytes);
            }
        }
    }
    None
}

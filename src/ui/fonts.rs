// --- FILE PURPOSE ---
// Custom font loader for egui.
// Loads Monocraft as the primary UI/monospace font when available and attaches a system CJK
// fallback font so Japanese/Chinese/Korean text renders cleanly.

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::path::PathBuf;

/// Load Monocraft as the primary UI + monospace font if installed, and attach a system CJK fallback font so Japanese/CJK text renders cleanly instead of missing-glyph boxes.
pub fn install_fonts(ctx: &egui::Context) {
    let monocraft = find_monocraft_bytes();
    let cjk = find_cjk_fallback_bytes();

    if monocraft.is_none() && cjk.is_none() {
        return;
    }

    let mut defs = FontDefinitions::default();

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

    ctx.set_fonts(defs);
}

fn find_monocraft_bytes() -> Option<Vec<u8>> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(&home).join("Library/Fonts"));
        dirs.push(PathBuf::from(&home).join(".local/share/fonts"));
    }
    dirs.push(PathBuf::from("/Library/Fonts"));
    dirs.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
    dirs.push(PathBuf::from("C:\\Windows\\Fonts"));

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

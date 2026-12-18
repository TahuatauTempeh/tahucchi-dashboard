use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::path::PathBuf;

/// Load Monocraft as the primary UI + monospace font if installed, keeping egui defaults as CJK/emoji fallback.
pub fn install_fonts(ctx: &egui::Context) {
    let Some(bytes) = find_monocraft_bytes() else {
        return;
    };

    let mut defs = FontDefinitions::default();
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

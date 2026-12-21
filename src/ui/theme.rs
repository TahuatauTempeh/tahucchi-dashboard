// --- FILE PURPOSE ---
// Color theme definitions (12 palettes including default Tahu Cream and Minecraft).
// Applies palette colors, rounded styles, and non-selectable UI labels to egui's Visuals.

use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Stroke};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
    pub name: &'static str,
    pub is_dark: bool,
    pub bg_app: Color32,
    pub bg_card: Color32,
    pub bg_header: Color32,
    pub bg_sidebar: Color32,
    pub bg_subtle: Color32,
    pub border: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub header_text: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub zebra_row: Color32,
    pub select_bg: Color32,
    pub nav_active_bg: Color32,
    pub nav_active_fg: Color32,
    pub nav_active_border: Color32,
    pub nav_track_bg: Color32,
    pub nav_track_border: Color32,
    pub nav_inactive_fg: Color32,
    pub btn_sec_bg: Color32,
    pub btn_sec_hover: Color32,
    pub btn_sec_outline: Color32,
    pub btn_sec_fg: Color32,
    pub input_bg: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const THEMES: &[ThemePalette] = &[
    // 1. Tahu Cream (Default palette matched to Tahu logo & typography)
    ThemePalette {
        name: "Tahu Cream",
        is_dark: false,
        bg_app: rgb(0xFA, 0xF6, 0xF1),
        bg_card: rgb(0xFF, 0xFF, 0xFF),
        bg_header: rgb(0xF0, 0xE3, 0xD6),
        bg_sidebar: rgb(0xF5, 0xEC, 0xE2),
        bg_subtle: rgb(0xFC, 0xF9, 0xF5),
        border: rgb(0xE0, 0xC6, 0xAE),
        text_primary: rgb(0x3E, 0x2B, 0x1E),
        text_secondary: rgb(0x83, 0x69, 0x54),
        header_text: rgb(0x3E, 0x2B, 0x1E),
        accent: rgb(0xA8, 0x7B, 0x5B),
        accent_hover: rgb(0x8F, 0x64, 0x46),
        zebra_row: rgb(0xF8, 0xF1, 0xEA),
        select_bg: rgb(0xEF, 0xE0, 0xD1),
        nav_active_bg: rgb(0xFF, 0xFF, 0xFF),
        nav_active_fg: rgb(0x3E, 0x2B, 0x1E),
        nav_active_border: rgb(0xA8, 0x7B, 0x5B),
        nav_track_bg: rgb(0xE5, 0xD4, 0xC2),
        nav_track_border: rgb(0xD2, 0xB8, 0x9F),
        nav_inactive_fg: rgb(0x6C, 0x53, 0x40),
        btn_sec_bg: rgb(0xF3, 0xE8, 0xDD),
        btn_sec_hover: rgb(0xE9, 0xD9, 0xC9),
        btn_sec_outline: rgb(0xCE, 0xB2, 0x99),
        btn_sec_fg: rgb(0x3E, 0x2B, 0x1E),
        input_bg: rgb(0xFF, 0xFF, 0xFF),
        success: rgb(0x2F, 0x85, 0x5A),
        warning: rgb(0xC0, 0x71, 0x1B),
        danger: rgb(0xC5, 0x30, 0x30),
    },
    // 2. Minecraft (Obsidian / Deepslate dark + Grass Emerald green)
    ThemePalette {
        name: "Minecraft",
        is_dark: true,
        bg_app: rgb(0x16, 0x19, 0x1B),
        bg_card: rgb(0x22, 0x26, 0x29),
        bg_header: rgb(0x10, 0x13, 0x14),
        bg_sidebar: rgb(0x1B, 0x1F, 0x22),
        bg_subtle: rgb(0x1A, 0x1D, 0x1F),
        border: rgb(0x3D, 0x44, 0x49),
        text_primary: rgb(0xF1, 0xF5, 0xF2),
        text_secondary: rgb(0x9D, 0xA9, 0xA0),
        header_text: rgb(0xF5, 0xF9, 0xF5),
        accent: rgb(0x3C, 0x85, 0x27),
        accent_hover: rgb(0x4B, 0x9B, 0x31),
        zebra_row: rgb(0x1E, 0x22, 0x25),
        select_bg: rgb(0x24, 0x43, 0x1D),
        nav_active_bg: rgb(0x2D, 0x35, 0x2E),
        nav_active_fg: rgb(0xF5, 0xF9, 0xF5),
        nav_active_border: rgb(0x5E, 0xB8, 0x43),
        nav_track_bg: rgb(0x18, 0x1C, 0x1E),
        nav_track_border: rgb(0x38, 0x40, 0x45),
        nav_inactive_fg: rgb(0x9D, 0xA9, 0xA0),
        btn_sec_bg: rgb(0x2D, 0x32, 0x36),
        btn_sec_hover: rgb(0x3A, 0x41, 0x46),
        btn_sec_outline: rgb(0x52, 0x5B, 0x61),
        btn_sec_fg: rgb(0xF1, 0xF5, 0xF2),
        input_bg: rgb(0x13, 0x16, 0x18),
        success: rgb(0x5E, 0xB8, 0x43),
        warning: rgb(0xEA, 0xB3, 0x08),
        danger: rgb(0xDC, 0x26, 0x26),
    },
    // 2. Midnight Dark (Deep navy-slate dark + Cobalt blue)
    ThemePalette {
        name: "Midnight Dark",
        is_dark: true,
        bg_app: rgb(0x0F, 0x17, 0x2A),
        bg_card: rgb(0x1B, 0x26, 0x3B),
        bg_header: rgb(0x0A, 0x10, 0x1E),
        bg_sidebar: rgb(0x15, 0x1E, 0x31),
        bg_subtle: rgb(0x12, 0x1A, 0x2C),
        border: rgb(0x33, 0x41, 0x55),
        text_primary: rgb(0xF1, 0xF5, 0xF9),
        text_secondary: rgb(0x94, 0xA3, 0xB8),
        header_text: rgb(0xF8, 0xFA, 0xFC),
        accent: rgb(0x3B, 0x82, 0xF6),
        accent_hover: rgb(0x25, 0x63, 0xEB),
        zebra_row: rgb(0x17, 0x21, 0x35),
        select_bg: rgb(0x1E, 0x3A, 0x5F),
        nav_active_bg: rgb(0x25, 0x34, 0x49),
        nav_active_fg: rgb(0xF8, 0xFA, 0xFC),
        nav_active_border: rgb(0x60, 0xA5, 0xFA),
        nav_track_bg: rgb(0x14, 0x1D, 0x2F),
        nav_track_border: rgb(0x2E, 0x3F, 0x5B),
        nav_inactive_fg: rgb(0x94, 0xA3, 0xB8),
        btn_sec_bg: rgb(0x26, 0x34, 0x49),
        btn_sec_hover: rgb(0x33, 0x41, 0x55),
        btn_sec_outline: rgb(0x4B, 0x5D, 0x78),
        btn_sec_fg: rgb(0xF1, 0xF5, 0xF9),
        input_bg: rgb(0x0D, 0x14, 0x24),
        success: rgb(0x22, 0xC5, 0x5E),
        warning: rgb(0xF5, 0x9E, 0x0B),
        danger: rgb(0xEF, 0x44, 0x44),
    },
    // 3. Twilight Mocha (Warm espresso dark + Amber)
    ThemePalette {
        name: "Twilight Mocha",
        is_dark: true,
        bg_app: rgb(0x1A, 0x16, 0x14),
        bg_card: rgb(0x25, 0x20, 0x1D),
        bg_header: rgb(0x12, 0x0F, 0x0D),
        bg_sidebar: rgb(0x20, 0x1B, 0x18),
        bg_subtle: rgb(0x18, 0x14, 0x12),
        border: rgb(0x3E, 0x34, 0x2E),
        text_primary: rgb(0xF5, 0xF5, 0xF4),
        text_secondary: rgb(0xAC, 0xA2, 0x9B),
        header_text: rgb(0xFA, 0xFA, 0xF9),
        accent: rgb(0xD9, 0x77, 0x06),
        accent_hover: rgb(0xB4, 0x53, 0x09),
        zebra_row: rgb(0x20, 0x1C, 0x19),
        select_bg: rgb(0x46, 0x2B, 0x15),
        nav_active_bg: rgb(0x36, 0x2E, 0x29),
        nav_active_fg: rgb(0xFA, 0xFA, 0xF9),
        nav_active_border: rgb(0xF5, 0x9E, 0x0B),
        nav_track_bg: rgb(0x17, 0x13, 0x11),
        nav_track_border: rgb(0x3E, 0x34, 0x2E),
        nav_inactive_fg: rgb(0xAC, 0xA2, 0x9B),
        btn_sec_bg: rgb(0x32, 0x2B, 0x26),
        btn_sec_hover: rgb(0x44, 0x3A, 0x33),
        btn_sec_outline: rgb(0x59, 0x4C, 0x43),
        btn_sec_fg: rgb(0xF5, 0xF5, 0xF4),
        input_bg: rgb(0x14, 0x11, 0x0F),
        success: rgb(0x22, 0xC5, 0x5E),
        warning: rgb(0xF5, 0x9E, 0x0B),
        danger: rgb(0xEF, 0x44, 0x44),
    },
    // 4. Sakura Blossom (Warm blush light + Cherry pink)
    ThemePalette {
        name: "Sakura Blossom",
        is_dark: false,
        bg_app: rgb(0xFD, 0xF4, 0xF7),
        bg_card: rgb(0xFF, 0xFF, 0xFF),
        bg_header: rgb(0xF7, 0xE2, 0xEB),
        bg_sidebar: rgb(0xFA, 0xEB, 0xF1),
        bg_subtle: rgb(0xFF, 0xF9, 0xFB),
        border: rgb(0xEA, 0xCB, 0xD8),
        text_primary: rgb(0x3B, 0x1D, 0x2A),
        text_secondary: rgb(0x7A, 0x52, 0x63),
        header_text: rgb(0x3B, 0x1D, 0x2A),
        accent: rgb(0xDB, 0x27, 0x77),
        accent_hover: rgb(0xBE, 0x18, 0x5D),
        zebra_row: rgb(0xFD, 0xF2, 0xF6),
        select_bg: rgb(0xFC, 0xE0, 0xEC),
        nav_active_bg: rgb(0xFF, 0xFF, 0xFF),
        nav_active_fg: rgb(0x3B, 0x1D, 0x2A),
        nav_active_border: rgb(0xDB, 0x27, 0x77),
        nav_track_bg: rgb(0xEE, 0xD0, 0xDD),
        nav_track_border: rgb(0xDC, 0xB4, 0xC6),
        nav_inactive_fg: rgb(0x5B, 0x34, 0x45),
        btn_sec_bg: rgb(0xF8, 0xE9, 0xEF),
        btn_sec_hover: rgb(0xF1, 0xD7, 0xE2),
        btn_sec_outline: rgb(0xD8, 0xB0, 0xC2),
        btn_sec_fg: rgb(0x3B, 0x1D, 0x2A),
        input_bg: rgb(0xFF, 0xFF, 0xFF),
        success: rgb(0x16, 0xA3, 0x4A),
        warning: rgb(0xD9, 0x77, 0x06),
        danger: rgb(0xDC, 0x26, 0x26),
    },
    // 5. Catppuccin Lavender (Velvet dark + Vivid violet)
    ThemePalette {
        name: "Catppuccin Lavender",
        is_dark: true,
        bg_app: rgb(0x1E, 0x1E, 0x2E),
        bg_card: rgb(0x28, 0x28, 0x3D),
        bg_header: rgb(0x16, 0x16, 0x24),
        bg_sidebar: rgb(0x22, 0x22, 0x35),
        bg_subtle: rgb(0x1A, 0x1A, 0x29),
        border: rgb(0x41, 0x43, 0x61),
        text_primary: rgb(0xCD, 0xD6, 0xF4),
        text_secondary: rgb(0x9C, 0xA2, 0xC4),
        header_text: rgb(0xE2, 0xE7, 0xFF),
        accent: rgb(0x7C, 0x5C, 0xEB),
        accent_hover: rgb(0x6D, 0x48, 0xD8),
        zebra_row: rgb(0x23, 0x23, 0x36),
        select_bg: rgb(0x36, 0x30, 0x5D),
        nav_active_bg: rgb(0x33, 0x33, 0x4F),
        nav_active_fg: rgb(0xF5, 0xF7, 0xFF),
        nav_active_border: rgb(0xB4, 0xBE, 0xFE),
        nav_track_bg: rgb(0x1B, 0x1B, 0x2B),
        nav_track_border: rgb(0x3B, 0x3D, 0x59),
        nav_inactive_fg: rgb(0xA6, 0xAD, 0xC8),
        btn_sec_bg: rgb(0x31, 0x32, 0x4A),
        btn_sec_hover: rgb(0x3F, 0x41, 0x5E),
        btn_sec_outline: rgb(0x55, 0x58, 0x7A),
        btn_sec_fg: rgb(0xCD, 0xD6, 0xF4),
        input_bg: rgb(0x17, 0x17, 0x25),
        success: rgb(0xA6, 0xE3, 0xA1),
        warning: rgb(0xF9, 0xE2, 0xAF),
        danger: rgb(0xF3, 0x8B, 0xA8),
    },
    // 6. Nether Crimson (Blackstone dark + Crimson glow)
    ThemePalette {
        name: "Nether Crimson",
        is_dark: true,
        bg_app: rgb(0x18, 0x11, 0x14),
        bg_card: rgb(0x24, 0x19, 0x1E),
        bg_header: rgb(0x11, 0x0B, 0x0E),
        bg_sidebar: rgb(0x1E, 0x14, 0x18),
        bg_subtle: rgb(0x15, 0x0E, 0x11),
        border: rgb(0x47, 0x2C, 0x36),
        text_primary: rgb(0xFA, 0xED, 0xF0),
        text_secondary: rgb(0xBA, 0x99, 0xA4),
        header_text: rgb(0xFF, 0xF5, 0xF7),
        accent: rgb(0xE1, 0x1D, 0x48),
        accent_hover: rgb(0xBE, 0x12, 0x3C),
        zebra_row: rgb(0x1F, 0x15, 0x1A),
        select_bg: rgb(0x4C, 0x19, 0x28),
        nav_active_bg: rgb(0x37, 0x1F, 0x27),
        nav_active_fg: rgb(0xFF, 0xF5, 0xF7),
        nav_active_border: rgb(0xFB, 0x71, 0x85),
        nav_track_bg: rgb(0x17, 0x0F, 0x12),
        nav_track_border: rgb(0x45, 0x28, 0x32),
        nav_inactive_fg: rgb(0xBA, 0x99, 0xA4),
        btn_sec_bg: rgb(0x31, 0x21, 0x28),
        btn_sec_hover: rgb(0x42, 0x2C, 0x35),
        btn_sec_outline: rgb(0x5E, 0x3D, 0x4A),
        btn_sec_fg: rgb(0xFA, 0xED, 0xF0),
        input_bg: rgb(0x12, 0x0C, 0x0F),
        success: rgb(0x22, 0xC5, 0x5E),
        warning: rgb(0xF5, 0x9E, 0x0B),
        danger: rgb(0xFB, 0x71, 0x85),
    },
    // 7. Nordic Frost (Glacier light + Slate header + Arctic blue)
    ThemePalette {
        name: "Nordic Frost",
        is_dark: false,
        bg_app: rgb(0xEC, 0xEF, 0xF4),
        bg_card: rgb(0xFF, 0xFF, 0xFF),
        bg_header: rgb(0x2E, 0x34, 0x40),
        bg_sidebar: rgb(0xE3, 0xE8, 0xEF),
        bg_subtle: rgb(0xF5, 0xF7, 0xFA),
        border: rgb(0xCB, 0xD5, 0xE1),
        text_primary: rgb(0x2E, 0x34, 0x40),
        text_secondary: rgb(0x4C, 0x56, 0x6A),
        header_text: rgb(0xEC, 0xEF, 0xF4),
        accent: rgb(0x4C, 0x73, 0xA8),
        accent_hover: rgb(0x3B, 0x5F, 0x91),
        zebra_row: rgb(0xF4, 0xF7, 0xFA),
        select_bg: rgb(0xD8, 0xE4, 0xF2),
        nav_active_bg: rgb(0xEC, 0xEF, 0xF4),
        nav_active_fg: rgb(0x2E, 0x34, 0x40),
        nav_active_border: rgb(0x88, 0xC0, 0xD0),
        nav_track_bg: rgb(0x1F, 0x24, 0x2D),
        nav_track_border: rgb(0x43, 0x4C, 0x5E),
        nav_inactive_fg: rgb(0xD8, 0xDE, 0xE9),
        btn_sec_bg: rgb(0xE5, 0xE9, 0xF0),
        btn_sec_hover: rgb(0xD8, 0xDE, 0xE9),
        btn_sec_outline: rgb(0xA8, 0xB5, 0xC8),
        btn_sec_fg: rgb(0x2E, 0x34, 0x40),
        input_bg: rgb(0xFF, 0xFF, 0xFF),
        success: rgb(0x16, 0xA3, 0x4A),
        warning: rgb(0xD9, 0x77, 0x06),
        danger: rgb(0xDC, 0x26, 0x26),
    },
    // 8. Matcha Cream (Soft botanical light + Matcha green)
    ThemePalette {
        name: "Matcha Cream",
        is_dark: false,
        bg_app: rgb(0xF2, 0xF6, 0xF1),
        bg_card: rgb(0xFF, 0xFF, 0xFF),
        bg_header: rgb(0xDC, 0xE6, 0xDA),
        bg_sidebar: rgb(0xE6, 0xEE, 0xE4),
        bg_subtle: rgb(0xF7, 0xFA, 0xF6),
        border: rgb(0xC6, 0xD5, 0xC3),
        text_primary: rgb(0x1B, 0x2E, 0x20),
        text_secondary: rgb(0x4D, 0x64, 0x53),
        header_text: rgb(0x1B, 0x2E, 0x20),
        accent: rgb(0x2D, 0x7A, 0x4B),
        accent_hover: rgb(0x22, 0x60, 0x3A),
        zebra_row: rgb(0xF1, 0xF7, 0xF0),
        select_bg: rgb(0xD3, 0xEA, 0xD8),
        nav_active_bg: rgb(0xFF, 0xFF, 0xFF),
        nav_active_fg: rgb(0x1B, 0x2E, 0x20),
        nav_active_border: rgb(0x2D, 0x7A, 0x4B),
        nav_track_bg: rgb(0xC3, 0xD1, 0xC0),
        nav_track_border: rgb(0xA6, 0xB8, 0xA3),
        nav_inactive_fg: rgb(0x2B, 0x42, 0x31),
        btn_sec_bg: rgb(0xE5, 0xED, 0xE3),
        btn_sec_hover: rgb(0xD6, 0xE3, 0xD3),
        btn_sec_outline: rgb(0xA6, 0xBB, 0xA4),
        btn_sec_fg: rgb(0x1B, 0x2E, 0x20),
        input_bg: rgb(0xFF, 0xFF, 0xFF),
        success: rgb(0x16, 0xA3, 0x4A),
        warning: rgb(0xD9, 0x77, 0x06),
        danger: rgb(0xDC, 0x26, 0x26),
    },
    // 9. Cyber Neon (Pitch obsidian dark + Crisp teal-cyan)
    ThemePalette {
        name: "Cyber Neon",
        is_dark: true,
        bg_app: rgb(0x0B, 0x0E, 0x15),
        bg_card: rgb(0x14, 0x19, 0x26),
        bg_header: rgb(0x07, 0x09, 0x0F),
        bg_sidebar: rgb(0x10, 0x14, 0x1F),
        bg_subtle: rgb(0x0D, 0x10, 0x1A),
        border: rgb(0x23, 0x32, 0x48),
        text_primary: rgb(0xEC, 0xFE, 0xFF),
        text_secondary: rgb(0x7D, 0x9B, 0xB0),
        header_text: rgb(0xF0, 0xFD, 0xFA),
        accent: rgb(0x08, 0x91, 0xB2),
        accent_hover: rgb(0x0E, 0x74, 0x90),
        zebra_row: rgb(0x11, 0x16, 0x22),
        select_bg: rgb(0x0F, 0x36, 0x47),
        nav_active_bg: rgb(0x19, 0x28, 0x3A),
        nav_active_fg: rgb(0xEC, 0xFE, 0xFF),
        nav_active_border: rgb(0x22, 0xD3, 0xEE),
        nav_track_bg: rgb(0x0E, 0x13, 0x1D),
        nav_track_border: rgb(0x22, 0x33, 0x4A),
        nav_inactive_fg: rgb(0x7D, 0x9B, 0xB0),
        btn_sec_bg: rgb(0x1B, 0x24, 0x34),
        btn_sec_hover: rgb(0x24, 0x31, 0x45),
        btn_sec_outline: rgb(0x36, 0x4A, 0x66),
        btn_sec_fg: rgb(0xEC, 0xFE, 0xFF),
        input_bg: rgb(0x09, 0x0C, 0x12),
        success: rgb(0x10, 0xB9, 0x81),
        warning: rgb(0xF5, 0x9E, 0x0B),
        danger: rgb(0xF4, 0x3F, 0x5E),
    },
    // 10. Dracula Violet (Indigo charcoal dark + Orchid purple)
    ThemePalette {
        name: "Dracula Violet",
        is_dark: true,
        bg_app: rgb(0x1B, 0x1C, 0x26),
        bg_card: rgb(0x25, 0x27, 0x35),
        bg_header: rgb(0x14, 0x15, 0x1E),
        bg_sidebar: rgb(0x20, 0x22, 0x2E),
        bg_subtle: rgb(0x18, 0x19, 0x22),
        border: rgb(0x3F, 0x42, 0x59),
        text_primary: rgb(0xF8, 0xF8, 0xF2),
        text_secondary: rgb(0xA4, 0xA7, 0xC0),
        header_text: rgb(0xF8, 0xF8, 0xF2),
        accent: rgb(0x93, 0x33, 0xEA),
        accent_hover: rgb(0x7E, 0x22, 0xCE),
        zebra_row: rgb(0x21, 0x23, 0x30),
        select_bg: rgb(0x3B, 0x24, 0x59),
        nav_active_bg: rgb(0x33, 0x35, 0x4A),
        nav_active_fg: rgb(0xF8, 0xF8, 0xF2),
        nav_active_border: rgb(0xC0, 0x84, 0xFC),
        nav_track_bg: rgb(0x19, 0x1A, 0x24),
        nav_track_border: rgb(0x3B, 0x3E, 0x54),
        nav_inactive_fg: rgb(0xA4, 0xA7, 0xC0),
        btn_sec_bg: rgb(0x2F, 0x31, 0x43),
        btn_sec_hover: rgb(0x3C, 0x3F, 0x56),
        btn_sec_outline: rgb(0x56, 0x5A, 0x78),
        btn_sec_fg: rgb(0xF8, 0xF8, 0xF2),
        input_bg: rgb(0x16, 0x17, 0x20),
        success: rgb(0x50, 0xFA, 0x7B),
        warning: rgb(0xFF, 0xB8, 0x6C),
        danger: rgb(0xFF, 0x55, 0x55),
    },
    // 12. Ocean Abyss (Abyssal teal-navy dark + Sky cyan)
    ThemePalette {
        name: "Ocean Abyss",
        is_dark: true,
        bg_app: rgb(0x0B, 0x18, 0x22),
        bg_card: rgb(0x13, 0x24, 0x32),
        bg_header: rgb(0x08, 0x11, 0x19),
        bg_sidebar: rgb(0x0F, 0x1E, 0x2A),
        bg_subtle: rgb(0x0D, 0x1A, 0x24),
        border: rgb(0x25, 0x3E, 0x52),
        text_primary: rgb(0xE8, 0xF4, 0xFA),
        text_secondary: rgb(0x88, 0xA8, 0xBD),
        header_text: rgb(0xF0, 0xF9, 0xFF),
        accent: rgb(0x02, 0x84, 0xC7),
        accent_hover: rgb(0x03, 0x69, 0xA1),
        zebra_row: rgb(0x10, 0x20, 0x2C),
        select_bg: rgb(0x11, 0x3B, 0x57),
        nav_active_bg: rgb(0x19, 0x30, 0x42),
        nav_active_fg: rgb(0xF0, 0xF9, 0xFF),
        nav_active_border: rgb(0x38, 0xBD, 0xF8),
        nav_track_bg: rgb(0x0D, 0x1B, 0x26),
        nav_track_border: rgb(0x23, 0x3C, 0x4F),
        nav_inactive_fg: rgb(0x88, 0xA8, 0xBD),
        btn_sec_bg: rgb(0x1B, 0x30, 0x41),
        btn_sec_hover: rgb(0x24, 0x3E, 0x54),
        btn_sec_outline: rgb(0x38, 0x58, 0x72),
        btn_sec_fg: rgb(0xE8, 0xF4, 0xFA),
        input_bg: rgb(0x09, 0x13, 0x1B),
        success: rgb(0x22, 0xC5, 0x5E),
        warning: rgb(0xF5, 0x9E, 0x0B),
        danger: rgb(0xEF, 0x44, 0x44),
    },
];

pub fn by_name(name: &str) -> &'static ThemePalette {
    THEMES
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case(name))
        .unwrap_or(&THEMES[0])
}

impl ThemePalette {
    pub fn apply_visuals(&self, ctx: &egui::Context) {
        let mut visuals = if self.is_dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.bg_app;
        visuals.window_fill = self.bg_card;
        visuals.faint_bg_color = self.zebra_row;
        visuals.extreme_bg_color = self.input_bg;
        visuals.override_text_color = Some(self.text_primary);
        visuals.selection.bg_fill = self.select_bg;
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.noninteractive.bg_fill = self.bg_card;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border);
        visuals.widgets.inactive.bg_fill = self.btn_sec_bg;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.btn_sec_fg);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.btn_sec_outline);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
        visuals.widgets.hovered.bg_fill = self.btn_sec_hover;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
        visuals.widgets.active.bg_fill = self.select_bg;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.accent);
        visuals.window_corner_radius = CornerRadius::same(12);
        ctx.set_visuals(visuals);
        // Disable accidental text highlighting/copying on buttons and UI labels
        ctx.style_mut(|s| s.interaction.selectable_labels = false);
    }

    pub fn card_frame(&self) -> Frame {
        Frame::new()
            .fill(self.bg_card)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(14))
    }

    pub fn subtle_frame(&self) -> Frame {
        Frame::new()
            .fill(self.bg_subtle)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(10))
    }
}

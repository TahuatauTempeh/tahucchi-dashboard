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
    ThemePalette {
        name: "Midnight Dark",
        is_dark: true,
        bg_app: rgb(0x11, 0x18, 0x27),
        bg_card: rgb(0x1E, 0x29, 0x3B),
        bg_header: rgb(0x0B, 0x11, 0x20),
        bg_sidebar: rgb(0x17, 0x20, 0x30),
        bg_subtle: rgb(0x0F, 0x17, 0x2A),
        border: rgb(0x33, 0x41, 0x55),
        text_primary: rgb(0xF1, 0xF5, 0xF9),
        text_secondary: rgb(0x94, 0xA3, 0xB8),
        header_text: rgb(0xF8, 0xFA, 0xFC),
        accent: rgb(0x3B, 0x82, 0xF6),
        accent_hover: rgb(0x25, 0x63, 0xEB),
        zebra_row: rgb(0x18, 0x23, 0x34),
        select_bg: rgb(0x1E, 0x3A, 0x5F),
        nav_active_bg: rgb(0x25, 0x34, 0x49),
        nav_active_fg: rgb(0xF8, 0xFA, 0xFC),
        nav_active_border: rgb(0x60, 0xA5, 0xFA),
        nav_track_bg: rgb(0x15, 0x1F, 0x31),
        nav_track_border: rgb(0x2E, 0x3F, 0x5B),
        nav_inactive_fg: rgb(0x94, 0xA3, 0xB8),
        btn_sec_bg: rgb(0x28, 0x35, 0x48),
        btn_sec_hover: rgb(0x33, 0x41, 0x55),
        btn_sec_outline: rgb(0x4B, 0x5D, 0x78),
        btn_sec_fg: rgb(0xF1, 0xF5, 0xF9),
        input_bg: rgb(0x0F, 0x17, 0x2A),
        success: rgb(0x22, 0xC5, 0x5E),
        warning: rgb(0xF5, 0x9E, 0x0B),
        danger: rgb(0xEF, 0x44, 0x44),
    },
    ThemePalette {
        name: "Disco Soft",
        is_dark: false,
        bg_app: rgb(0xF4, 0xF6, 0xF8),
        bg_card: rgb(0xFF, 0xFF, 0xFF),
        bg_header: rgb(0xDC, 0xE0, 0xE6),
        bg_sidebar: rgb(0xEA, 0xEC, 0xEF),
        bg_subtle: rgb(0xF8, 0xFA, 0xFC),
        border: rgb(0xD1, 0xD5, 0xDB),
        text_primary: rgb(0x1E, 0x29, 0x3B),
        text_secondary: rgb(0x64, 0x74, 0x8B),
        header_text: rgb(0x1E, 0x29, 0x3B),
        accent: rgb(0x3B, 0x73, 0xB9),
        accent_hover: rgb(0x2D, 0x5F, 0x9E),
        zebra_row: rgb(0xF4, 0xF8, 0xFC),
        select_bg: rgb(0xDC, 0xE9, 0xF7),
        nav_active_bg: rgb(0xFF, 0xFF, 0xFF),
        nav_active_fg: rgb(0x1E, 0x29, 0x3B),
        nav_active_border: rgb(0x9A, 0xA5, 0xB4),
        nav_track_bg: rgb(0xC4, 0xCB, 0xD4),
        nav_track_border: rgb(0xAE, 0xB7, 0xC4),
        nav_inactive_fg: rgb(0x33, 0x41, 0x55),
        btn_sec_bg: rgb(0xEA, 0xEE, 0xF2),
        btn_sec_hover: rgb(0xD9, 0xE0, 0xE8),
        btn_sec_outline: rgb(0xA9, 0xB4, 0xC2),
        btn_sec_fg: rgb(0x1E, 0x29, 0x3B),
        input_bg: rgb(0xFF, 0xFF, 0xFF),
        success: rgb(0x16, 0xA3, 0x4A),
        warning: rgb(0xD9, 0x77, 0x06),
        danger: rgb(0xDC, 0x26, 0x26),
    },
    ThemePalette {
        name: "Nordic Mist",
        is_dark: false,
        bg_app: rgb(0xEC, 0xEF, 0xF4),
        bg_card: rgb(0xFF, 0xFF, 0xFF),
        bg_header: rgb(0x2E, 0x34, 0x40),
        bg_sidebar: rgb(0xE5, 0xE9, 0xF0),
        bg_subtle: rgb(0xF5, 0xF7, 0xFA),
        border: rgb(0xCB, 0xD5, 0xE1),
        text_primary: rgb(0x2E, 0x34, 0x40),
        text_secondary: rgb(0x4C, 0x56, 0x6A),
        header_text: rgb(0xEC, 0xEF, 0xF4),
        accent: rgb(0x5E, 0x81, 0xAC),
        accent_hover: rgb(0x4C, 0x6E, 0x96),
        zebra_row: rgb(0xF4, 0xF7, 0xFA),
        select_bg: rgb(0xD8, 0xE4, 0xF2),
        nav_active_bg: rgb(0xEC, 0xEF, 0xF4),
        nav_active_fg: rgb(0x2E, 0x34, 0x40),
        nav_active_border: rgb(0xD8, 0xDE, 0xE9),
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
    ThemePalette {
        name: "Warm Paper",
        is_dark: false,
        bg_app: rgb(0xFA, 0xF8, 0xF5),
        bg_card: rgb(0xFF, 0xFF, 0xFF),
        bg_header: rgb(0xE8, 0xE2, 0xD7),
        bg_sidebar: rgb(0xF1, 0xED, 0xE5),
        bg_subtle: rgb(0xFC, 0xFB, 0xF9),
        border: rgb(0xDD, 0xD5, 0xC8),
        text_primary: rgb(0x29, 0x25, 0x24),
        text_secondary: rgb(0x78, 0x71, 0x6C),
        header_text: rgb(0x29, 0x25, 0x24),
        accent: rgb(0xB4, 0x53, 0x09),
        accent_hover: rgb(0x92, 0x40, 0x0E),
        zebra_row: rgb(0xFB, 0xF6, 0xEE),
        select_bg: rgb(0xFD, 0xE6, 0xC4),
        nav_active_bg: rgb(0xFF, 0xFF, 0xFF),
        nav_active_fg: rgb(0x29, 0x25, 0x24),
        nav_active_border: rgb(0xB0, 0xA4, 0x94),
        nav_track_bg: rgb(0xCF, 0xC5, 0xB6),
        nav_track_border: rgb(0xBC, 0xB0, 0x9E),
        nav_inactive_fg: rgb(0x44, 0x40, 0x3C),
        btn_sec_bg: rgb(0xEF, 0xEB, 0xE3),
        btn_sec_hover: rgb(0xE4, 0xDD, 0xD1),
        btn_sec_outline: rgb(0xBE, 0xB3, 0xA2),
        btn_sec_fg: rgb(0x29, 0x25, 0x24),
        input_bg: rgb(0xFF, 0xFF, 0xFF),
        success: rgb(0x16, 0xA3, 0x4A),
        warning: rgb(0xB4, 0x53, 0x09),
        danger: rgb(0xDC, 0x26, 0x26),
    },
    ThemePalette {
        name: "Forest Sage",
        is_dark: false,
        bg_app: rgb(0xF3, 0xF7, 0xF4),
        bg_card: rgb(0xFF, 0xFF, 0xFF),
        bg_header: rgb(0xDC, 0xE5, 0xDF),
        bg_sidebar: rgb(0xE7, 0xEF, 0xE9),
        bg_subtle: rgb(0xF7, 0xFA, 0xF8),
        border: rgb(0xC9, 0xD7, 0xCE),
        text_primary: rgb(0x1C, 0x2E, 0x24),
        text_secondary: rgb(0x4B, 0x63, 0x56),
        header_text: rgb(0x1C, 0x2E, 0x24),
        accent: rgb(0x2F, 0x6F, 0x4E),
        accent_hover: rgb(0x24, 0x57, 0x3D),
        zebra_row: rgb(0xF2, 0xF8, 0xF4),
        select_bg: rgb(0xD3, 0xEA, 0xD9),
        nav_active_bg: rgb(0xFF, 0xFF, 0xFF),
        nav_active_fg: rgb(0x1C, 0x2E, 0x24),
        nav_active_border: rgb(0x8E, 0xA5, 0x97),
        nav_track_bg: rgb(0xBF, 0xCF, 0xC5),
        nav_track_border: rgb(0xA7, 0xBA, 0xB0),
        nav_inactive_fg: rgb(0x28, 0x40, 0x33),
        btn_sec_bg: rgb(0xE6, 0xEE, 0xE8),
        btn_sec_hover: rgb(0xD5, 0xE2, 0xD9),
        btn_sec_outline: rgb(0xA6, 0xBB, 0xB0),
        btn_sec_fg: rgb(0x1C, 0x2E, 0x24),
        input_bg: rgb(0xFF, 0xFF, 0xFF),
        success: rgb(0x16, 0xA3, 0x4A),
        warning: rgb(0xD9, 0x77, 0x06),
        danger: rgb(0xDC, 0x26, 0x26),
    },
    ThemePalette {
        name: "Twilight Mocha",
        is_dark: true,
        bg_app: rgb(0x1C, 0x19, 0x17),
        bg_card: rgb(0x26, 0x22, 0x20),
        bg_header: rgb(0x15, 0x12, 0x10),
        bg_sidebar: rgb(0x21, 0x1D, 0x1B),
        bg_subtle: rgb(0x1A, 0x17, 0x15),
        border: rgb(0x3B, 0x33, 0x2E),
        text_primary: rgb(0xF5, 0xF5, 0xF4),
        text_secondary: rgb(0xA8, 0xA2, 0x9E),
        header_text: rgb(0xFA, 0xFA, 0xF9),
        accent: rgb(0xD9, 0x77, 0x06),
        accent_hover: rgb(0xB4, 0x53, 0x09),
        zebra_row: rgb(0x21, 0x1D, 0x1B),
        select_bg: rgb(0x45, 0x2A, 0x16),
        nav_active_bg: rgb(0x35, 0x2E, 0x2A),
        nav_active_fg: rgb(0xFA, 0xFA, 0xF9),
        nav_active_border: rgb(0xF5, 0x9E, 0x0B),
        nav_track_bg: rgb(0x18, 0x14, 0x12),
        nav_track_border: rgb(0x3B, 0x33, 0x2E),
        nav_inactive_fg: rgb(0xA8, 0xA2, 0x9E),
        btn_sec_bg: rgb(0x32, 0x2B, 0x27),
        btn_sec_hover: rgb(0x44, 0x3A, 0x34),
        btn_sec_outline: rgb(0x57, 0x4B, 0x43),
        btn_sec_fg: rgb(0xF5, 0xF5, 0xF4),
        input_bg: rgb(0x17, 0x14, 0x12),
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

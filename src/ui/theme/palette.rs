// theme palette struct and egui styling helpers

// imports for egui color, corner radius, frame, margin, and stroke types
use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Stroke};

// holds every color token used across the dashboard ui
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
    // display name shown in the settings theme selector
    pub name: &'static str,
    // true for dark palettes and false for light palettes
    pub is_dark: bool,
    // main window background color
    pub bg_app: Color32,
    // card container fill color
    pub bg_card: Color32,
    // top header bar fill color
    pub bg_header: Color32,
    // sidebar background color
    pub bg_sidebar: Color32,
    // subtle recessed surface fill color
    pub bg_subtle: Color32,
    // default border outline color
    pub border: Color32,
    // primary readable text color
    pub text_primary: Color32,
    // muted secondary caption text color
    pub text_secondary: Color32,
    // text color drawn inside the top header bar
    pub header_text: Color32,
    // primary brand accent color
    pub accent: Color32,
    // hover shade for primary accent buttons
    pub accent_hover: Color32,
    // alternating row background tint
    pub zebra_row: Color32,
    // selected item highlight background
    pub select_bg: Color32,
    // active navigation button fill
    pub nav_active_bg: Color32,
    // active navigation button text
    pub nav_active_fg: Color32,
    // active navigation button border
    pub nav_active_border: Color32,
    // navigation track background
    pub nav_track_bg: Color32,
    // navigation track outline
    pub nav_track_border: Color32,
    // inactive navigation text color
    pub nav_inactive_fg: Color32,
    // secondary pill button fill
    pub btn_sec_bg: Color32,
    // secondary pill button hover fill
    pub btn_sec_hover: Color32,
    // secondary pill button border outline
    pub btn_sec_outline: Color32,
    // secondary pill button text color
    pub btn_sec_fg: Color32,
    // text input background color
    pub input_bg: Color32,
    // positive status color (green)
    pub success: Color32,
    // warning status color (amber)
    pub warning: Color32,
    // error or destructive action color (red)
    pub danger: Color32,
}

// fn rgbColor(red: u8, green: u8, blue: u8) -> Color32
// └── const helper to construct opaque rgb colors concisely in theme presets
pub const fn rgbColor(red: u8, green: u8, blue: u8) -> Color32 {
    // delegate directly to egui's const rgb constructor
    Color32::from_rgb(red, green, blue)
}

impl ThemePalette {
    // fn applyVisuals(&self, context: &egui::Context)
    // └── applies this palette's colors, rounding, and non-selectable ui labels to egui
    pub fn applyVisuals(&self, context: &egui::Context) {
        // start from egui's dark or light baseline visuals
        let mut visuals = if self.is_dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };

        // assign panel, window, zebra row, and input background fills
        visuals.panel_fill = self.bg_app;
        visuals.window_fill = self.bg_card;
        visuals.faint_bg_color = self.zebra_row;
        visuals.extreme_bg_color = self.input_bg;

        // assign default text and selection colors
        visuals.override_text_color = Some(self.text_primary);
        visuals.selection.bg_fill = self.select_bg;
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent);

        // style non-interactive labels and container surfaces
        visuals.widgets.noninteractive.bg_fill = self.bg_card;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.border);

        // style resting interactive controls
        visuals.widgets.inactive.bg_fill = self.btn_sec_bg;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.btn_sec_fg);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.btn_sec_outline);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

        // style hovered interactive controls with the accent border
        visuals.widgets.hovered.bg_fill = self.btn_sec_hover;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

        // style pressed or active interactive controls
        visuals.widgets.active.bg_fill = self.select_bg;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.text_primary);
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.accent);

        // round popup window corners to match our card style
        visuals.window_corner_radius = CornerRadius::same(12);

        // push the completed visuals struct into egui
        context.set_visuals(visuals);

        // prevent accidental text highlighting or copying on buttons and ui labels
        context.style_mut(|style| style.interaction.selectable_labels = false);
    }

    // fn apply_visuals(&self, context: &egui::Context)
    // └── compatibility wrapper during incremental refactor phases
    pub fn apply_visuals(&self, context: &egui::Context) {
        self.applyVisuals(context);
    }

    // fn cardFrame(&self) -> Frame
    // └── returns a standard rounded card container using the active palette
    pub fn cardFrame(&self) -> Frame {
        // build the card frame with border and comfortable inner padding
        Frame::new()
            .fill(self.bg_card)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(14))
    }

    // fn card_frame(&self) -> Frame
    // └── compatibility wrapper during incremental refactor phases
    pub fn card_frame(&self) -> Frame {
        self.cardFrame()
    }

    // fn subtleFrame(&self) -> Frame
    // └── returns a slightly recessed nested frame for inner sections
    pub fn subtleFrame(&self) -> Frame {
        // build the recessed frame with tighter padding
        Frame::new()
            .fill(self.bg_subtle)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(10))
    }

    // fn subtle_frame(&self) -> Frame
    // └── compatibility wrapper during incremental refactor phases
    pub fn subtle_frame(&self) -> Frame {
        self.subtleFrame()
    }
}

// shared tactile pill buttons, badges, and kpi stat cards

use crate::ui::theme::ThemePalette;
use eframe::egui::{
    Color32, CornerRadius, FontId, Frame, Margin, Pos2, Response, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

// fn lerpColor(first: Color32, second: Color32, amount: f32)
// └── linearly blends two rgba colors by amount clamped to 0..1
pub(crate) fn lerpColor(first: Color32, second: Color32, amount: f32) -> Color32 {
    let clamped = amount.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| -> u8 {
        ((a as f32) + ((b as f32) - (a as f32)) * clamped)
            .round()
            .clamp(0.0, 255.0) as u8
    };

    Color32::from_rgba_unmultiplied(
        mix(first.r(), second.r()),
        mix(first.g(), second.g()),
        mix(first.b(), second.b()),
        mix(first.a(), second.a()),
    )
}

// fn pillButton(ui, label, bg, hover_bg, fg, border, enabled)
// └── renders a rounded pebble pill button with hover glow, press offset, and top sheen
pub fn pillButton(
    ui: &mut Ui,
    label: &str,
    bg: Color32,
    hover_bg: Color32,
    fg: Color32,
    border: Stroke,
    enabled: bool,
) -> Response {
    let text_color = if enabled { fg } else { fg.gamma_multiply(0.5) };
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), FontId::proportional(12.5), text_color);
    let desired = Vec2::new((galley.size().x + 26.0).max(68.0), 28.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);

    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool_with_time(
            response.id.with("hover"),
            enabled && response.hovered(),
            0.12,
        );
        let pressed = enabled && response.is_pointer_button_down_on();
        let draw_rect = if pressed {
            rect.translate(Vec2::new(0.0, 1.0))
        } else {
            rect
        };

        let mut fill = if !enabled {
            bg.gamma_multiply(0.5)
        } else {
            lerpColor(bg, hover_bg, hover_t)
        };
        if pressed {
            fill = lerpColor(fill, Color32::BLACK, 0.14);
        }

        let radius = CornerRadius::same(14);
        if enabled && !pressed {
            let shadow_alpha = (18.0 + hover_t * 22.0) as u8;
            ui.painter().rect_filled(
                draw_rect.translate(Vec2::new(0.0, 1.5)),
                radius,
                Color32::from_black_alpha(shadow_alpha),
            );
        }

        ui.painter().rect_filled(draw_rect, radius, fill);

        // subtle top highlight sheen
        if enabled && !pressed {
            let sheen_alpha = (18.0 + hover_t * 20.0) as u8;
            ui.painter().line_segment(
                [
                    Pos2::new(draw_rect.left() + 10.0, draw_rect.top() + 1.5),
                    Pos2::new(draw_rect.right() - 10.0, draw_rect.top() + 1.5),
                ],
                Stroke::new(1.0_f32, Color32::from_white_alpha(sheen_alpha)),
            );
        }

        if border != Stroke::NONE {
            ui.painter()
                .rect_stroke(draw_rect, radius, border, StrokeKind::Inside);
        } else if hover_t > 0.05 {
            ui.painter().rect_stroke(
                draw_rect,
                radius,
                Stroke::new(1.0_f32, Color32::from_white_alpha((hover_t * 50.0) as u8)),
                StrokeKind::Inside,
            );
        }

        ui.painter().galley(
            Pos2::new(
                draw_rect.center().x - galley.size().x * 0.5,
                draw_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            text_color,
        );
    }

    response
}

// fn primaryPillBtn(ui, theme, label, enabled)
// └── renders an accent-filled primary action pill button
pub fn primaryPillBtn(ui: &mut Ui, theme: &ThemePalette, label: &str, enabled: bool) -> Response {
    pillButton(
        ui,
        label,
        theme.accent,
        theme.accent_hover,
        Color32::WHITE,
        Stroke::NONE,
        enabled,
    )
}

// fn secondaryPillBtn(ui, theme, label, enabled)
// └── renders an outlined secondary action pill button
pub fn secondaryPillBtn(
    ui: &mut Ui,
    theme: &ThemePalette,
    label: &str,
    enabled: bool,
) -> Response {
    pillButton(
        ui,
        label,
        theme.btn_sec_bg,
        theme.btn_sec_hover,
        theme.btn_sec_fg,
        Stroke::new(1.0_f32, theme.btn_sec_outline),
        enabled,
    )
}

// fn dangerPillBtn(ui, theme, label, enabled)
// └── renders a danger-colored pill button for stop or destructive actions
pub fn dangerPillBtn(ui: &mut Ui, theme: &ThemePalette, label: &str, enabled: bool) -> Response {
    pillButton(
        ui,
        label,
        theme.danger,
        theme.danger.gamma_multiply(0.82),
        Color32::WHITE,
        Stroke::NONE,
        enabled,
    )
}

// fn badgePill(ui, text, fill, fg, border)
// └── renders a compact non-clickable rounded status badge
pub fn badgePill(ui: &mut Ui, text: &str, fill: Color32, fg: Color32, border: Color32) {
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .font(FontId::proportional(11.5))
                    .strong()
                    .color(fg),
            );
        });
}

// fn drawKpiCard(ui, theme, title, value, subtitle, accent)
// └── renders a framed stat card showing one key metric and caption
pub fn drawKpiCard(
    ui: &mut Ui,
    theme: &ThemePalette,
    title: &str,
    value: String,
    subtitle: &str,
    accent: Color32,
) {
    theme.cardFrame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(title)
                .font(FontId::proportional(11.0))
                .strong()
                .color(theme.text_secondary),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(value)
                .font(FontId::proportional(22.0))
                .strong()
                .color(accent),
        );
        ui.add_space(2.0);
        ui.label(
            RichText::new(subtitle)
                .font(FontId::proportional(11.5))
                .color(theme.text_secondary),
        );
    });
}

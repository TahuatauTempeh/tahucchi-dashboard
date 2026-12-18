use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Response, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 {
        ((x as f32) + ((y as f32) - (x as f32)) * t).round().clamp(0.0, 255.0) as u8
    };
    Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), mix(a.a(), b.a()))
}

pub fn pill_button(
    ui: &mut Ui,
    label: &str,
    bg: Color32,
    hover_bg: Color32,
    fg: Color32,
    border: Stroke,
    enabled: bool,
) -> Response {
    let text_color = if enabled { fg } else { fg.gamma_multiply(0.5) };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(12.5), text_color);
    let desired = Vec2::new((galley.size().x + 26.0).max(68.0), 28.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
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
            lerp_color(bg, hover_bg, hover_t)
        };
        if pressed {
            fill = lerp_color(fill, Color32::BLACK, 0.14);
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

        // Subtle inner top sheen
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

pub fn primary_pill_btn(
    ui: &mut Ui,
    theme: &ThemePalette,
    label: &str,
    enabled: bool,
) -> Response {
    pill_button(
        ui,
        label,
        theme.accent,
        theme.accent_hover,
        Color32::WHITE,
        Stroke::NONE,
        enabled,
    )
}

pub fn secondary_pill_btn(
    ui: &mut Ui,
    theme: &ThemePalette,
    label: &str,
    enabled: bool,
) -> Response {
    pill_button(
        ui,
        label,
        theme.btn_sec_bg,
        theme.btn_sec_hover,
        theme.btn_sec_fg,
        Stroke::new(1.0_f32, theme.btn_sec_outline),
        enabled,
    )
}

pub fn danger_pill_btn(ui: &mut Ui, theme: &ThemePalette, label: &str, enabled: bool) -> Response {
    pill_button(
        ui,
        label,
        theme.danger,
        theme.danger.gamma_multiply(0.82),
        Color32::WHITE,
        Stroke::NONE,
        enabled,
    )
}

pub fn badge_pill(ui: &mut Ui, text: &str, fill: Color32, fg: Color32, border: Color32) {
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

pub fn draw_kpi_card(
    ui: &mut Ui,
    theme: &ThemePalette,
    title: &str,
    value: String,
    subtitle: &str,
    accent: Color32,
) {
    theme.card_frame().show(ui, |ui| {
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

pub fn segmented_nav(
    ui: &mut Ui,
    theme: &ThemePalette,
    tabs: &[&str],
    active_idx: Option<usize>,
) -> Option<usize> {
    let count = tabs.len().max(1);
    let track_width = 390.0_f32;
    let track_height = 34.0_f32;
    let pad = 4.0_f32;

    let (track_rect, _) =
        ui.allocate_exact_size(Vec2::new(track_width, track_height), Sense::hover());

    ui.painter()
        .rect_filled(track_rect, CornerRadius::same(17), theme.nav_track_bg);
    ui.painter().rect_stroke(
        track_rect,
        CornerRadius::same(17),
        Stroke::new(1.0_f32, theme.nav_track_border),
        StrokeKind::Inside,
    );

    let inner_w = track_rect.width() - pad * 2.0;
    let slot_w = inner_w / count as f32;

    if let Some(active) = active_idx {
        let anim_x = ui.ctx().animate_value_with_time(
            egui::Id::new("pebble_seg_nav_idx"),
            active as f32,
            0.18,
        );

        let ind_x = track_rect.left() + pad + anim_x * slot_w;
        let ind_rect = Rect::from_min_size(
            Pos2::new(ind_x, track_rect.top() + pad),
            Vec2::new(slot_w, track_height - pad * 2.0),
        );
        ui.painter()
            .rect_filled(ind_rect, CornerRadius::same(13), theme.nav_active_bg);
        ui.painter().rect_stroke(
            ind_rect,
            CornerRadius::same(13),
            Stroke::new(1.0_f32, theme.nav_active_border),
            StrokeKind::Inside,
        );
    }

    let mut clicked = None;
    for (idx, label) in tabs.iter().enumerate() {
        let slot_rect = Rect::from_min_size(
            Pos2::new(
                track_rect.left() + pad + idx as f32 * slot_w,
                track_rect.top() + pad,
            ),
            Vec2::new(slot_w, track_height - pad * 2.0),
        );
        let resp = ui.interact(
            slot_rect,
            egui::Id::new(("pebble_seg_tab", idx)),
            Sense::click(),
        );
        if resp.clicked() {
            clicked = Some(idx);
        }
        let fg = if active_idx == Some(idx) {
            theme.nav_active_fg
        } else if resp.hovered() {
            theme.nav_active_fg.gamma_multiply(0.9)
        } else {
            theme.nav_inactive_fg
        };
        let galley =
            ui.painter()
                .layout_no_wrap((*label).to_owned(), FontId::proportional(12.5), fg);
        ui.painter().galley(
            Pos2::new(
                slot_rect.center().x - galley.size().x * 0.5,
                slot_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            fg,
        );
    }

    clicked
}

pub fn gear_icon_btn(ui: &mut Ui, theme: &ThemePalette, active: bool) -> Response {
    let desired = Vec2::new(28.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool_with_time(
            response.id.with("gear_hover"),
            response.hovered(),
            0.12,
        );
        let pressed = response.is_pointer_button_down_on();
        let draw_rect = if pressed {
            rect.translate(Vec2::new(0.0, 1.0))
        } else {
            rect
        };

        let (fill, fg, border) = if active {
            (
                lerp_color(theme.accent, theme.accent_hover, hover_t),
                Color32::WHITE,
                Stroke::NONE,
            )
        } else {
            (
                lerp_color(theme.btn_sec_bg, theme.btn_sec_hover, hover_t),
                theme.btn_sec_fg,
                Stroke::new(
                    1.0_f32,
                    lerp_color(theme.btn_sec_outline, theme.accent, hover_t * 0.65),
                ),
            )
        };

        let radius = CornerRadius::same(14);
        if !pressed {
            ui.painter().rect_filled(
                draw_rect.translate(Vec2::new(0.0, 1.2)),
                radius,
                Color32::from_black_alpha((16.0 + hover_t * 20.0) as u8),
            );
        }
        ui.painter().rect_filled(draw_rect, radius, fill);
        if border != Stroke::NONE {
            ui.painter()
                .rect_stroke(draw_rect, radius, border, StrokeKind::Inside);
        }

        let center = draw_rect.center();
        for i in 0..8 {
            let angle = (i as f32) * std::f32::consts::FRAC_PI_4;
            let (s, c) = angle.sin_cos();
            let p0 = Pos2::new(center.x + c * 5.0, center.y + s * 5.0);
            let p1 = Pos2::new(center.x + c * 7.6, center.y + s * 7.6);
            ui.painter().line_segment([p0, p1], Stroke::new(2.2_f32, fg));
        }
        ui.painter()
            .circle_stroke(center, 5.2, Stroke::new(2.0_f32, fg));
        ui.painter().circle_filled(center, 2.2, fill);
    }
    response.on_hover_text("Settings")
}

// --- HELP ICON BUTTON ---
// Draws the round "?" button so each tab gets its own quick help popup
pub fn help_icon_btn(ui: &mut Ui, theme: &ThemePalette, active: bool) -> Response {
    let desired = Vec2::new(28.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool_with_time(
            response.id.with("help_hover"),
            response.hovered(),
            0.12,
        );
        let pressed = response.is_pointer_button_down_on();
        let draw_rect = if pressed {
            rect.translate(Vec2::new(0.0, 1.0))
        } else {
            rect
        };

        let (fill, fg, border) = if active {
            (
                lerp_color(theme.accent, theme.accent_hover, hover_t),
                Color32::WHITE,
                Stroke::NONE,
            )
        } else {
            (
                lerp_color(theme.btn_sec_bg, theme.btn_sec_hover, hover_t),
                theme.btn_sec_fg,
                Stroke::new(
                    1.0_f32,
                    lerp_color(theme.btn_sec_outline, theme.accent, hover_t * 0.65),
                ),
            )
        };

        let radius = CornerRadius::same(14);
        if !pressed {
            ui.painter().rect_filled(
                draw_rect.translate(Vec2::new(0.0, 1.2)),
                radius,
                Color32::from_black_alpha((16.0 + hover_t * 20.0) as u8),
            );
        }
        ui.painter().rect_filled(draw_rect, radius, fill);
        if border != Stroke::NONE {
            ui.painter()
                .rect_stroke(draw_rect, radius, border, StrokeKind::Inside);
        }

        let galley = ui
            .painter()
            .layout_no_wrap("?".to_owned(), FontId::proportional(14.0), fg);
        ui.painter().galley(
            Pos2::new(
                draw_rect.center().x - galley.size().x * 0.5,
                draw_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            fg,
        );
    }
    response.on_hover_text("Page Help")
}

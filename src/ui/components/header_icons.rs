// circular header icon buttons and spinning refresh pill button

use crate::ui::components::pill_buttons::lerpColor;
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Pos2, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};

// fn gearIconBtn(ui: &mut Ui, theme: &ThemePalette, active: bool)
// └── draws the 28x28 settings gear icon button in the top header
pub fn gearIconBtn(ui: &mut Ui, theme: &ThemePalette, active: bool) -> Response {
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
                lerpColor(theme.accent, theme.accent_hover, hover_t),
                Color32::WHITE,
                Stroke::NONE,
            )
        } else {
            (
                lerpColor(theme.btn_sec_bg, theme.btn_sec_hover, hover_t),
                theme.btn_sec_fg,
                Stroke::new(
                    1.0_f32,
                    lerpColor(theme.btn_sec_outline, theme.accent, hover_t * 0.65),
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
        for tooth in 0..8 {
            let angle = (tooth as f32) * std::f32::consts::FRAC_PI_4;
            let (sin_a, cos_a) = angle.sin_cos();
            let start = Pos2::new(center.x + cos_a * 5.0, center.y + sin_a * 5.0);
            let end = Pos2::new(center.x + cos_a * 7.6, center.y + sin_a * 7.6);
            ui.painter()
                .line_segment([start, end], Stroke::new(2.2_f32, fg));
        }
        ui.painter()
            .circle_stroke(center, 5.2, Stroke::new(2.0_f32, fg));
        ui.painter().circle_filled(center, 2.2, fill);
    }

    response.on_hover_text("Settings")
}

// fn helpIconBtn(ui: &mut Ui, theme: &ThemePalette, active: bool)
// └── draws the 28x28 question-mark button opening the active page help modal
pub fn helpIconBtn(ui: &mut Ui, theme: &ThemePalette, active: bool) -> Response {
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
                lerpColor(theme.accent, theme.accent_hover, hover_t),
                Color32::WHITE,
                Stroke::NONE,
            )
        } else {
            (
                lerpColor(theme.btn_sec_bg, theme.btn_sec_hover, hover_t),
                theme.btn_sec_fg,
                Stroke::new(
                    1.0_f32,
                    lerpColor(theme.btn_sec_outline, theme.accent, hover_t * 0.65),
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

// fn bellIconBtn(ui: &mut Ui, theme: &ThemePalette, active: bool, unread_count: usize)
// └── draws the 28x28 notification bell button with an optional unread count badge
pub fn bellIconBtn(
    ui: &mut Ui,
    theme: &ThemePalette,
    active: bool,
    unread_count: usize,
) -> Response {
    let desired = Vec2::new(28.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool_with_time(
            response.id.with("bell_hover"),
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
                lerpColor(theme.accent, theme.accent_hover, hover_t),
                Color32::WHITE,
                Stroke::NONE,
            )
        } else {
            (
                lerpColor(theme.btn_sec_bg, theme.btn_sec_hover, hover_t),
                theme.btn_sec_fg,
                Stroke::new(
                    1.0_f32,
                    lerpColor(theme.btn_sec_outline, theme.accent, hover_t * 0.65),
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

        // simple crisp bell dome and clapper centered in the button
        let center = draw_rect.center();
        let dome = vec![
            Pos2::new(center.x - 5.5, center.y + 3.0),
            Pos2::new(center.x - 4.0, center.y - 4.0),
            Pos2::new(center.x, center.y - 6.2),
            Pos2::new(center.x + 4.0, center.y - 4.0),
            Pos2::new(center.x + 5.5, center.y + 3.0),
        ];
        ui.painter()
            .add(egui::Shape::convex_polygon(dome, fg, Stroke::NONE));
        ui.painter().line_segment(
            [
                Pos2::new(center.x - 6.8, center.y + 3.0),
                Pos2::new(center.x + 6.8, center.y + 3.0),
            ],
            Stroke::new(1.8_f32, fg),
        );
        ui.painter()
            .circle_filled(Pos2::new(center.x, center.y + 5.6), 1.8, fg);

        // show red unread badge in the top-right corner when notifications are unread
        if unread_count > 0 {
            let badge_center = Pos2::new(draw_rect.right() - 4.0, draw_rect.top() + 5.0);
            ui.painter().circle_filled(badge_center, 6.2, theme.danger);
            let label = if unread_count > 9 {
                "9+".to_string()
            } else {
                unread_count.to_string()
            };
            let galley =
                ui.painter()
                    .layout_no_wrap(label, FontId::proportional(8.5), Color32::WHITE);
            ui.painter().galley(
                Pos2::new(
                    badge_center.x - galley.size().x * 0.5,
                    badge_center.y - galley.size().y * 0.5,
                ),
                galley,
                Color32::WHITE,
            );
        }
    }

    let tooltip = if unread_count > 0 {
        format!("Notifications ({unread_count} unread)")
    } else {
        "Notifications".to_string()
    };
    response.on_hover_text(tooltip)
}

// fn refreshPillBtn(ui: &mut Ui, theme: &ThemePalette, refresh_progress: f32)
// └── draws the refresh pill button whose circular arrow spins for 1.5s when triggered
pub fn refreshPillBtn(ui: &mut Ui, theme: &ThemePalette, refresh_progress: f32) -> Response {
    let spinning = refresh_progress > 0.01;
    let galley = ui.painter().layout_no_wrap(
        "Refresh".to_owned(),
        FontId::proportional(12.5),
        theme.btn_sec_fg,
    );
    let desired = Vec2::new((galley.size().x + 42.0).max(86.0), 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool_with_time(
            response.id.with("refresh_hover"),
            response.hovered(),
            0.12,
        );
        let pressed = response.is_pointer_button_down_on();
        let draw_rect = if pressed {
            rect.translate(Vec2::new(0.0, 1.0))
        } else {
            rect
        };
        let fill = if spinning {
            lerpColor(theme.btn_sec_bg, theme.select_bg, 0.5 + hover_t * 0.3)
        } else {
            lerpColor(theme.btn_sec_bg, theme.btn_sec_hover, hover_t)
        };
        let border = Stroke::new(
            1.0_f32,
            if spinning {
                theme.accent
            } else {
                lerpColor(theme.btn_sec_outline, theme.accent, hover_t * 0.5)
            },
        );
        let radius = CornerRadius::same(14);
        if !pressed {
            ui.painter().rect_filled(
                draw_rect.translate(Vec2::new(0.0, 1.2)),
                radius,
                Color32::from_black_alpha((16.0 + hover_t * 20.0) as u8),
            );
        }
        ui.painter().rect_filled(draw_rect, radius, fill);
        ui.painter()
            .rect_stroke(draw_rect, radius, border, StrokeKind::Inside);

        let icon_center = Pos2::new(draw_rect.left() + 14.0, draw_rect.center().y);
        let base_angle = if spinning {
            (1.0 - refresh_progress) * std::f32::consts::TAU * 2.0
        } else {
            0.0
        };
        let arc_radius = 5.5_f32;
        let arc_color = if spinning {
            theme.accent
        } else {
            theme.btn_sec_fg
        };
        let segments = 12_usize;
        let span = std::f32::consts::TAU * 0.76;
        let mut points = Vec::with_capacity(segments + 1);
        for index in 0..=segments {
            let angle = base_angle + (index as f32 / segments as f32) * span;
            points.push(Pos2::new(
                icon_center.x + angle.cos() * arc_radius,
                icon_center.y + angle.sin() * arc_radius,
            ));
        }
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(1.8_f32, arc_color)));

        let tip_angle = base_angle + span;
        let tip = Pos2::new(
            icon_center.x + tip_angle.cos() * arc_radius,
            icon_center.y + tip_angle.sin() * arc_radius,
        );
        let back_one = Pos2::new(
            tip.x + (tip_angle + 2.3).cos() * 4.0,
            tip.y + (tip_angle + 2.3).sin() * 4.0,
        );
        let back_two = Pos2::new(
            tip.x + (tip_angle + 0.9).cos() * 4.0,
            tip.y + (tip_angle + 0.9).sin() * 4.0,
        );
        ui.painter().add(egui::Shape::convex_polygon(
            vec![tip, back_one, back_two],
            arc_color,
            Stroke::NONE,
        ));

        ui.painter().galley(
            Pos2::new(
                draw_rect.left() + 25.0,
                draw_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            theme.btn_sec_fg,
        );
    }

    response.on_hover_text("Refresh data from Supabase / Discord")
}

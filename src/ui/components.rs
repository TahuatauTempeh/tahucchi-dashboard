// --- FILE PURPOSE ---
// Shared tactile Pebble UI components.
// Provides animated pill buttons, badges, KPI cards, the left-edge semi-circle radial nav menu,
// icon buttons (gear/help), and the Wispbyte startup sync loading screen.

use crate::app::message::AppMessage;
use crate::app::state::{AppState, NotificationKind, Route};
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

/// Renders the left-edge semi-circle radial tab switcher with a live mouse-tracking wedge highlight.
pub fn render_radial_nav(
    ctx: &egui::Context,
    state: &mut AppState,
    theme: &ThemePalette,
    reveal_t: f32,
    messages: &mut Vec<AppMessage>,
) {
    let target = if state.radial_nav_open { 1.0_f32 } else { 0.0_f32 };
    state.radial_anim += (target - state.radial_anim) * 0.24;
    if (target - state.radial_anim).abs() < 0.005 {
        state.radial_anim = target;
    }

    if state.radial_nav_open && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        messages.push(AppMessage::CloseRadialNav);
    }

    let screen = ctx.screen_rect();
    let hub = Pos2::new(screen.left(), screen.center().y);
    let anim = state.radial_anim;

    // 1. Translucent scrim while open (click outside to close)
    if anim > 0.02 {
        egui::Area::new(egui::Id::new("radial_nav_scrim"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                let alpha = (anim * if theme.is_dark { 120.0 } else { 52.0 }) as u8;
                let scrim_col = Color32::from_rgba_unmultiplied(
                    theme.text_primary.r(),
                    theme.text_primary.g(),
                    theme.text_primary.b(),
                    alpha,
                );
                ui.painter().rect_filled(rect, CornerRadius::ZERO, scrim_col);
                if resp.clicked() && state.radial_nav_open {
                    messages.push(AppMessage::CloseRadialNav);
                }
            });
    }

    // 2. Expanded semi-circle backdrop ring + live directional wedge + fanned tab pills
    if anim > 0.02 {
        let angles_deg: [f32; 5] = [-56.0, -28.0, 0.0, 28.0, 56.0];
        let icons: [&str; 5] = ["[O]", "[C]", "[*]", "[#]", "[%]"];
        let outer_r = 228.0 * anim;
        let inner_r = 44.0;
        let item_r = 148.0 * anim;

        // Compute which slice the mouse is pointing at
        let pointed_idx: Option<usize> = if state.radial_nav_open {
            ctx.pointer_hover_pos().and_then(|ptr| {
                let dx = ptr.x - hub.x;
                let dy = ptr.y - hub.y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dx < -8.0 || dist < 42.0 || dist > 255.0 {
                    return None;
                }
                let deg = dy.atan2(dx).to_degrees();
                if !(-86.0..=86.0).contains(&deg) {
                    return None;
                }
                angles_deg
                    .iter()
                    .enumerate()
                    .min_by(|a, b| (deg - *a.1).abs().total_cmp(&(deg - *b.1).abs()))
                    .map(|(i, _)| i)
            })
        } else {
            None
        };

        let area_size = Vec2::new(260.0, 480.0);
        egui::Area::new(egui::Id::new("radial_nav_arc"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(hub.x, hub.y - area_size.y * 0.5))
            .show(ctx, |ui| {
                let (arc_rect, arc_resp) = ui.allocate_exact_size(area_size, Sense::click());
                let painter = ui.painter_at(arc_rect);

                // Semi-circle backdrop disc
                let disc_col = Color32::from_rgba_unmultiplied(
                    theme.bg_sidebar.r(),
                    theme.bg_sidebar.g(),
                    theme.bg_sidebar.b(),
                    (anim * 238.0) as u8,
                );
                let ring_stroke = Stroke::new(1.5_f32, theme.border.gamma_multiply(anim));
                let mut disc_pts = Vec::with_capacity(38);
                disc_pts.push(hub);
                for step in 0..=36 {
                    let a = (-90.0_f32 + (step as f32) * 5.0).to_radians();
                    disc_pts.push(Pos2::new(hub.x + a.cos() * outer_r, hub.y + a.sin() * outer_r));
                }
                painter.add(egui::Shape::convex_polygon(disc_pts, disc_col, ring_stroke));

                // Subtle inner dashed guide arc
                let guide_r = (outer_r - 24.0).max(inner_r);
                for step in 0..24 {
                    if step % 2 == 1 {
                        continue;
                    }
                    let a0 = (-84.0_f32 + step as f32 * 7.0).to_radians();
                    let a1 = (-84.0_f32 + (step as f32 + 1.0) * 7.0).to_radians();
                    painter.line_segment(
                        [
                            Pos2::new(hub.x + a0.cos() * guide_r, hub.y + a0.sin() * guide_r),
                            Pos2::new(hub.x + a1.cos() * guide_r, hub.y + a1.sin() * guide_r),
                        ],
                        Stroke::new(1.0_f32, theme.accent.gamma_multiply(0.35 * anim)),
                    );
                }

                // Live mouse-tracking 28° directional wedge highlight + guide ray
                if let Some(pidx) = pointed_idx {
                    let center_deg = angles_deg[pidx];
                    let half_span = 14.0_f32;
                    let segs = 12usize;
                    let mut wedge = Vec::with_capacity((segs + 1) * 2);
                    for s in 0..=segs {
                        let a = (center_deg - half_span
                            + (half_span * 2.0) * (s as f32 / segs as f32))
                            .to_radians();
                        wedge.push(Pos2::new(
                            hub.x + a.cos() * (outer_r - 2.0),
                            hub.y + a.sin() * (outer_r - 2.0),
                        ));
                    }
                    for s in (0..=segs).rev() {
                        let a = (center_deg - half_span
                            + (half_span * 2.0) * (s as f32 / segs as f32))
                            .to_radians();
                        wedge.push(Pos2::new(
                            hub.x + a.cos() * inner_r,
                            hub.y + a.sin() * inner_r,
                        ));
                    }
                    painter.add(egui::Shape::convex_polygon(
                        wedge,
                        theme.accent.gamma_multiply(0.24 * anim),
                        Stroke::new(1.5_f32, theme.accent.gamma_multiply(0.65 * anim)),
                    ));
                    let center_rad = center_deg.to_radians();
                    for dash in 0..8 {
                        if dash % 2 == 1 {
                            continue;
                        }
                        let r0 = inner_r + dash as f32 * 11.0;
                        let r1 = (r0 + 7.0).min(item_r);
                        painter.line_segment(
                            [
                                Pos2::new(hub.x + center_rad.cos() * r0, hub.y + center_rad.sin() * r0),
                                Pos2::new(hub.x + center_rad.cos() * r1, hub.y + center_rad.sin() * r1),
                            ],
                            Stroke::new(1.5_f32, theme.accent.gamma_multiply(0.6 * anim)),
                        );
                    }
                }

                // Fanned tab pills
                let active_nav = state.active_route.nav_index();
                let mut item_clicked = None;
                for (idx, deg) in angles_deg.iter().enumerate() {
                    let rad = deg.to_radians();
                    let cx = hub.x + rad.cos() * item_r;
                    let cy = hub.y + rad.sin() * item_r;
                    let is_active = active_nav == Some(idx);
                    let is_pointed = pointed_idx == Some(idx);
                    let label = format!("{} {}", icons[idx], Route::LABELS[idx]);
                    let fg = if is_active {
                        Color32::WHITE
                    } else {
                        theme.text_primary
                    };
                    let font_sz = if is_pointed { 12.0 } else { 11.0 };
                    let galley = painter.layout_no_wrap(label, FontId::proportional(font_sz), fg);
                    let pill_size = Vec2::new(galley.size().x + 20.0, 28.0);
                    let pill_rect = Rect::from_center_size(Pos2::new(cx, cy), pill_size);

                    let fill = if is_active {
                        theme.accent.gamma_multiply(anim)
                    } else if is_pointed {
                        theme.select_bg.gamma_multiply(anim)
                    } else {
                        theme.bg_card.gamma_multiply(anim)
                    };
                    let border = if is_pointed || is_active {
                        Stroke::new(2.0_f32, theme.accent.gamma_multiply(anim))
                    } else {
                        Stroke::new(1.0_f32, theme.border.gamma_multiply(anim))
                    };
                    if is_pointed {
                        painter.rect_filled(
                            pill_rect.expand(3.0),
                            CornerRadius::same(16),
                            theme.accent.gamma_multiply(0.18 * anim),
                        );
                    }
                    painter.rect_filled(pill_rect, CornerRadius::same(14), fill);
                    painter.rect_stroke(pill_rect, CornerRadius::same(14), border, StrokeKind::Inside);
                    painter.galley(
                        Pos2::new(
                            pill_rect.center().x - galley.size().x * 0.5,
                            pill_rect.center().y - galley.size().y * 0.5,
                        ),
                        galley,
                        fg.gamma_multiply(anim),
                    );

                    let resp = ui.interact(
                        pill_rect,
                        egui::Id::new(("radial_tab_pill", idx)),
                        Sense::click(),
                    );
                    if resp.clicked() {
                        item_clicked = Some(idx);
                    }
                }

                // Clean center hub semi-circle with subtle close mark (replaces docked trigger while open)
                let hub_r = inner_r * anim;
                let mut hub_pts = Vec::with_capacity(20);
                hub_pts.push(hub);
                for step in 0..=18 {
                    let a = (-90.0_f32 + (step as f32) * 10.0).to_radians();
                    hub_pts.push(Pos2::new(hub.x + a.cos() * hub_r, hub.y + a.sin() * hub_r));
                }
                let hub_col = theme.accent.gamma_multiply(anim);
                painter.add(egui::Shape::convex_polygon(
                    hub_pts,
                    hub_col,
                    Stroke::new(1.5_f32, theme.border.gamma_multiply(anim)),
                ));
                let x_galley = painter.layout_no_wrap(
                    "×".to_owned(),
                    FontId::proportional(16.0),
                    Color32::WHITE.gamma_multiply(anim),
                );
                painter.galley(
                    Pos2::new(
                        hub.x + hub_r * 0.42 - x_galley.size().x * 0.5,
                        hub.y - x_galley.size().y * 0.5,
                    ),
                    x_galley,
                    Color32::WHITE.gamma_multiply(anim),
                );
                let hub_rect = Rect::from_min_max(
                    Pos2::new(hub.x, hub.y - hub_r),
                    Pos2::new(hub.x + hub_r, hub.y + hub_r),
                );
                let hub_resp = ui.interact(
                    hub_rect,
                    egui::Id::new("radial_nav_hub_close"),
                    Sense::click(),
                );

                if let Some(idx) = item_clicked {
                    messages.push(AppMessage::Navigate(Route::from_index(idx)));
                    messages.push(AppMessage::CloseRadialNav);
                } else if hub_resp.on_hover_text("Close navigation").clicked() {
                    messages.push(AppMessage::CloseRadialNav);
                } else if arc_resp.clicked() {
                    if let Some(pidx) = pointed_idx {
                        messages.push(AppMessage::Navigate(Route::from_index(pidx)));
                        messages.push(AppMessage::CloseRadialNav);
                    }
                }
            });
    }

    // 3. Docked left-edge semi-circle trigger (hidden completely while radial menu is open)
    if !state.radial_nav_open && anim < 0.05 {
        let trig_w = 52.0;
        let trig_h = 104.0;
        let slide_x = hub.x - (1.0 - reveal_t.clamp(0.0, 1.0)) * 56.0;
        egui::Area::new(egui::Id::new("radial_nav_trigger"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(slide_x, hub.y - trig_h * 0.5))
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(trig_w, trig_h), Sense::click());
                let hovered = resp.hovered();
                let draw_w = if hovered { rect.width() + 4.0 } else { rect.width() };
                let draw_rect = Rect::from_min_size(rect.min, Vec2::new(draw_w, rect.height()));
                let corner = CornerRadius {
                    nw: 0,
                    sw: 0,
                    ne: 52,
                    se: 52,
                };
                let fill = if hovered {
                    theme.select_bg
                } else {
                    theme.bg_card
                };
                let fg = theme.text_primary;
                ui.painter().rect_filled(draw_rect, corner, fill);
                ui.painter().rect_stroke(
                    draw_rect,
                    corner,
                    Stroke::new(2.0_f32, theme.accent),
                    StrokeKind::Inside,
                );
                // Tiny radial indicator dot
                ui.painter().circle_filled(
                    Pos2::new(draw_rect.left() + 8.0, draw_rect.top() + 18.0),
                    3.0,
                    theme.accent,
                );

                let active_label = state.active_route.label();
                let short = match state.active_route {
                    Route::Overview => "OVR",
                    Route::Chats => "CHT",
                    Route::Customize => "CST",
                    Route::Servers => "SRV",
                    Route::Usage => "USG",
                    Route::Settings => "SET",
                };
                let galley = ui
                    .painter()
                    .layout_no_wrap(short.to_owned(), FontId::proportional(11.0), fg);
                ui.painter().galley(
                    Pos2::new(
                        draw_rect.center().x - galley.size().x * 0.5 - 2.0,
                        draw_rect.center().y - galley.size().y * 0.5 - 7.0,
                    ),
                    galley,
                    fg,
                );
                let h_galley = ui
                    .painter()
                    .layout_no_wrap(">".to_owned(), FontId::proportional(12.0), fg);
                ui.painter().galley(
                    Pos2::new(
                        draw_rect.center().x - h_galley.size().x * 0.5 - 2.0,
                        draw_rect.center().y - h_galley.size().y * 0.5 + 10.0,
                    ),
                    h_galley,
                    fg,
                );

                if resp
                    .on_hover_text(format!("Active: {active_label} — click to switch tabs"))
                    .clicked()
                {
                    messages.push(AppMessage::ToggleRadialNav);
                }
            });
    }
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

/* ---------- NOTIFICATION BELL BUTTON ---------- */

// bell_icon_btn(ui, theme, active, unread_count) -> Response
// └── draws the round 28x28 header bell button with an unread count badge
pub fn bell_icon_btn(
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

        // simple crisp bell shape in the center of the circle
        let c = draw_rect.center();
        let dome = vec![
            Pos2::new(c.x - 5.5, c.y + 3.0),
            Pos2::new(c.x - 4.0, c.y - 4.0),
            Pos2::new(c.x, c.y - 6.2),
            Pos2::new(c.x + 4.0, c.y - 4.0),
            Pos2::new(c.x + 5.5, c.y + 3.0),
        ];
        ui.painter()
            .add(egui::Shape::convex_polygon(dome, fg, Stroke::NONE));
        ui.painter().line_segment(
            [Pos2::new(c.x - 6.8, c.y + 3.0), Pos2::new(c.x + 6.8, c.y + 3.0)],
            Stroke::new(1.8_f32, fg),
        );
        ui.painter().circle_filled(Pos2::new(c.x, c.y + 5.6), 1.8, fg);

        // red unread dot / count badge on the top-right corner when unread > 0
        if unread_count > 0 {
            let badge_center = Pos2::new(draw_rect.right() - 4.0, draw_rect.top() + 5.0);
            ui.painter()
                .circle_filled(badge_center, 6.2, theme.danger);
            let txt = if unread_count > 9 {
                "9+".to_string()
            } else {
                unread_count.to_string()
            };
            let galley = ui
                .painter()
                .layout_no_wrap(txt, FontId::proportional(8.5), Color32::WHITE);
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
    let tip = if unread_count > 0 {
        format!("Notifications ({unread_count} unread)")
    } else {
        "Notifications".to_string()
    };
    response.on_hover_text(tip)
}

/* ---------- ANIMATED REFRESH PILL BUTTON ---------- */

// refresh_pill_btn(ui, theme, refresh_progress) -> Response
// └── pill button with a spinning circular arrow that animates smoothly for 1.5s when clicked
pub fn refresh_pill_btn(ui: &mut Ui, theme: &ThemePalette, refresh_progress: f32) -> Response {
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
            lerp_color(theme.btn_sec_bg, theme.select_bg, 0.5 + hover_t * 0.3)
        } else {
            lerp_color(theme.btn_sec_bg, theme.btn_sec_hover, hover_t)
        };
        let border = Stroke::new(
            1.0_f32,
            if spinning {
                theme.accent
            } else {
                lerp_color(theme.btn_sec_outline, theme.accent, hover_t * 0.5)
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

        // rotating arc + arrow tip on the left side of the label (2 full spins over 1.5s)
        let icon_center = Pos2::new(draw_rect.left() + 14.0, draw_rect.center().y);
        let base_ang = if spinning {
            (1.0 - refresh_progress) * std::f32::consts::TAU * 2.0
        } else {
            0.0
        };
        let arc_r = 5.5_f32;
        let arc_col = if spinning {
            theme.accent
        } else {
            theme.btn_sec_fg
        };
        let segs = 12usize;
        let span = std::f32::consts::TAU * 0.76;
        let mut pts = Vec::with_capacity(segs + 1);
        for i in 0..=segs {
            let a = base_ang + (i as f32 / segs as f32) * span;
            pts.push(Pos2::new(
                icon_center.x + a.cos() * arc_r,
                icon_center.y + a.sin() * arc_r,
            ));
        }
        ui.painter()
            .add(egui::Shape::line(pts, Stroke::new(1.8_f32, arc_col)));
        let tip_a = base_ang + span;
        let tip = Pos2::new(
            icon_center.x + tip_a.cos() * arc_r,
            icon_center.y + tip_a.sin() * arc_r,
        );
        let back1 = Pos2::new(
            tip.x + (tip_a + 2.3).cos() * 4.0,
            tip.y + (tip_a + 2.3).sin() * 4.0,
        );
        let back2 = Pos2::new(
            tip.x + (tip_a + 0.9).cos() * 4.0,
            tip.y + (tip_a + 0.9).sin() * 4.0,
        );
        ui.painter().add(egui::Shape::convex_polygon(
            vec![tip, back1, back2],
            arc_col,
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

/* ---------- NOTIFICATION CENTER POPUP ---------- */

// render_notifications_popup(ctx, state, theme, messages)
// └── shows the top-right bell dropdown with clickable notifications, dismiss buttons, and Clear All
pub fn render_notifications_popup(
    ctx: &egui::Context,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    if !state.show_notifications_popup {
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        messages.push(AppMessage::CloseNotificationsPopup);
        return;
    }

    let screen = ctx.screen_rect();
    // translucent scrim behind the popup so clicking outside closes it
    egui::Area::new(egui::Id::new("notifications_popup_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let scrim_col = Color32::from_rgba_unmultiplied(
                theme.text_primary.r(),
                theme.text_primary.g(),
                theme.text_primary.b(),
                if theme.is_dark { 80 } else { 32 },
            );
            ui.painter().rect_filled(rect, CornerRadius::ZERO, scrim_col);
            if resp.clicked() {
                messages.push(AppMessage::CloseNotificationsPopup);
            }
        });

    let popup_w = 360.0_f32;
    let anchor_pos = Pos2::new((screen.right() - popup_w - 16.0).max(16.0), screen.top() + 56.0);
    egui::Area::new(egui::Id::new("notifications_popup_card"))
        .order(egui::Order::Foreground)
        .fixed_pos(anchor_pos)
        .show(ctx, |ui| {
            Frame::new()
                .fill(theme.bg_card)
                .stroke(Stroke::new(1.5_f32, theme.border))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(popup_w - 24.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Notifications")
                                    .font(FontId::proportional(14.0))
                                    .strong()
                                    .color(theme.text_primary),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if secondary_pill_btn(ui, theme, "Close", true).clicked() {
                                    messages.push(AppMessage::CloseNotificationsPopup);
                                }
                                if !state.notifications.is_empty()
                                    && secondary_pill_btn(ui, theme, "Clear All", true).clicked()
                                {
                                    messages.push(AppMessage::ClearNotifications);
                                }
                            });
                        });
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);

                        if state.notifications.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(16.0);
                                ui.label(
                                    RichText::new("No notifications right now.")
                                        .font(FontId::proportional(12.0))
                                        .color(theme.text_secondary),
                                );
                                ui.add_space(16.0);
                            });
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("notifications_list_scroll")
                                .max_height(320.0)
                                .show(ui, |ui| {
                                    for item in &state.notifications {
                                        let (tag, accent) = match item.kind {
                                            NotificationKind::Update => ("UPDATE", theme.accent),
                                            NotificationKind::Error => ("ERROR", theme.danger),
                                            NotificationKind::Warning => ("WARN", theme.warning),
                                            NotificationKind::Info => ("INFO", theme.success),
                                        };
                                        Frame::new()
                                            .fill(theme.bg_subtle)
                                            .stroke(Stroke::new(1.0_f32, theme.border))
                                            .corner_radius(CornerRadius::same(10))
                                            .inner_margin(Margin::symmetric(10, 8))
                                            .show(ui, |ui| {
                                                ui.set_width((ui.available_width() - 2.0).max(200.0));
                                                ui.vertical(|ui| {
                                                    ui.horizontal(|ui| {
                                                        badge_pill(
                                                            ui,
                                                            tag,
                                                            theme.bg_card,
                                                            accent,
                                                            accent,
                                                        );
                                                        ui.label(
                                                            RichText::new(&item.timestamp)
                                                                .font(FontId::proportional(10.0))
                                                                .color(theme.text_secondary),
                                                        );
                                                        ui.with_layout(
                                                            egui::Layout::right_to_left(
                                                                egui::Align::Center,
                                                            ),
                                                            |ui| {
                                                                if ui
                                                                    .small_button("×")
                                                                    .on_hover_text("Dismiss")
                                                                    .clicked()
                                                                {
                                                                    messages.push(
                                                                        AppMessage::DismissNotification(
                                                                            item.id,
                                                                        ),
                                                                    );
                                                                }
                                                            },
                                                        );
                                                    });
                                                    ui.add_space(4.0);
                                                    let title_resp = ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&item.title)
                                                                .font(FontId::proportional(12.0))
                                                                .strong()
                                                                .color(theme.text_primary),
                                                        )
                                                        .wrap()
                                                        .sense(Sense::click()),
                                                    );
                                                    let body_resp = ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&item.body)
                                                                .font(FontId::proportional(11.0))
                                                                .color(theme.text_secondary),
                                                        )
                                                        .wrap()
                                                        .sense(Sense::click()),
                                                    );
                                                    if title_resp.clicked() || body_resp.clicked() {
                                                        messages.push(
                                                            AppMessage::ClickNotification(item.id),
                                                        );
                                                    }
                                                });
                                            });
                                        ui.add_space(6.0);
                                    }
                                });
                        }
                    });
                });
        });
}

/* ---------- SWIPEABLE TOP NOTIFICATION TOAST ---------- */

// render_top_toasts(ctx, state, theme, messages)
// └── pops the newest notification down from the top edge; swipe left or right to dismiss it
pub fn render_top_toasts(
    ctx: &egui::Context,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    // find the newest notification that hasn't been dismissed and is still under 6.5s old
    let Some(idx) = state.notifications.iter().position(|n| {
        !n.toast_dismissed && n.toast_shown_at.elapsed() < std::time::Duration::from_millis(6500)
    }) else {
        return;
    };

    let dt = ctx.input(|i| i.unstable_dt).clamp(0.001, 0.05);
    let item = &mut state.notifications[idx];
    let age = item.toast_shown_at.elapsed().as_secs_f32();
    // slide smoothly down from above the window during the first 0.35s
    let enter_t = (age / 0.35_f32).clamp(0.0, 1.0);
    let ease_in = 1.0 - (1.0 - enter_t).powi(3);
    // fade out nicely during the last 0.6s
    let exit_alpha = if age > 5.9 {
        ((6.5 - age) / 0.6).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let drag_fade = (1.0 - (item.toast_drag_x.abs() / 160.0)).clamp(0.15, 1.0);
    let alpha = (ease_in * exit_alpha * drag_fade).clamp(0.0, 1.0);

    let (tag, accent) = match item.kind {
        NotificationKind::Update => ("UPDATE", theme.accent),
        NotificationKind::Error => ("ERROR", theme.danger),
        NotificationKind::Warning => ("WARN", theme.warning),
        NotificationKind::Info => ("INFO", theme.success),
    };

    let screen = ctx.screen_rect();
    let toast_w = 340.0_f32.min((screen.width() - 32.0).max(220.0));
    let base_x = screen.center().x - toast_w * 0.5 + item.toast_drag_x;
    let base_y = screen.top() - 68.0 + ease_in * 80.0;
    let toast_id = item.id;
    let title = item.title.clone();
    let body = item.body.clone();

    let mut dragged = false;
    let mut drag_stopped = false;
    let mut clicked = false;
    let mut dismiss_clicked = false;

    egui::Area::new(egui::Id::new(("top_toast_area", toast_id)))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::new(base_x, base_y))
        .show(ctx, |ui| {
            ui.multiply_opacity(alpha);
            let frame_resp = Frame::new()
                .fill(theme.bg_card)
                .stroke(Stroke::new(1.5_f32, accent))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(toast_w - 24.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            badge_pill(ui, tag, theme.bg_subtle, accent, accent);
                            ui.label(
                                RichText::new("swipe ← / → to dismiss")
                                    .font(FontId::proportional(9.5))
                                    .color(theme.text_secondary),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("×").clicked() {
                                    dismiss_clicked = true;
                                }
                            });
                        });
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(&title)
                                .font(FontId::proportional(12.0))
                                .strong()
                                .color(theme.text_primary),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(&body)
                                    .font(FontId::proportional(11.0))
                                    .color(theme.text_secondary),
                            )
                            .wrap(),
                        );
                    });
                });

            let interact = ui.interact(
                frame_resp.response.rect,
                egui::Id::new(("top_toast_drag", toast_id)),
                Sense::click_and_drag(),
            );
            if interact.dragged() {
                item.toast_drag_x += interact.drag_delta().x;
                dragged = true;
            }
            if interact.drag_stopped() {
                drag_stopped = true;
            }
            if interact.clicked() && item.toast_drag_x.abs() < 6.0 {
                clicked = true;
            }
        });

    if dismiss_clicked {
        messages.push(AppMessage::DismissToast(toast_id));
    } else if clicked {
        messages.push(AppMessage::ClickNotification(toast_id));
    } else if drag_stopped && item.toast_drag_x.abs() > 64.0 {
        messages.push(AppMessage::DismissToast(toast_id));
    } else if !dragged && item.toast_drag_x.abs() > 0.5 {
        // spring gently back to center if released before the swipe threshold
        let spring = (1.0 - dt * 12.0).clamp(0.0, 1.0);
        item.toast_drag_x *= spring;
        if item.toast_drag_x.abs() < 0.8 {
            item.toast_drag_x = 0.0;
        }
    }
}

// --- STARTUP WISPBYTE SYNC LOADING SCREEN ---
// Simple pixelated rotating circle with Tahucchi's pixelated profile picture spinning in the center.
pub fn render_sync_loading_screen(
    ctx: &egui::Context,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let dt = ctx.input(|i| i.unstable_dt).clamp(0.001, 0.05);
    let target = if state.startup_sync_pending {
        1.0_f32
    } else {
        0.0_f32
    };
    if state.startup_sync_fade < target {
        state.startup_sync_fade = (state.startup_sync_fade + dt / 0.18).min(1.0);
    } else if state.startup_sync_fade > target {
        state.startup_sync_fade = (state.startup_sync_fade - dt / 0.52).max(0.0);
        if state.startup_sync_fade < 0.008 {
            state.startup_sync_fade = 0.0;
        }
    }
    let fade = state.startup_sync_fade;
    if fade <= 0.005 {
        return;
    }
    let ease_fade = fade * fade;
    let exit_p = if state.startup_sync_pending {
        0.0_f32
    } else {
        (1.0 - fade).clamp(0.0, 1.0)
    };

    // Prefer Tahucchi's pixelated Discord avatar; fall back to a crisp 24×24 crop of the Live2D GIF.
    crate::ui::views::chats::ensure_pixelated_bot_avatar(ctx, state);
    if state.bot_avatar_texture.is_none() && state.sync_fallback_avatar.is_none() {
        const FALLBACK_GIF: &[u8] = include_bytes!("../../assets/tahucchi_live2d.gif");
        if let Ok(frames) = crate::services::mascot_service::decode_gif_frames(FALLBACK_GIF) {
            if let Some(f0) = frames.first() {
                if f0.width > 0 && f0.height > 0 && f0.rgba.len() >= f0.width * f0.height * 4 {
                    let side = f0.width.min(f0.height);
                    let x0 = (f0.width - side) / 2;
                    let y0 = (f0.height - side) / 2;
                    let mut crop = vec![0u8; side * side * 4];
                    for y in 0..side {
                        let src_row = ((y0 + y) * f0.width + x0) * 4;
                        let dst_row = y * side * 4;
                        crop[dst_row..dst_row + side * 4]
                            .copy_from_slice(&f0.rgba[src_row..src_row + side * 4]);
                    }
                    let pix = crate::ui::views::chats::pixelate_rgba_nearest(&crop, side, side, 24);
                    let img = egui::ColorImage::from_rgba_unmultiplied([24, 24], &pix);
                    state.sync_fallback_avatar = Some(ctx.load_texture(
                        "tahucchi_sync_fallback_px",
                        img,
                        egui::TextureOptions::NEAREST,
                    ));
                }
            }
        }
    }

    let screen = ctx.screen_rect();
    let center = screen.center();
    let t = ctx.input(|i| i.time) as f32;
    let has_err = state.startup_sync_error.is_some();
    let show_actions =
        has_err || state.startup_sync_started_at.elapsed() >= std::time::Duration::from_secs(12);

    egui::Area::new(egui::Id::new("startup_sync_overlay"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let sense = if state.startup_sync_pending {
                Sense::click()
            } else {
                Sense::hover()
            };
            let (rect, _resp) = ui.allocate_exact_size(screen.size(), sense);
            let painter = ui.painter();

            // Solid themed backdrop fading out smoothly once leaving the loading screen
            let bg = Color32::from_rgba_unmultiplied(
                theme.bg_app.r(),
                theme.bg_app.g(),
                theme.bg_app.b(),
                (ease_fade * 255.0) as u8,
            );
            painter.rect_filled(rect, CornerRadius::ZERO, bg);

            // 1. Wavy "Tahu" app title above the circular text (waves up and down every 3.2s)
            let ring_base = if has_err { theme.danger } else { theme.accent };
            let title_chars = ['T', 'a', 'h', 'u'];
            let title_font = FontId::proportional(26.0);
            let title_fg = theme.text_primary.gamma_multiply(ease_fade);
            let title_shadow = theme.accent.gamma_multiply(0.35 * ease_fade);
            let title_galleys: Vec<_> = title_chars
                .iter()
                .map(|ch| painter.layout_no_wrap(ch.to_string(), title_font.clone(), title_fg))
                .collect();
            let shadow_galleys: Vec<_> = title_chars
                .iter()
                .map(|ch| painter.layout_no_wrap(ch.to_string(), title_font.clone(), title_shadow))
                .collect();
            let letter_gap = 4.0_f32;
            let total_w: f32 = title_galleys.iter().map(|g| g.size().x).sum::<f32>()
                + letter_gap * ((title_chars.len() - 1) as f32);
            let mut cursor_x = center.x - total_w * 0.5;
            let base_y = center.y - 122.0_f32 - exit_p * 26.0_f32;
            let wave_cycle = t % 3.2_f32;
            for (i, (g, sg)) in title_galleys
                .into_iter()
                .zip(shadow_galleys.into_iter())
                .enumerate()
            {
                let gw = g.size().x;
                let local = wave_cycle - (i as f32) * 0.14_f32;
                let wave_y = if (0.0..=0.55).contains(&local) {
                    -((local / 0.55_f32) * std::f32::consts::PI).sin() * 10.0_f32
                } else {
                    0.0_f32
                };
                let pos = Pos2::new(cursor_x, base_y + wave_y);
                painter.galley(Pos2::new(pos.x + 2.0, pos.y + 2.0), sg, title_shadow);
                painter.galley(pos, g, title_fg);
                cursor_x += gw + letter_gap;
            }

            // 2. Spinning pixelated Tahucchi avatar rotating along the Y axis (3D coin-flip effect)
            let half = 26.0_f32 * (1.0 + exit_p * 0.24);
            let angle_y = t * 2.4_f32;
            let (sin_y, cos_y) = angle_y.sin_cos();
            let width_scale = cos_y.abs().max(0.06);
            let hx = half * width_scale;
            let persp = sin_y * 4.5_f32;

            // Subtle pixel frame backing flipping seamlessly with the avatar
            let frame_half = half + 4.0;
            let frame_hx = frame_half * width_scale;
            let frame_persp = sin_y * 5.0_f32;
            let frame_pts = vec![
                Pos2::new(center.x - frame_hx, center.y - frame_half - frame_persp),
                Pos2::new(center.x + frame_hx, center.y - frame_half + frame_persp),
                Pos2::new(center.x + frame_hx, center.y + frame_half - frame_persp),
                Pos2::new(center.x - frame_hx, center.y + frame_half + frame_persp),
            ];
            painter.add(egui::Shape::convex_polygon(
                frame_pts,
                theme.bg_card.gamma_multiply(ease_fade),
                Stroke::new(2.0_f32, ring_base.gamma_multiply(ease_fade)),
            ));

            if let Some(tex) = state
                .bot_avatar_texture
                .as_ref()
                .or(state.sync_fallback_avatar.as_ref())
            {
                let tint = Color32::from_white_alpha((ease_fade * 255.0) as u8);
                let u_left = if cos_y >= 0.0 { 0.0_f32 } else { 1.0_f32 };
                let u_right = 1.0_f32 - u_left;
                let mut mesh = egui::Mesh::with_texture(tex.id());
                mesh.vertices = vec![
                    egui::epaint::Vertex {
                        pos: Pos2::new(center.x - hx, center.y - half - persp),
                        uv: Pos2::new(u_left, 0.0),
                        color: tint,
                    },
                    egui::epaint::Vertex {
                        pos: Pos2::new(center.x + hx, center.y - half + persp),
                        uv: Pos2::new(u_right, 0.0),
                        color: tint,
                    },
                    egui::epaint::Vertex {
                        pos: Pos2::new(center.x + hx, center.y + half - persp),
                        uv: Pos2::new(u_right, 1.0),
                        color: tint,
                    },
                    egui::epaint::Vertex {
                        pos: Pos2::new(center.x - hx, center.y + half + persp),
                        uv: Pos2::new(u_left, 1.0),
                        color: tint,
                    },
                ];
                mesh.indices = vec![0, 1, 2, 0, 2, 3];
                painter.add(egui::Shape::mesh(mesh));
            }

            // 3. 2D circular rotating "please wait a moment..." text orbiting the center
            let fg = if has_err {
                theme.danger
            } else {
                theme.text_primary
            }
            .gamma_multiply(ease_fade);
            let ring_text: Vec<char> = "please wait a moment...   ".chars().collect();
            let text_r = 72.0_f32 + exit_p * 34.0_f32;
            let base_angle = t * 0.75_f32;
            let n_chars = ring_text.len() as f32;
            for (idx, ch) in ring_text.iter().enumerate() {
                if *ch == ' ' {
                    continue;
                }
                let a = base_angle
                    + (idx as f32 / n_chars) * std::f32::consts::TAU
                    - std::f32::consts::FRAC_PI_2;
                let cx = center.x + a.cos() * text_r;
                let cy = center.y + a.sin() * text_r;
                let theta = a + std::f32::consts::FRAC_PI_2;
                let galley =
                    painter.layout_no_wrap(ch.to_string(), FontId::proportional(12.0), fg);
                let gw = galley.size().x;
                let gh = galley.size().y;
                let (st, ct) = theta.sin_cos();
                let pos = Pos2::new(
                    cx - (gw * 0.5 * ct - gh * 0.5 * st),
                    cy - (gw * 0.5 * st + gh * 0.5 * ct),
                );
                let ts = egui::epaint::TextShape::new(pos, galley, fg).with_angle(theta);
                painter.add(egui::Shape::Text(ts));
            }

            // Optional error hint below the circular text ring
            if has_err {
                let err_galley = painter.layout_no_wrap(
                    "Waiting for Wispbyte server...".to_string(),
                    FontId::proportional(12.0),
                    fg,
                );
                painter.galley(
                    Pos2::new(center.x - err_galley.size().x * 0.5, center.y + 114.0),
                    err_galley,
                    fg,
                );
            }

            // 4. Fallback Retry / Continue Offline controls if error or slow connection
            if show_actions && state.startup_sync_pending {
                let btn_rect = Rect::from_center_size(
                    Pos2::new(center.x, center.y + 146.0),
                    Vec2::new(260.0, 34.0),
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(btn_rect), |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        if primary_pill_btn(ui, theme, "Retry", true).clicked() {
                            messages.push(AppMessage::RefreshData);
                        }
                        ui.add_space(8.0);
                        if secondary_pill_btn(ui, theme, "Continue Offline", true).clicked() {
                            messages.push(AppMessage::DismissStartupSync);
                        }
                    });
                });
            }
        });
}

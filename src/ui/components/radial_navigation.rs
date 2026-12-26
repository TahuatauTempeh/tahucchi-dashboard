// left-edge semi-circle radial navigation wheel with directional hover wedge

use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route};
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

// fn renderRadialNav(ctx, state, theme, reveal_t, messages)
// └── renders the docked left trigger and expanded radial menu with mouse-tracking highlight
pub fn renderRadialNav(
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

    if state.radial_nav_open && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        messages.push(AppMessage::CloseRadialNav);
    }

    let screen = ctx.screen_rect();
    let hub = Pos2::new(screen.left(), screen.center().y);
    let anim = state.radial_anim;

    // translucent backdrop scrim while expanded
    if anim > 0.02 {
        egui::Area::new(egui::Id::new("radial_nav_scrim"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, response) = ui.allocate_exact_size(screen.size(), Sense::click());
                let alpha = (anim * if theme.is_dark { 120.0 } else { 52.0 }) as u8;
                let scrim_color = Color32::from_rgba_unmultiplied(
                    theme.text_primary.r(),
                    theme.text_primary.g(),
                    theme.text_primary.b(),
                    alpha,
                );
                ui.painter()
                    .rect_filled(rect, CornerRadius::ZERO, scrim_color);
                if response.clicked() && state.radial_nav_open {
                    messages.push(AppMessage::CloseRadialNav);
                }
            });
    }

    // expanded semi-circle wheel, directional wedge, and fanned tab pills
    if anim > 0.02 {
        let angles_deg: [f32; 5] = [-56.0, -28.0, 0.0, 28.0, 56.0];
        let outer_radius = 228.0 * anim;
        let inner_radius = 44.0;
        let item_radius = 134.0 * anim;

        let pointed_index: Option<usize> = if state.radial_nav_open {
            ctx.pointer_hover_pos().and_then(|pointer| {
                let dx = pointer.x - hub.x;
                let dy = pointer.y - hub.y;
                let distance = (dx * dx + dy * dy).sqrt();
                if dx < -8.0 || distance < 42.0 || distance > 255.0 {
                    return None;
                }
                let degrees = dy.atan2(dx).to_degrees();
                if !(-86.0..=86.0).contains(&degrees) {
                    return None;
                }
                angles_deg
                    .iter()
                    .enumerate()
                    .min_by(|a, b| (degrees - *a.1).abs().total_cmp(&(degrees - *b.1).abs()))
                    .map(|(index, _)| index)
            })
        } else {
            None
        };

        let area_size = Vec2::new(260.0, 480.0);
        egui::Area::new(egui::Id::new("radial_nav_arc"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(hub.x, hub.y - area_size.y * 0.5))
            .show(ctx, |ui| {
                let (arc_rect, arc_response) = ui.allocate_exact_size(area_size, Sense::click());
                let painter = ui.painter_at(arc_rect);

                let disc_color = Color32::from_rgba_unmultiplied(
                    theme.bg_sidebar.r(),
                    theme.bg_sidebar.g(),
                    theme.bg_sidebar.b(),
                    (anim * 238.0) as u8,
                );
                let ring_stroke = Stroke::new(1.5_f32, theme.border.gamma_multiply(anim));
                let mut disc_points = Vec::with_capacity(38);
                disc_points.push(hub);
                for step in 0..=36 {
                    let angle = (-90.0_f32 + (step as f32) * 5.0).to_radians();
                    disc_points.push(Pos2::new(
                        hub.x + angle.cos() * outer_radius,
                        hub.y + angle.sin() * outer_radius,
                    ));
                }
                painter.add(egui::Shape::convex_polygon(
                    disc_points,
                    disc_color,
                    ring_stroke,
                ));

                // subtle dashed inner guide arc
                let guide_radius = (outer_radius - 24.0).max(inner_radius);
                for step in 0..24 {
                    if step % 2 == 1 {
                        continue;
                    }
                    let start_a = (-84.0_f32 + step as f32 * 7.0).to_radians();
                    let end_a = (-84.0_f32 + (step as f32 + 1.0) * 7.0).to_radians();
                    painter.line_segment(
                        [
                            Pos2::new(
                                hub.x + start_a.cos() * guide_radius,
                                hub.y + start_a.sin() * guide_radius,
                            ),
                            Pos2::new(
                                hub.x + end_a.cos() * guide_radius,
                                hub.y + end_a.sin() * guide_radius,
                            ),
                        ],
                        Stroke::new(1.0_f32, theme.accent.gamma_multiply(0.35 * anim)),
                    );
                }

                // directional 28-degree highlight wedge tracking pointer angle
                if let Some(pidx) = pointed_index {
                    let center_deg = angles_deg[pidx];
                    let half_span = 14.0_f32;
                    let segments = 12_usize;
                    let mut wedge = Vec::with_capacity((segments + 1) * 2);
                    for s in 0..=segments {
                        let a = (center_deg - half_span
                            + (half_span * 2.0) * (s as f32 / segments as f32))
                            .to_radians();
                        wedge.push(Pos2::new(
                            hub.x + a.cos() * (outer_radius - 2.0),
                            hub.y + a.sin() * (outer_radius - 2.0),
                        ));
                    }
                    for s in (0..=segments).rev() {
                        let a = (center_deg - half_span
                            + (half_span * 2.0) * (s as f32 / segments as f32))
                            .to_radians();
                        wedge.push(Pos2::new(
                            hub.x + a.cos() * inner_radius,
                            hub.y + a.sin() * inner_radius,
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
                        let r0 = inner_radius + dash as f32 * 11.0;
                        let r1 = (r0 + 7.0).min(item_radius);
                        painter.line_segment(
                            [
                                Pos2::new(
                                    hub.x + center_rad.cos() * r0,
                                    hub.y + center_rad.sin() * r0,
                                ),
                                Pos2::new(
                                    hub.x + center_rad.cos() * r1,
                                    hub.y + center_rad.sin() * r1,
                                ),
                            ],
                            Stroke::new(1.5_f32, theme.accent.gamma_multiply(0.6 * anim)),
                        );
                    }
                }

                // fanned route pill buttons rotated along each section ray
                if pointed_index.is_some() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let active_nav = state.active_route.nav_index();
                for (index, degrees) in angles_deg.iter().enumerate() {
                    let radians = degrees.to_radians();
                    let cx = hub.x + radians.cos() * item_radius;
                    let cy = hub.y + radians.sin() * item_radius;
                    let pill_center = Pos2::new(cx, cy);
                    let is_active = active_nav == Some(index);
                    let is_pointed = pointed_index == Some(index);

                    // plain label without icon bracket prefixes
                    let label = Route::route_labels[index].to_owned();
                    let fg = if is_active {
                        Color32::WHITE
                    } else {
                        theme.text_primary
                    };
                    let font_size = if is_pointed { 12.0 } else { 11.0 };
                    let galley = painter.layout_no_wrap(label, FontId::proportional(font_size), fg);
                    let pill_width = galley.size().x + 22.0;
                    let pill_height = 28.0;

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

                    // subtle outer glow halo on the hovered tilted pill
                    if is_pointed {
                        let glow_points = buildRotatedPillPoints(
                            pill_center,
                            pill_width + 6.0,
                            pill_height + 6.0,
                            radians,
                        );
                        painter.add(egui::Shape::convex_polygon(
                            glow_points,
                            theme.accent.gamma_multiply(0.18 * anim),
                            Stroke::NONE,
                        ));
                    }

                    // draw rotated rounded capsule background and border
                    let pill_points =
                        buildRotatedPillPoints(pill_center, pill_width, pill_height, radians);
                    painter.add(egui::Shape::convex_polygon(pill_points, fill, border));

                    // rotate label text around its center to align with the radial ray
                    let (sin_a, cos_a) = radians.sin_cos();
                    let galley_width = galley.size().x;
                    let galley_height = galley.size().y;
                    let text_pos = Pos2::new(
                        cx - (galley_width * 0.5 * cos_a - galley_height * 0.5 * sin_a),
                        cy - (galley_width * 0.5 * sin_a + galley_height * 0.5 * cos_a),
                    );
                    let text_shape =
                        egui::epaint::TextShape::new(text_pos, galley, fg.gamma_multiply(anim))
                            .with_angle(radians);
                    painter.add(egui::Shape::Text(text_shape));
                }

                // close hub semi-circle replacing the docked trigger while open
                let hub_radius = inner_radius * anim;
                let mut hub_points = Vec::with_capacity(20);
                hub_points.push(hub);
                for step in 0..=18 {
                    let a = (-90.0_f32 + (step as f32) * 10.0).to_radians();
                    hub_points.push(Pos2::new(
                        hub.x + a.cos() * hub_radius,
                        hub.y + a.sin() * hub_radius,
                    ));
                }
                painter.add(egui::Shape::convex_polygon(
                    hub_points,
                    theme.accent.gamma_multiply(anim),
                    Stroke::new(1.5_f32, theme.border.gamma_multiply(anim)),
                ));
                let close_galley = painter.layout_no_wrap(
                    "×".to_owned(),
                    FontId::proportional(16.0),
                    Color32::WHITE.gamma_multiply(anim),
                );
                painter.galley(
                    Pos2::new(
                        hub.x + hub_radius * 0.42 - close_galley.size().x * 0.5,
                        hub.y - close_galley.size().y * 0.5,
                    ),
                    close_galley,
                    Color32::WHITE.gamma_multiply(anim),
                );
                let hub_rect = Rect::from_min_max(
                    Pos2::new(hub.x, hub.y - hub_radius),
                    Pos2::new(hub.x + hub_radius, hub.y + hub_radius),
                );
                let hub_response = ui.interact(
                    hub_rect,
                    egui::Id::new("radial_nav_hub_close"),
                    Sense::click(),
                );

                if hub_response.on_hover_text("Close navigation").clicked() {
                    messages.push(AppMessage::CloseRadialNav);
                } else if arc_response.clicked() {
                    if let Some(pidx) = pointed_index {
                        messages.push(AppMessage::Navigate(Route::from_index(pidx)));
                        messages.push(AppMessage::CloseRadialNav);
                    }
                }
            });
    }

    // docked left-edge semi-circle trigger hidden while the radial wheel is open
    if !state.radial_nav_open && anim < 0.05 {
        let trigger_width = 52.0;
        let trigger_height = 104.0;
        let slide_x = hub.x - (1.0 - reveal_t.clamp(0.0, 1.0)) * 56.0;
        egui::Area::new(egui::Id::new("radial_nav_trigger"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(slide_x, hub.y - trigger_height * 0.5))
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(trigger_width, trigger_height), Sense::click());
                let hovered = response.hovered();
                let draw_width = if hovered {
                    rect.width() + 4.0
                } else {
                    rect.width()
                };
                let draw_rect = Rect::from_min_size(rect.min, Vec2::new(draw_width, rect.height()));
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
                let galley =
                    ui.painter()
                        .layout_no_wrap(short.to_owned(), FontId::proportional(11.0), fg);
                ui.painter().galley(
                    Pos2::new(
                        draw_rect.center().x - galley.size().x * 0.5 - 2.0,
                        draw_rect.center().y - galley.size().y * 0.5 - 7.0,
                    ),
                    galley,
                    fg,
                );
                let hint_galley =
                    ui.painter()
                        .layout_no_wrap(">".to_owned(), FontId::proportional(12.0), fg);
                ui.painter().galley(
                    Pos2::new(
                        draw_rect.center().x - hint_galley.size().x * 0.5 - 2.0,
                        draw_rect.center().y - hint_galley.size().y * 0.5 + 10.0,
                    ),
                    hint_galley,
                    fg,
                );

                if response
                    .on_hover_text(format!("Active: {active_label} — click to switch tabs"))
                    .clicked()
                {
                    messages.push(AppMessage::ToggleRadialNav);
                }
            });
    }
}

// fn buildRotatedPillPoints(center, width, height, angle) -> Vec<Pos2>
// └── generates a convex rounded-capsule polygon centered at center and rotated by angle radians
fn buildRotatedPillPoints(center: Pos2, width: f32, height: f32, angle: f32) -> Vec<Pos2> {
    // compute capsule radius and straight half-span between the two endcap centers
    let radius = height * 0.5;
    let half_span = (width * 0.5 - radius).max(0.0);
    let (sin_a, cos_a) = angle.sin_cos();

    // number of segments sampled along each semicircular endcap
    let cap_segments = 10_usize;
    let mut points = Vec::with_capacity((cap_segments + 1) * 2);

    // helper that rotates a local pill-space point into screen coordinates
    let to_world = |local_x: f32, local_y: f32| -> Pos2 {
        Pos2::new(
            center.x + local_x * cos_a - local_y * sin_a,
            center.y + local_x * sin_a + local_y * cos_a,
        )
    };

    // sample the right semicircular endcap from -90 deg to +90 deg
    for step in 0..=cap_segments {
        let theta = -std::f32::consts::FRAC_PI_2
            + std::f32::consts::PI * (step as f32 / cap_segments as f32);
        points.push(to_world(
            half_span + theta.cos() * radius,
            theta.sin() * radius,
        ));
    }

    // sample the left semicircular endcap from +90 deg to +270 deg
    for step in 0..=cap_segments {
        let theta = std::f32::consts::FRAC_PI_2
            + std::f32::consts::PI * (step as f32 / cap_segments as f32);
        points.push(to_world(
            -half_span + theta.cos() * radius,
            theta.sin() * radius,
        ));
    }

    points
}

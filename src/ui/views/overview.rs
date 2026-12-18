use crate::app::message::AppMessage;
use crate::app::state::{AppState, OverviewPopup};
use crate::domain::LogLevel;
use crate::services::process_service::BotRunner;
use crate::ui::components::{badge_pill, draw_kpi_card, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::{format_channel_named, format_num, format_ts};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, Mesh, Pos2,
    Rect, RichText, ScrollArea, Sense, Shape, Stroke, TextureOptions, Ui, Vec2,
};
use std::time::Instant;

const LIVE2D_PORTRAIT_PNG: &[u8] = include_bytes!("../../../assets/tahucchi_live2d.png");

const LIVE2D_SPEECHES: &[&str] = &[
    "Move your mouse near me or click to poke!",
    "All tokens & chats synced cleanly~",
    "Hey!! Careful poking my cheeks!",
    "Feeling playful today~",
    "Scroll down for stats or open the bottom docks anytime!",
];

// --- OVERVIEW VIEW ---
pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    runner: &BotRunner,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let today_tokens: i64 = state.snapshot.today_usage.iter().map(|u| u.total_tokens).sum();
    let today_reqs: i64 = state.snapshot.today_usage.iter().map(|u| u.requests).sum();
    let offended: Vec<_> = state
        .snapshot
        .profiles
        .iter()
        .filter(|p| p.is_offended)
        .cloned()
        .collect();
    let grudges_count = offended.len();

    ScrollArea::vertical()
        .id_salt("overview_main_scroll")
        .show(ui, |ui| {
            ui.set_width(ui.available_width().max(300.0));

            // --- 1. LIVE2D TAHUCCHI HERO STAGE (TOP) ---
            render_live2d_hero(ui, state, theme, messages);

            ui.add_space(12.0);

            // --- 2. SCROLL-DOWN KPI STRIP ---
            ui.columns(4, |cols| {
                draw_kpi_card(
                    &mut cols[0],
                    theme,
                    "CURRENT MOOD",
                    if state.snapshot.mood.is_empty() {
                        "—".to_string()
                    } else {
                        state.snapshot.mood.clone()
                    },
                    "Synced across Wispbyte & Mac",
                    theme.accent,
                );
                draw_kpi_card(
                    &mut cols[1],
                    theme,
                    "TODAY'S TOKENS",
                    format_num(today_tokens),
                    &format!("{} API requests today", format_num(today_reqs)),
                    theme.success,
                );
                draw_kpi_card(
                    &mut cols[2],
                    theme,
                    "SAVED MESSAGES",
                    format_num(state.snapshot.total_messages_count),
                    "Across Discord & Minecraft",
                    theme.text_primary,
                );
                draw_kpi_card(
                    &mut cols[3],
                    theme,
                    "TRACKED USERS",
                    state.snapshot.profiles.len().to_string(),
                    &format!("{grudges_count} active grudge(s)"),
                    if grudges_count > 0 {
                        theme.warning
                    } else {
                        theme.text_primary
                    },
                );
            });

            ui.add_space(12.0);

            // --- 3. BOTTOM POP-UP DOCK + COMPANION WIDGET ---
            theme.card_frame().show(ui, |ui| {
                ui.set_width((ui.available_width() - 4.0).max(260.0));
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Quick Pop-Up Docks")
                                .font(FontId::proportional(13.0))
                                .strong(),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            let dock_items = [
                                (
                                    OverviewPopup::CloudLogs,
                                    format!(
                                        "Cloud / DB Logs ({})",
                                        state.snapshot.messages.len()
                                    ),
                                ),
                                (OverviewPopup::LocalConsole, "Local Console".to_string()),
                                (
                                    OverviewPopup::Grudges,
                                    format!("Active Grudges ({grudges_count})"),
                                ),
                                (
                                    OverviewPopup::Worlds,
                                    format!("MC Worlds ({})", state.snapshot.worlds.len()),
                                ),
                            ];
                            for (kind, label) in dock_items {
                                let active = state.overview_popup == Some(kind);
                                let resp = if active {
                                    primary_pill_btn(ui, theme, &label, true)
                                } else {
                                    secondary_pill_btn(ui, theme, &label, true)
                                };
                                if resp.clicked() {
                                    messages.push(AppMessage::ToggleOverviewPopup(kind));
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Click any dock button above to pop up logs, grudges, or worlds.",
                            )
                            .font(FontId::proportional(11.0))
                            .color(theme.text_secondary),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        render_mascot_widget(ui, state, theme);
                    });
                });
            });
        });

    // --- 4. FLOATING POP-UP MODAL WHEN A DOCK TAB IS OPEN ---
    if let Some(popup) = state.overview_popup {
        render_overview_popup(ui.ctx(), popup, state, runner, theme, &offended, messages);
    }
}

/// Renders the centerpiece Live2D Tahucchi stage with pixel filter, eye blink, cursor parallax, and poke sparks.
fn render_live2d_hero(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ensure_live2d_texture(ui.ctx(), state);

    theme.card_frame().show(ui, |ui| {
        ui.set_width((ui.available_width() - 4.0).max(260.0));

        // Hero Controls Row
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Live2D Tahucchi")
                    .font(FontId::proportional(15.0))
                    .strong(),
            );
            let mood_text = if state.snapshot.mood.is_empty() {
                "mood: playful".to_string()
            } else {
                format!("mood: {}", state.snapshot.mood)
            };
            badge_pill(ui, &mood_text, theme.bg_subtle, theme.accent, theme.border);

            if secondary_pill_btn(ui, theme, "Test Blink", true).clicked() {
                state.live2d_manual_blink_at = Some(Instant::now());
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if state.config.live2d_pixelated {
                    let mut px_res = state.config.live2d_pixel_res;
                    ui.label(
                        RichText::new(format!("{px_res}px"))
                            .font(FontId::proportional(11.5))
                            .color(theme.text_secondary),
                    );
                    if ui
                        .add(egui::Slider::new(&mut px_res, 48..=140).show_value(false))
                        .changed()
                    {
                        messages.push(AppMessage::SetLive2dPixelRes(px_res));
                    }
                    ui.label(
                        RichText::new("Grid:")
                            .font(FontId::proportional(11.5))
                            .color(theme.text_secondary),
                    );
                }

                let mut pixelated = state.config.live2d_pixelated;
                if ui.checkbox(&mut pixelated, "Pixel Filter").changed() {
                    messages.push(AppMessage::SetLive2dPixelated(pixelated));
                }
            });
        });

        ui.add_space(8.0);

        // Inner Live2D Canvas Frame
        Frame::new()
            .fill(theme.bg_app)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                let speech = LIVE2D_SPEECHES
                    [state.live2d_speech_idx % LIVE2D_SPEECHES.len()];
                ui.vertical_centered(|ui| {
                    badge_pill(
                        ui,
                        speech,
                        theme.bg_card,
                        theme.text_primary,
                        theme.border,
                    );
                });
                ui.add_space(6.0);

                let stage_w = ui.available_width().max(260.0);
                let stage_h = (ui.ctx().screen_rect().height() * 0.44).clamp(250.0, 350.0);
                let (stage_rect, resp) =
                    ui.allocate_exact_size(Vec2::new(stage_w, stage_h), Sense::click());

                // Smooth cursor tracking & click-to-poke reaction
                let (target_x, target_y) = if let Some(ptr) = ui.ctx().pointer_hover_pos() {
                    if stage_rect.contains(ptr) {
                        let nx = ((ptr.x - stage_rect.center().x) / (stage_rect.width() * 0.5))
                            .clamp(-1.0, 1.0);
                        let ny = ((ptr.y - stage_rect.center().y) / (stage_rect.height() * 0.5))
                            .clamp(-1.0, 1.0);
                        (nx, ny)
                    } else {
                        (0.0, 0.0)
                    }
                } else {
                    (0.0, 0.0)
                };
                state.live2d_look[0] += (target_x - state.live2d_look[0]) * 0.14;
                state.live2d_look[1] += (target_y - state.live2d_look[1]) * 0.14;
                state.live2d_poke_amp *= 0.88;

                if resp.clicked() {
                    state.live2d_poke_amp = 1.0;
                    state.live2d_speech_idx = (state.live2d_speech_idx + 1) % LIVE2D_SPEECHES.len();
                    let origin = resp.interact_pointer_pos().unwrap_or(stage_rect.center());
                    for i in 0..10 {
                        let ang = (std::f32::consts::TAU * i as f32) / 10.0 + (i as f32) * 0.13;
                        let spd = 1.8 + ((i % 3) as f32) * 0.85;
                        state.live2d_sparks.push([
                            origin.x,
                            origin.y,
                            ang.cos() * spd,
                            ang.sin() * spd - 0.8,
                            1.0,
                        ]);
                    }
                }

                if ui.is_rect_visible(stage_rect) {
                    paint_live2d_stage(ui, stage_rect, state, theme);
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Move cursor to track · click Tahucchi to poke")
                            .font(FontId::proportional(11.0))
                            .color(theme.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("Scroll down for mood, stats & bottom dock ↓")
                                .font(FontId::proportional(11.0))
                                .color(theme.accent),
                        );
                    });
                });
            });
    });
}

fn paint_live2d_stage(ui: &Ui, stage_rect: Rect, state: &mut AppState, theme: &ThemePalette) {
    let painter = ui.painter_at(stage_rect);
    let t = ui.ctx().input(|i| i.time) as f32;

    // Subtle floating pixel squares in the background
    for i in 0..5 {
        let fx = stage_rect.left()
            + stage_rect.width() * (0.14 + (i as f32) * 0.18)
            + (t * 0.55 + (i as f32) * 1.4).sin() * 14.0;
        let fy = stage_rect.top()
            + stage_rect.height() * (0.22 + ((i % 3) as f32) * 0.26)
            + (t * 0.65 + (i as f32)).cos() * 10.0;
        let sz = 10.0 + ((i % 2) as f32) * 4.0;
        let col = if i % 2 == 0 {
            theme.accent.gamma_multiply(0.14)
        } else {
            theme.border.gamma_multiply(0.28)
        };
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(fx, fy), Vec2::splat(sz)),
            CornerRadius::same(2),
            col,
        );
    }

    let Some(tex) = &state.live2d_texture else {
        return;
    };

    let look_x = state.live2d_look[0];
    let look_y = state.live2d_look[1];
    let poke = state.live2d_poke_amp;

    let breath = (t * 2.2).sin() * 0.025;
    let bob_y = (t * 2.2).sin() * 4.0 + look_y * 6.0 + poke * 7.0;
    let shift_x = look_x * 11.0;
    let scale_x = 1.0 + breath + poke * 0.09;
    let scale_y = 1.0 - breath * 0.6 - poke * 0.08;

    let base_h = (stage_rect.height() * 0.78).clamp(160.0, 270.0);
    let base_w = (base_h * 2.0).min(stage_rect.width() * 0.88);
    let base_h = base_w * 0.5;
    let draw_w = base_w * scale_x;
    let draw_h = base_h * scale_y;

    let center = Pos2::new(
        stage_rect.center().x + shift_x,
        stage_rect.center().y - 4.0 + bob_y,
    );
    let img_rect = Rect::from_center_size(center, Vec2::new(draw_w, draw_h));

    // Soft ground shadow
    let shadow_rect = Rect::from_center_size(
        Pos2::new(
            stage_rect.center().x + shift_x * 0.4,
            stage_rect.bottom() - 12.0,
        ),
        Vec2::new(draw_w * 0.62, 12.0),
    );
    painter.rect_filled(
        shadow_rect,
        CornerRadius::same(6),
        theme.text_primary.gamma_multiply(0.14),
    );

    // Framed rounded portrait
    let frame_rect = img_rect.expand(4.0);
    painter.rect_filled(frame_rect, CornerRadius::same(18), theme.border);
    painter.image(
        tex.id(),
        img_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    painter.rect_stroke(
        img_rect,
        CornerRadius::same(14),
        Stroke::new(2.0_f32, theme.accent.gamma_multiply(0.65)),
        egui::StrokeKind::Inside,
    );

    // Eye blink timing: periodic ~3.4s, manual Test Blink button, or happy poke squint
    let blink_phase = t % 3.4;
    let auto_blink = if blink_phase > 3.10 {
        ease_blink((blink_phase - 3.10) / 0.30)
    } else {
        0.0
    };
    let manual_blink = state
        .live2d_manual_blink_at
        .map(|at| {
            let secs = at.elapsed().as_secs_f32();
            if secs <= 0.32 {
                ease_blink(secs / 0.32)
            } else {
                0.0
            }
        })
        .unwrap_or(0.0);
    let poke_squint = if poke > 0.15 {
        (poke * 1.15).powf(0.9).min(1.0)
    } else {
        0.0
    };
    let blink_amt = auto_blink.max(manual_blink).max(poke_squint);
    let happy_poke =
        poke_squint > 0.2 && poke_squint >= auto_blink && poke_squint >= manual_blink;

    // Exact sampled eye bounds relative to Image 3 portrait center
    let left_eye = Rect::from_min_size(
        Pos2::new(
            center.x - 0.198 * draw_w,
            center.y - 0.142 * draw_h,
        ),
        Vec2::new(0.132 * draw_w, 0.205 * draw_h),
    );
    let right_eye = Rect::from_min_size(
        Pos2::new(
            center.x + 0.060 * draw_w,
            center.y - 0.146 * draw_h,
        ),
        Vec2::new(0.135 * draw_w, 0.208 * draw_h),
    );
    draw_live2d_eye_overlay(&painter, left_eye, blink_amt, happy_poke, look_x, look_y);
    draw_live2d_eye_overlay(&painter, right_eye, blink_amt, happy_poke, look_x, look_y);

    // Click poke sparkles
    let mut i = state.live2d_sparks.len();
    while i > 0 {
        i -= 1;
        state.live2d_sparks[i][0] += state.live2d_sparks[i][2];
        state.live2d_sparks[i][1] += state.live2d_sparks[i][3];
        state.live2d_sparks[i][4] -= 0.04;
        let sp = state.live2d_sparks[i];
        if sp[4] <= 0.0 {
            state.live2d_sparks.remove(i);
            continue;
        }
        let sz = 5.0 * sp[4].max(0.3);
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(sp[0], sp[1]), Vec2::splat(sz)),
            CornerRadius::same(1),
            theme.accent.gamma_multiply(sp[4]),
        );
    }
}

/// Smooth sine-power easing over `[0.0, 1.0]` for natural blink motion.
pub(crate) fn ease_blink(progress: f32) -> f32 {
    let clamped = progress.clamp(0.0, 1.0);
    (clamped * std::f32::consts::PI).sin().max(0.0).powf(1.35)
}

/// Draws cursor-tracking eye highlights and smooth curved skin-matched eyelids with zero boxy corners.
fn draw_live2d_eye_overlay(
    painter: &egui::Painter,
    eye: Rect,
    blink_amt: f32,
    happy_poke: bool,
    look_x: f32,
    look_y: f32,
) {
    let ew = eye.width();
    let eh = eye.height();

    if blink_amt < 0.45 {
        let alpha = ((1.0 - blink_amt * 2.0) * 0.65).clamp(0.0, 1.0);
        let glint = Pos2::new(
            eye.left() + ew * 0.30 + look_x * ew * 0.07,
            eye.top() + eh * 0.32 + look_y * eh * 0.07,
        );
        painter.circle_filled(
            glint,
            (ew * 0.09).max(1.5),
            Color32::from_rgb(0xFF, 0xF6, 0xF0).gamma_multiply(alpha),
        );
    }

    if blink_amt <= 0.015 {
        return;
    }

    const SEGMENTS: usize = 16;
    let cx = eye.center().x;
    let cy = eye.center().y;
    let rx = ew * 0.58;
    let ry = eh * 0.56;

    let upper_stop_y = eye.top() + eh * 0.72 * blink_amt;
    let curve_dip = if happy_poke {
        -eh * 0.14 * blink_amt
    } else {
        eh * 0.11 * blink_amt
    };

    let upper_top_col = Color32::from_rgb(0xCE, 0xA4, 0xAE);
    let upper_bot_col = Color32::from_rgb(0xD4, 0x9E, 0xA5);
    let lower_top_col = Color32::from_rgb(0xD5, 0x9A, 0xA0);
    let lower_bot_col = Color32::from_rgba_unmultiplied(0xD5, 0x9A, 0xA0, 220);

    let mut upper_mesh = Mesh::default();
    let mut lower_mesh = Mesh::default();
    let mut lash_pts = Vec::with_capacity(SEGMENTS + 1);

    for i in 0..=SEGMENTS {
        let u = (i as f32 / SEGMENTS as f32) * 2.0 - 1.0;
        let x = cx + u * rx;
        let arch = (1.0 - u * u).max(0.0);
        let half_h = ry * arch.sqrt();
        let oval_top = cy - half_h;
        let oval_bot = cy + half_h;

        let meet_y = (upper_stop_y + curve_dip * arch).clamp(oval_top, oval_bot);
        upper_mesh.colored_vertex(Pos2::new(x, oval_top), upper_top_col);
        upper_mesh.colored_vertex(Pos2::new(x, meet_y), upper_bot_col);

        let lower_rise = eh * 0.30 * blink_amt * arch.powf(0.8);
        let lower_top = (oval_bot - lower_rise).clamp(meet_y.max(oval_top), oval_bot);
        lower_mesh.colored_vertex(Pos2::new(x, lower_top), lower_top_col);
        lower_mesh.colored_vertex(Pos2::new(x, oval_bot), lower_bot_col);

        if i > 0 && i < SEGMENTS {
            lash_pts.push(Pos2::new(x, meet_y));
        }

        if i > 0 {
            let base = ((i - 1) * 2) as u32;
            upper_mesh.add_triangle(base, base + 1, base + 2);
            upper_mesh.add_triangle(base + 1, base + 3, base + 2);
            lower_mesh.add_triangle(base, base + 1, base + 2);
            lower_mesh.add_triangle(base + 1, base + 3, base + 2);
        }
    }

    painter.add(Shape::mesh(upper_mesh));
    painter.add(Shape::mesh(lower_mesh));

    if blink_amt > 0.22 && lash_pts.len() >= 2 {
        let alpha = ((blink_amt - 0.22) / 0.35).clamp(0.0, 1.0);
        let lash_col = Color32::from_rgb(0x47, 0x30, 0x2C).gamma_multiply(alpha);
        painter.add(Shape::line(
            lash_pts,
            Stroke::new((eh * 0.10).max(1.5), lash_col),
        ));
    }
}

/// Decodes and caches the Live2D portrait texture, applying nearest-neighbor pixelation when enabled.
fn ensure_live2d_texture(ctx: &egui::Context, state: &mut AppState) {
    if state.live2d_rgba.is_none() {
        if let Ok(decoded) = image::load_from_memory(LIVE2D_PORTRAIT_PNG) {
            let rgba = decoded.to_rgba8();
            let (w, h) = rgba.dimensions();
            state.live2d_rgba = Some((w as usize, h as usize, rgba.into_raw()));
        }
    }

    let wanted_key = (state.config.live2d_pixelated, state.config.live2d_pixel_res);
    if state.live2d_texture.is_some() && state.live2d_tex_key == wanted_key {
        return;
    }

    let Some((src_w, src_h, ref src_rgba)) = state.live2d_rgba else {
        return;
    };

    let (img, opts) = if wanted_key.0 {
        let target_h = wanted_key.1.clamp(48, 140) as usize;
        let target_w = ((src_w * target_h) / src_h.max(1)).max(40);
        let mut out = vec![0u8; target_w * target_h * 4];
        for y in 0..target_h {
            let sy = (y * src_h) / target_h;
            for x in 0..target_w {
                let sx = (x * src_w) / target_w;
                let si = (sy * src_w + sx) * 4;
                let di = (y * target_w + x) * 4;
                out[di..di + 4].copy_from_slice(&src_rgba[si..si + 4]);
            }
        }
        (
            ColorImage::from_rgba_unmultiplied([target_w, target_h], &out),
            TextureOptions::NEAREST,
        )
    } else {
        (
            ColorImage::from_rgba_unmultiplied([src_w, src_h], src_rgba),
            TextureOptions::LINEAR,
        )
    };

    state.live2d_tex_key = wanted_key;
    state.live2d_texture = Some(ctx.load_texture("tahucchi_live2d_hero", img, opts));
}

/// Renders the floating pop-up modal when one of the bottom dock tabs is active.
fn render_overview_popup(
    ctx: &egui::Context,
    popup: OverviewPopup,
    state: &mut AppState,
    runner: &BotRunner,
    theme: &ThemePalette,
    offended: &[crate::domain::UserProfile],
    messages: &mut Vec<AppMessage>,
) {
    let title = match popup {
        OverviewPopup::CloudLogs => "Cloud / DB Activity",
        OverviewPopup::LocalConsole => "Local Bot Console",
        OverviewPopup::Grudges => "Active Grudges",
        OverviewPopup::Worlds => "Recent Minecraft Worlds",
    };

    egui::Window::new(title)
        .id(egui::Id::new("overview_dock_popup_window"))
        .collapsible(false)
        .resizable(true)
        .title_bar(false)
        .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -48.0))
        .default_width(660.0)
        .frame(
            Frame::new()
                .fill(theme.bg_card)
                .stroke(Stroke::new(1.5_f32, theme.accent))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::same(14)),
        )
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(title)
                        .font(FontId::proportional(14.5))
                        .strong(),
                );
                if popup == OverviewPopup::LocalConsole {
                    ui.add_space(8.0);
                    ui.checkbox(&mut state.auto_scroll_logs, "Auto-scroll");
                    if secondary_pill_btn(ui, theme, "Clear", true).clicked() {
                        messages.push(AppMessage::ClearLogs);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_pill_btn(ui, theme, "Close", true).clicked() {
                        messages.push(AppMessage::CloseOverviewPopup);
                    }
                });
            });
            ui.add_space(8.0);

            ScrollArea::vertical()
                .id_salt("overview_popup_scroll")
                .max_height(310.0)
                .stick_to_bottom(
                    popup == OverviewPopup::LocalConsole && state.auto_scroll_logs,
                )
                .show(ui, |ui| {
                    ui.set_width(ui.available_width().max(260.0));
                    match popup {
                        OverviewPopup::CloudLogs => render_cloud_activity(ui, state, theme),
                        OverviewPopup::LocalConsole => render_local_console(ui, runner, theme),
                        OverviewPopup::Grudges => {
                            if offended.is_empty() {
                                badge_pill(
                                    ui,
                                    "No active grudges right now.",
                                    theme.bg_subtle,
                                    theme.success,
                                    theme.border,
                                );
                            } else {
                                for prof in offended {
                                    theme.subtle_frame().show(ui, |ui| {
                                        ui.set_width((ui.available_width() - 4.0).max(200.0));
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Min),
                                            |ui| {
                                                if primary_pill_btn(
                                                    ui,
                                                    theme,
                                                    "Forgive",
                                                    state.snapshot.connected,
                                                )
                                                .clicked()
                                                {
                                                    messages.push(AppMessage::ForgiveUser(
                                                        prof.user_id.clone(),
                                                    ));
                                                }
                                                ui.add_space(8.0);
                                                ui.with_layout(
                                                    Layout::top_down(Align::Min),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(&prof.display_name)
                                                                .strong()
                                                                .color(theme.warning),
                                                        );
                                                        if !prof.offended_reason.is_empty() {
                                                            ui.add(
                                                                egui::Label::new(
                                                                    RichText::new(
                                                                        &prof.offended_reason,
                                                                    )
                                                                    .font(FontId::proportional(
                                                                        11.5,
                                                                    ))
                                                                    .color(theme.text_secondary),
                                                                )
                                                                .wrap(),
                                                            );
                                                        }
                                                    },
                                                );
                                            },
                                        );
                                    });
                                    ui.add_space(4.0);
                                }
                            }
                        }
                        OverviewPopup::Worlds => {
                            if state.snapshot.worlds.is_empty() {
                                ui.label(
                                    RichText::new("No Minecraft worlds recorded yet.")
                                        .color(theme.text_secondary),
                                );
                            } else {
                                for world in &state.snapshot.worlds {
                                    theme.subtle_frame().show(ui, |ui| {
                                        ui.set_width((ui.available_width() - 4.0).max(200.0));
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} ({})",
                                                    world.world_name, world.host_type
                                                ))
                                                .strong(),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(format_ts(world.last_seen))
                                                            .font(FontId::proportional(11.0))
                                                            .color(theme.text_secondary),
                                                    );
                                                },
                                            );
                                        });
                                    });
                                    ui.add_space(4.0);
                                }
                            }
                        }
                    }
                });
        });
}

// Renders either the user's dancing GIF/PNG or a rotating 3D wireframe cube fallback
fn render_mascot_widget(ui: &mut Ui, state: &mut AppState, theme: &ThemePalette) {
    let size = state.config.mascot_size.clamp(48.0, 96.0);

    // Lazily upload decoded RGBA frames into GPU textures
    if !state.mascot_frames.is_empty() && state.mascot_textures.len() != state.mascot_frames.len()
    {
        let opts = if state.config.mascot_pixelated {
            TextureOptions::NEAREST
        } else {
            TextureOptions::LINEAR
        };
        state.mascot_textures = state
            .mascot_frames
            .iter()
            .enumerate()
            .map(|(idx, f)| {
                let img = ColorImage::from_rgba_unmultiplied([f.width, f.height], &f.rgba);
                ui.ctx()
                    .load_texture(format!("mascot_frame_{idx}"), img, opts)
            })
            .collect();
    }

    if !state.mascot_textures.is_empty() {
        // Advance animated GIF frame by its delay, or gently bounce a static PNG
        if state.mascot_frames.len() > 1 {
            let delay = state
                .mascot_frames
                .get(state.mascot_frame_idx)
                .map(|f| f.delay_ms.max(20))
                .unwrap_or(100);
            if state.mascot_last_frame_at.elapsed().as_millis() as u64 >= delay {
                state.mascot_frame_idx =
                    (state.mascot_frame_idx + 1) % state.mascot_textures.len();
                state.mascot_last_frame_at = std::time::Instant::now();
            }
        }

        let tex = &state.mascot_textures[state.mascot_frame_idx.min(state.mascot_textures.len() - 1)];
        let bounce = if state.mascot_frames.len() == 1 {
            let t = ui.ctx().input(|i| i.time) as f32;
            (t * 5.2).sin().abs() * 5.0
        } else {
            0.0
        };

        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        let img_rect = rect.translate(Vec2::new(0.0, -bounce));
        let tint = if state.config.mascot_outline_only {
            theme.accent
        } else {
            Color32::WHITE
        };
        ui.painter().image(
            tex.id(),
            img_rect,
            egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            tint,
        );
        resp.on_hover_text("Customize in Settings -> Mascot / Dancing Widget");
    } else {
        // Fallback: Rotating 3D isometric wireframe cube
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        if ui.is_rect_visible(rect) {
            draw_rotating_cube(ui, rect, theme);
        }
        resp.on_hover_text("Upload a dancing GIF or PNG in Settings -> Mascot");
    }
}

// Projects and draws a rotating 3D cube in the bottom-right corner when no mascot image is set
fn draw_rotating_cube(ui: &Ui, rect: egui::Rect, theme: &ThemePalette) {
    let t = ui.ctx().input(|i| i.time) as f32;
    let ax = t * 0.9;
    let ay = t * 1.35;
    let (sx, cx) = ax.sin_cos();
    let (sy, cy) = ay.sin_cos();

    let scale = rect.width().min(rect.height()) * 0.30;
    let center = rect.center();

    let verts: [[f32; 3]; 8] = [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];

    let mut proj = [Pos2::ZERO; 8];
    for (i, [x, y, z]) in verts.iter().enumerate() {
        let x1 = x * cy - z * sy;
        let z1 = x * sy + z * cy;
        let y2 = y * cx - z1 * sx;
        let z2 = y * sx + z1 * cx;
        let persp = 3.2 / (3.2 - z2 * 0.45);
        proj[i] = Pos2::new(center.x + x1 * scale * persp, center.y + y2 * scale * persp);
    }

    let edges: [(usize, usize); 12] = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];

    ui.painter()
        .circle_filled(center, scale * 1.15, theme.accent.gamma_multiply(0.08));
    for (a, b) in edges {
        ui.painter()
            .line_segment([proj[a], proj[b]], Stroke::new(2.0_f32, theme.accent));
    }
    for pt in proj {
        ui.painter().circle_filled(pt, 2.5, theme.nav_active_border);
    }
}

fn render_cloud_activity(ui: &mut Ui, state: &AppState, theme: &ThemePalette) {
    if state.snapshot.messages.is_empty() {
        ui.label(
            RichText::new(
                "No recent messages in Supabase/SQLite yet. Once connected, Wispbyte & Discord chats appear here live.",
            )
            .color(theme.text_secondary),
        );
        return;
    }

    for (idx, row) in state.snapshot.messages.iter().rev().take(25).rev().enumerate() {
        let is_bot = row.role == "assistant";
        let bg = if idx % 2 == 0 {
            theme.bg_subtle
        } else {
            theme.zebra_row
        };
        Frame::new()
            .fill(bg)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - 4.0).max(100.0));
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(if is_bot { "Tahucchi" } else { "User" })
                                .strong()
                                .color(if is_bot { theme.accent } else { theme.success }),
                        );
                        ui.label(
                            RichText::new(format_channel_named(
                                &row.channel_id,
                                &state.snapshot.channel_names,
                            ))
                            .font(FontId::proportional(11.0))
                            .color(theme.text_secondary),
                        );
                        ui.label(
                            RichText::new(format_ts(row.created_at))
                                .font(FontId::proportional(11.0))
                                .color(theme.text_secondary),
                        );
                    });
                    ui.add(
                        egui::Label::new(RichText::new(&row.content).color(theme.text_primary))
                            .wrap(),
                    );
                });
            });
        ui.add_space(4.0);
    }
}

fn render_local_console(ui: &mut Ui, runner: &BotRunner, theme: &ThemePalette) {
    if let Ok(guard) = runner.logs.lock() {
        if guard.is_empty() {
            ui.label(
                RichText::new(
                    "No local output yet. Click 'Start Local Bot' above to run on Mac (stop Wispbyte first!).",
                )
                .color(theme.text_secondary),
            );
            return;
        }
        for line in guard.iter() {
            let color = match line.level {
                LogLevel::Error => theme.danger,
                LogLevel::Voice => theme.accent,
                LogLevel::Mc => theme.success,
                LogLevel::Info => theme.text_primary,
            };
            ui.horizontal_top(|ui| {
                ui.label(
                    RichText::new(format!("[{}]", line.timestamp))
                        .monospace()
                        .color(theme.text_secondary),
                );
                ui.add(egui::Label::new(RichText::new(&line.text).monospace().color(color)).wrap());
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ease_blink, LIVE2D_PORTRAIT_PNG};

    #[test]
    fn live2d_portrait_asset_decodes_cleanly() {
        let img = image::load_from_memory(LIVE2D_PORTRAIT_PNG)
            .expect("bundled tahucchi_live2d.png should decode");
        assert_eq!(img.width(), 560);
        assert_eq!(img.height(), 280);
    }

    #[test]
    fn ease_blink_stays_bounded_and_symmetric() {
        assert_eq!(ease_blink(-0.2), 0.0);
        assert_eq!(ease_blink(0.0), 0.0);
        assert!((ease_blink(0.5) - 1.0).abs() < 1e-5);
        assert!(ease_blink(1.0) < 1e-5);
        assert_eq!(ease_blink(1.5), 0.0);
    }
}

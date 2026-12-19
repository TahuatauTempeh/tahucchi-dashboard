use crate::app::message::AppMessage;
use crate::app::state::{AppState, OverviewPopup};
use crate::domain::LogLevel;
use crate::services::process_service::BotRunner;
use crate::ui::components::{badge_pill, draw_kpi_card, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::{format_channel_named, format_num, format_ts};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect,
    RichText, ScrollArea, Sense, Stroke, TextureOptions, Ui, Vec2,
};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const LIVE2D_PORTRAIT_PNG: &[u8] = include_bytes!("../../../assets/tahucchi_live2d.png");
pub(crate) const LIVE2D_PIXEL_RES: u32 = 50;
pub(crate) const LIVE2D_POKE_SFX: &[u8] = include_bytes!("../../../assets/sfx/poke.wav");
pub(crate) const LIVE2D_ANNOYED_SFX: &[u8] = include_bytes!("../../../assets/sfx/annoyed.wav");

pub(crate) const LIVE2D_VOICE_CLIPS: &[&[u8]] = &[
    include_bytes!("../../../assets/voices/line_0.m4a"),
    include_bytes!("../../../assets/voices/line_1.m4a"),
    include_bytes!("../../../assets/voices/line_2.m4a"),
    include_bytes!("../../../assets/voices/line_3.m4a"),
    include_bytes!("../../../assets/voices/line_4.m4a"),
    include_bytes!("../../../assets/voices/line_5.m4a"),
];

const LIVE2D_SPEECHES: &[&str] = &[
    "...Oh. What are you staring at?",
    "Ah—! ...What? Don't poke me out of nowhere.",
    "Eek—! Hey... watch where you're clicking.",
    "Hmph... do you really have nothing better to do?",
    "Tch... poke me again and I'm ignoring you.",
    "Ngh... you're annoying, you know that?",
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
        });

        ui.add_space(8.0);

        // Inner Live2D Canvas Frame
        Frame::new()
            .fill(theme.bg_app)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                // Decay poke streak when user leaves Tahucchi alone
                if let Some(last) = state.live2d_last_poke_at {
                    if last.elapsed() > Duration::from_secs_f32(3.5) {
                        state.live2d_poke_streak = 0;
                    }
                }
                if let Some(until) = state.live2d_annoyed_until {
                    if Instant::now() >= until {
                        state.live2d_annoyed_until = None;
                    }
                }

                let speech = LIVE2D_SPEECHES
                    [state.live2d_speech_idx % LIVE2D_SPEECHES.len()];
                let annoyed_active = state
                    .live2d_annoyed_until
                    .is_some_and(|u| Instant::now() < u);
                ui.vertical_centered(|ui| {
                    badge_pill(
                        ui,
                        speech,
                        theme.bg_card,
                        if annoyed_active {
                            theme.danger
                        } else {
                            theme.text_primary
                        },
                        if annoyed_active {
                            theme.danger.gamma_multiply(0.65)
                        } else {
                            theme.border
                        },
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
                    let now = Instant::now();
                    state.live2d_poke_amp = 1.0;
                    state.live2d_poke_streak = state.live2d_poke_streak.saturating_add(1);
                    state.live2d_last_poke_at = Some(now);
                    if state.live2d_poke_streak >= 4 {
                        state.live2d_annoyed_until = Some(now + Duration::from_secs(5));
                    }
                    let is_annoyed = state.live2d_poke_streak >= 4
                        || state.live2d_annoyed_until.is_some_and(|u| now < u);
                    state.live2d_speech_idx = if is_annoyed {
                        if (3..=5).contains(&state.live2d_speech_idx) {
                            3 + ((state.live2d_speech_idx - 3 + 1) % 3)
                        } else {
                            3
                        }
                    } else {
                        (state.live2d_speech_idx + 1) % LIVE2D_SPEECHES.len()
                    };
                    messages.push(AppMessage::PlayPokeSfx {
                        annoyed: is_annoyed,
                    });
                    messages.push(AppMessage::PlayLive2dVoice(state.live2d_speech_idx));
                    let origin = resp.interact_pointer_pos().unwrap_or(stage_rect.center());
                    let spark_count = if is_annoyed { 12 } else { 10 };
                    for i in 0..spark_count {
                        let ang =
                            (std::f32::consts::TAU * i as f32) / spark_count as f32 + (i as f32) * 0.13;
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

    let look_x = state.live2d_look[0];
    let look_y = state.live2d_look[1];
    let poke = state.live2d_poke_amp;
    let annoyed_active = state
        .live2d_annoyed_until
        .is_some_and(|u| Instant::now() < u);
    let annoyed_level: u8 = if !annoyed_active {
        0
    } else if state.live2d_poke_streak >= 7 {
        2
    } else {
        1
    };

    let (blink_amt, happy_poke) = compute_blink_state(t, poke);
    let frame_idx = select_blink_frame_index(
        state.live2d_textures.len(),
        blink_amt,
        happy_poke && annoyed_level == 0,
        annoyed_level > 0,
    );
    let Some(tex) = state.live2d_textures.get(frame_idx) else {
        return;
    };

    let breath = (t * 2.2).sin() * 0.025;
    let bob_y = (t * 2.2).sin() * 4.0 + look_y * 6.0 + poke * 7.0;
    let annoyed_shake = if annoyed_level > 0 {
        (t * 48.0).sin() * 4.0 * poke
    } else {
        0.0
    };
    let shift_x = look_x * 11.0 + annoyed_shake;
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

    // Framed rounded portrait using pre-baked pixel-grid eye blink / annoyed glare texture
    let frame_rect = img_rect.expand(4.0);
    painter.rect_filled(frame_rect, CornerRadius::same(18), theme.border);
    painter.image(
        tex.id(),
        img_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    let border_col = if annoyed_level > 0 {
        theme.danger.gamma_multiply(0.85)
    } else {
        theme.accent.gamma_multiply(0.65)
    };
    painter.rect_stroke(
        img_rect,
        CornerRadius::same(14),
        Stroke::new(2.0_f32, border_col),
        egui::StrokeKind::Inside,
    );

    if annoyed_level > 0 {
        paint_annoyed_illustrations(&painter, img_rect, t, annoyed_level);
    }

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
        let spark_col = if annoyed_level > 0 {
            if i % 2 == 0 {
                Color32::from_rgb(0xE0, 0x4F, 0x5F)
            } else {
                Color32::from_rgb(0xF5, 0x9E, 0x42)
            }
        } else {
            theme.accent
        };
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(sp[0], sp[1]), Vec2::splat(sz)),
            CornerRadius::same(1),
            spark_col.gamma_multiply(sp[4]),
        );
    }
}

/// Paints pixel-art anime annoyed overlays (`💢` anger vein, gloom lines, and steam puffs).
fn paint_annoyed_illustrations(
    painter: &egui::Painter,
    img_rect: Rect,
    t: f32,
    annoyed_level: u8,
) {
    // 1. Forehead gloom lines along the upper edge of the portrait
    let gloom_col = Color32::from_rgba_unmultiplied(0x2F, 0x24, 0x42, 130);
    let line_count = 9;
    for k in 0..line_count {
        let fx = img_rect.left() + img_rect.width() * (0.14 + (k as f32) * 0.09);
        let wobble = (t * 4.0 + k as f32).sin() * 2.0;
        let len = 18.0 + ((k % 3) as f32) * 10.0 + wobble;
        let seg_h = 4.0;
        let mut sy = img_rect.top() + 4.0;
        let mut step = 0usize;
        while sy < img_rect.top() + len {
            let fade = (1.0 - (sy - img_rect.top()) / len).clamp(0.15, 1.0);
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(fx, sy), Vec2::new(3.0, seg_h)),
                CornerRadius::ZERO,
                gloom_col.gamma_multiply(fade),
            );
            sy += seg_h + 1.0;
            step += 1;
            if step > 8 {
                break;
            }
        }
    }

    // 2. Pulsing pixel-art anime anger vein (`💢`) at upper-right corner
    let pulse = 1.0 + (t * 10.0).sin() * 0.14;
    let px = (4.2 * pulse).max(3.0);
    let origin = Pos2::new(img_rect.right() - 26.0, img_rect.top() + 26.0);
    let red = Color32::from_rgb(0xE0, 0x4F, 0x5F);
    let hi = Color32::from_rgb(0xFF, 0xB4, 0xBC);
    let offsets = [
        // Top-left L
        (-2, -1), (-1, -1), (-1, -2),
        // Top-right L
        (1, -2), (1, -1), (2, -1),
        // Bottom-left L
        (-2, 1), (-1, 1), (-1, 2),
        // Bottom-right L
        (1, 2), (1, 1), (2, 1),
    ];
    for (ox, oy) in offsets {
        let p = Pos2::new(origin.x + ox as f32 * px, origin.y + oy as f32 * px);
        painter.rect_filled(
            Rect::from_center_size(p, Vec2::splat(px)),
            CornerRadius::ZERO,
            red,
        );
    }
    for (hx, hy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        let p = Pos2::new(origin.x + hx as f32 * px, origin.y + hy as f32 * px);
        painter.rect_filled(
            Rect::from_center_size(p, Vec2::splat(px * 0.5)),
            CornerRadius::ZERO,
            hi,
        );
    }

    // 3. Super-annoyed extras: rising pixel steam puffs on both sides + `!!` badge
    if annoyed_level >= 2 {
        for side in [-1.0_f32, 1.0_f32] {
            for puff in 0..3 {
                let phase = (t * 1.6 + puff as f32 * 0.33 + if side > 0.0 { 0.15 } else { 0.0 }) % 1.0;
                let base_x = if side < 0.0 {
                    img_rect.left() - 10.0
                } else {
                    img_rect.right() + 10.0
                };
                let cx = base_x + side * phase * 14.0;
                let cy = img_rect.center().y - 10.0 - phase * 48.0;
                let alpha = (1.0 - phase).clamp(0.0, 1.0);
                let sz = 5.0 + phase * 5.0;
                let puff_col = Color32::from_rgba_unmultiplied(0xF6, 0xEC, 0xE6, (alpha * 220.0) as u8);
                let rim_col = Color32::from_rgba_unmultiplied(0x8D, 0x7A, 0x7E, (alpha * 140.0) as u8);
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(cx, cy), Vec2::splat(sz + 2.0)),
                    CornerRadius::ZERO,
                    rim_col,
                );
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(cx, cy), Vec2::splat(sz)),
                    CornerRadius::ZERO,
                    puff_col,
                );
            }
        }

        // Crisp pixel-art `!!` in upper-left corner
        let ex_origin = Pos2::new(img_rect.left() + 18.0, img_rect.top() + 16.0);
        let bounce = ((t * 12.0).sin() * 2.0).round();
        for dx in [0.0_f32, 8.0_f32] {
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(ex_origin.x + dx, ex_origin.y + bounce), Vec2::new(4.0, 12.0)),
                CornerRadius::ZERO,
                red,
            );
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(ex_origin.x + dx, ex_origin.y + 15.0 + bounce), Vec2::new(4.0, 4.0)),
                CornerRadius::ZERO,
                red,
            );
        }
    }
}

fn compute_blink_state(t: f32, poke: f32) -> (f32, bool) {
    let blink_phase = t % 3.4;
    let auto_blink = if blink_phase > 3.10 {
        ease_blink((blink_phase - 3.10) / 0.30)
    } else {
        0.0
    };
    let poke_squint = if poke > 0.15 {
        (poke * 1.15).powf(0.9).min(1.0)
    } else {
        0.0
    };
    let blink_amt = auto_blink.max(poke_squint);
    let happy_poke = poke_squint > 0.2 && poke_squint >= auto_blink;
    (blink_amt, happy_poke)
}

fn select_blink_frame_index(
    frame_count: usize,
    blink_amt: f32,
    happy_poke: bool,
    annoyed: bool,
) -> usize {
    if frame_count < 6 {
        return 0;
    }
    if annoyed && frame_count >= 7 && blink_amt < 0.70 {
        return 6;
    }
    if happy_poke && blink_amt >= 0.45 {
        5
    } else if blink_amt >= 0.90 {
        4
    } else if blink_amt >= 0.70 {
        3
    } else if blink_amt >= 0.42 {
        2
    } else if blink_amt >= 0.16 {
        1
    } else {
        0
    }
}

/// Smooth sine-power easing over `[0.0, 1.0]` for natural blink motion.
pub(crate) fn ease_blink(progress: f32) -> f32 {
    let clamped = progress.clamp(0.0, 1.0);
    (clamped * std::f32::consts::PI).sin().max(0.0).powf(1.35)
}

/// Classifies pixels belonging to the cooler/darker eye cavities vs warm pinkish face skin.
pub(crate) fn is_eye_pixel(r: u8, g: u8, b: u8) -> bool {
    (r as i32 - b as i32) <= 20 || (r as u32 + g as u32 + b as u32) < 435
}

/// Flood-fills connected eye pixels inside a bounded facial search window.
#[allow(clippy::too_many_arguments)]
pub(crate) fn detect_eye_mask(
    rgba: &[u8],
    w: usize,
    h: usize,
    seed_fx: f32,
    seed_fy: f32,
    x_min_f: f32,
    x_max_f: f32,
    y_min_f: f32,
    y_max_f: f32,
) -> Vec<bool> {
    let mut mask = vec![false; w * h];
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return mask;
    }

    let x0 = ((w as f32 * x_min_f).floor() as isize).clamp(0, w as isize - 1) as usize;
    let x1 = ((w as f32 * x_max_f).ceil() as isize).clamp(x0 as isize, w as isize - 1) as usize;
    let y0 = ((h as f32 * y_min_f).round() as isize).clamp(0, h as isize - 1) as usize;
    let y1 = ((h as f32 * y_max_f).ceil() as isize).clamp(y0 as isize, h as isize - 1) as usize;

    let sx_pref = ((w as f32 * seed_fx).round() as isize).clamp(x0 as isize, x1 as isize) as usize;
    let sy_pref = ((h as f32 * seed_fy).round() as isize).clamp(y0 as isize, y1 as isize) as usize;

    let mut start = None;
    'search: for rad in 0..=4isize {
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                let cx = sx_pref as isize + dx;
                let cy = sy_pref as isize + dy;
                if cx >= x0 as isize && cx <= x1 as isize && cy >= y0 as isize && cy <= y1 as isize
                {
                    let (ux, uy) = (cx as usize, cy as usize);
                    let i = (uy * w + ux) * 4;
                    if is_eye_pixel(rgba[i], rgba[i + 1], rgba[i + 2]) {
                        start = Some((ux, uy));
                        break 'search;
                    }
                }
            }
        }
    }

    let Some((sx, sy)) = start else {
        return mask;
    };

    let mut queue = VecDeque::new();
    mask[sy * w + sx] = true;
    queue.push_back((sx, sy));

    while let Some((cx, cy)) = queue.pop_front() {
        let neighbors = [
            cx.checked_sub(1).map(|nx| (nx, cy)),
            if cx + 1 <= x1 { Some((cx + 1, cy)) } else { None },
            cy.checked_sub(1).map(|ny| (cx, ny)),
            if cy + 1 <= y1 { Some((cx, cy + 1)) } else { None },
        ];
        for (nx, ny) in neighbors.into_iter().flatten() {
            if nx < x0 || nx > x1 || ny < y0 || ny > y1 {
                continue;
            }
            let idx = ny * w + nx;
            if mask[idx] {
                continue;
            }
            let p = idx * 4;
            if is_eye_pixel(rgba[p], rgba[p + 1], rgba[p + 2]) {
                mask[idx] = true;
                queue.push_back((nx, ny));
            }
        }
    }

    // Prune isolated eyebrow/lash overhang pixels along the upper search boundary
    if y0 + 1 <= y1 {
        for x in x0..=x1 {
            if mask[y0 * w + x] && !mask[(y0 + 1) * w + x] {
                mask[y0 * w + x] = false;
            }
        }
    }

    mask
}

/// Marks non-skin eyebrow pixels inside a bounded facial window, excluding `eye_mask`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn detect_brow_mask(
    rgba: &[u8],
    eye_mask: &[bool],
    w: usize,
    h: usize,
    x_min_f: f32,
    x_max_f: f32,
    y_min_f: f32,
    y_max_f: f32,
) -> Vec<bool> {
    let mut mask = vec![false; w * h];
    if w == 0 || h == 0 || rgba.len() < w * h * 4 || eye_mask.len() < w * h {
        return mask;
    }

    let x0 = ((w as f32 * x_min_f).floor() as isize).clamp(0, w as isize - 1) as usize;
    let x1 = ((w as f32 * x_max_f).ceil() as isize).clamp(x0 as isize, w as isize - 1) as usize;
    let y0 = ((h as f32 * y_min_f).round() as isize).clamp(0, h as isize - 1) as usize;
    let y1 = ((h as f32 * y_max_f).round() as isize).clamp(y0 as isize, h as isize - 1) as usize;

    for y in y0..=y1 {
        for x in x0..=x1 {
            let idx = y * w + x;
            if eye_mask[idx] {
                continue;
            }
            let p = idx * 4;
            let (r, b) = (rgba[p], rgba[p + 2]);
            let is_skin = r > 170 && (r as i32 - b as i32) > 15;
            if !is_skin {
                mask[idx] = true;
            }
        }
    }

    mask
}

/// Paints pixelated eyelids, lash line, and synchronized eyebrow shifts for blink/poke/glare.
#[allow(clippy::too_many_arguments)]
pub(crate) fn bake_blink_frame(
    base_rgba: &[u8],
    w: usize,
    h: usize,
    left_mask: &[bool],
    right_mask: &[bool],
    left_brow: &[bool],
    right_brow: &[bool],
    blink_amt: f32,
    happy_poke: bool,
    annoyed: bool,
) -> Vec<u8> {
    let mut out = base_rgba.to_vec();
    if blink_amt <= 0.01 && !annoyed {
        return out;
    }
    paint_eye_mask_blink(
        base_rgba,
        &mut out,
        w,
        h,
        left_mask,
        blink_amt,
        happy_poke,
        annoyed,
        true,
    );
    paint_eye_mask_blink(
        base_rgba,
        &mut out,
        w,
        h,
        right_mask,
        blink_amt,
        happy_poke,
        annoyed,
        false,
    );
    paint_brow_shift(
        base_rgba,
        &mut out,
        w,
        h,
        left_brow,
        blink_amt,
        happy_poke,
        annoyed,
        true,
    );
    paint_brow_shift(
        base_rgba,
        &mut out,
        w,
        h,
        right_brow,
        blink_amt,
        happy_poke,
        annoyed,
        false,
    );
    out
}

#[allow(clippy::too_many_arguments)]
fn paint_brow_shift(
    src: &[u8],
    dst: &mut [u8],
    w: usize,
    h: usize,
    brow_mask: &[bool],
    blink_amt: f32,
    happy_poke: bool,
    annoyed: bool,
    is_left: bool,
) {
    let mut min_x = w;
    let mut max_x = 0usize;
    let mut found = false;

    for y in 0..h {
        for x in 0..w {
            if brow_mask[y * w + x] {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                found = true;
            }
        }
    }
    if !found || min_x > max_x {
        return;
    }

    let top_skin = sample_bridge_skin(src, w, h, [0xCE, 0xA4, 0xAE]);
    let mid_x = (min_x + max_x) as f32 * 0.5;
    let half_w = ((max_x - min_x) as f32 * 0.5).max(1.0);

    let mut col_dy = vec![0isize; max_x - min_x + 1];
    let mut any_move = false;
    for x in min_x..=max_x {
        let u = ((x as f32 - mid_x) / half_w).clamp(-1.0, 1.0);
        let arch = (1.0 - u * u).max(0.0);
        let dy = if annoyed {
            let inward = if is_left {
                (u + 1.0) * 0.5
            } else {
                (1.0 - u) * 0.5
            };
            (0.5 + 2.0 * inward).round() as isize
        } else if happy_poke {
            (2.0 * blink_amt - 1.0 * arch * blink_amt).round() as isize
        } else {
            (blink_amt * 3.5).round() as isize
        };
        if dy != 0 {
            any_move = true;
        }
        col_dy[x - min_x] = dy;
    }
    if !any_move {
        return;
    }

    // Pass 1: reveal forehead skin where original brow pixels move away
    for y in 0..h {
        for x in min_x..=max_x {
            let idx = y * w + x;
            if brow_mask[idx] && col_dy[x - min_x] != 0 {
                let p = idx * 4;
                dst[p] = top_skin[0];
                dst[p + 1] = top_skin[1];
                dst[p + 2] = top_skin[2];
                dst[p + 3] = 255;
            }
        }
    }

    // Pass 2: stamp original brow pixels at their shifted vertical position
    for y in 0..h {
        for x in min_x..=max_x {
            let idx = y * w + x;
            if brow_mask[idx] {
                let dy = col_dy[x - min_x];
                let ny = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                let sp = idx * 4;
                let dp = (ny * w + x) * 4;
                dst[dp..dp + 4].copy_from_slice(&src[sp..sp + 4]);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_eye_mask_blink(
    src: &[u8],
    dst: &mut [u8],
    w: usize,
    h: usize,
    mask: &[bool],
    blink_amt: f32,
    happy_poke: bool,
    annoyed: bool,
    is_left: bool,
) {
    let mut min_x = w;
    let mut max_x = 0usize;
    let mut eye_top = h;
    let mut eye_bot = 0usize;

    for y in 0..h {
        for x in 0..w {
            if mask[y * w + x] {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                eye_top = eye_top.min(y);
                eye_bot = eye_bot.max(y);
            }
        }
    }

    if min_x > max_x || eye_top > eye_bot {
        return;
    }

    let top_skin = sample_bridge_skin(src, w, h, [0xCE, 0xA4, 0xAE]);
    let eye_h = (eye_bot - eye_top + 1) as f32;
    let span_y = (eye_bot - eye_top).max(1) as f32;
    let mid_x = (min_x + max_x) as f32 * 0.5;
    let half_w = ((max_x - min_x) as f32 * 0.5).max(1.0);

    for x in min_x..=max_x {
        let bot_skin = sample_skin_below(src, mask, w, h, x, eye_bot, [0xD4, 0x9C, 0xA3]);
        let u = ((x as f32 - mid_x) / half_w).clamp(-1.0, 1.0);
        let arch = (1.0 - u * u).max(0.0);

        let (upper_y, lower_y, draw_lash) = if annoyed {
            // Half-lidded deadpan / angry-slanted kuudere glare toward nose bridge
            let slant = if is_left {
                eye_h * 0.14 * u
            } else {
                -eye_h * 0.14 * u
            };
            let uy = (eye_top as f32 + eye_h * 0.38 + slant).clamp(eye_top as f32, eye_bot as f32);
            (uy, eye_bot as f32 + 1.0, true)
        } else {
            let curve_dip = if happy_poke {
                -eye_h * 0.16 * blink_amt
            } else {
                eye_h * 0.08 * blink_amt
            };
            let uy = (eye_top as f32 + eye_h * 0.70 * blink_amt + curve_dip * arch)
                .clamp(eye_top as f32, eye_bot as f32);
            let ly = if blink_amt >= 0.90 {
                uy
            } else {
                (eye_bot as f32 - eye_h * 0.30 * blink_amt * arch.powf(0.75))
                    .clamp(uy, eye_bot as f32)
            };
            (uy, ly, blink_amt >= 0.25 && u.abs() <= 0.85)
        };
        let lash_y = (upper_y.round() as isize).clamp(eye_top as isize, eye_bot as isize) as usize;

        for y in eye_top..=eye_bot {
            if !mask[y * w + x] {
                continue;
            }
            let p = (y * w + x) * 4;
            if draw_lash && y == lash_y {
                dst[p] = 0x47;
                dst[p + 1] = 0x30;
                dst[p + 2] = 0x2C;
                dst[p + 3] = 255;
            } else if (y as f32) <= upper_y {
                let t_vert = ((y - eye_top) as f32 / span_y).clamp(0.0, 1.0);
                dst[p] = lerp_u8(top_skin[0], bot_skin[0], t_vert);
                dst[p + 1] = lerp_u8(top_skin[1], bot_skin[1], t_vert);
                dst[p + 2] = lerp_u8(top_skin[2], bot_skin[2], t_vert);
                dst[p + 3] = 255;
            } else if (y as f32) >= lower_y {
                dst[p] = bot_skin[0];
                dst[p + 1] = bot_skin[1];
                dst[p + 2] = bot_skin[2];
                dst[p + 3] = 255;
            }
        }
    }
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8
}

fn sample_bridge_skin(src: &[u8], w: usize, h: usize, fallback: [u8; 3]) -> [u8; 3] {
    let bx = ((w as f32 * 0.48).round() as usize).min(w.saturating_sub(1));
    let by = ((h as f32 * 0.44).round() as usize).min(h.saturating_sub(1));
    for dx in 0..=2isize {
        let sx = (bx as isize + dx).clamp(0, w.saturating_sub(1) as isize) as usize;
        let p = (by * w + sx) * 4;
        if src[p] > 180 && (src[p] as i32 - src[p + 2] as i32) > 15 {
            return [src[p], src[p + 1], src[p + 2]];
        }
    }
    fallback
}

fn sample_skin_below(
    src: &[u8],
    mask: &[bool],
    w: usize,
    h: usize,
    x: usize,
    eye_bot: usize,
    fallback: [u8; 3],
) -> [u8; 3] {
    for off in 1..=3usize {
        let uy = eye_bot + off;
        if uy >= h {
            break;
        }
        if mask[uy * w + x] {
            continue;
        }
        let p = (uy * w + x) * 4;
        if src[p] > 175 && (src[p] as i32 - src[p + 2] as i32) > 12 {
            return [src[p], src[p + 1], src[p + 2]];
        }
    }
    fallback
}

/// Decodes, detects both eyes on the active pixel grid, and caches 6 pre-baked pixelated blink frames.
fn ensure_live2d_texture(ctx: &egui::Context, state: &mut AppState) {
    if state.live2d_rgba.is_none() {
        if let Ok(decoded) = image::load_from_memory(LIVE2D_PORTRAIT_PNG) {
            let rgba = decoded.to_rgba8();
            let (w, h) = rgba.dimensions();
            state.live2d_rgba = Some((w as usize, h as usize, rgba.into_raw()));
        }
    }

    let wanted_key = LIVE2D_PIXEL_RES;
    if !state.live2d_textures.is_empty() && state.live2d_tex_key == wanted_key {
        return;
    }

    let Some((src_w, src_h, ref src_rgba)) = state.live2d_rgba else {
        return;
    };

    let h = wanted_key as usize;
    let w = ((src_w * h) / src_h.max(1)).max(40);
    let mut base_rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        let sy = (y * src_h) / h;
        for x in 0..w {
            let sx = (x * src_w) / w;
            let si = (sy * src_w + sx) * 4;
            let di = (y * w + x) * 4;
            base_rgba[di..di + 4].copy_from_slice(&src_rgba[si..si + 4]);
        }
    }

    let left_mask = detect_eye_mask(&base_rgba, w, h, 0.365, 0.48, 0.315, 0.43, 0.38, 0.57);
    let right_mask = detect_eye_mask(&base_rgba, w, h, 0.625, 0.48, 0.56, 0.70, 0.38, 0.57);
    let left_brow = detect_brow_mask(&base_rgba, &left_mask, w, h, 0.27, 0.43, 0.34, 0.405);
    let right_brow = detect_brow_mask(&base_rgba, &right_mask, w, h, 0.56, 0.72, 0.34, 0.385);

    let specs = [
        (0.0_f32, false, false),
        (0.28, false, false),
        (0.58, false, false),
        (0.86, false, false),
        (1.0, false, false),
        (1.0, true, false),
        (0.0, false, true),
    ];

    state.live2d_textures = specs
        .iter()
        .enumerate()
        .map(|(idx, (amt, happy, annoyed))| {
            let frame_rgba = if *amt <= 0.01 && !*annoyed {
                base_rgba.clone()
            } else {
                bake_blink_frame(
                    &base_rgba,
                    w,
                    h,
                    &left_mask,
                    &right_mask,
                    &left_brow,
                    &right_brow,
                    *amt,
                    *happy,
                    *annoyed,
                )
            };
            let img = ColorImage::from_rgba_unmultiplied([w, h], &frame_rgba);
            ctx.load_texture(
                format!("tahucchi_live2d_blink_{idx}"),
                img,
                TextureOptions::NEAREST,
            )
        })
        .collect();
    state.live2d_tex_key = wanted_key;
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
    use super::{
        bake_blink_frame, detect_brow_mask, detect_eye_mask, ease_blink, LIVE2D_ANNOYED_SFX,
        LIVE2D_PIXEL_RES, LIVE2D_POKE_SFX, LIVE2D_PORTRAIT_PNG, LIVE2D_SPEECHES,
        LIVE2D_VOICE_CLIPS,
    };

    #[test]
    fn live2d_portrait_and_voice_assets_decode_cleanly() {
        let img = image::load_from_memory(LIVE2D_PORTRAIT_PNG)
            .expect("bundled tahucchi_live2d.png should decode");
        assert_eq!(img.width(), 560);
        assert_eq!(img.height(), 280);
        assert_eq!(LIVE2D_PIXEL_RES, 50);
        assert_eq!(LIVE2D_VOICE_CLIPS.len(), LIVE2D_SPEECHES.len());
        for (i, clip) in LIVE2D_VOICE_CLIPS.iter().enumerate() {
            assert!(!clip.is_empty(), "voice clip {i} should not be empty");
        }
        assert!(LIVE2D_POKE_SFX.starts_with(b"RIFF"));
        assert!(LIVE2D_ANNOYED_SFX.starts_with(b"RIFF"));
    }

    #[test]
    fn ease_blink_stays_bounded_and_symmetric() {
        assert_eq!(ease_blink(-0.2), 0.0);
        assert_eq!(ease_blink(0.0), 0.0);
        assert!((ease_blink(0.5) - 1.0).abs() < 1e-5);
        assert!(ease_blink(1.0) < 1e-5);
        assert_eq!(ease_blink(1.5), 0.0);
    }

    #[test]
    fn detects_eyes_and_bakes_blink_only_inside_eye_masks() {
        let decoded = image::load_from_memory(LIVE2D_PORTRAIT_PNG)
            .expect("bundled tahucchi_live2d.png should decode")
            .to_rgba8();
        let (sw, sh) = (decoded.width() as usize, decoded.height() as usize);
        let src_raw = decoded.into_raw();

        let h = LIVE2D_PIXEL_RES as usize;
        let w = (sw * h) / sh;
        let mut small = vec![0u8; w * h * 4];
        for y in 0..h {
            let sy = (y * sh) / h;
            for x in 0..w {
                let sx = (x * sw) / w;
                let si = (sy * sw + sx) * 4;
                let di = (y * w + x) * 4;
                small[di..di + 4].copy_from_slice(&src_raw[si..si + 4]);
            }
        }

        let left = detect_eye_mask(&small, w, h, 0.365, 0.48, 0.315, 0.43, 0.38, 0.57);
        let right = detect_eye_mask(&small, w, h, 0.625, 0.48, 0.56, 0.70, 0.38, 0.57);
        let left_brow = detect_brow_mask(&small, &left, w, h, 0.27, 0.43, 0.34, 0.405);
        let right_brow = detect_brow_mask(&small, &right, w, h, 0.56, 0.72, 0.34, 0.385);
        assert!(left.iter().filter(|&&m| m).count() > 60);
        assert!(right.iter().filter(|&&m| m).count() > 60);
        assert!(left_brow.iter().filter(|&&m| m).count() > 20);
        assert!(right_brow.iter().filter(|&&m| m).count() > 20);

        // Verify eyebrows and left eyebrow tail (x <= 30, y <= 20) are completely excluded from eye masks
        let eyebrow_row_end = 19 * w;
        assert!(left[..eyebrow_row_end].iter().all(|&m| !m));
        assert!(right[..eyebrow_row_end].iter().all(|&m| !m));
        for y in 0..=20 {
            for x in 0..=30 {
                assert!(!left[y * w + x], "left brow tail leaked at ({x},{y})");
            }
        }

        let closed = bake_blink_frame(
            &small,
            w,
            h,
            &left,
            &right,
            &left_brow,
            &right_brow,
            1.0,
            false,
            false,
        );
        let mut changed = 0usize;
        let mut brow_shifted = 0usize;
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                let p = idx * 4;
                if closed[p..p + 4] != small[p..p + 4] {
                    assert!(
                        (17..=29).contains(&y),
                        "blink modified pixel outside eye+brow rows at ({x},{y})"
                    );
                    if y == 17 || y == 18 {
                        brow_shifted += 1;
                    }
                    changed += 1;
                }
            }
        }
        assert!(changed > 60);
        assert!(brow_shifted > 10, "expected brows to shift down on closed blink");

        let glare = bake_blink_frame(
            &small,
            w,
            h,
            &left,
            &right,
            &left_brow,
            &right_brow,
            0.0,
            false,
            true,
        );
        let mut glare_changed = 0usize;
        let mut glare_brow_shifted = 0usize;
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                let p = idx * 4;
                if glare[p..p + 4] != small[p..p + 4] {
                    assert!(
                        (17..=29).contains(&y),
                        "annoyed glare leaked outside eye+brow rows at ({x},{y})"
                    );
                    if y == 17 || y == 18 {
                        glare_brow_shifted += 1;
                    }
                    glare_changed += 1;
                }
            }
        }
        assert!(glare_changed > 20);
        assert!(glare_brow_shifted > 5, "expected brows to furrow on annoyed glare");
    }
}

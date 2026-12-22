// --- FILE PURPOSE ---
// Overview tab featuring the animated 100×50 pixel-art Live2D Tahucchi hero stage
// (poke SFX, annoyed click-streak reactions, Japanese kuudere voice lines), scrollable KPI cards,
// the dancing companion mascot widget, and bottom pop-up docks (Cloud Logs, Console, Grudges, MC Worlds).

use crate::app::message::AppMessage;
use crate::app::state::{AppState, OverviewPopup};
use crate::domain::LogLevel;
use crate::services::mascot_service::decode_gif_frames;
use crate::services::process_service::BotRunner;
use crate::ui::components::{badge_pill, draw_kpi_card, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::{format_channel_named, format_num, format_ts};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect,
    RichText, ScrollArea, Sense, Stroke, TextureOptions, Ui, Vec2,
};
use std::time::{Duration, Instant};

const LIVE2D_PORTRAIT_GIF: &[u8] = include_bytes!("../../../assets/tahucchi_live2d.gif");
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
    is_running: bool,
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
        render_overview_popup(
            ui.ctx(),
            popup,
            state,
            runner,
            is_running,
            theme,
            &offended,
            messages,
        );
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

    let Some(tex) = advance_live2d_gif_frame(state, annoyed_level > 0) else {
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

/// Decodes the bundled `100×50` pixel-art Tahucchi GIF once and uploads each frame with `NEAREST`.
fn ensure_live2d_texture(ctx: &egui::Context, state: &mut AppState) {
    if !state.live2d_textures.is_empty() {
        return;
    }

    let Ok(frames) = decode_gif_frames(LIVE2D_PORTRAIT_GIF) else {
        return;
    };
    if frames.is_empty() {
        return;
    }

    state.live2d_frame_delays_ms = frames.iter().map(|f| f.delay_ms.max(30)).collect();
    state.live2d_textures = frames
        .into_iter()
        .enumerate()
        .map(|(idx, frame)| {
            let img = ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba);
            ctx.load_texture(
                format!("tahucchi_live2d_gif_{idx}"),
                img,
                TextureOptions::NEAREST,
            )
        })
        .collect();
    state.live2d_frame_idx = 0;
    state.live2d_last_frame_at = Instant::now();
}

fn advance_live2d_gif_frame(state: &mut AppState, annoyed: bool) -> Option<&egui::TextureHandle> {
    if state.live2d_textures.is_empty() {
        return None;
    }
    let idx = state.live2d_frame_idx % state.live2d_textures.len();
    let base_delay = state
        .live2d_frame_delays_ms
        .get(idx)
        .copied()
        .unwrap_or(67)
        .max(30);
    let effective_delay = if annoyed {
        ((base_delay as f32) * 0.75).round().max(25.0) as u64
    } else {
        base_delay
    };
    if state.live2d_last_frame_at.elapsed() >= Duration::from_millis(effective_delay) {
        state.live2d_frame_idx = (idx + 1) % state.live2d_textures.len();
        state.live2d_last_frame_at = Instant::now();
    }
    state
        .live2d_textures
        .get(state.live2d_frame_idx % state.live2d_textures.len())
}

/// Renders the floating pop-up modal when one of the bottom dock tabs is active.
fn render_overview_popup(
    ctx: &egui::Context,
    popup: OverviewPopup,
    state: &mut AppState,
    runner: &BotRunner,
    is_running: bool,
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
                    if is_running {
                        if secondary_pill_btn(ui, theme, "Stop Local Bot", true).clicked() {
                            messages.push(AppMessage::StopBot);
                        }
                    } else if primary_pill_btn(ui, theme, "Start Local Bot", true).clicked() {
                        messages.push(AppMessage::StartBot);
                    }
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
        LIVE2D_ANNOYED_SFX, LIVE2D_POKE_SFX, LIVE2D_PORTRAIT_GIF, LIVE2D_SPEECHES,
        LIVE2D_VOICE_CLIPS,
    };
    use crate::services::mascot_service::decode_gif_frames;

    #[test]
    fn live2d_gif_voice_and_sfx_assets_decode_cleanly() {
        let frames =
            decode_gif_frames(LIVE2D_PORTRAIT_GIF).expect("bundled tahucchi_live2d.gif should decode");
        assert!(frames.len() >= 20, "expected animated GIF with >= 20 frames");
        for (i, frame) in frames.iter().enumerate() {
            assert_eq!(frame.width, 100, "frame {i} width mismatch");
            assert_eq!(frame.height, 50, "frame {i} height mismatch");
            assert!(frame.delay_ms > 0, "frame {i} delay should be positive");
            assert_eq!(frame.rgba.len(), 100 * 50 * 4, "frame {i} rgba size mismatch");
        }
        assert_eq!(LIVE2D_VOICE_CLIPS.len(), LIVE2D_SPEECHES.len());
        for (i, clip) in LIVE2D_VOICE_CLIPS.iter().enumerate() {
            assert!(!clip.is_empty(), "voice clip {i} should not be empty");
        }
        assert!(LIVE2D_POKE_SFX.starts_with(b"RIFF"));
        assert!(LIVE2D_ANNOYED_SFX.starts_with(b"RIFF"));
    }
}

// interactive live2d tahucchi hero stage with cursor parallax, poke streaks, and annoyed overlays

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::services::mascot::decodeGifFrames;
use crate::ui::components::badgePill;
use crate::ui::theme::ThemePalette;
use crate::ui::views::overview::live2d_assets::{
    annoyed_speech_indices, calm_speech_indices, live2d_portrait_gif, live2d_speeches,
};
use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect,
    RichText, Sense, Stroke, TextureOptions, Ui, Vec2,
};
use std::time::{Duration, Instant};

// fn renderLive2dHero(ui, state, theme, messages)
// └── renders the centerpiece live2d portrait frame with dialogue badge and poke tracking
pub(crate) fn renderLive2dHero(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ensureLive2dTexture(ui.ctx(), state);

    theme.cardFrame().show(ui, |ui| {
        ui.set_width((ui.available_width() - 4.0).max(260.0));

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
            badgePill(ui, &mood_text, theme.bg_subtle, theme.accent, theme.border);
        });

        ui.add_space(8.0);

        Frame::new()
            .fill(theme.bg_app)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                // decay poke streak after a brief calm pause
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

                let speech = live2d_speeches[state.live2d_speech_idx % live2d_speeches.len()];
                let annoyed_active = state
                    .live2d_annoyed_until
                    .is_some_and(|until| Instant::now() < until);
                ui.vertical_centered(|ui| {
                    badgePill(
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

                let stage_width = ui.available_width().max(260.0);
                let stage_height = (ui.ctx().screen_rect().height() * 0.44).clamp(250.0, 350.0);
                let (stage_rect, response) =
                    ui.allocate_exact_size(Vec2::new(stage_width, stage_height), Sense::click());

                // smooth cursor tracking inside stage bounds
                let (target_x, target_y) = if let Some(pointer) = ui.ctx().pointer_hover_pos() {
                    if stage_rect.contains(pointer) {
                        let nx = ((pointer.x - stage_rect.center().x) / (stage_rect.width() * 0.5))
                            .clamp(-1.0, 1.0);
                        let ny = ((pointer.y - stage_rect.center().y)
                            / (stage_rect.height() * 0.5))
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

                if response.clicked() {
                    let now = Instant::now();
                    state.live2d_poke_amp = 1.0;
                    state.live2d_poke_streak = state.live2d_poke_streak.saturating_add(1);
                    state.live2d_last_poke_at = Some(now);
                    if state.live2d_poke_streak >= 4 {
                        state.live2d_annoyed_until = Some(now + Duration::from_secs(5));
                    }
                    let is_annoyed = state.live2d_poke_streak >= 4
                        || state.live2d_annoyed_until.is_some_and(|until| now < until);
                    // cycle through annoyed or calm speech pools separately
                    let pool = if is_annoyed {
                        annoyed_speech_indices
                    } else {
                        calm_speech_indices
                    };
                    let next_speech_idx = match pool
                        .iter()
                        .position(|&entry| entry == state.live2d_speech_idx)
                    {
                        Some(pos) => pool[(pos + 1) % pool.len()],
                        None => pool[0],
                    };
                    state.live2d_speech_idx = next_speech_idx;

                    messages.push(AppMessage::PlayPokeSfx {
                        annoyed: is_annoyed,
                    });
                    messages.push(AppMessage::PlayLive2dVoice(state.live2d_speech_idx));

                    let origin = response
                        .interact_pointer_pos()
                        .unwrap_or(stage_rect.center());
                    let spark_count = if is_annoyed { 12 } else { 10 };
                    for index in 0..spark_count {
                        let angle = (std::f32::consts::TAU * index as f32) / spark_count as f32
                            + (index as f32) * 0.13;
                        let speed = 1.8 + ((index % 3) as f32) * 0.85;
                        state.live2d_sparks.push([
                            origin.x,
                            origin.y,
                            angle.cos() * speed,
                            angle.sin() * speed - 0.8,
                            1.0,
                        ]);
                    }
                }

                if ui.is_rect_visible(stage_rect) {
                    paintLive2dStage(ui, stage_rect, state, theme);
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

// fn paintLive2dStage(ui, stage_rect, state, theme)
// └── paints the animated portrait frame, ambient pixel squares, shadow, and poke sparks
fn paintLive2dStage(ui: &Ui, stage_rect: Rect, state: &mut AppState, theme: &ThemePalette) {
    let painter = ui.painter_at(stage_rect);
    let elapsed = ui.ctx().input(|input| input.time) as f32;

    for index in 0..5 {
        let fx = stage_rect.left()
            + stage_rect.width() * (0.14 + (index as f32) * 0.18)
            + (elapsed * 0.55 + (index as f32) * 1.4).sin() * 14.0;
        let fy = stage_rect.top()
            + stage_rect.height() * (0.22 + ((index % 3) as f32) * 0.26)
            + (elapsed * 0.65 + (index as f32)).cos() * 10.0;
        let size = 10.0 + ((index % 2) as f32) * 4.0;
        let color = if index % 2 == 0 {
            theme.accent.gamma_multiply(0.14)
        } else {
            theme.border.gamma_multiply(0.28)
        };
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(fx, fy), Vec2::splat(size)),
            CornerRadius::same(2),
            color,
        );
    }

    let look_x = state.live2d_look[0];
    let look_y = state.live2d_look[1];
    let poke = state.live2d_poke_amp;
    let annoyed_active = state
        .live2d_annoyed_until
        .is_some_and(|until| Instant::now() < until);
    let annoyed_level: u8 = if !annoyed_active {
        0
    } else if state.live2d_poke_streak >= 7 {
        2
    } else {
        1
    };

    let Some(texture) = advanceLive2dGifFrame(state, annoyed_level > 0) else {
        return;
    };

    let breath = (elapsed * 2.2).sin() * 0.025;
    let bob_y = (elapsed * 2.2).sin() * 4.0 + look_y * 6.0 + poke * 7.0;
    let shake = if annoyed_level > 0 {
        (elapsed * 48.0).sin() * 4.0 * poke
    } else {
        0.0
    };
    let shift_x = look_x * 11.0 + shake;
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

    let frame_rect = img_rect.expand(4.0);
    painter.rect_filled(frame_rect, CornerRadius::same(18), theme.border);
    painter.image(
        texture.id(),
        img_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    let border_color = if annoyed_level > 0 {
        theme.danger.gamma_multiply(0.85)
    } else {
        theme.accent.gamma_multiply(0.65)
    };
    painter.rect_stroke(
        img_rect,
        CornerRadius::same(14),
        Stroke::new(2.0_f32, border_color),
        egui::StrokeKind::Inside,
    );

    if annoyed_level > 0 {
        paintAnnoyedIllustrations(&painter, img_rect, elapsed, annoyed_level);
    }

    let mut index = state.live2d_sparks.len();
    while index > 0 {
        index -= 1;
        state.live2d_sparks[index][0] += state.live2d_sparks[index][2];
        state.live2d_sparks[index][1] += state.live2d_sparks[index][3];
        state.live2d_sparks[index][4] -= 0.04;
        let spark = state.live2d_sparks[index];
        if spark[4] <= 0.0 {
            state.live2d_sparks.remove(index);
            continue;
        }
        let size = 5.0 * spark[4].max(0.3);
        let spark_color = if annoyed_level > 0 {
            if index % 2 == 0 {
                Color32::from_rgb(0xE0, 0x4F, 0x5F)
            } else {
                Color32::from_rgb(0xF5, 0x9E, 0x42)
            }
        } else {
            theme.accent
        };
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(spark[0], spark[1]), Vec2::splat(size)),
            CornerRadius::same(1),
            spark_color.gamma_multiply(spark[4]),
        );
    }
}

// fn paintAnnoyedIllustrations(painter, img_rect, elapsed, annoyed_level)
// └── draws pixel gloom lines, pulsing anger vein, and steam puffs when poked repeatedly
fn paintAnnoyedIllustrations(
    painter: &egui::Painter,
    img_rect: Rect,
    elapsed: f32,
    annoyed_level: u8,
) {
    let gloom_color = Color32::from_rgba_unmultiplied(0x2F, 0x24, 0x42, 130);
    for line_idx in 0..9 {
        let fx = img_rect.left() + img_rect.width() * (0.14 + (line_idx as f32) * 0.09);
        let wobble = (elapsed * 4.0 + line_idx as f32).sin() * 2.0;
        let length = 18.0 + ((line_idx % 3) as f32) * 10.0 + wobble;
        let segment_h = 4.0;
        let mut sy = img_rect.top() + 4.0;
        let mut step = 0_usize;
        while sy < img_rect.top() + length {
            let fade = (1.0 - (sy - img_rect.top()) / length).clamp(0.15, 1.0);
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(fx, sy), Vec2::new(3.0, segment_h)),
                CornerRadius::ZERO,
                gloom_color.gamma_multiply(fade),
            );
            sy += segment_h + 1.0;
            step += 1;
            if step > 8 {
                break;
            }
        }
    }

    let pulse = 1.0 + (elapsed * 10.0).sin() * 0.14;
    let pixel = (4.2 * pulse).max(3.0);
    let origin = Pos2::new(img_rect.right() - 26.0, img_rect.top() + 26.0);
    let red = Color32::from_rgb(0xE0, 0x4F, 0x5F);
    let highlight = Color32::from_rgb(0xFF, 0xB4, 0xBC);
    let offsets = [
        (-2, -1), (-1, -1), (-1, -2),
        (1, -2), (1, -1), (2, -1),
        (-2, 1), (-1, 1), (-1, 2),
        (1, 2), (1, 1), (2, 1),
    ];
    for (ox, oy) in offsets {
        let pos = Pos2::new(origin.x + ox as f32 * pixel, origin.y + oy as f32 * pixel);
        painter.rect_filled(
            Rect::from_center_size(pos, Vec2::splat(pixel)),
            CornerRadius::ZERO,
            red,
        );
    }
    for (hx, hy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        let pos = Pos2::new(origin.x + hx as f32 * pixel, origin.y + hy as f32 * pixel);
        painter.rect_filled(
            Rect::from_center_size(pos, Vec2::splat(pixel * 0.5)),
            CornerRadius::ZERO,
            highlight,
        );
    }

    if annoyed_level >= 2 {
        for side in [-1.0_f32, 1.0_f32] {
            for puff in 0..3 {
                let phase = (elapsed * 1.6
                    + puff as f32 * 0.33
                    + if side > 0.0 { 0.15 } else { 0.0 })
                    % 1.0;
                let base_x = if side < 0.0 {
                    img_rect.left() - 10.0
                } else {
                    img_rect.right() + 10.0
                };
                let cx = base_x + side * phase * 14.0;
                let cy = img_rect.center().y - 10.0 - phase * 48.0;
                let alpha = (1.0 - phase).clamp(0.0, 1.0);
                let size = 5.0 + phase * 5.0;
                let puff_color =
                    Color32::from_rgba_unmultiplied(0xF6, 0xEC, 0xE6, (alpha * 220.0) as u8);
                let rim_color =
                    Color32::from_rgba_unmultiplied(0x8D, 0x7A, 0x7E, (alpha * 140.0) as u8);
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(cx, cy), Vec2::splat(size + 2.0)),
                    CornerRadius::ZERO,
                    rim_color,
                );
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(cx, cy), Vec2::splat(size)),
                    CornerRadius::ZERO,
                    puff_color,
                );
            }
        }

        let ex_origin = Pos2::new(img_rect.left() + 18.0, img_rect.top() + 16.0);
        let bounce = ((elapsed * 12.0).sin() * 2.0).round();
        for dx in [0.0_f32, 8.0_f32] {
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(ex_origin.x + dx, ex_origin.y + bounce),
                    Vec2::new(4.0, 12.0),
                ),
                CornerRadius::ZERO,
                red,
            );
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(ex_origin.x + dx, ex_origin.y + 15.0 + bounce),
                    Vec2::new(4.0, 4.0),
                ),
                CornerRadius::ZERO,
                red,
            );
        }
    }
}

// fn ensureLive2dTexture(ctx, state)
// └── decodes the bundled animated gif once and uploads frames with nearest filtering
fn ensureLive2dTexture(ctx: &egui::Context, state: &mut AppState) {
    if !state.live2d_textures.is_empty() {
        return;
    }

    let Ok(frames) = decodeGifFrames(live2d_portrait_gif) else {
        return;
    };
    if frames.is_empty() {
        return;
    }

    state.live2d_frame_delays_ms = frames.iter().map(|frame| frame.delay_ms.max(30)).collect();
    state.live2d_textures = frames
        .into_iter()
        .enumerate()
        .map(|(index, frame)| {
            let image = ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba);
            ctx.load_texture(
                format!("tahucchi_live2d_gif_{index}"),
                image,
                TextureOptions::NEAREST,
            )
        })
        .collect();
    state.live2d_frame_idx = 0;
    state.live2d_last_frame_at = Instant::now();
}

// fn advanceLive2dGifFrame(state, annoyed)
// └── advances the active gif frame based on delay, speeding up slightly while annoyed
fn advanceLive2dGifFrame(state: &mut AppState, annoyed: bool) -> Option<&egui::TextureHandle> {
    if state.live2d_textures.is_empty() {
        return None;
    }

    let index = state.live2d_frame_idx % state.live2d_textures.len();
    let base_delay = state
        .live2d_frame_delays_ms
        .get(index)
        .copied()
        .unwrap_or(67)
        .max(30);
    let effective_delay = if annoyed {
        ((base_delay as f32) * 0.75).round().max(25.0) as u64
    } else {
        base_delay
    };

    if state.live2d_last_frame_at.elapsed() >= Duration::from_millis(effective_delay) {
        state.live2d_frame_idx = (index + 1) % state.live2d_textures.len();
        state.live2d_last_frame_at = Instant::now();
    }

    state
        .live2d_textures
        .get(state.live2d_frame_idx % state.live2d_textures.len())
}

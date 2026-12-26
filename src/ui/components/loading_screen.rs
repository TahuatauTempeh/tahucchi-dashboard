// startup wispbyte sync loading screen with wavy title and spinning pixelated avatar

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::ui::components::pill_buttons::{primaryPillBtn, secondaryPillBtn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};

// fallback gif cropped to a 24x24 pixel avatar when discord avatar is not loaded yet
const fallback_avatar_gif: &[u8] = include_bytes!("../../../assets/tahucchi_live2d.gif");

// seamless looping audio played during the startup sync loading screen
pub(crate) const loading_loop_audio: &[u8] = include_bytes!("../../../assets/sfx/loading_loop.ogg");

// sparkling reveal chime played when transitioning from loading screen to home
pub(crate) const transition_reveal_sfx: &[u8] =
    include_bytes!("../../../assets/sfx/transition_reveal.ogg");

// fn renderSyncLoadingScreen(ctx, state, theme, messages)
// └── paints the fullscreen startup sync overlay with wavy title, coin-flip avatar, and circular text
pub fn renderSyncLoadingScreen(
    ctx: &egui::Context,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let dt = ctx.input(|input| input.unstable_dt).clamp(0.001, 0.05);
    let target = if state.startup_sync_pending {
        1.0_f32
    } else {
        0.0_f32
    };

    if state.startup_sync_fade < target {
        state.startup_sync_fade = (state.startup_sync_fade + dt / 0.18).min(1.0);
    } else if state.startup_sync_fade > target {
        state.startup_sync_fade = (state.startup_sync_fade - dt / 0.95).max(0.0);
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

    // prefer tahucchi's pixelated discord avatar, falling back to a crop of the bundled gif
    crate::ui::views::chats::ensurePixelatedBotAvatar(ctx, state);
    if state.bot_avatar_texture.is_none() && state.sync_fallback_avatar.is_none() {
        if let Ok(frames) = crate::services::mascot::decodeGifFrames(fallback_avatar_gif) {
            if let Some(first_frame) = frames.first() {
                if first_frame.width > 0
                    && first_frame.height > 0
                    && first_frame.rgba.len() >= first_frame.width * first_frame.height * 4
                {
                    let side = first_frame.width.min(first_frame.height);
                    let start_x = (first_frame.width - side) / 2;
                    let start_y = (first_frame.height - side) / 2;
                    let mut crop = vec![0_u8; side * side * 4];
                    for y in 0..side {
                        let src_row = ((start_y + y) * first_frame.width + start_x) * 4;
                        let dst_row = y * side * 4;
                        crop[dst_row..dst_row + side * 4]
                            .copy_from_slice(&first_frame.rgba[src_row..src_row + side * 4]);
                    }
                    let pixels =
                        crate::ui::views::chats::pixelateRgbaNearest(&crop, side, side, 24);
                    let image = egui::ColorImage::from_rgba_unmultiplied([24, 24], &pixels);
                    state.sync_fallback_avatar = Some(ctx.load_texture(
                        "tahucchi_sync_fallback_px",
                        image,
                        egui::TextureOptions::NEAREST,
                    ));
                }
            }
        }
    }

    let screen = ctx.screen_rect();
    let center = screen.center();
    let elapsed = ctx.input(|input| input.time) as f32;
    let has_error = state.startup_sync_error.is_some();
    let show_actions =
        has_error || state.startup_sync_started_at.elapsed() >= std::time::Duration::from_secs(12);

    egui::Area::new(egui::Id::new("startup_sync_overlay"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let sense = if state.startup_sync_pending {
                Sense::click()
            } else {
                Sense::hover()
            };
            let (rect, _response) = ui.allocate_exact_size(screen.size(), sense);
            let painter = ui.painter();

            let background = Color32::from_rgba_unmultiplied(
                theme.bg_app.r(),
                theme.bg_app.g(),
                theme.bg_app.b(),
                (ease_fade * 255.0) as u8,
            );
            painter.rect_filled(rect, CornerRadius::ZERO, background);

            // wavy "Tahu" title above the circular text
            let ring_base = if has_error { theme.danger } else { theme.accent };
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
            let total_width: f32 = title_galleys.iter().map(|galley| galley.size().x).sum::<f32>()
                + letter_gap * ((title_chars.len() - 1) as f32);
            let mut cursor_x = center.x - total_width * 0.5;
            let base_y = center.y - 122.0_f32 - exit_p * 26.0_f32;
            let wave_cycle = elapsed % 3.2_f32;
            for (index, (galley, shadow)) in title_galleys
                .into_iter()
                .zip(shadow_galleys.into_iter())
                .enumerate()
            {
                let width = galley.size().x;
                let local = wave_cycle - (index as f32) * 0.14_f32;
                let wave_y = if (0.0..=0.55).contains(&local) {
                    -((local / 0.55_f32) * std::f32::consts::PI).sin() * 10.0_f32
                } else {
                    0.0_f32
                };
                let pos = Pos2::new(cursor_x, base_y + wave_y);
                painter.galley(Pos2::new(pos.x + 2.0, pos.y + 2.0), shadow, title_shadow);
                painter.galley(pos, galley, title_fg);
                cursor_x += width + letter_gap;
            }

            // y-axis spinning pixelated avatar card
            let half = 26.0_f32 * (1.0 + exit_p * 0.24);
            let angle_y = elapsed * 2.4_f32;
            let (sin_y, cos_y) = angle_y.sin_cos();
            let width_scale = cos_y.abs().max(0.06);
            let hx = half * width_scale;
            let perspective = sin_y * 4.5_f32;

            let frame_half = half + 4.0;
            let frame_hx = frame_half * width_scale;
            let frame_perspective = sin_y * 5.0_f32;
            let frame_points = vec![
                Pos2::new(center.x - frame_hx, center.y - frame_half - frame_perspective),
                Pos2::new(center.x + frame_hx, center.y - frame_half + frame_perspective),
                Pos2::new(center.x + frame_hx, center.y + frame_half - frame_perspective),
                Pos2::new(center.x - frame_hx, center.y + frame_half + frame_perspective),
            ];
            painter.add(egui::Shape::convex_polygon(
                frame_points,
                theme.bg_card.gamma_multiply(ease_fade),
                Stroke::new(2.0_f32, ring_base.gamma_multiply(ease_fade)),
            ));

            if let Some(texture) = state
                .bot_avatar_texture
                .as_ref()
                .or(state.sync_fallback_avatar.as_ref())
            {
                let tint = Color32::from_white_alpha((ease_fade * 255.0) as u8);
                let u_left = if cos_y >= 0.0 { 0.0_f32 } else { 1.0_f32 };
                let u_right = 1.0_f32 - u_left;
                let mut mesh = egui::Mesh::with_texture(texture.id());
                mesh.vertices = vec![
                    egui::epaint::Vertex {
                        pos: Pos2::new(center.x - hx, center.y - half - perspective),
                        uv: Pos2::new(u_left, 0.0),
                        color: tint,
                    },
                    egui::epaint::Vertex {
                        pos: Pos2::new(center.x + hx, center.y - half + perspective),
                        uv: Pos2::new(u_right, 0.0),
                        color: tint,
                    },
                    egui::epaint::Vertex {
                        pos: Pos2::new(center.x + hx, center.y + half - perspective),
                        uv: Pos2::new(u_right, 1.0),
                        color: tint,
                    },
                    egui::epaint::Vertex {
                        pos: Pos2::new(center.x - hx, center.y + half + perspective),
                        uv: Pos2::new(u_left, 1.0),
                        color: tint,
                    },
                ];
                mesh.indices = vec![0, 1, 2, 0, 2, 3];
                painter.add(egui::Shape::mesh(mesh));
            }

            // 2d circular orbiting "please wait a moment..." text
            let fg = if has_error {
                theme.danger
            } else {
                theme.text_primary
            }
            .gamma_multiply(ease_fade);
            let ring_text: Vec<char> = "please wait a moment...   ".chars().collect();
            let text_radius = 72.0_f32 + exit_p * 34.0_f32;
            let base_angle = elapsed * 0.75_f32;
            let char_count = ring_text.len() as f32;
            for (index, ch) in ring_text.iter().enumerate() {
                if *ch == ' ' {
                    continue;
                }
                let angle = base_angle
                    + (index as f32 / char_count) * std::f32::consts::TAU
                    - std::f32::consts::FRAC_PI_2;
                let cx = center.x + angle.cos() * text_radius;
                let cy = center.y + angle.sin() * text_radius;
                let theta = angle + std::f32::consts::FRAC_PI_2;
                let galley =
                    painter.layout_no_wrap(ch.to_string(), FontId::proportional(12.0), fg);
                let gw = galley.size().x;
                let gh = galley.size().y;
                let (sin_t, cos_t) = theta.sin_cos();
                let pos = Pos2::new(
                    cx - (gw * 0.5 * cos_t - gh * 0.5 * sin_t),
                    cy - (gw * 0.5 * sin_t + gh * 0.5 * cos_t),
                );
                let text_shape = egui::epaint::TextShape::new(pos, galley, fg).with_angle(theta);
                painter.add(egui::Shape::Text(text_shape));
            }

            if has_error {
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

            if show_actions && state.startup_sync_pending {
                let button_rect = Rect::from_center_size(
                    Pos2::new(center.x, center.y + 146.0),
                    Vec2::new(260.0, 34.0),
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(button_rect), |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        if primaryPillBtn(ui, theme, "Retry", true).clicked() {
                            messages.push(AppMessage::RefreshData);
                        }
                        ui.add_space(8.0);
                        if secondaryPillBtn(ui, theme, "Continue Offline", true).clicked() {
                            messages.push(AppMessage::DismissStartupSync);
                        }
                    });
                });
            }
        });
}

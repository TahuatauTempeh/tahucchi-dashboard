// --- FILE PURPOSE ---
// Root UI renderer for the Tahu dashboard.
// Draws the top header, sub-header status strip, bottom music drawer, central routed page
// (with bubbly tab-switch opacity fade & slide), radial navigation, help modal, loading screen,
// and foreground spark/cursor overlays.

pub mod components;
pub mod effects;
pub mod fonts;
pub mod format;
pub mod theme;
pub mod views;

use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route, UpdateState};
use crate::services::music_service::{format_mm_ss, MusicPlayer};
use crate::services::process_service::BotRunner;
use crate::ui::components::{
    badge_pill, danger_pill_btn, gear_icon_btn, help_icon_btn, primary_pill_btn,
    render_radial_nav, render_sync_loading_screen, secondary_pill_btn,
};
use crate::ui::effects::UiEffects;
use crate::ui::format::truncate_chars;
use crate::ui::theme::by_name;
use eframe::egui::{
    self, Align, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, RichText, Stroke,
    TextureOptions, Vec2,
};
use image::ImageFormat;

const TAHU_LOGO_PNG: &[u8] = include_bytes!("../../assets/logo.png");

// --- ROOT UI RENDERER ---
pub fn render(
    ctx: &egui::Context,
    state: &mut AppState,
    runner: &BotRunner,
    music: &MusicPlayer,
    effects: &mut UiEffects,
    is_running: bool,
) -> Vec<AppMessage> {
    let palette = by_name(&state.config.theme);
    palette.apply_visuals(ctx);
    effects.update(ctx, state.active_route, state.startup_sync_pending);

    // Lazily upload the embedded Tahu logo texture once
    if state.logo_texture.is_none() {
        if let Ok(img) = image::load_from_memory_with_format(TAHU_LOGO_PNG, ImageFormat::Png) {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let color_img =
                ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
            state.logo_texture = Some(ctx.load_texture(
                "tahu_brand_logo",
                color_img,
                TextureOptions::LINEAR,
            ));
        }
    }

    let mut messages = Vec::new();

    // --- 1. TOP PEBBLE HEADER ---
    // Brand logo + "Tahu" left | Segmented nav centered | Refresh, Help (?), Settings (gear) right
    egui::TopBottomPanel::top("pebble_top_header")
        .frame(
            Frame::new()
                .fill(palette.bg_header)
                .stroke(Stroke::new(1.0_f32, palette.border))
                .inner_margin(Margin::symmetric(16, 10)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(logo) = &state.logo_texture {
                    let logo_bg = if palette.is_dark {
                        palette.bg_card
                    } else {
                        palette.text_primary
                    };
                    Frame::new()
                        .fill(logo_bg)
                        .stroke(Stroke::new(1.5_f32, palette.accent))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(3))
                        .show(ui, |ui| {
                            ui.add(egui::Image::from_texture((logo.id(), Vec2::splat(24.0))));
                        });
                }
                ui.label(
                    RichText::new("Tahu")
                        .font(FontId::proportional(17.5))
                        .strong()
                        .color(palette.header_text),
                );
                badge_pill(
                    ui,
                    "Dashboard",
                    palette.select_bg,
                    palette.accent,
                    palette.accent,
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let in_settings = state.active_route == Route::Settings;
                    if gear_icon_btn(ui, palette, in_settings).clicked() {
                        let target = if in_settings {
                            Route::Overview
                        } else {
                            Route::Settings
                        };
                        messages.push(AppMessage::Navigate(target));
                    }

                    if help_icon_btn(ui, palette, state.show_help_modal).clicked() {
                        messages.push(AppMessage::ToggleHelpModal);
                    }

                    if secondary_pill_btn(ui, palette, "Refresh", true).clicked() {
                        messages.push(AppMessage::RefreshData);
                    }
                });
            });
        });

    // --- 2. SUB-HEADER STRIP ---
    // Feedback notices on left | Update pill + Local Runner on right
    egui::TopBottomPanel::top("pebble_sub_header")
        .frame(
            Frame::new()
                .fill(palette.bg_subtle)
                .stroke(Stroke::new(1.0_f32, palette.border))
                .inner_margin(Margin::symmetric(16, 6)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some((ok, msg, _)) = &state.status_banner {
                    let color = if *ok { palette.success } else { palette.danger };
                    ui.label(RichText::new(msg).color(color).strong());
                } else if let Some(err) = &state.snapshot.error {
                    ui.label(
                        RichText::new(format!("DB notice: {}", truncate_chars(err, 58)))
                            .color(palette.warning),
                    );
                    if secondary_pill_btn(ui, palette, "Report Error", true).clicked() {
                        messages.push(AppMessage::OpenSettingsSection("report".to_string()));
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if is_running {
                        if danger_pill_btn(ui, palette, "Stop Local Bot", true).clicked() {
                            messages.push(AppMessage::StopBot);
                        }
                    } else if primary_pill_btn(ui, palette, "Start Local Bot", true).clicked() {
                        messages.push(AppMessage::StartBot);
                    }

                    if let UpdateState::UpdateAvailable(info) = &state.update_status {
                        if primary_pill_btn(ui, palette, &format!("Update {}", info.tag), true)
                            .clicked()
                        {
                            messages.push(AppMessage::OpenUrl(info.download_url.clone()));
                        }
                    }
                });
            });
        });

    // --- 3. COLLAPSIBLE BOTTOM MUSIC DRAWER ---
    egui::TopBottomPanel::bottom("music_player_bar")
        .frame(
            Frame::new()
                .fill(palette.bg_subtle)
                .stroke(Stroke::new(1.0_f32, palette.border))
                .inner_margin(Margin::symmetric(14, 6)),
        )
        .show(ctx, |ui| {
            let active_folder = music
                .music_dir
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "assets/music/".to_string());

            if !state.music_drawer_open {
                ui.horizontal(|ui| {
                    if secondary_pill_btn(ui, palette, "[^] Music", true).clicked() {
                        messages.push(AppMessage::ToggleMusicDrawer);
                    }
                    let summary = if music.playing && !music.paused {
                        format!(
                            "Playing: {}  ({} / {})",
                            music.current_track_name(),
                            format_mm_ss(music.position_secs),
                            format_mm_ss(music.duration_secs)
                        )
                    } else if music.playing && music.paused {
                        format!(
                            "Paused: {}  ({} / {})",
                            music.current_track_name(),
                            format_mm_ss(music.position_secs),
                            format_mm_ss(music.duration_secs)
                        )
                    } else if music.tracks.is_empty() {
                        "Music bar ready (click [^] Music to choose a folder)".to_string()
                    } else {
                        format!("{} track(s) ready", music.tracks.len())
                    };
                    ui.label(
                        RichText::new(summary)
                            .font(FontId::proportional(11.5))
                            .color(palette.text_secondary),
                    );
                });
            } else {
                ui.vertical(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        if secondary_pill_btn(ui, palette, "[v] Hide", true).clicked() {
                            messages.push(AppMessage::ToggleMusicDrawer);
                        }
                        let has_tracks = !music.tracks.is_empty();
                        if secondary_pill_btn(ui, palette, "Prev", has_tracks).clicked() {
                            messages.push(AppMessage::MusicPrev);
                        }
                        let is_active = music.playing && !music.paused;
                        let play_label = if is_active { "Pause" } else { "Play" };
                        if (if is_active {
                            danger_pill_btn(ui, palette, play_label, has_tracks)
                        } else {
                            primary_pill_btn(ui, palette, play_label, has_tracks)
                        })
                        .clicked()
                        {
                            messages.push(AppMessage::MusicTogglePlay);
                        }
                        if secondary_pill_btn(ui, palette, "Next", has_tracks).clicked() {
                            messages.push(AppMessage::MusicNext);
                        }

                        ui.label(
                            RichText::new(truncate_chars(&music.current_track_name(), 26))
                                .font(FontId::proportional(12.0))
                                .color(palette.text_primary),
                        )
                        .on_hover_text(&active_folder);

                        ui.label(
                            RichText::new("Vol")
                                .font(FontId::proportional(11.5))
                                .color(palette.text_secondary),
                        );
                        let mut vol = state.config.music_volume;
                        if ui
                            .add(egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false))
                            .changed()
                        {
                            messages.push(AppMessage::MusicSetVolume(vol));
                        }

                        if secondary_pill_btn(ui, palette, "Folder...", !state.dialog_busy)
                            .on_hover_text(format!("Current: {active_folder}"))
                            .clicked()
                        {
                            messages.push(AppMessage::PickMusicFolder);
                        }
                        if !state.config.music_dir_override.is_empty()
                            && secondary_pill_btn(ui, palette, "Reset", true).clicked()
                        {
                            messages.push(AppMessage::ResetMusicFolder);
                        }
                        if secondary_pill_btn(ui, palette, "Rescan", true).clicked() {
                            messages.push(AppMessage::MusicRescan);
                        }
                    });

                    if !music.tracks.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let dur = music.duration_secs.max(0.0);
                            let mut pos = music.position_secs.clamp(0.0, dur.max(1.0));
                            ui.label(
                                RichText::new(format_mm_ss(pos))
                                    .font(FontId::proportional(11.0))
                                    .color(palette.text_secondary),
                            );
                            let seek_enabled = dur > 0.0;
                            let slider_w = (ui.available_width() - 56.0).max(120.0);
                            let resp = ui
                                .scope(|ui| {
                                    ui.style_mut().spacing.slider_width = slider_w;
                                    ui.add_enabled(
                                        seek_enabled,
                                        egui::Slider::new(&mut pos, 0.0..=dur.max(1.0))
                                            .show_value(false),
                                    )
                                })
                                .inner;
                            if resp.changed() && seek_enabled {
                                messages.push(AppMessage::MusicSeek(pos));
                            }
                            ui.label(
                                RichText::new(format_mm_ss(dur))
                                    .font(FontId::proportional(11.0))
                                    .color(palette.text_secondary),
                            );
                        });
                    }
                });
            }
        });

    // --- 4. MAIN PAGE ROUTER ---
    egui::CentralPanel::default()
        .frame(
            Frame::new().fill(palette.bg_app).inner_margin(Margin {
                left: 66,
                right: 16,
                top: 12,
                bottom: 12,
            }),
        )
        .show(ctx, |ui| {
            // Paint soft drifting background shapes behind the workspace cards
            effects.paint_decorative_shapes(ui, palette);

            // Apply bubbly pop-up slide & opacity fade-in when switching routes
            let slide = effects.route_slide_offset();
            let pop_opacity = effects.route_pop_opacity();
            if slide > 0.1 {
                ui.add_space(slide);
            }
            ui.scope(|ui| {
                ui.multiply_opacity(pop_opacity);
                match state.active_route {
                    Route::Overview => {
                        views::overview::render(ui, state, runner, palette, &mut messages);
                    }
                    Route::Chats => views::chats::render(ui, state, palette, &mut messages),
                    Route::Customize => views::customize::render(ui, state, palette, &mut messages),
                    Route::Servers => views::servers::render(ui, state, palette, &mut messages),
                    Route::Usage => views::usage::render(ui, state, palette, &mut messages),
                    Route::Settings => views::settings::render(ui, state, palette, &mut messages),
                }
            });
        });

    // --- 4b. LEFT-EDGE SEMI-CIRCLE RADIAL NAVIGATION ---
    render_radial_nav(ctx, state, palette, &mut messages);

    // --- 5. PER-PAGE HELP POPUP ---
    if state.show_help_modal {
        render_page_help_modal(ctx, state.active_route, palette, &mut messages);
    }

    // --- 5b. STARTUP WISPBYTE SYNC LOADING SCREEN ---
    render_sync_loading_screen(ctx, state, palette, &mut messages);

    // --- 6. FOREGROUND UI SPARKS, TRANSITION SWEEP & PIXEL CURSOR ---
    effects.paint_overlay(ctx, palette);
    effects.paint_pixel_cursor(ctx, palette, state.config.custom_pixel_cursor);

    messages
}

fn render_page_help_modal(
    ctx: &egui::Context,
    route: Route,
    theme: &crate::ui::theme::ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let (title, summary, tips): (&str, &str, &[&str]) = match route {
        Route::Overview => (
            "Overview Help",
            "Live snapshot of Tahucchi across cloud (Supabase) and your local Mac runner.",
            &[
                "Click the semi-circle on the left edge to fan out radial tabs and switch sections.",
                "Click Tahucchi on the hero stage to poke her (with SFX, annoyed reactions, and Japanese voice lines).",
                "Scroll down for KPI cards and bottom pop-up docks (Cloud Logs, Console, Grudges, MC Worlds).",
            ],
        ),
        Route::Chats => (
            "Chats Help",
            "Talk directly with Tahucchi inside the dashboard — synced to Supabase (#chats).",
            &[
                "Type normally to chat or run /mood, /memory, /persona, /stats, or /help.",
                "Use Up / Down arrow keys in the prompt box to recall previous messages.",
                "Configure Chat Mode (Direct API vs Local Ollama) and message details in Settings.",
            ],
        ),
        Route::Customize => (
            "Customize Help",
            "Tune Tahucchi's mood and non-secret bot behavior.",
            &[
                "Live Mood lets you pick from illustrated mood cards and syncs across Wispbyte and Mac.",
                "AI & Models configures BRAIN_MODE (cloud/local) and your Groq / OpenRouter models.",
                "Voice & Integrations toggles Discord voice messages, VC listening, Minecraft bridge, and Ollama fallback.",
            ],
        ),
        Route::Servers => (
            "Servers Help",
            "Explore Discord servers and local workspaces together.",
            &[
                "Pick a Discord server card first (or Minecraft, DMs & Local Terminal).",
                "Inside a server, use 'History' to read & search #channel chats, or 'Users' to inspect profiles, avatars, and Traits.",
                "Open '[>] Remembered Traits' on a profile to add or remove personality notes.",
            ],
        ),
        Route::Usage => (
            "Usage Help",
            "Monitor free-tier token consumption and rate-limit hits.",
            &[
                "Daily quota bar tracks today's tokens against your target in Settings.",
                "Use 24h, 7d, 14d, 30d, or Custom days to inspect token spikes over time.",
                "Hover over bars for exact token/request counts; red dots mark HTTP 429 rate limits.",
            ],
        ),
        Route::Settings => (
            "Settings Help",
            "App preferences, theme palettes, dancing widget, updates, and secrets.",
            &[
                "Appearance & Theme lets you choose from 12 palettes including Tahu Cream and Minecraft.",
                "Mascot / Dancing Widget lets you upload your own GIF/PNG, resize it, auto-remove backgrounds, pixelate, or switch to a rotating cube.",
                "About & Updates checks GitHub Releases; Report Error opens a pre-filled bug report without secrets.",
            ],
        ),
    };

    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(430.0, 260.0))
        .show(ctx, |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(summary)
                        .font(FontId::proportional(13.0))
                        .strong()
                        .color(theme.accent),
                )
                .wrap(),
            );
            ui.add_space(10.0);
            for tip in tips {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("• {tip}"))
                            .font(FontId::proportional(12.0))
                            .color(theme.text_primary),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
            }
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if primary_pill_btn(ui, theme, "Got it", true).clicked() {
                    messages.push(AppMessage::ToggleHelpModal);
                }
            });
        });
}

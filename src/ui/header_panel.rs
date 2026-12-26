// top pebble header bar and collapsible bottom music player drawer

use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route};
use crate::services::audio::{formatMmSs, MusicPlayer};
use crate::ui::components::{
    badgePill, bellIconBtn, dangerPillBtn, gearIconBtn, helpIconBtn, primaryPillBtn,
    refreshPillBtn, secondaryPillBtn,
};
use crate::ui::format::truncateCharacters;
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, RichText, Stroke,
    TextureOptions, Vec2,
};
use image::ImageFormat;

// embedded app brand logo rendered inside the top header badge
const tahu_logo_png: &[u8] = include_bytes!("../../assets/logo.png");

// fn ensureLogoTexture(ctx, state)
// └── uploads the bundled tahu logo png into an egui texture once
fn ensureLogoTexture(ctx: &egui::Context, state: &mut AppState) {
    if state.logo_texture.is_some() {
        return;
    }

    if let Ok(image) = image::load_from_memory_with_format(tahu_logo_png, ImageFormat::Png) {
        let rgba = image.to_rgba8();
        let (width, height) = rgba.dimensions();
        let color_image =
            ColorImage::from_rgba_unmultiplied([width as usize, height as usize], rgba.as_raw());
        state.logo_texture = Some(ctx.load_texture(
            "tahu_brand_logo",
            color_image,
            TextureOptions::LINEAR,
        ));
    }
}

// fn renderTopHeader(ctx, state, palette, header_reveal, refresh_progress, unread_count, messages)
// └── renders the top header with logo left and refresh, bell, help, and settings right
pub fn renderTopHeader(
    ctx: &egui::Context,
    state: &mut AppState,
    palette: &ThemePalette,
    header_reveal: f32,
    refresh_progress: f32,
    unread_count: usize,
    messages: &mut Vec<AppMessage>,
) {
    ensureLogoTexture(ctx, state);

    egui::TopBottomPanel::top("pebble_top_header")
        .frame(
            Frame::new()
                .fill(palette.bg_header)
                .stroke(Stroke::new(1.0_f32, palette.border))
                .inner_margin(Margin::symmetric(16, 10)),
        )
        .show(ctx, |ui| {
            ui.multiply_opacity(header_reveal);
            if header_reveal < 0.99 {
                ui.add_space((1.0 - header_reveal) * 10.0);
            }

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
                badgePill(
                    ui,
                    "Dashboard",
                    palette.select_bg,
                    palette.accent,
                    palette.accent,
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let in_settings = state.active_route == Route::Settings;
                    if gearIconBtn(ui, palette, in_settings).clicked() {
                        let target = if in_settings {
                            Route::Overview
                        } else {
                            Route::Settings
                        };
                        messages.push(AppMessage::Navigate(target));
                    }

                    if helpIconBtn(ui, palette, state.show_help_modal).clicked() {
                        messages.push(AppMessage::ToggleHelpModal);
                    }

                    if bellIconBtn(ui, palette, state.show_notifications_popup, unread_count)
                        .clicked()
                    {
                        messages.push(AppMessage::ToggleNotificationsPopup);
                    }

                    if refreshPillBtn(ui, palette, refresh_progress).clicked() {
                        messages.push(AppMessage::RefreshData);
                    }
                });
            });
        });
}

// fn renderMusicBar(ctx, state, music, palette, bottom_reveal, messages)
// └── renders the collapsible bottom audio bar with playback controls, volume, and seek slider
pub fn renderMusicBar(
    ctx: &egui::Context,
    state: &AppState,
    music: &MusicPlayer,
    palette: &ThemePalette,
    bottom_reveal: f32,
    messages: &mut Vec<AppMessage>,
) {
    egui::TopBottomPanel::bottom("music_player_bar")
        .frame(
            Frame::new()
                .fill(palette.bg_subtle)
                .stroke(Stroke::new(1.0_f32, palette.border))
                .inner_margin(Margin::symmetric(14, 6)),
        )
        .show(ctx, |ui| {
            ui.multiply_opacity(bottom_reveal);
            if bottom_reveal < 0.99 {
                ui.add_space((1.0 - bottom_reveal) * 10.0);
            }

            let active_folder = music
                .music_dir
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "assets/music/".to_string());

            if !state.music_drawer_open {
                ui.horizontal(|ui| {
                    if secondaryPillBtn(ui, palette, "[^] Music", true).clicked() {
                        messages.push(AppMessage::ToggleMusicDrawer);
                    }
                    let summary = if music.playing && !music.paused {
                        format!(
                            "Playing: {}  ({} / {})",
                            music.current_track_name(),
                            formatMmSs(music.position_secs),
                            formatMmSs(music.duration_secs)
                        )
                    } else if music.playing && music.paused {
                        format!(
                            "Paused: {}  ({} / {})",
                            music.current_track_name(),
                            formatMmSs(music.position_secs),
                            formatMmSs(music.duration_secs)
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
                        if secondaryPillBtn(ui, palette, "[v] Hide", true).clicked() {
                            messages.push(AppMessage::ToggleMusicDrawer);
                        }
                        let has_tracks = !music.tracks.is_empty();
                        if secondaryPillBtn(ui, palette, "Prev", has_tracks).clicked() {
                            messages.push(AppMessage::MusicPrev);
                        }
                        let is_active = music.playing && !music.paused;
                        let play_label = if is_active { "Pause" } else { "Play" };
                        if (if is_active {
                            dangerPillBtn(ui, palette, play_label, has_tracks)
                        } else {
                            primaryPillBtn(ui, palette, play_label, has_tracks)
                        })
                        .clicked()
                        {
                            messages.push(AppMessage::MusicTogglePlay);
                        }
                        if secondaryPillBtn(ui, palette, "Next", has_tracks).clicked() {
                            messages.push(AppMessage::MusicNext);
                        }
                        // highlight shuffle pill when random playback order is enabled
                        let shuffle_hover = if music.shuffle {
                            "Shuffle: On"
                        } else {
                            "Shuffle: Off"
                        };
                        let shuffle_resp = if music.shuffle {
                            primaryPillBtn(ui, palette, "Shuffle", has_tracks)
                        } else {
                            secondaryPillBtn(ui, palette, "Shuffle", has_tracks)
                        };
                        if shuffle_resp.on_hover_text(shuffle_hover).clicked() {
                            messages.push(AppMessage::MusicToggleShuffle);
                        }

                        ui.label(
                            RichText::new(truncateCharacters(&music.current_track_name(), 26))
                                .font(FontId::proportional(12.0))
                                .color(palette.text_primary),
                        )
                        .on_hover_text(&active_folder);

                        ui.label(
                            RichText::new("Vol")
                                .font(FontId::proportional(11.5))
                                .color(palette.text_secondary),
                        );
                        let mut volume = state.config.music_volume;
                        if ui
                            .add(egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false))
                            .changed()
                        {
                            messages.push(AppMessage::MusicSetVolume(volume));
                        }

                        if secondaryPillBtn(ui, palette, "Folder...", !state.dialog_busy)
                            .on_hover_text(format!("Current: {active_folder}"))
                            .clicked()
                        {
                            messages.push(AppMessage::PickMusicFolder);
                        }
                        if !state.config.music_dir_override.is_empty()
                            && secondaryPillBtn(ui, palette, "Reset", true).clicked()
                        {
                            messages.push(AppMessage::ResetMusicFolder);
                        }
                        if secondaryPillBtn(ui, palette, "Rescan", true).clicked() {
                            messages.push(AppMessage::MusicRescan);
                        }
                    });

                    if !music.tracks.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let duration = music.duration_secs.max(0.0);
                            let mut position = music.position_secs.clamp(0.0, duration.max(1.0));
                            ui.label(
                                RichText::new(formatMmSs(position))
                                    .font(FontId::proportional(11.0))
                                    .color(palette.text_secondary),
                            );
                            let seek_enabled = duration > 0.0;
                            let slider_width = (ui.available_width() - 56.0).max(120.0);
                            let response = ui
                                .scope(|ui| {
                                    ui.style_mut().spacing.slider_width = slider_width;
                                    ui.add_enabled(
                                        seek_enabled,
                                        egui::Slider::new(&mut position, 0.0..=duration.max(1.0))
                                            .show_value(false),
                                    )
                                })
                                .inner;
                            if response.changed() && seek_enabled {
                                messages.push(AppMessage::MusicSeek(position));
                            }
                            ui.label(
                                RichText::new(formatMmSs(duration))
                                    .font(FontId::proportional(11.0))
                                    .color(palette.text_secondary),
                            );
                        });
                    }
                });
            }
        });
}

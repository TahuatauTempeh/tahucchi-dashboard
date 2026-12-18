pub mod components;
pub mod fonts;
pub mod format;
pub mod theme;
pub mod views;

use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route};
use crate::services::db_repository::now_epoch;
use crate::services::process_service::BotRunner;
use crate::ui::components::{
    badge_pill, danger_pill_btn, gear_icon_btn, primary_pill_btn, secondary_pill_btn,
    segmented_nav,
};
use crate::ui::format::truncate_chars;
use crate::ui::theme::{by_name, THEMES};
use eframe::egui::{self, Align, FontId, Frame, Layout, Margin, RichText, Stroke};

pub fn render(
    ctx: &egui::Context,
    state: &mut AppState,
    runner: &BotRunner,
    is_running: bool,
) -> Vec<AppMessage> {
    let palette = by_name(&state.config.theme);
    palette.apply_visuals(ctx);

    let mut messages = Vec::new();

    // 1. Top Pebble Header (Brand left | Centered segmented nav | Theme + Refresh right)
    egui::TopBottomPanel::top("pebble_top_header")
        .frame(
            Frame::new()
                .fill(palette.bg_header)
                .stroke(Stroke::new(1.0_f32, palette.border))
                .inner_margin(Margin::symmetric(16, 10)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Tahucchi")
                        .font(FontId::proportional(16.5))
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

                let pad = ((ui.available_width() - 450.0 - 306.0) * 0.5).max(8.0);
                ui.add_space(pad);
                if let Some(next_idx) = segmented_nav(
                    ui,
                    palette,
                    Route::LABELS,
                    state.active_route.nav_index(),
                ) {
                    messages.push(AppMessage::Navigate(Route::from_index(next_idx)));
                }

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

                    if secondary_pill_btn(ui, palette, "Refresh", true).clicked() {
                        messages.push(AppMessage::RefreshData);
                    }

                    let current_name = state.config.theme.clone();
                    egui::ComboBox::from_id_salt("pebble_theme_select")
                        .selected_text(
                            RichText::new(&current_name).color(palette.btn_sec_fg),
                        )
                        .width(136.0)
                        .show_ui(ui, |ui| {
                            for candidate in THEMES {
                                let selected = state.config.theme == candidate.name;
                                if ui.selectable_label(selected, candidate.name).clicked() {
                                    messages.push(AppMessage::SelectTheme(
                                        candidate.name.to_string(),
                                    ));
                                }
                            }
                        });
                    ui.label(
                        RichText::new("Theme")
                            .font(FontId::proportional(12.0))
                            .color(palette.header_text.gamma_multiply(0.8)),
                    );
                });
            });
        });

    // 2. Sub-header Status & Local Runner Strip
    egui::TopBottomPanel::top("pebble_sub_header")
        .frame(
            Frame::new()
                .fill(palette.bg_subtle)
                .stroke(Stroke::new(1.0_f32, palette.border))
                .inner_margin(Margin::symmetric(16, 6)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let db_color = if state.snapshot.connected {
                    palette.success
                } else {
                    palette.danger
                };
                badge_pill(
                    ui,
                    &state.snapshot.backend_label,
                    palette.bg_card,
                    db_color,
                    db_color,
                );

                let hb_fresh = (now_epoch() - state.snapshot.bot_heartbeat_at) < 150.0;
                let (bot_status_label, bot_status_color) = if is_running {
                    ("Local Mac: Running", palette.success)
                } else if hb_fresh && state.snapshot.bot_host == "wispbyte" {
                    ("Wispbyte: Online", palette.success)
                } else if hb_fresh && state.snapshot.bot_host == "local-mac" {
                    ("Local Mac: Online", palette.success)
                } else {
                    ("Bot: Offline / Idle", palette.text_secondary)
                };
                badge_pill(
                    ui,
                    bot_status_label,
                    palette.bg_card,
                    bot_status_color,
                    bot_status_color,
                );

                let mood_text = if state.snapshot.mood.is_empty() {
                    "mood: —".to_string()
                } else {
                    format!("mood: {}", state.snapshot.mood)
                };
                badge_pill(
                    ui,
                    &mood_text,
                    palette.bg_card,
                    palette.accent,
                    palette.border,
                );

                if let Some((ok, msg, _)) = &state.status_banner {
                    let color = if *ok { palette.success } else { palette.danger };
                    ui.label(RichText::new(msg).color(color).strong());
                } else if let Some(err) = &state.snapshot.error {
                    ui.label(
                        RichText::new(format!("DB notice: {}", truncate_chars(err, 64)))
                            .color(palette.warning),
                    );
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if is_running {
                        if danger_pill_btn(ui, palette, "Stop Local Bot", true).clicked() {
                            messages.push(AppMessage::StopBot);
                        }
                    } else if primary_pill_btn(ui, palette, "Start Local Bot", true).clicked() {
                        messages.push(AppMessage::StartBot);
                    }
                });
            });
        });

    // 3. Main View Router
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(palette.bg_app)
                .inner_margin(Margin::same(16)),
        )
        .show(ctx, |ui| match state.active_route {
            Route::Overview => views::overview::render(ui, state, runner, palette, &mut messages),
            Route::Customize => views::customize::render(ui, state, palette, &mut messages),
            Route::History => views::history::render(ui, state, palette, &mut messages),
            Route::Profiles => views::profiles::render(ui, state, palette, &mut messages),
            Route::Usage => views::usage::render(ui, state, palette),
            Route::Settings => views::settings::render(ui, state, palette, &mut messages),
        });

    messages
}

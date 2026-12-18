pub mod components;
pub mod format;
pub mod theme;
pub mod views;

use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route};
use crate::services::process_service::BotRunner;
use crate::ui::components::{
    badge_pill, danger_pill_btn, primary_pill_btn, secondary_pill_btn, segmented_nav,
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

    // 1. Top Pebble Header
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
                        .font(FontId::proportional(17.0))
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

                ui.add_space(16.0);
                if let Some(next_idx) =
                    segmented_nav(ui, palette, Route::LABELS, state.active_route as usize)
                {
                    messages.push(AppMessage::Navigate(Route::from_index(next_idx)));
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let current_name = state.config.theme.clone();
                    egui::ComboBox::from_id_salt("pebble_theme_select")
                        .selected_text(RichText::new(&current_name).color(palette.header_text))
                        .width(138.0)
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
                            .color(palette.text_secondary),
                    );
                });
            });
        });

    // 2. Sub-header Status & Controls Strip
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

                let mood_text = if state.snapshot.mood.is_empty() {
                    "mood: unknown".to_string()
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

                if is_running {
                    badge_pill(
                        ui,
                        "Bot: Running",
                        palette.bg_card,
                        palette.success,
                        palette.success,
                    );
                } else {
                    badge_pill(
                        ui,
                        "Bot: Stopped",
                        palette.bg_card,
                        palette.text_secondary,
                        palette.border,
                    );
                }

                if let Some((ok, msg, _)) = &state.status_banner {
                    let color = if *ok { palette.success } else { palette.danger };
                    ui.label(RichText::new(msg).color(color).strong());
                } else if let Some(err) = &state.snapshot.error {
                    ui.label(
                        RichText::new(format!("DB notice: {}", truncate_chars(err, 70)))
                            .color(palette.warning),
                    );
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if is_running {
                        if danger_pill_btn(ui, palette, "Stop Bot", true).clicked() {
                            messages.push(AppMessage::StopBot);
                        }
                    } else if primary_pill_btn(ui, palette, "Start Bot", true).clicked() {
                        messages.push(AppMessage::StartBot);
                    }

                    if secondary_pill_btn(ui, palette, "Refresh", true).clicked() {
                        messages.push(AppMessage::RefreshData);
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
        });

    messages
}

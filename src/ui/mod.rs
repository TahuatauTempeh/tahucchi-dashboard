pub mod components;
pub mod fonts;
pub mod format;
pub mod theme;
pub mod views;

use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route, UpdateState};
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

    // 1. Top Pebble Header (Brand left | Centered segmented nav | Theme + Refresh + Settings right)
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

                let pad = ((ui.available_width() - 390.0 - 306.0) * 0.5).max(8.0);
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
                        .selected_text(RichText::new(&current_name).color(palette.btn_sec_fg))
                        .width(150.0)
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

    // 2. Clean Sub-header Strip (Status/Error feedback left | Update pill + Local Bot Runner right)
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
            Route::Servers => views::servers::render(ui, state, palette, &mut messages),
            Route::Usage => views::usage::render(ui, state, palette, &mut messages),
            Route::Settings => views::settings::render(ui, state, palette, &mut messages),
        });

    messages
}

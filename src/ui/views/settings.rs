use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route};
use crate::services::config_service::EnvLine;
use crate::ui::components::{badge_pill, primary_pill_btn, secondary_pill_btn};
use crate::ui::theme::{ThemePalette, THEMES};
use eframe::egui::{self, Align, FontId, Layout, RichText, ScrollArea, TextEdit, Ui};

const REFRESH_OPTIONS: &[(u64, &str)] = &[
    (5, "5s"),
    (15, "15s"),
    (30, "30s"),
    (60, "60s"),
    (0, "Manual"),
];

pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.set_width(ui.available_width().max(260.0));

        // 1. Dashboard Preferences
        theme.card_frame().show(ui, |ui| {
            ui.set_width((ui.available_width() - 4.0).max(200.0));
            ui.label(
                RichText::new("Dashboard Preferences")
                    .font(FontId::proportional(14.0))
                    .strong(),
            );
            ui.add_space(8.0);

            ui.label(
                RichText::new("Theme")
                    .font(FontId::proportional(12.0))
                    .color(theme.text_secondary),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for candidate in THEMES {
                    let selected = state.config.theme == candidate.name;
                    let resp = if selected {
                        primary_pill_btn(ui, theme, candidate.name, true)
                    } else {
                        secondary_pill_btn(ui, theme, candidate.name, true)
                    };
                    if resp.clicked() {
                        messages.push(AppMessage::SelectTheme(candidate.name.to_string()));
                    }
                }
            });

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Auto-Refresh Interval:");
                for (secs, lbl) in REFRESH_OPTIONS {
                    let active = state.config.refresh_interval_secs == *secs;
                    let resp = if active {
                        primary_pill_btn(ui, theme, lbl, true)
                    } else {
                        secondary_pill_btn(ui, theme, lbl, true)
                    };
                    if resp.clicked() {
                        messages.push(AppMessage::SetRefreshInterval(*secs));
                    }
                }
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Default Startup Tab:");
                let mut current_tab = state.config.default_tab.clone();
                egui::ComboBox::from_id_salt("settings_default_tab_select")
                    .selected_text(RichText::new(&current_tab).color(theme.btn_sec_fg))
                    .show_ui(ui, |ui| {
                        for tab in Route::LABELS {
                            let selected = current_tab == *tab;
                            if ui.selectable_label(selected, *tab).clicked() {
                                current_tab = (*tab).to_string();
                                messages.push(AppMessage::SetDefaultTab((*tab).to_string()));
                            }
                        }
                    });
            });

            ui.add_space(8.0);
            let mut fetch_meta = state.config.fetch_discord_meta;
            if ui
                .checkbox(
                    &mut fetch_meta,
                    "Fetch Discord avatars, profile details & #channel names (uses Bot token)",
                )
                .changed()
            {
                messages.push(AppMessage::SetFetchDiscordMeta(fetch_meta));
            }
        });

        ui.add_space(12.0);

        // 2. Bot Folder & Daily Token Target
        theme.card_frame().show(ui, |ui| {
            ui.set_width((ui.available_width() - 4.0).max(200.0));
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Bot Folder & Daily Token Target")
                        .font(FontId::proportional(14.0))
                        .strong(),
                );
                badge_pill(
                    ui,
                    &state.snapshot.backend_label,
                    theme.bg_subtle,
                    if state.snapshot.connected {
                        theme.success
                    } else {
                        theme.danger
                    },
                    theme.border,
                );
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Tahucchi Folder:");
                let dir_w = (ui.available_width() - 120.0).max(140.0);
                ui.add(TextEdit::singleline(&mut state.dir_input).desired_width(dir_w));
                if secondary_pill_btn(ui, theme, "Auto-Detect", true).clicked() {
                    messages.push(AppMessage::AutoDetectBotDir);
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Daily Token Target:");
                ui.add(TextEdit::singleline(&mut state.budget_input).desired_width(140.0));
                if primary_pill_btn(ui, theme, "Apply & Reconnect", true).clicked() {
                    messages.push(AppMessage::ApplyAppSettings);
                }
            });
        });

        ui.add_space(12.0);

        // 3. Secrets & .env Configuration
        theme.card_frame().show(ui, |ui| {
            ui.set_width((ui.available_width() - 4.0).max(200.0));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Secrets & .env Configuration")
                        .font(FontId::proportional(14.0))
                        .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_pill_btn(ui, theme, "Save .env", true).clicked() {
                        messages.push(AppMessage::SaveEnv);
                    }
                    if secondary_pill_btn(ui, theme, "Reload", true).clicked() {
                        messages.push(AppMessage::ReloadEnv);
                    }
                    let toggle_label = if state.show_secrets {
                        "Hide Secrets"
                    } else {
                        "Show Secrets"
                    };
                    if secondary_pill_btn(ui, theme, toggle_label, true).clicked() {
                        messages.push(AppMessage::ToggleSecrets);
                    }
                });
            });
            ui.add(
                egui::Label::new(
                    RichText::new(format!("File: {}", state.config.env_path().display()))
                        .font(FontId::proportional(12.0))
                        .color(theme.text_secondary),
                )
                .wrap(),
            );
            ui.add_space(8.0);

            if state.env_lines.is_empty() {
                ui.label(
                    RichText::new("No .env entries found in the selected Tahucchi folder.")
                        .color(theme.text_secondary),
                );
            } else {
                for (idx, line) in state.env_lines.iter_mut().enumerate() {
                    if let EnvLine::Entry(entry) = line {
                        ui.horizontal(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::Vec2::new(200.0, 24.0),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(&entry.key)
                                            .monospace()
                                            .strong()
                                            .color(theme.text_primary),
                                    );
                                },
                            );
                            let masked = entry.is_secret && !state.show_secrets;
                            ui.add(
                                TextEdit::singleline(&mut entry.value)
                                    .id_salt(("env_val", idx))
                                    .password(masked)
                                    .desired_width((ui.available_width() - 10.0).max(120.0)),
                            );
                        });
                        ui.add_space(3.0);
                    }
                }
            }

            ui.add_space(10.0);
            ui.label(
                RichText::new("Add New .env Entry")
                    .font(FontId::proportional(12.5))
                    .strong(),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(
                    TextEdit::singleline(&mut state.new_env_key)
                        .hint_text("KEY_NAME")
                        .desired_width(180.0),
                );
                let val_w = (ui.available_width() - 96.0).max(140.0);
                ui.add(
                    TextEdit::singleline(&mut state.new_env_val)
                        .hint_text("value")
                        .desired_width(val_w),
                );
                let can_add = !state.new_env_key.trim().is_empty();
                if secondary_pill_btn(ui, theme, "Add", can_add).clicked() {
                    messages.push(AppMessage::AddEnvEntry);
                }
            });
        });
    });
}

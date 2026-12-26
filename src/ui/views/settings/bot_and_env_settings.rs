// sync interval, startup tab, bot folder paths, daily quota, and secret .env editor

use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route};
use crate::services::config::EnvLine;
use crate::ui::components::{badgePill, primaryPillBtn, secondaryPillBtn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Align, FontId, Layout, RichText, TextEdit, Ui, Vec2};

// selectable background auto-refresh intervals in seconds (0 means manual only)
const refresh_options: &[(u64, &str)] = &[
    (5, "5s"),
    (15, "15s"),
    (30, "30s"),
    (60, "60s"),
    (0, "Manual"),
];

// fn renderSyncSection(ui, state, theme, messages)
// └── renders auto-refresh interval buttons, default startup tab, and discord metadata toggle
pub(crate) fn renderSyncSection(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Auto-Refresh Interval:");
        for (seconds, label) in refresh_options {
            let active = state.config.refresh_interval_secs == *seconds;
            let response = if active {
                primaryPillBtn(ui, theme, label, true)
            } else {
                secondaryPillBtn(ui, theme, label, true)
            };
            if response.clicked() {
                messages.push(AppMessage::SetRefreshInterval(*seconds));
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
                for tab in Route::route_labels {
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
            "Fetch Discord servers, avatars & #channel names (uses Bot token)",
        )
        .changed()
    {
        messages.push(AppMessage::SetFetchDiscordMeta(fetch_meta));
    }
}

// fn renderPathsSection(ui, state, theme, messages)
// └── renders database status, bot folder browser/auto-detect, and daily token quota input
pub(crate) fn renderPathsSection(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Database Status:");
        badgePill(
            ui,
            &state.snapshot.backend_label,
            theme.bg_card,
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
        let dir_width = (ui.available_width() - 16.0).max(160.0);
        ui.add(TextEdit::singleline(&mut state.dir_input).desired_width(dir_width));
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if secondaryPillBtn(ui, theme, "Browse...", !state.dialog_busy).clicked() {
            messages.push(AppMessage::PickBotFolder);
        }
        if secondaryPillBtn(ui, theme, "Auto-Detect", true).clicked() {
            messages.push(AppMessage::AutoDetectBotDir);
        }
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label("Daily Token Target:");
        ui.add(TextEdit::singleline(&mut state.budget_input).desired_width(140.0));
        if primaryPillBtn(ui, theme, "Apply & Reconnect", true).clicked() {
            messages.push(AppMessage::ApplyAppSettings);
        }
    });
}

// fn renderSecretsSection(ui, state, theme, messages)
// └── renders masked .env entries, reload/save controls, and add-new-key form
pub(crate) fn renderSecretsSection(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.horizontal_wrapped(|ui| {
        let toggle_label = if state.show_secrets {
            "Hide Secrets"
        } else {
            "Show Secrets"
        };
        if secondaryPillBtn(ui, theme, toggle_label, true).clicked() {
            messages.push(AppMessage::ToggleSecrets);
        }
        if secondaryPillBtn(ui, theme, "Reload", true).clicked() {
            messages.push(AppMessage::ReloadEnv);
        }
        if primaryPillBtn(ui, theme, "Save .env", true).clicked() {
            messages.push(AppMessage::SaveEnv);
        }
    });
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(format!("File: {}", state.config.env_path().display()))
                .font(FontId::proportional(11.5))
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
        for (index, line) in state.env_lines.iter_mut().enumerate() {
            if let EnvLine::Entry(entry) = line {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(200.0, 24.0),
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
                            .id_salt(("env_val", index))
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
        let value_width = (ui.available_width() - 96.0).max(140.0);
        ui.add(
            TextEdit::singleline(&mut state.new_env_val)
                .hint_text("value")
                .desired_width(value_width),
        );
        let can_add = !state.new_env_key.trim().is_empty();
        if secondaryPillBtn(ui, theme, "Add", can_add).clicked() {
            messages.push(AppMessage::AddEnvEntry);
        }
    });
}

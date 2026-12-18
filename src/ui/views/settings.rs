use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::services::config_service::EnvLine;
use crate::ui::components::{primary_pill_btn, secondary_pill_btn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Align, FontId, Layout, RichText, ScrollArea, TextEdit, Ui};

pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ScrollArea::vertical().show(ui, |ui| {
        ui.set_width(ui.available_width().max(260.0));

        theme.card_frame().show(ui, |ui| {
            ui.set_width((ui.available_width() - 4.0).max(200.0));
            ui.label(
                RichText::new("Bot Folder & Daily Token Target")
                    .font(FontId::proportional(14.0))
                    .strong(),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Tahucchi Folder:");
                let dir_w = (ui.available_width() - 12.0).max(160.0);
                ui.add(TextEdit::singleline(&mut state.dir_input).desired_width(dir_w));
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

        theme.card_frame().show(ui, |ui| {
            ui.set_width((ui.available_width() - 4.0).max(200.0));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(".env Configuration")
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
        });
    });
}

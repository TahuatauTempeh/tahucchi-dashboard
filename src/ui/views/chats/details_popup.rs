// centered details popup modal showing active backend, quick commands, and chat settings link

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::services::config::findEnvValue;
use crate::ui::components::{badgePill, secondaryPillBtn};
use crate::ui::theme::ThemePalette;
use crate::ui::views::chats::bot_avatar::drawBotAvatar;
use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, Stroke, Vec2};

// slash command shortcuts shown inside the details popup
const quick_commands: &[&str] = &["/mood", "/memory", "/persona", "/stats", "/help"];

// fn activeBackendLabel(state)
// └── returns a short label identifying the currently configured chat model backend
pub(crate) fn activeBackendLabel(state: &AppState) -> String {
    if state.config.chat_mode == "local" {
        let model = findEnvValue(&state.env_lines, "OLLAMA_MODEL")
            .unwrap_or_else(|| "qwen2.5:3b".to_string());
        format!("Local · {model}")
    } else if findEnvValue(&state.env_lines, "GROQ_API_KEY").is_some() {
        let model = findEnvValue(&state.env_lines, "GROQ_MODEL")
            .unwrap_or_else(|| "openai/gpt-oss-120b".to_string());
        format!("Groq · {model}")
    } else if findEnvValue(&state.env_lines, "OPENROUTER_API_KEY").is_some() {
        let model = findEnvValue(&state.env_lines, "OPENROUTER_MODEL")
            .unwrap_or_else(|| "openrouter/free".to_string());
        format!("OpenRouter · {model}")
    } else {
        "No API key set".to_string()
    }
}

// fn renderDetailsPopup(ctx, state, theme, backend_label, messages)
// └── renders the modal showing tahucchi status, quick slash commands, and settings shortcut
pub(crate) fn renderDetailsPopup(
    ctx: &egui::Context,
    state: &AppState,
    theme: &ThemePalette,
    backend_label: &str,
    messages: &mut Vec<AppMessage>,
) {
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        messages.push(AppMessage::ToggleChatRail);
        return;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("chat_details_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            let scrim_color = Color32::from_rgba_unmultiplied(
                theme.text_primary.r(),
                theme.text_primary.g(),
                theme.text_primary.b(),
                if theme.is_dark { 130 } else { 64 },
            );
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, scrim_color);
            if response.clicked() {
                messages.push(AppMessage::ToggleChatRail);
            }
        });

    egui::Window::new("Chat Details")
        .id(egui::Id::new("chat_details_popup_win"))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .min_width(390.0)
        .max_width(390.0)
        .frame(
            Frame::new()
                .fill(theme.bg_sidebar)
                .stroke(Stroke::new(1.5_f32, theme.border))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::same(14)),
        )
        .show(ctx, |ui| {
            ui.set_width(362.0);
            ui.vertical(|ui| {
                Frame::new()
                    .fill(theme.bg_card)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width((ui.available_width() - 2.0).max(200.0));
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                drawBotAvatar(ui, state, theme, 44.0);
                                ui.add_space(6.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Tahucchi")
                                            .font(FontId::proportional(14.0))
                                            .strong()
                                            .color(theme.text_primary),
                                    );
                                    let mood = if state.snapshot.mood.is_empty() {
                                        "warm"
                                    } else {
                                        &state.snapshot.mood
                                    };
                                    ui.label(
                                        RichText::new(format!("mood: {mood}"))
                                            .font(FontId::proportional(11.5))
                                            .color(theme.success),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "session: {} tok",
                                            state.chat_session_tokens
                                        ))
                                        .font(FontId::proportional(11.0))
                                        .color(theme.text_secondary),
                                    );
                                });
                            });

                            ui.add_space(8.0);
                            ui.separator();
                            ui.add_space(6.0);
                            badgePill(
                                ui,
                                backend_label,
                                theme.bg_subtle,
                                theme.text_primary,
                                theme.border,
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("Configure mode in Settings")
                                    .font(FontId::proportional(10.5))
                                    .color(theme.text_secondary),
                            );
                        });
                    });

                ui.add_space(10.0);

                Frame::new()
                    .fill(theme.bg_card)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width((ui.available_width() - 2.0).max(200.0));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("QUICK COMMANDS")
                                    .font(FontId::proportional(10.5))
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                for command in quick_commands {
                                    if secondaryPillBtn(ui, theme, command, !state.chat_busy)
                                        .clicked()
                                    {
                                        messages.push(AppMessage::SendChatMessage(
                                            (*command).to_string(),
                                        ));
                                        messages.push(AppMessage::ToggleChatRail);
                                    }
                                }
                            });
                        });
                    });

                ui.add_space(10.0);

                Frame::new()
                    .fill(theme.bg_card)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width((ui.available_width() - 2.0).max(200.0));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("CHAT PREFERENCES")
                                    .font(FontId::proportional(10.5))
                                    .strong()
                                    .color(theme.text_secondary),
                            );
                            ui.add_space(4.0);
                            let details_label = if state.config.chat_show_details {
                                "Details: Shown"
                            } else {
                                "Details: Hidden"
                            };
                            let ts_label = if state.config.chat_show_timestamps {
                                "Timestamps: On"
                            } else {
                                "Timestamps: Off"
                            };
                            ui.label(
                                RichText::new(format!("{details_label}  •  {ts_label}"))
                                    .font(FontId::proportional(11.0))
                                    .color(theme.text_secondary),
                            );
                            ui.add_space(8.0);
                            if secondaryPillBtn(ui, theme, "Open Chat Settings", true).clicked() {
                                messages.push(AppMessage::OpenSettingsSection("chats".to_string()));
                            }
                        });
                    });

                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondaryPillBtn(ui, theme, "Close", true).clicked() {
                        messages.push(AppMessage::ToggleChatRail);
                    }
                });
            });
        });
}

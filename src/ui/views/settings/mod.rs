// settings tab orchestrator organizing collapsible accordion sections

mod appearance_and_audio;
mod bot_and_env_settings;
mod mascot_and_chat_settings;
mod updates_and_bugs;

use crate::app::message::AppMessage;
use crate::app::state::{AppState, UpdateState};
use crate::services::github::app_version;
use crate::ui::components::badgePill;
use crate::ui::format::truncateCharacters;
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Align, CornerRadius, FontId, Layout, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2};

// fn render(ui, state, theme, messages)
// └── displays every collapsible settings accordion section inside a scrollable column
pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ScrollArea::vertical()
        .id_salt("settings_main_scroll")
        .show(ui, |ui| {
            ui.set_width(ui.available_width().max(260.0));

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Settings")
                        .font(FontId::proportional(16.0))
                        .strong(),
                );
                badgePill(
                    ui,
                    &format!("v{app_version}"),
                    theme.bg_card,
                    theme.accent,
                    theme.border,
                );
            });
            ui.label(
                RichText::new("Click any section below to inspect or edit.")
                    .font(FontId::proportional(12.0))
                    .color(theme.text_secondary),
            );
            ui.add_space(10.0);

            let theme_hint = format!("{} (12 palettes)", state.config.theme);
            renderDropdownSection(
                ui,
                state.settings_expanded.contains("appearance"),
                "appearance",
                "Appearance & Theme",
                &theme_hint,
                theme,
                messages,
                |ui, messages| appearance_and_audio::renderAppearanceSection(ui, state, theme, messages),
            );
            ui.add_space(8.0);

            let chat_hint = if state.config.chat_mode == "local" {
                "Local (Ollama)"
            } else {
                "Direct API (Cloud)"
            };
            renderDropdownSection(
                ui,
                state.settings_expanded.contains("chats"),
                "chats",
                "Chats & AI Backend",
                chat_hint,
                theme,
                messages,
                |ui, messages| mascot_and_chat_settings::renderChatsSection(ui, state, theme, messages),
            );
            ui.add_space(8.0);

            let audio_hint = format!(
                "Master {:.0}%  •  Voice {:.0}%  •  Music {:.0}%",
                state.config.master_volume * 100.0,
                state.config.voice_volume * 100.0,
                state.config.music_volume * 100.0
            );
            renderDropdownSection(
                ui,
                state.settings_expanded.contains("audio"),
                "audio",
                "Audio & Volume",
                &audio_hint,
                theme,
                messages,
                |ui, messages| appearance_and_audio::renderAudioSection(ui, state, theme, messages),
            );
            ui.add_space(8.0);

            let mascot_hint = if state.config.mascot_use_cube {
                "Rotating 3D Cube".to_string()
            } else if state.config.mascot_path.trim().is_empty() {
                "Default Dancing Character".to_string()
            } else {
                truncateCharacters(&state.config.mascot_path, 28)
            };
            renderDropdownSection(
                ui,
                state.settings_expanded.contains("mascot"),
                "mascot",
                "Mascot / Dancing Widget",
                &mascot_hint,
                theme,
                messages,
                |ui, messages| mascot_and_chat_settings::renderMascotSection(ui, state, theme, messages),
            );
            ui.add_space(8.0);

            let refresh_label = if state.config.refresh_interval_secs == 0 {
                "Manual".to_string()
            } else {
                format!("Every {}s", state.config.refresh_interval_secs)
            };
            let sync_hint = format!("{refresh_label}  •  Start: {}", state.config.default_tab);
            renderDropdownSection(
                ui,
                state.settings_expanded.contains("sync"),
                "sync",
                "Sync & Startup",
                &sync_hint,
                theme,
                messages,
                |ui, messages| bot_and_env_settings::renderSyncSection(ui, state, theme, messages),
            );
            ui.add_space(8.0);

            let backend_hint = state.snapshot.backend_label.clone();
            renderDropdownSection(
                ui,
                state.settings_expanded.contains("paths"),
                "paths",
                "Bot Folder & Token Quota",
                &backend_hint,
                theme,
                messages,
                |ui, messages| bot_and_env_settings::renderPathsSection(ui, state, theme, messages),
            );
            ui.add_space(8.0);

            let secrets_hint = if state.show_secrets {
                "Secrets Visible"
            } else {
                "Secrets Hidden"
            };
            renderDropdownSection(
                ui,
                state.settings_expanded.contains("secrets"),
                "secrets",
                "Secrets & .env Configuration",
                secrets_hint,
                theme,
                messages,
                |ui, messages| bot_and_env_settings::renderSecretsSection(ui, state, theme, messages),
            );
            ui.add_space(8.0);

            let update_hint = match &state.update_status {
                UpdateState::Idle => format!("v{app_version}"),
                UpdateState::Checking => format!("v{app_version} • Checking..."),
                UpdateState::UpToDate(tag) => format!("v{app_version} • Up to date ({tag})"),
                UpdateState::UpdateAvailable(info) => {
                    format!("v{app_version} -> {} available!", info.tag)
                }
                UpdateState::Failed(_) => format!("v{app_version} • Check updates"),
            };
            renderDropdownSection(
                ui,
                state.settings_expanded.contains("updates"),
                "updates",
                "About & Updates",
                &update_hint,
                theme,
                messages,
                |ui, messages| updates_and_bugs::renderUpdatesSection(ui, state, theme, messages),
            );
            ui.add_space(8.0);

            renderDropdownSection(
                ui,
                state.settings_expanded.contains("report"),
                "report",
                "Report Error / Bug",
                "Send issue to GitHub",
                theme,
                messages,
                |ui, messages| updates_and_bugs::renderBugReportSection(ui, state, theme, messages),
            );
        });
}

// fn renderDropdownSection(...)
// └── wraps one collapsible settings card with clickable header bar and right-aligned hint
#[allow(clippy::too_many_arguments)]
fn renderDropdownSection(
    ui: &mut Ui,
    expanded: bool,
    section_key: &str,
    title: &str,
    hint: &str,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
    body: impl FnOnce(&mut Ui, &mut Vec<AppMessage>),
) {
    theme.cardFrame().show(ui, |ui| {
        ui.set_width((ui.available_width() - 4.0).max(200.0));
        ui.vertical(|ui| {
            let header_w = ui.available_width().max(160.0);
            let (header_rect, header_response) =
                ui.allocate_exact_size(Vec2::new(header_w, 34.0), Sense::click());
            let fill = if expanded {
                theme.select_bg
            } else if header_response.hovered() {
                theme.bg_subtle
            } else {
                theme.bg_card
            };
            let stroke = if expanded {
                Stroke::new(1.0_f32, theme.accent)
            } else {
                Stroke::new(1.0_f32, theme.border)
            };
            ui.painter()
                .rect_filled(header_rect, CornerRadius::same(8), fill);
            ui.painter()
                .rect_stroke(header_rect, CornerRadius::same(8), stroke, StrokeKind::Inside);

            let arrow = if expanded { "v" } else { ">" };
            let inner = header_rect.shrink2(Vec2::new(10.0, 4.0));
            ui.allocate_new_ui(
                egui::UiBuilder::new()
                    .max_rect(inner)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    ui.label(
                        RichText::new(format!("[{arrow}] {title}"))
                            .font(FontId::proportional(13.5))
                            .strong()
                            .color(if expanded {
                                theme.accent
                            } else {
                                theme.text_primary
                            }),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(hint)
                                .font(FontId::proportional(11.5))
                                .color(theme.text_secondary),
                        );
                    });
                },
            );

            if header_response.clicked() {
                messages.push(AppMessage::ToggleSettingsSection(section_key.to_string()));
            }

            if expanded {
                ui.add_space(10.0);
                body(ui, messages);
            }
        });
    });
}

// --- FILE PURPOSE ---
// Settings tab organized into collapsible dropdown sections: Appearance & 12 Themes,
// Audio & Volume mixer, Chats & AI Backend, Dancing Mascot Widget, Bot Folder & Refresh,
// Secrets (.env editor), About & Updates, and GitHub Bug Reporter.

use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route, UpdateState};
use crate::services::config_service::EnvLine;
use crate::services::github_service::APP_VERSION;
use crate::ui::components::{badge_pill, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::truncate_chars;
use crate::ui::theme::{ThemePalette, THEMES};
use eframe::egui::{
    self, Align, CornerRadius, FontId, Layout, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    TextEdit, Ui, Vec2,
};

const REFRESH_OPTIONS: &[(u64, &str)] = &[
    (5, "5s"),
    (15, "15s"),
    (30, "30s"),
    (60, "60s"),
    (0, "Manual"),
];

// --- SETTINGS PAGE (COLLAPSED DROPDOWN SECTIONS) ---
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
                badge_pill(
                    ui,
                    &format!("v{APP_VERSION}"),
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

            // --- 1. APPEARANCE & THEME (12 PALETTES INCL. MINECRAFT) ---
            let theme_hint = format!("{} (12 palettes)", state.config.theme);
            render_dropdown_section(
                ui,
                state.settings_expanded.contains("appearance"),
                "appearance",
                "Appearance & Theme",
                &theme_hint,
                theme,
                messages,
                |ui, messages| {
                    ui.horizontal_wrapped(|ui| {
                        for candidate in THEMES {
                            let selected = state.config.theme == candidate.name;
                            if draw_theme_swatch_card(ui, candidate, theme, selected) {
                                messages.push(AppMessage::SelectTheme(candidate.name.to_string()));
                            }
                        }
                    });
                    ui.add_space(8.0);
                    let mut pixel_cursor = state.config.custom_pixel_cursor;
                    if ui
                        .checkbox(&mut pixel_cursor, "Use custom pixel mouse cursor")
                        .changed()
                    {
                        messages.push(AppMessage::SetCustomPixelCursor(pixel_cursor));
                    }
                },
            );

            ui.add_space(8.0);

            // --- CHATS & AI BACKEND ---
            let chat_hint = if state.config.chat_mode == "local" {
                "Local (Ollama)".to_string()
            } else {
                "Direct API (Cloud)".to_string()
            };
            render_dropdown_section(
                ui,
                state.settings_expanded.contains("chats"),
                "chats",
                "Chats & AI Backend",
                &chat_hint,
                theme,
                messages,
                |ui, messages| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Chat Mode:");
                        let is_cloud = state.config.chat_mode != "local";
                        if (if is_cloud {
                            primary_pill_btn(ui, theme, "Direct API (Cloud)", true)
                        } else {
                            secondary_pill_btn(ui, theme, "Direct API (Cloud)", true)
                        })
                        .clicked()
                        {
                            messages.push(AppMessage::SetChatMode("cloud".to_string()));
                        }
                        if (if !is_cloud {
                            primary_pill_btn(ui, theme, "Local (Ollama)", true)
                        } else {
                            secondary_pill_btn(ui, theme, "Local (Ollama)", true)
                        })
                        .clicked()
                        {
                            messages.push(AppMessage::SetChatMode("local".to_string()));
                        }
                    });
                    ui.add_space(6.0);
                    let mut show_details = state.config.chat_show_details;
                    if ui
                        .checkbox(
                            &mut show_details,
                            "Show chat details (mood pill, tokens & latency)",
                        )
                        .changed()
                    {
                        messages.push(AppMessage::SetChatShowDetails(show_details));
                    }
                    let mut show_ts = state.config.chat_show_timestamps;
                    if ui
                        .checkbox(&mut show_ts, "Show message timestamps")
                        .changed()
                    {
                        messages.push(AppMessage::SetChatShowTimestamps(show_ts));
                    }
                    let mut play_sfx = state.config.chat_play_sfx;
                    if ui
                        .checkbox(&mut play_sfx, "Play reply sound effect")
                        .changed()
                    {
                        messages.push(AppMessage::SetChatPlaySfx(play_sfx));
                    }
                },
            );

            ui.add_space(8.0);

            // --- AUDIO & VOLUME ---
            let audio_hint = format!(
                "Master {:.0}%  •  Voice {:.0}%  •  Music {:.0}%",
                state.config.master_volume * 100.0,
                state.config.voice_volume * 100.0,
                state.config.music_volume * 100.0
            );
            render_dropdown_section(
                ui,
                state.settings_expanded.contains("audio"),
                "audio",
                "Audio & Volume",
                &audio_hint,
                theme,
                messages,
                |ui, messages| {
                    let mut master = state.config.master_volume;
                    ui.horizontal(|ui| {
                        ui.label(format!("Master Volume ({:.0}%):", master * 100.0));
                        if ui
                            .add(egui::Slider::new(&mut master, 0.0..=1.0).show_value(false))
                            .changed()
                        {
                            messages.push(AppMessage::SetMasterVolume(master));
                        }
                    });
                    ui.add_space(4.0);

                    let mut sound = state.config.sound_volume;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Sound (SFX) ({:.0}%):", sound * 100.0));
                        if ui
                            .add(egui::Slider::new(&mut sound, 0.0..=1.0).show_value(false))
                            .changed()
                        {
                            messages.push(AppMessage::SetSoundVolume(sound));
                        }
                        if secondary_pill_btn(ui, theme, "Test", true).clicked() {
                            messages.push(AppMessage::PlayPokeSfx { annoyed: false });
                        }
                    });
                    ui.add_space(4.0);

                    let mut voice = state.config.voice_volume;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Voice (Tahucchi) ({:.0}%):", voice * 100.0));
                        if ui
                            .add(egui::Slider::new(&mut voice, 0.0..=1.0).show_value(false))
                            .changed()
                        {
                            messages.push(AppMessage::SetVoiceVolume(voice));
                        }
                        if secondary_pill_btn(ui, theme, "Test", true).clicked() {
                            messages.push(AppMessage::PlayLive2dVoice(1));
                        }
                    });
                    ui.add_space(4.0);

                    let mut music = state.config.music_volume;
                    ui.horizontal(|ui| {
                        ui.label(format!("Music (BGM) ({:.0}%):", music * 100.0));
                        if ui
                            .add(egui::Slider::new(&mut music, 0.0..=1.0).show_value(false))
                            .changed()
                        {
                            messages.push(AppMessage::MusicSetVolume(music));
                        }
                    });
                },
            );

            ui.add_space(8.0);

            // --- 2. MASCOT / DANCING WIDGET ---
            let mascot_hint = if state.config.mascot_use_cube {
                "Rotating 3D Cube".to_string()
            } else if state.config.mascot_path.trim().is_empty() {
                "Default Dancing Character".to_string()
            } else {
                truncate_chars(&state.config.mascot_path, 28)
            };
            render_dropdown_section(
                ui,
                state.settings_expanded.contains("mascot"),
                "mascot",
                "Mascot / Dancing Widget",
                &mascot_hint,
                theme,
                messages,
                |ui, messages| {
                    ui.horizontal_wrapped(|ui| {
                        if primary_pill_btn(
                            ui,
                            theme,
                            "Browse GIF/PNG...",
                            !state.dialog_busy,
                        )
                        .clicked()
                        {
                            messages.push(AppMessage::PickMascotFile);
                        }
                        if secondary_pill_btn(
                            ui,
                            theme,
                            "Use Default Dancer",
                            !state.config.mascot_path.is_empty() || state.config.mascot_use_cube,
                        )
                        .clicked()
                        {
                            messages.push(AppMessage::ClearMascot);
                        }
                    });

                    ui.add_space(6.0);
                    let mut use_cube = state.config.mascot_use_cube;
                    if ui
                        .checkbox(
                            &mut use_cube,
                            "Use Rotating 3D Cube instead of dancing character",
                        )
                        .changed()
                    {
                        messages.push(AppMessage::ToggleMascotCube(use_cube));
                    }

                    ui.add_space(4.0);
                    let mut path_buf = state.config.mascot_path.clone();
                    ui.horizontal(|ui| {
                        ui.label("Custom GIF/PNG Path:");
                        if ui
                            .add(
                                TextEdit::singleline(&mut path_buf)
                                    .hint_text("Leave blank to use the bundled dancing character...")
                                    .desired_width((ui.available_width() - 16.0).max(160.0)),
                            )
                            .changed()
                        {
                            messages.push(AppMessage::SetMascotPath(path_buf));
                        }
                    });

                    if let Some(err) = &state.mascot_error {
                        ui.label(RichText::new(err).color(theme.danger));
                    }

                    ui.add_space(6.0);
                    let mut sz = state.config.mascot_size;
                    ui.horizontal(|ui| {
                        ui.label(format!("Widget Size ({:.0}px):", sz));
                        if ui.add(egui::Slider::new(&mut sz, 48.0..=180.0)).changed() {
                            messages.push(AppMessage::SetMascotSize(sz));
                        }
                    });

                    let mut remove_bg = state.config.mascot_remove_bg;
                    if ui
                        .checkbox(
                            &mut remove_bg,
                            "Auto-remove solid background (chroma corner key)",
                        )
                        .changed()
                    {
                        messages.push(AppMessage::SetMascotRemoveBg(remove_bg));
                    }

                    let mut outline_only = state.config.mascot_outline_only;
                    if ui
                        .checkbox(
                            &mut outline_only,
                            "Outline-only mode (character silhouette / lineart tinted to theme)",
                        )
                        .changed()
                    {
                        messages.push(AppMessage::SetMascotOutlineOnly(outline_only));
                    }

                    if state.config.mascot_outline_only {
                        let mut intensity = state.config.mascot_outline_intensity;
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "Outline Intensity ({:.0}%):",
                                intensity * 100.0
                            ));
                            if ui
                                .add(egui::Slider::new(&mut intensity, 0.10..=1.0).show_value(false))
                                .changed()
                            {
                                messages.push(AppMessage::SetMascotOutlineIntensity(intensity));
                            }
                        });
                    }

                    let mut pixelated = state.config.mascot_pixelated;
                    if ui
                        .checkbox(&mut pixelated, "Apply pixelated retro effect")
                        .changed()
                    {
                        messages.push(AppMessage::SetMascotPixelated(pixelated));
                    }

                    if state.config.mascot_pixelated {
                        let mut px_res = state.config.mascot_pixel_res;
                        ui.horizontal(|ui| {
                            ui.label(format!("Pixel Detail ({px_res}px grid):"));
                            if ui
                                .add(egui::Slider::new(&mut px_res, 16..=96).show_value(false))
                                .changed()
                            {
                                messages.push(AppMessage::SetMascotPixelRes(px_res));
                            }
                        });
                    }
                },
            );

            ui.add_space(8.0);

            // --- 3. SYNC & STARTUP ---
            let refresh_lbl = if state.config.refresh_interval_secs == 0 {
                "Manual".to_string()
            } else {
                format!("Every {}s", state.config.refresh_interval_secs)
            };
            let sync_hint = format!("{refresh_lbl}  •  Start: {}", state.config.default_tab);
            render_dropdown_section(
                ui,
                state.settings_expanded.contains("sync"),
                "sync",
                "Sync & Startup",
                &sync_hint,
                theme,
                messages,
                |ui, messages| {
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
                            "Fetch Discord servers, avatars & #channel names (uses Bot token)",
                        )
                        .changed()
                    {
                        messages.push(AppMessage::SetFetchDiscordMeta(fetch_meta));
                    }
                },
            );

            ui.add_space(8.0);

            // --- 4. BOT FOLDER & TOKEN QUOTA ---
            let backend_hint = state.snapshot.backend_label.clone();
            render_dropdown_section(
                ui,
                state.settings_expanded.contains("paths"),
                "paths",
                "Bot Folder & Token Quota",
                &backend_hint,
                theme,
                messages,
                |ui, messages| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Database Status:");
                        badge_pill(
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
                        let dir_w = (ui.available_width() - 16.0).max(160.0);
                        ui.add(TextEdit::singleline(&mut state.dir_input).desired_width(dir_w));
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        if secondary_pill_btn(ui, theme, "Browse...", !state.dialog_busy).clicked()
                        {
                            messages.push(AppMessage::PickBotFolder);
                        }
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
                },
            );

            ui.add_space(8.0);

            // --- 5. SECRETS & .ENV CONFIGURATION ---
            let secrets_hint = if state.show_secrets {
                "Secrets Visible"
            } else {
                "Secrets Hidden"
            };
            render_dropdown_section(
                ui,
                state.settings_expanded.contains("secrets"),
                "secrets",
                "Secrets & .env Configuration",
                secrets_hint,
                theme,
                messages,
                |ui, messages| {
                    ui.horizontal_wrapped(|ui| {
                        let toggle_label = if state.show_secrets {
                            "Hide Secrets"
                        } else {
                            "Show Secrets"
                        };
                        if secondary_pill_btn(ui, theme, toggle_label, true).clicked() {
                            messages.push(AppMessage::ToggleSecrets);
                        }
                        if secondary_pill_btn(ui, theme, "Reload", true).clicked() {
                            messages.push(AppMessage::ReloadEnv);
                        }
                        if primary_pill_btn(ui, theme, "Save .env", true).clicked() {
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
                        for (idx, line) in state.env_lines.iter_mut().enumerate() {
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
                                            .id_salt(("env_val", idx))
                                            .password(masked)
                                            .desired_width(
                                                (ui.available_width() - 10.0).max(120.0),
                                            ),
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
                },
            );

            ui.add_space(8.0);

            // --- 6. ABOUT & GITHUB UPDATES ---
            let update_hint = match &state.update_status {
                UpdateState::Idle => format!("v{APP_VERSION}"),
                UpdateState::Checking => format!("v{APP_VERSION} • Checking..."),
                UpdateState::UpToDate(tag) => format!("v{APP_VERSION} • Up to date ({tag})"),
                UpdateState::UpdateAvailable(info) => {
                    format!("v{APP_VERSION} -> {} available!", info.tag)
                }
                UpdateState::Failed(_) => format!("v{APP_VERSION} • Check updates"),
            };
            render_dropdown_section(
                ui,
                state.settings_expanded.contains("updates"),
                "updates",
                "About & Updates",
                &update_hint,
                theme,
                messages,
                |ui, messages| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("Installed Version: v{APP_VERSION}")).strong(),
                        );
                        match &state.update_status {
                            UpdateState::Checking => {
                                badge_pill(
                                    ui,
                                    "Checking GitHub Releases...",
                                    theme.bg_subtle,
                                    theme.text_secondary,
                                    theme.border,
                                );
                            }
                            UpdateState::UpToDate(tag) => {
                                badge_pill(
                                    ui,
                                    &format!("Up to date ({tag})"),
                                    theme.bg_subtle,
                                    theme.success,
                                    theme.success,
                                );
                            }
                            UpdateState::UpdateAvailable(info) => {
                                badge_pill(
                                    ui,
                                    &format!("New release: {}", info.tag),
                                    theme.select_bg,
                                    theme.accent,
                                    theme.accent,
                                );
                            }
                            UpdateState::Failed(err) => {
                                ui.label(
                                    RichText::new(err)
                                        .font(FontId::proportional(11.5))
                                        .color(theme.text_secondary),
                                );
                            }
                            UpdateState::Idle => {}
                        }
                    });

                    if let UpdateState::UpdateAvailable(info) = &state.update_status {
                        if !info.notes.trim().is_empty() {
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&info.notes)
                                        .font(FontId::proportional(11.5))
                                        .color(theme.text_secondary),
                                )
                                .wrap(),
                            );
                        }
                    }

                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        let checking = matches!(state.update_status, UpdateState::Checking);
                        if secondary_pill_btn(ui, theme, "Check for Updates", !checking).clicked() {
                            messages.push(AppMessage::CheckForUpdates);
                        }
                        if let UpdateState::UpdateAvailable(info) = &state.update_status {
                            if primary_pill_btn(
                                ui,
                                theme,
                                &format!("Update Now ({})", info.tag),
                                true,
                            )
                            .clicked()
                            {
                                messages.push(AppMessage::OpenUrl(info.download_url.clone()));
                            }
                            if secondary_pill_btn(ui, theme, "Release Notes", true).clicked() {
                                messages.push(AppMessage::OpenUrl(info.html_url.clone()));
                            }
                        }
                    });
                },
            );

            ui.add_space(8.0);

            // --- 7. REPORT ERROR / BUG TO GITHUB ---
            render_dropdown_section(
                ui,
                state.settings_expanded.contains("report"),
                "report",
                "Report Error / Bug",
                "Send issue to GitHub",
                theme,
                messages,
                |ui, messages| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Spotted a bug or error? Fill this out to open a pre-filled GitHub issue directly on the project repository (no secrets included).",
                            )
                            .font(FontId::proportional(11.5))
                            .color(theme.text_secondary),
                        )
                        .wrap(),
                    );
                    ui.add_space(8.0);
                    ui.label("Issue Title:");
                    ui.add(
                        TextEdit::singleline(&mut state.bug_title)
                            .hint_text("e.g. Profiles list not loading")
                            .desired_width((ui.available_width() - 8.0).max(200.0)),
                    );
                    ui.add_space(6.0);
                    ui.label("What happened?");
                    ui.add(
                        TextEdit::multiline(&mut state.bug_details)
                            .hint_text("Describe what went wrong and steps to reproduce...")
                            .desired_rows(4)
                            .desired_width((ui.available_width() - 8.0).max(200.0)),
                    );
                    ui.add_space(6.0);
                    ui.checkbox(
                        &mut state.bug_include_diag,
                        "Include app version, OS, active theme & last DB error (no tokens/secrets)",
                    );
                    ui.add_space(8.0);
                    if primary_pill_btn(ui, theme, "Send Report to GitHub", true).clicked() {
                        messages.push(AppMessage::SubmitBugReport);
                    }
                },
            );
        });
}

fn draw_theme_swatch_card(
    ui: &mut Ui,
    candidate: &ThemePalette,
    active_theme: &ThemePalette,
    selected: bool,
) -> bool {
    let label_galley = ui.painter().layout_no_wrap(
        candidate.name.to_owned(),
        FontId::proportional(12.0),
        if selected {
            active_theme.accent
        } else {
            active_theme.text_primary
        },
    );
    let desired = Vec2::new((label_galley.size().x + 62.0).max(142.0), 34.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool_with_time(
            resp.id.with("theme_hover"),
            resp.hovered(),
            0.12,
        );
        let fill = if selected {
            active_theme.select_bg
        } else if hover_t > 0.01 {
            active_theme.btn_sec_hover
        } else {
            active_theme.bg_subtle
        };
        let border = if selected {
            Stroke::new(1.5_f32, active_theme.accent)
        } else {
            Stroke::new(1.0_f32, active_theme.border)
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(10), fill);
        ui.painter()
            .rect_stroke(rect, CornerRadius::same(10), border, StrokeKind::Inside);

        let cy = rect.center().y;
        let swatches = [candidate.bg_app, candidate.bg_card, candidate.accent];
        for (i, clr) in swatches.iter().enumerate() {
            let cx = rect.left() + 14.0 + (i as f32) * 11.0;
            ui.painter()
                .circle_filled(egui::Pos2::new(cx, cy), 5.0, *clr);
            ui.painter().circle_stroke(
                egui::Pos2::new(cx, cy),
                5.0,
                Stroke::new(1.0_f32, active_theme.border),
            );
        }

        ui.painter().galley(
            egui::Pos2::new(rect.left() + 48.0, cy - label_galley.size().y * 0.5),
            label_galley,
            active_theme.text_primary,
        );
    }
    resp.clicked()
}

#[allow(clippy::too_many_arguments)]
fn render_dropdown_section(
    ui: &mut Ui,
    expanded: bool,
    section_key: &str,
    title: &str,
    hint: &str,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
    body: impl FnOnce(&mut Ui, &mut Vec<AppMessage>),
) {
    theme.card_frame().show(ui, |ui| {
        ui.set_width((ui.available_width() - 4.0).max(200.0));
        ui.vertical(|ui| {
            let hdr_w = ui.available_width().max(160.0);
            let (hdr_rect, hdr_resp) = ui.allocate_exact_size(Vec2::new(hdr_w, 34.0), Sense::click());
            let fill = if expanded {
                theme.select_bg
            } else if hdr_resp.hovered() {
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
                .rect_filled(hdr_rect, CornerRadius::same(8), fill);
            ui.painter()
                .rect_stroke(hdr_rect, CornerRadius::same(8), stroke, StrokeKind::Inside);

            let arrow = if expanded { "v" } else { ">" };
            let inner = hdr_rect.shrink2(Vec2::new(10.0, 4.0));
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

            if hdr_resp.clicked() {
                messages.push(AppMessage::ToggleSettingsSection(section_key.to_string()));
            }

            if expanded {
                ui.add_space(10.0);
                body(ui, messages);
            }
        });
    });
}

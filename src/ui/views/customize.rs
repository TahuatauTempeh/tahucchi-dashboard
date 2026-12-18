use crate::app::message::AppMessage;
use crate::app::state::{AppState, CustomizeSection};
use crate::services::config_service::find_env_value;
use crate::ui::components::{badge_pill, primary_pill_btn, secondary_pill_btn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, ScrollArea,
    Stroke, TextEdit, Ui, Vec2,
};

const MOODS: &[&str] = &["chill", "sleepy", "playful", "annoyed", "sad", "warm"];
const GROQ_PRESETS: &[&str] = &[
    "openai/gpt-oss-120b",
    "openai/gpt-oss-20b",
    "llama-3.3-70b-versatile",
];
const MC_GROQ_PRESETS: &[&str] = &["openai/gpt-oss-20b", "llama-3.1-8b-instant"];

pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let avail_w = ui.available_width().max(520.0);
    let avail_h = ui.available_height().max(260.0);
    let gap = 12.0_f32;
    let sidebar_w = 210.0_f32;
    let detail_w = (avail_w - sidebar_w - gap).max(260.0);

    ui.horizontal_top(|ui| {
        // Left Sidebar: Customize Sections
        ui.allocate_ui_with_layout(
            Vec2::new(sidebar_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                Frame::new()
                    .fill(theme.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width().max(150.0));
                        ui.set_height((avail_h - 24.0).max(200.0));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Customize")
                                    .font(FontId::proportional(13.5))
                                    .strong(),
                            );
                            ui.add_space(8.0);

                            let sections = [
                                (CustomizeSection::Mood, "Live Mood"),
                                (CustomizeSection::Models, "AI & Models"),
                                (CustomizeSection::VoiceAndMc, "Voice & Integrations"),
                            ];

                            for (sec, label) in sections {
                                let selected = state.customize_section == sec;
                                let fill = if selected {
                                    theme.select_bg
                                } else {
                                    Color32::TRANSPARENT
                                };
                                let fg = if selected {
                                    theme.accent
                                } else {
                                    theme.text_primary
                                };
                                let stroke = if selected {
                                    Stroke::new(1.0_f32, theme.accent)
                                } else {
                                    Stroke::new(1.0_f32, theme.border.gamma_multiply(0.5))
                                };
                                let btn = egui::Button::new(
                                    RichText::new(label).color(fg).font(FontId::proportional(12.5)),
                                )
                                .fill(fill)
                                .stroke(stroke)
                                .corner_radius(CornerRadius::same(8))
                                .min_size(Vec2::new(ui.available_width().max(120.0), 32.0));
                                if ui.add(btn).clicked() {
                                    messages.push(AppMessage::SelectCustomizeSection(sec));
                                }
                                ui.add_space(4.0);
                            }
                        });
                    });
            },
        );

        ui.add_space(gap);

        // Right Content Panel
        ui.allocate_ui_with_layout(
            Vec2::new(detail_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(220.0));
                    ui.set_height((avail_h - 28.0).max(200.0));

                    ScrollArea::vertical()
                        .id_salt("customize_detail_scroll")
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().max(200.0));
                            match state.customize_section {
                                CustomizeSection::Mood => {
                                    render_mood_section(ui, state, theme, messages);
                                }
                                CustomizeSection::Models => {
                                    render_models_section(ui, state, theme, messages);
                                }
                                CustomizeSection::VoiceAndMc => {
                                    render_integrations_section(ui, state, theme, messages);
                                }
                            }
                        });
                });
            },
        );
    });
}

fn render_mood_section(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.label(
        RichText::new("Live Mood Override")
            .font(FontId::proportional(15.0))
            .strong(),
    );
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(
                "Updates `bot_state` in Supabase/SQLite immediately and syncs live to both Wispbyte & your local Mac.",
            )
            .font(FontId::proportional(12.0))
            .color(theme.text_secondary),
        )
        .wrap(),
    );
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        for mood in MOODS {
            let active = state.snapshot.mood.eq_ignore_ascii_case(mood);
            let resp = if active {
                primary_pill_btn(ui, theme, mood, state.snapshot.connected)
            } else {
                secondary_pill_btn(ui, theme, mood, state.snapshot.connected)
            };
            if resp.clicked() {
                messages.push(AppMessage::SetMood((*mood).to_string()));
            }
        }
    });
}

fn render_models_section(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let brain_mode =
        find_env_value(&state.env_lines, "BRAIN_MODE").unwrap_or_else(|| "cloud".to_string());
    let groq_model = find_env_value(&state.env_lines, "GROQ_MODEL")
        .unwrap_or_else(|| "openai/gpt-oss-120b".to_string());
    let mc_groq_model = find_env_value(&state.env_lines, "MC_GROQ_MODEL")
        .unwrap_or_else(|| "openai/gpt-oss-20b".to_string());
    let mut openrouter_model = find_env_value(&state.env_lines, "OPENROUTER_MODEL")
        .unwrap_or_else(|| "openrouter/free".to_string());

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("AI Brain & Model Routing")
                .font(FontId::proportional(15.0))
                .strong(),
        );
        badge_pill(
            ui,
            "Saved to .env",
            theme.bg_subtle,
            theme.text_secondary,
            theme.border,
        );
    });
    ui.add_space(10.0);

    ui.label(
        RichText::new("Brain Mode")
            .font(FontId::proportional(12.0))
            .color(theme.text_secondary),
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for mode in ["cloud", "local"] {
            let active = brain_mode.eq_ignore_ascii_case(mode);
            let resp = if active {
                primary_pill_btn(ui, theme, mode, true)
            } else {
                secondary_pill_btn(ui, theme, mode, true)
            };
            if resp.clicked() {
                messages.push(AppMessage::SetEnvEntry {
                    key: "BRAIN_MODE".to_string(),
                    value: mode.to_string(),
                });
            }
        }
    });

    ui.add_space(12.0);
    ui.label(
        RichText::new("Primary Groq Model (Discord Chat & Voice)")
            .font(FontId::proportional(12.0))
            .color(theme.text_secondary),
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for preset in GROQ_PRESETS {
            let active = groq_model == *preset;
            let resp = if active {
                primary_pill_btn(ui, theme, preset, true)
            } else {
                secondary_pill_btn(ui, theme, preset, true)
            };
            if resp.clicked() {
                messages.push(AppMessage::SetEnvEntry {
                    key: "GROQ_MODEL".to_string(),
                    value: (*preset).to_string(),
                });
            }
        }
    });

    ui.add_space(12.0);
    ui.label(
        RichText::new("Minecraft Groq Model")
            .font(FontId::proportional(12.0))
            .color(theme.text_secondary),
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for preset in MC_GROQ_PRESETS {
            let active = mc_groq_model == *preset;
            let resp = if active {
                primary_pill_btn(ui, theme, preset, true)
            } else {
                secondary_pill_btn(ui, theme, preset, true)
            };
            if resp.clicked() {
                messages.push(AppMessage::SetEnvEntry {
                    key: "MC_GROQ_MODEL".to_string(),
                    value: (*preset).to_string(),
                });
            }
        }
    });

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.label("OpenRouter Fallback Model:");
        if ui
            .add(
                TextEdit::singleline(&mut openrouter_model)
                    .desired_width((ui.available_width() - 20.0).max(160.0)),
            )
            .changed()
        {
            messages.push(AppMessage::SetEnvEntry {
                key: "OPENROUTER_MODEL".to_string(),
                value: openrouter_model,
            });
        }
    });

    ui.add_space(14.0);
    if primary_pill_btn(ui, theme, "Save Bot Customization", true).clicked() {
        messages.push(AppMessage::SaveEnv);
    }
}

fn render_integrations_section(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let mut voice_msg = env_bool(&state.env_lines, "VOICE_MSG_ENABLED", true);
    let mut voice_listen = env_bool(&state.env_lines, "VOICE_LISTEN_ENABLED", true);
    let mut mc_bridge = env_bool(&state.env_lines, "MC_BRIDGE_ENABLED", true);
    let mut ollama_enabled = env_bool(&state.env_lines, "OLLAMA_ENABLED", true);
    let mut mc_owner = find_env_value(&state.env_lines, "MC_OWNER_NAME")
        .unwrap_or_else(|| "TahuAtauTempeh".to_string());

    ui.label(
        RichText::new("Voice & Integrations")
            .font(FontId::proportional(15.0))
            .strong(),
    );
    ui.add_space(8.0);

    if ui
        .checkbox(&mut voice_msg, "Enable Discord Voice Messages")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "VOICE_MSG_ENABLED".to_string(),
            value: bool_str(voice_msg),
        });
    }
    if ui
        .checkbox(&mut voice_listen, "Enable Voice Chat Listening (Mac VC)")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "VOICE_LISTEN_ENABLED".to_string(),
            value: bool_str(voice_listen),
        });
    }
    if ui
        .checkbox(&mut mc_bridge, "Enable Minecraft Bridge Polling")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "MC_BRIDGE_ENABLED".to_string(),
            value: bool_str(mc_bridge),
        });
    }
    if ui
        .checkbox(&mut ollama_enabled, "Enable Local Ollama Fallback")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "OLLAMA_ENABLED".to_string(),
            value: bool_str(ollama_enabled),
        });
    }

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.label("Minecraft Owner IGN:");
        if ui
            .add(TextEdit::singleline(&mut mc_owner).desired_width(200.0))
            .changed()
        {
            messages.push(AppMessage::SetEnvEntry {
                key: "MC_OWNER_NAME".to_string(),
                value: mc_owner,
            });
        }
    });

    ui.add_space(14.0);
    ui.horizontal_wrapped(|ui| {
        if primary_pill_btn(ui, theme, "Save Bot Customization", true).clicked() {
            messages.push(AppMessage::SaveEnv);
        }
        ui.label(
            RichText::new("Restart the bot for .env changes to take effect. Secrets & keys live in Settings.")
                .font(FontId::proportional(11.5))
                .color(theme.text_secondary),
        );
    });
}

fn env_bool(lines: &[crate::services::config_service::EnvLine], key: &str, default: bool) -> bool {
    match find_env_value(lines, key) {
        Some(v) => !matches!(v.to_ascii_lowercase().as_str(), "false" | "0" | "no" | "off"),
        None => default,
    }
}

fn bool_str(v: bool) -> String {
    if v { "true" } else { "false" }.to_string()
}

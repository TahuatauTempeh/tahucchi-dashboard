// ai model routing presets and voice/minecraft integration toggles

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::services::config::{findEnvValue, EnvLine};
use crate::ui::components::{badgePill, primaryPillBtn, secondaryPillBtn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{FontId, RichText, TextEdit, Ui};

// primary groq model presets for discord chat and voice
const groq_presets: &[&str] = &[
    "openai/gpt-oss-120b",
    "openai/gpt-oss-20b",
    "llama-3.3-70b-versatile",
];

// lightweight groq presets tailored for fast minecraft replies
const mc_groq_presets: &[&str] = &["openai/gpt-oss-20b", "llama-3.1-8b-instant"];

// fn renderModelsSection(ui, state, theme, messages)
// └── renders brain mode pills, model preset pickers, and openrouter fallback input
pub(crate) fn renderModelsSection(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let brain_mode =
        findEnvValue(&state.env_lines, "BRAIN_MODE").unwrap_or_else(|| "cloud".to_string());
    let groq_model = findEnvValue(&state.env_lines, "GROQ_MODEL")
        .unwrap_or_else(|| "openai/gpt-oss-120b".to_string());
    let mc_groq_model = findEnvValue(&state.env_lines, "MC_GROQ_MODEL")
        .unwrap_or_else(|| "openai/gpt-oss-20b".to_string());
    let mut openrouter_model = findEnvValue(&state.env_lines, "OPENROUTER_MODEL")
        .unwrap_or_else(|| "openrouter/free".to_string());

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("AI Brain & Model Routing")
                .font(FontId::proportional(15.0))
                .strong(),
        );
        badgePill(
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
            let response = if active {
                primaryPillBtn(ui, theme, mode, true)
            } else {
                secondaryPillBtn(ui, theme, mode, true)
            };
            if response.clicked() {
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
        for preset in groq_presets {
            let active = groq_model == *preset;
            let response = if active {
                primaryPillBtn(ui, theme, preset, true)
            } else {
                secondaryPillBtn(ui, theme, preset, true)
            };
            if response.clicked() {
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
        for preset in mc_groq_presets {
            let active = mc_groq_model == *preset;
            let response = if active {
                primaryPillBtn(ui, theme, preset, true)
            } else {
                secondaryPillBtn(ui, theme, preset, true)
            };
            if response.clicked() {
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
    if primaryPillBtn(ui, theme, "Save Bot Customization", true).clicked() {
        messages.push(AppMessage::SaveEnv);
    }
}

// fn renderIntegrationsSection(ui, state, theme, messages)
// └── renders voice, minecraft bridge, and local ollama fallback toggles
pub(crate) fn renderIntegrationsSection(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let mut voice_msg = envBool(&state.env_lines, "VOICE_MSG_ENABLED", true);
    let mut voice_listen = envBool(&state.env_lines, "VOICE_LISTEN_ENABLED", true);
    let mut mc_bridge = envBool(&state.env_lines, "MC_BRIDGE_ENABLED", true);
    let mut ollama_enabled = envBool(&state.env_lines, "OLLAMA_ENABLED", true);
    let mut mc_owner = findEnvValue(&state.env_lines, "MC_OWNER_NAME")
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
            value: boolString(voice_msg),
        });
    }
    if ui
        .checkbox(&mut voice_listen, "Enable Voice Chat Listening (Mac VC)")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "VOICE_LISTEN_ENABLED".to_string(),
            value: boolString(voice_listen),
        });
    }
    if ui
        .checkbox(&mut mc_bridge, "Enable Minecraft Bridge Polling")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "MC_BRIDGE_ENABLED".to_string(),
            value: boolString(mc_bridge),
        });
    }
    if ui
        .checkbox(&mut ollama_enabled, "Enable Local Ollama Fallback")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "OLLAMA_ENABLED".to_string(),
            value: boolString(ollama_enabled),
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
        if primaryPillBtn(ui, theme, "Save Bot Customization", true).clicked() {
            messages.push(AppMessage::SaveEnv);
        }
        ui.label(
            RichText::new(
                "Restart the bot for .env changes to take effect. Secrets & keys live in Settings.",
            )
            .font(FontId::proportional(11.5))
            .color(theme.text_secondary),
        );
    });
}

// fn envBool(lines, key, default)
// └── reads a boolean flag from .env lines with a safe fallback default
fn envBool(lines: &[EnvLine], key: &str, default: bool) -> bool {
    match findEnvValue(lines, key) {
        Some(value) => !matches!(value.to_ascii_lowercase().as_str(), "false" | "0" | "no" | "off"),
        None => default,
    }
}

// fn boolString(value)
// └── converts a bool into lowercase "true" or "false" for .env serialization
fn boolString(value: bool) -> String {
    if value { "true" } else { "false" }.to_string()
}

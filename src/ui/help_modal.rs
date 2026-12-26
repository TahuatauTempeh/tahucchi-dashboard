// contextual help modal explaining each page's controls and shortcuts

use crate::app::message::AppMessage;
use crate::app::state::Route;
use crate::ui::components::primaryPillBtn;
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Align, FontId, Layout, RichText, Vec2};

// fn renderPageHelpModal(ctx, route, theme, messages)
// └── displays a centered help dialog tailored to the currently active route
pub fn renderPageHelpModal(
    ctx: &egui::Context,
    route: Route,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let (title, summary, tips): (&str, &str, &[&str]) = match route {
        Route::Overview => (
            "Overview Help",
            "Live snapshot of Tahucchi across cloud (Supabase) and your local Mac runner.",
            &[
                "Click the semi-circle on the left edge to fan out radial tabs and switch sections.",
                "Click Tahucchi on the hero stage to poke her (with SFX, annoyed reactions, and Japanese voice lines).",
                "Scroll down for KPI cards and bottom pop-up docks (Cloud Logs, Console, Grudges, MC Worlds).",
            ],
        ),
        Route::Chats => (
            "Chats Help",
            "Talk directly with Tahucchi inside the dashboard — synced to Supabase (#chats).",
            &[
                "Type normally to chat or run /mood, /memory, /persona, /stats, or /help.",
                "Use Up / Down arrow keys in the prompt box to recall previous messages.",
                "Configure Chat Mode (Direct API vs Local Ollama) and message details in Settings.",
            ],
        ),
        Route::Customize => (
            "Customize Help",
            "Tune Tahucchi's mood and non-secret bot behavior.",
            &[
                "Live Mood lets you pick from illustrated mood cards and syncs across Wispbyte and Mac.",
                "AI & Models configures BRAIN_MODE (cloud/local) and your Groq / OpenRouter models.",
                "Voice & Integrations toggles Discord voice messages, VC listening, Minecraft bridge, and Ollama fallback.",
            ],
        ),
        Route::Servers => (
            "Servers Help",
            "Explore Discord servers and local workspaces together.",
            &[
                "Pick a Discord server card first (or Minecraft, DMs & Local Terminal).",
                "Inside a server, use 'History' to read & search #channel chats, or 'Users' to inspect profiles, avatars, and Traits.",
                "Open '[>] Remembered Traits' on a profile to add or remove personality notes.",
            ],
        ),
        Route::Usage => (
            "Usage Help",
            "Monitor free-tier token consumption and rate-limit hits.",
            &[
                "Daily quota bar tracks today's tokens against your target in Settings.",
                "Use 24h, 7d, 14d, 30d, or Custom days to inspect token spikes over time.",
                "Hover over bars for exact token/request counts; red dots mark HTTP 429 rate limits.",
            ],
        ),
        Route::Settings => (
            "Settings Help",
            "App preferences, theme palettes, dancing widget, updates, and secrets.",
            &[
                "Appearance & Theme lets you choose from 12 palettes including Tahu Cream and Minecraft.",
                "Mascot / Dancing Widget lets you upload your own GIF/PNG, resize it, auto-remove backgrounds, pixelate, or switch to a rotating cube.",
                "About & Updates checks GitHub Releases; Report Error opens a pre-filled bug report without secrets.",
            ],
        ),
    };

    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(430.0, 260.0))
        .show(ctx, |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(summary)
                        .font(FontId::proportional(13.0))
                        .strong()
                        .color(theme.accent),
                )
                .wrap(),
            );
            ui.add_space(10.0);
            for tip in tips {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("• {tip}"))
                            .font(FontId::proportional(12.0))
                            .color(theme.text_primary),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
            }
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if primaryPillBtn(ui, theme, "Got it", true).clicked() {
                    messages.push(AppMessage::ToggleHelpModal);
                }
            });
        });
}

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::ui::components::{primary_pill_btn, secondary_pill_btn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, FontId, RichText, ScrollArea, Ui};

const MOODS: &[&str] = &["chill", "sleepy", "playful", "annoyed", "sad", "warm"];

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
                RichText::new("Live Mood Override")
                    .font(FontId::proportional(14.0))
                    .strong(),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "Updates `bot_state` in Supabase/SQLite immediately (syncs to both Wispbyte & local Mac).",
                    )
                    .font(FontId::proportional(12.0))
                    .color(theme.text_secondary),
                )
                .wrap(),
            );
            ui.add_space(10.0);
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
        });

        ui.add_space(12.0);

        theme.subtle_frame().show(ui, |ui| {
            ui.set_width((ui.available_width() - 4.0).max(200.0));
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "Looking for `.env` secrets, Discord/Groq API keys, or the Tahucchi bot folder? Click the gear icon in the top-right header to open Settings.",
                    )
                    .font(FontId::proportional(12.0))
                    .color(theme.text_secondary),
                )
                .wrap(),
            );
        });
    });
}

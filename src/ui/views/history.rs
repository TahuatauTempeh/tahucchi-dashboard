use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::domain::ChatRow;
use crate::ui::format::{format_channel, format_ts};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, ScrollArea,
    Stroke, TextEdit, Ui,
};
use std::collections::BTreeMap;

pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let mut by_channel: BTreeMap<String, Vec<&ChatRow>> = BTreeMap::new();
    for msg in &state.snapshot.messages {
        by_channel
            .entry(msg.channel_id.clone())
            .or_default()
            .push(msg);
    }

    if let Some(sel) = &state.selected_channel {
        if !by_channel.contains_key(sel) {
            state.selected_channel = by_channel.keys().next().cloned();
        }
    } else {
        state.selected_channel = by_channel.keys().next().cloned();
    }

    ui.horizontal_top(|ui| {
        let total_h = ui.available_height();
        Frame::new()
            .fill(theme.bg_sidebar)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(220.0);
                ui.set_height((total_h - 24.0).max(200.0));
                ui.label(
                    RichText::new("Channels")
                        .font(FontId::proportional(13.5))
                        .strong(),
                );
                ui.add_space(6.0);
                ScrollArea::vertical()
                    .id_salt("history_channels_scroll")
                    .show(ui, |ui| {
                        if by_channel.is_empty() {
                            ui.label(
                                RichText::new("No chat history found.")
                                    .color(theme.text_secondary),
                            );
                        }
                        for (ch_id, list) in &by_channel {
                            let selected =
                                state.selected_channel.as_deref() == Some(ch_id.as_str());
                            let label = format!("{} ({})", format_channel(ch_id), list.len());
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
                            let btn = egui::Button::new(RichText::new(label).color(fg))
                                .fill(fill)
                                .corner_radius(CornerRadius::same(8))
                                .min_size(egui::Vec2::new(ui.available_width(), 28.0));
                            if ui.add(btn).clicked() {
                                messages.push(AppMessage::SelectChannel(ch_id.clone()));
                            }
                        }
                    });
            });

        ui.add_space(10.0);

        theme.card_frame().show(ui, |ui| {
            ui.set_width((ui.available_width() - 8.0).max(200.0));
            ui.set_height((total_h - 28.0).max(200.0));
            ui.horizontal(|ui| {
                let heading = state
                    .selected_channel
                    .as_deref()
                    .map(format_channel)
                    .unwrap_or_else(|| "Select a channel".to_string());
                ui.label(
                    RichText::new(heading)
                        .font(FontId::proportional(14.0))
                        .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        TextEdit::singleline(&mut state.history_search)
                            .hint_text("Search messages...")
                            .desired_width(220.0),
                    );
                });
            });
            ui.add_space(8.0);

            ScrollArea::vertical()
                .id_salt("history_feed_scroll")
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if let Some(sel) = &state.selected_channel {
                        if let Some(rows) = by_channel.get(sel) {
                            let needle = state.history_search.trim().to_ascii_lowercase();
                            for (idx, row) in rows.iter().enumerate() {
                                if !needle.is_empty()
                                    && !row.content.to_ascii_lowercase().contains(&needle)
                                {
                                    continue;
                                }
                                let bg = if idx % 2 == 0 {
                                    theme.bg_subtle
                                } else {
                                    theme.zebra_row
                                };
                                Frame::new()
                                    .fill(bg)
                                    .stroke(Stroke::new(1.0_f32, theme.border))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.set_width((ui.available_width() - 8.0).max(120.0));
                                        ui.horizontal(|ui| {
                                            let is_bot = row.role == "assistant";
                                            let role_lbl =
                                                if is_bot { "Tahucchi" } else { "User" };
                                            let role_clr = if is_bot {
                                                theme.accent
                                            } else {
                                                theme.success
                                            };
                                            ui.label(
                                                RichText::new(role_lbl)
                                                    .strong()
                                                    .color(role_clr),
                                            );
                                            ui.label(
                                                RichText::new(format_ts(row.created_at))
                                                    .font(FontId::proportional(11.0))
                                                    .color(theme.text_secondary),
                                            );
                                        });
                                        ui.label(
                                            RichText::new(&row.content).color(theme.text_primary),
                                        );
                                    });
                                ui.add_space(4.0);
                            }
                        }
                    }
                });
        });
    });
}

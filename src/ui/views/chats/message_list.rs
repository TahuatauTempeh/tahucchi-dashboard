// scrollable chat message bubbles for user, tahucchi, and system notices

use crate::app::state::{AppState, ChatUiRole};
use crate::ui::components::badgePill;
use crate::ui::format::formatTimestamp;
use crate::ui::theme::ThemePalette;
use crate::ui::views::chats::bot_avatar::drawBotAvatar;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, ScrollArea,
    Stroke, Ui, Vec2,
};

// fn renderMessageStream(ui, state, theme, stream_w, stream_h, max_bubble_w)
// └── renders persisted #chats rows and pending local turns in a scrollable bubble stream
pub(crate) fn renderMessageStream(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    stream_w: f32,
    stream_h: f32,
    max_bubble_w: f32,
) {
    ScrollArea::vertical()
        .id_salt("tahucchi_chats_scroll")
        .min_scrolled_height(stream_h)
        .max_height(stream_h)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            ui.set_width(stream_w);
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add_space(10.0);

            renderSystemBubble(
                ui,
                theme,
                "Synced with #chats · Say hi or try /help. Switch pages with the semi-circle on the left edge.",
            );

            let persisted: Vec<_> = state
                .snapshot
                .messages
                .iter()
                .filter(|row| row.channel_id == "chats" || row.channel_id == "terminal")
                .collect();
            let start = persisted.len().saturating_sub(40);
            for row in &persisted[start..] {
                let ts_str = formatTimestamp(row.created_at);
                if row.role == "assistant" {
                    renderBotBubble(
                        ui,
                        state,
                        theme,
                        max_bubble_w,
                        &row.content,
                        &ts_str,
                        &state.snapshot.mood,
                        "",
                    );
                } else {
                    renderUserBubble(
                        ui,
                        state,
                        theme,
                        stream_w,
                        max_bubble_w,
                        &row.content,
                        &ts_str,
                    );
                }
            }

            for entry in &state.chat_local_entries {
                match entry.role {
                    ChatUiRole::User => renderUserBubble(
                        ui,
                        state,
                        theme,
                        stream_w,
                        max_bubble_w,
                        &entry.content,
                        &entry.timestamp,
                    ),
                    ChatUiRole::Assistant => renderBotBubble(
                        ui,
                        state,
                        theme,
                        max_bubble_w,
                        &entry.content,
                        &entry.timestamp,
                        &entry.mood,
                        &entry.detail,
                    ),
                    ChatUiRole::System => renderSystemBubble(ui, theme, &entry.content),
                }
            }

            if state.chat_busy {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    drawBotAvatar(ui, state, theme, 26.0);
                    ui.label(
                        RichText::new("Tahucchi is typing...")
                            .font(FontId::proportional(11.5))
                            .italics()
                            .color(theme.text_secondary),
                    );
                });
                ui.add_space(8.0);
            }
            ui.add_space(6.0);
        });
}

// fn renderUserBubble(...)
// └── draws a right-aligned accent-filled user message bubble
fn renderUserBubble(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    stream_w: f32,
    max_w: f32,
    content: &str,
    timestamp: &str,
) {
    ui.allocate_ui_with_layout(
        Vec2::new(stream_w, 0.0),
        Layout::right_to_left(Align::TOP),
        |ui| {
            ui.add_space(18.0);
            ui.with_layout(Layout::top_down(Align::Max), |ui| {
                Frame::new()
                    .fill(theme.accent)
                    .corner_radius(CornerRadius {
                        nw: 14,
                        ne: 14,
                        sw: 14,
                        se: 4,
                    })
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_max_width(max_w);
                        ui.add(
                            egui::Label::new(
                                RichText::new(content)
                                    .font(FontId::proportional(12.0))
                                    .color(Color32::WHITE),
                            )
                            .wrap(),
                        );
                    });
                if state.config.chat_show_timestamps && !timestamp.is_empty() {
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(timestamp)
                            .font(FontId::proportional(9.5))
                            .color(theme.text_secondary),
                    );
                }
            });
        },
    );
    ui.add_space(8.0);
}

// fn renderBotBubble(...)
// └── draws a left-aligned tahucchi message bubble with pixelated avatar and optional metadata
#[allow(clippy::too_many_arguments)]
fn renderBotBubble(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    max_w: f32,
    content: &str,
    timestamp: &str,
    mood: &str,
    detail: &str,
) {
    ui.horizontal_top(|ui| {
        ui.add_space(12.0);
        drawBotAvatar(ui, state, theme, 30.0);
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Tahucchi")
                        .font(FontId::proportional(11.0))
                        .strong()
                        .color(theme.text_primary),
                );
                if state.config.chat_show_details && !mood.trim().is_empty() {
                    badgePill(ui, mood, theme.bg_subtle, theme.accent, theme.border);
                }
                if state.config.chat_show_timestamps && !timestamp.is_empty() {
                    ui.label(
                        RichText::new(timestamp)
                            .font(FontId::proportional(9.5))
                            .color(theme.text_secondary),
                    );
                }
                if state.config.chat_show_details && !detail.trim().is_empty() {
                    ui.label(
                        RichText::new(format!("· {detail}"))
                            .font(FontId::proportional(9.5))
                            .color(theme.text_secondary),
                    );
                }
            });
            ui.add_space(2.0);
            Frame::new()
                .fill(theme.bg_subtle)
                .stroke(Stroke::new(1.0_f32, theme.border))
                .corner_radius(CornerRadius {
                    nw: 14,
                    ne: 14,
                    sw: 4,
                    se: 14,
                })
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_max_width(max_w);
                    ui.add(
                        egui::Label::new(
                            RichText::new(content)
                                .font(FontId::proportional(12.0))
                                .color(theme.text_primary),
                        )
                        .wrap(),
                    );
                });
        });
    });
    ui.add_space(8.0);
}

// fn renderSystemBubble(ui, theme, text)
// └── renders a centered muted system notice card inside the chat stream
fn renderSystemBubble(ui: &mut Ui, theme: &ThemePalette, text: &str) {
    ui.vertical_centered(|ui| {
        Frame::new()
            .fill(theme.btn_sec_bg)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() * 0.88).max(200.0));
                ui.add(
                    egui::Label::new(
                        RichText::new(text)
                            .font(FontId::proportional(11.0))
                            .color(theme.text_secondary),
                    )
                    .wrap(),
                );
            });
    });
    ui.add_space(8.0);
}

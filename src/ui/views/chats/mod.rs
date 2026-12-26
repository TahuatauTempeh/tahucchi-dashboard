// direct social-style chats tab with flush header, message stream, sync icon, and composer

mod bot_avatar;
mod details_popup;
mod message_list;

pub(crate) use bot_avatar::{ensurePixelatedBotAvatar, pixelateRgbaNearest};

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::ui::components::{badgePill, primaryPillBtn, secondaryPillBtn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect, RichText,
    Stroke, TextEdit, Ui, Vec2,
};

// fn render(ui, state, theme, messages)
// └── renders the direct chats card and optional centered details popup modal
pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ensurePixelatedBotAvatar(ui.ctx(), state);

    let card_width = ui.available_width().max(280.0);
    let card_height = ui.available_height().max(300.0);
    let backend_label = details_popup::activeBackendLabel(state);

    Frame::new()
        .fill(theme.bg_card)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(0))
        .show(ui, |ui| {
            ui.set_width(card_width);
            ui.set_height(card_height);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.vertical(|ui| {
                renderChatPanel(ui, state, theme, card_width, messages);
            });
        });

    if state.chat_rail_open {
        details_popup::renderDetailsPopup(ui.ctx(), state, theme, &backend_label, messages);
    }
}

// fn renderChatPanel(ui, state, theme, card_w, messages)
// └── lays out header bar, dividers, scrollable bubble stream, and bottom prompt composer
fn renderChatPanel(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    card_w: f32,
    messages: &mut Vec<AppMessage>,
) {
    let inner_w = (card_w - 24.0).max(220.0);

    Frame::new()
        .fill(theme.bg_subtle)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius {
            nw: 11,
            ne: 11,
            sw: 0,
            se: 0,
        })
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let details_response = if state.chat_rail_open {
                    primaryPillBtn(ui, theme, "Details", true)
                } else {
                    secondaryPillBtn(ui, theme, "Details", true)
                };
                if details_response
                    .on_hover_text("Open chat details, quick commands & preferences")
                    .clicked()
                {
                    messages.push(AppMessage::ToggleChatRail);
                }
                ui.label(
                    RichText::new("Tahucchi Chats")
                        .font(FontId::proportional(13.5))
                        .strong()
                        .color(theme.text_primary),
                );
                badgePill(ui, "#chats", theme.bg_card, theme.accent, theme.border);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    drawPixelSyncIcon(ui, theme, state.snapshot.connected);
                });
            });
        });

    let (top_divider, _) = ui.allocate_exact_size(Vec2::new(card_w, 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(top_divider, CornerRadius::ZERO, theme.border);

    let stream_h = (ui.available_height() - 63.0).max(160.0);
    let max_bubble_w = (card_w * 0.68).max(200.0);
    message_list::renderMessageStream(ui, state, theme, card_w, stream_h, max_bubble_w);

    let (bottom_divider, _) = ui.allocate_exact_size(Vec2::new(card_w, 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(bottom_divider, CornerRadius::ZERO, theme.border);

    Frame::new()
        .fill(theme.bg_subtle)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius {
            nw: 0,
            ne: 0,
            sw: 11,
            se: 11,
        })
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(
                    RichText::new("Enter to send  •  Up / Down history  •  /help for commands")
                        .font(FontId::proportional(10.0))
                        .color(theme.text_secondary),
                );
                ui.horizontal(|ui| {
                    let input_w = (inner_w - 78.0).max(160.0);
                    let response = ui.add_enabled(
                        !state.chat_busy,
                        TextEdit::singleline(&mut state.chat_input)
                            .hint_text("Message Tahucchi or type /command...")
                            .desired_width(input_w),
                    );

                    if response.has_focus() {
                        if ui.input(|input| input.key_pressed(egui::Key::ArrowUp))
                            && state.chat_history_idx > 0
                        {
                            state.chat_history_idx -= 1;
                            if let Some(prev) = state.chat_history_nav.get(state.chat_history_idx) {
                                state.chat_input = prev.clone();
                            }
                        } else if ui.input(|input| input.key_pressed(egui::Key::ArrowDown)) {
                            if state.chat_history_idx + 1 < state.chat_history_nav.len() {
                                state.chat_history_idx += 1;
                                if let Some(next) =
                                    state.chat_history_nav.get(state.chat_history_idx)
                                {
                                    state.chat_input = next.clone();
                                }
                            } else {
                                state.chat_history_idx = state.chat_history_nav.len();
                                state.chat_input.clear();
                            }
                        }
                    }

                    let pressed_enter =
                        response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                    let clicked_send = primaryPillBtn(
                        ui,
                        theme,
                        "Send",
                        !state.chat_busy && !state.chat_input.trim().is_empty(),
                    )
                    .clicked();

                    if (pressed_enter || clicked_send) && !state.chat_input.trim().is_empty() {
                        let text = std::mem::take(&mut state.chat_input);
                        messages.push(AppMessage::SendChatMessage(text));
                        response.request_focus();
                    }
                });
            });
        });
}

// fn drawPixelSyncIcon(ui, theme, connected)
// └── paints a crisp 12x9 pixelated cloud icon showing database connection status
fn drawPixelSyncIcon(ui: &mut Ui, theme: &ThemePalette, connected: bool) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(28.0, 24.0), egui::Sense::hover());
    let px = 2.0_f32;
    let ox = rect.center().x - 6.0 * px;
    let oy = rect.center().y - 4.5 * px;

    let sprite: [&str; 9] = if connected {
        [
            "....OOOO....",
            "...OHHHHO...",
            "..OCCCCCCO..",
            ".OCCCCCCWCO.",
            "OCCCCWCCWCCO",
            "OCCWCWWCCCOO",
            "OCCCWWCCCCCO",
            ".OOOOOOOOOO.",
            "............",
        ]
    } else {
        [
            "X...OOOO....",
            ".X.OOOOOO...",
            "..XCCCCCC...",
            ".OCXCCCCCO..",
            "OCCCXCCCCCO.",
            "OCCCCXCCCCO.",
            "OCCCCCXCCCO.",
            ".OOOOOOXOO..",
            "........X...",
        ]
    };

    let outline = if theme.is_dark {
        Color32::from_rgb(0x18, 0x18, 0x1E)
    } else {
        theme.text_primary
    };
    let cloud_fill = if connected {
        theme.success
    } else {
        theme.text_secondary
    };
    let highlight = Color32::from_rgba_unmultiplied(255, 255, 255, 195);

    for (ry, row) in sprite.iter().enumerate() {
        for (cx, ch) in row.chars().enumerate() {
            let color = match ch {
                'O' => outline,
                'C' => cloud_fill,
                'H' => highlight,
                'W' => Color32::WHITE,
                'X' => theme.danger,
                _ => continue,
            };
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(ox + cx as f32 * px, oy + ry as f32 * px),
                    Vec2::splat(px),
                ),
                CornerRadius::ZERO,
                color,
            );
        }
    }

    let tip = if connected {
        "Connected — Synced to Supabase"
    } else {
        "Disconnected — Local session only"
    };
    response.on_hover_text(tip);
}

#[cfg(test)]
mod tests {
    use super::pixelateRgbaNearest;

    #[test]
    fn pixelate_rgba_nearest_produces_expected_grid() {
        let mut src = vec![0_u8; 4 * 4 * 4];
        src[0..4].copy_from_slice(&[200, 100, 50, 255]);
        let out = pixelateRgbaNearest(&src, 4, 4, 2);
        assert_eq!(out.len(), 2 * 2 * 4);
        assert_eq!(&out[0..4], &[200, 100, 50, 255]);
    }
}

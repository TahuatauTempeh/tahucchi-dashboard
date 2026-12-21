// --- FILE PURPOSE ---
// Direct social-style Chats view for talking to Tahucchi from inside the dashboard.
// Renders left-aligned bot bubbles (pixelated Discord avatar), right-aligned user bubbles,
// a pixelated cloud sync icon, a centered Details popup modal, and the bottom prompt composer.

use crate::app::message::AppMessage;
use crate::app::state::{AppState, ChatUiRole};
use crate::services::config_service::find_env_value;
use crate::ui::components::{badge_pill, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::format_ts;
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect,
    RichText, ScrollArea, Stroke, StrokeKind, TextEdit, TextureOptions, Ui, Vec2,
};

const QUICK_COMMANDS: &[&str] = &["/mood", "/memory", "/persona", "/stats", "/help"];
const BOT_AVATAR_PIXEL_RES: usize = 24;

// --- CHATS VIEW (DIRECT CHATBOT CONVERSATION WITH TAHUCCHI) ---
pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ensure_pixelated_bot_avatar(ui.ctx(), state);

    let card_w = ui.available_width().max(280.0);
    let card_h = ui.available_height().max(300.0);
    let backend_label = active_backend_label(state);

    Frame::new()
        .fill(theme.bg_card)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(0))
        .show(ui, |ui| {
            ui.set_width(card_w);
            ui.set_height(card_h);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.vertical(|ui| {
                render_chat_panel(ui, state, theme, card_w, messages);
            });
        });

    if state.chat_rail_open {
        render_details_popup(ui.ctx(), state, theme, &backend_label, messages);
    }
}

fn render_details_popup(
    ctx: &egui::Context,
    state: &AppState,
    theme: &ThemePalette,
    backend_label: &str,
    messages: &mut Vec<AppMessage>,
) {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        messages.push(AppMessage::ToggleChatRail);
        return;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("chat_details_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            let scrim_col = Color32::from_rgba_unmultiplied(
                theme.text_primary.r(),
                theme.text_primary.g(),
                theme.text_primary.b(),
                if theme.is_dark { 130 } else { 64 },
            );
            ui.painter().rect_filled(rect, CornerRadius::ZERO, scrim_col);
            if resp.clicked() {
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
                // Card 1: Tahucchi status card
                Frame::new()
                    .fill(theme.bg_card)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width((ui.available_width() - 2.0).max(200.0));
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                draw_bot_avatar(ui, state, theme, 44.0);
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
                            badge_pill(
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

                // Card 2: Quick slash commands (no /clear since everything persists to Supabase)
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
                                for cmd in QUICK_COMMANDS {
                                    if secondary_pill_btn(ui, theme, cmd, !state.chat_busy).clicked()
                                    {
                                        messages.push(AppMessage::SendChatMessage(
                                            (*cmd).to_string(),
                                        ));
                                        messages.push(AppMessage::ToggleChatRail);
                                    }
                                }
                            });
                        });
                    });

                ui.add_space(10.0);

                // Card 3: Compact read-only pointer to Settings options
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
                            let details_lbl = if state.config.chat_show_details {
                                "Details: Shown"
                            } else {
                                "Details: Hidden"
                            };
                            let ts_lbl = if state.config.chat_show_timestamps {
                                "Timestamps: On"
                            } else {
                                "Timestamps: Off"
                            };
                            ui.label(
                                RichText::new(format!("{details_lbl}  •  {ts_lbl}"))
                                    .font(FontId::proportional(11.0))
                                    .color(theme.text_secondary),
                            );
                            ui.add_space(8.0);
                            if secondary_pill_btn(ui, theme, "Open Chat Settings", true).clicked() {
                                messages.push(AppMessage::OpenSettingsSection(
                                    "chats".to_string(),
                                ));
                            }
                        });
                    });

                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_pill_btn(ui, theme, "Close", true).clicked() {
                        messages.push(AppMessage::ToggleChatRail);
                    }
                });
            });
        });
}

fn render_chat_panel(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    card_w: f32,
    messages: &mut Vec<AppMessage>,
) {
    let inner_w = (card_w - 24.0).max(220.0);
    // 1. Flush header bar (outer card owns the border; 1px divider separates stream)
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
                let details_resp = if state.chat_rail_open {
                    primary_pill_btn(ui, theme, "Details", true)
                } else {
                    secondary_pill_btn(ui, theme, "Details", true)
                };
                if details_resp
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
                badge_pill(
                    ui,
                    "#chats",
                    theme.bg_card,
                    theme.accent,
                    theme.border,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    draw_pixel_sync_icon(ui, theme, state.snapshot.connected);
                });
            });
        });

    let (top_div, _) = ui.allocate_exact_size(Vec2::new(card_w, 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(top_div, CornerRadius::ZERO, theme.border);

    // 2. Scrollable chatbot bubble stream filling exact height between header & composer dividers
    let stream_w = card_w;
    let stream_h = (ui.available_height() - 63.0).max(160.0);
    let max_bubble_w = (card_w * 0.68).max(200.0);
    ScrollArea::vertical()
        .id_salt("tahucchi_chats_scroll")
        .min_scrolled_height(stream_h)
        .max_height(stream_h)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            ui.set_width(stream_w);
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add_space(10.0);

            // Welcome system banner
            render_system_bubble(
                ui,
                theme,
                "Synced with #chats · Say hi or try /help. Switch pages with the semi-circle on the left edge.",
            );

            // Persisted #chats / #terminal history rows from DB
            let persisted: Vec<_> = state
                .snapshot
                .messages
                .iter()
                .filter(|m| m.channel_id == "chats" || m.channel_id == "terminal")
                .collect();
            let start = persisted.len().saturating_sub(40);
            for row in &persisted[start..] {
                let ts_str = format_ts(row.created_at);
                if row.role == "assistant" {
                    render_bot_bubble(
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
                    render_user_bubble(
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

            // Current session entries (including slash-command outputs & immediate pending turns)
            for entry in &state.chat_local_entries {
                match entry.role {
                    ChatUiRole::User => render_user_bubble(
                        ui,
                        state,
                        theme,
                        stream_w,
                        max_bubble_w,
                        &entry.content,
                        &entry.timestamp,
                    ),
                    ChatUiRole::Assistant => render_bot_bubble(
                        ui,
                        state,
                        theme,
                        max_bubble_w,
                        &entry.content,
                        &entry.timestamp,
                        &entry.mood,
                        &entry.detail,
                    ),
                    ChatUiRole::System => render_system_bubble(ui, theme, &entry.content),
                }
            }

            if state.chat_busy {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    draw_bot_avatar(ui, state, theme, 26.0);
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

    let (bot_div, _) = ui.allocate_exact_size(Vec2::new(card_w, 1.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(bot_div, CornerRadius::ZERO, theme.border);

    // 3. Flush bottom composer (outer card owns the border; Send aligns with right padding)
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
                    let resp = ui.add_enabled(
                        !state.chat_busy,
                        TextEdit::singleline(&mut state.chat_input)
                            .hint_text("Message Tahucchi or type /command...")
                            .desired_width(input_w),
                    );

                    // History recall with Up / Down keys
                    if resp.has_focus() {
                        if ui.input(|i| i.key_pressed(egui::Key::ArrowUp))
                            && state.chat_history_idx > 0
                        {
                            state.chat_history_idx -= 1;
                            if let Some(prev) = state.chat_history_nav.get(state.chat_history_idx) {
                                state.chat_input = prev.clone();
                            }
                        } else if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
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
                        resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let clicked_send = primary_pill_btn(
                        ui,
                        theme,
                        "Send",
                        !state.chat_busy && !state.chat_input.trim().is_empty(),
                    )
                    .clicked();

                    if (pressed_enter || clicked_send) && !state.chat_input.trim().is_empty() {
                        let text = std::mem::take(&mut state.chat_input);
                        messages.push(AppMessage::SendChatMessage(text));
                        resp.request_focus();
                    }
                });
            });
        });
}

fn render_user_bubble(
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

#[allow(clippy::too_many_arguments)]
fn render_bot_bubble(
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
        draw_bot_avatar(ui, state, theme, 30.0);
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
                    badge_pill(ui, mood, theme.bg_subtle, theme.accent, theme.border);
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

/// Crisp `12×9` pixel-art cloud connection indicator (replaces "Synced to Supabase" text).
fn draw_pixel_sync_icon(ui: &mut Ui, theme: &ThemePalette, connected: bool) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(28.0, 24.0), egui::Sense::hover());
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
    resp.on_hover_text(tip);
}

fn render_system_bubble(ui: &mut Ui, theme: &ThemePalette, text: &str) {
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

fn active_backend_label(state: &AppState) -> String {
    if state.config.chat_mode == "local" {
        let model = find_env_value(&state.env_lines, "OLLAMA_MODEL")
            .unwrap_or_else(|| "qwen2.5:3b".to_string());
        format!("Local · {model}")
    } else if find_env_value(&state.env_lines, "GROQ_API_KEY").is_some() {
        let model = find_env_value(&state.env_lines, "GROQ_MODEL")
            .unwrap_or_else(|| "openai/gpt-oss-120b".to_string());
        format!("Groq · {model}")
    } else if find_env_value(&state.env_lines, "OPENROUTER_API_KEY").is_some() {
        let model = find_env_value(&state.env_lines, "OPENROUTER_MODEL")
            .unwrap_or_else(|| "openrouter/free".to_string());
        format!("OpenRouter · {model}")
    } else {
        "No API key set".to_string()
    }
}

/// Downsamples Tahucchi's Discord avatar via nearest-neighbor to a crisp pixelated `24×24` texture.
pub(crate) fn ensure_pixelated_bot_avatar(ctx: &egui::Context, state: &mut AppState) {
    if state.bot_avatar_texture.is_some() {
        return;
    }
    let Some(ref bot_meta) = state.snapshot.bot_profile else {
        return;
    };
    let Some((src_w, src_h, ref src_rgba)) = bot_meta.avatar_rgba else {
        return;
    };
    if src_w == 0 || src_h == 0 || src_rgba.len() < src_w * src_h * 4 {
        return;
    }

    let pix = pixelate_rgba_nearest(src_rgba, src_w, src_h, BOT_AVATAR_PIXEL_RES);
    let img = ColorImage::from_rgba_unmultiplied([BOT_AVATAR_PIXEL_RES, BOT_AVATAR_PIXEL_RES], &pix);
    state.bot_avatar_texture = Some(ctx.load_texture(
        "tahucchi_bot_discord_avatar_px",
        img,
        TextureOptions::NEAREST,
    ));
}

pub(crate) fn pixelate_rgba_nearest(
    src_rgba: &[u8],
    src_w: usize,
    src_h: usize,
    target: usize,
) -> Vec<u8> {
    let mut out = vec![0u8; target * target * 4];
    for y in 0..target {
        let sy = (y * src_h) / target;
        for x in 0..target {
            let sx = (x * src_w) / target;
            let si = (sy * src_w + sx) * 4;
            let di = (y * target + x) * 4;
            out[di..di + 4].copy_from_slice(&src_rgba[si..si + 4]);
        }
    }
    out
}

fn draw_bot_avatar(ui: &mut Ui, state: &AppState, theme: &ThemePalette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), theme.bg_card);
    if let Some(ref tex) = state.bot_avatar_texture {
        let inner = rect.shrink(2.0);
        ui.painter().image(
            tex.id(),
            inner,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        // Fallback crisp pixel mini-portrait until Discord @me avatar finishes loading
        let cell = (size - 4.0) / 8.0;
        let ox = rect.left() + 2.0;
        let oy = rect.top() + 2.0;
        let hair = Color32::from_rgb(0x4F, 0x43, 0x4A);
        let skin = Color32::from_rgb(0xF2, 0xCF, 0xD1);
        let eye = Color32::from_rgb(0x6B, 0x77, 0x9B);
        let paint_cell = |cx: usize, cy: usize, col: Color32| {
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(ox + cx as f32 * cell, oy + cy as f32 * cell),
                    Vec2::splat(cell),
                ),
                CornerRadius::ZERO,
                col,
            );
        };
        for cx in 1..7 {
            paint_cell(cx, 1, hair);
            paint_cell(cx, 2, hair);
        }
        for cx in 1..7 {
            for cy in 3..7 {
                paint_cell(cx, cy, skin);
            }
        }
        paint_cell(2, 4, eye);
        paint_cell(5, 4, eye);
        paint_cell(3, 6, Color32::from_rgb(0x5E, 0x3E, 0x3C));
        paint_cell(4, 6, Color32::from_rgb(0x5E, 0x3E, 0x3C));
    }
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.5_f32, theme.accent),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::pixelate_rgba_nearest;

    #[test]
    fn pixelate_rgba_nearest_produces_expected_grid() {
        let mut src = vec![0u8; 4 * 4 * 4];
        src[0..4].copy_from_slice(&[200, 100, 50, 255]);
        let out = pixelate_rgba_nearest(&src, 4, 4, 2);
        assert_eq!(out.len(), 2 * 2 * 4);
        assert_eq!(&out[0..4], &[200, 100, 50, 255]);
    }
}

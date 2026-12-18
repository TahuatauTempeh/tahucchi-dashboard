use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::domain::LogLevel;
use crate::services::process_service::BotRunner;
use crate::ui::components::{badge_pill, draw_kpi_card, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::{format_channel, format_num, format_ts};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, CornerRadius, FontId, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui,
};

const QUICK_MOODS: &[&str] = &["chill", "sleepy", "playful", "annoyed", "sad", "warm"];

pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    runner: &BotRunner,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let today_tokens: i64 = state.snapshot.today_usage.iter().map(|u| u.total_tokens).sum();
    let today_reqs: i64 = state.snapshot.today_usage.iter().map(|u| u.requests).sum();
    let grudges_count = state.snapshot.profiles.iter().filter(|p| p.is_offended).count();

    // 1. Top 4 KPI Cards
    ui.columns(4, |cols| {
        draw_kpi_card(
            &mut cols[0],
            theme,
            "CURRENT MOOD",
            if state.snapshot.mood.is_empty() {
                "—".to_string()
            } else {
                state.snapshot.mood.clone()
            },
            "Synced across Wispbyte & Mac",
            theme.accent,
        );
        draw_kpi_card(
            &mut cols[1],
            theme,
            "TODAY'S TOKENS",
            format_num(today_tokens),
            &format!("{} API requests today", format_num(today_reqs)),
            theme.success,
        );
        draw_kpi_card(
            &mut cols[2],
            theme,
            "SAVED MESSAGES",
            format_num(state.snapshot.total_messages_count),
            "Across Discord & Minecraft",
            theme.text_primary,
        );
        draw_kpi_card(
            &mut cols[3],
            theme,
            "TRACKED USERS",
            state.snapshot.profiles.len().to_string(),
            &format!("{grudges_count} active grudge(s)"),
            if grudges_count > 0 {
                theme.warning
            } else {
                theme.text_primary
            },
        );
    });

    ui.add_space(12.0);

    // 2. Full-height 2-column Workspace (Left 60% Activity/Console | Right 40% Quick Controls)
    let avail_w = ui.available_width().max(520.0);
    let avail_h = ui.available_height().max(260.0);
    let gap = 12.0_f32;
    let left_w = ((avail_w - gap) * 0.60).max(280.0);
    let right_w = (avail_w - left_w - gap).max(220.0);

    ui.horizontal_top(|ui| {
        // Left Column: Live Activity / Console Switcher
        ui.allocate_ui_with_layout(
            egui::Vec2::new(left_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(160.0));
                    ui.set_height((avail_h - 28.0).max(200.0));
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            let cloud_active = !state.overview_console_mode;
                            if (if cloud_active {
                                primary_pill_btn(ui, theme, "Cloud / DB Activity", true)
                            } else {
                                secondary_pill_btn(ui, theme, "Cloud / DB Activity", true)
                            })
                            .clicked()
                            {
                                messages.push(AppMessage::SetOverviewLogMode(false));
                            }

                            if (if state.overview_console_mode {
                                primary_pill_btn(ui, theme, "Local Console", true)
                            } else {
                                secondary_pill_btn(ui, theme, "Local Console", true)
                            })
                            .clicked()
                            {
                                messages.push(AppMessage::SetOverviewLogMode(true));
                            }

                            if state.overview_console_mode {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if secondary_pill_btn(ui, theme, "Clear", true).clicked() {
                                        messages.push(AppMessage::ClearLogs);
                                    }
                                    ui.checkbox(&mut state.auto_scroll_logs, "Auto-scroll");
                                });
                            }
                        });

                        ui.add_space(8.0);

                        Frame::new()
                            .fill(theme.input_bg)
                            .stroke(Stroke::new(1.0_f32, theme.border))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    let feed_h = ui.available_height().max(160.0);
                                    ScrollArea::vertical()
                                        .id_salt("overview_left_feed_scroll")
                                        .max_height(feed_h)
                                        .stick_to_bottom(if state.overview_console_mode {
                                            state.auto_scroll_logs
                                        } else {
                                            true
                                        })
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width().max(120.0));
                                            if state.overview_console_mode {
                                                render_local_console(ui, runner, theme);
                                            } else {
                                                render_cloud_activity(ui, state, theme);
                                            }
                                        });
                                });
                            });
                    });
                });
            },
        );

        ui.add_space(gap);

        // Right Column: Quick Controls (Mood, Grudges, Minecraft Worlds)
        ui.allocate_ui_with_layout(
            egui::Vec2::new(right_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(160.0));
                    ui.set_height((avail_h - 28.0).max(200.0));

                    ScrollArea::vertical()
                        .id_salt("overview_right_controls_scroll")
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().max(140.0));
                            ui.label(
                                RichText::new("Quick Mood Override")
                                    .font(FontId::proportional(13.5))
                                    .strong(),
                            );
                            ui.label(
                                RichText::new("Applies live to Wispbyte & local Mac")
                                    .font(FontId::proportional(11.5))
                                    .color(theme.text_secondary),
                            );
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                for mood in QUICK_MOODS {
                                    let active = state.snapshot.mood.eq_ignore_ascii_case(mood);
                                    let resp = if active {
                                        primary_pill_btn(
                                            ui,
                                            theme,
                                            mood,
                                            state.snapshot.connected,
                                        )
                                    } else {
                                        secondary_pill_btn(
                                            ui,
                                            theme,
                                            mood,
                                            state.snapshot.connected,
                                        )
                                    };
                                    if resp.clicked() {
                                        messages.push(AppMessage::SetMood((*mood).to_string()));
                                    }
                                }
                            });

                            ui.add_space(14.0);
                            ui.label(
                                RichText::new("Active Grudges")
                                    .font(FontId::proportional(13.5))
                                    .strong(),
                            );
                            ui.add_space(6.0);

                            let offended: Vec<_> = state
                                .snapshot
                                .profiles
                                .iter()
                                .filter(|p| p.is_offended)
                                .collect();

                            if offended.is_empty() {
                                badge_pill(
                                    ui,
                                    "No active grudges",
                                    theme.bg_subtle,
                                    theme.success,
                                    theme.border,
                                );
                            } else {
                                for prof in offended {
                                    theme.subtle_frame().show(ui, |ui| {
                                        ui.set_width((ui.available_width() - 4.0).max(120.0));
                                        ui.horizontal_top(|ui| {
                                            ui.vertical(|ui| {
                                                ui.set_max_width(
                                                    (ui.available_width() - 84.0).max(80.0),
                                                );
                                                ui.label(
                                                    RichText::new(&prof.display_name)
                                                        .strong()
                                                        .color(theme.warning),
                                                );
                                                if !prof.offended_reason.is_empty() {
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&prof.offended_reason)
                                                                .font(FontId::proportional(11.0))
                                                                .color(theme.text_secondary),
                                                        )
                                                        .wrap(),
                                                    );
                                                }
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if primary_pill_btn(
                                                        ui,
                                                        theme,
                                                        "Forgive",
                                                        state.snapshot.connected,
                                                    )
                                                    .clicked()
                                                    {
                                                        messages.push(AppMessage::ForgiveUser(
                                                            prof.user_id.clone(),
                                                        ));
                                                    }
                                                },
                                            );
                                        });
                                    });
                                    ui.add_space(4.0);
                                }
                            }

                            ui.add_space(14.0);
                            ui.label(
                                RichText::new("Recent Minecraft Worlds")
                                    .font(FontId::proportional(13.5))
                                    .strong(),
                            );
                            ui.add_space(6.0);
                            if state.snapshot.worlds.is_empty() {
                                ui.label(
                                    RichText::new("No Minecraft worlds recorded yet.")
                                        .font(FontId::proportional(11.5))
                                        .color(theme.text_secondary),
                                );
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    for world in state.snapshot.worlds.iter().take(5) {
                                        badge_pill(
                                            ui,
                                            &format!("{} ({})", world.world_name, world.host_type),
                                            theme.bg_subtle,
                                            theme.text_primary,
                                            theme.border,
                                        );
                                    }
                                });
                            }
                        });
                });
            },
        );
    });
}

fn render_cloud_activity(ui: &mut Ui, state: &AppState, theme: &ThemePalette) {
    if state.snapshot.messages.is_empty() {
        ui.label(
            RichText::new(
                "No recent messages in Supabase/SQLite yet. Once connected, Wispbyte & Discord chats appear here live.",
            )
            .color(theme.text_secondary),
        );
        return;
    }

    for (idx, row) in state.snapshot.messages.iter().rev().take(25).rev().enumerate() {
        let is_bot = row.role == "assistant";
        let bg = if idx % 2 == 0 {
            theme.bg_subtle
        } else {
            theme.zebra_row
        };
        Frame::new()
            .fill(bg)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - 4.0).max(100.0));
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(if is_bot { "Tahucchi" } else { "User" })
                                .strong()
                                .color(if is_bot { theme.accent } else { theme.success }),
                        );
                        ui.label(
                            RichText::new(format_channel(&row.channel_id))
                                .font(FontId::proportional(11.0))
                                .color(theme.text_secondary),
                        );
                        ui.label(
                            RichText::new(format_ts(row.created_at))
                                .font(FontId::proportional(11.0))
                                .color(theme.text_secondary),
                        );
                    });
                    ui.add(
                        egui::Label::new(RichText::new(&row.content).color(theme.text_primary))
                            .wrap(),
                    );
                });
            });
        ui.add_space(4.0);
    }
}

fn render_local_console(ui: &mut Ui, runner: &BotRunner, theme: &ThemePalette) {
    if let Ok(guard) = runner.logs.lock() {
        if guard.is_empty() {
            ui.label(
                RichText::new(
                    "No local output yet. Click 'Start Local Bot' above to run on Mac (stop Wispbyte first!).",
                )
                .color(theme.text_secondary),
            );
            return;
        }
        for line in guard.iter() {
            let color = match line.level {
                LogLevel::Error => theme.danger,
                LogLevel::Voice => theme.accent,
                LogLevel::Mc => theme.success,
                LogLevel::Info => theme.text_primary,
            };
            ui.horizontal_top(|ui| {
                ui.label(
                    RichText::new(format!("[{}]", line.timestamp))
                        .monospace()
                        .color(theme.text_secondary),
                );
                ui.add(egui::Label::new(RichText::new(&line.text).monospace().color(color)).wrap());
            });
        }
    }
}

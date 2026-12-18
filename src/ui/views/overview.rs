use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::domain::LogLevel;
use crate::services::process_service::BotRunner;
use crate::ui::components::{badge_pill, draw_kpi_card, secondary_pill_btn};
use crate::ui::format::format_num;
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    Align, CornerRadius, FontId, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui,
};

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
            "Live in bot_state",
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

    if !state.snapshot.worlds.is_empty() {
        theme.card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Recent Minecraft Worlds:")
                        .strong()
                        .color(theme.text_secondary),
                );
                for world in state.snapshot.worlds.iter().take(4) {
                    badge_pill(
                        ui,
                        &format!("{} ({})", world.world_name, world.host_type),
                        theme.bg_subtle,
                        theme.text_primary,
                        theme.border,
                    );
                }
            });
        });
        ui.add_space(12.0);
    }

    theme.card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Live Local Bot Console")
                    .font(FontId::proportional(14.0))
                    .strong(),
            );
            ui.label(
                RichText::new("Click 'Start Bot' above (remember to stop Wispbyte first!)")
                    .font(FontId::proportional(12.0))
                    .color(theme.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if secondary_pill_btn(ui, theme, "Clear", true).clicked() {
                    messages.push(AppMessage::ClearLogs);
                }
                ui.checkbox(&mut state.auto_scroll_logs, "Auto-scroll");
            });
        });
        ui.add_space(8.0);

        Frame::new()
            .fill(theme.input_bg)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                let avail = ui.available_height().max(180.0);
                ScrollArea::vertical()
                    .id_salt("overview_console_scroll")
                    .max_height(avail)
                    .stick_to_bottom(state.auto_scroll_logs)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        if let Ok(guard) = runner.logs.lock() {
                            if guard.is_empty() {
                                ui.label(
                                    RichText::new(
                                        "No local output yet. Bot logs stream here live when started.",
                                    )
                                    .color(theme.text_secondary),
                                );
                            } else {
                                for line in guard.iter() {
                                    let color = match line.level {
                                        LogLevel::Error => theme.danger,
                                        LogLevel::Voice => theme.accent,
                                        LogLevel::Mc => theme.success,
                                        LogLevel::Info => theme.text_primary,
                                    };
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!("[{}]", line.timestamp))
                                                .monospace()
                                                .color(theme.text_secondary),
                                        );
                                        ui.label(
                                            RichText::new(&line.text)
                                                .monospace()
                                                .color(color),
                                        );
                                    });
                                }
                            }
                        }
                    });
            });
    });
}

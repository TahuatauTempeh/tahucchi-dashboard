// token usage analytics tab with quota progress, time-range chart, and model breakdown

mod usage_buckets;
mod usage_chart;

use crate::app::message::AppMessage;
use crate::app::state::{AppState, UsageRange};
use crate::services::database::nowEpoch;
use crate::ui::components::{drawKpiCard, primaryPillBtn, secondaryPillBtn};
use crate::ui::format::formatNumber;
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Align, CornerRadius, FontId, Layout, RichText, ScrollArea, TextEdit, Ui};

// fn render(ui, state, theme, messages)
// └── displays kpi cards, daily quota progress bar, range chart, and per-model table
pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ScrollArea::vertical()
        .id_salt("usage_page_scroll")
        .show(ui, |ui| {
            ui.set_width(ui.available_width().max(260.0));

            let today_total: i64 = state
                .snapshot
                .today_usage
                .iter()
                .map(|usage| usage.total_tokens)
                .sum();
            let today_requests: i64 = state
                .snapshot
                .today_usage
                .iter()
                .map(|usage| usage.requests)
                .sum();
            let today_429s: i64 = state
                .snapshot
                .today_usage
                .iter()
                .map(|usage| usage.rate_limits)
                .sum();
            let week_total: i64 = state
                .snapshot
                .week_usage
                .iter()
                .map(|usage| usage.total_tokens)
                .sum();
            let budget = state.config.daily_token_budget.max(1);
            let percent = (today_total as f32 / budget as f32).clamp(0.0, 1.0);

            ui.columns(3, |cols| {
                drawKpiCard(
                    &mut cols[0],
                    theme,
                    "TODAY TOKENS",
                    formatNumber(today_total),
                    &format!("Target: {} / day", formatNumber(budget)),
                    theme.accent,
                );
                drawKpiCard(
                    &mut cols[1],
                    theme,
                    "TODAY REQUESTS / 429s",
                    format!("{} / {}", formatNumber(today_requests), formatNumber(today_429s)),
                    "Requests vs rate-limit hits",
                    if today_429s > 0 {
                        theme.warning
                    } else {
                        theme.success
                    },
                );
                drawKpiCard(
                    &mut cols[2],
                    theme,
                    "7-DAY TOKENS",
                    formatNumber(week_total),
                    "Across Groq / OpenRouter / Ollama",
                    theme.text_primary,
                );
            });

            ui.add_space(12.0);

            theme.cardFrame().show(ui, |ui| {
                ui.set_width((ui.available_width() - 4.0).max(200.0));
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Daily Free Quota Progress")
                            .font(FontId::proportional(13.5))
                            .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{:.1}% ({} / {})",
                                percent * 100.0,
                                formatNumber(today_total),
                                formatNumber(budget)
                            ))
                            .color(theme.text_secondary),
                        );
                    });
                });
                ui.add_space(6.0);
                let progress_bar = egui::ProgressBar::new(percent)
                    .fill(if percent > 0.85 {
                        theme.danger
                    } else if percent > 0.6 {
                        theme.warning
                    } else {
                        theme.accent
                    })
                    .corner_radius(CornerRadius::same(6));
                ui.add(progress_bar);
            });

            ui.add_space(12.0);

            theme.cardFrame().show(ui, |ui| {
                ui.set_width((ui.available_width() - 4.0).max(200.0));
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Token Usage Over Time")
                            .font(FontId::proportional(14.0))
                            .strong(),
                    );
                    ui.add_space(8.0);

                    let presets = [
                        (UsageRange::Hours24, "24h"),
                        (UsageRange::Days7, "7d"),
                        (UsageRange::Days14, "14d"),
                        (UsageRange::Days30, "30d"),
                    ];
                    for (range, label) in presets {
                        let active = state.usage_range == range;
                        let response = if active {
                            primaryPillBtn(ui, theme, label, true)
                        } else {
                            secondaryPillBtn(ui, theme, label, true)
                        };
                        if response.clicked() {
                            messages.push(AppMessage::SetUsageRange(range));
                        }
                    }

                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Custom (days):")
                            .font(FontId::proportional(11.5))
                            .color(theme.text_secondary),
                    );
                    ui.add(
                        TextEdit::singleline(&mut state.usage_custom_days_input)
                            .desired_width(44.0),
                    );
                    let parsed_days = state
                        .usage_custom_days_input
                        .trim()
                        .parse::<u32>()
                        .ok()
                        .map(|days| days.clamp(1, 90));
                    let custom_active = matches!(state.usage_range, UsageRange::CustomDays(_));
                    let apply_response = if custom_active {
                        primaryPillBtn(ui, theme, "Apply", parsed_days.is_some())
                    } else {
                        secondaryPillBtn(ui, theme, "Apply", parsed_days.is_some())
                    };
                    if apply_response.clicked() {
                        if let Some(days) = parsed_days {
                            messages.push(AppMessage::SetUsageRange(UsageRange::CustomDays(days)));
                        }
                    }
                });

                ui.add_space(10.0);
                let buckets = usage_buckets::bucketUsageHistory(
                    &state.snapshot.usage_history,
                    state.usage_range,
                    nowEpoch(),
                );
                usage_chart::drawUsageChart(ui, theme, &buckets);
            });

            ui.add_space(12.0);

            theme.cardFrame().show(ui, |ui| {
                ui.set_width((ui.available_width() - 4.0).max(200.0));
                ui.label(
                    RichText::new("Per-Model Breakdown (Last 7 Days)")
                        .font(FontId::proportional(14.0))
                        .strong(),
                );
                ui.add_space(8.0);
                if state.snapshot.week_usage.is_empty() {
                    ui.label(
                        RichText::new(
                            "No usage logs recorded yet. Chat with Tahucchi after updating bot.py to see live per-model token counts here.",
                        )
                        .color(theme.text_secondary),
                    );
                } else {
                    egui::ScrollArea::horizontal()
                        .id_salt("usage_table_hscroll")
                        .show(ui, |ui| {
                            usage_chart::drawUsageTable(ui, theme, &state.snapshot.week_usage);
                        });
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::usage_buckets::bucketUsageHistory;
    use crate::app::state::UsageRange;
    use crate::domain::UsagePoint;

    #[test]
    fn buckets_usage_for_24h_and_7d() {
        let now = 1_700_000_000.0;
        let points = vec![
            UsagePoint {
                created_at: now - 100.0,
                total_tokens: 450,
                status_code: 200,
            },
            UsagePoint {
                created_at: now - 3700.0,
                total_tokens: 300,
                status_code: 429,
            },
        ];

        let h24 = bucketUsageHistory(&points, UsageRange::Hours24, now);
        assert_eq!(h24.len(), 24);
        assert_eq!(h24.iter().map(|bucket| bucket.tokens).sum::<i64>(), 750);
        assert_eq!(h24.iter().map(|bucket| bucket.rate_limits).sum::<i64>(), 1);

        let d7 = bucketUsageHistory(&points, UsageRange::Days7, now);
        assert_eq!(d7.len(), 7);
        assert_eq!(d7.iter().map(|bucket| bucket.tokens).sum::<i64>(), 750);

        let d3 = bucketUsageHistory(&points, UsageRange::CustomDays(3), now);
        assert_eq!(d3.len(), 3);
    }
}

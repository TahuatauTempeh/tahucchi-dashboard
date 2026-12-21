// --- FILE PURPOSE ---
// Token usage analytics tab with daily quota progress bar, interactive time-bucket bar chart
// (24h, 7d, 14d, 30d, or custom days), HTTP 429 rate-limit markers, and per-model breakdown.

use crate::app::message::AppMessage;
use crate::app::state::{AppState, UsageRange};
use crate::domain::{ModelUsage, UsagePoint};
use crate::services::db_repository::now_epoch;
use crate::ui::components::{draw_kpi_card, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::format_num;
use crate::ui::theme::ThemePalette;
use chrono::{Local, TimeZone};
use eframe::egui::{
    self, Align, CornerRadius, FontId, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, TextEdit, Ui, Vec2,
};

#[derive(Clone, Debug)]
struct UsageBucket {
    label: String,
    tokens: i64,
    requests: i64,
    rate_limits: i64,
}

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

            let today_total: i64 = state.snapshot.today_usage.iter().map(|u| u.total_tokens).sum();
            let today_reqs: i64 = state.snapshot.today_usage.iter().map(|u| u.requests).sum();
            let today_429s: i64 = state.snapshot.today_usage.iter().map(|u| u.rate_limits).sum();
            let week_total: i64 = state.snapshot.week_usage.iter().map(|u| u.total_tokens).sum();
            let budget = state.config.daily_token_budget.max(1);
            let pct = (today_total as f32 / budget as f32).clamp(0.0, 1.0);

            ui.columns(3, |cols| {
                draw_kpi_card(
                    &mut cols[0],
                    theme,
                    "TODAY TOKENS",
                    format_num(today_total),
                    &format!("Target: {} / day", format_num(budget)),
                    theme.accent,
                );
                draw_kpi_card(
                    &mut cols[1],
                    theme,
                    "TODAY REQUESTS / 429s",
                    format!("{} / {}", format_num(today_reqs), format_num(today_429s)),
                    "Requests vs rate-limit hits",
                    if today_429s > 0 {
                        theme.warning
                    } else {
                        theme.success
                    },
                );
                draw_kpi_card(
                    &mut cols[2],
                    theme,
                    "7-DAY TOKENS",
                    format_num(week_total),
                    "Across Groq / OpenRouter / Ollama",
                    theme.text_primary,
                );
            });

            ui.add_space(12.0);

            // Daily Quota Bar
            theme.card_frame().show(ui, |ui| {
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
                                pct * 100.0,
                                format_num(today_total),
                                format_num(budget)
                            ))
                            .color(theme.text_secondary),
                        );
                    });
                });
                ui.add_space(6.0);
                let bar = egui::ProgressBar::new(pct)
                    .fill(if pct > 0.85 {
                        theme.danger
                    } else if pct > 0.6 {
                        theme.warning
                    } else {
                        theme.accent
                    })
                    .corner_radius(CornerRadius::same(6));
                ui.add(bar);
            });

            ui.add_space(12.0);

            // Token Usage Graph with Custom Time Period Selector
            theme.card_frame().show(ui, |ui| {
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
                        let resp = if active {
                            primary_pill_btn(ui, theme, label, true)
                        } else {
                            secondary_pill_btn(ui, theme, label, true)
                        };
                        if resp.clicked() {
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
                        .map(|d| d.clamp(1, 90));
                    let custom_active = matches!(state.usage_range, UsageRange::CustomDays(_));
                    let apply_resp = if custom_active {
                        primary_pill_btn(ui, theme, "Apply", parsed_days.is_some())
                    } else {
                        secondary_pill_btn(ui, theme, "Apply", parsed_days.is_some())
                    };
                    if apply_resp.clicked() {
                        if let Some(d) = parsed_days {
                            messages.push(AppMessage::SetUsageRange(UsageRange::CustomDays(d)));
                        }
                    }
                });

                ui.add_space(10.0);
                let now_ts = now_epoch();
                let buckets = bucket_usage_history(
                    &state.snapshot.usage_history,
                    state.usage_range,
                    now_ts,
                );
                draw_usage_chart(ui, theme, &buckets);
            });

            ui.add_space(12.0);

            // Per-Model Table
            theme.card_frame().show(ui, |ui| {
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
                            draw_usage_table(ui, theme, &state.snapshot.week_usage);
                        });
                }
            });
        });
}

fn draw_usage_chart(ui: &mut Ui, theme: &ThemePalette, buckets: &[UsageBucket]) {
    if buckets.is_empty() {
        return;
    }

    let total_tokens: i64 = buckets.iter().map(|b| b.tokens).sum();
    let total_reqs: i64 = buckets.iter().map(|b| b.requests).sum();
    let total_429s: i64 = buckets.iter().map(|b| b.rate_limits).sum();

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!(
                "Period Total: {} tokens  •  {} requests  •  {} rate limits",
                format_num(total_tokens),
                format_num(total_reqs),
                format_num(total_429s)
            ))
            .font(FontId::proportional(11.5))
            .color(theme.text_secondary),
        );
    });
    ui.add_space(6.0);

    let chart_w = ui.available_width().max(260.0);
    let chart_h = 195.0_f32;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(chart_w, chart_h), Sense::hover());

    if !ui.is_rect_visible(rect) {
        return;
    }

    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), theme.bg_subtle);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, theme.border),
        StrokeKind::Inside,
    );

    let left_pad = 58.0_f32;
    let right_pad = 16.0_f32;
    let top_pad = 18.0_f32;
    let bottom_pad = 26.0_f32;

    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + left_pad, rect.top() + top_pad),
        Pos2::new(rect.right() - right_pad, rect.bottom() - bottom_pad),
    );
    if plot.width() <= 10.0 || plot.height() <= 10.0 {
        return;
    }

    let max_tokens = buckets
        .iter()
        .map(|b| b.tokens)
        .max()
        .unwrap_or(0)
        .max(100) as f32;

    // 4 horizontal grid lines + Y-axis labels
    for step in 0..=3 {
        let frac = step as f32 / 3.0;
        let y = plot.bottom() - frac * plot.height();
        ui.painter().line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            Stroke::new(1.0_f32, theme.border.gamma_multiply(0.55)),
        );
        let tick_val = (max_tokens * frac).round() as i64;
        ui.painter().text(
            Pos2::new(plot.left() - 6.0, y),
            egui::Align2::RIGHT_CENTER,
            compact_k(tick_val),
            FontId::proportional(10.0),
            theme.text_secondary,
        );
    }

    let count = buckets.len().max(1);
    let slot_w = plot.width() / count as f32;
    let bar_w = (slot_w * 0.62).clamp(4.0, 28.0);
    let hover_pos = response.hover_pos();
    let mut hovered_idx: Option<usize> = None;
    let mut line_pts = Vec::with_capacity(count);

    for (idx, bucket) in buckets.iter().enumerate() {
        let cx = plot.left() + (idx as f32 + 0.5) * slot_w;
        let norm = (bucket.tokens as f32 / max_tokens).clamp(0.0, 1.0);
        let bar_h = if bucket.tokens > 0 {
            (norm * plot.height()).max(4.0)
        } else {
            0.0
        };

        let bar_rect = Rect::from_min_max(
            Pos2::new(cx - bar_w * 0.5, plot.bottom() - bar_h),
            Pos2::new(cx + bar_w * 0.5, plot.bottom()),
        );
        let hit_rect = Rect::from_min_max(
            Pos2::new(plot.left() + idx as f32 * slot_w, plot.top()),
            Pos2::new(plot.left() + (idx + 1) as f32 * slot_w, plot.bottom()),
        );
        let is_hovered = hover_pos.is_some_and(|p| hit_rect.contains(p));
        if is_hovered {
            hovered_idx = Some(idx);
            ui.painter().rect_filled(
                hit_rect,
                CornerRadius::same(4),
                theme.accent.gamma_multiply(0.10),
            );
        }

        if bar_h > 0.0 {
            let fill = if is_hovered {
                theme.accent_hover
            } else {
                theme.accent.gamma_multiply(0.72)
            };
            ui.painter()
                .rect_filled(bar_rect, CornerRadius::same(4), fill);
            ui.painter().line_segment(
                [bar_rect.left_top(), bar_rect.right_top()],
                Stroke::new(2.0_f32, theme.accent),
            );
        }

        if bucket.rate_limits > 0 {
            ui.painter().circle_filled(
                Pos2::new(cx, (bar_rect.top() - 5.0).max(plot.top() + 4.0)),
                3.0,
                theme.danger,
            );
        }

        line_pts.push(Pos2::new(cx, plot.bottom() - bar_h));
    }

    if line_pts.len() >= 2 {
        ui.painter().add(egui::Shape::line(
            line_pts.clone(),
            Stroke::new(1.5_f32, theme.accent.gamma_multiply(0.85)),
        ));
    }

    // X-axis sparse labels (up to 7 labels)
    let label_step = (count / 6).max(1);
    for (idx, bucket) in buckets.iter().enumerate() {
        if idx % label_step == 0 || idx + 1 == count {
            let cx = plot.left() + (idx as f32 + 0.5) * slot_w;
            ui.painter().text(
                Pos2::new(cx, plot.bottom() + 12.0),
                egui::Align2::CENTER_CENTER,
                &bucket.label,
                FontId::proportional(10.0),
                theme.text_secondary,
            );
        }
    }

    if let Some(idx) = hovered_idx {
        let b = &buckets[idx];
        let mut tip = format!(
            "{}\nTokens: {}\nRequests: {}",
            b.label,
            format_num(b.tokens),
            format_num(b.requests)
        );
        if b.rate_limits > 0 {
            tip.push_str(&format!("\n429 Rate Limits: {}", b.rate_limits));
        }
        response.on_hover_text(tip);
    }
}

fn compact_k(n: i64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.0}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn bucket_usage_history(
    points: &[UsagePoint],
    range: UsageRange,
    now_ts: f64,
) -> Vec<UsageBucket> {
    match range {
        UsageRange::Hours24 => {
            let current_hour = ((now_ts / 3600.0).floor() as i64) * 3600;
            let start_hour = current_hour - 23 * 3600;
            let mut buckets: Vec<UsageBucket> = (0..24)
                .map(|i| {
                    let ts = start_hour + (i as i64) * 3600;
                    let label = Local
                        .timestamp_opt(ts, 0)
                        .single()
                        .map(|dt| dt.format("%H:00").to_string())
                        .unwrap_or_else(|| format!("{i}h"));
                    UsageBucket {
                        label,
                        tokens: 0,
                        requests: 0,
                        rate_limits: 0,
                    }
                })
                .collect();

            for pt in points {
                let idx = ((pt.created_at.floor() as i64 - start_hour).div_euclid(3600)) as isize;
                if pt.created_at >= start_hour as f64 && idx >= 0 && (idx as usize) < buckets.len()
                {
                    let b = &mut buckets[idx as usize];
                    b.tokens += pt.total_tokens;
                    b.requests += 1;
                    if pt.status_code == 429 {
                        b.rate_limits += 1;
                    }
                }
            }
            buckets
        }
        _ => {
            let days = match range {
                UsageRange::Days7 => 7_u32,
                UsageRange::Days14 => 14,
                UsageRange::Days30 => 30,
                UsageRange::CustomDays(d) => d.clamp(1, 90),
                UsageRange::Hours24 => 1,
            };
            let now_dt = Local
                .timestamp_opt(now_ts as i64, 0)
                .single()
                .unwrap_or_else(Local::now);
            let today_start = now_dt
                .date_naive()
                .and_hms_opt(0, 0, 0)
                .and_then(|dt| dt.and_local_timezone(Local).single())
                .map(|dt| dt.timestamp())
                .unwrap_or_else(|| (now_ts as i64 / 86_400) * 86_400);
            let start_day = today_start - ((days - 1) as i64) * 86_400;

            let mut buckets: Vec<UsageBucket> = (0..days)
                .map(|i| {
                    let ts = start_day + (i as i64) * 86_400;
                    let label = Local
                        .timestamp_opt(ts, 0)
                        .single()
                        .map(|dt| dt.format("%b %d").to_string())
                        .unwrap_or_else(|| format!("D{i}"));
                    UsageBucket {
                        label,
                        tokens: 0,
                        requests: 0,
                        rate_limits: 0,
                    }
                })
                .collect();

            for pt in points {
                if pt.created_at < start_day as f64 {
                    continue;
                }
                let day_idx = ((pt.created_at.floor() as i64 - start_day) / 86_400) as usize;
                if day_idx < buckets.len() {
                    let b = &mut buckets[day_idx];
                    b.tokens += pt.total_tokens;
                    b.requests += 1;
                    if pt.status_code == 429 {
                        b.rate_limits += 1;
                    }
                }
            }
            buckets
        }
    }
}

fn draw_usage_table(ui: &mut Ui, theme: &ThemePalette, rows: &[ModelUsage]) {
    egui::Grid::new("usage_breakdown_grid")
        .num_columns(6)
        .spacing([18.0, 8.0])
        .striped(true)
        .show(ui, |ui| {
            for hdr in [
                "Model",
                "Requests",
                "Input Tokens",
                "Output Tokens",
                "Total Tokens",
                "429 Hits",
            ] {
                ui.label(RichText::new(hdr).strong().color(theme.text_secondary));
            }
            ui.end_row();

            for r in rows {
                ui.label(RichText::new(&r.model).monospace().strong());
                ui.label(format_num(r.requests));
                ui.label(format_num(r.prompt_tokens));
                ui.label(format_num(r.completion_tokens));
                ui.label(RichText::new(format_num(r.total_tokens)).strong());
                let rl_color = if r.rate_limits > 0 {
                    theme.danger
                } else {
                    theme.text_secondary
                };
                ui.label(RichText::new(format_num(r.rate_limits)).color(rl_color));
                ui.end_row();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets_usage_for_24h_and_7d() {
        let now = 1_700_000_000.0;
        let pts = vec![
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

        let h24 = bucket_usage_history(&pts, UsageRange::Hours24, now);
        assert_eq!(h24.len(), 24);
        assert_eq!(h24.iter().map(|b| b.tokens).sum::<i64>(), 750);
        assert_eq!(h24.iter().map(|b| b.rate_limits).sum::<i64>(), 1);

        let d7 = bucket_usage_history(&pts, UsageRange::Days7, now);
        assert_eq!(d7.len(), 7);
        assert_eq!(d7.iter().map(|b| b.tokens).sum::<i64>(), 750);

        let d3 = bucket_usage_history(&pts, UsageRange::CustomDays(3), now);
        assert_eq!(d3.len(), 3);
    }
}

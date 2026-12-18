use crate::app::state::AppState;
use crate::domain::ModelUsage;
use crate::ui::components::draw_kpi_card;
use crate::ui::format::format_num;
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Align, CornerRadius, FontId, Layout, RichText, Ui};

pub fn render(ui: &mut Ui, state: &AppState, theme: &ThemePalette) {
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

    theme.card_frame().show(ui, |ui| {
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

    theme.card_frame().show(ui, |ui| {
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

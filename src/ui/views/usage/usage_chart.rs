// custom-painted token usage bar chart and per-model breakdown table

use crate::domain::ModelUsage;
use crate::ui::format::formatNumber;
use crate::ui::theme::ThemePalette;
use crate::ui::views::usage::usage_buckets::UsageBucket;
use eframe::egui::{self, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

// fn drawUsageChart(ui, theme, buckets)
// └── paints bars, trend line, axis labels, 429 dots, and hover tooltips
pub(crate) fn drawUsageChart(ui: &mut Ui, theme: &ThemePalette, buckets: &[UsageBucket]) {
    if buckets.is_empty() {
        return;
    }

    let total_tokens: i64 = buckets.iter().map(|bucket| bucket.tokens).sum();
    let total_requests: i64 = buckets.iter().map(|bucket| bucket.requests).sum();
    let total_429s: i64 = buckets.iter().map(|bucket| bucket.rate_limits).sum();

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!(
                "Period Total: {} tokens  •  {} requests  •  {} rate limits",
                formatNumber(total_tokens),
                formatNumber(total_requests),
                formatNumber(total_429s)
            ))
            .font(FontId::proportional(11.5))
            .color(theme.text_secondary),
        );
    });
    ui.add_space(6.0);

    let chart_width = ui.available_width().max(260.0);
    let chart_height = 195.0_f32;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(chart_width, chart_height), Sense::hover());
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

    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 58.0, rect.top() + 18.0),
        Pos2::new(rect.right() - 16.0, rect.bottom() - 26.0),
    );
    if plot.width() <= 10.0 || plot.height() <= 10.0 {
        return;
    }

    let max_tokens = buckets
        .iter()
        .map(|bucket| bucket.tokens)
        .max()
        .unwrap_or(0)
        .max(100) as f32;

    for step in 0..=3 {
        let fraction = step as f32 / 3.0;
        let y = plot.bottom() - fraction * plot.height();
        ui.painter().line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            Stroke::new(1.0_f32, theme.border.gamma_multiply(0.55)),
        );
        let tick_value = (max_tokens * fraction).round() as i64;
        ui.painter().text(
            Pos2::new(plot.left() - 6.0, y),
            egui::Align2::RIGHT_CENTER,
            compactCount(tick_value),
            FontId::proportional(10.0),
            theme.text_secondary,
        );
    }

    let count = buckets.len().max(1);
    let slot_width = plot.width() / count as f32;
    let bar_width = (slot_width * 0.62).clamp(4.0, 28.0);
    let hover_pos = response.hover_pos();
    let mut hovered_index: Option<usize> = None;
    let mut line_points = Vec::with_capacity(count);

    for (index, bucket) in buckets.iter().enumerate() {
        let cx = plot.left() + (index as f32 + 0.5) * slot_width;
        let norm = (bucket.tokens as f32 / max_tokens).clamp(0.0, 1.0);
        let bar_height = if bucket.tokens > 0 {
            (norm * plot.height()).max(4.0)
        } else {
            0.0
        };

        let bar_rect = Rect::from_min_max(
            Pos2::new(cx - bar_width * 0.5, plot.bottom() - bar_height),
            Pos2::new(cx + bar_width * 0.5, plot.bottom()),
        );
        let hit_rect = Rect::from_min_max(
            Pos2::new(plot.left() + index as f32 * slot_width, plot.top()),
            Pos2::new(plot.left() + (index + 1) as f32 * slot_width, plot.bottom()),
        );
        let is_hovered = hover_pos.is_some_and(|pointer| hit_rect.contains(pointer));
        if is_hovered {
            hovered_index = Some(index);
            ui.painter().rect_filled(
                hit_rect,
                CornerRadius::same(4),
                theme.accent.gamma_multiply(0.10),
            );
        }

        if bar_height > 0.0 {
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

        line_points.push(Pos2::new(cx, plot.bottom() - bar_height));
    }

    if line_points.len() >= 2 {
        ui.painter().add(egui::Shape::line(
            line_points,
            Stroke::new(1.5_f32, theme.accent.gamma_multiply(0.85)),
        ));
    }

    let label_step = (count / 6).max(1);
    for (index, bucket) in buckets.iter().enumerate() {
        if index % label_step == 0 || index + 1 == count {
            let cx = plot.left() + (index as f32 + 0.5) * slot_width;
            ui.painter().text(
                Pos2::new(cx, plot.bottom() + 12.0),
                egui::Align2::CENTER_CENTER,
                &bucket.label,
                FontId::proportional(10.0),
                theme.text_secondary,
            );
        }
    }

    if let Some(index) = hovered_index {
        let bucket = &buckets[index];
        let mut tooltip = format!(
            "{}\nTokens: {}\nRequests: {}",
            bucket.label,
            formatNumber(bucket.tokens),
            formatNumber(bucket.requests)
        );
        if bucket.rate_limits > 0 {
            tooltip.push_str(&format!("\n429 Rate Limits: {}", bucket.rate_limits));
        }
        response.on_hover_text(tooltip);
    }
}

// fn drawUsageTable(ui, theme, rows)
// └── renders the striped per-model token and rate-limit summary grid
pub(crate) fn drawUsageTable(ui: &mut Ui, theme: &ThemePalette, rows: &[ModelUsage]) {
    egui::Grid::new("usage_breakdown_grid")
        .num_columns(6)
        .spacing([18.0, 8.0])
        .striped(true)
        .show(ui, |ui| {
            for header in [
                "Model",
                "Requests",
                "Input Tokens",
                "Output Tokens",
                "Total Tokens",
                "429 Hits",
            ] {
                ui.label(RichText::new(header).strong().color(theme.text_secondary));
            }
            ui.end_row();

            for row in rows {
                ui.label(RichText::new(&row.model).monospace().strong());
                ui.label(formatNumber(row.requests));
                ui.label(formatNumber(row.prompt_tokens));
                ui.label(formatNumber(row.completion_tokens));
                ui.label(RichText::new(formatNumber(row.total_tokens)).strong());
                let limit_color = if row.rate_limits > 0 {
                    theme.danger
                } else {
                    theme.text_secondary
                };
                ui.label(RichText::new(formatNumber(row.rate_limits)).color(limit_color));
                ui.end_row();
            }
        });
}

// fn compactCount(value)
// └── shortens large y-axis numbers into compact k/M labels
fn compactCount(value: i64) -> String {
    if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{:.0}k", value as f64 / 1_000.0)
    } else {
        value.to_string()
    }
}

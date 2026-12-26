// customize tab layout with sidebar navigation and active section panel

mod model_and_integrations;
mod mood_picker;

use crate::app::message::AppMessage;
use crate::app::state::{AppState, CustomizeSection};
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui, Vec2};

// fn render(ui, state, theme, messages)
// └── draws the customize sidebar and routes to mood, models, or integrations controls
pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let avail_w = ui.available_width().max(520.0);
    let avail_h = ui.available_height().max(260.0);
    let gap = 12.0_f32;
    let sidebar_w = 210.0_f32;
    let detail_w = (avail_w - sidebar_w - gap).max(260.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(sidebar_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                Frame::new()
                    .fill(theme.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width().max(150.0));
                        ui.set_height((avail_h - 24.0).max(200.0));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Customize")
                                    .font(FontId::proportional(13.5))
                                    .strong(),
                            );
                            ui.add_space(8.0);

                            let sections = [
                                (CustomizeSection::Mood, "Live Mood"),
                                (CustomizeSection::Models, "AI & Models"),
                                (CustomizeSection::VoiceAndMc, "Voice & Integrations"),
                            ];

                            for (section, label) in sections {
                                let selected = state.customize_section == section;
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
                                let stroke = if selected {
                                    Stroke::new(1.0_f32, theme.accent)
                                } else {
                                    Stroke::new(1.0_f32, theme.border.gamma_multiply(0.5))
                                };
                                let button = egui::Button::new(
                                    RichText::new(label).color(fg).font(FontId::proportional(12.5)),
                                )
                                .fill(fill)
                                .stroke(stroke)
                                .corner_radius(CornerRadius::same(8))
                                .min_size(Vec2::new(ui.available_width().max(120.0), 32.0));
                                if ui.add(button).clicked() {
                                    messages.push(AppMessage::SelectCustomizeSection(section));
                                }
                                ui.add_space(4.0);
                            }
                        });
                    });
            },
        );

        ui.add_space(gap);

        ui.allocate_ui_with_layout(
            Vec2::new(detail_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.cardFrame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(220.0));
                    ui.set_height((avail_h - 28.0).max(200.0));

                    ScrollArea::vertical()
                        .id_salt("customize_detail_scroll")
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().max(200.0));
                            match state.customize_section {
                                CustomizeSection::Mood => {
                                    mood_picker::renderMoodSection(ui, state, theme, messages);
                                }
                                CustomizeSection::Models => {
                                    model_and_integrations::renderModelsSection(
                                        ui, state, theme, messages,
                                    );
                                }
                                CustomizeSection::VoiceAndMc => {
                                    model_and_integrations::renderIntegrationsSection(
                                        ui, state, theme, messages,
                                    );
                                }
                            }
                        });
                });
            },
        );
    });
}

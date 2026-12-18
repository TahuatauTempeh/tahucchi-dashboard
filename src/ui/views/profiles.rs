use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::app::update::split_traits;
use crate::domain::UserProfile;
use crate::ui::components::{badge_pill, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::{format_ts, truncate_chars};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, ScrollArea,
    Stroke, TextEdit, Ui,
};

pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    if let Some(sel) = &state.selected_user_id {
        if !state.snapshot.profiles.iter().any(|p| &p.user_id == sel) {
            state.selected_user_id = state.snapshot.profiles.first().map(|p| p.user_id.clone());
        }
    } else {
        state.selected_user_id = state.snapshot.profiles.first().map(|p| p.user_id.clone());
    }

    let avail_w = ui.available_width().max(520.0);
    let avail_h = ui.available_height().max(260.0);
    let gap = 10.0_f32;
    let sidebar_w = 240.0_f32;
    let detail_w = (avail_w - sidebar_w - gap).max(260.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::Vec2::new(sidebar_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                Frame::new()
                    .fill(theme.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width().max(160.0));
                        ui.set_height((avail_h - 24.0).max(200.0));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("User Profiles")
                                    .font(FontId::proportional(13.5))
                                    .strong(),
                            );
                            ui.add_space(6.0);
                            ScrollArea::vertical()
                                .id_salt("profiles_list_scroll")
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width().max(120.0));
                                    if state.snapshot.profiles.is_empty() {
                                        ui.label(
                                            RichText::new("No user profiles found.")
                                                .color(theme.text_secondary),
                                        );
                                    }
                                    for prof in &state.snapshot.profiles {
                                        let selected = state.selected_user_id.as_deref()
                                            == Some(prof.user_id.as_str());
                                        let fill = if selected {
                                            theme.select_bg
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        let tag = if prof.is_creator {
                                            " [Creator]"
                                        } else if prof.is_offended {
                                            " [Grudge]"
                                        } else {
                                            ""
                                        };
                                        let label =
                                            format!("{}{tag}", truncate_chars(&prof.display_name, 14));
                                        let fg = if prof.is_offended {
                                            theme.warning
                                        } else if selected {
                                            theme.accent
                                        } else {
                                            theme.text_primary
                                        };
                                        let btn = egui::Button::new(RichText::new(label).color(fg))
                                            .fill(fill)
                                            .corner_radius(CornerRadius::same(8))
                                            .min_size(egui::Vec2::new(
                                                ui.available_width().max(120.0),
                                                30.0,
                                            ));
                                        if ui
                                            .add(btn)
                                            .on_hover_text(&prof.display_name)
                                            .clicked()
                                        {
                                            messages.push(AppMessage::SelectUser(
                                                prof.user_id.clone(),
                                            ));
                                        }
                                    }
                                });
                        });
                    });
            },
        );

        ui.add_space(gap);

        let selected_prof: Option<UserProfile> = state
            .selected_user_id
            .as_ref()
            .and_then(|id| state.snapshot.profiles.iter().find(|p| &p.user_id == id))
            .cloned();

        ui.allocate_ui_with_layout(
            egui::Vec2::new(detail_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(200.0));
                    ui.set_height((avail_h - 28.0).max(200.0));

                    ui.vertical(|ui| {
                        let Some(prof) = selected_prof else {
                            ui.label(
                                RichText::new("Select a user profile to inspect or edit traits.")
                                    .color(theme.text_secondary),
                            );
                            return;
                        };

                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(&prof.display_name)
                                    .font(FontId::proportional(16.0))
                                    .strong(),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "@{}  (ID: {})",
                                    prof.username, prof.user_id
                                ))
                                .color(theme.text_secondary),
                            );
                            if prof.is_creator {
                                badge_pill(
                                    ui,
                                    "Creator",
                                    theme.select_bg,
                                    theme.accent,
                                    theme.accent,
                                );
                            }
                            if prof.is_offended {
                                badge_pill(
                                    ui,
                                    "Grudge Active",
                                    theme.bg_subtle,
                                    theme.warning,
                                    theme.warning,
                                );
                            }
                        });

                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "Messages logged: {}   |   Last seen: {}",
                                    prof.message_count,
                                    format_ts(prof.last_seen)
                                ))
                                .font(FontId::proportional(12.0))
                                .color(theme.text_secondary),
                            )
                            .wrap(),
                        );

                        if prof.is_offended {
                            ui.add_space(10.0);
                            theme.subtle_frame().show(ui, |ui| {
                                ui.set_width((ui.available_width() - 4.0).max(160.0));
                                ui.horizontal_top(|ui| {
                                    ui.vertical(|ui| {
                                        ui.set_max_width(
                                            (ui.available_width() - 130.0).max(100.0),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(format!(
                                                    "Silent Treatment Reason: {}",
                                                    if prof.offended_reason.is_empty() {
                                                        "unspecified"
                                                    } else {
                                                        &prof.offended_reason
                                                    }
                                                ))
                                                .color(theme.warning)
                                                .strong(),
                                            )
                                            .wrap(),
                                        );
                                    });
                                    ui.with_layout(
                                        Layout::right_to_left(Align::Center),
                                        |ui| {
                                            if primary_pill_btn(
                                                ui,
                                                theme,
                                                "Forgive Grudge",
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
                        }

                        ui.add_space(12.0);
                        ui.label(
                            RichText::new("Remembered Traits")
                                .font(FontId::proportional(13.5))
                                .strong(),
                        );
                        ui.add_space(6.0);

                        let traits = split_traits(&prof.traits);
                        ScrollArea::vertical()
                            .id_salt("profile_traits_scroll")
                            .max_height((ui.available_height() - 52.0).max(120.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width().max(160.0));
                                if traits.is_empty() {
                                    ui.label(
                                        RichText::new("No traits saved yet.")
                                            .color(theme.text_secondary),
                                    );
                                } else {
                                    for (idx, tr) in traits.iter().enumerate() {
                                        Frame::new()
                                            .fill(theme.bg_subtle)
                                            .stroke(Stroke::new(1.0_f32, theme.border))
                                            .corner_radius(CornerRadius::same(8))
                                            .inner_margin(Margin::symmetric(10, 6))
                                            .show(ui, |ui| {
                                                ui.set_width(
                                                    (ui.available_width() - 4.0).max(140.0),
                                                );
                                                ui.horizontal_top(|ui| {
                                                    ui.vertical(|ui| {
                                                        ui.set_max_width(
                                                            (ui.available_width() - 90.0)
                                                                .max(100.0),
                                                        );
                                                        ui.add(egui::Label::new(tr).wrap());
                                                    });
                                                    ui.with_layout(
                                                        Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            if secondary_pill_btn(
                                                                ui,
                                                                theme,
                                                                "Remove",
                                                                state.snapshot.connected,
                                                            )
                                                            .clicked()
                                                            {
                                                                messages.push(
                                                                    AppMessage::RemoveTrait {
                                                                        user_id: prof
                                                                            .user_id
                                                                            .clone(),
                                                                        trait_index: idx,
                                                                    },
                                                                );
                                                            }
                                                        },
                                                    );
                                                });
                                            });
                                        ui.add_space(4.0);
                                    }
                                }
                            });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let input_w = (ui.available_width() - 120.0).max(140.0);
                            ui.add(
                                TextEdit::singleline(&mut state.new_trait_input)
                                    .hint_text("Add a trait or note...")
                                    .desired_width(input_w),
                            );
                            let can_add = state.snapshot.connected
                                && !state.new_trait_input.trim().is_empty();
                            if primary_pill_btn(ui, theme, "Add Trait", can_add).clicked() {
                                messages.push(AppMessage::AddTrait(prof.user_id.clone()));
                            }
                        });
                    });
                });
            },
        );
    });
}

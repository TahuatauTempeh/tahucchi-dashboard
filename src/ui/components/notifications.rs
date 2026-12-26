// notification center popup dropdown and swipeable top notification toast

use crate::app::message::AppMessage;
use crate::app::state::{AppState, NotificationKind};
use crate::ui::components::pill_buttons::{badgePill, secondaryPillBtn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Margin, Pos2, RichText, Sense, Stroke,
};

// fn renderNotificationsPopup(ctx, state, theme, messages)
// └── renders the top-right bell popup with dismissable items and clear all
pub fn renderNotificationsPopup(
    ctx: &egui::Context,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    if !state.show_notifications_popup {
        return;
    }
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        messages.push(AppMessage::CloseNotificationsPopup);
        return;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("notifications_popup_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), Sense::click());
            let scrim_color = Color32::from_rgba_unmultiplied(
                theme.text_primary.r(),
                theme.text_primary.g(),
                theme.text_primary.b(),
                if theme.is_dark { 80 } else { 32 },
            );
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, scrim_color);
            if response.clicked() {
                messages.push(AppMessage::CloseNotificationsPopup);
            }
        });

    let popup_width = 360.0_f32;
    let anchor_pos = Pos2::new(
        (screen.right() - popup_width - 16.0).max(16.0),
        screen.top() + 56.0,
    );
    egui::Area::new(egui::Id::new("notifications_popup_card"))
        .order(egui::Order::Foreground)
        .fixed_pos(anchor_pos)
        .show(ctx, |ui| {
            Frame::new()
                .fill(theme.bg_card)
                .stroke(Stroke::new(1.5_f32, theme.border))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(popup_width - 24.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Notifications")
                                    .font(FontId::proportional(14.0))
                                    .strong()
                                    .color(theme.text_primary),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if secondaryPillBtn(ui, theme, "Close", true).clicked() {
                                        messages.push(AppMessage::CloseNotificationsPopup);
                                    }
                                    if !state.notifications.is_empty()
                                        && secondaryPillBtn(ui, theme, "Clear All", true).clicked()
                                    {
                                        messages.push(AppMessage::ClearNotifications);
                                    }
                                },
                            );
                        });
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);

                        if state.notifications.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(16.0);
                                ui.label(
                                    RichText::new("No notifications right now.")
                                        .font(FontId::proportional(12.0))
                                        .color(theme.text_secondary),
                                );
                                ui.add_space(16.0);
                            });
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("notifications_list_scroll")
                                .max_height(320.0)
                                .show(ui, |ui| {
                                    for item in &state.notifications {
                                        let (tag, accent) = match item.kind {
                                            NotificationKind::Update => ("UPDATE", theme.accent),
                                            NotificationKind::Error => ("ERROR", theme.danger),
                                            NotificationKind::Warning => ("WARN", theme.warning),
                                            NotificationKind::Info => ("INFO", theme.success),
                                        };
                                        Frame::new()
                                            .fill(theme.bg_subtle)
                                            .stroke(Stroke::new(1.0_f32, theme.border))
                                            .corner_radius(CornerRadius::same(10))
                                            .inner_margin(Margin::symmetric(10, 8))
                                            .show(ui, |ui| {
                                                ui.set_width((ui.available_width() - 2.0).max(200.0));
                                                ui.vertical(|ui| {
                                                    ui.horizontal(|ui| {
                                                        badgePill(
                                                            ui,
                                                            tag,
                                                            theme.bg_card,
                                                            accent,
                                                            accent,
                                                        );
                                                        ui.label(
                                                            RichText::new(&item.timestamp)
                                                                .font(FontId::proportional(10.0))
                                                                .color(theme.text_secondary),
                                                        );
                                                        ui.with_layout(
                                                            egui::Layout::right_to_left(
                                                                egui::Align::Center,
                                                            ),
                                                            |ui| {
                                                                if ui
                                                                    .small_button("×")
                                                                    .on_hover_text("Dismiss")
                                                                    .clicked()
                                                                {
                                                                    messages.push(
                                                                        AppMessage::DismissNotification(
                                                                            item.id,
                                                                        ),
                                                                    );
                                                                }
                                                            },
                                                        );
                                                    });
                                                    ui.add_space(4.0);
                                                    let title_response = ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&item.title)
                                                                .font(FontId::proportional(12.0))
                                                                .strong()
                                                                .color(theme.text_primary),
                                                        )
                                                        .wrap()
                                                        .sense(Sense::click()),
                                                    );
                                                    let body_response = ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&item.body)
                                                                .font(FontId::proportional(11.0))
                                                                .color(theme.text_secondary),
                                                        )
                                                        .wrap()
                                                        .sense(Sense::click()),
                                                    );
                                                    if title_response.clicked()
                                                        || body_response.clicked()
                                                    {
                                                        messages.push(
                                                            AppMessage::ClickNotification(item.id),
                                                        );
                                                    }
                                                });
                                            });
                                        ui.add_space(6.0);
                                    }
                                });
                        }
                    });
                });
        });
}

// fn renderTopToasts(ctx, state, theme, messages)
// └── drops the newest notification from the top edge and lets users swipe left or right to dismiss
pub fn renderTopToasts(
    ctx: &egui::Context,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let Some(index) = state.notifications.iter().position(|item| {
        !item.toast_dismissed && item.toast_shown_at.elapsed() < std::time::Duration::from_millis(6500)
    }) else {
        return;
    };

    let dt = ctx.input(|input| input.unstable_dt).clamp(0.001, 0.05);
    let item = &mut state.notifications[index];
    let age = item.toast_shown_at.elapsed().as_secs_f32();
    let enter_t = (age / 0.35_f32).clamp(0.0, 1.0);
    let ease_in = 1.0 - (1.0 - enter_t).powi(3);
    let exit_alpha = if age > 5.9 {
        ((6.5 - age) / 0.6).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let drag_fade = (1.0 - (item.toast_drag_x.abs() / 160.0)).clamp(0.15, 1.0);
    let alpha = (ease_in * exit_alpha * drag_fade).clamp(0.0, 1.0);

    let (tag, accent) = match item.kind {
        NotificationKind::Update => ("UPDATE", theme.accent),
        NotificationKind::Error => ("ERROR", theme.danger),
        NotificationKind::Warning => ("WARN", theme.warning),
        NotificationKind::Info => ("INFO", theme.success),
    };

    let screen = ctx.screen_rect();
    let toast_width = 340.0_f32.min((screen.width() - 32.0).max(220.0));
    let base_x = screen.center().x - toast_width * 0.5 + item.toast_drag_x;
    let base_y = screen.top() - 68.0 + ease_in * 80.0;
    let toast_id = item.id;
    let title = item.title.clone();
    let body = item.body.clone();

    let mut dragged = false;
    let mut drag_stopped = false;
    let mut clicked = false;
    let mut dismiss_clicked = false;

    egui::Area::new(egui::Id::new(("top_toast_area", toast_id)))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::new(base_x, base_y))
        .show(ctx, |ui| {
            ui.multiply_opacity(alpha);
            let frame_response = Frame::new()
                .fill(theme.bg_card)
                .stroke(Stroke::new(1.5_f32, accent))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(toast_width - 24.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            badgePill(ui, tag, theme.bg_subtle, accent, accent);
                            ui.label(
                                RichText::new("swipe ← / → to dismiss")
                                    .font(FontId::proportional(9.5))
                                    .color(theme.text_secondary),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("×").clicked() {
                                        dismiss_clicked = true;
                                    }
                                },
                            );
                        });
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(&title)
                                .font(FontId::proportional(12.0))
                                .strong()
                                .color(theme.text_primary),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(&body)
                                    .font(FontId::proportional(11.0))
                                    .color(theme.text_secondary),
                            )
                            .wrap(),
                        );
                    });
                });

            let interaction = ui.interact(
                frame_response.response.rect,
                egui::Id::new(("top_toast_drag", toast_id)),
                Sense::click_and_drag(),
            );
            if interaction.dragged() {
                item.toast_drag_x += interaction.drag_delta().x;
                dragged = true;
            }
            if interaction.drag_stopped() {
                drag_stopped = true;
            }
            if interaction.clicked() && item.toast_drag_x.abs() < 6.0 {
                clicked = true;
            }
        });

    if dismiss_clicked {
        messages.push(AppMessage::DismissToast(toast_id));
    } else if clicked {
        messages.push(AppMessage::ClickNotification(toast_id));
    } else if drag_stopped && item.toast_drag_x.abs() > 64.0 {
        messages.push(AppMessage::DismissToast(toast_id));
    } else if !dragged && item.toast_drag_x.abs() > 0.5 {
        let spring = (1.0 - dt * 12.0).clamp(0.0, 1.0);
        item.toast_drag_x *= spring;
        if item.toast_drag_x.abs() < 0.8 {
            item.toast_drag_x = 0.0;
        }
    }
}

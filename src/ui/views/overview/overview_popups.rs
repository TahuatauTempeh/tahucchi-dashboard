// bottom dock popup windows for cloud logs, local console, grudges, and minecraft worlds

use crate::app::message::AppMessage;
use crate::app::state::{AppState, OverviewPopup};
use crate::domain::{LogLevel, UserProfile};
use crate::services::process::BotRunner;
use crate::ui::components::{badgePill, primaryPillBtn, secondaryPillBtn};
use crate::ui::format::{formatChannelNamed, formatTimestamp};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, CornerRadius, FontId, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui,
    Vec2,
};

// fn renderOverviewPopup(...)
// └── opens a floating bottom-anchored modal for the selected overview dock button
#[allow(clippy::too_many_arguments)]
pub(crate) fn renderOverviewPopup(
    ctx: &egui::Context,
    popup: OverviewPopup,
    state: &mut AppState,
    runner: &BotRunner,
    is_running: bool,
    theme: &ThemePalette,
    offended: &[UserProfile],
    messages: &mut Vec<AppMessage>,
) {
    let title = match popup {
        OverviewPopup::CloudLogs => "Cloud / DB Activity",
        OverviewPopup::LocalConsole => "Local Bot Console",
        OverviewPopup::Grudges => "Active Grudges",
        OverviewPopup::Worlds => "Recent Minecraft Worlds",
    };

    egui::Window::new(title)
        .id(egui::Id::new("overview_dock_popup_window"))
        .collapsible(false)
        .resizable(true)
        .title_bar(false)
        .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -48.0))
        .default_width(660.0)
        .frame(
            Frame::new()
                .fill(theme.bg_card)
                .stroke(Stroke::new(1.5_f32, theme.accent))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::same(14)),
        )
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(title)
                        .font(FontId::proportional(14.5))
                        .strong(),
                );
                if popup == OverviewPopup::LocalConsole {
                    ui.add_space(8.0);
                    if is_running {
                        if secondaryPillBtn(ui, theme, "Stop Local Bot", true).clicked() {
                            messages.push(AppMessage::StopBot);
                        }
                    } else if primaryPillBtn(ui, theme, "Start Local Bot", true).clicked() {
                        messages.push(AppMessage::StartBot);
                    }
                    ui.checkbox(&mut state.auto_scroll_logs, "Auto-scroll");
                    if secondaryPillBtn(ui, theme, "Clear", true).clicked() {
                        messages.push(AppMessage::ClearLogs);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondaryPillBtn(ui, theme, "Close", true).clicked() {
                        messages.push(AppMessage::CloseOverviewPopup);
                    }
                });
            });
            ui.add_space(8.0);

            ScrollArea::vertical()
                .id_salt("overview_popup_scroll")
                .max_height(310.0)
                .stick_to_bottom(popup == OverviewPopup::LocalConsole && state.auto_scroll_logs)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width().max(260.0));
                    match popup {
                        OverviewPopup::CloudLogs => renderCloudActivity(ui, state, theme),
                        OverviewPopup::LocalConsole => renderLocalConsole(ui, runner, theme),
                        OverviewPopup::Grudges => renderGrudges(ui, state, theme, offended, messages),
                        OverviewPopup::Worlds => renderWorlds(ui, state, theme),
                    }
                });
        });
}

// fn renderCloudActivity(ui, state, theme)
// └── lists the latest 25 synced messages from supabase or sqlite
fn renderCloudActivity(ui: &mut Ui, state: &AppState, theme: &ThemePalette) {
    if state.snapshot.messages.is_empty() {
        ui.label(
            RichText::new(
                "No recent messages in Supabase/SQLite yet. Once connected, Wispbyte & Discord chats appear here live.",
            )
            .color(theme.text_secondary),
        );
        return;
    }

    for (index, row) in state.snapshot.messages.iter().rev().take(25).rev().enumerate() {
        let is_bot = row.role == "assistant";
        let bg = if index % 2 == 0 {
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
                            RichText::new(formatChannelNamed(
                                &row.channel_id,
                                &state.snapshot.channel_names,
                            ))
                            .font(FontId::proportional(11.0))
                            .color(theme.text_secondary),
                        );
                        ui.label(
                            RichText::new(formatTimestamp(row.created_at))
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

// fn renderLocalConsole(ui, runner, theme)
// └── streams stdout/stderr lines captured from the local mac bot subprocess
fn renderLocalConsole(ui: &mut Ui, runner: &BotRunner, theme: &ThemePalette) {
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

// fn renderGrudges(ui, state, theme, offended, messages)
// └── shows users currently receiving the silent treatment with a forgive button
fn renderGrudges(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    offended: &[UserProfile],
    messages: &mut Vec<AppMessage>,
) {
    if offended.is_empty() {
        badgePill(
            ui,
            "No active grudges right now.",
            theme.bg_subtle,
            theme.success,
            theme.border,
        );
        return;
    }

    for profile in offended {
        theme.subtleFrame().show(ui, |ui| {
            ui.set_width((ui.available_width() - 4.0).max(200.0));
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if primaryPillBtn(ui, theme, "Forgive", state.snapshot.connected).clicked() {
                    messages.push(AppMessage::ForgiveUser(profile.user_id.clone()));
                }
                ui.add_space(8.0);
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.label(
                        RichText::new(&profile.display_name)
                            .strong()
                            .color(theme.warning),
                    );
                    if !profile.offended_reason.is_empty() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&profile.offended_reason)
                                    .font(FontId::proportional(11.5))
                                    .color(theme.text_secondary),
                            )
                            .wrap(),
                        );
                    }
                });
            });
        });
        ui.add_space(4.0);
    }
}

// fn renderWorlds(ui, state, theme)
// └── lists recently seen minecraft worlds and host types
fn renderWorlds(ui: &mut Ui, state: &AppState, theme: &ThemePalette) {
    if state.snapshot.worlds.is_empty() {
        ui.label(
            RichText::new("No Minecraft worlds recorded yet.").color(theme.text_secondary),
        );
        return;
    }

    for world in &state.snapshot.worlds {
        theme.subtleFrame().show(ui, |ui| {
            ui.set_width((ui.available_width() - 4.0).max(200.0));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} ({})", world.world_name, world.host_type)).strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(formatTimestamp(world.last_seen))
                            .font(FontId::proportional(11.0))
                            .color(theme.text_secondary),
                    );
                });
            });
        });
        ui.add_space(4.0);
    }
}

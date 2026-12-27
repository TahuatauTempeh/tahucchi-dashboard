// overview tab combining the live2d hero stage, kpi strip, mascot widget, and popup docks

mod live2d_assets;
mod live2d_hero;
mod mascot_widget;
mod overview_popups;

pub(crate) use live2d_assets::{
    live2d_annoyed_sfx, live2d_poke_sfx, live2d_voice_clips, ui_click_sfx,
};

use crate::app::message::AppMessage;
use crate::app::state::{AppState, OverviewPopup};
use crate::services::process::BotRunner;
use crate::ui::components::{drawKpiCard, primaryPillBtn, secondaryPillBtn};
use crate::ui::format::formatNumber;
use crate::ui::theme::ThemePalette;
use eframe::egui::{Align, FontId, Layout, RichText, ScrollArea, Ui};

// fn render(ui, state, runner, is_running, theme, messages)
// └── renders the scrollable overview dashboard and any open bottom dock popup
pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    runner: &BotRunner,
    is_running: bool,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let today_tokens: i64 = state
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
    let offended: Vec<_> = state
        .snapshot
        .profiles
        .iter()
        .filter(|profile| profile.is_offended)
        .cloned()
        .collect();
    let grudges_count = offended.len();

    ScrollArea::vertical()
        .id_salt("overview_main_scroll")
        .show(ui, |ui| {
            ui.set_width(ui.available_width().max(300.0));

            live2d_hero::renderLive2dHero(ui, state, theme, messages);
            ui.add_space(12.0);

            ui.columns(4, |cols| {
                drawKpiCard(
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
                drawKpiCard(
                    &mut cols[1],
                    theme,
                    "TODAY'S TOKENS",
                    formatNumber(today_tokens),
                    &format!("{} API requests today", formatNumber(today_requests)),
                    theme.success,
                );
                drawKpiCard(
                    &mut cols[2],
                    theme,
                    "SAVED MESSAGES",
                    formatNumber(state.snapshot.total_messages_count),
                    "Across Discord & Minecraft",
                    theme.text_primary,
                );
                drawKpiCard(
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

            theme.cardFrame().show(ui, |ui| {
                ui.set_width((ui.available_width() - 4.0).max(260.0));
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Quick Pop-Up Docks")
                                .font(FontId::proportional(13.0))
                                .strong(),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            let dock_items = [
                                (
                                    OverviewPopup::CloudLogs,
                                    format!("Cloud / DB Logs ({})", state.snapshot.messages.len()),
                                ),
                                (OverviewPopup::LocalConsole, "Local Console".to_string()),
                                (
                                    OverviewPopup::Grudges,
                                    format!("Active Grudges ({grudges_count})"),
                                ),
                                (
                                    OverviewPopup::Worlds,
                                    format!("MC Worlds ({})", state.snapshot.worlds.len()),
                                ),
                            ];
                            for (kind, label) in dock_items {
                                let active = state.overview_popup == Some(kind);
                                let response = if active {
                                    primaryPillBtn(ui, theme, &label, true)
                                } else {
                                    secondaryPillBtn(ui, theme, &label, true)
                                };
                                if response.clicked() {
                                    messages.push(AppMessage::ToggleOverviewPopup(kind));
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Click any dock button above to pop up logs, grudges, or worlds.",
                            )
                            .font(FontId::proportional(11.0))
                            .color(theme.text_secondary),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        mascot_widget::renderMascotWidget(ui, state, theme);
                    });
                });
            });
        });

    if let Some(popup) = state.overview_popup {
        overview_popups::renderOverviewPopup(
            ui.ctx(),
            popup,
            state,
            runner,
            is_running,
            theme,
            &offended,
            messages,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::live2d_assets::{
        live2d_annoyed_sfx, live2d_poke_sfx, live2d_portrait_gif, live2d_speeches,
        live2d_voice_clips, ui_click_sfx,
    };
    use crate::services::mascot::decodeGifFrames;

    #[test]
    fn live2d_gif_voice_and_sfx_assets_decode_cleanly() {
        let frames =
            decodeGifFrames(live2d_portrait_gif).expect("bundled tahucchi_live2d.gif should decode");
        assert!(frames.len() >= 20, "expected animated GIF with >= 20 frames");
        for (i, frame) in frames.iter().enumerate() {
            assert_eq!(frame.width, 100, "frame {i} width mismatch");
            assert_eq!(frame.height, 50, "frame {i} height mismatch");
            assert!(frame.delay_ms > 0, "frame {i} delay should be positive");
            assert_eq!(frame.rgba.len(), 100 * 50 * 4, "frame {i} rgba size mismatch");
        }
        assert_eq!(live2d_voice_clips.len(), live2d_speeches.len());
        for (i, clip) in live2d_voice_clips.iter().enumerate() {
            assert!(!clip.is_empty(), "voice clip {i} should not be empty");
            assert!(
                clip.starts_with(b"OggS"),
                "voice clip {i} should be OGG Opus"
            );
        }
        assert!(live2d_poke_sfx.starts_with(b"OggS"));
        assert!(live2d_annoyed_sfx.starts_with(b"OggS"));
        assert!(ui_click_sfx.starts_with(b"OggS"));
    }
}

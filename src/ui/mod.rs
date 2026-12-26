// root ui orchestrator drawing header, music drawer, active view, overlays, and cursor

pub mod components;
pub mod effects;
pub mod fonts;
pub mod format;
pub mod header_panel;
pub mod help_modal;
pub mod theme;
pub mod views;

use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route};
use crate::services::audio::MusicPlayer;
use crate::services::process::BotRunner;
use crate::ui::components::{
    renderNotificationsPopup, renderRadialNav, renderSyncLoadingScreen, renderTopToasts,
};
use crate::ui::effects::UiEffects;
use crate::ui::theme::themeByName;
use eframe::egui::{self, Frame, Margin};

// fn render(ctx, state, runner, music, effects, is_running)
// └── renders one complete gui frame and returns every emitted app message
pub fn render(
    ctx: &egui::Context,
    state: &mut AppState,
    runner: &BotRunner,
    music: &MusicPlayer,
    effects: &mut UiEffects,
    is_running: bool,
) -> Vec<AppMessage> {
    let palette = themeByName(&state.config.theme);
    palette.applyVisuals(ctx);
    effects.update(ctx, state.active_route, state.startup_sync_pending);

    let mut messages = Vec::new();
    let header_reveal = effects.header_reveal();
    let workspace_reveal = effects.workspace_reveal();
    let bottom_reveal = effects.bottom_reveal();
    let radial_reveal = effects.radial_reveal();
    let unread_count = state.unread_notification_count();
    let refresh_progress = effects.refresh_progress();

    // top header bar with brand logo and right-aligned action icons
    header_panel::renderTopHeader(
        ctx,
        state,
        palette,
        header_reveal,
        refresh_progress,
        unread_count,
        &mut messages,
    );

    // collapsible bottom background music player bar
    header_panel::renderMusicBar(ctx, state, music, palette, bottom_reveal, &mut messages);

    // main workspace routing with bubbly transition slide and opacity reveal
    egui::CentralPanel::default()
        .frame(
            Frame::new().fill(palette.bg_app).inner_margin(Margin {
                left: 66,
                right: 16,
                top: 12,
                bottom: 12,
            }),
        )
        .show(ctx, |ui| {
            effects.paint_decorative_shapes(ui, palette);

            let slide = effects.route_slide_offset() + (1.0 - workspace_reveal) * 32.0;
            let pop_opacity = effects.route_pop_opacity() * workspace_reveal;
            if slide > 0.1 {
                ui.add_space(slide);
            }

            ui.scope(|ui| {
                ui.multiply_opacity(pop_opacity);
                match state.active_route {
                    Route::Overview => {
                        views::overview::render(ui, state, runner, is_running, palette, &mut messages);
                    }
                    Route::Chats => views::chats::render(ui, state, palette, &mut messages),
                    Route::Customize => views::customize::render(ui, state, palette, &mut messages),
                    Route::Servers => views::servers::render(ui, state, palette, &mut messages),
                    Route::Usage => views::usage::render(ui, state, palette, &mut messages),
                    Route::Settings => views::settings::render(ui, state, palette, &mut messages),
                }
            });
        });

    // left-edge semi-circle radial tab menu
    renderRadialNav(ctx, state, palette, radial_reveal, &mut messages);

    // notification center popup and swipeable top toast
    renderNotificationsPopup(ctx, state, palette, &mut messages);
    if !state.startup_sync_pending {
        renderTopToasts(ctx, state, palette, &mut messages);
    }

    // per-page contextual help dialog
    if state.show_help_modal {
        help_modal::renderPageHelpModal(ctx, state.active_route, palette, &mut messages);
    }

    // fullscreen startup wispbyte sync loading screen
    renderSyncLoadingScreen(ctx, state, palette, &mut messages);

    // foreground click sparks, reveal rings, and custom pixel mouse cursor
    effects.paint_overlay(ctx, palette);
    effects.paint_pixel_cursor(ctx, palette, state.config.custom_pixel_cursor);

    messages
}

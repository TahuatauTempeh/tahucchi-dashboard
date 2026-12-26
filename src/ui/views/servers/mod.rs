// unified servers view drilling down into channel history and user profiles

mod channel_history;
mod server_cards;
mod user_profiles;

use crate::app::message::AppMessage;
use crate::app::state::{AppState, ServerSubView};
use crate::ui::components::{primaryPillBtn, secondaryPillBtn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{Align, FontId, Layout, RichText, Ui};

// fn render(ui, state, theme, messages)
// └── shows either the server card picker or the selected server's history/users switcher
pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    server_cards::syncGuildIconTextures(ui.ctx(), state);
    let entries = server_cards::buildServerEntries(state);

    let Some(selected_id) = state.selected_server_id.clone() else {
        server_cards::renderServerPicker(ui, state, theme, &entries, messages);
        return;
    };

    let server_name = entries
        .iter()
        .find(|entry| entry.id == selected_id)
        .map(|entry| entry.name.clone())
        .unwrap_or_else(|| "Server".to_string());

    theme.cardFrame().show(ui, |ui| {
        ui.set_width((ui.available_width() - 4.0).max(200.0));
        ui.horizontal(|ui| {
            if secondaryPillBtn(ui, theme, "< Servers", true).clicked() {
                messages.push(AppMessage::SelectServer(None));
            }
            ui.add_space(6.0);
            let icon_texture = state.guild_icon_textures.get(&selected_id);
            server_cards::drawServerIcon(ui, icon_texture, &server_name, 26.0, theme);
            ui.add_space(6.0);
            ui.label(
                RichText::new(&server_name)
                    .font(FontId::proportional(15.0))
                    .strong(),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let users_active = state.server_sub_view == ServerSubView::Users;
                if (if users_active {
                    primaryPillBtn(ui, theme, "Users", true)
                } else {
                    secondaryPillBtn(ui, theme, "Users", true)
                })
                .clicked()
                {
                    messages.push(AppMessage::SetServerSubView(ServerSubView::Users));
                }

                let history_active = state.server_sub_view == ServerSubView::History;
                if (if history_active {
                    primaryPillBtn(ui, theme, "History", true)
                } else {
                    secondaryPillBtn(ui, theme, "History", true)
                })
                .clicked()
                {
                    messages.push(AppMessage::SetServerSubView(ServerSubView::History));
                }
            });
        });
    });

    ui.add_space(10.0);

    let (allowed_channels, allowed_users) = server_cards::computeServerFilters(state, &selected_id);
    match state.server_sub_view {
        ServerSubView::History => {
            channel_history::renderFiltered(ui, state, theme, messages, allowed_channels.as_ref());
        }
        ServerSubView::Users => {
            user_profiles::renderFiltered(ui, state, theme, messages, allowed_users.as_ref());
        }
    }
}

// --- FILE PURPOSE ---
// Unified Servers tab combining Discord server cards (plus Minecraft, DMs & Local Terminal)
// with a drill-down switcher between channel History and User Profiles.

use crate::app::message::AppMessage;
use crate::app::state::{AppState, ServerSubView};
use crate::ui::components::{badge_pill, primary_pill_btn, secondary_pill_btn};
use crate::ui::theme::ThemePalette;
use crate::ui::views::{history, profiles};
use eframe::egui::{
    self, Align, ColorImage, CornerRadius, FontId, Layout, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, TextureHandle, TextureOptions, Ui, Vec2,
};
use std::collections::HashSet;

struct ServerEntry {
    id: String,
    name: String,
    channel_count: usize,
    user_count: usize,
    is_local: bool,
}

pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    sync_guild_icon_textures(ui.ctx(), state);

    let entries = build_server_entries(state);

    // If user hasn't picked a server yet, show the server picker list
    let Some(sel_id) = state.selected_server_id.clone() else {
        render_server_picker(ui, state, theme, &entries, messages);
        return;
    };

    let selected_entry = entries.iter().find(|e| e.id == sel_id);
    let server_name = selected_entry
        .map(|e| e.name.clone())
        .unwrap_or_else(|| "Server".to_string());

    // Top Server Context Bar: [< Servers]  [Icon] Server Name      [History] [Users]
    theme.card_frame().show(ui, |ui| {
        ui.set_width((ui.available_width() - 4.0).max(200.0));
        ui.horizontal(|ui| {
            if secondary_pill_btn(ui, theme, "< Servers", true).clicked() {
                messages.push(AppMessage::SelectServer(None));
            }
            ui.add_space(6.0);
            let icon_tex = state.guild_icon_textures.get(&sel_id);
            draw_server_icon(ui, icon_tex, &server_name, 26.0, theme);
            ui.add_space(6.0);
            ui.label(
                RichText::new(&server_name)
                    .font(FontId::proportional(15.0))
                    .strong(),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let users_active = state.server_sub_view == ServerSubView::Users;
                if (if users_active {
                    primary_pill_btn(ui, theme, "Users", true)
                } else {
                    secondary_pill_btn(ui, theme, "Users", true)
                })
                .clicked()
                {
                    messages.push(AppMessage::SetServerSubView(ServerSubView::Users));
                }

                let hist_active = state.server_sub_view == ServerSubView::History;
                if (if hist_active {
                    primary_pill_btn(ui, theme, "History", true)
                } else {
                    secondary_pill_btn(ui, theme, "History", true)
                })
                .clicked()
                {
                    messages.push(AppMessage::SetServerSubView(ServerSubView::History));
                }
            });
        });
    });

    ui.add_space(10.0);

    let (allowed_channels, allowed_users) = compute_server_filters(state, &sel_id);
    match state.server_sub_view {
        ServerSubView::History => {
            history::render_filtered(ui, state, theme, messages, allowed_channels.as_ref());
        }
        ServerSubView::Users => {
            profiles::render_filtered(ui, state, theme, messages, allowed_users.as_ref());
        }
    }
}

fn render_server_picker(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    entries: &[ServerEntry],
    messages: &mut Vec<AppMessage>,
) {
    theme.card_frame().show(ui, |ui| {
        ui.set_width((ui.available_width() - 4.0).max(200.0));
        ui.set_height((ui.available_height() - 28.0).max(220.0));
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Servers & Spaces")
                    .font(FontId::proportional(16.0))
                    .strong(),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(
                    "Pick a Discord server or local workspace to inspect its channel history and interacted users.",
                )
                .font(FontId::proportional(12.0))
                .color(theme.text_secondary),
            );
            ui.add_space(12.0);

            ScrollArea::vertical()
                .id_salt("servers_picker_scroll")
                .show(ui, |ui| {
                    ui.set_width(ui.available_width().max(200.0));
                    if entries.is_empty() {
                        ui.label(
                            RichText::new(
                                "No Discord servers or local sessions found yet. Connect Supabase/SQLite or verify DISCORD_TOKEN in Settings.",
                            )
                            .color(theme.text_secondary),
                        );
                        return;
                    }

                    for entry in entries {
                        let tex = state.guild_icon_textures.get(&entry.id);
                        if draw_server_card(ui, theme, entry, tex) {
                            messages.push(AppMessage::SelectServer(Some(entry.id.clone())));
                        }
                        ui.add_space(8.0);
                    }
                });
        });
    });
}

fn draw_server_card(
    ui: &mut Ui,
    theme: &ThemePalette,
    entry: &ServerEntry,
    tex: Option<&TextureHandle>,
) -> bool {
    let row_w = (ui.available_width() - 4.0).max(200.0);
    let desired = Vec2::new(row_w, 68.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let fill = if resp.hovered() {
            theme.select_bg
        } else {
            theme.bg_subtle
        };
        let stroke = if resp.hovered() {
            Stroke::new(1.0_f32, theme.accent)
        } else {
            Stroke::new(1.0_f32, theme.border)
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(12), fill);
        ui.painter()
            .rect_stroke(rect, CornerRadius::same(12), stroke, StrokeKind::Inside);

        let inner = rect.shrink2(Vec2::new(14.0, 10.0));
        ui.allocate_new_ui(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                draw_server_icon(ui, tex, &entry.name, 42.0, theme);
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&entry.name)
                                .font(FontId::proportional(14.5))
                                .strong()
                                .color(theme.text_primary),
                        );
                        if entry.is_local {
                            badge_pill(
                                ui,
                                "Local / MC",
                                theme.bg_card,
                                theme.text_secondary,
                                theme.border,
                            );
                        } else {
                            badge_pill(
                                ui,
                                "Discord Server",
                                theme.bg_card,
                                theme.accent,
                                theme.border,
                            );
                        }
                    });
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(format!(
                            "{} channel(s) logged  •  {} interacted user(s)",
                            entry.channel_count, entry.user_count
                        ))
                        .font(FontId::proportional(11.5))
                        .color(theme.text_secondary),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new("Open >")
                            .font(FontId::proportional(12.5))
                            .strong()
                            .color(if resp.hovered() {
                                theme.accent
                            } else {
                                theme.text_secondary
                            }),
                    );
                });
            },
        );
    }

    resp.clicked()
}

fn draw_server_icon(
    ui: &mut Ui,
    texture: Option<&TextureHandle>,
    name: &str,
    size: f32,
    theme: &ThemePalette,
) {
    let radius_u8 = ((size * 0.5).round() as u8).max(4);
    if let Some(tex) = texture {
        let img = egui::Image::from_texture((tex.id(), Vec2::splat(size)))
            .corner_radius(CornerRadius::same(radius_u8));
        let resp = ui.add(img);
        ui.painter().circle_stroke(
            resp.rect.center(),
            size * 0.5,
            Stroke::new(1.5_f32, theme.accent),
        );
    } else {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), size * 0.5, theme.select_bg);
        ui.painter()
            .circle_stroke(rect.center(), size * 0.5, Stroke::new(1.5_f32, theme.border));
        let initial: String = name
            .chars()
            .next()
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_else(|| "S".to_string());
        let galley = ui.painter().layout_no_wrap(
            initial,
            FontId::proportional((size * 0.45).max(11.0)),
            theme.accent,
        );
        ui.painter().galley(
            egui::Pos2::new(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            theme.accent,
        );
    }
}

fn sync_guild_icon_textures(ctx: &egui::Context, state: &mut AppState) {
    for guild in &state.snapshot.guilds {
        if state.guild_icon_textures.contains_key(&guild.guild_id) {
            continue;
        }
        if let Some((w, h, rgba)) = &guild.icon_rgba {
            let color_image = ColorImage::from_rgba_unmultiplied([*w, *h], rgba);
            let handle = ctx.load_texture(
                format!("guild_icon_{}", guild.guild_id),
                color_image,
                TextureOptions::LINEAR,
            );
            state
                .guild_icon_textures
                .insert(guild.guild_id.clone(), handle);
        }
    }
}

fn build_server_entries(state: &AppState) -> Vec<ServerEntry> {
    let mut entries = Vec::new();
    let known_guild_ids: HashSet<&str> = state
        .snapshot
        .guilds
        .iter()
        .map(|g| g.guild_id.as_str())
        .collect();

    if state.snapshot.guilds.is_empty() {
        let mut ch_set = HashSet::new();
        for msg in &state.snapshot.messages {
            ch_set.insert(msg.channel_id.as_str());
        }
        if !ch_set.is_empty() || !state.snapshot.profiles.is_empty() {
            entries.push(ServerEntry {
                id: "__all__".to_string(),
                name: "All Discord Channels & Local".to_string(),
                channel_count: ch_set.len(),
                user_count: state.snapshot.profiles.len(),
                is_local: false,
            });
        }
        return entries;
    }

    for guild in &state.snapshot.guilds {
        let mut ch_set = HashSet::new();
        for msg in &state.snapshot.messages {
            if state.snapshot.channel_guilds.get(&msg.channel_id) == Some(&guild.guild_id) {
                ch_set.insert(msg.channel_id.as_str());
            }
        }
        let user_count = if guild.member_ids.is_empty() {
            state.snapshot.profiles.len()
        } else {
            let member_set: HashSet<&str> =
                guild.member_ids.iter().map(String::as_str).collect();
            state
                .snapshot
                .profiles
                .iter()
                .filter(|p| member_set.contains(p.user_id.as_str()))
                .count()
        };
        entries.push(ServerEntry {
            id: guild.guild_id.clone(),
            name: guild.name.clone(),
            channel_count: ch_set.len(),
            user_count,
            is_local: false,
        });
    }

    let mut local_channels = HashSet::new();
    for msg in &state.snapshot.messages {
        let in_known_guild = state
            .snapshot
            .channel_guilds
            .get(&msg.channel_id)
            .is_some_and(|gid| known_guild_ids.contains(gid.as_str()));
        if !in_known_guild {
            local_channels.insert(msg.channel_id.as_str());
        }
    }
    if !local_channels.is_empty() {
        entries.push(ServerEntry {
            id: "__local__".to_string(),
            name: "Minecraft, DMs & Local Terminal".to_string(),
            channel_count: local_channels.len(),
            user_count: state.snapshot.profiles.len(),
            is_local: true,
        });
    }

    entries
}

fn compute_server_filters(
    state: &AppState,
    server_id: &str,
) -> (Option<HashSet<String>>, Option<HashSet<String>>) {
    if server_id == "__all__" {
        return (None, None);
    }

    if server_id == "__local__" {
        let known_guild_ids: HashSet<&str> = state
            .snapshot
            .guilds
            .iter()
            .map(|g| g.guild_id.as_str())
            .collect();
        let mut chs = HashSet::new();
        for msg in &state.snapshot.messages {
            let in_known = state
                .snapshot
                .channel_guilds
                .get(&msg.channel_id)
                .is_some_and(|gid| known_guild_ids.contains(gid.as_str()));
            if !in_known {
                chs.insert(msg.channel_id.clone());
            }
        }
        return (Some(chs), None);
    }

    let mut chs = HashSet::new();
    for msg in &state.snapshot.messages {
        if state.snapshot.channel_guilds.get(&msg.channel_id).map(String::as_str) == Some(server_id)
        {
            chs.insert(msg.channel_id.clone());
        }
    }

    let users = state
        .snapshot
        .guilds
        .iter()
        .find(|g| g.guild_id == server_id)
        .and_then(|g| {
            if g.member_ids.is_empty() {
                None
            } else {
                Some(g.member_ids.iter().cloned().collect::<HashSet<String>>())
            }
        });

    (Some(chs), users)
}

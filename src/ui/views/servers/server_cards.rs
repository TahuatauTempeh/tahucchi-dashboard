// discord server picker cards, guild icon loader, and channel/user filter builder

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::ui::components::badgePill;
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, ColorImage, CornerRadius, FontId, Layout, Pos2, RichText, ScrollArea, Sense,
    Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, Vec2,
};
use std::collections::HashSet;

// summary entry displayed as one selectable server or local workspace card
pub(crate) struct ServerEntry {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) channel_count: usize,
    pub(crate) user_count: usize,
    pub(crate) is_local: bool,
}

// fn renderServerPicker(ui, state, theme, entries, messages)
// └── renders the scrollable list of discord servers and local workspaces
pub(crate) fn renderServerPicker(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    entries: &[ServerEntry],
    messages: &mut Vec<AppMessage>,
) {
    theme.cardFrame().show(ui, |ui| {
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
                        let texture = state.guild_icon_textures.get(&entry.id);
                        if drawServerCard(ui, theme, entry, texture) {
                            messages.push(AppMessage::SelectServer(Some(entry.id.clone())));
                        }
                        ui.add_space(8.0);
                    }
                });
        });
    });
}

// fn drawServerCard(ui, theme, entry, texture)
// └── renders one clickable server card with circular icon, badge, and counts
fn drawServerCard(
    ui: &mut Ui,
    theme: &ThemePalette,
    entry: &ServerEntry,
    texture: Option<&TextureHandle>,
) -> bool {
    let row_w = (ui.available_width() - 4.0).max(200.0);
    let desired = Vec2::new(row_w, 68.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let fill = if response.hovered() {
            theme.select_bg
        } else {
            theme.bg_subtle
        };
        let stroke = if response.hovered() {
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
                drawServerIcon(ui, texture, &entry.name, 42.0, theme);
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
                            badgePill(
                                ui,
                                "Local / MC",
                                theme.bg_card,
                                theme.text_secondary,
                                theme.border,
                            );
                        } else {
                            badgePill(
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
                            .color(if response.hovered() {
                                theme.accent
                            } else {
                                theme.text_secondary
                            }),
                    );
                });
            },
        );
    }

    response.clicked()
}

// fn drawServerIcon(ui, texture, name, size, theme)
// └── renders a circular server icon texture or an initial-letter fallback circle
pub(crate) fn drawServerIcon(
    ui: &mut Ui,
    texture: Option<&TextureHandle>,
    name: &str,
    size: f32,
    theme: &ThemePalette,
) {
    let radius_u8 = ((size * 0.5).round() as u8).max(4);
    if let Some(tex) = texture {
        let image = egui::Image::from_texture((tex.id(), Vec2::splat(size)))
            .corner_radius(CornerRadius::same(radius_u8));
        let response = ui.add(image);
        ui.painter().circle_stroke(
            response.rect.center(),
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
            .map(|ch| ch.to_uppercase().collect())
            .unwrap_or_else(|| "S".to_string());
        let galley = ui.painter().layout_no_wrap(
            initial,
            FontId::proportional((size * 0.45).max(11.0)),
            theme.accent,
        );
        ui.painter().galley(
            Pos2::new(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            theme.accent,
        );
    }
}

// fn syncGuildIconTextures(ctx, state)
// └── uploads newly resolved discord guild icon bitmaps into egui textures once
pub(crate) fn syncGuildIconTextures(ctx: &egui::Context, state: &mut AppState) {
    for guild in &state.snapshot.guilds {
        if state.guild_icon_textures.contains_key(&guild.guild_id) {
            continue;
        }
        if let Some((width, height, rgba)) = &guild.icon_rgba {
            let color_image = ColorImage::from_rgba_unmultiplied([*width, *height], rgba);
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

// fn buildServerEntries(state)
// └── builds server cards from fetched discord guilds plus any local or minecraft channels
pub(crate) fn buildServerEntries(state: &AppState) -> Vec<ServerEntry> {
    let mut entries = Vec::new();
    let known_guild_ids: HashSet<&str> = state
        .snapshot
        .guilds
        .iter()
        .map(|guild| guild.guild_id.as_str())
        .collect();

    if state.snapshot.guilds.is_empty() {
        let mut channels = HashSet::new();
        for message in &state.snapshot.messages {
            channels.insert(message.channel_id.as_str());
        }
        if !channels.is_empty() || !state.snapshot.profiles.is_empty() {
            entries.push(ServerEntry {
                id: "__all__".to_string(),
                name: "All Discord Channels & Local".to_string(),
                channel_count: channels.len(),
                user_count: state.snapshot.profiles.len(),
                is_local: false,
            });
        }
        return entries;
    }

    for guild in &state.snapshot.guilds {
        let mut channels = HashSet::new();
        for message in &state.snapshot.messages {
            if state.snapshot.channel_guilds.get(&message.channel_id) == Some(&guild.guild_id) {
                channels.insert(message.channel_id.as_str());
            }
        }
        let user_count = if guild.member_ids.is_empty() {
            state.snapshot.profiles.len()
        } else {
            let members: HashSet<&str> = guild.member_ids.iter().map(String::as_str).collect();
            state
                .snapshot
                .profiles
                .iter()
                .filter(|profile| members.contains(profile.user_id.as_str()))
                .count()
        };
        entries.push(ServerEntry {
            id: guild.guild_id.clone(),
            name: guild.name.clone(),
            channel_count: channels.len(),
            user_count,
            is_local: false,
        });
    }

    let mut local_channels = HashSet::new();
    for message in &state.snapshot.messages {
        let in_known = state
            .snapshot
            .channel_guilds
            .get(&message.channel_id)
            .is_some_and(|guild_id| known_guild_ids.contains(guild_id.as_str()));
        if !in_known {
            local_channels.insert(message.channel_id.as_str());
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

// fn computeServerFilters(state, server_id)
// └── returns optional allowed channel and user id sets scoped to the selected server
pub(crate) fn computeServerFilters(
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
            .map(|guild| guild.guild_id.as_str())
            .collect();
        let mut channels = HashSet::new();
        for message in &state.snapshot.messages {
            let in_known = state
                .snapshot
                .channel_guilds
                .get(&message.channel_id)
                .is_some_and(|guild_id| known_guild_ids.contains(guild_id.as_str()));
            if !in_known {
                channels.insert(message.channel_id.clone());
            }
        }
        return (Some(channels), None);
    }

    let mut channels = HashSet::new();
    for message in &state.snapshot.messages {
        if state
            .snapshot
            .channel_guilds
            .get(&message.channel_id)
            .map(String::as_str)
            == Some(server_id)
        {
            channels.insert(message.channel_id.clone());
        }
    }

    let users = state
        .snapshot
        .guilds
        .iter()
        .find(|guild| guild.guild_id == server_id)
        .and_then(|guild| {
            if guild.member_ids.is_empty() {
                None
            } else {
                Some(guild.member_ids.iter().cloned().collect::<HashSet<String>>())
            }
        });

    (Some(channels), users)
}

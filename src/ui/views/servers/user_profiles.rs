// discord user profiles viewer with avatars, descriptions, grudge actions, and traits dropdown

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::app::update::splitTraits;
use crate::domain::{DiscordUserMeta, UserProfile};
use crate::ui::components::{badgePill, primaryPillBtn, secondaryPillBtn};
use crate::ui::format::{formatNumber, formatTimestamp, truncateCharacters};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, Pos2, RichText,
    ScrollArea, Sense, Stroke, StrokeKind, TextEdit, TextureHandle, TextureOptions, Ui, Vec2,
};
use std::collections::HashSet;

// fn renderFiltered(ui, state, theme, messages, user_filter)
// └── renders the user list sidebar and detailed discord profile card with traits dropdown
pub(crate) fn renderFiltered(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
    user_filter: Option<&HashSet<String>>,
) {
    let visible_profiles: Vec<UserProfile> = state
        .snapshot
        .profiles
        .iter()
        .filter(|profile| user_filter.is_none_or(|allowed| allowed.contains(&profile.user_id)))
        .cloned()
        .collect();

    if let Some(selected) = &state.selected_user_id {
        if !visible_profiles.iter().any(|profile| &profile.user_id == selected) {
            state.selected_user_id = visible_profiles.first().map(|profile| profile.user_id.clone());
        }
    } else {
        state.selected_user_id = visible_profiles.first().map(|profile| profile.user_id.clone());
    }

    syncAvatarTextures(ui.ctx(), state);

    let avail_w = ui.available_width().max(540.0);
    let avail_h = ui.available_height().max(260.0);
    let gap = 10.0_f32;
    let sidebar_w = 248.0_f32;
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
                                    if visible_profiles.is_empty() {
                                        ui.label(
                                            RichText::new("No user profiles found for this server.")
                                                .color(theme.text_secondary),
                                        );
                                    }
                                    for profile in &visible_profiles {
                                        let discord =
                                            state.snapshot.discord_users.get(&profile.user_id);
                                        let display = resolvedDisplayName(profile, discord);
                                        let selected = state.selected_user_id.as_deref()
                                            == Some(profile.user_id.as_str());
                                        let ring = discordAccentOr(discord, profile, theme);
                                        let texture = state.avatar_textures.get(&profile.user_id);

                                        if drawSidebarUserRow(
                                            ui,
                                            theme,
                                            profile,
                                            discord,
                                            &display,
                                            texture,
                                            ring,
                                            selected,
                                        ) {
                                            messages.push(AppMessage::SelectUser(
                                                profile.user_id.clone(),
                                            ));
                                        }
                                        ui.add_space(3.0);
                                    }
                                });
                        });
                    });
            },
        );

        ui.add_space(gap);

        let selected_profile: Option<UserProfile> = state
            .selected_user_id
            .as_ref()
            .and_then(|id| visible_profiles.iter().find(|profile| &profile.user_id == id))
            .cloned();

        ui.allocate_ui_with_layout(
            Vec2::new(detail_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.cardFrame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(200.0));
                    ui.set_height((avail_h - 28.0).max(200.0));

                    ScrollArea::vertical()
                        .id_salt("profile_detail_scroll")
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().max(180.0));
                            let Some(profile) = selected_profile else {
                                ui.label(
                                    RichText::new(
                                        "Select a user profile to inspect Discord info and traits.",
                                    )
                                    .color(theme.text_secondary),
                                );
                                return;
                            };

                            let discord = state.snapshot.discord_users.get(&profile.user_id);
                            let display_name = resolvedDisplayName(&profile, discord);
                            let username = resolvedUsername(&profile, discord);
                            let is_bot = discord.is_some_and(|meta| meta.is_bot);
                            let accent_ring = discordAccentOr(discord, &profile, theme);
                            let avatar_texture = state.avatar_textures.get(&profile.user_id);
                            let traits = splitTraits(&profile.traits);

                            Frame::new()
                                .fill(theme.bg_subtle)
                                .stroke(Stroke::new(1.0_f32, theme.border))
                                .corner_radius(CornerRadius::same(12))
                                .inner_margin(Margin::same(12))
                                .show(ui, |ui| {
                                    ui.set_width((ui.available_width() - 4.0).max(160.0));
                                    ui.vertical(|ui| {
                                        let banner_w = ui.available_width().max(120.0);
                                        let (banner_rect, _) = ui.allocate_exact_size(
                                            Vec2::new(banner_w, 24.0),
                                            Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            banner_rect,
                                            CornerRadius::same(8),
                                            accent_ring.gamma_multiply(0.28),
                                        );

                                        ui.add_space(10.0);
                                        ui.horizontal_top(|ui| {
                                            drawAvatar(
                                                ui,
                                                avatar_texture,
                                                &display_name,
                                                64.0,
                                                accent_ring,
                                                theme,
                                            );
                                            ui.add_space(12.0);
                                            ui.vertical(|ui| {
                                                ui.horizontal_wrapped(|ui| {
                                                    ui.label(
                                                        RichText::new(&display_name)
                                                            .font(FontId::proportional(18.0))
                                                            .strong(),
                                                    );
                                                    if profile.is_creator {
                                                        badgePill(
                                                            ui,
                                                            "Creator",
                                                            theme.select_bg,
                                                            theme.accent,
                                                            theme.accent,
                                                        );
                                                    }
                                                    if is_bot {
                                                        badgePill(
                                                            ui,
                                                            "Discord Bot",
                                                            theme.select_bg,
                                                            theme.accent,
                                                            theme.border,
                                                        );
                                                    }
                                                    if profile.is_offended {
                                                        badgePill(
                                                            ui,
                                                            "Grudge Active",
                                                            theme.bg_card,
                                                            theme.warning,
                                                            theme.warning,
                                                        );
                                                    }
                                                });
                                                ui.add_space(2.0);
                                                ui.label(
                                                    RichText::new(format!(
                                                        "@{username}  •  ID: {}",
                                                        profile.user_id
                                                    ))
                                                    .font(FontId::proportional(12.0))
                                                    .color(theme.text_secondary),
                                                );
                                                ui.add_space(6.0);
                                                ui.horizontal_wrapped(|ui| {
                                                    badgePill(
                                                        ui,
                                                        &format!(
                                                            "Messages: {}",
                                                            formatNumber(profile.message_count)
                                                        ),
                                                        theme.bg_card,
                                                        theme.text_primary,
                                                        theme.border,
                                                    );
                                                    badgePill(
                                                        ui,
                                                        &format!(
                                                            "Last Seen: {}",
                                                            formatTimestamp(profile.last_seen)
                                                        ),
                                                        theme.bg_card,
                                                        theme.text_primary,
                                                        theme.border,
                                                    );
                                                    badgePill(
                                                        ui,
                                                        &format!("Traits: {}", traits.len()),
                                                        theme.bg_card,
                                                        theme.accent,
                                                        theme.border,
                                                    );
                                                });
                                            });
                                        });
                                    });
                                });

                            ui.add_space(10.0);

                            theme.subtleFrame().show(ui, |ui| {
                                ui.set_width((ui.available_width() - 4.0).max(160.0));
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("About")
                                            .font(FontId::proportional(12.5))
                                            .strong()
                                            .color(theme.text_secondary),
                                    );
                                    ui.add_space(3.0);
                                    let description =
                                        buildShortDescription(&profile, is_bot, &traits);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(description).color(theme.text_primary),
                                        )
                                        .wrap(),
                                    );
                                });
                            });

                            if profile.is_offended {
                                ui.add_space(10.0);
                                theme.subtleFrame().show(ui, |ui| {
                                    ui.set_width((ui.available_width() - 4.0).max(160.0));
                                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                        if primaryPillBtn(
                                            ui,
                                            theme,
                                            "Forgive Grudge",
                                            state.snapshot.connected,
                                        )
                                        .clicked()
                                        {
                                            messages.push(AppMessage::ForgiveUser(
                                                profile.user_id.clone(),
                                            ));
                                        }
                                        ui.add_space(8.0);
                                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "Silent Treatment Reason: {}",
                                                        if profile.offended_reason.is_empty() {
                                                            "unspecified"
                                                        } else {
                                                            &profile.offended_reason
                                                        }
                                                    ))
                                                    .color(theme.warning)
                                                    .strong(),
                                                )
                                                .wrap(),
                                            );
                                        });
                                    });
                                });
                            }

                            ui.add_space(12.0);

                            Frame::new()
                                .fill(theme.bg_subtle)
                                .stroke(Stroke::new(1.0_f32, theme.border))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_width((ui.available_width() - 4.0).max(160.0));
                                    ui.vertical(|ui| {
                                        let arrow = if state.traits_expanded { "v" } else { ">" };
                                        let header_label = format!(
                                            "[{arrow}] Remembered Traits ({})",
                                            traits.len()
                                        );
                                        let header_btn = egui::Button::new(
                                            RichText::new(header_label)
                                                .font(FontId::proportional(13.0))
                                                .strong()
                                                .color(theme.text_primary),
                                        )
                                        .fill(theme.bg_card)
                                        .stroke(Stroke::new(1.0_f32, theme.border))
                                        .corner_radius(CornerRadius::same(8))
                                        .min_size(Vec2::new(ui.available_width().max(140.0), 30.0));
                                        if ui.add(header_btn).clicked() {
                                            messages.push(AppMessage::ToggleTraitsDropdown);
                                        }

                                        if state.traits_expanded {
                                            ui.add_space(8.0);
                                            if traits.is_empty() {
                                                ui.label(
                                                    RichText::new("No traits saved yet.")
                                                        .color(theme.text_secondary),
                                                );
                                            } else {
                                                for (index, item) in traits.iter().enumerate() {
                                                    Frame::new()
                                                        .fill(theme.bg_card)
                                                        .stroke(Stroke::new(1.0_f32, theme.border))
                                                        .corner_radius(CornerRadius::same(8))
                                                        .inner_margin(Margin::symmetric(10, 6))
                                                        .show(ui, |ui| {
                                                            ui.set_width(
                                                                (ui.available_width() - 4.0)
                                                                    .max(140.0),
                                                            );
                                                            ui.with_layout(
                                                                Layout::right_to_left(Align::Min),
                                                                |ui| {
                                                                    if secondaryPillBtn(
                                                                        ui,
                                                                        theme,
                                                                        "Remove",
                                                                        state.snapshot.connected,
                                                                    )
                                                                    .clicked()
                                                                    {
                                                                        messages.push(
                                                                            AppMessage::RemoveTrait {
                                                                                user_id: profile
                                                                                    .user_id
                                                                                    .clone(),
                                                                                trait_index: index,
                                                                            },
                                                                        );
                                                                    }
                                                                    ui.add_space(8.0);
                                                                    ui.with_layout(
                                                                        Layout::top_down(Align::Min),
                                                                        |ui| {
                                                                            ui.add(
                                                                                egui::Label::new(
                                                                                    item,
                                                                                )
                                                                                .wrap(),
                                                                            );
                                                                        },
                                                                    );
                                                                },
                                                            );
                                                        });
                                                    ui.add_space(4.0);
                                                }
                                            }

                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                let input_w =
                                                    (ui.available_width() - 110.0).max(120.0);
                                                ui.add(
                                                    TextEdit::singleline(&mut state.new_trait_input)
                                                        .hint_text("Add a trait or note...")
                                                        .desired_width(input_w),
                                                );
                                                let can_add = state.snapshot.connected
                                                    && !state.new_trait_input.trim().is_empty();
                                                if primaryPillBtn(
                                                    ui,
                                                    theme,
                                                    "Add Trait",
                                                    can_add,
                                                )
                                                .clicked()
                                                {
                                                    messages.push(AppMessage::AddTrait(
                                                        profile.user_id.clone(),
                                                    ));
                                                }
                                            });
                                        }
                                    });
                                });
                        });
                });
            },
        );
    });
}

// fn syncAvatarTextures(ctx, state)
// └── uploads newly resolved discord avatar images into egui textures once
fn syncAvatarTextures(ctx: &egui::Context, state: &mut AppState) {
    for (user_id, meta) in &state.snapshot.discord_users {
        if state.avatar_textures.contains_key(user_id) {
            continue;
        }
        if let Some((width, height, rgba)) = &meta.avatar_rgba {
            let color_image = ColorImage::from_rgba_unmultiplied([*width, *height], rgba);
            let handle = ctx.load_texture(
                format!("discord_avatar_{user_id}"),
                color_image,
                TextureOptions::LINEAR,
            );
            state.avatar_textures.insert(user_id.clone(), handle);
        }
    }
}

// fn drawSidebarUserRow(...)
// └── draws one selectable user row inside the left profiles sidebar
#[allow(clippy::too_many_arguments)]
fn drawSidebarUserRow(
    ui: &mut Ui,
    theme: &ThemePalette,
    profile: &UserProfile,
    discord: Option<&DiscordUserMeta>,
    display_name: &str,
    texture: Option<&TextureHandle>,
    ring: Color32,
    selected: bool,
) -> bool {
    let row_w = ui.available_width().max(120.0);
    let desired = Vec2::new(row_w, 34.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let fill = if selected {
            theme.select_bg
        } else if response.hovered() {
            theme.bg_card
        } else {
            Color32::TRANSPARENT
        };
        let stroke = if selected {
            Stroke::new(1.0_f32, theme.accent)
        } else {
            Stroke::new(1.0_f32, theme.border.gamma_multiply(0.5))
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), fill);
        ui.painter()
            .rect_stroke(rect, CornerRadius::same(8), stroke, StrokeKind::Inside);

        let tag = if profile.is_creator {
            " [Creator]"
        } else if discord.is_some_and(|meta| meta.is_bot) {
            " [Bot]"
        } else if profile.is_offended {
            " [Grudge]"
        } else {
            ""
        };
        let max_chars = if tag.is_empty() { 16 } else { 10 };
        let text = format!("{}{tag}", truncateCharacters(display_name, max_chars));
        let fg = if profile.is_offended {
            theme.warning
        } else if selected {
            theme.accent
        } else {
            theme.text_primary
        };

        let inner_rect = rect.shrink2(Vec2::new(6.0, 3.0));
        ui.allocate_new_ui(
            egui::UiBuilder::new()
                .max_rect(inner_rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                drawAvatar(ui, texture, display_name, 22.0, ring, theme);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(text)
                        .color(fg)
                        .font(FontId::proportional(12.0)),
                );
            },
        );
    }

    response.on_hover_text(display_name).clicked()
}

// fn drawAvatar(ui, texture, fallback_name, size, ring_color, theme)
// └── renders a circular discord avatar image or initial-letter placeholder
fn drawAvatar(
    ui: &mut Ui,
    texture: Option<&TextureHandle>,
    fallback_name: &str,
    size: f32,
    ring_color: Color32,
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
            Stroke::new(1.5_f32, ring_color),
        );
    } else {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), size * 0.5, theme.select_bg);
        ui.painter()
            .circle_stroke(rect.center(), size * 0.5, Stroke::new(1.5_f32, ring_color));
        let initial: String = fallback_name
            .chars()
            .next()
            .map(|ch| ch.to_uppercase().collect())
            .unwrap_or_else(|| "?".to_string());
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

fn resolvedDisplayName(profile: &UserProfile, discord: Option<&DiscordUserMeta>) -> String {
    discord
        .and_then(|meta| meta.display_name.as_deref())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| profile.display_name.clone())
}

fn resolvedUsername(profile: &UserProfile, discord: Option<&DiscordUserMeta>) -> String {
    discord
        .and_then(|meta| meta.username.as_deref())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| profile.username.clone())
}

fn discordAccentOr(
    discord: Option<&DiscordUserMeta>,
    profile: &UserProfile,
    theme: &ThemePalette,
) -> Color32 {
    if let Some([red, green, blue]) = discord.and_then(|meta| meta.accent_color) {
        return Color32::from_rgb(red, green, blue);
    }
    if profile.is_offended {
        theme.warning
    } else if profile.is_creator {
        theme.accent
    } else {
        theme.border
    }
}

fn buildShortDescription(profile: &UserProfile, is_bot: bool, traits: &[String]) -> String {
    let role = if profile.is_creator {
        "Creator & admin of Tahucchi"
    } else if is_bot {
        "Discord AI bot companion"
    } else {
        "Discord community member"
    };

    if traits.is_empty() {
        format!(
            "{role} with {} logged message(s). No remembered traits saved yet.",
            formatNumber(profile.message_count)
        )
    } else {
        let preview: Vec<&str> = traits.iter().take(3).map(String::as_str).collect();
        let more = if traits.len() > 3 {
            format!(" (+{} more)", traits.len() - 3)
        } else {
            String::new()
        };
        format!("{role} • Known for: {}{more}.", preview.join(", "))
    }
}

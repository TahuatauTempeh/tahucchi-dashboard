// --- FILE PURPOSE ---
// User profiles viewer embedded inside the Servers tab.
// Shows each user's Discord avatar photo, message count, grudge status, forgive button,
// and an expandable Remembered Traits dropdown for adding/removing personality notes.

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::app::update::split_traits;
use crate::domain::{DiscordUserMeta, UserProfile};
use crate::ui::components::{badge_pill, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::{format_num, format_ts, truncate_chars};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, RichText,
    ScrollArea, Sense, Stroke, StrokeKind, TextEdit, TextureHandle, TextureOptions, Ui, Vec2,
};

use std::collections::HashSet;

pub fn render_filtered(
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
        .filter(|p| user_filter.is_none_or(|allowed| allowed.contains(&p.user_id)))
        .cloned()
        .collect();

    if let Some(sel) = &state.selected_user_id {
        if !visible_profiles.iter().any(|p| &p.user_id == sel) {
            state.selected_user_id = visible_profiles.first().map(|p| p.user_id.clone());
        }
    } else {
        state.selected_user_id = visible_profiles.first().map(|p| p.user_id.clone());
    }

    sync_avatar_textures(ui.ctx(), state);

    let avail_w = ui.available_width().max(540.0);
    let avail_h = ui.available_height().max(260.0);
    let gap = 10.0_f32;
    let sidebar_w = 248.0_f32;
    let detail_w = (avail_w - sidebar_w - gap).max(260.0);

    ui.horizontal_top(|ui| {
        // Left Sidebar: Discord Profiles list with 22x22 avatars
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
                                    for prof in &visible_profiles {
                                        let dc = state.snapshot.discord_users.get(&prof.user_id);
                                        let display = resolved_display_name(prof, dc);
                                        let selected = state.selected_user_id.as_deref()
                                            == Some(prof.user_id.as_str());
                                        let ring = dc_accent_or(dc, prof, theme);
                                        let tex = state.avatar_textures.get(&prof.user_id);

                                        if draw_sidebar_user_row(
                                            ui,
                                            theme,
                                            prof,
                                            dc,
                                            &display,
                                            tex,
                                            ring,
                                            selected,
                                        ) {
                                            messages.push(AppMessage::SelectUser(
                                                prof.user_id.clone(),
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

        let selected_prof: Option<UserProfile> = state
            .selected_user_id
            .as_ref()
            .and_then(|id| visible_profiles.iter().find(|p| &p.user_id == id))
            .cloned();

        // Right Panel: Redesigned Discord Profile Detail Card + Traits Dropdown
        ui.allocate_ui_with_layout(
            Vec2::new(detail_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(200.0));
                    ui.set_height((avail_h - 28.0).max(200.0));

                    ScrollArea::vertical()
                        .id_salt("profile_detail_scroll")
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().max(180.0));
                            let Some(prof) = selected_prof else {
                                ui.label(
                                    RichText::new(
                                        "Select a user profile to inspect Discord info and traits.",
                                    )
                                    .color(theme.text_secondary),
                                );
                                return;
                            };

                            let dc = state.snapshot.discord_users.get(&prof.user_id);
                            let display_name = resolved_display_name(&prof, dc);
                            let username = resolved_username(&prof, dc);
                            let is_bot = dc.is_some_and(|m| m.is_bot);
                            let accent_ring = dc_accent_or(dc, &prof, theme);
                            let avatar_tex = state.avatar_textures.get(&prof.user_id);
                            let traits = split_traits(&prof.traits);

                            // 1. Discord Hero Card (Accent banner + 64px rounded avatar + Identity)
                            Frame::new()
                                .fill(theme.bg_subtle)
                                .stroke(Stroke::new(1.0_f32, theme.border))
                                .corner_radius(CornerRadius::same(12))
                                .inner_margin(Margin::same(12))
                                .show(ui, |ui| {
                                    ui.set_width((ui.available_width() - 4.0).max(160.0));
                                    ui.vertical(|ui| {
                                        // Subtle accent banner strip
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
                                            draw_avatar(
                                                ui,
                                                avatar_tex,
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
                                                    if prof.is_creator {
                                                        badge_pill(
                                                            ui,
                                                            "Creator",
                                                            theme.select_bg,
                                                            theme.accent,
                                                            theme.accent,
                                                        );
                                                    }
                                                    if is_bot {
                                                        badge_pill(
                                                            ui,
                                                            "Discord Bot",
                                                            theme.select_bg,
                                                            theme.accent,
                                                            theme.border,
                                                        );
                                                    }
                                                    if prof.is_offended {
                                                        badge_pill(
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
                                                        prof.user_id
                                                    ))
                                                    .font(FontId::proportional(12.0))
                                                    .color(theme.text_secondary),
                                                );
                                                ui.add_space(6.0);
                                                ui.horizontal_wrapped(|ui| {
                                                    badge_pill(
                                                        ui,
                                                        &format!(
                                                            "Messages: {}",
                                                            format_num(prof.message_count)
                                                        ),
                                                        theme.bg_card,
                                                        theme.text_primary,
                                                        theme.border,
                                                    );
                                                    badge_pill(
                                                        ui,
                                                        &format!(
                                                            "Last Seen: {}",
                                                            format_ts(prof.last_seen)
                                                        ),
                                                        theme.bg_card,
                                                        theme.text_primary,
                                                        theme.border,
                                                    );
                                                    badge_pill(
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

                            // 2. Short User Description ("About")
                            theme.subtle_frame().show(ui, |ui| {
                                ui.set_width((ui.available_width() - 4.0).max(160.0));
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("About")
                                            .font(FontId::proportional(12.5))
                                            .strong()
                                            .color(theme.text_secondary),
                                    );
                                    ui.add_space(3.0);
                                    let desc = build_short_description(&prof, is_bot, &traits);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(desc).color(theme.text_primary),
                                        )
                                        .wrap(),
                                    );
                                });
                            });

                            if prof.is_offended {
                                ui.add_space(10.0);
                                theme.subtle_frame().show(ui, |ui| {
                                    ui.set_width((ui.available_width() - 4.0).max(160.0));
                                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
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
                                        ui.add_space(8.0);
                                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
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
                                    });
                                });
                            }

                            ui.add_space(12.0);

                            // 3. Collapsible Traits Dropdown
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
                                        let hdr_btn = egui::Button::new(
                                            RichText::new(header_label)
                                                .font(FontId::proportional(13.0))
                                                .strong()
                                                .color(theme.text_primary),
                                        )
                                        .fill(theme.bg_card)
                                        .stroke(Stroke::new(1.0_f32, theme.border))
                                        .corner_radius(CornerRadius::same(8))
                                        .min_size(Vec2::new(ui.available_width().max(140.0), 30.0));
                                        if ui.add(hdr_btn).clicked() {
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
                                                for (idx, tr) in traits.iter().enumerate() {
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
                                                                    ui.add_space(8.0);
                                                                    ui.with_layout(
                                                                        Layout::top_down(Align::Min),
                                                                        |ui| {
                                                                            ui.add(
                                                                                egui::Label::new(tr)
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
                                                if primary_pill_btn(
                                                    ui,
                                                    theme,
                                                    "Add Trait",
                                                    can_add,
                                                )
                                                .clicked()
                                                {
                                                    messages.push(AppMessage::AddTrait(
                                                        prof.user_id.clone(),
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

fn sync_avatar_textures(ctx: &egui::Context, state: &mut AppState) {
    for (uid, meta) in &state.snapshot.discord_users {
        if state.avatar_textures.contains_key(uid) {
            continue;
        }
        if let Some((w, h, rgba)) = &meta.avatar_rgba {
            let color_image = ColorImage::from_rgba_unmultiplied([*w, *h], rgba);
            let handle = ctx.load_texture(
                format!("discord_avatar_{uid}"),
                color_image,
                TextureOptions::LINEAR,
            );
            state.avatar_textures.insert(uid.clone(), handle);
        }
    }
}

fn draw_sidebar_user_row(
    ui: &mut Ui,
    theme: &ThemePalette,
    prof: &UserProfile,
    dc: Option<&DiscordUserMeta>,
    display_name: &str,
    tex: Option<&TextureHandle>,
    ring: Color32,
    selected: bool,
) -> bool {
    let row_w = ui.available_width().max(120.0);
    let desired = Vec2::new(row_w, 34.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let fill = if selected {
            theme.select_bg
        } else if resp.hovered() {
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

        let tag = if prof.is_creator {
            " [Creator]"
        } else if dc.is_some_and(|m| m.is_bot) {
            " [Bot]"
        } else if prof.is_offended {
            " [Grudge]"
        } else {
            ""
        };
        let max_chars = if tag.is_empty() { 16 } else { 10 };
        let text = format!("{}{tag}", truncate_chars(display_name, max_chars));
        let fg = if prof.is_offended {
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
                draw_avatar(ui, tex, display_name, 22.0, ring, theme);
                ui.add_space(6.0);
                ui.label(RichText::new(text).color(fg).font(FontId::proportional(12.0)));
            },
        );
    }

    resp.on_hover_text(display_name).clicked()
}

fn draw_avatar(
    ui: &mut Ui,
    texture: Option<&TextureHandle>,
    fallback_name: &str,
    size: f32,
    ring_color: Color32,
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
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_else(|| "?".to_string());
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

fn resolved_display_name(prof: &UserProfile, dc: Option<&DiscordUserMeta>) -> String {
    dc.and_then(|m| m.display_name.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| prof.display_name.clone())
}

fn resolved_username(prof: &UserProfile, dc: Option<&DiscordUserMeta>) -> String {
    dc.and_then(|m| m.username.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| prof.username.clone())
}

fn dc_accent_or(
    dc: Option<&DiscordUserMeta>,
    prof: &UserProfile,
    theme: &ThemePalette,
) -> Color32 {
    if let Some([r, g, b]) = dc.and_then(|m| m.accent_color) {
        return Color32::from_rgb(r, g, b);
    }
    if prof.is_offended {
        theme.warning
    } else if prof.is_creator {
        theme.accent
    } else {
        theme.border
    }
}

fn build_short_description(prof: &UserProfile, is_bot: bool, traits: &[String]) -> String {
    let role = if prof.is_creator {
        "Creator & admin of Tahucchi"
    } else if is_bot {
        "Discord AI bot companion"
    } else {
        "Discord community member"
    };

    if traits.is_empty() {
        format!(
            "{role} with {} logged message(s). No remembered traits saved yet.",
            format_num(prof.message_count)
        )
    } else {
        let preview: Vec<&str> = traits.iter().take(3).map(String::as_str).collect();
        let more = if traits.len() > 3 {
            format!(" (+{} more)", traits.len() - 3)
        } else {
            String::new()
        };
        format!(
            "{role} • Known for: {}{more}.",
            preview.join(", ")
        )
    }
}

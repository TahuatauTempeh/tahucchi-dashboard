use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::domain::LogLevel;
use crate::services::process_service::BotRunner;
use crate::ui::components::{badge_pill, draw_kpi_card, primary_pill_btn, secondary_pill_btn};
use crate::ui::format::{format_channel_named, format_num, format_ts};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, FontId, Frame, Layout, Margin, Pos2,
    RichText, ScrollArea, Sense, Stroke, TextureOptions, Ui, Vec2,
};

// --- OVERVIEW VIEW ---
pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    runner: &BotRunner,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let today_tokens: i64 = state.snapshot.today_usage.iter().map(|u| u.total_tokens).sum();
    let today_reqs: i64 = state.snapshot.today_usage.iter().map(|u| u.requests).sum();
    let grudges_count = state.snapshot.profiles.iter().filter(|p| p.is_offended).count();

    // --- 1. TOP KPI CARDS ---
    ui.columns(4, |cols| {
        draw_kpi_card(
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
        draw_kpi_card(
            &mut cols[1],
            theme,
            "TODAY'S TOKENS",
            format_num(today_tokens),
            &format!("{} API requests today", format_num(today_reqs)),
            theme.success,
        );
        draw_kpi_card(
            &mut cols[2],
            theme,
            "SAVED MESSAGES",
            format_num(state.snapshot.total_messages_count),
            "Across Discord & Minecraft",
            theme.text_primary,
        );
        draw_kpi_card(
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

    // --- 2. SPLIT WORKSPACE (LEFT 60% LOGS | RIGHT 40% GRUDGES & DANCING WIDGET) ---
    let avail_w = ui.available_width().max(520.0);
    let avail_h = ui.available_height().max(260.0);
    let gap = 12.0_f32;
    let left_w = ((avail_w - gap) * 0.60).max(280.0);
    let right_w = (avail_w - left_w - gap).max(220.0);

    ui.horizontal_top(|ui| {
        // Left Column: Cloud DB feed or Local Bot Console
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(160.0));
                    ui.set_height((avail_h - 28.0).max(200.0));
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            let cloud_active = !state.overview_console_mode;
                            if (if cloud_active {
                                primary_pill_btn(ui, theme, "Cloud / DB Activity", true)
                            } else {
                                secondary_pill_btn(ui, theme, "Cloud / DB Activity", true)
                            })
                            .clicked()
                            {
                                messages.push(AppMessage::SetOverviewLogMode(false));
                            }

                            if (if state.overview_console_mode {
                                primary_pill_btn(ui, theme, "Local Console", true)
                            } else {
                                secondary_pill_btn(ui, theme, "Local Console", true)
                            })
                            .clicked()
                            {
                                messages.push(AppMessage::SetOverviewLogMode(true));
                            }

                            if state.overview_console_mode {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if secondary_pill_btn(ui, theme, "Clear", true).clicked() {
                                        messages.push(AppMessage::ClearLogs);
                                    }
                                    ui.checkbox(&mut state.auto_scroll_logs, "Auto-scroll");
                                });
                            }
                        });

                        ui.add_space(8.0);

                        Frame::new()
                            .fill(theme.input_bg)
                            .stroke(Stroke::new(1.0_f32, theme.border))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    let feed_h = ui.available_height().max(160.0);
                                    ScrollArea::vertical()
                                        .id_salt("overview_left_feed_scroll")
                                        .max_height(feed_h)
                                        .stick_to_bottom(if state.overview_console_mode {
                                            state.auto_scroll_logs
                                        } else {
                                            true
                                        })
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width().max(120.0));
                                            if state.overview_console_mode {
                                                render_local_console(ui, runner, theme);
                                            } else {
                                                render_cloud_activity(ui, state, theme);
                                            }
                                        });
                                });
                            });
                    });
                });
            },
        );

        ui.add_space(gap);

        // Right Column: Grudges, Minecraft Worlds, and Bottom-Right Companion Mascot
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(160.0));
                    ui.set_height((avail_h - 28.0).max(200.0));

                    ui.vertical(|ui| {
                        let mascot_zone_h = (state.config.mascot_size + 24.0).clamp(108.0, 210.0);
                        let top_scroll_h = (ui.available_height() - mascot_zone_h - 8.0).max(90.0);

                        ScrollArea::vertical()
                            .id_salt("overview_right_controls_scroll")
                            .max_height(top_scroll_h)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width().max(140.0));
                                ui.label(
                                    RichText::new("Active Grudges")
                                        .font(FontId::proportional(13.5))
                                        .strong(),
                                );
                                ui.add_space(6.0);

                                let offended: Vec<_> = state
                                    .snapshot
                                    .profiles
                                    .iter()
                                    .filter(|p| p.is_offended)
                                    .collect();

                                if offended.is_empty() {
                                    badge_pill(
                                        ui,
                                        "No active grudges",
                                        theme.bg_subtle,
                                        theme.success,
                                        theme.border,
                                    );
                                } else {
                                    for prof in offended {
                                        theme.subtle_frame().show(ui, |ui| {
                                            ui.set_width((ui.available_width() - 4.0).max(120.0));
                                            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                                if primary_pill_btn(
                                                    ui,
                                                    theme,
                                                    "Forgive",
                                                    state.snapshot.connected,
                                                )
                                                .clicked()
                                                {
                                                    messages.push(AppMessage::ForgiveUser(
                                                        prof.user_id.clone(),
                                                    ));
                                                }
                                                ui.add_space(8.0);
                                                ui.with_layout(
                                                    Layout::top_down(Align::Min),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(&prof.display_name)
                                                                .strong()
                                                                .color(theme.warning),
                                                        );
                                                        if !prof.offended_reason.is_empty() {
                                                            ui.add(
                                                                egui::Label::new(
                                                                    RichText::new(
                                                                        &prof.offended_reason,
                                                                    )
                                                                    .font(FontId::proportional(11.0))
                                                                    .color(theme.text_secondary),
                                                                )
                                                                .wrap(),
                                                            );
                                                        }
                                                    },
                                                );
                                            });
                                        });
                                        ui.add_space(4.0);
                                    }
                                }

                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new("Recent Minecraft Worlds")
                                        .font(FontId::proportional(13.5))
                                        .strong(),
                                );
                                ui.add_space(6.0);
                                if state.snapshot.worlds.is_empty() {
                                    ui.label(
                                        RichText::new("No Minecraft worlds recorded yet.")
                                            .font(FontId::proportional(11.5))
                                            .color(theme.text_secondary),
                                    );
                                } else {
                                    ui.horizontal_wrapped(|ui| {
                                        for world in state.snapshot.worlds.iter().take(5) {
                                            badge_pill(
                                                ui,
                                                &format!("{} ({})", world.world_name, world.host_type),
                                                theme.bg_subtle,
                                                theme.text_primary,
                                                theme.border,
                                            );
                                        }
                                    });
                                }
                            });

                        // --- BOTTOM-RIGHT DANCING MASCOT / ROTATING 3D CUBE ---
                        ui.with_layout(Layout::bottom_up(Align::Max), |ui| {
                            render_mascot_widget(ui, state, theme);
                        });
                    });
                });
            },
        );
    });
}

// Renders either the user's dancing GIF/PNG or a rotating 3D wireframe cube fallback
fn render_mascot_widget(ui: &mut Ui, state: &mut AppState, theme: &ThemePalette) {
    let size = state.config.mascot_size.clamp(48.0, 180.0);

    // Lazily upload decoded RGBA frames into GPU textures
    if !state.mascot_frames.is_empty() && state.mascot_textures.len() != state.mascot_frames.len()
    {
        let opts = if state.config.mascot_pixelated {
            TextureOptions::NEAREST
        } else {
            TextureOptions::LINEAR
        };
        state.mascot_textures = state
            .mascot_frames
            .iter()
            .enumerate()
            .map(|(idx, f)| {
                let img = ColorImage::from_rgba_unmultiplied([f.width, f.height], &f.rgba);
                ui.ctx()
                    .load_texture(format!("mascot_frame_{idx}"), img, opts)
            })
            .collect();
    }

    if !state.mascot_textures.is_empty() {
        // Advance animated GIF frame by its delay, or gently bounce a static PNG
        if state.mascot_frames.len() > 1 {
            let delay = state
                .mascot_frames
                .get(state.mascot_frame_idx)
                .map(|f| f.delay_ms.max(20))
                .unwrap_or(100);
            if state.mascot_last_frame_at.elapsed().as_millis() as u64 >= delay {
                state.mascot_frame_idx =
                    (state.mascot_frame_idx + 1) % state.mascot_textures.len();
                state.mascot_last_frame_at = std::time::Instant::now();
            }
        }

        let tex = &state.mascot_textures[state.mascot_frame_idx.min(state.mascot_textures.len() - 1)];
        let bounce = if state.mascot_frames.len() == 1 {
            let t = ui.ctx().input(|i| i.time) as f32;
            (t * 5.2).sin().abs() * 5.0
        } else {
            0.0
        };

        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        let img_rect = rect.translate(Vec2::new(0.0, -bounce));
        let tint = if state.config.mascot_outline_only {
            theme.accent
        } else {
            Color32::WHITE
        };
        ui.painter().image(
            tex.id(),
            img_rect,
            egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            tint,
        );
        resp.on_hover_text("Customize in Settings -> Mascot / Dancing Widget");
    } else {
        // Fallback: Rotating 3D isometric wireframe cube
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        if ui.is_rect_visible(rect) {
            draw_rotating_cube(ui, rect, theme);
        }
        resp.on_hover_text("Upload a dancing GIF or PNG in Settings -> Mascot");
    }
}

// Projects and draws a rotating 3D cube in the bottom-right corner when no mascot image is set
fn draw_rotating_cube(ui: &Ui, rect: egui::Rect, theme: &ThemePalette) {
    let t = ui.ctx().input(|i| i.time) as f32;
    let ax = t * 0.9;
    let ay = t * 1.35;
    let (sx, cx) = ax.sin_cos();
    let (sy, cy) = ay.sin_cos();

    let scale = rect.width().min(rect.height()) * 0.30;
    let center = rect.center();

    let verts: [[f32; 3]; 8] = [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];

    let mut proj = [Pos2::ZERO; 8];
    for (i, [x, y, z]) in verts.iter().enumerate() {
        // Rotate around Y then X
        let x1 = x * cy - z * sy;
        let z1 = x * sy + z * cy;
        let y2 = y * cx - z1 * sx;
        let z2 = y * sx + z1 * cx;
        let persp = 3.2 / (3.2 - z2 * 0.45);
        proj[i] = Pos2::new(center.x + x1 * scale * persp, center.y + y2 * scale * persp);
    }

    let edges: [(usize, usize); 12] = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];

    ui.painter()
        .circle_filled(center, scale * 1.15, theme.accent.gamma_multiply(0.08));
    for (a, b) in edges {
        ui.painter()
            .line_segment([proj[a], proj[b]], Stroke::new(2.0_f32, theme.accent));
    }
    for pt in proj {
        ui.painter().circle_filled(pt, 2.5, theme.nav_active_border);
    }
}

fn render_cloud_activity(ui: &mut Ui, state: &AppState, theme: &ThemePalette) {
    if state.snapshot.messages.is_empty() {
        ui.label(
            RichText::new(
                "No recent messages in Supabase/SQLite yet. Once connected, Wispbyte & Discord chats appear here live.",
            )
            .color(theme.text_secondary),
        );
        return;
    }

    for (idx, row) in state.snapshot.messages.iter().rev().take(25).rev().enumerate() {
        let is_bot = row.role == "assistant";
        let bg = if idx % 2 == 0 {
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
                            RichText::new(format_channel_named(
                                &row.channel_id,
                                &state.snapshot.channel_names,
                            ))
                            .font(FontId::proportional(11.0))
                            .color(theme.text_secondary),
                        );
                        ui.label(
                            RichText::new(format_ts(row.created_at))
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

fn render_local_console(ui: &mut Ui, runner: &BotRunner, theme: &ThemePalette) {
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

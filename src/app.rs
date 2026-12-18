use crate::config::{
    find_env_value, load_env_file, save_env_file, AppConfig, EnvLine,
};
use crate::db::{ChatRow, DbCommand, DbEvent, DbSnapshot, DbWorker, ModelUsage, UserProfile};
use crate::runner::{BotRunner, LogLevel};
use crate::theme::{
    self, badge_pill, danger_pill_btn, primary_pill_btn, secondary_pill_btn, segmented_nav,
    ThemePalette, THEMES,
};
use chrono::{Local, TimeZone};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, RichText, ScrollArea,
    Stroke, TextEdit, Ui,
};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const TABS: &[&str] = &["Overview", "Customize", "History", "Profiles", "Usage"];
const MOODS: &[&str] = &["chill", "sleepy", "playful", "annoyed", "sad", "warm"];

pub struct TahucchiDashboardApp {
    config: AppConfig,
    active_tab: usize,
    snapshot: DbSnapshot,
    db: DbWorker,
    runner: BotRunner,

    // Customize / Env state
    env_lines: Vec<EnvLine>,
    show_secrets: bool,
    budget_input: String,
    dir_input: String,

    // History state
    selected_channel: Option<String>,
    history_search: String,

    // Profiles state
    selected_user_id: Option<String>,
    new_trait_input: String,

    // Console & feedback state
    auto_scroll_logs: bool,
    status_banner: Option<(bool, String, Instant)>,
    last_refresh: Instant,
}

impl TahucchiDashboardApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();
        theme::by_name(&config.theme).apply_visuals(&cc.egui_ctx);

        let env_lines = load_env_file(&config.env_path()).unwrap_or_default();
        let db_url = find_env_value(&env_lines, "DATABASE_URL");
        let sqlite_path = config.sqlite_path();
        let db = DbWorker::spawn(db_url, sqlite_path);

        let budget_input = config.daily_token_budget.to_string();
        let dir_input = config.tahucchi_dir.clone();

        Self {
            config,
            active_tab: 0,
            snapshot: DbSnapshot::default(),
            db,
            runner: BotRunner::new(),
            env_lines,
            show_secrets: false,
            budget_input,
            dir_input,
            selected_channel: None,
            history_search: String::new(),
            selected_user_id: None,
            new_trait_input: String::new(),
            auto_scroll_logs: true,
            status_banner: None,
            last_refresh: Instant::now(),
        }
    }

    fn set_status(&mut self, ok: bool, msg: impl Into<String>) {
        self.status_banner = Some((ok, msg.into(), Instant::now()));
    }

    fn palette(&self) -> &'static ThemePalette {
        theme::by_name(&self.config.theme)
    }

    fn poll_background(&mut self) {
        for evt in self.db.poll_events() {
            match evt {
                DbEvent::Snapshot(snap) => {
                    self.snapshot = snap;
                    if self.selected_user_id.is_none() {
                        self.selected_user_id =
                            self.snapshot.profiles.first().map(|p| p.user_id.clone());
                    }
                    if self.selected_channel.is_none() {
                        self.selected_channel =
                            self.snapshot.messages.last().map(|m| m.channel_id.clone());
                    }
                }
                DbEvent::ActionStatus { ok, message } => {
                    self.set_status(ok, message);
                }
            }
        }

        if let Some((_, _, at)) = &self.status_banner {
            if at.elapsed() > Duration::from_secs(6) {
                self.status_banner = None;
            }
        }

        if self.last_refresh.elapsed() >= Duration::from_secs(15) {
            self.last_refresh = Instant::now();
            self.db.send(DbCommand::Refresh);
        }
    }

    fn reload_env_and_reconnect(&mut self) {
        match load_env_file(&self.config.env_path()) {
            Ok(lines) => {
                self.env_lines = lines;
                let db_url = find_env_value(&self.env_lines, "DATABASE_URL");
                self.db.send(DbCommand::Configure {
                    database_url: db_url,
                    sqlite_path: self.config.sqlite_path(),
                });
                self.set_status(true, "Reloaded .env & reconnected.");
            }
            Err(err) => self.set_status(false, format!("Failed to read .env: {err}")),
        }
    }
}

impl eframe::App for TahucchiDashboardApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_background();
        let theme = self.palette();
        theme.apply_visuals(ctx);

        let is_running = self.runner.is_running();
        if is_running {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_secs(2));
        }

        // 1. Top Pebble Header
        egui::TopBottomPanel::top("pebble_top_header")
            .frame(
                Frame::new()
                    .fill(theme.bg_header)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Tahucchi")
                            .font(FontId::proportional(17.0))
                            .strong()
                            .color(theme.header_text),
                    );
                    badge_pill(
                        ui,
                        "Dashboard",
                        theme.select_bg,
                        theme.accent,
                        theme.accent,
                    );

                    ui.add_space(16.0);
                    if let Some(next_tab) = segmented_nav(ui, theme, TABS, self.active_tab) {
                        self.active_tab = next_tab;
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let current_name = self.config.theme.clone();
                        egui::ComboBox::from_id_salt("pebble_theme_select")
                            .selected_text(RichText::new(&current_name).color(theme.header_text))
                            .width(138.0)
                            .show_ui(ui, |ui| {
                                for candidate in THEMES {
                                    let selected = self.config.theme == candidate.name;
                                    if ui.selectable_label(selected, candidate.name).clicked() {
                                        self.config.theme = candidate.name.to_string();
                                        let _ = self.config.save();
                                    }
                                }
                            });
                        ui.label(
                            RichText::new("Theme")
                                .font(FontId::proportional(12.0))
                                .color(theme.text_secondary),
                        );
                    });
                });
            });

        // 2. Sub-header Status & Controls Strip
        egui::TopBottomPanel::top("pebble_sub_header")
            .frame(
                Frame::new()
                    .fill(theme.bg_subtle)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .inner_margin(Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let db_color = if self.snapshot.connected {
                        theme.success
                    } else {
                        theme.danger
                    };
                    badge_pill(
                        ui,
                        &self.snapshot.backend_label,
                        theme.bg_card,
                        db_color,
                        db_color,
                    );

                    let mood_text = if self.snapshot.mood.is_empty() {
                        "mood: unknown".to_string()
                    } else {
                        format!("mood: {}", self.snapshot.mood)
                    };
                    badge_pill(
                        ui,
                        &mood_text,
                        theme.bg_card,
                        theme.accent,
                        theme.border,
                    );

                    if is_running {
                        badge_pill(
                            ui,
                            "Bot: Running",
                            theme.bg_card,
                            theme.success,
                            theme.success,
                        );
                    } else {
                        badge_pill(
                            ui,
                            "Bot: Stopped",
                            theme.bg_card,
                            theme.text_secondary,
                            theme.border,
                        );
                    }

                    if let Some((ok, msg, _)) = &self.status_banner {
                        let color = if *ok { theme.success } else { theme.danger };
                        ui.label(RichText::new(msg).color(color).strong());
                    } else if let Some(err) = &self.snapshot.error {
                        ui.label(
                            RichText::new(format!("DB notice: {}", truncate_chars(err, 70)))
                                .color(theme.warning),
                        );
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_running {
                            if danger_pill_btn(ui, theme, "Stop Bot", true).clicked() {
                                self.runner.stop();
                                self.set_status(true, "Stopped local bot.");
                            }
                        } else if primary_pill_btn(ui, theme, "Start Bot", true).clicked() {
                            match self.runner.start(&self.config.tahucchi_dir) {
                                Ok(()) => self.set_status(true, "Started local bot process."),
                                Err(err) => self.set_status(false, err),
                            }
                        }

                        if secondary_pill_btn(ui, theme, "Refresh", true).clicked() {
                            self.last_refresh = Instant::now();
                            self.db.send(DbCommand::Refresh);
                        }
                    });
                });
            });

        // 3. Main Content Workspace
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme.bg_app)
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| match self.active_tab {
                0 => self.render_overview(ui, theme),
                1 => self.render_customize(ui, theme),
                2 => self.render_history(ui, theme),
                3 => self.render_profiles(ui, theme),
                _ => self.render_usage(ui, theme),
            });
    }
}

impl TahucchiDashboardApp {
    fn render_overview(&mut self, ui: &mut Ui, theme: &ThemePalette) {
        let today_tokens: i64 = self.snapshot.today_usage.iter().map(|u| u.total_tokens).sum();
        let today_reqs: i64 = self.snapshot.today_usage.iter().map(|u| u.requests).sum();
        let grudges_count = self.snapshot.profiles.iter().filter(|p| p.is_offended).count();

        ui.columns(4, |cols| {
            draw_kpi_card(
                &mut cols[0],
                theme,
                "CURRENT MOOD",
                if self.snapshot.mood.is_empty() {
                    "—".to_string()
                } else {
                    self.snapshot.mood.clone()
                },
                "Live in bot_state",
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
                format_num(self.snapshot.total_messages_count),
                "Across Discord & Minecraft",
                theme.text_primary,
            );
            draw_kpi_card(
                &mut cols[3],
                theme,
                "TRACKED USERS",
                self.snapshot.profiles.len().to_string(),
                &format!("{grudges_count} active grudge(s)"),
                if grudges_count > 0 {
                    theme.warning
                } else {
                    theme.text_primary
                },
            );
        });

        ui.add_space(12.0);

        if !self.snapshot.worlds.is_empty() {
            theme.card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Recent Minecraft Worlds:")
                            .strong()
                            .color(theme.text_secondary),
                    );
                    for world in self.snapshot.worlds.iter().take(4) {
                        badge_pill(
                            ui,
                            &format!("{} ({})", world.world_name, world.host_type),
                            theme.bg_subtle,
                            theme.text_primary,
                            theme.border,
                        );
                    }
                });
            });
            ui.add_space(12.0);
        }

        // Live Console Card
        theme.card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Live Local Bot Console")
                        .font(FontId::proportional(14.0))
                        .strong(),
                );
                ui.label(
                    RichText::new("Click 'Start Bot' above (remember to stop Wispbyte first!)")
                        .font(FontId::proportional(12.0))
                        .color(theme.text_secondary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_pill_btn(ui, theme, "Clear", true).clicked() {
                        self.runner.clear_logs();
                    }
                    ui.checkbox(&mut self.auto_scroll_logs, "Auto-scroll");
                });
            });
            ui.add_space(8.0);

            Frame::new()
                .fill(theme.input_bg)
                .stroke(Stroke::new(1.0_f32, theme.border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    let avail = ui.available_height().max(180.0);
                    ScrollArea::vertical()
                        .id_salt("overview_console_scroll")
                        .max_height(avail)
                        .stick_to_bottom(self.auto_scroll_logs)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            let logs = self.runner.logs.lock().ok();
                            if let Some(guard) = logs {
                                if guard.is_empty() {
                                    ui.label(
                                        RichText::new(
                                            "No local output yet. Bot logs stream here live when started.",
                                        )
                                        .color(theme.text_secondary),
                                    );
                                } else {
                                    for line in guard.iter() {
                                        let color = match line.level {
                                            LogLevel::Error => theme.danger,
                                            LogLevel::Voice => theme.accent,
                                            LogLevel::Mc => theme.success,
                                            LogLevel::Info => theme.text_primary,
                                        };
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(format!("[{}]", line.timestamp))
                                                    .monospace()
                                                    .color(theme.text_secondary),
                                            );
                                            ui.label(
                                                RichText::new(&line.text)
                                                    .monospace()
                                                    .color(color),
                                            );
                                        });
                                    }
                                }
                            }
                        });
                });
        });
    }

    fn render_customize(&mut self, ui: &mut Ui, theme: &ThemePalette) {
        ScrollArea::vertical().show(ui, |ui| {
            // Card 1: Mood Selector
            theme.card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new("Live Mood Override")
                        .font(FontId::proportional(14.0))
                        .strong(),
                );
                ui.label(
                    RichText::new(
                        "Updates `bot_state` in Supabase/SQLite immediately (syncs to both Wispbyte & local bot).",
                    )
                    .font(FontId::proportional(12.0))
                    .color(theme.text_secondary),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    for mood in MOODS {
                        let active = self.snapshot.mood.eq_ignore_ascii_case(mood);
                        let resp = if active {
                            primary_pill_btn(ui, theme, mood, self.snapshot.connected)
                        } else {
                            secondary_pill_btn(ui, theme, mood, self.snapshot.connected)
                        };
                        if resp.clicked() {
                            self.db.send(DbCommand::SetMood((*mood).to_string()));
                        }
                    }
                });
            });

            ui.add_space(12.0);

            // Card 2: Folder & Quota Settings
            theme.card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new("Bot Folder & Daily Token Target")
                        .font(FontId::proportional(14.0))
                        .strong(),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label("Tahucchi Folder:");
                    ui.add(
                        TextEdit::singleline(&mut self.dir_input)
                            .desired_width(420.0),
                    );
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Daily Token Target:");
                    ui.add(
                        TextEdit::singleline(&mut self.budget_input)
                            .desired_width(140.0),
                    );
                    if primary_pill_btn(ui, theme, "Apply & Reconnect", true).clicked() {
                        self.config.tahucchi_dir = self.dir_input.trim().to_string();
                        if let Ok(parsed) = self.budget_input.trim().parse::<i64>() {
                            if parsed > 0 {
                                self.config.daily_token_budget = parsed;
                            }
                        }
                        match self.config.save() {
                            Ok(()) => self.reload_env_and_reconnect(),
                            Err(err) => self.set_status(false, err),
                        }
                    }
                });
            });

            ui.add_space(12.0);

            // Card 3: Masked .env Editor
            theme.card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(".env Configuration")
                            .font(FontId::proportional(14.0))
                            .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_pill_btn(ui, theme, "Save .env", true).clicked() {
                            match save_env_file(&self.config.env_path(), &self.env_lines) {
                                Ok(()) => self.reload_env_and_reconnect(),
                                Err(err) => self.set_status(false, format!("Save failed: {err}")),
                            }
                        }
                        if secondary_pill_btn(ui, theme, "Reload", true).clicked() {
                            self.reload_env_and_reconnect();
                        }
                        let toggle_label = if self.show_secrets {
                            "Hide Secrets"
                        } else {
                            "Show Secrets"
                        };
                        if secondary_pill_btn(ui, theme, toggle_label, true).clicked() {
                            self.show_secrets = !self.show_secrets;
                        }
                    });
                });
                ui.label(
                    RichText::new(format!("File: {}", self.config.env_path().display()))
                        .font(FontId::proportional(12.0))
                        .color(theme.text_secondary),
                );
                ui.add_space(8.0);

                if self.env_lines.is_empty() {
                    ui.label(
                        RichText::new("No .env entries found in the selected Tahucchi folder.")
                            .color(theme.text_secondary),
                    );
                } else {
                    for (idx, line) in self.env_lines.iter_mut().enumerate() {
                        if let EnvLine::Entry(entry) = line {
                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(
                                    egui::Vec2::new(200.0, 24.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new(&entry.key)
                                                .monospace()
                                                .strong()
                                                .color(theme.text_primary),
                                        );
                                    },
                                );
                                let masked = entry.is_secret && !self.show_secrets;
                                ui.add(
                                    TextEdit::singleline(&mut entry.value)
                                        .id_salt(("env_val", idx))
                                        .password(masked)
                                        .desired_width(ui.available_width() - 10.0),
                                );
                            });
                            ui.add_space(3.0);
                        }
                    }
                }
            });
        });
    }

    fn render_history(&mut self, ui: &mut Ui, theme: &ThemePalette) {
        let mut by_channel: BTreeMap<String, Vec<&ChatRow>> = BTreeMap::new();
        for msg in &self.snapshot.messages {
            by_channel
                .entry(msg.channel_id.clone())
                .or_default()
                .push(msg);
        }

        if let Some(sel) = &self.selected_channel {
            if !by_channel.contains_key(sel) {
                self.selected_channel = by_channel.keys().next().cloned();
            }
        } else {
            self.selected_channel = by_channel.keys().next().cloned();
        }

        ui.horizontal_top(|ui| {
            let total_h = ui.available_height();
            // Left Sidebar: Channels
            Frame::new()
                .fill(theme.bg_sidebar)
                .stroke(Stroke::new(1.0_f32, theme.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(220.0);
                    ui.set_height((total_h - 24.0).max(200.0));
                    ui.label(
                        RichText::new("Channels")
                            .font(FontId::proportional(13.5))
                            .strong(),
                    );
                    ui.add_space(6.0);
                    ScrollArea::vertical()
                        .id_salt("history_channels_scroll")
                        .show(ui, |ui| {
                            if by_channel.is_empty() {
                                ui.label(
                                    RichText::new("No chat history found.")
                                        .color(theme.text_secondary),
                                );
                            }
                            for (ch_id, list) in &by_channel {
                                let selected =
                                    self.selected_channel.as_deref() == Some(ch_id.as_str());
                                let label = format!("{} ({})", format_channel(ch_id), list.len());
                                let fill = if selected {
                                    theme.select_bg
                                } else {
                                    Color32::TRANSPARENT
                                };
                                let fg = if selected {
                                    theme.accent
                                } else {
                                    theme.text_primary
                                };
                                let btn = egui::Button::new(RichText::new(label).color(fg))
                                    .fill(fill)
                                    .corner_radius(CornerRadius::same(8))
                                    .min_size(egui::Vec2::new(ui.available_width(), 28.0));
                                if ui.add(btn).clicked() {
                                    self.selected_channel = Some(ch_id.clone());
                                }
                            }
                        });
                });

            ui.add_space(10.0);

            // Right Feed
            theme.card_frame().show(ui, |ui| {
                ui.set_width((ui.available_width() - 8.0).max(200.0));
                ui.set_height((total_h - 28.0).max(200.0));
                ui.horizontal(|ui| {
                    let heading = self
                        .selected_channel
                        .as_deref()
                        .map(format_channel)
                        .unwrap_or_else(|| "Select a channel".to_string());
                    ui.label(
                        RichText::new(heading)
                            .font(FontId::proportional(14.0))
                            .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(
                            TextEdit::singleline(&mut self.history_search)
                                .hint_text("Search messages...")
                                .desired_width(220.0),
                        );
                    });
                });
                ui.add_space(8.0);

                ScrollArea::vertical()
                    .id_salt("history_feed_scroll")
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if let Some(sel) = &self.selected_channel {
                            if let Some(rows) = by_channel.get(sel) {
                                let needle = self.history_search.trim().to_ascii_lowercase();
                                for (idx, row) in rows.iter().enumerate() {
                                    if !needle.is_empty()
                                        && !row.content.to_ascii_lowercase().contains(&needle)
                                    {
                                        continue;
                                    }
                                    let bg = if idx % 2 == 0 {
                                        theme.bg_subtle
                                    } else {
                                        theme.zebra_row
                                    };
                                    Frame::new()
                                        .fill(bg)
                                        .stroke(Stroke::new(1.0_f32, theme.border))
                                        .corner_radius(CornerRadius::same(8))
                                        .inner_margin(Margin::same(8))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width() - 8.0);
                                            ui.horizontal(|ui| {
                                                let is_bot = row.role == "assistant";
                                                let role_lbl =
                                                    if is_bot { "Tahucchi" } else { "User" };
                                                let role_clr = if is_bot {
                                                    theme.accent
                                                } else {
                                                    theme.success
                                                };
                                                ui.label(
                                                    RichText::new(role_lbl)
                                                        .strong()
                                                        .color(role_clr),
                                                );
                                                ui.label(
                                                    RichText::new(format_ts(row.created_at))
                                                        .font(FontId::proportional(11.0))
                                                        .color(theme.text_secondary),
                                                );
                                            });
                                            ui.label(RichText::new(&row.content).color(theme.text_primary));
                                        });
                                    ui.add_space(4.0);
                                }
                            }
                        }
                    });
            });
        });
    }

    fn render_profiles(&mut self, ui: &mut Ui, theme: &ThemePalette) {
        if let Some(sel) = &self.selected_user_id {
            if !self.snapshot.profiles.iter().any(|p| &p.user_id == sel) {
                self.selected_user_id = self.snapshot.profiles.first().map(|p| p.user_id.clone());
            }
        } else {
            self.selected_user_id = self.snapshot.profiles.first().map(|p| p.user_id.clone());
        }

        ui.horizontal_top(|ui| {
            let total_h = ui.available_height();
            // Left User Sidebar
            Frame::new()
                .fill(theme.bg_sidebar)
                .stroke(Stroke::new(1.0_f32, theme.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(240.0);
                    ui.set_height((total_h - 24.0).max(200.0));
                    ui.label(
                        RichText::new("User Profiles")
                            .font(FontId::proportional(13.5))
                            .strong(),
                    );
                    ui.add_space(6.0);
                    ScrollArea::vertical()
                        .id_salt("profiles_list_scroll")
                        .show(ui, |ui| {
                            if self.snapshot.profiles.is_empty() {
                                ui.label(
                                    RichText::new("No user profiles found.")
                                        .color(theme.text_secondary),
                                );
                            }
                            for prof in &self.snapshot.profiles {
                                let selected =
                                    self.selected_user_id.as_deref() == Some(prof.user_id.as_str());
                                let fill = if selected {
                                    theme.select_bg
                                } else {
                                    Color32::TRANSPARENT
                                };
                                let tag = if prof.is_creator {
                                    " [Creator]"
                                } else if prof.is_offended {
                                    " [Grudge]"
                                } else {
                                    ""
                                };
                                let label = format!("{}{tag}", prof.display_name);
                                let fg = if prof.is_offended {
                                    theme.warning
                                } else if selected {
                                    theme.accent
                                } else {
                                    theme.text_primary
                                };
                                let btn = egui::Button::new(RichText::new(label).color(fg))
                                    .fill(fill)
                                    .corner_radius(CornerRadius::same(8))
                                    .min_size(egui::Vec2::new(ui.available_width(), 30.0));
                                if ui.add(btn).clicked() {
                                    self.selected_user_id = Some(prof.user_id.clone());
                                }
                            }
                        });
                });

            ui.add_space(10.0);

            // Right Profile Details
            let selected_prof: Option<UserProfile> = self
                .selected_user_id
                .as_ref()
                .and_then(|id| self.snapshot.profiles.iter().find(|p| &p.user_id == id))
                .cloned();

            theme.card_frame().show(ui, |ui| {
                ui.set_width((ui.available_width() - 8.0).max(200.0));
                ui.set_height((total_h - 28.0).max(200.0));

                let Some(prof) = selected_prof else {
                    ui.label(
                        RichText::new("Select a user profile to inspect or edit traits.")
                            .color(theme.text_secondary),
                    );
                    return;
                };

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&prof.display_name)
                            .font(FontId::proportional(16.0))
                            .strong(),
                    );
                    ui.label(
                        RichText::new(format!("@{}  (ID: {})", prof.username, prof.user_id))
                            .color(theme.text_secondary),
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
                    if prof.is_offended {
                        badge_pill(
                            ui,
                            "Grudge Active",
                            theme.bg_subtle,
                            theme.warning,
                            theme.warning,
                        );
                    }
                });

                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "Messages logged: {}   |   Last seen: {}",
                        prof.message_count,
                        format_ts(prof.last_seen)
                    ))
                    .font(FontId::proportional(12.0))
                    .color(theme.text_secondary),
                );

                if prof.is_offended {
                    ui.add_space(10.0);
                    theme.subtle_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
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
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if primary_pill_btn(
                                    ui,
                                    theme,
                                    "Forgive Grudge",
                                    self.snapshot.connected,
                                )
                                .clicked()
                                {
                                    self.db.send(DbCommand::ForgiveUser(prof.user_id.clone()));
                                }
                            });
                        });
                    });
                }

                ui.add_space(12.0);
                ui.label(
                    RichText::new("Remembered Traits")
                        .font(FontId::proportional(13.5))
                        .strong(),
                );
                ui.add_space(6.0);

                let mut traits: Vec<String> = prof
                    .traits
                    .split('|')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned)
                    .collect();

                let mut remove_idx: Option<usize> = None;
                ScrollArea::vertical()
                    .id_salt("profile_traits_scroll")
                    .max_height((ui.available_height() - 60.0).max(120.0))
                    .show(ui, |ui| {
                        if traits.is_empty() {
                            ui.label(
                                RichText::new("No traits saved yet.")
                                    .color(theme.text_secondary),
                            );
                        } else {
                            for (idx, tr) in traits.iter().enumerate() {
                                Frame::new()
                                    .fill(theme.bg_subtle)
                                    .stroke(Stroke::new(1.0_f32, theme.border))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(tr);
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if secondary_pill_btn(
                                                        ui,
                                                        theme,
                                                        "Remove",
                                                        self.snapshot.connected,
                                                    )
                                                    .clicked()
                                                    {
                                                        remove_idx = Some(idx);
                                                    }
                                                },
                                            );
                                        });
                                    });
                                ui.add_space(4.0);
                            }
                        }
                    });

                if let Some(idx) = remove_idx {
                    traits.remove(idx);
                    self.db.send(DbCommand::UpdateTraits {
                        user_id: prof.user_id.clone(),
                        traits: traits.join(" | "),
                    });
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.new_trait_input)
                            .hint_text("Add a trait or note...")
                            .desired_width(320.0),
                    );
                    let can_add =
                        self.snapshot.connected && !self.new_trait_input.trim().is_empty();
                    if primary_pill_btn(ui, theme, "Add Trait", can_add).clicked() {
                        let clean = self.new_trait_input.trim().replace('|', "-");
                        if !clean.is_empty() {
                            traits.push(clean);
                            self.new_trait_input.clear();
                            self.db.send(DbCommand::UpdateTraits {
                                user_id: prof.user_id.clone(),
                                traits: traits.join(" | "),
                            });
                        }
                    }
                });
            });
        });
    }

    fn render_usage(&mut self, ui: &mut Ui, theme: &ThemePalette) {
        let today_total: i64 = self.snapshot.today_usage.iter().map(|u| u.total_tokens).sum();
        let today_reqs: i64 = self.snapshot.today_usage.iter().map(|u| u.requests).sum();
        let today_429s: i64 = self.snapshot.today_usage.iter().map(|u| u.rate_limits).sum();
        let week_total: i64 = self.snapshot.week_usage.iter().map(|u| u.total_tokens).sum();
        let budget = self.config.daily_token_budget.max(1);
        let pct = (today_total as f32 / budget as f32).clamp(0.0, 1.0);

        ui.columns(3, |cols| {
            draw_kpi_card(
                &mut cols[0],
                theme,
                "TODAY TOKENS",
                format_num(today_total),
                &format!("Target: {} / day", format_num(budget)),
                theme.accent,
            );
            draw_kpi_card(
                &mut cols[1],
                theme,
                "TODAY REQUESTS / 429s",
                format!("{} / {}", format_num(today_reqs), format_num(today_429s)),
                "Requests vs rate-limit hits",
                if today_429s > 0 {
                    theme.warning
                } else {
                    theme.success
                },
            );
            draw_kpi_card(
                &mut cols[2],
                theme,
                "7-DAY TOKENS",
                format_num(week_total),
                "Across Groq / OpenRouter / Ollama",
                theme.text_primary,
            );
        });

        ui.add_space(12.0);

        theme.card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Daily Free Quota Progress")
                        .font(FontId::proportional(13.5))
                        .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{:.1}% ({} / {})",
                            pct * 100.0,
                            format_num(today_total),
                            format_num(budget)
                        ))
                        .color(theme.text_secondary),
                    );
                });
            });
            ui.add_space(6.0);
            let bar = egui::ProgressBar::new(pct)
                .fill(if pct > 0.85 {
                    theme.danger
                } else if pct > 0.6 {
                    theme.warning
                } else {
                    theme.accent
                })
                .corner_radius(CornerRadius::same(6));
            ui.add(bar);
        });

        ui.add_space(12.0);

        theme.card_frame().show(ui, |ui| {
            ui.label(
                RichText::new("Per-Model Breakdown (Last 7 Days)")
                    .font(FontId::proportional(14.0))
                    .strong(),
            );
            ui.add_space(8.0);
            if self.snapshot.week_usage.is_empty() {
                ui.label(
                    RichText::new(
                        "No usage logs recorded yet. Chat with Tahucchi after updating bot.py to see live per-model token counts here.",
                    )
                    .color(theme.text_secondary),
                );
            } else {
                draw_usage_table(ui, theme, &self.snapshot.week_usage);
            }
        });
    }
}

fn draw_kpi_card(
    ui: &mut Ui,
    theme: &ThemePalette,
    title: &str,
    value: String,
    subtitle: &str,
    accent: Color32,
) {
    theme.card_frame().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(title)
                .font(FontId::proportional(11.0))
                .strong()
                .color(theme.text_secondary),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(value)
                .font(FontId::proportional(22.0))
                .strong()
                .color(accent),
        );
        ui.add_space(2.0);
        ui.label(
            RichText::new(subtitle)
                .font(FontId::proportional(11.5))
                .color(theme.text_secondary),
        );
    });
}

fn draw_usage_table(ui: &mut Ui, theme: &ThemePalette, rows: &[ModelUsage]) {
    egui::Grid::new("usage_breakdown_grid")
        .num_columns(6)
        .spacing([18.0, 8.0])
        .striped(true)
        .show(ui, |ui| {
            for hdr in ["Model", "Requests", "Input Tokens", "Output Tokens", "Total Tokens", "429 Hits"] {
                ui.label(
                    RichText::new(hdr)
                        .strong()
                        .color(theme.text_secondary),
                );
            }
            ui.end_row();

            for r in rows {
                ui.label(RichText::new(&r.model).monospace().strong());
                ui.label(format_num(r.requests));
                ui.label(format_num(r.prompt_tokens));
                ui.label(format_num(r.completion_tokens));
                ui.label(RichText::new(format_num(r.total_tokens)).strong());
                let rl_color = if r.rate_limits > 0 {
                    theme.danger
                } else {
                    theme.text_secondary
                };
                ui.label(RichText::new(format_num(r.rate_limits)).color(rl_color));
                ui.end_row();
            }
        });
}

fn format_num(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        out.push('-');
    }
    out.chars().rev().collect()
}

fn format_channel(ch: &str) -> String {
    if let Some(world) = ch.strip_prefix("mc:") {
        format!("MC: {}", truncate_chars(world, 14))
    } else {
        format!("#{ch}")
    }
}

fn format_ts(epoch: f64) -> String {
    if epoch <= 0.0 {
        return "—".to_string();
    }
    let secs = epoch as i64;
    Local
        .timestamp_opt(secs, 0)
        .single()
        .map(|dt| dt.format("%b %d, %H:%M").to_string())
        .unwrap_or_else(|| "—".to_string())
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let head: String = s.chars().take(max).collect();
        format!("{head}...")
    }
}

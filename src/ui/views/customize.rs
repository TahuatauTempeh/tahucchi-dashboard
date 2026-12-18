use crate::app::message::AppMessage;
use crate::app::state::{AppState, CustomizeSection};
use crate::services::config_service::find_env_value;
use crate::ui::components::{badge_pill, primary_pill_btn, secondary_pill_btn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

const MOODS: &[&str] = &["chill", "sleepy", "playful", "annoyed", "sad", "warm"];
const GROQ_PRESETS: &[&str] = &[
    "openai/gpt-oss-120b",
    "openai/gpt-oss-20b",
    "llama-3.3-70b-versatile",
];
const MC_GROQ_PRESETS: &[&str] = &["openai/gpt-oss-20b", "llama-3.1-8b-instant"];

pub fn render(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let avail_w = ui.available_width().max(520.0);
    let avail_h = ui.available_height().max(260.0);
    let gap = 12.0_f32;
    let sidebar_w = 210.0_f32;
    let detail_w = (avail_w - sidebar_w - gap).max(260.0);

    ui.horizontal_top(|ui| {
        // Left Sidebar: Customize Sections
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
                        ui.set_width(ui.available_width().max(150.0));
                        ui.set_height((avail_h - 24.0).max(200.0));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Customize")
                                    .font(FontId::proportional(13.5))
                                    .strong(),
                            );
                            ui.add_space(8.0);

                            let sections = [
                                (CustomizeSection::Mood, "Live Mood"),
                                (CustomizeSection::Models, "AI & Models"),
                                (CustomizeSection::VoiceAndMc, "Voice & Integrations"),
                            ];

                            for (sec, label) in sections {
                                let selected = state.customize_section == sec;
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
                                let stroke = if selected {
                                    Stroke::new(1.0_f32, theme.accent)
                                } else {
                                    Stroke::new(1.0_f32, theme.border.gamma_multiply(0.5))
                                };
                                let btn = egui::Button::new(
                                    RichText::new(label).color(fg).font(FontId::proportional(12.5)),
                                )
                                .fill(fill)
                                .stroke(stroke)
                                .corner_radius(CornerRadius::same(8))
                                .min_size(Vec2::new(ui.available_width().max(120.0), 32.0));
                                if ui.add(btn).clicked() {
                                    messages.push(AppMessage::SelectCustomizeSection(sec));
                                }
                                ui.add_space(4.0);
                            }
                        });
                    });
            },
        );

        ui.add_space(gap);

        // Right Content Panel
        ui.allocate_ui_with_layout(
            Vec2::new(detail_w, avail_h),
            Layout::top_down(Align::Min),
            |ui| {
                theme.card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width().max(220.0));
                    ui.set_height((avail_h - 28.0).max(200.0));

                    ScrollArea::vertical()
                        .id_salt("customize_detail_scroll")
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().max(200.0));
                            match state.customize_section {
                                CustomizeSection::Mood => {
                                    render_mood_section(ui, state, theme, messages);
                                }
                                CustomizeSection::Models => {
                                    render_models_section(ui, state, theme, messages);
                                }
                                CustomizeSection::VoiceAndMc => {
                                    render_integrations_section(ui, state, theme, messages);
                                }
                            }
                        });
                });
            },
        );
    });
}

fn render_mood_section(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.label(
        RichText::new("Live Mood Override")
            .font(FontId::proportional(15.0))
            .strong(),
    );
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new(
                "Updates `bot_state` in Supabase/SQLite immediately and syncs live to both Wispbyte & your local Mac.",
            )
            .font(FontId::proportional(12.0))
            .color(theme.text_secondary),
        )
        .wrap(),
    );
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        for mood in MOODS {
            let active = state.snapshot.mood.eq_ignore_ascii_case(mood);
            if draw_mood_card(ui, theme, mood, active, state.snapshot.connected) {
                messages.push(AppMessage::SetMood((*mood).to_string()));
            }
        }
    });
}

// --- ILLUSTRATED MOOD CARDS ---
// Draws a custom vector face & mood badge for each of Tahucchi's 6 moods
fn draw_mood_card(
    ui: &mut Ui,
    theme: &ThemePalette,
    mood: &str,
    active: bool,
    enabled: bool,
) -> bool {
    let desired = Vec2::new(134.0, 108.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(desired, sense);

    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool_with_time(
            resp.id.with(("mood_card", mood)),
            enabled && resp.hovered(),
            0.12,
        );
        let fill = if active {
            theme.select_bg
        } else if hover_t > 0.01 {
            theme.btn_sec_hover
        } else {
            theme.bg_subtle
        };
        let border = if active {
            Stroke::new(1.8_f32, theme.accent)
        } else {
            Stroke::new(1.0_f32, theme.border)
        };
        let draw_rect = if enabled && resp.is_pointer_button_down_on() {
            rect.translate(Vec2::new(0.0, 1.0))
        } else {
            rect
        };
        ui.painter()
            .rect_filled(draw_rect, CornerRadius::same(12), fill);
        ui.painter()
            .rect_stroke(draw_rect, CornerRadius::same(12), border, StrokeKind::Inside);

        let face_c = Pos2::new(draw_rect.center().x, draw_rect.top() + 42.0);
        let accent = match mood {
            "chill" => theme.success,
            "sleepy" => theme.accent,
            "playful" => theme.warning,
            "annoyed" => theme.danger,
            "sad" => Color32::from_rgb(0x4C, 0x8B, 0xF5),
            _ => Color32::from_rgb(0xE0, 0x5D, 0x6F), // warm
        };
        let ink = if enabled {
            theme.text_primary
        } else {
            theme.text_secondary
        };

        // Soft circular face base + expressive eyes/mouth per mood
        ui.painter()
            .circle_filled(face_c, 22.0, accent.gamma_multiply(0.20));
        ui.painter()
            .circle_stroke(face_c, 22.0, Stroke::new(1.6_f32, accent));

        match mood {
            "chill" => {
                // Relaxed half-lidded eyes + gentle smile
                ui.painter().line_segment(
                    [Pos2::new(face_c.x - 10.0, face_c.y - 4.0), Pos2::new(face_c.x - 4.0, face_c.y - 4.0)],
                    Stroke::new(2.0_f32, ink),
                );
                ui.painter().line_segment(
                    [Pos2::new(face_c.x + 4.0, face_c.y - 4.0), Pos2::new(face_c.x + 10.0, face_c.y - 4.0)],
                    Stroke::new(2.0_f32, ink),
                );
                paint_arc(ui.painter(), Pos2::new(face_c.x, face_c.y + 4.0), 7.0, 0.2, 2.9, Stroke::new(1.8_f32, ink));
            }
            "sleepy" => {
                // Closed drowsy arcs + floating "z"
                paint_arc(ui.painter(), Pos2::new(face_c.x - 7.0, face_c.y - 3.0), 4.0, 0.2, 2.9, Stroke::new(1.8_f32, ink));
                paint_arc(ui.painter(), Pos2::new(face_c.x + 7.0, face_c.y - 3.0), 4.0, 0.2, 2.9, Stroke::new(1.8_f32, ink));
                ui.painter().circle_stroke(Pos2::new(face_c.x, face_c.y + 8.0), 2.8, Stroke::new(1.6_f32, ink));
                ui.painter().text(
                    Pos2::new(face_c.x + 21.0, face_c.y - 16.0),
                    egui::Align2::CENTER_CENTER,
                    "zZ",
                    FontId::proportional(11.0),
                    accent,
                );
            }
            "playful" => {
                // One wink eye, one bright eye, big grin + sparkle star
                ui.painter().line_segment(
                    [Pos2::new(face_c.x - 10.0, face_c.y - 4.0), Pos2::new(face_c.x - 4.0, face_c.y - 6.0)],
                    Stroke::new(2.0_f32, ink),
                );
                ui.painter().circle_filled(Pos2::new(face_c.x + 7.0, face_c.y - 5.0), 2.4, ink);
                paint_arc(ui.painter(), Pos2::new(face_c.x, face_c.y + 2.0), 9.0, 0.15, 3.0, Stroke::new(2.0_f32, ink));
                ui.painter().circle_filled(Pos2::new(face_c.x + 22.0, face_c.y - 15.0), 2.8, accent);
            }
            "annoyed" => {
                // Angled brows + flat line mouth + anger vein mark
                ui.painter().line_segment(
                    [Pos2::new(face_c.x - 11.0, face_c.y - 9.0), Pos2::new(face_c.x - 4.0, face_c.y - 5.0)],
                    Stroke::new(2.0_f32, ink),
                );
                ui.painter().line_segment(
                    [Pos2::new(face_c.x + 11.0, face_c.y - 9.0), Pos2::new(face_c.x + 4.0, face_c.y - 5.0)],
                    Stroke::new(2.0_f32, ink),
                );
                ui.painter().circle_filled(Pos2::new(face_c.x - 7.0, face_c.y - 2.0), 2.0, ink);
                ui.painter().circle_filled(Pos2::new(face_c.x + 7.0, face_c.y - 2.0), 2.0, ink);
                ui.painter().line_segment(
                    [Pos2::new(face_c.x - 6.0, face_c.y + 8.0), Pos2::new(face_c.x + 6.0, face_c.y + 8.0)],
                    Stroke::new(1.8_f32, ink),
                );
                ui.painter().text(
                    Pos2::new(face_c.x + 21.0, face_c.y - 16.0),
                    egui::Align2::CENTER_CENTER,
                    "#",
                    FontId::proportional(13.0),
                    accent,
                );
            }
            "sad" => {
                // Droopy eyes + upturned sad curve + blue tear drop
                ui.painter().circle_filled(Pos2::new(face_c.x - 7.0, face_c.y - 4.0), 2.2, ink);
                ui.painter().circle_filled(Pos2::new(face_c.x + 7.0, face_c.y - 4.0), 2.2, ink);
                ui.painter().circle_filled(Pos2::new(face_c.x + 9.0, face_c.y + 3.0), 2.4, accent);
                paint_arc(ui.painter(), Pos2::new(face_c.x, face_c.y + 13.0), 7.0, 3.4, 6.0, Stroke::new(1.8_f32, ink));
            }
            _ => {
                // Warm happy curved eyes + rosy cheeks + gentle smile
                paint_arc(ui.painter(), Pos2::new(face_c.x - 7.0, face_c.y - 2.0), 4.0, 3.3, 6.1, Stroke::new(2.0_f32, ink));
                paint_arc(ui.painter(), Pos2::new(face_c.x + 7.0, face_c.y - 2.0), 4.0, 3.3, 6.1, Stroke::new(2.0_f32, ink));
                ui.painter().circle_filled(Pos2::new(face_c.x - 12.0, face_c.y + 3.0), 3.2, accent.gamma_multiply(0.45));
                ui.painter().circle_filled(Pos2::new(face_c.x + 12.0, face_c.y + 3.0), 3.2, accent.gamma_multiply(0.45));
                paint_arc(ui.painter(), Pos2::new(face_c.x, face_c.y + 3.0), 7.0, 0.2, 2.9, Stroke::new(1.8_f32, ink));
            }
        }

        // Mood name below the illustration
        let caption = format!("{mood}{}", if active { " *" } else { "" });
        ui.painter().text(
            Pos2::new(draw_rect.center().x, draw_rect.bottom() - 20.0),
            egui::Align2::CENTER_CENTER,
            caption,
            FontId::proportional(13.0),
            if active { theme.accent } else { ink },
        );
    }

    enabled && resp.clicked()
}

fn paint_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_rad: f32,
    end_rad: f32,
    stroke: Stroke,
) {
    let steps = 10;
    let pts: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = start_rad + (end_rad - start_rad) * t;
            Pos2::new(center.x + a.cos() * radius, center.y + a.sin() * radius)
        })
        .collect();
    painter.add(egui::Shape::line(pts, stroke));
}

fn render_models_section(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let brain_mode =
        find_env_value(&state.env_lines, "BRAIN_MODE").unwrap_or_else(|| "cloud".to_string());
    let groq_model = find_env_value(&state.env_lines, "GROQ_MODEL")
        .unwrap_or_else(|| "openai/gpt-oss-120b".to_string());
    let mc_groq_model = find_env_value(&state.env_lines, "MC_GROQ_MODEL")
        .unwrap_or_else(|| "openai/gpt-oss-20b".to_string());
    let mut openrouter_model = find_env_value(&state.env_lines, "OPENROUTER_MODEL")
        .unwrap_or_else(|| "openrouter/free".to_string());

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("AI Brain & Model Routing")
                .font(FontId::proportional(15.0))
                .strong(),
        );
        badge_pill(
            ui,
            "Saved to .env",
            theme.bg_subtle,
            theme.text_secondary,
            theme.border,
        );
    });
    ui.add_space(10.0);

    ui.label(
        RichText::new("Brain Mode")
            .font(FontId::proportional(12.0))
            .color(theme.text_secondary),
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for mode in ["cloud", "local"] {
            let active = brain_mode.eq_ignore_ascii_case(mode);
            let resp = if active {
                primary_pill_btn(ui, theme, mode, true)
            } else {
                secondary_pill_btn(ui, theme, mode, true)
            };
            if resp.clicked() {
                messages.push(AppMessage::SetEnvEntry {
                    key: "BRAIN_MODE".to_string(),
                    value: mode.to_string(),
                });
            }
        }
    });

    ui.add_space(12.0);
    ui.label(
        RichText::new("Primary Groq Model (Discord Chat & Voice)")
            .font(FontId::proportional(12.0))
            .color(theme.text_secondary),
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for preset in GROQ_PRESETS {
            let active = groq_model == *preset;
            let resp = if active {
                primary_pill_btn(ui, theme, preset, true)
            } else {
                secondary_pill_btn(ui, theme, preset, true)
            };
            if resp.clicked() {
                messages.push(AppMessage::SetEnvEntry {
                    key: "GROQ_MODEL".to_string(),
                    value: (*preset).to_string(),
                });
            }
        }
    });

    ui.add_space(12.0);
    ui.label(
        RichText::new("Minecraft Groq Model")
            .font(FontId::proportional(12.0))
            .color(theme.text_secondary),
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for preset in MC_GROQ_PRESETS {
            let active = mc_groq_model == *preset;
            let resp = if active {
                primary_pill_btn(ui, theme, preset, true)
            } else {
                secondary_pill_btn(ui, theme, preset, true)
            };
            if resp.clicked() {
                messages.push(AppMessage::SetEnvEntry {
                    key: "MC_GROQ_MODEL".to_string(),
                    value: (*preset).to_string(),
                });
            }
        }
    });

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.label("OpenRouter Fallback Model:");
        if ui
            .add(
                TextEdit::singleline(&mut openrouter_model)
                    .desired_width((ui.available_width() - 20.0).max(160.0)),
            )
            .changed()
        {
            messages.push(AppMessage::SetEnvEntry {
                key: "OPENROUTER_MODEL".to_string(),
                value: openrouter_model,
            });
        }
    });

    ui.add_space(14.0);
    if primary_pill_btn(ui, theme, "Save Bot Customization", true).clicked() {
        messages.push(AppMessage::SaveEnv);
    }
}

fn render_integrations_section(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let mut voice_msg = env_bool(&state.env_lines, "VOICE_MSG_ENABLED", true);
    let mut voice_listen = env_bool(&state.env_lines, "VOICE_LISTEN_ENABLED", true);
    let mut mc_bridge = env_bool(&state.env_lines, "MC_BRIDGE_ENABLED", true);
    let mut ollama_enabled = env_bool(&state.env_lines, "OLLAMA_ENABLED", true);
    let mut mc_owner = find_env_value(&state.env_lines, "MC_OWNER_NAME")
        .unwrap_or_else(|| "TahuAtauTempeh".to_string());

    ui.label(
        RichText::new("Voice & Integrations")
            .font(FontId::proportional(15.0))
            .strong(),
    );
    ui.add_space(8.0);

    if ui
        .checkbox(&mut voice_msg, "Enable Discord Voice Messages")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "VOICE_MSG_ENABLED".to_string(),
            value: bool_str(voice_msg),
        });
    }
    if ui
        .checkbox(&mut voice_listen, "Enable Voice Chat Listening (Mac VC)")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "VOICE_LISTEN_ENABLED".to_string(),
            value: bool_str(voice_listen),
        });
    }
    if ui
        .checkbox(&mut mc_bridge, "Enable Minecraft Bridge Polling")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "MC_BRIDGE_ENABLED".to_string(),
            value: bool_str(mc_bridge),
        });
    }
    if ui
        .checkbox(&mut ollama_enabled, "Enable Local Ollama Fallback")
        .changed()
    {
        messages.push(AppMessage::SetEnvEntry {
            key: "OLLAMA_ENABLED".to_string(),
            value: bool_str(ollama_enabled),
        });
    }

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.label("Minecraft Owner IGN:");
        if ui
            .add(TextEdit::singleline(&mut mc_owner).desired_width(200.0))
            .changed()
        {
            messages.push(AppMessage::SetEnvEntry {
                key: "MC_OWNER_NAME".to_string(),
                value: mc_owner,
            });
        }
    });

    ui.add_space(14.0);
    ui.horizontal_wrapped(|ui| {
        if primary_pill_btn(ui, theme, "Save Bot Customization", true).clicked() {
            messages.push(AppMessage::SaveEnv);
        }
        ui.label(
            RichText::new("Restart the bot for .env changes to take effect. Secrets & keys live in Settings.")
                .font(FontId::proportional(11.5))
                .color(theme.text_secondary),
        );
    });
}

fn env_bool(lines: &[crate::services::config_service::EnvLine], key: &str, default: bool) -> bool {
    match find_env_value(lines, key) {
        Some(v) => !matches!(v.to_ascii_lowercase().as_str(), "false" | "0" | "no" | "off"),
        None => default,
    }
}

fn bool_str(v: bool) -> String {
    if v { "true" } else { "false" }.to_string()
}

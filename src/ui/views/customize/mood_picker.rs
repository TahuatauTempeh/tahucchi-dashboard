// illustrated pixel-art mood picker cards for overriding tahucchi's live mood

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};

// selectable bot mood names synchronized across wispbyte and mac
const moods: &[&str] = &["chill", "sleepy", "playful", "annoyed", "sad", "warm"];

// fn renderMoodSection(ui, state, theme, messages)
// └── renders the live mood heading and wrapped grid of clickable pixel mood cards
pub(crate) fn renderMoodSection(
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
        for mood in moods {
            let active = state.snapshot.mood.eq_ignore_ascii_case(mood);
            if drawMoodCard(ui, theme, mood, active, state.snapshot.connected) {
                messages.push(AppMessage::SetMood((*mood).to_string()));
            }
        }
    });
}

// fn drawMoodCard(ui, theme, mood, active, enabled)
// └── renders one clickable mood card containing a 12x12 pixel-art icon and label
fn drawMoodCard(ui: &mut Ui, theme: &ThemePalette, mood: &str, active: bool, enabled: bool) -> bool {
    let desired = Vec2::new(134.0, 108.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);

    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool_with_time(
            response.id.with(("mood_card", mood)),
            enabled && response.hovered(),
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
        let draw_rect = if enabled && response.is_pointer_button_down_on() {
            rect.translate(Vec2::new(0.0, 1.0))
        } else {
            rect
        };
        ui.painter()
            .rect_filled(draw_rect, CornerRadius::same(12), fill);
        ui.painter()
            .rect_stroke(draw_rect, CornerRadius::same(12), border, StrokeKind::Inside);

        let face_center = Pos2::new(draw_rect.center().x, draw_rect.top() + 42.0);
        let accent = match mood {
            "chill" => theme.success,
            "sleepy" => theme.accent,
            "playful" => theme.warning,
            "annoyed" => theme.danger,
            "sad" => Color32::from_rgb(0x4C, 0x8B, 0xF5),
            _ => Color32::from_rgb(0xE0, 0x5D, 0x6F),
        };
        let ink = if enabled {
            theme.text_primary
        } else {
            theme.text_secondary
        };

        drawPixelMoodIcon(ui.painter(), face_center, mood, accent, ink);

        let caption = format!("{mood}{}", if active { " *" } else { "" });
        ui.painter().text(
            Pos2::new(draw_rect.center().x, draw_rect.bottom() - 20.0),
            egui::Align2::CENTER_CENTER,
            caption,
            FontId::proportional(13.0),
            if active { theme.accent } else { ink },
        );
    }

    enabled && response.clicked()
}

// fn drawPixelMoodIcon(painter, center, mood, accent, ink)
// └── paints a crisp 12x12 pixel grid face scaled cleanly at 4px per cell
fn drawPixelMoodIcon(
    painter: &egui::Painter,
    center: Pos2,
    mood: &str,
    accent: Color32,
    ink: Color32,
) {
    let grid: [&str; 12] = match mood {
        "chill" => [
            "...OOOOOO...",
            "..OFFFFFFO..",
            ".OFFFFFFFFO.",
            ".OFFEEFFEEO.",
            ".OFFFFFFFFO.",
            ".OFFFFFFFFO.",
            ".OFFEFFFFEO.",
            ".OFFFEEEEFO.",
            "..OFFFFFFO..",
            "...OOOOOO...",
            "..........HH",
            "........HH..",
        ],
        "sleepy" => [
            "...OOOOOO.HH",
            "..OFFFFFFO.H",
            ".OFFFFFFFFOH",
            ".OFFFFFFFFO.",
            ".OFFEEFFEEO.",
            ".OFFFFFFFFO.",
            ".OFFFFEEFFO.",
            ".OFFFFFFFFO.",
            "..OFFFFFFO..",
            "...OOOOOO...",
            "............",
            "............",
        ],
        "playful" => [
            "...OOOOOO..H",
            "..OFFFFFFOHH",
            ".OFFFFFFFFOH",
            ".OFFFFFFFFO.",
            ".OFFEEFFEOO.",
            ".OFFFFFFFFO.",
            ".OFFEFFFFEO.",
            ".OFFFEEEEFO.",
            "..OFFFFFFO..",
            "...OOOOOO...",
            "............",
            "............",
        ],
        "annoyed" => [
            "...OOOOOO.HH",
            "..OFFFFFFOH.",
            ".OFEFFFFEFO.",
            ".OFFEFFEFHO.",
            ".OFFFFFFFFO.",
            ".OFFFFFFFFO.",
            ".OFFFEEEEFO.",
            ".OFFFFFFFFO.",
            "..OFFFFFFO..",
            "...OOOOOO...",
            "............",
            "............",
        ],
        "sad" => [
            "...OOOOOO...",
            "..OFFFFFFO..",
            ".OFFFFFFFFO.",
            ".OFFFFFFFFO.",
            ".OFFEFFFEFO.",
            ".OFFFFFFHFO.",
            ".OFFFEEEEFO.",
            ".OFFEFFFFEO.",
            "..OFFFFFFO..",
            "...OOOOOO...",
            "............",
            "............",
        ],
        _ => [
            "...OOOOOO...",
            "..OFFFFFFO..",
            ".OFFFFFFFFO.",
            ".OFFEFFFEFO.",
            ".OFEFEFEFFO.",
            ".OHFFFFFFHO.",
            ".OFFEFFFFEO.",
            ".OFFFEEEEFO.",
            "..OFFFFFFO..",
            "...OOOOOO...",
            "............",
            "............",
        ],
    };

    let px = 4.0_f32;
    let origin = Pos2::new(center.x - 6.0 * px, center.y - 6.0 * px);
    let fill_color = accent.gamma_multiply(0.24);

    for (row_idx, row) in grid.iter().enumerate() {
        for (col_idx, ch) in row.chars().enumerate() {
            let color = match ch {
                'O' | 'H' => accent,
                'F' => fill_color,
                'E' => ink,
                _ => continue,
            };
            let square = egui::Rect::from_min_size(
                Pos2::new(origin.x + (col_idx as f32) * px, origin.y + (row_idx as f32) * px),
                Vec2::splat(px),
            );
            painter.rect_filled(square, 0.0, color);
        }
    }
}

// custom retro pixel cursor sprites replacing default os arrow, hand, and i-beam

use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Color32, LayerId, Order, Pos2, Rect, Vec2};

// fn paintPixelCursor(ctx: &egui::Context, theme: &ThemePalette, enabled: bool)
// └── draws crisp pixel-art cursor sprites on the top overlay layer when enabled
pub fn paintPixelCursor(ctx: &egui::Context, theme: &ThemePalette, enabled: bool) {
    if !enabled {
        return;
    }

    let Some(pointer_pos) = ctx.input(|input| input.pointer.hover_pos()) else {
        return;
    };

    let requested = ctx.output(|output| output.cursor_icon);
    let kind = match requested {
        egui::CursorIcon::Default => 0,
        egui::CursorIcon::PointingHand | egui::CursorIcon::Grab | egui::CursorIcon::Grabbing => 1,
        egui::CursorIcon::Text | egui::CursorIcon::VerticalText => 2,
        _ => return,
    };

    ctx.output_mut(|output| output.cursor_icon = egui::CursorIcon::None);

    let pressed = ctx.input(|input| input.pointer.primary_down());
    let press_shift = if pressed {
        Vec2::new(1.0, 1.0)
    } else {
        Vec2::ZERO
    };

    let painter = ctx.layer_painter(LayerId::new(
        Order::Debug,
        egui::Id::new("tahucchi_pixel_cursor_layer"),
    ));

    let pixel_size = 2.0_f32;
    let outline = if theme.is_dark {
        Color32::from_rgb(0x12, 0x12, 0x16)
    } else {
        theme.text_primary
    };
    let body = if pressed {
        theme.accent
    } else {
        Color32::from_rgb(0xFF, 0xFC, 0xF7)
    };
    let accent = theme.accent;

    let (sprite, hotspot): (&[&str], Vec2) = match kind {
        1 => (
            &[
                "....OO.......",
                "...OAAO......",
                "...OAAO......",
                "...OFFO......",
                "...OFFOOO....",
                "...OFFOFFOO..",
                ".OOFFOFFOFFO.",
                "OAFFFOFFOFFO.",
                "OAFFFFFFFFFFO",
                ".OFFFFFFFFFFO",
                "..OFFFFFFFFFO",
                "..OFFFFFFFFO.",
                "...OAAAAAAO..",
                "...OOOOOOOO..",
                ".............",
            ],
            Vec2::new(4.0 * pixel_size, 0.0),
        ),
        2 => (
            &[
                "OOOOOOO",
                "OAAAAAO",
                "OOOFFOO",
                "..OFO..",
                "..OFO..",
                "..OFO..",
                "..OFO..",
                "..OFO..",
                "..OFO..",
                "..OFO..",
                "OOOFFOO",
                "OAAAAAO",
                "OOOOOOO",
            ],
            Vec2::new(3.0 * pixel_size, 6.0 * pixel_size),
        ),
        _ => (
            &[
                "OO..........",
                "OAO.........",
                "OFFO........",
                "OFFFO.......",
                "OFFFFO......",
                "OFFFFFO.....",
                "OFFFFFFO....",
                "OFFFFFFFO...",
                "OFFFFFFFFO..",
                "OFFFFFAAAAO.",
                "OFFOFOOOOO..",
                "OFO.OFO.....",
                "OO..OFFO....",
                "....OFFO....",
                ".....OO.....",
            ],
            Vec2::ZERO,
        ),
    };

    let origin = pointer_pos - hotspot + press_shift;
    for (row_index, row) in sprite.iter().enumerate() {
        for (col_index, ch) in row.chars().enumerate() {
            let color = match ch {
                'O' => outline,
                'F' => body,
                'A' => accent,
                _ => continue,
            };
            let square = Rect::from_min_size(
                Pos2::new(
                    origin.x + (col_index as f32) * pixel_size,
                    origin.y + (row_index as f32) * pixel_size,
                ),
                Vec2::splat(pixel_size),
            );
            painter.rect_filled(square, 0.0, color);
        }
    }
}

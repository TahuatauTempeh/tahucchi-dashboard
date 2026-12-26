// pixelated discord bot avatar loader and nearest-neighbor downsampler

use crate::app::state::AppState;
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Color32, ColorImage, CornerRadius, Pos2, Rect, Stroke, StrokeKind, TextureOptions, Ui, Vec2};

// target square resolution for tahucchi's pixelated avatar
const bot_avatar_pixel_res: usize = 24;

// fn ensurePixelatedBotAvatar(ctx, state)
// └── downsamples tahucchi's discord avatar once into a crisp pixelated gpu texture
pub(crate) fn ensurePixelatedBotAvatar(ctx: &egui::Context, state: &mut AppState) {
    if state.bot_avatar_texture.is_some() {
        return;
    }

    let Some(ref bot_meta) = state.snapshot.bot_profile else {
        return;
    };
    let Some((src_w, src_h, ref src_rgba)) = bot_meta.avatar_rgba else {
        return;
    };
    if src_w == 0 || src_h == 0 || src_rgba.len() < src_w * src_h * 4 {
        return;
    }

    let pixels = pixelateRgbaNearest(src_rgba, src_w, src_h, bot_avatar_pixel_res);
    let image = ColorImage::from_rgba_unmultiplied(
        [bot_avatar_pixel_res, bot_avatar_pixel_res],
        &pixels,
    );
    state.bot_avatar_texture = Some(ctx.load_texture(
        "tahucchi_bot_discord_avatar_px",
        image,
        TextureOptions::NEAREST,
    ));
}

// fn pixelateRgbaNearest(src_rgba, src_w, src_h, target)
// └── shrinks an rgba buffer to target x target using nearest-neighbor sampling
pub(crate) fn pixelateRgbaNearest(
    src_rgba: &[u8],
    src_w: usize,
    src_h: usize,
    target: usize,
) -> Vec<u8> {
    let mut output = vec![0_u8; target * target * 4];
    for y in 0..target {
        let sy = (y * src_h) / target;
        for x in 0..target {
            let sx = (x * src_w) / target;
            let src_idx = (sy * src_w + sx) * 4;
            let dst_idx = (y * target + x) * 4;
            output[dst_idx..dst_idx + 4].copy_from_slice(&src_rgba[src_idx..src_idx + 4]);
        }
    }
    output
}

// fn drawBotAvatar(ui, state, theme, size)
// └── renders the pixelated bot avatar or a crisp fallback pixel mini-portrait
pub(crate) fn drawBotAvatar(ui: &mut Ui, state: &AppState, theme: &ThemePalette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), theme.bg_card);

    if let Some(ref texture) = state.bot_avatar_texture {
        let inner = rect.shrink(2.0);
        ui.painter().image(
            texture.id(),
            inner,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        let cell = (size - 4.0) / 8.0;
        let ox = rect.left() + 2.0;
        let oy = rect.top() + 2.0;
        let hair = Color32::from_rgb(0x4F, 0x43, 0x4A);
        let skin = Color32::from_rgb(0xF2, 0xCF, 0xD1);
        let eye = Color32::from_rgb(0x6B, 0x77, 0x9B);
        let paint_cell = |cx: usize, cy: usize, color: Color32| {
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(ox + cx as f32 * cell, oy + cy as f32 * cell),
                    Vec2::splat(cell),
                ),
                CornerRadius::ZERO,
                color,
            );
        };
        for cx in 1..7 {
            paint_cell(cx, 1, hair);
            paint_cell(cx, 2, hair);
        }
        for cx in 1..7 {
            for cy in 3..7 {
                paint_cell(cx, cy, skin);
            }
        }
        paint_cell(2, 4, eye);
        paint_cell(5, 4, eye);
        paint_cell(3, 6, Color32::from_rgb(0x5E, 0x3E, 0x3C));
        paint_cell(4, 6, Color32::from_rgb(0x5E, 0x3E, 0x3C));
    }

    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.5_f32, theme.accent),
        StrokeKind::Inside,
    );
}

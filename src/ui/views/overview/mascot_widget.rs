// dancing companion mascot widget and rotating 3d wireframe cube fallback

use crate::app::state::AppState;
use crate::ui::theme::ThemePalette;
use eframe::egui::{Color32, ColorImage, Pos2, Rect, Sense, Stroke, TextureOptions, Ui, Vec2};
use std::time::Instant;

// fn renderMascotWidget(ui, state, theme)
// └── renders either the loaded dancing gif/png frames or a rotating wireframe cube
pub(crate) fn renderMascotWidget(ui: &mut Ui, state: &mut AppState, theme: &ThemePalette) {
    let size = state.config.mascot_size.clamp(48.0, 96.0);

    // upload decoded mascot frames into gpu textures once
    if !state.mascot_frames.is_empty() && state.mascot_textures.len() != state.mascot_frames.len() {
        let options = if state.config.mascot_pixelated {
            TextureOptions::NEAREST
        } else {
            TextureOptions::LINEAR
        };
        state.mascot_textures = state
            .mascot_frames
            .iter()
            .enumerate()
            .map(|(index, frame)| {
                let image =
                    ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba);
                ui.ctx()
                    .load_texture(format!("mascot_frame_{index}"), image, options)
            })
            .collect();
    }

    if !state.mascot_textures.is_empty() {
        if state.mascot_frames.len() > 1 {
            let delay = state
                .mascot_frames
                .get(state.mascot_frame_idx)
                .map(|frame| frame.delay_ms.max(20))
                .unwrap_or(100);
            if state.mascot_last_frame_at.elapsed().as_millis() as u64 >= delay {
                state.mascot_frame_idx = (state.mascot_frame_idx + 1) % state.mascot_textures.len();
                state.mascot_last_frame_at = Instant::now();
            }
        }

        let texture =
            &state.mascot_textures[state.mascot_frame_idx.min(state.mascot_textures.len() - 1)];
        let bounce = if state.mascot_frames.len() == 1 {
            let elapsed = ui.ctx().input(|input| input.time) as f32;
            (elapsed * 5.2).sin().abs() * 5.0
        } else {
            0.0
        };

        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        let img_rect = rect.translate(Vec2::new(0.0, -bounce));
        let tint = if state.config.mascot_outline_only {
            theme.accent
        } else {
            Color32::WHITE
        };
        ui.painter().image(
            texture.id(),
            img_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            tint,
        );
        response.on_hover_text("Customize in Settings -> Mascot / Dancing Widget");
    } else {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        if ui.is_rect_visible(rect) {
            drawRotatingCube(ui, rect, theme);
        }
        response.on_hover_text("Upload a dancing GIF or PNG in Settings -> Mascot");
    }
}

// fn drawRotatingCube(ui, rect, theme)
// └── projects and draws a rotating 3d wireframe cube fallback
fn drawRotatingCube(ui: &Ui, rect: Rect, theme: &ThemePalette) {
    let elapsed = ui.ctx().input(|input| input.time) as f32;
    let (sin_x, cos_x) = (elapsed * 0.9).sin_cos();
    let (sin_y, cos_y) = (elapsed * 1.35).sin_cos();

    let scale = rect.width().min(rect.height()) * 0.30;
    let center = rect.center();

    let vertices: [[f32; 3]; 8] = [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];

    let mut projected = [Pos2::ZERO; 8];
    for (index, [x, y, z]) in vertices.iter().enumerate() {
        let x1 = x * cos_y - z * sin_y;
        let z1 = x * sin_y + z * cos_y;
        let y2 = y * cos_x - z1 * sin_x;
        let z2 = y * sin_x + z1 * cos_x;
        let perspective = 3.2 / (3.2 - z2 * 0.45);
        projected[index] = Pos2::new(
            center.x + x1 * scale * perspective,
            center.y + y2 * scale * perspective,
        );
    }

    let edges: [(usize, usize); 12] = [
        (0, 1), (1, 2), (2, 3), (3, 0),
        (4, 5), (5, 6), (6, 7), (7, 4),
        (0, 4), (1, 5), (2, 6), (3, 7),
    ];

    ui.painter()
        .circle_filled(center, scale * 1.15, theme.accent.gamma_multiply(0.08));
    for (start, end) in edges {
        ui.painter()
            .line_segment([projected[start], projected[end]], Stroke::new(2.0_f32, theme.accent));
    }
    for point in projected {
        ui.painter().circle_filled(point, 2.5, theme.nav_active_border);
    }
}

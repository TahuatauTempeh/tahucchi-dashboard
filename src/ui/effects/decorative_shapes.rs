// soft drifting tofu-cube and diamond background shapes

use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Color32, Pos2, Stroke};

// fn paintDecorativeShapes(ui: &egui::Ui, theme: &ThemePalette)
// └── paints gentle floating background shapes behind cards to keep the workspace lively
pub fn paintDecorativeShapes(ui: &egui::Ui, theme: &ThemePalette) {
    let rect = ui.max_rect();
    if rect.width() < 200.0 || rect.height() < 200.0 {
        return;
    }

    let elapsed = ui.ctx().input(|input| input.time) as f32;
    let painter = ui.painter();

    let accent_soft = Color32::from_rgba_unmultiplied(
        theme.accent.r(),
        theme.accent.g(),
        theme.accent.b(),
        if theme.is_dark { 22 } else { 26 },
    );
    let warn_soft = Color32::from_rgba_unmultiplied(
        theme.warning.r(),
        theme.warning.g(),
        theme.warning.b(),
        if theme.is_dark { 18 } else { 22 },
    );
    let border_soft = Color32::from_rgba_unmultiplied(
        theme.border.r(),
        theme.border.g(),
        theme.border.b(),
        if theme.is_dark { 28 } else { 36 },
    );

    let spots: [(Pos2, f32, f32, Color32, bool); 6] = [
        (
            Pos2::new(
                rect.left() + 36.0,
                rect.top() + 38.0 + (elapsed * 0.7).sin() * 5.0,
            ),
            22.0,
            0.22,
            accent_soft,
            false,
        ),
        (
            Pos2::new(
                rect.right() - 42.0,
                rect.top() + 52.0 + (elapsed * 0.6).cos() * 6.0,
            ),
            14.0,
            -0.18,
            border_soft,
            false,
        ),
        (
            Pos2::new(
                rect.left() + 58.0,
                rect.bottom() - 46.0 + (elapsed * 0.8).cos() * 4.0,
            ),
            12.0,
            0.35,
            warn_soft,
            true,
        ),
        (
            Pos2::new(
                rect.right() - 60.0,
                rect.bottom() - 42.0 + (elapsed * 0.5).sin() * 5.0,
            ),
            24.0,
            -0.15,
            accent_soft,
            false,
        ),
        (
            Pos2::new(
                rect.center().x - 160.0,
                rect.bottom() - 28.0 + (elapsed * 0.9).sin() * 3.0,
            ),
            10.0,
            0.45,
            border_soft,
            true,
        ),
        (
            Pos2::new(
                rect.center().x + 190.0,
                rect.top() + 26.0 + (elapsed * 0.65).cos() * 4.0,
            ),
            11.0,
            0.25,
            warn_soft,
            true,
        ),
    ];

    for (center, half, rotation, color, is_diamond) in spots {
        if is_diamond {
            let points = [
                Pos2::new(center.x, center.y - half),
                Pos2::new(center.x + half, center.y),
                Pos2::new(center.x, center.y + half),
                Pos2::new(center.x - half, center.y),
            ];
            painter.add(egui::Shape::convex_polygon(
                points.to_vec(),
                color,
                Stroke::NONE,
            ));
        } else {
            let (sin_r, cos_r) = rotation.sin_cos();
            let corners = [(-half, -half), (half, -half), (half, half), (-half, half)];
            let points: Vec<Pos2> = corners
                .iter()
                .map(|(x, y)| {
                    Pos2::new(
                        center.x + x * cos_r - y * sin_r,
                        center.y + x * sin_r + y * cos_r,
                    )
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
        }
    }
}

// click spark particles, rising bubbles, and foreground transition overlay rendering

use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Color32, LayerId, Order, Pos2, Rect, Stroke, Vec2};

// tiny radial spark spawned wherever the user clicks
#[derive(Clone, Debug)]
pub(crate) struct Spark {
    pub(crate) pos: Pos2,
    pub(crate) vel: Vec2,
    pub(crate) age: f32,
    pub(crate) max_age: f32,
    pub(crate) size: f32,
    pub(crate) warm: bool,
}

// rising bubble spawned during tab transitions and startup reveal
#[derive(Clone, Debug)]
pub(crate) struct RouteBubble {
    pub(crate) pos: Pos2,
    pub(crate) vel: Vec2,
    pub(crate) age: f32,
    pub(crate) max_age: f32,
    pub(crate) radius: f32,
    pub(crate) use_accent: bool,
}

// fn spawnClickSparks(sparks: &mut Vec<Spark>, origin: Pos2)
// └── spawns eight radiating sparks around the pointer click position
pub(crate) fn spawnClickSparks(sparks: &mut Vec<Spark>, origin: Pos2) {
    if sparks.len() > 64 {
        sparks.drain(0..16);
    }

    for index in 0..8 {
        let angle = (index as f32) * std::f32::consts::FRAC_PI_4 + 0.2;
        let (sin_a, cos_a) = angle.sin_cos();
        let speed = if index % 2 == 0 { 95.0 } else { 62.0 };
        sparks.push(Spark {
            pos: origin,
            vel: Vec2::new(cos_a * speed, sin_a * speed),
            age: 0.0,
            max_age: 0.34,
            size: if index % 2 == 0 { 2.8 } else { 2.0 },
            warm: index % 2 == 0,
        });
    }
}

// fn spawnStartupRevealBubbles(bubbles: &mut Vec<RouteBubble>, screen: Rect)
// └── seeds 32 burst and rising bubbles for the startup loading screen reveal
pub(crate) fn spawnStartupRevealBubbles(bubbles: &mut Vec<RouteBubble>, screen: Rect) {
    bubbles.clear();
    let center = screen.center();
    let width = screen.width().max(480.0);
    let height = screen.height().max(320.0);

    for index in 0..32 {
        let fi = index as f32;
        let (x, y, vx, vy) = if index < 14 {
            let angle = (fi / 14.0) * std::f32::consts::TAU + 0.15;
            let (sin_a, cos_a) = angle.sin_cos();
            let distance = 34.0 + ((index * 19) % 28) as f32;
            let speed = 52.0 + ((index * 17) % 34) as f32;
            (
                center.x + cos_a * distance,
                center.y + sin_a * distance,
                cos_a * speed,
                sin_a * speed - 44.0,
            )
        } else {
            let frac_x = ((index - 14) as f32 + 0.5) / 18.0;
            let x = screen.left() + 56.0 + frac_x * (width - 112.0);
            let y = screen.bottom() - 24.0 - (((index * 29) % 100) as f32 / 100.0) * (height * 0.65);
            let vx = if index % 2 == 0 { 14.0 } else { -14.0 };
            let vy = -(36.0 + ((index * 23) % 54) as f32);
            (x, y, vx, vy)
        };

        let max_age = 0.85 + ((index * 19) % 176) as f32 / 100.0;
        let radius = 4.0 + ((index * 11) % 92) as f32 / 10.0;
        bubbles.push(RouteBubble {
            pos: Pos2::new(x, y),
            vel: Vec2::new(vx, vy),
            age: 0.0,
            max_age,
            radius,
            use_accent: index % 2 == 0,
        });
    }
}

// fn spawnRouteBubbles(bubbles: &mut Vec<RouteBubble>, screen: Rect)
// └── seeds 14 gentle rising bubbles across the page during a route switch
pub(crate) fn spawnRouteBubbles(bubbles: &mut Vec<RouteBubble>, screen: Rect) {
    bubbles.clear();
    let width = screen.width().max(400.0);
    let height = screen.height().max(300.0);

    for index in 0..14 {
        let fi = index as f32;
        let frac_x = (fi + 0.5) / 14.0;
        let x = screen.left() + 72.0 + frac_x * (width - 110.0);
        let y_jitter = ((index * 37) % 100) as f32 / 100.0;
        let y = screen.bottom() - 40.0 - y_jitter * (height * 0.52);
        let speed_y = 28.0 + ((index * 23) % 37) as f32;
        let sway_x = if index % 2 == 0 { 8.0 } else { -8.0 };
        let max_age = 0.42 + ((index * 19) % 21) as f32 / 100.0;
        let radius = 3.0 + ((index * 13) % 46) as f32 / 10.0;
        bubbles.push(RouteBubble {
            pos: Pos2::new(x, y),
            vel: Vec2::new(sway_x, -speed_y),
            age: 0.0,
            max_age,
            radius,
            use_accent: index % 2 == 0,
        });
    }
}

// fn paintOverlay(...)
// └── paints rings, sweep lines, rising bubbles, shimmer bars, and click sparks
pub(crate) fn paintOverlay(
    ctx: &egui::Context,
    theme: &ThemePalette,
    sparks: &[Spark],
    route_bubbles: &[RouteBubble],
    startup_reveal: f32,
    route_transition: f32,
    refresh_pulse: f32,
    settings_pulse: f32,
) {
    let painter = ctx.layer_painter(LayerId::new(
        Order::Foreground,
        egui::Id::new("tahucchi_ui_effects_layer"),
    ));
    let screen = ctx.screen_rect();

    // double expanding rings radiating from center during startup reveal
    if startup_reveal < 1.0 {
        let center = screen.center();
        let max_radius = screen.width().max(screen.height()) * 0.56;
        for delay in [0.0_f32, 0.14_f32] {
            let progress = ((startup_reveal - delay) / (1.0 - delay)).clamp(0.0, 1.0);
            if progress <= 0.0 || progress >= 1.0 {
                continue;
            }
            let eased = 1.0 - (1.0 - progress).powi(3);
            let radius = 36.0 + eased * max_radius;
            let alpha =
                ((1.0 - progress).powi(2) * if delay == 0.0 { 115.0 } else { 78.0 }) as u8;
            let base = if delay == 0.0 {
                theme.accent
            } else {
                theme.warning
            };
            painter.circle_stroke(
                center,
                radius,
                Stroke::new(
                    if delay == 0.0 { 3.0_f32 } else { 2.0_f32 },
                    Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha),
                ),
            );
        }
    }

    // top sweep line and left hub ripple on tab switch
    if route_transition < 1.0 {
        let alpha = ((1.0 - route_transition) * 230.0) as u8;
        let sweep_width = (screen.width() * (0.25 + route_transition * 0.75)).min(screen.width());
        let bar = Rect::from_min_size(screen.left_top(), Vec2::new(sweep_width, 2.5));
        painter.rect_filled(
            bar,
            0.0,
            Color32::from_rgba_unmultiplied(theme.accent.r(), theme.accent.g(), theme.accent.b(), alpha),
        );

        let hub = Pos2::new(screen.left(), screen.center().y);
        let ripple_radius = 28.0 + route_transition * (screen.width() * 0.42);
        let ripple_alpha = ((1.0 - route_transition).powi(2) * 85.0) as u8;
        painter.circle_stroke(
            hub,
            ripple_radius,
            Stroke::new(
                2.0_f32,
                Color32::from_rgba_unmultiplied(
                    theme.accent.r(),
                    theme.accent.g(),
                    theme.accent.b(),
                    ripple_alpha,
                ),
            ),
        );
    }

    // rising bubbly circles with tiny specular highlights
    for bubble in route_bubbles {
        let life = (1.0 - bubble.age / bubble.max_age).clamp(0.0, 1.0);
        let base = if bubble.use_accent {
            theme.accent
        } else {
            theme.warning
        };
        let fill = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (life * 92.0) as u8);
        let outline =
            Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (life * 145.0) as u8);
        let drawn_radius = bubble.radius * (0.75 + 0.35 * (1.0 - life));
        painter.circle_filled(bubble.pos, drawn_radius, fill);
        painter.circle_stroke(bubble.pos, drawn_radius, Stroke::new(1.0_f32, outline));
        painter.circle_filled(
            Pos2::new(
                bubble.pos.x - bubble.radius * 0.28,
                bubble.pos.y - bubble.radius * 0.28,
            ),
            (bubble.radius * 0.24).max(1.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, (life * 165.0) as u8),
        );
    }

    // horizontal shimmer sweeping across the top edge while refreshing
    if refresh_pulse > 0.01 {
        let progress = 1.0 - refresh_pulse;
        let sweep_x = screen.left() + progress * (screen.width() + 180.0) - 180.0;
        let alpha = (refresh_pulse * 220.0).min(220.0) as u8;
        let shimmer = Rect::from_min_size(screen.left_top(), Vec2::new(180.0, 3.0))
            .translate(Vec2::new(sweep_x - screen.left(), 0.0))
            .intersect(screen);
        painter.rect_filled(
            shimmer,
            0.0,
            Color32::from_rgba_unmultiplied(theme.accent.r(), theme.accent.g(), theme.accent.b(), alpha),
        );
    }

    // subtle green top pulse when toggling settings sections
    if settings_pulse > 0.01 {
        let alpha = (settings_pulse * 120.0) as u8;
        let color = Color32::from_rgba_unmultiplied(
            theme.success.r(),
            theme.success.g(),
            theme.success.b(),
            alpha,
        );
        painter.line_segment([screen.left_top(), screen.right_top()], Stroke::new(3.0_f32, color));
    }

    // radiating click sparks
    for spark in sparks {
        let life = (1.0 - spark.age / spark.max_age).clamp(0.0, 1.0);
        let base = if spark.warm {
            theme.accent
        } else {
            theme.warning
        };
        let color =
            Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (life * 220.0) as u8);
        painter.circle_filled(spark.pos, spark.size * life, color);
    }
}

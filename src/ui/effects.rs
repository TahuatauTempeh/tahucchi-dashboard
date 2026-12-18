use crate::app::state::Route;
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Color32, LayerId, Order, Pos2, Rect, Stroke, Vec2};

// --- CLICK SPARK PARTICLES ---
#[derive(Clone, Debug)]
struct Spark {
    pos: Pos2,
    vel: Vec2,
    age: f32,
    max_age: f32,
    size: f32,
    warm: bool,
}

// --- UI EFFECTS ENGINE ---
// Handles click sparks, tab-switch slide/sweep animations, refresh pulses, and dropdown pulses
pub struct UiEffects {
    sparks: Vec<Spark>,
    last_route: Route,
    route_transition: f32,
    refresh_pulse: f32,
    settings_pulse: f32,
}

impl UiEffects {
    pub fn new(initial_route: Route) -> Self {
        Self {
            sparks: Vec::new(),
            last_route: initial_route,
            route_transition: 1.0,
            refresh_pulse: 0.0,
            settings_pulse: 0.0,
        }
    }

    // Plays an accent wave across the top bar whenever Refresh is clicked
    pub fn trigger_refresh(&mut self) {
        self.refresh_pulse = 1.0;
    }

    // Plays a quick subtle flash when expanding or collapsing Settings sections
    pub fn trigger_settings_pulse(&mut self) {
        self.settings_pulse = 1.0;
    }

    // Advances all active particles & animations each frame and spawns click sparks
    pub fn update(&mut self, ctx: &egui::Context, current_route: Route) {
        let dt = ctx.input(|i| i.unstable_dt).clamp(0.001, 0.05);

        // Spawn sparks wherever the user clicks
        let click_pos = ctx.input(|i| {
            if i.pointer.primary_pressed() {
                i.pointer.interact_pos()
            } else {
                None
            }
        });
        if let Some(pos) = click_pos {
            self.spawn_click_sparks(pos);
        }

        // Restart the slide-in transition when switching pages
        if current_route != self.last_route {
            self.last_route = current_route;
            self.route_transition = 0.0;
        } else if self.route_transition < 1.0 {
            self.route_transition = (self.route_transition + dt / 0.22).min(1.0);
        }

        if self.refresh_pulse > 0.0 {
            self.refresh_pulse = (self.refresh_pulse - dt / 0.55).max(0.0);
        }
        if self.settings_pulse > 0.0 {
            self.settings_pulse = (self.settings_pulse - dt / 0.35).max(0.0);
        }

        // Sparks & transitions keep running smoothly
        for spark in &mut self.sparks {
            spark.age += dt;
            spark.pos += spark.vel * dt;
            spark.vel *= 0.92;
        }
        self.sparks.retain(|s| s.age < s.max_age);

        // Keep repainting smoothly while any effect is still moving
        if !self.sparks.is_empty()
            || self.route_transition < 1.0
            || self.refresh_pulse > 0.0
            || self.settings_pulse > 0.0
        {
            ctx.request_repaint();
        }
    }

    // --- SOFT DECORATIVE SHAPES ---
    // Draws gentle tofu-cube & diamond shapes behind cards to keep the workspace lively
    pub fn paint_decorative_shapes(&self, ui: &egui::Ui, theme: &ThemePalette) {
        let rect = ui.max_rect();
        if rect.width() < 200.0 || rect.height() < 200.0 {
            return;
        }
        let t = ui.ctx().input(|i| i.time) as f32;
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
                Pos2::new(rect.left() + 36.0, rect.top() + 38.0 + (t * 0.7).sin() * 5.0),
                22.0,
                0.22,
                accent_soft,
                false,
            ),
            (
                Pos2::new(rect.right() - 42.0, rect.top() + 52.0 + (t * 0.6).cos() * 6.0),
                14.0,
                -0.18,
                border_soft,
                false,
            ),
            (
                Pos2::new(rect.left() + 58.0, rect.bottom() - 46.0 + (t * 0.8).cos() * 4.0),
                12.0,
                0.35,
                warn_soft,
                true,
            ),
            (
                Pos2::new(rect.right() - 60.0, rect.bottom() - 42.0 + (t * 0.5).sin() * 5.0),
                24.0,
                -0.15,
                accent_soft,
                false,
            ),
            (
                Pos2::new(rect.center().x - 160.0, rect.bottom() - 28.0 + (t * 0.9).sin() * 3.0),
                10.0,
                0.45,
                border_soft,
                true,
            ),
            (
                Pos2::new(rect.center().x + 190.0, rect.top() + 26.0 + (t * 0.65).cos() * 4.0),
                11.0,
                0.25,
                warn_soft,
                true,
            ),
        ];

        for (center, half, rot, color, is_diamond) in spots {
            if is_diamond {
                let pts = [
                    Pos2::new(center.x, center.y - half),
                    Pos2::new(center.x + half, center.y),
                    Pos2::new(center.x, center.y + half),
                    Pos2::new(center.x - half, center.y),
                ];
                painter.add(egui::Shape::convex_polygon(pts.to_vec(), color, Stroke::NONE));
            } else {
                let (s, c) = rot.sin_cos();
                let corners = [(-half, -half), (half, -half), (half, half), (-half, half)];
                let pts: Vec<Pos2> = corners
                    .iter()
                    .map(|(x, y)| Pos2::new(center.x + x * c - y * s, center.y + x * s + y * c))
                    .collect();
                painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
            }
        }
    }

    fn spawn_click_sparks(&mut self, origin: Pos2) {
        if self.sparks.len() > 64 {
            self.sparks.drain(0..16);
        }
        for i in 0..8 {
            let angle = (i as f32) * std::f32::consts::FRAC_PI_4 + 0.2;
            let (s, c) = angle.sin_cos();
            let speed = if i % 2 == 0 { 95.0 } else { 62.0 };
            self.sparks.push(Spark {
                pos: origin,
                vel: Vec2::new(c * speed, s * speed),
                age: 0.0,
                max_age: 0.34,
                size: if i % 2 == 0 { 2.8 } else { 2.0 },
                warm: i % 2 == 0,
            });
        }
    }

    // Gentle ease-out Y offset so the page glides in smoothly after clicking a tab
    pub fn route_slide_offset(&self) -> f32 {
        let t = self.route_transition.clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t) * (1.0 - t);
        (1.0 - ease) * 10.0
    }

    // Paints sparks, tab-switch sweep, and refresh/settings glow on a non-blocking foreground layer
    pub fn paint_overlay(&self, ctx: &egui::Context, theme: &ThemePalette) {
        let painter = ctx.layer_painter(LayerId::new(
            Order::Foreground,
            egui::Id::new("tahucchi_ui_effects_layer"),
        ));
        let screen = ctx.screen_rect();

        // Tab-switch top accent sweep line
        if self.route_transition < 1.0 {
            let progress = self.route_transition;
            let alpha = ((1.0 - progress) * 230.0) as u8;
            let sweep_w = (screen.width() * (0.25 + progress * 0.75)).min(screen.width());
            let bar = Rect::from_min_size(screen.left_top(), Vec2::new(sweep_w, 2.5));
            painter.rect_filled(
                bar,
                0.0,
                Color32::from_rgba_unmultiplied(
                    theme.accent.r(),
                    theme.accent.g(),
                    theme.accent.b(),
                    alpha,
                ),
            );
        }

        // Refresh / Settings pulse glow across the very top edge
        let pulse = self.refresh_pulse.max(self.settings_pulse * 0.65);
        if pulse > 0.01 {
            let alpha = (pulse * 180.0) as u8;
            let clr = Color32::from_rgba_unmultiplied(
                theme.success.r(),
                theme.success.g(),
                theme.success.b(),
                alpha,
            );
            painter.line_segment(
                [screen.left_top(), screen.right_top()],
                Stroke::new(3.0_f32, clr),
            );
        }

        // Tiny radiating sparks on clicks
        for spark in &self.sparks {
            let life = (1.0 - spark.age / spark.max_age).clamp(0.0, 1.0);
            let base = if spark.warm {
                theme.accent
            } else {
                theme.warning
            };
            let clr = Color32::from_rgba_unmultiplied(
                base.r(),
                base.g(),
                base.b(),
                (life * 220.0) as u8,
            );
            painter.circle_filled(spark.pos, spark.size * life, clr);
        }
    }
}

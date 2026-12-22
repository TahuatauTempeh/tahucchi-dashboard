// --- FILE PURPOSE ---
// Visual juice & effects engine for the dashboard.
// Handles click spark particles, drifting background shapes, bubbly tab-switch & startup-reveal
// transitions (rising bubbles + expanding pop rings), top refresh pulses, and the custom pixel cursor.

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

// --- TAB-SWITCH RISING BUBBLE PARTICLES ---
#[derive(Clone, Debug)]
struct RouteBubble {
    pos: Pos2,
    vel: Vec2,
    age: f32,
    max_age: f32,
    radius: f32,
    use_accent: bool,
}

// --- UI EFFECTS ENGINE ---
// Handles click sparks, bubbly tab-switch & startup-reveal pop/fade animations, refresh pulses, and dropdown pulses
pub struct UiEffects {
    sparks: Vec<Spark>,
    route_bubbles: Vec<RouteBubble>,
    last_route: Route,
    route_transition: f32,
    last_sync_pending: bool,
    startup_reveal: f32,
    refresh_pulse: f32,
    settings_pulse: f32,
}

impl UiEffects {
    pub fn new(initial_route: Route) -> Self {
        Self {
            sparks: Vec::new(),
            route_bubbles: Vec::new(),
            last_route: initial_route,
            route_transition: 1.0,
            last_sync_pending: false,
            startup_reveal: 1.0,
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
    pub fn update(&mut self, ctx: &egui::Context, current_route: Route, sync_pending: bool) {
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

        // Trigger a bubbly reveal whenever leaving the startup sync loading screen
        // (both when Wispbyte connects and when clicking Continue Offline)
        if self.last_sync_pending && !sync_pending {
            self.startup_reveal = 0.0;
            self.route_transition = 0.0;
            self.spawn_startup_reveal_bubbles(ctx.screen_rect());
        } else if self.startup_reveal < 1.0 {
            // 3.6s staged "being built" reveal (within the 3-5s feel)
            self.startup_reveal = (self.startup_reveal + dt / 3.6).min(1.0);
        }
        self.last_sync_pending = sync_pending;

        // Restart the bubbly pop-up transition when switching pages
        if current_route != self.last_route {
            self.last_route = current_route;
            self.route_transition = 0.0;
            self.spawn_route_bubbles(ctx.screen_rect());
        } else if self.route_transition < 1.0 {
            self.route_transition = (self.route_transition + dt / 0.48).min(1.0);
        }

        if self.refresh_pulse > 0.0 {
            // 1.5s refresh spin + top shimmer animation
            self.refresh_pulse = (self.refresh_pulse - dt / 1.5).max(0.0);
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

        for b in &mut self.route_bubbles {
            b.age += dt;
            b.pos += b.vel * dt;
            b.pos.x += (b.age * 9.0 + b.radius).sin() * 14.0 * dt;
            b.vel.y *= 0.985;
        }
        self.route_bubbles.retain(|b| b.age < b.max_age);

        // Keep repainting smoothly while any effect is still moving
        if !self.sparks.is_empty()
            || !self.route_bubbles.is_empty()
            || self.route_transition < 1.0
            || self.startup_reveal < 1.0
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

    // returns true while any transition, particle, refresh spin, or pulse is active
    pub fn is_animating(&self) -> bool {
        !self.sparks.is_empty()
            || !self.route_bubbles.is_empty()
            || self.route_transition < 1.0
            || self.startup_reveal < 1.0
            || self.refresh_pulse > 0.0
            || self.settings_pulse > 0.0
    }

    // 1.0 right when Refresh is clicked, fading smoothly to 0.0 over 1.5 seconds
    pub fn refresh_progress(&self) -> f32 {
        self.refresh_pulse.clamp(0.0, 1.0)
    }

    // helper to turn a sub-window [start..end] of startup_reveal into a smooth 0..1 ease-out curve
    fn staged_ease(&self, start: f32, end: f32) -> f32 {
        if self.startup_reveal >= 1.0 {
            return 1.0;
        }
        let u = ((self.startup_reveal - start) / (end - start)).clamp(0.0, 1.0);
        1.0 - (1.0 - u).powi(3)
    }

    // top header slides down smoothly from the top during startup build-in
    pub fn header_reveal(&self) -> f32 {
        self.staged_ease(0.06, 0.36)
    }

    // central workspace cards rise up gently like they're being built
    pub fn workspace_reveal(&self) -> f32 {
        self.staged_ease(0.24, 0.74)
    }

    // bottom music bar glides in from below after the workspace appears
    pub fn bottom_reveal(&self) -> f32 {
        self.staged_ease(0.42, 0.82)
    }

    // left-edge radial trigger slides in last from the left side
    pub fn radial_reveal(&self) -> f32 {
        self.staged_ease(0.58, 0.95)
    }

    fn spawn_startup_reveal_bubbles(&mut self, screen: Rect) {
        self.route_bubbles.clear();
        let center = screen.center();
        let w = screen.width().max(480.0);
        let h = screen.height().max(320.0);
        for i in 0..32 {
            let fi = i as f32;
            let (x, y, vx, vy) = if i < 14 {
                // Inner ring bursting gently outward from the spinner center
                let angle = (fi / 14.0) * std::f32::consts::TAU + 0.15;
                let (s, c) = angle.sin_cos();
                let dist = 34.0 + ((i * 19) % 28) as f32;
                let speed = 52.0 + ((i * 17) % 34) as f32;
                (
                    center.x + c * dist,
                    center.y + s * dist,
                    c * speed,
                    s * speed - 44.0,
                )
            } else {
                // Rising ambient bubbles spread across the workspace as UI builds in
                let frac_x = ((i - 14) as f32 + 0.5) / 18.0;
                let x = screen.left() + 56.0 + frac_x * (w - 112.0);
                let y = screen.bottom() - 24.0 - (((i * 29) % 100) as f32 / 100.0) * (h * 0.65);
                let vx = if i % 2 == 0 { 14.0 } else { -14.0 };
                let vy = -(36.0 + ((i * 23) % 54) as f32);
                (x, y, vx, vy)
            };
            let max_age = 0.85 + ((i * 19) % 176) as f32 / 100.0;
            let radius = 4.0 + ((i * 11) % 92) as f32 / 10.0;
            self.route_bubbles.push(RouteBubble {
                pos: Pos2::new(x, y),
                vel: Vec2::new(vx, vy),
                age: 0.0,
                max_age,
                radius,
                use_accent: i % 2 == 0,
            });
        }
    }

    fn spawn_route_bubbles(&mut self, screen: Rect) {
        self.route_bubbles.clear();
        let w = screen.width().max(400.0);
        let h = screen.height().max(300.0);
        for i in 0..14 {
            let fi = i as f32;
            let frac_x = (fi + 0.5) / 14.0;
            let x = screen.left() + 72.0 + frac_x * (w - 110.0);
            let y_jitter = ((i * 37) % 100) as f32 / 100.0;
            let y = screen.bottom() - 40.0 - y_jitter * (h * 0.52);
            let speed_y = 28.0 + ((i * 23) % 37) as f32;
            let sway_x = if i % 2 == 0 { 8.0 } else { -8.0 };
            let max_age = 0.42 + ((i * 19) % 21) as f32 / 100.0;
            let radius = 3.0 + ((i * 13) % 46) as f32 / 10.0;
            self.route_bubbles.push(RouteBubble {
                pos: Pos2::new(x, y),
                vel: Vec2::new(sway_x, -speed_y),
                age: 0.0,
                max_age,
                radius,
                use_accent: i % 2 == 0,
            });
        }
    }

    // Smooth cubic ease-out opacity so text, icons & cards gently pop in after switching tabs
    pub fn route_pop_opacity(&self) -> f32 {
        let t = (self.route_transition / 0.72).clamp(0.0, 1.0);
        (1.0 - (1.0 - t).powi(3)).clamp(0.0, 1.0)
    }

    // Non-negative bubbly damped bounce Y offset so the page pops upward smoothly on tab switch
    pub fn route_slide_offset(&self) -> f32 {
        let t = self.route_transition.clamp(0.0, 1.0);
        let base = (1.0 - t).powi(3) * 24.0;
        let bounce = (t * std::f32::consts::PI * 2.5).sin().max(0.0) * (1.0 - t) * 5.5;
        (base + bounce).max(0.0)
    }

    // Paints sparks, tab-switch sweep, and refresh/settings glow on a non-blocking foreground layer
    pub fn paint_overlay(&self, ctx: &egui::Context, theme: &ThemePalette) {
        let painter = ctx.layer_painter(LayerId::new(
            Order::Foreground,
            egui::Id::new("tahucchi_ui_effects_layer"),
        ));
        let screen = ctx.screen_rect();

        // Double expanding concentric bubble-pop rings from center when leaving the loading screen
        if self.startup_reveal < 1.0 {
            let center = screen.center();
            let max_r = screen.width().max(screen.height()) * 0.56;
            for delay in [0.0_f32, 0.14_f32] {
                let p = ((self.startup_reveal - delay) / (1.0 - delay)).clamp(0.0, 1.0);
                if p <= 0.0 || p >= 1.0 {
                    continue;
                }
                let ease_p = 1.0 - (1.0 - p).powi(3);
                let r = 36.0 + ease_p * max_r;
                let ring_alpha = ((1.0 - p).powi(2) * if delay == 0.0 { 115.0 } else { 78.0 }) as u8;
                let base = if delay == 0.0 {
                    theme.accent
                } else {
                    theme.warning
                };
                painter.circle_stroke(
                    center,
                    r,
                    Stroke::new(
                        if delay == 0.0 { 3.0_f32 } else { 2.0_f32 },
                        Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), ring_alpha),
                    ),
                );
            }
        }

        // Tab-switch top accent sweep line + expanding radial hub ripple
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

            let hub = Pos2::new(screen.left(), screen.center().y);
            let ripple_r = 28.0 + progress * (screen.width() * 0.42);
            let ripple_alpha = ((1.0 - progress).powi(2) * 85.0) as u8;
            painter.circle_stroke(
                hub,
                ripple_r,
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

        // Soft rising bubbly circles across the page during tab transition
        for b in &self.route_bubbles {
            let life = (1.0 - b.age / b.max_age).clamp(0.0, 1.0);
            let base = if b.use_accent {
                theme.accent
            } else {
                theme.warning
            };
            let fill = Color32::from_rgba_unmultiplied(
                base.r(),
                base.g(),
                base.b(),
                (life * 92.0) as u8,
            );
            let outline = Color32::from_rgba_unmultiplied(
                base.r(),
                base.g(),
                base.b(),
                (life * 145.0) as u8,
            );
            painter.circle_filled(b.pos, b.radius * (0.75 + 0.35 * (1.0 - life)), fill);
            painter.circle_stroke(
                b.pos,
                b.radius * (0.75 + 0.35 * (1.0 - life)),
                Stroke::new(1.0_f32, outline),
            );
            painter.circle_filled(
                Pos2::new(b.pos.x - b.radius * 0.28, b.pos.y - b.radius * 0.28),
                (b.radius * 0.24).max(1.0),
                Color32::from_rgba_unmultiplied(255, 255, 255, (life * 165.0) as u8),
            );
        }

        // Refresh sweeping progress shimmer across the top edge (1.5s duration)
        if self.refresh_pulse > 0.01 {
            let progress = 1.0 - self.refresh_pulse;
            let sweep_x = screen.left() + progress * (screen.width() + 180.0) - 180.0;
            let alpha = (self.refresh_pulse * 220.0).min(220.0) as u8;
            let shimmer = Rect::from_min_size(screen.left_top(), Vec2::new(180.0, 3.0))
                .translate(Vec2::new(sweep_x - screen.left(), 0.0))
                .intersect(screen);
            painter.rect_filled(
                shimmer,
                0.0,
                Color32::from_rgba_unmultiplied(
                    theme.accent.r(),
                    theme.accent.g(),
                    theme.accent.b(),
                    alpha,
                ),
            );
        }

        // Settings pulse glow across the very top edge
        if self.settings_pulse > 0.01 {
            let alpha = (self.settings_pulse * 120.0) as u8;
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

    // --- CUSTOM PIXEL MOUSE CURSOR ---
    // Replaces standard OS cursor (arrow, hand, text I-beam) with crisp retro pixel sprites
    pub fn paint_pixel_cursor(&self, ctx: &egui::Context, theme: &ThemePalette, enabled: bool) {
        if !enabled {
            return;
        }
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };

        let requested = ctx.output(|o| o.cursor_icon);
        let kind = match requested {
            egui::CursorIcon::Default => 0, // pixel arrow
            egui::CursorIcon::PointingHand
            | egui::CursorIcon::Grab
            | egui::CursorIcon::Grabbing => 1, // pixel hand
            egui::CursorIcon::Text | egui::CursorIcon::VerticalText => 2, // pixel I-beam
            _ => return,                    // keep native edge-resize cursors intact
        };

        ctx.output_mut(|o| o.cursor_icon = egui::CursorIcon::None);

        let pressed = ctx.input(|i| i.pointer.primary_down());
        let press_shift = if pressed {
            Vec2::new(1.0, 1.0)
        } else {
            Vec2::ZERO
        };

        let painter = ctx.layer_painter(LayerId::new(
            Order::Debug,
            egui::Id::new("tahucchi_pixel_cursor_layer"),
        ));

        let px = 2.0_f32;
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
                // Pixel pointing hand (13x15)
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
                Vec2::new(4.0 * px, 0.0),
            ),
            2 => (
                // Pixel text I-beam (7x13)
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
                Vec2::new(3.0 * px, 6.0 * px),
            ),
            _ => (
                // Pixel arrow (12x15)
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

        let origin = pos - hotspot + press_shift;
        for (ry, row) in sprite.iter().enumerate() {
            for (cx, ch) in row.chars().enumerate() {
                let color = match ch {
                    'O' => outline,
                    'F' => body,
                    'A' => accent,
                    _ => continue,
                };
                let sq = Rect::from_min_size(
                    Pos2::new(origin.x + (cx as f32) * px, origin.y + (ry as f32) * px),
                    Vec2::splat(px),
                );
                painter.rect_filled(sq, 0.0, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UiEffects;
    use crate::app::state::Route;

    #[test]
    fn route_transition_slide_and_opacity_stay_in_bounds() {
        let mut fx = UiEffects::new(Route::Overview);
        for t in [0.0_f32, 0.5, 1.0] {
            fx.route_transition = t;
            assert!(fx.route_slide_offset() >= 0.0);
            let op = fx.route_pop_opacity();
            assert!((0.0..=1.0).contains(&op));
        }
        fx.route_transition = 0.0;
        assert_eq!(fx.route_pop_opacity(), 0.0);
        fx.route_transition = 1.0;
        assert_eq!(fx.route_pop_opacity(), 1.0);
        assert_eq!(fx.route_slide_offset(), 0.0);
    }

    #[test]
    fn startup_reveal_spawns_bubbles_and_bounds_progress() {
        let mut fx = UiEffects::new(Route::Overview);
        assert_eq!(fx.startup_reveal, 1.0);
        let screen =
            eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, eframe::egui::Vec2::new(1140.0, 740.0));
        fx.spawn_startup_reveal_bubbles(screen);
        assert_eq!(fx.route_bubbles.len(), 32);
        assert!(fx.route_bubbles.iter().all(|b| b.radius >= 4.0 && b.max_age >= 0.85));
        for p in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
            fx.startup_reveal = p;
            for v in [
                fx.header_reveal(),
                fx.workspace_reveal(),
                fx.bottom_reveal(),
                fx.radial_reveal(),
            ] {
                assert!((0.0..=1.0).contains(&v));
            }
        }
    }
}

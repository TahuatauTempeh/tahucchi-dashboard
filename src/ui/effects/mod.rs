// visual juice engine coordinating sparks, bubbles, transitions, and pixel cursor

mod decorative_shapes;
mod pixel_cursor;
mod ui_effects;

use crate::app::state::Route;
use crate::ui::theme::ThemePalette;
use eframe::egui;
use ui_effects::{RouteBubble, Spark};

// central animation state updated once per frame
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
    // fn new(initial_route: Route)
    // └── initializes idle animation state anchored to the starting route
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

    // fn trigger_refresh(&mut self)
    // └── kicks off the 1.5s top shimmer and spinning refresh icon animation
    pub fn trigger_refresh(&mut self) {
        self.refresh_pulse = 1.0;
    }

    // fn trigger_settings_pulse(&mut self)
    // └── flashes a subtle accent line across the top bar when settings change
    pub fn trigger_settings_pulse(&mut self) {
        self.settings_pulse = 1.0;
    }

    // fn update(&mut self, ctx: &egui::Context, current_route: Route, sync_pending: bool)
    // └── advances particles and transition timers each frame and spawns click sparks
    pub fn update(&mut self, ctx: &egui::Context, current_route: Route, sync_pending: bool) {
        let dt = ctx.input(|input| input.unstable_dt).clamp(0.001, 0.05);

        let click_pos = ctx.input(|input| {
            if input.pointer.primary_pressed() {
                input.pointer.interact_pos()
            } else {
                None
            }
        });
        if let Some(pos) = click_pos {
            ui_effects::spawnClickSparks(&mut self.sparks, pos);
        }

        // start the staged 3.6s reveal when exiting the startup sync screen
        if self.last_sync_pending && !sync_pending {
            self.startup_reveal = 0.0;
            self.route_transition = 0.0;
            ui_effects::spawnStartupRevealBubbles(&mut self.route_bubbles, ctx.screen_rect());
        } else if self.startup_reveal < 1.0 {
            self.startup_reveal = (self.startup_reveal + dt / 3.6).min(1.0);
        }
        self.last_sync_pending = sync_pending;

        // restart tab transition when switching pages
        if current_route != self.last_route {
            self.last_route = current_route;
            self.route_transition = 0.0;
            ui_effects::spawnRouteBubbles(&mut self.route_bubbles, ctx.screen_rect());
        } else if self.route_transition < 1.0 {
            self.route_transition = (self.route_transition + dt / 0.48).min(1.0);
        }

        if self.refresh_pulse > 0.0 {
            self.refresh_pulse = (self.refresh_pulse - dt / 1.5).max(0.0);
        }
        if self.settings_pulse > 0.0 {
            self.settings_pulse = (self.settings_pulse - dt / 0.35).max(0.0);
        }

        for spark in &mut self.sparks {
            spark.age += dt;
            spark.pos += spark.vel * dt;
            spark.vel *= 0.92;
        }
        self.sparks.retain(|spark| spark.age < spark.max_age);

        for bubble in &mut self.route_bubbles {
            bubble.age += dt;
            bubble.pos += bubble.vel * dt;
            bubble.pos.x += (bubble.age * 9.0 + bubble.radius).sin() * 14.0 * dt;
            bubble.vel.y *= 0.985;
        }
        self.route_bubbles.retain(|bubble| bubble.age < bubble.max_age);

        if self.is_animating() {
            ctx.request_repaint();
        }
    }

    // fn paint_decorative_shapes(&self, ui: &egui::Ui, theme: &ThemePalette)
    // └── draws floating tofu-cube and diamond shapes behind workspace cards
    pub fn paint_decorative_shapes(&self, ui: &egui::Ui, theme: &ThemePalette) {
        decorative_shapes::paintDecorativeShapes(ui, theme);
    }

    // fn is_animating(&self)
    // └── returns true while any particle, transition, or pulse still needs fast repaints
    pub fn is_animating(&self) -> bool {
        !self.sparks.is_empty()
            || !self.route_bubbles.is_empty()
            || self.route_transition < 1.0
            || self.startup_reveal < 1.0
            || self.refresh_pulse > 0.0
            || self.settings_pulse > 0.0
    }

    // fn refresh_progress(&self)
    // └── returns remaining refresh shimmer intensity clamped between 0 and 1
    pub fn refresh_progress(&self) -> f32 {
        self.refresh_pulse.clamp(0.0, 1.0)
    }

    // fn stagedEase(&self, start: f32, end: f32)
    // └── maps a sub-range of startup_reveal onto a smooth ease-out curve
    fn stagedEase(&self, start: f32, end: f32) -> f32 {
        if self.startup_reveal >= 1.0 {
            return 1.0;
        }
        let u = ((self.startup_reveal - start) / (end - start)).clamp(0.0, 1.0);
        1.0 - (1.0 - u).powi(3)
    }

    pub fn header_reveal(&self) -> f32 {
        self.stagedEase(0.06, 0.36)
    }

    pub fn workspace_reveal(&self) -> f32 {
        self.stagedEase(0.24, 0.74)
    }

    pub fn bottom_reveal(&self) -> f32 {
        self.stagedEase(0.42, 0.82)
    }

    pub fn radial_reveal(&self) -> f32 {
        self.stagedEase(0.58, 0.95)
    }

    // fn route_pop_opacity(&self)
    // └── returns eased opacity for the incoming route during tab switch
    pub fn route_pop_opacity(&self) -> f32 {
        let t = (self.route_transition / 0.72).clamp(0.0, 1.0);
        (1.0 - (1.0 - t).powi(3)).clamp(0.0, 1.0)
    }

    // fn route_slide_offset(&self)
    // └── returns a non-negative damped bounce y-offset for tab switches
    pub fn route_slide_offset(&self) -> f32 {
        let t = self.route_transition.clamp(0.0, 1.0);
        let base = (1.0 - t).powi(3) * 24.0;
        let bounce = (t * std::f32::consts::PI * 2.5).sin().max(0.0) * (1.0 - t) * 5.5;
        (base + bounce).max(0.0)
    }

    // fn paint_overlay(&self, ctx: &egui::Context, theme: &ThemePalette)
    // └── paints active particles, rings, and shimmers on the foreground layer
    pub fn paint_overlay(&self, ctx: &egui::Context, theme: &ThemePalette) {
        ui_effects::paintOverlay(
            ctx,
            theme,
            &self.sparks,
            &self.route_bubbles,
            self.startup_reveal,
            self.route_transition,
            self.refresh_pulse,
            self.settings_pulse,
        );
    }

    // fn paint_pixel_cursor(&self, ctx: &egui::Context, theme: &ThemePalette, enabled: bool)
    // └── draws the custom pixel-art cursor sprite when enabled in settings
    pub fn paint_pixel_cursor(&self, ctx: &egui::Context, theme: &ThemePalette, enabled: bool) {
        pixel_cursor::paintPixelCursor(ctx, theme, enabled);
    }
}

#[cfg(test)]
mod tests {
    use super::ui_effects;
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
        let screen = eframe::egui::Rect::from_min_size(
            eframe::egui::Pos2::ZERO,
            eframe::egui::Vec2::new(1140.0, 740.0),
        );
        ui_effects::spawnStartupRevealBubbles(&mut fx.route_bubbles, screen);
        assert_eq!(fx.route_bubbles.len(), 32);
        assert!(fx
            .route_bubbles
            .iter()
            .all(|b| b.radius >= 4.0 && b.max_age >= 0.85));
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

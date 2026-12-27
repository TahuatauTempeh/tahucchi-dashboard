// appearance theme swatches, pixel cursor toggle, and live audio volume sliders

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::ui::components::secondaryPillBtn;
use crate::ui::theme::{theme_presets, ThemePalette};
use eframe::egui::{self, CornerRadius, FontId, Pos2, Sense, Stroke, StrokeKind, Ui, Vec2};

// fn renderAppearanceSection(ui, state, theme, messages)
// └── renders the 12 theme palette swatch cards and custom pixel cursor toggle
pub(crate) fn renderAppearanceSection(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.horizontal_wrapped(|ui| {
        for candidate in theme_presets {
            let selected = state.config.theme == candidate.name;
            if drawThemeSwatchCard(ui, candidate, theme, selected) {
                messages.push(AppMessage::SelectTheme(candidate.name.to_string()));
            }
        }
    });
    ui.add_space(8.0);
    let mut pixel_cursor = state.config.custom_pixel_cursor;
    if ui
        .checkbox(&mut pixel_cursor, "Use custom pixel mouse cursor")
        .changed()
    {
        messages.push(AppMessage::SetCustomPixelCursor(pixel_cursor));
    }
}

// fn renderAudioSection(ui, state, theme, messages)
// └── renders live master, sfx, voice, and music sliders with quick sound tests
pub(crate) fn renderAudioSection(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    let mut master = state.config.master_volume;
    ui.horizontal(|ui| {
        ui.label(format!("Master Volume ({:.0}%):", master * 100.0));
        if ui
            .add(egui::Slider::new(&mut master, 0.0..=1.0).show_value(false))
            .changed()
        {
            messages.push(AppMessage::SetMasterVolume(master));
        }
    });
    ui.add_space(4.0);

    let mut sound = state.config.sound_volume;
    ui.horizontal_wrapped(|ui| {
        ui.label(format!("Sound (SFX) ({:.0}%):", sound * 100.0));
        if ui
            .add(egui::Slider::new(&mut sound, 0.0..=1.0).show_value(false))
            .changed()
        {
            messages.push(AppMessage::SetSoundVolume(sound));
        }
        if secondaryPillBtn(ui, theme, "Test", true).clicked() {
            messages.push(AppMessage::PlayPokeSfx { annoyed: false });
        }
    });
    ui.add_space(4.0);

    let mut voice = state.config.voice_volume;
    ui.horizontal_wrapped(|ui| {
        ui.label(format!("Voice (Tahucchi) ({:.0}%):", voice * 100.0));
        if ui
            .add(egui::Slider::new(&mut voice, 0.0..=1.0).show_value(false))
            .changed()
        {
            messages.push(AppMessage::SetVoiceVolume(voice));
        }
        if secondaryPillBtn(ui, theme, "Test", true).clicked() {
            messages.push(AppMessage::PlayLive2dVoice(1));
        }
    });
    ui.add_space(4.0);

    let mut music = state.config.music_volume;
    ui.horizontal(|ui| {
        ui.label(format!("Music (BGM) ({:.0}%):", music * 100.0));
        if ui
            .add(egui::Slider::new(&mut music, 0.0..=1.0).show_value(false))
            .changed()
        {
            messages.push(AppMessage::MusicSetVolume(music));
        }
    });
    ui.add_space(6.0);

    let mut loading_music_enabled = state.config.loading_music_enabled;
    if ui
        .checkbox(&mut loading_music_enabled, "Enable loading screen music")
        .changed()
    {
        messages.push(AppMessage::SetLoadingMusicEnabled(loading_music_enabled));
    }

    let mut music_enabled = state.config.music_enabled;
    if ui
        .checkbox(&mut music_enabled, "Enable background music (auto-play)")
        .changed()
    {
        messages.push(AppMessage::SetMusicEnabled(music_enabled));
    }
}

// fn drawThemeSwatchCard(ui, candidate, active_theme, selected)
// └── renders one clickable theme preview card showing three palette dots
fn drawThemeSwatchCard(
    ui: &mut Ui,
    candidate: &ThemePalette,
    active_theme: &ThemePalette,
    selected: bool,
) -> bool {
    let label_galley = ui.painter().layout_no_wrap(
        candidate.name.to_owned(),
        FontId::proportional(12.0),
        if selected {
            active_theme.accent
        } else {
            active_theme.text_primary
        },
    );
    let desired = Vec2::new((label_galley.size().x + 62.0).max(142.0), 34.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool_with_time(
            response.id.with("theme_hover"),
            response.hovered(),
            0.12,
        );
        let fill = if selected {
            active_theme.select_bg
        } else if hover_t > 0.01 {
            active_theme.btn_sec_hover
        } else {
            active_theme.bg_subtle
        };
        let border = if selected {
            Stroke::new(1.5_f32, active_theme.accent)
        } else {
            Stroke::new(1.0_f32, active_theme.border)
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(10), fill);
        ui.painter()
            .rect_stroke(rect, CornerRadius::same(10), border, StrokeKind::Inside);

        let cy = rect.center().y;
        for (index, color) in [candidate.bg_app, candidate.bg_card, candidate.accent]
            .iter()
            .enumerate()
        {
            let cx = rect.left() + 14.0 + (index as f32) * 11.0;
            ui.painter()
                .circle_filled(Pos2::new(cx, cy), 5.0, *color);
            ui.painter().circle_stroke(
                Pos2::new(cx, cy),
                5.0,
                Stroke::new(1.0_f32, active_theme.border),
            );
        }

        ui.painter().galley(
            Pos2::new(rect.left() + 48.0, cy - label_galley.size().y * 0.5),
            label_galley,
            active_theme.text_primary,
        );
    }

    response.clicked()
}

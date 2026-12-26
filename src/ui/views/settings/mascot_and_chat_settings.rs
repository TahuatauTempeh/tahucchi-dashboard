// direct chat preferences and dancing mascot widget controls

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::ui::components::{primaryPillBtn, secondaryPillBtn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, RichText, TextEdit, Ui};

// fn renderChatsSection(ui, state, theme, messages)
// └── renders chat backend mode selection and bubble metadata toggles
pub(crate) fn renderChatsSection(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Chat Mode:");
        let is_cloud = state.config.chat_mode != "local";
        if (if is_cloud {
            primaryPillBtn(ui, theme, "Direct API (Cloud)", true)
        } else {
            secondaryPillBtn(ui, theme, "Direct API (Cloud)", true)
        })
        .clicked()
        {
            messages.push(AppMessage::SetChatMode("cloud".to_string()));
        }
        if (if !is_cloud {
            primaryPillBtn(ui, theme, "Local (Ollama)", true)
        } else {
            secondaryPillBtn(ui, theme, "Local (Ollama)", true)
        })
        .clicked()
        {
            messages.push(AppMessage::SetChatMode("local".to_string()));
        }
    });
    ui.add_space(6.0);

    let mut show_details = state.config.chat_show_details;
    if ui
        .checkbox(
            &mut show_details,
            "Show chat details (mood pill, tokens & latency)",
        )
        .changed()
    {
        messages.push(AppMessage::SetChatShowDetails(show_details));
    }

    let mut show_timestamps = state.config.chat_show_timestamps;
    if ui
        .checkbox(&mut show_timestamps, "Show message timestamps")
        .changed()
    {
        messages.push(AppMessage::SetChatShowTimestamps(show_timestamps));
    }

    let mut play_sfx = state.config.chat_play_sfx;
    if ui
        .checkbox(&mut play_sfx, "Play reply sound effect")
        .changed()
    {
        messages.push(AppMessage::SetChatPlaySfx(play_sfx));
    }
}

// fn renderMascotSection(ui, state, theme, messages)
// └── renders mascot gif/png file selection, size, outline, and pixelation settings
pub(crate) fn renderMascotSection(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.horizontal_wrapped(|ui| {
        if primaryPillBtn(ui, theme, "Browse GIF/PNG...", !state.dialog_busy).clicked() {
            messages.push(AppMessage::PickMascotFile);
        }
        if secondaryPillBtn(
            ui,
            theme,
            "Use Default Dancer",
            !state.config.mascot_path.is_empty() || state.config.mascot_use_cube,
        )
        .clicked()
        {
            messages.push(AppMessage::ClearMascot);
        }
    });

    ui.add_space(6.0);
    let mut use_cube = state.config.mascot_use_cube;
    if ui
        .checkbox(
            &mut use_cube,
            "Use Rotating 3D Cube instead of dancing character",
        )
        .changed()
    {
        messages.push(AppMessage::ToggleMascotCube(use_cube));
    }

    ui.add_space(4.0);
    let mut path_buffer = state.config.mascot_path.clone();
    ui.horizontal(|ui| {
        ui.label("Custom GIF/PNG Path:");
        if ui
            .add(
                TextEdit::singleline(&mut path_buffer)
                    .hint_text("Leave blank to use the bundled dancing character...")
                    .desired_width((ui.available_width() - 16.0).max(160.0)),
            )
            .changed()
        {
            messages.push(AppMessage::SetMascotPath(path_buffer));
        }
    });

    if let Some(error) = &state.mascot_error {
        ui.label(RichText::new(error).color(theme.danger));
    }

    ui.add_space(6.0);
    let mut size = state.config.mascot_size;
    ui.horizontal(|ui| {
        ui.label(format!("Widget Size ({:.0}px):", size));
        if ui.add(egui::Slider::new(&mut size, 48.0..=180.0)).changed() {
            messages.push(AppMessage::SetMascotSize(size));
        }
    });

    let mut remove_bg = state.config.mascot_remove_bg;
    if ui
        .checkbox(
            &mut remove_bg,
            "Auto-remove solid background (chroma corner key)",
        )
        .changed()
    {
        messages.push(AppMessage::SetMascotRemoveBg(remove_bg));
    }

    let mut outline_only = state.config.mascot_outline_only;
    if ui
        .checkbox(
            &mut outline_only,
            "Outline-only mode (character silhouette / lineart tinted to theme)",
        )
        .changed()
    {
        messages.push(AppMessage::SetMascotOutlineOnly(outline_only));
    }

    if state.config.mascot_outline_only {
        let mut intensity = state.config.mascot_outline_intensity;
        ui.horizontal(|ui| {
            ui.label(format!("Outline Intensity ({:.0}%):", intensity * 100.0));
            if ui
                .add(egui::Slider::new(&mut intensity, 0.10..=1.0).show_value(false))
                .changed()
            {
                messages.push(AppMessage::SetMascotOutlineIntensity(intensity));
            }
        });
    }

    let mut pixelated = state.config.mascot_pixelated;
    if ui
        .checkbox(&mut pixelated, "Apply pixelated retro effect")
        .changed()
    {
        messages.push(AppMessage::SetMascotPixelated(pixelated));
    }

    if state.config.mascot_pixelated {
        let mut pixel_res = state.config.mascot_pixel_res;
        ui.horizontal(|ui| {
            ui.label(format!("Pixel Detail ({pixel_res}px grid):"));
            if ui
                .add(egui::Slider::new(&mut pixel_res, 16..=96).show_value(false))
                .changed()
            {
                messages.push(AppMessage::SetMascotPixelRes(pixel_res));
            }
        });
    }
}

// about/updates checker panel and pre-filled github bug report form

use crate::app::message::AppMessage;
use crate::app::state::{AppState, UpdateState};
use crate::services::github::app_version;
use crate::ui::components::{badgePill, primaryPillBtn, secondaryPillBtn};
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, FontId, RichText, TextEdit, Ui};

// fn renderUpdatesSection(ui, state, theme, messages)
// └── shows installed version, release status badge, check button, and download link
pub(crate) fn renderUpdatesSection(
    ui: &mut Ui,
    state: &AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("Installed Version: v{app_version}")).strong());
        match &state.update_status {
            UpdateState::Checking => {
                badgePill(
                    ui,
                    "Checking GitHub Releases...",
                    theme.bg_subtle,
                    theme.text_secondary,
                    theme.border,
                );
            }
            UpdateState::UpToDate(tag) => {
                badgePill(
                    ui,
                    &format!("Up to date ({tag})"),
                    theme.bg_subtle,
                    theme.success,
                    theme.success,
                );
            }
            UpdateState::UpdateAvailable(info) => {
                badgePill(
                    ui,
                    &format!("New release: {}", info.tag),
                    theme.select_bg,
                    theme.accent,
                    theme.accent,
                );
            }
            UpdateState::Failed(error) => {
                ui.label(
                    RichText::new(error)
                        .font(FontId::proportional(11.5))
                        .color(theme.text_secondary),
                );
            }
            UpdateState::Idle => {}
        }
    });

    if let UpdateState::UpdateAvailable(info) = &state.update_status {
        if !info.notes.trim().is_empty() {
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    RichText::new(&info.notes)
                        .font(FontId::proportional(11.5))
                        .color(theme.text_secondary),
                )
                .wrap(),
            );
        }
    }

    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        let checking = matches!(state.update_status, UpdateState::Checking);
        if secondaryPillBtn(ui, theme, "Check for Updates", !checking).clicked() {
            messages.push(AppMessage::CheckForUpdates);
        }
        if let UpdateState::UpdateAvailable(info) = &state.update_status {
            if primaryPillBtn(ui, theme, &format!("Update Now ({})", info.tag), true).clicked() {
                messages.push(AppMessage::OpenUrl(info.download_url.clone()));
            }
            if secondaryPillBtn(ui, theme, "Release Notes", true).clicked() {
                messages.push(AppMessage::OpenUrl(info.html_url.clone()));
            }
        }
    });
}

// fn renderBugReportSection(ui, state, theme, messages)
// └── renders a secret-free github issue draft form opening in the default browser
pub(crate) fn renderBugReportSection(
    ui: &mut Ui,
    state: &mut AppState,
    theme: &ThemePalette,
    messages: &mut Vec<AppMessage>,
) {
    ui.add(
        egui::Label::new(
            RichText::new(
                "Spotted a bug or error? Fill this out to open a pre-filled GitHub issue directly on the project repository (no secrets included).",
            )
            .font(FontId::proportional(11.5))
            .color(theme.text_secondary),
        )
        .wrap(),
    );
    ui.add_space(8.0);
    ui.label("Issue Title:");
    ui.add(
        TextEdit::singleline(&mut state.bug_title)
            .hint_text("e.g. Profiles list not loading")
            .desired_width((ui.available_width() - 8.0).max(200.0)),
    );
    ui.add_space(6.0);
    ui.label("What happened?");
    ui.add(
        TextEdit::multiline(&mut state.bug_details)
            .hint_text("Describe what went wrong and steps to reproduce...")
            .desired_rows(4)
            .desired_width((ui.available_width() - 8.0).max(200.0)),
    );
    ui.add_space(6.0);
    ui.checkbox(
        &mut state.bug_include_diag,
        "Include app version, OS, active theme & last DB error (no tokens/secrets)",
    );
    ui.add_space(8.0);
    if primaryPillBtn(ui, theme, "Send Report to GitHub", true).clicked() {
        messages.push(AppMessage::SubmitBugReport);
    }
}

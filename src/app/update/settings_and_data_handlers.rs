// handlers for settings, .env reloading, updates, bug reports, servers, and user traits

use crate::app::state::{AppState, UpdateState};
use crate::app::DialogResult;
use crate::services::audio::pickFolderDialog;
use crate::services::config::{
    detectTahucchiDirectory, findEnvValue, loadEnvFile, saveEnvFile, upsertEnvValue,
};
use crate::services::database::{DbCommand, DbWorker};
use crate::services::github::{
    app_version, buildBugReportUrl, checkLatestRelease, openInBrowser, ReleaseInfo,
};
use std::sync::mpsc::Sender;
use std::thread;

// fn handlePickBotFolder(state: &mut AppState, dialog_tx: &Sender<DialogResult>)
// └── opens the native folder chooser for selecting the tahucchi bot folder
pub(crate) fn handlePickBotFolder(state: &mut AppState, dialog_tx: &Sender<DialogResult>) {
    if !state.dialog_busy {
        state.dialog_busy = true;
        let sender = dialog_tx.clone();
        thread::spawn(move || {
            let chosen = pickFolderDialog("Select your Tahucchi Bot folder (contains bot.py)");
            let _ = sender.send(DialogResult::BotFolder(chosen));
        });
    }
}

// fn handleApplyAppSettings(state: &mut AppState, db: &DbWorker)
// └── saves edited bot directory and daily token budget then reconnects database
pub(crate) fn handleApplyAppSettings(state: &mut AppState, db: &DbWorker) {
    state.config.tahucchi_dir = state.dir_input.trim().to_string();
    if let Ok(parsed_budget) = state.budget_input.trim().parse::<i64>() {
        if parsed_budget > 0 {
            state.config.daily_token_budget = parsed_budget;
        }
    }

    match state.config.save() {
        Ok(()) => reloadEnvAndReconnect(state, db),
        Err(error) => state.set_status(false, error),
    }
}

// fn handleAutoDetectBotDir(state: &mut AppState)
// └── scans common sibling folders for bot.py and fills the directory input
pub(crate) fn handleAutoDetectBotDir(state: &mut AppState) {
    if let Some(found) = detectTahucchiDirectory() {
        state.dir_input = found.to_string_lossy().to_string();
        state.set_status(true, "Detected Tahucchi bot folder.");
    } else {
        state.set_status(false, "Could not auto-detect Tahucchi folder with bot.py.");
    }
}

// fn handleAddEnvEntry(state: &mut AppState)
// └── stages a new key-value pair inside the in-memory .env list
pub(crate) fn handleAddEnvEntry(state: &mut AppState) {
    let key = state.new_env_key.trim().to_string();
    let value = state.new_env_val.trim().to_string();
    if !key.is_empty() {
        upsertEnvValue(&mut state.env_lines, &key, &value);
        state.new_env_key.clear();
        state.new_env_val.clear();
        state.set_status(true, format!("Staged `{key}`. Click Save .env to write."));
    }
}

// fn handleSaveEnv(state: &mut AppState, db: &DbWorker)
// └── writes staged .env entries to disk and reconnects the database worker
pub(crate) fn handleSaveEnv(state: &mut AppState, db: &DbWorker) {
    match saveEnvFile(&state.config.env_path(), &state.env_lines) {
        Ok(()) => reloadEnvAndReconnect(state, db),
        Err(error) => state.set_status(false, format!("Save failed: {error}")),
    }
}

// fn handleCheckForUpdates(state: &mut AppState, update_tx: &Sender<Result<ReleaseInfo, String>>)
// └── spawns a background github release check if one is not already running
pub(crate) fn handleCheckForUpdates(
    state: &mut AppState,
    update_tx: &Sender<Result<ReleaseInfo, String>>,
) {
    if !matches!(state.update_status, UpdateState::Checking) {
        state.update_status = UpdateState::Checking;
        let sender = update_tx.clone();
        thread::spawn(move || {
            let _ = sender.send(checkLatestRelease());
        });
    }
}

// fn handleSubmitBugReport(state: &mut AppState)
// └── builds a pre-filled github issue url and opens it in the user's browser
pub(crate) fn handleSubmitBugReport(state: &mut AppState) {
    let diagnostics = if state.bug_include_diag {
        let error_text = state.snapshot.error.as_deref().unwrap_or("none");
        Some(format!(
            "app_version: v{app_version}\nos: {}\nbackend: {}\ntheme: {}\nlast_error: {error_text}",
            std::env::consts::OS,
            state.snapshot.backend_label,
            state.config.theme
        ))
    } else {
        None
    };

    let url = buildBugReportUrl(&state.bug_title, &state.bug_details, diagnostics.as_deref());
    match openInBrowser(&url) {
        Ok(()) => {
            state.set_status(true, "Opened GitHub issue draft in your browser.");
        }
        Err(error) => state.set_status(false, error),
    }
}

// fn handleRemoveTrait(state: &AppState, db: &DbWorker, user_id: String, trait_index: usize)
// └── removes one trait entry by index and saves the updated pipe-delimited string
pub(crate) fn handleRemoveTrait(
    state: &AppState,
    db: &DbWorker,
    user_id: String,
    trait_index: usize,
) {
    if let Some(profile) = state
        .snapshot
        .profiles
        .iter()
        .find(|entry| entry.user_id == user_id)
    {
        let mut traits = splitTraits(&profile.traits);
        if trait_index < traits.len() {
            traits.remove(trait_index);
            db.send(DbCommand::UpdateTraits {
                user_id,
                traits: traits.join(" | "),
            });
        }
    }
}

// fn handleAddTrait(state: &mut AppState, db: &DbWorker, user_id: String)
// └── appends a sanitized trait entry to the selected user's profile
pub(crate) fn handleAddTrait(state: &mut AppState, db: &DbWorker, user_id: String) {
    let clean = state.new_trait_input.trim().replace('|', "-");
    if !clean.is_empty() {
        if let Some(profile) = state
            .snapshot
            .profiles
            .iter()
            .find(|entry| entry.user_id == user_id)
        {
            let mut traits = splitTraits(&profile.traits);
            traits.push(clean);
            state.new_trait_input.clear();
            db.send(DbCommand::UpdateTraits {
                user_id,
                traits: traits.join(" | "),
            });
        }
    }
}

// fn reloadEnvAndReconnect(state: &mut AppState, db: &DbWorker)
// └── reloads .env from disk and reconfigures the database worker connection
pub(crate) fn reloadEnvAndReconnect(state: &mut AppState, db: &DbWorker) {
    match loadEnvFile(&state.config.env_path()) {
        Ok(lines) => {
            state.env_lines = lines;
            let database_url = findEnvValue(&state.env_lines, "DATABASE_URL");
            let discord_token = findEnvValue(&state.env_lines, "DISCORD_TOKEN");
            db.send(DbCommand::Configure {
                database_url,
                sqlite_path: state.config.sqlite_path(),
                discord_token,
                fetch_discord_meta: state.config.fetch_discord_meta,
            });
            state.set_status(true, "Reloaded .env & reconnected.");
        }
        Err(error) => state.set_status(false, format!("Failed to read .env: {error}")),
    }
}

// fn splitTraits(raw: &str)
// └── splits a pipe-delimited traits string into trimmed non-empty entries
pub fn splitTraits(raw: &str) -> Vec<String> {
    raw.split('|')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

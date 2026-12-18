use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::services::config_service::{
    detect_tahucchi_dir, find_env_value, load_env_file, save_env_file, upsert_env_value,
};
use crate::services::db_repository::{DbCommand, DbWorker};
use crate::services::process_service::BotRunner;
use std::time::Instant;

pub fn handle_message(
    state: &mut AppState,
    msg: AppMessage,
    db: &DbWorker,
    runner: &mut BotRunner,
) {
    match msg {
        AppMessage::Navigate(route) => {
            state.active_route = route;
        }
        AppMessage::SelectTheme(name) => {
            state.config.theme = name;
            let _ = state.config.save();
        }
        AppMessage::RefreshData => {
            state.last_refresh = Instant::now();
            db.send(DbCommand::Refresh);
        }
        AppMessage::StartBot => match runner.start(&state.config.tahucchi_dir) {
            Ok(()) => state.set_status(true, "Started local bot process."),
            Err(err) => state.set_status(false, err),
        },
        AppMessage::StopBot => {
            runner.stop();
            state.set_status(true, "Stopped local bot.");
        }
        AppMessage::SetOverviewLogMode(console_mode) => {
            state.overview_console_mode = console_mode;
        }
        AppMessage::ClearLogs => {
            runner.clear_logs();
        }
        AppMessage::SelectCustomizeSection(section) => {
            state.customize_section = section;
        }
        AppMessage::ToggleSettingsSection(key) => {
            if !state.settings_expanded.remove(&key) {
                state.settings_expanded.insert(key);
            }
        }
        AppMessage::SelectServer(server_id) => {
            state.selected_server_id = server_id;
            state.selected_channel = None;
            state.selected_user_id = None;
        }
        AppMessage::SetServerSubView(view) => {
            state.server_sub_view = view;
        }
        AppMessage::SetMood(mood) => {
            db.send(DbCommand::SetMood(mood));
        }
        AppMessage::ApplyAppSettings => {
            state.config.tahucchi_dir = state.dir_input.trim().to_string();
            if let Ok(parsed) = state.budget_input.trim().parse::<i64>() {
                if parsed > 0 {
                    state.config.daily_token_budget = parsed;
                }
            }
            match state.config.save() {
                Ok(()) => reload_env_and_reconnect(state, db),
                Err(err) => state.set_status(false, err),
            }
        }
        AppMessage::AutoDetectBotDir => {
            if let Some(found) = detect_tahucchi_dir() {
                state.dir_input = found.to_string_lossy().to_string();
                state.set_status(true, "Detected Tahucchi bot folder.");
            } else {
                state.set_status(false, "Could not auto-detect Tahucchi folder with bot.py.");
            }
        }
        AppMessage::SetRefreshInterval(secs) => {
            state.config.refresh_interval_secs = secs;
            let _ = state.config.save();
        }
        AppMessage::SetDefaultTab(tab) => {
            state.config.default_tab = tab;
            let _ = state.config.save();
        }
        AppMessage::SetFetchDiscordMeta(enabled) => {
            state.config.fetch_discord_meta = enabled;
            let _ = state.config.save();
            db.send(DbCommand::Configure {
                database_url: find_env_value(&state.env_lines, "DATABASE_URL"),
                sqlite_path: state.config.sqlite_path(),
                discord_token: find_env_value(&state.env_lines, "DISCORD_TOKEN"),
                fetch_discord_meta: enabled,
            });
        }
        AppMessage::SetEnvEntry { key, value } => {
            upsert_env_value(&mut state.env_lines, &key, &value);
        }
        AppMessage::AddEnvEntry => {
            let key = state.new_env_key.trim().to_string();
            let val = state.new_env_val.trim().to_string();
            if !key.is_empty() {
                upsert_env_value(&mut state.env_lines, &key, &val);
                state.new_env_key.clear();
                state.new_env_val.clear();
                state.set_status(true, format!("Staged `{key}`. Click Save .env to write."));
            }
        }
        AppMessage::ToggleSecrets => {
            state.show_secrets = !state.show_secrets;
        }
        AppMessage::ReloadEnv => {
            reload_env_and_reconnect(state, db);
        }
        AppMessage::SaveEnv => match save_env_file(&state.config.env_path(), &state.env_lines) {
            Ok(()) => reload_env_and_reconnect(state, db),
            Err(err) => state.set_status(false, format!("Save failed: {err}")),
        },
        AppMessage::SelectChannel(ch) => {
            state.selected_channel = Some(ch);
        }
        AppMessage::SelectUser(uid) => {
            state.selected_user_id = Some(uid);
        }
        AppMessage::ToggleTraitsDropdown => {
            state.traits_expanded = !state.traits_expanded;
        }
        AppMessage::ForgiveUser(uid) => {
            db.send(DbCommand::ForgiveUser(uid));
        }
        AppMessage::RemoveTrait {
            user_id,
            trait_index,
        } => {
            if let Some(prof) = state
                .snapshot
                .profiles
                .iter()
                .find(|p| p.user_id == user_id)
            {
                let mut traits = split_traits(&prof.traits);
                if trait_index < traits.len() {
                    traits.remove(trait_index);
                    db.send(DbCommand::UpdateTraits {
                        user_id,
                        traits: traits.join(" | "),
                    });
                }
            }
        }
        AppMessage::AddTrait(user_id) => {
            let clean = state.new_trait_input.trim().replace('|', "-");
            if !clean.is_empty() {
                if let Some(prof) = state
                    .snapshot
                    .profiles
                    .iter()
                    .find(|p| p.user_id == user_id)
                {
                    let mut traits = split_traits(&prof.traits);
                    traits.push(clean);
                    state.new_trait_input.clear();
                    db.send(DbCommand::UpdateTraits {
                        user_id,
                        traits: traits.join(" | "),
                    });
                }
            }
        }
    }
}

fn reload_env_and_reconnect(state: &mut AppState, db: &DbWorker) {
    match load_env_file(&state.config.env_path()) {
        Ok(lines) => {
            state.env_lines = lines;
            let db_url = find_env_value(&state.env_lines, "DATABASE_URL");
            let discord_token = find_env_value(&state.env_lines, "DISCORD_TOKEN");
            db.send(DbCommand::Configure {
                database_url: db_url,
                sqlite_path: state.config.sqlite_path(),
                discord_token,
                fetch_discord_meta: state.config.fetch_discord_meta,
            });
            state.set_status(true, "Reloaded .env & reconnected.");
        }
        Err(err) => state.set_status(false, format!("Failed to read .env: {err}")),
    }
}

pub fn split_traits(raw: &str) -> Vec<String> {
    raw.split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

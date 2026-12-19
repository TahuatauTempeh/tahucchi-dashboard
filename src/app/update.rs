use crate::app::message::AppMessage;
use crate::app::state::{AppState, Route, UpdateState};
use crate::app::DialogResult;
use crate::services::config_service::{
    detect_tahucchi_dir, find_env_value, load_env_file, save_env_file, upsert_env_value,
};
use crate::services::db_repository::{DbCommand, DbWorker};
use crate::services::github_service::{
    build_bug_report_url, check_latest_release, open_in_browser, ReleaseInfo, APP_VERSION,
};
use crate::services::mascot_service::{
    load_default_mascot_frames, load_mascot_frames, pick_mascot_file_dialog,
};
use crate::services::music_service::{
    pick_folder_dialog, pick_music_folder_dialog, play_sfx_bytes, DialogueVoicePlayer, MusicPlayer,
};
use crate::services::process_service::BotRunner;
use crate::ui::effects::UiEffects;
use crate::ui::views::overview::{LIVE2D_ANNOYED_SFX, LIVE2D_POKE_SFX, LIVE2D_VOICE_CLIPS};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Instant;

// --- MESSAGE HANDLER (MVU UPDATE) ---
pub fn handle_message(
    state: &mut AppState,
    msg: AppMessage,
    db: &DbWorker,
    runner: &mut BotRunner,
    music: &mut MusicPlayer,
    voice_player: &DialogueVoicePlayer,
    effects: &mut UiEffects,
    update_tx: &Sender<Result<ReleaseInfo, String>>,
    dialog_tx: &Sender<DialogResult>,
) {
    match msg {
        AppMessage::Navigate(route) => {
            state.active_route = route;
            state.show_help_modal = false;
        }
        AppMessage::OpenSettingsSection(key) => {
            state.active_route = Route::Settings;
            state.settings_expanded.insert(key);
            state.show_help_modal = false;
            effects.trigger_settings_pulse();
        }
        AppMessage::ToggleHelpModal => {
            state.show_help_modal = !state.show_help_modal;
        }
        AppMessage::ToggleMusicDrawer => {
            state.music_drawer_open = !state.music_drawer_open;
        }
        AppMessage::MusicTogglePlay => {
            music.toggle_play();
        }
        AppMessage::MusicNext => {
            music.next_track();
        }
        AppMessage::MusicPrev => {
            music.prev_track();
        }
        AppMessage::SetMasterVolume(vol) => {
            state.config.master_volume = vol.clamp(0.0, 1.0);
            music.set_volume(state.config.effective_music_volume());
            voice_player.set_volume(state.config.effective_voice_volume());
            let _ = state.config.save();
        }
        AppMessage::SetSoundVolume(vol) => {
            state.config.sound_volume = vol.clamp(0.0, 1.0);
            let _ = state.config.save();
        }
        AppMessage::SetVoiceVolume(vol) => {
            state.config.voice_volume = vol.clamp(0.0, 1.0);
            voice_player.set_volume(state.config.effective_voice_volume());
            let _ = state.config.save();
        }
        AppMessage::MusicSetVolume(vol) => {
            state.config.music_volume = vol.clamp(0.0, 1.0);
            music.set_volume(state.config.effective_music_volume());
            let _ = state.config.save();
        }
        AppMessage::MusicSeek(secs) => {
            music.seek(secs);
        }
        AppMessage::MusicRescan => {
            music.rescan();
            state.set_status(
                true,
                format!("Found {} audio track(s).", music.tracks.len()),
            );
        }
        AppMessage::PickMusicFolder => {
            if !state.dialog_busy {
                state.dialog_busy = true;
                let tx = dialog_tx.clone();
                thread::spawn(move || {
                    let _ = tx.send(DialogResult::MusicFolder(pick_music_folder_dialog()));
                });
            }
        }
        AppMessage::ResetMusicFolder => {
            state.config.music_dir_override.clear();
            let _ = state.config.save();
            music.set_custom_dir(String::new());
            state.set_status(true, "Reset music folder back to bundled assets/music/.");
        }
        AppMessage::PickBotFolder => {
            if !state.dialog_busy {
                state.dialog_busy = true;
                let tx = dialog_tx.clone();
                thread::spawn(move || {
                    let chosen =
                        pick_folder_dialog("Select your Tahucchi Bot folder (contains bot.py)");
                    let _ = tx.send(DialogResult::BotFolder(chosen));
                });
            }
        }
        AppMessage::PickMascotFile => {
            if !state.dialog_busy {
                state.dialog_busy = true;
                let tx = dialog_tx.clone();
                thread::spawn(move || {
                    let _ = tx.send(DialogResult::MascotFile(pick_mascot_file_dialog()));
                });
            }
        }
        AppMessage::SetMascotPath(path) => {
            state.config.mascot_path = path.trim().to_string();
            if !state.config.mascot_path.is_empty() {
                state.config.mascot_use_cube = false;
            }
            let _ = state.config.save();
            reload_mascot_frames(state);
        }
        AppMessage::ClearMascot => {
            state.config.mascot_path.clear();
            state.config.mascot_use_cube = false;
            let _ = state.config.save();
            reload_mascot_frames(state);
        }
        AppMessage::ToggleMascotCube(use_cube) => {
            state.config.mascot_use_cube = use_cube;
            let _ = state.config.save();
            reload_mascot_frames(state);
        }
        AppMessage::SetMascotSize(sz) => {
            state.config.mascot_size = sz.clamp(48.0, 180.0);
            let _ = state.config.save();
        }
        AppMessage::SetMascotRemoveBg(enabled) => {
            state.config.mascot_remove_bg = enabled;
            let _ = state.config.save();
            reload_mascot_frames(state);
        }
        AppMessage::SetMascotOutlineOnly(enabled) => {
            state.config.mascot_outline_only = enabled;
            let _ = state.config.save();
            reload_mascot_frames(state);
        }
        AppMessage::SetMascotOutlineIntensity(intensity) => {
            state.config.mascot_outline_intensity = intensity.clamp(0.10, 1.0);
            let _ = state.config.save();
            reload_mascot_frames(state);
        }
        AppMessage::SetMascotPixelated(enabled) => {
            state.config.mascot_pixelated = enabled;
            let _ = state.config.save();
            reload_mascot_frames(state);
        }
        AppMessage::SetMascotPixelRes(res) => {
            state.config.mascot_pixel_res = res.clamp(16, 96);
            let _ = state.config.save();
            reload_mascot_frames(state);
        }
        AppMessage::SetCustomPixelCursor(enabled) => {
            state.config.custom_pixel_cursor = enabled;
            let _ = state.config.save();
        }
        AppMessage::SelectTheme(name) => {
            state.config.theme = name;
            let _ = state.config.save();
            effects.trigger_settings_pulse();
        }
        AppMessage::RefreshData => {
            state.last_refresh = Instant::now();
            effects.trigger_refresh();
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
        AppMessage::ToggleOverviewPopup(popup) => {
            if state.overview_popup == Some(popup) {
                state.overview_popup = None;
            } else {
                state.overview_popup = Some(popup);
            }
        }
        AppMessage::CloseOverviewPopup => {
            state.overview_popup = None;
        }
        AppMessage::PlayPokeSfx { annoyed } => {
            let vol = state.config.effective_sound_volume();
            if vol > 0.001 {
                if annoyed {
                    play_sfx_bytes("annoyed", LIVE2D_ANNOYED_SFX, vol);
                } else {
                    play_sfx_bytes("poke", LIVE2D_POKE_SFX, vol);
                }
            }
        }
        AppMessage::PlayLive2dVoice(idx) => {
            if !LIVE2D_VOICE_CLIPS.is_empty() {
                let vol = state.config.effective_voice_volume();
                if vol > 0.001 {
                    let clip_idx = idx % LIVE2D_VOICE_CLIPS.len();
                    voice_player.play_bytes(clip_idx, LIVE2D_VOICE_CLIPS[clip_idx], vol);
                }
            }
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
            effects.trigger_settings_pulse();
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
            effects.trigger_refresh();
            reload_env_and_reconnect(state, db);
        }
        AppMessage::SaveEnv => match save_env_file(&state.config.env_path(), &state.env_lines) {
            Ok(()) => reload_env_and_reconnect(state, db),
            Err(err) => state.set_status(false, format!("Save failed: {err}")),
        },
        AppMessage::SetUsageRange(range) => {
            state.usage_range = range;
        }
        AppMessage::CheckForUpdates => {
            if !matches!(state.update_status, UpdateState::Checking) {
                state.update_status = UpdateState::Checking;
                let tx = update_tx.clone();
                thread::spawn(move || {
                    let _ = tx.send(check_latest_release());
                });
            }
        }
        AppMessage::OpenUrl(url) => {
            if let Err(err) = open_in_browser(&url) {
                state.set_status(false, err);
            }
        }
        AppMessage::SubmitBugReport => {
            let diag = if state.bug_include_diag {
                let err_str = state.snapshot.error.as_deref().unwrap_or("none");
                Some(format!(
                    "app_version: v{APP_VERSION}\nos: {}\nbackend: {}\ntheme: {}\nlast_error: {err_str}",
                    std::env::consts::OS,
                    state.snapshot.backend_label,
                    state.config.theme
                ))
            } else {
                None
            };
            let url = build_bug_report_url(&state.bug_title, &state.bug_details, diag.as_deref());
            match open_in_browser(&url) {
                Ok(()) => {
                    state.set_status(true, "Opened GitHub issue draft in your browser.");
                }
                Err(err) => state.set_status(false, err),
            }
        }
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

// Re-decodes either the default dancing GIF, user's custom GIF/PNG, or clears for 3D cube
pub fn reload_mascot_frames(state: &mut AppState) {
    state.mascot_frames.clear();
    state.mascot_textures.clear();
    state.mascot_frame_idx = 0;
    state.mascot_error = None;

    if state.config.mascot_use_cube {
        return;
    }

    let path = state.config.mascot_path.trim();
    let res = if path.is_empty() {
        load_default_mascot_frames(
            state.config.mascot_outline_only,
            state.config.mascot_outline_intensity,
            state.config.mascot_pixelated,
            state.config.mascot_pixel_res as usize,
        )
    } else {
        load_mascot_frames(
            Path::new(path),
            state.config.mascot_remove_bg,
            state.config.mascot_outline_only,
            state.config.mascot_outline_intensity,
            state.config.mascot_pixelated,
            state.config.mascot_pixel_res as usize,
        )
    };

    match res {
        Ok(frames) => {
            state.mascot_frames = frames;
            state.mascot_last_frame_at = Instant::now();
        }
        Err(err) => {
            state.mascot_error = Some(err);
        }
    }
}

pub(crate) fn reload_env_and_reconnect(state: &mut AppState, db: &DbWorker) {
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

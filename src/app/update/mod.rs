// mvu update dispatcher forwarding app messages to focused handler modules

mod audio_and_mascot_handlers;
mod chat_handlers;
mod navigation_handlers;
mod settings_and_data_handlers;

pub use audio_and_mascot_handlers::reloadMascotFrames;
pub(crate) use settings_and_data_handlers::reloadEnvAndReconnect;
pub use settings_and_data_handlers::splitTraits;

use crate::app::message::AppMessage;
use crate::app::state::AppState;
use crate::app::DialogResult;
use crate::services::audio::{playSfxBytes, DialogueVoicePlayer, LoadingAudioPlayer, MusicPlayer};
use crate::services::chat::ChatReplyResult;
use crate::services::config::{findEnvValue, upsertEnvValue};
use crate::services::database::{DbCommand, DbWorker};
use crate::services::github::{openInBrowser, ReleaseInfo};
use crate::services::process::BotRunner;
use crate::ui::components::loading_screen::transition_reveal_sfx;
use crate::ui::effects::UiEffects;
use std::sync::mpsc::Sender;
use std::time::Instant;

// fn handleMessage(...)
// └── processes one emitted app message by updating state and dispatching side effects
pub fn handleMessage(
    state: &mut AppState,
    message: AppMessage,
    db: &DbWorker,
    runner: &mut BotRunner,
    music: &mut MusicPlayer,
    voice_player: &DialogueVoicePlayer,
    loading_audio: &LoadingAudioPlayer,
    effects: &mut UiEffects,
    update_tx: &Sender<Result<ReleaseInfo, String>>,
    dialog_tx: &Sender<DialogResult>,
    chat_tx: &Sender<Result<(String, ChatReplyResult), (String, String)>>,
) {
    match message {
        // navigation, radial wheel, and startup sync gate
        AppMessage::Navigate(route) => navigation_handlers::handleNavigate(state, route),
        AppMessage::ToggleRadialNav => state.radial_nav_open = !state.radial_nav_open,
        AppMessage::CloseRadialNav => state.radial_nav_open = false,
        AppMessage::DismissStartupSync => {
            state.startup_sync_pending = false;
            state.startup_sync_error = None;
            loading_audio.fade_out_and_stop();
            let sfx_volume = state.config.effectiveSoundVolume();
            if sfx_volume > 0.001 {
                playSfxBytes("transition", transition_reveal_sfx, sfx_volume);
            }
            if state.config.music_enabled && !music.playing {
                music.play_current();
            }
        }

        // direct chats controls and preferences
        AppMessage::ToggleChatRail => state.chat_rail_open = !state.chat_rail_open,
        AppMessage::SetChatMode(mode) => {
            state.config.chat_mode = if mode == "local" {
                "local".to_string()
            } else {
                "cloud".to_string()
            };
            let _ = state.config.save();
        }
        AppMessage::SetChatShowDetails(enabled) => {
            state.config.chat_show_details = enabled;
            let _ = state.config.save();
        }
        AppMessage::SetChatShowTimestamps(enabled) => {
            state.config.chat_show_timestamps = enabled;
            let _ = state.config.save();
        }
        AppMessage::SetChatPlaySfx(enabled) => {
            state.config.chat_play_sfx = enabled;
            let _ = state.config.save();
        }
        AppMessage::SendChatMessage(raw) => {
            chat_handlers::handleSendChat(state, db, raw, chat_tx);
        }

        // notifications, help modal, and overview popups
        AppMessage::OpenSettingsSection(key) => {
            navigation_handlers::handleOpenSettingsSection(state, effects, key);
        }
        AppMessage::ToggleNotificationsPopup => {
            navigation_handlers::handleToggleNotificationsPopup(state);
        }
        AppMessage::CloseNotificationsPopup => state.show_notifications_popup = false,
        AppMessage::DismissNotification(id) => state.notifications.retain(|item| item.id != id),
        AppMessage::DismissToast(id) => navigation_handlers::handleDismissToast(state, id),
        AppMessage::ClearNotifications => state.notifications.clear(),
        AppMessage::ClickNotification(id) => {
            navigation_handlers::handleClickNotification(state, effects, id);
        }
        AppMessage::ToggleHelpModal => state.show_help_modal = !state.show_help_modal,
        AppMessage::ToggleOverviewPopup(popup) => {
            navigation_handlers::handleToggleOverviewPopup(state, popup);
        }
        AppMessage::CloseOverviewPopup => state.overview_popup = None,

        // music drawer, audio mixer, and mascot customization
        AppMessage::ToggleMusicDrawer => state.music_drawer_open = !state.music_drawer_open,
        AppMessage::MusicTogglePlay => music.toggle_play(),
        AppMessage::MusicNext => music.next_track(),
        AppMessage::MusicPrev => music.prev_track(),
        AppMessage::MusicToggleShuffle => {
            state.config.music_shuffle = !state.config.music_shuffle;
            music.set_shuffle(state.config.music_shuffle);
            let _ = state.config.save();
        }
        AppMessage::SetMasterVolume(volume) => {
            audio_and_mascot_handlers::handleSetMasterVolume(
                state,
                music,
                voice_player,
                loading_audio,
                volume,
            );
        }
        AppMessage::SetSoundVolume(volume) => {
            state.config.sound_volume = volume.clamp(0.0, 1.0);
            let _ = state.config.save();
        }
        AppMessage::SetVoiceVolume(volume) => {
            audio_and_mascot_handlers::handleSetVoiceVolume(state, voice_player, volume);
        }
        AppMessage::MusicSetVolume(volume) => {
            audio_and_mascot_handlers::handleSetMusicVolume(state, music, loading_audio, volume);
        }
        AppMessage::SetLoadingMusicEnabled(enabled) => {
            state.config.loading_music_enabled = enabled;
            let _ = state.config.save();
            if !enabled {
                loading_audio.fade_out_and_stop();
            }
        }
        AppMessage::SetMusicEnabled(enabled) => {
            state.config.music_enabled = enabled;
            let _ = state.config.save();
            if enabled {
                if !state.startup_sync_pending && !music.playing {
                    music.play_current();
                }
            } else {
                music.stop();
            }
        }
        AppMessage::MusicSeek(secs) => music.seek(secs),
        AppMessage::MusicRescan => {
            music.rescan();
            state.set_status(true, format!("Found {} audio track(s).", music.tracks.len()));
        }
        AppMessage::PickMusicFolder => {
            audio_and_mascot_handlers::handlePickMusicFolder(state, dialog_tx);
        }
        AppMessage::ResetMusicFolder => {
            state.config.music_dir_override.clear();
            let _ = state.config.save();
            music.set_custom_dir(String::new());
            state.set_status(true, "Reset music folder back to bundled assets/music/.");
        }
        AppMessage::PickMascotFile => {
            audio_and_mascot_handlers::handlePickMascotFile(state, dialog_tx);
        }
        AppMessage::SetMascotPath(path) => {
            state.config.mascot_path = path.trim().to_string();
            if !state.config.mascot_path.is_empty() {
                state.config.mascot_use_cube = false;
            }
            let _ = state.config.save();
            reloadMascotFrames(state);
        }
        AppMessage::ClearMascot => {
            state.config.mascot_path.clear();
            state.config.mascot_use_cube = false;
            let _ = state.config.save();
            reloadMascotFrames(state);
        }
        AppMessage::ToggleMascotCube(use_cube) => {
            state.config.mascot_use_cube = use_cube;
            let _ = state.config.save();
            reloadMascotFrames(state);
        }
        AppMessage::SetMascotSize(size) => {
            state.config.mascot_size = size.clamp(48.0, 180.0);
            let _ = state.config.save();
        }
        AppMessage::SetMascotRemoveBg(enabled) => {
            state.config.mascot_remove_bg = enabled;
            let _ = state.config.save();
            reloadMascotFrames(state);
        }
        AppMessage::SetMascotOutlineOnly(enabled) => {
            state.config.mascot_outline_only = enabled;
            let _ = state.config.save();
            reloadMascotFrames(state);
        }
        AppMessage::SetMascotOutlineIntensity(intensity) => {
            state.config.mascot_outline_intensity = intensity.clamp(0.10, 1.0);
            let _ = state.config.save();
            reloadMascotFrames(state);
        }
        AppMessage::SetMascotPixelated(enabled) => {
            state.config.mascot_pixelated = enabled;
            let _ = state.config.save();
            reloadMascotFrames(state);
        }
        AppMessage::SetMascotPixelRes(resolution) => {
            state.config.mascot_pixel_res = resolution.clamp(16, 96);
            let _ = state.config.save();
            reloadMascotFrames(state);
        }
        AppMessage::PlayPokeSfx { annoyed } => {
            audio_and_mascot_handlers::handlePlayPokeSfx(state, annoyed);
        }
        AppMessage::PlayLive2dVoice(index) => {
            audio_and_mascot_handlers::handlePlayLive2dVoice(state, voice_player, index);
        }

        // theme, cursor, refresh, and local bot process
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
            if state.startup_sync_pending {
                state.startup_sync_error = None;
                state.startup_sync_started_at = Instant::now();
            }
            effects.trigger_refresh();
            db.send(DbCommand::Refresh);
        }
        AppMessage::StartBot => match runner.start(&state.config.tahucchi_dir) {
            Ok(()) => state.set_status(true, "Started local bot process."),
            Err(error) => state.set_status(false, error),
        },
        AppMessage::StopBot => {
            runner.stop();
            state.set_status(true, "Stopped local bot.");
        }
        AppMessage::ClearLogs => runner.clear_logs(),

        // customize, settings, .env, updater, and bug reports
        AppMessage::PickBotFolder => {
            settings_and_data_handlers::handlePickBotFolder(state, dialog_tx);
        }
        AppMessage::SelectCustomizeSection(section) => state.customize_section = section,
        AppMessage::ToggleSettingsSection(key) => {
            if !state.settings_expanded.remove(&key) {
                state.settings_expanded.insert(key);
            }
            effects.trigger_settings_pulse();
        }
        AppMessage::SetMood(mood) => db.send(DbCommand::SetMood(mood)),
        AppMessage::ApplyAppSettings => {
            settings_and_data_handlers::handleApplyAppSettings(state, db);
        }
        AppMessage::AutoDetectBotDir => settings_and_data_handlers::handleAutoDetectBotDir(state),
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
                database_url: findEnvValue(&state.env_lines, "DATABASE_URL"),
                sqlite_path: state.config.sqlite_path(),
                discord_token: findEnvValue(&state.env_lines, "DISCORD_TOKEN"),
                fetch_discord_meta: enabled,
            });
        }
        AppMessage::SetEnvEntry { key, value } => {
            upsertEnvValue(&mut state.env_lines, &key, &value);
        }
        AppMessage::AddEnvEntry => settings_and_data_handlers::handleAddEnvEntry(state),
        AppMessage::ToggleSecrets => state.show_secrets = !state.show_secrets,
        AppMessage::ReloadEnv => {
            effects.trigger_refresh();
            reloadEnvAndReconnect(state, db);
        }
        AppMessage::SaveEnv => settings_and_data_handlers::handleSaveEnv(state, db),
        AppMessage::SetUsageRange(range) => state.usage_range = range,
        AppMessage::CheckForUpdates => {
            settings_and_data_handlers::handleCheckForUpdates(state, update_tx);
        }
        AppMessage::OpenUrl(url) => {
            if let Err(error) = openInBrowser(&url) {
                state.set_status(false, error);
            }
        }
        AppMessage::SubmitBugReport => settings_and_data_handlers::handleSubmitBugReport(state),

        // unified servers view and user traits
        AppMessage::SelectServer(server_id) => {
            state.selected_server_id = server_id;
            state.selected_channel = None;
            state.selected_user_id = None;
        }
        AppMessage::SetServerSubView(view) => state.server_sub_view = view,
        AppMessage::SelectChannel(channel_id) => state.selected_channel = Some(channel_id),
        AppMessage::SelectUser(user_id) => state.selected_user_id = Some(user_id),
        AppMessage::ToggleTraitsDropdown => state.traits_expanded = !state.traits_expanded,
        AppMessage::ForgiveUser(user_id) => db.send(DbCommand::ForgiveUser(user_id)),
        AppMessage::RemoveTrait {
            user_id,
            trait_index,
        } => {
            settings_and_data_handlers::handleRemoveTrait(state, db, user_id, trait_index);
        }
        AppMessage::AddTrait(user_id) => {
            settings_and_data_handlers::handleAddTrait(state, db, user_id);
        }
    }
}

// handlers for background music, volume mixer, mascot gif/png loading, and poke audio

use crate::app::loading_music_scale;
use crate::app::state::AppState;
use crate::app::DialogResult;
use crate::services::audio::{
    pickMusicFolderDialog, playSfxBytes, DialogueVoicePlayer, LoadingAudioPlayer, MusicPlayer,
};
use crate::services::mascot::{
    loadDefaultMascotFrames, loadMascotFrames, pickMascotFileDialog,
};
use crate::ui::views::overview::{live2d_annoyed_sfx, live2d_poke_sfx, live2d_voice_clips};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Instant;

// fn handleSetMasterVolume(state, music, voice_player, loading_audio, volume)
// └── updates master volume, applies live gain to all active players, and saves config
pub(crate) fn handleSetMasterVolume(
    state: &mut AppState,
    music: &mut MusicPlayer,
    voice_player: &DialogueVoicePlayer,
    loading_audio: &LoadingAudioPlayer,
    volume: f32,
) {
    state.config.master_volume = volume.clamp(0.0, 1.0);
    let music_vol = state.config.effectiveMusicVolume();
    music.set_volume(music_vol);
    loading_audio.set_volume(music_vol * loading_music_scale);
    voice_player.set_volume(state.config.effectiveVoiceVolume());
    let _ = state.config.save();
}

// fn handleSetVoiceVolume(state: &mut AppState, voice_player: &DialogueVoicePlayer, volume: f32)
// └── updates voice volume live and persists config
pub(crate) fn handleSetVoiceVolume(
    state: &mut AppState,
    voice_player: &DialogueVoicePlayer,
    volume: f32,
) {
    state.config.voice_volume = volume.clamp(0.0, 1.0);
    voice_player.set_volume(state.config.effectiveVoiceVolume());
    let _ = state.config.save();
}

// fn handleSetMusicVolume(state, music, loading_audio, volume)
// └── updates music volume live without restarting the track and persists config
pub(crate) fn handleSetMusicVolume(
    state: &mut AppState,
    music: &mut MusicPlayer,
    loading_audio: &LoadingAudioPlayer,
    volume: f32,
) {
    state.config.music_volume = volume.clamp(0.0, 1.0);
    let music_vol = state.config.effectiveMusicVolume();
    music.set_volume(music_vol);
    loading_audio.set_volume(music_vol * loading_music_scale);
    let _ = state.config.save();
}

// fn handlePickMusicFolder(state: &mut AppState, dialog_tx: &Sender<DialogResult>)
// └── opens the native folder picker for custom background music on a worker thread
pub(crate) fn handlePickMusicFolder(state: &mut AppState, dialog_tx: &Sender<DialogResult>) {
    if !state.dialog_busy {
        state.dialog_busy = true;
        let sender = dialog_tx.clone();
        thread::spawn(move || {
            let _ = sender.send(DialogResult::MusicFolder(pickMusicFolderDialog()));
        });
    }
}

// fn handlePickMascotFile(state: &mut AppState, dialog_tx: &Sender<DialogResult>)
// └── opens the native file picker for a custom mascot gif or png on a worker thread
pub(crate) fn handlePickMascotFile(state: &mut AppState, dialog_tx: &Sender<DialogResult>) {
    if !state.dialog_busy {
        state.dialog_busy = true;
        let sender = dialog_tx.clone();
        thread::spawn(move || {
            let _ = sender.send(DialogResult::MascotFile(pickMascotFileDialog()));
        });
    }
}

// fn handlePlayPokeSfx(state: &AppState, annoyed: bool)
// └── plays either the normal or annoyed poke sound effect at effective sound volume
pub(crate) fn handlePlayPokeSfx(state: &AppState, annoyed: bool) {
    let volume = state.config.effectiveSoundVolume();
    if volume > 0.001 {
        if annoyed {
            playSfxBytes("annoyed", live2d_annoyed_sfx, volume);
        } else {
            playSfxBytes("poke", live2d_poke_sfx, volume);
        }
    }
}

// fn handlePlayLive2dVoice(state: &AppState, voice_player: &DialogueVoicePlayer, clip_index: usize)
// └── plays a bundled japanese dialogue voice clip at effective voice volume
pub(crate) fn handlePlayLive2dVoice(
    state: &AppState,
    voice_player: &DialogueVoicePlayer,
    clip_index: usize,
) {
    if !live2d_voice_clips.is_empty() {
        let volume = state.config.effectiveVoiceVolume();
        if volume > 0.001 {
            let wrapped_index = clip_index % live2d_voice_clips.len();
            voice_player.play_bytes(wrapped_index, live2d_voice_clips[wrapped_index], volume);
        }
    }
}

// fn reloadMascotFrames(state: &mut AppState)
// └── re-decodes the bundled dancing gif or custom mascot file with current effect settings
pub fn reloadMascotFrames(state: &mut AppState) {
    state.mascot_frames.clear();
    state.mascot_textures.clear();
    state.mascot_frame_idx = 0;
    state.mascot_error = None;

    // skip decoding when the user switched to the rotating 3d cube fallback
    if state.config.mascot_use_cube {
        return;
    }

    let trimmed_path = state.config.mascot_path.trim();
    let result = if trimmed_path.is_empty() {
        loadDefaultMascotFrames(
            state.config.mascot_outline_only,
            state.config.mascot_outline_intensity,
            state.config.mascot_pixelated,
            state.config.mascot_pixel_res as usize,
        )
    } else {
        loadMascotFrames(
            Path::new(trimmed_path),
            state.config.mascot_remove_bg,
            state.config.mascot_outline_only,
            state.config.mascot_outline_intensity,
            state.config.mascot_pixelated,
            state.config.mascot_pixel_res as usize,
        )
    };

    match result {
        Ok(frames) => {
            state.mascot_frames = frames;
            state.mascot_last_frame_at = Instant::now();
        }
        Err(error) => {
            state.mascot_error = Some(error);
        }
    }
}

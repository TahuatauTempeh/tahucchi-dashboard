// audio engine facade combining file discovery, music player, voice clips, and sfx

pub mod audio_files;
pub mod music_player;
pub mod voice_and_sfx;

pub use audio_files::{
    formatMmSs, pickFolderDialog, pickMusicFolderDialog,
};
pub use music_player::MusicPlayer;
pub use voice_and_sfx::{playSfxBytes, DialogueVoicePlayer, LoadingAudioPlayer};

#[cfg(test)]
mod tests {
    use crate::services::audio::audio_files::{formatTrackDisplayName, isAudioFile, perceptualGain};
    use crate::services::audio::formatMmSs;
    use crate::services::audio::music_player::{parseStatLine, MusicPlayer};
    use std::path::{Path, PathBuf};

    #[test]
    fn filters_audio_extensions_case_insensitively() {
        assert!(isAudioFile(Path::new("theme.WAV")));
        assert!(isAudioFile(Path::new("chill.mp3")));
        assert!(isAudioFile(Path::new("bgm.m4a")));
        assert!(!isAudioFile(Path::new("README.txt")));
    }

    #[test]
    fn parses_stat_lines_and_formats_timestamps() {
        assert_eq!(parseStatLine("STAT 1 42.500 185.200"), Some((true, 42.5, 185.2)));
        assert_eq!(parseStatLine("STAT 0 0.000 12.000"), Some((false, 0.0, 12.0)));
        assert_eq!(parseStatLine("ERR"), None);

        assert_eq!(formatMmSs(0.0), "0:00");
        assert_eq!(formatMmSs(65.0), "1:05");
        assert_eq!(formatMmSs(f64::NAN), "0:00");
    }

    #[test]
    fn perceptual_gain_scales_quadratically_and_clamps() {
        assert_eq!(perceptualGain(-0.4), 0.0);
        assert_eq!(perceptualGain(0.0), 0.0);
        assert!((perceptualGain(0.5) - 0.25).abs() < 1e-6);
        assert_eq!(perceptualGain(1.0), 1.0);
        assert_eq!(perceptualGain(1.8), 1.0);
    }

    #[test]
    fn formats_track_display_names_cleanly() {
        assert_eq!(
            formatTrackDisplayName("08_twinkle_math_5_4.ogg"),
            "Twinkle Math (5/4)"
        );
        assert_eq!(
            formatTrackDisplayName("rainy_window_waltz.ogg"),
            "Rainy Window Waltz"
        );
        assert_eq!(
            formatTrackDisplayName("lofi_beat_wurlitzer.ogg"),
            "Lo-Fi Beat Wurlitzer"
        );
        assert_eq!(
            formatTrackDisplayName("midnight_musicbox_nocturne.ogg"),
            "Midnight Music Box Nocturne"
        );
    }

    #[test]
    fn shuffle_never_repeats_current_track_when_multiple_exist() {
        let mut player = MusicPlayer::new(0.5, String::new());
        player.tracks = vec![
            PathBuf::from("a.ogg"),
            PathBuf::from("b.ogg"),
            PathBuf::from("c.ogg"),
        ];
        player.current_index = 1;
        player.set_shuffle(true);
        for _ in 0..20 {
            assert_ne!(player.pickNextIndex(), player.current_index);
        }
    }
}

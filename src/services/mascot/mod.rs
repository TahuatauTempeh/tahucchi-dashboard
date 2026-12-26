// mascot loader facade combining gif decoding and pixel-art image effects

pub mod gif_decoder;
pub mod image_effects;

pub use gif_decoder::{decodeGifFrames, MascotFrame};
pub use image_effects::{outlineOnlyRgba, pixelateRgba, removeBackgroundRgba};

use image::ImageFormat;
use std::fs;
use std::path::Path;
use std::process::Command;

// temporary snake_case aliases until phase 5 updates all callers
#[allow(unused_imports)]
pub use gif_decoder::decodeGifFrames as decode_gif_frames;
#[allow(unused_imports)]
pub use image_effects::{
    outlineOnlyRgba as outline_only_rgba, pixelateRgba as pixelate_rgba,
    removeBackgroundRgba as remove_background_rgba,
};
#[allow(unused_imports)]
pub use loadDefaultMascotFrames as load_default_mascot_frames;
#[allow(unused_imports)]
pub use loadMascotFrames as load_mascot_frames;
#[allow(unused_imports)]
pub use pickMascotFileDialog as pick_mascot_file_dialog;

// bundled default dancing gif shown on the overview panel
const default_dance_gif: &[u8] = include_bytes!("../../../assets/mascot/default_dance.gif");

// fn loadDefaultMascotFrames(outline_only: bool, outline_intensity: f32, pixelated: bool, pixel_res: usize)
// └── decodes the bundled dancing gif and applies requested visual effects
pub fn loadDefaultMascotFrames(
    outline_only: bool,
    outline_intensity: f32,
    pixelated: bool,
    pixel_res: usize,
) -> Result<Vec<MascotFrame>, String> {
    // decode embedded gif bytes into rgba frames
    let mut frames = decodeGifFrames(default_dance_gif)?;

    // apply pixelation and outline without touching background alpha
    applyMascotEffects(
        &mut frames,
        false,
        outline_only,
        outline_intensity,
        pixelated,
        pixel_res,
    );

    Ok(frames)
}

// fn loadMascotFrames(path: &Path, remove_bg: bool, outline_only: bool, outline_intensity: f32, pixelated: bool, pixel_res: usize)
// └── loads a user-supplied gif or png file and applies optional effects
pub fn loadMascotFrames(
    path: &Path,
    remove_bg: bool,
    outline_only: bool,
    outline_intensity: f32,
    pixelated: bool,
    pixel_res: usize,
) -> Result<Vec<MascotFrame>, String> {
    // read raw file bytes from disk
    let bytes = fs::read(path).map_err(|error| format!("Failed to read file: {error}"))?;

    // normalize extension for format detection
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|text| text.to_ascii_lowercase())
        .unwrap_or_default();

    // decode gif animations or fall back to single-frame png loading
    let mut frames = if extension == "gif" || bytes.starts_with(b"GIF8") {
        decodeGifFrames(&bytes)?
    } else {
        let decoded = image::load_from_memory_with_format(&bytes, ImageFormat::Png)
            .map_err(|error| format!("Could not decode PNG image: {error}"))?;
        let rgba_image = decoded.to_rgba8();
        let (width, height) = rgba_image.dimensions();
        vec![MascotFrame {
            width: width as usize,
            height: height as usize,
            rgba: rgba_image.into_raw(),
            delay_ms: 120,
        }]
    };

    // run enabled post-processing passes in order
    applyMascotEffects(
        &mut frames,
        remove_bg,
        outline_only,
        outline_intensity,
        pixelated,
        pixel_res,
    );

    Ok(frames)
}

// fn applyMascotEffects(frames: &mut [MascotFrame], remove_bg: bool, outline_only: bool, outline_intensity: f32, pixelated: bool, pixel_res: usize)
// └── runs background removal, pixelation, and outline extraction on every frame
fn applyMascotEffects(
    frames: &mut [MascotFrame],
    remove_bg: bool,
    outline_only: bool,
    outline_intensity: f32,
    pixelated: bool,
    pixel_res: usize,
) {
    // remove corner-matched background first so edges stay clean
    if remove_bg {
        for frame in frames.iter_mut() {
            removeBackgroundRgba(frame.width, frame.height, &mut frame.rgba);
        }
    }

    // downsample before outline extraction so outlines look chunky and crisp
    if pixelated {
        for frame in frames.iter_mut() {
            let (pixel_width, pixel_height, pixel_rgba) =
                pixelateRgba(frame.width, frame.height, &frame.rgba, pixel_res);
            frame.width = pixel_width;
            frame.height = pixel_height;
            frame.rgba = pixel_rgba;
        }
    }

    // convert frames to pure-white lineart if outline mode is enabled
    if outline_only {
        for frame in frames.iter_mut() {
            outlineOnlyRgba(
                frame.width,
                frame.height,
                &mut frame.rgba,
                outline_intensity,
            );
        }
    }
}

// fn pickMascotFileDialog()
// └── opens a native os file picker for choosing a .gif or .png mascot
pub fn pickMascotFileDialog() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        // use applescript file dialog on macos
        let output = Command::new("osascript")
            .args([
                "-e",
                r#"POSIX path of (choose file of type {"gif", "png"} with prompt "Pick a dancing GIF or PNG")"#,
            ])
            .output()
            .ok()?;
        if output.status.success() {
            let picked = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !picked.is_empty() {
                return Some(picked);
            }
        }
        None
    }
    #[cfg(target_os = "windows")]
    {
        // use winforms open file dialog on windows
        let script = r#"Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.OpenFileDialog; $f.Filter = 'Images (*.gif;*.png)|*.gif;*.png'; if($f.ShowDialog() -eq 'OK'){ $f.FileName }"#;
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output()
            .ok()?;
        if output.status.success() {
            let picked = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !picked.is_empty() {
                return Some(picked);
            }
        }
        None
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // use zenity file selector on linux
        let output = Command::new("zenity")
            .args(["--file-selection", "--file-filter=*.gif *.png"])
            .output()
            .ok()?;
        if output.status.success() {
            let picked = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !picked.is_empty() {
                return Some(picked);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_corner_background_and_pixelates() {
        let mut rgba = vec![
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
            255, 255, 255, 255, 200,  40,  40, 255, 255, 255, 255, 255,
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
        ];
        removeBackgroundRgba(3, 3, &mut rgba);
        assert_eq!(rgba[3], 0);
        assert_eq!(rgba[(1 * 3 + 1) * 4 + 3], 255);

        let large = vec![99_u8; 64 * 32 * 4];
        let (pixel_width, pixel_height, pixel_out) = pixelateRgba(64, 32, &large, 16);
        assert_eq!(pixel_width, 16);
        assert_eq!(pixel_height, 8);
        assert_eq!(pixel_out.len(), 16 * 8 * 4);
    }

    #[test]
    fn decodes_minimal_gif89a_frame() {
        let gif: &[u8] = &[
            b'G', b'I', b'F', b'8', b'9', b'a',
            2, 0, 2, 0, 0x80, 0, 0,
            255, 0, 0, 0, 0, 255,
            0x2C, 0, 0, 0, 0, 2, 0, 2, 0, 0,
            2,
            3, 0x04, 0x16, 0x11,
            0,
            0x3B,
        ];
        let frames = decodeGifFrames(gif).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].width, 2);
        assert_eq!(frames[0].height, 2);
        assert_eq!(frames[0].rgba.len(), 16);

        let default_frames = loadDefaultMascotFrames(true, 0.65, true, 42).unwrap();
        assert!(default_frames.len() >= 10);
    }

    #[test]
    fn extracts_outline_only_from_filled_shape() {
        let mut rgba = vec![
            0, 0, 0, 0,         255, 255, 255, 255, 0, 0, 0, 0,
            255, 255, 255, 255, 250, 250, 250, 255, 255, 255, 255, 255,
            0, 0, 0, 0,         255, 255, 255, 255, 0, 0, 0, 0,
        ];
        outlineOnlyRgba(3, 3, &mut rgba, 0.65);
        assert_eq!(rgba[(0 * 3 + 1) * 4 + 3], 255);
        assert_eq!(rgba[(1 * 3 + 1) * 4 + 3], 0);
    }
}

// --- FILE PURPOSE ---
// Companion dancing mascot loader and pixel-art image processor.
// Decodes GIF87a/89a animations in pure Rust (plus static PNGs) and applies optional
// corner chroma-key background removal, outline-only extraction, and nearest-neighbor pixelation.

use image::ImageFormat;
use std::fs;
use std::path::Path;
use std::process::Command;

const DEFAULT_DANCE_GIF: &[u8] = include_bytes!("../../assets/mascot/default_dance.gif");

// --- DANCING MASCOT FRAME DATA ---
#[derive(Clone, Debug)]
pub struct MascotFrame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    pub delay_ms: u64,
}

// Decodes the bundled dancing character GIF shown by default on Overview
pub fn load_default_mascot_frames(
    outline_only: bool,
    outline_intensity: f32,
    pixelated: bool,
    pixel_res: usize,
) -> Result<Vec<MascotFrame>, String> {
    let mut frames = decode_gif_frames(DEFAULT_DANCE_GIF)?;
    apply_mascot_effects(
        &mut frames,
        false,
        outline_only,
        outline_intensity,
        pixelated,
        pixel_res,
    );
    Ok(frames)
}

// Loads a .gif (animated) or .png (static), with optional BG removal, outline-only & pixelation
pub fn load_mascot_frames(
    path: &Path,
    remove_bg: bool,
    outline_only: bool,
    outline_intensity: f32,
    pixelated: bool,
    pixel_res: usize,
) -> Result<Vec<MascotFrame>, String> {
    let bytes = fs::read(path).map_err(|e| format!("Failed to read file: {e}"))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let mut frames = if ext == "gif" || bytes.starts_with(b"GIF8") {
        decode_gif_frames(&bytes)?
    } else {
        let img = image::load_from_memory_with_format(&bytes, ImageFormat::Png)
            .map_err(|e| format!("Could not decode PNG image: {e}"))?;
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        vec![MascotFrame {
            width: w as usize,
            height: h as usize,
            rgba: rgba.into_raw(),
            delay_ms: 120,
        }]
    };

    apply_mascot_effects(
        &mut frames,
        remove_bg,
        outline_only,
        outline_intensity,
        pixelated,
        pixel_res,
    );
    Ok(frames)
}

fn apply_mascot_effects(
    frames: &mut [MascotFrame],
    remove_bg: bool,
    outline_only: bool,
    outline_intensity: f32,
    pixelated: bool,
    pixel_res: usize,
) {
    if remove_bg {
        for frame in frames.iter_mut() {
            remove_background_rgba(frame.width, frame.height, &mut frame.rgba);
        }
    }
    if pixelated {
        for frame in frames.iter_mut() {
            let (pw, ph, prgba) =
                pixelate_rgba(frame.width, frame.height, &frame.rgba, pixel_res);
            frame.width = pw;
            frame.height = ph;
            frame.rgba = prgba;
        }
    }
    if outline_only {
        for frame in frames.iter_mut() {
            outline_only_rgba(
                frame.width,
                frame.height,
                &mut frame.rgba,
                outline_intensity,
            );
        }
    }
}

// --- OUTLINE-ONLY EXTRACTOR ---
// Keeps only dark lineart or strong color/alpha edges as pure white so UI can tint with theme color
pub fn outline_only_rgba(width: usize, height: usize, rgba: &mut [u8], intensity: f32) {
    if width == 0 || height == 0 || rgba.len() < width * height * 4 {
        return;
    }
    let t = intensity.clamp(0.10, 1.0);
    let dark_thresh = 50.0 + t * 145.0;
    let edge_thresh = 140.0 - t * 100.0;
    let src = rgba.to_vec();

    let px_at = |x: isize, y: isize| -> (f32, f32, f32, f32) {
        if x < 0 || y < 0 || (x as usize) >= width || (y as usize) >= height {
            return (255.0, 255.0, 255.0, 0.0);
        }
        let i = ((y as usize) * width + (x as usize)) * 4;
        (
            src[i] as f32,
            src[i + 1] as f32,
            src[i + 2] as f32,
            src[i + 3] as f32,
        )
    };

    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 4;
            let (r, g, b, a) = (
                src[i] as f32,
                src[i + 1] as f32,
                src[i + 2] as f32,
                src[i + 3] as f32,
            );
            if a <= 32.0 {
                rgba[i..i + 4].fill(0);
                continue;
            }

            let luma = 0.299 * r + 0.587 * g + 0.114 * b;
            let ix = x as isize;
            let iy = y as isize;
            let neighbors = [
                px_at(ix - 1, iy),
                px_at(ix + 1, iy),
                px_at(ix, iy - 1),
                px_at(ix, iy + 1),
            ];
            let mut max_diff = 0.0_f32;
            for (nr, ng, nb, na) in neighbors {
                let d_alpha = (a - na).abs();
                let d_rgb = ((r - nr).abs() + (g - ng).abs() + (b - nb).abs()) / 3.0;
                max_diff = max_diff.max(d_alpha.max(d_rgb));
            }

            if luma <= dark_thresh || max_diff >= edge_thresh {
                rgba[i] = 255;
                rgba[i + 1] = 255;
                rgba[i + 2] = 255;
                rgba[i + 3] = 255;
            } else {
                rgba[i..i + 4].fill(0);
            }
        }
    }
}

// --- AUTO BACKGROUND REMOVAL ---
// Samples the corners of the frame and makes matching background pixels transparent
pub fn remove_background_rgba(width: usize, height: usize, rgba: &mut [u8]) {
    if width == 0 || height == 0 || rgba.len() < width * height * 4 {
        return;
    }

    let sample = |x: usize, y: usize| -> (u8, u8, u8, u8) {
        let idx = (y * width + x) * 4;
        (rgba[idx], rgba[idx + 1], rgba[idx + 2], rgba[idx + 3])
    };

    let corners = [
        sample(0, 0),
        sample(width - 1, 0),
        sample(0, height - 1),
        sample(width - 1, height - 1),
    ];

    let mut r_sum = 0_u32;
    let mut g_sum = 0_u32;
    let mut b_sum = 0_u32;
    let mut count = 0_u32;
    for (r, g, b, a) in corners {
        if a > 20 {
            r_sum += r as u32;
            g_sum += g as u32;
            b_sum += b as u32;
            count += 1;
        }
    }
    if count == 0 {
        return;
    }

    let bg_r = (r_sum / count) as i32;
    let bg_g = (g_sum / count) as i32;
    let bg_b = (b_sum / count) as i32;
    let max_dist_sq = 42_i32 * 42;

    for px in rgba.chunks_exact_mut(4) {
        let dr = px[0] as i32 - bg_r;
        let dg = px[1] as i32 - bg_g;
        let db = px[2] as i32 - bg_b;
        if dr * dr + dg * dg + db * db <= max_dist_sq {
            px[3] = 0;
        }
    }
}

// --- PIXELATED DOWNSCALER ---
// Shrinks the frame using nearest-neighbor sampling so NEAREST texture filter gives chunky pixels
pub fn pixelate_rgba(
    width: usize,
    height: usize,
    rgba: &[u8],
    max_edge: usize,
) -> (usize, usize, Vec<u8>) {
    let limit = max_edge.max(8);
    if width == 0 || height == 0 || (width <= limit && height <= limit) {
        return (width, height, rgba.to_vec());
    }

    let (nw, nh) = if width >= height {
        let h = ((height * limit) / width).max(1);
        (limit, h)
    } else {
        let w = ((width * limit) / height).max(1);
        (w, limit)
    };

    let mut out = vec![0_u8; nw * nh * 4];
    for ny in 0..nh {
        let sy = (ny * height) / nh;
        for nx in 0..nw {
            let sx = (nx * width) / nw;
            let src_i = (sy * width + sx) * 4;
            let dst_i = (ny * nw + nx) * 4;
            if src_i + 4 <= rgba.len() {
                out[dst_i..dst_i + 4].copy_from_slice(&rgba[src_i..src_i + 4]);
            }
        }
    }
    (nw, nh, out)
}

// --- PURE-RUST GIF87a/89a DECODER ---
pub fn decode_gif_frames(bytes: &[u8]) -> Result<Vec<MascotFrame>, String> {
    if bytes.len() < 14 || (!bytes.starts_with(b"GIF87a") && !bytes.starts_with(b"GIF89a")) {
        return Err("Invalid GIF header".to_string());
    }

    let canvas_w = u16::from_le_bytes([bytes[6], bytes[7]]) as usize;
    let canvas_h = u16::from_le_bytes([bytes[8], bytes[9]]) as usize;
    if canvas_w == 0 || canvas_h == 0 {
        return Err("GIF has zero dimensions".to_string());
    }

    let packed = bytes[10];
    let has_gct = (packed & 0x80) != 0;
    let gct_len = if has_gct {
        1_usize << ((packed & 0x07) + 1)
    } else {
        0
    };

    let mut pos = 13;
    let global_ct = if has_gct && pos + gct_len * 3 <= bytes.len() {
        let slice = &bytes[pos..pos + gct_len * 3];
        pos += gct_len * 3;
        Some(slice)
    } else {
        None
    };

    let mut canvas = vec![0_u8; canvas_w * canvas_h * 4];
    let mut frames = Vec::new();
    let mut delay_ms: u64 = 100;
    let mut transparent_idx: Option<u8> = None;
    let mut disposal: u8 = 0;

    while pos < bytes.len() {
        match bytes[pos] {
            0x3B => break, // GIF Trailer
            0x21 => {
                // Extension block
                pos += 1;
                if pos >= bytes.len() {
                    break;
                }
                let label = bytes[pos];
                pos += 1;
                if label == 0xF9 && pos < bytes.len() {
                    let block_size = bytes[pos] as usize;
                    pos += 1;
                    if block_size >= 4 && pos + 4 <= bytes.len() {
                        let gce_packed = bytes[pos];
                        disposal = (gce_packed >> 2) & 0x07;
                        let has_trans = (gce_packed & 0x01) != 0;
                        let delay_cs = u16::from_le_bytes([bytes[pos + 1], bytes[pos + 2]]) as u64;
                        delay_ms = if delay_cs <= 1 { 80 } else { delay_cs * 10 };
                        transparent_idx = if has_trans { Some(bytes[pos + 3]) } else { None };
                    }
                    pos += block_size;
                    while pos < bytes.len() && bytes[pos] != 0 {
                        let sub = bytes[pos] as usize;
                        pos = (pos + 1 + sub).min(bytes.len());
                    }
                    if pos < bytes.len() {
                        pos += 1;
                    }
                } else {
                    while pos < bytes.len() && bytes[pos] != 0 {
                        let sub = bytes[pos] as usize;
                        pos = (pos + 1 + sub).min(bytes.len());
                    }
                    if pos < bytes.len() {
                        pos += 1;
                    }
                }
            }
            0x2C => {
                // Image descriptor
                if pos + 10 > bytes.len() {
                    break;
                }
                let left = u16::from_le_bytes([bytes[pos + 1], bytes[pos + 2]]) as usize;
                let top = u16::from_le_bytes([bytes[pos + 3], bytes[pos + 4]]) as usize;
                let w = u16::from_le_bytes([bytes[pos + 5], bytes[pos + 6]]) as usize;
                let h = u16::from_le_bytes([bytes[pos + 7], bytes[pos + 8]]) as usize;
                let img_packed = bytes[pos + 9];
                pos += 10;

                let has_lct = (img_packed & 0x80) != 0;
                let interlaced = (img_packed & 0x40) != 0;
                let lct_len = if has_lct {
                    1_usize << ((img_packed & 0x07) + 1)
                } else {
                    0
                };
                let local_ct = if has_lct && pos + lct_len * 3 <= bytes.len() {
                    let slice = &bytes[pos..pos + lct_len * 3];
                    pos += lct_len * 3;
                    Some(slice)
                } else {
                    None
                };
                let ct = local_ct
                    .or(global_ct)
                    .ok_or_else(|| "GIF frame missing color table".to_string())?;

                if pos >= bytes.len() {
                    break;
                }
                let min_code_size = bytes[pos];
                pos += 1;

                let mut sub_data = Vec::new();
                while pos < bytes.len() && bytes[pos] != 0 {
                    let sub_len = bytes[pos] as usize;
                    pos += 1;
                    let end = (pos + sub_len).min(bytes.len());
                    sub_data.extend_from_slice(&bytes[pos..end]);
                    pos = end;
                }
                if pos < bytes.len() {
                    pos += 1;
                }

                let prev_canvas = if disposal == 3 {
                    Some(canvas.clone())
                } else {
                    None
                };

                let indices = lzw_decode(min_code_size, &sub_data, w * h)?;
                for row_idx in 0..h {
                    let dy = if interlaced {
                        interlace_row(row_idx, h)
                    } else {
                        row_idx
                    };
                    let cy = top + dy;
                    if cy >= canvas_h {
                        continue;
                    }
                    for dx in 0..w {
                        let cx = left + dx;
                        if cx >= canvas_w {
                            continue;
                        }
                        let color_idx = indices[row_idx * w + dx];
                        if Some(color_idx) == transparent_idx {
                            continue;
                        }
                        let ci = (color_idx as usize) * 3;
                        if ci + 2 < ct.len() {
                            let dst = (cy * canvas_w + cx) * 4;
                            canvas[dst] = ct[ci];
                            canvas[dst + 1] = ct[ci + 1];
                            canvas[dst + 2] = ct[ci + 2];
                            canvas[dst + 3] = 255;
                        }
                    }
                }

                frames.push(MascotFrame {
                    width: canvas_w,
                    height: canvas_h,
                    rgba: canvas.clone(),
                    delay_ms,
                });

                if disposal == 2 {
                    for dy in 0..h {
                        let cy = top + dy;
                        if cy >= canvas_h {
                            continue;
                        }
                        for dx in 0..w {
                            let cx = left + dx;
                            if cx < canvas_w {
                                let dst = (cy * canvas_w + cx) * 4;
                                canvas[dst..dst + 4].fill(0);
                            }
                        }
                    }
                } else if let Some(prev) = prev_canvas {
                    canvas = prev;
                }

                delay_ms = 100;
                transparent_idx = None;
                disposal = 0;
            }
            _ => pos += 1,
        }
    }

    if frames.is_empty() {
        Err("GIF contains no decodable frames".to_string())
    } else {
        Ok(frames)
    }
}

fn interlace_row(stream_row: usize, height: usize) -> usize {
    let passes = [(0, 8), (4, 8), (2, 4), (1, 2)];
    let mut count = 0_usize;
    for (start, step) in passes {
        if start >= height {
            continue;
        }
        let rows_in_pass = (height - 1 - start) / step + 1;
        if stream_row < count + rows_in_pass {
            return start + (stream_row - count) * step;
        }
        count += rows_in_pass;
    }
    stream_row.min(height.saturating_sub(1))
}

fn lzw_decode(min_code_size: u8, data: &[u8], expected_len: usize) -> Result<Vec<u8>, String> {
    let min_bits = min_code_size.clamp(2, 11);
    let clear_code = 1_u16 << min_bits;
    let eoi_code = clear_code + 1;

    let mut dict: Vec<Vec<u8>> = Vec::with_capacity(4096);
    let reset_dict = |d: &mut Vec<Vec<u8>>| {
        d.clear();
        for i in 0..clear_code {
            d.push(vec![i as u8]);
        }
        d.push(Vec::new()); // clear_code
        d.push(Vec::new()); // eoi_code
    };
    reset_dict(&mut dict);

    let mut code_size = min_bits + 1;
    let mut bit_pos: usize = 0;
    let total_bits = data.len() * 8;
    let mut out = Vec::with_capacity(expected_len);
    let mut prev: Option<Vec<u8>> = None;

    while bit_pos + (code_size as usize) <= total_bits {
        let mut code: u16 = 0;
        for b in 0..code_size {
            let abs = bit_pos + (b as usize);
            let bit = (data[abs / 8] >> (abs % 8)) & 1;
            code |= (bit as u16) << b;
        }
        bit_pos += code_size as usize;

        if code == clear_code {
            reset_dict(&mut dict);
            code_size = min_bits + 1;
            prev = None;
            continue;
        }
        if code == eoi_code {
            break;
        }

        let entry = if (code as usize) < dict.len() {
            dict[code as usize].clone()
        } else if (code as usize) == dict.len() {
            let Some(p) = &prev else {
                return Err("Malformed GIF LZW stream".to_string());
            };
            let mut next = p.clone();
            next.push(p[0]);
            next
        } else {
            return Err("Invalid GIF LZW code".to_string());
        };

        out.extend_from_slice(&entry);
        if let Some(p) = prev {
            if dict.len() < 4096 {
                let mut combined = p;
                combined.push(entry[0]);
                dict.push(combined);
                if dict.len() == (1 << code_size) && code_size < 12 {
                    code_size += 1;
                }
            }
        }
        prev = Some(entry);
        if out.len() >= expected_len {
            break;
        }
    }

    while out.len() < expected_len {
        out.push(0);
    }
    out.truncate(expected_len);
    Ok(out)
}

// Opens native OS file chooser so user can pick a .gif or .png without typing paths
pub fn pick_mascot_file_dialog() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("osascript")
            .args([
                "-e",
                r#"POSIX path of (choose file of type {"gif", "png"} with prompt "Pick a dancing GIF or PNG")"#,
            ])
            .output()
            .ok()?;
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(p);
            }
        }
        None
    }
    #[cfg(target_os = "windows")]
    {
        let script = r#"Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.OpenFileDialog; $f.Filter = 'Images (*.gif;*.png)|*.gif;*.png'; if($f.ShowDialog() -eq 'OK'){ $f.FileName }"#;
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output()
            .ok()?;
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(p);
            }
        }
        None
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let out = Command::new("zenity")
            .args(["--file-selection", "--file-filter=*.gif *.png"])
            .output()
            .ok()?;
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return Some(p);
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
            255, 255, 255, 255,  255, 255, 255, 255,  255, 255, 255, 255,
            255, 255, 255, 255,  200,  40,  40, 255,  255, 255, 255, 255,
            255, 255, 255, 255,  255, 255, 255, 255,  255, 255, 255, 255,
        ];
        remove_background_rgba(3, 3, &mut rgba);
        assert_eq!(rgba[3], 0);
        assert_eq!(rgba[(1 * 3 + 1) * 4 + 3], 255);

        let large = vec![99_u8; 64 * 32 * 4];
        let (pw, ph, pout) = pixelate_rgba(64, 32, &large, 16);
        assert_eq!(pw, 16);
        assert_eq!(ph, 8);
        assert_eq!(pout.len(), 16 * 8 * 4);
    }

    #[test]
    fn decodes_minimal_gif89a_frame() {
        // Minimal 2x2 single-frame GIF89a with 2-color palette (red, blue)
        let gif: &[u8] = &[
            b'G', b'I', b'F', b'8', b'9', b'a', // Header
            2, 0, 2, 0, 0x80, 0, 0, // Logical screen 2x2, GCT size 2
            255, 0, 0, 0, 0, 255, // Color 0: red, Color 1: blue
            0x2C, 0, 0, 0, 0, 2, 0, 2, 0, 0, // Image 2x2
            2, // LZW min code size
            3, 0x04, 0x16, 0x11, // Clear(4), idx 0, idx 1, idx 0, idx 1, EOI(5)
            0, // Block terminator
            0x3B, // Trailer
        ];
        let frames = decode_gif_frames(gif).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].width, 2);
        assert_eq!(frames[0].height, 2);
        assert_eq!(frames[0].rgba.len(), 16);

        let default_frames = load_default_mascot_frames(true, 0.65, true, 42).unwrap();
        assert!(default_frames.len() >= 10);
    }

    #[test]
    fn extracts_outline_only_from_filled_shape() {
        // 3x3 square: dark/edge border around a bright interior center pixel
        let mut rgba = vec![
            0, 0, 0, 0,       255, 255, 255, 255,   0, 0, 0, 0,
            255, 255, 255, 255, 250, 250, 250, 255, 255, 255, 255, 255,
            0, 0, 0, 0,       255, 255, 255, 255,   0, 0, 0, 0,
        ];
        outline_only_rgba(3, 3, &mut rgba, 0.65);
        // Edge pixels stay opaque white; flat bright interior center (index 4) becomes transparent
        assert_eq!(rgba[(0 * 3 + 1) * 4 + 3], 255);
        assert_eq!(rgba[(1 * 3 + 1) * 4 + 3], 0);
    }
}

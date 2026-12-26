// image effect processors for dancing mascot frames

// fn outlineOnlyRgba(width: usize, height: usize, rgba: &mut [u8], intensity: f32)
// └── keeps only dark lineart or strong edges as white so the ui can tint with theme color
pub fn outlineOnlyRgba(width: usize, height: usize, rgba: &mut [u8], intensity: f32) {
    // skip empty or malformed buffers
    if width == 0 || height == 0 || rgba.len() < width * height * 4 {
        return;
    }

    // clamp intensity into a sensible range and compute thresholds
    let clamped_intensity = intensity.clamp(0.10, 1.0);
    let dark_threshold = 50.0 + clamped_intensity * 145.0;
    let edge_threshold = 140.0 - clamped_intensity * 100.0;

    // snapshot source pixels so neighbor checks read unmodified values
    let source_pixels = rgba.to_vec();

    // helper closure that returns rgba at a signed coordinate or transparent outside bounds
    let sample_at = |x: isize, y: isize| -> (f32, f32, f32, f32) {
        if x < 0 || y < 0 || (x as usize) >= width || (y as usize) >= height {
            return (255.0, 255.0, 255.0, 0.0);
        }

        // compute flat byte offset for this pixel
        let offset = ((y as usize) * width + (x as usize)) * 4;
        (
            source_pixels[offset] as f32,
            source_pixels[offset + 1] as f32,
            source_pixels[offset + 2] as f32,
            source_pixels[offset + 3] as f32,
        )
    };

    // walk every pixel in the frame
    for y in 0..height {
        for x in 0..width {
            // compute byte index into the flat rgba buffer
            let offset = (y * width + x) * 4;
            let (red, green, blue, alpha) = (
                source_pixels[offset] as f32,
                source_pixels[offset + 1] as f32,
                source_pixels[offset + 2] as f32,
                source_pixels[offset + 3] as f32,
            );

            // drop nearly transparent pixels immediately
            if alpha <= 32.0 {
                rgba[offset..offset + 4].fill(0);
                continue;
            }

            // compute perceived brightness for dark lineart detection
            let luma = 0.299 * red + 0.587 * green + 0.114 * blue;
            let signed_x = x as isize;
            let signed_y = y as isize;

            // compare against the four cardinal neighbors for edge strength
            let neighbors = [
                sample_at(signed_x - 1, signed_y),
                sample_at(signed_x + 1, signed_y),
                sample_at(signed_x, signed_y - 1),
                sample_at(signed_x, signed_y + 1),
            ];

            // track the strongest alpha or color jump across neighbors
            let mut max_diff = 0.0_f32;
            for (n_red, n_green, n_blue, n_alpha) in neighbors {
                let alpha_diff = (alpha - n_alpha).abs();
                let color_diff =
                    ((red - n_red).abs() + (green - n_green).abs() + (blue - n_blue).abs()) / 3.0;
                max_diff = max_diff.max(alpha_diff.max(color_diff));
            }

            // keep outline pixels pure white and clear everything else
            if luma <= dark_threshold || max_diff >= edge_threshold {
                rgba[offset] = 255;
                rgba[offset + 1] = 255;
                rgba[offset + 2] = 255;
                rgba[offset + 3] = 255;
            } else {
                rgba[offset..offset + 4].fill(0);
            }
        }
    }
}

// fn removeBackgroundRgba(width: usize, height: usize, rgba: &mut [u8])
// └── samples the four corners and makes matching background pixels transparent
pub fn removeBackgroundRgba(width: usize, height: usize, rgba: &mut [u8]) {
    // skip empty or malformed buffers
    if width == 0 || height == 0 || rgba.len() < width * height * 4 {
        return;
    }

    // helper to read one corner pixel
    let sample_corner = |x: usize, y: usize| -> (u8, u8, u8, u8) {
        let index = (y * width + x) * 4;
        (rgba[index], rgba[index + 1], rgba[index + 2], rgba[index + 3])
    };

    // sample all four corners to estimate the backdrop color
    let corners = [
        sample_corner(0, 0),
        sample_corner(width - 1, 0),
        sample_corner(0, height - 1),
        sample_corner(width - 1, height - 1),
    ];

    // average only non-transparent corners
    let mut red_sum = 0_u32;
    let mut green_sum = 0_u32;
    let mut blue_sum = 0_u32;
    let mut corner_count = 0_u32;

    for (red, green, blue, alpha) in corners {
        if alpha > 20 {
            red_sum += red as u32;
            green_sum += green as u32;
            blue_sum += blue as u32;
            corner_count += 1;
        }
    }

    // nothing to key out if all corners are already transparent
    if corner_count == 0 {
        return;
    }

    // compute mean background color and squared tolerance radius
    let bg_red = (red_sum / corner_count) as i32;
    let bg_green = (green_sum / corner_count) as i32;
    let bg_blue = (blue_sum / corner_count) as i32;
    let max_distance_sq = 42_i32 * 42;

    // clear alpha on every pixel close to the sampled backdrop
    for pixel in rgba.chunks_exact_mut(4) {
        let diff_red = pixel[0] as i32 - bg_red;
        let diff_green = pixel[1] as i32 - bg_green;
        let diff_blue = pixel[2] as i32 - bg_blue;
        if diff_red * diff_red + diff_green * diff_green + diff_blue * diff_blue <= max_distance_sq {
            pixel[3] = 0;
        }
    }
}

// fn pixelateRgba(width: usize, height: usize, rgba: &[u8], max_edge: usize)
// └── shrinks an image with nearest-neighbor sampling for chunky pixel art rendering
pub fn pixelateRgba(
    width: usize,
    height: usize,
    rgba: &[u8],
    max_edge: usize,
) -> (usize, usize, Vec<u8>) {
    // enforce a minimum edge size so images stay recognizable
    let edge_limit = max_edge.max(8);

    // return a copy unchanged if already within the target size
    if width == 0 || height == 0 || (width <= edge_limit && height <= edge_limit) {
        return (width, height, rgba.to_vec());
    }

    // keep aspect ratio while capping the longest edge
    let (target_width, target_height) = if width >= height {
        let scaled_height = ((height * edge_limit) / width).max(1);
        (edge_limit, scaled_height)
    } else {
        let scaled_width = ((width * edge_limit) / height).max(1);
        (scaled_width, edge_limit)
    };

    // allocate output buffer and sample nearest source pixels
    let mut output = vec![0_u8; target_width * target_height * 4];
    for target_y in 0..target_height {
        let source_y = (target_y * height) / target_height;
        for target_x in 0..target_width {
            let source_x = (target_x * width) / target_width;
            let source_index = (source_y * width + source_x) * 4;
            let target_index = (target_y * target_width + target_x) * 4;
            if source_index + 4 <= rgba.len() {
                output[target_index..target_index + 4]
                    .copy_from_slice(&rgba[source_index..source_index + 4]);
            }
        }
    }

    (target_width, target_height, output)
}

// pure-rust gif87a/89a animation decoder

// decoded animation frame stored as raw rgba bytes
#[derive(Clone, Debug)]
pub struct MascotFrame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    pub delay_ms: u64,
}

// fn decodeGifFrames(bytes: &[u8])
// └── decodes all frames of a gif87a or gif89a byte stream into rgba canvases
pub fn decodeGifFrames(bytes: &[u8]) -> Result<Vec<MascotFrame>, String> {
    // validate gif magic header before reading dimensions
    if bytes.len() < 14 || (!bytes.starts_with(b"GIF87a") && !bytes.starts_with(b"GIF89a")) {
        return Err("Invalid GIF header".to_string());
    }

    // read logical screen width and height in little-endian order
    let canvas_width = u16::from_le_bytes([bytes[6], bytes[7]]) as usize;
    let canvas_height = u16::from_le_bytes([bytes[8], bytes[9]]) as usize;
    if canvas_width == 0 || canvas_height == 0 {
        return Err("GIF has zero dimensions".to_string());
    }

    // inspect packed flags to see if a global color table follows
    let packed_flags = bytes[10];
    let has_global_table = (packed_flags & 0x80) != 0;
    let global_table_len = if has_global_table {
        1_usize << ((packed_flags & 0x07) + 1)
    } else {
        0
    };

    // advance cursor past header and slice global color table if present
    let mut cursor = 13;
    let global_color_table = if has_global_table && cursor + global_table_len * 3 <= bytes.len() {
        let slice = &bytes[cursor..cursor + global_table_len * 3];
        cursor += global_table_len * 3;
        Some(slice)
    } else {
        None
    };

    // initialize persistent canvas and per-frame control state
    let mut canvas = vec![0_u8; canvas_width * canvas_height * 4];
    let mut frames = Vec::new();
    let mut delay_ms: u64 = 100;
    let mut transparent_index: Option<u8> = None;
    let mut disposal_method: u8 = 0;

    // walk blocks until the gif trailer byte or end of input
    while cursor < bytes.len() {
        match bytes[cursor] {
            // trailer marks the end of the gif stream
            0x3B => break,
            // extension block such as graphic control extension
            0x21 => {
                cursor += 1;
                if cursor >= bytes.len() {
                    break;
                }

                // read extension label and handle graphic control (0xF9)
                let label = bytes[cursor];
                cursor += 1;
                if label == 0xF9 && cursor < bytes.len() {
                    let block_size = bytes[cursor] as usize;
                    cursor += 1;
                    if block_size >= 4 && cursor + 4 <= bytes.len() {
                        let gce_packed = bytes[cursor];
                        disposal_method = (gce_packed >> 2) & 0x07;
                        let has_transparency = (gce_packed & 0x01) != 0;
                        let delay_centiseconds =
                            u16::from_le_bytes([bytes[cursor + 1], bytes[cursor + 2]]) as u64;
                        // clamp very tiny delays to 80ms so animations stay readable
                        delay_ms = if delay_centiseconds <= 1 {
                            80
                        } else {
                            delay_centiseconds * 10
                        };
                        transparent_index = if has_transparency {
                            Some(bytes[cursor + 3])
                        } else {
                            None
                        };
                    }

                    // skip remaining gce bytes and any trailing sub-blocks
                    cursor += block_size;
                    while cursor < bytes.len() && bytes[cursor] != 0 {
                        let sub_len = bytes[cursor] as usize;
                        cursor = (cursor + 1 + sub_len).min(bytes.len());
                    }
                    if cursor < bytes.len() {
                        cursor += 1;
                    }
                } else {
                    // skip unknown extension sub-blocks
                    while cursor < bytes.len() && bytes[cursor] != 0 {
                        let sub_len = bytes[cursor] as usize;
                        cursor = (cursor + 1 + sub_len).min(bytes.len());
                    }
                    if cursor < bytes.len() {
                        cursor += 1;
                    }
                }
            }
            // image descriptor starts a new frame
            0x2C => {
                if cursor + 10 > bytes.len() {
                    break;
                }

                // read frame rectangle and local flags
                let left = u16::from_le_bytes([bytes[cursor + 1], bytes[cursor + 2]]) as usize;
                let top = u16::from_le_bytes([bytes[cursor + 3], bytes[cursor + 4]]) as usize;
                let frame_width =
                    u16::from_le_bytes([bytes[cursor + 5], bytes[cursor + 6]]) as usize;
                let frame_height =
                    u16::from_le_bytes([bytes[cursor + 7], bytes[cursor + 8]]) as usize;
                let image_packed = bytes[cursor + 9];
                cursor += 10;

                // slice local color table if this frame defines one
                let has_local_table = (image_packed & 0x80) != 0;
                let is_interlaced = (image_packed & 0x40) != 0;
                let local_table_len = if has_local_table {
                    1_usize << ((image_packed & 0x07) + 1)
                } else {
                    0
                };
                let local_color_table =
                    if has_local_table && cursor + local_table_len * 3 <= bytes.len() {
                        let slice = &bytes[cursor..cursor + local_table_len * 3];
                        cursor += local_table_len * 3;
                        Some(slice)
                    } else {
                        None
                    };

                // prefer local color table over global color table
                let color_table = local_color_table
                    .or(global_color_table)
                    .ok_or_else(|| "GIF frame missing color table".to_string())?;

                if cursor >= bytes.len() {
                    break;
                }

                // read lzw minimum code size and gather all data sub-blocks
                let min_code_size = bytes[cursor];
                cursor += 1;
                let mut sub_data = Vec::new();
                while cursor < bytes.len() && bytes[cursor] != 0 {
                    let sub_len = bytes[cursor] as usize;
                    cursor += 1;
                    let end = (cursor + sub_len).min(bytes.len());
                    sub_data.extend_from_slice(&bytes[cursor..end]);
                    cursor = end;
                }
                if cursor < bytes.len() {
                    cursor += 1;
                }

                // save canvas before drawing if disposal method 3 asks to restore it
                let previous_canvas = if disposal_method == 3 {
                    Some(canvas.clone())
                } else {
                    None
                };

                // decompress palette indices and composite pixels onto the canvas
                let indices = lzwDecode(min_code_size, &sub_data, frame_width * frame_height)?;
                for row_index in 0..frame_height {
                    let offset_y = if is_interlaced {
                        interlaceRow(row_index, frame_height)
                    } else {
                        row_index
                    };
                    let canvas_y = top + offset_y;
                    if canvas_y >= canvas_height {
                        continue;
                    }

                    for offset_x in 0..frame_width {
                        let canvas_x = left + offset_x;
                        if canvas_x >= canvas_width {
                            continue;
                        }

                        // skip transparent palette entries so previous frame shows through
                        let color_index = indices[row_index * frame_width + offset_x];
                        if Some(color_index) == transparent_index {
                            continue;
                        }

                        let table_offset = (color_index as usize) * 3;
                        if table_offset + 2 < color_table.len() {
                            let dst = (canvas_y * canvas_width + canvas_x) * 4;
                            canvas[dst] = color_table[table_offset];
                            canvas[dst + 1] = color_table[table_offset + 1];
                            canvas[dst + 2] = color_table[table_offset + 2];
                            canvas[dst + 3] = 255;
                        }
                    }
                }

                // store snapshot of the full canvas for this frame
                frames.push(MascotFrame {
                    width: canvas_width,
                    height: canvas_height,
                    rgba: canvas.clone(),
                    delay_ms,
                });

                // apply disposal method after capturing the frame
                if disposal_method == 2 {
                    for offset_y in 0..frame_height {
                        let canvas_y = top + offset_y;
                        if canvas_y >= canvas_height {
                            continue;
                        }
                        for offset_x in 0..frame_width {
                            let canvas_x = left + offset_x;
                            if canvas_x < canvas_width {
                                let dst = (canvas_y * canvas_width + canvas_x) * 4;
                                canvas[dst..dst + 4].fill(0);
                            }
                        }
                    }
                } else if let Some(prev) = previous_canvas {
                    canvas = prev;
                }

                // reset control state for the next frame
                delay_ms = 100;
                transparent_index = None;
                disposal_method = 0;
            }
            // skip any unrecognized byte safely
            _ => cursor += 1,
        }
    }

    // report an error if no frames were decoded
    if frames.is_empty() {
        Err("GIF contains no decodable frames".to_string())
    } else {
        Ok(frames)
    }
}

// fn interlaceRow(stream_row: usize, height: usize)
// └── maps an interlaced gif scanline index to its actual vertical row coordinate
fn interlaceRow(stream_row: usize, height: usize) -> usize {
    // four interlaced gif passes defined by (start_row, step)
    let passes = [(0, 8), (4, 8), (2, 4), (1, 2)];
    let mut accumulated_rows = 0_usize;

    for (start_row, step) in passes {
        if start_row >= height {
            continue;
        }
        let rows_in_pass = (height - 1 - start_row) / step + 1;
        if stream_row < accumulated_rows + rows_in_pass {
            return start_row + (stream_row - accumulated_rows) * step;
        }
        accumulated_rows += rows_in_pass;
    }

    // clamp fallback inside image height
    stream_row.min(height.saturating_sub(1))
}

// fn lzwDecode(min_code_size: u8, data: &[u8], expected_len: usize)
// └── decompresses variable-width gif lzw bitstreams into palette indices
fn lzwDecode(min_code_size: u8, data: &[u8], expected_len: usize) -> Result<Vec<u8>, String> {
    // clamp initial bit width to the gif specification range
    let min_bits = min_code_size.clamp(2, 11);
    let clear_code = 1_u16 << min_bits;
    let end_of_info_code = clear_code + 1;

    // allocate lzw dictionary with room for 12-bit codes
    let mut dictionary: Vec<Vec<u8>> = Vec::with_capacity(4096);
    let reset_dictionary = |dict: &mut Vec<Vec<u8>>| {
        dict.clear();
        for index in 0..clear_code {
            dict.push(vec![index as u8]);
        }
        // reserve slots for clear and end-of-information codes
        dict.push(Vec::new());
        dict.push(Vec::new());
    };
    reset_dictionary(&mut dictionary);

    // track bitstream position and decoder state
    let mut code_size = min_bits + 1;
    let mut bit_position: usize = 0;
    let total_bits = data.len() * 8;
    let mut output = Vec::with_capacity(expected_len);
    let mut previous_entry: Option<Vec<u8>> = None;

    // read codes while enough bits remain in the stream
    while bit_position + (code_size as usize) <= total_bits {
        let mut code: u16 = 0;
        for bit_index in 0..code_size {
            let absolute_bit = bit_position + (bit_index as usize);
            let bit_value = (data[absolute_bit / 8] >> (absolute_bit % 8)) & 1;
            code |= (bit_value as u16) << bit_index;
        }
        bit_position += code_size as usize;

        // clear code resets dictionary and code width
        if code == clear_code {
            reset_dictionary(&mut dictionary);
            code_size = min_bits + 1;
            previous_entry = None;
            continue;
        }

        // end-of-info stops decoding early
        if code == end_of_info_code {
            break;
        }

        // look up code or synthesize the special kwkwk case
        let entry = if (code as usize) < dictionary.len() {
            dictionary[code as usize].clone()
        } else if (code as usize) == dictionary.len() {
            let Some(prev) = &previous_entry else {
                return Err("Malformed GIF LZW stream".to_string());
            };
            let mut next_entry = prev.clone();
            next_entry.push(prev[0]);
            next_entry
        } else {
            return Err("Invalid GIF LZW code".to_string());
        };

        // append decoded bytes to output buffer
        output.extend_from_slice(&entry);

        // add new dictionary phrase when table is not yet full
        if let Some(prev) = previous_entry {
            if dictionary.len() < 4096 {
                let mut combined = prev;
                combined.push(entry[0]);
                dictionary.push(combined);
                // widen code size when dictionary hits next power of two
                if dictionary.len() == (1 << code_size) && code_size < 12 {
                    code_size += 1;
                }
            }
        }

        previous_entry = Some(entry);
        if output.len() >= expected_len {
            break;
        }
    }

    // pad or truncate to exact expected pixel count
    while output.len() < expected_len {
        output.push(0);
    }
    output.truncate(expected_len);

    Ok(output)
}

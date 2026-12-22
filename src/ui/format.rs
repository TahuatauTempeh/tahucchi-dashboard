// --- FILE PURPOSE ---
// Small display formatting helpers shared by UI views (comma-separated numbers,
// channel names, timestamps, and safe UTF-8 string truncation).

use chrono::{Local, TimeZone};
use std::collections::HashMap;

/* ---------- NUMBER FORMATTING ---------- */

// format_num(n) -> String
// └── adds commas every 3 digits (example: 1234567 -> "1,234,567")
pub fn format_num(n: i64) -> String {
    // convert the absolute number to digits first
    let s = n.abs().to_string();
    let mut out = String::new();
    // walk backwards so it's easy to drop a comma every 3 characters
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    // put the minus sign back at the end before reversing
    if n < 0 {
        out.push('-');
    }
    // flip the string back to normal left-to-right order
    out.chars().rev().collect()
}

/* ---------- CHANNEL & TIME FORMATTING ---------- */

// format_channel(ch) -> String
// └── turns "mc:<world>" into "MC: <short>" and normal channels into "#name"
pub fn format_channel(ch: &str) -> String {
    if let Some(world) = ch.strip_prefix("mc:") {
        format!("MC: {}", truncate_chars(world, 14))
    } else {
        format!("#{ch}")
    }
}

// format_channel_named(ch, names) -> String
// └── looks up a friendly discord channel name, or falls back to format_channel
pub fn format_channel_named(ch: &str, names: &HashMap<String, String>) -> String {
    names
        .get(ch)
        .cloned()
        .unwrap_or_else(|| format_channel(ch))
}

// format_ts(epoch) -> String
// └── turns a unix timestamp (seconds) into "Dec 21, 15:30" in local time
// └── returns "—" if the timestamp is empty/zero
pub fn format_ts(epoch: f64) -> String {
    // skip invalid or empty timestamps
    if epoch <= 0.0 {
        return "—".to_string();
    }
    let secs = epoch as i64;
    // convert unix seconds into local calendar date + clock time
    Local
        .timestamp_opt(secs, 0)
        .single()
        .map(|dt| dt.format("%b %d, %H:%M").to_string())
        .unwrap_or_else(|| "—".to_string())
}

// truncate_chars(s, max) -> String
// └── safely cuts a utf-8 string after max characters and adds "..."
// └── careful: uses .chars() so japanese/emoji characters never split mid-byte
pub fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let head: String = s.chars().take(max).collect();
        format!("{head}...")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting_helpers_handle_edge_cases() {
        assert_eq!(format_num(0), "0");
        assert_eq!(format_num(1234567), "1,234,567");
        assert_eq!(format_num(-4200), "-4,200");
        assert_eq!(format_channel("general"), "#general");
        assert_eq!(format_channel("mc:3c0a7579-c157-4c14"), "MC: 3c0a7579-c157-...");
        assert_eq!(format_ts(0.0), "—");
    }
}

// --- FILE PURPOSE ---
// Small display formatting helpers shared by UI views (comma-separated numbers,
// channel names, timestamps, and safe UTF-8 string truncation).

use chrono::{Local, TimeZone};
use std::collections::HashMap;

pub fn format_num(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        out.push('-');
    }
    out.chars().rev().collect()
}

pub fn format_channel(ch: &str) -> String {
    if let Some(world) = ch.strip_prefix("mc:") {
        format!("MC: {}", truncate_chars(world, 14))
    } else {
        format!("#{ch}")
    }
}

pub fn format_channel_named(ch: &str, names: &HashMap<String, String>) -> String {
    names
        .get(ch)
        .cloned()
        .unwrap_or_else(|| format_channel(ch))
}

pub fn format_ts(epoch: f64) -> String {
    if epoch <= 0.0 {
        return "—".to_string();
    }
    let secs = epoch as i64;
    Local
        .timestamp_opt(secs, 0)
        .single()
        .map(|dt| dt.format("%b %d, %H:%M").to_string())
        .unwrap_or_else(|| "—".to_string())
}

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

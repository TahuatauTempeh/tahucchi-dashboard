// display formatting helpers

// imports for local timestamp conversion and channel name lookup maps
use chrono::{Local, TimeZone};
use std::collections::HashMap;

// number formatting

// fn formatNumber(number: i64) -> String
// └── formats integers with comma separators (for example 1234567 becomes "1,234,567")
pub fn formatNumber(number: i64) -> String {
    // convert absolute value into plain digit characters
    let digit_string = number.abs().to_string();

    // buffer to hold reversed digits with commas inserted
    let mut reversed_output = String::new();

    // walk digits from right to left so commas land every 3 digits
    for (index, character) in digit_string.chars().rev().enumerate() {
        // add a comma before every group of three except the very first
        if index > 0 && index % 3 == 0 {
            reversed_output.push(',');
        }

        // append the current digit
        reversed_output.push(character);
    }

    // append the minus sign at the end before reversing the string back
    if number < 0 {
        reversed_output.push('-');
    }

    // reverse back into normal left-to-right reading order
    reversed_output.chars().rev().collect()
}

// channel and timestamp formatting

// fn formatChannel(channel_id: &str) -> String
// └── formats minecraft world channels as "MC: <short>" and regular channels as "#<name>"
pub fn formatChannel(channel_id: &str) -> String {
    // shorten minecraft bridge world identifiers so they fit cleanly in pills
    if let Some(world_id) = channel_id.strip_prefix("mc:") {
        format!("MC: {}", truncateCharacters(world_id, 14))
    } else {
        // prefix standard channel names with #
        format!("#{channel_id}")
    }
}

// fn formatChannelNamed(channel_id: &str, channel_names: &HashMap<String, String>) -> String
// └── uses a resolved discord channel name when available, otherwise falls back to formatChannel
pub fn formatChannelNamed(channel_id: &str, channel_names: &HashMap<String, String>) -> String {
    // look up the friendly name before falling back
    channel_names
        .get(channel_id)
        .cloned()
        .unwrap_or_else(|| formatChannel(channel_id))
}

// fn formatTimestamp(epoch_seconds: f64) -> String
// └── formats a unix timestamp into local "Mon DD, HH:MM", returning "—" when invalid
pub fn formatTimestamp(epoch_seconds: f64) -> String {
    // return a dash placeholder for missing or zero timestamps
    if epoch_seconds <= 0.0 {
        return "—".to_string();
    }

    // convert floating-point seconds to whole integer seconds
    let whole_seconds = epoch_seconds as i64;

    // format in the user's local timezone
    Local
        .timestamp_opt(whole_seconds, 0)
        .single()
        .map(|datetime| datetime.format("%b %d, %H:%M").to_string())
        .unwrap_or_else(|| "—".to_string())
}

// fn truncateCharacters(input_text: &str, max_characters: usize) -> String
// └── safely cuts a utf-8 string at max_characters and appends "..."
// └── uses .chars() so multi-byte japanese or emoji characters never split mid-byte
pub fn truncateCharacters(input_text: &str, max_characters: usize) -> String {
    // keep the string unchanged when it already fits within the limit
    if input_text.chars().count() <= max_characters {
        input_text.to_string()
    } else {
        // take only the first max_characters unicode scalars and add ellipsis
        let prefix: String = input_text.chars().take(max_characters).collect();
        format!("{prefix}...")
    }
}

// temporary compatibility aliases while views are migrated in phase 5
#[allow(unused_imports)]
pub use formatChannel as format_channel;
pub use formatChannelNamed as format_channel_named;
pub use formatNumber as format_num;
pub use formatTimestamp as format_ts;
pub use truncateCharacters as truncate_chars;

// unit tests

#[cfg(test)]
mod tests {
    // bring all formatting helpers into test scope
    use super::*;

    // fn formattingHelpersHandleEdgeCases()
    // └── verifies zero, large, and negative numbers plus channel and empty timestamp cases
    #[test]
    fn formatting_helpers_handle_edge_cases() {
        // check comma grouping and negative sign placement
        assert_eq!(formatNumber(0), "0");
        assert_eq!(formatNumber(1234567), "1,234,567");
        assert_eq!(formatNumber(-4200), "-4,200");

        // check discord and minecraft channel formatting
        assert_eq!(formatChannel("general"), "#general");
        assert_eq!(
            formatChannel("mc:3c0a7579-c157-4c14"),
            "MC: 3c0a7579-c157-..."
        );

        // check empty epoch placeholder
        assert_eq!(formatTimestamp(0.0), "—");
    }
}

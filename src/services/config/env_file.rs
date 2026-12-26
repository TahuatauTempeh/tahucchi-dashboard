// .env file parser, secret detector, and atomic writer

// imports for filesystem writes and path handling
use std::fs;
use std::path::Path;

// represents either a preserved comment/blank line or a key=value entry
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnvLine {
    // untouched raw line (blank line or # comment)
    Raw(String),
    // parsed key=value environment entry
    Entry(EnvEntry),
}

// single parsed key=value pair from a .env file
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvEntry {
    // environment variable name (kept exact because external tools read it)
    pub key: String,
    // unquoted string value
    pub value: String,
    // true when this value should be masked by default in the settings ui
    pub is_secret: bool,
}

// secret detection

// fn isSecretKey(key: &str) -> bool
// └── returns true for api keys, tokens, secrets, passwords, and database urls
pub fn isSecretKey(key: &str) -> bool {
    let uppercase_key = key.to_ascii_uppercase();

    // mask anything matching sensitive naming patterns
    uppercase_key.contains("KEY")
        || uppercase_key.contains("TOKEN")
        || uppercase_key.contains("SECRET")
        || uppercase_key.contains("PASSWORD")
        || uppercase_key == "DATABASE_URL"
}

// parsing and formatting

// fn parseEnvString(raw_contents: &str) -> Vec<EnvLine>
// └── parses raw .env text while keeping comments and blank lines intact
pub fn parseEnvString(raw_contents: &str) -> Vec<EnvLine> {
    let mut parsed_lines = Vec::new();

    for line in raw_contents.lines() {
        let trimmed_line = line.trim();

        // keep blank lines and comments verbatim so saving doesn't scramble the file
        if trimmed_line.is_empty() || trimmed_line.starts_with('#') {
            parsed_lines.push(EnvLine::Raw(line.to_string()));
            continue;
        }

        // split only at the first equals sign so values containing '=' stay intact
        if let Some((raw_key, raw_value)) = line.split_once('=') {
            let clean_key = raw_key.trim().to_string();
            let mut clean_value = raw_value.trim().to_string();

            // strip matching outer single or double quotes when present
            if (clean_value.starts_with('"')
                && clean_value.ends_with('"')
                && clean_value.len() >= 2)
                || (clean_value.starts_with('\'')
                    && clean_value.ends_with('\'')
                    && clean_value.len() >= 2)
            {
                clean_value = clean_value[1..clean_value.len() - 1].to_string();
            }

            let secret_flag = isSecretKey(&clean_key);
            parsed_lines.push(EnvLine::Entry(EnvEntry {
                key: clean_key,
                value: clean_value,
                is_secret: secret_flag,
            }));
        } else {
            // preserve unrecognized lines without throwing away user data
            parsed_lines.push(EnvLine::Raw(line.to_string()));
        }
    }

    parsed_lines
}

// fn formatEnvLines(lines: &[EnvLine]) -> String
// └── serializes parsed env lines back into valid .env text
pub fn formatEnvLines(lines: &[EnvLine]) -> String {
    let mut output_text = String::new();

    for line in lines {
        match line {
            // emit raw comments and blank lines unchanged
            EnvLine::Raw(raw_text) => {
                output_text.push_str(raw_text);
                output_text.push('\n');
            }
            // quote values that contain spaces or hash characters
            EnvLine::Entry(entry) => {
                let needs_quotes = entry.value.contains(' ') || entry.value.contains('#');
                if needs_quotes {
                    output_text.push_str(&format!("{}=\"{}\"\n", entry.key, entry.value));
                } else {
                    output_text.push_str(&format!("{}={}\n", entry.key, entry.value));
                }
            }
        }
    }

    output_text
}

// disk io and lookup helpers

// fn loadEnvFile(file_path: &Path) -> Result<Vec<EnvLine>, String>
// └── reads and parses a .env file, returning an empty list if it doesn't exist yet
pub fn loadEnvFile(file_path: &Path) -> Result<Vec<EnvLine>, String> {
    if !file_path.exists() {
        return Ok(Vec::new());
    }

    let raw_contents = fs::read_to_string(file_path).map_err(|error| error.to_string())?;
    Ok(parseEnvString(&raw_contents))
}

// fn saveEnvFile(file_path: &Path, lines: &[EnvLine]) -> Result<(), String>
// └── writes to a temporary file first and renames it atomically so a crash won't corrupt .env
pub fn saveEnvFile(file_path: &Path, lines: &[EnvLine]) -> Result<(), String> {
    let formatted_contents = formatEnvLines(lines);
    let temp_path = file_path.with_extension("env.tmp");

    // write complete contents to the temp file first
    fs::write(&temp_path, formatted_contents).map_err(|error| error.to_string())?;

    // swap the temp file into place atomically
    fs::rename(&temp_path, file_path).map_err(|error| error.to_string())
}

// fn findEnvValue(lines: &[EnvLine], target_key: &str) -> Option<String>
// └── returns the trimmed non-empty value matching target_key, or None
pub fn findEnvValue(lines: &[EnvLine], target_key: &str) -> Option<String> {
    for line in lines {
        if let EnvLine::Entry(entry) = line {
            if entry.key == target_key && !entry.value.trim().is_empty() {
                return Some(entry.value.trim().to_string());
            }
        }
    }

    None
}

// fn upsertEnvValue(lines: &mut Vec<EnvLine>, target_key: &str, new_value: &str)
// └── updates an existing env entry in place, or appends a new entry if missing
pub fn upsertEnvValue(lines: &mut Vec<EnvLine>, target_key: &str, new_value: &str) {
    let clean_key = target_key.trim();

    // ignore empty key names
    if clean_key.is_empty() {
        return;
    }

    // update in place when the key already exists
    for line in lines.iter_mut() {
        if let EnvLine::Entry(entry) = line {
            if entry.key == clean_key {
                entry.value = new_value.to_string();
                return;
            }
        }
    }

    // otherwise append a new entry with automatic secret classification
    lines.push(EnvLine::Entry(EnvEntry {
        key: clean_key.to_string(),
        value: new_value.to_string(),
        is_secret: isSecretKey(clean_key),
    }));
}

// compatibility aliases while callers migrate
pub use findEnvValue as find_env_value;
#[allow(unused_imports)]
pub use formatEnvLines as format_env_lines;
#[allow(unused_imports)]
pub use isSecretKey as is_secret_key;
pub use loadEnvFile as load_env_file;
#[allow(unused_imports)]
pub use parseEnvString as parse_env_str;
pub use saveEnvFile as save_env_file;
pub use upsertEnvValue as upsert_env_value;

// unit tests

#[cfg(test)]
mod tests {
    // bring env helpers into test scope
    use super::*;

    // fn envParsingAndSecretDetectionRoundTrip()
    // └── verifies parsing, secret detection, formatting round-trip, and upsert behavior
    #[test]
    fn env_parsing_and_secret_detection_round_trip() {
        let sample_env = "# Comment\nGROQ_API_KEY=dummy_api_key_123\nBRAIN_MODE=\"cloud\"\n";
        let parsed_lines = parseEnvString(sample_env);

        // verify values are extracted cleanly without quotes
        assert_eq!(
            findEnvValue(&parsed_lines, "GROQ_API_KEY").as_deref(),
            Some("dummy_api_key_123")
        );
        assert_eq!(
            findEnvValue(&parsed_lines, "BRAIN_MODE").as_deref(),
            Some("cloud")
        );

        // verify sensitive key classification
        assert!(isSecretKey("GROQ_API_KEY"));
        assert!(isSecretKey("DATABASE_URL"));
        assert!(!isSecretKey("BRAIN_MODE"));

        // verify formatting back and reparsing produces the same structure
        let saved_text = formatEnvLines(&parsed_lines);
        let reparsed_lines = parseEnvString(&saved_text);
        assert_eq!(parsed_lines, reparsed_lines);

        // verify updating an existing key and inserting a new secret key
        let mut mutable_lines = reparsed_lines;
        upsertEnvValue(&mut mutable_lines, "BRAIN_MODE", "local");
        assert_eq!(
            findEnvValue(&mutable_lines, "BRAIN_MODE").as_deref(),
            Some("local")
        );
        upsertEnvValue(&mut mutable_lines, "CUSTOM_NEW_TOKEN", "abc");
        assert_eq!(
            findEnvValue(&mutable_lines, "CUSTOM_NEW_TOKEN").as_deref(),
            Some("abc")
        );
        assert!(matches!(
            mutable_lines.last(),
            Some(EnvLine::Entry(entry)) if entry.key == "CUSTOM_NEW_TOKEN" && entry.is_secret
        ));
    }
}

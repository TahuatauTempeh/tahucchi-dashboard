// github releases api checker and semver comparison

// imports for chunked http decoding, tls sockets, json parsing, and timeouts
use crate::services::discord_api::decode_chunked;
use native_tls::TlsConnector;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

// current app version injected by release workflow or read from Cargo.toml
pub const app_version: &str = match option_env!("TAHU_RELEASE_VERSION") {
    Some(value) if !value.is_empty() => value,
    _ => env!("CARGO_PKG_VERSION"),
};

// github owner/repository slug used for updates and bug reports
pub const github_repository: &str = "TahuatauTempeh/tahucchi-dashboard";

// parsed metadata describing the latest published github release
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    // release tag name (for example "v0.2.0")
    pub tag: String,
    // web url pointing to the release notes page
    pub html_url: String,
    // platform-matching asset download url (or html_url fallback)
    pub download_url: String,
    // markdown release notes text
    pub notes: String,
    // true when this release is strictly newer than app_version
    pub is_newer: bool,
}

// latest release fetcher

// fn checkLatestRelease() -> Result<ReleaseInfo, String>
// └── calls github's releases/latest endpoint over tls and compares against app_version
pub fn checkLatestRelease() -> Result<ReleaseInfo, String> {
    // resolve api.github.com on port 443
    let socket_address = ("api.github.com", 443)
        .to_socket_addrs()
        .map_err(|error| format!("DNS lookup failed: {error}"))?
        .next()
        .ok_or_else(|| "Could not resolve api.github.com".to_string())?;

    // open a tcp connection with a short 4 second timeout
    let timeout = Duration::from_secs(4);
    let tcp_stream = TcpStream::connect_timeout(&socket_address, timeout)
        .map_err(|error| format!("Connect error: {error}"))?;
    let _ = tcp_stream.set_read_timeout(Some(timeout));
    let _ = tcp_stream.set_write_timeout(Some(timeout));

    // wrap the tcp socket in tls
    let tls_connector = TlsConnector::new().map_err(|error| format!("TLS init error: {error}"))?;
    let mut tls_stream = tls_connector
        .connect("api.github.com", tcp_stream)
        .map_err(|error| format!("TLS handshake failed: {error}"))?;

    // send a minimal http/1.1 get request (github requires a user-agent header)
    let http_request = format!(
        "GET /repos/{github_repository}/releases/latest HTTP/1.1\r\n\
         Host: api.github.com\r\n\
         User-Agent: TahucchiDashboard/{app_version}\r\n\
         Accept: application/vnd.github+json\r\n\
         Connection: close\r\n\r\n"
    );
    tls_stream
        .write_all(http_request.as_bytes())
        .map_err(|error| format!("Request send failed: {error}"))?;

    // read the full response bytes until the server closes the connection
    let mut raw_response = Vec::new();
    let _ = tls_stream.read_to_end(&mut raw_response);

    // locate the blank line separating http headers from the body
    let header_separator = raw_response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "Malformed HTTP response from GitHub".to_string())?;

    // decode the headers and check the http status line
    let header_text =
        std::str::from_utf8(&raw_response[..header_separator]).map_err(|error| error.to_string())?;
    let status_line = header_text.lines().next().unwrap_or("");
    if status_line.contains(" 404 ") {
        return Err("No published GitHub releases found yet.".to_string());
    }
    if !status_line.contains(" 200 ") {
        return Err(format!("GitHub API error: {status_line}"));
    }

    // unwrap chunked transfer encoding when github sends it
    let raw_body = &raw_response[header_separator + 4..];
    let body_bytes = if header_text
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        decode_chunked(raw_body)
    } else {
        raw_body.to_vec()
    };

    // parse the json payload into a ReleaseInfo struct
    let json_text = std::str::from_utf8(&body_bytes).map_err(|error| error.to_string())?;
    parseReleaseJson(json_text, app_version)
}

// json parsing and version comparison

// fn parseReleaseJson(json_text: &str, current_version: &str) -> Result<ReleaseInfo, String>
// └── extracts tag, notes, html url, and the matching os download asset from github json
pub fn parseReleaseJson(json_text: &str, current_version: &str) -> Result<ReleaseInfo, String> {
    let parsed_value: Value =
        serde_json::from_str(json_text).map_err(|error| format!("JSON error: {error}"))?;

    // extract the required release tag name
    let tag = parsed_value
        .get("tag_name")
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| "Missing tag_name in release".to_string())?
        .to_string();

    // extract the release page url with a safe fallback
    let html_url = parsed_value
        .get("html_url")
        .and_then(|value| value.as_str())
        .unwrap_or("https://github.com/TahuatauTempeh/tahucchi-dashboard/releases")
        .to_string();

    // extract optional release notes markdown
    let notes = parsed_value
        .get("body")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .to_string();

    // pick the substring matching the current operating system
    let target_os_hint = if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    };

    // find the direct download asset for this platform when present
    let mut download_url = html_url.clone();
    if let Some(asset_list) = parsed_value.get("assets").and_then(|value| value.as_array()) {
        for asset in asset_list {
            let asset_name = asset
                .get("name")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if asset_name.contains(target_os_hint) {
                if let Some(asset_url) = asset
                    .get("browser_download_url")
                    .and_then(|value| value.as_str())
                {
                    download_url = asset_url.to_string();
                    break;
                }
            }
        }
    }

    Ok(ReleaseInfo {
        is_newer: isNewerVersion(current_version, &tag),
        tag,
        html_url,
        download_url,
        notes,
    })
}

// fn isNewerVersion(current_version: &str, latest_version: &str) -> bool
// └── compares two semver strings (stripping leading v/V and prerelease suffixes)
pub fn isNewerVersion(current_version: &str, latest_version: &str) -> bool {
    // helper closure converting "v1.2.3-beta" into (1, 2, 3)
    let parse_triple = |raw_version: &str| -> (u64, u64, u64) {
        let stripped = raw_version
            .trim()
            .trim_start_matches('v')
            .trim_start_matches('V');
        let base_part = stripped.split('-').next().unwrap_or(stripped);
        let mut parts = base_part.split('.').map(|part| part.parse::<u64>().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };

    parse_triple(latest_version) > parse_triple(current_version)
}

// compatibility aliases while callers migrate
pub use checkLatestRelease as check_latest_release;

// unit tests

#[cfg(test)]
mod tests {
    // bring release helpers into test scope
    use super::*;

    // fn comparesSemverVersionsCorrectly()
    // └── verifies major, minor, patch, and equal semver comparisons
    #[test]
    fn compares_semver_versions_correctly() {
        assert!(isNewerVersion("0.1.0", "v0.2.0"));
        assert!(isNewerVersion("0.1.0", "0.1.1"));
        assert!(!isNewerVersion("0.1.0", "v0.1.0"));
        assert!(!isNewerVersion("0.2.0", "v0.1.9"));
    }

    // fn parsesGithubReleaseJson()
    // └── verifies release json parsing picks the right tag and platform asset
    #[test]
    fn parses_github_release_json() {
        let sample_json = r#"{
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/TahuatauTempeh/tahucchi-dashboard/releases/tag/v0.2.0",
            "body": "New chart & themes",
            "assets": [
                {"name": "Tahucchi-Dashboard-macOS-arm64.zip", "browser_download_url": "https://example.com/mac.zip"},
                {"name": "Tahucchi-Dashboard-Windows-x64.zip", "browser_download_url": "https://example.com/win.zip"},
                {"name": "Tahucchi-Dashboard-Linux-x64.tar.gz", "browser_download_url": "https://example.com/linux.tar.gz"}
            ]
        }"#;
        let release_info = parseReleaseJson(sample_json, "0.1.0").unwrap();
        assert_eq!(release_info.tag, "v0.2.0");
        assert!(release_info.is_newer);
        assert!(release_info.download_url.starts_with("https://example.com/"));
    }
}

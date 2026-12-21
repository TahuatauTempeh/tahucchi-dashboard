// --- FILE PURPOSE ---
// GitHub Releases update checker and pre-filled Issue bug reporter.
// Compares APP_VERSION against the latest GitHub release tag and opens URLs in the OS browser.

use crate::services::discord_api::decode_chunked;
use native_tls::TlsConnector;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::process::Command;
use std::time::Duration;

pub const APP_VERSION: &str = match option_env!("TAHU_RELEASE_VERSION") {
    Some(v) if !v.is_empty() => v,
    _ => env!("CARGO_PKG_VERSION"),
};
pub const GITHUB_REPO: &str = "TahuatauTempeh/tahucchi-dashboard";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag: String,
    pub html_url: String,
    pub download_url: String,
    pub notes: String,
    pub is_newer: bool,
}

/// Check GitHub Releases API for the latest release of `TahuatauTempeh/tahucchi-dashboard`.
pub fn check_latest_release() -> Result<ReleaseInfo, String> {
    let addr = ("api.github.com", 443)
        .to_socket_addrs()
        .map_err(|e| format!("DNS lookup failed: {e}"))?
        .next()
        .ok_or_else(|| "Could not resolve api.github.com".to_string())?;

    let timeout = Duration::from_secs(4);
    let tcp =
        TcpStream::connect_timeout(&addr, timeout).map_err(|e| format!("Connect error: {e}"))?;
    let _ = tcp.set_read_timeout(Some(timeout));
    let _ = tcp.set_write_timeout(Some(timeout));

    let connector = TlsConnector::new().map_err(|e| format!("TLS init error: {e}"))?;
    let mut tls = connector
        .connect("api.github.com", tcp)
        .map_err(|e| format!("TLS handshake failed: {e}"))?;

    let req = format!(
        "GET /repos/{GITHUB_REPO}/releases/latest HTTP/1.1\r\n\
         Host: api.github.com\r\n\
         User-Agent: TahucchiDashboard/{APP_VERSION}\r\n\
         Accept: application/vnd.github+json\r\n\
         Connection: close\r\n\r\n"
    );
    tls.write_all(req.as_bytes())
        .map_err(|e| format!("Request send failed: {e}"))?;

    let mut raw = Vec::new();
    let _ = tls.read_to_end(&mut raw);
    let sep = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "Malformed HTTP response from GitHub".to_string())?;

    let header_str = std::str::from_utf8(&raw[..sep]).map_err(|e| e.to_string())?;
    let status_line = header_str.lines().next().unwrap_or("");
    if status_line.contains(" 404 ") {
        return Err("No published GitHub releases found yet.".to_string());
    }
    if !status_line.contains(" 200 ") {
        return Err(format!("GitHub API error: {status_line}"));
    }

    let body_raw = &raw[sep + 4..];
    let body_bytes = if header_str
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        decode_chunked(body_raw)
    } else {
        body_raw.to_vec()
    };
    let json_str = std::str::from_utf8(&body_bytes).map_err(|e| e.to_string())?;
    parse_release_json(json_str, APP_VERSION)
}

pub fn parse_release_json(json_str: &str, current_version: &str) -> Result<ReleaseInfo, String> {
    let v: Value = serde_json::from_str(json_str).map_err(|e| format!("JSON error: {e}"))?;
    let tag = v
        .get("tag_name")
        .and_then(|s| s.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Missing tag_name in release".to_string())?
        .to_string();
    let html_url = v
        .get("html_url")
        .and_then(|s| s.as_str())
        .unwrap_or("https://github.com/TahuatauTempeh/tahucchi-dashboard/releases")
        .to_string();
    let notes = v
        .get("body")
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .to_string();

    let target_hint = if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    };

    let mut download_url = html_url.clone();
    if let Some(assets) = v.get("assets").and_then(|a| a.as_array()) {
        for asset in assets {
            let name = asset
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if name.contains(target_hint) {
                if let Some(url) = asset.get("browser_download_url").and_then(|u| u.as_str()) {
                    download_url = url.to_string();
                    break;
                }
            }
        }
    }

    Ok(ReleaseInfo {
        is_newer: is_newer_version(current_version, &tag),
        tag,
        html_url,
        download_url,
        notes,
    })
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let parse = |raw: &str| -> (u64, u64, u64) {
        let clean = raw.trim().trim_start_matches('v').trim_start_matches('V');
        let base = clean.split('-').next().unwrap_or(clean);
        let mut parts = base.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(latest) > parse(current)
}

pub fn build_bug_report_url(title: &str, details: &str, diagnostics: Option<&str>) -> String {
    let clean_title = if title.trim().is_empty() {
        format!("[Bug v{APP_VERSION}] Dashboard error report")
    } else {
        title.trim().to_string()
    };

    let mut body = String::from("## Description\n");
    if details.trim().is_empty() {
        body.push_str("(Describe what happened and how to reproduce it)\n");
    } else {
        body.push_str(details.trim());
        body.push('\n');
    }

    if let Some(diag) = diagnostics.map(str::trim).filter(|s| !s.is_empty()) {
        body.push_str("\n## Environment & Diagnostics\n```\n");
        body.push_str(diag);
        body.push_str("\n```\n");
    }

    format!(
        "https://github.com/{GITHUB_REPO}/issues/new?labels=bug&title={}&body={}",
        url_encode(&clean_title),
        url_encode(&body)
    )
}

pub fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            b' ' => out.push_str("%20"),
            b => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn open_in_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to open browser: {e}"))
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to open browser: {e}"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to open browser: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions_correctly() {
        assert!(is_newer_version("0.1.0", "v0.2.0"));
        assert!(is_newer_version("0.1.0", "0.1.1"));
        assert!(!is_newer_version("0.1.0", "v0.1.0"));
        assert!(!is_newer_version("0.2.0", "v0.1.9"));
    }

    #[test]
    fn parses_github_release_json() {
        let json = r#"{
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/TahuatauTempeh/tahucchi-dashboard/releases/tag/v0.2.0",
            "body": "New chart & themes",
            "assets": [
                {"name": "Tahucchi-Dashboard-macOS-arm64.zip", "browser_download_url": "https://example.com/mac.zip"},
                {"name": "Tahucchi-Dashboard-Windows-x64.zip", "browser_download_url": "https://example.com/win.zip"},
                {"name": "Tahucchi-Dashboard-Linux-x64.tar.gz", "browser_download_url": "https://example.com/linux.tar.gz"}
            ]
        }"#;
        let info = parse_release_json(json, "0.1.0").unwrap();
        assert_eq!(info.tag, "v0.2.0");
        assert!(info.is_newer);
        assert!(info.download_url.starts_with("https://example.com/"));
    }

    #[test]
    fn encodes_github_bug_report_url() {
        let url = build_bug_report_url("UI crash", "Clicked refresh & crashed", Some("os: macos"));
        assert!(url.starts_with("https://github.com/TahuatauTempeh/tahucchi-dashboard/issues/new?labels=bug"));
        assert!(url.contains("title=UI%20crash"));
        assert!(url.contains("Clicked%20refresh%20%26%20crashed"));
        assert!(url.contains("os%3A%20macos"));
    }
}

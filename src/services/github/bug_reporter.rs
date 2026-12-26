// github bug report url builder and system browser launcher

// imports for version/repository constants and spawning the os browser command
use super::release_checker::{app_version, github_repository};
use std::process::Command;

// bug report url builder

// fn buildBugReportUrl(title: &str, details: &str, diagnostics: Option<&str>) -> String
// └── builds a pre-filled github issues url without attaching any secret keys or tokens
pub fn buildBugReportUrl(title: &str, details: &str, diagnostics: Option<&str>) -> String {
    // use a descriptive default title when the user leaves it blank
    let clean_title = if title.trim().is_empty() {
        format!("[Bug v{app_version}] Dashboard error report")
    } else {
        title.trim().to_string()
    };

    // build the markdown issue body
    let mut issue_body = String::from("## Description\n");
    if details.trim().is_empty() {
        issue_body.push_str("(Describe what happened and how to reproduce it)\n");
    } else {
        issue_body.push_str(details.trim());
        issue_body.push('\n');
    }

    // append optional environment diagnostics inside a fenced code block
    if let Some(diagnostic_text) = diagnostics.map(str::trim).filter(|text| !text.is_empty()) {
        issue_body.push_str("\n## Environment & Diagnostics\n```\n");
        issue_body.push_str(diagnostic_text);
        issue_body.push_str("\n```\n");
    }

    // percent-encode title and body so special characters survive the query string
    format!(
        "https://github.com/{github_repository}/issues/new?labels=bug&title={}&body={}",
        urlEncode(&clean_title),
        urlEncode(&issue_body)
    )
}

// fn urlEncode(input_text: &str) -> String
// └── percent-encodes arbitrary utf-8 text safely for use inside url query parameters
pub fn urlEncode(input_text: &str) -> String {
    let mut encoded = String::with_capacity(input_text.len());

    for byte in input_text.as_bytes() {
        match *byte {
            // leave standard unreserved url characters untouched
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(*byte as char);
            }
            // encode spaces explicitly as %20
            b' ' => encoded.push_str("%20"),
            // encode everything else as uppercase hex
            other => encoded.push_str(&format!("%{other:02X}")),
        }
    }

    encoded
}

// browser launcher

// fn openInBrowser(target_url: &str) -> Result<(), String>
// └── opens target_url in the user's default browser on macos, windows, or linux
pub fn openInBrowser(target_url: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(target_url)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Failed to open browser: {error}"))
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", target_url])
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Failed to open browser: {error}"))
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(target_url)
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("Failed to open browser: {error}"))
    }
}

// compatibility aliases while callers migrate
pub use buildBugReportUrl as build_bug_report_url;
pub use openInBrowser as open_in_browser;

// unit tests

#[cfg(test)]
mod tests {
    // bring bug report helper into test scope
    use super::buildBugReportUrl;

    // fn encodesGithubBugReportUrl()
    // └── verifies spaces, ampersands, and colons are properly percent-encoded
    #[test]
    fn encodes_github_bug_report_url() {
        let report_url =
            buildBugReportUrl("UI crash", "Clicked refresh & crashed", Some("os: macos"));
        assert!(report_url.starts_with(
            "https://github.com/TahuatauTempeh/tahucchi-dashboard/issues/new?labels=bug"
        ));
        assert!(report_url.contains("title=UI%20crash"));
        assert!(report_url.contains("Clicked%20refresh%20%26%20crashed"));
        assert!(report_url.contains("os%3A%20macos"));
    }
}

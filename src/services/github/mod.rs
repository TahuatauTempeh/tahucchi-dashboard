// github service module exports

// split release checker and bug reporter submodules
pub mod bug_reporter;
pub mod release_checker;

// re-export github types and helpers cleanly
#[allow(unused_imports)]
pub use bug_reporter::{buildBugReportUrl, openInBrowser};
#[allow(unused_imports)]
pub use release_checker::{app_version, checkLatestRelease, ReleaseInfo};

// temporary compatibility aliases while callers migrate
#[allow(unused_imports)]
pub use bug_reporter::{build_bug_report_url, open_in_browser};
pub use release_checker::app_version as APP_VERSION;
#[allow(unused_imports)]
pub use release_checker::check_latest_release;

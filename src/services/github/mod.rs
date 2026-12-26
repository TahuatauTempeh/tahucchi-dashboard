// github service module exports

// split release checker and bug reporter submodules
pub mod bug_reporter;
pub mod release_checker;

// re-export github types and helpers cleanly
pub use bug_reporter::{buildBugReportUrl, openInBrowser};
pub use release_checker::{app_version, checkLatestRelease, ReleaseInfo};

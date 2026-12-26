// shared pebble ui components facade

pub mod header_icons;
pub mod loading_screen;
pub mod notifications;
pub mod pill_buttons;
pub mod radial_navigation;

pub use header_icons::{bellIconBtn, gearIconBtn, helpIconBtn, refreshPillBtn};
pub use loading_screen::renderSyncLoadingScreen;
pub use notifications::{renderNotificationsPopup, renderTopToasts};
#[allow(unused_imports)]
pub use pill_buttons::{
    badgePill, dangerPillBtn, drawKpiCard, primaryPillBtn, secondaryPillBtn,
};
pub use radial_navigation::renderRadialNav;

// temporary snake_case aliases until phase 5 updates all view callers
#[allow(unused_imports)]
pub use pill_buttons::{
    badgePill as badge_pill, dangerPillBtn as danger_pill_btn, drawKpiCard as draw_kpi_card,
    primaryPillBtn as primary_pill_btn, secondaryPillBtn as secondary_pill_btn,
};

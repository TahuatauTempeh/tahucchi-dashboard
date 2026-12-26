// handlers for routes, radial menu, notifications, help modal, and overview popups

use crate::app::state::{AppState, NotificationAction, OverviewPopup, Route};
use crate::ui::effects::UiEffects;

// fn handleNavigate(state: &mut AppState, route: Route)
// └── switches the active page and closes transient popups and drawers
pub(crate) fn handleNavigate(state: &mut AppState, route: Route) {
    state.active_route = route;
    state.show_help_modal = false;
    state.radial_nav_open = false;
    state.chat_rail_open = false;
    state.show_notifications_popup = false;
}

// fn handleOpenSettingsSection(state: &mut AppState, effects: &mut UiEffects, section_key: String)
// └── jumps straight to settings and expands the requested section card
pub(crate) fn handleOpenSettingsSection(
    state: &mut AppState,
    effects: &mut UiEffects,
    section_key: String,
) {
    state.active_route = Route::Settings;
    state.settings_expanded.insert(section_key);
    state.show_help_modal = false;
    state.chat_rail_open = false;
    state.show_notifications_popup = false;
    effects.trigger_settings_pulse();
}

// fn handleToggleNotificationsPopup(state: &mut AppState)
// └── toggles the bell popup and marks every saved notification as read when opened
pub(crate) fn handleToggleNotificationsPopup(state: &mut AppState) {
    state.show_notifications_popup = !state.show_notifications_popup;
    if state.show_notifications_popup {
        state.show_help_modal = false;
        for item in &mut state.notifications {
            item.read = true;
        }
    }
}

// fn handleDismissToast(state: &mut AppState, notification_id: u64)
// └── hides the active top toast banner while keeping the item inside the bell popup
pub(crate) fn handleDismissToast(state: &mut AppState, notification_id: u64) {
    if let Some(item) = state
        .notifications
        .iter_mut()
        .find(|entry| entry.id == notification_id)
    {
        item.toast_dismissed = true;
        item.toast_drag_x = 0.0;
    }
}

// fn handleClickNotification(state: &mut AppState, effects: &mut UiEffects, notification_id: u64)
// └── marks a notification read, dismisses its toast, and runs its navigation action
pub(crate) fn handleClickNotification(
    state: &mut AppState,
    effects: &mut UiEffects,
    notification_id: u64,
) {
    let mut action = NotificationAction::None;
    if let Some(item) = state
        .notifications
        .iter_mut()
        .find(|entry| entry.id == notification_id)
    {
        item.read = true;
        item.toast_dismissed = true;
        action = item.action.clone();
    }

    state.show_notifications_popup = false;
    if let NotificationAction::OpenSettingsSection(section) = action {
        handleOpenSettingsSection(state, effects, section);
        state.radial_nav_open = false;
    }
}

// fn handleToggleOverviewPopup(state: &mut AppState, popup: OverviewPopup)
// └── opens a bottom dock popup on overview or closes it when clicked again
pub(crate) fn handleToggleOverviewPopup(state: &mut AppState, popup: OverviewPopup) {
    if state.overview_popup == Some(popup) {
        state.overview_popup = None;
    } else {
        state.overview_popup = Some(popup);
    }
}

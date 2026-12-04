//! Whether now is a bad time for the duck to pop up.

/// True while Windows says you shouldn't be interrupted: a fullscreen app or
/// game, presentation mode, or a locked screen. A reminder then goes to a
/// Windows notification, which the notification settings (Do not disturb)
/// hold back or let through, instead of the duck coming out on top of it.
#[cfg(windows)]
pub fn user_busy() -> bool {
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_ACCEPTS_NOTIFICATIONS, QUNS_QUIET_TIME,
    };
    let mut state = 0;
    // SAFETY: writes one QUERY_USER_NOTIFICATION_STATE to a local.
    let hr = unsafe { SHQueryUserNotificationState(&mut state) };
    // Quiet time is the first hour after a Windows install or upgrade, not a
    // sign that you're busy.
    hr == 0 && state != QUNS_ACCEPTS_NOTIFICATIONS && state != QUNS_QUIET_TIME
}

#[cfg(not(windows))]
pub fn user_busy() -> bool {
    false
}

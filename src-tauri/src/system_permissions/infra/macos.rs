use crate::check_in::infra::notification_center;
use crate::system_permissions::domain::{PermissionState, SystemPermissions};
use block2::RcBlock;
use objc2::{msg_send, runtime::AnyClass};
use objc2_application_services::AXIsProcessTrusted;
use objc2_foundation::NSString;
use objc2_intents::{INFocusStatusAuthorizationStatus, INFocusStatusCenter};
use objc2_user_notifications::{UNAuthorizationStatus, UNNotificationSettings};
use std::{ptr::NonNull, sync::mpsc, time::Duration};

const AUDIO_MEDIA_TYPE: &str = "soun";
const NOTIFICATION_REPLY_LIMIT: Duration = Duration::from_secs(2);

#[link(name = "AVFoundation", kind = "framework")]
extern "C" {}

pub fn read() -> Option<SystemPermissions> {
    Some(SystemPermissions {
        microphone: microphone(),
        notifications: notifications(),
        focus: focus(),
        accessibility: accessibility(),
    })
}

fn microphone() -> PermissionState {
    let Some(device) = AnyClass::get(c"AVCaptureDevice") else {
        return PermissionState::Unknown;
    };
    let media_type = NSString::from_str(AUDIO_MEDIA_TYPE);
    let status: isize = unsafe { msg_send![device, authorizationStatusForMediaType: &*media_type] };
    capture_state(status)
}

fn capture_state(status: isize) -> PermissionState {
    match status {
        0 => PermissionState::NotAsked,
        1 | 2 => PermissionState::NotAllowed,
        3 => PermissionState::Allowed,
        _ => PermissionState::Unknown,
    }
}

fn notifications() -> PermissionState {
    let Some(center) = notification_center() else {
        return PermissionState::Unknown;
    };
    let (sender, receiver) = mpsc::channel();
    let reply = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
        let status = unsafe { settings.as_ref() }.authorizationStatus();
        let _ = sender.send(notification_state(status));
    });
    center.getNotificationSettingsWithCompletionHandler(&reply);
    receiver
        .recv_timeout(NOTIFICATION_REPLY_LIMIT)
        .unwrap_or(PermissionState::Unknown)
}

fn notification_state(status: UNAuthorizationStatus) -> PermissionState {
    match status {
        UNAuthorizationStatus::NotDetermined => PermissionState::NotAsked,
        UNAuthorizationStatus::Denied => PermissionState::NotAllowed,
        UNAuthorizationStatus::Authorized | UNAuthorizationStatus::Provisional => {
            PermissionState::Allowed
        }
        _ => PermissionState::Unknown,
    }
}

fn focus() -> PermissionState {
    let center = unsafe { INFocusStatusCenter::defaultCenter() };
    match unsafe { center.authorizationStatus() } {
        INFocusStatusAuthorizationStatus::NotDetermined => PermissionState::NotAsked,
        INFocusStatusAuthorizationStatus::Restricted | INFocusStatusAuthorizationStatus::Denied => {
            PermissionState::NotAllowed
        }
        INFocusStatusAuthorizationStatus::Authorized => PermissionState::Allowed,
        _ => PermissionState::Unknown,
    }
}

fn accessibility() -> PermissionState {
    if unsafe { AXIsProcessTrusted() } {
        PermissionState::Allowed
    } else {
        PermissionState::NotAllowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_microphone_status_becomes_a_state() {
        let states = [0, 1, 2, 3, 9].map(capture_state);
        assert_eq!(
            states,
            [
                PermissionState::NotAsked,
                PermissionState::NotAllowed,
                PermissionState::NotAllowed,
                PermissionState::Allowed,
                PermissionState::Unknown,
            ]
        );
    }

    #[test]
    fn macos_reports_the_microphone_status() {
        assert_ne!(microphone(), PermissionState::Unknown);
    }

    #[test]
    fn a_notification_status_becomes_a_state() {
        let states = [
            UNAuthorizationStatus::NotDetermined,
            UNAuthorizationStatus::Denied,
            UNAuthorizationStatus::Authorized,
        ]
        .map(notification_state);
        assert_eq!(
            states,
            [
                PermissionState::NotAsked,
                PermissionState::NotAllowed,
                PermissionState::Allowed,
            ]
        );
    }
}

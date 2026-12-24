use super::macos::front_window_fills_a_display;
use crate::check_in::{breakpoints::Signals, ports::SignalsProbe};
use block2::RcBlock;
use objc2_app_kit::NSWorkspace;
use objc2_core_audio::{
    kAudioDevicePropertyDeviceIsRunningSomewhere, kAudioHardwarePropertyDefaultInputDevice,
    kAudioHardwarePropertyProcessObjectList, kAudioObjectPropertyElementMain,
    kAudioObjectPropertyScopeGlobal, kAudioObjectSystemObject, kAudioProcessPropertyIsRunningInput,
    kAudioProcessPropertyPID, AudioObjectGetPropertyData, AudioObjectGetPropertyDataSize,
    AudioObjectID, AudioObjectPropertyAddress, AudioObjectPropertySelector,
};
use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
use objc2_intents::{INFocusStatusAuthorizationStatus, INFocusStatusCenter};
use std::ffi::c_void;
use std::ptr::NonNull;

const ANY_INPUT: CGEventType = CGEventType(u32::MAX);
const SYSTEM_OBJECT: AudioObjectID = kAudioObjectSystemObject as AudioObjectID;

pub struct MacSignals;

fn milliseconds_since(event: CGEventType) -> Option<i64> {
    let seconds = CGEventSource::seconds_since_last_event_type(
        CGEventSourceStateID::CombinedSessionState,
        event,
    );
    (seconds.is_finite() && seconds >= 0.0).then_some((seconds * 1000.0) as i64)
}

fn address(selector: AudioObjectPropertySelector) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress {
        mSelector: selector,
        mScope: kAudioObjectPropertyScopeGlobal,
        mElement: kAudioObjectPropertyElementMain,
    }
}

fn read<T: Copy + Default>(
    object: AudioObjectID,
    selector: AudioObjectPropertySelector,
) -> Option<T> {
    let mut property = address(selector);
    let mut value = T::default();
    let mut size = std::mem::size_of::<T>() as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(
            object,
            NonNull::from(&mut property),
            0,
            std::ptr::null(),
            NonNull::from(&mut size),
            NonNull::from(&mut value).cast::<c_void>(),
        )
    };
    (status == 0).then_some(value)
}

fn audio_processes() -> Option<Vec<AudioObjectID>> {
    let mut property = address(kAudioHardwarePropertyProcessObjectList);
    let mut size = 0_u32;
    let status = unsafe {
        AudioObjectGetPropertyDataSize(
            SYSTEM_OBJECT,
            NonNull::from(&mut property),
            0,
            std::ptr::null(),
            NonNull::from(&mut size),
        )
    };
    if status != 0 {
        return None;
    }
    let mut processes =
        vec![0 as AudioObjectID; size as usize / std::mem::size_of::<AudioObjectID>()];
    if processes.is_empty() {
        return Some(processes);
    }
    let status = unsafe {
        AudioObjectGetPropertyData(
            SYSTEM_OBJECT,
            NonNull::from(&mut property),
            0,
            std::ptr::null(),
            NonNull::from(&mut size),
            NonNull::new(processes.as_mut_ptr())?.cast::<c_void>(),
        )
    };
    processes.truncate(size as usize / std::mem::size_of::<AudioObjectID>());
    (status == 0).then_some(processes)
}

fn another_app_records() -> bool {
    let own = std::process::id();
    if let Some(processes) = audio_processes() {
        return processes.into_iter().any(|process| {
            read::<u32>(process, kAudioProcessPropertyIsRunningInput).is_some_and(|on| on != 0)
                && read::<i32>(process, kAudioProcessPropertyPID)
                    .is_some_and(|pid| u32::try_from(pid).ok() != Some(own))
        });
    }
    read::<AudioObjectID>(SYSTEM_OBJECT, kAudioHardwarePropertyDefaultInputDevice)
        .and_then(|device| read::<u32>(device, kAudioDevicePropertyDeviceIsRunningSomewhere))
        .is_some_and(|running| running != 0)
}

fn front_app() -> Option<String> {
    NSWorkspace::sharedWorkspace()
        .frontmostApplication()?
        .bundleIdentifier()
        .map(|id| id.to_string())
}

fn focus_is_on() -> bool {
    let center = unsafe { INFocusStatusCenter::defaultCenter() };
    if unsafe { center.authorizationStatus() } != INFocusStatusAuthorizationStatus::Authorized {
        return false;
    }
    unsafe { center.focusStatus().isFocused() }.is_some_and(|focused| focused.boolValue())
}

pub fn request_focus_access() {
    let center = unsafe { INFocusStatusCenter::defaultCenter() };
    if unsafe { center.authorizationStatus() } != INFocusStatusAuthorizationStatus::NotDetermined {
        return;
    }
    let done = RcBlock::new(|_status: INFocusStatusAuthorizationStatus| {});
    unsafe { center.requestAuthorizationWithCompletionHandler(Some(&done)) };
}

impl SignalsProbe for MacSignals {
    fn signals(&self) -> Signals {
        Signals {
            idle_ms: milliseconds_since(ANY_INPUT).unwrap_or(0),
            since_key_ms: milliseconds_since(CGEventType::KeyDown),
            microphone_in_use: another_app_records(),
            front_app: front_app(),
            full_screen: front_window_fills_a_display(),
            focus_on: focus_is_on(),
        }
    }
}

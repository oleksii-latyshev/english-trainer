use crate::word_capture::{domain::RawSelection, ports::SelectionSource};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardTypeString, NSPasteboardWriting};
use objc2_application_services::{
    kAXTrustedCheckOptionPrompt, AXError, AXIsProcessTrusted, AXIsProcessTrustedWithOptions,
    AXUIElement,
};
use objc2_core_foundation::{kCFBooleanTrue, CFDictionary, CFRetained, CFString, CFType};
use objc2_core_graphics::{CGEvent, CGEventFlags, CGEventTapLocation};
use objc2_foundation::{NSArray, NSData, NSString};
use std::ptr::NonNull;
use std::time::{Duration, Instant};

const KEY_C: u16 = 8;
const COPY_WAIT: Duration = Duration::from_millis(400);
const COPY_POLL: Duration = Duration::from_millis(20);
const MAX_SURROUNDING_CHARS: usize = 20_000;

pub struct AccessibilitySelection;

impl SelectionSource for AccessibilitySelection {
    fn supported(&self) -> bool {
        true
    }

    fn access_granted(&self) -> bool {
        unsafe { AXIsProcessTrusted() }
    }

    fn request_access(&self) {
        let Some(yes) = (unsafe { kCFBooleanTrue }) else {
            return;
        };
        let key: &CFType = unsafe { kAXTrustedCheckOptionPrompt };
        let value: &CFType = yes;
        let options = CFDictionary::from_slices(&[key], &[value]);
        unsafe { AXIsProcessTrustedWithOptions(Some(options.as_opaque())) };
    }

    fn read(&self) -> RawSelection {
        focused_selection().unwrap_or_else(copied_selection)
    }
}

fn attribute(element: &AXUIElement, name: &str) -> Option<CFRetained<CFType>> {
    let mut value: *const CFType = std::ptr::null();
    let status = unsafe {
        element.copy_attribute_value(&CFString::from_str(name), NonNull::from(&mut value))
    };
    if status != AXError::Success {
        return None;
    }
    NonNull::new(value.cast_mut()).map(|value| unsafe { CFRetained::from_raw(value) })
}

fn text(value: CFRetained<CFType>) -> Option<String> {
    value
        .downcast::<CFString>()
        .ok()
        .map(|text| text.to_string())
}

fn focused_selection() -> Option<RawSelection> {
    let system = unsafe { AXUIElement::new_system_wide() };
    let focused = attribute(&system, "AXFocusedUIElement")?
        .downcast::<AXUIElement>()
        .ok()?;
    let selected = text(attribute(&focused, "AXSelectedText")?)?;
    if selected.trim().is_empty() {
        return None;
    }
    let surrounding = attribute(&focused, "AXValue")
        .and_then(text)
        .filter(|value| value.chars().count() <= MAX_SURROUNDING_CHARS);
    Some(RawSelection {
        selected,
        surrounding,
    })
}

type SavedItem = Vec<(Retained<NSString>, Retained<NSData>)>;

fn saved_items(board: &NSPasteboard) -> Vec<SavedItem> {
    board
        .pasteboardItems()
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    item.types()
                        .iter()
                        .filter_map(|kind| item.dataForType(&kind).map(|data| (kind, data)))
                        .collect()
                })
                .collect()
        })
        .unwrap_or_default()
}

fn restore(board: &NSPasteboard, saved: Vec<SavedItem>) {
    board.clearContents();
    if saved.is_empty() {
        return;
    }
    let items: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = saved
        .into_iter()
        .map(|entries| {
            let item = NSPasteboardItem::new();
            for (kind, data) in entries {
                item.setData_forType(&data, &kind);
            }
            ProtocolObject::from_retained(item)
        })
        .collect();
    board.writeObjects(&NSArray::from_retained_slice(&items));
}

fn press_copy() {
    for key_down in [true, false] {
        if let Some(event) = CGEvent::new_keyboard_event(None, KEY_C, key_down) {
            CGEvent::set_flags(Some(&event), CGEventFlags::MaskCommand);
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
        }
    }
}

fn copied_selection() -> RawSelection {
    let board = NSPasteboard::generalPasteboard();
    let saved = saved_items(&board);
    let before = board.changeCount();
    press_copy();
    let deadline = Instant::now() + COPY_WAIT;
    while board.changeCount() == before && Instant::now() < deadline {
        std::thread::sleep(COPY_POLL);
    }
    if board.changeCount() == before {
        return RawSelection::default();
    }
    let selected = board
        .stringForType(unsafe { NSPasteboardTypeString })
        .map(|text| text.to_string())
        .unwrap_or_default();
    restore(&board, saved);
    RawSelection {
        selected,
        surrounding: None,
    }
}

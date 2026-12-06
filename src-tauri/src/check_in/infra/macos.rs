use crate::check_in::{
    constructions::Construction,
    domain::Surroundings,
    ports::{Nudger, SurroundingsProbe},
};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, AnyThread, DefinedClass};
use objc2_core_graphics::{
    CGDirectDisplayID, CGDisplayBounds, CGGetActiveDisplayList, CGWindowListCopyWindowInfo,
    CGWindowListOption,
};
use objc2_foundation::{NSArray, NSBundle, NSDictionary, NSError, NSNumber, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationInterruptionLevel,
    UNNotificationRequest, UNNotificationResponse, UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};

const NUDGE_ID: &str = "check-in-nudge";
const MAX_DISPLAYS: usize = 16;

pub struct ScreenSurroundings;

fn number(dictionary: &NSDictionary<NSString, AnyObject>, key: &str) -> Option<f64> {
    let value = dictionary.objectForKey(&NSString::from_str(key))?;
    value
        .downcast::<NSNumber>()
        .ok()
        .map(|number| number.doubleValue())
}

fn display_sizes() -> Vec<(f64, f64)> {
    let mut displays: [CGDirectDisplayID; MAX_DISPLAYS] = [0; MAX_DISPLAYS];
    let mut count: u32 = 0;
    let status =
        unsafe { CGGetActiveDisplayList(MAX_DISPLAYS as u32, displays.as_mut_ptr(), &mut count) };
    if status.0 != 0 {
        return Vec::new();
    }
    displays
        .iter()
        .take(count as usize)
        .map(|display| {
            let bounds = CGDisplayBounds(*display);
            (bounds.size.width, bounds.size.height)
        })
        .collect()
}

fn front_window_fills_a_display() -> bool {
    let Some(windows) = CGWindowListCopyWindowInfo(
        CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements,
        0,
    ) else {
        return false;
    };
    let windows: &NSArray<NSDictionary<NSString, AnyObject>> =
        unsafe { &*(std::ptr::from_ref::<objc2_core_foundation::CFArray>(&windows).cast()) };
    let Some(front) = windows
        .iter()
        .find(|window| number(window, "kCGWindowLayer") == Some(0.0))
    else {
        return false;
    };
    let Some(bounds) = front
        .objectForKey(&NSString::from_str("kCGWindowBounds"))
        .and_then(|bounds| bounds.downcast::<NSDictionary>().ok())
    else {
        return false;
    };
    let bounds: &NSDictionary<NSString, AnyObject> =
        unsafe { &*(Retained::as_ptr(&bounds).cast()) };
    let (Some(width), Some(height)) = (number(bounds, "Width"), number(bounds, "Height")) else {
        return false;
    };
    display_sizes()
        .iter()
        .any(|(display_width, display_height)| {
            (width - display_width).abs() < 1.0 && (height - display_height).abs() < 1.0
        })
}

impl SurroundingsProbe for ScreenSurroundings {
    fn surroundings(&self) -> Surroundings {
        Surroundings {
            full_screen_app_in_front: front_window_fills_a_display(),
        }
    }
}

pub struct NotificationNudger {
    on_nudge: Box<dyn Fn(bool) + Send + Sync>,
}

fn runs_as_app_bundle() -> bool {
    NSBundle::mainBundle()
        .bundlePath()
        .to_string()
        .ends_with(".app")
}

fn center() -> Option<Retained<UNUserNotificationCenter>> {
    runs_as_app_bundle().then(UNUserNotificationCenter::currentNotificationCenter)
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "EnglishTrainerCheckInNudgeDelegate"]
    #[ivars = Box<dyn Fn() + Send + Sync>]
    struct NudgeDelegate;

    unsafe impl NSObjectProtocol for NudgeDelegate {}

    unsafe impl UNUserNotificationCenterDelegate for NudgeDelegate {
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            _response: &UNNotificationResponse,
            completion: &block2::DynBlock<dyn Fn()>,
        ) {
            (self.ivars())();
            completion.call(());
        }
    }
);

impl NudgeDelegate {
    fn new(on_open: Box<dyn Fn() + Send + Sync>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(on_open);
        unsafe { msg_send![super(this), init] }
    }
}

pub fn listen_for_nudge_clicks(on_open: impl Fn() + Send + Sync + 'static) {
    let Some(center) = center() else {
        return;
    };
    let delegate = NudgeDelegate::new(Box::new(on_open));
    center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    std::mem::forget(delegate);
}

impl NotificationNudger {
    pub fn new(on_nudge: impl Fn(bool) + Send + Sync + 'static) -> Self {
        Self {
            on_nudge: Box::new(on_nudge),
        }
    }
}

impl Nudger for NotificationNudger {
    fn ask_permission(&self) {
        let Some(center) = center() else {
            return;
        };
        let done = RcBlock::new(|_granted: Bool, _error: *mut NSError| {});
        center.requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert,
            &done,
        );
    }

    fn nudge(&self, construction: &Construction) {
        (self.on_nudge)(true);
        let Some(center) = center() else {
            return;
        };
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str("Eva: got a minute?"));
        content.setBody(&NSString::from_str(&format!(
            "Today's construction is \u{201c}{}\u{201d}. A quick check-in is ready in the menu bar.",
            construction.phrase
        )));
        content.setInterruptionLevel(UNNotificationInterruptionLevel::Active);
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str(NUDGE_ID),
            &content,
            None,
        );
        center.addNotificationRequest_withCompletionHandler(&request, None);
    }

    fn withdraw(&self) {
        (self.on_nudge)(false);
        let Some(center) = center() else {
            return;
        };
        let ids = NSArray::from_retained_slice(&[NSString::from_str(NUDGE_ID)]);
        center.removeDeliveredNotificationsWithIdentifiers(&ids);
    }
}

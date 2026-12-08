use crate::word_capture::ports::CapturePanel;
use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};
use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};

pub const PANEL_LABEL: &str = "word-capture";
pub const CAPTURE_EVENT: &str = "word-capture";
const PANEL_WIDTH: f64 = 360.0;
const PANEL_HEIGHT: f64 = 440.0;
const CURSOR_GAP: f64 = 14.0;

static PREVIOUS_APP: Mutex<Option<i32>> = Mutex::new(None);

fn remember_front_app() {
    let own = NSRunningApplication::currentApplication().processIdentifier();
    let front = NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .map(|app| app.processIdentifier())
        .filter(|pid| *pid != own);
    if let Ok(mut previous) = PREVIOUS_APP.lock() {
        *previous = front;
    }
}

fn forget_previous_app() -> Option<i32> {
    PREVIOUS_APP
        .lock()
        .ok()
        .and_then(|mut previous| previous.take())
}

fn return_to_previous_app() {
    let Some(app) = forget_previous_app()
        .and_then(NSRunningApplication::runningApplicationWithProcessIdentifier)
    else {
        return;
    };
    app.activateWithOptions(NSApplicationActivationOptions::empty());
}

fn ignore<T, E: std::fmt::Display>(result: Result<T, E>, what: &str) {
    if let Err(error) = result {
        crate::diagnostics::log("word-capture", format_args!("Could not {what}: {error}"));
    }
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(
        app,
        PANEL_LABEL,
        WebviewUrl::App("index.html?window=word-capture".into()),
    )
    .title("Save to Memory")
    .inner_size(PANEL_WIDTH, PANEL_HEIGHT)
    .resizable(false)
    .decorations(false)
    .always_on_top(true)
    .visible_on_all_workspaces(true)
    .skip_taskbar(true)
    .visible(false)
    .build()?;
    let hidden = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Focused(false) = event {
            forget_previous_app();
            ignore(hidden.hide(), "hide the word panel");
        }
    });
    Ok(())
}

fn panel(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(PANEL_LABEL)
}

fn place_at_cursor(app: &AppHandle, window: &WebviewWindow) {
    let Ok(cursor) = app.cursor_position() else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let width = PANEL_WIDTH * scale;
    let height = PANEL_HEIGHT * scale;
    let gap = CURSOR_GAP * scale;
    let mut x = cursor.x + gap;
    let mut y = cursor.y + gap;
    if let Ok(Some(monitor)) = app.monitor_from_point(cursor.x, cursor.y) {
        let origin = monitor.position();
        let size = monitor.size();
        let right = f64::from(origin.x) + f64::from(size.width);
        let bottom = f64::from(origin.y) + f64::from(size.height);
        if x + width > right {
            x = cursor.x - gap - width;
        }
        if y + height > bottom {
            y = bottom - height - gap;
        }
        x = x.max(f64::from(origin.x));
        y = y.max(f64::from(origin.y));
    }
    ignore(
        window.set_position(PhysicalPosition::new(x, y)),
        "place the word panel",
    );
}

pub fn hide_panel(app: &AppHandle) {
    if let Some(window) = panel(app) {
        ignore(window.hide(), "hide the word panel");
    }
    return_to_previous_app();
}

pub struct WindowPanel {
    app: AppHandle,
}

impl WindowPanel {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl CapturePanel for WindowPanel {
    fn show(&self, capture_id: u32) {
        let app = self.app.clone();
        ignore(
            self.app.run_on_main_thread(move || {
                let Some(window) = panel(&app) else {
                    return;
                };
                remember_front_app();
                place_at_cursor(&app, &window);
                ignore(window.show(), "show the word panel");
                ignore(window.set_focus(), "focus the word panel");
                ignore(
                    window.emit_to(PANEL_LABEL, CAPTURE_EVENT, capture_id),
                    "send the selection to the word panel",
                );
            }),
            "reach the main thread",
        );
    }
}

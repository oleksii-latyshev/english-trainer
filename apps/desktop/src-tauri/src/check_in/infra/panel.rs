use tauri::image::Image;
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::window::{Effect, EffectState, EffectsBuilder};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const PANEL_LABEL: &str = "check-in";
pub const OPEN_IN_APP_EVENT: &str = "check-in-open-in-app";
pub const SAY_IT_EVENT: &str = "check-in-say-it";
const SAY_IT_PATH: &str = "/say-it";
const TRAY_ID: &str = "check-in";
const LINK_SCHEME: &str = "english-trainer";
const MAIN_LABEL: &str = "main";
const PANEL_WIDTH: f64 = 340.0;
const PANEL_HEIGHT: f64 = 360.0;
const PANEL_MIN_HEIGHT: f64 = 120.0;
const PANEL_MAX_HEIGHT: f64 = 720.0;
const PANEL_RADIUS: f64 = 24.0;
const PANEL_GAP: f64 = 6.0;
const ICON: &[u8] = include_bytes!("../../../icons/tray-eva.png");
const ICON_NUDGE: &[u8] = include_bytes!("../../../icons/tray-eva-nudge.png");

fn ignore<T, E: std::fmt::Display>(result: Result<T, E>, what: &str) {
    if let Err(error) = result {
        crate::diagnostics::log("check-in", format_args!("Could not {what}: {error}"));
    }
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(
        app,
        PANEL_LABEL,
        WebviewUrl::App("index.html?window=check-in".into()),
    )
    .title("Eva")
    .inner_size(PANEL_WIDTH, PANEL_HEIGHT)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .effects(
        EffectsBuilder::new()
            .effect(Effect::Popover)
            .state(EffectState::Active)
            .radius(PANEL_RADIUS)
            .build(),
    )
    .always_on_top(true)
    .visible_on_all_workspaces(true)
    .skip_taskbar(true)
    .visible(false)
    .build()?;
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(Image::from_bytes(ICON)?)
        .icon_as_template(true)
        .tooltip("English Trainer — Eva")
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                rect,
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_panel(tray, rect);
            }
        })
        .build(app)?;
    Ok(())
}

fn panel(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(PANEL_LABEL)
}

fn toggle_panel(tray: &TrayIcon, rect: Rect) {
    let Some(window) = panel(tray.app_handle()) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        ignore(window.hide(), "hide the check-in panel");
        return;
    }
    show_under_tray(&window, rect);
}

fn show_under_tray(window: &WebviewWindow, rect: Rect) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let position = rect.position.to_physical::<f64>(scale);
    let size = rect.size.to_physical::<f64>(scale);
    let x = position.x + size.width / 2.0 - PANEL_WIDTH * scale / 2.0;
    let y = position.y + size.height + PANEL_GAP * scale;
    ignore(
        window.set_position(PhysicalPosition::new(x, y)),
        "place the check-in panel",
    );
    show(window);
}

fn show(window: &WebviewWindow) {
    ignore(window.show(), "show a window");
    ignore(window.set_focus(), "focus a window");
}

pub fn show_panel(app: &AppHandle) {
    let Some(window) = panel(app) else {
        return;
    };
    match app
        .tray_by_id(TRAY_ID)
        .and_then(|tray| tray.rect().ok().flatten())
    {
        Some(rect) => show_under_tray(&window, rect),
        None => show(&window),
    }
}

pub fn open_link(app: &AppHandle, url: &tauri::Url) {
    if url.scheme() == LINK_SCHEME && url.host_str() == Some(PANEL_LABEL) {
        show_panel(app);
        if url.path() == SAY_IT_PATH {
            ignore(
                app.emit_to(PANEL_LABEL, SAY_IT_EVENT, ()),
                "ask the panel for Say it",
            );
        }
    }
}

pub fn fit_panel(app: &AppHandle, height: f64) {
    let Some(window) = panel(app) else {
        return;
    };
    let height = height.clamp(PANEL_MIN_HEIGHT, PANEL_MAX_HEIGHT);
    let top_left = window.outer_position();
    ignore(
        window.set_size(LogicalSize::new(PANEL_WIDTH, height)),
        "fit the check-in panel to its content",
    );
    if let Ok(position) = top_left {
        ignore(
            window.set_position(position),
            "keep the check-in panel under the menu bar",
        );
    }
}

pub fn hide_panel(app: &AppHandle) {
    if let Some(window) = panel(app) {
        ignore(window.hide(), "hide the check-in panel");
    }
}

fn main_window(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(window) = app.get_webview_window(MAIN_LABEL) {
        return Some(window);
    }
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == MAIN_LABEL)?
        .clone();
    match WebviewWindowBuilder::from_config(app, &config).and_then(|builder| builder.build()) {
        Ok(window) => Some(window),
        Err(error) => {
            ignore(Err::<(), _>(error), "open the main window");
            None
        }
    }
}

pub fn open_in_app(app: &AppHandle, path: Option<String>) {
    hide_panel(app);
    let Some(window) = main_window(app) else {
        return;
    };
    ignore(window.unminimize(), "restore the main window");
    show(&window);
    if let Some(path) = path {
        ignore(
            window.emit_to(MAIN_LABEL, OPEN_IN_APP_EVENT, path),
            "open a page in the main window",
        );
    }
}

pub fn mark_nudge(app: &AppHandle, waiting: bool) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let bytes = if waiting { ICON_NUDGE } else { ICON };
    match Image::from_bytes(bytes) {
        Ok(image) => {
            ignore(tray.set_icon(Some(image)), "change the menu-bar icon");
            ignore(
                tray.set_icon_as_template(true),
                "keep the menu-bar icon a template",
            );
        }
        Err(error) => ignore(Err::<(), _>(error), "read the menu-bar icon"),
    }
}

pub fn reopen_main_window(app: &AppHandle) {
    if let Some(window) = main_window(app) {
        show(&window);
    }
}

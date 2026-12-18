use crate::check_in::{domain::NudgeKind, ports::Nudger};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tauri::window::{Effect, EffectState, EffectsBuilder};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const CARD_LABEL: &str = "check-in-card";
pub const OFFER_EVENT: &str = "check-in-card-offer";
const CARD_WIDTH: f64 = 360.0;
const CARD_HEIGHT: f64 = 200.0;
const CARD_MIN_HEIGHT: f64 = 48.0;
const CARD_MAX_HEIGHT: f64 = 560.0;
const CARD_RADIUS: f64 = 24.0;
const SCREEN_MARGIN: f64 = 16.0;
const MENU_BAR_GAP: f64 = 8.0;
const SLIDE_STEPS: u32 = 14;
const SLIDE_FRAME: Duration = Duration::from_millis(14);

static SLIDES: AtomicU64 = AtomicU64::new(0);

fn ignore<T, E: std::fmt::Display>(result: Result<T, E>, what: &str) {
    if let Err(error) = result {
        crate::diagnostics::log("check-in", format_args!("Could not {what}: {error}"));
    }
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(
        app,
        CARD_LABEL,
        WebviewUrl::App("index.html?window=check-in-card".into()),
    )
    .title("Eva")
    .inner_size(CARD_WIDTH, CARD_HEIGHT)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .effects(
        EffectsBuilder::new()
            .effect(Effect::Popover)
            .state(EffectState::Active)
            .radius(CARD_RADIUS)
            .build(),
    )
    .always_on_top(true)
    .visible_on_all_workspaces(true)
    .skip_taskbar(true)
    .accept_first_mouse(true)
    .focusable(false)
    .visible(false)
    .build()?;
    Ok(())
}

fn card(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(CARD_LABEL)
}

struct Spot {
    rest_x: f64,
    off_x: f64,
    y: f64,
}

fn spot(window: &WebviewWindow) -> Option<Spot> {
    let monitor = window.primary_monitor().ok().flatten()?;
    let scale = monitor.scale_factor();
    let work = monitor.work_area();
    let screen_right = f64::from(monitor.position().x) + f64::from(monitor.size().width);
    Some(Spot {
        rest_x: f64::from(work.position.x) + f64::from(work.size.width)
            - (SCREEN_MARGIN + CARD_WIDTH) * scale,
        off_x: screen_right,
        y: f64::from(work.position.y) + MENU_BAR_GAP * scale,
    })
}

fn slide(window: WebviewWindow, from_x: f64, to_x: f64, y: f64, hide_after: bool) {
    let generation = SLIDES.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        for step in 1..=SLIDE_STEPS {
            std::thread::sleep(SLIDE_FRAME);
            if SLIDES.load(Ordering::SeqCst) != generation {
                return;
            }
            let t = f64::from(step) / f64::from(SLIDE_STEPS);
            let eased = 1.0 - (1.0 - t).powi(3);
            ignore(
                window.set_position(PhysicalPosition::new(from_x + (to_x - from_x) * eased, y)),
                "move the check-in card",
            );
        }
        if hide_after {
            ignore(window.hide(), "hide the check-in card");
        }
    });
}

pub fn show_card(app: &AppHandle, kind: NudgeKind) {
    let Some(window) = card(app) else {
        return;
    };
    let Some(spot) = spot(&window) else {
        return;
    };
    ignore(
        window.set_focusable(false),
        "keep the check-in card unfocusable",
    );
    ignore(
        window.set_size(LogicalSize::new(CARD_WIDTH, CARD_HEIGHT)),
        "size the check-in card",
    );
    ignore(
        window.set_position(PhysicalPosition::new(spot.off_x, spot.y)),
        "place the check-in card",
    );
    ignore(window.show(), "show the check-in card");
    ignore(
        app.emit_to(CARD_LABEL, OFFER_EVENT, kind),
        "offer the check-in card",
    );
    slide(window, spot.off_x, spot.rest_x, spot.y, false);
}

pub fn dismiss_card(app: &AppHandle) {
    let Some(window) = card(app) else {
        return;
    };
    if !window.is_visible().unwrap_or(false) {
        return;
    }
    ignore(
        window.set_focusable(false),
        "keep the check-in card unfocusable",
    );
    let Some(spot) = spot(&window) else {
        ignore(window.hide(), "hide the check-in card");
        return;
    };
    let from = window
        .outer_position()
        .map_or(spot.rest_x, |position| f64::from(position.x));
    slide(window, from, spot.off_x, spot.y, true);
}

pub fn fit_card(app: &AppHandle, height: f64) {
    let Some(window) = card(app) else {
        return;
    };
    let top_left = window.outer_position();
    ignore(
        window.set_size(LogicalSize::new(
            CARD_WIDTH,
            height.clamp(CARD_MIN_HEIGHT, CARD_MAX_HEIGHT),
        )),
        "fit the check-in card to its content",
    );
    if let Ok(position) = top_left {
        ignore(
            window.set_position(position),
            "keep the check-in card under the menu bar",
        );
    }
}

pub fn take_keyboard(app: &AppHandle, wanted: bool) {
    let Some(window) = card(app) else {
        return;
    };
    ignore(
        window.set_focusable(wanted),
        "change whether the check-in card takes the keyboard",
    );
    if wanted {
        ignore(window.set_focus(), "focus the check-in card");
    }
}

pub struct CardWindowNudger {
    app: AppHandle,
}

impl CardWindowNudger {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl Nudger for CardWindowNudger {
    fn ask_permission(&self) {}

    fn ask_focus_access(&self) {
        super::signals::request_focus_access();
    }

    fn nudge(&self, kind: NudgeKind, _body: &str, _as_card: bool) {
        show_card(&self.app, kind);
    }

    fn withdraw(&self) {}
}

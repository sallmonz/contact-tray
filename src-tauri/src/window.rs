//! Show/hide/center logic for the single "main" window.

use crate::state::SharedState;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, WindowEvent};

const LABEL: &str = "main";
/// A tray click first blurs (and so hides) the window; a toggle arriving within
/// this long after a blur-hide must not immediately re-show it.
const BLUR_TOGGLE_GRACE: Duration = Duration::from_millis(300);

fn main_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

/// Center on the monitor under the cursor, falling back to the primary monitor.
fn center_on_cursor_monitor(app: &AppHandle, w: &WebviewWindow) {
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    let (Some(m), Ok(size)) = (monitor, w.outer_size()) else {
        let _ = w.center();
        return;
    };
    let (mp, ms) = (m.position(), m.size());
    let x = mp.x + (ms.width as i32 - size.width as i32) / 2;
    let y = mp.y + (ms.height as i32 - size.height as i32) / 2;
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

pub fn show_main(app: &AppHandle) {
    let Some(w) = main_window(app) else { return };
    center_on_cursor_monitor(app, &w);
    let _ = w.show();
    let _ = w.set_focus();
    // Frontend refocuses the search box on this; it must not re-query app state.
    let _ = app.emit("window-shown", ());
}

pub fn hide_main(app: &AppHandle) {
    if let Some(w) = main_window(app) {
        let _ = w.hide();
    }
}

pub fn toggle_main(app: &AppHandle) {
    let Some(w) = main_window(app) else { return };
    if w.is_visible().unwrap_or(false) {
        hide_main(app);
        return;
    }
    let recently_blurred = app
        .state::<SharedState>()
        .last_blur_hide
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_some_and(|t| t.elapsed() < BLUR_TOGGLE_GRACE);
    if !recently_blurred {
        show_main(app);
    }
}

/// Window event hook (installed in `lib.rs`): hide on blur unless a native
/// dialog (e.g. the folder picker) is open, since that steals focus.
pub fn on_window_event(window: &tauri::Window, event: &WindowEvent) {
    if window.label() != LABEL {
        return;
    }
    if let WindowEvent::Focused(false) = event {
        let state = window.app_handle().state::<SharedState>();
        if state.dialog_open.load(Ordering::SeqCst) {
            return;
        }
        *state
            .last_blur_hide
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        let _ = window.hide();
    }
}

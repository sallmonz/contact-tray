//! Global hotkey registration. The parse/switch logic is pure (behind the
//! `Backend` trait) so it can be unit-tested without a running app.

use crate::state::SharedState;
use std::str::FromStr;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// Minimal register/unregister surface of the OS hotkey manager.
pub trait Backend {
    fn register(&self, shortcut: Shortcut) -> Result<(), String>;
    fn unregister(&self, shortcut: Shortcut);
}

/// Parse a user-supplied accelerator such as `CmdOrCtrl+Shift+Space`.
pub fn parse(accelerator: &str) -> Result<Shortcut, String> {
    Shortcut::from_str(accelerator).map_err(|e| format!("invalid hotkey \"{accelerator}\": {e}"))
}

/// Move the registration from `current` to `target`. The new one is
/// registered BEFORE the old one is released, so on any failure `current` and
/// the OS registration are left exactly as they were. Returns the previous one.
fn move_to<B: Backend>(
    backend: &B,
    current: &mut Option<Shortcut>,
    target: Option<Shortcut>,
) -> Result<Option<Shortcut>, String> {
    if *current == target {
        return Ok(target);
    }
    if let Some(t) = target {
        backend.register(t)?;
    }
    let old = std::mem::replace(current, target);
    if let Some(o) = old {
        backend.unregister(o);
    }
    Ok(old)
}

/// `move_to` for a user-supplied accelerator string.
pub fn switch<B: Backend>(
    backend: &B,
    current: &mut Option<Shortcut>,
    accelerator: &str,
) -> Result<Option<Shortcut>, String> {
    move_to(backend, current, Some(parse(accelerator)?))
}

struct OsBackend<'a>(&'a AppHandle);

impl Backend for OsBackend<'_> {
    fn register(&self, shortcut: Shortcut) -> Result<(), String> {
        self.0
            .global_shortcut()
            .register(shortcut)
            .map_err(|e| e.to_string())
    }
    fn unregister(&self, shortcut: Shortcut) {
        // Nothing useful to do if releasing fails.
        let _ = self.0.global_shortcut().unregister(shortcut);
    }
}

/// Plugin handler (set in `lib.rs`): toggle the window on key press.
pub fn on_event(app: &AppHandle, event: tauri_plugin_global_shortcut::ShortcutEvent) {
    if event.state == ShortcutState::Pressed {
        crate::window::toggle_main(app);
    }
}

/// Register `accelerator` (replacing the current one only if it succeeds). On
/// failure emits `hotkey-error` with the message and returns it as `Err`.
pub fn register(app: &AppHandle, accelerator: &str) -> Result<(), String> {
    let state = app.state::<SharedState>();
    let result = {
        let mut current = state.hotkey.lock().unwrap_or_else(|e| e.into_inner());
        switch(&OsBackend(app), &mut current, accelerator)
    };
    match result {
        Ok(_) => {
            *state.hotkey_error.lock().unwrap_or_else(|e| e.into_inner()) = None;
            Ok(())
        }
        Err(msg) => {
            let _ = app.emit("hotkey-error", msg.clone());
            Err(msg)
        }
    }
}

/// The hotkey currently registered with the OS (None if none is).
pub fn current(app: &AppHandle) -> Option<Shortcut> {
    *app.state::<SharedState>()
        .hotkey
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Put the registration back to `previous` (rollback after a failed save).
pub fn restore(app: &AppHandle, previous: Option<Shortcut>) {
    let state = app.state::<SharedState>();
    let mut cur = state.hotkey.lock().unwrap_or_else(|e| e.into_inner());
    let _ = move_to(&OsBackend(app), &mut cur, previous);
}

/// Startup registration of the stored hotkey. The window's frontend may not be
/// listening yet, so a failure is also kept in state and surfaced once through
/// `get_app_state`'s `notice` ("hotkey_unavailable").
pub fn register_at_startup(app: &AppHandle, accelerator: &str) {
    if register(app, accelerator).is_err() {
        let state = app.state::<SharedState>();
        *state.hotkey_error.lock().unwrap_or_else(|e| e.into_inner()) =
            Some("hotkey_unavailable".to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Fake {
        taken: Vec<Shortcut>, // held by "another app"
        live: RefCell<Vec<Shortcut>>,
        log: RefCell<Vec<String>>,
    }
    impl Backend for Fake {
        fn register(&self, s: Shortcut) -> Result<(), String> {
            self.log.borrow_mut().push(format!("reg {}", s.id()));
            if self.taken.contains(&s) || self.live.borrow().contains(&s) {
                return Err("already registered".into());
            }
            self.live.borrow_mut().push(s);
            Ok(())
        }
        fn unregister(&self, s: Shortcut) {
            self.log.borrow_mut().push(format!("unreg {}", s.id()));
            self.live.borrow_mut().retain(|x| *x != s);
        }
    }

    #[test]
    fn parses_default_and_rejects_garbage() {
        assert!(parse("CmdOrCtrl+Shift+Space").is_ok());
        assert!(parse("").is_err());
        assert!(parse("Ctrl+Shift+").is_err());
        assert!(parse("ไม่ใช่ปุ่ม+Space").is_err());
        assert!(parse("Ctrl+Banana").is_err());
    }

    #[test]
    fn invalid_accelerator_keeps_current_registration() {
        let b = Fake::default();
        let mut cur = None;
        switch(&b, &mut cur, "Ctrl+Shift+Space").unwrap();
        let before = cur;
        assert!(switch(&b, &mut cur, "nonsense").is_err());
        assert_eq!(cur, before);
        assert_eq!(b.live.borrow().len(), 1);
    }

    #[test]
    fn conflict_keeps_previous_hotkey_registered() {
        let taken = parse("Ctrl+Alt+K").unwrap();
        let b = Fake {
            taken: vec![taken],
            ..Default::default()
        };
        let mut cur = None;
        switch(&b, &mut cur, "Ctrl+Shift+Space").unwrap();
        let old = cur.unwrap();
        assert!(switch(&b, &mut cur, "Ctrl+Alt+K").is_err());
        assert_eq!(cur, Some(old));
        assert_eq!(*b.live.borrow(), vec![old]);
    }

    #[test]
    fn success_registers_new_before_releasing_old() {
        let b = Fake::default();
        let mut cur = None;
        switch(&b, &mut cur, "Ctrl+Shift+Space").unwrap();
        let old = cur.unwrap();
        b.log.borrow_mut().clear();
        let prev = switch(&b, &mut cur, "Ctrl+Alt+K").unwrap();
        assert_eq!(prev, Some(old));
        let log = b.log.borrow();
        assert!(log[0].starts_with("reg") && log[1].starts_with("unreg"));
        assert_eq!(b.live.borrow().len(), 1);
        assert_eq!(cur, Some(parse("Ctrl+Alt+K").unwrap()));
    }

    #[test]
    fn same_accelerator_is_a_noop_and_none_current_retries() {
        let b = Fake::default();
        let mut cur = None;
        switch(&b, &mut cur, "Ctrl+Shift+Space").unwrap();
        b.log.borrow_mut().clear();
        switch(&b, &mut cur, "Ctrl+Shift+Space").unwrap();
        assert!(b.log.borrow().is_empty());
    }
}

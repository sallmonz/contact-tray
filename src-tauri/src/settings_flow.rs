//! Ordering and rollback rules for `save_settings`, kept free of Tauri types so
//! they can be unit-tested with a fake.

use contact_tray_core::config::AppConfig;

/// The side effects `save_settings` performs, in the order they are used.
pub trait Effects {
    /// Register `accelerator`; on failure the previous hotkey must stay active.
    fn set_hotkey(&mut self, accelerator: &str) -> Result<(), String>;
    /// Undo a successful `set_hotkey` (back to whatever was registered before).
    fn rollback_hotkey(&mut self);
    fn save_config(&mut self, cfg: &AppConfig) -> Result<(), String>;
    fn set_autostart(&mut self, on: bool) -> Result<(), String>;
}

pub struct Outcome {
    /// What the in-memory config must be afterwards.
    pub config: AppConfig,
    /// Stable error code for the frontend, if any step failed.
    pub error: Option<&'static str>,
}

/// Order: (1) hotkey (a failure only counts when it was changed), (2) persist config, (3) autostart. A failure at step N
/// undoes the earlier steps, so config, hotkey and OS autostart never disagree
/// with what the user is told. `new.data_dir` is forced to `old.data_dir`
/// (the folder is only changed through the dedicated commands).
pub fn apply<E: Effects>(e: &mut E, old: &AppConfig, new: AppConfig) -> Outcome {
    let mut new = new;
    new.data_dir = old.data_dir.clone();
    let fail = |error| Outcome {
        config: old.clone(),
        error: Some(error),
    };

    // An unchanged hotkey is re-registered (another app may have released
    // it), but if it is still taken that must not block the other settings:
    // the user did not ask for anything new there.
    let hotkey_changed = new.hotkey != old.hotkey;
    if e.set_hotkey(&new.hotkey).is_err() && hotkey_changed {
        return fail("hotkey_unavailable");
    }
    if e.save_config(&new).is_err() {
        e.rollback_hotkey();
        return fail("config_save_failed");
    }
    // Only touch the OS autostart entry when the setting actually changed.
    if new.autostart != old.autostart && e.set_autostart(new.autostart).is_err() {
        // Keep the stored value truthful: put the previous autostart back.
        let mut restored = new;
        restored.autostart = old.autostart;
        let _ = e.save_config(&restored);
        return Outcome {
            config: restored,
            error: Some("autostart_failed"),
        };
    }
    Outcome {
        config: new,
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[derive(Default)]
    struct Fake {
        log: Vec<String>,
        fail_hotkey: bool,
        fail_save: bool,
        fail_autostart: bool,
        saved: Vec<AppConfig>,
    }
    impl Effects for Fake {
        fn set_hotkey(&mut self, a: &str) -> Result<(), String> {
            self.log.push(format!("hotkey {a}"));
            if self.fail_hotkey {
                Err("conflict".into())
            } else {
                Ok(())
            }
        }
        fn rollback_hotkey(&mut self) {
            self.log.push("rollback_hotkey".into());
        }
        fn save_config(&mut self, c: &AppConfig) -> Result<(), String> {
            self.log.push(format!("save autostart={}", c.autostart));
            self.saved.push(c.clone());
            if self.fail_save && self.saved.len() == 1 {
                Err("disk".into())
            } else {
                Ok(())
            }
        }
        fn set_autostart(&mut self, on: bool) -> Result<(), String> {
            self.log.push(format!("autostart {on}"));
            if self.fail_autostart {
                Err("os".into())
            } else {
                Ok(())
            }
        }
    }

    fn old() -> AppConfig {
        AppConfig {
            data_dir: Some(PathBuf::from("/data")),
            ..AppConfig::default()
        }
    }
    fn new_cfg() -> AppConfig {
        AppConfig {
            data_dir: Some(PathBuf::from("/evil")),
            hotkey: "Ctrl+Alt+K".into(),
            autostart: true,
            ..AppConfig::default()
        }
    }

    #[test]
    fn happy_path_orders_hotkey_save_autostart_and_ignores_data_dir() {
        let mut f = Fake::default();
        let out = apply(&mut f, &old(), new_cfg());
        assert_eq!(out.error, None);
        assert_eq!(
            f.log,
            ["hotkey Ctrl+Alt+K", "save autostart=true", "autostart true"]
        );
        assert_eq!(out.config.data_dir, Some(PathBuf::from("/data")));
        assert_eq!(out.config.hotkey, "Ctrl+Alt+K");
        assert!(out.config.autostart);
    }

    #[test]
    fn hotkey_failure_stops_everything_and_keeps_old_config() {
        let mut f = Fake {
            fail_hotkey: true,
            ..Default::default()
        };
        let out = apply(&mut f, &old(), new_cfg());
        assert_eq!(out.error, Some("hotkey_unavailable"));
        assert_eq!(f.log, ["hotkey Ctrl+Alt+K"]);
        assert_eq!(out.config, old());
    }

    #[test]
    fn unchanged_hotkey_that_cannot_be_registered_does_not_block_other_settings() {
        let mut f = Fake {
            fail_hotkey: true,
            ..Default::default()
        };
        let mut n = new_cfg();
        n.hotkey = old().hotkey;
        n.language = Some("th".into());
        let out = apply(&mut f, &old(), n);
        assert_eq!(out.error, None);
        assert_eq!(out.config.language.as_deref(), Some("th"));
        assert!(out.config.autostart);
        assert_eq!(f.saved.last().unwrap().language.as_deref(), Some("th"));
        // The re-register was still attempted (the other app may have let go).
        assert_eq!(f.log[0], format!("hotkey {}", old().hotkey));
    }

    #[test]
    fn save_failure_rolls_back_hotkey_and_skips_autostart() {
        let mut f = Fake {
            fail_save: true,
            ..Default::default()
        };
        let out = apply(&mut f, &old(), new_cfg());
        assert_eq!(out.error, Some("config_save_failed"));
        assert_eq!(
            f.log,
            [
                "hotkey Ctrl+Alt+K",
                "save autostart=true",
                "rollback_hotkey"
            ]
        );
        assert_eq!(out.config, old());
    }

    #[test]
    fn autostart_failure_restores_previous_autostart_in_config() {
        let mut f = Fake {
            fail_autostart: true,
            ..Default::default()
        };
        let out = apply(&mut f, &old(), new_cfg());
        assert_eq!(out.error, Some("autostart_failed"));
        // Other settings were saved; only autostart is put back, on disk too.
        assert!(!f.saved.last().unwrap().autostart);
        assert!(!out.config.autostart);
        assert_eq!(out.config.hotkey, "Ctrl+Alt+K");
    }

    #[test]
    fn autostart_untouched_when_unchanged() {
        let mut f = Fake::default();
        let mut n = new_cfg();
        n.autostart = old().autostart;
        let out = apply(&mut f, &old(), n);
        assert_eq!(out.error, None);
        assert!(!f.log.iter().any(|l| l.starts_with("autostart ")));
    }
}

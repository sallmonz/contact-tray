mod commands;
mod hotkey;
mod settings_flow;
mod state;
mod tray;
mod window;

use contact_tray_core::config::{check_data_dir, load_config, AppConfig, DirCheck, DirChoice};
use state::SharedState;
use tauri::Manager;

/// Cheap startup check (no library open): is there a configured, usable folder?
fn data_dir_usable(config: &AppConfig) -> bool {
    config.data_dir.as_ref().is_some_and(|dir| {
        matches!(
            check_data_dir(dir, DirChoice::UseExisting),
            DirCheck::Ready | DirCheck::NoDataFile
        )
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be the first plugin: a second launch (Start menu, autostart plus
        // a manual start) hands over to the running app, which shows its
        // window, and then exits before creating a tray icon, hotkey or Library.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show_main(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| hotkey::on_event(app, event))
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            let config = load_config(&config_dir);
            let needs_setup = !data_dir_usable(&config);
            let hotkey = config.hotkey.clone();
            app.manage(SharedState::new(config_dir, config));

            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            tray::build(app.handle())?;
            hotkey::register_at_startup(app.handle(), &hotkey);
            // First run (or a missing data folder): show the setup screen now.
            // Otherwise stay hidden until the tray or hotkey is used.
            if needs_setup {
                window::show_main(app.handle());
            }
            Ok(())
        })
        .on_window_event(window::on_window_event)
        .invoke_handler(tauri::generate_handler![
            commands::get_app_state,
            commands::setup_data_dir,
            commands::search_contacts,
            commands::add_contact,
            commands::update_contact,
            commands::delete_contact,
            commands::save_settings,
            commands::change_data_dir,
            commands::hide_window,
            commands::set_dialog_open,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Contact Tray");
}

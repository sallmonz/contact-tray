mod commands;
mod state;

use contact_tray_core::config::load_config;
use state::SharedState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            let config = load_config(&config_dir);
            app.manage(SharedState::new(config_dir, config));
            // Task 7: tray icon, global hotkey registration, window show/hide.
            Ok(())
        })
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

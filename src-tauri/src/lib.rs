//! Application shell: windows, tray, notifications, scheduling and IPC around `nexus-stats-core`.

mod announcer;
#[expect(dead_code, reason = "used once platforms can be connected")]
mod browser;
mod commands;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "used once platforms can be connected")
)]
mod credentials;
#[cfg(desktop)]
mod desktop;
mod language;
mod no_connections;
mod notifications;
mod state;
mod sync;
mod videos;

use tauri::Manager;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = with_platform_plugins(tauri::Builder::default())
        .plugin(logging())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(commands::handler())
        .setup(|app| {
            let state = tauri::async_runtime::block_on(AppState::open(app.handle()));
            #[cfg(desktop)]
            desktop::setup(app, &state);
            if let Ok(services) = state.services() {
                services.sync.start_scheduler();
                services.videos.start_scheduler();
            }
            app.manage(state);
            Ok(())
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|app, event| on_run_event(app, &event)),
        Err(error) => log::error!("the application could not start: {error}"),
    }
}

#[cfg(target_os = "macos")]
use desktop::on_run_event;

#[cfg(not(target_os = "macos"))]
const fn on_run_event(_app: &tauri::AppHandle, _event: &tauri::RunEvent) {}

#[cfg(desktop)]
fn with_platform_plugins(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    desktop::plugins(builder).on_window_event(desktop::on_window_event)
}

#[cfg(mobile)]
fn with_platform_plugins(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder
}

fn logging() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    const MAX_LOG_BYTES: u128 = 1024 * 1024;

    tauri_plugin_log::Builder::new()
        .level(log::LevelFilter::Info)
        .max_file_size(MAX_LOG_BYTES)
        .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepOne)
        .build()
}

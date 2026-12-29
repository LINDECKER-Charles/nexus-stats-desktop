//! Application shell: windows, tray, notifications, scheduling and IPC around `nexus-stats-core`.

#[cfg(desktop)]
mod agent;
mod announcer;
#[cfg(any(target_os = "linux", all(desktop, test)))]
mod badges;
mod browser;
mod cloud;
mod commands;
#[cfg(not(target_os = "android"))]
mod credentials;
#[cfg(target_os = "android")]
#[path = "android/credentials.rs"]
mod credentials;
#[cfg(desktop)]
mod desktop;
mod language;
mod notifications;
mod state;
mod sync;
mod videos;
#[cfg(desktop)]
mod watch;

#[cfg(desktop)]
use std::sync::Arc;

use tauri::Manager;

use state::AppState;

/// Opens the application, or serves an agent when the command line asks for it.
#[cfg(desktop)]
pub fn start() -> std::process::ExitCode {
    use std::process::ExitCode;

    if !std::env::args().any(|argument| argument == agent::ARGUMENT) {
        run();
        return ExitCode::SUCCESS;
    }
    let context = context();
    let version = context.package_info().version.to_string();
    match agent::serve(&context.config().identifier, &version) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("the agent could not be served: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Expanded once: it embeds the whole interface.
fn context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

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
                #[cfg(any(target_os = "linux", all(desktop, test)))]
                badges::setup(app.handle(), Arc::clone(&services.profiles));
                services.sync.start_scheduler();
                services.videos.start_scheduler(services.cloud.clone());
                #[cfg(desktop)]
                watch::start(
                    Arc::clone(&services.profiles),
                    Arc::clone(&services.announcer),
                    services.videos.clone(),
                );
            }
            app.manage(state);
            Ok(())
        })
        .build(context());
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
    #[cfg(target_os = "android")]
    let builder = builder.plugin(credentials::plugin());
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

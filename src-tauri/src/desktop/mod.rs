//! Everything that only makes sense on a computer: tray, window lifecycle, start with the system.

mod tray;

use nexus_stats_core::domain::Settings;
use tauri::{AppHandle, Manager, Window, WindowEvent, Wry};
use tauri_plugin_autostart::ManagerExt;

use crate::language::Language;
use crate::state::AppState;

const MAIN_WINDOW: &str = "main";
/// Passed by the operating system when it launches the app at startup.
const START_HIDDEN: &str = "--hidden";

pub fn plugins(builder: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    builder
        // Must come first: a second launch only brings the running window back.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_main_window(app);
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg(START_HIDDEN)
                .build(),
        )
}

pub fn setup(app: &tauri::App, state: &AppState) {
    let preference = state
        .services()
        .map(|services| services.profiles.settings())
        .unwrap_or_default()
        .language;
    if let Err(error) = tray::create(app.handle(), Language::resolve(preference)) {
        log::warn!("the system tray is unavailable: {error}");
    }
    let start_hidden = std::env::args().any(|argument| argument == START_HIDDEN);
    if !(start_hidden && tray::is_visible(app.handle())) {
        show_main_window(app.handle());
    }
}

/// Closing hides the window only when the tray offers a way back to it.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let app = window.app_handle();
    let close_to_tray = app
        .try_state::<AppState>()
        .and_then(|state| Some(state.services().ok()?.profiles.settings().close_to_tray))
        .unwrap_or(false);
    if close_to_tray && tray::is_visible(app) {
        api.prevent_close();
        if let Err(error) = window.hide() {
            log::warn!("could not hide the window: {error}");
        }
    }
}

pub fn apply_settings(app: &AppHandle, previous: &Settings, current: &Settings) {
    if previous.language != current.language {
        tray::translate(app, Language::resolve(current.language));
    }
}

pub fn set_launch_at_startup(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let autostart = app.autolaunch();
    let change = || {
        if enabled {
            autostart.enable()
        } else if autostart.is_enabled()? {
            autostart.disable()
        } else {
            // Already removed by hand: disabling again would fail.
            Ok(())
        }
    };
    change().map_err(|error| format!("could not change the start with the system: {error}"))
}

/// macOS keeps the app running without a window: a click on its Dock icon must bring it back.
#[cfg(target_os = "macos")]
pub fn on_run_event(app: &AppHandle, event: &tauri::RunEvent) {
    if matches!(event, tauri::RunEvent::Reopen { .. }) {
        show_main_window(app);
    }
}

fn show_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    let outcome = window
        .show()
        .and_then(|()| window.unminimize())
        .and_then(|()| window.set_focus());
    if let Err(error) = outcome {
        log::warn!("could not show the window: {error}");
    }
}

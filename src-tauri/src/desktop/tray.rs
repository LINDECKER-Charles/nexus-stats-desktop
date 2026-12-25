use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use super::show_main_window;
use crate::language::Language;
use crate::state::AppState;

const TRAY: &str = "main";
const OPEN: &str = "open";
const SYNC: &str = "sync";
const QUIT: &str = "quit";

pub fn create(app: &AppHandle, language: Language) -> tauri::Result<()> {
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip(&app.package_info().name)
        .menu(&menu(app, language)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| run_menu_item(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app).map(drop)
}

pub fn is_visible(app: &AppHandle) -> bool {
    app.tray_by_id(TRAY).is_some() && has_host()
}

#[cfg(not(target_os = "linux"))]
const fn has_host() -> bool {
    true
}

/// Some Linux desktops, GNOME among them, have no place for tray icons: creating one succeeds, but
/// nothing shows up.
#[cfg(target_os = "linux")]
fn has_host() -> bool {
    let is_registered = async || -> zbus::Result<bool> {
        let session = zbus::Connection::session().await?;
        let bus = zbus::fdo::DBusProxy::new(&session).await?;
        let watcher = "org.kde.StatusNotifierWatcher".try_into()?;
        Ok(bus.name_has_owner(watcher).await?)
    };
    tauri::async_runtime::block_on(is_registered()).unwrap_or_else(|error| {
        log::warn!("could not tell whether the desktop shows tray icons: {error}");
        false
    })
}

pub fn translate(app: &AppHandle, language: Language) {
    let Some(tray) = app.tray_by_id(TRAY) else {
        return;
    };
    let outcome = menu(app, language).and_then(|menu| tray.set_menu(Some(menu)));
    if let Err(error) = outcome {
        log::warn!("could not translate the tray menu: {error}");
    }
}

fn menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, en: &str, fr: &str| {
        MenuItem::with_id(app, id, language.pick(en, fr), true, None::<&str>)
    };
    Menu::with_items(
        app,
        &[
            &item(OPEN, "Open", "Ouvrir")?,
            &item(SYNC, "Refresh now", "Actualiser maintenant")?,
            &PredefinedMenuItem::separator(app)?,
            &item(QUIT, "Quit", "Quitter")?,
        ],
    )
}

fn run_menu_item(app: &AppHandle, id: &str) {
    match id {
        OPEN => show_main_window(app),
        SYNC => refresh(app),
        QUIT => app.exit(0),
        _ => {}
    }
}

fn refresh(app: &AppHandle) {
    let coordinator = app
        .try_state::<AppState>()
        .and_then(|state| Some(state.services().ok()?.sync.clone()));
    if let Some(coordinator) = coordinator {
        tauri::async_runtime::spawn(async move {
            // The outcome is already logged and published by `run`.
            let _ = coordinator.run().await;
        });
    }
}

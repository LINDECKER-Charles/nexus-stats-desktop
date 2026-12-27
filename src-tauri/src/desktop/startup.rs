//! Start with the system.

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

/// A test version never starts by itself, next to the installed one.
const TEST_SUFFIX: &str = ".test";

pub fn is_test_version(app: &AppHandle) -> bool {
    app.config().identifier.ends_with(TEST_SUFFIX)
}

pub fn set(app: &AppHandle, enabled: bool) -> Result<(), String> {
    if is_test_version(app) {
        return Ok(());
    }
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

/// Unless told otherwise, the Windows installer first uninstalls the former version, which removes
/// the entry. The setting would then lie, and the days without a start would not be counted.
#[cfg(windows)]
pub fn restore(app: &AppHandle, wanted: bool) {
    let restore = || -> Result<bool, String> {
        let enabled = app.autolaunch().is_enabled().map_err(|e| e.to_string())?;
        let missing = wanted
            && !enabled
            && !is_test_version(app)
            && !windows::is_refused(&app.package_info().name)?;
        if missing {
            set(app, true)?;
        }
        Ok(missing)
    };
    match restore() {
        Ok(true) => log::info!("the start with the system was missing and is back"),
        Ok(false) => {}
        Err(error) => log::warn!("could not check the start with the system: {error}"),
    }
}

#[cfg(windows)]
mod windows {
    use windows_registry::CURRENT_USER;

    /// Where the task manager keeps the choices of the user, apart from the entries themselves.
    const CHOICES: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    const NOT_FOUND: i32 = 0x8007_0002_u32.cast_signed();

    /// Whether the user turned the entry off in the task manager, which has the last word.
    pub fn is_refused(entry: &str) -> Result<bool, String> {
        match CURRENT_USER
            .open(CHOICES)
            .and_then(|key| key.get_value(entry))
        {
            Ok(choice) => Ok(is_off(&choice)),
            Err(error) if error.code().0 == NOT_FOUND => Ok(false),
            Err(error) => Err(error.to_string()),
        }
    }

    /// The first byte is even when the entry is on, odd when it is off.
    fn is_off(choice: &[u8]) -> bool {
        choice.first().is_some_and(|state| state % 2 == 1)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn reads_the_choice_made_in_the_task_manager() {
            assert!(!is_off(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
            assert!(is_off(&[
                3, 0, 0, 0, 0x5a, 0x1c, 0x44, 0x9e, 0x0b, 0x77, 0xdc, 1
            ]));
            assert!(!is_off(&[]));
        }

        #[test]
        fn an_entry_without_a_choice_is_not_refused() {
            assert_eq!(
                is_refused("no such entry of Nexus Stats Desktop"),
                Ok(false)
            );
        }
    }
}

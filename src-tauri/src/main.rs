#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(mobile)]
fn main() {}

#[cfg(desktop)]
use std::process::ExitCode;

#[cfg(desktop)]
fn main() -> ExitCode {
    nexus_stats_desktop_lib::start()
}

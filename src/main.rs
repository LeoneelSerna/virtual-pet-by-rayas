#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod activity;
mod alpha_fix;
mod prompt;
mod seasonal;
mod ui_model;
mod update;
#[cfg(target_os = "windows")]
mod win;

fn main() {
    #[cfg(target_os = "windows")]
    win::run();
    #[cfg(not(target_os = "windows"))]
    eprintln!("Virtual Pet - By Rayas es un programa para Windows.");
}

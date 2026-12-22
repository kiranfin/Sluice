//! Entry point of the Sluice app.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    sluice_app::app::run();
}

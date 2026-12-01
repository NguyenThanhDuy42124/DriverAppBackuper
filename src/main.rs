#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(exit_code) = fast_restore_lib::elevation::maybe_execute_elevated_cli(&args) {
        std::process::exit(exit_code);
    }
    let code = fast_restore_lib::ui_win32::run_native_ui();
    std::process::exit(code);
}

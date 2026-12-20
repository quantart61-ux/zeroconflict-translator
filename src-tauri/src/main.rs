// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Started by the app itself as the direct-typing helper (opt-in, see
    // platform/direct_typing.rs): run only the native helper, no Tauri.
    #[cfg(windows)]
    if std::env::args().any(|a| a == win_input::HELPER_FLAG) {
        let parent = win_input::parent_from_args(std::env::args());
        let pipe = win_input::pipe_from_args(std::env::args());
        std::process::exit(win_input::run(win_input::Options { parent, verbose: false, pipe, vni: std::env::args().any(|a| a == win_input::VNI_FLAG) }));
    }
    zc_translator::run();
}
fn main() {
    // Declaring the app commands generates one `allow-<command>` permission per
    // command; nothing is callable from a window unless a capability grants it.
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
            "toast_idle",
            "toast_layout",
            "region_pick",
            "region_cancel",
            "region_state",
            "region_ready",
            "open_region_picker",
            "ocr_languages",
            "quick_input_state",
            "quick_input_submit",
            "quick_input_fast",
            "quick_input_refine",
            "quick_input_finish",
            "quick_input_cancel",
            "quick_input_recall",
            "quick_input_set_target",
            "get_settings_view",
            "save_settings",
            "check_hotkey",
            "set_api_key",
            "clear_api_key",
            "test_provider",
            "preview_toast",
            "accept_disclaimer",
            "set_paused",
            "clear_ram_data",
            "open_key_page",
            "copy_diagnostics",
        ])),
    )
    .expect("failed to run tauri-build");
}

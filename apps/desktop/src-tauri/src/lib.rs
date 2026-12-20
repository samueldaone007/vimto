// Vimto Tauri shell.
// Phase 0 keeps this minimal: the React frontend talks to the Vimto backend
// exclusively over HTTP/WS, so no custom Tauri commands are registered yet.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running Vimto");
}

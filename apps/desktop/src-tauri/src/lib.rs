// Vimto Tauri shell.
// The React frontend talks to the Vimto backend exclusively over HTTP/WS. The
// only native surface is OS secure storage for the refresh token
// (`secure_store`); the access token never leaves webview memory.

mod secure_store;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            secure_store::store_refresh_token,
            secure_store::load_refresh_token,
            secure_store::clear_refresh_token
        ])
        .run(tauri::generate_context!())
        .expect("error while running Vimto");
}

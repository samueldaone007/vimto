//! OS secure storage for the long-lived refresh token.
//!
//! Security boundary:
//! - The short-lived **access token** stays in webview memory only.
//! - The opaque **refresh token** is stored in the platform credential store via
//!   the `keyring` crate: Windows Credential Manager (`windows-native`), macOS/iOS
//!   Keychain (`apple-native`), or Secret Service over DBus (`sync-secret-service`).
//! - Nothing is written to localStorage/sessionStorage, the file system, or logs.
//!
//! Entry identity: service `com.vimto.desktop`, user `vimto-refresh-token`.
//! The commands are idempotent: clearing a missing entry is `Ok(())` and loading a
//! missing entry is `Ok(None)`.

use keyring::Entry;

const KEYRING_SERVICE: &str = "com.vimto.desktop";
const KEYRING_USER: &str = "vimto-refresh-token";

fn entry() -> Result<Entry, String> {
    Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|err| format!("secure storage unavailable: {err}"))
}

fn store_blocking(token: String) -> Result<(), String> {
    entry()?
        .set_password(&token)
        .map_err(|err| format!("could not save session: {err}"))
}

fn load_blocking() -> Result<Option<String>, String> {
    match entry()?.get_password() {
        Ok(token) => Ok(Some(token)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(err) => Err(format!("could not read saved session: {err}")),
    }
}

fn clear_blocking() -> Result<(), String> {
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(format!("could not clear saved session: {err}")),
    }
}

/// Persist (or rotate) the refresh token in OS secure storage.
#[tauri::command]
pub async fn store_refresh_token(token: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || store_blocking(token))
        .await
        .map_err(|err| format!("secure storage task failed: {err}"))?
}

/// Load the saved refresh token, or `null` when none is stored.
#[tauri::command]
pub async fn load_refresh_token() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(load_blocking)
        .await
        .map_err(|err| format!("secure storage task failed: {err}"))?
}

/// Remove the saved refresh token. Succeeds when no entry exists.
#[tauri::command]
pub async fn clear_refresh_token() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(clear_blocking)
        .await
        .map_err(|err| format!("secure storage task failed: {err}"))?
}

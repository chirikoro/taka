use std::time::Duration;

use crate::platform::current_platform;

#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum TakaError {
    #[error("platform services not installed")]
    PlatformNotInstalled,
    #[error("operation failed: {0}")]
    Other(String),
}

/// Synchronous example: returns a localized greeting. Falls back to English if
/// the platform layer hasn't been installed yet, so it's safe to call from
/// unit tests on desktop.
#[uniffi::export]
pub fn greet(name: String) -> String {
    let lang = current_platform()
        .and_then(|p| p.preferred_language().ok())
        .unwrap_or_else(|| "en".to_string());

    match lang.as_str() {
        "ja" => format!("こんにちは、{name} さん！"),
        "fr" => format!("Bonjour, {name} !"),
        _ => format!("Hello, {name}!"),
    }
}

/// Async example: simulates a network/IO call. Demonstrates that async Rust
/// functions surface as suspending fns in Kotlin and `async` in Swift.
#[uniffi::export(async_runtime = "tokio")]
pub async fn fetch_message(delay_ms: u64) -> Result<String, TakaError> {
    tokio::time::sleep(Duration::from_millis(delay_ms)).await;

    let device = current_platform()
        .and_then(|p| p.device_info().ok())
        .map(|d| format!("{} ({})", d.model, d.os_version))
        .unwrap_or_else(|| "unknown device".to_string());

    Ok(format!("Hello from Taka! Running on {device}."))
}

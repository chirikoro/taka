//! Hello sample. Exposes a single `run()` entry point used by every platform.
//! Per-platform bootstrap (Android `android_main`, iOS `taka_ios_main`,
//! desktop `main`) is at the bottom of this file behind `cfg` guards.

use std::sync::Arc;

use taka_core::{install_platform, DeviceInfo, PlatformServices, TakaError};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
struct DesktopServices;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl PlatformServices for DesktopServices {
    fn device_info(&self) -> Result<DeviceInfo, TakaError> {
        Ok(DeviceInfo {
            model: "desktop".into(),
            os_version: std::env::consts::OS.into(),
        })
    }
    fn preferred_language(&self) -> Result<String, TakaError> {
        Ok(std::env::var("LANG")
            .ok()
            .and_then(|l| l.split('_').next().map(str::to_string))
            .unwrap_or_else(|| "en".into()))
    }
    fn log(&self, message: String) {
        eprintln!("[taka] {message}");
    }
}

/// Single cross-platform entry point. Platform shells call this after they've
/// installed their own `PlatformServices` implementation; on desktop we
/// install one ourselves first.
pub fn run() -> Result<(), slint::PlatformError> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    install_platform(Arc::new(DesktopServices));

    taka_ui::run()
}

// ---- Android entry point -------------------------------------------------
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    slint::android::init(app).expect("slint android init failed");
    // Kotlin's TakaApplication has already called installPlatform via JNA.
    if let Err(e) = run() {
        log::error!("taka run failed: {e}");
    }
}

// ---- iOS entry point -----------------------------------------------------
#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn taka_ios_main() {
    // Swift's TakaApp has already called install_platform() via the UniFFI
    // bindings before invoking this entry.
    let _ = run();
}

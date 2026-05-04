use std::sync::Arc;

use once_cell::sync::OnceCell;

use crate::api::TakaError;

/// Information about the host device. Returned to Rust by the platform layer.
#[derive(Debug, Clone, uniffi::Record)]
pub struct DeviceInfo {
    pub model: String,
    pub os_version: String,
}

/// Services that only the host platform can implement. Kotlin (Android) and
/// Swift (iOS) implement this trait; Rust calls into it.
///
/// UniFFI generates the appropriate callback interface in each language so the
/// Rust side never needs to know which platform is active.
#[uniffi::export(with_foreign)]
pub trait PlatformServices: Send + Sync {
    fn device_info(&self) -> Result<DeviceInfo, TakaError>;
    fn preferred_language(&self) -> Result<String, TakaError>;
    fn log(&self, message: String);
}

static PLATFORM: OnceCell<Arc<dyn PlatformServices>> = OnceCell::new();

/// Called once at startup by the Android/iOS shell to register their
/// implementation. Subsequent calls are no-ops; this matches typical mobile
/// lifecycles where the shell is created exactly once.
#[uniffi::export]
pub fn install_platform(services: Arc<dyn PlatformServices>) {
    let _ = PLATFORM.set(services);
}

pub(crate) fn current_platform() -> Option<Arc<dyn PlatformServices>> {
    PLATFORM.get().cloned()
}

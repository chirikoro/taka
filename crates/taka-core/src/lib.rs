//! Taka core: cross-platform business logic with a UniFFI-generated bridge to
//! Kotlin (Android) and Swift (iOS). UI is rendered from Rust; this crate only
//! exposes pure logic and platform-service hooks (callback interfaces).

mod api;
mod platform;
mod runtime;

pub use api::{greet, fetch_message, TakaError};
pub use platform::{install_platform, PlatformServices, DeviceInfo};
pub use runtime::{run_async, with_runtime};

uniffi::setup_scaffolding!();

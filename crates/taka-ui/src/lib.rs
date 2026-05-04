//! Taka UI runtime.
//!
//! Authors define their app once using Slint; this crate wires the UI to
//! `taka-core` so that user code never needs to switch on platform.

use std::rc::Rc;

use taka_core::{fetch_message, greet, run_async};

slint::include_modules!();

/// Build the root window with all callbacks wired to `taka-core`. Splitting
/// "build" from "run" lets the platform shells (Android NativeActivity, iOS
/// UIApplicationMain) reuse the construction step while owning the event loop.
pub fn build_app() -> Result<AppWindow, slint::PlatformError> {
    let app = AppWindow::new()?;

    let weak = app.as_weak();
    app.on_request_greeting(move |name| {
        if let Some(app) = weak.upgrade() {
            app.set_message(greet(name.into()).into());
        }
    });

    let weak = app.as_weak();
    app.on_request_async_message(move || {
        let weak = weak.clone();
        // Drive the async core fn; once it resolves, marshal back to the UI
        // thread via Slint's invoke_from_event_loop.
        std::thread::spawn(move || {
            let result = run_async(fetch_message(250));
            slint::invoke_from_event_loop(move || {
                if let Some(app) = weak.upgrade() {
                    let text = match result {
                        Ok(s) => s,
                        Err(e) => format!("error: {e}"),
                    };
                    app.set_message(text.into());
                }
            })
            .ok();
        });
    });

    Ok(app)
}

/// Standard desktop entry point. Mobile shells build the app and drive the
/// event loop themselves (see `platforms/android` and `platforms/ios`).
pub fn run() -> Result<(), slint::PlatformError> {
    let app = build_app()?;
    app.run()
}

/// Re-export so platform shells can hold strong references when needed.
pub fn into_strong(app: AppWindow) -> Rc<AppWindow> {
    Rc::new(app)
}

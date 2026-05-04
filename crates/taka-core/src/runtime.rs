use std::future::Future;

use once_cell::sync::Lazy;
use tokio::runtime::{Builder, Runtime};

static RUNTIME: Lazy<Runtime> = Lazy::new(|| {
    Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("taka-async")
        .enable_all()
        .build()
        .expect("failed to start tokio runtime")
});

/// Block on a future using the shared runtime. Useful from non-async UI
/// callbacks and from FFI entry points that aren't marked async.
pub fn run_async<F: Future>(future: F) -> F::Output {
    RUNTIME.block_on(future)
}

pub fn with_runtime<R>(f: impl FnOnce(&Runtime) -> R) -> R {
    f(&RUNTIME)
}

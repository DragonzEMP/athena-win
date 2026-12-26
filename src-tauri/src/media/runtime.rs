use std::future::Future;
use std::sync::OnceLock;

use tokio::runtime::Handle;
use tokio::task::JoinHandle;

static ATHENA_MEDIA: OnceLock<Handle> = OnceLock::new();

/// Must be called once from `setup` before `MediaHub::start`.
pub fn init(handle: Handle) {
    let _ = ATHENA_MEDIA.set(handle);
}

/// Spawn on the `athena-media` Tokio runtime (safe from any thread).
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    ATHENA_MEDIA
        .get()
        .expect("athena-media runtime not initialized")
        .spawn(future)
}
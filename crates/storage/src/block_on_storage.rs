use std::future::Future;
use std::panic;
use std::sync::OnceLock;
use std::sync::mpsc;

use tokio::runtime::{Builder, Runtime};

/// Runs `future` on the storage runtime and waits for its output, from any synchronous code: a
/// plain thread, a `spawn_blocking` thread, a Tauri command, or a task already running on an
/// async runtime.
///
/// The modules' ports are synchronous, `sqlx` is async: this is the bridge their `Sqlite*`
/// adapters use. The future is spawned on a runtime owned by this crate that lives as long as
/// the process, because `sqlx` spawns a task on the current runtime to hand each connection back
/// to the pool (on a runtime that ends with the call, connections would leak). The caller waits
/// on a reply channel, so no thread is started per call and it works inside any runtime. Calls
/// are short (local SQLite) and only block their caller. A panic in `future` panics the caller.
///
/// Not to be confused with `shared::run_blocking`, the other direction: an async Tauri command
/// running a synchronous handler on the blocking pool.
///
/// Never call it from a future already running on the storage runtime: it would wait on itself.
pub fn block_on_storage<F>(future: F) -> F::Output
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let (reply, outcome) = mpsc::sync_channel(1);
    let task = bridge().spawn(future);
    bridge().spawn(async move {
        // The caller is waiting on `outcome`: it cannot be gone.
        reply.send(task.await).ok();
    });
    match outcome.recv() {
        Ok(Ok(output)) => output,
        Ok(Err(failure)) => match failure.try_into_panic() {
            Ok(payload) => panic::resume_unwind(payload),
            Err(failure) => runtime_gone(&failure),
        },
        Err(failure) => runtime_gone(&failure),
    }
}

/// The storage runtime is never shut down, so its tasks are neither cancelled nor dropped.
#[expect(
    clippy::panic,
    reason = "unreachable: the storage runtime lives as long as the process"
)]
fn runtime_gone(failure: &dyn std::fmt::Display) -> ! {
    panic!("the storage runtime dropped a query: {failure}")
}

/// The runtime every storage future runs on (one worker, named `storage-bridge`).
#[expect(
    clippy::expect_used,
    reason = "without a runtime nothing can be persisted: there is no state to keep"
)]
pub(crate) fn bridge() -> &'static Runtime {
    static BRIDGE: OnceLock<Runtime> = OnceLock::new();
    BRIDGE.get_or_init(|| {
        Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("storage-bridge")
            .enable_all()
            .build()
            .expect("the storage runtime must start")
    })
}

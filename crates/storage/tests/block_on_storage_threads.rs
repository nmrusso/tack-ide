//! `block_on_storage` starts no thread per call. Alone in its binary: it counts the threads of
//! the whole process, which other tests running alongside would change.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use storage::block_on_storage;

/// The threads of this process right now (Linux).
fn thread_count() -> usize {
    std::fs::read_dir("/proc/self/task")
        .expect("/proc/self/task")
        .count()
}

fn test_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts threads in /proc, Linux only"
)]
#[test]
fn a_thousand_calls_do_not_grow_the_thread_count() {
    let runtime = test_runtime();
    // One blocking thread does the warm-up, the counting and the calls: a second `spawn_blocking`
    // could find the first thread not yet idle and start another one (the test runtime's pool
    // growing, not storage).
    let (before, peak, after) = runtime.block_on(async {
        tokio::task::spawn_blocking(|| {
            // Warm up: the storage runtime exists from here on. (No pool: its connections are
            // bounded by its size, not by calls.)
            for _ in 0..10 {
                block_on_storage(async {});
            }
            let before = thread_count();
            let peak = (0..1_000)
                .map(|_| block_on_storage(async { thread_count() }))
                .max()
                .unwrap_or_default();
            (before, peak, thread_count())
        })
        .await
        .expect("blocking task")
    });

    assert!(
        peak <= before && after <= before,
        "threads before: {before}, peak while waiting: {peak}, after: {after}"
    );
}

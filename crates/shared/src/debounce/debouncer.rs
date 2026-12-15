use std::io;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use crate::debounce::debounce_input::{DebounceInput, DebounceMessage};
use crate::debounce::debounce_windows::DebounceWindows;
use crate::sync::mutex_ext::MutexExt;

/// Coalesces items arriving in bursts into batches, emitted on a named thread of its own.
///
/// A batch starts with the first item after the previous one and is emitted (`on_batch`, in
/// arrival order) once the input has been quiet for `windows.quiet`, or `windows.max_delay` after
/// that first item even if items keep coming. Runs until stopped or dropped; a batch still
/// gathering then is dropped. The windows are given by the caller, so tests use short ones.
#[derive(Debug)]
pub struct Debouncer<T> {
    name: String,
    input: DebounceInput<T>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl<T: Send + 'static> Debouncer<T> {
    /// Starts the thread named `name`.
    ///
    /// # Errors
    ///
    /// The OS error when the thread cannot be started.
    pub fn start<F>(name: &str, windows: DebounceWindows, on_batch: F) -> io::Result<Self>
    where
        F: FnMut(Vec<T>) + Send + 'static,
    {
        let (sender, messages) = mpsc::channel();
        let thread = thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || run(&messages, windows, on_batch))?;
        Ok(Self {
            name: name.to_owned(),
            input: DebounceInput::new(sender),
            thread: Mutex::new(Some(thread)),
        })
    }
}

impl<T> Debouncer<T> {
    /// A new sending end for the producer of the items.
    pub fn input(&self) -> DebounceInput<T> {
        self.input.clone()
    }

    /// Ends the thread, dropping a batch still gathering, and waits for it (and an `on_batch`
    /// under way). Idempotent; inputs still held elsewhere then refuse items. Called from
    /// `on_batch` itself it does not wait: the thread ends when that call returns.
    pub fn stop(&self) {
        self.input.stop();
        let Some(thread) = self.thread.lock_unpoisoned().take() else {
            return;
        };
        if thread.thread().id() == thread::current().id() {
            return;
        }
        if thread.join().is_err() {
            tracing::error!(debouncer = %self.name, "debouncer ended by a panic");
        }
    }
}

impl<T> Drop for Debouncer<T> {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The thread: one batch per burst, until stopped.
fn run<T>(
    messages: &Receiver<DebounceMessage<T>>,
    windows: DebounceWindows,
    mut on_batch: impl FnMut(Vec<T>),
) {
    while let Ok(DebounceMessage::Item(first)) = messages.recv() {
        let mut batch = vec![first];
        // A `max_delay` too large for the clock is no limit at all.
        let deadline = Instant::now().checked_add(windows.max_delay);
        loop {
            let wait = deadline.map_or(windows.quiet, |deadline| {
                windows
                    .quiet
                    .min(deadline.saturating_duration_since(Instant::now()))
            });
            if wait.is_zero() {
                break;
            }
            match messages.recv_timeout(wait) {
                Ok(DebounceMessage::Item(item)) => batch.push(item),
                Ok(DebounceMessage::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => break,
            }
        }
        on_batch(batch);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, mpsc};
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::debounce::debounce_windows::DebounceWindows;

    const PATIENCE: Duration = Duration::from_secs(5);

    fn windows(quiet_ms: u64, max_delay_ms: u64) -> DebounceWindows {
        DebounceWindows::new(
            Duration::from_millis(quiet_ms),
            Duration::from_millis(max_delay_ms),
        )
    }

    fn recording(name: &str, windows: DebounceWindows) -> (Debouncer<u32>, Receiver<Vec<u32>>) {
        let (emitted, batches) = mpsc::channel();
        let debouncer = Debouncer::start(name, windows, move |batch| {
            emitted.send(batch).ok();
        })
        .unwrap();
        (debouncer, batches)
    }

    /// Sets its flag when the debouncer's closure (which owns it) is dropped: the thread ended.
    struct EndsWithTheThread(Arc<AtomicBool>);

    impl Drop for EndsWithTheThread {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    #[test]
    fn a_burst_is_one_batch_in_order() {
        let (debouncer, batches) = recording("test-burst", windows(50, 5_000));
        let input = debouncer.input();
        for item in [1, 2, 3] {
            assert!(input.send(item));
        }

        assert_eq!(batches.recv_timeout(PATIENCE).unwrap(), [1, 2, 3]);
        assert!(batches.recv_timeout(Duration::from_millis(150)).is_err());
    }

    #[test]
    fn bursts_apart_are_separate_batches() {
        let (debouncer, batches) = recording("test-bursts", windows(20, 5_000));
        let input = debouncer.input();

        input.send(1);
        assert_eq!(batches.recv_timeout(PATIENCE).unwrap(), [1]);
        input.send(2);
        assert_eq!(batches.recv_timeout(PATIENCE).unwrap(), [2]);
    }

    #[test]
    fn a_continuous_stream_still_flushes_at_the_max_delay() {
        let (debouncer, batches) = recording("test-stream", windows(50, 100));
        let input = debouncer.input();
        let streaming = Arc::new(AtomicBool::new(true));
        let still_streaming = streaming.clone();
        let flushed = Arc::new(AtomicBool::new(false));
        let stop_streaming = flushed.clone();
        // Up to 2 s of items 10 ms apart: never quiet for 50 ms.
        let stream = thread::spawn(move || {
            for item in 0..200 {
                if stop_streaming.load(Ordering::SeqCst) {
                    return;
                }
                input.send(item);
                thread::sleep(Duration::from_millis(10));
            }
            still_streaming.store(false, Ordering::SeqCst);
        });

        let first = batches.recv_timeout(PATIENCE).unwrap();
        assert!(
            streaming.load(Ordering::SeqCst),
            "no batch before the stream ended"
        );
        flushed.store(true, Ordering::SeqCst);
        assert!(!first.is_empty());
        assert_eq!(first[0], 0);
        stream.join().unwrap();
    }

    #[test]
    fn it_emits_on_a_thread_with_its_name() {
        let (named, names) = mpsc::channel();
        let debouncer = Debouncer::start("test-named", windows(1, 5_000), move |_: Vec<u32>| {
            named.send(thread::current().name().map(str::to_owned)).ok();
        })
        .unwrap();

        debouncer.input().send(1);

        assert_eq!(
            names.recv_timeout(PATIENCE).unwrap().as_deref(),
            Some("test-named")
        );
    }

    #[test]
    fn stop_ends_the_thread_even_while_an_input_is_alive() {
        let ended = Arc::new(AtomicBool::new(false));
        let guard = EndsWithTheThread(ended.clone());
        let debouncer = Debouncer::start("test-stop", windows(10, 100), move |_: Vec<u32>| {
            let _owned = &guard;
        })
        .unwrap();
        let input = debouncer.input();

        debouncer.stop();

        assert!(
            ended.load(Ordering::SeqCst),
            "stop returned before the thread ended"
        );
        assert!(!input.send(1), "a stopped debouncer accepted input");
        debouncer.stop(); // Idempotent.
    }

    #[test]
    fn dropping_the_debouncer_stops_it() {
        let ended = Arc::new(AtomicBool::new(false));
        let guard = EndsWithTheThread(ended.clone());
        let debouncer = Debouncer::start("test-drop", windows(10, 100), move |_: Vec<u32>| {
            let _owned = &guard;
        })
        .unwrap();
        let input = debouncer.input();

        drop(debouncer);

        assert!(
            ended.load(Ordering::SeqCst),
            "drop returned before the thread ended"
        );
        assert!(!input.send(1));
    }

    #[test]
    fn a_pending_batch_is_dropped_on_stop() {
        let (debouncer, batches) = recording("test-pending", windows(5_000, 10_000));
        debouncer.input().send(1);

        debouncer.stop();

        assert!(batches.recv_timeout(Duration::from_millis(50)).is_err());
    }
}

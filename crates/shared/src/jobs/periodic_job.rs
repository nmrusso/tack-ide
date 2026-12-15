use std::io;
use std::sync::Mutex;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::jobs::first_tick::FirstTick;
use crate::sync::mutex_ext::MutexExt;

/// Runs `tick` every interval on a named thread of its own, until stopped or dropped.
///
/// The thread waits on a stop channel rather than sleeping, so `stop` ends it at once between
/// ticks; a tick under way finishes first, and `stop` waits for it (so nothing the tick uses is
/// torn down under it). Ticks never overlap: the next interval starts when a tick ends.
#[derive(Debug)]
pub struct PeriodicJob {
    name: String,
    stop: Mutex<Option<Sender<()>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl PeriodicJob {
    /// Starts the job on a thread named `name`.
    ///
    /// # Errors
    ///
    /// The OS error when the thread cannot be started.
    pub fn start<F>(name: &str, every: Duration, first: FirstTick, mut tick: F) -> io::Result<Self>
    where
        F: FnMut() + Send + 'static,
    {
        let (stop, stopped) = mpsc::channel::<()>();
        let thread = thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                if first == FirstTick::Immediately {
                    tick();
                }
                // Nothing is ever sent: dropping the sender (`stop`) disconnects the channel.
                while stopped.recv_timeout(every) == Err(RecvTimeoutError::Timeout) {
                    tick();
                }
            })?;
        Ok(Self {
            name: name.to_owned(),
            stop: Mutex::new(Some(stop)),
            thread: Mutex::new(Some(thread)),
        })
    }

    /// Ends the job and waits for its thread (and a tick under way). Idempotent. Called from the
    /// job's own tick it does not wait: the thread ends when that tick returns.
    pub fn stop(&self) {
        drop(self.stop.lock_unpoisoned().take());
        let Some(thread) = self.thread.lock_unpoisoned().take() else {
            return;
        };
        if thread.thread().id() == thread::current().id() {
            return;
        }
        if thread.join().is_err() {
            tracing::error!(job = %self.name, "periodic job ended by a panic");
        }
    }

    /// Ends the job without waiting for it: no tick starts after it, and a tick under way
    /// finishes on its own (its thread ends then). For ticks that may take long (network calls)
    /// whose caller must not wait, and that use nothing torn down meanwhile. Idempotent; a
    /// later `stop` (or drop) waits for nothing.
    pub fn stop_detached(&self) {
        drop(self.stop.lock_unpoisoned().take());
        drop(self.thread.lock_unpoisoned().take());
    }
}

impl Drop for PeriodicJob {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::*;
    use crate::jobs::first_tick::FirstTick;

    const LONG: Duration = Duration::from_secs(3_600);
    const PATIENCE: Duration = Duration::from_secs(5);

    /// Sets its flag when the job's closure (which owns it) is dropped: the thread has ended.
    struct EndsWithTheThread(Arc<AtomicBool>);

    impl Drop for EndsWithTheThread {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    #[test]
    fn the_first_tick_runs_immediately_when_asked() {
        let (ticked, ticks) = mpsc::channel();
        let _job = PeriodicJob::start("test-immediate", LONG, FirstTick::Immediately, move || {
            ticked.send(()).ok();
        })
        .unwrap();

        assert_eq!(ticks.recv_timeout(PATIENCE), Ok(()));
    }

    #[test]
    fn the_first_tick_waits_for_the_interval_otherwise() {
        let every = Duration::from_millis(80);
        let (ticked, ticks) = mpsc::channel();
        let started = Instant::now();
        let _job = PeriodicJob::start("test-after", every, FirstTick::AfterInterval, move || {
            ticked.send(Instant::now()).ok();
        })
        .unwrap();

        let first = ticks.recv_timeout(PATIENCE).unwrap();
        assert!(first.duration_since(started) >= every);
    }

    #[test]
    fn it_keeps_ticking_every_interval() {
        let (ticked, ticks) = mpsc::channel();
        let _job = PeriodicJob::start(
            "test-every",
            Duration::from_millis(10),
            FirstTick::AfterInterval,
            move || {
                ticked.send(()).ok();
            },
        )
        .unwrap();

        for _ in 0..3 {
            assert_eq!(ticks.recv_timeout(PATIENCE), Ok(()));
        }
    }

    #[test]
    fn it_ticks_on_a_thread_with_its_name() {
        let (ticked, ticks) = mpsc::channel();
        let _job = PeriodicJob::start("test-named", LONG, FirstTick::Immediately, move || {
            ticked
                .send(thread::current().name().map(str::to_owned))
                .ok();
        })
        .unwrap();

        assert_eq!(
            ticks.recv_timeout(PATIENCE).unwrap().as_deref(),
            Some("test-named")
        );
    }

    #[test]
    fn stop_ends_the_ticks_and_joins_the_thread() {
        let ended = Arc::new(AtomicBool::new(false));
        let guard = EndsWithTheThread(ended.clone());
        let count = Arc::new(AtomicUsize::new(0));
        let counted = count.clone();
        let job = PeriodicJob::start(
            "test-stop",
            Duration::from_millis(5),
            FirstTick::Immediately,
            move || {
                let _owned = &guard;
                counted.fetch_add(1, Ordering::SeqCst);
            },
        )
        .unwrap();

        job.stop();

        assert!(
            ended.load(Ordering::SeqCst),
            "stop returned before the thread ended"
        );
        let after_stop = count.load(Ordering::SeqCst);
        thread::sleep(Duration::from_millis(30));
        assert_eq!(count.load(Ordering::SeqCst), after_stop);
        job.stop(); // Idempotent.
    }

    #[test]
    fn stop_detached_does_not_wait_for_a_tick_and_no_tick_starts_after_it() {
        // Its sender lives in the job's closure: the channel disconnects when the thread ends.
        let (alive, ended) = mpsc::channel::<()>();
        let (entered, in_tick) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let count = Arc::new(AtomicUsize::new(0));
        let counted = count.clone();
        let job = PeriodicJob::start(
            "test-detached",
            Duration::from_millis(1),
            FirstTick::Immediately,
            move || {
                let _owned = &alive;
                counted.fetch_add(1, Ordering::SeqCst);
                entered.send(()).ok();
                released.recv().ok();
            },
        )
        .unwrap();
        in_tick.recv_timeout(PATIENCE).unwrap();

        // On a thread of its own: a stop that waited for the tick would never return.
        let (returned, stopped) = mpsc::channel();
        thread::spawn(move || {
            job.stop_detached();
            drop(job); // Detached: dropping it waits for nothing either.
            returned.send(()).ok();
        });
        assert_eq!(stopped.recv_timeout(PATIENCE), Ok(()));

        release.send(()).unwrap();
        assert_eq!(
            ended.recv_timeout(PATIENCE),
            Err(RecvTimeoutError::Disconnected),
            "the thread did not end after its tick"
        );
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn dropping_the_job_stops_and_joins_it() {
        let ended = Arc::new(AtomicBool::new(false));
        let guard = EndsWithTheThread(ended.clone());
        let job = PeriodicJob::start("test-drop", LONG, FirstTick::AfterInterval, move || {
            let _owned = &guard;
        })
        .unwrap();

        drop(job);

        assert!(
            ended.load(Ordering::SeqCst),
            "drop returned before the thread ended"
        );
    }

    #[test]
    fn a_tick_that_drops_its_own_job_does_not_deadlock() {
        let slot: Arc<Mutex<Option<PeriodicJob>>> = Arc::new(Mutex::new(None));
        let (released, done) = mpsc::channel();
        let (go, wait_for_slot) = mpsc::channel::<()>();
        let own = slot.clone();
        let job = PeriodicJob::start("test-self", LONG, FirstTick::Immediately, move || {
            wait_for_slot.recv().ok();
            let job = own.lock().unwrap().take();
            drop(job);
            released.send(()).ok();
        })
        .unwrap();
        *slot.lock().unwrap() = Some(job);
        go.send(()).unwrap();

        assert_eq!(done.recv_timeout(PATIENCE), Ok(()));
    }
}

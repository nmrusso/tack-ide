use std::io::{self, Write};
use std::sync::{Arc, Mutex};

/// Every line logged, at every level.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("log lock").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// What `work` logs on this thread, at every level, with what it returned.
///
/// Whether a log line is wanted is decided once per process. With a single dispatcher alive,
/// `tracing` asks only the thread that reaches the line first: a test running alongside, which
/// captures nothing, would silence it here too. With a second one alive it asks them all.
pub fn logged<T>(work: impl FnOnce() -> T) -> (T, String) {
    let _second = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::new());
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let output = tracing::subscriber::with_default(subscriber, work);
    let bytes = captured.0.lock().expect("log lock").clone();
    (output, String::from_utf8_lossy(&bytes).into_owned())
}

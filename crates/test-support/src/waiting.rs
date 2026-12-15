use std::thread;
use std::time::{Duration, Instant};

/// How long a test waits for something that normally takes milliseconds: generous, so a
/// loaded machine (parallel test binaries, a busy CI runner) does not fail a correct test.
pub const TIMEOUT: Duration = Duration::from_secs(10);

const POLL: Duration = Duration::from_millis(10);

/// Polls `condition` until it holds (`true`) or `timeout` passes (`false`).
pub fn eventually(timeout: Duration, mut condition: impl FnMut() -> bool) -> bool {
    eventually_some(timeout, || condition().then_some(())).is_some()
}

/// Polls `found` until it returns a value or `timeout` passes (`None`).
pub fn eventually_some<T>(timeout: Duration, mut found: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(value) = found() {
            return Some(value);
        }
        if Instant::now() >= deadline {
            return None;
        }
        thread::sleep(POLL);
    }
}

/// The most `eventually_progressing` waits in all, however steadily it advances.
const LONGEST: Duration = Duration::from_secs(60);

/// Waits for the end of something long (a flood of output): `advance` moves it on and says how
/// much there is so far, `found` whether that was all. How fast it goes is the machine's
/// business, so only `TIMEOUT` without anything new fails, or a whole minute. The error says
/// which of the two it was.
pub fn eventually_progressing<T>(
    advance: impl FnMut() -> usize,
    found: impl FnMut() -> Option<T>,
) -> Result<T, String> {
    progressing_within(TIMEOUT, LONGEST, advance, found)
}

fn progressing_within<T>(
    without_news: Duration,
    in_all: Duration,
    mut advance: impl FnMut() -> usize,
    mut found: impl FnMut() -> Option<T>,
) -> Result<T, String> {
    let start = Instant::now();
    let mut so_far = 0;
    let mut news_at = start;
    loop {
        let now_at = advance();
        if now_at != so_far {
            (so_far, news_at) = (now_at, Instant::now());
        }
        if let Some(value) = found() {
            return Ok(value);
        }
        let quiet = news_at.elapsed();
        if quiet >= without_news {
            return Err(format!(
                "stalled: {so_far} so far, nothing new for {quiet:?}"
            ));
        }
        let elapsed = start.elapsed();
        if elapsed >= in_all {
            return Err(format!(
                "too slow: {so_far} so far after {elapsed:?}, the last of it {quiet:?} ago"
            ));
        }
        thread::sleep(POLL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: Duration = Duration::from_millis(200);
    const LONG: Duration = Duration::from_secs(2);

    #[test]
    fn what_advances_may_take_longer_than_the_time_allowed_without_news() {
        let start = Instant::now();
        let mut steps = 0;

        let took = progressing_within(
            SHORT,
            LONGEST,
            || {
                steps += 1;
                steps
            },
            || (start.elapsed() > SHORT * 2).then(|| start.elapsed()),
        );

        assert!(took.expect("it advanced all along") > SHORT);
    }

    #[test]
    fn a_stall_is_told_from_slowness() {
        let stalled = progressing_within(SHORT, LONG, || 7, || None::<()>);
        let mut steps = 0;
        let slow = progressing_within(
            LONG,
            SHORT,
            || {
                steps += 1;
                steps
            },
            || None::<()>,
        );

        let stalled = stalled.expect_err("nothing new came");
        let slow = slow.expect_err("it never ended");
        assert!(stalled.starts_with("stalled: 7 so far"), "{stalled}");
        assert!(slow.starts_with("too slow: "), "{slow}");
    }
}

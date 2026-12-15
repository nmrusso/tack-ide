pub struct SystemClock;

impl SystemClock {
    pub fn now(&self) -> u64 {
        0
    }
}

// Offender: a `#[tokio::test]` outside the domain, even without `cfg(test)`.
#[tokio::test]
async fn ticks() {}

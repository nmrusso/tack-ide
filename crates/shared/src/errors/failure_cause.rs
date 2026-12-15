use std::error::Error;
use std::fmt;
use std::sync::Arc;

/// The failure behind a module error (storage, a terminal, a process, a file, I/O), kept whole so
/// the error's cause chain (`Error::source`) reaches whoever reports it. A module error holds it
/// as a `#[source]` field; the domain never names the adapter's error type.
///
/// Transparent: it reads as, and its source is the source of, the failure it holds, so
/// `shared::error_chain` renders it as the failure itself; `downcast_ref` reaches the failure.
/// Shared (`Arc`) so the error that holds it can stay `Clone`; two causes are equal when they
/// tell the same.
#[derive(Clone)]
pub struct FailureCause(Arc<dyn Error + Send + Sync + 'static>);

impl FailureCause {
    pub fn new(failure: impl Error + Send + Sync + 'static) -> Self {
        Self(Arc::new(failure))
    }

    /// A failure already boxed (what a library hands over as `Box<dyn Error>`, or a plain
    /// message: `FailureCause::boxed("why".into())`).
    pub fn boxed(failure: Box<dyn Error + Send + Sync + 'static>) -> Self {
        Self(Arc::from(failure))
    }

    /// The failure it holds, when it is a `T`.
    pub fn downcast_ref<T: Error + 'static>(&self) -> Option<&T> {
        self.0.downcast_ref::<T>()
    }
}

impl fmt::Debug for FailureCause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, formatter)
    }
}

impl fmt::Display for FailureCause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, formatter)
    }
}

impl Error for FailureCause {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.0.source()
    }
}

impl PartialEq for FailureCause {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.to_string() == other.to_string()
    }
}

impl Eq for FailureCause {}

#[cfg(test)]
mod tests {
    use std::io;

    use thiserror::Error;

    use super::FailureCause;
    use crate::errors::error_chain::error_chain;

    #[derive(Debug, Error)]
    #[error("outer")]
    struct Outer(#[source] io::Error);

    #[derive(Debug, Error)]
    #[error("the change cannot be saved")]
    struct ModuleError(#[source] FailureCause);

    #[test]
    fn reads_as_its_failure_and_continues_its_chain() {
        let cause = FailureCause::new(Outer(io::Error::other("inner")));

        assert_eq!(cause.to_string(), "outer");
        assert_eq!(
            std::error::Error::source(&cause)
                .map(ToString::to_string)
                .as_deref(),
            Some("inner")
        );
        assert!(cause.downcast_ref::<Outer>().is_some());
        assert!(cause.downcast_ref::<io::Error>().is_none());
    }

    #[test]
    fn a_module_error_renders_its_whole_chain_once() {
        let error = ModuleError(FailureCause::new(Outer(io::Error::other("disk full"))));

        assert_eq!(
            error_chain(&error),
            "the change cannot be saved: outer: disk full"
        );
    }

    #[test]
    fn a_boxed_failure_or_message_keeps_what_it_tells() {
        let boxed: Box<dyn std::error::Error + Send + Sync> = Box::new(io::Error::other("gone"));

        let from_box = FailureCause::boxed(boxed);
        let from_message = FailureCause::boxed("not now".into());

        assert!(from_box.downcast_ref::<io::Error>().is_some());
        assert_eq!(from_message.to_string(), "not now");
    }

    #[test]
    fn causes_that_tell_the_same_are_equal() {
        let one = FailureCause::new(io::Error::other("boom"));
        let boxed: Box<dyn std::error::Error + Send + Sync> = Box::new(io::Error::other("boom"));

        assert_eq!(one, one.clone());
        assert_eq!(one, FailureCause::boxed(boxed));
        assert_ne!(one, FailureCause::new(io::Error::other("bang")));
    }
}

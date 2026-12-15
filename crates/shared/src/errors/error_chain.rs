use std::error::Error;

/// `error` and every cause in its `source()` chain, outermost first, as one line:
/// `"outer: middle: inner"`. A link whose `Display` is empty is skipped.
///
/// The workspace's error convention (the Rust API guidelines'): an error's `Display` describes only
/// itself, and its cause is reachable only through `source()`. Whoever shows an error to a person
/// or a log renders the chain with this, once: the command boundary (each module's
/// `From<ModuleError> for XCommandError` builds its message with it) and any `tracing` call that
/// logs an error with causes (`error = %shared::error_chain(&error)`).
pub fn error_chain(error: &(dyn Error + 'static)) -> String {
    let mut chain = String::new();
    let mut link = Some(error);
    while let Some(current) = link {
        let text = current.to_string();
        if !text.is_empty() {
            if !chain.is_empty() {
                chain.push_str(": ");
            }
            chain.push_str(&text);
        }
        link = current.source();
    }
    chain
}

#[cfg(test)]
mod tests {
    use std::io;

    use thiserror::Error;

    use super::error_chain;

    #[derive(Debug, Error)]
    enum Middle {
        #[error("cannot read the transcript")]
        Unreadable(#[source] io::Error),
    }

    #[derive(Debug, Error)]
    enum Outer {
        #[error("cannot watch the transcript")]
        Watch(#[source] Middle),
        #[error("")]
        Silent(#[source] io::Error),
        #[error("cannot start")]
        SilentCause(#[source] Box<dyn std::error::Error + Send + Sync>),
    }

    #[derive(Debug, Error)]
    #[error("")]
    struct Empty(#[source] io::Error);

    fn io_error() -> io::Error {
        io::Error::new(io::ErrorKind::PermissionDenied, "permission denied")
    }

    #[test]
    fn an_error_without_a_cause_is_its_own_display() {
        assert_eq!(error_chain(&io_error()), "permission denied");
    }

    #[test]
    fn a_nested_error_lists_every_cause_outermost_first_once() {
        let error = Outer::Watch(Middle::Unreadable(io_error()));
        assert_eq!(
            error_chain(&error),
            "cannot watch the transcript: cannot read the transcript: permission denied"
        );
    }

    #[test]
    fn a_link_that_displays_nothing_is_skipped() {
        assert_eq!(error_chain(&Outer::Silent(io_error())), "permission denied");
        let error = Outer::SilentCause(Box::new(Empty(io_error())));
        assert_eq!(error_chain(&error), "cannot start: permission denied");
    }

    #[test]
    fn an_error_that_displays_nothing_and_has_no_cause_is_empty() {
        #[derive(Debug, Error)]
        #[error("")]
        struct Nothing;
        assert_eq!(error_chain(&Nothing), "");
    }
}

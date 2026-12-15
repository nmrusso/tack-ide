use crate::commands::command_failure::CommandFailureKind;

/// What a Tauri command rejects with: a kind the UI branches on and a message it shows. Every
/// module's command error is one (`command_error!` implements it), so the command boundary can
/// report any of them the same way (`ReportCommandFailure`).
pub trait CommandError {
    /// What went wrong, as the UI tells it apart.
    fn kind(&self) -> &dyn CommandFailureKind;
    /// What went wrong, for a person.
    fn message(&self) -> &str;
}

/// Declares a module's command error: the `{ kind, message }` struct the UI receives (its
/// TypeScript type comes from the bindings), with:
///
/// - `Serialize` (fields in camelCase) and `specta::Type`, so the calling crate must depend on
///   `serde` and `specta` (every module with Tauri commands does);
/// - `Display` (the message) and `std::error::Error`;
/// - `new(kind, message)`, a pure constructor;
/// - `From<SharedError>`: a kernel failure (a blocking task that broke) is the kind's
///   `Internal` variant, which the kind must have, its message the error's chain
///   (`error_chain`);
/// - `CommandError`, so the command reports it with `ReportCommandFailure::report_failure`.
///
/// Building one never logs: a module's `From<ModuleError>` is a pure mapping (`Self::new`), and
/// the command reports its result once, at its boundary.
///
/// The message is the whole cause chain, rendered once: a module error's `Display` describes only
/// itself (its cause is reachable only through `source()`), so a module's
/// `From<ModuleError> for XCommandError` builds its message with `shared::error_chain(&error)`,
/// never with `error.to_string()`:
///
/// ```ignore
/// impl From<AgentError> for AgentCommandError {
///     fn from(error: AgentError) -> Self {
///         let kind = match &error { /* … */ };
///         Self::new(kind, shared::error_chain(&error))
///     }
/// }
/// ```
///
/// ```ignore
/// shared::command_error!(
///     /// What a resources command rejects with, for the UI: `{ kind, message }`.
///     ResourcesCommandError,
///     ResourcesErrorKind
/// );
/// ```
#[macro_export]
macro_rules! command_error {
    ($(#[$attribute:meta])* $name:ident, $kind:ident $(,)?) => {
        $(#[$attribute])*
        #[derive(Debug, Clone, PartialEq, Eq, ::serde::Serialize, ::specta::Type)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            pub kind: $kind,
            pub message: ::std::string::String,
        }

        impl $name {
            /// An error of `kind` saying `message`. Logs nothing: the command reports it.
            pub(crate) fn new(kind: $kind, message: impl ::std::convert::Into<::std::string::String>) -> Self {
                Self {
                    kind,
                    message: message.into(),
                }
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                formatter.write_str(&self.message)
            }
        }

        impl ::std::error::Error for $name {}

        impl ::std::convert::From<$crate::SharedError> for $name {
            fn from(error: $crate::SharedError) -> Self {
                Self::new($kind::Internal, $crate::error_chain(&error))
            }
        }

        impl $crate::CommandError for $name {
            fn kind(&self) -> &dyn $crate::CommandFailureKind {
                &self.kind
            }

            fn message(&self) -> &str {
                &self.message
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::SharedError;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, specta::Type)]
    #[serde(rename_all = "camelCase")]
    pub enum ProbeErrorKind {
        NoProfile,
        Internal,
    }

    impl crate::CommandFailureKind for ProbeErrorKind {
        fn is_expected(&self) -> bool {
            matches!(self, Self::NoProfile)
        }
    }

    crate::command_error!(
        /// What a probe command rejects with.
        ProbeCommandError,
        ProbeErrorKind
    );

    #[test]
    fn serializes_as_kind_and_message() {
        let error = ProbeCommandError::new(ProbeErrorKind::NoProfile, "no workflow profile");
        let json = serde_json::to_value(&error).expect("serializes");
        assert_eq!(
            json,
            serde_json::json!({ "kind": "noProfile", "message": "no workflow profile" })
        );
    }

    #[test]
    fn displays_its_message() {
        let error = ProbeCommandError::new(ProbeErrorKind::NoProfile, "no workflow profile");
        assert_eq!(error.to_string(), "no workflow profile");
        let as_error: &dyn std::error::Error = &error;
        assert!(as_error.source().is_none());
    }

    #[test]
    fn a_kernel_failure_is_internal() {
        let error = ProbeCommandError::from(SharedError::BlockingTaskFailed("panicked".into()));
        assert_eq!(error.kind, ProbeErrorKind::Internal);
        assert_eq!(error.message, "a blocking task failed: panicked");
    }

    #[test]
    fn exposes_kind_and_message_to_the_boundary() {
        let error = ProbeCommandError::new(ProbeErrorKind::Internal, "broke");
        let reported: &dyn crate::CommandError = &error;
        assert!(!reported.kind().is_expected());
        assert_eq!(reported.message(), "broke");
    }
}

use std::fmt;

/// Names one hook run that waits for the app's decision (a Claude `PermissionRequest`): chosen by
/// `tack-hook`, sent with its frame and echoed in the app's reply. 1 to `MAX_LEN` characters,
/// ASCII letters, digits, `-` and `_`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HookRequestId(String);

impl HookRequestId {
    pub const MAX_LEN: usize = 64;

    /// `None` when `text` is not a valid request id.
    pub fn parse(text: &str) -> Option<Self> {
        let valid = !text.is_empty()
            && text.len() <= Self::MAX_LEN
            && text
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
        valid.then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HookRequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_short_ascii_ids() {
        assert_eq!(
            HookRequestId::parse("4242-1765000000123-a_b").map(|id| id.to_string()),
            Some("4242-1765000000123-a_b".to_owned())
        );
    }

    #[test]
    fn rejects_empty_long_or_odd_ids() {
        assert_eq!(HookRequestId::parse(""), None);
        assert_eq!(HookRequestId::parse(&"a".repeat(65)), None);
        assert!(HookRequestId::parse(&"a".repeat(64)).is_some());
        assert_eq!(HookRequestId::parse("a/b"), None);
        assert_eq!(HookRequestId::parse("año"), None);
    }
}

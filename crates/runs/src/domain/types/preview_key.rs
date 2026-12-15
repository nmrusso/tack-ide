/// A key pressed in a preview that belongs to the app (a shortcut), seen natively.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewKey {
    /// As `KeyboardEvent.key` names it (`"K"`, `"Tab"`, `"F1"`, `"1"`, `"ArrowLeft"`).
    pub key: String,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

impl PreviewKey {
    /// Whether the app may claim it from the page: the app's shortcut ranges (TECHNICAL.md §5:
    /// `Ctrl+Shift+<key>`, `Alt+<digit>`, `Ctrl+Tab`, function keys), never what the page types.
    pub fn is_app_shortcut(&self) -> bool {
        let function_key = self.key.len() >= 2
            && self.key.starts_with('F')
            && self.key[1..].bytes().all(|b| b.is_ascii_digit());
        let digit = self.key.len() == 1 && self.key.bytes().all(|b| b.is_ascii_digit());
        function_key
            || (self.ctrl && self.shift)
            || (self.alt && !self.ctrl && digit)
            || (self.ctrl && self.key == "Tab")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: &str, ctrl: bool, shift: bool, alt: bool) -> PreviewKey {
        PreviewKey {
            key: key.to_owned(),
            ctrl,
            shift,
            alt,
            meta: false,
        }
    }

    #[test]
    fn app_shortcuts_are_claimed_from_the_page() {
        assert!(key("K", true, true, false).is_app_shortcut());
        assert!(key("1", false, false, true).is_app_shortcut());
        assert!(key("Tab", true, false, false).is_app_shortcut());
        assert!(key("Tab", true, true, false).is_app_shortcut());
        assert!(key("F1", false, false, false).is_app_shortcut());
        assert!(key("F12", false, true, false).is_app_shortcut());
    }

    #[test]
    fn what_the_page_types_stays_with_the_page() {
        assert!(!key("a", false, false, false).is_app_shortcut());
        assert!(!key("c", true, false, false).is_app_shortcut());
        assert!(!key("Escape", false, false, false).is_app_shortcut());
        assert!(!key("F", false, true, false).is_app_shortcut());
        assert!(!key("Tab", false, false, false).is_app_shortcut());
        assert!(!key("x", false, false, true).is_app_shortcut());
    }
}

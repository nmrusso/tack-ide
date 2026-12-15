use std::sync::LazyLock;

use regex::Regex;

use crate::domain::model::url_pattern::UrlPattern;

/// Finds the URL a run's process announces in its output: the configuration's pattern when it
/// has one, else the first loopback `http(s)://` URL (`localhost`, `127.0.0.1`, `0.0.0.0`,
/// `[::]`, `[::1]`; a wildcard host reads as `localhost`). Output arrives in chunks: only
/// whole lines are read (a line cut between two chunks is read once it ends), with terminal
/// escape sequences (colors) removed.
#[derive(Debug, Clone)]
pub struct UrlScanner {
    pattern: Option<UrlPattern>,
    pending: String,
    done: bool,
}

/// Escape sequences: CSI (`ESC [ … final`), OSC (`ESC ] … BEL|ST`) and two-byte ones.
#[expect(
    clippy::expect_used,
    reason = "a literal pattern, covered by the tests"
)]
static ESCAPES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)?|\x1b[@-Z\\-_]")
        .expect("escape sequences regex")
});

#[expect(
    clippy::expect_used,
    reason = "a literal pattern, covered by the tests"
)]
static LOOPBACK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\bhttps?://(?:localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1?\])(?::\d{1,5})?(?:/[^\s"'<>`]*)?"#,
    )
    .expect("loopback URL regex")
});

impl UrlScanner {
    /// A line longer than this is read as it is and dropped (no newline in sight).
    pub const MAX_LINE: usize = 8 * 1024;

    pub fn new(pattern: Option<UrlPattern>) -> Self {
        Self {
            pattern,
            pending: String::new(),
            done: false,
        }
    }

    /// Reads `chunk`; the URL, the first time one shows up. Once found it reads nothing more.
    pub fn push(&mut self, chunk: &[u8]) -> Option<String> {
        if self.done {
            return None;
        }
        self.pending.push_str(&String::from_utf8_lossy(chunk));
        let mut found = None;
        while found.is_none() {
            let Some(end) = self.pending.find(['\n', '\r']) else {
                break;
            };
            let line: String = self.pending.drain(..=end).collect();
            found = self.read_line(&line);
        }
        if found.is_none() && self.pending.len() > Self::MAX_LINE {
            let line = std::mem::take(&mut self.pending);
            found = self.read_line(&line);
        }
        if found.is_some() {
            self.done = true;
            self.pending.clear();
        }
        found
    }

    fn read_line(&self, line: &str) -> Option<String> {
        let plain = ESCAPES.replace_all(line, "");
        match &self.pattern {
            Some(pattern) => pattern.find(&plain),
            None => LOOPBACK_URL
                .find(&plain)
                .map(|found| Self::normalized(found.as_str())),
        }
    }

    /// A wildcard host as `localhost`, without trailing punctuation.
    fn normalized(url: &str) -> String {
        let url = url.trim_end_matches(['.', ',', ';', ':', ')', ']', '}', '!', '?']);
        let lower = url.to_ascii_lowercase();
        for wildcard in ["0.0.0.0", "[::]"] {
            for scheme in ["http://", "https://"] {
                let prefix = format!("{scheme}{wildcard}");
                if lower.starts_with(&prefix) {
                    return format!("{scheme}localhost{}", &url[prefix.len()..]);
                }
            }
        }
        url.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_loopback_url_of_the_output_is_found() {
        let mut scanner = UrlScanner::new(None);
        assert_eq!(scanner.push(b"> vite\n\n  VITE v5 ready in 300 ms\n"), None);
        assert_eq!(
            scanner.push(b"  \xe2\x9e\x9c  Local:   http://localhost:5173/\n  Network: http://localhost:5174/\n"),
            Some("http://localhost:5173/".to_owned())
        );
        assert_eq!(
            scanner.push(b"http://localhost:9999/\n"),
            None,
            "found once"
        );
    }

    #[test]
    fn colors_inside_the_url_are_removed() {
        let mut scanner = UrlScanner::new(None);
        assert_eq!(
            scanner.push(b"Local: \x1b[36mhttp://localhost:\x1b[1m5173\x1b[22m/\x1b[39m\r\n"),
            Some("http://localhost:5173/".to_owned())
        );
    }

    #[test]
    fn a_line_cut_between_chunks_is_read_once_it_ends() {
        let mut scanner = UrlScanner::new(None);
        assert_eq!(scanner.push(b"listening on http://127.0.0.1:30"), None);
        assert_eq!(
            scanner.push(b"00/api.\nmore"),
            Some("http://127.0.0.1:3000/api".to_owned())
        );
    }

    #[test]
    fn wildcard_hosts_read_as_localhost() {
        let mut scanner = UrlScanner::new(None);
        assert_eq!(
            scanner.push(b"Server on http://0.0.0.0:8000\n"),
            Some("http://localhost:8000".to_owned())
        );
        let mut scanner = UrlScanner::new(None);
        assert_eq!(
            scanner.push(b"on http://[::]:8000/x\n"),
            Some("http://localhost:8000/x".to_owned())
        );
    }

    #[test]
    fn other_hosts_are_not_the_run_s_url() {
        let mut scanner = UrlScanner::new(None);
        assert_eq!(
            scanner.push(b"docs at https://vitejs.dev/guide\nhttp://192.168.1.2:5173/\n"),
            None
        );
    }

    #[test]
    fn the_configuration_s_pattern_wins() {
        let pattern = UrlPattern::parse(r"ready at (\S+)").unwrap();
        let mut scanner = UrlScanner::new(Some(pattern));
        assert_eq!(scanner.push(b"http://localhost:1/\n"), None);
        assert_eq!(
            scanner.push(b"ready at http://app.localhost:4000\n"),
            Some("http://app.localhost:4000".to_owned())
        );
    }

    #[test]
    fn an_endless_line_is_read_and_dropped() {
        let mut scanner = UrlScanner::new(None);
        let mut long = vec![b'x'; UrlScanner::MAX_LINE];
        long.extend_from_slice(b" http://localhost:1234/");
        assert_eq!(
            scanner.push(&long),
            Some("http://localhost:1234/".to_owned())
        );
    }
}

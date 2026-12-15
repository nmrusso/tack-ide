use std::fmt;

use crate::domain::model::navigation_guard::NavigationGuard;
use crate::domain::types::run_error::RunError;

/// A page a preview may show: `http`/`https` on a loopback host (`localhost`, `127.0.0.1`,
/// `[::1]`; a wildcard `0.0.0.0` / `[::]` reads as `localhost`), no credentials, allowed by the
/// guard (never the app's own origin).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewUrl {
    url: String,
    port: u16,
}

impl PreviewUrl {
    pub const MAX_LEN: usize = 2048;

    pub fn parse(text: &str, guard: &NavigationGuard) -> Result<Self, RunError> {
        let text = text.trim();
        let refused = |reason: &str| RunError::UrlRefused {
            url: text.chars().take(200).collect(),
            reason: reason.to_owned(),
        };
        if text.len() > Self::MAX_LEN || text.chars().any(|c| c.is_control() || c == ' ') {
            return Err(refused("not a URL"));
        }
        let lower = text.to_ascii_lowercase();
        let (scheme, default_port) = if lower.starts_with("http://") {
            ("http://", 80)
        } else if lower.starts_with("https://") {
            ("https://", 443)
        } else {
            return Err(refused("only http and https pages"));
        };
        let rest = &text[scheme.len()..];
        let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (authority, tail) = rest.split_at(authority_end);
        if authority.contains('@') {
            return Err(refused("no credentials in the URL"));
        }
        let (host, port_text) = split_host_port(authority).ok_or_else(|| refused("not a URL"))?;
        let host = match host.to_ascii_lowercase().as_str() {
            "localhost" | "0.0.0.0" | "[::]" => "localhost".to_owned(),
            "127.0.0.1" => "127.0.0.1".to_owned(),
            "[::1]" => "[::1]".to_owned(),
            _ => return Err(refused("only pages on this computer (localhost)")),
        };
        let port = match port_text {
            None => default_port,
            Some(digits) => digits
                .parse::<u16>()
                .ok()
                .filter(|port| *port > 0)
                .ok_or_else(|| refused("not a port"))?,
        };
        let port_part = port_text
            .map(|digits| format!(":{digits}"))
            .unwrap_or_default();
        let tail = if tail.is_empty() { "/" } else { tail };
        let url = Self {
            url: format!("{scheme}{host}{port_part}{tail}"),
            port,
        };
        if !guard.allows(&url) {
            return Err(refused("it is the app itself"));
        }
        Ok(url)
    }

    /// Its port (the scheme's default when the URL names none).
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn as_str(&self) -> &str {
        &self.url
    }
}

fn split_host_port(authority: &str) -> Option<(&str, Option<&str>)> {
    if authority.starts_with('[') {
        let end = authority.find(']')?;
        let (host, rest) = authority.split_at(end + 1);
        return match rest.strip_prefix(':') {
            Some(port) => Some((host, Some(port))),
            None if rest.is_empty() => Some((host, None)),
            None => None,
        };
    }
    match authority.split_once(':') {
        Some((host, port)) => Some((host, Some(port))),
        None => Some((authority, None)),
    }
    .filter(|(host, _)| !host.is_empty())
}

impl fmt::Display for PreviewUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<PreviewUrl, RunError> {
        PreviewUrl::parse(text, &NavigationGuard::refusing_ports(vec![1420]))
    }

    #[test]
    fn loopback_pages_are_shown() {
        let url = parse("http://localhost:5173").unwrap();
        assert_eq!((url.as_str(), url.port()), ("http://localhost:5173/", 5173));
        assert_eq!(
            parse("http://127.0.0.1:3000/a?b=1#c").unwrap().as_str(),
            "http://127.0.0.1:3000/a?b=1#c"
        );
        assert_eq!(parse("https://localhost/").unwrap().port(), 443);
        assert_eq!(parse("http://[::1]:8080/").unwrap().port(), 8080);
        assert_eq!(
            parse("http://0.0.0.0:8000/x").unwrap().as_str(),
            "http://localhost:8000/x"
        );
        assert_eq!(
            parse("HTTP://LOCALHOST:1/").unwrap().as_str(),
            "http://localhost:1/"
        );
    }

    #[test]
    fn anything_else_is_refused() {
        for text in [
            "https://example.com/",
            "http://192.168.1.10:5173/",
            "http://localhost.evil.com/",
            "http://user:pw@localhost:5173/",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "http://localhost:99999/",
            "http://localhost:0/",
            "http://localhost:1420/",
            "http://127.0.0.1:1420/",
            "http://:80/",
            "http://local host/",
        ] {
            assert!(
                matches!(parse(text), Err(RunError::UrlRefused { .. })),
                "{text}"
            );
        }
    }
}

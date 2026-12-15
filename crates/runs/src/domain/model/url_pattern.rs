use regex::{Regex, RegexBuilder};

use crate::domain::types::run_error::RunError;

/// A regular expression that finds a run's URL in its output: its first capture group when it
/// has one, else the whole match.
#[derive(Debug, Clone)]
pub struct UrlPattern {
    source: String,
    regex: Regex,
}

impl UrlPattern {
    pub const MAX_LEN: usize = 500;

    pub fn parse(source: &str) -> Result<Self, RunError> {
        if source.trim().is_empty() || source.chars().count() > Self::MAX_LEN {
            return Err(RunError::InvalidConfiguration(format!(
                "the URL pattern must have 1 to {} characters",
                Self::MAX_LEN
            )));
        }
        let regex = RegexBuilder::new(source)
            .size_limit(1 << 20)
            .build()
            .map_err(|error| {
                RunError::InvalidConfiguration(format!("the URL pattern is not valid: {error}"))
            })?;
        Ok(Self {
            source: source.to_owned(),
            regex,
        })
    }

    /// The URL in `line`, if the pattern finds one.
    pub fn find(&self, line: &str) -> Option<String> {
        let captures = self.regex.captures(line)?;
        let found = captures.get(1).or_else(|| captures.get(0))?;
        let text = found.as_str().trim();
        (!text.is_empty()).then(|| text.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.source
    }
}

impl PartialEq for UrlPattern {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
    }
}

impl Eq for UrlPattern {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_group_or_the_whole_match_is_the_url() {
        let grouped = UrlPattern::parse(r"listening on (\S+)").unwrap();
        assert_eq!(
            grouped.find("api listening on http://localhost:8080/api"),
            Some("http://localhost:8080/api".to_owned())
        );
        let whole = UrlPattern::parse(r"http://[a-z.]+:\d+").unwrap();
        assert_eq!(
            whole.find("open http://app.test:9000 now"),
            Some("http://app.test:9000".to_owned())
        );
        assert_eq!(whole.find("nothing here"), None);
    }

    #[test]
    fn an_invalid_or_empty_pattern_is_refused() {
        assert!(UrlPattern::parse("(").is_err());
        assert!(UrlPattern::parse(" ").is_err());
    }
}

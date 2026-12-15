use crate::domain::model::launch_options::LaunchOptions;

/// A model a provider's CLI can be told to run (`--model`, `-m`): the `id` passed to it and the
/// `name` shown. Built from text nobody vouches for (a file the CLI wrote), so only plain
/// identifiers and plain names get in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderModel {
    id: String,
    name: String,
}

/// The aliases `claude --model` documents, each "the latest" of its family, so they stay right as
/// models change: `fable`, `opus` and `sonnet` are named by `claude --help` (2.1.348), `haiku` and
/// `opusplan` (Opus to plan, Sonnet to execute) by
/// <https://code.claude.com/docs/en/model-config>. Left out: `default` (what passing nothing
/// does), `best` (the same as `opus`) and the `[1m]` variants (no effect on the current models).
const CLAUDE_ALIASES: [&str; 5] = ["opus", "sonnet", "haiku", "fable", "opusplan"];

impl ProviderModel {
    /// Longest name shown, in characters.
    pub const MAX_NAME_CHARS: usize = 60;

    /// The model `id`, shown as `name`, or as its id when there is none that can be shown (blank,
    /// too long, or with anything but printable ASCII). `None` when `id` could not be passed to a
    /// CLI as one plain word: ASCII letters, digits and `-._:/@+[]`, starting with a letter or a
    /// digit, at most `LaunchOptions::MAX_MODEL_CHARS`.
    pub fn new(id: &str, name: Option<&str>) -> Option<Self> {
        let is_plain_word = id.len() <= LaunchOptions::MAX_MODEL_CHARS
            && id.starts_with(|first: char| first.is_ascii_alphanumeric())
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-._:/@+[]".contains(c));
        if !is_plain_word {
            return None;
        }
        let shown = name
            .map(str::trim)
            .filter(|name| !name.is_empty() && name.len() <= Self::MAX_NAME_CHARS)
            .filter(|name| name.chars().all(|c| c == ' ' || c.is_ascii_graphic()))
            .unwrap_or(id);
        Some(Self {
            id: id.to_owned(),
            name: shown.to_owned(),
        })
    }

    /// The models Claude's documentation names by alias.
    pub fn claude_aliases() -> Vec<Self> {
        CLAUDE_ALIASES
            .iter()
            .filter_map(|alias| Self::new(alias, None))
            .collect()
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_has_the_id_passed_and_the_name_shown() {
        let model = ProviderModel::new("vendor/model-1.2:x", Some(" Model 1.2 ")).expect("valid");
        assert_eq!(
            (model.id(), model.name()),
            ("vendor/model-1.2:x", "Model 1.2")
        );
    }

    #[test]
    fn a_name_that_cannot_be_shown_gives_way_to_the_id() {
        let long = "n".repeat(ProviderModel::MAX_NAME_CHARS + 1);
        for name in [
            None,
            Some(" "),
            Some("a\nb"),
            Some("a\u{202e}b"),
            Some(&*long),
        ] {
            let model = ProviderModel::new("m-1", name).expect("valid");
            assert_eq!(model.name(), "m-1", "{name:?}");
        }
    }

    #[test]
    fn an_id_that_is_not_one_plain_word_is_no_model() {
        let long = "m".repeat(LaunchOptions::MAX_MODEL_CHARS + 1);
        for id in [
            "",
            "-m",
            "--yolo",
            "a b",
            "a\0",
            "a;b",
            "$(a)",
            "m\u{200b}",
            &long,
        ] {
            assert_eq!(ProviderModel::new(id, Some("Name")), None, "{id:?}");
        }
    }

    #[test]
    fn every_documented_claude_alias_is_a_model_shown_as_it_is_written() {
        let aliases = ProviderModel::claude_aliases();
        assert_eq!(aliases.len(), CLAUDE_ALIASES.len());
        assert!(aliases.iter().all(|alias| alias.id() == alias.name()));
    }
}

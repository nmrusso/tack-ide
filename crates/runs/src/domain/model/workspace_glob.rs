use crate::domain::model::detection_budget::DetectionBudget;
use crate::domain::types::detection_limit::DetectionLimit;

/// A glob that declares packages of a JavaScript monorepo (`apps/*`), matched folder by folder:
/// `**` is any number of folders, `*` and `?` match within one.
///
/// Matching takes no stack and a number of steps of at most the glob's length by the path's, each
/// taken from a `DetectionBudget`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceGlob {
    text: String,
    parts: Vec<GlobPart>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum GlobPart {
    /// `**`.
    AnyFolders,
    Name(Vec<char>),
}

/// A folder's path, split to be matched with many globs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderNames(Vec<Vec<char>>);

impl FolderNames {
    /// The names of the `/`-separated `path`.
    pub fn of(path: &str) -> Self {
        Self(path.split('/').map(|name| name.chars().collect()).collect())
    }
}

impl WorkspaceGlob {
    /// `./apps/*/` is `apps/*`, and `**/**` is `**`. `None` for a blank glob.
    pub fn parse(glob: &str) -> Option<Self> {
        let glob = glob.trim();
        let glob = glob.strip_prefix("./").unwrap_or(glob);
        let mut names: Vec<&str> = glob.trim_end_matches('/').split('/').collect();
        names.dedup_by(|next, previous| *next == "**" && *previous == "**");
        let text = names.join("/");
        (!text.is_empty()).then(|| Self {
            parts: names
                .into_iter()
                .map(|name| match name {
                    "**" => GlobPart::AnyFolders,
                    name => GlobPart::Name(name.chars().collect()),
                })
                .collect(),
            text,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The literal folder it starts with (`apps` of `apps/*`; `""` for `*`): where to look.
    pub fn base_dir(&self) -> String {
        self.text
            .split('/')
            .take_while(|part| !part.contains(['*', '?', '[']))
            .collect::<Vec<_>>()
            .join("/")
    }

    /// Whether it matches the folder; `None` when the budget has no steps left to tell.
    pub fn matches(&self, folder: &FolderNames, budget: &mut DetectionBudget) -> Option<bool> {
        sequence_matches(
            &self.parts,
            &folder.0,
            |part| matches!(part, GlobPart::AnyFolders),
            |part, name, budget| match part {
                GlobPart::AnyFolders => Some(true),
                GlobPart::Name(pattern) => sequence_matches(
                    pattern,
                    name,
                    |c| *c == '*',
                    |c, letter, _| Some(*c == '?' || c == letter),
                    budget,
                ),
            },
            budget,
        )
    }
}

/// Whether `items` is `pattern`, where each item of the pattern that `is_any` stands for any
/// number of items and each other for one that `matches_one`. Going back to the last `is_any`
/// alone is enough: what came before it already matched as early as it could.
fn sequence_matches<P, T>(
    pattern: &[P],
    items: &[T],
    is_any: impl Fn(&P) -> bool,
    matches_one: impl Fn(&P, &T, &mut DetectionBudget) -> Option<bool>,
    budget: &mut DetectionBudget,
) -> Option<bool> {
    let (mut at, mut item) = (0, 0);
    // The last `is_any`, and the first item it does not stand for yet.
    let mut last_any: Option<(usize, usize)> = None;
    while item < items.len() {
        budget.take(DetectionLimit::GlobSteps)?;
        match pattern.get(at) {
            Some(part) if is_any(part) => {
                last_any = Some((at, item));
                at += 1;
                continue;
            }
            Some(part) if matches_one(part, &items[item], budget)? => {
                at += 1;
                item += 1;
                continue;
            }
            _ => {}
        }
        let Some((any, from)) = last_any else {
            return Some(false);
        };
        last_any = Some((any, from + 1));
        at = any + 1;
        item = from + 1;
    }
    Some(pattern[at..].iter().all(is_any))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the matcher has to agree with: the plain recursive definition, whose stack and time
    /// grow with the glob (so only for short ones).
    fn by_definition(glob: &[&str], path: &[&str]) -> bool {
        match glob.split_first() {
            None => path.is_empty(),
            Some((&"**", rest)) => (0..=path.len()).any(|skip| by_definition(rest, &path[skip..])),
            Some((first, rest)) => path.split_first().is_some_and(|(name, tail)| {
                name_by_definition(first, name) && by_definition(rest, tail)
            }),
        }
    }

    fn name_by_definition(pattern: &str, name: &str) -> bool {
        let Some(first) = pattern.chars().next() else {
            return name.is_empty();
        };
        let rest = &pattern[first.len_utf8()..];
        if first == '*' {
            return (0..=name.len())
                .filter(|&at| name.is_char_boundary(at))
                .any(|at| name_by_definition(rest, &name[at..]));
        }
        name.chars().next().is_some_and(|letter| {
            (first == '?' || first == letter)
                && name_by_definition(rest, &name[letter.len_utf8()..])
        })
    }

    fn matches(glob: &str, path: &str) -> bool {
        WorkspaceGlob::parse(glob)
            .expect("a glob")
            .matches(&FolderNames::of(path), &mut DetectionBudget::default())
            .expect("few steps")
    }

    #[test]
    fn ordinary_globs_match_what_their_definition_says() {
        let globs = [
            "apps/*",
            "packages/*",
            "packages/**",
            "**",
            "*",
            "*/*",
            "services/**/api",
            "**/api",
            "**/packages/*",
            "packages/*/plugins/*",
            "packages/@scope/*",
            "tools/web-?",
            "tools/*-cli",
            "tools/*-*-x",
            "libs/**/src/**",
            "libs/**/a/**/b",
            "a/**/b/**/c/*",
            "**/*/**/*",
            "tools/cli",
            "apps",
            "caf\u{e9}/*\u{e9}",
            "docs/[a-z]*",
            "a/**b/c",
            "**/a/a/b",
        ];
        let paths = [
            "apps",
            "apps/web",
            "apps/web/sub",
            "packages",
            "packages/ui",
            "packages/ui/plugins/grid",
            "packages/ui/plugins/grid/src",
            "packages/@scope/core",
            "nested/packages/core",
            "services/api",
            "services/a/api",
            "services/a/b/api",
            "services/a/b/apis",
            "api",
            "tools/cli",
            "tools/web-1",
            "tools/web-12",
            "tools/my-cli",
            "tools/my-cli-x",
            "tools/a-b-c-x",
            "libs/src",
            "libs/a/src/b",
            "libs/a/b",
            "libs/x/a/y/z/b",
            "libs/a/a/b/b",
            "a/b/c/d",
            "a/x/b/c/c/d",
            "a/b/b/c",
            "a/a/a/b",
            "caf\u{e9}/th\u{e9}",
            "docs/[a-z]",
            "docs/b",
            "a/xb/c",
        ];
        let mut matching = 0;
        for glob in globs {
            let parts: Vec<&str> = glob.split('/').collect();
            for path in paths {
                let names: Vec<&str> = path.split('/').collect();
                let expected = by_definition(&parts, &names);
                matching += usize::from(expected);
                assert_eq!(matches(glob, path), expected, "{glob} on {path}");
            }
        }
        assert!(matching > 80, "the table says little: {matching} matches");
    }

    #[test]
    fn every_short_glob_matches_what_its_definition_says() {
        /// Every sequence of one to `length` of `parts`.
        fn sequences<'a>(parts: &[&'a str], length: usize) -> Vec<Vec<&'a str>> {
            let mut all: Vec<Vec<&str>> = vec![Vec::new()];
            let mut from = 0;
            for _ in 0..length {
                let to = all.len();
                for at in from..to {
                    for part in parts {
                        let mut longer = all[at].clone();
                        longer.push(part);
                        all.push(longer);
                    }
                }
                from = to;
            }
            all.split_off(1)
        }
        let paths = sequences(&["a", "b", "ab"], 4);
        for glob in sequences(&["**", "*", "a", "a*", "?b"], 4) {
            let parsed = WorkspaceGlob::parse(&glob.join("/")).expect("a glob");
            for path in &paths {
                assert_eq!(
                    parsed.matches(
                        &FolderNames::of(&path.join("/")),
                        &mut DetectionBudget::default()
                    ),
                    Some(by_definition(&glob, path)),
                    "{glob:?} on {path:?}"
                );
            }
        }
    }

    #[test]
    fn a_glob_is_read_without_what_says_nothing() {
        let read = |glob: &str| WorkspaceGlob::parse(glob).map(|glob| glob.as_str().to_owned());

        assert_eq!(read(" ./apps/*/ ").as_deref(), Some("apps/*"));
        assert_eq!(read("a/**/**/**/b/**/**").as_deref(), Some("a/**/b/**"));
        assert_eq!(read("*/*").as_deref(), Some("*/*"), "only `**` collapses");
        assert_eq!(read(" "), None);
        assert_eq!(read("./"), None);
    }

    #[test]
    fn a_glob_is_searched_from_its_literal_folder() {
        let base = |glob: &str| WorkspaceGlob::parse(glob).expect("a glob").base_dir();

        assert_eq!(base("apps/*"), "apps");
        assert_eq!(base("libs/ui/**"), "libs/ui");
        assert_eq!(base("*"), "");
        assert_eq!(base("tools"), "tools");
    }

    #[test]
    fn matching_stops_when_the_steps_run_out() {
        let mut budget = DetectionBudget::default();
        budget.spend(
            DetectionLimit::GlobSteps,
            DetectionLimit::GlobSteps.allowed() - 3,
        );
        let glob = WorkspaceGlob::parse("apps/*").expect("a glob");

        assert_eq!(
            glob.matches(&FolderNames::of("apps/web"), &mut budget),
            None
        );
        assert_eq!(
            budget.reached().collect::<Vec<_>>(),
            [DetectionLimit::GlobSteps]
        );
    }
}

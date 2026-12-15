//! Scores how well a typed query matches a file, for "find file by name".
//!
//! The query's characters must appear in order (ignoring case) in the file's relative path.
//! Matches in the file name beat matches in folders; consecutive characters, word starts
//! (after `/ _ - .` or a lower→upper change) and a match at the start of the name score extra;
//! shorter paths win ties. `None` means no match. An empty query matches everything with 0.

const BASE: i64 = 1;
const CONSECUTIVE: i64 = 5;
const WORD_START: i64 = 8;
const IN_NAME: i64 = 4;
const NAME_START: i64 = 15;
const EXACT_NAME: i64 = 100;
const NAME_PREFIX: i64 = 40;

pub fn score(query: &str, relative_path: &str) -> Option<i64> {
    let query: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    if query.is_empty() {
        return Some(0);
    }
    let name_start = relative_path.rfind('/').map_or(0, |slash| slash + 1);
    let name = &relative_path[name_start..];
    let name_lower = name.to_lowercase();
    let query_text: String = query.iter().collect();

    let in_name = match_in(&query, name, 0);
    let in_path = match_in(&query, relative_path, name_start);
    let mut score = match (in_name, in_path) {
        (Some(name_score), _) => name_score + saturating_i64(query.len()) * IN_NAME,
        (None, Some(path_score)) => path_score,
        (None, None) => return None,
    };
    if name_lower == query_text {
        score += EXACT_NAME;
    } else if name_lower.starts_with(&query_text) {
        score += NAME_PREFIX;
    }
    // Shorter paths first among equals.
    score -= saturating_i64(relative_path.chars().count()) / 8;
    Some(score)
}

/// Greedy in-order match of `query` in `text`; `name_offset` is where the file name starts
/// (bytes), for the name-start bonus.
fn match_in(query: &[char], text: &str, name_offset: usize) -> Option<i64> {
    let mut score = 0;
    let mut wanted = query.iter().peekable();
    let mut previous: Option<char> = None;
    let mut previous_matched = false;
    for (offset, c) in text.char_indices() {
        let Some(&&next) = wanted.peek() else {
            break;
        };
        let matched = c.to_lowercase().eq(std::iter::once(next));
        if matched {
            score += BASE;
            if previous_matched {
                score += CONSECUTIVE;
            }
            if is_word_start(previous, c) {
                score += WORD_START;
            }
            if offset == name_offset {
                score += NAME_START;
            }
            wanted.next();
        }
        previous_matched = matched;
        previous = Some(c);
    }
    wanted.peek().is_none().then_some(score)
}

fn is_word_start(previous: Option<char>, c: char) -> bool {
    match previous {
        None => true,
        Some(p) => {
            matches!(p, '/' | '_' | '-' | '.' | ' ') || (p.is_lowercase() && c.is_uppercase())
        }
    }
}

/// A count as a score term (counts never come near `i64::MAX`).
fn saturating_i64(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    fn score(query: &str, path: &str) -> Option<i64> {
        super::score(query, path)
    }

    #[test]
    fn characters_must_appear_in_order() {
        assert!(score("mnrs", "src/main.rs").is_some());
        assert!(score("srm", "src/main.rs").is_some());
        assert!(score("xyz", "src/main.rs").is_none());
        assert!(score("sm", "main.rs").is_none());
    }

    #[test]
    fn ignores_case_and_spaces() {
        assert!(score("MAIN rs", "src/main.rs").is_some());
    }

    #[test]
    fn an_empty_query_matches_everything() {
        assert_eq!(score("", "a/b.rs"), Some(0));
    }

    #[test]
    fn the_exact_file_name_wins() {
        let exact = score("main.rs", "src/main.rs").expect("match");
        let other = score("main.rs", "src/domain/main_rules.rs").expect("match");
        assert!(exact > other, "{exact} <= {other}");
    }

    #[test]
    fn a_match_in_the_name_beats_one_spread_over_folders() {
        let in_name = score("view", "src/ui/view.tsx").expect("match");
        let in_dirs = score("view", "vendor/iew/x.ts").expect("match");
        assert!(in_name > in_dirs, "{in_name} <= {in_dirs}");
    }

    #[test]
    fn shorter_paths_win_ties() {
        let short = score("index", "index.ts").expect("match");
        let long = score("index", "packages/some/deeply/nested/folder/index.ts").expect("match");
        assert!(short > long, "{short} <= {long}");
    }
}

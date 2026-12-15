//! Domain service: the name a session gets when the user gives it none — its provider and a
//! number ("Claude 1", "Codex 2"), the smallest one no open session of its project is named
//! with, so a name is never reused while its session is open.

use providers::ProviderKind;

use crate::domain::model::session_name::SessionName;

/// The next free default name for `provider`, given the names of the project's open
/// sessions.
pub fn next<'a>(
    provider: ProviderKind,
    taken: impl IntoIterator<Item = &'a SessionName>,
) -> SessionName {
    let taken: Vec<&str> = taken.into_iter().map(SessionName::as_str).collect();
    let label = match provider {
        ProviderKind::Claude => "Claude",
        ProviderKind::Codex => "Codex",
    };
    let mut number: u32 = 1;
    loop {
        let candidate = format!("{label} {number}");
        if !taken.contains(&candidate.as_str()) {
            return SessionName::default_name(candidate);
        }
        number = number.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(names: &[&str]) -> Vec<SessionName> {
        names
            .iter()
            .map(|name| SessionName::new(name).expect("valid"))
            .collect()
    }

    #[test]
    fn the_first_session_of_a_provider_is_number_one() {
        assert_eq!(next(ProviderKind::Claude, &names(&[])).as_str(), "Claude 1");
        assert_eq!(
            next(ProviderKind::Codex, &names(&["Claude 1"])).as_str(),
            "Codex 1"
        );
    }

    #[test]
    fn a_name_in_use_is_skipped_and_a_freed_one_is_taken_again() {
        let open = names(&["Claude 1", "Claude 3", "Fix login"]);

        assert_eq!(next(ProviderKind::Claude, &open).as_str(), "Claude 2");
        assert_eq!(
            next(ProviderKind::Claude, &names(&["Claude 2"])).as_str(),
            "Claude 1"
        );
    }
}

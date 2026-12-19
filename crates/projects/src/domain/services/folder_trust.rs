//! Which project decides whether a folder is trusted (TECHNICAL.md §3.5 Folder trust).
//!
//! - A project decides for its root, its repository's worktrees and everything inside them.
//! - The closest folder wins: an untrusted project opened inside a trusted one stays untrusted.
//!   For one same folder, the project rooted there wins over one that only lists it as a
//!   worktree, and among those a trusted one wins (trust covers the repository's worktrees).
//! - Trust never reaches up: a worktree that holds the project's root (the project is a folder of
//!   its repository) is not covered, only what is in the project is.
//! - No project decides for any other folder: it is untrusted.

use std::cmp::Reverse;
use std::path::Path;

use crate::domain::types::trust_scope::TrustScope;

/// The scope that decides about `folder` (canonical); `None` when it is in no project.
pub fn deciding<'a>(folder: &Path, scopes: &'a [TrustScope]) -> Option<&'a TrustScope> {
    scopes
        .iter()
        .flat_map(|scope| covering(folder, scope).map(move |claim| (claim, scope)))
        .max_by_key(|((depth, is_root), scope)| {
            (*depth, *is_root, scope.trusted, Reverse(scope.project_id))
        })
        .map(|(_, scope)| scope)
}

/// Every folder of `scope` that holds `folder`: its depth and whether it is the project's root.
fn covering<'a>(
    folder: &'a Path,
    scope: &'a TrustScope,
) -> impl Iterator<Item = (usize, bool)> + 'a {
    let worktrees = scope
        .worktrees
        .iter()
        .filter(|worktree| !shared::is_within(&scope.root, worktree));
    std::iter::once((&scope.root, true))
        .chain(worktrees.map(|worktree| (worktree, false)))
        .filter(|(covered, _)| shared::is_within(folder, covered))
        .map(|(covered, is_root)| (covered.components().count(), is_root))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::domain::model::project::ProjectId;

    fn scope(root: &str, worktrees: &[&str], trusted: bool) -> TrustScope {
        TrustScope {
            project_id: ProjectId::new(),
            root: PathBuf::from(root),
            worktrees: worktrees.iter().map(PathBuf::from).collect(),
            trusted,
        }
    }

    fn trusted(folder: &str, scopes: &[TrustScope]) -> Option<bool> {
        deciding(Path::new(folder), scopes).map(|scope| scope.trusted)
    }

    #[test]
    fn a_project_decides_for_its_root_its_worktrees_and_what_is_inside() {
        let scopes = [scope("/work/app", &["/work/app", "/work/app-fix"], true)];

        assert_eq!(trusted("/work/app", &scopes), Some(true));
        assert_eq!(trusted("/work/app/packages/ui", &scopes), Some(true));
        assert_eq!(trusted("/work/app-fix/src", &scopes), Some(true));
        assert_eq!(trusted("/work/application", &scopes), None);
        assert_eq!(trusted("/work", &scopes), None);
    }

    #[test]
    fn an_untrusted_project_inside_a_trusted_one_stays_untrusted() {
        let scopes = [
            scope("/work", &[], true),
            scope("/work/cloned", &["/work/cloned", "/work/cloned-fix"], false),
        ];

        assert_eq!(trusted("/work/mine", &scopes), Some(true));
        assert_eq!(trusted("/work/cloned/src", &scopes), Some(false));
        assert_eq!(trusted("/work/cloned-fix", &scopes), Some(false));
    }

    #[test]
    fn a_project_rooted_in_a_folder_decides_over_the_ones_that_list_it_as_a_worktree() {
        let main = scope("/work/app", &["/work/app", "/work/app-fix"], true);
        let fix = scope("/work/app-fix", &["/work/app", "/work/app-fix"], false);

        for scopes in [[main.clone(), fix.clone()], [fix, main]] {
            assert_eq!(trusted("/work/app", &scopes), Some(true));
            assert_eq!(trusted("/work/app-fix/src", &scopes), Some(false));
        }
    }

    #[test]
    fn a_worktree_of_a_trusted_project_is_trusted_though_an_untrusted_one_lists_it_too() {
        let listed = ["/work/app", "/work/app-fix", "/work/app-other"];
        let main = scope("/work/app", &listed, true);
        let fix = scope("/work/app-fix", &listed, false);

        for scopes in [[main.clone(), fix.clone()], [fix, main]] {
            assert_eq!(trusted("/work/app-other", &scopes), Some(true));
        }
    }

    #[test]
    fn trusting_a_folder_of_a_repository_does_not_trust_the_rest_of_it() {
        let scopes = [scope(
            "/work/mono/api",
            &["/work/mono", "/work/mono-fix"],
            true,
        )];

        assert_eq!(trusted("/work/mono/api/src", &scopes), Some(true));
        assert_eq!(trusted("/work/mono-fix/api", &scopes), Some(true));
        assert_eq!(trusted("/work/mono", &scopes), None);
        assert_eq!(trusted("/work/mono/web", &scopes), None);
    }

    #[test]
    fn the_oldest_project_answers_for_a_worktree_of_several_equal_ones() {
        let older = scope("/work/app", &["/work/shared"], false);
        let newer = scope("/work/app-fix", &["/work/shared"], false);

        let decided = deciding(Path::new("/work/shared"), &[newer, older.clone()]).cloned();

        assert_eq!(decided, Some(older));
    }
}

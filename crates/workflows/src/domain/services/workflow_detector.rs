//! Recognizes the convention a repository follows, so Artifacts works without any setup. Pure:
//! it asks a probe about a few known folders and reads nothing itself.

use crate::domain::types::workflow_preset::WorkflowPreset;

/// One convention: its preset, the folder its feature (or ticket) folders are in and the file
/// names one of them must hold.
struct Convention {
    preset: WorkflowPreset,
    dir: &'static str,
    files: &'static [&'static str],
}

/// In order of precedence when a repository shows more than one.
const CONVENTIONS: [Convention; 3] = [
    Convention {
        preset: WorkflowPreset::SpecKit,
        dir: "specs",
        files: &["spec.md", "plan.md", "tasks.md"],
    },
    Convention {
        preset: WorkflowPreset::Kiro,
        dir: ".kiro/specs",
        files: &["requirements.md", "design.md", "tasks.md"],
    },
    Convention {
        preset: WorkflowPreset::Sdd,
        dir: ".CHANGELOG",
        files: &["PLAN.md"],
    },
];

/// The folders (relative to the root) the conventions live in.
pub(crate) fn search_dirs() -> impl Iterator<Item = &'static str> {
    CONVENTIONS.iter().map(|convention| convention.dir)
}

/// The first convention, in order of precedence, for which `holds(dir, files)` says some
/// folder directly in `dir` holds one of `files` directly inside: `specs/<feature>/` with
/// `spec.md`, `plan.md` or `tasks.md` → Spec Kit; `.kiro/specs/<feature>/` with
/// `requirements.md`, `design.md` or `tasks.md` → Kiro; `.CHANGELOG/<id>/PLAN.md` → SDD.
/// Conventions after the one found are not asked about.
pub(crate) fn detect(mut holds: impl FnMut(&str, &[&str]) -> bool) -> Option<WorkflowPreset> {
    CONVENTIONS
        .iter()
        .find(|convention| holds(convention.dir, convention.files))
        .map(|convention| convention.preset)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `holds` over a listing of `files` (relative, `/`-separated).
    fn detect(files: &[&str]) -> Option<WorkflowPreset> {
        super::detect(|dir, names| {
            files.iter().any(|file| {
                let Some(rest) = file
                    .strip_prefix(dir)
                    .and_then(|rest| rest.strip_prefix('/'))
                else {
                    return false;
                };
                match rest.split_once('/') {
                    Some((folder, name)) => !folder.is_empty() && names.contains(&name),
                    None => false,
                }
            })
        })
    }

    #[test]
    fn recognizes_each_layout() {
        assert_eq!(
            detect(&["specs/001-photos/spec.md"]),
            Some(WorkflowPreset::SpecKit)
        );
        assert_eq!(
            detect(&["specs/002-chat/tasks.md"]),
            Some(WorkflowPreset::SpecKit)
        );
        assert_eq!(
            detect(&[".kiro/specs/login/requirements.md"]),
            Some(WorkflowPreset::Kiro)
        );
        assert_eq!(
            detect(&[".CHANGELOG/ABC-1/PLAN.md"]),
            Some(WorkflowPreset::Sdd)
        );
    }

    #[test]
    fn other_files_are_no_layout() {
        assert_eq!(detect(&[]), None);
        assert_eq!(detect(&["specs/readme.md", "specs/a/notes.md"]), None);
        assert_eq!(detect(&[".CHANGELOG/ABC-1/feature.md"]), None);
        assert_eq!(detect(&[".CHANGELOG/PLAN.md"]), None);
        assert_eq!(detect(&["specsx/a/spec.md", "docs/specs/a/spec.md"]), None);
        assert_eq!(detect(&["specs/a/b/spec.md"]), None);
    }

    #[test]
    fn spec_kit_then_kiro_then_sdd() {
        assert_eq!(
            detect(&[".CHANGELOG/A-1/PLAN.md", ".kiro/specs/x/design.md"]),
            Some(WorkflowPreset::Kiro)
        );
        assert_eq!(
            detect(&[".kiro/specs/x/design.md", "specs/x/plan.md"]),
            Some(WorkflowPreset::SpecKit)
        );
    }

    #[test]
    fn asks_about_one_folder_per_layout_and_stops_at_the_first_found() {
        let mut asked = Vec::new();
        let found = super::detect(|dir, names| {
            asked.push((dir.to_owned(), names.join(",")));
            dir == ".kiro/specs"
        });
        assert_eq!(found, Some(WorkflowPreset::Kiro));
        assert_eq!(
            asked,
            vec![
                ("specs".to_owned(), "spec.md,plan.md,tasks.md".to_owned()),
                (
                    ".kiro/specs".to_owned(),
                    "requirements.md,design.md,tasks.md".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn its_folders_are_one_per_layout() {
        let dirs: Vec<_> = search_dirs().collect();
        assert_eq!(dirs, vec!["specs", ".kiro/specs", ".CHANGELOG"]);
    }
}

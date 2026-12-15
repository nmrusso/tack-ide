//! Finds the packages of a JavaScript monorepo (pure: it gets the files' text): the folders
//! its `pnpm-workspace.yaml` or `package.json` `workspaces` declare (Turborepo's usual
//! `apps/*` and `packages/*` when it declares none), and each package's scripts.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::domain::model::detection_budget::DetectionBudget;
use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::model::workspace_glob::{FolderNames, WorkspaceGlob};
use crate::domain::services::run_detector;
use crate::domain::types::detected_kind::DetectedKind;
use crate::domain::types::detected_run::DetectedRun;
use crate::domain::types::detection_limit::DetectionLimit;
use crate::domain::types::folder_listing::FolderListing;
use crate::domain::types::package_manager::PackageManager;
use crate::domain::types::workspace_globs::WorkspaceGlobs;

/// How deep below a glob's literal folder `**` looks for packages.
const MAX_GLOB_DEPTH: usize = 6;
/// What a monorepo without declared workspaces but with `turbo.json` has.
const TURBO_DEFAULT_GLOBS: [&str; 2] = ["apps/*", "packages/*"];
/// Folders never searched for packages (dependencies).
const SKIPPED_DIRS: [&str; 1] = ["node_modules"];

/// The package globs of the monorepo: `pnpm-workspace.yaml` first, else `package.json`
/// `workspaces` (an array, or `{packages: [...]}`), else Turborepo's defaults when
/// `turbo.json` is there. Each once; those after `DetectionLimit::Globs` and those longer than
/// `DetectionLimit::GlobLength` are ignored.
pub fn globs(
    package_json: Option<&str>,
    pnpm_workspace: Option<&str>,
    has_turbo: bool,
    budget: &mut DetectionBudget,
) -> WorkspaceGlobs {
    let mut declared = pnpm_workspace.map(pnpm_packages).unwrap_or_default();
    if declared.is_empty() {
        declared = package_json.map(package_workspaces).unwrap_or_default();
    }
    if declared.is_empty() && has_turbo {
        declared = TURBO_DEFAULT_GLOBS.map(str::to_owned).to_vec();
    }
    let mut globs = WorkspaceGlobs::default();
    let mut seen = BTreeSet::new();
    for glob in &declared {
        if seen.contains(glob.as_str()) {
            continue;
        }
        if seen.len() == DetectionLimit::Globs.allowed() {
            budget.reach(DetectionLimit::Globs);
            break;
        }
        seen.insert(glob.as_str());
        if glob
            .chars()
            .nth(DetectionLimit::GlobLength.allowed())
            .is_some()
        {
            budget.reach(DetectionLimit::GlobLength);
            continue;
        }
        match glob.strip_prefix('!') {
            Some(excluded) => globs.exclude.extend(WorkspaceGlob::parse(excluded)),
            None => globs.include.extend(WorkspaceGlob::parse(glob)),
        }
    }
    globs
}

/// Whether `dir` (relative, `/`-separated) is one of the packages `globs` declare; `None` when
/// the budget has no steps left to tell.
pub fn is_package_dir(
    globs: &WorkspaceGlobs,
    dir: &str,
    budget: &mut DetectionBudget,
) -> Option<bool> {
    if dir.split('/').any(|part| SKIPPED_DIRS.contains(&part)) {
        return Some(false);
    }
    let folder = FolderNames::of(dir);
    let mut any_matches = |globs: &[WorkspaceGlob]| {
        for glob in globs {
            if glob.matches(&folder, budget)? {
                return Some(true);
            }
        }
        Some(false)
    };
    Some(any_matches(&globs.include)? && !any_matches(&globs.exclude)?)
}

/// The folders (relative to the monorepo's root, `/`-separated, sorted) of its packages: those
/// `globs` declare that have a `package.json`. Each glob is walked from its literal folder, as
/// deep as it reaches (`**`: `MAX_GLOB_DEPTH` folders), never into `node_modules`, until the
/// budget of one search is spent. `subdirs(dir)` lists the folders in `dir` and `exists(path)`
/// tells whether a file is there (both relative to the root; `""` is the root).
pub fn packages(
    globs: &WorkspaceGlobs,
    subdirs: impl Fn(&str) -> FolderListing,
    exists: impl Fn(&str) -> bool,
    budget: &mut DetectionBudget,
) -> BTreeSet<String> {
    budget.start_search();
    let mut packages = BTreeSet::new();
    for glob in &globs.include {
        let walked = walk(glob, &subdirs, budget, |dir, budget| {
            if is_package_dir(globs, dir, budget)? && exists(&joined(dir, "package.json")) {
                packages.insert(dir.to_owned());
            }
            Some(())
        });
        if walked.is_none() {
            break;
        }
    }
    packages
}

/// Visits the folders `glob` reaches (never the root), level by level; `None` when the budget
/// ended it.
fn walk(
    glob: &WorkspaceGlob,
    subdirs: impl Fn(&str) -> FolderListing,
    budget: &mut DetectionBudget,
    mut visit: impl FnMut(&str, &mut DetectionBudget) -> Option<()>,
) -> Option<()> {
    let base = glob.base_dir();
    let depth = if glob.as_str().contains("**") {
        MAX_GLOB_DEPTH
    } else {
        let named = base.split('/').filter(|part| !part.is_empty()).count();
        glob.as_str().split('/').count() - named
    };
    let mut level = vec![base];
    for step in 0..=depth {
        let mut next = Vec::new();
        for dir in level {
            budget.take(DetectionLimit::Folders)?;
            if !dir.is_empty() {
                visit(&dir, budget)?;
            }
            // More folders than one search looks into are never reached.
            if step == depth || next.len() > DetectionLimit::Folders.allowed() {
                continue;
            }
            budget.check(DetectionLimit::FolderEntries)?;
            let listing = subdirs(&dir);
            budget.spend(DetectionLimit::FolderEntries, listing.entries);
            next.extend(
                listing
                    .names
                    .iter()
                    .filter(|child| !SKIPPED_DIRS.contains(&child.as_str()))
                    .map(|child| joined(&dir, child)),
            );
        }
        level = next;
    }
    Some(())
}

/// The scripts of the package in `dir` (named after its `package.json` `name`, else its
/// folder): `<package>: <script>`, run in that folder, keyed `package@<dir>:<script>`.
pub fn package_scripts(
    dir: &str,
    package_json: &str,
    manager: PackageManager,
    budget: &mut DetectionBudget,
) -> Vec<DetectedRun> {
    let Ok(json) = serde_json::from_str::<Value>(package_json) else {
        return Vec::new();
    };
    let package = json
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim_start)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| dir.rsplit('/').next().unwrap_or(dir));
    let listable = |script: &str| {
        RunConfigurationKey::accepts(&["package@", dir, ":", script])
            && RunConfiguration::accepts_name(&[package, ": ", script])
    };
    run_detector::scripts(&json, listable, budget)
        .into_iter()
        .map(|(script, body)| DetectedRun {
            kind: DetectedKind::PackageScript,
            key: format!("package@{dir}:{script}"),
            name: format!("{package}: {script}"),
            command: manager.run_script(script),
            cwd: dir.to_owned(),
            port: run_detector::script_port(body),
        })
        .collect()
}

/// `child` of the relative folder `dir` (`""` is the root).
pub fn joined(dir: &str, child: &str) -> String {
    if dir.is_empty() {
        child.to_owned()
    } else {
        format!("{dir}/{child}")
    }
}

/// The `packages:` list of a `pnpm-workspace.yaml` (block or flow style; quotes removed).
fn pnpm_packages(yaml: &str) -> Vec<String> {
    let unquote = |item: &str| {
        let item = item.trim();
        item.trim_matches(|c| c == '\'' || c == '"').to_owned()
    };
    let mut lines = yaml.lines();
    let Some(head) = lines.by_ref().find(|line| line.starts_with("packages:")) else {
        return Vec::new();
    };
    let inline = head["packages:".len()..]
        .split('#')
        .next()
        .unwrap_or("")
        .trim();
    if let Some(flow) = inline
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return flow
            .split(',')
            .map(unquote)
            .filter(|i| !i.is_empty())
            .collect();
    }
    lines
        .map(|line| line.split(" #").next().unwrap_or(""))
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .take_while(|line| line.starts_with([' ', '\t', '-']))
        .filter_map(|line| line.trim_start().strip_prefix('-').map(unquote))
        .filter(|item| !item.is_empty())
        .collect()
}

/// `package.json` `workspaces`: an array of globs, or `{packages: [...]}` (Yarn).
fn package_workspaces(package_json: &str) -> Vec<String> {
    let Ok(json) = serde_json::from_str::<Value>(package_json) else {
        return Vec::new();
    };
    let Some(workspaces) = json.get("workspaces") else {
        return Vec::new();
    };
    workspaces
        .as_array()
        .or_else(|| workspaces.get("packages")?.as_array())
        .map(|globs| {
            globs
                .iter()
                .filter_map(|glob| glob.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(globs: &[WorkspaceGlob]) -> Vec<&str> {
        globs.iter().map(WorkspaceGlob::as_str).collect()
    }

    fn parsed(globs: &[&str]) -> Vec<WorkspaceGlob> {
        globs
            .iter()
            .filter_map(|glob| WorkspaceGlob::parse(glob))
            .collect()
    }

    fn declared(
        package_json: Option<&str>,
        pnpm_workspace: Option<&str>,
        has_turbo: bool,
    ) -> WorkspaceGlobs {
        let mut budget = DetectionBudget::default();
        globs(package_json, pnpm_workspace, has_turbo, &mut budget)
    }

    #[test]
    fn pnpm_workspace_globs_win_and_exclusions_are_kept_apart() {
        let yaml = "packages:\n  - 'apps/*'\n  - \"./packages/*/\" # libs\n  - '!packages/old'\n\
                    catalog:\n  react: ^19\n";

        let globs = declared(Some(r#"{"workspaces": ["x/*"]}"#), Some(yaml), true);

        assert_eq!(texts(&globs.include), ["apps/*", "packages/*"]);
        assert_eq!(texts(&globs.exclude), ["packages/old"]);
    }

    #[test]
    fn flow_style_pnpm_workspace() {
        let globs = declared(None, Some("packages: ['a/*', \"b\"]\n"), false);

        assert_eq!(texts(&globs.include), ["a/*", "b"]);
    }

    #[test]
    fn package_json_workspaces_as_array_or_object() {
        let array = declared(Some(r#"{"workspaces": ["apps/*"]}"#), None, false);
        let object = declared(
            Some(r#"{"workspaces": {"packages": ["libs/**"], "nohoist": ["x"]}}"#),
            None,
            false,
        );

        assert_eq!(texts(&array.include), ["apps/*"]);
        assert_eq!(texts(&object.include), ["libs/**"]);
    }

    #[test]
    fn turbo_without_workspaces_reads_apps_and_packages_and_nothing_declares_nothing() {
        assert_eq!(
            texts(&declared(Some("{}"), None, true).include),
            ["apps/*", "packages/*"]
        );
        assert!(declared(Some("{}"), None, false).include.is_empty());
    }

    #[test]
    fn package_dirs_match_the_globs_never_in_node_modules() {
        let globs = WorkspaceGlobs {
            include: parsed(&["apps/*", "services/**", "tools/web-?"]),
            exclude: parsed(&["apps/legacy"]),
        };

        let is_package_dir = |dir: &str| {
            is_package_dir(&globs, dir, &mut DetectionBudget::default()).expect("few steps")
        };
        assert!(is_package_dir("apps/web"));
        assert!(!is_package_dir("apps/web/sub"));
        assert!(!is_package_dir("apps/legacy"));
        assert!(is_package_dir("services/a/b/c"));
        assert!(is_package_dir("tools/web-1"));
        assert!(!is_package_dir("tools/web-12"));
        assert!(!is_package_dir("services/a/node_modules/dep"));
    }

    /// A tree of relative file paths; its folders are their parents.
    struct Tree(BTreeSet<String>);

    impl Tree {
        fn of(files: &[&str]) -> Self {
            Self(files.iter().map(|&file| file.to_owned()).collect())
        }

        fn subdirs(&self, dir: &str) -> FolderListing {
            let prefix = if dir.is_empty() {
                String::new()
            } else {
                format!("{dir}/")
            };
            let names: BTreeSet<String> = self
                .0
                .iter()
                .filter_map(|file| file.strip_prefix(&prefix))
                .filter_map(|rest| Some(rest.split_once('/')?.0.to_owned()))
                .collect();
            FolderListing {
                entries: names.len(),
                names: names.into_iter().collect(),
            }
        }

        fn packages(&self, include: &[&str], exclude: &[&str]) -> Vec<String> {
            let globs = WorkspaceGlobs {
                include: parsed(include),
                exclude: parsed(exclude),
            };
            packages(
                &globs,
                |dir| self.subdirs(dir),
                |path| self.0.contains(path),
                &mut DetectionBudget::default(),
            )
            .into_iter()
            .collect()
        }
    }

    #[test]
    fn packages_are_the_declared_folders_with_a_package_json_sorted() {
        let tree = Tree::of(&[
            "package.json",
            "apps/web/package.json",
            "apps/api/package.json",
            "apps/docs/README.md",
            "apps/web/src/nested/package.json",
            "packages/ui/package.json",
            "packages/legacy/package.json",
            "tools/x/package.json",
        ]);

        let found = tree.packages(&["apps/*", "packages/*"], &["packages/legacy"]);

        assert_eq!(found, ["apps/api", "apps/web", "packages/ui"]);
    }

    #[test]
    fn double_star_globs_look_deep_but_never_into_node_modules() {
        let tree = Tree::of(&[
            "services/a/package.json",
            "services/a/b/c/package.json",
            "services/a/node_modules/dep/package.json",
            "node_modules/x/package.json",
            "services/1/2/3/4/5/6/package.json",
            "services/1/2/3/4/5/6/7/package.json",
        ]);

        let found = tree.packages(&["services/**", "*"], &[]);

        assert_eq!(
            found,
            ["services/1/2/3/4/5/6", "services/a", "services/a/b/c"],
            "six folders below the literal one at most"
        );
    }

    #[test]
    fn a_literal_glob_is_one_package_and_the_root_never_is() {
        let tree = Tree::of(&["package.json", "tools/cli/package.json"]);

        assert_eq!(tree.packages(&["tools/cli"], &[]), ["tools/cli"]);
        assert!(tree.packages(&["tools"], &[]).is_empty());
        assert!(tree.packages(&["*"], &[]).is_empty());
    }

    #[test]
    fn the_search_stops_after_visiting_too_many_folders() {
        let asked = std::cell::Cell::new(0);
        let globs = WorkspaceGlobs {
            include: parsed(&["deep/**", "late"]),
            exclude: Vec::new(),
        };
        let mut budget = DetectionBudget::default();

        // Every folder has ten more below it, forever.
        let found = packages(
            &globs,
            |_| {
                asked.set(asked.get() + 1);
                FolderListing {
                    names: (0..10).map(|i| i.to_string()).collect(),
                    entries: 10,
                }
            },
            |_| true,
            &mut budget,
        );

        let most = DetectionLimit::Folders.allowed();
        assert!(asked.get() <= most, "asked {}", asked.get());
        assert_eq!(found.len(), most, "what was found so far");
        assert_eq!(
            budget.reached().collect::<Vec<_>>(),
            [DetectionLimit::Folders]
        );
    }

    #[test]
    fn the_search_stops_after_reading_too_many_entries() {
        let asked = std::cell::Cell::new(0);
        let globs = WorkspaceGlobs {
            include: parsed(&["deep/**"]),
            exclude: Vec::new(),
        };
        let mut budget = DetectionBudget::default();

        // Every folder has one more, and a crowd of files.
        packages(
            &globs,
            |_| {
                asked.set(asked.get() + 1);
                FolderListing {
                    names: vec!["a".to_owned(), "b".to_owned()],
                    entries: DetectionLimit::FolderEntries.allowed() / 4,
                }
            },
            |_| true,
            &mut budget,
        );

        assert_eq!(asked.get(), 4);
        assert_eq!(
            budget.reached().collect::<Vec<_>>(),
            [DetectionLimit::FolderEntries]
        );
    }

    #[test]
    fn too_many_globs_and_too_long_ones_are_ignored() {
        let longest = "a".repeat(DetectionLimit::GlobLength.allowed());
        let mut items = vec![format!("\"{longest}a\""), format!("\"{longest}\"")];
        items.extend((0..DetectionLimit::Globs.allowed()).map(|_| "\"same/*\"".to_owned()));
        let repeated = format!(r#"{{"workspaces": [{}]}}"#, items.join(","));
        items.extend((0..DetectionLimit::Globs.allowed()).map(|n| format!("\"p{n}\"")));
        let many = format!(r#"{{"workspaces": [{}]}}"#, items.join(","));
        let mut budget = DetectionBudget::default();

        let found = globs(Some(&repeated), None, false, &mut budget);
        assert_eq!(texts(&found.include), [longest.as_str(), "same/*"]);
        assert_eq!(
            budget.reached().collect::<Vec<_>>(),
            [DetectionLimit::GlobLength]
        );

        let found = globs(Some(&many), None, false, &mut budget);
        assert_eq!(found.include.len(), DetectionLimit::Globs.allowed() - 1);
        assert_eq!(
            budget.reached().collect::<Vec<_>>(),
            [DetectionLimit::Globs, DetectionLimit::GlobLength]
        );
    }

    #[test]
    fn a_package_whose_name_is_too_long_lists_nothing_and_takes_nothing() {
        let mut budget = DetectionBudget::default();
        let long = format!(
            r#"{{"name": "{}", "scripts": {{"dev": "x"}}}}"#,
            "n".repeat(RunConfiguration::MAX_NAME_LEN)
        );
        budget.spend(DetectionLimit::Runs, DetectionLimit::Runs.allowed() - 1);

        assert!(package_scripts("a", &long, PackageManager::Npm, &mut budget).is_empty());

        let other = r#"{"scripts": {"dev": "x", "lint": "x"}}"#;
        let found = package_scripts("b", other, PackageManager::Npm, &mut budget);
        assert_eq!(found.len(), 1, "what is left of the listing");
        assert_eq!(found[0].key, "package@b:dev");
    }

    #[test]
    fn a_package_s_scripts_are_named_after_it_and_run_in_its_folder() {
        let found = package_scripts(
            "apps/web",
            r#"{"name": "@acme/web", "scripts": {"build": "x", "dev": "next dev"}}"#,
            PackageManager::Pnpm,
            &mut DetectionBudget::default(),
        );
        let unnamed = package_scripts(
            "apps/api",
            r#"{"scripts": {"start": "x"}}"#,
            PackageManager::Npm,
            &mut DetectionBudget::default(),
        );

        assert_eq!(found[0].key, "package@apps/web:dev");
        assert_eq!(found[0].name, "@acme/web: dev");
        assert_eq!(found[0].cwd, "apps/web");
        assert_eq!(found[0].command, "pnpm run dev");
        assert_eq!(found[0].port, Some(("PORT".to_owned(), 3000)));
        assert_eq!(found[1].key, "package@apps/web:build");
        assert_eq!(unnamed[0].name, "api: start");
    }
}

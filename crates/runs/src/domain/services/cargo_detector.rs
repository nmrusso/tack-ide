//! Finds the binaries of a Cargo package or workspace (pure: it gets the files' text).

use std::collections::BTreeSet;

use crate::domain::model::detection_budget::DetectionBudget;
use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::services::workspace_detector::joined;
use crate::domain::types::cargo_manifest::CargoManifest;
use crate::domain::types::detected_kind::DetectedKind;
use crate::domain::types::detected_run::DetectedRun;
use crate::domain::types::detection_limit::DetectionLimit;
use crate::domain::types::folder_listing::FolderListing;
use crate::domain::types::package_manager::shell_word;

/// The members of the Cargo workspace whose root manifest is `root` (`crates/*` stays a
/// pattern), excluding `exclude`d ones, in order.
pub fn members(root: &str) -> Vec<String> {
    let Ok(manifest) = root.parse::<toml::Table>() else {
        return Vec::new();
    };
    let Some(workspace) = manifest.get("workspace").and_then(|w| w.as_table()) else {
        return Vec::new();
    };
    let strings = |key: &str| {
        workspace
            .get(key)
            .and_then(|value| value.as_array())
            .into_iter()
            .flatten()
            .filter_map(|item| item.as_str())
            .map(|item| item.trim_end_matches('/'))
    };
    let excluded: BTreeSet<&str> = strings("exclude").collect();
    strings("members")
        .filter(|member| !excluded.contains(member))
        .map(str::to_owned)
        .collect()
}

/// The folders (relative to the workspace's root) of its `members`, `dir/*` expanded one level,
/// in order and each once however it is spelled, until the budget of one search is spent. The
/// root is not one of them. Other patterns are skipped.
pub fn package_dirs(
    members: &[String],
    subdirs: impl Fn(&str) -> FolderListing,
    budget: &mut DetectionBudget,
) -> Vec<String> {
    budget.start_search();
    let mut dirs = Vec::new();
    let mut seen = BTreeSet::from([String::new()]);
    let mut expanded = BTreeSet::new();
    for member in members {
        if member.starts_with('/') {
            continue;
        }
        let (folder, is_parent) = match member.strip_suffix("/*") {
            Some(parent) => (parent, true),
            None => (member.as_str(), false),
        };
        let Some(folder) = plain_folder(folder) else {
            continue;
        };
        let found = if !is_parent {
            vec![folder]
        } else if expanded.insert(folder.clone()) {
            if budget.take(DetectionLimit::Folders).is_none()
                || budget.check(DetectionLimit::FolderEntries).is_none()
            {
                break;
            }
            let listing = subdirs(&folder);
            budget.spend(DetectionLimit::FolderEntries, listing.entries);
            listing
                .names
                .iter()
                .map(|child| joined(&folder, child))
                .collect()
        } else {
            Vec::new()
        };
        for dir in found {
            if seen.contains(&dir) {
                continue;
            }
            if budget.take(DetectionLimit::Folders).is_none() {
                return dirs;
            }
            seen.insert(dir.clone());
            dirs.push(dir);
        }
    }
    dirs
}

/// The relative `folder` without what says nothing (`./a//b/../c` is `a/c`); `None` when it
/// leaves the root or is a pattern. An absolute one is the caller's to skip.
fn plain_folder(folder: &str) -> Option<String> {
    if folder.contains(['*', '?', '[']) {
        return None;
    }
    let mut names = Vec::new();
    for name in folder.split('/') {
        match name {
            "" | "." => {}
            ".." => {
                names.pop()?;
            }
            name => names.push(name),
        }
    }
    Some(names.join("/"))
}

/// The binaries of the package of `manifest`, each run with `cargo run -p <package> --bin
/// <binary>`: the `[[bin]]` targets, `src/main.rs` (named after the package) and
/// `src/bin/*.rs`, unless `autobins = false`. Those whose key is in `seen` are skipped, and the
/// others join it.
pub fn binaries(
    manifest: &CargoManifest,
    seen: &mut BTreeSet<String>,
    budget: &mut DetectionBudget,
) -> Vec<DetectedRun> {
    let mut found = Vec::new();
    let Ok(table) = manifest.text.parse::<toml::Table>() else {
        return found;
    };
    let Some(package) = table.get("package").and_then(|p| p.as_table()) else {
        return found;
    };
    let Some(package_name) = package.get("name").and_then(|n| n.as_str()) else {
        return found;
    };
    let autobins = package
        .get("autobins")
        .and_then(toml::Value::as_bool)
        .unwrap_or(true);
    let declared = table
        .get("bin")
        .and_then(|bins| bins.as_array())
        .into_iter()
        .flatten()
        .filter_map(|bin| bin.get("name")?.as_str());
    let automatic = manifest
        .has_main
        .then_some(package_name)
        .into_iter()
        .chain(manifest.bin_files.iter().map(String::as_str))
        .filter(|_| autobins);
    for binary in declared.chain(automatic) {
        let is_main = binary == package_name;
        let listable = RunConfigurationKey::accepts(&["cargo:", package_name, "/", binary])
            && if is_main {
                RunConfiguration::accepts_name(&[binary])
            } else {
                RunConfiguration::accepts_name(&[package_name, ": ", binary])
            };
        if !listable {
            continue;
        }
        let key = format!("cargo:{package_name}/{binary}");
        if seen.contains(&key) {
            continue;
        }
        if found.len() == DetectionLimit::RunsOfManifest.allowed() {
            budget.reach(DetectionLimit::RunsOfManifest);
            break;
        }
        if budget.take(DetectionLimit::Runs).is_none() {
            break;
        }
        seen.insert(key.clone());
        found.push(DetectedRun {
            kind: DetectedKind::CargoBin,
            key,
            name: if is_main {
                binary.to_owned()
            } else {
                format!("{package_name}: {binary}")
            },
            command: format!(
                "cargo run -p {} --bin {}",
                shell_word(package_name),
                shell_word(binary)
            ),
            cwd: String::new(),
            port: None,
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_members_minus_excluded() {
        let root = r#"
            [workspace]
            members = ["crates/*", "apps/desktop/", "tools/x"]
            exclude = ["tools/x"]
        "#;
        assert_eq!(members(root), ["crates/*", "apps/desktop"]);
        assert!(members("[package]\nname = 'a'").is_empty());
    }

    /// The folders of `members`, where every folder has the folders `a` and `b`.
    fn dirs(members: &[&str], budget: &mut DetectionBudget) -> Vec<String> {
        let members: Vec<String> = members.iter().map(|&member| member.to_owned()).collect();
        package_dirs(
            &members,
            |_| FolderListing {
                names: vec!["a".to_owned(), "b".to_owned()],
                entries: 2,
            },
            budget,
        )
    }

    #[test]
    fn member_folders_are_listed_once_in_order_with_patterns_expanded() {
        let mut budget = DetectionBudget::default();

        assert_eq!(
            dirs(
                &["z", "crates/*", "crates/a", "apps/x", "*/y", "c?"],
                &mut budget
            ),
            ["z", "crates/a", "crates/b", "apps/x"]
        );
        assert_eq!(budget.reached().count(), 0);
    }

    #[test]
    fn a_folder_is_one_member_however_it_is_spelled_and_the_root_is_none() {
        let mut budget = DetectionBudget::default();

        assert_eq!(
            dirs(
                &[
                    "m", "./m", "m/.", "m//", "x/../m", "", ".", "./", "m/..", "../m", "/m", "/*"
                ],
                &mut budget
            ),
            ["m"]
        );
    }

    #[test]
    fn repeated_members_take_one_folder_of_the_budget() {
        let mut budget = DetectionBudget::default();
        let repeated = vec!["m"; DetectionLimit::Folders.allowed() * 2];
        let patterns = vec!["c/*"; DetectionLimit::Folders.allowed() * 2];

        assert_eq!(
            dirs(&[repeated, patterns, vec!["last"]].concat(), &mut budget),
            ["m", "c/a", "c/b", "last"]
        );
        assert_eq!(budget.reached().count(), 0);
    }

    #[test]
    fn expanded_folders_count_towards_the_search() {
        let most = DetectionLimit::Folders.allowed();
        let members: Vec<String> = (0..most).map(|n| format!("d{n}/*")).collect();
        let members: Vec<&str> = members.iter().map(String::as_str).collect();
        let mut budget = DetectionBudget::default();

        let found = dirs(&members, &mut budget);

        assert!(found.len() <= most, "{} folders", found.len());
        assert_eq!(
            budget.reached().collect::<Vec<_>>(),
            [DetectionLimit::Folders]
        );
    }

    #[test]
    fn the_binaries_of_each_package() {
        let manifests = [
            CargoManifest {
                text:
                    "[package]\nname = \"app\"\n[[bin]]\nname = \"tool\"\npath = \"src/tool.rs\"\n"
                        .to_owned(),
                has_main: true,
                bin_files: vec!["extra".to_owned()],
            },
            CargoManifest {
                text: "[package]\nname = \"lib\"\n".to_owned(),
                has_main: false,
                bin_files: Vec::new(),
            },
            CargoManifest {
                text: "[package]\nname = \"quiet\"\nautobins = false\n".to_owned(),
                has_main: true,
                bin_files: Vec::new(),
            },
        ];
        let mut seen = BTreeSet::new();
        let mut budget = DetectionBudget::default();

        let found: Vec<DetectedRun> = manifests
            .iter()
            .chain(&manifests)
            .flat_map(|manifest| binaries(manifest, &mut seen, &mut budget))
            .collect();

        let keys: Vec<&str> = found.iter().map(|run| run.key.as_str()).collect();
        assert_eq!(keys, ["cargo:app/tool", "cargo:app/app", "cargo:app/extra"]);
        assert_eq!(found[1].command, "cargo run -p app --bin app");
        assert_eq!(found[1].name, "app");
        assert_eq!(found[0].name, "app: tool");
    }

    #[test]
    fn a_name_too_long_to_be_listed_is_skipped_and_takes_nothing() {
        let long = "n".repeat(RunConfiguration::MAX_NAME_LEN + 1);
        let package = |name: &str| CargoManifest {
            text: format!("[package]\nname = \"{name}\"\n"),
            has_main: true,
            bin_files: vec![long.clone(), "seed".to_owned()],
        };
        let mut seen = BTreeSet::new();
        let mut budget = DetectionBudget::default();

        assert!(binaries(&package(&long), &mut seen, &mut budget).is_empty());
        assert!(seen.is_empty());
        let keys: Vec<String> = binaries(&package("app"), &mut seen, &mut budget)
            .into_iter()
            .map(|run| run.key)
            .collect();
        assert_eq!(keys, ["cargo:app/app", "cargo:app/seed"]);
    }

    #[test]
    fn a_manifest_lists_a_bounded_number_of_binaries() {
        let most = DetectionLimit::RunsOfManifest.allowed();
        let manifest = CargoManifest {
            text: "[package]\nname = \"app\"\n".to_owned(),
            has_main: true,
            bin_files: (0..most).map(|n| format!("b{n}")).collect(),
        };
        let mut budget = DetectionBudget::default();

        let found = binaries(&manifest, &mut BTreeSet::new(), &mut budget);

        assert_eq!(found.len(), most);
        assert_eq!(
            budget.reached().collect::<Vec<_>>(),
            [DetectionLimit::RunsOfManifest]
        );
    }
}

//! Finds run configurations in a worktree's files (pure: it gets their text): `package.json`
//! scripts, Makefile targets and Docker Compose files (Cargo binaries: `cargo_detector`).

use std::collections::BTreeSet;

use serde_json::Value;

use crate::domain::model::detection_budget::DetectionBudget;
use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::model::run_configuration_key::RunConfigurationKey;
use crate::domain::types::detected_kind::DetectedKind;
use crate::domain::types::detected_run::DetectedRun;
use crate::domain::types::detection_limit::DetectionLimit;
use crate::domain::types::package_manager::{PackageManager, shell_word};

/// Scripts most likely to be "the program", listed first.
const PREFERRED_SCRIPTS: [&str; 5] = ["dev", "start", "serve", "preview", "watch"];
/// npm lifecycle scripts: run by the package manager, not by hand.
const LIFECYCLE_SCRIPTS: [&str; 9] = [
    "install",
    "preinstall",
    "postinstall",
    "prepare",
    "prepublish",
    "prepublishOnly",
    "prepack",
    "postpack",
    "dependencies",
];
/// Docker Compose files, in the order Compose itself looks for them.
pub const COMPOSE_FILES: [&str; 4] = [
    "compose.yaml",
    "compose.yml",
    "docker-compose.yaml",
    "docker-compose.yml",
];
/// Makefile names, in the order `make` looks for them.
pub const MAKEFILES: [&str; 3] = ["GNUmakefile", "makefile", "Makefile"];
const MAX_MAKE_TARGETS: usize = 50;

/// The scripts of the root's `package_json`, run with `manager` (`scripts` says which).
pub fn package_scripts(
    package_json: &str,
    manager: PackageManager,
    budget: &mut DetectionBudget,
) -> Vec<DetectedRun> {
    let Ok(json) = serde_json::from_str(package_json) else {
        return Vec::new();
    };
    let listable = |script: &str| {
        RunConfigurationKey::accepts(&["package:", script])
            && RunConfiguration::accepts_name(&[script])
    };
    scripts(&json, listable, budget)
        .into_iter()
        .map(|(script, body)| DetectedRun {
            kind: DetectedKind::PackageScript,
            key: format!("package:{script}"),
            name: script.to_owned(),
            command: manager.run_script(script),
            cwd: String::new(),
            port: script_port(body),
        })
        .collect()
}

/// The scripts of a `package.json`, name and body (preferred ones first, then by name), except
/// lifecycle ones, `pre`/`post` hooks of another script and those that are not `listable`, at
/// most `DetectionLimit::RunsOfManifest`.
pub fn scripts<'a>(
    package_json: &'a Value,
    listable: impl Fn(&str) -> bool,
    budget: &mut DetectionBudget,
) -> Vec<(&'a str, &'a str)> {
    let Some(scripts) = package_json.get("scripts").and_then(Value::as_object) else {
        return Vec::new();
    };
    let is_hook = |name: &str| {
        ["pre", "post"].iter().any(|prefix| {
            name.strip_prefix(prefix)
                .is_some_and(|base| !base.is_empty() && scripts.contains_key(base))
        })
    };
    let mut found: Vec<(&str, &str)> = scripts
        .iter()
        .filter_map(|(name, body)| Some((name.as_str(), body.as_str()?)))
        .filter(|(name, _)| listable(name) && !LIFECYCLE_SCRIPTS.contains(name) && !is_hook(name))
        .collect();
    found.sort_by_key(|&(name, _)| {
        let preferred = PREFERRED_SCRIPTS
            .iter()
            .position(|script| *script == name)
            .unwrap_or(PREFERRED_SCRIPTS.len());
        (preferred, name)
    });
    if found.len() > DetectionLimit::RunsOfManifest.allowed() {
        budget.reach(DetectionLimit::RunsOfManifest);
        found.truncate(DetectionLimit::RunsOfManifest.allowed());
    }
    let listed = found
        .iter()
        .take_while(|_| budget.take(DetectionLimit::Runs).is_some())
        .count();
    found.truncate(listed);
    found
}

/// The port variable of a script known to read one (Next.js, Create React App, Nuxt), with its
/// default port.
pub fn script_port(body: &str) -> Option<(String, u16)> {
    reads_port(body).then(|| ("PORT".to_owned(), 3000))
}

/// The explicit targets of a Makefile (`name:` at the start of a line), in order, without
/// special (`.PHONY`), pattern (`%`) or variable targets and assignments (`:=`, `::=`).
pub fn make_targets(makefile: &str) -> Vec<DetectedRun> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for line in makefile.lines() {
        if line.starts_with(['\t', ' ', '#', '.']) {
            continue;
        }
        let Some((head, rest)) = line.split_once(':') else {
            continue;
        };
        if rest.starts_with('=') || rest.starts_with(":=") || head.contains('=') {
            continue;
        }
        for target in head.split_whitespace() {
            let plain = target
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c));
            let listable = plain
                && !target.starts_with('.')
                && RunConfigurationKey::accepts(&["make:", target])
                && RunConfiguration::accepts_name(&["make ", target]);
            if !listable || !seen.insert(target) {
                continue;
            }
            found.push(DetectedRun {
                kind: DetectedKind::MakeTarget,
                key: format!("make:{target}"),
                name: format!("make {target}"),
                command: format!("make {}", shell_word(target)),
                cwd: String::new(),
                port: None,
            });
            if found.len() == MAX_MAKE_TARGETS {
                return found;
            }
        }
    }
    found
}

/// `docker compose -f <file> up` for a Compose file of the worktree's root.
pub fn compose(file: &str) -> DetectedRun {
    DetectedRun {
        kind: DetectedKind::DockerCompose,
        key: format!("compose:{file}"),
        name: format!("docker compose up ({file})"),
        command: format!("docker compose -f {} up", shell_word(file)),
        cwd: String::new(),
        port: None,
    }
}

/// Whether a script's body runs a tool known to take its port from `PORT`.
fn reads_port(body: &str) -> bool {
    let words: Vec<&str> = body.split_whitespace().collect();
    words.windows(2).any(|pair| {
        matches!(
            pair,
            ["next", "dev" | "start"] | ["react-scripts", "start"] | ["nuxt" | "nuxi", "dev"]
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_scripts_preferred_first_without_hooks() {
        let json = r#"{"scripts": {
            "build": "vite build", "dev": "vite", "predev": "echo", "postinstall": "x",
            "lint": "eslint .", "start": "next start", "prebuild": "y"
        }}"#;

        let found = package_scripts(json, PackageManager::Pnpm, &mut DetectionBudget::default());

        let names: Vec<&str> = found.iter().map(|run| run.name.as_str()).collect();
        assert_eq!(names, ["dev", "start", "build", "lint"]);
        assert_eq!(found[0].key, "package:dev");
        assert_eq!(found[0].command, "pnpm run dev");
        assert_eq!(found[0].port, None, "vite picks its own port");
        assert_eq!(
            found[1].port,
            Some(("PORT".to_owned(), 3000)),
            "next reads PORT"
        );
    }

    #[test]
    fn a_broken_package_json_detects_nothing() {
        for json in ["{", "{}"] {
            let mut budget = DetectionBudget::default();
            assert!(package_scripts(json, PackageManager::Npm, &mut budget).is_empty());
        }
    }

    #[test]
    fn scripts_that_cannot_be_listed_leave_room_for_the_others() {
        let many = DetectionLimit::RunsOfManifest.allowed() + 100;
        let mut scripts: Vec<String> = (0..many)
            .map(|n| format!(r#""{}{n}": "x""#, "a".repeat(200)))
            .collect();
        scripts.extend((0..many).map(|n| format!(r#""b{n:04}": "x""#)));
        scripts.push(r#""dev": "x""#.to_owned());
        let json = format!(r#"{{"scripts": {{{}}}}}"#, scripts.join(","));
        let mut budget = DetectionBudget::default();

        let found = package_scripts(&json, PackageManager::Npm, &mut budget);

        assert_eq!(found.len(), DetectionLimit::RunsOfManifest.allowed());
        assert_eq!(found[0].name, "dev");
        assert_eq!(found[1].name, "b0000");
        assert_eq!(
            budget.reached().collect::<Vec<_>>(),
            [DetectionLimit::RunsOfManifest]
        );
    }

    #[test]
    fn make_targets_in_order_without_special_ones() {
        let makefile = "\
CC := gcc
.PHONY: all serve
all: build
build dist: deps
\tcc -o x
serve:
%.o: %.c
$(OUT): x
# comment: no
VAR ::= 1
serve: again
";
        let found = make_targets(makefile);
        let names: Vec<&str> = found.iter().map(|run| run.key.as_str()).collect();
        assert_eq!(names, ["make:all", "make:build", "make:dist", "make:serve"]);
        assert_eq!(found[3].command, "make serve");
    }

    #[test]
    fn a_compose_file_runs_with_compose_up() {
        let run = compose("compose.yaml");
        assert_eq!(run.key, "compose:compose.yaml");
        assert_eq!(run.command, "docker compose -f compose.yaml up");
    }
}

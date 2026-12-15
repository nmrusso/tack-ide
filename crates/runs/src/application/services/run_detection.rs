use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use projects::ProjectId;

use crate::application::ports::run_source_files::RunSourceFiles;
use crate::application::services::running_scans::RunningScans;
use crate::domain::model::detection_budget::DetectionBudget;
use crate::domain::model::run_configuration::RunConfiguration;
use crate::domain::services::cargo_detector;
use crate::domain::services::run_detector::{self, COMPOSE_FILES, MAKEFILES};
use crate::domain::services::workspace_detector::{self, joined};
use crate::domain::types::cargo_manifest::CargoManifest;
use crate::domain::types::detected_run::DetectedRun;
use crate::domain::types::detection_limit::DetectionLimit;
use crate::domain::types::package_manager::PackageManager;

/// Reads a worktree's files and finds its run configurations: `package.json` scripts (with
/// the package manager its lockfile tells) of the root and of every workspace package of a
/// monorepo (`pnpm-workspace.yaml`, `workspaces`, `turbo.json`; found by `workspace_detector`),
/// Cargo binaries of the root package and of the workspace members (`dir/*` members expanded
/// one level), Makefile targets and Compose files.
///
/// Showing a session is enough to run it on files nobody vouched for, so what it reads and finds
/// is bounded (`DetectionLimit`): manifests are parsed one by one, each package's once, and a
/// limit that is reached is logged and leaves what was found so far.
#[derive(Clone)]
pub(crate) struct RunDetection {
    files: Arc<dyn RunSourceFiles>,
    running: RunningScans,
}

impl RunDetection {
    pub(crate) fn new(files: Arc<dyn RunSourceFiles>) -> Self {
        Self {
            files,
            running: RunningScans::default(),
        }
    }

    pub(crate) fn detect(&self, project_id: ProjectId, worktree: &Path) -> Vec<RunConfiguration> {
        self.running
            .join(worktree, || self.scan(worktree))
            .into_iter()
            .filter_map(|detected| {
                let key = detected.key.clone();
                RunConfiguration::detected(project_id, detected)
                    .inspect_err(|error| tracing::debug!(%key, %error, "detected run skipped"))
                    .ok()
            })
            .collect()
    }

    fn scan(&self, worktree: &Path) -> Vec<DetectedRun> {
        let mut budget = DetectionBudget::default();
        let mut found = self.package_scripts(worktree, &mut budget);
        found.extend(self.cargo_binaries(worktree, &mut budget));
        if let Some(makefile) = MAKEFILES
            .iter()
            .find_map(|name| self.read(worktree, name, &mut budget))
        {
            found.extend(run_detector::make_targets(&makefile));
        }
        found.extend(
            COMPOSE_FILES
                .iter()
                .filter(|name| self.files.exists(worktree, name))
                .map(|name| run_detector::compose(name)),
        );
        for limit in budget.reached() {
            tracing::info!(
                worktree = %worktree.display(),
                %limit,
                "run detection left something out"
            );
        }
        found
    }

    fn package_scripts(&self, worktree: &Path, budget: &mut DetectionBudget) -> Vec<DetectedRun> {
        let package_json = self.read(worktree, "package.json", budget);
        let pnpm_workspace = self.read(worktree, "pnpm-workspace.yaml", budget);
        if package_json.is_none() && pnpm_workspace.is_none() {
            return Vec::new();
        }
        let manager = PackageManager::from_lockfiles(|name| self.files.exists(worktree, name));
        let mut found = package_json
            .as_deref()
            .map(|json| run_detector::package_scripts(json, manager, budget))
            .unwrap_or_default();
        let globs = workspace_detector::globs(
            package_json.as_deref(),
            pnpm_workspace.as_deref(),
            self.files.exists(worktree, "turbo.json"),
            budget,
        );
        let dirs = workspace_detector::packages(
            &globs,
            |dir| self.files.subdirs(worktree, dir),
            |path| self.files.exists(worktree, path),
            budget,
        );
        self.each_package(
            worktree,
            dirs,
            "package.json",
            budget,
            |dir, json, budget| {
                found.extend(workspace_detector::package_scripts(
                    dir, &json, manager, budget,
                ));
            },
        );
        found
    }

    fn cargo_binaries(&self, worktree: &Path, budget: &mut DetectionBudget) -> Vec<DetectedRun> {
        let Some(root) = self.read(worktree, "Cargo.toml", budget) else {
            return Vec::new();
        };
        let dirs = cargo_detector::package_dirs(
            &cargo_detector::members(&root),
            |dir| self.files.subdirs(worktree, dir),
            budget,
        );
        let mut seen = BTreeSet::new();
        let mut binaries = |dir: &str, text: String, budget: &mut DetectionBudget| {
            let manifest = self.cargo_manifest(worktree, dir, text, budget);
            cargo_detector::binaries(&manifest, &mut seen, budget)
        };
        let mut found = binaries("", root, budget);
        self.each_package(worktree, dirs, "Cargo.toml", budget, |dir, text, budget| {
            found.extend(binaries(dir, text, budget));
        });
        found
    }

    fn cargo_manifest(
        &self,
        worktree: &Path,
        dir: &str,
        text: String,
        budget: &mut DetectionBudget,
    ) -> CargoManifest {
        let bin_files = if budget.check(DetectionLimit::FolderEntries).is_some() {
            let listing = self.files.files(worktree, &joined(dir, "src/bin"));
            budget.spend(DetectionLimit::FolderEntries, listing.entries);
            listing.names
        } else {
            Vec::new()
        };
        CargoManifest {
            text,
            has_main: self.files.exists(worktree, &joined(dir, "src/main.rs")),
            bin_files: bin_files
                .iter()
                .filter_map(|name| name.strip_suffix(".rs").map(str::to_owned))
                .collect(),
        }
    }

    /// Gives `found` the `manifest` of each of the packages in `dirs`, one at a time and each
    /// folder once (links to it are the same one; the root was read already), until the budget
    /// is spent.
    fn each_package(
        &self,
        worktree: &Path,
        dirs: impl IntoIterator<Item = String>,
        manifest: &str,
        budget: &mut DetectionBudget,
        mut found: impl FnMut(&str, String, &mut DetectionBudget),
    ) {
        let mut seen: BTreeSet<_> = self.files.folder(worktree, "").into_iter().collect();
        for dir in dirs {
            let path = joined(&dir, manifest);
            if !self.files.exists(worktree, &path) {
                continue;
            }
            let Some(folder) = self.files.folder(worktree, &dir) else {
                continue;
            };
            if seen.contains(&folder) {
                continue;
            }
            if budget.take(DetectionLimit::Packages).is_none()
                || budget.check(DetectionLimit::ManifestBytes).is_none()
                || budget.check(DetectionLimit::Runs).is_none()
            {
                return;
            }
            seen.insert(folder);
            if let Some(text) = self.read(worktree, &path, budget) {
                found(&dir, text, budget);
            }
        }
    }

    /// The text of a manifest, unless those read already spent the budget.
    fn read(&self, worktree: &Path, path: &str, budget: &mut DetectionBudget) -> Option<String> {
        budget.check(DetectionLimit::ManifestBytes)?;
        let text = self.files.read(worktree, path)?;
        budget.spend(DetectionLimit::ManifestBytes, text.len());
        Some(text)
    }
}

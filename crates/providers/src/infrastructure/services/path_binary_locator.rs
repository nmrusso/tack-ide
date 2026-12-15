use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use process::{BoundedCommand, BoundedCommandError, resolve_on_path};
use shared::ProcessEnvironment;

use crate::domain::services::binary_locator::BinaryLocator;
use crate::domain::types::version_probe_error::VersionProbeError;

/// `BinaryLocator` over a `PATH`-style search path and real processes.
///
/// `--version` runs with the search path as its `PATH`, bounded by `timeout` in its own process
/// group (no stdin, stderr discarded). If it has not exited and closed its output in time, the
/// whole group is killed (a script's children included) and the probe reports `TimedOut`.
/// The search path is the `PATH` of a `ProcessEnvironment`, read at each lookup (the user's
/// login-shell environment may be resolved after the app started).
pub(crate) struct PathBinaryLocator {
    environment: Arc<dyn ProcessEnvironment>,
    timeout: Duration,
}

impl PathBinaryLocator {
    pub(crate) fn new(environment: Arc<dyn ProcessEnvironment>, timeout: Duration) -> Self {
        Self {
            environment,
            timeout,
        }
    }
}

impl BinaryLocator for PathBinaryLocator {
    fn locate(&self, program: &str) -> Option<PathBuf> {
        resolve_on_path(Path::new(program), self.environment.as_ref()).ok()
    }

    fn version(&self, binary: &Path) -> Result<String, VersionProbeError> {
        let mut probe = BoundedCommand::new(binary, self.timeout);
        probe
            .arg("--version")
            // A script CLI finds its interpreter (`#!/usr/bin/env node`) on the same search path.
            .env("PATH", self.environment.path())
            .discard_stderr();
        let output = probe.run().map_err(|error| match error {
            BoundedCommandError::TimedOut(timeout) => VersionProbeError::TimedOut {
                millis: timeout.as_millis(),
            },
            BoundedCommandError::Start(cause) => VersionProbeError::CannotStart(cause),
            BoundedCommandError::Output(cause) => VersionProbeError::OutputUnreadable(cause),
        })?;
        if !output.status.success() {
            return Err(VersionProbeError::Exited(output.status.to_string()));
        }
        first_line(&output.stdout).ok_or(VersionProbeError::NoOutput)
    }
}

/// The first non-blank line of `stdout`, trimmed.
fn first_line(stdout: &[u8]) -> Option<String> {
    String::from_utf8_lossy(stdout)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
}

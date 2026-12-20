use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use shared::Timestamp;

use crate::domain::services::provider_session_locator::ProviderSessionLocator;
use crate::domain::types::provider_kind::ProviderKind;
use crate::infrastructure::mappers::civil_date::CivilDate;
use crate::infrastructure::mappers::rollout_session_meta::RolloutSessionMeta;

/// How often the sessions folder is scanned while waiting.
const POLL: Duration = Duration::from_millis(250);
/// The first line holds the session's metadata (instructions included); more is not one.
const MAX_FIRST_LINE: u64 = 4 * 1024 * 1024;
/// Codex names its day folders in local time: look one day around the UTC dates.
const DAY_MILLIS: i64 = 86_400_000;
/// At most this many day folders per scan.
const MAX_DAYS: i64 = 7;
/// A file last written this long before the launch cannot be the launch's session.
const MTIME_SLACK: Duration = Duration::from_secs(2);

/// `ProviderSessionLocator` on Codex's rollout files: `<sessions_dir>/YYYY/MM/DD/rollout-*.jsonl`
/// (`sessions_dir` is `$CODEX_HOME/sessions`, `~/.codex/sessions` by default). Only the first
/// line of each file is read (its `session_meta`): the session matches when its `cwd` is the
/// launch's and it started at or after the launch (compared to the second: Codex may write
/// whole seconds). Polls every 250 ms until `timeout`. Never writes anything.
///
/// Without a folder (`disabled`) nothing is ever found; Claude has nothing to discover.
pub(crate) struct CodexRolloutLocator {
    sessions_dir: Option<PathBuf>,
    timeout: Duration,
}

impl CodexRolloutLocator {
    pub(crate) fn new(sessions_dir: PathBuf, timeout: Duration) -> Self {
        Self {
            sessions_dir: Some(sessions_dir),
            timeout,
        }
    }

    pub(crate) fn disabled() -> Self {
        Self {
            sessions_dir: None,
            timeout: Duration::ZERO,
        }
    }
}

impl ProviderSessionLocator for CodexRolloutLocator {
    fn wait_for_session(
        &self,
        kind: ProviderKind,
        cwd: &Path,
        started_after: Timestamp,
        exclude: &[String],
    ) -> Option<String> {
        if kind != ProviderKind::Codex {
            return None;
        }
        let sessions_dir = self.sessions_dir.as_deref()?;
        let mut scan = Scan {
            sessions_dir,
            cwd,
            // Whole seconds: a start written without milliseconds is not "before" the launch.
            not_before: Timestamp::from_millis(started_after.as_millis().div_euclid(1_000) * 1_000),
            exclude,
            rejected: HashSet::new(),
        };
        let deadline = Instant::now() + self.timeout;
        loop {
            if let Some(found) = scan.run() {
                tracing::info!(provider_session_id = %found.id, cwd = %cwd.display(), "codex session found");
                return Some(found.id);
            }
            let now = Instant::now();
            if now >= deadline {
                tracing::debug!(cwd = %cwd.display(), "no codex session appeared in time");
                return None;
            }
            thread::sleep(POLL.min(deadline - now));
        }
    }
}

/// One wait: what it looks for and the files already known not to match.
struct Scan<'a> {
    sessions_dir: &'a Path,
    cwd: &'a Path,
    not_before: Timestamp,
    exclude: &'a [String],
    rejected: HashSet<PathBuf>,
}

impl Scan<'_> {
    /// The earliest matching session in the day folders around the launch and now.
    fn run(&mut self) -> Option<RolloutSessionMeta> {
        let first_day = self.not_before.as_millis() - DAY_MILLIS;
        let last_day = now_millis() + DAY_MILLIS;
        let first = CivilDate::of_millis(first_day).to_unix_days()?;
        let last = CivilDate::of_millis(last_day)
            .to_unix_days()?
            .min(first + MAX_DAYS);
        let mut best: Option<RolloutSessionMeta> = None;
        for day in first..=last {
            let folder = CivilDate::from_unix_days(day).folder_in(self.sessions_dir);
            let Ok(entries) = fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries.flatten() {
                let Some(meta) = self.candidate(&entry.path()) else {
                    continue;
                };
                if best
                    .as_ref()
                    .is_none_or(|best| (meta.started_at, &meta.id) < (best.started_at, &best.id))
                {
                    best = Some(meta);
                }
            }
        }
        best
    }

    fn candidate(&mut self, path: &Path) -> Option<RolloutSessionMeta> {
        if self.rejected.contains(path) || !is_rollout_file(path) {
            return None;
        }
        if self.written_before_the_launch(path) {
            self.rejected.insert(path.to_owned());
            return None;
        }
        // An unreadable or half-written first line may be complete on the next poll.
        let meta = RolloutSessionMeta::parse(&first_line(path)?)?;
        let matches = same_folder(&meta.cwd, self.cwd)
            && meta.started_at >= self.not_before
            && !self.exclude.contains(&meta.id);
        if matches {
            Some(meta)
        } else {
            self.rejected.insert(path.to_owned());
            None
        }
    }

    fn written_before_the_launch(&self, path: &Path) -> bool {
        let Ok(modified) = fs::metadata(path).and_then(|metadata| metadata.modified()) else {
            return false;
        };
        Timestamp::from_system_time(modified + MTIME_SLACK) < self.not_before
    }
}

#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "Codex names its rollouts exactly `rollout-*.jsonl`"
)]
fn is_rollout_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("rollout-") && name.ends_with(".jsonl"))
}

/// The first line when it is complete (ends with a newline), at most `MAX_FIRST_LINE` bytes.
fn first_line(path: &Path) -> Option<String> {
    let file = File::open(path).ok()?;
    let mut reader = BufReader::new(file.take(MAX_FIRST_LINE));
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    line.ends_with('\n').then_some(line)
}

fn now_millis() -> i64 {
    Timestamp::from_system_time(SystemTime::now()).as_millis()
}

/// Whether Codex's `cwd` is the session's folder (`shared::is_same_path`: case-free on Windows).
/// On Windows also when one is the other's plain form (`process::start_path`): a Codex started
/// through npm's `codex.cmd` runs in the plain form of a `\\?\` folder, which `cmd.exe` cannot use.
fn same_folder(reported: &Path, folder: &Path) -> bool {
    shared::is_same_path(reported, folder)
        || (cfg!(windows)
            && shared::is_same_path(&process::start_path(reported), &process::start_path(folder)))
}

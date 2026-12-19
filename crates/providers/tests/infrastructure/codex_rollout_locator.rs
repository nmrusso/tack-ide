//! `CodexRolloutLocator` through `wiring` (the `LocateProviderSession` query) on a temporary
//! sessions folder laid out as Codex does (`YYYY/MM/DD/rollout-*.jsonl`). The real
//! `~/.codex` is never read.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use providers::wiring::{
    ProviderHandlers, ProviderPorts, binary_locator, codex_home, codex_session_locator,
};
use providers::{LocateProviderSessionQuery, ProviderKind};
use shared::{FixedProcessEnvironment, Timestamp};
use test_support::{ScratchDir, TIMEOUT, scratch_dir};

const PROJECT: &str = "/work/app";
const FIRST: &str = "0199a213-81c0-7800-8aa1-bbab2a035a53";
const SECOND: &str = "0199a213-81c0-7800-8aa1-bbab2a035a54";

fn now_millis() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_millis(),
    )
    .expect("millis fit")
}

/// `millis` in UTC with `format` (`%Y`, `%m`, `%d`, `%H`, `%M`, `%S`), as `date -u` writes it;
/// computed here (H. Hinnant's `civil_from_days`) so it needs no `date` program.
fn utc(millis: i64, format: &str) -> String {
    let seconds = millis.div_euclid(1_000);
    let days = seconds.div_euclid(86_400);
    let of_day = seconds.rem_euclid(86_400);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format
        .replace("%Y", &format!("{year:04}"))
        .replace("%m", &format!("{month:02}"))
        .replace("%d", &format!("{day:02}"))
        .replace("%H", &format!("{:02}", of_day / 3_600))
        .replace("%M", &format!("{:02}", of_day % 3_600 / 60))
        .replace("%S", &format!("{:02}", of_day % 60))
}

#[test]
fn the_tests_utc_dates_are_dates_utc() {
    assert_eq!(utc(0, "%Y-%m-%dT%H:%M:%S"), "1970-01-01T00:00:00");
    assert_eq!(utc(951_782_400_000, "%Y/%m/%d"), "2000/02/29");
    assert_eq!(
        utc(1_798_761_599_999, "%Y-%m-%dT%H:%M:%S"),
        "2026-12-31T23:59:59"
    );
}

/// RFC 3339 with milliseconds, UTC.
fn iso(millis: i64) -> String {
    format!(
        "{}.{:03}Z",
        utc(millis, "%Y-%m-%dT%H:%M:%S"),
        millis.rem_euclid(1_000)
    )
}

fn meta_line(id: &str, cwd: &str, timestamp: &str) -> String {
    format!(
        r#"{{"timestamp":"{timestamp}","type":"session_meta","payload":{{"id":"{id}","timestamp":"{timestamp}","cwd":"{cwd}","originator":"codex_cli_rs"}}}}"#
    )
}

/// A Codex home whose sessions folder has rollout files written as Codex does.
struct Sessions {
    dir: ScratchDir,
}

impl Sessions {
    fn new() -> Self {
        Self { dir: scratch_dir() }
    }

    fn home(&self) -> PathBuf {
        self.dir.path().to_owned()
    }

    fn path(&self) -> PathBuf {
        self.home().join("sessions")
    }

    /// Writes `content` as `rollout-<name>.jsonl` in the day folder of `millis` (UTC).
    fn write(&self, millis: i64, name: &str, content: &str) -> PathBuf {
        let folder = self.path().join(utc(millis, "%Y/%m/%d"));
        fs::create_dir_all(&folder).expect("day folder");
        let path = folder.join(format!("rollout-{name}.jsonl"));
        fs::write(&path, content).expect("rollout written");
        path
    }

    fn session(&self, millis: i64, id: &str, cwd: &str) {
        self.write(
            millis,
            id,
            &format!(
                "{}\n{{\"type\":\"event_msg\"}}\n",
                meta_line(id, cwd, &iso(millis))
            ),
        );
    }

    fn handlers(&self, timeout: Duration) -> ProviderHandlers {
        ProviderHandlers::build(ProviderPorts {
            sessions: codex_session_locator(self.path(), timeout),
            ..ports_without_providers()
        })
    }

    fn locate(&self, started_after: i64, exclude: &[&str]) -> Option<String> {
        locate(
            &self.handlers(Duration::ZERO),
            ProviderKind::Codex,
            started_after,
            exclude,
        )
    }
}

/// The test defaults on an empty `PATH` (set, so the process's own is not searched).
fn ports_without_providers() -> ProviderPorts {
    ProviderPorts::with_defaults(binary_locator(
        Arc::new(FixedProcessEnvironment::new(vec![(
            "PATH".to_owned(),
            String::new(),
        )])),
        Duration::from_millis(100),
    ))
}

fn locate(
    handlers: &ProviderHandlers,
    kind: ProviderKind,
    started_after: i64,
    exclude: &[&str],
) -> Option<String> {
    handlers
        .locate_provider_session
        .handle(LocateProviderSessionQuery {
            kind,
            cwd: PathBuf::from(PROJECT),
            started_after: Timestamp::from_millis(started_after),
            exclude: exclude.iter().map(|id| (*id).to_owned()).collect(),
        })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn finds_the_codex_session_started_in_the_cwd_after_the_launch() {
    let sessions = Sessions::new();
    let launched = now_millis() - 5_000;
    sessions.session(launched + 300, FIRST, PROJECT);

    assert_eq!(sessions.locate(launched, &[]).as_deref(), Some(FIRST));
}

#[test]
fn ignores_other_folders_earlier_starts_excluded_ids_and_other_files() {
    let sessions = Sessions::new();
    let launched = now_millis() - 60_000;
    sessions.session(launched + 100, "elsewhere", "/work/other");
    sessions.session(launched - 10_000, "before", PROJECT);
    sessions.session(launched + 200, "taken", PROJECT);
    let day = sessions
        .write(launched + 300, "x", "")
        .parent()
        .expect("day folder")
        .to_owned();
    fs::write(
        day.join("notes-later.jsonl"),
        format!(
            "{}\n",
            meta_line("not-a-rollout", PROJECT, &iso(launched + 400))
        ),
    )
    .expect("other file");

    assert_eq!(sessions.locate(launched, &["taken"]), None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_earliest_matching_session_wins() {
    let sessions = Sessions::new();
    let launched = now_millis() - 60_000;
    sessions.session(launched + 2_000, SECOND, PROJECT);
    sessions.session(launched + 1_000, FIRST, PROJECT);

    assert_eq!(sessions.locate(launched, &[]).as_deref(), Some(FIRST));
    assert_eq!(sessions.locate(launched, &[FIRST]).as_deref(), Some(SECOND));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_start_written_in_whole_seconds_or_with_an_offset_is_compared_correctly() {
    let sessions = Sessions::new();
    // Launched 0.9 s into a second; Codex writes that same second without milliseconds.
    let second = (now_millis() - 30_000).div_euclid(1_000) * 1_000;
    let whole = format!("{}Z", utc(second, "%Y-%m-%dT%H:%M:%S"));
    sessions.write(
        second,
        FIRST,
        &format!("{}\n", meta_line(FIRST, PROJECT, &whole)),
    );
    assert_eq!(sessions.locate(second + 900, &[]).as_deref(), Some(FIRST));

    // The same instant written at +02:00 is still after the launch.
    let sessions = Sessions::new();
    let later = second + 2_000;
    let shifted = format!("{}.000+02:00", utc(later + 7_200_000, "%Y-%m-%dT%H:%M:%S"));
    sessions.write(
        later,
        SECOND,
        &format!("{}\n", meta_line(SECOND, PROJECT, &shifted)),
    );
    assert_eq!(sessions.locate(second, &[]).as_deref(), Some(SECOND));
    assert_eq!(sessions.locate(later + 1_000, &[]), None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reads_the_older_shape_with_the_fields_at_the_top_level() {
    let sessions = Sessions::new();
    let launched = now_millis() - 5_000;
    sessions.write(
        launched,
        FIRST,
        &format!(
            r#"{{"id":"{FIRST}","timestamp":"{}","cwd":"{PROJECT}","instructions":null}}
"#,
            iso(launched + 10)
        ),
    );

    assert_eq!(sessions.locate(launched, &[]).as_deref(), Some(FIRST));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn reads_the_recorded_first_line_of_codex_0_169() {
    let sessions = Sessions::new();
    let launched = now_millis() - 5_000;
    let recorded = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/infrastructure/fixtures/codex_0.169.0_session_meta.jsonl"),
    )
    .expect("fixture")
    .replace("{TIMESTAMP}", &iso(launched + 50))
    .replace("{CWD}", PROJECT);
    sessions.write(launched, FIRST, &recorded);

    assert_eq!(sessions.locate(launched, &[]).as_deref(), Some(FIRST));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_half_written_or_unreadable_first_line_is_not_a_session_yet() {
    let sessions = Sessions::new();
    let launched = now_millis() - 5_000;
    let line = meta_line(FIRST, PROJECT, &iso(launched + 10));
    let path = sessions.write(launched, FIRST, &line);
    assert_eq!(sessions.locate(launched, &[]), None);

    fs::write(&path, format!("{line}\n")).expect("line completed");
    assert_eq!(sessions.locate(launched, &[]).as_deref(), Some(FIRST));

    let garbage = Sessions::new();
    garbage.write(launched, SECOND, "not json\n");
    assert_eq!(garbage.locate(launched, &[]), None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_session_in_the_previous_day_folder_is_found() {
    // Codex names day folders in local time: around midnight the file may sit one day off.
    let sessions = Sessions::new();
    let launched = now_millis() - 5_000;
    let folder = sessions.path().join(utc(launched - 86_400_000, "%Y/%m/%d"));
    fs::create_dir_all(&folder).expect("day folder");
    fs::write(
        folder.join(format!("rollout-{FIRST}.jsonl")),
        format!("{}\n", meta_line(FIRST, PROJECT, &iso(launched + 10))),
    )
    .expect("rollout");

    assert_eq!(sessions.locate(launched, &[]).as_deref(), Some(FIRST));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn waits_for_the_file_to_appear_and_gives_up_after_its_timeout() {
    let sessions = Sessions::new();
    let launched = now_millis();
    let handlers = sessions.handlers(TIMEOUT);
    let writer = {
        let path = sessions.path();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(300));
            let folder = path.join(utc(launched, "%Y/%m/%d"));
            fs::create_dir_all(&folder).expect("day folder");
            fs::write(
                folder.join(format!("rollout-{FIRST}.jsonl")),
                format!("{}\n", meta_line(FIRST, PROJECT, &iso(launched + 100))),
            )
            .expect("rollout");
        })
    };

    let found = locate(&handlers, ProviderKind::Codex, launched, &[]);
    writer.join().expect("writer");
    assert_eq!(found.as_deref(), Some(FIRST));

    let started = Instant::now();
    let short = sessions.handlers(Duration::from_millis(400));
    assert_eq!(
        locate(&short, ProviderKind::Codex, launched, &[FIRST]),
        None
    );
    let waited = started.elapsed();
    // It gave up: it did not wait for ever (the lower bound is the one that matters).
    assert!(
        waited >= Duration::from_millis(400) && waited < TIMEOUT,
        "{waited:?}"
    );
}

#[test]
fn claude_and_a_module_without_a_sessions_folder_discover_nothing_at_once() {
    let sessions = Sessions::new();
    let launched = now_millis() - 5_000;
    sessions.session(launched + 10, FIRST, PROJECT);

    // Waiting would take the locator's timeout, far longer than `TIMEOUT`.
    let waiting = TIMEOUT * 6;
    let started = Instant::now();
    let handlers = sessions.handlers(waiting);
    assert_eq!(locate(&handlers, ProviderKind::Claude, launched, &[]), None);
    let not_locating = ProviderHandlers::build(ports_without_providers());
    assert_eq!(
        locate(&not_locating, ProviderKind::Codex, launched, &[]),
        None
    );
    assert!(started.elapsed() < TIMEOUT, "{:?}", started.elapsed());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn codexs_home_is_codex_home_or_the_home_dot_codex() {
    let env = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    };

    assert_eq!(
        codex_home(&env(&[
            ("HOME", "/home/someone"),
            ("CODEX_HOME", "/opt/codex")
        ])),
        Some(PathBuf::from("/opt/codex"))
    );
    assert_eq!(
        codex_home(&env(&[("HOME", "/home/someone"), ("CODEX_HOME", "")])),
        Some(PathBuf::from("/home/someone/.codex"))
    );
    assert_eq!(codex_home(&env(&[("HOME", "relative")])), None);
    assert_eq!(codex_home(&[]), None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_production_module_discovers_codex_sessions_in_the_folder_it_is_given() {
    let sessions = Sessions::new();
    let launched = now_millis() - 5_000;
    sessions.session(launched + 300, FIRST, PROJECT);
    let no_path = Arc::new(FixedProcessEnvironment::new(vec![(
        "PATH".to_owned(),
        String::new(),
    )]));

    let handlers = ProviderHandlers::new(no_path, Some(sessions.home()), None);

    assert_eq!(
        locate(&handlers, ProviderKind::Codex, launched, &[]).as_deref(),
        Some(FIRST)
    );
}

#[test]
fn the_production_module_without_a_sessions_folder_discovers_nothing_at_once() {
    let launched = now_millis() - 5_000;
    let no_path = Arc::new(FixedProcessEnvironment::new(vec![(
        "PATH".to_owned(),
        String::new(),
    )]));
    let started = Instant::now();

    let handlers = ProviderHandlers::new(no_path, None, None);

    assert_eq!(locate(&handlers, ProviderKind::Codex, launched, &[]), None);
    assert!(started.elapsed() < TIMEOUT, "{:?}", started.elapsed());
}

#[test]
#[cfg_attr(
    not(windows),
    ignore = "Windows only: `\\\\?\\` is a Windows path's prefix"
)]
fn on_windows_a_codex_in_the_plain_form_of_a_canonical_folder_is_the_sessions() {
    let sessions = Sessions::new();
    let launched = now_millis() - 5_000;
    // As Codex writes it, started by `codex.cmd` (`cmd.exe` takes no `\\?\` folder).
    sessions.session(launched + 300, FIRST, r"C:\\work\\project");

    let found = sessions
        .handlers(Duration::ZERO)
        .locate_provider_session
        .handle(LocateProviderSessionQuery {
            kind: ProviderKind::Codex,
            cwd: PathBuf::from(r"\\?\C:\work\project"),
            started_after: Timestamp::from_millis(launched),
            exclude: Vec::new(),
        });

    assert_eq!(found.as_deref(), Some(FIRST));
}

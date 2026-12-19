//! Fake `codex`. A new session (no arguments) first writes its rollout file as Codex does, under
//! `codex-sessions/YYYY/MM/DD/` beside the name it was started as: one `session_meta` line with
//! its id, its cwd and its start time. Then it prints its pid and arguments, and reads its input
//! until it is killed.

use std::fs;
use std::process;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::json::Json;
use crate::{arguments, home, print_line, working_dir};

pub fn run() -> u8 {
    let arguments = arguments();
    if arguments.is_empty() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs();
        let (year, month, day) = civil_date(now / 86_400);
        let second_of_day = now % 86_400;
        let dir = home()
            .join("codex-sessions")
            .join(format!("{year:04}"))
            .join(format!("{month:02}"))
            .join(format!("{day:02}"));
        fs::create_dir_all(&dir).expect("the sessions folder");
        let id = format!("0199a213-81c0-7800-8aa1-{:012}", process::id());
        let started = format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            second_of_day / 3600,
            second_of_day / 60 % 60,
            second_of_day % 60
        );
        let meta = Json::object(vec![
            ("timestamp", Json::str(&started)),
            ("type", Json::str("session_meta")),
            (
                "payload",
                Json::object(vec![
                    ("id", Json::str(&id)),
                    ("timestamp", Json::str(&started)),
                    ("cwd", Json::str(&working_dir())),
                    ("originator", Json::str("codex_cli_rs")),
                ]),
            ),
        ]);
        fs::write(dir.join(format!("rollout-{id}.jsonl")), format!("{meta}\n"))
            .expect("the rollout file");
    }
    print_line(&format!(
        "pid={} args={}",
        process::id(),
        arguments.join(" ")
    ));
    // Reads what is typed, as the real one does: a Windows console echoes input only while a
    // program reads it (a Unix terminal echoes it anyway).
    std::thread::spawn(|| {
        let mut line = String::new();
        while std::io::stdin()
            .read_line(&mut line)
            .is_ok_and(|read| read > 0)
        {
            line.clear();
        }
    });
    std::thread::sleep(Duration::from_secs(300));
    0
}

/// The date of `days` since 1970-01-01 (proleptic Gregorian, H. Hinnant's `civil_from_days`).
fn civil_date(days: u64) -> (u64, u64, u64) {
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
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
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

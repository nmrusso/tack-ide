use std::error::Error;
use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use agents::wiring::transcript_reader;
use agents::{AgentError, AgentLaunch, TranscriptEntry, TranscriptPage, TranscriptStart};
use shared::Timestamp;
use test_support::TIMEOUT;

use crate::support::{FIXTURE, TranscriptDir, append, assistant_line};

fn entries_of_the_fixture() -> Vec<TranscriptEntry> {
    vec![
        TranscriptEntry::UserText {
            line: 0,
            text: "Use the Glob tool with pattern *.txt in the current directory and reply with the number of files found.".to_owned(),
        },
        TranscriptEntry::ToolUse {
            line: 5,
            tool_use_id: Some("toolu_01K6LdzbpLbq2ziFBYLcrvVK".to_owned()),
            name: "Bash".to_owned(),
            summary: "shopt -s nullglob && files=(*.txt) && echo \"count=${#files[@]}\"".to_owned(),
        },
        TranscriptEntry::ToolResult {
            line: 6,
            tool_use_id: Some("toolu_01K6LdzbpLbq2ziFBYLcrvVK".to_owned()),
            text: "count=2\na.txt\nb.txt".to_owned(),
            is_error: false,
            truncated: false,
        },
        TranscriptEntry::AssistantText {
            line: 7,
            text: "Let me check one file.".to_owned(),
        },
        TranscriptEntry::ToolUse {
            line: 7,
            tool_use_id: Some("toolu_02".to_owned()),
            name: "Read".to_owned(),
            summary: "/tmp/spike/repo/a.txt".to_owned(),
        },
        TranscriptEntry::ToolResult {
            line: 8,
            tool_use_id: Some("toolu_02".to_owned()),
            text: "File does not exist.".to_owned(),
            is_error: true,
            truncated: false,
        },
        TranscriptEntry::AssistantText {
            line: 9,
            text: "Hay **2** archivos `*.txt` en el directorio de trabajo: `a.txt` y `b.txt`.".to_owned(),
        },
        TranscriptEntry::Raw {
            line: 10,
            text: FIXTURE.lines().nth(10).expect("line 10").to_owned(),
            truncated: false,
        },
        TranscriptEntry::Raw {
            line: 11,
            text: "this line is not JSON".to_owned(),
            truncated: false,
        },
    ]
}

#[test]
fn a_transcript_reads_as_readable_entries() {
    let scratch = TranscriptDir::new();
    let path = scratch.write(FIXTURE);

    let page = transcript_reader()
        .read(&path, TranscriptStart::Tail, 200)
        .expect("read");

    assert_eq!(
        page,
        TranscriptPage {
            from_line: 0,
            next_line: 12,
            entries: entries_of_the_fixture(),
        }
    );
}

#[test]
fn a_page_starts_at_a_line_and_stops_after_its_lines() {
    let scratch = TranscriptDir::new();
    let path = scratch.write(FIXTURE);

    let page = transcript_reader()
        .read(&path, TranscriptStart::Line(5), 3)
        .expect("read");

    assert_eq!(page.from_line, 5);
    assert_eq!(page.next_line, 8);
    assert_eq!(page.entries, entries_of_the_fixture()[1..5]);
}

#[test]
fn the_tail_is_the_last_lines() {
    let scratch = TranscriptDir::new();
    let path = scratch.write(FIXTURE);

    let page = transcript_reader()
        .read(&path, TranscriptStart::Tail, 2)
        .expect("read");

    assert_eq!((page.from_line, page.next_line), (10, 12));
    assert_eq!(page.entries, entries_of_the_fixture()[7..]);
}

#[test]
fn a_line_still_being_written_is_left_for_later() {
    let scratch = TranscriptDir::new();
    let path = scratch.write(FIXTURE);
    let line = assistant_line("almost");
    append(&path, line.trim_end());

    let reader = transcript_reader();
    let page = reader
        .read(&path, TranscriptStart::Line(12), 200)
        .expect("read");
    assert_eq!((page.from_line, page.next_line), (12, 12));
    assert!(page.entries.is_empty());

    append(&path, "\n");
    let page = reader
        .read(&path, TranscriptStart::Line(12), 200)
        .expect("read");
    assert_eq!(page.next_line, 13);
    assert_eq!(
        page.entries,
        [TranscriptEntry::AssistantText {
            line: 12,
            text: "almost".to_owned()
        }]
    );
}

#[test]
fn a_long_tool_result_is_cut() {
    let scratch = TranscriptDir::new();
    let long = "é".repeat(5_000);
    let line = serde_json::json!({
        "type": "user",
        "message": { "role": "user", "content": [
            { "type": "tool_result", "tool_use_id": "t1", "content": long }
        ] }
    });
    let path = scratch.write(&format!("{line}\n"));

    let page = transcript_reader()
        .read(&path, TranscriptStart::Line(0), 10)
        .expect("read");

    let [
        TranscriptEntry::ToolResult {
            text, truncated, ..
        },
    ] = page.entries.as_slice()
    else {
        panic!("one tool result: {:?}", page.entries);
    };
    assert!(*truncated);
    assert_eq!(text.chars().count(), 2_000);
}

#[test]
fn a_transcript_not_written_yet_is_empty() {
    let scratch = TranscriptDir::new();
    let page = transcript_reader()
        .read(&scratch.transcript(), TranscriptStart::Tail, 200)
        .expect("read");
    assert_eq!(page, TranscriptPage::default());
    assert_eq!(transcript_reader().last_write(&scratch.transcript()), None);
}

#[test]
fn the_last_write_is_the_file_modification_time() {
    let scratch = TranscriptDir::new();
    let before = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("epoch")
        .as_millis();
    let path = scratch.write(FIXTURE);

    let written = transcript_reader().last_write(&path).expect("written");
    let written = u128::try_from(written.as_millis()).expect("positive");
    assert!(written + 2_000 >= before, "{written} vs {before}");
}

const META: &str = include_str!("../fixtures/claude-2.1.346/subagent_meta.json");

/// `agent-a1.meta.json` next to the (unwritten) transcript, with `content`.
fn meta(scratch: &TranscriptDir, content: &str) -> PathBuf {
    let transcript = scratch.transcript();
    let meta = transcript.with_file_name("agent-a1.meta.json");
    std::fs::create_dir_all(meta.parent().expect("folder")).expect("folder");
    std::fs::write(meta, content).expect("meta");
    transcript
}

#[test]
fn the_launch_claude_recorded_next_to_the_transcript_is_read() {
    let scratch = TranscriptDir::new();
    let transcript = meta(&scratch, META);

    assert_eq!(
        transcript_reader().launch_of(&transcript),
        Some(AgentLaunch {
            tool_use_id: "toolu_01HPx99T3zBW41vC9tEegXvH".to_owned(),
            description: Some("Contar archivos .txt".to_owned()),
            agent_type: Some("general-purpose".to_owned()),
        })
    );
}

#[test]
fn no_usable_launch_record_is_none() {
    let missing = TranscriptDir::new();
    assert_eq!(transcript_reader().launch_of(&missing.transcript()), None);

    for (name, content) in [
        ("meta-broken", "{\"toolUseId\": "),
        (
            "meta-no-id",
            r#"{"description": "Count", "agentType": "Explore"}"#,
        ),
        ("meta-not-object", "[1, 2]"),
    ] {
        let scratch = TranscriptDir::new();
        let transcript = meta(&scratch, content);
        assert_eq!(transcript_reader().launch_of(&transcript), None, "{name}");
    }
}

#[test]
fn the_end_claude_recorded_is_dated_when_it_wrote_it() {
    let scratch = TranscriptDir::new();
    let transcript = meta(&scratch, META);
    let recorded = std::fs::metadata(transcript.with_file_name("agent-a1.meta.json"))
        .and_then(|meta| meta.modified())
        .expect("mtime");

    assert_eq!(
        transcript_reader().finished_at(&transcript),
        Some(Timestamp::from_system_time(recorded))
    );
}

#[test]
fn no_record_of_its_end_is_none() {
    let missing = TranscriptDir::new();
    assert_eq!(transcript_reader().finished_at(&missing.transcript()), None);

    for content in [
        r#"{"toolUseId": "toolu_1"}"#,
        r#"{"toolUseId": "toolu_1", "finished": false}"#,
        r#"{"finished": "true"}"#,
        r#"{"finished": tru"#,
        "[true]",
    ] {
        let scratch = TranscriptDir::new();
        let transcript = meta(&scratch, content);
        assert_eq!(
            transcript_reader().finished_at(&transcript),
            None,
            "{content}"
        );
    }
}

#[test]
fn a_blank_description_or_type_in_the_launch_record_names_nothing() {
    let scratch = TranscriptDir::new();
    let transcript = meta(
        &scratch,
        r#"{"toolUseId": "toolu_1", "description": " ", "agentType": ""}"#,
    );

    assert_eq!(
        transcript_reader().launch_of(&transcript),
        Some(AgentLaunch {
            tool_use_id: "toolu_1".to_owned(),
            description: None,
            agent_type: None,
        })
    );
}

#[test]
fn a_transcript_that_cannot_be_read_keeps_the_io_error_as_its_cause() {
    let scratch = TranscriptDir::new();
    let path = scratch.transcript();
    std::fs::create_dir_all(&path).expect("a folder where the transcript goes");

    let error = transcript_reader()
        .read(&path, TranscriptStart::Tail, 10)
        .expect_err("a folder is not a transcript");

    assert!(
        matches!(error, AgentError::TranscriptUnreadable(_)),
        "{error:?}"
    );
    let cause = error
        .source()
        .and_then(|cause| cause.downcast_ref::<io::Error>())
        .map(io::Error::kind);
    assert_eq!(cause, Some(io::ErrorKind::IsADirectory));
}

/// Runs `read` on a thread: what it gives, or a panic if it has not come back within `TIMEOUT`.
fn without_blocking<T: Send + 'static>(read: impl FnOnce() -> T + Send + 'static) -> T {
    let (done, outcome) = mpsc::channel();
    thread::spawn(move || done.send(read()).ok());
    outcome.recv_timeout(TIMEOUT).expect("the read blocked")
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: FIFOs and devices as files in a folder, which Windows has not"
)]
fn a_path_that_is_not_a_regular_file_is_refused_without_waiting_on_it() {
    let scratch = TranscriptDir::new();
    let transcript = meta(&scratch, "{}");
    let launch_record = transcript.with_file_name("agent-a1.meta.json");
    std::fs::remove_file(&launch_record).expect("removed");
    for fifo in [&transcript, &launch_record] {
        let made = Command::new("mkfifo").arg(fifo).status().expect("mkfifo");
        assert!(made.success());
    }

    for path in [transcript, PathBuf::from("/dev/zero")] {
        for start in [TranscriptStart::Tail, TranscriptStart::Line(3)] {
            let path = path.clone();
            let error = without_blocking(move || transcript_reader().read(&path, start, 10))
                .expect_err("not a regular file");
            assert!(
                shared::error_chain(&error).contains("not a regular file"),
                "{error:?}"
            );
        }
    }
    let transcript = scratch.transcript();
    let launch = without_blocking(move || transcript_reader().launch_of(&transcript));
    assert_eq!(launch, None);
}

#[test]
fn a_transcript_that_is_a_link_is_read() {
    // The user may keep `~/.claude` elsewhere.
    let scratch = TranscriptDir::new();
    let path = scratch.write(FIXTURE);
    let moved = path.with_file_name("moved.jsonl");
    std::fs::rename(&path, &moved).expect("moved");
    test_support::unix::symlink(&moved, &path).expect("link");

    let page = transcript_reader()
        .read(&path, TranscriptStart::Tail, 200)
        .expect("read");

    assert_eq!(page.entries, entries_of_the_fixture());
}

#[test]
fn a_transcript_of_more_than_a_gibibyte_is_refused() {
    let scratch = TranscriptDir::new();
    let path = scratch.write("");
    File::create(&path)
        .and_then(|file| file.set_len((1 << 30) + 1))
        .expect("sparse file");

    let error = transcript_reader()
        .read(&path, TranscriptStart::Tail, 10)
        .expect_err("too large");

    assert!(
        shared::error_chain(&error).contains("larger than"),
        "{error:?}"
    );
}

#[test]
fn a_huge_line_is_shown_cut_and_the_next_ones_follow() {
    const MIB: usize = 1024 * 1024;
    let scratch = TranscriptDir::new();
    let path = scratch.write(&format!(
        "{}{}",
        assistant_line(&"x".repeat(20 * MIB)),
        assistant_line("after it")
    ));

    for start in [TranscriptStart::Line(0), TranscriptStart::Tail] {
        let page = transcript_reader().read(&path, start, 10).expect("read");

        let [
            TranscriptEntry::Raw {
                line: 0,
                text,
                truncated: true,
            },
            after,
        ] = page.entries.as_slice()
        else {
            panic!("{} entries", page.entries.len());
        };
        assert!(text.starts_with(r#"{"message""#) || text.starts_with(r#"{"type""#));
        assert_eq!(
            *after,
            TranscriptEntry::AssistantText {
                line: 1,
                text: "after it".to_owned()
            }
        );
        assert_eq!(page.next_line, 2);
    }
}

#[test]
fn a_page_of_large_lines_is_shorter_and_reading_on_continues_after_it() {
    const MIB: usize = 1024 * 1024;
    let scratch = TranscriptDir::new();
    let line = assistant_line(&"x".repeat(12 * MIB));
    let path = scratch.write(&line.repeat(5));
    let reader = transcript_reader();

    let first = reader
        .read(&path, TranscriptStart::Line(0), 200)
        .expect("read");
    let rest = reader
        .read(&path, TranscriptStart::Line(first.next_line), 200)
        .expect("read");
    let tail = reader
        .read(&path, TranscriptStart::Tail, 200)
        .expect("read");

    assert_eq!((first.from_line, first.next_line), (0, 3));
    assert_eq!((rest.from_line, rest.next_line), (3, 5));
    assert_eq!((tail.from_line, tail.next_line), (3, 5));
}

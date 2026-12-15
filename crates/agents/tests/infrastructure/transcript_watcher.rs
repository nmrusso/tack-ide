use std::error::Error;
use std::fs;
use std::io;
use std::sync::Arc;
use std::time::Duration;

use agents::wiring::transcript_watcher;
use agents::{AgentError, TranscriptEntry};
use test_support::{TIMEOUT, eventually};

use crate::support::{FIXTURE, RecordingLines, TranscriptDir, append, assistant_line};

#[test]
fn new_lines_arrive_through_notify() {
    let scratch = TranscriptDir::new();
    let path = scratch.write(FIXTURE);
    let lines = Arc::new(RecordingLines::default());
    // A poll far longer than the wait: past its first read, only `notify` brings lines in time.
    let _watch = transcript_watcher(Duration::from_secs(60))
        .watch(&path, None, lines.clone())
        .expect("watching");
    // Its first line arrives through the first read or `notify`; either way the folder is
    // watched by then (before the first read).
    append(&path, &assistant_line("one"));
    assert!(
        eventually(TIMEOUT, || lines.lines() == [12]),
        "existing lines are not sent: {:?}",
        lines.pages()
    );

    append(&path, &assistant_line("two"));

    assert!(
        eventually(TIMEOUT, || lines.lines() == [12, 13]),
        "{:?}",
        lines.pages()
    );
    let entries: Vec<TranscriptEntry> = lines
        .pages()
        .into_iter()
        .flat_map(|page| page.entries)
        .collect();
    assert_eq!(
        entries,
        [
            TranscriptEntry::AssistantText {
                line: 12,
                text: "one".to_owned()
            },
            TranscriptEntry::AssistantText {
                line: 13,
                text: "two".to_owned()
            },
        ]
    );
}

#[test]
fn watching_from_a_line_sends_what_is_already_there_first() {
    let scratch = TranscriptDir::new();
    let path = scratch.write(FIXTURE);
    let lines = Arc::new(RecordingLines::default());
    let _watch = transcript_watcher(Duration::from_secs(60))
        .watch(&path, Some(10), lines.clone())
        .expect("watching");

    assert!(
        eventually(TIMEOUT, || lines.lines() == [10, 11]),
        "{:?}",
        lines.pages()
    );
}

#[test]
fn a_transcript_whose_folder_appears_later_is_followed() {
    let scratch = TranscriptDir::new();
    let path = scratch.transcript();
    let lines = Arc::new(RecordingLines::default());
    let _watch = transcript_watcher(Duration::from_millis(50))
        .watch(&path, None, lines.clone())
        .expect("watching");

    fs::create_dir_all(path.parent().expect("folder")).expect("folder");
    fs::write(&path, assistant_line("first")).expect("transcript");

    assert!(
        eventually(TIMEOUT, || lines.lines() == [0]),
        "{:?}",
        lines.pages()
    );
}

#[test]
fn a_stopped_watch_sends_nothing_more() {
    let scratch = TranscriptDir::new();
    let path = scratch.write(FIXTURE);
    let lines = Arc::new(RecordingLines::default());
    let watch = transcript_watcher(Duration::from_millis(50))
        .watch(&path, None, lines.clone())
        .expect("watching");

    watch.stop();
    // Its thread holds the other handle on `lines` until it ends: then nothing can send.
    assert!(
        eventually(TIMEOUT, || Arc::strong_count(&lines) == 1),
        "the watch never ended"
    );
    append(&path, &assistant_line("late"));

    assert!(lines.pages().is_empty(), "{:?}", lines.pages());
}

#[test]
fn a_watch_that_cannot_open_the_transcript_keeps_the_io_error_in_its_cause_chain() {
    let scratch = TranscriptDir::new();
    let path = scratch.transcript();
    fs::create_dir_all(&path).expect("a folder where the transcript goes");

    let Err(error) = transcript_watcher(Duration::from_secs(60)).watch(
        &path,
        None,
        Arc::new(RecordingLines::default()),
    ) else {
        panic!("a folder is not a transcript");
    };

    assert!(matches!(error, AgentError::WatchFailed(_)), "{error:?}");
    let mut chain = error.source();
    let mut kinds = Vec::new();
    while let Some(cause) = chain {
        if let Some(io) = cause.downcast_ref::<io::Error>() {
            kinds.push(io.kind());
        }
        chain = cause.source();
    }
    assert_eq!(kinds, [io::ErrorKind::IsADirectory]);
    assert_eq!(
        shared::error_chain(&error)
            .matches("cannot open the transcript")
            .count(),
        1,
        "{error:?}"
    );
}

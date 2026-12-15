use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use agents::{TranscriptLines, TranscriptPage};
use test_support::{ScratchDir, scratch_dir};

/// The synthetic subagent transcript (12 lines).
pub const FIXTURE: &str = include_str!("../fixtures/claude-2.1.346/subagent_transcript.jsonl");

/// A projects folder (removed on drop) with room for one subagent transcript.
pub struct TranscriptDir(ScratchDir);

const TRANSCRIPT: &str = "session-1/subagents/agent-a1.jsonl";

impl TranscriptDir {
    pub fn new() -> Self {
        Self(scratch_dir())
    }

    /// `<root>/<session>/subagents/agent-a1.jsonl` (not created).
    pub fn transcript(&self) -> PathBuf {
        self.0.path().join(TRANSCRIPT)
    }

    /// The transcript, with `content`.
    pub fn write(&self, content: &str) -> PathBuf {
        self.0.write(TRANSCRIPT, content)
    }
}

pub fn append(path: &Path, text: &str) {
    let mut file = OpenOptions::new()
        .append(true)
        .open(path)
        .expect("open to append");
    file.write_all(text.as_bytes()).expect("append");
    file.flush().expect("flush");
}

/// A line of the assistant saying `text`, shaped like the fixture's.
pub fn assistant_line(text: &str) -> String {
    format!(
        "{}\n",
        serde_json::json!({
            "type": "assistant",
            "message": { "role": "assistant", "content": [{ "type": "text", "text": text }] }
        })
    )
}

#[derive(Default)]
pub struct RecordingLines {
    pub pages: Mutex<Vec<TranscriptPage>>,
}

impl RecordingLines {
    pub fn pages(&self) -> Vec<TranscriptPage> {
        self.pages.lock().expect("lock").clone()
    }

    /// Lines covered by the pages received, in order.
    pub fn lines(&self) -> Vec<u32> {
        self.pages()
            .iter()
            .flat_map(|page| page.from_line..page.next_line)
            .collect()
    }
}

impl TranscriptLines for RecordingLines {
    fn send(&self, page: TranscriptPage) -> bool {
        self.pages.lock().expect("lock").push(page);
        true
    }
}

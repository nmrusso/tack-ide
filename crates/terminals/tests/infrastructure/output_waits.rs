//! A process that prints faster than its output is read: it waits, and every way out of that
//! wait, with real PTYs. The reader is an `OutputFlow`, as the UI's channels are.
//!
//! What is compared is how much was printed and read, never how long it took; the deadlines are
//! only reached when something hangs.

use std::sync::{Arc, Mutex, Weak};

use shared::OutputFlow;
use terminals::{
    CountTerminalOutputQuery, KillAllTerminalsCommand, KillTerminalCommand, TerminalExited,
    TerminalOutput, UNREAD_OUTPUT_LIMIT,
};
use test_support::{TIMEOUT, eventually, eventually_progressing};

use crate::support::{Shell, is_alive};

/// The host's read buffer: the most one chunk holds.
const CHUNK: usize = 16 * 1024;

/// An output read only when the test says so.
struct FlowedOutput {
    flow: OutputFlow,
    read: Mutex<Vec<Vec<u8>>>,
}

impl FlowedOutput {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            flow: OutputFlow::new(UNREAD_OUTPUT_LIMIT),
            read: Mutex::default(),
        })
    }

    /// Already full: the first chunk waits.
    fn full() -> Arc<Self> {
        let output = Self::new();
        assert!(output.flow.admit(UNREAD_OUTPUT_LIMIT));
        output
    }

    fn bytes(&self) -> usize {
        self.read.lock().expect("lock").iter().map(Vec::len).sum()
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.read.lock().expect("lock").concat()).into_owned()
    }

    /// Takes everything that arrived so far.
    fn take_all(&self) {
        let chunks = self.read.lock().expect("lock").len();
        self.flow.take(u32::try_from(chunks).expect("few chunks"));
    }
}

impl TerminalOutput for FlowedOutput {
    fn send(&self, chunk: Vec<u8>) {
        if self.flow.admit(chunk.len()) {
            self.read.lock().expect("lock").push(chunk);
        }
    }

    fn process_ended(&self) {
        self.flow.finish();
    }
}

fn counted(shell: &Shell) -> Option<u64> {
    shell
        .handlers
        .count_terminal_output
        .handle(CountTerminalOutputQuery {
            terminal_id: shell.id.clone(),
        })
        .ok()
}

/// Waits until the shell's flood fills the output: one more chunk could not be taken in.
fn wait_until_full(output: &FlowedOutput) {
    assert!(
        eventually(TIMEOUT, || {
            let chunks = output.read.lock().expect("lock").len();
            output.bytes() + (chunks + 1) * OutputFlow::MESSAGE_OVERHEAD >= UNREAD_OUTPUT_LIMIT
        }),
        "only {} bytes arrived",
        output.bytes()
    );
}

/// Reads `output` until `shell` exits, however long that takes while something arrives.
fn read_until_exit(output: &FlowedOutput, shell: &mut Shell) -> TerminalExited {
    eventually_progressing(
        || {
            output.take_all();
            output.bytes()
        },
        || shell.exits.try_recv().expect("the bus lives"),
    )
    .unwrap_or_else(|why| panic!("no exit, bytes {why}"))
}

/// The reader thread ended: it was the last to hold the output.
fn assert_reader_ended(output: Arc<FlowedOutput>) {
    let held: Weak<FlowedOutput> = Arc::downgrade(&output);
    drop(output);
    assert!(
        eventually(TIMEOUT, || held.strong_count() == 0),
        "the reader thread is still there"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: it types POSIX shell commands into the PTY to flood it (ConPTY redraws what a program prints)"
)]
fn a_process_nobody_reads_waits_while_another_terminal_prints_all_it_has() {
    let stalled = FlowedOutput::new();
    let shell = Shell::spawn_into(stalled.clone());
    shell.type_line("yes stalled");
    wait_until_full(&stalled);

    // Eight MiB through a terminal that is read: more than time enough for the other one.
    let read = FlowedOutput::new();
    let mut other = Shell::spawn_into(read.clone());
    other.type_line("yes printing | head -c 8388608; exit 6");
    let exit = read_until_exit(&read, &mut other);
    assert_eq!(exit.exit_code, 6);
    assert!(read.bytes() > 8 * 1024 * 1024);

    assert!(
        stalled.bytes() <= UNREAD_OUTPUT_LIMIT + CHUNK,
        "{} bytes unread",
        stalled.bytes()
    );
    // Printing, not quiet: the count of its output still moves.
    let before = counted(&shell).expect("still running");
    assert!(counted(&shell).expect("still running") > before);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: it types POSIX shell commands into the PTY to flood it (ConPTY redraws what a program prints)"
)]
fn what_waits_arrives_in_order_and_whole_once_it_is_read() {
    let output = FlowedOutput::new();
    let mut shell = Shell::spawn_into(output.clone());
    // Some 6 MiB of numbered lines, many times the limit.
    shell.type_line("stty -echo; echo rea''dy; seq 1 900000; exit 7");
    wait_until_full(&output);

    let exit = read_until_exit(&output, &mut shell);

    assert_eq!(exit.exit_code, 7);
    let text = output.text();
    let (_, lines) = text.split_once("ready\r\n").expect("the flood's start");
    let mut expected = 1..=900_000_u32;
    for line in lines.lines() {
        // A macOS PTY whose output is full may write a line's `\r` twice.
        let line = line.trim_end_matches('\r');
        assert_eq!(line.parse().ok(), expected.next(), "a line lost or moved");
    }
    assert_eq!(expected.next(), None, "the end is missing");
    assert_reader_ended(output);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: it types POSIX shell commands into the PTY to flood it (ConPTY redraws what a program prints)"
)]
fn a_process_that_exits_while_its_output_waits_leaves_all_of_it_before_its_exit() {
    let output = FlowedOutput::full();
    let mut shell = Shell::spawn_into(output.clone());
    shell.type_line("echo last''words; exit 3");

    let exit = shell.next_exit();

    assert_eq!(exit.exit_code, 3);
    assert!(output.text().contains("lastwords"), "{}", output.text());
    assert_reader_ended(output);
}

/// What floods the terminal until it is killed, in the tests' shell (PowerShell on Windows).
const FLOOD: &str = if cfg!(windows) {
    "while ($true) { 'flood' }"
} else {
    "yes flood"
};

/// Prints `PID <the shell's pid>`, in the tests' shell.
const ECHO_PID: &str = if cfg!(windows) {
    "Write-Output \"PID $PID\""
} else {
    "echo PID $$"
};

#[test]
fn killing_a_terminal_that_waits_ends_it_and_its_reader() {
    let output = FlowedOutput::new();
    let mut shell = Shell::spawn_into(output.clone());
    shell.type_line(FLOOD);
    wait_until_full(&output);

    shell
        .handlers
        .kill_terminal
        .handle(KillTerminalCommand {
            terminal_id: shell.id.clone(),
        })
        .expect("killed");

    shell.next_exit();
    assert_reader_ended(output);
}

#[test]
fn quitting_the_app_ends_the_terminals_that_wait() {
    let output = FlowedOutput::new();
    let mut shell = Shell::spawn_into(output.clone());
    shell.type_line(&format!("{ECHO_PID}; {FLOOD}"));
    wait_until_full(&output);
    // The shell may write its prompt or control codes before it on the line; the echo of the
    // command itself has no number.
    let pid = output
        .text()
        .split("PID ")
        .skip(1)
        .find_map(|rest| {
            rest.split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse()
                .ok()
        })
        .expect("the shell's pid");

    let killed = shell
        .handlers
        .kill_all_terminals
        .handle(KillAllTerminalsCommand);

    assert_eq!(killed, 1);
    assert!(!is_alive(pid));
    shell.next_exit();
    assert_reader_ended(output);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: it types POSIX shell commands into the PTY to flood it (ConPTY redraws what a program prints)"
)]
fn a_reader_that_goes_away_lets_the_process_run_on() {
    let output = FlowedOutput::new();
    let mut shell = Shell::spawn_into(output.clone());
    shell.type_line("yes flood | head -c 4194304; exit 5");
    wait_until_full(&output);
    let unread = output.bytes();

    output.flow.close();

    assert_eq!(shell.next_exit().exit_code, 5);
    assert!(output.bytes() <= unread + CHUNK, "nothing more was sent");
    assert_reader_ended(output);
}

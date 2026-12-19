use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use shared::{EventSubscription, SessionId};
use terminals::wiring::TerminalHandlers;
use terminals::{
    StartTerminalCommand, TerminalExited, TerminalLaunch, TerminalOutput, WriteTerminalCommand,
};
use test_support::{ScratchDir, TIMEOUT, eventually_some, next_event, scratch_dir};

pub const SESSION_ID: &str = "01890a5d-ac96-774b-bcce-b302099a8057";

/// The shell the tests type into: PowerShell on Windows.
pub const SHELL: &str = if cfg!(windows) {
    "powershell.exe"
} else {
    "/bin/sh"
};

/// `path` without the `\\?\` of a canonical Windows path (a shell's folder is a plain one).
fn plain(path: &Path) -> PathBuf {
    path.to_str()
        .and_then(|text| text.strip_prefix(r"\\?\"))
        .map_or_else(|| path.to_path_buf(), PathBuf::from)
}

/// Everything the PTY printed, as text.
#[derive(Default)]
pub struct CollectedOutput {
    bytes: Mutex<Vec<u8>>,
}

impl CollectedOutput {
    /// What was printed, without the terminal's escape sequences (ConPTY, on Windows, adds its
    /// own around what a program prints).
    pub fn text(&self) -> String {
        test_support::without_escape_sequences(&String::from_utf8_lossy(
            &self.bytes.lock().expect("lock"),
        ))
    }

    /// Waits until the output satisfies `found`, returning what it extracted.
    pub fn wait_for<T>(&self, mut found: impl FnMut(&str) -> Option<T>) -> T {
        eventually_some(TIMEOUT, || found(&self.text()))
            .unwrap_or_else(|| panic!("timed out; output so far:\n{}", self.text()))
    }

    /// Waits for an output line that is exactly `line` once the shell prompts (`$ `) that may
    /// precede it are removed (input typed ahead makes the prompt and the output share a line).
    pub fn wait_for_line(&self, line: &str) {
        self.wait_for(|text| {
            text.lines()
                .any(|candidate| candidate.trim_end_matches('\r').trim_start_matches("$ ") == line)
                .then_some(())
        });
    }
}

impl TerminalOutput for CollectedOutput {
    fn send(&self, chunk: Vec<u8>) {
        self.bytes.lock().expect("lock").extend(chunk);
    }
}

pub struct Shell {
    pub handlers: TerminalHandlers,
    pub exits: EventSubscription<TerminalExited>,
    pub output: Arc<CollectedOutput>,
    pub id: String,
    pub cwd: PathBuf,
    /// Holds `cwd`, removed on drop.
    _scratch: ScratchDir,
}

impl Shell {
    pub fn spawn() -> Self {
        let output = Arc::new(CollectedOutput::default());
        let shell = Self::spawn_into(output.clone());
        Self { output, ..shell }
    }

    /// A shell whose output goes to `sink` (`Shell::output` stays empty).
    pub fn spawn_into(sink: Arc<dyn TerminalOutput>) -> Self {
        let handlers = TerminalHandlers::with_shell(SHELL);
        let exits = handlers.exits().subscribe();
        let output = Arc::new(CollectedOutput::default());
        let scratch = scratch_dir();
        let cwd = plain(scratch.path());
        let view = handlers
            .start_terminal
            .handle(
                StartTerminalCommand {
                    session_id: SessionId::parse(SESSION_ID).expect("uuid"),
                    cwd: cwd.display().to_string(),
                    cols: 80,
                    rows: 24,
                    launch: TerminalLaunch::DefaultShell,
                },
                sink,
            )
            .expect("shell spawned");
        let shell = Self {
            handlers,
            exits,
            output,
            id: view.id,
            cwd,
            _scratch: scratch,
        };
        // ConPTY asks the terminal where its cursor is (`ESC[6n`) and waits for the answer
        // before the shell runs; the app's terminal (xterm.js) answers, here the test does.
        if cfg!(windows) {
            shell.write("\x1b[1;1R");
        }
        shell
    }

    pub fn write(&self, data: &str) {
        self.handlers
            .write_terminal
            .handle(WriteTerminalCommand {
                terminal_id: self.id.clone(),
                data: data.to_owned(),
            })
            .expect("input written");
    }

    pub fn type_line(&self, line: &str) {
        self.write(&format!("{line}\r"));
    }

    /// Starts `sleep 300` in the background (a long `ping` on Windows) and returns (shell pid,
    /// job pid).
    pub fn start_background_job(&self) -> (u32, u32) {
        if cfg!(windows) {
            self.type_line(
                "$p = Start-Process -FilePath ping.exe -ArgumentList '-n','300','127.0.0.1' -NoNewWindow -PassThru",
            );
            self.type_line(r#"Write-Output ("PIDS {0} {1}" -f $PID, $p.Id)"#);
        } else {
            self.type_line("sleep 300 &");
            self.type_line("echo PIDS $$ $!");
        }
        self.output.wait_for(|text| {
            text.lines().find_map(|line| {
                let (_, pids) = line.split_once("PIDS ")?;
                let mut words = pids.split_whitespace();
                let shell_pid = words.next()?.parse::<u32>().ok()?;
                let job_pid = words.next()?.parse::<u32>().ok()?;
                Some((shell_pid, job_pid))
            })
        })
    }

    pub fn next_exit(&mut self) -> TerminalExited {
        next_event(&mut self.exits, TIMEOUT).expect("no exit within the timeout")
    }
}

/// Whether `pid` is a live process (not gone, not a zombie waiting to be reaped).
pub fn is_alive(pid: u32) -> bool {
    !test_support::process_is_gone(pid)
}

/// The process group of `pid`.
pub fn process_group(pid: u32) -> Option<u32> {
    test_support::unix::process_group(pid)
}

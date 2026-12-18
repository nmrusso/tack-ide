//! Temporary probe of how PTYs and processes behave on this OS. Prints what it sees.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};

fn size() -> PtySize {
    PtySize {
        rows: 24,
        cols: 80,
        pixel_width: 0,
        pixel_height: 0,
    }
}

fn waitid_nohang(pid: u32) -> String {
    use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
    let pid = Pid::from_raw(pid as i32).unwrap();
    let flags = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG;
    match waitid(WaitId::Pid(pid), flags) {
        Ok(None) => "running".into(),
        Ok(Some(status)) => format!("exited {:?}", status.exit_status()),
        Err(e) => format!("err {e}"),
    }
}

/// Spawns `argv` on a PTY; `slave_mode`: 0 drop the slave at once, 1 keep pair.slave until told,
/// 2 open the tty by name (O_NOCTTY) and drop pair.slave.
fn quick_exit(label: &str, argv: &[&str], slave_mode: u8, reader_delay: Duration) {
    let pair = native_pty_system().openpty(size()).unwrap();
    let mut cmd = CommandBuilder::new(argv[0]);
    cmd.args(&argv[1..]);
    cmd.cwd("/tmp");
    let mut child = pair.slave.spawn_command(cmd).unwrap();
    let pid = child.process_id().unwrap();
    let mut kept_slave = None;
    let mut kept_file = None;
    match slave_mode {
        0 => drop(pair.slave),
        1 => kept_slave = Some(pair.slave),
        _ => {
            let name = pair.master.tty_name().unwrap();
            let file = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(rustix::fs::OFlags::NOCTTY.bits() as i32)
                .open(&name)
                .unwrap();
            kept_file = Some(file);
            drop(pair.slave);
        }
    }
    use std::os::unix::fs::OpenOptionsExt;
    let mut reader = pair.master.try_clone_reader().unwrap();
    let got = Arc::new(Mutex::new(Vec::<u8>::new()));
    let (eof_tx, eof_rx) = mpsc::channel();
    {
        let got = got.clone();
        thread::spawn(move || {
            thread::sleep(reader_delay);
            let mut buf = [0u8; 16384];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        let _ = eof_tx.send("eof".to_string());
                        break;
                    }
                    Ok(n) => got.lock().unwrap().extend_from_slice(&buf[..n]),
                    Err(e) => {
                        let _ = eof_tx.send(format!("err {e}"));
                        break;
                    }
                }
            }
        });
    }
    let started = Instant::now();
    let mut seen_exit = None;
    while started.elapsed() < Duration::from_secs(3) {
        let state = waitid_nohang(pid);
        if state.starts_with("exited") {
            seen_exit = Some((started.elapsed(), state));
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    thread::sleep(Duration::from_millis(200));
    let before_drop = got.lock().unwrap().len();
    let eof_before = eof_rx.try_recv().ok();
    drop(kept_slave);
    drop(kept_file);
    let eof_after = eof_rx.recv_timeout(Duration::from_secs(2)).ok();
    let status = child.wait().map(|s| s.exit_code());
    let text = String::from_utf8_lossy(&got.lock().unwrap()).into_owned();
    println!(
        "[{label}] slave_mode={slave_mode} delay={reader_delay:?} exit_seen={seen_exit:?} bytes_before_slave_drop={before_drop} eof_before={eof_before:?} eof_after={eof_after:?} status={status:?} text={text:?}"
    );
}

fn flood(label: &str, lines: u32, pause_every: usize, pause: Duration) {
    let pair = native_pty_system().openpty(size()).unwrap();
    let mut cmd = CommandBuilder::new("/bin/sh");
    cmd.args(["-c", &format!("stty -echo; echo rea''dy; seq 1 {lines}; echo do''ne")]);
    cmd.cwd("/tmp");
    let mut child = pair.slave.spawn_command(cmd).unwrap();
    // Keep a slave so the end is not lost.
    let slave = pair.slave;
    let mut reader = pair.master.try_clone_reader().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut all = Vec::new();
        let mut buf = [0u8; 16384];
        let mut reads = 0usize;
        loop {
            match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    all.extend_from_slice(&buf[..n]);
                    reads += 1;
                    if pause_every > 0 && reads % pause_every == 0 {
                        thread::sleep(pause);
                    }
                    if all.ends_with(b"done\r\n") {
                        break;
                    }
                }
            }
        }
        let _ = tx.send(all);
    });
    let all = rx.recv_timeout(Duration::from_secs(120)).unwrap_or_default();
    let _ = child.kill();
    let _ = child.wait();
    drop(slave);
    let text = String::from_utf8_lossy(&all).into_owned();
    let double_cr = text.matches("\r\r\n").count();
    let body = text
        .split_once("ready\r\n")
        .map(|(_, rest)| rest.split_once("done").map_or(rest, |(lines, _)| lines))
        .unwrap_or("");
    let mut expected = 1..=lines;
    let mut first_bad = None;
    let mut count = 0;
    for line in body.lines() {
        let trimmed = line.trim_end_matches('\r');
        let want = expected.next();
        if trimmed.parse::<u32>().ok() != want && first_bad.is_none() {
            first_bad = Some((want, line.to_string()));
        }
        count += 1;
    }
    println!(
        "[{label}] bytes={} lines={count} double_cr={double_cr} first_bad={first_bad:?} ended={:?}",
        all.len(),
        text.ends_with("done\r\n")
    );
}

fn zombie_checks() {
    use nix::sys::signal::{kill, killpg};
    use nix::unistd::{Pid, getpgid, getsid};
    let child = Command::new("/usr/bin/true")
        .process_group(0)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    thread::sleep(Duration::from_millis(300));
    let p = Pid::from_raw(pid as i32);
    println!(
        "[zombie] waitid={} killpg0={:?} kill0={:?} getpgid={:?} getsid={:?}",
        waitid_nohang(pid),
        killpg(p, None),
        kill(p, None),
        getpgid(Some(p)),
        getsid(Some(p)),
    );
    #[cfg(target_os = "macos")]
    {
        use libproc::bsd_info::BSDInfo;
        use libproc::proc_pid::pidinfo;
        let info = pidinfo::<BSDInfo>(pid as i32, 0);
        println!(
            "[zombie] bsdinfo={:?} kproc={:?}",
            info.map(|i| (i.pbi_status, i.pbi_pgid, i.pbi_ppid)),
            libproc::proc_pid::kproc_info(pid as i32).map(|k| format!("{k:?}"))
        );
        let all = libproc::processes::pids_by_type(libproc::processes::ProcFilter::All);
        println!(
            "[zombie] listed={:?}",
            all.map(|pids| pids.contains(&pid))
        );
    }
    let mut child = child;
    let _ = child.wait();
}

fn listing() {
    #[cfg(target_os = "macos")]
    {
        let started = Instant::now();
        let pids = libproc::processes::pids_by_type(libproc::processes::ProcFilter::All).unwrap();
        let listed = started.elapsed();
        let mut ours = 0;
        let mut errors = 0;
        let me = rustix::process::getsid(None).unwrap();
        for pid in &pids {
            match rustix::process::Pid::from_raw(*pid as i32)
                .ok_or(rustix::io::Errno::INVAL)
                .and_then(|p| rustix::process::getsid(Some(p)))
            {
                Ok(sid) if sid == me => ours += 1,
                Ok(_) => {}
                Err(_) => errors += 1,
            }
        }
        println!(
            "[listing] pids={} listed_in={listed:?} with_getsid_in={:?} same_session={ours} getsid_errors={errors} has_zero={}",
            pids.len(),
            started.elapsed(),
            pids.contains(&0)
        );
    }
}

#[cfg(target_os = "macos")]
#[repr(C)]
struct VnodePathInfo {
    cdir_info: [u8; 152],
    cdir_path: [u8; 1024],
    rdir: [u8; 1176],
}

#[cfg(target_os = "macos")]
impl libproc::proc_pid::PIDInfo for VnodePathInfo {
    fn flavor() -> libproc::proc_pid::PidInfoFlavor {
        libproc::proc_pid::PidInfoFlavor::VNodePathInfo
    }
}

fn cwd_check() {
    let mut child = Command::new("/bin/sh")
        .args(["-c", "cd /usr/bin && sleep 2"])
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(500));
    #[cfg(target_os = "macos")]
    {
        let info = libproc::proc_pid::pidinfo::<VnodePathInfo>(child.id() as i32, 0);
        println!(
            "[cwd] {:?}",
            info.map(|i| {
                let end = i.cdir_path.iter().position(|b| *b == 0).unwrap_or(1024);
                String::from_utf8_lossy(&i.cdir_path[..end]).into_owned()
            })
        );
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn run(label: &str, program: &str, args: &[&str]) {
    let started = Instant::now();
    let output = Command::new(program).args(args).stdin(Stdio::null()).output();
    match output {
        Ok(output) => println!(
            "[{label}] {:?} in {:?} stdout={:?} stderr={:?}",
            output.status,
            started.elapsed(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
        Err(e) => println!("[{label}] cannot start: {e}"),
    }
}

const SETSID: &str = "use POSIX (); POSIX::setsid() or die qq(setsid: $!\\n); exec { $ARGV[0] } @ARGV or exit 127;";

fn main() {
    println!("os={} SHELL={:?}", std::env::consts::OS, std::env::var("SHELL"));
    for mode in [0u8, 1, 2] {
        for delay in [Duration::ZERO, Duration::from_millis(500)] {
            quick_exit("printenv", &["/usr/bin/printenv", "HOME"], mode, delay);
            quick_exit("echo-exit", &["/bin/sh", "-c", "echo lastwords; exit 3"], mode, delay);
        }
    }
    flood("flood-fast", 200_000, 0, Duration::ZERO);
    flood("flood-pausing", 200_000, 20, Duration::from_millis(100));
    zombie_checks();
    listing();
    cwd_check();
    run("perl-setsid", "/usr/bin/perl", &["-e", SETSID, "/bin/sh", "-c", "echo $$; ps -o pid=,pgid=,tty=,stat= -p $$"]);
    run("perl-missing", "/usr/bin/perl", &["-e", SETSID, "/no/such/program"]);
    run("ps-self", "/bin/sh", &["-c", "ps -o pid=,pgid=,tty=,stat= -p $$"]);
    run("env0", "/bin/sh", &["-c", "env -0 | od -c | head -3"]);
    run("dscl", "/bin/sh", &["-c", "dscl . -read /Users/$(id -un) UserShell"]);
    let user = nix::unistd::User::from_uid(nix::unistd::getuid());
    println!("[user] {:?}", user.map(|u| u.map(|u| (u.name, u.shell, u.dir))));
    run("zsh-login", "/usr/bin/perl", &["-e", SETSID, "/bin/zsh", "-l", "-i", "-c", "echo PATH=$PATH"]);
    run("path_helper", "/usr/libexec/path_helper", &["-s"]);
    run("ls-brew", "/bin/sh", &["-c", "ls -d /opt/homebrew/bin /opt/homebrew/sbin /usr/local/bin ~/.local/bin 2>&1"]);
    run("setsid-prog", "/bin/sh", &["-c", "command -v setsid || echo none"]);
}

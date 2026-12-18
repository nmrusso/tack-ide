//! Temporary: how FSEvents (through notify 9) reports changes around a watch's start.
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use notify::{Event, RecursiveMode, Watcher};

fn ns(t: SystemTime) -> i128 {
    t.duration_since(UNIX_EPOCH).unwrap().as_nanos() as i128
}

fn ctime_ns(path: &Path) -> Option<i128> {
    let m = fs::symlink_metadata(path).ok()?;
    Some(m.ctime() as i128 * 1_000_000_000 + m.ctime_nsec() as i128)
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("probe-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(&dir).unwrap()
}

fn show(label: &str, rx: &mpsc::Receiver<(Instant, notify::Result<Event>)>, start: Instant, t0: SystemTime, wait: Duration) {
    let end = Instant::now() + wait;
    while let Ok((at, ev)) = rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
        match ev {
            Ok(ev) => {
                for p in &ev.paths {
                    let c = ctime_ns(p).map(|c| (c - ns(t0)) / 1000);
                    println!("{label}: +{:>5}ms {:?} {} flags={:?} ctime-t0={:?}us", (at - start).as_millis(), ev.kind, p.display(), ev.attrs.flag(), c);
                }
            }
            Err(e) => println!("{label}: error {e}"),
        }
    }
}

fn watcher(dir: &Path) -> (notify::RecommendedWatcher, mpsc::Receiver<(Instant, notify::Result<Event>)>, Instant, SystemTime) {
    let (tx, rx) = mpsc::channel();
    let mut w = notify::recommended_watcher(move |e| { let _ = tx.send((Instant::now(), e)); }).unwrap();
    let t0 = SystemTime::now();
    let start = Instant::now();
    w.watch(dir, RecursiveMode::Recursive).unwrap();
    println!("watch took {}us", start.elapsed().as_micros());
    (w, rx, start, t0)
}

fn main() {
    let out = std::process::Command::new("sh").args(["-c", "ulimit -Sn; ulimit -Hn; sysctl kern.maxfilesperproc"]).output().unwrap();
    println!("limits: {}", String::from_utf8_lossy(&out.stdout).replace('\n', " "));

    // Timestamp granularity: ctime of files created in a row against the clock.
    let g = scratch("grain");
    for i in 0..10 {
        let before = SystemTime::now();
        let p = g.join(format!("f{i}"));
        fs::write(&p, "x").unwrap();
        let after = SystemTime::now();
        let c = ctime_ns(&p).unwrap();
        println!("grain: ctime-before={}us after-ctime={}us ctime_nsec={}", (c - ns(before)) / 1000, (ns(after) - c) / 1000, c % 1_000_000_000);
    }

    for round in 0..3 {
        // A: write right after the watch.
        let a = scratch(&format!("a{round}"));
        let (w, rx, start, t0) = watcher(&a);
        fs::write(a.join("marker"), "").unwrap();
        show(&format!("A{round}"), &rx, start, t0, Duration::from_millis(1500));
        drop(w);

        // B: writes right before the watch.
        let b = scratch(&format!("b{round}"));
        fs::create_dir_all(b.join("src/deep")).unwrap();
        fs::write(b.join("src/deep/b.rs"), "b").unwrap();
        fs::write(b.join(".gitignore"), "x").unwrap();
        let (w, rx, start, t0) = watcher(&b);
        show(&format!("B{round}"), &rx, start, t0, Duration::from_millis(1500));
        drop(w);

        // C: an atomic save a moment after the watch.
        let c = scratch(&format!("c{round}"));
        fs::create_dir_all(c.join("src")).unwrap();
        fs::write(c.join("src/a.rs"), "a").unwrap();
        let (w, rx, start, t0) = watcher(&c);
        std::thread::sleep(Duration::from_millis(if round == 0 { 0 } else { 300 }));
        let tmp = c.join("src/.save.tmp");
        fs::write(&tmp, "b").unwrap();
        fs::File::open(&tmp).unwrap().sync_all().unwrap();
        fs::rename(&tmp, c.join("src/a.rs")).unwrap();
        fs::File::open(c.join("src")).unwrap().sync_all().unwrap();
        show(&format!("C{round}"), &rx, start, t0, Duration::from_millis(1500));
        drop(w);
    }
}

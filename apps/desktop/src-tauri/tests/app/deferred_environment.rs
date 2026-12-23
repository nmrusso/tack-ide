//! The user's login-shell environment is resolved off the startup path: processes started
//! before it resolves wait for it (bounded) or use the one cached by the previous run.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use test_support::unix::PermissionsExt;

use shared::ProcessEnvironment;
use tack_ide_lib::login_environment::{
    DeferredUserEnvironment, LoginEnvironment, LoginEnvironmentError, UserEnvironment,
    environment_cache_path, environment_cache_path_in,
};
use test_support::{TIMEOUT, eventually, scratch_dir};

/// What the fake login shell answers.
type Answer = Result<Vec<(String, String)>, LoginEnvironmentError>;

/// A login shell that answers when the test says so.
struct Gate {
    answer: Mutex<mpsc::Receiver<Answer>>,
}

impl LoginEnvironment for Gate {
    fn variables(&self) -> Result<Vec<(String, String)>, LoginEnvironmentError> {
        self.answer
            .lock()
            .expect("lock")
            .recv()
            .unwrap_or_else(|_| Err(LoginEnvironmentError::Failed("gone".to_owned())))
    }
}

fn gate() -> (Arc<Gate>, mpsc::Sender<Answer>) {
    let (send, answer) = mpsc::channel();
    (
        Arc::new(Gate {
            answer: Mutex::new(answer),
        }),
        send,
    )
}

fn vars(path: &str) -> Vec<(String, String)> {
    vec![("PATH".to_owned(), path.to_owned())]
}

#[test]
fn without_a_cache_a_process_started_early_waits_for_the_login_shell() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let (shell, answer) = gate();
    let environment = DeferredUserEnvironment::start(
        shell,
        Some(environment_cache_path_in(&dir)),
        Duration::from_secs(10),
    );

    let reader = thread::spawn(move || environment.path());
    thread::sleep(Duration::from_millis(100));
    answer.send(Ok(vars("/login/bin"))).expect("answered");

    assert_eq!(reader.join().expect("read"), "/login/bin");
}

#[test]
fn the_wait_is_bounded_and_then_the_apps_own_environment_is_used() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let (shell, _answer) = gate();
    let environment = DeferredUserEnvironment::start(
        shell,
        Some(environment_cache_path_in(&dir)),
        Duration::from_millis(200),
    );

    let started = Instant::now();
    let path = environment.path();

    assert!(started.elapsed() < Duration::from_secs(5));
    let own = UserEnvironment::of_this_process();
    let path = path.into_string().expect("text");
    assert!(!own.path().is_empty());
    assert!(path.starts_with(own.path().trim_end_matches(':')), "{path}");
}

/// The environment a desktop gives the app, for a user whose home is `home`.
/// The usual folders outside any home (Homebrew's on macOS, none on Linux), each after a `:`.
fn system_folders() -> String {
    process::usual_bin_folders(&[])
        .iter()
        .map(|folder| format!(":{}", folder.display()))
        .collect()
}

fn desktop_environment(home: &std::path::Path) -> UserEnvironment {
    UserEnvironment::new(vec![
        ("PATH".to_owned(), "/usr/bin:/bin".to_owned()),
        ("HOME".to_owned(), home.display().to_string()),
    ])
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn while_the_login_shell_is_unknown_the_usual_folders_of_programs_are_searched_too() {
    let home = scratch_dir();
    let local = home.folder(".local/bin");
    let bun = home.folder(".bun/bin");
    let expected = format!(
        "/usr/bin:/bin:{}:{}{}",
        local.display(),
        bun.display(),
        system_folders()
    );
    let (shell, answer) = gate();
    let environment = DeferredUserEnvironment::start_over(
        desktop_environment(home.path()),
        shell,
        None,
        Duration::from_millis(100),
    );

    assert_eq!(environment.path(), expected.as_str(), "past the wait");

    // Slower than the wait: what starts later gets it all the same.
    answer.send(Ok(vars("/login/bin"))).expect("answered");
    assert!(
        eventually(TIMEOUT, || environment.path() == "/login/bin"),
        "the late answer was never used"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the login shell's environment (on Windows the app's own is the user's)"
)]
fn a_login_shell_that_fails_without_a_cache_leaves_the_usual_folders_at_once() {
    let home = scratch_dir();
    let local = home.folder(".local/bin");
    let (shell, answer) = gate();
    let environment = DeferredUserEnvironment::start_over(
        desktop_environment(home.path()),
        shell,
        None,
        Duration::from_secs(60),
    );
    let started = Instant::now();
    answer
        .send(Err(LoginEnvironmentError::Failed("boom".to_owned())))
        .expect("answered");

    assert_eq!(
        environment.path(),
        format!("/usr/bin:/bin:{}{}", local.display(), system_folders()).as_str()
    );
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: file modes, owners or inodes, which Windows has not"
)]
fn a_resolved_environment_is_cached_privately_and_used_at_once_by_the_next_start() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let cache = environment_cache_path_in(&dir);
    let (shell, answer) = gate();
    let first = DeferredUserEnvironment::start(shell, Some(cache.clone()), Duration::from_secs(10));
    answer.send(Ok(vars("/login/bin"))).expect("answered");
    assert_eq!(first.path(), "/login/bin");
    assert!(eventually(TIMEOUT, || cache.exists()), "never cached");
    assert_eq!(
        fs::metadata(&cache).expect("cache").permissions().mode() & 0o777,
        0o600,
        "it may hold secrets"
    );

    let (slow_shell, later) = gate();
    let next = DeferredUserEnvironment::start(slow_shell, Some(cache), Duration::from_secs(10));
    let started = Instant::now();
    assert_eq!(next.path(), "/login/bin", "the cached one, without waiting");
    assert!(started.elapsed() < Duration::from_secs(1));

    later.send(Ok(vars("/refreshed/bin"))).expect("answered");
    assert!(
        eventually(TIMEOUT, || next.path() == "/refreshed/bin"),
        "the refresh never replaced it"
    );
}

#[test]
fn without_a_private_folder_the_environment_is_used_but_not_cached() {
    let (shell, answer) = gate();
    let environment = DeferredUserEnvironment::start(shell, None, Duration::from_secs(10));

    answer.send(Ok(vars("/login/bin"))).expect("answered");

    assert_eq!(environment.path(), "/login/bin");
}

#[test]
fn the_cache_lives_in_the_users_data_dir_or_nowhere() {
    assert_eq!(
        environment_cache_path(),
        dirs::data_dir().map(|data_dir| environment_cache_path_in(&data_dir))
    );
}

#[test]
fn a_login_shell_that_fails_falls_back_to_the_cache() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let cache = environment_cache_path_in(&dir);
    let (shell, answer) = gate();
    let first = DeferredUserEnvironment::start(shell, Some(cache.clone()), Duration::from_secs(10));
    answer.send(Ok(vars("/login/bin"))).expect("answered");
    first.path();
    assert!(eventually(TIMEOUT, || cache.exists()), "never cached");

    let (broken, fails) = gate();
    let next = DeferredUserEnvironment::start(broken, Some(cache), Duration::from_secs(10));
    fails
        .send(Err(LoginEnvironmentError::Failed("boom".to_owned())))
        .expect("answered");
    thread::sleep(Duration::from_millis(100));

    assert_eq!(next.path(), "/login/bin");
}

#[test]
fn only_allow_listed_variables_are_cached_but_all_are_used_in_memory() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let cache = environment_cache_path_in(&dir);
    let (shell, answer) = gate();
    let first = DeferredUserEnvironment::start(shell, Some(cache.clone()), Duration::from_secs(10));
    let resolved: Vec<(String, String)> = [
        ("PATH", "/login/bin"),
        ("HOME", "/home/someone"),
        ("LC_ALL", "C.UTF-8"),
        ("XDG_CONFIG_HOME", "/home/someone/.config"),
        ("SDKMAN_DIR", "/home/someone/.sdkman"),
        ("GITHUB_TOKEN", "ghp_fake"),
        ("OPENAI_API_KEY", "sk-fake"),
        ("VAULT_AUTH_DIR", "/home/someone/.vault"),
        ("CREDENTIALS_HOME", "/home/someone/.creds"),
        ("EDITOR", "vim"),
        ("WEIRD_HOME", "not-a-path"),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect();
    answer.send(Ok(resolved.clone())).expect("answered");
    assert_eq!(first.path(), "/login/bin");
    assert_eq!(
        &*first.variables(),
        resolved.as_slice(),
        "the full set in memory"
    );
    assert!(eventually(TIMEOUT, || cache.exists()), "never cached");

    let cached: Vec<(String, String)> =
        serde_json::from_str(&fs::read_to_string(&cache).expect("cache")).expect("json");
    let mut names: Vec<&str> = cached.iter().map(|(name, _)| name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        ["HOME", "LC_ALL", "PATH", "SDKMAN_DIR", "XDG_CONFIG_HOME"]
    );
}

#[test]
fn the_cache_allow_list_keeps_paths_and_locale_and_never_secrets() {
    use tack_ide_lib::login_environment::is_cacheable;

    for (name, value) in [
        ("PATH", "/usr/bin"),
        ("HOME", "/home/someone"),
        ("SHELL", "/bin/zsh"),
        ("LANG", "es_AR.UTF-8"),
        ("LC_CTYPE", "C.UTF-8"),
        ("XDG_DATA_DIRS", "/usr/share"),
        ("NVM_DIR", "/home/someone/.nvm"),
        ("NODE_PATH", "/usr/lib/node"),
        ("PYENV_ROOT", "/home/someone/.pyenv"),
        ("CARGO_HOME", "/home/someone/.cargo"),
        ("RUSTUP_HOME", "/home/someone/.rustup"),
        ("GOPATH", "/home/someone/go"),
        ("JAVA_HOME", "/usr/lib/jvm/default"),
        ("ANDROID_HOME", "~/Android"),
        ("BUN_ROOT", "/opt/bun"),
    ] {
        assert!(is_cacheable(name, value), "{name} dropped");
    }
    for (name, value) in [
        ("GITHUB_TOKEN", "x"),
        ("ANTHROPIC_API_KEY", "x"),
        ("AWS_SECRET_ACCESS_KEY", "x"),
        ("DB_PASSWORD", "x"),
        ("SSH_AUTH_SOCK", "/run/user/1000/ssh"),
        ("GOOGLE_CREDENTIALS_DIR", "/home/someone/.gcp"),
        ("TOKEN_HOME", "/home/someone/.tokens"),
        ("KEYS_DIR", "/home/someone/.keys"),
        ("MY_HOME", "relative/path"),
        ("EDITOR", "vim"),
        ("DATABASE_URL", "postgres://u:p@h/db"),
    ] {
        assert!(!is_cacheable(name, value), "{name} kept");
    }
}

/// A variable of the app's own environment the cache never keeps (cargo sets several).
fn uncached_app_variable() -> (String, String) {
    use tack_ide_lib::login_environment::is_cacheable;

    std::env::vars()
        .find(|(name, value)| !is_cacheable(name, value) && name != "PATH")
        .expect("the test process has a variable the cache never keeps")
}

/// Starts with a cache written by a previous run (`PATH` = `/cached/bin`).
fn started_with_a_cache(
    dir: &std::path::Path,
) -> (Arc<DeferredUserEnvironment>, mpsc::Sender<Answer>) {
    let cache = environment_cache_path_in(dir);
    let (shell, answer) = gate();
    let first = DeferredUserEnvironment::start(shell, Some(cache.clone()), Duration::from_secs(10));
    answer.send(Ok(vars("/cached/bin"))).expect("answered");
    first.path();
    assert!(eventually(TIMEOUT, || cache.exists()), "never cached");
    let (slow_shell, later) = gate();
    (
        DeferredUserEnvironment::start(slow_shell, Some(cache), Duration::from_secs(10)),
        later,
    )
}

#[test]
fn before_the_login_shell_answers_the_cache_is_laid_over_the_apps_own_environment() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let (name, value) = uncached_app_variable();
    let (next, _later) = started_with_a_cache(&dir);

    let variables = next.variables();
    let get = |wanted: &str| {
        variables
            .iter()
            .filter(|(name, _)| name == wanted)
            .map(|(_, value)| value.as_str())
            .collect::<Vec<_>>()
    };

    assert_eq!(get("PATH"), ["/cached/bin"], "the cached one wins, once");
    assert_eq!(
        get(&name),
        [value.as_str()],
        "{name} kept from the app's own"
    );
}

#[test]
fn a_login_shell_that_fails_after_a_cache_keeps_the_apps_own_variables() {
    let scratch = scratch_dir();
    let dir = scratch.path().to_path_buf();
    let (name, value) = uncached_app_variable();
    let (next, fails) = started_with_a_cache(&dir);
    fails
        .send(Err(LoginEnvironmentError::Failed("boom".to_owned())))
        .expect("answered");
    thread::sleep(Duration::from_millis(100));

    assert_eq!(next.path(), "/cached/bin");
    assert!(
        next.variables()
            .iter()
            .any(|(found, found_value)| *found == name && *found_value == value),
        "{name} lost"
    );
}

/// S15: versions that let the AppImage's environment through saved it.
#[test]
#[cfg_attr(not(unix), ignore = "Unix only: `:`-separated search paths")]
fn the_mount_of_an_appimage_saved_by_an_older_version_is_not_used() {
    let scratch = scratch_dir();
    let cache = environment_cache_path_in(scratch.path());
    fs::create_dir_all(cache.parent().expect("folder")).expect("folder");
    fs::write(
        &cache,
        r#"[["PATH","/home/dev/bin:/tmp/.mount_Tack-IOlDoLd/usr/bin/:/usr/bin"],
            ["PYTHONHOME","/tmp/.mount_Tack-IOlDoLd/usr/"]]"#,
    )
    .expect("cache");
    let (shell, _answer) = gate();

    let environment = DeferredUserEnvironment::start_over(
        UserEnvironment::new(Vec::new()),
        shell,
        Some(cache),
        Duration::from_secs(10),
    );

    assert_eq!(
        environment.known_now().to_vec(),
        vars("/home/dev/bin:/usr/bin")
    );
}

//! The pull requests of the worktrees sessions and subagents work in, through the real modules
//! (real `git`), wired as in `run()`. A subagent's is followed from its first call there, stays
//! known once it ended and its worktree was removed, and goes when the user clears it. A
//! session's stays followed while its hooks report the main checkout again (back and forth) and
//! after the app restarts, where it is restored at its launch folder, with no hook at all; its
//! removed worktree is asked about from its repository, as a subagent's is. Fake
//! `claude` and `gh` stand in for the real ones.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;
use test_support::unix::symlink;

use agents::wiring::AgentHandlers;
use agents::{AgentStatusView, DismissAgentCommand, FindSessionAgentsQuery};
use projects::OpenProjectCommand;
use projects::wiring::ProjectHandlers;
use providers::wiring::{ProviderHandlers, activity_source};
use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudeSubagent, ClaudeToolUse, ProviderActivity,
    ProviderKindView,
};
use pulls::wiring::{PullHandlers, PullRequestPolling};
use pulls::{PullRequestForQuery, SyncTrackedWorktreesCommand};
use serde_json::json;
use sessions::wiring::SessionHandlers;
use sessions::{CreateSessionCommand, ListOpenSessionsQuery, SessionOutput, SessionView};
use settings::wiring::SettingsHandlers;
use shared::{
    BroadcastEventBus, EventBus, FixedProcessEnvironment, SessionId, SystemClock, Timestamp,
};
use terminals::wiring::TerminalHandlers;
use test_support::{
    ScratchDir, TIMEOUT, eventually, git, open_migrated_database, scratch_dir, wait_for_event,
};

const AGENT: &str = "a9f7d9df48e7b6959";

/// Nobody reads the session's output.
struct Unread;

impl SessionOutput for Unread {
    fn send(&self, _chunk: Vec<u8>) {}
}

/// The real modules, polling every 20 ms.
struct App {
    projects: ProjectHandlers,
    terminals: TerminalHandlers,
    sessions: SessionHandlers,
    agents: AgentHandlers,
    pulls: PullHandlers,
    activity: Arc<BroadcastEventBus<ActivityReported>>,
    polling: PullRequestPolling,
    /// When the next hook fires (each one after the last).
    next_hook_at: AtomicI64,
}

impl App {
    /// A run of the app on the data in `scratch` (a later run reads what an earlier one saved).
    fn new(scratch: &ScratchDir) -> Self {
        let bin = scratch.folder("bin");
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        if !bin.join("claude").exists() {
            symlink(fixtures.join("fake_claude.sh"), bin.join("claude")).expect("fake claude");
            symlink(fixtures.join("fake_gh.sh"), bin.join("gh")).expect("fake gh");
        }
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").expect("PATH"));
        let environment = Arc::new(FixedProcessEnvironment::new(vec![(
            "PATH".to_owned(),
            path,
        )]));
        let database = open_migrated_database(scratch.path());
        let settings = SettingsHandlers::in_memory();
        let clock = Arc::new(SystemClock);
        let projects = ProjectHandlers::new(database.pool().clone(), clock.clone());
        let providers = ProviderHandlers::new(environment.clone(), None, None);
        let terminals = TerminalHandlers::new(environment.clone(), &settings);
        let sessions = SessionHandlers::new(
            database.pool().clone(),
            &projects,
            &providers,
            &terminals,
            &settings,
            clock.clone(),
        );
        let agents =
            AgentHandlers::new(sessions.clone(), projects.clone(), &settings, clock.clone());
        let pulls = PullHandlers::new(sessions.clone(), agents.clone(), environment, clock);
        let activity = Arc::new(BroadcastEventBus::<ActivityReported>::default());
        {
            // As the app does: the subscribers run on Tauri's runtime.
            let _runtime = tauri::async_runtime::handle().inner().enter();
            agents
                .start_event_handlers(activity_source(activity.clone()).as_ref())
                .expect("agents subscribed");
            sessions
                .start_activity_tracking(activity_source(activity.clone()))
                .expect("sessions subscribed");
            pulls
                .start_event_handlers(sessions.events(), agents.events())
                .expect("pulls subscribed");
        }
        let polling = pulls
            .start_polling(Duration::from_millis(20))
            .expect("polling");
        Self {
            projects,
            terminals,
            sessions,
            agents,
            pulls,
            activity,
            polling,
            next_hook_at: AtomicI64::new(1_800_000_000_000),
        }
    }

    /// A Claude session in the project at `root`.
    fn session_in(&self, root: &Path) -> SessionId {
        let project = self
            .projects
            .open_project
            .handle(OpenProjectCommand {
                path: root.display().to_string(),
            })
            .expect("project opened");
        let session = self
            .sessions
            .create_session
            .handle(
                CreateSessionCommand {
                    project_id: project.id,
                    provider: ProviderKindView::Claude,
                    name: None,
                    launch_options: None,
                    worktree: None,
                    cols: 80,
                    rows: 24,
                },
                Arc::new(Unread),
            )
            .expect("session created");
        SessionId::parse(&session.id).expect("id")
    }

    /// The session's Claude fired `hook`.
    fn hook(&self, session_id: SessionId, hook: ClaudeHook) {
        self.hook_in(session_id, None, hook);
    }

    /// The session's Claude fired `hook`, its main agent working in `cwd`.
    fn hook_in(&self, session_id: SessionId, cwd: Option<&Path>, hook: ClaudeHook) {
        let at = self.next_hook_at.fetch_add(1_000, Ordering::SeqCst);
        self.activity.publish(ActivityReported {
            session_id,
            at: Timestamp::from_millis(at),
            fired: None,
            activity: ProviderActivity::Claude(ClaudeHookEvent {
                claude_session_id: None,
                transcript_path: None,
                cwd: cwd.map(Path::to_path_buf),
                hook,
            }),
        });
    }

    /// The open session `id`, as the UI lists it.
    fn session(&self, id: SessionId) -> Option<SessionView> {
        self.sessions
            .list_open_sessions
            .handle(ListOpenSessionsQuery {})
            .into_iter()
            .find(|session| session.id == id.to_string())
    }

    /// The session's main agent works in `cwd` now (its hooks say so), and the session knows it.
    fn works_in(&self, id: SessionId, cwd: &Path) {
        self.hook_in(id, Some(cwd), ClaudeHook::UserPromptSubmit);
        let worktree = cwd.display().to_string();
        assert!(
            eventually(TIMEOUT, || self
                .session(id)
                .and_then(|session| session.active_worktree)
                == Some(worktree.clone())),
            "never moved to {worktree}: {:?}",
            self.session(id)
        );
    }

    /// Whether the pull request of `worktree` is followed for it (someone works there).
    fn follows(&self, worktree: &str) -> bool {
        self.known(worktree)
            .is_some_and(|(worktrees, _)| worktrees.iter().any(|known| known == worktree))
    }

    fn status(&self, session_id: SessionId) -> Option<AgentStatusView> {
        self.agents
            .find_session_agents
            .handle(FindSessionAgentsQuery { session_id })
            .first()
            .map(|run| run.status.clone())
    }

    /// The worktrees on the branch of `worktree` and its pull request, when known.
    fn known(&self, worktree: &str) -> Option<(Vec<String>, Option<u32>)> {
        let view = self
            .pulls
            .pull_request_for
            .handle(PullRequestForQuery {
                worktree_path: worktree.to_owned(),
            })
            .expect("answered")?;
        Some((view.worktrees, view.status.map(|status| status.number)))
    }

    fn stop(self) {
        self.polling.stop();
        self.sessions.shutdown();
        self.terminals.shutdown();
    }
}

fn subagent() -> ClaudeSubagent {
    ClaudeSubagent {
        agent_id: AGENT.to_owned(),
        agent_type: Some("general-purpose".to_owned()),
    }
}

/// A repository with a linked worktree on `login`: its root and the worktree's.
fn repository(scratch: &ScratchDir) -> (PathBuf, PathBuf) {
    let root = scratch.folder("project");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "Start"]);
    let worktree = root.join(".claude/worktrees/login");
    let path = worktree.display().to_string();
    git(&root, &["worktree", "add", "-q", "-b", "login", &path]);
    (root, worktree)
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_ended_subagents_pull_request_is_followed_until_the_user_clears_it() {
    let scratch = scratch_dir();
    let (root, worktree) = repository(&scratch);
    let path = worktree.display().to_string();
    let app = App::new(&scratch);
    let mut news = app.pulls.changed().subscribe();
    let id = app.session_in(&root);

    app.hook(id, ClaudeHook::SubagentStart(subagent()));
    app.hook(
        id,
        ClaudeHook::PreToolUse(ClaudeToolUse {
            tool_name: "Write".to_owned(),
            tool_use_id: Some("t-1".to_owned()),
            tool_input: json!({}),
            subagent: Some(subagent()),
            paths: vec![worktree.join("login.ts")],
        }),
    );
    let followed = wait_for_event(&mut news, TIMEOUT, |changed| {
        let on_it = changed.pull_request.worktrees.contains(&worktree);
        on_it.then_some(changed.pull_request)
    })
    .expect("the worktree's pull request is followed");
    assert_eq!(followed.status.map(|status| status.number), Some(42));

    app.hook(
        id,
        ClaudeHook::SubagentStop {
            subagent: subagent(),
            last_assistant_message: None,
            agent_transcript_path: None,
        },
    );
    assert!(
        eventually(TIMEOUT, || app.status(id) == Some(AgentStatusView::Done)),
        "never done: {:?}",
        app.status(id)
    );
    git(&root, &["worktree", "remove", "--force", &path]);

    assert_eq!(
        app.known(&path),
        Some((vec![path.clone()], Some(42))),
        "known though its worktree is gone"
    );

    app.agents
        .dismiss_agent
        .handle(DismissAgentCommand {
            session_id: id.to_string(),
            agent_id: AGENT.to_owned(),
        })
        .expect("cleared");
    assert!(
        eventually(TIMEOUT, || app.known(&path).is_none()),
        "still followed once cleared"
    );
    app.stop();
}

/// A Claude session in `root` whose CLI runs (its hooks count from then on).
fn running_session(app: &App, root: &Path) -> SessionId {
    let id = app.session_in(root);
    assert!(
        eventually(TIMEOUT, || app
            .session(id)
            .is_some_and(|session| session.terminal_id.is_some())),
        "its CLI never ran"
    );
    id
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_sessions_pull_request_stays_followed_while_its_hooks_go_back_to_the_main_checkout() {
    let scratch = scratch_dir();
    let (root, worktree) = repository(&scratch);
    let path = worktree.display().to_string();
    let app = App::new(&scratch);
    let id = running_session(&app, &root);

    app.works_in(id, &worktree);
    assert!(
        eventually(TIMEOUT, || app.follows(&path)),
        "the worktree's pull request is followed"
    );

    for cwd in [&root, &worktree, &root] {
        app.works_in(id, cwd);
        app.pulls
            .sync_tracked_worktrees
            .handle(SyncTrackedWorktreesCommand {});
        assert!(
            app.follows(&path),
            "dropped once it worked in {}",
            cwd.display()
        );
    }
    assert_eq!(
        app.session(id).and_then(|session| session.work_worktree),
        Some(path)
    );
    app.stop();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_sessions_removed_worktree_keeps_its_pull_request_from_its_repository() {
    let scratch = scratch_dir();
    let (root, worktree) = repository(&scratch);
    let path = worktree.display().to_string();
    let app = App::new(&scratch);
    let id = running_session(&app, &root);
    app.works_in(id, &worktree);
    app.works_in(id, &root);
    assert!(eventually(TIMEOUT, || app.follows(&path)), "followed");

    git(&root, &["worktree", "remove", "--force", &path]);
    app.pulls
        .sync_tracked_worktrees
        .handle(SyncTrackedWorktreesCommand {});

    assert_eq!(
        app.known(&path),
        Some((vec![path.clone()], Some(42))),
        "known though its worktree is gone"
    );
    app.stop();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn after_a_restart_a_sessions_pull_request_is_followed_again_without_any_hook() {
    let scratch = scratch_dir();
    let (root, worktree) = repository(&scratch);
    let path = worktree.display().to_string();
    let app = App::new(&scratch);
    let id = running_session(&app, &root);
    app.works_in(id, &worktree);
    app.works_in(id, &root);
    app.stop();

    let app = App::new(&scratch);

    let restored = app.session(id).expect("left open");
    assert_eq!(
        restored.cwd,
        root.display().to_string(),
        "at its launch folder"
    );
    assert_eq!(restored.work_worktree, Some(path.clone()));
    assert!(
        eventually(TIMEOUT, || app.follows(&path)),
        "the worktree's pull request is followed again"
    );
    app.stop();
}

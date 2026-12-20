use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use agents::RecordAgentActivityCommand;
use agents::wiring::AgentHandlers;
use projects::OpenProjectCommand;
use projects::wiring::ProjectHandlers;
use providers::wiring::ProviderHandlers;
use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudeSubagent, ClaudeToolUse, ProviderActivity,
    ProviderKindView,
};
use reviews::wiring::ReviewHandlers;
use reviews::{
    AddReviewCommentCommand, DiffSideView, InputDeliveryView, ListReviewCommentsQuery,
    PreviewReviewQuery, ReanchorReviewCommentsCommand, ReviewCommentStateView,
};
use serde_json::json;
use sessions::wiring::SessionHandlers;
use sessions::{
    CreateSessionCommand, RestoreSessionSetCommand, SaveSessionForLaterCommand, SessionOutput,
};
use settings::wiring::SettingsHandlers;
use shared::{Clock, FixedProcessEnvironment, SessionId, SystemClock};
use terminals::KillAllTerminalsCommand;
use terminals::wiring::TerminalHandlers;
use test_support::{
    ScratchDir, TIMEOUT, eventually, fake_program, git, open_migrated_database, scratch_dir,
};

use crate::support::previewed;

const AGENT: &str = "a4a24bec287c0acb5";

/// Everything a terminal printed, as text.
#[derive(Default)]
struct Printed(Mutex<Vec<u8>>);

impl Printed {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().expect("lock")).into_owned()
    }
}

impl SessionOutput for Printed {
    fn send(&self, chunk: Vec<u8>) {
        self.0.lock().expect("lock").extend(chunk);
    }
}

struct App {
    terminals: TerminalHandlers,
    sessions: SessionHandlers,
    agents: AgentHandlers,
    reviews: ReviewHandlers,
    session_id: String,
    printed: Arc<Printed>,
    root: ScratchDir,
    _bin: ScratchDir,
    _data: ScratchDir,
}

impl Drop for App {
    fn drop(&mut self) {
        self.terminals
            .kill_all_terminals
            .handle(KillAllTerminalsCommand);
    }
}

/// The modules as the app wires them, with `claude` the fake that prints what it reads, a
/// project on a git repository with `src/lib.rs` committed, and one Claude session running.
fn start() -> App {
    let bin = scratch_dir();
    fake_program(bin.path(), "claude", "claude-reading-input");
    let root = scratch_dir();
    fs::create_dir_all(root.path().join("src")).expect("src");
    fs::write(root.path().join("src/lib.rs"), "fn a() {}\nfn b() {}\n").expect("file");
    git(root.path(), &["init", "-q", "-b", "main"]);
    git(root.path(), &["add", "."]);
    git(root.path(), &["commit", "-q", "-m", "start"]);
    let data = scratch_dir();
    let database = open_migrated_database(data.path());
    let pool = database.pool().clone();

    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let projects = ProjectHandlers::new(pool.clone(), clock.clone());
    let providers = ProviderHandlers::new(
        Arc::new(FixedProcessEnvironment::new(vec![(
            "PATH".to_owned(),
            bin.path().display().to_string(),
        )])),
        None,
        None,
    );
    let terminals = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &SettingsHandlers::in_memory(),
    );
    let sessions = SessionHandlers::new(
        pool.clone(),
        &projects,
        &providers,
        &terminals,
        &SettingsHandlers::in_memory(),
        clock.clone(),
    );
    let agents = AgentHandlers::new(
        sessions.clone(),
        projects.clone(),
        &SettingsHandlers::in_memory(),
        clock.clone(),
    );
    let reviews = ReviewHandlers::new(pool, &sessions, &agents, clock);
    let project_id = projects
        .open_project
        .handle(OpenProjectCommand {
            path: root.path().display().to_string(),
        })
        .expect("project opened")
        .id;
    let printed = Arc::new(Printed::default());
    let session = sessions
        .create_session
        .handle(
            CreateSessionCommand {
                project_id,
                provider: ProviderKindView::Claude,
                name: None,
                worktree: None,
                cols: 80,
                rows: 24,
                launch_options: None,
            },
            printed.clone(),
        )
        .expect("created");
    assert!(
        eventually(TIMEOUT, || printed.text().contains("ready")),
        "{}",
        printed.text()
    );
    App {
        terminals,
        sessions,
        agents,
        reviews,
        session_id: session.id,
        printed,
        root,
        _bin: bin,
        _data: data,
    }
}

impl App {
    fn worktree(&self) -> String {
        self.root.path().display().to_string()
    }

    /// The session's main agent launched subagent `AGENT` and it started.
    fn launch_subagent(&self) {
        let session_id = SessionId::parse(&self.session_id).expect("id");
        let report = |hook| RecordAgentActivityCommand {
            activity: ActivityReported {
                session_id,
                at: SystemClock.now(),
                fired: None,
                activity: ProviderActivity::Claude(ClaudeHookEvent {
                    claude_session_id: None,
                    transcript_path: None,
                    cwd: None,
                    hook,
                }),
            },
        };
        self.agents
            .record_agent_activity
            .handle(report(ClaudeHook::PreToolUse(ClaudeToolUse {
                tool_name: "Agent".to_owned(),
                tool_use_id: Some("toolu_1".to_owned()),
                tool_input: json!({
                    "description": "Implement T1",
                    "prompt": "Do it.",
                    "subagent_type": "rust-feature-builder"
                }),
                subagent: None,
                paths: Vec::new(),
            })));
        self.agents
            .record_agent_activity
            .handle(report(ClaudeHook::SubagentStart(ClaudeSubagent {
                agent_id: AGENT.to_owned(),
                agent_type: Some("rust-feature-builder".to_owned()),
            })));
    }

    fn comment(&self, start: u32, snippet: &str, body: &str) {
        self.reviews
            .add_review_comment
            .handle(AddReviewCommentCommand {
                session_id: self.session_id.clone(),
                subagent_id: Some(AGENT.to_owned()),
                worktree_path: self.worktree(),
                file: "src/lib.rs".to_owned(),
                side: DiffSideView::New,
                start_line: start,
                end_line: start,
                snippet: snippet.to_owned(),
                body: body.to_owned(),
            })
            .expect("commented");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the fake reads its terminal raw (`stty`), which takes the console API, through `unsafe`, on Windows"
)]
fn a_subagents_review_reaches_its_parent_sessions_cli_as_one_paste_naming_the_subagent() {
    let app = start();
    app.launch_subagent();
    app.comment(2, "fn b() {}", "Give b a body.");

    let sent = app
        .reviews
        .send_review
        .handle(previewed(
            &app.reviews,
            PreviewReviewQuery {
                session_id: app.session_id.clone(),
                worktree_path: app.worktree(),
                subagent_id: Some(AGENT.to_owned()),
                note: None,
            },
        ))
        .expect("sent");

    assert_eq!(sent.delivery, InputDeliveryView::Delivered);
    assert!(
        eventually(TIMEOUT, || app.printed.text().ends_with("^M")),
        "{}",
        app.printed.text()
    );
    let typed = app.printed.text();
    let typed = typed.split_once("ready").expect("ready").1.trim_start();
    assert!(typed.starts_with("^[[200~Code review of the work of your subagent `rust-feature-builder` (`Implement T1`, id `a4a24bec287c0acb5`)"), "{typed}");
    assert!(typed.ends_with("Give b a body.\n^[[201~^M"), "{typed}");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the fake reads its terminal raw (`stty`), which takes the console API, through `unsafe`, on Windows"
)]
fn a_draft_follows_its_line_in_the_worktrees_file_on_disk() {
    let app = start();
    app.comment(2, "fn b() {}", "Give b a body.");
    fs::write(
        app.root.path().join("src/lib.rs"),
        "// header\nfn a() {}\nfn b() {}\n",
    )
    .expect("edited");

    let changed = app
        .reviews
        .reanchor_review_comments
        .handle(ReanchorReviewCommentsCommand {
            worktree: PathBuf::from(app.worktree()),
        })
        .expect("re-anchored");

    assert_eq!(changed, 1);
    let listed = app
        .reviews
        .list_review_comments
        .handle(ListReviewCommentsQuery {
            session_id: app.session_id.clone(),
            worktree_path: app.worktree(),
        })
        .expect("listed");
    assert_eq!(
        (listed[0].start_line, listed[0].state),
        (3, ReviewCommentStateView::Draft)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Unix only: the fake reads its terminal raw (`stty`), which takes the console API, through `unsafe`, on Windows"
)]
fn a_session_saved_for_later_finds_its_unsent_comments_when_it_comes_back() {
    let app = start();
    app.comment(2, "fn b() {}", "Give b a body.");
    let saved = app
        .sessions
        .save_session_for_later
        .handle(SaveSessionForLaterCommand {
            session_id: app.session_id.clone(),
        })
        .expect("saved");

    app.sessions
        .restore_session_set
        .handle(RestoreSessionSetCommand {
            set_id: saved.id,
            forget: true,
        })
        .expect("restored");

    let open = app
        .sessions
        .list_open_sessions
        .handle(sessions::ListOpenSessionsQuery {});
    assert_eq!(open.len(), 1);
    let listed = app
        .reviews
        .list_review_comments
        .handle(ListReviewCommentsQuery {
            session_id: open[0].id.clone(),
            worktree_path: app.worktree(),
        })
        .expect("listed");
    assert_eq!(
        (listed[0].body.as_str(), listed[0].state),
        ("Give b a body.", ReviewCommentStateView::Draft)
    );
}

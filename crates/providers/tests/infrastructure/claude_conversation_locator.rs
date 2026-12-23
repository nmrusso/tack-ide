//! `ClaudeProjectsConversationLocator` through `wiring` on temporary Claude folders laid out as
//! Claude does (`projects/<folder>/<session id>.jsonl`). The real `~/.claude` is never read.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use providers::wiring::{ProviderHandlers, claude_conversation_locator};
use providers::{ConversationPresence, LaunchMode, PlanLaunchQuery, ProviderKind};
use shared::FixedProcessEnvironment;
use test_support::{ScratchDir, scratch_dir};

const SESSION_ID: &str = "01890a5d-ac96-774b-bcce-b302099a8057";
const OTHER_ID: &str = "01890a5d-ac96-774b-bcce-b302099a8058";
/// The variable of the user's home folder, as Claude finds it.
const HOME: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };

/// A Claude folder (`$CLAUDE_CONFIG_DIR`).
struct ClaudeHome(ScratchDir);

impl ClaudeHome {
    /// With no `projects` folder yet.
    fn new() -> Self {
        Self(scratch_dir())
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn project(&self, name: &str) -> PathBuf {
        let folder = self.path().join("projects").join(name);
        fs::create_dir_all(&folder).expect("project folder");
        folder
    }

    fn conversation(&self, project: &str, session_id: &str) {
        fs::write(
            self.project(project).join(format!("{session_id}.jsonl")),
            "{}\n",
        )
        .expect("conversation file");
    }

    fn presence(&self, session_id: &str) -> ConversationPresence {
        presence_in(&[("CLAUDE_CONFIG_DIR", self.path())], session_id)
    }
}

fn environment(variables: &[(&str, &Path)]) -> Arc<FixedProcessEnvironment> {
    Arc::new(FixedProcessEnvironment::new(
        variables
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.display().to_string()))
            .collect(),
    ))
}

fn presence_in(variables: &[(&str, &Path)], session_id: &str) -> ConversationPresence {
    claude_conversation_locator(environment(variables)).presence(session_id)
}

#[test]
fn a_conversation_in_any_projects_folder_exists() {
    let claude = ClaudeHome::new();
    claude.project("-work-app");
    claude.conversation("-work-other", SESSION_ID);

    assert_eq!(claude.presence(SESSION_ID), ConversationPresence::Exists);
    // Claude names the file after the canonical id, which is also what it is given.
    assert_eq!(
        claude.presence(&SESSION_ID.to_uppercase()),
        ConversationPresence::Exists
    );
}

#[test]
fn a_conversation_no_project_has_is_missing() {
    let claude = ClaudeHome::new();
    claude.conversation("-work-app", OTHER_ID);
    // A file among the projects' folders, and a folder with the conversation's name.
    fs::write(claude.path().join("projects").join("notes.txt"), "").expect("file");
    fs::create_dir(
        claude
            .project("-work-other")
            .join(format!("{SESSION_ID}.jsonl")),
    )
    .expect("folder");

    assert_eq!(claude.presence(SESSION_ID), ConversationPresence::Missing);
}

#[test]
fn a_claude_that_never_wrote_a_conversation_has_none() {
    let claude = ClaudeHome::new();

    assert_eq!(claude.presence(SESSION_ID), ConversationPresence::Missing);
}

#[test]
fn without_claudes_folder_it_is_unknown() {
    let home = scratch_dir();

    assert_eq!(
        presence_in(&[(HOME, home.path())], SESSION_ID),
        ConversationPresence::Unknown
    );
    assert_eq!(
        presence_in(
            &[("CLAUDE_CONFIG_DIR", &home.path().join("absent"))],
            SESSION_ID
        ),
        ConversationPresence::Unknown
    );
}

#[test]
fn projects_that_are_not_a_folder_leave_it_unknown() {
    let claude = ClaudeHome::new();
    fs::write(claude.path().join("projects"), "").expect("file");

    assert_eq!(claude.presence(SESSION_ID), ConversationPresence::Unknown);
}

#[test]
#[cfg_attr(not(unix), ignore = "Unix only: a link needs no privilege there")]
fn projects_linked_to_a_folder_that_is_gone_leave_it_unknown() {
    let claude = ClaudeHome::new();
    test_support::unix::symlink(
        claude.path().join("unmounted"),
        claude.path().join("projects"),
    )
    .expect("link");

    assert_eq!(claude.presence(SESSION_ID), ConversationPresence::Unknown);
}

#[test]
#[cfg_attr(not(unix), ignore = "Unix only: a folder's modes")]
fn a_project_that_cannot_be_looked_into_leaves_it_unknown_unless_another_has_it() {
    use test_support::unix::PermissionsExt as _;

    let claude = ClaudeHome::new();
    let locked = claude.project("-work-locked");
    let set_mode = |mode| {
        fs::set_permissions(&locked, fs::Permissions::from_mode(mode)).expect("permissions");
    };
    set_mode(0o000);
    // Root reads everything: there is nothing to check as root.
    if fs::read_dir(&locked).is_err() {
        assert_eq!(claude.presence(SESSION_ID), ConversationPresence::Unknown);
        claude.conversation("-work-other", SESSION_ID);
        assert_eq!(claude.presence(SESSION_ID), ConversationPresence::Exists);
    }
    set_mode(0o700);
}

#[test]
#[cfg_attr(not(unix), ignore = "Unix only: a link needs no privilege there")]
fn a_project_or_a_conversation_linked_to_something_gone_leaves_it_unknown() {
    let project = ClaudeHome::new();
    project.conversation("-work-app", OTHER_ID);
    test_support::unix::symlink(
        project.path().join("unmounted"),
        project.path().join("projects").join("-work-linked"),
    )
    .expect("link");
    let conversation = ClaudeHome::new();
    test_support::unix::symlink(
        conversation.path().join("unmounted.jsonl"),
        conversation
            .project("-work-app")
            .join(format!("{SESSION_ID}.jsonl")),
    )
    .expect("link");

    assert_eq!(project.presence(SESSION_ID), ConversationPresence::Unknown);
    assert_eq!(project.presence(OTHER_ID), ConversationPresence::Exists);
    assert_eq!(
        conversation.presence(SESSION_ID),
        ConversationPresence::Unknown
    );
}

#[test]
fn an_id_that_is_not_a_uuid_is_never_looked_up() {
    let claude = ClaudeHome::new();
    claude.conversation("-work-app", "notes");
    claude.conversation("-work-other", SESSION_ID);

    for id in ["", "notes", "../-work-app/notes", "*"] {
        assert_eq!(claude.presence(id), ConversationPresence::Unknown, "{id}");
    }
}

#[test]
fn claudes_folder_is_its_variable_or_the_home_dot_claude() {
    let home = scratch_dir();
    let in_home = home.path().join(".claude").join("projects").join("-app");
    fs::create_dir_all(&in_home).expect("project folder");
    fs::write(in_home.join(format!("{SESSION_ID}.jsonl")), "{}\n").expect("conversation");
    let configured = ClaudeHome::new();
    configured.conversation("-app", OTHER_ID);
    let both = [
        (HOME, home.path()),
        ("CLAUDE_CONFIG_DIR", configured.path()),
    ];

    assert_eq!(
        presence_in(&both[..1], SESSION_ID),
        ConversationPresence::Exists
    );
    assert_eq!(
        presence_in(&both, SESSION_ID),
        ConversationPresence::Missing
    );
    assert_eq!(presence_in(&both, OTHER_ID), ConversationPresence::Exists);
}

#[test]
fn without_an_absolute_folder_it_is_unknown() {
    let home = scratch_dir();
    fs::create_dir_all(home.path().join(".claude").join("projects")).expect("projects");

    assert_eq!(presence_in(&[], SESSION_ID), ConversationPresence::Unknown);
    assert_eq!(
        presence_in(&[(HOME, Path::new("relative"))], SESSION_ID),
        ConversationPresence::Unknown
    );
    // Relative to wherever Claude runs: not the home's.
    for relative in ["", "claude"] {
        assert_eq!(
            presence_in(
                &[
                    (HOME, home.path()),
                    ("CLAUDE_CONFIG_DIR", Path::new(relative))
                ],
                SESSION_ID
            ),
            ConversationPresence::Unknown,
            "{relative:?}"
        );
    }
}

#[test]
fn the_production_module_resumes_only_the_conversations_claude_has() {
    let bin = scratch_dir();
    test_support::fake_program(bin.path(), "claude", "claude-session");
    let claude = ClaudeHome::new();
    claude.conversation("-work-app", SESSION_ID);
    let handlers = ProviderHandlers::new(
        environment(&[("PATH", bin.path()), ("CLAUDE_CONFIG_DIR", claude.path())]),
        None,
        None,
    );
    let resume = |session_id: &str| {
        handlers
            .plan_launch
            .handle(PlanLaunchQuery {
                mode: LaunchMode::Resume,
                kind: ProviderKind::Claude,
                cwd: bin.path().to_owned(),
                provider_session_id: Some(session_id.to_owned()),
                conversation_seen: false,
                name: None,
                options: None,
            })
            .expect("planned")
            .args
    };

    assert_eq!(resume(SESSION_ID), ["--resume", SESSION_ID]);
    assert_eq!(resume(OTHER_ID), ["--session-id", OTHER_ID]);
}

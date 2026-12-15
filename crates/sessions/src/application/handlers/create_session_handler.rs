use std::path::PathBuf;
use std::sync::Arc;

use projects::{ProjectId, WorktreeName};
use providers::{LaunchOptions, ProviderError, ProviderKind};

use crate::application::commands::create_session_command::CreateSessionCommand;
use crate::application::mappers::session_view::SessionView;
use crate::application::mappers::worktree_choice_view::WorktreeChoiceView;
use crate::application::ports::launch_options_memory::LaunchOptionsMemory;
use crate::application::ports::project_roots::ProjectRoots;
use crate::application::ports::project_worktrees::ProjectWorktrees;
use crate::application::ports::session_output::SessionOutput;
use crate::application::services::session_changes::SessionChanges;
use crate::application::services::session_launcher::SessionLauncher;
use crate::application::validations::ids::project_id;
use crate::application::validations::optional_session_name::optional_session_name;
use crate::domain::model::session::Session;
use crate::domain::model::session_name::SessionName;
use crate::domain::types::session_error::SessionError;
use shared::FailureCause;

/// Creates a session at its project's root (`Starting`, a fresh Claude session id, the name
/// given or a default one, the launch options given or the project's last ones for that
/// provider, which are remembered), publishes `SessionCreated`, then starts its CLI: `Running`,
/// or `Failed` with the reason. A failed start still returns the session (the user can restart
/// or close it).
///
/// Worktree mode (TECHNICAL.md §3.5 Project): with `create`, or `ask` and the user said so,
/// a worktree is created first (`<root>/.claude/worktrees/<name>`, new branch `<name>`) and the
/// session is created and launched there. Its name is the one chosen (taken: refused), else
/// the project's template filled with the session's name and provider (taken: `-2`, `-3`… is
/// tried). `off` never creates one. A project no longer in git starts the session at its root
/// (logged); a worktree that cannot be created otherwise fails the command before any session
/// exists.
///
/// Blocking (starts a process): async entry points run it on a blocking thread, which is why it
/// is `Clone`.
#[derive(Clone)]
pub struct CreateSessionHandler {
    changes: SessionChanges,
    projects: Arc<dyn ProjectRoots>,
    worktrees: Arc<dyn ProjectWorktrees>,
    launcher: SessionLauncher,
    memory: Arc<dyn LaunchOptionsMemory>,
}

impl CreateSessionHandler {
    /// How many numbered alternatives of a template's name are tried when it is taken.
    const NAME_ATTEMPTS: u32 = 20;

    pub(crate) fn new(
        changes: SessionChanges,
        projects: Arc<dyn ProjectRoots>,
        worktrees: Arc<dyn ProjectWorktrees>,
        launcher: SessionLauncher,
        memory: Arc<dyn LaunchOptionsMemory>,
    ) -> Self {
        Self {
            changes,
            projects,
            worktrees,
            launcher,
            memory,
        }
    }

    pub fn handle(
        &self,
        command: CreateSessionCommand,
        output: Arc<dyn SessionOutput>,
    ) -> Result<SessionView, SessionError> {
        let project_id = project_id(&command.project_id)?;
        let provider = ProviderKind::from(command.provider);
        let name = optional_session_name(command.name.as_deref())?;
        let options = match command.launch_options {
            Some(view) => LaunchOptions::try_from(view).map_err(|error| match error {
                ProviderError::ReservedLaunchArgument(flag) => {
                    SessionError::ReservedLaunchArgument(flag)
                }
                other => SessionError::InvalidLaunchOptions(other.to_string()),
            })?,
            None => self.memory.last_used(project_id, provider),
        };
        let root = self
            .projects
            .open_project_root(project_id)
            .ok_or_else(|| SessionError::ProjectNotOpen(command.project_id.clone()))?;

        // A default name is held until the session is saved (its worktree is created first,
        // without the lock): a concurrent creation never gets the same one.
        let (name, _reservation) = match name {
            Some(name) => (name, None),
            None => {
                let _naming = self.changes.lock();
                let reservation = self.changes.reserve_default_name(project_id, provider);
                (reservation.name().clone(), Some(reservation))
            }
        };
        // Created before the session (git may take a while: the lock is not held).
        let cwd = match self.worktree_choice(project_id, command.worktree.as_ref()) {
            Some(chosen) => match self.create_worktree(project_id, chosen, &name, provider)? {
                Some(worktree) => worktree,
                None => {
                    tracing::info!(project_id = %project_id, "project not in git: the session starts at its root, without a worktree");
                    root
                }
            },
            None => root,
        };
        let session = {
            let _changing = self.changes.lock();
            let tab_order = self
                .changes
                .open_sessions()
                .last()
                .map_or(0, |last| last.tab_order().saturating_add(1));
            let (session, created) = Session::create(
                project_id,
                provider,
                cwd,
                name,
                options.clone(),
                tab_order,
                self.changes.now(),
            )?;
            self.changes.save(session.clone())?;
            self.changes.publish(created);
            session
        };
        tracing::info!(session_id = %session.id(), provider = %session.provider(), %project_id, dangerous = options.is_dangerous(), "session created");
        self.memory.remember(project_id, &options);

        let launched = self
            .launcher
            .launch(&session.launch(command.cols, command.rows), output)?;
        Ok(SessionView::from(&launched))
    }

    /// `Some(name chosen, if any)` when the session gets its own worktree.
    fn worktree_choice(
        &self,
        project_id: ProjectId,
        choice: Option<&WorktreeChoiceView>,
    ) -> Option<Option<String>> {
        let settings = self.worktrees.settings(project_id)?;
        let asked = choice.is_some_and(|choice| choice.create);
        settings.mode.creates_worktree(asked).then(|| {
            choice
                .and_then(|choice| choice.name.as_deref())
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
    }

    /// Creates the session's worktree: `chosen`, else the project's template filled in (and
    /// numbered while taken). Returns its folder; `None` when the project is not in git.
    fn create_worktree(
        &self,
        project_id: ProjectId,
        chosen: Option<String>,
        session: &SessionName,
        provider: ProviderKind,
    ) -> Result<Option<PathBuf>, SessionError> {
        if let Some(chosen) = chosen {
            let name = WorktreeName::new(chosen.clone())
                .map_err(|_| SessionError::InvalidWorktreeName(chosen))?;
            return self.worktrees.create(project_id, &name);
        }
        let template = self
            .worktrees
            .settings(project_id)
            .unwrap_or_default()
            .name_template;
        let base = template
            .render(session.as_str(), provider.as_str())
            .map_err(|error| SessionError::WorktreeFailed(FailureCause::new(error)))?;
        let mut name = base.clone();
        for attempt in 2..=Self::NAME_ATTEMPTS + 1 {
            match self.worktrees.create(project_id, &name) {
                Err(SessionError::WorktreeNameTaken(_)) => name = base.numbered(attempt),
                created => return created,
            }
        }
        Err(SessionError::WorktreeNameTaken(base.to_string()))
    }
}

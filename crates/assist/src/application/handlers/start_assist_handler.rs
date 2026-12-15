use std::path::Path;
use std::sync::Arc;

use providers::ProviderKind;
use shared::{RootAllowList, TrustedRoots};

use crate::application::commands::start_assist_command::StartAssistCommand;
use crate::application::mappers::assist_started_view::AssistStartedView;
use crate::application::ports::assistant_preferences::AssistantPreferences;
use crate::application::ports::project_files::ProjectFiles;
use crate::application::services::assist_engines::AssistEngines;
use crate::application::services::assist_runs::AssistRuns;
use crate::application::validations::absolute_root::absolute_root;
use crate::application::validations::mention_paths::mention_paths;
use crate::domain::model::assist_cancellation::AssistCancellation;
use crate::domain::model::assist_request::{AssistRequest, AssistRequestId};
use crate::domain::model::mentioned_file::MentionedFile;
use crate::domain::services::assist_prompt_composer;
use crate::domain::types::assist_error::AssistError;
use crate::domain::types::engine_run::EngineRun;
use crate::domain::types::root_trust::RootTrust;

/// Starts a request: checks it (the root is known and holds the file; the mentioned files are
/// read from it), takes the provider, model, project context and timeout from the request or
/// Settings → Assistant, writes the prompt and starts the CLI in the root. Returns at once;
/// progress and the result are published as `AssistProgressed`. In a root the user does not trust
/// the project context is never loaded, whatever Settings say (it may hold hooks and settings the
/// CLI would run), and the git the CLI runs takes no command from the repository.
///
/// Blocking (reads the mentioned files, spawns the CLI): async entry points run it on a
/// blocking thread.
#[derive(Clone)]
pub struct StartAssistHandler {
    roots: RootAllowList,
    trusted: Arc<dyn TrustedRoots>,
    files: Arc<dyn ProjectFiles>,
    preferences: Arc<dyn AssistantPreferences>,
    engines: AssistEngines,
    runs: AssistRuns,
}

impl StartAssistHandler {
    /// The most of one mentioned file given as context, in bytes.
    pub const MAX_MENTION_BYTES: u64 = 256 * 1024;

    pub(crate) fn new(
        roots: RootAllowList,
        trusted: Arc<dyn TrustedRoots>,
        files: Arc<dyn ProjectFiles>,
        preferences: Arc<dyn AssistantPreferences>,
        engines: AssistEngines,
        runs: AssistRuns,
    ) -> Self {
        Self {
            roots,
            trusted,
            files,
            preferences,
            engines,
            runs,
        }
    }

    pub fn handle(&self, command: StartAssistCommand) -> Result<AssistStartedView, AssistError> {
        let requested_root = absolute_root(&command.root)?;
        let root = self.files.canonical_root(&requested_root)?;
        if !self.roots.allows(&root) {
            return Err(AssistError::UnknownRoot(command.root));
        }
        let file_path = self.files.file_in_root(&root, &command.file_path)?;
        let mentions = self.mentioned_files(&root, &command.mentions)?;
        let defaults = self.preferences.defaults();
        let provider = command
            .provider
            .map_or(defaults.provider, ProviderKind::from);
        let model = command
            .model
            .filter(|model| !model.trim().is_empty())
            .or_else(|| defaults.model_for(provider).map(str::to_owned));
        let request = AssistRequest {
            id: AssistRequestId::new(),
            mode: command.mode.into(),
            root,
            file_path,
            language: command.language,
            target: command.target.into(),
            context_before: command.context_before,
            context_after: command.context_after,
            instruction: command.instruction,
            mentions,
            follow_up: command.follow_up.map(Into::into),
            provider,
            model,
        }
        .validated()?;
        let root_trust = if self.trusted.trusts(&request.root) {
            RootTrust::Trusted {
                load_project_context: defaults.load_project_context,
            }
        } else {
            RootTrust::Untrusted
        };
        let run = EngineRun {
            cwd: request.root.clone(),
            prompt: assist_prompt_composer::compose(&request),
            model: request.model.clone(),
            root_trust,
            timeout: defaults.timeout,
            cancellation: AssistCancellation::default(),
        };
        self.runs
            .launch(&request, self.engines.of(request.provider), run)?;
        tracing::info!(
            request = %request.id,
            provider = %request.provider,
            mode = ?request.mode,
            "assist request started"
        );
        Ok(AssistStartedView {
            request_id: request.id.to_string(),
        })
    }

    fn mentioned_files(
        &self,
        root: &Path,
        mentions: &[String],
    ) -> Result<Vec<MentionedFile>, AssistError> {
        mention_paths(mentions)?
            .into_iter()
            .map(|path| {
                let content = self.files.read_text(root, &path, Self::MAX_MENTION_BYTES)?;
                Ok(MentionedFile { path, content })
            })
            .collect()
    }
}

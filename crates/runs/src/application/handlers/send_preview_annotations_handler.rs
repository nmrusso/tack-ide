use std::sync::Arc;

use crate::application::commands::send_preview_annotations_command::SendPreviewAnnotationsCommand;
use crate::application::mappers::annotations_sent_view::AnnotationsSentView;
use crate::application::ports::preview_files::PreviewFiles;
use crate::application::ports::session_prompt::SessionPrompt;
use crate::application::ports::subagent_directory::SubagentDirectory;
use crate::application::validations::ids::{agent_id, session_id};
use crate::application::validations::worktree_path::worktree_path;
use crate::domain::model::annotation::Annotation;
use crate::domain::services::annotation_composer;
use crate::domain::types::annotation_target::AnnotationTarget;
use crate::domain::types::run_error::RunError;

/// Types annotations into a session's prompt, not submitted: one message with each snapshot's
/// path (only snapshots the app saved) and what each marks. A subagent's context goes to its
/// parent session, naming it. Blocking (writes to the terminal).
#[derive(Clone)]
pub struct SendPreviewAnnotationsHandler {
    prompt: Arc<dyn SessionPrompt>,
    subagents: Arc<dyn SubagentDirectory>,
    files: Arc<dyn PreviewFiles>,
}

impl SendPreviewAnnotationsHandler {
    pub(crate) fn new(
        prompt: Arc<dyn SessionPrompt>,
        subagents: Arc<dyn SubagentDirectory>,
        files: Arc<dyn PreviewFiles>,
    ) -> Self {
        Self {
            prompt,
            subagents,
            files,
        }
    }

    pub fn handle(
        &self,
        command: SendPreviewAnnotationsCommand,
    ) -> Result<AnnotationsSentView, RunError> {
        let session_id = session_id(&command.session_id)?;
        let subagent_id = command.subagent_id.as_deref().map(agent_id).transpose()?;
        let worktree = command.worktree.as_deref().map(worktree_path).transpose()?;
        if command.annotations.is_empty() {
            return Err(RunError::NothingToSend);
        }
        let annotations = command
            .annotations
            .into_iter()
            .map(|annotation| Annotation::new(annotation.into_parts()))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(image) = annotations
            .iter()
            .filter_map(Annotation::image)
            .find(|image| !self.files.is_snapshot(image))
        {
            return Err(RunError::NotASnapshot(image.display().to_string()));
        }
        let target = match subagent_id {
            Some(agent_id) => self.subagents.target(session_id, &agent_id, worktree),
            None => AnnotationTarget::Session { worktree },
        };
        let message = annotation_composer::compose(&target, &annotations, command.note.as_deref());
        let delivery = self.prompt.type_into(session_id, &message)?;
        tracing::info!(%session_id, annotations = annotations.len(), ?delivery, "annotations sent");
        Ok(AnnotationsSentView {
            delivery: delivery.into(),
            message,
        })
    }
}

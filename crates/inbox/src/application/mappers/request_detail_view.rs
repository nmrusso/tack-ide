use providers::ClaudeTool;
use serde::Serialize;

use crate::application::mappers::input_fields::InputFields;
use crate::application::mappers::notebook_edit_mode_view::NotebookEditModeView;
use crate::application::mappers::question_view::QuestionView;
use crate::domain::model::pending_request::PendingRequest;
use crate::domain::types::request_kind::RequestKind;

/// The tool input of a request, typed for the tools the inbox renders (`kind` says which);
/// `other` for any other tool (render `toolInputJson`), `none` for an `openSession` item. What a
/// typed detail has no place for is in the request's `unshownFields`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RequestDetailView {
    /// `Bash`.
    Command {
        command: String,
        description: Option<String>,
        /// It asks to run outside the CLI's sandbox (`dangerouslyDisableSandbox`).
        sandbox_disabled: bool,
        run_in_background: bool,
    },
    /// `Edit`: replace `oldString` by `newString` in `filePath` (every occurrence with
    /// `replaceAll`).
    FileEdit {
        file_path: String,
        old_string: String,
        new_string: String,
        replace_all: bool,
    },
    /// `Write`: `filePath` gets `content`.
    FileWrite {
        file_path: String,
        content: String,
    },
    /// `Read`: the file it reads.
    File {
        file_path: String,
    },
    /// `NotebookEdit`: `editMode` applied to a cell of the notebook `filePath`.
    NotebookEdit {
        file_path: String,
        /// `null`: the request names no cell.
        cell_id: Option<String>,
        /// `code` or `markdown`, when given.
        cell_type: Option<String>,
        /// `null`: a mode the app does not know (`edit_mode` is then in `unshownFields`).
        edit_mode: Option<NotebookEditModeView>,
        new_source: String,
    },
    /// `WebFetch`.
    WebFetch {
        url: String,
        prompt: Option<String>,
    },
    /// `WebSearch`.
    WebSearch {
        query: String,
    },
    /// `AskUserQuestion`.
    Questions {
        questions: Vec<QuestionView>,
    },
    /// `ExitPlanMode`: the plan (Markdown) and where Claude saved it.
    Plan {
        plan: String,
        plan_file_path: Option<String>,
    },
    Other,
    None,
}

impl RequestDetailView {
    /// The request's detail and the fields of its input that the detail does not show, by path
    /// (none for `Other`: the whole input is shown).
    pub(crate) fn of(request: &PendingRequest) -> (Self, Vec<String>) {
        if request.kind() == RequestKind::OpenSession {
            return (Self::None, Vec::new());
        }
        let typed = InputFields::of(request.tool_input()).and_then(|mut input| {
            Self::typed(request, &mut input).map(|detail| (detail, input.into_unread()))
        });
        typed.unwrap_or_else(|| (Self::Other, Vec::new()))
    }

    /// The detail of a tool the inbox renders; `None` when it is another one, or its input lacks
    /// what the detail is about.
    fn typed(request: &PendingRequest, input: &mut InputFields<'_>) -> Option<Self> {
        match (request.kind(), request.tool()) {
            (RequestKind::Question, _) => Some(Self::Questions {
                questions: QuestionView::all_of(input),
            }),
            (RequestKind::Plan, _) => Some(Self::Plan {
                plan: input.text("plan")?,
                plan_file_path: input.text("planFilePath"),
            }),
            (RequestKind::Permission, Some(ClaudeTool::Bash)) => Some(Self::Command {
                command: input.text("command")?,
                description: input.text("description"),
                sandbox_disabled: input.flag("dangerouslyDisableSandbox").unwrap_or(false),
                run_in_background: input.flag("run_in_background").unwrap_or(false),
            }),
            (RequestKind::Permission, Some(ClaudeTool::Edit)) => Some(Self::FileEdit {
                file_path: input.text("file_path")?,
                old_string: input.text("old_string").unwrap_or_default(),
                new_string: input.text("new_string").unwrap_or_default(),
                replace_all: input.flag("replace_all").unwrap_or(false),
            }),
            (RequestKind::Permission, Some(ClaudeTool::Write)) => Some(Self::FileWrite {
                file_path: input.text("file_path")?,
                content: input.text("content").unwrap_or_default(),
            }),
            (RequestKind::Permission, Some(ClaudeTool::Read)) => Some(Self::File {
                file_path: input.text("file_path")?,
            }),
            (RequestKind::Permission, Some(ClaudeTool::NotebookEdit)) => Some(Self::NotebookEdit {
                file_path: input.text("notebook_path")?,
                cell_id: input.text("cell_id"),
                cell_type: input.text("cell_type"),
                edit_mode: if input.has("edit_mode") {
                    input.read("edit_mode", |mode| {
                        mode.as_str().and_then(NotebookEditModeView::from_name)
                    })
                } else {
                    // The CLI's default.
                    Some(NotebookEditModeView::Replace)
                },
                new_source: input.text("new_source").unwrap_or_default(),
            }),
            (RequestKind::Permission, Some(ClaudeTool::WebFetch)) => Some(Self::WebFetch {
                url: input.text("url")?,
                prompt: input.text("prompt"),
            }),
            (RequestKind::Permission, Some(ClaudeTool::WebSearch)) => Some(Self::WebSearch {
                query: input.text("query")?,
            }),
            (RequestKind::Permission | RequestKind::OpenSession, _) => None,
        }
    }
}

use std::path::Path;
use std::sync::Arc;

use crate::application::ports::artifact_files::ArtifactFiles;
use crate::application::ports::worktree_inspector::WorktreeInspector;
use crate::domain::model::ticket_ref::TicketRef;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::services::ticket_detector;
use crate::domain::types::feature_folder::FeatureFolder;

/// The ticket a working tree is on and, when it came from the ticket folders the branch changed,
/// those folders (most recently modified first).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TicketChoice {
    pub(crate) ticket: Option<TicketRef>,
    pub(crate) candidates: Vec<String>,
}

/// Works out which ticket a working tree is on (TECHNICAL.md §3.5 Workflows, ticket detection).
pub(crate) struct TicketResolver {
    files: Arc<dyn ArtifactFiles>,
    inspector: Arc<dyn WorktreeInspector>,
}

impl TicketResolver {
    pub(crate) fn new(
        files: Arc<dyn ArtifactFiles>,
        inspector: Arc<dyn WorktreeInspector>,
    ) -> Self {
        Self { files, inspector }
    }

    /// The ticket of `branch` at `root`: `picked` when its ticket folder exists (or it is the
    /// rule's ticket for the branch), without detecting anything; else `detect`.
    pub(crate) fn choose(
        &self,
        root: &Path,
        profile: &WorkflowProfile,
        branch: Option<&str>,
        picked: Option<&str>,
    ) -> TicketChoice {
        let rule_id = profile.ticket_for(branch).map(|ticket| ticket.id);
        let dirs = profile.ticket_dirs();
        if let Some(picked) = picked.filter(|name| ticket_detector::is_folder_name(name))
            && (rule_id.as_deref() == Some(picked)
                || self.find_ticket_folder(root, &dirs, picked).is_some())
        {
            return TicketChoice {
                ticket: Some(profile.ticket(picked)),
                candidates: Vec::new(),
            };
        }
        self.detect(root, profile, branch)
    }

    /// Which ticket `branch` is on, cheapest first: the rule's ticket or a ticket-like token of
    /// the branch (any case, anywhere) whose ticket folder exists, looked up by name (the
    /// folders are never listed); else the ticket folders the branch changed since its base,
    /// committed or not (asks git), the most recently modified first, which become the
    /// candidates; else the rule's ticket, folder or not.
    pub(crate) fn detect(
        &self,
        root: &Path,
        profile: &WorkflowProfile,
        branch: Option<&str>,
    ) -> TicketChoice {
        let rule_id = profile.ticket_for(branch).map(|ticket| ticket.id);
        let dirs = profile.ticket_dirs();
        let by_rule = TicketChoice {
            ticket: rule_id.as_deref().map(|id| profile.ticket(id)),
            candidates: Vec::new(),
        };
        if dirs.is_empty() {
            return by_rule;
        }
        for name in ticket_detector::branch_names(branch, rule_id.as_deref()) {
            if let Some(folder) = self.find_ticket_folder(root, &dirs, &name) {
                return TicketChoice {
                    ticket: Some(profile.ticket(&folder.name)),
                    candidates: Vec::new(),
                };
            }
        }
        let changed = self
            .inspector
            .changed_paths(root)
            .inspect_err(|error| {
                tracing::warn!(error = %shared::error_chain(error), root = %root.display(), "cannot read what the branch changed");
            })
            .unwrap_or_default();
        let touched: Vec<FeatureFolder> = ticket_detector::touched_folders(&dirs, &changed)
            .into_iter()
            .filter_map(|(dir, name)| self.find_folder(root, &dir, &name))
            .collect();
        let candidates = ticket_detector::latest_first(touched);
        match candidates.first() {
            Some(latest) => TicketChoice {
                ticket: Some(profile.ticket(latest)),
                candidates,
            },
            None => by_rule,
        }
    }

    /// The ticket folder `name` in the first of `dirs` that has it.
    fn find_ticket_folder(
        &self,
        root: &Path,
        dirs: &[String],
        name: &str,
    ) -> Option<FeatureFolder> {
        dirs.iter()
            .find_map(|dir| self.find_folder(root, dir, name))
    }

    /// The folder `name` in `dir`; one that cannot be read is not there (logged).
    fn find_folder(&self, root: &Path, dir: &str, name: &str) -> Option<FeatureFolder> {
        self.files
            .find_folder(root, dir, name)
            .inspect_err(|error| {
                tracing::warn!(error = %shared::error_chain(error), dir, name, "cannot look for a ticket folder");
            })
            .ok()
            .flatten()
    }
}

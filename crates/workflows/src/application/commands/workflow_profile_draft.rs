use serde::Deserialize;

use crate::application::commands::artifact_draft::ArtifactDraft;
use crate::application::commands::feature_draft::FeatureDraft;
use crate::application::commands::ticket_draft::TicketDraft;
use crate::application::mappers::artifact_kind_view::ArtifactKindView;
use crate::domain::model::workflow_profile::WorkflowProfile;
use crate::domain::types::feature_source::FeatureSource;
use crate::domain::types::profile_document::{
    ArtifactSection, FeatureSection, ProfileDocument, TasksSection, TicketSection, WorkflowSection,
};
use crate::domain::types::workflow_error::WorkflowError;

/// A workflow profile as the settings form sends it (to save or preview): the same content as
/// `.tack/workflow.toml`. What the form is filled from is a `WorkflowProfileFormView`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowProfileDraft {
    pub name: String,
    /// `None` (or a blank regex): no ticket.
    pub ticket: Option<TicketDraft>,
    /// `None` (or a blank folder): no `{feature}`.
    pub feature: Option<FeatureDraft>,
    pub artifacts: Vec<ArtifactDraft>,
}

impl WorkflowProfileDraft {
    /// The profile as TOML text, checked like a repository file (`InvalidProfile` says why).
    pub(crate) fn to_profile_text(&self) -> Result<String, WorkflowError> {
        self.checked().map(|(text, _)| text)
    }

    /// The profile it describes, checked.
    pub(crate) fn to_profile(&self) -> Result<WorkflowProfile, WorkflowError> {
        self.checked().map(|(_, profile)| profile)
    }

    /// The profile's TOML text and the profile read back from it (read once).
    fn checked(&self) -> Result<(String, WorkflowProfile), WorkflowError> {
        let text = WorkflowProfile::text_of(&self.to_document())?;
        let profile = WorkflowProfile::parse(&text)?;
        Ok((text, profile))
    }

    fn to_document(&self) -> ProfileDocument {
        let feature = self
            .feature
            .as_ref()
            .filter(|feature| !feature.dir.trim().is_empty())
            .map(|feature| FeatureSection {
                dir: feature.dir.trim().to_owned(),
                from: Some(FeatureSource::from(feature.from).name().to_owned()),
            });
        let uses_feature = self
            .artifacts
            .iter()
            .any(|artifact| artifact.pattern.contains("{feature}"));
        // Version 2 added `[feature]`: a profile without it stays readable by older apps.
        let version = if feature.is_some() || uses_feature {
            2
        } else {
            1
        };
        let mut ids: Vec<String> = Vec::with_capacity(self.artifacts.len());
        let artifacts = self
            .artifacts
            .iter()
            .map(|artifact| {
                let id = unique_id(artifact, &ids);
                ids.push(id.clone());
                artifact_section(artifact, id)
            })
            .collect();
        ProfileDocument {
            version: toml::Value::Integer(version),
            workflow: WorkflowSection {
                name: self.name.trim().to_owned(),
            },
            ticket: self
                .ticket
                .as_ref()
                .filter(|ticket| !ticket.from_branch.trim().is_empty())
                .map(|ticket| TicketSection {
                    from_branch: ticket.from_branch.trim().to_owned(),
                    url: ticket
                        .url
                        .as_ref()
                        .map(|url| url.trim().to_owned())
                        .filter(|url| !url.is_empty()),
                }),
            feature,
            artifacts,
        }
    }
}

fn artifact_section(artifact: &ArtifactDraft, id: String) -> ArtifactSection {
    let pattern = artifact.pattern.trim().to_owned();
    let (path, glob) = if artifact.is_glob {
        (None, Some(pattern))
    } else {
        (Some(pattern), None)
    };
    let (kind, tasks) = match artifact.kind {
        ArtifactKindView::Doc => ("doc", None),
        ArtifactKindView::Tasks => (
            "tasks",
            artifact.markers.as_ref().map(|markers| TasksSection {
                pending: Some(markers.pending.clone()),
                in_progress: Some(markers.in_progress.clone()),
                done: Some(markers.done.clone()),
                blocked: Some(markers.blocked.clone()),
                section: markers
                    .section
                    .as_ref()
                    .map(|section| section.trim().to_owned())
                    .filter(|section| !section.is_empty()),
            }),
        ),
    };
    let label = artifact.label.trim();
    ArtifactSection {
        label: (!label.is_empty()).then(|| label.to_owned()),
        id,
        path,
        glob,
        kind: kind.to_owned(),
        tasks,
    }
}

/// The artifact's id; a blank one is derived from its label (`Plan notes` → `plan-notes`), made
/// unique among `taken` with a number.
fn unique_id(artifact: &ArtifactDraft, taken: &[String]) -> String {
    let given = artifact.id.trim();
    if !given.is_empty() {
        return given.to_owned();
    }
    let slug: String = artifact
        .label
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let base = if slug.is_empty() {
        "artifact".to_owned()
    } else {
        slug
    };
    let mut candidate = base.clone();
    let mut next = 2;
    while taken.contains(&candidate) {
        candidate = format!("{base}-{next}");
        next += 1;
    }
    candidate
}

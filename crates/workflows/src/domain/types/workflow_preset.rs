use crate::domain::types::kiro_template::KIRO_PROFILE_TEMPLATE;
use crate::domain::types::sdd_template::SDD_PROFILE_TEMPLATE;
use crate::domain::types::spec_kit_template::SPEC_KIT_PROFILE_TEMPLATE;

/// A workflow profile the app ships, for a convention it can recognize in a repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkflowPreset {
    /// `.CHANGELOG/<TICKET>/{PLAN,feature,tests}.md`, the ticket from the branch.
    Sdd,
    /// github/spec-kit: `specs/<feature>/{spec,plan,tasks}.md`.
    SpecKit,
    /// Kiro: `.kiro/specs/<feature>/{requirements,design,tasks}.md`.
    Kiro,
}

impl WorkflowPreset {
    pub const ALL: [Self; 3] = [Self::Sdd, Self::SpecKit, Self::Kiro];

    /// Its stable id (stored in the app's database).
    pub fn id(self) -> &'static str {
        match self {
            Self::Sdd => "sdd",
            Self::SpecKit => "specKit",
            Self::Kiro => "kiro",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.id() == id)
    }

    /// The profile, as TOML.
    pub fn profile_text(self) -> &'static str {
        match self {
            Self::Sdd => SDD_PROFILE_TEMPLATE,
            Self::SpecKit => SPEC_KIT_PROFILE_TEMPLATE,
            Self::Kiro => KIRO_PROFILE_TEMPLATE,
        }
    }
}

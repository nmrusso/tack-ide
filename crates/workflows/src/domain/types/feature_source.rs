/// How the profile picks the feature folder (`{feature}`) when the user has not picked one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FeatureSource {
    /// The folder named like the branch (or its last `/` segment, as Spec Kit names both the
    /// same); else the most recently modified folder.
    #[default]
    Branch,
    /// Always the most recently modified folder.
    Latest,
}

impl FeatureSource {
    /// The name the profile writes (`from = "branch"`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Branch => "branch",
            Self::Latest => "latest",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Branch, Self::Latest]
            .into_iter()
            .find(|source| source.name() == name)
    }
}

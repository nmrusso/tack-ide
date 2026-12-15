/// A folder under the profile's feature folder (`specs/001-photos`): one feature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureFolder {
    /// The folder's name, the value of `{feature}`.
    pub name: String,
    /// The latest modification of the folder or a file in it, ms since the Unix epoch.
    pub modified_ms: u64,
}

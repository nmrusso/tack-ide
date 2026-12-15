use serde_json::Value;

/// One setting as it is stored: its key, its JSON value and the version of that value's shape.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredSetting {
    pub key: String,
    pub value: Value,
    /// The shape of `value`, from 1.
    pub schema_version: u32,
}

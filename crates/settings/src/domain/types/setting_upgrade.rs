use serde_json::Value;

/// A pure upgrade of one setting's value from its shape version `n` to `n + 1`; `Err` with the
/// reason when the value does not have the shape it expects.
pub type SettingUpgrade = fn(Value) -> Result<Value, String>;

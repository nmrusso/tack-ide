use serde_json::Value;

use crate::domain::model::stored_setting::StoredSetting;
use crate::domain::types::setting_upgrade::SettingUpgrade;
use crate::domain::types::settings_error::SettingsError;

/// What the app knows about one setting: its key and the upgrades of its value's shape
/// (TECHNICAL.md §6.1). The first shape is version 1; each upgrade takes a value from version
/// `n` to `n + 1`, so the current version is one more than the number of upgrades.
#[derive(Debug, Clone)]
pub struct SettingDefinition {
    key: &'static str,
    upgrades: Vec<SettingUpgrade>,
}

impl SettingDefinition {
    /// `upgrades[0]` takes a value from version 1 to 2, `upgrades[1]` from 2 to 3, and so on.
    pub fn new(key: &'static str, upgrades: Vec<SettingUpgrade>) -> Self {
        Self { key, upgrades }
    }

    pub fn key(&self) -> &'static str {
        self.key
    }

    /// The version of the value's shape this app writes.
    pub fn schema_version(&self) -> u32 {
        u32::try_from(self.upgrades.len())
            .unwrap_or(u32::MAX - 1)
            .saturating_add(1)
    }

    /// `value` stored at the current version.
    pub fn current(&self, value: Value) -> StoredSetting {
        StoredSetting {
            key: self.key.to_owned(),
            value,
            schema_version: self.schema_version(),
        }
    }

    /// Whether `stored` is in the shape this app writes (nothing to upgrade or write back).
    pub fn is_current(&self, stored: &StoredSetting) -> bool {
        stored.schema_version == self.schema_version()
    }

    /// `stored` brought to the current version, one upgrade at a time (unchanged when it is
    /// current). A version this app does not know (newer, or 0) is refused, not guessed.
    pub fn upgrade(&self, stored: StoredSetting) -> Result<StoredSetting, SettingsError> {
        let known = self.schema_version();
        let from = stored.schema_version;
        if from == 0 {
            return Err(SettingsError::InvalidSchemaVersion {
                key: self.key.to_owned(),
                version: from,
            });
        }
        if from > known {
            return Err(SettingsError::NewerSchema {
                key: self.key.to_owned(),
                stored: from,
                known,
            });
        }
        let mut value = stored.value;
        for (version, upgrade) in (from..known).zip(self.upgrades.iter().skip(index(from))) {
            value = upgrade(value).map_err(|reason| SettingsError::UpgradeFailed {
                key: self.key.to_owned(),
                from: version,
                reason,
            })?;
        }
        Ok(self.current(value))
    }
}

/// The upgrade that starts at `version` (version 1 → `upgrades[0]`).
fn index(version: u32) -> usize {
    usize::try_from(version.saturating_sub(1)).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const KEY: &str = "test.fake";

    /// v1: `"Mono"` → v2: `{ "family": "Mono" }` → v3: `{ "family": "Mono", "size": 12 }`.
    fn fake() -> SettingDefinition {
        SettingDefinition::new(KEY, vec![v1_to_v2, v2_to_v3])
    }

    fn v1_to_v2(value: Value) -> Result<Value, String> {
        let family = value.as_str().ok_or("not a string")?;
        Ok(json!({ "family": family }))
    }

    fn v2_to_v3(mut value: Value) -> Result<Value, String> {
        value
            .as_object_mut()
            .ok_or("not an object")?
            .insert("size".to_owned(), json!(12));
        Ok(value)
    }

    fn stored(value: Value, schema_version: u32) -> StoredSetting {
        StoredSetting {
            key: KEY.to_owned(),
            value,
            schema_version,
        }
    }

    #[test]
    fn its_version_is_one_more_than_its_upgrades() {
        assert_eq!(fake().schema_version(), 3);
        assert_eq!(SettingDefinition::new(KEY, Vec::new()).schema_version(), 1);
    }

    #[test]
    fn a_value_is_upgraded_one_version_at_a_time_from_where_it_is() {
        let current = stored(json!({ "family": "Mono", "size": 12 }), 3);

        assert_eq!(
            fake().upgrade(stored(json!("Mono"), 1)),
            Ok(current.clone())
        );
        assert_eq!(
            fake().upgrade(stored(json!({ "family": "Mono" }), 2)),
            Ok(current.clone())
        );
        assert_eq!(
            fake().upgrade(current.clone()),
            Ok(current),
            "already current"
        );
    }

    #[test]
    fn only_a_value_in_the_shape_this_app_writes_is_current() {
        assert!(fake().is_current(&stored(json!({ "family": "Mono", "size": 12 }), 3)));
        assert!(!fake().is_current(&stored(json!("Mono"), 1)), "to upgrade");
        assert!(!fake().is_current(&stored(json!("x"), 4)), "a newer app's");
        assert!(
            fake().is_current(&fake().upgrade(stored(json!("Mono"), 1)).expect("upgraded")),
            "an upgraded value needs no other upgrade"
        );
    }

    #[test]
    fn a_newer_version_is_refused_not_guessed() {
        assert_eq!(
            fake().upgrade(stored(json!("x"), 4)),
            Err(SettingsError::NewerSchema {
                key: KEY.to_owned(),
                stored: 4,
                known: 3,
            })
        );
    }

    #[test]
    fn version_zero_is_refused() {
        assert_eq!(
            fake().upgrade(stored(json!("x"), 0)),
            Err(SettingsError::InvalidSchemaVersion {
                key: KEY.to_owned(),
                version: 0,
            })
        );
    }

    #[test]
    fn a_failing_upgrade_names_the_version_it_started_from() {
        assert_eq!(
            fake().upgrade(stored(json!(42), 1)),
            Err(SettingsError::UpgradeFailed {
                key: KEY.to_owned(),
                from: 1,
                reason: "not a string".to_owned(),
            })
        );
    }
}

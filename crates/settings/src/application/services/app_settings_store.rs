use std::sync::{Arc, Mutex};

use serde_json::Value;
use shared::{EventBus, MutexExt};

use crate::application::services::setting_store::SettingStore;
use crate::domain::events::settings_changed::SettingsChanged;
use crate::domain::model::app_settings::AppSettings;
use crate::domain::model::assistant_settings::AssistantSettings;
use crate::domain::model::general_settings::GeneralSettings;
use crate::domain::model::keybinding_overrides::KeybindingOverrides;
use crate::domain::model::language_server_mapping::LanguageServerMapping;
use crate::domain::model::setting_definition::SettingDefinition;
use crate::domain::model::stored_section::StoredSection;
use crate::domain::model::terminal_settings::TerminalSettings;
use crate::domain::types::settings_error::SettingsError;
use crate::domain::types::ui_language::UiLanguage;

/// The app settings, read once and kept in memory as one shared copy (a read hands out the
/// same `Arc` until a change is saved, so other modules may read them on every use), saved
/// section by section and announced with `SettingsChanged`.
///
/// A section whose stored value cannot be used (saved by a newer app, broken) reads as its
/// defaults and is left as it is until the user changes it; only a storage that cannot be read
/// fails. Changes go through `update`, one at a time, so two concurrent ones never lose each
/// other.
#[derive(Clone)]
pub(crate) struct AppSettingsStore {
    store: SettingStore,
    current: Arc<Mutex<Option<Arc<AppSettings>>>>,
    changes: Arc<dyn EventBus<SettingsChanged>>,
}

impl AppSettingsStore {
    pub(crate) fn new(store: SettingStore, changes: Arc<dyn EventBus<SettingsChanged>>) -> Self {
        Self {
            store,
            current: Arc::default(),
            changes,
        }
    }

    /// Every setting as saved: the shared copy, not a deep clone.
    pub(crate) fn read(&self) -> Result<Arc<AppSettings>, SettingsError> {
        let mut current = self.current.lock_unpoisoned();
        self.loaded(&mut current).map(Arc::clone)
    }

    /// Applies `change` to the settings and saves the sections it changed; publishes
    /// `SettingsChanged` when anything did. Returns the settings as saved. A rejected change or
    /// a failed save leaves the settings as they were.
    pub(crate) fn update(
        &self,
        change: impl FnOnce(AppSettings) -> Result<AppSettings, SettingsError>,
    ) -> Result<Arc<AppSettings>, SettingsError> {
        let mut current = self.current.lock_unpoisoned();
        let before = Arc::clone(self.loaded(&mut current)?);
        let after = change(AppSettings::clone(&before))?;
        if after == *before {
            return Ok(before);
        }
        // All or none: a failed save leaves the stored settings, and so the cache, as they were.
        self.save(&before, &after)?;
        let after = Arc::new(after);
        *current = Some(Arc::clone(&after));
        drop(current);
        self.changes.publish(SettingsChanged {
            settings: AppSettings::clone(&after),
        });
        Ok(after)
    }

    fn loaded<'a>(
        &self,
        current: &'a mut Option<Arc<AppSettings>>,
    ) -> Result<&'a Arc<AppSettings>, SettingsError> {
        if current.is_none() {
            *current = Some(Arc::new(self.load()?));
        }
        current
            .as_ref()
            .ok_or_else(|| SettingsError::Storage("no settings".to_owned()))
    }

    fn load(&self) -> Result<AppSettings, SettingsError> {
        Ok(AppSettings {
            ui_language: self.read_or_default(&UiLanguage::definition(), |value| {
                UiLanguage::from_value(&value)
            })?,
            general: self.section::<GeneralSettings>()?,
            terminal: self.section::<TerminalSettings>()?,
            keybindings: self.section::<KeybindingOverrides>()?,
            language_servers: self.section::<LanguageServerMapping>()?,
            assistant: self.section::<AssistantSettings>()?,
        })
    }

    fn section<S: StoredSection>(&self) -> Result<S, SettingsError> {
        self.read_or_default(&S::definition(), S::from_value)
    }

    fn read_or_default<T: Default>(
        &self,
        definition: &SettingDefinition,
        parse: impl FnOnce(Value) -> Result<T, SettingsError>,
    ) -> Result<T, SettingsError> {
        match self
            .store
            .read(definition)
            .and_then(|value| value.map(parse).transpose())
        {
            Ok(value) => Ok(value.unwrap_or_default()),
            Err(error) if error.is_unusable_value() => {
                tracing::warn!(key = definition.key(), %error, "the stored setting cannot be used; using its defaults");
                Ok(T::default())
            }
            Err(error) => Err(error),
        }
    }

    /// Saves the sections that changed, in one go.
    fn save(&self, before: &AppSettings, after: &AppSettings) -> Result<(), SettingsError> {
        let mut changed = Vec::new();
        if before.ui_language != after.ui_language {
            changed.push((UiLanguage::definition(), after.ui_language.to_value()));
        }
        Self::push_changed(&mut changed, &before.general, &after.general);
        Self::push_changed(&mut changed, &before.terminal, &after.terminal);
        Self::push_changed(&mut changed, &before.keybindings, &after.keybindings);
        Self::push_changed(
            &mut changed,
            &before.language_servers,
            &after.language_servers,
        );
        Self::push_changed(&mut changed, &before.assistant, &after.assistant);
        self.store.write_all(changed)
    }

    fn push_changed<S: StoredSection + PartialEq>(
        changed: &mut Vec<(SettingDefinition, Value)>,
        before: &S,
        after: &S,
    ) {
        if before != after {
            changed.push((S::definition(), after.to_value()));
        }
    }
}

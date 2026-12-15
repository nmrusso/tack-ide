use crate::domain::model::app_settings::AppSettings;

/// The app settings changed (an update, a reset, the UI language): `settings`
/// is every setting as saved now.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsChanged {
    pub settings: AppSettings,
}

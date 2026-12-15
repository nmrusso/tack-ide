use crate::domain::model::env_var::EnvVar;
use crate::domain::types::run_error::RunError;

/// The variable a program reads its port from (`PORT`) and the port it uses by default. A run
/// gets the default when it is free, else another free one, in that variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortSetting {
    var: String,
    default_port: u16,
}

impl PortSetting {
    pub fn new(var: &str, default_port: u16) -> Result<Self, RunError> {
        let var = EnvVar::valid_name(var)?;
        if default_port == 0 {
            return Err(RunError::InvalidConfiguration(
                "the default port goes from 1 to 65535".to_owned(),
            ));
        }
        Ok(Self { var, default_port })
    }

    pub fn var(&self) -> &str {
        &self.var
    }

    pub fn default_port(&self) -> u16 {
        self.default_port
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_setting_names_a_variable_and_a_real_port() {
        let setting = PortSetting::new("PORT", 3000).unwrap();
        assert_eq!((setting.var(), setting.default_port()), ("PORT", 3000));
        assert!(PortSetting::new("PORT", 0).is_err());
        assert!(PortSetting::new("my port", 3000).is_err());
    }
}

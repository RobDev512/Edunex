use serde::{Deserialize, Serialize};

use super::{InstallationIdentity, InstallationRole, InstallationState};

pub const CONFIGURATION_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InstallationConfiguration {
    version: u32,
    installation_id: String,
    role: ConfigurationRole,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ConfigurationRole {
    Teacher,
    Student,
}

impl InstallationConfiguration {
    pub fn new(role: InstallationRole) -> Self {
        let identity = InstallationIdentity::generate();

        let role = match role {
            InstallationRole::Teacher => ConfigurationRole::Teacher,
            InstallationRole::Student => ConfigurationRole::Student,
        };

        Self {
            version: CONFIGURATION_VERSION,
            installation_id: identity.id().to_string(),
            role,
        }
    }

    pub fn identity(&self) -> Option<InstallationIdentity> {
        InstallationIdentity::parse(&self.installation_id)
    }

    pub fn state(&self) -> InstallationState {
        if self.version != CONFIGURATION_VERSION || self.identity().is_none() {
            return InstallationState::Invalid;
        }

        let role = match self.role {
            ConfigurationRole::Teacher => InstallationRole::Teacher,
            ConfigurationRole::Student => InstallationRole::Student,
        };

        InstallationState::Configured(role)
    }

    pub fn is_valid(&self) -> bool {
        matches!(self.state(), InstallationState::Configured(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teacher_configuration_is_valid() {
        let configuration = InstallationConfiguration::new(InstallationRole::Teacher);

        assert!(configuration.is_valid());
        assert_eq!(
            configuration.state(),
            InstallationState::Configured(InstallationRole::Teacher,)
        );
    }

    #[test]
    fn student_configuration_is_valid() {
        let configuration = InstallationConfiguration::new(InstallationRole::Student);

        assert_eq!(
            configuration.state(),
            InstallationState::Configured(InstallationRole::Student,)
        );
    }

    #[test]
    fn unsupported_version_is_invalid() {
        let mut configuration = InstallationConfiguration::new(InstallationRole::Teacher);

        configuration.version = 99;

        assert_eq!(configuration.state(), InstallationState::Invalid);
    }

    #[test]
    fn invalid_identity_invalidates_configuration() {
        let mut configuration = InstallationConfiguration::new(InstallationRole::Teacher);

        configuration.installation_id = "invalid".to_owned();

        assert!(!configuration.is_valid());
    }

    #[test]
    fn serialization_preserves_identity() {
        let configuration = InstallationConfiguration::new(InstallationRole::Teacher);

        let encoded = serde_json::to_string(&configuration).unwrap();

        let restored: InstallationConfiguration = serde_json::from_str(&encoded).unwrap();

        assert_eq!(configuration.identity(), restored.identity());

        assert_eq!(configuration.state(), restored.state());
    }

    #[test]
    fn unknown_role_is_rejected() {
        let encoded = r#"{
            "version": 1,
            "installationId": "invalid",
            "role": "administrator"
        }"#;

        assert!(serde_json::from_str::<InstallationConfiguration>(encoded).is_err());
    }
}

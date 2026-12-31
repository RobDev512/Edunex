use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallationRole {
    Teacher,
    Student,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallationState {
    Unconfigured,
    Configured(InstallationRole),
    Invalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallationIdentity {
    id: Uuid,
}

impl InstallationIdentity {
    pub fn generate() -> Self {
        Self { id: Uuid::new_v4() }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let id = Uuid::parse_str(value).ok()?;

        if id.is_nil() || id.get_version_num() != 4 {
            return None;
        }

        Some(Self { id })
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_identities_are_distinct() {
        let first = InstallationIdentity::generate();
        let second = InstallationIdentity::generate();

        assert_ne!(first, second);
    }

    #[test]
    fn identity_can_be_restored() {
        let identity = InstallationIdentity::generate();

        assert_eq!(
            InstallationIdentity::parse(&identity.id().to_string()),
            Some(identity)
        );
    }

    #[test]
    fn invalid_identity_is_rejected() {
        assert!(InstallationIdentity::parse("invalid").is_none());
        assert!(InstallationIdentity::parse("00000000-0000-0000-0000-000000000000").is_none());
    }
}

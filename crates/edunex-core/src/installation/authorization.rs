use super::{InstallationRole, InstallationState, TeacherSession};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorizationError {
    InstallationUnconfigured,
    InvalidInstallation,
    RoleDenied,
    AuthenticationRequired,
    InvalidSession,
}

pub fn authorize_teacher(
    installation: InstallationState,
    session: Option<&TeacherSession>,
) -> Result<(), AuthorizationError> {
    match installation {
        InstallationState::Unconfigured => {
            return Err(AuthorizationError::InstallationUnconfigured);
        }
        InstallationState::Invalid => {
            return Err(AuthorizationError::InvalidInstallation);
        }
        InstallationState::Configured(InstallationRole::Student) => {
            return Err(AuthorizationError::RoleDenied);
        }
        InstallationState::Configured(InstallationRole::Teacher) => {}
    }

    let session = session.ok_or(AuthorizationError::AuthenticationRequired)?;

    if !session.is_valid() {
        return Err(AuthorizationError::InvalidSession);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::TeacherProfile;
    use std::time::Duration;

    fn session() -> TeacherSession {
        TeacherSession::new(
            TeacherProfile {
                id: 1,
                username: "teacher".to_owned(),
                display_name: "Test teacher".to_owned(),
                created_at: 1,
            },
            Duration::from_secs(60),
        )
    }

    #[test]
    fn unconfigured_installation_is_denied() {
        assert_eq!(
            authorize_teacher(InstallationState::Unconfigured, None),
            Err(AuthorizationError::InstallationUnconfigured)
        );
    }

    #[test]
    fn invalid_installation_is_denied() {
        assert_eq!(
            authorize_teacher(InstallationState::Invalid, None),
            Err(AuthorizationError::InvalidInstallation)
        );
    }

    #[test]
    fn student_cannot_use_teacher_permissions() {
        let session = session();

        assert_eq!(
            authorize_teacher(
                InstallationState::Configured(InstallationRole::Student),
                Some(&session),
            ),
            Err(AuthorizationError::RoleDenied)
        );
    }

    #[test]
    fn teacher_requires_authentication() {
        assert_eq!(
            authorize_teacher(
                InstallationState::Configured(InstallationRole::Teacher),
                None,
            ),
            Err(AuthorizationError::AuthenticationRequired)
        );
    }

    #[test]
    fn authenticated_teacher_is_authorized() {
        let session = session();

        assert_eq!(
            authorize_teacher(
                InstallationState::Configured(InstallationRole::Teacher),
                Some(&session),
            ),
            Ok(())
        );
    }

    #[test]
    fn revoked_teacher_is_denied() {
        let mut session = session();
        session.revoke();

        assert_eq!(
            authorize_teacher(
                InstallationState::Configured(InstallationRole::Teacher),
                Some(&session),
            ),
            Err(AuthorizationError::InvalidSession)
        );
    }
}

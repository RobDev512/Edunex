use std::time::Duration;

use crate::storage::{Database, TeacherProfile};

use super::{
    AuthorizationError, InstallationRole, InstallationState, LoginRateLimiter, TeacherSession,
    authorize_teacher,
};

const SESSION_LIFETIME: Duration = Duration::from_secs(12 * 60 * 60);

const MAXIMUM_FAILURES: u32 = 5;

const LOGIN_COOLDOWN: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthenticationError {
    InstallationDenied,
    InvalidCredentials,
    RateLimited,
    StorageUnavailable,
    AlreadyAuthenticated,
}

pub struct AuthenticationService {
    installation: InstallationState,
    session: Option<TeacherSession>,
    limiter: LoginRateLimiter,
}

impl AuthenticationService {
    pub fn new(installation: InstallationState) -> Self {
        Self {
            installation,
            session: None,
            limiter: LoginRateLimiter::new(MAXIMUM_FAILURES, LOGIN_COOLDOWN),
        }
    }

    pub fn login(
        &mut self,
        database: &Database,
        username: &str,
        password: &str,
    ) -> Result<TeacherProfile, AuthenticationError> {
        if self.installation != InstallationState::Configured(InstallationRole::Teacher) {
            return Err(AuthenticationError::InstallationDenied);
        }

        if self.current_teacher().is_some() {
            return Err(AuthenticationError::AlreadyAuthenticated);
        }

        if !self.limiter.can_attempt() {
            return Err(AuthenticationError::RateLimited);
        }

        let profile = database
            .authenticate_teacher(username, password)
            .map_err(|_| AuthenticationError::StorageUnavailable)?;

        match profile {
            Some(profile) => {
                self.limiter.reset();

                self.session = Some(TeacherSession::new(profile.clone(), SESSION_LIFETIME));

                Ok(profile)
            }

            None => {
                self.limiter.record_failure();

                Err(AuthenticationError::InvalidCredentials)
            }
        }
    }

    pub fn current_teacher(&self) -> Option<&TeacherProfile> {
        self.authorize().ok()?;

        self.session.as_ref().map(TeacherSession::profile)
    }

    pub fn authorize(&self) -> Result<(), AuthorizationError> {
        authorize_teacher(self.installation, self.session.as_ref())
    }

    pub fn remaining_cooldown(&self) -> Duration {
        self.limiter.remaining_cooldown()
    }

    pub fn logout(&mut self) {
        if let Some(mut session) = self.session.take() {
            session.revoke();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWORD: &str = "Edunex-test-password-2026";

    fn database() -> Database {
        let mut database = Database::open_in_memory().unwrap();

        database
            .create_first_teacher("teacher", "Test teacher", PASSWORD)
            .unwrap();

        database
    }

    fn service() -> AuthenticationService {
        AuthenticationService::new(InstallationState::Configured(InstallationRole::Teacher))
    }

    #[test]
    fn valid_credentials_create_authenticated_session() {
        let database = database();
        let mut service = service();

        let profile = service.login(&database, "teacher", PASSWORD).unwrap();

        assert_eq!(profile.username, "teacher");
        assert_eq!(service.authorize(), Ok(()));
        assert_eq!(service.current_teacher(), Some(&profile));
    }

    #[test]
    fn incorrect_credentials_do_not_create_session() {
        let database = database();
        let mut service = service();

        assert_eq!(
            service.login(&database, "teacher", "incorrect",),
            Err(AuthenticationError::InvalidCredentials)
        );

        assert!(service.current_teacher().is_none());
    }

    #[test]
    fn student_installation_cannot_authenticate_as_teacher() {
        let database = database();

        let mut service =
            AuthenticationService::new(InstallationState::Configured(InstallationRole::Student));

        assert_eq!(
            service.login(&database, "teacher", PASSWORD),
            Err(AuthenticationError::InstallationDenied)
        );
    }

    #[test]
    fn unconfigured_installation_cannot_authenticate() {
        let database = database();

        let mut service = AuthenticationService::new(InstallationState::Unconfigured);

        assert_eq!(
            service.login(&database, "teacher", PASSWORD),
            Err(AuthenticationError::InstallationDenied)
        );
    }

    #[test]
    fn invalid_installation_cannot_authenticate() {
        let database = database();

        let mut service = AuthenticationService::new(InstallationState::Invalid);

        assert_eq!(
            service.login(&database, "teacher", PASSWORD),
            Err(AuthenticationError::InstallationDenied)
        );
    }

    #[test]
    fn logout_removes_authorization() {
        let database = database();
        let mut service = service();

        service.login(&database, "teacher", PASSWORD).unwrap();

        service.logout();

        assert!(service.current_teacher().is_none());

        assert_eq!(
            service.authorize(),
            Err(AuthorizationError::AuthenticationRequired)
        );
    }

    #[test]
    fn repeated_failures_trigger_rate_limit() {
        let database = database();
        let mut service = service();

        for _ in 0..MAXIMUM_FAILURES {
            assert_eq!(
                service.login(&database, "unknown", "incorrect",),
                Err(AuthenticationError::InvalidCredentials)
            );
        }

        assert_eq!(
            service.login(&database, "teacher", PASSWORD),
            Err(AuthenticationError::RateLimited)
        );

        assert!(service.remaining_cooldown() > Duration::ZERO);
    }

    #[test]
    fn active_session_cannot_be_replaced_by_login() {
        let database = database();
        let mut service = service();

        service.login(&database, "teacher", PASSWORD).unwrap();

        assert_eq!(
            service.login(&database, "teacher", PASSWORD),
            Err(AuthenticationError::AlreadyAuthenticated)
        );
    }

    #[test]
    fn teacher_can_login_again_after_logout() {
        let database = database();
        let mut service = service();

        service.login(&database, "teacher", PASSWORD).unwrap();

        service.logout();

        assert!(service.login(&database, "teacher", PASSWORD,).is_ok());
    }
}

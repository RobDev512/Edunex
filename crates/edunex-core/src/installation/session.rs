use std::time::{Duration, Instant};

use crate::storage::TeacherProfile;

pub struct TeacherSession {
    profile: TeacherProfile,
    started_at: Instant,
    lifetime: Duration,
    revoked: bool,
}

impl TeacherSession {
    /// The caller must authenticate the teacher before creating a session.
    pub fn new(profile: TeacherProfile, lifetime: Duration) -> Self {
        Self {
            profile,
            started_at: Instant::now(),
            lifetime,
            revoked: false,
        }
    }

    pub fn profile(&self) -> &TeacherProfile {
        &self.profile
    }

    pub fn is_valid(&self) -> bool {
        !self.revoked && self.started_at.elapsed() < self.lifetime
    }

    pub fn revoke(&mut self) {
        self.revoked = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> TeacherProfile {
        TeacherProfile {
            id: 1,
            username: "teacher".to_owned(),
            display_name: "Test teacher".to_owned(),
            created_at: 1,
        }
    }

    #[test]
    fn new_session_is_valid() {
        let session = TeacherSession::new(profile(), Duration::from_secs(60));

        assert!(session.is_valid());
        assert_eq!(session.profile().id, 1);
    }

    #[test]
    fn revoked_session_is_invalid() {
        let mut session = TeacherSession::new(profile(), Duration::from_secs(60));

        session.revoke();

        assert!(!session.is_valid());
    }

    #[test]
    fn expired_session_is_invalid() {
        let session = TeacherSession::new(profile(), Duration::ZERO);

        assert!(!session.is_valid());
    }
}

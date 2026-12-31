use std::time::{Duration, Instant};

pub struct LoginRateLimiter {
    failures: u32,
    maximum_failures: u32,
    cooldown: Duration,
    blocked_at: Option<Instant>,
}

impl LoginRateLimiter {
    pub fn new(maximum_failures: u32, cooldown: Duration) -> Self {
        Self {
            failures: 0,
            maximum_failures: maximum_failures.max(1),
            cooldown,
            blocked_at: None,
        }
    }

    pub fn can_attempt(&mut self) -> bool {
        if let Some(blocked_at) = self.blocked_at {
            if blocked_at.elapsed() < self.cooldown {
                return false;
            }

            self.reset();
        }

        true
    }

    pub fn record_failure(&mut self) {
        if !self.can_attempt() {
            return;
        }

        self.failures = self.failures.saturating_add(1);

        if self.failures >= self.maximum_failures {
            self.blocked_at = Some(Instant::now());
        }
    }

    pub fn remaining_cooldown(&self) -> Duration {
        self.blocked_at
            .map(|blocked_at| self.cooldown.saturating_sub(blocked_at.elapsed()))
            .unwrap_or(Duration::ZERO)
    }

    pub fn reset(&mut self) {
        self.failures = 0;
        self.blocked_at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_attempt_is_allowed() {
        let mut limiter = LoginRateLimiter::new(5, Duration::from_secs(30));

        assert!(limiter.can_attempt());
    }

    #[test]
    fn repeated_failures_are_blocked() {
        let mut limiter = LoginRateLimiter::new(3, Duration::from_secs(30));

        for _ in 0..3 {
            assert!(limiter.can_attempt());
            limiter.record_failure();
        }

        assert!(!limiter.can_attempt());
        assert!(limiter.remaining_cooldown() > Duration::ZERO);
    }

    #[test]
    fn successful_authentication_resets_failures() {
        let mut limiter = LoginRateLimiter::new(2, Duration::from_secs(30));

        limiter.record_failure();
        limiter.reset();
        limiter.record_failure();

        assert!(limiter.can_attempt());
    }

    #[test]
    fn expired_cooldown_allows_new_attempts() {
        let mut limiter = LoginRateLimiter::new(1, Duration::ZERO);

        limiter.record_failure();

        assert!(limiter.can_attempt());
    }
}

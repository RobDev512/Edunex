//! Installation identity and authorization primitives.

mod authorization;
mod identity;
mod rate_limit;
mod session;

pub use authorization::{AuthorizationError, authorize_teacher};
pub use identity::{InstallationIdentity, InstallationRole, InstallationState};
pub use rate_limit::LoginRateLimiter;
pub use session::TeacherSession;

mod configuration;
mod repository;

pub use configuration::{CONFIGURATION_VERSION, InstallationConfiguration};

pub use repository::{ConfigurationError, ConfigurationRepository};

mod authentication;

pub use authentication::{AuthenticationError, AuthenticationService};

#[cfg(windows)]
pub mod windows_security;

//! Local persistence layer.

mod accounts;
mod database;
mod error;
mod migrations;

pub use accounts::TeacherProfile;
pub use database::Database;
pub use error::{StorageError, StorageResult};

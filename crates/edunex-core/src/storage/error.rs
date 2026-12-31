use edunex_security::PasswordError;
use std::fmt;

#[derive(Debug)]
pub enum StorageError {
    Database(rusqlite::Error),
    Password(PasswordError),
    InvalidUsername,
    InvalidDisplayName,
    AlreadyInitialized,
    UnsupportedSchema(i64),
    ForeignDatabase,
}

pub type StorageResult<T> = Result<T, StorageError>;

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(_) => {
                write!(f, "Local database operation failed")
            }

            Self::Password(error) => {
                write!(f, "{error}")
            }

            Self::InvalidUsername => {
                write!(f, "Invalid username")
            }

            Self::InvalidDisplayName => {
                write!(f, "Invalid display name")
            }

            Self::AlreadyInitialized => {
                write!(f, "Edunex has already been initialized")
            }

            Self::UnsupportedSchema(version) => {
                write!(f, "Unsupported database schema: {version}")
            }

            Self::ForeignDatabase => {
                write!(f, "The database does not belong to Edunex")
            }
        }
    }
}

impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(error) => Some(error),
            Self::Password(error) => Some(error),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}

impl From<PasswordError> for StorageError {
    fn from(error: PasswordError) -> Self {
        Self::Password(error)
    }
}

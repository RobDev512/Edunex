use edunex_security::{hash_password, verify_password};

use rusqlite::{OptionalExtension, Row, TransactionBehavior, params};

use super::{Database, StorageError, StorageResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeacherProfile {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub created_at: i64,
}

impl TeacherProfile {
    fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            username: row.get(1)?,
            display_name: row.get(2)?,
            created_at: row.get(3)?,
        })
    }
}

fn normalize_username(username: &str) -> StorageResult<String> {
    let username = username.trim();

    if !(3..=32).contains(&username.len())
        || !username
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
        || !username.as_bytes()[0].is_ascii_alphanumeric()
    {
        return Err(StorageError::InvalidUsername);
    }

    Ok(username.to_ascii_lowercase())
}

fn validate_display_name(display_name: &str) -> StorageResult<String> {
    let display_name = display_name.trim();

    if !(1..=100).contains(&display_name.chars().count())
        || display_name.chars().any(char::is_control)
    {
        return Err(StorageError::InvalidDisplayName);
    }

    Ok(display_name.to_owned())
}

impl Database {
    /// Creates the first teacher during authorized installation.
    ///
    /// The caller must enforce installation authorization.
    /// This operation must not be exposed as unrestricted IPC.
    pub fn create_first_teacher(
        &mut self,
        username: &str,
        display_name: &str,
        password: &str,
    ) -> StorageResult<TeacherProfile> {
        if self.is_initialized()? {
            return Err(StorageError::AlreadyInitialized);
        }

        let username = normalize_username(username)?;
        let display_name = validate_display_name(display_name)?;

        let password_hash = hash_password(password)?;

        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;

        let initialized: bool = transaction.query_row(
            "SELECT initialized OR EXISTS(
                SELECT 1 FROM teacher_accounts
             )
             FROM setup_state
             WHERE id = 1",
            [],
            |row| row.get(0),
        )?;

        if initialized {
            return Err(StorageError::AlreadyInitialized);
        }

        transaction.execute(
            "INSERT INTO teacher_accounts (
                username,
                display_name,
                password_hash
             )
             VALUES (?1, ?2, ?3)",
            params![username, display_name, password_hash,],
        )?;

        let id = transaction.last_insert_rowid();

        transaction.execute(
            "UPDATE setup_state
             SET initialized = 1
             WHERE id = 1",
            [],
        )?;

        let profile = transaction.query_row(
            "SELECT id, username, display_name, created_at
             FROM teacher_accounts
             WHERE id = ?1",
            [id],
            TeacherProfile::from_row,
        )?;

        transaction.commit()?;

        Ok(profile)
    }

    /// Returns local account profiles without password hashes.
    ///
    /// The caller must restrict access to these profiles.
    pub fn list_teachers(&self) -> StorageResult<Vec<TeacherProfile>> {
        let mut statement = self.connection.prepare(
            "SELECT id, username, display_name, created_at
             FROM teacher_accounts
             ORDER BY display_name COLLATE NOCASE, id",
        )?;

        let profiles = statement
            .query_map([], TeacherProfile::from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(profiles)
    }

    /// Validates credentials without creating an authenticated session.
    pub fn authenticate_teacher(
        &self,
        username: &str,
        password: &str,
    ) -> StorageResult<Option<TeacherProfile>> {
        let Ok(username) = normalize_username(username) else {
            return Ok(None);
        };

        if !self.is_initialized()? {
            return Ok(None);
        }

        let account = self
            .connection
            .query_row(
                "SELECT id, username, display_name, created_at, password_hash
             FROM teacher_accounts
             WHERE username = ?1",
                [username],
                |row| Ok((TeacherProfile::from_row(row)?, row.get::<_, String>(4)?)),
            )
            .optional()?;

        let Some((profile, password_hash)) = account else {
            return Ok(None);
        };

        if verify_password(password, &password_hash)? {
            Ok(Some(profile))
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_PASSWORD: &str = "Edunex-test-password-2026";

    fn initialized_database() -> Database {
        let mut database = Database::open_in_memory().unwrap();

        database
            .create_first_teacher("Docente", "Docente de prueba", TEST_PASSWORD)
            .unwrap();

        database
    }

    #[test]
    fn first_teacher_is_created() {
        let database = initialized_database();

        let profiles = database.list_teachers().unwrap();

        assert!(database.is_initialized().unwrap());
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].username, "docente");
        assert!(profiles[0].id > 0);
        assert!(profiles[0].created_at > 0);
    }

    #[test]
    fn repeated_initialization_is_rejected() {
        let mut database = initialized_database();

        assert!(matches!(
            database.create_first_teacher("otro_docente", "Otro docente", TEST_PASSWORD,),
            Err(StorageError::AlreadyInitialized)
        ));

        assert_eq!(database.list_teachers().unwrap().len(), 1);
    }

    #[test]
    fn correct_credentials_are_accepted() {
        let database = initialized_database();

        let profile = database
            .authenticate_teacher(" DOCENTE ", TEST_PASSWORD)
            .unwrap()
            .unwrap();

        assert_eq!(profile.username, "docente");
    }

    #[test]
    fn incorrect_credentials_are_rejected() {
        let database = initialized_database();

        assert!(
            database
                .authenticate_teacher("docente", "Incorrect-password",)
                .unwrap()
                .is_none()
        );

        assert!(
            database
                .authenticate_teacher("desconocido", TEST_PASSWORD,)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn invalid_account_data_is_rejected() {
        let mut database = Database::open_in_memory().unwrap();

        assert!(matches!(
            database.create_first_teacher("a", "Docente", TEST_PASSWORD,),
            Err(StorageError::InvalidUsername)
        ));

        assert!(matches!(
            database.create_first_teacher("docente", "   ", TEST_PASSWORD,),
            Err(StorageError::InvalidDisplayName)
        ));

        assert!(matches!(
            database.create_first_teacher("docente", "Docente", "123",),
            Err(StorageError::Password(
                edunex_security::PasswordError::TooShort
            ))
        ));

        assert!(!database.is_initialized().unwrap());
        assert!(database.list_teachers().unwrap().is_empty());
    }

    #[test]
    fn password_is_stored_as_argon2id_hash() {
        let database = initialized_database();

        let stored_hash: String = database
            .connection
            .query_row("SELECT password_hash FROM teacher_accounts", [], |row| {
                row.get(0)
            })
            .unwrap();

        assert_ne!(stored_hash, TEST_PASSWORD);
        assert!(stored_hash.starts_with("$argon2id$"));
        assert!(verify_password(TEST_PASSWORD, &stored_hash).unwrap());
    }

    #[test]
    fn accounts_persist_after_reopening_database() {
        let directory = tempfile::tempdir().unwrap();

        let path = directory.path().join("edunex-test.sqlite3");

        let original_profile = {
            let mut database = Database::open(&path).unwrap();

            database
                .create_first_teacher("docente", "Docente de prueba", TEST_PASSWORD)
                .unwrap()
        };

        let database = Database::open(&path).unwrap();

        assert!(database.is_initialized().unwrap());
        assert_eq!(database.schema_version().unwrap(), 1);

        let restored_profile = database
            .authenticate_teacher("docente", TEST_PASSWORD)
            .unwrap()
            .unwrap();

        assert_eq!(original_profile, restored_profile);
    }
}

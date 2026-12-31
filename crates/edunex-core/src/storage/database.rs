use rusqlite::Connection;

use std::path::Path;
use std::time::Duration;

use super::{StorageResult, migrations};

pub struct Database {
    pub(super) connection: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> StorageResult<Self> {
        let connection = Connection::open(path)?;

        Self::configure(connection)
    }

    pub fn open_in_memory() -> StorageResult<Self> {
        let connection = Connection::open_in_memory()?;

        Self::configure(connection)
    }

    fn configure(mut connection: Connection) -> StorageResult<Self> {
        connection.busy_timeout(Duration::from_secs(5))?;

        connection.pragma_update(None, "foreign_keys", true)?;

        migrations::migrate(&mut connection)?;

        Ok(Self { connection })
    }

    pub fn schema_version(&self) -> StorageResult<i64> {
        Ok(self
            .connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))?)
    }

    pub fn is_initialized(&self) -> StorageResult<bool> {
        Ok(self.connection.query_row(
            "SELECT initialized
             FROM setup_state
             WHERE id = 1",
            [],
            |row| row.get(0),
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::StorageError;

    #[test]
    fn database_initializes_correctly() {
        let database = Database::open_in_memory().unwrap();

        assert_eq!(database.schema_version().unwrap(), 1);
        assert!(!database.is_initialized().unwrap());

        let foreign_keys: bool = database
            .connection
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .unwrap();

        assert!(foreign_keys);
    }

    #[test]
    fn newer_schema_is_rejected() {
        let database = Database::open_in_memory().unwrap();

        database
            .connection
            .pragma_update(None, "user_version", 99)
            .unwrap();

        assert!(matches!(
            Database::configure(database.connection),
            Err(StorageError::UnsupportedSchema(99))
        ));
    }

    #[test]
    fn unrelated_database_is_rejected() {
        let connection = Connection::open_in_memory().unwrap();

        connection
            .execute_batch("CREATE TABLE unrelated_data (id INTEGER PRIMARY KEY);")
            .unwrap();

        assert!(matches!(
            Database::configure(connection),
            Err(StorageError::ForeignDatabase)
        ));
    }
}

use rusqlite::{Connection, TransactionBehavior};

use super::{StorageError, StorageResult};

pub(super) const SCHEMA_VERSION: i64 = 1;

const APPLICATION_ID: i64 = 0x4544554E;

const MIGRATION_001: &str = r#"
    CREATE TABLE teacher_accounts (
        id INTEGER PRIMARY KEY AUTOINCREMENT,

        username TEXT NOT NULL COLLATE NOCASE UNIQUE
            CHECK(length(username) BETWEEN 3 AND 32),

        display_name TEXT NOT NULL
            CHECK(length(display_name) BETWEEN 1 AND 100),

        password_hash TEXT NOT NULL
            CHECK(length(password_hash) BETWEEN 1 AND 512),

        created_at INTEGER NOT NULL DEFAULT (unixepoch())
    ) STRICT;

    CREATE TABLE setup_state (
        id INTEGER PRIMARY KEY CHECK(id = 1),

        initialized INTEGER NOT NULL DEFAULT 0
            CHECK(initialized IN (0, 1))
    ) STRICT;

    INSERT INTO setup_state (id, initialized)
    VALUES (1, 0);
"#;

pub(super) fn migrate(connection: &mut Connection) -> StorageResult<()> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;

    let version: i64 = transaction.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    let application_id: i64 =
        transaction.query_row("PRAGMA application_id", [], |row| row.get(0))?;

    if application_id != 0 && application_id != APPLICATION_ID {
        return Err(StorageError::ForeignDatabase);
    }

    if version != 0 && application_id != APPLICATION_ID {
        return Err(StorageError::ForeignDatabase);
    }

    match version {
        0 => {
            let existing_objects: i64 = transaction.query_row(
                "SELECT COUNT(*)
                 FROM sqlite_schema
                 WHERE name NOT GLOB 'sqlite_*'",
                [],
                |row| row.get(0),
            )?;

            if existing_objects != 0 {
                return Err(StorageError::ForeignDatabase);
            }

            transaction.execute_batch(MIGRATION_001)?;

            transaction.pragma_update(None, "application_id", APPLICATION_ID)?;

            transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }

        SCHEMA_VERSION => {}

        other => {
            return Err(StorageError::UnsupportedSchema(other));
        }
    }

    transaction.commit()?;

    Ok(())
}

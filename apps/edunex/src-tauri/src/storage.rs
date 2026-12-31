use edunex_core::storage::Database;
use serde::Serialize;

use std::sync::Mutex;

#[cfg(debug_assertions)]
use std::{fs, path::PathBuf};

pub struct StorageState {
    pub(crate) database: Mutex<Database>,
}

impl StorageState {
    #[cfg(any(debug_assertions, test))]
    pub fn new(database: Database) -> Self {
        Self {
            database: Mutex::new(database),
        }
    }

    pub fn status(&self) -> Result<StorageStatus, String> {
        let database = self
            .database
            .lock()
            .map_err(|_| "El almacenamiento no esta disponible.".to_string())?;

        inspect_database(&database)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStatus {
    pub available: bool,
    pub initialized: bool,
    pub schema_version: i64,
}

#[cfg(debug_assertions)]
pub fn development_database_path() -> Result<PathBuf, String> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "No se encontro LOCALAPPDATA.".to_string())?;

    let directory = PathBuf::from(local_app_data)
        .join("Edunex")
        .join("development")
        .join(match std::env::var("EDUNEX_DEV_PROFILE").as_deref() {
            Ok("student") => "student-data",
            Ok("unconfigured") => "unconfigured-data",
            Ok("teacher") | Err(std::env::VarError::NotPresent) => "data",
            _ => return Err("Perfil de desarrollo invalido.".to_string()),
        });

    fs::create_dir_all(&directory)
        .map_err(|_| "No se pudo crear el directorio de desarrollo.".to_string())?;

    Ok(directory.join("edunex.db"))
}

#[cfg(debug_assertions)]
pub fn open_development_database() -> Result<Database, String> {
    let path = development_database_path()?;

    Database::open(path).map_err(|_| "No se pudo abrir la base de datos de desarrollo.".to_string())
}

pub fn inspect_database(database: &Database) -> Result<StorageStatus, String> {
    let initialized = database
        .is_initialized()
        .map_err(|_| "No se pudo consultar el estado de inicializacion.".to_string())?;

    let schema_version = database
        .schema_version()
        .map_err(|_| "No se pudo consultar la version de la base de datos.".to_string())?;

    Ok(StorageStatus {
        available: true,
        initialized,
        schema_version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_uninitialized_database() {
        let database = Database::open_in_memory().expect("database should open");

        let status = inspect_database(&database).expect("database status should be available");

        assert!(status.available);
        assert!(!status.initialized);
        assert_eq!(status.schema_version, 1);
    }

    #[test]
    fn managed_storage_reports_status() {
        let database = Database::open_in_memory().expect("database should open");

        let state = StorageState::new(database);

        let status = state.status().expect("managed storage should be available");

        assert!(status.available);
        assert!(!status.initialized);
        assert_eq!(status.schema_version, 1);
    }

    #[test]
    fn managed_storage_preserves_state() {
        let mut database = Database::open_in_memory().expect("database should open");

        database
            .create_first_teacher("test.teacher", "Docente de prueba", "TestPassword2027!")
            .expect("test account should be created");

        let state = StorageState::new(database);

        for _ in 0..3 {
            let status = state.status().expect("managed storage should be available");

            assert!(status.initialized);
            assert_eq!(status.schema_version, 1);
        }
    }
}

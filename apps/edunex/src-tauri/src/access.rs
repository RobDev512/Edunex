use crate::storage::StorageState;
use edunex_core::installation::{AuthenticationService, InstallationRole, InstallationState};
use serde::Serialize;
use std::sync::Mutex;
use tauri::State;

pub struct AccessState {
    pub(crate) role: InstallationState,
    pub(crate) auth: Mutex<AuthenticationService>,
}
impl AccessState {
    pub fn initialize() -> Self {
        #[cfg(debug_assertions)]
        let role = match crate::storage::development_database_path() {
            Ok(path) => edunex_core::installation::ConfigurationRepository::new(
                path.with_file_name("installation.json"),
            )
            .state(),
            Err(_) => InstallationState::Invalid,
        };
        #[cfg(not(debug_assertions))]
        let role = InstallationState::Invalid;
        Self {
            role,
            auth: Mutex::new(AuthenticationService::new(role)),
        }
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccessStatus {
    role: &'static str,
    initialized: bool,
    authenticated: bool,
}
#[tauri::command]
pub fn access_status(
    access: State<'_, AccessState>,
    storage: State<'_, StorageState>,
) -> Result<AccessStatus, String> {
    let auth = access.auth.lock().map_err(|_| "Acceso no disponible")?;
    let role = match access.role {
        InstallationState::Configured(InstallationRole::Teacher) => "teacher",
        InstallationState::Configured(InstallationRole::Student) => "student",
        InstallationState::Unconfigured => "unconfigured",
        InstallationState::Invalid => "invalid",
    };
    Ok(AccessStatus {
        role,
        initialized: storage.status()?.initialized,
        authenticated: auth.authorize().is_ok(),
    })
}
#[tauri::command]
pub fn register_teacher(
    access: State<'_, AccessState>,
    storage: State<'_, StorageState>,
    username: String,
    display_name: String,
    password: String,
) -> Result<(), String> {
    if !cfg!(debug_assertions)
        || access.role != InstallationState::Configured(InstallationRole::Teacher)
    {
        return Err("Registro no autorizado".into());
    }
    let _auth = access.auth.lock().map_err(|_| "Acceso no disponible")?;
    let mut db = storage
        .database
        .lock()
        .map_err(|_| "Almacenamiento no disponible")?;
    db.create_first_teacher(&username, &display_name, &password)
        .map_err(|_| {
            "No se pudo registrar: verifica los datos o si ya existe una cuenta".to_string()
        })?;
    Ok(())
}
#[tauri::command]
pub fn login_teacher(
    access: State<'_, AccessState>,
    storage: State<'_, StorageState>,
    username: String,
    password: String,
) -> Result<(), String> {
    let mut auth = access.auth.lock().map_err(|_| "Acceso no disponible")?;
    let db = storage
        .database
        .lock()
        .map_err(|_| "Almacenamiento no disponible")?;
    auth.login(&db, &username, &password)
        .map_err(|error| match error {
            edunex_core::installation::AuthenticationError::RateLimited => {
                "Demasiados intentos. Espera 30 segundos.".to_string()
            }
            _ => "No se pudo iniciar sesion".to_string(),
        })?;
    Ok(())
}
#[tauri::command]
pub fn logout_teacher(
    room: State<'_, crate::classroom::Room>,
    access: State<'_, AccessState>,
) -> Result<(), String> {
    access
        .auth
        .lock()
        .map_err(|_| "Acceso no disponible")?
        .logout();
    room.clear()?;
    Ok(())
}

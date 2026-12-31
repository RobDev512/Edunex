mod access;
mod storage;

use storage::{StorageState, StorageStatus};
use tauri::{Manager, State};

#[tauri::command]
fn storage_status(state: State<'_, StorageState>) -> Result<StorageStatus, String> {
    state.status()
}

fn initialize_storage() -> Result<StorageState, String> {
    #[cfg(debug_assertions)]
    {
        let database = storage::open_development_database()?;

        Ok(StorageState::new(database))
    }

    #[cfg(not(debug_assertions))]
    {
        Err("El almacenamiento protegido de produccion aun no esta configurado.".to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let storage = initialize_storage().map_err(std::io::Error::other)?;

            app.manage(storage);
            app.manage(access::AccessState::initialize());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            storage_status,
            access::access_status,
            access::register_teacher,
            access::login_teacher,
            access::logout_teacher
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

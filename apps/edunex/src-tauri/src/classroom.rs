use crate::access::AccessState;
use edunex_core::installation::{InstallationRole, InstallationState};
use edunex_network::{ConnectionStatus, SessionWorker};
#[cfg(all(windows, debug_assertions))]
use edunex_protocol::{DeviceIdentity, DeviceRole};
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::State;
use uuid::Uuid;

// Presence only. No RPC listener, address collection or automatic trust.
const SERVICE: &str = "_edunex-view._udp.local.";
const BUSY: &str = "Estado del aula no disponible";
struct Beacon(ServiceDaemon, String);
impl Drop for Beacon {
    fn drop(&mut self) {
        if let Ok(rx) = self.0.unregister(&self.1) {
            let _ = rx.recv_timeout(Duration::from_millis(400));
        }
        let _ = self.0.shutdown();
    }
}
#[derive(Default)]
pub struct Room {
    beacon: Mutex<Option<Beacon>>,
    sessions: Mutex<Option<SessionWorker>>,
}
impl Room {
    pub fn clear(&self) -> Result<(), String> {
        self.sessions.lock().map_err(|_| BUSY)?.take();
        Ok(())
    }
}
fn check(access: &AccessState, role: InstallationRole) -> Result<(), String> {
    if !cfg!(debug_assertions) || access.role != InstallationState::Configured(role) {
        return Err("Perfil no autorizado".into());
    }
    if role == InstallationRole::Teacher
        && access.auth.lock().map_err(|_| BUSY)?.authorize().is_err()
    {
        return Err("Sesión docente vencida".into());
    }
    Ok(())
}
#[tauri::command]
pub fn presence(
    access: State<'_, AccessState>,
    room: State<'_, Room>,
    enabled: Option<bool>,
) -> Result<Option<String>, String> {
    check(&access, InstallationRole::Student)?;
    let mut current = room.beacon.lock().map_err(|_| BUSY)?;
    if enabled == Some(false) {
        current.take();
    }
    if enabled == Some(true) && current.is_none() {
        let id = Uuid::new_v4().simple().to_string();
        let name = format!("Aula-{id}");
        let info = ServiceInfo::new(
            SERVICE,
            &name,
            &format!("{id}.local."),
            "",
            0,
            [("v", "1")].as_slice(),
        )
        .map_err(|_| "No se pudo preparar el anuncio")?
        .enable_addr_auto();
        let daemon = ServiceDaemon::new().map_err(|_| BUSY)?;
        let beacon = Beacon(daemon, info.get_fullname().to_string());
        beacon
            .0
            .register(info)
            .map_err(|_| "Error al anunciar presencia")?;
        #[cfg(all(windows, debug_assertions))]
        lab::publish(&id)?;
        *current = Some(beacon);
    }
    Ok(current
        .as_ref()
        .map(|b| b.1.chars().skip(5).take(8).collect()))
}
#[derive(Serialize)]
pub struct Row {
    id: String,
    name: String,
    group: &'static str,
    online: bool,
}
fn candidate(full: &str) -> Option<String> {
    let id = full
        .strip_suffix(SERVICE)?
        .strip_suffix('.')?
        .strip_prefix("Aula-")?;
    (id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit())).then(|| id.to_ascii_lowercase())
}
fn scan() -> Result<Vec<Row>, String> {
    let daemon = ServiceDaemon::new().map_err(|_| BUSY)?;
    let result = (|| {
        let rx = daemon
            .browse(SERVICE)
            .map_err(|_| "No se pudo buscar en la red local".to_string())?;
        let mut seen = BTreeMap::new();
        let deadline = Instant::now() + Duration::from_millis(1800);
        while Instant::now() < deadline {
            let Ok(event) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            else {
                break;
            };
            match event {
                ServiceEvent::ServiceFound(_, name) if seen.len() < 128 => {
                    if let Some(id) = candidate(&name) {
                        seen.insert(
                            id.clone(),
                            Row {
                                name: format!("Equipo {}", &id[..8]),
                                id,
                                group: "Sin verificar",
                                online: false,
                            },
                        );
                    }
                }
                ServiceEvent::ServiceRemoved(_, name) => {
                    if let Some(id) = candidate(&name) {
                        seen.remove(&id);
                    }
                }
                _ => {}
            }
        }
        Ok(seen.into_values().collect())
    })();
    let _ = daemon.stop_browse(SERVICE);
    let _ = daemon.shutdown();
    result
}
#[cfg(all(windows, debug_assertions))]
fn provisioned() -> Result<Option<SessionWorker>, String> {
    use edunex_network::{CredentialStore, PersistentTrust, SessionManager};
    if let Some(worker) = lab::worker()? {
        return Ok(Some(worker));
    }
    let path = crate::storage::development_database_path()?.with_file_name("installation.json");
    let data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).map_err(|_| BUSY)?).map_err(|_| BUSY)?;
    let id = Uuid::parse_str(data["installationId"].as_str().ok_or(BUSY)?).map_err(|_| BUSY)?;
    let dir = path.with_file_name("classroom");
    if !dir.try_exists().map_err(|_| BUSY)? {
        return Ok(None);
    }
    let local = DeviceIdentity {
        installation_id: id,
        device_name: "Docente".into(),
        role: DeviceRole::Teacher,
    };
    let Some(keys) = CredentialStore::new(&dir)
        .load(&local)
        .map_err(|_| "Credenciales ilegibles")?
    else {
        return Ok(None);
    };
    let owner =
        PersistentTrust::open(&dir, &local).map_err(|_| "Registro de confianza ilegible")?;
    let manager = SessionManager::from_persistent(keys, owner).map_err(|_| BUSY)?;
    Ok(Some(SessionWorker::start(manager).map_err(|_| BUSY)?))
}
#[tauri::command]
pub async fn roster(
    access: State<'_, AccessState>,
    room: State<'_, Room>,
) -> Result<Vec<Row>, String> {
    check(&access, InstallationRole::Teacher).inspect_err(|_| {
        let _ = room.clear();
    })?;
    let mut rows = tauri::async_runtime::spawn_blocking(scan)
        .await
        .map_err(|_| BUSY)??;
    #[allow(unused_mut)]
    let mut slot = room.sessions.lock().map_err(|_| BUSY)?;
    check(&access, InstallationRole::Teacher)?;
    #[cfg(all(windows, debug_assertions))]
    if slot.is_none() {
        *slot = provisioned()?;
    }
    if let Some(worker) = slot.as_ref() {
        for (id, status) in worker.snapshot().map_err(|_| BUSY)? {
            if status != ConnectionStatus::Revoked {
                rows.push(Row {
                    id: id.to_string(),
                    name: format!("PC-{}", &id.to_string()[..8]),
                    group: "Vinculados",
                    online: status == ConnectionStatus::Online,
                });
            }
        }
    }
    Ok(rows)
}
#[tauri::command]
pub async fn revoke_peer(
    access: State<'_, AccessState>,
    room: State<'_, Room>,
    id: String,
) -> Result<(), String> {
    check(&access, InstallationRole::Teacher)?;
    let id = Uuid::parse_str(&id).map_err(|_| BUSY)?;
    let reply = room
        .sessions
        .lock()
        .map_err(|_| BUSY)?
        .as_ref()
        .ok_or(BUSY)?
        .revoke(id)
        .map_err(|_| BUSY)?;
    tauri::async_runtime::spawn_blocking(move || reply.recv_timeout(Duration::from_secs(15)))
        .await
        .map_err(|_| BUSY)?
        .map_err(|_| "Revocación sin confirmar. Actualiza el aula.")?
        .map_err(|_| "No se pudo revocar".into())
}
#[cfg(all(windows, debug_assertions))]
#[path = "lab.rs"]
pub mod lab;
#[cfg(not(all(windows, debug_assertions)))]
pub mod lab {
    #[tauri::command]
    pub fn request_local() -> Result<String, String> {
        Err("Solo en Windows de desarrollo".into())
    }
    #[tauri::command]
    pub fn student_link() -> Result<String, String> {
        Err("Solo en Windows de desarrollo".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presence_is_scoped() {
        let id = "0123456789abcdef0123456789abcdef";
        assert_eq!(
            candidate(&format!("Aula-{id}.{SERVICE}")).as_deref(),
            Some(id)
        );
        assert!(candidate(&format!("Aula-{id}.local.")).is_none());
        assert!(candidate(&format!("Aula-123.{SERVICE}")).is_none());
    }
}

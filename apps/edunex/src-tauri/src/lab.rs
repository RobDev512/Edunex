//! One Windows account, two debug profiles. Never a production enrollment service.
use super::{Room, candidate, check};
use crate::access::AccessState;
use edunex_core::installation::InstallationRole;
use edunex_network::{
    CertificateAuthority, CredentialStore, EnrolledListener, PersistentTrust, SessionManager,
    SessionWorker,
};
use edunex_protocol::{DeviceIdentity, DeviceRole};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, SystemTime},
};
use tauri::State;
use uuid::Uuid;
const PORT: u16 = 48173;
static LISTENING: AtomicBool = AtomicBool::new(false);
static ONLINE: AtomicBool = AtomicBool::new(false);
fn root() -> Result<PathBuf, String> {
    crate::storage::development_database_path()?
        .parent()
        .and_then(Path::parent)
        .map(Path::to_owned)
        .ok_or("Perfil inválido".into())
}
fn identity(root: &Path, student: bool) -> io::Result<DeviceIdentity> {
    let (folder, role, name) = if student {
        ("student-data", DeviceRole::Student, "Estudiante")
    } else {
        ("data", DeviceRole::Teacher, "Docente")
    };
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join(folder).join("installation.json"))?)?;
    if json["role"] != (if student { "student" } else { "teacher" }) || json["version"] != 1 {
        return Err(io::Error::other("Perfil incorrecto"));
    }
    let installation_id = Uuid::parse_str(json["installationId"].as_str().unwrap_or_default())
        .map_err(io::Error::other)?;
    Ok(DeviceIdentity {
        installation_id,
        device_name: name.into(),
        role,
    })
}
fn provision(root: &Path) -> io::Result<()> {
    let teacher = identity(root, false)?;
    let student = identity(root, true)?;
    let stage = root.join(format!("pair-{}", Uuid::new_v4()));
    fs::create_dir(&stage)?;
    let result = (|| {
        let ca = CertificateAuthority::generate()?;
        let t = ca.issue(&teacher)?;
        let s = ca.issue(&student)?;
        for (name, local, peer) in [("teacher", &t, &s), ("student", &s, &t)] {
            let dir = stage.join(name);
            fs::create_dir(&dir)?;
            CredentialStore::new(&dir).create(local)?;
            PersistentTrust::create(&dir, local.identity().clone())?
                .enroll(peer.identity().clone(), peer.certificate().to_vec())?;
        }
        fs::rename(&stage, root.join("pair-v1"))
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(stage);
    }
    result
}
pub(super) fn worker() -> Result<Option<SessionWorker>, String> {
    let base = root()?;
    let dir = base.join("pair-v1/teacher");
    if !dir.try_exists().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    let open = || -> io::Result<SessionWorker> {
        let me = identity(&base, false)?;
        let peer = identity(&base, true)?;
        let keys = CredentialStore::new(&dir)
            .load(&me)?
            .ok_or_else(|| io::Error::other("Faltan credenciales"))?;
        let owner = PersistentTrust::open(&dir, &me)?;
        let manager = SessionManager::from_persistent(keys, owner)?;
        SessionWorker::start_loopback(manager, peer, PORT)
    };
    open().map(Some).map_err(|e| e.to_string())
}
fn listen(base: &Path) -> io::Result<()> {
    if LISTENING.load(Ordering::Acquire) {
        return Ok(());
    }
    let dir = base.join("pair-v1/student");
    let me = identity(base, true)?;
    let keys = CredentialStore::new(&dir)
        .load(&me)?
        .ok_or_else(|| io::Error::other("Faltan credenciales"))?;
    let owner = PersistentTrust::open(&dir, &me)?;
    let server = EnrolledListener::bind(([127, 0, 0, 1], PORT).into(), &keys, owner.registry())?;
    let teacher = identity(base, false)?;
    let tdir = base.join("pair-v1/teacher");
    let allowed = move || {
        PersistentTrust::open(&tdir, &teacher)
            .ok()
            .is_some_and(|r| {
                r.get(me.installation_id)
                    .is_some_and(|record| !record.is_revoked())
            })
    };
    std::thread::Builder::new()
        .name("edunex-local".into())
        .spawn(move || {
            loop {
                if let Ok(mut session) = server.accept(owner.registry())
                    && allowed()
                {
                    while allowed() && session.respond_to_ping(owner.registry()).is_ok() {
                        ONLINE.store(true, Ordering::Release);
                    }
                }
                ONLINE.store(false, Ordering::Release);
                std::thread::sleep(Duration::from_millis(100));
            }
        })?;
    LISTENING.store(true, Ordering::Release);
    Ok(())
}
fn fresh(age: Duration) -> bool {
    age < Duration::from_secs(90)
}
fn pending(path: &Path) -> bool {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(fresh)
}
#[tauri::command]
pub fn request_local(access: State<'_, AccessState>, id: String) -> Result<String, String> {
    check(&access, InstallationRole::Teacher)?;
    if id.len() != 32 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Anuncio inválido".into());
    }
    let base = root()?;
    if base.join("pair-v1").exists() {
        return Err("Ya hay una pareja de laboratorio. La revocación se conserva.".into());
    }
    if fs::read_to_string(base.join("current-beacon"))
        .ok()
        .as_deref()
        != Some(&id)
    {
        return Err("Solo disponible con el estudiante de esta PC".into());
    }
    let code = Uuid::new_v4().simple().to_string();
    fs::write(base.join(format!("request-{id}")), &code).map_err(|e| e.to_string())?;
    Ok(code[..8].into())
}
#[tauri::command]
pub fn student_link(
    access: State<'_, AccessState>,
    room: State<'_, Room>,
    answer: Option<String>,
) -> Result<String, String> {
    check(&access, InstallationRole::Student)?;
    let base = root()?;
    let mut beacon = room.beacon.lock().map_err(|_| "Estado ocupado")?;
    if base.join("pair-v1").exists() {
        beacon.take();
        let dir = base.join("pair-v1/teacher");
        let teacher = identity(&base, false).map_err(|e| e.to_string())?;
        let student = identity(&base, true).map_err(|e| e.to_string())?;
        let trust = PersistentTrust::open(dir, &teacher).map_err(|e| e.to_string())?;
        if trust
            .get(student.installation_id)
            .is_none_or(|r| r.is_revoked())
        {
            return Ok("Revocado".into());
        }
        listen(&base).map_err(|e| e.to_string())?;
        return Ok(if ONLINE.load(Ordering::Acquire) {
            "En línea"
        } else {
            "Vinculado"
        }
        .into());
    }
    let Some(id) = beacon.as_ref().and_then(|b| candidate(&b.1)) else {
        return Ok(String::new());
    };
    let path = base.join(format!("request-{id}"));
    if !pending(&path) {
        return Ok(String::new());
    }
    let code = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    if code.len() != 32 || !code.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Solicitud inválida".into());
    }
    if let Some(answer) = answer {
        if answer == "reject" {
            fs::remove_file(path).map_err(|e| e.to_string())?;
            return Ok(String::new());
        }
        if answer != code {
            return Err("Solicitud sustituida".into());
        }
        fs::remove_file(path).map_err(|e| e.to_string())?;
        provision(&base).map_err(|e| e.to_string())?;
        beacon.take();
        listen(&base).map_err(|e| e.to_string())?;
        return Ok("Vinculado".into());
    }
    Ok(code)
}
pub(super) fn publish(id: &str) -> Result<(), String> {
    let base = root()?;
    if base.join("pair-v1").exists() {
        return Err("Este laboratorio ya tiene un vínculo".into());
    }
    fs::write(base.join("current-beacon"), id).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn request_expires() {
        assert!(fresh(Duration::from_secs(89)));
        assert!(!fresh(Duration::from_secs(90)));
    }
}

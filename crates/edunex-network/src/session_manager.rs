//! Bounded teacher-side session scheduler. Run on a background worker.
use crate::{
    AuthorizedTransport, DeviceCredentials, DiscoveredDevice, TrustRegistry, reconnect_enrolled,
    retry_delay,
};
use edunex_protocol::DeviceRole;
use std::{
    collections::HashMap,
    io,
    time::{Duration, Instant},
};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStatus {
    Offline,
    Online,
    Revoked,
}

struct Peer {
    session: Option<AuthorizedTransport>,
    status: ConnectionStatus,
    next: Instant,
    failures: u32,
}

/// Owns the registry and credentials; callers cannot substitute a registry per operation.
pub struct SessionManager {
    credentials: DeviceCredentials,
    registry: TrustRegistry,
    peers: HashMap<Uuid, Peer>,
    #[cfg(windows)]
    persistent: Option<crate::PersistentTrust>,
}
impl SessionManager {
    pub fn new(credentials: DeviceCredentials, registry: TrustRegistry) -> io::Result<Self> {
        let local = registry.local_identity();
        if local.role != DeviceRole::Teacher
            || credentials.identity().role != local.role
            || credentials.identity().installation_id != local.installation_id
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Teacher identity mismatch",
            ));
        }
        Ok(Self {
            credentials,
            registry,
            peers: HashMap::new(),
            #[cfg(windows)]
            persistent: None,
        })
    }
    #[cfg(windows)]
    pub fn from_persistent(
        credentials: DeviceCredentials,
        owner: crate::PersistentTrust,
    ) -> io::Result<Self> {
        let registry = TrustRegistry::from_bytes(
            &owner.registry().to_bytes()?,
            owner.registry().local_identity(),
        )?;
        let mut manager = Self::new(credentials, registry)?;
        manager.persistent = Some(owner);
        Ok(manager)
    }
    pub fn track_all(&mut self) -> io::Result<()> {
        let ids: Vec<_> = self
            .registry
            .devices()
            .filter(|r| !r.is_revoked())
            .map(|r| r.identity().installation_id)
            .collect();
        if ids.len() > 30 {
            return Err(io::Error::other("Classroom capacity exceeded"));
        }
        for id in ids {
            self.track(id)?;
        }
        Ok(())
    }
    pub fn snapshot(&self) -> Vec<(Uuid, ConnectionStatus)> {
        let mut result: Vec<_> = self
            .registry
            .devices()
            .map(|r| {
                let id = r.identity().installation_id;
                (
                    id,
                    if r.is_revoked() {
                        ConnectionStatus::Revoked
                    } else {
                        self.status(id).unwrap_or(ConnectionStatus::Offline)
                    },
                )
            })
            .collect();
        result.sort_by_key(|r| r.0);
        result
    }
    pub fn local_id(&self) -> Uuid {
        self.registry.local_identity().installation_id
    }
    pub fn track(&mut self, id: Uuid) -> io::Result<()> {
        if self.registry.get(id).is_none_or(|r| r.is_revoked()) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Peer not enrolled",
            ));
        }
        if self.peers.len() >= 30 && !self.peers.contains_key(&id) {
            return Err(io::Error::other("Classroom capacity exceeded"));
        }
        self.peers.entry(id).or_insert_with(|| Peer {
            session: None,
            status: ConnectionStatus::Offline,
            next: Instant::now(),
            failures: 0,
        });
        Ok(())
    }
    pub fn status(&self, id: Uuid) -> Option<ConnectionStatus> {
        self.peers.get(&id).map(|p| p.status)
    }
    pub fn untrack(&mut self, id: Uuid) {
        self.peers.remove(&id);
    }
    /// Persist first when constructed with a persistent owner.
    pub fn revoke(&mut self, id: Uuid) -> io::Result<()> {
        #[cfg(windows)]
        if let Some(owner) = self.persistent.as_mut() {
            owner.revoke(id)?;
        }
        self.registry.revoke(id)?;
        if let Some(peer) = self.peers.get_mut(&id) {
            peer.session = None;
            peer.status = ConnectionStatus::Revoked;
        }
        Ok(())
    }
    /// Process at most one due peer per call. Supply fresh discovery results.
    pub fn tick(&mut self, discovered: &[DiscoveredDevice]) -> Option<Uuid> {
        let now = Instant::now();
        let id = *self
            .peers
            .iter()
            .filter(|(_, p)| p.status != ConnectionStatus::Revoked && p.next <= now)
            .min_by_key(|(_, p)| p.next)?
            .0;
        let peer = self.peers.get_mut(&id)?;
        let result = if let Some(session) = peer.session.as_mut() {
            session.ping(&self.registry).map(|_| ())
        } else {
            reconnect_enrolled(&self.credentials, &self.registry, id, discovered).and_then(
                |mut session| {
                    session.ping(&self.registry)?;
                    peer.session = Some(session);
                    Ok(())
                },
            )
        };
        if result.is_ok() {
            peer.status = ConnectionStatus::Online;
            peer.failures = 0;
            peer.next = Instant::now() + Duration::from_secs(1);
        } else {
            peer.session = None;
            peer.status = ConnectionStatus::Offline;
            peer.next = Instant::now() + retry_delay(peer.failures);
            peer.failures = peer.failures.saturating_add(1);
        }
        Some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CertificateAuthority, EnrolledListener};
    use edunex_protocol::DeviceIdentity;
    fn identity(role: DeviceRole) -> DeviceIdentity {
        DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: "Lab".into(),
            role,
        }
    }
    #[test]
    fn classroom_capacity_and_snapshot() {
        let local = identity(DeviceRole::Teacher);
        let ca = CertificateAuthority::generate().unwrap();
        let mut registry = TrustRegistry::new(local.clone()).unwrap();
        for i in 0..30u8 {
            registry
                .enroll(identity(DeviceRole::Student), vec![i])
                .unwrap();
        }
        let mut manager = SessionManager::new(ca.issue(&local).unwrap(), registry).unwrap();
        manager.track_all().unwrap();
        assert_eq!(manager.snapshot().len(), 30);
        assert!(
            manager
                .snapshot()
                .iter()
                .all(|(_, status)| *status == ConnectionStatus::Offline)
        );
    }
    #[cfg(windows)]
    #[test]
    fn manager_revocation_survives_reopening() {
        let local = identity(DeviceRole::Teacher);
        let peer = identity(DeviceRole::Student);
        let id = peer.installation_id;
        let ca = CertificateAuthority::generate().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let mut owner = crate::PersistentTrust::create(dir.path(), local.clone()).unwrap();
        owner.enroll(peer, vec![1]).unwrap();
        let mut manager =
            SessionManager::from_persistent(ca.issue(&local).unwrap(), owner).unwrap();
        manager.track_all().unwrap();
        manager.revoke(id).unwrap();
        assert_eq!(manager.status(id), Some(ConnectionStatus::Revoked));
        drop(manager);
        assert!(
            crate::PersistentTrust::open(dir.path(), &local)
                .unwrap()
                .get(id)
                .unwrap()
                .is_revoked()
        );
    }
    #[test]
    fn unknown_peer_is_not_tracked() {
        let local = identity(DeviceRole::Teacher);
        let ca = CertificateAuthority::generate().unwrap();
        let mut manager = SessionManager::new(
            ca.issue(&local).unwrap(),
            TrustRegistry::new(local).unwrap(),
        )
        .unwrap();
        assert!(manager.track(Uuid::new_v4()).is_err());
        assert!(manager.tick(&[]).is_none());
    }
    #[test]
    fn heartbeat_and_revocation() {
        let local = identity(DeviceRole::Teacher);
        let remote = identity(DeviceRole::Student);
        let id = remote.installation_id;
        let ca = CertificateAuthority::generate().unwrap();
        let tc = ca.issue(&local).unwrap();
        let sc = ca.issue(&remote).unwrap();
        let mut tr = TrustRegistry::new(local.clone()).unwrap();
        let mut sr = TrustRegistry::new(remote.clone()).unwrap();
        tr.enroll(remote.clone(), sc.certificate().to_vec())
            .unwrap();
        sr.enroll(local, tc.certificate().to_vec()).unwrap();
        let listener = EnrolledListener::bind("127.0.0.1:0".parse().unwrap(), &sc, &sr).unwrap();
        let address = listener.local_address().unwrap();
        let worker = std::thread::spawn(move || {
            listener.accept(&sr).unwrap().respond_to_ping(&sr).unwrap();
        });
        let mut manager = SessionManager::new(tc, tr).unwrap();
        manager.track(id).unwrap();
        assert_eq!(
            manager.tick(&[DiscoveredDevice {
                identity: remote,
                addresses: vec![address],
                service_name: "lab".into()
            }]),
            Some(id)
        );
        assert_eq!(manager.status(id), Some(ConnectionStatus::Online));
        worker.join().unwrap();
        manager.revoke(id).unwrap();
        assert_eq!(manager.status(id), Some(ConnectionStatus::Revoked));
        assert!(manager.tick(&[]).is_none());
    }
}

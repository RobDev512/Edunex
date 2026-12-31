use crate::{TrustRegistry, TrustStore, TrustedDevice};
use edunex_protocol::DeviceIdentity;
use std::{io, path::Path};
use uuid::Uuid;

/// Development-only registry owner. Updates are persisted before publication.
pub struct PersistentTrust {
    store: TrustStore,
    registry: TrustRegistry,
}

impl PersistentTrust {
    pub fn create(directory: impl AsRef<Path>, local: DeviceIdentity) -> io::Result<Self> {
        let store = TrustStore::new(directory);
        let registry = TrustRegistry::new(local)?;
        store.create(&registry.to_bytes()?)?;
        Ok(Self { store, registry })
    }

    pub fn open(directory: impl AsRef<Path>, local: &DeviceIdentity) -> io::Result<Self> {
        let store = TrustStore::new(directory);
        let bytes = store
            .load()?
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Trust registry missing"))?;
        let registry = TrustRegistry::from_bytes(&bytes, local)?;
        Ok(Self { store, registry })
    }

    pub fn registry(&self) -> &TrustRegistry {
        &self.registry
    }

    pub fn get(&self, id: Uuid) -> Option<&TrustedDevice> {
        self.registry.get(id)
    }

    fn update(
        &mut self,
        change: impl FnOnce(&mut TrustRegistry) -> io::Result<()>,
    ) -> io::Result<()> {
        let previous = self.registry.to_bytes()?;
        let mut candidate = TrustRegistry::from_bytes(&previous, self.registry.local_identity())?;
        change(&mut candidate)?;
        let disk = self
            .store
            .load()?
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Trust registry missing"))?;
        let current = TrustRegistry::from_bytes(&disk, self.registry.local_identity())?;
        if current.to_bytes()? != previous {
            return Err(io::Error::other("Trust registry changed on disk"));
        }
        self.store.replace(&candidate.to_bytes()?)?;
        self.registry = candidate;
        Ok(())
    }

    /// Requires an independently authorized enrollment decision by the caller.
    pub fn enroll(&mut self, identity: DeviceIdentity, certificate: Vec<u8>) -> io::Result<()> {
        self.update(|registry| registry.enroll(identity, certificate))
    }

    pub fn revoke(&mut self, id: Uuid) -> io::Result<()> {
        self.update(|registry| registry.revoke(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use edunex_protocol::DeviceRole;
    fn identity(role: DeviceRole) -> DeviceIdentity {
        DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: "Test PC".into(),
            role,
        }
    }
    #[test]
    fn enrollment_and_revocation_survive_reopening() {
        let dir = tempfile::tempdir().unwrap();
        let local = identity(DeviceRole::Teacher);
        let peer = identity(DeviceRole::Student);
        let id = peer.installation_id;
        let mut owner = PersistentTrust::create(dir.path(), local.clone()).unwrap();
        owner.enroll(peer, vec![1, 2, 3]).unwrap();
        drop(owner);
        let mut owner = PersistentTrust::open(dir.path(), &local).unwrap();
        assert!(!owner.get(id).unwrap().is_revoked());
        owner.revoke(id).unwrap();
        drop(owner);
        let owner = PersistentTrust::open(dir.path(), &local).unwrap();
        assert!(owner.get(id).unwrap().is_revoked());
        assert!(
            owner
                .registry()
                .authorize(id, DeviceRole::Student, &[1, 2, 3])
                .is_err()
        );
    }
    #[test]
    fn missing_registry_is_not_created_by_open() {
        let dir = tempfile::tempdir().unwrap();
        assert!(PersistentTrust::open(dir.path(), &identity(DeviceRole::Teacher)).is_err());
        assert!(!TrustStore::new(dir.path()).path().exists());
    }
    #[test]
    fn foreign_identity_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        PersistentTrust::create(dir.path(), identity(DeviceRole::Teacher)).unwrap();
        assert!(PersistentTrust::open(dir.path(), &identity(DeviceRole::Teacher)).is_err());
    }
    #[test]
    fn failed_write_does_not_publish_enrollment() {
        let dir = tempfile::tempdir().unwrap();
        let mut owner = PersistentTrust::create(dir.path(), identity(DeviceRole::Teacher)).unwrap();
        std::fs::remove_file(TrustStore::new(dir.path()).path()).unwrap();
        let peer = identity(DeviceRole::Student);
        let id = peer.installation_id;
        assert!(owner.enroll(peer, vec![1]).is_err());
        assert!(owner.get(id).is_none());
    }
    #[test]
    fn stale_owner_cannot_overwrite_sequential_update() {
        let dir = tempfile::tempdir().unwrap();
        let local = identity(DeviceRole::Teacher);
        let mut first = PersistentTrust::create(dir.path(), local.clone()).unwrap();
        let mut second = PersistentTrust::open(dir.path(), &local).unwrap();
        first
            .enroll(identity(DeviceRole::Student), vec![1])
            .unwrap();
        assert!(
            second
                .enroll(identity(DeviceRole::Student), vec![2])
                .is_err()
        );
    }
    #[test]
    fn invalid_enrollment_preserves_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let local = identity(DeviceRole::Teacher);
        let mut owner = PersistentTrust::create(dir.path(), local.clone()).unwrap();
        assert!(
            owner
                .enroll(identity(DeviceRole::Teacher), vec![1])
                .is_err()
        );
        assert!(
            PersistentTrust::open(dir.path(), &local)
                .unwrap()
                .registry()
                .is_empty()
        );
    }
}

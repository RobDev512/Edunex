use edunex_protocol::{DeviceIdentity, DeviceRole, Envelope, Message};

use serde::{Deserialize, Serialize};

use std::{collections::HashMap, io};

use uuid::Uuid;

use crate::secure_transport::SecureTransport;

pub const TRUST_SCHEMA_VERSION: u32 = 1;
pub const MAX_TRUSTED_DEVICES: usize = 256;
pub const MAX_CERTIFICATE_BYTES: usize = 16 * 1024;
pub const MAX_TRUST_STORE_BYTES: usize = 24 * 1024 * 1024;

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn denied(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrustedDevice {
    identity: DeviceIdentity,
    certificate: Vec<u8>,
    revoked: bool,
}

impl TrustedDevice {
    pub fn identity(&self) -> &DeviceIdentity {
        &self.identity
    }

    pub fn certificate(&self) -> &[u8] {
        &self.certificate
    }

    pub fn is_revoked(&self) -> bool {
        self.revoked
    }

    fn is_valid(&self) -> bool {
        self.identity.is_valid()
            && !self.certificate.is_empty()
            && self.certificate.len() <= MAX_CERTIFICATE_BYTES
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TrustSnapshot {
    version: u32,
    local_identity: DeviceIdentity,
    devices: Vec<TrustedDevice>,
}

/// Device authorization registry.
///
/// Enrollment must only be invoked by a trusted administrative
/// or explicitly authorized pairing workflow.
///
/// Discovery information alone must never create trust.
pub struct TrustRegistry {
    local_identity: DeviceIdentity,
    devices: HashMap<Uuid, TrustedDevice>,
}

impl TrustRegistry {
    pub fn new(local_identity: DeviceIdentity) -> io::Result<Self> {
        if !local_identity.is_valid() {
            return Err(invalid_data("Invalid local identity"));
        }

        Ok(Self {
            local_identity,
            devices: HashMap::new(),
        })
    }

    pub fn local_identity(&self) -> &DeviceIdentity {
        &self.local_identity
    }

    pub fn len(&self) -> usize {
        self.devices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.devices.is_empty()
    }

    fn validate_record(&self, record: &TrustedDevice) -> io::Result<()> {
        if !record.is_valid() {
            return Err(invalid_data("Invalid trust record"));
        }

        if record.identity.installation_id == self.local_identity.installation_id {
            return Err(denied("Cannot enroll local installation"));
        }

        if record.identity.role == self.local_identity.role {
            return Err(denied("Incompatible device role"));
        }

        if self.devices.contains_key(&record.identity.installation_id) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "Installation already registered",
            ));
        }

        if self
            .devices
            .values()
            .any(|existing| existing.certificate == record.certificate)
        {
            return Err(denied("Certificate already registered"));
        }

        if self.devices.len() >= MAX_TRUSTED_DEVICES {
            return Err(denied("Trust registry capacity exceeded"));
        }

        Ok(())
    }

    /// Registers a certificate obtained through a trusted
    /// enrollment process, never directly from discovery.
    pub fn enroll(&mut self, identity: DeviceIdentity, certificate: Vec<u8>) -> io::Result<()> {
        let record = TrustedDevice {
            identity,
            certificate,
            revoked: false,
        };

        self.validate_record(&record)?;

        self.devices.insert(record.identity.installation_id, record);

        Ok(())
    }

    pub fn devices(&self) -> impl Iterator<Item = &TrustedDevice> {
        self.devices.values()
    }

    pub fn get(&self, installation_id: Uuid) -> Option<&TrustedDevice> {
        self.devices.get(&installation_id)
    }

    pub fn revoke(&mut self, installation_id: Uuid) -> io::Result<()> {
        let record = self
            .devices
            .get_mut(&installation_id)
            .ok_or_else(|| denied("Unknown installation"))?;

        record.revoked = true;

        Ok(())
    }

    pub fn authorize(
        &self,
        installation_id: Uuid,
        role: DeviceRole,
        certificate: &[u8],
    ) -> io::Result<&TrustedDevice> {
        let record = self
            .devices
            .get(&installation_id)
            .ok_or_else(|| denied("Unknown installation"))?;

        if record.revoked {
            return Err(denied("Installation has been revoked"));
        }

        if record.identity.role != role {
            return Err(denied("Unexpected installation role"));
        }

        if record.certificate.as_slice() != certificate {
            return Err(denied("Unexpected installation certificate"));
        }

        Ok(record)
    }

    pub fn authorize_peer(&self, transport: SecureTransport) -> io::Result<AuthorizedTransport> {
        let id = self
            .devices
            .values()
            .find(|record| record.certificate() == transport.peer_certificate())
            .map(|record| record.identity.installation_id)
            .ok_or_else(|| denied("Unknown peer certificate"))?;
        self.authorize_transport(transport, id)
    }

    pub fn authorize_transport(
        &self,
        transport: SecureTransport,
        installation_id: Uuid,
    ) -> io::Result<AuthorizedTransport> {
        let mut transport = transport;

        let record = self
            .devices
            .get(&installation_id)
            .ok_or_else(|| denied("Unknown installation"))?;

        self.authorize(
            installation_id,
            record.identity.role,
            transport.peer_certificate(),
        )?;

        let remote = transport.exchange_verified_identity(
            &self.local_identity,
            &record.identity,
            record.certificate(),
        )?;

        transport.send(&Envelope::new(Message::SessionAccepted))?;
        if transport.receive()?.message != Message::SessionAccepted {
            transport.invalidate();
            return Err(denied("Peer did not accept session"));
        }
        Ok(AuthorizedTransport {
            transport,
            remote,
            local: self.local_identity.clone(),
        })
    }

    /// Serializes public certificates and authorization records.
    /// The resulting bytes must be stored in protected storage.
    pub fn to_bytes(&self) -> io::Result<Vec<u8>> {
        let mut devices: Vec<_> = self.devices.values().cloned().collect();

        devices.sort_by_key(|device| device.identity.installation_id);

        let snapshot = TrustSnapshot {
            version: TRUST_SCHEMA_VERSION,
            local_identity: self.local_identity.clone(),
            devices,
        };

        let bytes = serde_json::to_vec(&snapshot).map_err(io::Error::other)?;

        if bytes.len() > MAX_TRUST_STORE_BYTES {
            return Err(invalid_data("Trust registry too large"));
        }

        Ok(bytes)
    }

    /// Restores a registry from trusted storage.
    /// Untrusted JSON must not be treated as authorization.
    pub fn from_bytes(bytes: &[u8], expected_local: &DeviceIdentity) -> io::Result<Self> {
        if bytes.len() > MAX_TRUST_STORE_BYTES {
            return Err(invalid_data("Trust registry too large"));
        }

        let snapshot: TrustSnapshot =
            serde_json::from_slice(bytes).map_err(|_| invalid_data("Malformed trust registry"))?;

        if snapshot.version != TRUST_SCHEMA_VERSION {
            return Err(invalid_data("Unsupported trust schema"));
        }

        if snapshot.local_identity.installation_id != expected_local.installation_id
            || snapshot.local_identity.role != expected_local.role
            || !snapshot.local_identity.is_valid()
        {
            return Err(denied("Trust registry identity mismatch"));
        }

        if snapshot.devices.len() > MAX_TRUSTED_DEVICES {
            return Err(invalid_data("Too many trust records"));
        }

        let mut registry = Self::new(expected_local.clone())?;

        for record in snapshot.devices {
            registry.validate_record(&record)?;

            registry
                .devices
                .insert(record.identity.installation_id, record);
        }

        Ok(registry)
    }
}

/// A transport whose certificate, installation identity
/// and role have been checked against an enrollment record.
///
/// Authorization is checked again before each exposed operation.
pub struct AuthorizedTransport {
    transport: SecureTransport,
    remote: DeviceIdentity,
    local: DeviceIdentity,
}

impl AuthorizedTransport {
    pub fn remote_identity(&self) -> &DeviceIdentity {
        &self.remote
    }

    fn ensure_authorized(&mut self, registry: &TrustRegistry) -> io::Result<()> {
        let result = if registry.local_identity().installation_id != self.local.installation_id
            || registry.local_identity().role != self.local.role
        {
            Err(denied("Session registry identity mismatch"))
        } else {
            registry
                .authorize(
                    self.remote.installation_id,
                    self.remote.role,
                    self.transport.peer_certificate(),
                )
                .map(|_| ())
        };
        if result.is_err() {
            self.transport.invalidate();
        }
        result
    }

    pub fn ping(&mut self, registry: &TrustRegistry) -> io::Result<std::time::Duration> {
        self.ensure_authorized(registry)?;
        self.transport.ping()
    }

    pub fn respond_to_ping(&mut self, registry: &TrustRegistry) -> io::Result<()> {
        self.ensure_authorized(registry)?;

        let message = self.transport.receive()?;

        self.ensure_authorized(registry)?;

        self.transport.respond_to_ping(message)
    }

    pub fn disconnect(mut self) -> io::Result<()> {
        self.transport.disconnect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(role: DeviceRole) -> DeviceIdentity {
        DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: "Test device".to_string(),
            role,
        }
    }

    fn registry() -> TrustRegistry {
        TrustRegistry::new(identity(DeviceRole::Teacher)).unwrap()
    }

    fn student() -> DeviceIdentity {
        identity(DeviceRole::Student)
    }

    fn certificate() -> Vec<u8> {
        vec![1, 2, 3, 4]
    }

    #[test]
    fn new_registry_is_empty() {
        assert!(registry().is_empty());
    }

    #[test]
    fn invalid_local_identity_is_rejected() {
        let mut local = identity(DeviceRole::Teacher);
        local.installation_id = Uuid::nil();

        assert!(TrustRegistry::new(local).is_err());
    }

    #[test]
    fn enrolled_device_is_authorized() {
        let mut registry = registry();
        let student = student();

        registry.enroll(student.clone(), certificate()).unwrap();

        let record = registry
            .authorize(student.installation_id, student.role, &certificate())
            .unwrap();

        assert_eq!(record.identity(), &student);
        assert!(!record.is_revoked());
    }

    #[test]
    fn unknown_device_is_rejected() {
        assert!(
            registry()
                .authorize(Uuid::new_v4(), DeviceRole::Student, &certificate(),)
                .is_err()
        );
    }

    #[test]
    fn incorrect_certificate_is_rejected() {
        let mut registry = registry();
        let student = student();

        registry.enroll(student.clone(), certificate()).unwrap();

        assert!(
            registry
                .authorize(student.installation_id, student.role, &[9, 9],)
                .is_err()
        );
    }

    #[test]
    fn incorrect_role_is_rejected() {
        let mut registry = registry();
        let student = student();

        registry.enroll(student.clone(), certificate()).unwrap();

        assert!(
            registry
                .authorize(student.installation_id, DeviceRole::Teacher, &certificate(),)
                .is_err()
        );
    }

    #[test]
    fn duplicate_identity_is_rejected() {
        let mut registry = registry();
        let student = student();

        registry.enroll(student.clone(), certificate()).unwrap();

        assert!(registry.enroll(student, vec![9]).is_err());
    }

    #[test]
    fn reused_certificate_is_rejected() {
        let mut registry = registry();

        registry.enroll(student(), certificate()).unwrap();

        assert!(registry.enroll(student(), certificate(),).is_err());
    }

    #[test]
    fn local_identity_cannot_be_enrolled() {
        let mut registry = registry();

        assert!(
            registry
                .enroll(registry.local_identity().clone(), certificate(),)
                .is_err()
        );
    }

    #[test]
    fn same_role_is_rejected() {
        let mut registry = registry();

        assert!(
            registry
                .enroll(identity(DeviceRole::Teacher), certificate(),)
                .is_err()
        );
    }

    #[test]
    fn student_can_enroll_teacher() {
        let mut registry = TrustRegistry::new(student()).unwrap();

        registry
            .enroll(identity(DeviceRole::Teacher), certificate())
            .unwrap();

        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn empty_certificate_is_rejected() {
        assert!(registry().enroll(student(), Vec::new(),).is_err());
    }

    #[test]
    fn oversized_certificate_is_rejected() {
        assert!(
            registry()
                .enroll(student(), vec![0; MAX_CERTIFICATE_BYTES + 1],)
                .is_err()
        );
    }

    #[test]
    fn revoked_device_is_rejected() {
        let mut registry = registry();
        let student = student();

        registry.enroll(student.clone(), certificate()).unwrap();

        registry.revoke(student.installation_id).unwrap();

        assert!(
            registry
                .authorize(student.installation_id, student.role, &certificate(),)
                .is_err()
        );
    }

    #[test]
    fn unknown_revocation_is_rejected() {
        assert!(registry().revoke(Uuid::new_v4()).is_err());
    }

    #[test]
    fn revoked_device_cannot_be_silently_reenrolled() {
        let mut registry = registry();
        let student = student();

        registry.enroll(student.clone(), certificate()).unwrap();

        registry.revoke(student.installation_id).unwrap();

        assert!(registry.enroll(student, certificate(),).is_err());
    }

    #[test]
    fn registry_round_trip_preserves_trust() {
        let mut registry = registry();
        let student = student();

        registry.enroll(student.clone(), certificate()).unwrap();

        let bytes = registry.to_bytes().unwrap();

        let restored = TrustRegistry::from_bytes(&bytes, registry.local_identity()).unwrap();

        assert!(
            restored
                .authorize(student.installation_id, student.role, &certificate(),)
                .is_ok()
        );
    }

    #[test]
    fn registry_round_trip_preserves_revocation() {
        let mut registry = registry();
        let student = student();

        registry.enroll(student.clone(), certificate()).unwrap();

        registry.revoke(student.installation_id).unwrap();

        let restored =
            TrustRegistry::from_bytes(&registry.to_bytes().unwrap(), registry.local_identity())
                .unwrap();

        assert!(restored.get(student.installation_id).unwrap().is_revoked());
    }

    #[test]
    fn foreign_registry_is_rejected() {
        let registry = registry();

        assert!(
            TrustRegistry::from_bytes(
                &registry.to_bytes().unwrap(),
                &identity(DeviceRole::Teacher),
            )
            .is_err()
        );
    }

    #[test]
    fn malformed_registry_is_rejected() {
        assert!(TrustRegistry::from_bytes(b"invalid", registry().local_identity(),).is_err());
    }

    #[test]
    fn unsupported_schema_is_rejected() {
        let registry = registry();

        let mut snapshot: serde_json::Value =
            serde_json::from_slice(&registry.to_bytes().unwrap()).unwrap();

        snapshot["version"] = serde_json::json!(TRUST_SCHEMA_VERSION + 1);

        assert!(
            TrustRegistry::from_bytes(
                &serde_json::to_vec(&snapshot).unwrap(),
                registry.local_identity(),
            )
            .is_err()
        );
    }

    #[test]
    fn duplicate_serialized_records_are_rejected() {
        let mut registry = registry();

        registry.enroll(student(), certificate()).unwrap();

        let mut snapshot: serde_json::Value =
            serde_json::from_slice(&registry.to_bytes().unwrap()).unwrap();

        let devices = snapshot["devices"].as_array_mut().unwrap();

        devices.push(devices[0].clone());

        assert!(
            TrustRegistry::from_bytes(
                &serde_json::to_vec(&snapshot).unwrap(),
                registry.local_identity(),
            )
            .is_err()
        );
    }

    #[test]
    fn registry_capacity_is_enforced() {
        let mut registry = registry();

        for index in 0..MAX_TRUSTED_DEVICES {
            registry
                .enroll(student(), index.to_le_bytes().to_vec())
                .unwrap();
        }

        assert_eq!(registry.len(), MAX_TRUSTED_DEVICES,);

        assert!(registry.enroll(student(), vec![255],).is_err());
    }

    #[test]
    fn serialization_is_deterministic() {
        let mut registry = registry();

        registry.enroll(student(), vec![1]).unwrap();

        registry.enroll(student(), vec![2]).unwrap();

        assert_eq!(registry.to_bytes().unwrap(), registry.to_bytes().unwrap(),);
    }
}

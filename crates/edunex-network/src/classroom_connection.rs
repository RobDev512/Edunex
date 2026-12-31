//! Authorized connection facade for pre-enrolled laboratory devices.
use crate::{
    AuthorizedTransport, DeviceCredentials, DiscoveredDevice, SecureListener, SecureTransport,
    TrustRegistry, installation_server_name,
};
use std::{io, net::SocketAddr, time::Duration};
use uuid::Uuid;

fn denied() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "Installation not authorized",
    )
}

fn check_local(credentials: &DeviceCredentials, registry: &TrustRegistry) -> io::Result<()> {
    let local = registry.local_identity();
    if credentials.identity().installation_id != local.installation_id
        || credentials.identity().role != local.role
    {
        return Err(denied());
    }
    Ok(())
}

/// Discovery only supplies candidate addresses, never authorization.
pub fn trusted_addresses(
    registry: &TrustRegistry,
    id: Uuid,
    discovered: &[DiscoveredDevice],
) -> Vec<SocketAddr> {
    let Some(record) = registry.get(id) else {
        return Vec::new();
    };
    if record.is_revoked() {
        return Vec::new();
    }
    let mut addresses = Vec::new();
    for device in discovered
        .iter()
        .filter(|d| d.identity.installation_id == id && d.identity.role == record.identity().role)
    {
        for &address in &device.addresses {
            if address.is_ipv4()
                && !address.ip().is_unspecified()
                && !address.ip().is_multicast()
                && address.port() != 0
                && !addresses.contains(&address)
            {
                addresses.push(address);
                if addresses.len() == 8 {
                    return addresses;
                }
            }
        }
    }
    addresses
}

pub fn connect_enrolled(
    credentials: &DeviceCredentials,
    registry: &TrustRegistry,
    id: Uuid,
    address: SocketAddr,
) -> io::Result<AuthorizedTransport> {
    check_local(credentials, registry)?;
    let record = registry
        .get(id)
        .filter(|r| !r.is_revoked())
        .ok_or_else(denied)?;
    let transport = SecureTransport::connect(
        address,
        installation_server_name(record.identity())?,
        credentials.client_config()?,
    )?;
    registry.authorize_transport(transport, id)
}

/// One bounded retry cycle. The caller supplies fresh discovery results each cycle.
pub fn reconnect_enrolled(
    credentials: &DeviceCredentials,
    registry: &TrustRegistry,
    id: Uuid,
    discovered: &[DiscoveredDevice],
) -> io::Result<AuthorizedTransport> {
    check_local(credentials, registry)?;
    if registry.get(id).is_none_or(|r| r.is_revoked()) {
        return Err(denied());
    }
    let mut last = io::Error::new(io::ErrorKind::NotFound, "No discovered address");
    for address in trusted_addresses(registry, id, discovered)
        .into_iter()
        .take(3)
    {
        match connect_enrolled(credentials, registry, id, address) {
            Ok(session) => return Ok(session),
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => return Err(error),
            Err(error) => last = error,
        }
    }
    Err(last)
}

pub struct EnrolledListener {
    listener: SecureListener,
    local: edunex_protocol::DeviceIdentity,
}
impl EnrolledListener {
    /// Explicit laboratory interface; never binds all interfaces.
    pub fn bind(
        address: SocketAddr,
        credentials: &DeviceCredentials,
        registry: &TrustRegistry,
    ) -> io::Result<Self> {
        check_local(credentials, registry)?;
        Ok(Self {
            listener: SecureListener::bind_lan(address, credentials.server_config()?)?,
            local: credentials.identity().clone(),
        })
    }
    pub fn local_address(&self) -> io::Result<SocketAddr> {
        self.listener.local_address()
    }
    pub fn accept(&self, registry: &TrustRegistry) -> io::Result<AuthorizedTransport> {
        if registry.local_identity().installation_id != self.local.installation_id
            || registry.local_identity().role != self.local.role
        {
            return Err(denied());
        }
        registry.authorize_peer(self.listener.accept()?)
    }
}

/// Exponential retry delay, capped at 30 seconds.
pub fn retry_delay(failures: u32) -> Duration {
    Duration::from_secs((1u64 << failures.min(5)).min(30))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CertificateAuthority;
    use edunex_protocol::{DeviceIdentity, DeviceRole};
    fn identity(role: DeviceRole) -> DeviceIdentity {
        DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: "Lab".into(),
            role,
        }
    }
    #[test]
    fn retry_is_capped() {
        assert_eq!(retry_delay(0).as_secs(), 1);
        assert_eq!(retry_delay(100).as_secs(), 30);
    }
    #[test]
    fn discovery_never_enrolls() {
        let teacher = identity(DeviceRole::Teacher);
        let student = identity(DeviceRole::Student);
        let mut registry = TrustRegistry::new(teacher).unwrap();
        let id = student.installation_id;
        let candidates = vec![DiscoveredDevice {
            identity: student.clone(),
            addresses: vec!["127.0.0.1:1234".parse().unwrap()],
            service_name: "lab".into(),
        }];
        assert!(trusted_addresses(&registry, id, &candidates).is_empty());
        registry.enroll(student, vec![1]).unwrap();
        assert_eq!(trusted_addresses(&registry, id, &candidates).len(), 1);
        registry.revoke(id).unwrap();
        assert!(trusted_addresses(&registry, id, &candidates).is_empty());
    }
    #[test]
    fn enrolled_connection_and_reconnection() {
        let teacher = identity(DeviceRole::Teacher);
        let student = identity(DeviceRole::Student);
        let ca = CertificateAuthority::generate().unwrap();
        let tc = ca.issue(&teacher).unwrap();
        let sc = ca.issue(&student).unwrap();
        let mut tr = TrustRegistry::new(teacher.clone()).unwrap();
        let mut sr = TrustRegistry::new(student.clone()).unwrap();
        tr.enroll(student.clone(), sc.certificate().to_vec())
            .unwrap();
        sr.enroll(teacher, tc.certificate().to_vec()).unwrap();
        let listener = EnrolledListener::bind("127.0.0.1:0".parse().unwrap(), &sc, &sr).unwrap();
        let address = listener.local_address().unwrap();
        let worker = std::thread::spawn(move || {
            for _ in 0..2 {
                let mut session = listener.accept(&sr).unwrap();
                session.respond_to_ping(&sr).unwrap();
            }
        });
        let mut session = connect_enrolled(&tc, &tr, student.installation_id, address).unwrap();
        session.ping(&tr).unwrap();
        drop(session);
        let id = student.installation_id;
        let mut session = reconnect_enrolled(
            &tc,
            &tr,
            id,
            &[DiscoveredDevice {
                identity: student,
                addresses: vec![address],
                service_name: "lab".into(),
            }],
        )
        .unwrap();
        session.ping(&tr).unwrap();
        worker.join().unwrap();
        tr.revoke(id).unwrap();
        assert!(connect_enrolled(&tc, &tr, id, address).is_err());
    }
    #[test]
    fn wrong_local_credentials_are_rejected() {
        let ca = CertificateAuthority::generate().unwrap();
        let credentials = ca.issue(&identity(DeviceRole::Teacher)).unwrap();
        let registry = TrustRegistry::new(identity(DeviceRole::Teacher)).unwrap();
        assert!(
            EnrolledListener::bind("127.0.0.1:0".parse().unwrap(), &credentials, &registry)
                .is_err()
        );
    }
}

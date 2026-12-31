use edunex_protocol::DeviceIdentity;

use rcgen::{
    BasicConstraints, Certificate, CertificateParams, DistinguishedName, DnType,
    ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair, KeyUsagePurpose,
};

use rustls::{
    ClientConfig, ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName},
};

use std::{io, sync::Arc};

use zeroize::Zeroizing;

use crate::secure_transport::{build_client_config, build_server_config};

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub fn installation_hostname(identity: &DeviceIdentity) -> io::Result<String> {
    if !identity.is_valid() {
        return Err(invalid_data("Invalid installation identity"));
    }

    Ok(format!(
        "edunex-{}.local",
        identity.installation_id.simple(),
    ))
}

pub fn installation_server_name(identity: &DeviceIdentity) -> io::Result<ServerName<'static>> {
    ServerName::try_from(installation_hostname(identity)?).map_err(io::Error::other)
}

fn distinguished_name(common_name: &str) -> DistinguishedName {
    let mut name = DistinguishedName::new();

    name.push(DnType::OrganizationName, "Edunex");

    name.push(DnType::CommonName, common_name);

    name
}

/// Laboratory certificate authority.
///
/// Its signing key must never be distributed to student
/// installations or exposed to the frontend.
pub struct CertificateAuthority {
    certificate: Certificate,
    issuer: Issuer<'static, KeyPair>,
}

impl CertificateAuthority {
    pub fn generate() -> io::Result<Self> {
        let mut params = CertificateParams::new(Vec::<String>::new()).map_err(io::Error::other)?;

        params.distinguished_name = distinguished_name("Edunex Classroom CA");

        params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));

        params.key_usages = vec![
            KeyUsagePurpose::DigitalSignature,
            KeyUsagePurpose::KeyCertSign,
            KeyUsagePurpose::CrlSign,
        ];

        let key = KeyPair::generate().map_err(io::Error::other)?;

        let certificate = params.self_signed(&key).map_err(io::Error::other)?;

        let issuer = Issuer::new(params, key);

        Ok(Self {
            certificate,
            issuer,
        })
    }

    pub fn certificate(&self) -> CertificateDer<'static> {
        self.certificate.der().clone()
    }

    /// Laboratory issuance only.
    ///
    /// Production issuance must require an authorized
    /// enrollment workflow and proof of key possession.
    pub fn issue(&self, identity: &DeviceIdentity) -> io::Result<DeviceCredentials> {
        let hostname = installation_hostname(identity)?;

        let mut params =
            CertificateParams::new(vec![hostname.clone()]).map_err(io::Error::other)?;

        params.distinguished_name = distinguished_name(&hostname);

        params.is_ca = IsCa::NoCa;

        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];

        params.extended_key_usages = vec![
            ExtendedKeyUsagePurpose::ClientAuth,
            ExtendedKeyUsagePurpose::ServerAuth,
        ];

        let key = KeyPair::generate().map_err(io::Error::other)?;

        let certificate = params
            .signed_by(&key, &self.issuer)
            .map_err(io::Error::other)?;

        Ok(DeviceCredentials {
            identity: identity.clone(),
            authority: self.certificate(),
            certificate: certificate.der().clone(),
            private_key: Zeroizing::new(key.serialize_der()),
        })
    }
}

/// Credentials belonging to one installation.
///
/// Private keys are deliberately excluded from Debug,
/// Clone and serialization implementations.
pub struct DeviceCredentials {
    identity: DeviceIdentity,
    authority: CertificateDer<'static>,
    certificate: CertificateDer<'static>,
    private_key: Zeroizing<Vec<u8>>,
}

impl DeviceCredentials {
    pub fn identity(&self) -> &DeviceIdentity {
        &self.identity
    }

    pub fn authority_certificate(&self) -> CertificateDer<'static> {
        self.authority.clone()
    }

    pub fn certificate(&self) -> &[u8] {
        self.certificate.as_ref()
    }

    fn private_key(&self) -> PrivateKeyDer<'static> {
        PrivatePkcs8KeyDer::from(self.private_key.to_vec()).into()
    }

    pub fn client_config(&self) -> io::Result<Arc<ClientConfig>> {
        build_client_config(
            std::slice::from_ref(&self.authority),
            vec![self.certificate.clone()],
            self.private_key(),
        )
    }

    pub fn server_config(&self) -> io::Result<Arc<ServerConfig>> {
        build_server_config(
            std::slice::from_ref(&self.authority),
            vec![self.certificate.clone()],
            self.private_key(),
        )
    }
}

#[cfg(windows)]
impl DeviceCredentials {
    pub(crate) fn encode_secret(&self) -> io::Result<Zeroizing<Vec<u8>>> {
        use std::io::Write;

        let mut bytes = Zeroizing::new(Vec::new());

        bytes.write_all(b"EDNC")?;
        bytes.write_all(&1u32.to_be_bytes())?;

        let identity = serde_json::to_vec(&self.identity).map_err(io::Error::other)?;

        for field in [
            identity.as_slice(),
            self.authority.as_ref(),
            self.certificate.as_ref(),
            self.private_key.as_slice(),
        ] {
            let length = u32::try_from(field.len()).map_err(io::Error::other)?;

            bytes.write_all(&length.to_be_bytes())?;
            bytes.write_all(field)?;
        }

        Ok(bytes)
    }

    pub(crate) fn decode_secret(bytes: &[u8], expected: &DeviceIdentity) -> io::Result<Self> {
        use std::io::{Cursor, Read};

        fn read_field(
            cursor: &mut Cursor<&[u8]>,
            maximum: usize,
        ) -> io::Result<Zeroizing<Vec<u8>>> {
            let mut header = [0u8; 4];

            cursor.read_exact(&mut header)?;

            let length = u32::from_be_bytes(header) as usize;

            if length == 0 || length > maximum {
                return Err(invalid_data("Invalid credential field size"));
            }

            let mut value = Zeroizing::new(vec![0u8; length]);

            cursor.read_exact(&mut value)?;

            Ok(value)
        }

        if !expected.is_valid() {
            return Err(invalid_data("Invalid expected identity"));
        }

        let mut cursor = Cursor::new(bytes);

        let mut magic = [0u8; 4];
        let mut version = [0u8; 4];

        cursor.read_exact(&mut magic)?;
        cursor.read_exact(&mut version)?;

        if &magic != b"EDNC" || u32::from_be_bytes(version) != 1 {
            return Err(invalid_data("Unsupported credential format"));
        }

        let identity_bytes = read_field(&mut cursor, 4096)?;

        let identity: DeviceIdentity =
            serde_json::from_slice(&identity_bytes).map_err(io::Error::other)?;

        if !identity.is_valid()
            || identity.installation_id != expected.installation_id
            || identity.role != expected.role
        {
            return Err(invalid_data("Credential identity mismatch"));
        }

        let authority = read_field(&mut cursor, 16 * 1024)?;

        let certificate = read_field(&mut cursor, 16 * 1024)?;

        let private_key = read_field(&mut cursor, 16 * 1024)?;

        if cursor.position() != bytes.len() as u64 {
            return Err(invalid_data("Unexpected trailing credential data"));
        }

        let credentials = Self {
            identity: expected.clone(),
            authority: CertificateDer::from(authority.to_vec()),
            certificate: CertificateDer::from(certificate.to_vec()),
            private_key,
        };

        // Validate certificate and key compatibility
        // before returning restored credentials.
        credentials.client_config()?;
        credentials.server_config()?;

        Ok(credentials)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use edunex_protocol::DeviceRole;

    use crate::{SecureListener, SecureTransport, TrustRegistry};

    use std::thread;
    use uuid::Uuid;

    fn identity(role: DeviceRole) -> DeviceIdentity {
        DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: "Edunex test".to_string(),
            role,
        }
    }

    #[test]
    fn hostname_is_derived_from_installation_id() {
        let device = identity(DeviceRole::Student);

        assert_eq!(
            installation_hostname(&device).unwrap(),
            format!("edunex-{}.local", device.installation_id.simple(),),
        );
    }

    #[test]
    fn hostname_survives_device_rename() {
        let mut device = identity(DeviceRole::Student);

        let original = installation_hostname(&device).unwrap();

        device.device_name = "Renamed PC".to_string();

        assert_eq!(installation_hostname(&device).unwrap(), original,);
    }

    #[test]
    fn invalid_identity_is_rejected() {
        let mut device = identity(DeviceRole::Student);

        device.installation_id = Uuid::nil();

        assert!(installation_hostname(&device).is_err());
    }

    #[test]
    fn authorities_are_independent() {
        let first = CertificateAuthority::generate().unwrap();

        let second = CertificateAuthority::generate().unwrap();

        assert_ne!(first.certificate(), second.certificate(),);
    }

    #[test]
    fn issued_credentials_preserve_identity() {
        let authority = CertificateAuthority::generate().unwrap();

        let device = identity(DeviceRole::Student);

        let credentials = authority.issue(&device).unwrap();

        assert_eq!(credentials.identity(), &device,);

        assert_eq!(credentials.authority_certificate(), authority.certificate(),);

        assert!(!credentials.certificate().is_empty());
    }

    #[test]
    fn different_devices_receive_unique_certificates() {
        let authority = CertificateAuthority::generate().unwrap();

        let first = authority.issue(&identity(DeviceRole::Teacher)).unwrap();

        let second = authority.issue(&identity(DeviceRole::Student)).unwrap();

        assert_ne!(first.certificate(), second.certificate(),);
    }

    #[test]
    fn invalid_identity_cannot_receive_credentials() {
        let authority = CertificateAuthority::generate().unwrap();

        let mut device = identity(DeviceRole::Student);

        device.installation_id = Uuid::nil();

        assert!(authority.issue(&device).is_err());
    }

    #[test]
    fn issued_credentials_support_both_tls_roles() {
        let authority = CertificateAuthority::generate().unwrap();

        let credentials = authority.issue(&identity(DeviceRole::Student)).unwrap();

        assert!(credentials.client_config().is_ok());
        assert!(credentials.server_config().is_ok());
    }

    #[test]
    fn enrolled_devices_establish_authorized_connection() {
        let authority = CertificateAuthority::generate().unwrap();

        let teacher = identity(DeviceRole::Teacher);
        let student = identity(DeviceRole::Student);

        let teacher_credentials = authority.issue(&teacher).unwrap();

        let student_credentials = authority.issue(&student).unwrap();

        let mut teacher_registry = TrustRegistry::new(teacher.clone()).unwrap();

        let mut student_registry = TrustRegistry::new(student.clone()).unwrap();

        teacher_registry
            .enroll(student.clone(), student_credentials.certificate().to_vec())
            .unwrap();

        student_registry
            .enroll(teacher.clone(), teacher_credentials.certificate().to_vec())
            .unwrap();

        // Restore the registries before establishing
        // the connection to exercise serialized trust.
        let teacher_registry =
            TrustRegistry::from_bytes(&teacher_registry.to_bytes().unwrap(), &teacher).unwrap();

        let student_registry =
            TrustRegistry::from_bytes(&student_registry.to_bytes().unwrap(), &student).unwrap();

        let listener = SecureListener::bind(
            "127.0.0.1:0".parse().unwrap(),
            student_credentials.server_config().unwrap(),
        )
        .unwrap();

        let address = listener.local_address().unwrap();

        let teacher_id = teacher.installation_id;
        let student_id = student.installation_id;

        let worker = thread::spawn(move || {
            let transport = listener.accept().unwrap();

            let mut authorized = student_registry
                .authorize_transport(transport, teacher_id)
                .unwrap();

            assert_eq!(authorized.remote_identity().installation_id, teacher_id,);

            authorized.respond_to_ping(&student_registry).unwrap();
        });

        let transport = SecureTransport::connect(
            address,
            installation_server_name(&student).unwrap(),
            teacher_credentials.client_config().unwrap(),
        )
        .unwrap();

        let mut authorized = teacher_registry
            .authorize_transport(transport, student_id)
            .unwrap();

        assert_eq!(authorized.remote_identity().installation_id, student_id,);

        let latency = authorized.ping(&teacher_registry).unwrap();

        println!(
            "Authorized heartbeat: {:.3} ms",
            latency.as_secs_f64() * 1000.0,
        );

        teacher_registry_for_revocation(teacher_registry, authorized, student_id);

        worker.join().unwrap();
    }

    fn teacher_registry_for_revocation(
        mut registry: TrustRegistry,
        mut transport: crate::AuthorizedTransport,
        student_id: Uuid,
    ) {
        registry.revoke(student_id).unwrap();

        let error = transport.ping(&registry).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied,);
    }

    #[test]
    fn valid_tls_certificate_does_not_grant_enrollment() {
        let authority = CertificateAuthority::generate().unwrap();

        let teacher = identity(DeviceRole::Teacher);
        let student = identity(DeviceRole::Student);

        let teacher_credentials = authority.issue(&teacher).unwrap();

        let student_credentials = authority.issue(&student).unwrap();

        let registry = TrustRegistry::new(student.clone()).unwrap();

        let listener = SecureListener::bind(
            "127.0.0.1:0".parse().unwrap(),
            student_credentials.server_config().unwrap(),
        )
        .unwrap();

        let address = listener.local_address().unwrap();
        let teacher_id = teacher.installation_id;

        let worker = thread::spawn(move || {
            let transport = listener.accept().unwrap();

            assert!(
                registry
                    .authorize_transport(transport, teacher_id,)
                    .is_err()
            );
        });

        let transport = SecureTransport::connect(
            address,
            installation_server_name(&student).unwrap(),
            teacher_credentials.client_config().unwrap(),
        )
        .unwrap();

        drop(transport);

        worker.join().unwrap();
    }

    #[test]
    fn certificate_is_bound_to_installation_hostname() {
        let authority = CertificateAuthority::generate().unwrap();

        let teacher = identity(DeviceRole::Teacher);
        let student = identity(DeviceRole::Student);

        let teacher_credentials = authority.issue(&teacher).unwrap();

        let student_credentials = authority.issue(&student).unwrap();

        let listener = SecureListener::bind(
            "127.0.0.1:0".parse().unwrap(),
            student_credentials.server_config().unwrap(),
        )
        .unwrap();

        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            assert!(listener.accept().is_err());
        });

        let result = SecureTransport::connect(
            address,
            installation_server_name(&teacher).unwrap(),
            teacher_credentials.client_config().unwrap(),
        );

        assert!(result.is_err());

        worker.join().unwrap();
    }
}

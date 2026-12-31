use edunex_protocol::DeviceIdentity;

use edunex_security::windows_protection::{MAX_PROTECTED_BYTES, protect_secret, unprotect_secret};

use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use tempfile::NamedTempFile;

use crate::DeviceCredentials;

pub const CREDENTIAL_FILENAME: &str = "credentials.dpapi";

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// User-scoped development credential repository.
///
/// Production callers must provide a directory controlled
/// by the trusted service or installation authority.
pub struct CredentialStore {
    directory: PathBuf,
}

impl CredentialStore {
    pub fn new(directory: impl AsRef<Path>) -> Self {
        Self {
            directory: directory.as_ref().to_path_buf(),
        }
    }

    pub fn path(&self) -> PathBuf {
        self.directory.join(CREDENTIAL_FILENAME)
    }

    fn validate_directory(&self) -> io::Result<()> {
        use std::os::windows::fs::MetadataExt;

        if !self.directory.is_absolute() {
            return Err(invalid_data("Credential directory must be absolute"));
        }

        let metadata = fs::symlink_metadata(&self.directory)?;

        if !metadata.is_dir() || metadata.file_attributes() & 0x400 != 0 {
            return Err(invalid_data("Invalid credential directory"));
        }

        Ok(())
    }

    /// Creates credentials without replacing existing data.
    pub fn create(&self, credentials: &DeviceCredentials) -> io::Result<()> {
        self.validate_directory()?;

        let secret = credentials.encode_secret()?;
        let protected = protect_secret(&secret)?;

        let mut temporary = NamedTempFile::new_in(&self.directory)?;

        temporary.write_all(&protected)?;
        temporary.as_file().sync_all()?;

        temporary
            .persist_noclobber(self.path())
            .map_err(|error| error.error)?;

        Ok(())
    }

    /// Returns None only when the credential file is absent.
    ///
    /// Corrupt or inaccessible credentials are errors,
    /// never an invitation to generate a new identity.
    pub fn load(&self, expected: &DeviceIdentity) -> io::Result<Option<DeviceCredentials>> {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};

        self.validate_directory()?;

        let path = self.path();

        let file = match File::options()
            .read(true)
            .share_mode(1)
            .custom_flags(0x00200000)
            .open(&path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(None);
            }
            Err(error) => return Err(error),
        };

        let metadata = file.metadata()?;

        if !metadata.is_file() || metadata.file_attributes() & 0x400 != 0 {
            return Err(invalid_data("Invalid credential file"));
        }

        if metadata.len() > MAX_PROTECTED_BYTES as u64 {
            return Err(invalid_data("Credential file exceeds size limit"));
        }

        let mut protected = Vec::new();

        file.take(MAX_PROTECTED_BYTES as u64 + 1)
            .read_to_end(&mut protected)?;

        if protected.len() > MAX_PROTECTED_BYTES {
            return Err(invalid_data("Credential file exceeds size limit"));
        }

        let secret = unprotect_secret(&protected)?;

        let credentials = DeviceCredentials::decode_secret(&secret, expected)?;

        Ok(Some(credentials))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use edunex_protocol::DeviceRole;

    use crate::{
        CertificateAuthority, SecureListener, SecureTransport, TrustRegistry,
        installation_server_name,
    };

    use std::thread;
    use uuid::Uuid;

    fn identity(role: DeviceRole) -> DeviceIdentity {
        DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: "Credential test".to_string(),
            role,
        }
    }

    #[test]
    fn missing_credentials_return_none() {
        let directory = tempfile::tempdir().unwrap();
        let store = CredentialStore::new(directory.path());

        assert!(
            store
                .load(&identity(DeviceRole::Student))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn credentials_survive_repository_reopening() {
        let directory = tempfile::tempdir().unwrap();

        let device = identity(DeviceRole::Student);
        let authority = CertificateAuthority::generate().unwrap();

        let credentials = authority.issue(&device).unwrap();

        CredentialStore::new(directory.path())
            .create(&credentials)
            .unwrap();

        let restored = CredentialStore::new(directory.path())
            .load(&device)
            .unwrap()
            .unwrap();

        assert_eq!(restored.identity(), credentials.identity(),);

        assert_eq!(restored.certificate(), credentials.certificate(),);

        assert_eq!(
            restored.authority_certificate(),
            credentials.authority_certificate(),
        );
    }

    #[test]
    fn existing_credentials_cannot_be_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let store = CredentialStore::new(directory.path());

        let device = identity(DeviceRole::Student);
        let authority = CertificateAuthority::generate().unwrap();

        let first = authority.issue(&device).unwrap();
        let second = authority.issue(&device).unwrap();

        store.create(&first).unwrap();

        let before = fs::read(store.path()).unwrap();

        assert!(store.create(&second).is_err());

        assert_eq!(before, fs::read(store.path()).unwrap(),);
    }

    #[test]
    fn different_installation_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = CredentialStore::new(directory.path());

        let authority = CertificateAuthority::generate().unwrap();

        let credentials = authority.issue(&identity(DeviceRole::Student)).unwrap();

        store.create(&credentials).unwrap();

        assert!(store.load(&identity(DeviceRole::Student)).is_err());
    }

    #[test]
    fn different_role_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = CredentialStore::new(directory.path());

        let mut device = identity(DeviceRole::Student);

        let authority = CertificateAuthority::generate().unwrap();

        store.create(&authority.issue(&device).unwrap()).unwrap();

        device.role = DeviceRole::Teacher;

        assert!(store.load(&device).is_err());
    }

    #[test]
    fn device_rename_preserves_credentials() {
        let directory = tempfile::tempdir().unwrap();
        let store = CredentialStore::new(directory.path());

        let mut device = identity(DeviceRole::Student);

        let authority = CertificateAuthority::generate().unwrap();

        let credentials = authority.issue(&device).unwrap();

        store.create(&credentials).unwrap();

        device.device_name = "Renamed PC".to_string();

        let restored = store.load(&device).unwrap().unwrap();

        assert_eq!(restored.identity(), &device);

        assert_eq!(restored.certificate(), credentials.certificate(),);
    }

    #[test]
    fn corrupted_credentials_are_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = CredentialStore::new(directory.path());

        fs::write(store.path(), b"corrupted").unwrap();

        assert!(store.load(&identity(DeviceRole::Student)).is_err());
    }

    #[test]
    fn oversized_credentials_are_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = CredentialStore::new(directory.path());

        fs::write(store.path(), vec![0; MAX_PROTECTED_BYTES + 1]).unwrap();

        assert!(store.load(&identity(DeviceRole::Student)).is_err());
    }

    #[test]
    fn relative_repository_is_rejected() {
        let store = CredentialStore::new("relative");

        assert!(store.load(&identity(DeviceRole::Student)).is_err());
    }

    #[test]
    fn missing_repository_is_rejected() {
        let directory = tempfile::tempdir().unwrap();

        let store = CredentialStore::new(directory.path().join("missing"));

        assert!(store.load(&identity(DeviceRole::Student)).is_err());
    }

    #[test]
    fn stored_credentials_are_not_plaintext() {
        let directory = tempfile::tempdir().unwrap();
        let store = CredentialStore::new(directory.path());

        let authority = CertificateAuthority::generate().unwrap();

        let credentials = authority.issue(&identity(DeviceRole::Student)).unwrap();

        store.create(&credentials).unwrap();

        let protected = fs::read(store.path()).unwrap();
        let secret = credentials.encode_secret().unwrap();

        assert_ne!(protected.as_slice(), secret.as_slice(),);

        assert!(!protected.starts_with(b"EDNC"));

        assert!(
            !protected
                .windows(credentials.certificate().len())
                .any(|value| { value == credentials.certificate() })
        );
    }

    #[test]
    fn malformed_decrypted_payload_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = CredentialStore::new(directory.path());

        let protected = protect_secret(b"invalid credential format").unwrap();

        fs::write(store.path(), protected).unwrap();

        assert!(store.load(&identity(DeviceRole::Student)).is_err());
    }

    #[test]
    fn restored_credentials_establish_authorized_tls() {
        let directory = tempfile::tempdir().unwrap();

        let teacher_directory = directory.path().join("teacher");

        let student_directory = directory.path().join("student");

        fs::create_dir(&teacher_directory).unwrap();
        fs::create_dir(&student_directory).unwrap();

        let teacher = identity(DeviceRole::Teacher);
        let student = identity(DeviceRole::Student);

        let authority = CertificateAuthority::generate().unwrap();

        let teacher_store = CredentialStore::new(&teacher_directory);

        let student_store = CredentialStore::new(&student_directory);

        teacher_store
            .create(&authority.issue(&teacher).unwrap())
            .unwrap();

        student_store
            .create(&authority.issue(&student).unwrap())
            .unwrap();

        drop(authority);

        let teacher_credentials = teacher_store.load(&teacher).unwrap().unwrap();

        let student_credentials = student_store.load(&student).unwrap().unwrap();

        let mut teacher_registry = TrustRegistry::new(teacher.clone()).unwrap();

        let mut student_registry = TrustRegistry::new(student.clone()).unwrap();

        teacher_registry
            .enroll(student.clone(), student_credentials.certificate().to_vec())
            .unwrap();

        student_registry
            .enroll(teacher.clone(), teacher_credentials.certificate().to_vec())
            .unwrap();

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

        let latency = authorized.ping(&teacher_registry).unwrap();

        println!(
            "Restored credential heartbeat: {:.3} ms",
            latency.as_secs_f64() * 1000.0,
        );

        worker.join().unwrap();
    }
}

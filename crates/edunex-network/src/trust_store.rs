use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use std::os::windows::fs::{MetadataExt, OpenOptionsExt};

use edunex_security::windows_protection::{
    MAX_PROTECTED_BYTES, MAX_SECRET_BYTES, protect_secret, unprotect_secret,
};

use tempfile::NamedTempFile;
use zeroize::Zeroizing;

pub const TRUST_FILENAME: &str = "trust.dpapi";

const FORMAT_HEADER: &[u8] = b"Edunex.TrustRegistry.v1\0";

pub const MAX_TRUST_BYTES: usize = crate::MAX_TRUST_STORE_BYTES;
const CHUNK_MAGIC: &[u8] = b"EDUTRUST2";
const CHUNK_SIZE: usize = MAX_SECRET_BYTES - 24;
const MAX_CHUNKS: usize = MAX_TRUST_BYTES.div_ceil(CHUNK_SIZE);
const MAX_FILE_BYTES: usize = CHUNK_MAGIC.len() + 20 + MAX_CHUNKS * (4 + MAX_PROTECTED_BYTES);

fn encode_snapshot(payload: &[u8]) -> io::Result<Vec<u8>> {
    let id = uuid::Uuid::new_v4();
    let count = payload.len().div_ceil(CHUNK_SIZE) as u32;
    let mut output = CHUNK_MAGIC.to_vec();
    output.extend_from_slice(id.as_bytes());
    output.extend_from_slice(&count.to_be_bytes());
    for (index, chunk) in payload.chunks(CHUNK_SIZE).enumerate() {
        let mut secret = Zeroizing::new(Vec::new());
        secret.extend_from_slice(id.as_bytes());
        secret.extend_from_slice(&count.to_be_bytes());
        secret.extend_from_slice(&(index as u32).to_be_bytes());
        secret.extend_from_slice(chunk);
        let encrypted = protect_secret(&secret)?;
        output.extend_from_slice(&(encrypted.len() as u32).to_be_bytes());
        output.extend_from_slice(&encrypted);
    }
    Ok(output)
}

fn decode_snapshot(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let Some(body) = bytes.strip_prefix(CHUNK_MAGIC) else {
        let secret = unprotect_secret(bytes)?;
        return secret
            .strip_prefix(FORMAT_HEADER)
            .map(<[u8]>::to_vec)
            .ok_or_else(|| invalid_data("Unsupported trust format"));
    };
    let mut reader = io::Cursor::new(body);
    let mut id = [0; 16];
    let mut number = [0; 4];
    reader.read_exact(&mut id)?;
    reader.read_exact(&mut number)?;
    let count = u32::from_be_bytes(number);
    if count == 0 || count as usize > MAX_CHUNKS {
        return Err(invalid_data("Invalid chunk count"));
    }
    let mut output = Vec::new();
    for index in 0..count {
        reader.read_exact(&mut number)?;
        let length = u32::from_be_bytes(number) as usize;
        if length == 0 || length > MAX_PROTECTED_BYTES {
            return Err(invalid_data("Invalid chunk length"));
        }
        let mut encrypted = vec![0; length];
        reader.read_exact(&mut encrypted)?;
        let secret = unprotect_secret(&encrypted)?;
        if secret.len() <= 24
            || secret[..16] != id
            || secret[16..20] != count.to_be_bytes()
            || secret[20..24] != index.to_be_bytes()
        {
            return Err(invalid_data("Invalid chunk identity"));
        }
        let chunk = &secret[24..];
        if chunk.len() > CHUNK_SIZE
            || (index + 1 < count && chunk.len() != CHUNK_SIZE)
            || output.len() + chunk.len() > MAX_TRUST_BYTES
        {
            return Err(invalid_data("Invalid snapshot size"));
        }
        output.extend_from_slice(chunk);
    }
    if reader.position() != body.len() as u64 {
        return Err(invalid_data("Trailing snapshot bytes"));
    }
    Ok(output)
}

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Persistent development storage for serialized trust
/// registry snapshots.
///
/// The caller must validate the restored registry against
/// the local installation identity before authorizing peers.
pub struct TrustStore {
    directory: PathBuf,
}

impl TrustStore {
    pub fn new(directory: impl AsRef<Path>) -> Self {
        Self {
            directory: directory.as_ref().to_path_buf(),
        }
    }

    pub fn path(&self) -> PathBuf {
        self.directory.join(TRUST_FILENAME)
    }

    fn validate_directory(&self) -> io::Result<()> {
        if !self.directory.is_absolute() {
            return Err(invalid_data("Trust directory must be absolute"));
        }

        let metadata = fs::symlink_metadata(&self.directory)?;

        if !metadata.is_dir() || metadata.file_attributes() & 0x400 != 0 {
            return Err(invalid_data("Invalid trust directory"));
        }

        Ok(())
    }

    fn validate_payload(payload: &[u8]) -> io::Result<()> {
        if payload.is_empty() || payload.len() > MAX_TRUST_BYTES {
            return Err(invalid_data("Invalid trust snapshot size"));
        }

        let value: serde_json::Value = serde_json::from_slice(payload).map_err(io::Error::other)?;

        if !value.is_object() {
            return Err(invalid_data("Trust snapshot must be a JSON object"));
        }

        Ok(())
    }

    fn prepare(&self, payload: &[u8]) -> io::Result<NamedTempFile> {
        self.validate_directory()?;
        Self::validate_payload(payload)?;

        let protected = encode_snapshot(payload)?;

        let mut temporary = NamedTempFile::new_in(&self.directory)?;

        temporary.write_all(&protected)?;
        temporary.as_file().sync_all()?;

        Ok(temporary)
    }

    /// Initializes a repository without overwriting
    /// an existing snapshot.
    pub fn create(&self, payload: &[u8]) -> io::Result<()> {
        self.prepare(payload)?
            .persist_noclobber(self.path())
            .map_err(|error| error.error)?;

        Ok(())
    }

    /// Replaces an existing snapshot.
    ///
    /// Callers must serialize updates through a single
    /// trusted registry owner.
    pub fn replace(&self, payload: &[u8]) -> io::Result<()> {
        if self.load()?.is_none() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "Trust repository has not been initialized",
            ));
        }

        self.prepare(payload)?
            .persist(self.path())
            .map_err(|error| error.error)?;

        Ok(())
    }

    /// Returns None only when the repository is absent.
    ///
    /// Corrupt or inaccessible snapshots are errors.
    pub fn load(&self) -> io::Result<Option<Vec<u8>>> {
        self.validate_directory()?;

        let file = match File::options()
            .read(true)
            .share_mode(1)
            .custom_flags(0x00200000)
            .open(self.path())
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(None);
            }
            Err(error) => return Err(error),
        };

        let metadata = file.metadata()?;

        if !metadata.is_file() || metadata.file_attributes() & 0x400 != 0 {
            return Err(invalid_data("Invalid trust repository file"));
        }

        if metadata.len() > MAX_FILE_BYTES as u64 {
            return Err(invalid_data("Protected trust snapshot is too large"));
        }

        let mut protected = Vec::new();

        file.take(MAX_FILE_BYTES as u64 + 1)
            .read_to_end(&mut protected)?;

        if protected.len() > MAX_FILE_BYTES {
            return Err(invalid_data("Protected trust snapshot is too large"));
        }

        let payload = decode_snapshot(&protected)?;
        Self::validate_payload(&payload)?;
        Ok(Some(payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INITIAL: &[u8] = br#"{"version":1,"devices":[]}"#;

    const UPDATED: &[u8] = br#"{"version":1,"devices":[{"revoked":true}]}"#;

    #[test]
    fn missing_repository_returns_none() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        assert!(store.load().unwrap().is_none());
    }

    #[test]
    fn snapshot_survives_repository_reopening() {
        let directory = tempfile::tempdir().unwrap();

        TrustStore::new(directory.path()).create(INITIAL).unwrap();

        let restored = TrustStore::new(directory.path()).load().unwrap().unwrap();

        assert_eq!(restored, INITIAL);
    }

    #[test]
    fn existing_snapshot_cannot_be_reinitialized() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        store.create(INITIAL).unwrap();

        assert!(store.create(UPDATED).is_err());
        assert_eq!(store.load().unwrap().unwrap(), INITIAL);
    }

    #[test]
    fn updated_snapshot_is_persisted() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        store.create(INITIAL).unwrap();
        store.replace(UPDATED).unwrap();

        let restored = TrustStore::new(directory.path()).load().unwrap().unwrap();

        assert_eq!(restored, UPDATED);
    }

    #[test]
    fn replacement_requires_existing_repository() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        assert!(store.replace(UPDATED).is_err());
        assert!(store.load().unwrap().is_none());
    }

    #[test]
    fn malformed_snapshot_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        assert!(store.create(b"invalid JSON").is_err());
        assert!(store.load().unwrap().is_none());
    }

    #[test]
    fn non_object_snapshot_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        assert!(store.create(b"[]").is_err());
    }

    #[test]
    fn invalid_replacement_preserves_previous_snapshot() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        store.create(INITIAL).unwrap();

        assert!(store.replace(b"invalid").is_err());
        assert_eq!(store.load().unwrap().unwrap(), INITIAL);
    }

    #[test]
    fn corrupted_repository_is_not_silently_replaced() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        fs::write(store.path(), b"corrupted").unwrap();

        assert!(store.load().is_err());
        assert!(store.replace(UPDATED).is_err());

        assert_eq!(fs::read(store.path()).unwrap(), b"corrupted",);
    }

    #[test]
    fn snapshot_is_not_stored_as_plaintext() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        store.create(INITIAL).unwrap();

        let protected = fs::read(store.path()).unwrap();

        assert_ne!(protected.as_slice(), INITIAL);

        assert!(
            !protected
                .windows(INITIAL.len())
                .any(|window| window == INITIAL)
        );
    }

    #[test]
    fn foreign_protected_payload_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        let protected = protect_secret(INITIAL).unwrap();

        fs::write(store.path(), protected).unwrap();

        assert!(store.load().is_err());
    }

    #[test]
    fn oversized_snapshot_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        let payload = vec![0; MAX_TRUST_BYTES + 1];

        assert!(store.create(&payload).is_err());
    }

    #[test]
    fn oversized_repository_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let store = TrustStore::new(directory.path());

        fs::write(store.path(), vec![0; MAX_FILE_BYTES + 1]).unwrap();

        assert!(store.load().is_err());
    }

    #[test]
    fn relative_repository_is_rejected() {
        let store = TrustStore::new("relative");

        assert!(store.load().is_err());
    }

    #[test]
    fn missing_directory_is_rejected() {
        let directory = tempfile::tempdir().unwrap();

        let store = TrustStore::new(directory.path().join("missing"));

        assert!(store.load().is_err());
    }
}

#[cfg(test)]
mod chunk_tests {
    use super::*;
    #[test]
    fn large_snapshot_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let store = TrustStore::new(dir.path());
        let bytes = serde_json::to_vec(&serde_json::json!({"data": "x".repeat(200_000)})).unwrap();
        store.create(&bytes).unwrap();
        assert_eq!(store.load().unwrap().unwrap(), bytes);
    }
    #[test]
    fn truncated_chunk_snapshot_rejected() {
        let mut bytes = encode_snapshot(&vec![1; CHUNK_SIZE + 1]).unwrap();
        bytes.pop();
        assert!(decode_snapshot(&bytes).is_err());
    }
    #[test]
    fn legacy_snapshot_supported() {
        let mut bytes = FORMAT_HEADER.to_vec();
        bytes.extend_from_slice(b"{}");
        assert_eq!(
            decode_snapshot(&protect_secret(&bytes).unwrap()).unwrap(),
            b"{}"
        );
    }
}

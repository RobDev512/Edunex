use std::{
    fmt,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use super::{InstallationConfiguration, InstallationState};

const MAX_CONFIGURATION_BYTES: u64 = 4096;

#[derive(Debug)]
pub enum ConfigurationError {
    Io(io::Error),
    Serialization(serde_json::Error),
    InvalidConfiguration,
    AlreadyExists,
    TooLarge,
}

impl fmt::Display for ConfigurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(_) => {
                write!(f, "Configuration storage failed")
            }
            Self::Serialization(_) => {
                write!(f, "Invalid configuration format")
            }
            Self::InvalidConfiguration => {
                write!(f, "Invalid installation configuration")
            }
            Self::AlreadyExists => {
                write!(f, "Installation configuration already exists")
            }
            Self::TooLarge => {
                write!(f, "Installation configuration is too large")
            }
        }
    }
}

impl std::error::Error for ConfigurationError {}

impl From<io::Error> for ConfigurationError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for ConfigurationError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialization(error)
    }
}

/// Persistence primitive. The caller must establish a trusted
/// directory and enforce operating-system access permissions.
pub struct ConfigurationRepository {
    path: PathBuf,
}

impl ConfigurationRepository {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub fn load(&self) -> Result<Option<InstallationConfiguration>, ConfigurationError> {
        let file = match fs::File::open(&self.path) {
            Ok(file) => file,

            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(None);
            }

            Err(error) => return Err(error.into()),
        };

        let mut bytes = Vec::new();

        file.take(MAX_CONFIGURATION_BYTES + 1)
            .read_to_end(&mut bytes)?;

        if bytes.len() as u64 > MAX_CONFIGURATION_BYTES {
            return Err(ConfigurationError::TooLarge);
        }

        let configuration: InstallationConfiguration = serde_json::from_slice(&bytes)?;

        if !configuration.is_valid() {
            return Err(ConfigurationError::InvalidConfiguration);
        }

        Ok(Some(configuration))
    }

    pub fn state(&self) -> InstallationState {
        match self.load() {
            Ok(Some(configuration)) => configuration.state(),
            Ok(None) => InstallationState::Unconfigured,
            Err(_) => InstallationState::Invalid,
        }
    }

    /// Creates configuration without overwriting an existing file.
    ///
    /// This operation requires authorization from the caller.
    /// It must never be exposed as unrestricted IPC.
    pub fn create(
        &self,
        configuration: &InstallationConfiguration,
    ) -> Result<(), ConfigurationError> {
        if !configuration.is_valid() {
            return Err(ConfigurationError::InvalidConfiguration);
        }

        let bytes = serde_json::to_vec_pretty(configuration)?;

        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&self.path)
        {
            Ok(file) => file,

            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                return Err(ConfigurationError::AlreadyExists);
            }

            Err(error) => return Err(error.into()),
        };

        file.write_all(&bytes)?;
        file.write_all(b"\n")?;
        file.sync_all()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::installation::InstallationRole;

    #[test]
    fn missing_configuration_is_unconfigured() {
        let directory = tempfile::tempdir().unwrap();

        let repository = ConfigurationRepository::new(directory.path().join("installation.json"));

        assert_eq!(repository.state(), InstallationState::Unconfigured);
    }

    #[test]
    fn configuration_persists_after_reopening() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("installation.json");

        let configuration = InstallationConfiguration::new(InstallationRole::Teacher);

        ConfigurationRepository::new(&path)
            .create(&configuration)
            .unwrap();

        let restored = ConfigurationRepository::new(&path).load().unwrap().unwrap();

        assert_eq!(restored.identity(), configuration.identity());

        assert_eq!(restored.state(), configuration.state());
    }

    #[test]
    fn existing_configuration_cannot_be_overwritten() {
        let directory = tempfile::tempdir().unwrap();

        let repository = ConfigurationRepository::new(directory.path().join("installation.json"));

        let student = InstallationConfiguration::new(InstallationRole::Student);

        let teacher = InstallationConfiguration::new(InstallationRole::Teacher);

        repository.create(&student).unwrap();

        assert!(matches!(
            repository.create(&teacher),
            Err(ConfigurationError::AlreadyExists)
        ));

        assert_eq!(
            repository.state(),
            InstallationState::Configured(InstallationRole::Student,)
        );
    }

    #[test]
    fn malformed_configuration_is_invalid() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("installation.json");

        fs::write(&path, "invalid-json").unwrap();

        let repository = ConfigurationRepository::new(&path);

        assert_eq!(repository.state(), InstallationState::Invalid);
    }

    #[test]
    fn oversized_configuration_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("installation.json");

        fs::write(&path, vec![b'a'; 4097]).unwrap();

        let repository = ConfigurationRepository::new(&path);

        assert!(matches!(
            repository.load(),
            Err(ConfigurationError::TooLarge)
        ));
    }

    #[test]
    fn invalid_configuration_is_not_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("installation.json");

        fs::write(&path, "damaged").unwrap();

        let repository = ConfigurationRepository::new(&path);

        let configuration = InstallationConfiguration::new(InstallationRole::Teacher);

        assert!(matches!(
            repository.create(&configuration),
            Err(ConfigurationError::AlreadyExists)
        ));

        assert_eq!(fs::read_to_string(&path).unwrap(), "damaged");
    }
}

//! Comunicacion y descubrimiento de equipos.

pub mod transport;

pub use transport::{CONNECT_TIMEOUT, IO_TIMEOUT, LocalListener, TcpTransport};

pub mod discovery;

pub use discovery::{
    DiscoveredDevice, DiscoveryAdvertisement, DiscoveryBrowser, MAX_DISCOVERED_DEVICES,
    SERVICE_TYPE,
};

pub mod secure_transport;

pub use secure_transport::{
    SecureListener, SecureTransport, TLS_ALPN, build_client_config, build_server_config,
};

pub mod trust;

pub use trust::{
    AuthorizedTransport, MAX_CERTIFICATE_BYTES, MAX_TRUST_STORE_BYTES, MAX_TRUSTED_DEVICES,
    TRUST_SCHEMA_VERSION, TrustRegistry, TrustedDevice,
};

pub mod credentials;

pub use credentials::{
    CertificateAuthority, DeviceCredentials, installation_hostname, installation_server_name,
};

#[cfg(windows)]
pub mod credential_store;

#[cfg(windows)]
pub use credential_store::{CREDENTIAL_FILENAME, CredentialStore};

#[cfg(windows)]
pub mod trust_store;

#[cfg(windows)]
pub use trust_store::{MAX_TRUST_BYTES, TRUST_FILENAME, TrustStore};

#[cfg(windows)]
pub mod persistent_trust;

#[cfg(windows)]
pub use persistent_trust::PersistentTrust;

pub mod classroom_connection;
pub use classroom_connection::{
    EnrolledListener, connect_enrolled, reconnect_enrolled, retry_delay, trusted_addresses,
};

pub mod session_manager;
pub use session_manager::{ConnectionStatus, SessionManager};

pub mod session_worker;
pub use session_worker::SessionWorker;

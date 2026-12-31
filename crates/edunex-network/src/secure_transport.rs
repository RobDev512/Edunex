use edunex_protocol::{DeviceIdentity, Envelope, Message, read_message, write_message};

use rustls::{
    ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection, StreamOwned,
    client::WebPkiServerVerifier,
    pki_types::{CertificateDer, PrivateKeyDer, ServerName},
    server::WebPkiClientVerifier,
};

use std::{
    io::{self, Read, Write},
    net::{Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::Arc,
    time::{Duration, Instant},
};

use uuid::Uuid;

use crate::transport::{CONNECT_TIMEOUT, IO_TIMEOUT};

pub const TLS_ALPN: &[u8] = b"edunex/1";

fn tls_error(error: rustls::Error) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn roots(authorities: &[CertificateDer<'static>]) -> io::Result<RootCertStore> {
    if authorities.is_empty() {
        return Err(invalid_data("At least one trusted authority is required"));
    }

    let mut store = RootCertStore::empty();

    for certificate in authorities {
        store.add(certificate.clone()).map_err(tls_error)?;
    }

    Ok(store)
}

pub fn build_client_config(
    authorities: &[CertificateDer<'static>],
    certificate_chain: Vec<CertificateDer<'static>>,
    private_key: PrivateKeyDer<'static>,
) -> io::Result<Arc<ClientConfig>> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());

    let verifier = WebPkiServerVerifier::builder_with_provider(
        Arc::new(roots(authorities)?),
        provider.clone(),
    )
    .build()
    .map_err(io::Error::other)?;

    let mut config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(tls_error)?
        .with_webpki_verifier(verifier)
        .with_client_auth_cert(certificate_chain, private_key)
        .map_err(tls_error)?;

    config.alpn_protocols = vec![TLS_ALPN.to_vec()];

    // Disable resumption until revocation and persistent
    // device authorization are implemented.
    config.resumption = rustls::client::Resumption::disabled();

    Ok(Arc::new(config))
}

pub fn build_server_config(
    authorities: &[CertificateDer<'static>],
    certificate_chain: Vec<CertificateDer<'static>>,
    private_key: PrivateKeyDer<'static>,
) -> io::Result<Arc<ServerConfig>> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());

    let verifier = WebPkiClientVerifier::builder_with_provider(
        Arc::new(roots(authorities)?),
        provider.clone(),
    )
    .build()
    .map_err(io::Error::other)?;

    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(tls_error)?
        .with_client_cert_verifier(verifier)
        .with_single_cert(certificate_chain, private_key)
        .map_err(tls_error)?;

    config.alpn_protocols = vec![TLS_ALPN.to_vec()];
    config.send_tls13_tickets = 0;
    config.max_early_data_size = 0;

    Ok(Arc::new(config))
}

fn configure_socket(stream: &TcpStream) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;

    Ok(())
}

enum SecureStream {
    Client(StreamOwned<ClientConnection, TcpStream>),
    Server(StreamOwned<ServerConnection, TcpStream>),
}

impl Read for SecureStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Client(stream) => stream.read(buffer),
            Self::Server(stream) => stream.read(buffer),
        }
    }
}

impl Write for SecureStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match self {
            Self::Client(stream) => stream.write(buffer),
            Self::Server(stream) => stream.write(buffer),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Client(stream) => stream.flush(),
            Self::Server(stream) => stream.flush(),
        }
    }
}

/// Authenticated TLS transport.
///
/// Certificate trust does not automatically authorize
/// a claimed installation UUID or device role.
pub struct SecureTransport {
    stream: SecureStream,
    peer_certificate: CertificateDer<'static>,
    failed: bool,
}

impl SecureTransport {
    pub fn connect(
        address: SocketAddr,
        server_name: ServerName<'static>,
        config: Arc<ClientConfig>,
    ) -> io::Result<Self> {
        let mut socket = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)?;

        configure_socket(&socket)?;

        let mut connection = ClientConnection::new(config, server_name).map_err(tls_error)?;

        while connection.is_handshaking() {
            connection.complete_io(&mut socket)?;
        }

        if connection.protocol_version() != Some(rustls::ProtocolVersion::TLSv1_3)
            || connection.alpn_protocol() != Some(TLS_ALPN)
        {
            return Err(invalid_data("Unexpected TLS protocol or ALPN"));
        }

        let peer_certificate = connection
            .peer_certificates()
            .and_then(|chain| chain.first())
            .cloned()
            .ok_or_else(|| invalid_data("Missing server certificate"))?;

        Ok(Self {
            stream: SecureStream::Client(StreamOwned::new(connection, socket)),
            peer_certificate,
            failed: false,
        })
    }

    fn accept(mut socket: TcpStream, config: Arc<ServerConfig>) -> io::Result<Self> {
        configure_socket(&socket)?;

        let mut connection = ServerConnection::new(config).map_err(tls_error)?;

        while connection.is_handshaking() {
            connection.complete_io(&mut socket)?;
        }

        if connection.protocol_version() != Some(rustls::ProtocolVersion::TLSv1_3)
            || connection.alpn_protocol() != Some(TLS_ALPN)
        {
            return Err(invalid_data("Unexpected TLS protocol or ALPN"));
        }

        let peer_certificate = connection
            .peer_certificates()
            .and_then(|chain| chain.first())
            .cloned()
            .ok_or_else(|| invalid_data("Missing client certificate"))?;

        Ok(Self {
            stream: SecureStream::Server(StreamOwned::new(connection, socket)),
            peer_certificate,
            failed: false,
        })
    }

    pub fn peer_certificate(&self) -> &[u8] {
        self.peer_certificate.as_ref()
    }

    pub fn verify_peer_certificate(&mut self, expected: &[u8]) -> io::Result<()> {
        if expected.is_empty() || self.peer_certificate() != expected {
            self.invalidate();

            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Unexpected peer certificate",
            ));
        }

        Ok(())
    }

    fn ensure_open(&self) -> io::Result<()> {
        if self.failed {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "Secure transport is closed",
            ));
        }

        Ok(())
    }

    pub(crate) fn invalidate(&mut self) {
        self.failed = true;

        match &self.stream {
            SecureStream::Client(stream) => {
                let _ = stream.sock.shutdown(Shutdown::Both);
            }
            SecureStream::Server(stream) => {
                let _ = stream.sock.shutdown(Shutdown::Both);
            }
        }
    }

    pub fn send(&mut self, message: &Envelope) -> io::Result<()> {
        self.ensure_open()?;

        let result = write_message(&mut self.stream, message);

        if result.is_err() {
            self.invalidate();
        }

        result
    }

    pub fn receive(&mut self) -> io::Result<Envelope> {
        self.ensure_open()?;

        let result = read_message(&mut self.stream);

        if result.is_err() {
            self.invalidate();
        }

        result
    }

    /// The expected identity must come from a trusted
    /// enrollment record, not from discovery.
    pub fn exchange_verified_identity(
        &mut self,
        local: &DeviceIdentity,
        expected_remote: &DeviceIdentity,
        expected_certificate: &[u8],
    ) -> io::Result<DeviceIdentity> {
        self.ensure_open()?;
        self.verify_peer_certificate(expected_certificate)?;

        if !local.is_valid()
            || !expected_remote.is_valid()
            || local.installation_id == expected_remote.installation_id
        {
            self.invalidate();

            return Err(invalid_data("Invalid expected device identity"));
        }

        self.send(&Envelope::new(Message::Hello(local.clone())))?;

        match self.receive()?.message {
            Message::Hello(remote)
                if remote.installation_id == expected_remote.installation_id
                    && remote.role == expected_remote.role =>
            {
                Ok(remote)
            }
            _ => {
                self.invalidate();

                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Unexpected installation identity",
                ))
            }
        }
    }

    pub fn ping(&mut self) -> io::Result<Duration> {
        let nonce = Uuid::new_v4();
        let started = Instant::now();

        self.send(&Envelope::new(Message::Ping { nonce }))?;

        match self.receive()?.message {
            Message::Pong { nonce: received } if received == nonce => Ok(started.elapsed()),
            _ => {
                self.invalidate();

                Err(invalid_data("Unexpected secure heartbeat response"))
            }
        }
    }

    pub fn respond_to_ping(&mut self, message: Envelope) -> io::Result<()> {
        match message.message {
            Message::Ping { nonce } => self.send(&Envelope::new(Message::Pong { nonce })),
            _ => {
                self.invalidate();

                Err(invalid_data("Expected heartbeat"))
            }
        }
    }

    pub fn disconnect(&mut self) -> io::Result<()> {
        let result = self.send(&Envelope::new(Message::Goodbye));

        if result.is_ok() {
            match &mut self.stream {
                SecureStream::Client(stream) => {
                    stream.conn.send_close_notify();
                    let _ = stream.flush();
                }
                SecureStream::Server(stream) => {
                    stream.conn.send_close_notify();
                    let _ = stream.flush();
                }
            }
        }

        self.invalidate();

        result
    }
}

/// Laboratory listener. Remote exposure remains disabled
/// until enrollment and connection limits are integrated.
pub struct SecureListener {
    listener: TcpListener,
    config: Arc<ServerConfig>,
}

impl SecureListener {
    pub fn bind(address: SocketAddr, config: Arc<ServerConfig>) -> io::Result<Self> {
        if !address.ip().is_loopback() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Secure listener is restricted to laboratory loopback",
            ));
        }

        Ok(Self {
            listener: TcpListener::bind(address)?,
            config,
        })
    }

    pub(crate) fn bind_lan(address: SocketAddr, config: Arc<ServerConfig>) -> io::Result<Self> {
        if !address.is_ipv4() || address.ip().is_multicast() || address.ip().is_unspecified() {
            return Err(invalid_data("Select a specific IPv4 interface"));
        }
        Ok(Self {
            listener: TcpListener::bind(address)?,
            config,
        })
    }

    pub fn local_address(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    pub fn accept(&self) -> io::Result<SecureTransport> {
        let (socket, _) = self.listener.accept()?;

        SecureTransport::accept(socket, self.config.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use edunex_protocol::DeviceRole;

    use rcgen::{
        BasicConstraints, CertificateParams, ExtendedKeyUsagePurpose, IsCa, KeyPair,
        KeyUsagePurpose,
    };

    use rustls::pki_types::PrivatePkcs8KeyDer;

    use std::thread;

    struct Credentials {
        authority: CertificateDer<'static>,
        server: CertificateDer<'static>,
        server_key: Vec<u8>,
        client: CertificateDer<'static>,
        client_key: Vec<u8>,
    }

    fn private_key(bytes: &[u8]) -> PrivateKeyDer<'static> {
        PrivatePkcs8KeyDer::from(bytes.to_vec()).into()
    }

    fn credentials() -> Credentials {
        let mut authority_params = CertificateParams::new(Vec::<String>::new()).unwrap();

        authority_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);

        authority_params.key_usages = vec![
            KeyUsagePurpose::DigitalSignature,
            KeyUsagePurpose::KeyCertSign,
            KeyUsagePurpose::CrlSign,
        ];

        let authority_key = KeyPair::generate().unwrap();

        let authority = authority_params.self_signed(&authority_key).unwrap();

        let issuer = rcgen::Issuer::new(authority_params, authority_key);

        let mut server_params = CertificateParams::new(vec!["edunex.local".to_string()]).unwrap();

        server_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];

        let server_key = KeyPair::generate().unwrap();

        let server = server_params.signed_by(&server_key, &issuer).unwrap();

        let mut client_params = CertificateParams::new(Vec::<String>::new()).unwrap();

        client_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];

        let client_key = KeyPair::generate().unwrap();

        let client = client_params.signed_by(&client_key, &issuer).unwrap();

        Credentials {
            authority: authority.der().clone(),
            server: server.der().clone(),
            server_key: server_key.serialize_der(),
            client: client.der().clone(),
            client_key: client_key.serialize_der(),
        }
    }

    fn server_config(credentials: &Credentials) -> Arc<ServerConfig> {
        build_server_config(
            std::slice::from_ref(&credentials.authority),
            vec![credentials.server.clone()],
            private_key(&credentials.server_key),
        )
        .unwrap()
    }

    fn client_config(credentials: &Credentials) -> Arc<ClientConfig> {
        build_client_config(
            std::slice::from_ref(&credentials.authority),
            vec![credentials.client.clone()],
            private_key(&credentials.client_key),
        )
        .unwrap()
    }

    fn listener(credentials: &Credentials) -> SecureListener {
        SecureListener::bind("127.0.0.1:0".parse().unwrap(), server_config(credentials)).unwrap()
    }

    fn server_name() -> ServerName<'static> {
        ServerName::try_from("edunex.local").unwrap()
    }

    fn identity(role: DeviceRole) -> DeviceIdentity {
        DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: match role {
                DeviceRole::Teacher => "Docente",
                DeviceRole::Student => "PC-01",
            }
            .to_string(),
            role,
        }
    }

    #[test]
    fn empty_trust_store_is_rejected() {
        assert!(roots(&[]).is_err());
    }

    #[test]
    fn non_loopback_listener_is_rejected() {
        let credentials = credentials();

        assert!(
            SecureListener::bind("0.0.0.0:0".parse().unwrap(), server_config(&credentials),)
                .is_err()
        );
    }

    #[test]
    fn mutual_tls_heartbeat_succeeds() {
        let credentials = credentials();

        let listener = listener(&credentials);
        let address = listener.local_address().unwrap();

        let expected_client = credentials.client.clone();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            assert_eq!(transport.peer_certificate(), expected_client.as_ref(),);

            let message = transport.receive().unwrap();

            transport.respond_to_ping(message).unwrap();
        });

        let mut transport =
            SecureTransport::connect(address, server_name(), client_config(&credentials)).unwrap();

        assert_eq!(transport.peer_certificate(), credentials.server.as_ref(),);

        let latency = transport.ping().unwrap();

        println!(
            "TLS 1.3 heartbeat: {:.3} ms",
            latency.as_secs_f64() * 1000.0,
        );

        worker.join().unwrap();
    }

    #[test]
    fn wrong_server_name_is_rejected() {
        let credentials = credentials();

        let listener = listener(&credentials);
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            assert!(listener.accept().is_err());
        });

        let result = SecureTransport::connect(
            address,
            ServerName::try_from("wrong.local").unwrap(),
            client_config(&credentials),
        );

        assert!(result.is_err());

        worker.join().unwrap();
    }

    #[test]
    fn untrusted_server_is_rejected() {
        let trusted = credentials();
        let untrusted = credentials();

        let listener = listener(&untrusted);
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            assert!(listener.accept().is_err());
        });

        assert!(
            SecureTransport::connect(address, server_name(), client_config(&trusted),).is_err()
        );

        worker.join().unwrap();
    }

    #[test]
    fn untrusted_client_is_rejected() {
        let trusted = credentials();
        let untrusted = credentials();

        let listener = listener(&trusted);
        let address = listener.local_address().unwrap();

        let config = build_client_config(
            std::slice::from_ref(&trusted.authority),
            vec![untrusted.client.clone()],
            private_key(&untrusted.client_key),
        )
        .unwrap();

        let worker = thread::spawn(move || {
            assert!(listener.accept().is_err());
        });

        if let Ok(mut transport) = SecureTransport::connect(address, server_name(), config) {
            assert!(transport.receive().is_err());
        }

        worker.join().unwrap();
    }

    #[test]
    fn missing_client_certificate_is_rejected() {
        let credentials = credentials();

        let listener = listener(&credentials);
        let address = listener.local_address().unwrap();

        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());

        let mut config = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_root_certificates(roots(std::slice::from_ref(&credentials.authority)).unwrap())
            .with_no_client_auth();

        config.alpn_protocols = vec![TLS_ALPN.to_vec()];

        let worker = thread::spawn(move || {
            assert!(listener.accept().is_err());
        });

        if let Ok(mut transport) =
            SecureTransport::connect(address, server_name(), Arc::new(config))
        {
            assert!(transport.receive().is_err());
        }

        worker.join().unwrap();
    }

    #[test]
    fn incorrect_certificate_pin_is_rejected() {
        let credentials = credentials();

        let listener = listener(&credentials);
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            assert!(transport.receive().is_err());
        });

        let mut transport =
            SecureTransport::connect(address, server_name(), client_config(&credentials)).unwrap();

        assert!(
            transport
                .verify_peer_certificate(b"incorrect-certificate")
                .is_err()
        );

        assert!(transport.ping().is_err());

        worker.join().unwrap();
    }

    #[test]
    fn verified_installation_identity_exchange() {
        let credentials = credentials();

        let listener = listener(&credentials);
        let address = listener.local_address().unwrap();

        let teacher = identity(DeviceRole::Teacher);
        let student = identity(DeviceRole::Student);

        let expected_teacher = teacher.clone();
        let expected_student = student.clone();

        let client_certificate = credentials.client.clone();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            let remote = transport
                .exchange_verified_identity(
                    &teacher,
                    &expected_student,
                    client_certificate.as_ref(),
                )
                .unwrap();

            assert_eq!(remote, expected_student);
        });

        let mut transport =
            SecureTransport::connect(address, server_name(), client_config(&credentials)).unwrap();

        let remote = transport
            .exchange_verified_identity(&student, &expected_teacher, credentials.server.as_ref())
            .unwrap();

        assert_eq!(remote, expected_teacher);

        worker.join().unwrap();
    }

    #[test]
    fn incorrect_installation_uuid_is_rejected() {
        let credentials = credentials();

        let listener = listener(&credentials);
        let address = listener.local_address().unwrap();

        let teacher = identity(DeviceRole::Teacher);
        let student = identity(DeviceRole::Student);

        let expected_teacher = teacher.clone();
        let incorrect_student = identity(DeviceRole::Student);

        let client_certificate = credentials.client.clone();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            assert!(
                transport
                    .exchange_verified_identity(
                        &teacher,
                        &incorrect_student,
                        client_certificate.as_ref(),
                    )
                    .is_err()
            );
        });

        let mut transport =
            SecureTransport::connect(address, server_name(), client_config(&credentials)).unwrap();

        let _ = transport.exchange_verified_identity(
            &student,
            &expected_teacher,
            credentials.server.as_ref(),
        );

        worker.join().unwrap();
    }

    #[test]
    fn encrypted_disconnect_sends_goodbye() {
        let credentials = credentials();

        let listener = listener(&credentials);
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            assert_eq!(transport.receive().unwrap().message, Message::Goodbye,);
        });

        let mut transport =
            SecureTransport::connect(address, server_name(), client_config(&credentials)).unwrap();

        transport.disconnect().unwrap();

        assert!(transport.receive().is_err());

        worker.join().unwrap();
    }
}

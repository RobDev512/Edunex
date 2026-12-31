use rcgen::{
    BasicConstraints, CertificateParams, CertifiedIssuer, DnType, ExtendedKeyUsagePurpose, IsCa,
    KeyPair, KeyUsagePurpose,
};

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};

use rustls::server::WebPkiClientVerifier;
use rustls::{
    ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection, StreamOwned,
};

use std::error::Error;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

type AppResult<T> = Result<T, Box<dyn Error>>;

const SERVER_NAME: &str = "student.edunex.test";
const TIMEOUT: Duration = Duration::from_secs(5);

struct Identity {
    certificates: Vec<CertificateDer<'static>>,
    private_key: PrivateKeyDer<'static>,
}

fn create_ca(name: &str) -> AppResult<CertifiedIssuer<'static, KeyPair>> {
    let mut params = CertificateParams::default();

    params.distinguished_name.push(DnType::CommonName, name);

    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);

    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];

    let key = KeyPair::generate()?;

    Ok(CertifiedIssuer::self_signed(params, key)?)
}

fn issue_identity(
    issuer: &CertifiedIssuer<'_, KeyPair>,
    name: &str,
    usage: ExtendedKeyUsagePurpose,
) -> AppResult<Identity> {
    let mut params = CertificateParams::new(vec![name.to_string()])?;

    params.distinguished_name.push(DnType::CommonName, name);

    params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    params.extended_key_usages = vec![usage];

    let key = KeyPair::generate()?;
    let certificate = params.signed_by(&key, issuer)?;

    let private_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der()));

    Ok(Identity {
        certificates: vec![certificate.der().clone()],
        private_key,
    })
}

fn trust_store(issuer: &CertifiedIssuer<'_, KeyPair>) -> AppResult<RootCertStore> {
    let mut roots = RootCertStore::empty();

    roots.add(issuer.der().clone())?;

    Ok(roots)
}

fn make_server(identity: Identity, roots: RootCertStore) -> AppResult<Arc<ServerConfig>> {
    let verifier = WebPkiClientVerifier::builder_with_provider(
        Arc::new(roots),
        Arc::new(rustls::crypto::aws_lc_rs::default_provider()),
    )
    .build()?;

    let config = ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_protocol_versions(&[&rustls::version::TLS13])?
    .with_client_cert_verifier(verifier)
    .with_single_cert(identity.certificates, identity.private_key)?;

    Ok(Arc::new(config))
}

fn make_client(identity: Option<Identity>, roots: RootCertStore) -> AppResult<Arc<ClientConfig>> {
    let builder = ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_protocol_versions(&[&rustls::version::TLS13])?
    .with_root_certificates(roots);

    let config = match identity {
        Some(identity) => {
            builder.with_client_auth_cert(identity.certificates, identity.private_key)?
        }
        None => builder.with_no_client_auth(),
    };

    Ok(Arc::new(config))
}

fn configure_socket(socket: &TcpStream) -> io::Result<()> {
    socket.set_read_timeout(Some(TIMEOUT))?;
    socket.set_write_timeout(Some(TIMEOUT))?;
    socket.set_nodelay(true)?;

    Ok(())
}

fn exchange(
    server_config: Arc<ServerConfig>,
    client_config: Arc<ClientConfig>,
    server_name: &'static str,
) -> AppResult<(io::Result<()>, io::Result<()>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;

    let client_socket = TcpStream::connect_timeout(&listener.local_addr()?, TIMEOUT)?;

    let (server_socket, _) = listener.accept()?;

    configure_socket(&client_socket)?;
    configure_socket(&server_socket)?;

    let server = thread::spawn(move || -> io::Result<()> {
        let connection = ServerConnection::new(server_config).map_err(io::Error::other)?;

        let mut stream = StreamOwned::new(connection, server_socket);

        let mut request = [0u8; 4];

        stream.read_exact(&mut request)?;

        if &request != b"PING" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Mensaje inesperado",
            ));
        }

        println!("[TLS] Protocolo: {:?}", stream.conn.protocol_version());

        stream.write_all(b"PONG")?;
        stream.flush()?;

        Ok(())
    });

    let client = (|| -> io::Result<()> {
        let name = ServerName::try_from(server_name).map_err(io::Error::other)?;

        let connection = ClientConnection::new(client_config, name).map_err(io::Error::other)?;

        let mut stream = StreamOwned::new(connection, client_socket);

        stream.write_all(b"PING")?;
        stream.flush()?;

        let mut response = [0u8; 4];

        stream.read_exact(&mut response)?;

        if &response != b"PONG" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Respuesta inesperada",
            ));
        }

        Ok(())
    })();

    let server = server
        .join()
        .map_err(|_| io::Error::other("Fallo del hilo servidor"))?;

    Ok((client, server))
}

fn check_case(
    name: &str,
    expected_success: bool,
    server: Arc<ServerConfig>,
    client: Arc<ClientConfig>,
    server_name: &'static str,
) -> AppResult<()> {
    println!("\n[PRUEBA] {name}");

    let (client_result, server_result) = exchange(server, client, server_name)?;

    let passed = if expected_success {
        client_result.is_ok() && server_result.is_ok()
    } else {
        client_result.is_err() && server_result.is_err()
    };

    println!("[CLIENTE] {client_result:?}");
    println!("[SERVIDOR] {server_result:?}");

    if !passed {
        return Err(io::Error::other(format!("Resultado inesperado: {name}")).into());
    }

    println!("[OK] Resultado esperado");

    Ok(())
}

fn main() -> AppResult<()> {
    println!("[EDUNEX] POC-04 - Autenticacion mutua TLS");

    let trusted_ca = create_ca("Edunex Test CA")?;
    let unknown_ca = create_ca("Unknown Test CA")?;

    let student = issue_identity(
        &trusted_ca,
        SERVER_NAME,
        ExtendedKeyUsagePurpose::ServerAuth,
    )?;

    let teacher = issue_identity(
        &trusted_ca,
        "teacher.edunex.test",
        ExtendedKeyUsagePurpose::ClientAuth,
    )?;

    let unknown_teacher = issue_identity(
        &unknown_ca,
        "unknown.edunex.test",
        ExtendedKeyUsagePurpose::ClientAuth,
    )?;

    let server = make_server(student, trust_store(&trusted_ca)?)?;

    let valid_client = make_client(Some(teacher), trust_store(&trusted_ca)?)?;

    let unknown_client = make_client(Some(unknown_teacher), trust_store(&trusted_ca)?)?;

    let anonymous_client = make_client(None, trust_store(&trusted_ca)?)?;

    check_case(
        "Docente autorizado",
        true,
        server.clone(),
        valid_client.clone(),
        SERVER_NAME,
    )?;

    check_case(
        "Certificado desconocido",
        false,
        server.clone(),
        unknown_client,
        SERVER_NAME,
    )?;

    check_case(
        "Cliente sin certificado",
        false,
        server.clone(),
        anonymous_client,
        SERVER_NAME,
    )?;

    check_case(
        "Identidad incorrecta del servidor",
        false,
        server,
        valid_client,
        "incorrect.edunex.test",
    )?;

    println!("\n[OK] 4/4 pruebas completadas correctamente");

    Ok(())
}

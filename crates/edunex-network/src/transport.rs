use edunex_protocol::{DeviceIdentity, Envelope, Message, read_message, write_message};

use std::{
    io,
    net::{Shutdown, SocketAddr, TcpListener, TcpStream},
    time::{Duration, Instant},
};

use uuid::Uuid;

pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
pub const IO_TIMEOUT: Duration = Duration::from_secs(3);

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn require_loopback(address: SocketAddr) -> io::Result<()> {
    if !address.ip().is_loopback() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Unauthenticated transport is restricted to loopback",
        ));
    }

    Ok(())
}

/// Local experimental TCP transport.
///
/// Remote network access must remain disabled until
/// authenticated encryption is implemented.
pub struct TcpTransport {
    stream: TcpStream,
    failed: bool,
}

impl TcpTransport {
    pub fn connect(address: SocketAddr) -> io::Result<Self> {
        require_loopback(address)?;

        let stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)?;

        Self::from_stream(stream)
    }

    fn from_stream(stream: TcpStream) -> io::Result<Self> {
        require_loopback(stream.local_addr()?)?;
        require_loopback(stream.peer_addr()?)?;

        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(IO_TIMEOUT))?;
        stream.set_write_timeout(Some(IO_TIMEOUT))?;

        Ok(Self {
            stream,
            failed: false,
        })
    }

    pub fn peer_address(&self) -> io::Result<SocketAddr> {
        self.stream.peer_addr()
    }

    fn ensure_open(&self) -> io::Result<()> {
        if self.failed {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "Transport is closed or invalid",
            ));
        }

        Ok(())
    }

    fn invalidate(&mut self) {
        self.failed = true;
        let _ = self.stream.shutdown(Shutdown::Both);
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

    /// Exchanges identities without authenticating them.
    ///
    /// The returned identity is an untrusted claim.
    pub fn exchange_identity(&mut self, local: &DeviceIdentity) -> io::Result<DeviceIdentity> {
        self.send(&Envelope::new(Message::Hello(local.clone())))?;

        match self.receive()?.message {
            Message::Hello(remote) if remote.installation_id != local.installation_id => Ok(remote),
            _ => {
                self.invalidate();

                Err(invalid_data("Invalid peer identity exchange"))
            }
        }
    }

    /// Measures the round-trip time of a heartbeat.
    pub fn ping(&mut self) -> io::Result<Duration> {
        let nonce = Uuid::new_v4();
        let started = Instant::now();

        self.send(&Envelope::new(Message::Ping { nonce }))?;

        match self.receive()?.message {
            Message::Pong { nonce: received } if received == nonce => Ok(started.elapsed()),
            _ => {
                self.invalidate();

                Err(invalid_data("Unexpected heartbeat response"))
            }
        }
    }

    pub fn respond_to_ping(&mut self, message: Envelope) -> io::Result<()> {
        match message.message {
            Message::Ping { nonce } => self.send(&Envelope::new(Message::Pong { nonce })),
            _ => {
                self.invalidate();

                Err(invalid_data("Expected heartbeat request"))
            }
        }
    }

    pub fn disconnect(&mut self) -> io::Result<()> {
        let result = self.send(&Envelope::new(Message::Goodbye));

        self.invalidate();

        result
    }
}

pub struct LocalListener {
    listener: TcpListener,
}

impl LocalListener {
    pub fn bind(address: SocketAddr) -> io::Result<Self> {
        require_loopback(address)?;

        let listener = TcpListener::bind(address)?;

        Ok(Self { listener })
    }

    pub fn local_address(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Blocking accept intended for a dedicated worker.
    pub fn accept(&self) -> io::Result<TcpTransport> {
        let (stream, _) = self.listener.accept()?;

        TcpTransport::from_stream(stream)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use edunex_protocol::DeviceRole;
    use std::{io::Write, thread};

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

    fn listener() -> LocalListener {
        LocalListener::bind("127.0.0.1:0".parse().unwrap()).unwrap()
    }

    #[test]
    fn listener_binds_to_available_port() {
        let listener = listener();

        let address = listener.local_address().unwrap();

        assert!(address.ip().is_loopback());
        assert_ne!(address.port(), 0);
    }

    #[test]
    fn non_loopback_listener_is_rejected() {
        assert!(LocalListener::bind("0.0.0.0:0".parse().unwrap()).is_err());
    }

    #[test]
    fn non_loopback_connection_is_rejected() {
        let result = TcpTransport::connect("192.0.2.1:45000".parse().unwrap());

        assert!(matches!(
            result,
            Err(error)
                if error.kind() == io::ErrorKind::PermissionDenied
        ));
    }

    #[test]
    fn real_tcp_message_round_trip() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();
            let message = transport.receive().unwrap();

            transport.send(&message).unwrap();
        });

        let mut client = TcpTransport::connect(address).unwrap();

        let message = Envelope::new(Message::Ping {
            nonce: Uuid::new_v4(),
        });

        client.send(&message).unwrap();

        assert_eq!(client.receive().unwrap(), message);

        worker.join().unwrap();
    }

    #[test]
    fn teacher_and_student_exchange_identities() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let teacher = identity(DeviceRole::Teacher);
        let student = identity(DeviceRole::Student);

        let expected_teacher = teacher.clone();
        let expected_student = student.clone();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            let remote = transport.exchange_identity(&teacher).unwrap();

            assert_eq!(remote, expected_student);
        });

        let mut client = TcpTransport::connect(address).unwrap();

        let remote = client.exchange_identity(&student).unwrap();

        assert_eq!(remote, expected_teacher);

        worker.join().unwrap();
    }

    #[test]
    fn duplicate_installation_identity_is_rejected() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let local = identity(DeviceRole::Student);
        let duplicate = local.clone();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            assert!(transport.exchange_identity(&duplicate).is_err());
        });

        let mut client = TcpTransport::connect(address).unwrap();

        assert!(client.exchange_identity(&local).is_err());

        worker.join().unwrap();
    }

    #[test]
    fn heartbeat_measures_round_trip_time() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();
            let request = transport.receive().unwrap();

            transport.respond_to_ping(request).unwrap();
        });

        let mut client = TcpTransport::connect(address).unwrap();

        let latency = client.ping().unwrap();

        println!("TCP heartbeat: {:.3} ms", latency.as_secs_f64() * 1000.0);

        worker.join().unwrap();
    }

    #[test]
    fn incorrect_heartbeat_nonce_is_rejected() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            let request = transport.receive().unwrap();

            let Message::Ping { nonce } = request.message else {
                panic!("Expected ping");
            };

            let mut wrong_nonce = Uuid::new_v4();

            while wrong_nonce == nonce {
                wrong_nonce = Uuid::new_v4();
            }

            transport
                .send(&Envelope::new(Message::Pong { nonce: wrong_nonce }))
                .unwrap();
        });

        let mut client = TcpTransport::connect(address).unwrap();

        assert!(client.ping().is_err());

        worker.join().unwrap();
    }

    #[test]
    fn unexpected_heartbeat_response_is_rejected() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            transport.receive().unwrap();

            transport.send(&Envelope::new(Message::Goodbye)).unwrap();
        });

        let mut client = TcpTransport::connect(address).unwrap();

        assert!(client.ping().is_err());

        worker.join().unwrap();
    }

    #[test]
    fn graceful_disconnect_sends_goodbye() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            assert_eq!(transport.receive().unwrap().message, Message::Goodbye,);

            assert!(transport.receive().is_err());
        });

        let mut client = TcpTransport::connect(address).unwrap();

        client.disconnect().unwrap();

        assert!(client.receive().is_err());

        worker.join().unwrap();
    }

    #[test]
    fn abrupt_disconnect_is_detected() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            assert!(transport.receive().is_err());
        });

        let client = TcpTransport::connect(address).unwrap();

        drop(client);

        worker.join().unwrap();
    }

    #[test]
    fn malformed_frame_invalidates_transport() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            assert!(transport.receive().is_err());

            let error = transport.receive().unwrap_err();

            assert_eq!(error.kind(), io::ErrorKind::NotConnected,);
        });

        let mut client = TcpStream::connect(address).unwrap();

        client.write_all(&u32::MAX.to_be_bytes()).unwrap();

        worker.join().unwrap();
    }

    #[test]
    fn multiple_heartbeats_share_one_connection() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let mut transport = listener.accept().unwrap();

            for _ in 0..10 {
                let request = transport.receive().unwrap();

                transport.respond_to_ping(request).unwrap();
            }
        });

        let mut client = TcpTransport::connect(address).unwrap();

        for _ in 0..10 {
            client.ping().unwrap();
        }

        worker.join().unwrap();
    }

    #[test]
    fn listener_accepts_successive_connections() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            for _ in 0..3 {
                let mut transport = listener.accept().unwrap();

                let request = transport.receive().unwrap();

                transport.respond_to_ping(request).unwrap();
            }
        });

        for _ in 0..3 {
            let mut client = TcpTransport::connect(address).unwrap();

            client.ping().unwrap();
        }

        worker.join().unwrap();
    }

    #[test]
    fn peer_address_is_available() {
        let listener = listener();
        let address = listener.local_address().unwrap();

        let worker = thread::spawn(move || {
            let transport = listener.accept().unwrap();

            assert!(transport.peer_address().unwrap().ip().is_loopback());
        });

        let client = TcpTransport::connect(address).unwrap();

        assert_eq!(client.peer_address().unwrap(), address);

        worker.join().unwrap();
    }
}

use std::env;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

const PORT: u16 = 47821;
const TIMEOUT: Duration = Duration::from_secs(5);

fn address() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], PORT))
}

fn configure_stream(stream: &TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.set_nodelay(true)?;

    Ok(())
}

fn run_student() -> io::Result<()> {
    let listener = TcpListener::bind(address())?;

    println!("[EDUNEX] Modo estudiante de prueba");
    println!("[RED] Escuchando en {}", address());
    println!("[RED] Esperando una conexion...");

    let (mut stream, peer) = listener.accept()?;

    configure_stream(&stream)?;

    println!("[RED] Conexion recibida desde {peer}");

    let mut request = [0u8; 4];

    stream.read_exact(&mut request)?;

    if &request != b"PING" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Mensaje inesperado",
        ));
    }

    println!("[RX] PING");

    stream.write_all(b"PONG")?;

    println!("[TX] PONG");
    println!("[OK] Prueba completada");

    Ok(())
}

fn run_teacher() -> io::Result<()> {
    println!("[EDUNEX] Modo docente de prueba");
    println!("[RED] Conectando con {}", address());

    let mut stream = TcpStream::connect_timeout(&address(), TIMEOUT)?;

    configure_stream(&stream)?;

    println!("[OK] Conexion establecida");

    let start = Instant::now();

    stream.write_all(b"PING")?;

    println!("[TX] PING");

    let mut response = [0u8; 4];

    stream.read_exact(&mut response)?;

    if &response != b"PONG" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Respuesta inesperada",
        ));
    }

    let elapsed = start.elapsed();

    println!("[RX] PONG");
    println!(
        "[RED] Tiempo de respuesta: {:.3} ms",
        elapsed.as_secs_f64() * 1000.0
    );

    println!("[OK] Comunicacion bidireccional verificada");

    Ok(())
}

fn main() -> io::Result<()> {
    match env::args().nth(1).as_deref() {
        Some("student") => run_student(),
        Some("teacher") => run_teacher(),
        _ => {
            println!("Edunex - POC-02");
            println!("Uso:");
            println!("  cargo run -- student");
            println!("  cargo run -- teacher");

            Ok(())
        }
    }
}

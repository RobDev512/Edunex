use mdns_sd::{IfKind, ServiceDaemon, ServiceEvent, ServiceInfo};

use std::env;
use std::error::Error;
use std::net::{IpAddr, Ipv4Addr, TcpListener};
use std::process;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SERVICE_TYPE: &str = "_edunex-test._tcp.local.";

type AppResult = Result<(), Box<dyn Error>>;

fn create_daemon(ip: Ipv4Addr) -> Result<ServiceDaemon, Box<dyn Error>> {
    let daemon = ServiceDaemon::new()?;

    daemon.disable_interface(IfKind::All)?;
    daemon.enable_interface(IfKind::Addr(IpAddr::V4(ip)))?;

    Ok(daemon)
}

fn run_student(ip: Ipv4Addr) -> AppResult {
    let daemon = create_daemon(ip)?;

    let listener = TcpListener::bind((ip, 0))?;
    let port = listener.local_addr()?.port();

    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();

    let identifier = format!("{}-{}", process::id(), timestamp);
    let instance = format!("Edunex-POC-{identifier}");
    let hostname = format!("edunex-poc-{identifier}.local.");

    let properties = [
        ("role", "student"),
        ("version", "0.1.0"),
        ("prototype", "true"),
    ];

    let service = ServiceInfo::new(
        SERVICE_TYPE,
        &instance,
        &hostname,
        ip.to_string().as_str(),
        port,
        &properties[..],
    )?;

    let fullname = service.get_fullname().to_string();

    daemon.register(service)?;

    println!("[EDUNEX] Modo estudiante de prueba");
    println!("[MDNS] Servicio registrado");
    println!("[MDNS] Nombre: {instance}");
    println!("[RED] IP local: {ip}");
    println!("[RED] Puerto: {port}");
    println!("[MDNS] Anuncio activo durante 60 segundos");

    thread::sleep(Duration::from_secs(60));

    let result = daemon.unregister(&fullname)?;

    let _ = result.recv_timeout(Duration::from_secs(3));

    let shutdown = daemon.shutdown()?;

    let _ = shutdown.recv_timeout(Duration::from_secs(3));

    drop(listener);

    println!("[OK] Servicio retirado");

    Ok(())
}

fn run_teacher(ip: Ipv4Addr) -> AppResult {
    let daemon = create_daemon(ip)?;
    let receiver = daemon.browse(SERVICE_TYPE)?;

    println!("[EDUNEX] Modo docente de prueba");
    println!("[MDNS] Buscando equipos Edunex...");
    println!("[RED] Interfaz local: {ip}");

    let start = Instant::now();
    let mut found = false;

    while start.elapsed() < Duration::from_secs(20) {
        if let Ok(ServiceEvent::ServiceResolved(service)) =
            receiver.recv_timeout(Duration::from_secs(1))
        {
            let addresses = service.get_addresses_v4();

            if addresses.is_empty() {
                continue;
            }

            println!("\n[OK] Equipo descubierto");
            println!("[MDNS] Servicio: {:?}", service.get_fullname());
            println!("[MDNS] Host: {:?}", service.get_hostname());
            println!("[RED] Direcciones: {:?}", addresses);
            println!("[RED] Puerto: {}", service.get_port());
            println!("[SEGURIDAD] Identidad aun no autenticada");

            found = true;

            break;
        }
    }

    daemon.stop_browse(SERVICE_TYPE)?;

    let shutdown = daemon.shutdown()?;

    let _ = shutdown.recv_timeout(Duration::from_secs(3));

    if found {
        println!("[OK] Descubrimiento automatico verificado");
    } else {
        println!("[AVISO] No se encontraron equipos");
    }

    Ok(())
}

fn main() -> AppResult {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        println!("Edunex - POC-03");
        println!("Uso:");
        println!("  cargo run -- student <ip-local>");
        println!("  cargo run -- teacher <ip-local>");

        return Ok(());
    }

    let ip: Ipv4Addr = args[2].parse()?;

    match args[1].as_str() {
        "student" => run_student(ip),
        "teacher" => run_teacher(ip),
        _ => {
            println!("Modo desconocido");

            Ok(())
        }
    }
}

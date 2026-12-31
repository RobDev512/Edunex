use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use xcap::Monitor;

type AppResult<T> = Result<T, Box<dyn Error>>;

const TEST_DURATION: Duration = Duration::from_secs(5);

fn read_input(prompt: &str) -> io::Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;

    let mut input = String::new();

    io::stdin().read_line(&mut input)?;

    Ok(input.trim().to_string())
}

fn main() -> AppResult<()> {
    println!("EDUNEX - POC-05");
    println!("Captura local de pantalla");
    println!("No se transmitiran imagenes por la red.");
    println!();

    let save_preview = env::args().any(|arg| arg == "--preview");

    let monitors = Monitor::all()?;

    if monitors.is_empty() {
        return Err(io::Error::other("No se encontraron monitores").into());
    }

    println!("[SISTEMA] Monitores disponibles:");

    for (index, monitor) in monitors.iter().enumerate() {
        println!(
            "  [{}] {} | {}x{} | {:.1} Hz",
            index,
            monitor.name()?,
            monitor.width()?,
            monitor.height()?,
            monitor.frequency()?,
        );
    }

    let index: usize = read_input("\nSelecciona un monitor: ")?.parse()?;

    let monitor = monitors
        .get(index)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Monitor no disponible"))?;

    println!("\n[CAPTURA] Monitor: {}", monitor.name()?);
    println!("[CAPTURA] Duracion aproximada: 5 segundos");
    println!("[CAPTURA] Vista previa en disco: {save_preview}");

    let confirmation = read_input("Escribe SI para autorizar la captura local: ")?;

    if !confirmation.eq_ignore_ascii_case("SI") {
        println!("[CANCELADO] No se capturo ninguna imagen.");

        return Ok(());
    }

    println!("\n[CAPTURA ACTIVA] Iniciando prueba...");

    let start = Instant::now();
    let frame_start = Instant::now();

    let first = monitor.capture_image()?;
    let first_elapsed = frame_start.elapsed();

    let (width, height) = first.dimensions();
    let frame_bytes = first.as_raw().len();

    let mut frames = 1u64;
    let mut total_capture_time = first_elapsed;
    let mut max_capture_time = first_elapsed;
    let mut total_bytes = frame_bytes as u64;

    while start.elapsed() < TEST_DURATION {
        let frame_start = Instant::now();

        let frame = monitor.capture_image()?;

        let elapsed = frame_start.elapsed();

        total_capture_time += elapsed;
        max_capture_time = max_capture_time.max(elapsed);
        total_bytes += frame.as_raw().len() as u64;

        frames += 1;
    }

    let duration = start.elapsed().as_secs_f64();
    let fps = frames as f64 / duration;

    let average_ms = total_capture_time.as_secs_f64() * 1000.0 / frames as f64;

    println!("\n[CAPTURA FINALIZADA]");
    println!();
    println!("========== RESULTADOS ==========");
    println!("Resolucion: {}x{}", width, height);
    println!("Frecuencia monitor: {:.1} Hz", monitor.frequency()?);
    println!("Fotogramas capturados: {frames}");
    println!("Duracion real: {:.3} s", duration);
    println!("Capturas por segundo: {:.2}", fps);
    println!("Tiempo medio por captura: {:.3} ms", average_ms);
    println!(
        "Tiempo maximo por captura: {:.3} ms",
        max_capture_time.as_secs_f64() * 1000.0
    );
    println!(
        "Tamano primer fotograma: {:.2} MiB",
        frame_bytes as f64 / 1_048_576.0
    );
    println!(
        "Datos procesados: {:.2} MiB",
        total_bytes as f64 / 1_048_576.0
    );
    println!("================================");

    if save_preview {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();

        let path = env::temp_dir().join(format!("edunex-poc-05-{timestamp}.png"));

        first.save(&path)?;

        println!("\n[IMAGEN] Vista previa local:");
        println!("{}", path.display());
    } else {
        println!("\n[PRIVACIDAD] No se guardaron capturas.");
    }

    println!("[OK] Prueba finalizada correctamente");

    Ok(())
}

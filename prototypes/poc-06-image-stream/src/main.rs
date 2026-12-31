use image::codecs::jpeg::{JpegDecoder, JpegEncoder};
use image::{DynamicImage, ImageDecoder, Rgb, RgbImage};

use std::error::Error;
use std::fs;
use std::io::{self, Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

type AppResult<T> = Result<T, Box<dyn Error>>;

const FRAMES: u32 = 30;
const JPEG_QUALITY: u8 = 75;
const MAX_FRAME_SIZE: usize = 4 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(10);

fn generate_image(width: u32, height: u32, frame: u32) -> RgbImage {
    let position = (frame * 17) % width;

    RgbImage::from_fn(width, height, |x, y| {
        let stripe = (x / 32 + y / 32) % 2;

        if x >= position && x < position + 40 {
            Rgb([245, 158, 11])
        } else if stripe == 0 {
            Rgb([(x * 255 / width) as u8, (y * 255 / height) as u8, 180])
        } else {
            Rgb([20, 35, 55])
        }
    })
}

fn configure_socket(stream: &TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.set_nodelay(true)?;

    Ok(())
}

fn receive_frames(
    mut stream: TcpStream,
    width: u32,
    height: u32,
) -> io::Result<Option<DynamicImage>> {
    let mut last_image = None;

    for _ in 0..FRAMES {
        let mut header = [0u8; 4];

        stream.read_exact(&mut header)?;

        let size = u32::from_be_bytes(header) as usize;

        if size == 0 || size > MAX_FRAME_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Tamano de imagen no permitido",
            ));
        }

        let mut payload = vec![0u8; size];

        stream.read_exact(&mut payload)?;

        let decoder = JpegDecoder::new(Cursor::new(payload)).map_err(io::Error::other)?;

        if decoder.dimensions() != (width, height) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Resolucion inesperada",
            ));
        }

        let decoded = DynamicImage::from_decoder(decoder).map_err(io::Error::other)?;

        last_image = Some(decoded);

        stream.write_all(b"OK")?;
        stream.flush()?;
    }

    Ok(last_image)
}

fn run_profile(name: &str, width: u32, height: u32, target_fps: u32) -> AppResult<()> {
    println!("\n[PERFIL] {name}");
    println!("[IMAGEN] {width}x{height}");

    let listener = TcpListener::bind("127.0.0.1:0")?;

    let mut sender = TcpStream::connect_timeout(&listener.local_addr()?, TIMEOUT)?;

    let (receiver, _) = listener.accept()?;

    configure_socket(&sender)?;
    configure_socket(&receiver)?;

    let worker = thread::spawn(move || receive_frames(receiver, width, height));

    let mut compressed_bytes = 0usize;
    let mut encoding_time = Duration::ZERO;
    let mut roundtrip_time = Duration::ZERO;

    let start = Instant::now();

    for frame in 0..FRAMES {
        let image = generate_image(width, height, frame);

        let encode_start = Instant::now();

        let mut jpeg = Vec::new();

        JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY).encode_image(&image)?;

        encoding_time += encode_start.elapsed();

        if jpeg.is_empty() || jpeg.len() > MAX_FRAME_SIZE {
            return Err(io::Error::other("JPEG demasiado grande").into());
        }

        compressed_bytes += jpeg.len();

        let network_start = Instant::now();

        sender.write_all(&(jpeg.len() as u32).to_be_bytes())?;
        sender.write_all(&jpeg)?;
        sender.flush()?;

        let mut response = [0u8; 2];

        sender.read_exact(&mut response)?;

        if &response != b"OK" {
            return Err(io::Error::other("Respuesta inesperada").into());
        }

        roundtrip_time += network_start.elapsed();
    }

    let duration = start.elapsed().as_secs_f64();

    let preview = worker
        .join()
        .map_err(|_| io::Error::other("Fallo del receptor"))??;

    let raw_size = width as f64 * height as f64 * 3.0;
    let average_size = compressed_bytes as f64 / FRAMES as f64;
    let reduction = 100.0 * (1.0 - average_size / raw_size);

    let estimated_mbps = average_size * 8.0 * target_fps as f64 / 1_000_000.0;

    println!("[OK] Fotogramas recibidos: {FRAMES}/{FRAMES}");
    println!("Calidad JPEG: {JPEG_QUALITY}");
    println!("Tamano RGB original: {:.2} KiB", raw_size / 1024.0);
    println!("Tamano JPEG medio: {:.2} KiB", average_size / 1024.0);
    println!("Reduccion de tamano: {:.2}%", reduction);

    println!(
        "Tiempo medio de codificacion: {:.3} ms",
        encoding_time.as_secs_f64() * 1000.0 / FRAMES as f64
    );

    println!(
        "Tiempo medio TCP + decodificacion + ACK: {:.3} ms",
        roundtrip_time.as_secs_f64() * 1000.0 / FRAMES as f64
    );

    println!(
        "Rendimiento secuencial local: {:.2} FPS",
        FRAMES as f64 / duration
    );

    println!(
        "Ancho de banda estimado a {target_fps} FPS: {:.3} Mbps",
        estimated_mbps
    );

    if let Some(image) = preview {
        fs::create_dir_all("target/poc-preview")?;

        let path = format!("target/poc-preview/{width}x{height}.png");

        image.save(&path)?;

        println!("[IMAGEN] {path}");
    }

    Ok(())
}

fn main() -> AppResult<()> {
    println!("EDUNEX - POC-06");
    println!("Compresion y transmision local de imagenes");
    println!("Se utilizan exclusivamente imagenes sinteticas.");

    run_profile("Miniaturas", 320, 180, 1)?;
    run_profile("HD", 1280, 720, 30)?;
    run_profile("Full HD", 1920, 1080, 30)?;

    println!("\n[OK] 3/3 perfiles verificados");

    Ok(())
}

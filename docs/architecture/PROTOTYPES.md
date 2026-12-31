# Edunex - Validación de prototipos técnicos

Fecha: 30 de diciembre de 2026.

Estado: siete prototipos iniciales completados.

## POC-01 - Aplicación de escritorio

- Tauri 2.13.1.
- Rust 1.100.1.
- React y TypeScript.
- Vite 8.4.6.
- Compilación y ejecución correctas en Windows.
- Comunicación frontend-backend verificada.

## POC-02 - Comunicación local

- Comunicación bidireccional mediante TCP.
- Intercambio PING/PONG correcto.
- Tiempo observado: 0.156 ms en localhost.
- Compilación y Clippy correctos.

## POC-03 - Descubrimiento automático

- Biblioteca mdns-sd 0.21.7.
- Uso de mDNS y DNS-SD.
- Descubrimiento de nombre, dirección IP y puerto.
- Selección de interfaz de red para la prueba.
- Sin configuración manual del punto de conexión remoto.
- Validado dentro de una misma computadora.

## POC-04 - Seguridad

- Rustls 0.23.49.
- AWS-LC 1.20.0.
- rcgen 0.14.12.
- Autenticación mutua mediante TLS 1.3.
- Certificado autorizado aceptado.
- Certificado desconocido rechazado.
- Conexión sin certificado rechazada.
- Identidad incorrecta del servidor rechazada.
- Cuatro de cuatro pruebas superadas.
- Compilación y Clippy sin advertencias.

## POC-05 - Captura de pantalla

- XCap 0.11.0.
- Enumeración de dos monitores Full HD.
- Frecuencias detectadas: 144 Hz y 180 Hz.
- Captura autorizada del monitor de 144 Hz.

| Medición | Prueba 1 | Prueba 2 |
|---|---:|---:|
| Resolución | 1920x1080 | 1920x1080 |
| Capturas | 180 | 176 |
| Capturas por segundo | 35.90 | 35.04 |
| Tiempo medio | 27.570 ms | 28.263 ms |
| Tiempo máximo | 43.643 ms | 35.784 ms |

La captura aislada no equivale al rendimiento final
de transmisión de vídeo.

XCap se mantiene como candidato de captura inicial.

## POC-06 - Compresión y transmisión

- Biblioteca image 0.25.10.
- JPEG con calidad 75.
- Imágenes sintéticas.
- 90 de 90 fotogramas recibidos correctamente.
- Transporte TCP local sin cifrado en este prototipo aislado.

| Resolución | JPEG medio | Reducción | FPS secuenciales |
|---|---:|---:|---:|
| 320x180 | 5.03 KiB | 97.02% | 754.57 |
| 1280x720 | 45.59 KiB | 98.31% | 54.47 |
| 1920x1080 | 93.37 KiB | 98.46% | 25.14 |

Estimaciones del contenido comprimido:

- Miniaturas a 1 FPS: 0.041 Mbps.
- HD a 30 FPS: 11.204 Mbps.
- Full HD a 30 FPS: 22.947 Mbps.

JPEG se mantiene como candidato para miniaturas.

Para la visualización individual se evaluarán métodos
de codificación de vídeo con mayor eficiencia.

## POC-07 - Reconexión

- Cambio real de puerto TCP.
- Punto de conexión anterior no disponible.
- Redescubrimiento simulado.
- Reconexión mediante TLS 1.3.
- Equipo impostor con el mismo nombre rechazado.
- Tres de tres pruebas superadas.
- Compilación y Clippy correctos.

## Conclusiones

Los siete prototipos demuestran la viabilidad inicial
de los componentes técnicos seleccionados.

Se conserva la arquitectura de aplicación unificada
con modos docente y estudiante.

Las conexiones deberán utilizar descubrimiento LAN,
identidades persistentes y autorización criptográfica.

## Validaciones pendientes de integración

- Funcionamiento entre computadoras físicas.
- Cambios reales de dirección IP mediante DHCP.
- Restricciones de multicast y segmentación de redes.
- Autenticación persistente y revocación de dispositivos.
- Captura visible y autorizada de pantallas.
- Transmisión simultánea de múltiples equipos.
- Consumo de CPU, GPU, memoria y ancho de banda.
- Rendimiento real de visualización individual.
- Integración de las cuentas locales del docente.
- Instalación y funcionamiento en el aula.

Los prototipos no constituyen una versión
distribuible ni una auditoría completa de seguridad.

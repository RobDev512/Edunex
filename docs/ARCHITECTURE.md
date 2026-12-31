# Edunex — Arquitectura general

## 1. Información

- Revisión: 0.1.
- Estado: Diseño técnico preliminar.
- Arquitectura: Modular.
- Plataforma inicial: Windows x64.
- Aplicación: Tauri 2, React y TypeScript.
- Motor principal: Rust.

## 2. Modelo de aplicación

Edunex se distribuirá mediante una aplicación unificada
y un único instalador.

Contará con dos modos:

- Docente.
- Estudiante.

El docente tendrá las responsabilidades administrativas
de Edunex.

No existirá una aplicación administrativa independiente.

## 3. Capas de arquitectura

### Presentación

React y TypeScript.

Responsabilidades:

- Interfaces de docente y estudiante.
- Configuración.
- Paneles de supervisión.
- Visualización de estados.
- Interacción con el usuario.

### Integración

Tauri 2.

Responsabilidades:

- Ejecución como aplicación de escritorio.
- Gestión de ventanas.
- Integración con Windows.
- Comunicación IPC entre interfaz y backend.

### Motor

Rust.

Responsabilidades:

- Conectividad.
- Autenticación.
- Autorización.
- Procesamiento de mensajes.
- Captura de pantallas.
- Configuración.
- Persistencia de datos.
- Gestión de recursos.

## 4. Módulos

| Módulo | Responsabilidad |
| --- | --- |
| apps/edunex | Aplicación gráfica unificada. |
| edunex-core | Tipos, configuración y lógica general. |
| edunex-network | Descubrimiento, sesiones de red y reconexión. |
| edunex-protocol | Contratos y procesamiento de mensajes. |
| edunex-security | Identidad, autenticación y autorización. |
| edunex-capture | Captura y procesamiento de pantallas. |

Se utilizará un Cargo Workspace para compartir los
componentes desarrollados en Rust.

Los módulos deberán evitar dependencias circulares.

## 5. Tecnologías principales

| Tecnología | Uso |
| --- | --- |
| Rust | Backend principal. |
| Tauri 2 | Aplicación de escritorio. |
| React | Interfaz gráfica. |
| TypeScript | Lógica de presentación. |
| Vite | Desarrollo y construcción frontend. |
| Tokio | Concurrencia y operaciones asíncronas. |
| Serde | Serialización de datos. |
| mdns-sd | Candidato para descubrimiento de servicios. |
| Rustls | Candidato para transporte seguro. |
| SQLite | Configuración y persistencia. |
| Argon2id | Hash seguro de contraseñas. |
| Windows DPAPI | Protección de secretos locales. |
| UUID | Identificación persistente. |
| Windows Graphics Capture | Candidato de captura. |
| DXGI Desktop Duplication | Candidato de captura. |
| JPEG | Candidato de compresión de miniaturas. |

Las versiones y licencias individuales se verificarán
antes de incorporar las dependencias.

## 6. Responsabilidades del modo docente

- Autenticación local.
- Configuración del aula.
- Descubrimiento de equipos.
- Emparejamiento autorizado.
- Supervisión mediante miniaturas.
- Visualización individual.
- Mensajería.
- Gestión de operaciones de aula.
- Administración de cuentas y configuraciones.

## 7. Responsabilidades del modo estudiante

- Mostrar el estado de conexión.
- Anunciar disponibilidad cuando se encuentre habilitado.
- Establecer conexiones autorizadas.
- Mostrar indicadores de supervisión.
- Gestionar la captura de pantalla autorizada.
- Recibir instrucciones y mensajes.
- Ejecutar operaciones expresamente permitidas.

Para el MVP, se priorizará la ejecución de sus funciones
en la sesión interactiva del usuario.

Podrá funcionar mediante la bandeja del sistema sin
mantener una ventana abierta continuamente.

No se plantea inicialmente un servicio privilegiado
del sistema para capturar escritorios.

## 8. Persistencia

Se propone SQLite para almacenar:

- Perfiles locales.
- Preferencias.
- Aulas.
- Identificación de dispositivos.
- Relaciones de confianza.
- Configuración de la aplicación.

Las credenciales y secretos deberán protegerse
mediante mecanismos específicos.

No se almacenarán las contraseñas originales.

Las capturas de pantalla permanecerán en memoria
durante las sesiones de supervisión normales.

## 9. Modelo de captura

Se realizará una evaluación de Windows Graphics Capture
y DXGI Desktop Duplication.

La captura solamente se habilitará durante operaciones
autorizadas y visibles.

No se intentará acceder a escritorios protegidos,
contenido protegido ni pantallas de otras sesiones
sin permisos correspondientes.

## 10. Perfiles de transmisión

### Supervisión general

- Resolución inicial: 320 x 180.
- Frecuencia inicial: 1 FPS.
- Compresión candidata: JPEG.
- Calidad adaptable.
- Colas limitadas.
- Descarte de imágenes antiguas.

### Visualización individual

- Resolución inicial: 720p.
- Frecuencia objetivo inicial: hasta 30 FPS.
- Frecuencia configurable.
- Mayor prioridad que las miniaturas.
- Evaluación posterior de códecs de video.

### Frecuencias objetivo

- Automática.
- Máxima frecuencia disponible.
- 5 FPS.
- 10 FPS.
- 15 FPS.
- 30 FPS.
- 60 FPS.
- 90 FPS.
- 120 FPS.
- 144 FPS.

Las frecuencias avanzadas dependerán de los resultados
de rendimiento.

Los cuadros de video no deberán bloquear los mensajes
de control o las operaciones de desconexión.

## 11. Seguridad de la interfaz

El frontend no será una fuente de autorización.

El backend verificará la sesión, el rol y los permisos
antes de ejecutar operaciones sensibles.

Las capacidades IPC de Tauri se limitarán a las
operaciones necesarias.

Los contenidos remotos no tendrán acceso arbitrario
a las operaciones nativas de Edunex.

## 12. Prototipos requeridos

- POC-01: Compilación y ejecución de Tauri.
- POC-02: Comunicación local entre dos instancias.
- POC-03: Descubrimiento LAN.
- POC-04: Identidad, emparejamiento y transporte seguro.
- POC-05: Captura local autorizada en Windows.
- POC-06: Transmisión y visualización de imágenes de prueba.
- POC-07: Reconexión después de interrupciones.

Los primeros prototipos de comunicación utilizarán
mensajes e imágenes de prueba, no pantallas ajenas.

## 13. Referencias

https://v2.tauri.app/security/
https://docs.rs/tokio/latest/tokio/
https://docs.rs/mdns-sd/latest/mdns_sd/
https://docs.rs/rustls/latest/rustls/
https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/desktop-dup-api

## 14. Estado

Arquitectura preliminar documentada.

La viabilidad de los componentes requiere implementación,
compilación y pruebas.

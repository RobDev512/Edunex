# Registro de cambios

## En desarrollo - 0.1.0

### Planificación e investigación

- Definición del alcance inicial de Edunex.
- Investigación de NetSupport School, Veyon y RustDesk.
- Diseño de la arquitectura técnica.
- Definición de requisitos funcionales y no funcionales.

### Prototipos

- Aplicación de escritorio con Tauri.
- Comunicación TCP local.
- Descubrimiento mediante mDNS.
- Autenticación mutua mediante TLS 1.3.
- Captura local de pantalla.
- Compresión y transmisión de imágenes sintéticas.
- Reconexión segura ante cambios de punto de conexión.

### Interfaz

- Selección preliminar de modos.
- Panel docente con datos simulados.
- Interfaz de estado del estudiante.
- Temas claro y oscuro.
- Cuadrícula y lista de equipos.
- Panel lateral contraíble.
- Menús, animaciones y diseño adaptable.
- Indicador real de disponibilidad del almacenamiento.
- Control de selección de textos para una experiencia de escritorio.
- Conservación de la selección en campos editables.

### Núcleo

- Workspace de Cargo.
- Cinco crates compartidos.
- Protección de contraseñas mediante Argon2id.
- Almacenamiento local mediante SQLite.
- Migraciones del esquema.
- Creación inicial de cuentas docentes.
- Validación de credenciales.
- Persistencia de perfiles locales.

### Integracion del almacenamiento

- Integración de edunex-core con Tauri.
- Base de datos SQLite persistente para desarrollo.
- Gestión centralizada de la conexión mediante Mutex.
- Comando de consulta del estado del almacenamiento.
- Capa de servicios tipada en TypeScript.
- Hook de React para gestionar el estado del almacenamiento.
- Separación del almacenamiento experimental y de producción.
- Bloqueo de la inicialización de producción hasta disponer de almacenamiento protegido.

### Calidad

- Veintiuna pruebas automatizadas superadas localmente.
- Validación de compilación y Clippy en desarrollo y release.
- Validación visual de la integración React-Rust.
- Verificación mediante Rustfmt y Clippy.
- Script de comprobación general.
- Configuración inicial de integración continua.

### Planificacion futura

- Instalación personalizada en unidades compatibles.
- Centralización segura de los archivos propios.
- Migración autorizada entre unidades con recuperación ante fallos.
- Evaluación futura de distribuciones portable y MSIX.
- Edunex Remote como aplicación móvil complementaria prevista para la versión 1.1.0.

La versión 0.1.0 todavía no ha sido publicada.

## Windows installation security foundation

### Windows installation security foundation

- Added administrator-authorized laboratory provisioning.
- Added native Windows security descriptor and ACL validation.
- Added protected handle-based configuration loading.
- Added structural installation path and NTFS volume checks.
- Validated 32 automated security tests and 5 laboratory tests.
- Documented remaining production security requirements.
- Preserved independent development profiles.

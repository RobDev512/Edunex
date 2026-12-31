# Edunex

Edunex es una aplicación de escritorio de código abierto
orientada a la administración de aulas de informática.

Su objetivo es facilitar la supervisión, comunicación y
gestión de equipos educativos mediante una red local.

## Objetivos

- Aplicación unificada con modos docente y estudiante.
- Administración de aulas y equipos.
- Descubrimiento automático mediante LAN.
- Compatibilidad con direcciones IP dinámicas.
- Funcionamiento sin conexión obligatoria a Internet.
- Autenticación local y comunicaciones protegidas.
- Supervisión autorizada de pantallas.
- Interfaz adaptable con temas claro y oscuro.

## Tecnologías

- Rust.
- Tauri 2.
- React.
- TypeScript.
- Vite.
- SQLite.
- Argon2id.

## Plataforma inicial

Windows x64.

## Estado del proyecto

Versión de desarrollo: 0.1.0.

Edunex se encuentra en desarrollo activo.
La interfaz inicial, el almacenamiento local y las
funciones de protección de contraseñas están implementados.

Las funcionalidades de red, autorización de dispositivos,
sesiones persistentes y transmisión de pantallas todavía
requieren integración y validación.

No se recomienda utilizar esta versión en un aula real.

## Desarrollo

Requisitos:

- Rust y Cargo.
- Node.js 24.
- npm.
- PowerShell 7.
- Microsoft Visual C++ Build Tools.
- Microsoft Edge WebView2.

Instalar las dependencias del frontend:

    cd apps/edunex
    npm ci

Ejecutar la aplicación:

    npm run tauri dev

Desde la raíz del repositorio, ejecutar las verificaciones:

    pwsh -NoProfile -File ./scripts/check.ps1

## Documentación

- [Roadmap](ROADMAP.md)
- [Definición del proyecto](docs/PROJECT.md)
- [Investigación técnica](docs/research/)
- [Arquitectura](docs/architecture/)
- [Registro de cambios](CHANGELOG.md)
- [Contribuciones](CONTRIBUTING.md)
- [Seguridad](SECURITY.md)

## Licencia

GNU General Public License v3.0 only (GPL-3.0-only).

Consulta el archivo LICENSE.

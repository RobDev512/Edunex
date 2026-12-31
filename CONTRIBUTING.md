# Contribuir a Edunex

## Desarrollo

Edunex mantiene una arquitectura modular basada en Rust,
Tauri, React y TypeScript.

El desarrollo debe respetar las decisiones establecidas
en ROADMAP.md y docs/PROJECT.md.

## Cambios de código

- Mantener responsabilidades separadas entre módulos.
- Evitar dependencias innecesarias.
- Documentar decisiones arquitectónicas importantes.
- Incorporar pruebas para funcionalidades nuevas.
- Mantener compatibilidad con los formatos de almacenamiento.
- No exponer credenciales ni información privada.

## Verificación

Antes de integrar cambios, ejecutar desde la raíz:

    pwsh -NoProfile -File ./scripts/check.ps1

No desactivar advertencias o pruebas para ocultar errores.

## Commits

Utilizar mensajes descriptivos y cambios coherentes.

Ejemplos:

- feat: implement local account storage
- fix: correct classroom discovery
- docs: update architecture decisions
- test: validate device reconnection

## Licencia

Las contribuciones deben ser compatibles con la licencia
GPL-3.0-only de Edunex.

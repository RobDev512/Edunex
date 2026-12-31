# Edunex — Roadmap

> Open Source Classroom Management

## 1. Planificación general

- Estado: Predevelopment.
- Fecha de inicio: 30 de diciembre de 2026.
- Primera entrega objetivo: 6 de enero de 2027.
- Fecha límite de referencia: 11 de enero de 2027.
- Plataforma inicial: Windows x64.
- Metodología: desarrollo incremental e iterativo.

Las fechas representan objetivos de entrega, no garantías.
El avance se determina por resultados funcionales y no por
duraciones fijas asignadas a cada etapa.

## 2. Roadmap maestro

### Etapa 00 — Preparación inicial

- [x] Definir el nombre del proyecto.
- [x] Crear la identidad visual.
- [x] Crear los recursos gráficos.
- [x] Seleccionar las tecnologías principales.
- [x] Crear la estructura de carpetas y archivos.
- [x] Instalar las herramientas de desarrollo.
- [x] Validar la compilación nativa de Rust.

### Etapa 01 — Formulación del proyecto

- [x] Formalizar el roadmap maestro.
- [x] Definir la descripción y origen del proyecto.
- [x] Establecer la problemática y justificación.
- [x] Definir el propósito y los objetivos.
- [x] Identificar usuarios y escenarios de uso.
- [x] Investigar NetSupport School.
- [x] Investigar Veyon.
- [x] Investigar RustDesk.
- [x] Comparar las soluciones existentes.
- [x] Crear el catálogo general de funcionalidades.
- [x] Establecer prioridades y alcance del MVP.
- [x] Definir los requisitos funcionales.
- [x] Definir los requisitos no funcionales.
- [x] Seleccionar la licencia de código abierto.
- [x] Establecer los criterios de éxito.

### Etapa 02 — Arquitectura e ingeniería

- [x] Diseñar la arquitectura general.
- [x] Definir las responsabilidades de los modos docente y estudiante.
- [x] Definir los módulos y crates compartidos.
- [x] Diseñar el descubrimiento automático de equipos.
- [x] Diseñar el protocolo de comunicación.
- [x] Diseñar la identidad persistente de dispositivos.
- [x] Diseñar la autenticación y el emparejamiento.
- [x] Definir el cifrado de las comunicaciones.
- [x] Definir permisos, privacidad y auditoría.
- [x] Diseñar la captura y transmisión de pantallas.
- [x] Diseñar la reconexión y recuperación ante fallos.
- [x] Realizar prototipos técnicos de viabilidad.
- [x] Documentar las decisiones arquitectónicas.

### Etapa 03 — Diseño de experiencia e interfaces

- [ ] Definir el sistema de diseño visual.
- [x] Diseñar la interfaz del modo docente.
- [x] Diseñar la interfaz del modo estudiante.
- [x] Diseñar el panel de administración del aula.
- [x] Diseñar la cuadrícula de equipos.
- [ ] Diseñar los flujos de conexión y emparejamiento.
- [ ] Diseñar estados, alertas y mensajes.
- [x] Revisar los prototipos de interfaces.

### Etapa 04 — Inicialización del desarrollo

- [x] Inicializar Git.
- [ ] Configurar el repositorio de GitHub.
- [x] Configurar el workspace de Cargo.
- [x] Inicializar la aplicación unificada Edunex.
- [ ] Implementar la estructura de modos de funcionamiento.
- [x] Inicializar los crates compartidos.
- [x] Configurar herramientas de calidad de código.
- [x] Configurar pruebas automatizadas.
- [ ] Configurar integración continua.
- [x] Validar la compilación de Edunex.

### Etapa 05 — Núcleo de comunicación

- [ ] Implementar el descubrimiento automático en LAN sin exigir IP estáticas.
- [ ] Implementar la identificación persistente.
- [ ] Implementar el emparejamiento autorizado.
- [ ] Implementar conexiones autenticadas y cifradas.
- [ ] Implementar el protocolo de mensajes.
- [ ] Implementar la detección de disponibilidad.
- [ ] Implementar la reconexión automática.
- [ ] Validar la comunicación entre varios equipos.

### Etapa 06 — Producto mínimo viable

- [ ] Implementar el panel principal del docente.
- [ ] Implementar la visualización de equipos conectados.
- [ ] Implementar la captura de pantalla.
- [ ] Implementar la transmisión de miniaturas.
- [ ] Implementar la visualización individual.
- [ ] Implementar la mensajería básica.
- [ ] Implementar el bloqueo y desbloqueo autorizado.
- [ ] Implementar indicadores visibles de supervisión.
- [ ] Implementar la gestión básica de aulas.
- [ ] Validar el MVP en una red local.

### Etapa 07 — Funcionalidades avanzadas

- [ ] Implementar asistencia y control remoto autorizado.
- [ ] Implementar la demostración de pantalla del docente.
- [ ] Implementar la transferencia de archivos.
- [ ] Implementar la distribución de trabajos.
- [ ] Implementar la recolección de trabajos.
- [ ] Implementar grupos de estudiantes.
- [ ] Evaluar la administración de aplicaciones.
- [ ] Evaluar las restricciones de navegación.
- [ ] Evaluar herramientas adicionales de aula.

### Etapa 08 — Validación y optimización

- [ ] Realizar pruebas unitarias.
- [ ] Realizar pruebas de integración.
- [ ] Realizar pruebas de seguridad y privacidad.
- [ ] Medir el consumo de CPU y RAM.
- [ ] Medir el consumo de ancho de banda.
- [ ] Optimizar la transmisión de pantallas.
- [ ] Evaluar múltiples conexiones simultáneas.
- [ ] Probar cambios de IP y desconexiones.
- [ ] Realizar pruebas piloto autorizadas.
- [ ] Recopilar retroalimentación.
- [ ] Corregir los problemas identificados.

### Etapa 09 — Distribución y lanzamiento

- [ ] Crear el instalador unificado de Edunex.
- [ ] Validar la configuración de ambos modos durante la instalación.
- [ ] Documentar la instalación y configuración.
- [ ] Crear los manuales de usuario.
- [ ] Preparar la documentación del repositorio.
- [ ] Publicar versiones de prueba.
- [ ] Resolver errores previos al lanzamiento.
- [ ] Publicar la primera versión utilizable.
- [ ] Publicar la primera versión estable.

### Etapa 10 — Evolución y mantenimiento

- [ ] Gestionar reportes de errores.
- [ ] Publicar actualizaciones de seguridad.
- [ ] Incorporar mejoras de rendimiento.
- [ ] Incorporar nuevas funcionalidades.
- [ ] Evaluar la compatibilidad multiplataforma.
- [ ] Gestionar contribuciones de la comunidad.

## 3. Bloques de desarrollo

| Bloque | Etapas | Objetivo |
| --- | --- | --- |
| A | 01-03 | Formulación, arquitectura y diseño. |
| B | 04-05 | Inicialización y comunicación. |
| C | 06 | Producto mínimo viable. |
| D | 07 | Funcionalidades avanzadas prioritarias. |
| E | 08-09 | Validación, distribución y entrega. |
| F | 10 | Evolución y mantenimiento. |

Los bloques pueden superponerse cuando sus dependencias
lo permitan. No es necesario esperar al siguiente día
para comenzar un nuevo bloque.

Las pruebas y la seguridad se consideran actividades
transversales durante todo el desarrollo.

## 4. Prioridades de desarrollo

### P0 — Indispensables

- Aplicación unificada con modos docente y estudiante.
- Cuentas locales de docente con permisos administrativos.
- Inicio de sesión y persistencia configurable.
- Selector de cuentas recordadas.
- Administración y eliminación de cuentas locales.
- Protección del cambio de modo.
- Descubrimiento automático de equipos.
- Identificación persistente de dispositivos.
- Emparejamiento y comunicación segura.
- Reconexión automática.
- Panel de equipos conectados.
- Supervisión simultánea mediante miniaturas.
- Visualización individual de pantallas.
- Mensajería.
- Bloqueo y desbloqueo autorizado.
- Indicadores visibles de supervisión.
- Instalador único para Windows.
- Configuración inicial sencilla.

### P1 — Funcionalidades prioritarias adicionales

- Asistencia y control remoto autorizado.
- Demostración de pantalla del docente.
- Transferencia de archivos.
- Organización de estudiantes por grupos.
- Distribución y recolección de trabajos.
- Configuración de calidad de transmisión.
- Modo de pantalla completa.

### P2 — Incorporaciones posteriores

- Restricciones de sitios web.
- Restricciones de aplicaciones.
- Encuestas y cuestionarios.
- Inventario de hardware y software.
- Reportes avanzados.
- Administración de múltiples aulas.
- Actualizaciones automáticas.
- Compatibilidad con otros sistemas operativos.

## 5. Hitos de versionado

| Versión | Hito |
| --- | --- |
| 0.0.1 | Foundation |
| 0.1.0 | Connectivity |
| 0.2.0 | Monitoring |
| 0.3.0 | Classroom |
| 0.4.0 | Beta |
| 0.5.0 | MVP |
| 0.6.0 | Remote Assistance |
| 0.7.0 | Advanced Classroom |
| 0.8.0 | Optimization |
| 0.9.0 | Public Beta |
| 1.0.0-rc.1 | Release Candidate |
| 1.0.0 | Stable Release |

El versionado podrá ajustarse conforme evolucione
el alcance del proyecto.

## 6. Objetivos de entrega

### 6 de enero de 2027

Objetivo principal: primera versión operativa.

- Comunicación segura entre equipos.
- Descubrimiento automático.
- Supervisión de pantallas.
- Herramientas básicas de gestión del aula.
- Instalación y configuración sencillas.

### Del 7 al 11 de enero de 2027

Margen de estabilización y ampliación.

- Corrección de errores.
- Optimización del rendimiento.
- Pruebas en condiciones reales.
- Incorporación de funcionalidades P1 según viabilidad.

### Después de la primera entrega

- Continuar con el roadmap maestro.
- Incorporar funcionalidades pendientes.
- Mejorar la estabilidad y seguridad.
- Preparar el lanzamiento estable.

## 7. Criterios generales de avance

- Las funcionalidades deben ser verificables.
- Los cambios importantes deben documentarse.
- Las pruebas deben realizarse durante el desarrollo.
- La seguridad y privacidad no deben sacrificarse
  para cumplir una fecha de entrega.
- La supervisión debe limitarse a equipos autorizados.
- La primera entrega requiere validación en equipos
  independientes y condiciones representativas del aula.
- Los problemas críticos deben resolverse antes de
  distribuir una versión para uso real.

---

Este roadmap es un documento vivo y se actualizará
conforme avance el desarrollo de Edunex.

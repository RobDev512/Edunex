# Edunex — Roadmap

> Open Source Classroom Management

## 1. Planificación general

- Estado: Desarrollo activo (fundamentos implementados).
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
- [x] Implementar la interfaz preliminar de bienvenida.
- [x] Implementar las interfaces preliminares de ambos modos.
- [x] Implementar el panel docente con datos simulados.
- [x] Implementar los temas claro, oscuro y automatico.
- [x] Implementar menus y panel lateral contraible.
- [x] Incorporar animaciones iniciales y movimiento reducido.
- [x] Controlar la seleccion de textos de la interfaz y conservar las excepciones editables.
- [ ] Implementar la barra de titulo personalizada.
- [ ] Preservar las funciones nativas de ventanas de Windows.
- [ ] Implementar la persistencia de preferencias visuales.
- [ ] Completar las animaciones y transiciones.
- [ ] Completar los flujos visuales de autenticacion.
- [ ] Completar el diseno definitivo de menus y herramientas.
- [ ] Validar accesibilidad, escalado DPI y multiples monitores.

### Etapa 04 — Inicialización del desarrollo

- [x] Inicializar Git.
- [x] Configurar el repositorio de GitHub.
- [x] Configurar el workspace de Cargo.
- [x] Inicializar la aplicación unificada Edunex.
- [ ] Implementar la estructura de modos de funcionamiento.
- [x] Inicializar los crates compartidos.
- [x] Configurar herramientas de calidad de código.
- [x] Configurar pruebas automatizadas.
- [x] Configurar integración continua.
- [x] Validar la compilación de Edunex.
- [x] Implementar el nucleo de almacenamiento SQLite.
- [x] Implementar el sistema inicial de migraciones.
- [x] Implementar el almacenamiento seguro de contrasenas.
- [x] Implementar la creacion inicial de cuentas en el backend.
- [x] Implementar la verificacion local de credenciales.
- [x] Validar la persistencia de cuentas.
- [x] Validar las pruebas iniciales de seguridad y almacenamiento.
- [x] Integrar SQLite con el backend de Tauri.
- [x] Implementar el almacenamiento persistente de desarrollo.
- [x] Administrar centralizadamente la conexion SQLite.
- [x] Implementar la comunicacion tipada entre React y Rust.
- [x] Implementar el indicador real de disponibilidad del almacenamiento.
- [ ] Proteger los archivos de configuracion y almacenamiento.
- [ ] Implementar la configuracion inicial autorizada.
- [ ] Implementar el registro inicial del docente.
- [ ] Implementar el inicio de sesion.
- [ ] Implementar sesiones autenticadas y revocables.
- [ ] Implementar la persistencia configurable de sesiones.
- [ ] Proteger los secretos locales mediante mecanismos del sistema operativo.
- [ ] Implementar el selector de cuentas recordadas.
- [ ] Implementar la administracion de cuentas docentes.
- [ ] Implementar el cierre de sesion y olvido de cuentas.
- [ ] Implementar la eliminacion autorizada de cuentas.
- [ ] Implementar la limitacion de intentos de autenticacion.
- [ ] Implementar la autorizacion de operaciones en el backend.
- [ ] Proteger el cambio entre los modos docente y estudiante.
- [ ] Implementar la recuperacion administrativa autorizada.
- [ ] Validar los flujos completos de autenticacion y permisos.

### Etapa 05 — Núcleo de comunicación

- [ ] Implementar el descubrimiento automático en LAN sin exigir IP estáticas.
- [ ] Implementar la identificación persistente.
- [ ] Implementar el emparejamiento autorizado.
- [ ] Implementar conexiones autenticadas y cifradas.
- [ ] Implementar el protocolo de mensajes.
- [ ] Implementar la detección de disponibilidad.
- [ ] Implementar la reconexión automática.
- [ ] Validar la comunicación entre varios equipos.
- [ ] Implementar la persistencia de identidad de instalaciones.
- [ ] Implementar la gestion de dispositivos autorizados.
- [ ] Implementar la persistencia de certificados y confianza.
- [ ] Implementar la revocacion de dispositivos vinculados.
- [ ] Implementar la validacion y versionado del protocolo.
- [ ] Implementar limites y validacion de mensajes.
- [ ] Implementar la recuperacion ante cambios reales de IP.
- [ ] Validar el rechazo de conexiones no autorizadas.
- [ ] Validar el descubrimiento en redes representativas del aula.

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
- [ ] Sustituir los datos simulados por dispositivos reales.
- [ ] Integrar los eventos de conexion con la interfaz docente.
- [ ] Integrar los estados reales con la interfaz estudiante.
- [ ] Implementar la captura autorizada de pantallas.
- [ ] Implementar la seleccion de equipos individuales y multiples.
- [ ] Implementar la gestion persistente de aulas y dispositivos.
- [ ] Implementar el inicio y fin de supervision autorizada.
- [ ] Implementar la recuperacion segura del bloqueo ante desconexiones.
- [ ] Validar el funcionamiento completo de los modos.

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
- [ ] Implementar la configuracion de calidad de imagen.
- [ ] Implementar la configuracion de frecuencia de cuadros.
- [ ] Implementar el modo de pantalla completa.
- [ ] Implementar el soporte de multiples monitores.
- [ ] Evaluar y validar la transmision a 60 FPS.
- [ ] Evaluar frecuencias de 90, 120 y 144 FPS.
- [ ] Implementar indicadores de rendimiento de transmision.
- [ ] Implementar las funciones de administracion de aplicaciones aprobadas.
- [ ] Implementar las restricciones de navegacion aprobadas.
- [ ] Implementar encuestas y cuestionarios.
- [ ] Implementar inventario de hardware y software.
- [ ] Implementar reportes avanzados.
- [ ] Implementar la administracion de multiples aulas.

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
- [ ] Medir el consumo de GPU.
- [ ] Evaluar la latencia de transmision.
- [ ] Evaluar la estabilidad durante sesiones prolongadas.
- [ ] Validar la supervision simultanea de hasta 30 equipos.
- [ ] Evaluar equipos con recursos limitados.
- [ ] Validar los permisos de todas las operaciones sensibles.
- [ ] Validar la privacidad y visibilidad de la supervision.
- [ ] Validar la recuperacion ante errores y cierres inesperados.
- [ ] Validar la compatibilidad con las versiones objetivo de Windows.
- [ ] Completar las pruebas de regresion.
- [ ] Completar la revision de seguridad previa al lanzamiento.

### Etapa 09 — Distribución y lanzamiento

- [ ] Crear el instalador unificado de Edunex.
- [ ] Permitir seleccionar la unidad y carpeta de instalacion.
- [ ] Integrar las dependencias distribuibles sin requerir herramientas de desarrollo.
- [ ] Centralizar los archivos propios de Edunex cuando sea seguro.
- [ ] Proteger los directorios sensibles mediante permisos NTFS.
- [ ] Validar instalaciones en unidades distintas de C:.
- [ ] Conservar la ubicacion instalada durante las actualizaciones.
- [ ] Implementar la limpieza controlada de datos durante la desinstalacion.
- [ ] Implementar la migracion autorizada entre unidades.
- [ ] Implementar un ejecutable auxiliar para migrar la instalacion.
- [ ] Implementar respaldo y verificacion de integridad durante la migracion.
- [ ] Actualizar servicios, accesos directos y referencias de Windows.
- [ ] Implementar la recuperacion ante migraciones fallidas.
- [ ] Validar la conservacion de identidad, permisos y dispositivos vinculados.
- [ ] Validar la configuración de ambos modos durante la instalación.
- [ ] Documentar la instalación y configuración.
- [ ] Crear los manuales de usuario.
- [ ] Preparar la documentación del repositorio.
- [ ] Publicar versiones de prueba.
- [ ] Resolver errores previos al lanzamiento.
- [ ] Publicar la primera versión utilizable.
- [ ] Publicar la primera versión estable.
- [ ] Validar instalaciones limpias y desinstalaciones.
- [ ] Validar la actualizacion de instalaciones existentes.
- [ ] Implementar la configuracion protegida durante la instalacion.
- [ ] Documentar los requisitos de red y firewall.
- [ ] Preparar las notas de lanzamiento.
- [ ] Publicar comprobaciones de integridad de instaladores.
- [ ] Implementar un mecanismo seguro de actualizaciones.
- [ ] Integrar el actualizador oficial de Tauri.
- [ ] Configurar GitHub Releases como fuente de actualizaciones.
- [ ] Implementar la comparacion semantica de versiones.
- [ ] Implementar la busqueda manual de actualizaciones.
- [ ] Implementar la busqueda automatica configurable.
- [ ] Implementar las notificaciones de nuevas versiones.
- [ ] Mostrar las notas de lanzamiento.
- [ ] Implementar la descarga integrada con indicador de progreso.
- [ ] Configurar la firma criptografica de actualizaciones.
- [ ] Proteger las claves privadas de firma.
- [ ] Validar la autenticidad de los paquetes descargados.
- [ ] Implementar la instalacion integrada de actualizaciones.
- [ ] Implementar el reinicio controlado de Edunex.
- [ ] Conservar cuentas, preferencias y dispositivos vinculados.
- [ ] Implementar canales de actualizacion estable y beta.
- [ ] Implementar permisos administrativos de actualizacion.
- [ ] Evitar actualizaciones durante sesiones activas del aula.
- [ ] Validar errores de descarga e instalacion.
- [ ] Validar la compatibilidad entre versiones del protocolo.
- [ ] Validar actualizaciones entre versiones instaladas.
- [ ] Automatizar la publicacion de paquetes y metadatos de actualizacion.
- [ ] Crear la pagina web oficial de Edunex.
- [ ] Integrar Edunex con el HUB personal del desarrollador.

### Etapa 10 — Evolución y mantenimiento

- [ ] Gestionar reportes de errores.
- [ ] Publicar actualizaciones de seguridad.
- [ ] Incorporar mejoras de rendimiento.
- [ ] Incorporar nuevas funcionalidades.
- [ ] Evaluar la compatibilidad multiplataforma.
- [ ] Gestionar contribuciones de la comunidad.
- [ ] Mantener la documentacion tecnica y de usuario.
- [ ] Gestionar vulnerabilidades y dependencias.
- [ ] Evaluar nuevas necesidades de los docentes.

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
- Seleccion personalizada de unidad y carpeta de instalacion.
- Distribucion autocontenida de las dependencias propias.
- Proteccion de archivos sensibles y limpieza controlada.
- Configuración inicial sencilla.

### P1 — Funcionalidades prioritarias adicionales

- Asistencia y control remoto autorizado.
- Demostración de pantalla del docente.
- Transferencia de archivos.
- Organización de estudiantes por grupos.
- Distribución y recolección de trabajos.
- Configuración de calidad de transmisión.
- Modo de pantalla completa.
- Migracion segura de la instalacion entre unidades.

### P2 — Incorporaciones posteriores

- Restricciones de sitios web.
- Restricciones de aplicaciones.
- Encuestas y cuestionarios.
- Inventario de hardware y software.
- Reportes avanzados.
- Administración de múltiples aulas.
- Actualizacion centralizada de equipos del aula.
- Compatibilidad con otros sistemas operativos.

### Requisitos obligatorios para Edunex 1.0.0

- Sistema integrado de actualizaciones mediante GitHub Releases.
- Busqueda manual y automatica configurable.
- Descarga, verificacion criptografica e instalacion integrada.
- Conservacion de cuentas, configuraciones y dispositivos.
- Canales estable y beta.
- Control administrativo de actualizaciones.
- Proteccion de sesiones activas del aula.
- Instalacion en unidades compatibles distintas de C:.
- Conservacion de la ruta instalada durante las actualizaciones.
- Migracion autorizada entre unidades con respaldo y recuperacion.
- Conservacion de identidad, cuentas, configuraciones y vinculaciones.

El sistema de actualizaciones debe estar implementado,
integrado y validado antes del lanzamiento estable.

La actualizacion centralizada de equipos del aula
se contempla como una incorporacion posterior.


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

## 8. Estado real del desarrollo

### Punto de control: 31 de diciembre de 2026

- Version tecnica actual: 0.1.0 en desarrollo.
- Hito Connectivity: todavia no alcanzado.
- Primera version operativa: pendiente.
- Version estable 1.0.0: pendiente.

### Indicadores de progreso

| Indicador | Avance |
| --- | ---: |
| Roadmap original antes de su ampliacion | 49/106 (46.23%) |
| MVP funcional estimado | 30% |
| Version escolar completa estimada | 25% |
| Edunex 1.0.0 estimado | 20% |

Los porcentajes funcionales son estimaciones tecnicas.
No representan una medicion exacta del esfuerzo restante.

La ampliacion del roadmap modifica el numero total de tareas,
pero no implica una perdida del trabajo realizado.

### Estados de implementacion

- Pendiente: sin implementacion.
- En desarrollo: implementacion iniciada.
- Prototipado: viabilidad demostrada de forma aislada.
- Integrado: incorporado a la aplicacion principal.
- En validacion: pendiente de pruebas suficientes.
- Completado: implementado, integrado y validado
  conforme a los criterios aplicables.

Una prueba de concepto no equivale a una funcionalidad
operativa de la aplicacion principal.

### Estado de los prototipos tecnicos

| Prototipo | Estado |
| --- | --- |
| POC-01 - Aplicacion de escritorio | Validado |
| POC-02 - Comunicacion TCP | Validado de forma aislada |
| POC-03 - Descubrimiento mDNS | Validado de forma aislada |
| POC-04 - Autenticacion mutua TLS | Validado de forma aislada |
| POC-05 - Captura de pantalla | Validado de forma aislada |
| POC-06 - Compresion y transmision | Validado de forma aislada |
| POC-07 - Reconexion segura | Validado de forma aislada |

La comunicacion entre computadoras independientes,
los cambios reales de IP y la supervision simultanea
continuan pendientes de validacion.

### Estado de los componentes

| Componente | Avance estimado |
| --- | ---: |
| Planificacion e investigacion | 100% |
| Identidad visual | 100% |
| Arquitectura | 90% |
| Infraestructura de desarrollo | 95% |
| Interfaz grafica | 65% |
| Almacenamiento | 40% |
| Seguridad y autenticacion | 25% |
| Comunicacion LAN | 15% |
| Captura y transmision | 15% |
| Administracion del aula | 5% |
| Mensajeria | 0% |
| Control remoto | 0% |
| Demostracion del docente | 0% |
| Transferencia de archivos | 0% |
| Restricciones de aplicaciones y navegacion | 0% |
| Optimizacion integral | 0% |
| Pruebas en entornos reales | 0% |
| Instalador y distribucion | 0% |
| Sistema de actualizaciones | 0% |

### Evidencias disponibles

- Siete prototipos tecnicos documentados.
- Veintiuna pruebas automatizadas aprobadas.
- Integracion de SQLite con el backend de Tauri.
- Base de datos persistente de desarrollo.
- Comunicacion real entre React y Rust.
- Indicador de almacenamiento validado visualmente en tema oscuro.
- Control de seleccion de textos de interfaz validado.
- Compilacion y analisis estatico en desarrollo y release.
- Almacenamiento protegido de produccion pendiente.
- Compilacion de Rust, React y TypeScript validada.
- Analisis estatico mediante Clippy.
- Repositorio publico e integracion continua operativos.
- Primer respaldo tecnico y documentacion de continuidad.

### Orden inmediato de desarrollo

1. Autenticacion y proteccion de modos.
2. Identidad persistente de instalaciones.
3. Descubrimiento automatico en LAN.
4. Emparejamiento y comunicacion segura.
5. Supervision real de pantallas.
6. Herramientas basicas del aula.
7. Pruebas fisicas y distribucion.
8. Funcionalidades avanzadas y optimizacion.

### Actualizacion de indicadores

Al finalizar cada bloque funcional se debera:

- Revisar las tareas completadas.
- Registrar las pruebas y evidencias disponibles.
- Actualizar el estado de los componentes afectados.
- Reevaluar el progreso funcional estimado.
- Actualizar CHANGELOG.md cuando corresponda.
- Registrar los cambios mediante Git.

La seguridad y la validacion tienen prioridad sobre
el cumplimiento de una fecha o porcentaje estimado.

### Checklist maestro ampliado

- Tareas completadas: 68
- Tareas pendientes: 168
- Tareas totales: 236
- Cumplimiento del checklist: 28.81%

## 9. Expansiones posteriores a Edunex 1.0.0

Estas funcionalidades tienen un seguimiento independiente
y no forman parte del porcentaje del checklist maestro.

### 9.1. Edunex Remote - Version 1.1.0

Aplicacion movil complementaria para administrar una
sesion docente desde un telefono o tablet.

La computadora docente conserva la responsabilidad de
administrar las conexiones con los equipos estudiantes.

- [ ] Evaluar Tauri 2 Mobile y las herramientas de Android.
- [ ] Disenar la interfaz movil adaptable.
- [ ] Implementar vinculacion mediante QR temporal de un solo uso.
- [ ] Implementar confirmacion de vinculacion desde la computadora docente.
- [ ] Implementar autenticacion y revocacion de dispositivos moviles.
- [ ] Implementar comunicacion cifrada en red local.
- [ ] Visualizar equipos conectados.
- [ ] Visualizar miniaturas en tiempo real.
- [ ] Visualizar pantallas individuales.
- [ ] Enviar mensajes al aula.
- [ ] Bloquear y desbloquear equipos de forma autorizada.
- [ ] Administrar grupos.
- [ ] Iniciar y finalizar sesiones de supervision autorizada.
- [ ] Controlar presentaciones.
- [ ] Implementar notificaciones.
- [ ] Evaluar asistencia remota mediante controles tactiles.
- [ ] Evaluar distribucion de archivos.
- [ ] Validar compatibilidad con telefonos y tablets Android.
- [ ] Evaluar compatibilidad con iOS.
- [ ] Evaluar acceso seguro fuera de la red local.

El QR no debe contener contrasenas ni conceder permisos
permanentes por si mismo.

El acceso fuera de la red local requiere una evaluacion
independiente de seguridad, privacidad y conectividad.

### 9.2. Distribuciones alternativas

- [ ] Evaluar una edicion portable de Edunex.
- [ ] Evaluar el empaquetado mediante MSIX.
- [ ] Evaluar las limitaciones de seguridad y permisos de cada formato.

### 9.3. Politica de almacenamiento y migracion

Edunex debe concentrar sus archivos propios en ubicaciones
controladas, sin comprometer la seguridad del sistema.

Las dependencias compartidas de Windows, los servicios,
las reglas de firewall y los mecanismos de proteccion
del sistema operativo pueden requerir ubicaciones externas.

La migracion entre unidades debe requerir autorizacion
administrativa, detener las sesiones activas, verificar
la integridad y los permisos, conservar la identidad
de instalacion y permitir la recuperacion ante fallos.

No se eliminara la instalacion anterior hasta verificar
el funcionamiento correcto de la nueva ubicacion.

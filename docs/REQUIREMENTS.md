# Edunex — Especificación general de requisitos

## 1. Información

- Proyecto: Edunex.
- Revisión: 0.1.
- Estado: Formulación inicial.
- Plataforma objetivo: Windows x64.
- Primera entrega objetivo: 6 de enero de 2027.
- Fecha límite de referencia: 11 de enero de 2027.
- Licencia seleccionada: GNU GPL v3.0.

## 2. Propósito

Establecer el alcance funcional, los requisitos generales
y los criterios de aceptación para el desarrollo de Edunex.

Este documento complementa PROJECT.md y ROADMAP.md.

## 3. Catálogo general de funcionalidades

| Identificador | Categoría |
| --- | --- |
| CAT-01 | Conectividad y descubrimiento. |
| CAT-02 | Cuentas, sesiones y administración. |
| CAT-03 | Supervisión informática. |
| CAT-04 | Asistencia remota. |
| CAT-05 | Herramientas de enseñanza. |
| CAT-06 | Comunicación educativa. |
| CAT-07 | Gestión de archivos. |
| CAT-08 | Seguridad y privacidad. |
| CAT-09 | Administración de equipos. |
| CAT-10 | Evaluación educativa. |
| CAT-11 | Configuración y personalización. |
| CAT-12 | Diagnóstico y rendimiento. |

## 4. Alcance del producto

Edunex será una aplicación unificada distribuida
mediante un único instalador.

Los modos disponibles serán:

- Docente.
- Estudiante.

El docente tendrá los permisos administrativos
de Edunex.

No se contempla un modo de administrador independiente
en el alcance inicial.

Los componentes auxiliares internos se distribuirán
como parte de la misma aplicación.

## 5. P0 — Funcionalidades indispensables

- Aplicación unificada.
- Configuración inicial de modos.
- Cuentas locales de docente.
- Inicio de sesión.
- Persistencia configurable de sesiones.
- Selector de cuentas recordadas.
- Eliminación y revocación de cuentas.
- Protección de cambios de modo.
- Descubrimiento automático en LAN.
- Identificación persistente de instalaciones.
- Emparejamiento autorizado.
- Comunicación autenticada y cifrada.
- Reconexión automática.
- Gestión básica de aulas.
- Panel de computadoras.
- Supervisión mediante miniaturas.
- Visualización individual.
- Mensajería básica.
- Bloqueo temporal autorizado.
- Indicadores visibles de supervisión.
- Diagnóstico básico.
- Instalador único para Windows.

## 6. P1 — Ampliaciones prioritarias

- Asistencia y control remoto autorizado.
- Demostración de pantalla del docente.
- Transferencia de archivos.
- Distribución y recolección de actividades.
- Organización de grupos.
- Visualización individual a 60 FPS.
- Soporte multimonitor.
- Configuración avanzada de transmisión.
- Instalación masiva autorizada.

Podrán incorporarse antes de la primera entrega
si las funcionalidades indispensables son estables.

## 7. P2 — Evolución posterior

- Visualización individual a 90, 120 y 144 FPS.
- Frecuencia máxima avanzada.
- Restricciones de aplicaciones.
- Restricciones de navegación.
- Administración de energía.
- Inventario de equipos.
- Encuestas y cuestionarios.
- Reportes administrativos.
- Administración de múltiples aulas.
- Actualizaciones automáticas.
- Compatibilidad con otros sistemas operativos.

La clasificación podrá modificarse conforme avance
el desarrollo y se obtengan resultados de las pruebas.

## 8. Parámetros experimentales

| Parámetro | Objetivo inicial |
| --- | --- |
| Equipos para prueba inicial | 2 computadoras independientes |
| Cantidad orientativa del aula | 30 estudiantes |
| Miniaturas | 320 x 180 |
| Frecuencia inicial de miniaturas | 1 FPS |
| Vista individual | 720p |
| Frecuencia individual objetivo | Hasta 30 FPS |
| Frecuencias avanzadas | 60, 90, 120 y 144 FPS |
| Frecuencia automática | Adaptable |

Los parámetros deberán ajustarse según los equipos
y condiciones reales de la escuela.

No representan mediciones ni capacidades garantizadas.

## 9. Alcance excluido

Edunex no incluirá:

- Supervisión encubierta.
- Captura de pulsaciones del teclado.
- Obtención de contraseñas de otros sistemas.
- Control de dispositivos no autorizados.
- Evasión de restricciones de red institucionales.
- Acceso a cámaras o micrófonos en el MVP.
- Almacenamiento permanente de pantallas por defecto.

## 10. Criterios de aceptación

### CA-01 — Instalación

El mismo instalador permite configurar una instalación
como docente o estudiante.

### CA-02 — Autenticación

El docente puede crear una cuenta local autorizada,
iniciar sesión y acceder a las funciones administrativas.

### CA-03 — Persistencia de sesión

La sesión configurada como persistente puede recuperarse
después de cerrar la aplicación o reiniciar Windows.

### CA-04 — Administración de cuentas

Cerrar sesión, olvidar un perfil y eliminar una cuenta
son operaciones diferenciadas y verificables.

Las cuentas eliminadas pierden sus sesiones y accesos
correspondientes.

### CA-05 — Descubrimiento automático

El docente puede localizar instalaciones Edunex dentro
de una LAN que permita la comunicación necesaria,
sin introducir manualmente las direcciones IP.

### CA-06 — Emparejamiento

Un equipo descubierto no permite operaciones de
supervisión hasta que se encuentre autorizado.

### CA-07 — Cambios de IP

Una instalación previamente vinculada puede volver
a localizarse tras recibir una dirección IP diferente,
siempre que exista conectividad.

### CA-08 — Reconexión

El sistema recupera una conexión autorizada después
de una interrupción temporal de red.

### CA-09 — Supervisión simultánea

El panel muestra miniaturas actualizadas de múltiples
equipos autorizados dentro del aula.

### CA-10 — Visualización individual

El docente puede abrir y cerrar la vista individual
sin interrumpir las demás conexiones de forma indebida.

### CA-11 — Comunicación

El docente puede enviar mensajes individuales o grupales.

### CA-12 — Gestión de atención

Los equipos autorizados pueden recibir y liberar
un bloqueo temporal de pantalla.

El bloqueo debe disponer de una recuperación segura
si se pierde la conexión con el docente.

### CA-13 — Privacidad

La supervisión es visible para el equipo supervisado
y permanece limitada al alcance autorizado.

### CA-14 — Funcionamiento local

Las funcionalidades esenciales funcionan en una LAN
sin acceso a Internet.

### CA-15 — Pruebas reales

La primera entrega debe superar pruebas con equipos
independientes y un piloto autorizado en condiciones
representativas del aula.

No se considerará lista para uso diario una versión
que presente problemas críticos de seguridad,
privacidad o estabilidad.

## 11. Trazabilidad

Los requisitos funcionales utilizarán identificadores RF.

Los requisitos no funcionales utilizarán identificadores RNF.

Los criterios de aceptación utilizarán identificadores CA.

Los requisitos podrán relacionarse posteriormente
con pruebas, commits y versiones del proyecto.

## 12. Documentos relacionados

- PROJECT.md
- ROADMAP.md
- requirements/FUNCTIONAL.md
- requirements/NON-FUNCTIONAL.md
- research/NETSUPPORT.md
- research/VEYON.md
- research/RUSTDESK.md
- research/COMPARISON.md

## 13. Estado

Los requisitos han sido establecidos como objetivos
de desarrollo.

Todavía no representan funcionalidades implementadas
ni resultados verificados.

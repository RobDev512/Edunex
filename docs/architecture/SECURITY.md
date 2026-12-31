# Edunex — Arquitectura de seguridad

## 1. Objetivo

Proteger las operaciones educativas, las credenciales
locales y la comunicación entre dispositivos.

La seguridad se implementará desde las primeras
versiones y no únicamente antes del lanzamiento.

## 2. Roles

Edunex tendrá dos roles:

- Docente: funciones educativas y administrativas.
- Estudiante: funciones limitadas.

Los permisos de Edunex no conceden automáticamente
permisos administrativos de Windows.

La selección visual de un modo no será suficiente
para obtener funciones administrativas.

## 3. Protección del modo

La configuración inicial y los cambios de modo
requerirán autorización apropiada.

En equipos de estudiantes, la configuración protegida
no deberá poder modificarse desde una cuenta de Windows
sin los permisos correspondientes.

Se respetarán los mecanismos de privilegios del
sistema operativo.

## 4. Cuentas locales

El docente utilizará cuentas locales autorizadas.

Se propone:

- Hash de contraseñas mediante Argon2id.
- Salt aleatorio por contraseña.
- Limitación de intentos de autenticación.
- Recuperación local autorizada.
- Perfiles almacenados en SQLite.

El modo estudiante no exigirá cuentas individuales
obligatorias.

## 5. Sesiones persistentes

Se utilizarán secretos de sesión revocables.

Se propone protegerlos mediante Windows DPAPI
en el contexto del usuario de Windows.

La persistencia será configurable y permitirá recuperar
la sesión después de reiniciar el equipo.

En computadoras compartidas se ofrecerá la posibilidad
de desactivarla y bloquear la aplicación.

La sesión persistente no almacenará la contraseña
original del docente.

## 6. Identidad de dispositivos

Cada instalación tendrá:

- UUID persistente.
- Identidad criptográfica propia.
- Relaciones de confianza autorizadas.

La autenticación local del docente y la del dispositivo
serán controles diferenciados.

No se autorizará un equipo únicamente porque declare
un UUID, nombre de aula o rol de docente.

## 7. Emparejamiento

La autorización inicial deberá incluir una verificación
de identidad mediante un procedimiento local confiable.

Se evaluará la comparación de huellas criptográficas
o un flujo de emparejamiento autenticado.

El emparejamiento requerirá una decisión explícita
de autorización.

No existirá aceptación automática de docentes desconocidos.

Las identidades y autorizaciones se conservarán
de forma protegida para las siguientes sesiones.

## 8. Comunicación segura

Se propone TLS 1.3 mediante Rustls.

Se evaluará autenticación mutua con certificados
y confianza limitada a identidades previamente vinculadas.

No se aceptarán certificados arbitrarios ni se
deshabilitará su verificación para simplificar el desarrollo.

Los datos descubiertos mediante mDNS no serán
considerados autenticados.

## 9. Autorización de operaciones

El backend comprobará:

- Rol local.
- Sesión válida.
- Dispositivo autorizado.
- Identidad verificada.
- Permisos de la operación.
- Estado de la sesión educativa.

Estas comprobaciones se aplicarán también cuando
las solicitudes provengan de la capa IPC.

## 10. Revocación

Las relaciones de confianza podrán revocarse.

Cerrar sesión deberá detener las operaciones
administrativas de la sesión correspondiente.

Eliminar una cuenta deberá invalidar sus sesiones
y revocar las autorizaciones asociadas.

La revocación de dispositivos desconectados requerirá
una estrategia que impida reutilizar permisos antiguos.

La revocación no se considerará validada hasta
comprobar su efectividad en pruebas.

## 11. Privacidad

- Supervisión visible.
- Captura limitada a sesiones autorizadas.
- Ausencia de vigilancia encubierta.
- Ausencia de registro de pulsaciones.
- Sin almacenamiento permanente de pantallas por defecto.
- Sin transferencia de datos a servidores externos.
- Sin acceso a cámaras y micrófonos en el MVP.

La instalación y utilización en entornos escolares
deberán contar con autorización institucional y
garantías adecuadas para los estudiantes.

## 12. Operaciones de gestión del aula

El bloqueo temporal deberá liberarse mediante
un mecanismo seguro si desaparece la conexión válida.

La asistencia remota requerirá autorización explícita
y mostrará indicadores visibles.

No se extenderán las operaciones de Edunex a
dispositivos externos al alcance autorizado.

## 13. Diagnóstico y registros

Los registros estarán limitados a información técnica
y eventos administrativos necesarios.

No se registrarán contraseñas, tokens, claves privadas
ni contenido visual de estudiantes.

## 14. Pruebas

- Rechazo de docentes no autorizados.
- Rechazo de cambios de modo sin permisos.
- Verificación de identidades.
- Revocación de sesiones.
- Revocación de dispositivos.
- Rechazo de certificados no autorizados.
- Rechazo de mensajes inválidos.
- Recuperación segura ante desconexiones.
- Verificación de indicadores de supervisión.

## 15. Referencias

https://v2.tauri.app/security/
https://docs.rs/rustls/latest/rustls/
https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html
https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata

## 16. Estado

Diseño preliminar documentado.

Los mecanismos deberán implementarse y validarse
antes de habilitar supervisión en un aula real.

# Edunex — Protocolo de comunicación

## 1. Objetivo

Definir contratos de comunicación internos entre
instalaciones Edunex.

El protocolo deberá ser versionable y extensible.

## 2. Transporte

Se propone TCP sobre TLS para la primera implementación.

No se transmitirán datos sensibles mediante canales
sin autenticación ni cifrado.

## 3. Mensajes

Cada mensaje de aplicación tendrá una representación
tipada y versionada.

Campos conceptuales:

- Versión del protocolo.
- Tipo de mensaje.
- Identificador de solicitud.
- Identificador de sesión.
- Datos específicos de la operación.

Las identidades recibidas en mensajes no sustituirán
la identidad verificada en la conexión segura.

## 4. Familias de mensajes

| Familia | Responsabilidad |
| --- | --- |
| Discovery | Disponibilidad de instalaciones. |
| Session | Establecimiento y finalización de sesión. |
| Authorization | Emparejamiento y permisos. |
| Presence | Estado y disponibilidad. |
| Classroom | Información del aula. |
| Monitoring | Inicio y fin de supervisión. |
| Stream | Configuración y datos de transmisión. |
| Messaging | Mensajes educativos. |
| Attention | Bloqueo temporal y liberación. |
| Error | Errores y respuestas. |

Las funciones avanzadas incorporarán familias adicionales
conforme se implementen.

## 5. Serialización

Se propone utilizar Serde para los contratos Rust.

Los primeros prototipos utilizarán mensajes de prueba
sencillos y fáciles de inspeccionar.

La representación definitiva deberá admitir mensajes
tipados y datos binarios sin conversiones innecesarias.

Se definirán límites explícitos de tamaño antes
de aceptar mensajes provenientes de la red.

## 6. Validación

Cada mensaje se validará considerando:

- Versión compatible.
- Tipo reconocido.
- Tamaño permitido.
- Formato correcto.
- Sesión activa.
- Identidad autenticada.
- Permisos suficientes.
- Estado compatible con la operación.

Los mensajes inválidos no deberán ejecutar operaciones
administrativas ni alterar estados autorizados.

## 7. Flujo de imágenes

Se separarán las transmisiones visuales de los mensajes
de control.

La transmisión incluirá información de resolución
y perfil de calidad.

Las colas visuales tendrán capacidad limitada.

Las miniaturas antiguas podrán descartarse para
priorizar las imágenes actuales.

Las órdenes de finalización y revocación deberán tener
prioridad sobre las transmisiones visuales.

## 8. Multiplexación y concurrencia

Cada dispositivo tendrá un estado de conexión propio.

La desconexión de un equipo no deberá interrumpir
las sesiones de otros dispositivos.

Las operaciones de red se ejecutarán fuera del hilo
principal de la interfaz.

## 9. Compatibilidad

Los cambios incompatibles se identificarán mediante
versiones del protocolo.

No se habilitarán funciones que el dispositivo remoto
no soporte o no tenga autorizadas.

## 10. Pruebas necesarias

- Serialización y deserialización.
- Mensajes inválidos.
- Límites de tamaño.
- Versiones incompatibles.
- Interrupciones de conexión.
- Operaciones fuera de sesión.
- Rechazo de operaciones no autorizadas.

## 11. Estado

Contratos conceptuales establecidos.

El esquema definitivo, sus límites y la representación
binaria deberán validarse durante la implementación.

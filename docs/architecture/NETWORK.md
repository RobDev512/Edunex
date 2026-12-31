# Edunex — Arquitectura de conectividad

## 1. Objetivo

Permitir la comunicación entre instalaciones Edunex
dentro de una LAN sin exigir direcciones IP estáticas
ni Internet para las funcionalidades esenciales.

## 2. Topología

El docente establecerá conexiones con los equipos
estudiantiles autorizados de su aula.

No se requerirá normalmente un servidor independiente.

La aplicación operará en redes permitidas por la
institución.

## 3. Descubrimiento automático

Se propone evaluar mDNS y DNS-SD mediante mdns-sd.

La aplicación anunciará y buscará instalaciones
de Edunex en interfaces autorizadas.

El descubrimiento utilizará únicamente la información
mínima necesaria.

No anunciará nombres personales, contraseñas,
secretos de emparejamiento ni capturas.

Las respuestas de descubrimiento se considerarán
información no confiable hasta verificar la identidad.

No se realizarán exploraciones indiscriminadas
de computadoras o servicios ajenos a Edunex.

## 4. Identidad persistente

Cada instalación generará un identificador UUID.

La dirección IP se mantendrá como dato variable.

El UUID no sustituye la autenticación criptográfica.

El registro local conservará la identidad del dispositivo,
su estado de autorización y sus datos de organización.

## 5. Transporte

Se propone comenzar con TCP y TLS.

El descubrimiento será independiente del canal
de comunicación autenticado.

Los mensajes de control y la transmisión de imágenes
utilizarán canales lógicos separados.

Se evaluarán conexiones separadas para evitar que
la transmisión visual bloquee mensajes administrativos.

## 6. Estados de conexión

- Desconectado.
- Descubierto.
- Pendiente de autorización.
- Autorizado.
- Conectando.
- Conectado.
- Reconectando.
- Error.
- Revocado.

Los estados serán verificables por el backend.

## 7. Disponibilidad y reconexión

Se utilizarán mecanismos de heartbeat y timeout.

Los intervalos definitivos se establecerán mediante pruebas.

Ante una desconexión:

1. Actualizar el estado del dispositivo.
2. Detener operaciones remotas no sostenibles.
3. Volver a descubrir su ubicación.
4. Verificar su identidad criptográfica.
5. Restablecer la conexión si continúa autorizado.
6. Recuperar únicamente operaciones permitidas.

Los reintentos tendrán límites y espera progresiva.

No se reanudarán operaciones de control remoto
o bloqueo únicamente por recuperar la conexión.

## 8. Cambios de IP

La aplicación actualizará los datos de red asociados
al identificador persistente del dispositivo.

Los equipos no deberán requerir un nuevo emparejamiento
únicamente por un cambio de IP.

Un cambio de identidad criptográfica requerirá revisión
y autorización apropiada.

## 9. Limitaciones de infraestructura

El descubrimiento puede verse afectado por:

- Aislamiento de clientes Wi-Fi.
- VLAN y subredes diferentes.
- Restricciones de multicast.
- Reglas de firewall.
- Interrupciones de la red.

Edunex deberá diagnosticar estos escenarios.

No deshabilitará protecciones del sistema ni evadirá
restricciones institucionales.

Se podrá evaluar una conexión alternativa mediante
nombre de host o dirección conocida, autorizada,
sin convertirla en requisito de configuración habitual.

## 10. Pruebas

- Descubrimiento de dos instalaciones.
- Descubrimiento sin acceso a Internet.
- Descubrimiento por Ethernet y Wi-Fi.
- Cambio de IP de un equipo.
- Reinicio del docente y del estudiante.
- Recuperación después de interrupciones.
- Rechazo de identidades no autorizadas.

## 11. Referencias

https://docs.rs/mdns-sd/latest/mdns_sd/
https://docs.rs/tokio/latest/tokio/
https://docs.rs/rustls/latest/rustls/

## 12. Estado

Diseño preliminar pendiente de prototipos.

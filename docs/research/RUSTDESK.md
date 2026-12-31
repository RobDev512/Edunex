# Edunex — Investigación de RustDesk

## 1. Información general

- Producto: RustDesk.
- Categoría: Software de escritorio remoto.
- Distribución: Cliente de código abierto.
- Lenguaje principal del motor: Rust.
- Referencia para Edunex: Técnica y arquitectónica.
- Fecha de investigación: 30 de diciembre de 2026.

## 2. Descripción

RustDesk es un sistema de escritorio remoto orientado
a establecer conexiones entre dispositivos y brindar
asistencia a distancia.

No está especializado en gestión educativa de aulas.

Su interés para Edunex reside en las tecnologías de
captura, codificación, transmisión y gestión de conexiones.

## 3. Arquitectura general

El repositorio público identifica componentes de red,
servicios de captura, mecanismos de entrada remota,
configuración, portapapeles e interfaces gráficas.

Entre los directorios relevantes se encuentran:

| Directorio | Responsabilidad |
| --- | --- |
| libs/scrap | Captura de pantalla y códecs. |
| libs/clipboard | Portapapeles y operaciones relacionadas. |
| src/server | Servicios y conexiones del equipo remoto. |
| flutter | Interfaces de escritorio y dispositivos móviles. |

RustDesk utiliza una arquitectura diferente de Tauri.

Por tanto, no constituye una referencia para adoptar
directamente su interfaz en Edunex.

## 4. Conectividad mediante servidores

El modelo convencional de RustDesk utiliza dos
componentes de servidor:

- hbbs: identificación y coordinación de conexiones.
- hbbr: retransmisión cuando no es posible establecer
  una conexión directa.

RustDesk ofrece alternativas de infraestructura
pública y de alojamiento propio.

El cliente comunica su disponibilidad y datos de red
al servidor de identificación.

Este modelo permite localizar dispositivos sin exigir
que sus direcciones IP permanezcan estáticas.

Edunex no requerirá estos servidores para su
funcionamiento habitual dentro de una LAN.

## 5. Descubrimiento local y acceso directo

RustDesk documenta opciones independientes para:

- Descubrimiento de dispositivos en la red local.
- Acceso directo mediante dirección IP.

La disponibilidad de determinadas opciones depende
del tipo de instalación y configuración.

El descubrimiento LAN no debe confundirse con la
autorización para establecer una sesión remota.

La documentación del acceso directo demuestra que
existen alternativas al modelo habitual de servidores.

No se ha comprobado experimentalmente que todas las
funciones del cliente operen sin acceso a Internet.

## 6. Identificación y cambios de IP

RustDesk diferencia la identificación del dispositivo
de los datos de red necesarios para conectarse.

Su arquitectura habitual actualiza los datos de conexión
mediante el servicio de identificación.

No se ha verificado el comportamiento exacto de todas
las modalidades de redescubrimiento directo después
de un cambio de dirección IP.

Edunex deberá comprobar este escenario mediante
pruebas específicas.

## 7. Seguridad y autenticación

La documentación del cliente incluye:

- Contraseñas temporales.
- Contraseñas permanentes.
- Opciones de aprobación de conexiones.
- Permisos configurables de acceso remoto.
- Configuración de servidores e identidades.

Una identidad de dispositivo no constituye por sí sola
un mecanismo suficiente de autenticación.

Edunex combinará autenticación local del docente con
autorización criptográfica entre instalaciones.

No se reutilizarán mecanismos de autenticación sin
revisar previamente su diseño y licencia.

## 8. Captura de pantalla

El componente libs/scrap identifica la captura de
pantallas y la gestión de códecs como responsabilidades
principales.

La inspección documental del repositorio confirma:

- Componentes especializados para captura de escritorio.
- Implementaciones relacionadas con DXGI en Windows.
- Una implementación de captura mediante GDI.
- Separación entre captura, codificación y servicios
  de transmisión de video.

El archivo src/server/video_service.rs contiene
componentes de coordinación de video, calidad de
servicio y gestión de conexiones.

También contiene mecanismos de recuperación ante
determinados problemas de captura en Windows.

Esta revisión no equivale a una auditoría de seguridad
ni a un análisis completo de su funcionamiento.

## 9. Transmisión de video

RustDesk incluye opciones de calidad y códecs de video,
además de componentes especializados para gestionar
la transmisión de imágenes.

El código consultado confirma el uso de mecanismos
de codificación y gestión de calidad.

No se ha medido el rendimiento de RustDesk en un
escenario de monitoreo simultáneo de un aula.

Edunex no deberá asumir que una arquitectura optimizada
para escritorio remoto individual funciona de manera
óptima para decenas de miniaturas simultáneas.

## 10. Funcionalidades relevantes

- Visualización remota de escritorio.
- Asistencia y control remoto.
- Transferencia de archivos.
- Configuración de calidad de visualización.
- Administración de conexiones.
- Descubrimiento LAN.
- Acceso directo por IP.
- Soporte de múltiples plataformas.

Estas funciones servirán como referencia técnica.

La gestión educativa, organización de aulas y supervisión
coordinada serán responsabilidades propias de Edunex.

## 11. Instalación

La documentación contempla ejecución temporal,
instalación del cliente y despliegue silencioso.

También ofrece mecanismos de importación de configuración.

Edunex adoptará un instalador único con selección
de modo docente o estudiante.

No dependerá de la instalación de RustDesk para operar.

## 12. Licenciamiento

El repositorio principal de RustDesk contiene la
GNU Affero General Public License, versión 3
(AGPL v3).

Se deberán revisar las licencias individuales de cualquier
componente o dependencia antes de reutilizarlos.

La AGPL contempla obligaciones para la distribución
de software cubierto y, bajo las condiciones de su
sección 13, para determinadas versiones modificadas
utilizadas mediante una red.

No se incorporará directamente código de RustDesk
hasta establecer la licencia definitiva de Edunex
y verificar la compatibilidad correspondiente.

RustDesk también ofrece servicios y soluciones de
servidor con modalidades OSS y comerciales.

## 13. Lecciones aplicables a Edunex

Propuestas:

1. Mantener el motor principal en Rust.
2. Separar captura, procesamiento y transporte.
3. Evaluar Windows Graphics Capture y DXGI.
4. Utilizar una estrategia ligera para miniaturas.
5. Gestionar por separado la visualización individual.
6. Limitar las colas de cuadros pendientes.
7. Adaptar la calidad a las condiciones de la red.
8. Recuperar conexiones y capturas después de errores.
9. Evitar dependencias innecesarias de servidores externos.
10. Mantener una implementación independiente.

## 14. Fuentes oficiales y código

[R1] Repositorio principal:
https://github.com/rustdesk/rustdesk

[R2] Descripción de módulos:
https://github.com/rustdesk/rustdesk/blob/master/README.md

[R3] Captura y códecs:
https://github.com/rustdesk/rustdesk/tree/master/libs/scrap

[R4] Servicio de video:
https://github.com/rustdesk/rustdesk/blob/master/src/server/video_service.rs

[R5] Captura GDI:
https://github.com/rustdesk/rustdesk/blob/master/libs/scrap/src/dxgi/gdi.rs

[R6] Configuración del cliente:
https://rustdesk.com/docs/en/client/

[R7] Configuración avanzada:
https://rustdesk.com/docs/en/self-host/client-configuration/advanced-settings/

[R8] Infraestructura propia:
https://rustdesk.com/docs/en/self-host/

[R9] Licencia:
https://github.com/rustdesk/rustdesk/blob/master/LICENCE

[R10] Documentación de Desktop Duplication:
https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/desktop-dup-api

## 15. Estado de la investigación

Investigación documental y revisión selectiva
de código fuente completadas.

No se realizaron benchmarks, compilaciones de RustDesk
ni pruebas de interoperabilidad.

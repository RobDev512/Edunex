# Edunex — Investigación de Veyon

## 1. Información general

- Producto: Veyon (Virtual Eye On Networks).
- Categoría: Gestión de aulas informáticas.
- Distribución: Código abierto con complementos comerciales.
- Plataformas principales: Windows y Linux.
- Referencia para Edunex: Funcional y arquitectónica.
- Fecha de investigación: 30 de diciembre de 2026.

## 2. Descripción

Veyon es una herramienta especializada en supervisar y
administrar grupos de computadoras en entornos educativos.

Constituye una referencia importante porque demuestra
la viabilidad de desarrollar software de gestión de aulas
mediante tecnologías de código abierto.

## 3. Arquitectura general

Entre sus componentes principales se encuentran:

- Veyon Master: interfaz de administración del docente.
- Veyon Configurator: configuración de la instalación.
- Veyon Service: servicio que facilita las operaciones
  remotas en los equipos.
- Veyon Server: componente de acceso remoto.

El repositorio público muestra una arquitectura basada
principalmente en C++ y Qt, con componentes VNC.

El proyecto incluye integración con LibVNCServer y
LibVNCClient.

En Windows, la documentación describe el uso de una
variante ligera de UltraVNC.

## 4. Directorio de dispositivos

Veyon utiliza un directorio de objetos de red para
representar computadoras y ubicaciones.

El backend incorporado almacena localmente estos datos.

Para registrar una computadora se puede utilizar:

- Nombre descriptivo.
- Nombre de host.
- Dirección IP.
- Dirección MAC, cuando sea necesaria para Wake-on-LAN.

También existen mecanismos de integración con servicios
de directorio, como LDAP y Active Directory.

## 5. DHCP y direcciones dinámicas

La configuración mediante direcciones IP almacenadas
puede ocasionar problemas cuando estas cambian.

Sin embargo, Veyon no exige obligatoriamente direcciones
IP estáticas.

Puede utilizar nombres de host, siempre que exista una
resolución de nombres adecuada.

No se ha confirmado que DHCP sea la causa exacta de los
problemas observados en la escuela que motiva Edunex.

## 6. Descubrimiento automático

Veyon ofrece un complemento llamado Network Discovery.

Este complemento permite descubrir instalaciones
de Veyon Server dentro de redes configuradas.

La documentación lo recomienda para entornos donde las
direcciones IP cambian periódicamente.

No obstante, Network Discovery forma parte de los
complementos comerciales de Veyon.

Sin una licencia válida, la documentación describe un
modo de demostración que detiene el descubrimiento y
retira los dispositivos descubiertos después de cinco
minutos de funcionamiento de Veyon Master.

Por tanto, el descubrimiento automático adecuado para
redes dinámicas existe, pero no debe confundirse con las
funciones gratuitas del producto base.

## 7. Autenticación y autorización

Veyon documenta dos mecanismos principales:

### Autenticación mediante claves

Utiliza criptografía de clave pública para comprobar
que el usuario o equipo posee la clave privada autorizada.

Este método requiere administrar y distribuir las
claves correspondientes.

### Autenticación mediante inicio de sesión

Verifica las credenciales del usuario en el equipo
remoto mediante los mecanismos del sistema operativo.

Su utilización resulta especialmente apropiada cuando
existe administración centralizada de cuentas.

Veyon también permite definir reglas de acceso.

Edunex utilizará cuentas locales de aplicación y
autorización criptográfica independiente entre equipos,
sin exigir cuentas de Windows idénticas en todo el aula.

## 8. Captura de pantallas

La documentación técnica indica que Veyon utiliza
tecnologías VNC y que su implementación para Windows
puede emplear Desktop Duplication.

Esta API permite obtener actualizaciones de la imagen
del escritorio mediante recursos gráficos de Windows.

La documentación contempla también configuraciones de
captura multimonitor, calidad y consumo de CPU.

## 9. Supervisión simultánea

La vista de monitoreo de Veyon muestra miniaturas
de las computadoras seleccionadas.

La documentación establece un intervalo predeterminado
de actualización de 1000 milisegundos.

La calidad de las imágenes se puede ajustar.

Las modalidades de menor calidad pueden utilizar JPEG
para reducir el ancho de banda requerido.

La vista individual permite utilizar configuraciones
distintas de calidad.

Este modelo demuestra la conveniencia de separar:

- Supervisión de múltiples miniaturas.
- Visualización individual de mayor calidad.

## 10. Funcionalidades

El producto base incluye herramientas como:

- Supervisión de computadoras.
- Visualización y asistencia remota.
- Demostraciones de pantalla.
- Bloqueo temporal.
- Envío de mensajes.
- Gestión de sesiones.
- Inicio de aplicaciones y sitios web.
- Distribución de materiales.
- Administración de energía.

Existen complementos comerciales destinados a ampliar
las capacidades del producto.

Debe distinguirse el catálogo del núcleo libre del
catálogo de complementos adicionales.

## 11. Instalación y configuración

Veyon dispone de instaladores para Windows y mecanismos
de despliegue automatizado.

Su documentación contempla:

- Selección de componentes.
- Instalación silenciosa.
- Importación de configuración.
- Distribución de claves de autenticación.

Estas capacidades pueden resultar útiles en instituciones
con múltiples computadoras, aunque requieren gestionar
adecuadamente la configuración inicial.

## 12. Licenciamiento

El repositorio publica un archivo COPYING con el texto
de GNU GPL versión 2.

Los metadatos del proyecto identifican su licencia
como GPL-2.0.

Antes de reutilizar cualquier componente concreto sería
necesario revisar sus avisos de licencia individuales
y determinar si admite versiones posteriores de GPL.

No se asumirá automáticamente compatibilidad con GPL v3
o AGPL v3.

Los complementos comerciales deberán considerarse
productos separados a efectos de licenciamiento.

## 13. Lecciones aplicables a Edunex

Propuestas:

1. Incorporar descubrimiento LAN dentro del producto base.
2. No exigir una lista manual de direcciones IP.
3. Separar identificación del dispositivo y dirección IP.
4. Mantener la configuración mediante un asistente sencillo.
5. Diferenciar miniaturas y visualización individual.
6. Ajustar calidad según ancho de banda disponible.
7. Mantener autorización explícita entre equipos.
8. Estudiar el despliegue masivo autorizado posteriormente.

La arquitectura de Edunex será propia y desarrollada
principalmente en Rust.

## 14. Fuentes oficiales

[V1] Repositorio:
https://github.com/veyon/veyon

[V2] Manual de configuración:
https://docs.veyon.io/en/latest/admin/configuration.html

[V3] Referencia de configuración:
https://docs.veyon.io/en/latest/admin/reference.html

[V4] Network Discovery:
https://docs.veyon.io/en/latest/addons/network-discovery.html

[V5] Complementos comerciales:
https://veyon.io/en/addons/

[V6] Instalación:
https://docs.veyon.io/en/latest/admin/installation.html

[V7] Notas específicas de plataforma:
https://docs.veyon.io/en/latest/admin/platform-notes.html

[V8] Funcionalidades:
https://docs.veyon.io/en/latest/user/features.html

[V9] Licencia:
https://github.com/veyon/veyon/blob/main/COPYING

[V10] Metadatos del proyecto:
https://github.com/veyon/veyon/blob/main/project.yml

## 15. Estado de la investigación

Investigación documental completada.

No se han realizado benchmarks, pruebas de despliegue
ni una auditoría exhaustiva del código fuente.

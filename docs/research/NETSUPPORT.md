# Edunex — Investigación de NetSupport School

## 1. Información general

- Producto: NetSupport School.
- Desarrollador: NetSupport Ltd.
- Categoría: Classroom Management Software.
- Distribución: Comercial y propietaria.
- Referencia para Edunex: Funcional y de experiencia de usuario.
- Fecha de investigación: 30 de diciembre de 2026.
- Metodología: Consulta de documentación oficial.

## 2. Descripción

NetSupport School es una solución especializada en la gestión
de aulas informáticas. Integra herramientas de supervisión,
asistencia remota, comunicación, administración de equipos,
enseñanza y evaluación.

Su facilidad de conexión constituye una de las principales
referencias funcionales para Edunex.

## 3. Componentes e instalación

La documentación de Windows distingue los siguientes componentes:

- Tutor: consola utilizada por el docente.
- Student: componente instalado en los equipos supervisados.
- Tech Console: herramientas de administración técnica.
- Connectivity Server: componente opcional de conectividad.

El instalador permite seleccionar los componentes necesarios
para cada computadora.

La conexión a una misma red no elimina la necesidad de instalar
el componente Student en cada equipo que se quiera supervisar.

## 4. Descubrimiento de equipos

NetSupport School documenta las siguientes modalidades:

| Modalidad | Descripción |
| --- | --- |
| Room | Conexión mediante aulas configuradas. |
| PC | Selección por nombres de computadoras. |
| User | Selección por nombres de usuarios. |
| Browse | Exploración de equipos disponibles en la red. |
| SIS | Integración con sistemas de información educativa. |

Room es la modalidad predeterminada documentada.

El producto utiliza descubrimiento UDP en determinadas
modalidades y conexiones TCP/IP.

Su documentación técnica identifica el puerto 5405 TCP/UDP
como uno de los utilizados para conexión y descubrimiento.
Este dato describe el producto y no determina los puertos
que utilizará Edunex.

## 5. DHCP y cambios de dirección IP

NetSupport School no requiere que todas las computadoras
tengan una misma dirección IP.

La búsqueda por aula, nombres o exploración permite localizar
equipos sin mantener necesariamente una lista de IP estáticas.

El Connectivity Server opcional permite registrar la
disponibilidad y dirección IP actual de cada Student.

El Tutor puede consultar estos registros para localizar
los equipos mediante su dirección actual.

Este mecanismo resulta especialmente útil en redes donde
las computadoras cambian de punto de acceso o reciben nuevas IP.

No se ha verificado que la escuela que motiva Edunex utilice
el Connectivity Server.

## 6. Subredes y limitaciones

NetSupport School permite configurar la búsqueda en subredes
adicionales.

Sin embargo, la documentación advierte que determinadas
infraestructuras pueden impedir el tránsito de broadcast.

Por tanto, compartir una institución o un nombre de red Wi-Fi
no garantiza por sí mismo la comunicación entre equipos.

Las VLAN, las reglas de firewall y el aislamiento de clientes
pueden afectar el descubrimiento.

## 7. Seguridad y autenticación

Entre las opciones documentadas se encuentran:

- Clave de seguridad compartida entre Tutor y Student.
- Contraseña de protección de la configuración.
- Confirmación del usuario para determinadas conexiones.
- Mensajes visibles al conectar o visualizar un equipo.
- Opciones de cifrado en el Connectivity Server.

Algunas de estas protecciones son configurables y opcionales.

No se ha verificado el protocolo criptográfico utilizado
internamente para todas las modalidades y versiones.

Edunex no deberá adoptar la confianza automática entre
equipos únicamente por encontrarse en una misma red.

## 8. Captura y transmisión de pantallas

NetSupport School permite:

- Visualizar miniaturas de múltiples estudiantes.
- Ajustar la representación de las miniaturas.
- Abrir vistas individuales.
- Visualizar varias pantallas en ventanas independientes.
- Trabajar con equipos que utilizan varios monitores.
- Realizar asistencia mediante control remoto.

La documentación confirma estas capacidades funcionales.

No se ha identificado documentación pública suficiente para
determinar con precisión sus algoritmos internos de captura,
compresión, codificación o gestión del ancho de banda.

No se atribuirán tecnologías específicas no verificadas.

## 9. Catálogo funcional

- Supervisión de pantallas.
- Asistencia y control remoto.
- Demostraciones de pantalla.
- Mensajería y comunicación educativa.
- Gestión de aplicaciones y navegación.
- Distribución de materiales y archivos.
- Administración de dispositivos.
- Herramientas de evaluación.
- Encuestas y seguimiento educativo.

Edunex seleccionará estas funcionalidades según prioridad,
viabilidad y requisitos de privacidad.

No se contempla reproducir funciones de captura de
pulsaciones ni vigilancia encubierta.

## 10. Licenciamiento

NetSupport School utiliza licenciamiento comercial
por dispositivos.

Su sitio oficial ofrece una prueba temporal de 30 días
para hasta 40 dispositivos.

La licencia comercial concede derechos de utilización,
pero no equivale a una licencia de código abierto.

Edunex será una implementación independiente y no utilizará
código, recursos gráficos ni interfaces propietarias
de NetSupport School.

## 11. Lecciones aplicables a Edunex

Propuestas:

1. Utilizar un único instalador con selección de modo.
2. Organizar dispositivos mediante aulas.
3. Descubrir equipos sin exigir IP estáticas.
4. Recuperar conexiones cuando cambien las direcciones IP.
5. Mostrar estados y causas de errores comprensibles.
6. Supervisar mediante una cuadrícula de miniaturas.
7. Mantener una configuración inicial sencilla.
8. Implementar autorización explícita entre dispositivos.

La referencia será funcional, no una reproducción exacta
de su interfaz o implementación.

## 12. Fuentes oficiales

[N1] Conexión con estudiantes:
https://help.netsupportschool.com/en-windows/Content/Windows/Using-tutor/connecting_to_students.html

[N2] Connectivity Server:
https://help.netsupportschool.com/en-windows/Content/Windows/NCS/NCS.html

[N3] Búsqueda en subredes:
https://help.netsupportschool.com/en-windows/Content/Windows/Technical/configuring_for_subnet_browsing.html

[N4] Puertos TCP/IP:
https://kb.netsupportsoftware.com/knowledge-base/tcp-ip-port-numbers-used-in-netsupport-school/

[N5] Tipos de instalación:
https://help.netsupportschool.com/en-windows/Content/Windows/Installation/select_setup_type.html

[N6] Seguridad del estudiante:
https://help.netsupportschool.com/en-windows/Content/Windows/Settings/student_security_settings.html

[N7] Visualización de pantallas:
https://help.netsupportschool.com/en-windows/Content/Windows/Using-tutor/viewing_a_student.html

[N8] Funcionalidades:
https://www.netsupportschool.com/features/

[N9] Licenciamiento:
https://help.netsupportschool.com/en-windows/Content/Windows/Technical/licensing.html

[N10] Prueba comercial:
https://www.netsupportschool.com/download/

[N11] Seguridad del Connectivity Server:
https://help.netsupportschool.com/en-windows/Content/Windows/NCS/ncs-utility-security-tab.html

## 13. Estado de la investigación

Investigación documental completada.

No se realizaron pruebas de laboratorio, análisis de código
propietario ni mediciones de rendimiento del producto.

# Edunex — Comparación de soluciones

## 1. Propósito

Comparar NetSupport School, Veyon y RustDesk para
identificar mecanismos, funcionalidades y decisiones
de ingeniería aplicables al desarrollo de Edunex.

- Fecha: 30 de diciembre de 2026.
- Estado: Investigación documental completada.
- Alcance: Funcional y técnico.
- Documentos asociados: NETSUPPORT.md, VEYON.md, RUSTDESK.md.

## 2. Referencias principales

| Producto | Tipo de referencia |
| --- | --- |
| NetSupport School | Funcionalidad y facilidad de uso. |
| Veyon | Gestión educativa de código abierto. |
| RustDesk | Captura, transmisión y arquitectura en Rust. |

Edunex será un producto independiente.

No se pretende reproducir interfaces propietarias
ni incorporar código de terceros sin autorización
de sus respectivas licencias.

## 3. Comparación funcional

| Característica | NetSupport | Veyon | RustDesk | Edunex (objetivo) |
| --- | --- | --- | --- | --- |
| Código abierto | No | Sí | Sí | Sí |
| Gestión de aulas | Sí | Sí | No especializada | Sí |
| Descubrimiento LAN | Sí | Complemento comercial | Sí | Sí |
| IP estáticas obligatorias | No | No | No | No |
| Identificación por aula | Sí | Ubicaciones | No especializada | Sí |
| Supervisión simultánea | Sí | Sí | No verificada como aula | Sí |
| Vista individual | Sí | Sí | Sí | Sí |
| Control remoto | Sí | Sí | Sí | Sí |
| Bloqueo de pantalla | Sí | Sí | Parcial | Sí |
| Mensajería educativa | Sí | Sí | No especializada | Sí |
| Demostración de pantalla | Sí | Sí | No especializada | Sí |
| Transferencia de archivos | Sí | Sí, según función | Sí | Sí |
| Restricciones educativas | Sí | Según función o complemento | No especializada | Futuro |
| Aplicación local | Sí | Sí | Sí | Sí |
| Licencia | Comercial | GPL v2 | AGPL v3 | GPL-3.0 (acordada) |

Las características de Edunex son objetivos y no
representan funcionalidades implementadas.

## 4. Conectividad y DHCP

NetSupport School ofrece descubrimiento por red,
aula y otros criterios.

Veyon utiliza un directorio de computadoras y dispone
de descubrimiento mediante un complemento adicional.

RustDesk utiliza normalmente infraestructura de
identificación y ofrece opciones de descubrimiento LAN
y acceso directo por IP.

Edunex buscará incorporar descubrimiento automático
gratuito dentro de su instalación principal.

No exigirá direcciones IP estáticas ni modificará
la configuración IP de los equipos.

La dirección IP será un dato de conexión variable,
no la identidad permanente del dispositivo.

## 5. Hipótesis sobre el entorno escolar

Se ha reportado que Veyon presentó dificultades
de configuración en la escuela que motiva Edunex,
mientras que NetSupport School resultó más sencillo.

La evidencia disponible no permite determinar
la causa exacta.

Posibles explicaciones:

- Direcciones IP dinámicas.
- Directorio de computadoras basado en IP.
- Resolución de nombres inadecuada.
- Configuración de autenticación.
- Ausencia del complemento Network Discovery.
- Restricciones de comunicación de la infraestructura.

Estas hipótesis deberán comprobarse durante
las pruebas autorizadas en la escuela.

## 6. Propuesta de arquitectura de Edunex

### Aplicación unificada

Edunex será una aplicación de escritorio distribuida
mediante un único instalador para Windows x64.

Dispondrá de dos modos:

- Docente: gestión del aula y administración de Edunex.
- Estudiante: participación y conexión autorizada.

No existirá un modo administrativo independiente.

Los componentes internos podrán diferenciarse sin
obligar al usuario a instalar aplicaciones adicionales.

### Tecnologías acordadas

- Rust.
- Tauri 2.
- React.
- TypeScript.
- Vite.
- Cargo.
- npm.
- Git y GitHub.

Las bibliotecas específicas deberán seleccionarse
durante la etapa de arquitectura.

### Comunicación propuesta

- Descubrimiento local mediante mDNS o UDP.
- Identidad persistente de instalación.
- Identidad criptográfica verificable.
- Emparejamiento inicial autorizado.
- Comunicaciones autenticadas y cifradas.
- Detección de disponibilidad.
- Reconexión automática.
- Organización de computadoras por aula.

Se evaluará TLS con bibliotecas mantenidas.

No se desarrollará criptografía propia.

## 7. Descubrimiento y autorización

El descubrimiento no otorgará acceso a un dispositivo.

El flujo conceptual será:

1. Detectar instalaciones Edunex disponibles.
2. Mostrar la información mínima de identificación.
3. Vincular los dispositivos mediante autorización.
4. Verificar sus identidades criptográficas.
5. Establecer una conexión protegida.
6. Habilitar las operaciones permitidas.
7. Recuperar conexiones previamente autorizadas.

Los equipos no vinculados no podrán transmitir
pantallas ni recibir operaciones administrativas.

Los dispositivos conservarán su identidad ante
cambios de dirección IP.

## 8. Cuentas y sesiones

Se conservan las decisiones de PROJECT.md revisión 0.3.

- El docente tendrá permisos administrativos en Edunex.
- Se utilizarán cuentas locales.
- No se exigirá correo electrónico ni Internet.
- El estudiante no tendrá una cuenta individual obligatoria.
- La sesión del docente podrá mantenerse iniciada
  después de apagar o reiniciar la computadora.
- La persistencia será configurable.
- Se permitirán múltiples perfiles locales autorizados.
- Las cuentas recordadas facilitarán el inicio de sesión.
- Se podrá cerrar sesión, olvidar o eliminar cuentas.
- La eliminación de una cuenta revocará sus sesiones.
- El cambio de modo requerirá autorización.

Propuestas técnicas:

- SQLite para configuración y perfiles.
- Argon2id para contraseñas.
- Tokens de sesión revocables.
- DPAPI en contexto del usuario de Windows para
  proteger los secretos de sesión persistente.

La persistencia no guardará la contraseña original.

Las operaciones administrativas sensibles requerirán
una autenticación apropiada.

En computadoras compartidas se deberá contemplar
la desactivación de la persistencia y el bloqueo
de la aplicación.

El docente autorizado por Edunex no adquiere
automáticamente permisos administrativos de Windows.

## 9. Captura y supervisión

Se investigarán las siguientes alternativas de Windows:

- Windows Graphics Capture.
- Desktop Duplication API (DXGI).
- GDI como alternativa de compatibilidad, si es necesario.

La selección definitiva dependerá de las pruebas
de funcionamiento, privacidad y rendimiento.

### Supervisión mediante miniaturas

Cada equipo transmitirá imágenes de resolución y
frecuencia moderadas para reducir el consumo total.

Parámetros experimentales iniciales:

- Resolución: 320x180 píxeles.
- Frecuencia: 1 imagen por segundo.
- Formato inicial candidato: JPEG.
- Calidad adaptable.
- Transmisión únicamente durante supervisión autorizada.

Estos valores no representan requisitos definitivos.

### Visualización individual

La selección de un estudiante podrá activar una
transmisión de mayor resolución y frecuencia.

La visualización individual contemplará frecuencias
configurables de 5, 10, 15, 30, 60, 90, 120 y 144 FPS.

También se contempla una modalidad de máxima frecuencia
disponible, determinada por las capacidades del equipo
de origen, captura, codificación, red, decodificación
y visualización del equipo receptor.

Las frecuencias superiores a 30 FPS serán objetivos
de desarrollo sujetos a validación técnica.

La estabilidad del MVP tendrá prioridad sobre alcanzar
las frecuencias máximas.
La calidad deberá disminuir cuando las condiciones
del equipo o la red lo requieran.

No se almacenarán permanentemente las capturas
como comportamiento predeterminado.

## 10. Estimación teórica de ancho de banda

Propuesta de cálculo:

Ancho de banda = equipos x imágenes por segundo
                 x tamaño comprimido de cada imagen.

Ejemplo experimental:

- 30 equipos.
- 1 imagen por segundo por equipo.
- 25 KiB por imagen.

Resultado aproximado: 6.144 Mbps de datos visuales.

La estimación excluye cabeceras de protocolos,
cifrado, mensajes y retransmisiones.

El tamaño real de una imagen dependerá del contenido,
resolución y compresión.

No se trata de una medición de rendimiento.

## 11. Instalación y experiencia de usuario

El asistente inicial deberá permitir:

- Seleccionar el modo de funcionamiento.
- Crear o seleccionar una cuenta de docente autorizada.
- Crear o seleccionar un aula.
- Identificar las computadoras.
- Vincular dispositivos.
- Verificar la conectividad.

Las instalaciones ya configuradas conservarán
su información después de reiniciar.

La operación cotidiana no deberá exigir al docente
consultar o introducir las direcciones IP.

Cada computadora supervisada necesitará tener
Edunex instalado y autorizado.

El despliegue masivo será una posible ampliación futura.

## 12. Seguridad y privacidad

Principios obligatorios:

- Autenticación antes de operaciones administrativas.
- Autorización explícita entre instalaciones.
- Cifrado de comunicaciones.
- Supervisión visible.
- Separación entre descubrimiento y permisos.
- Revocación de accesos.
- Protección de credenciales.
- Limitación de operaciones al entorno autorizado.
- Ausencia de supervisión encubierta.
- Ausencia de captura de pulsaciones.
- Ausencia de acceso a cámaras y micrófonos en el MVP.
- Ausencia de almacenamiento permanente de pantallas
  como comportamiento predeterminado.

No se evadirán restricciones de red ni del sistema
operativo para establecer conexiones.

## 13. Estrategia de licenciamiento

Se acuerda GPL-3.0 para Edunex. Queda pendiente instalar
el texto oficial de licencia y verificar las dependencias.

Alternativas consideradas durante la investigación:

- MIT.
- Apache License 2.0.
- GPL v3.
- AGPL v3.

La validación de compatibilidad deberá considerar:

- Objetivos de distribución.
- Protección del carácter abierto del proyecto.
- Compatibilidad con sus dependencias.
- Posible reutilización de componentes.

No se incorporará automáticamente código GPL o AGPL
a un proyecto con otra licencia.

Se priorizará la implementación propia y el uso de
bibliotecas compatibles con la licencia seleccionada.

## 14. Riesgos técnicos

| Riesgo | Prioridad | Mitigación propuesta |
| --- | --- | --- |
| Aislamiento de equipos en la LAN | Crítica | Diagnóstico y pruebas autorizadas. |
| Acceso no autorizado | Crítica | Identidad, autenticación y autorización. |
| Cambios de dirección IP | Alta | Redescubrimiento e identidad persistente. |
| Consumo excesivo de red | Alta | Miniaturas y calidad adaptable. |
| Captura incompatible | Alta | Evaluación de APIs de Windows. |
| Sesiones docentes desprotegidas | Alta | Persistencia configurable y bloqueo. |
| Incompatibilidad de licencias | Alta | Revisión previa de dependencias. |
| Problemas de instalación | Alta | Asistente y pruebas en Windows. |
| Plazo de entrega limitado | Alta | Priorizar el núcleo operativo. |

## 15. Pruebas de viabilidad recomendadas

### Conectividad

- Detectar instalaciones en una LAN autorizada.
- Reconocer dispositivos después de cambios de IP.
- Redescubrir al docente después de reiniciar.
- Recuperar conexiones interrumpidas.
- Trabajar sin acceso a Internet.

### Seguridad

- Rechazar equipos no vinculados.
- Rechazar operaciones del modo estudiante
  reservadas al modo docente.
- Invalidar sesiones cerradas o eliminadas.
- Verificar la identidad del dispositivo.
- Impedir que cambiar de modo otorgue acceso
  automático al aula.

### Captura

- Capturar el escritorio autorizado.
- Mostrar una miniatura.
- Mostrar una vista individual.
- Recuperar la captura después de errores.
- Medir rendimiento con múltiples conexiones.

### Instalación

- Instalar utilizando un único paquete.
- Configurar ambos modos.
- Conservar los perfiles después de reiniciar.
- Verificar el funcionamiento con permisos apropiados.

## 16. Prioridad de implementación

Las siguientes funcionalidades forman el núcleo
inmediato del proyecto:

1. Aplicación unificada y selección de modo.
2. Autenticación local del docente.
3. Descubrimiento automático LAN.
4. Identificación y emparejamiento.
5. Conexiones seguras y reconexión.
6. Panel de computadoras.
7. Supervisión mediante miniaturas.
8. Visualización individual.
9. Mensajería y bloqueo autorizado.
10. Instalación simplificada.

Las funciones restantes se mantienen en el roadmap.

## 17. Referencias técnicas complementarias

[C1] Windows Graphics Capture:
https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture

[C2] Desktop Duplication API:
https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/desktop-dup-api

[C3] Protección de datos mediante DPAPI:
https://learn.microsoft.com/en-us/windows/desktop/api/dpapi/nf-dpapi-cryptprotectdata

[C4] OWASP Password Storage:
https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html

Las referencias específicas de los tres productos
se encuentran en sus documentos individuales.

## 18. Conclusiones

NetSupport School representa la mejor referencia
funcional para la facilidad de conexión deseada.

Veyon demuestra la viabilidad de una herramienta
educativa de código abierto y aporta referencias
útiles para la supervisión mediante miniaturas.

RustDesk aporta referencias técnicas relevantes
para desarrollar el motor nativo en Rust.

La propuesta diferenciadora de Edunex será combinar:

- Descubrimiento automático gratuito.
- Aplicación e instalador unificados.
- Gestión educativa especializada.
- Facilidad de configuración.
- Funcionamiento local.
- Seguridad y privacidad.
- Arquitectura modular.
- Identidad visual propia.

La investigación no confirma todavía la viabilidad
del rendimiento esperado en un aula real.

Las decisiones de implementación deberán validarse
mediante prototipos y pruebas independientes.

Se mantienen como objetivos temporales el 6 y el
11 de enero de 2027, sin comprometer la seguridad
para cumplir dichas fechas.

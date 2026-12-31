# Edunex — Definición del proyecto

> Open Source Classroom Management

## 1. Información general

| Aspecto | Descripción |
| --- | --- |
| Nombre | Edunex |
| Significado | Education + Nexus |
| Categoría | Classroom Management Software |
| Tipo | Aplicación de escritorio |
| Distribución | Gratuita y de código abierto |
| Plataforma inicial | Windows x64 |
| Idioma inicial | Español |
| Infraestructura | Red de área local (LAN) |
| Estado | Predevelopment |

## 2. Descripción

Edunex es un sistema de gestión de aulas informáticas
orientado a facilitar la supervisión, comunicación,
asistencia y administración de computadoras dentro
de instituciones educativas.

Edunex será una aplicación de escritorio unificada,
distribuida mediante un único instalador y con dos
modos principales de funcionamiento:

- Modo docente (Teacher Mode): permite gestionar,
  supervisar y administrar el aula.
- Modo estudiante (Student Mode): permite conectar
  el equipo con un docente autorizado.

El modo se seleccionará durante la configuración
inicial y se conservará entre ejecuciones.

Los cambios de modo requerirán autorización
administrativa. El modo docente no otorgará por
sí mismo acceso a otros dispositivos.

Ambos modos compartirán una interfaz tecnológica
basada en Tauri, React y TypeScript, así como
componentes internos desarrollados en Rust.

La comunicación se realizará mediante una red
local autenticada y cifrada.

El sistema podrá utilizar componentes auxiliares
internos sin requerir que el usuario instale
aplicaciones adicionales.

Edunex buscará ofrecer una experiencia moderna,
intuitiva, eficiente y accesible, sin depender de
suscripciones comerciales ni de servicios externos
para sus funcionalidades esenciales.

## 3. Origen del proyecto

Edunex surge a partir de una necesidad real observada
en la enseñanza de informática dentro de una
institución de educación secundaria.

La utilización de herramientas de gestión de aulas
permite al docente supervisar las actividades de los
estudiantes, brindar asistencia y facilitar el
desarrollo de las clases.

Sin embargo, algunas soluciones comerciales requieren
licencias de pago, mientras que determinadas
alternativas gratuitas pueden presentar dificultades
de configuración para usuarios sin conocimientos
avanzados de administración de redes.

Una de las dificultades identificadas en el entorno
educativo que motiva este proyecto es la gestión
de conexiones cuando las direcciones IP de las
computadoras cambian.

La causa específica de estos cambios deberá
confirmarse mediante pruebas en la infraestructura
de la institución.

Esta situación motiva el desarrollo de una alternativa
que priorice el descubrimiento automático de equipos,
la facilidad de configuración y la estabilidad
de las conexiones.

## 4. Problemática

Los docentes de informática requieren herramientas
que permitan administrar múltiples computadoras
durante una clase.

Entre las dificultades que Edunex pretende abordar
se encuentran:

- Costos de adquisición de determinadas soluciones.
- Complejidad de configuración inicial.
- Dependencia de configuraciones manuales de red.
- Cambios en las direcciones IP de los dispositivos.
- Dificultades para recuperar conexiones perdidas.
- Necesidad de supervisar múltiples equipos.
- Limitaciones de recursos en computadoras escolares.
- Necesidad de brindar asistencia a los estudiantes.
- Falta de herramientas accesibles para gestionar
  actividades dentro del aula.

Estas dificultades representan necesidades de diseño
del proyecto y no implican que todas las soluciones
existentes presenten las mismas limitaciones.

## 5. Justificación

El desarrollo de Edunex busca proporcionar una
alternativa gratuita y de código abierto que reduzca
las barreras económicas y técnicas relacionadas
con la gestión de aulas informáticas.

El proyecto pretende facilitar el trabajo del docente,
mejorar la organización de las actividades escolares
y ofrecer herramientas de supervisión y asistencia
dentro de un entorno autorizado.

Su arquitectura modular permitirá incorporar
funcionalidades de manera progresiva, mantener
el sistema y adaptarlo a diferentes necesidades
educativas.

## 6. Misión

Facilitar la enseñanza en aulas informáticas mediante
herramientas de supervisión, comunicación y
administración sencillas, seguras y accesibles.

## 7. Visión

Convertir a Edunex en una alternativa gratuita,
moderna y de código abierto para la gestión de aulas
informáticas, capaz de evolucionar mediante el
desarrollo continuo y las contribuciones de la
comunidad.

## 8. Propósito

Proporcionar a los docentes una herramienta que
centralice la gestión de las computadoras del aula
y reduzca la complejidad técnica necesaria para
utilizar sistemas de supervisión y asistencia.

## 9. Objetivo general

Desarrollar un sistema de escritorio gratuito y de
código abierto para la gestión de aulas informáticas,
que permita establecer comunicación segura entre
docentes y estudiantes, supervisar equipos autorizados
y facilitar las actividades educativas mediante
una interfaz moderna e intuitiva.

## 10. Objetivos específicos

1. Desarrollar una aplicación unificada con modos
   de funcionamiento para docentes y estudiantes.

2. Implementar mecanismos de descubrimiento
   automático de dispositivos en la red local.

3. Identificar los dispositivos de forma persistente
   sin depender exclusivamente de su dirección IP.

4. Establecer comunicaciones autenticadas y cifradas.

5. Implementar mecanismos de reconexión automática.

6. Permitir la supervisión visual de equipos
   previamente autorizados.

7. Facilitar la comunicación entre docentes
   y estudiantes.

8. Incorporar herramientas de gestión del aula.

9. Implementar progresivamente mecanismos de
   asistencia remota autorizada.

10. Mantener un consumo razonable de CPU,
    memoria y ancho de banda.

11. Simplificar la instalación y configuración.

12. Diseñar una arquitectura modular, mantenible
    y extensible.

13. Proteger la privacidad y seguridad de los
    usuarios y dispositivos.

14. Permitir el funcionamiento de las herramientas
    esenciales sin conexión a Internet.

## 11. Público objetivo

### Usuarios principales

- Docentes de informática.
- Docentes de asignaturas impartidas en laboratorios.
- Responsables de aulas informáticas.

### Usuarios secundarios

- Estudiantes.
- Administradores de sistemas.
- Personal de soporte técnico.
- Instituciones educativas.

### Instituciones potenciales

- Escuelas primarias.
- Escuelas secundarias.
- Instituciones de educación media superior.
- Universidades.
- Centros de capacitación.
- Laboratorios educativos.

## 12. Escenarios de uso

### Supervisión del aula

El docente visualiza los equipos autorizados
y consulta el estado de las actividades realizadas
durante la clase.

### Comunicación

El docente envía instrucciones, avisos o mensajes
a uno o varios estudiantes.

### Gestión de la atención

El docente utiliza herramientas autorizadas de
bloqueo temporal de pantalla para facilitar
explicaciones o instrucciones grupales.

### Asistencia técnica

El docente brinda asistencia a un estudiante
mediante herramientas de visualización y control
remoto autorizado.

### Demostraciones

El docente comparte su pantalla con los estudiantes
para explicar procedimientos o actividades.

### Distribución de materiales

El docente distribuye archivos, instrucciones
o recursos necesarios para las actividades.

### Recuperación de conexiones

El sistema intenta restablecer las conexiones
autorizadas después de interrupciones de red
o cambios en las direcciones IP.

Los escenarios avanzados podrán incorporarse
después de la primera entrega.

## 13. Alcance inicial

La primera versión operativa estará orientada a
computadoras con Windows de 64 bits conectadas
a una red local.

El producto mínimo viable incluirá:

- Aplicación unificada Edunex.
- Modo docente.
- Modo estudiante.
- Instalador único.
- Configuración persistente del modo.
- Descubrimiento automático de equipos.
- Identificación persistente de dispositivos.
- Emparejamiento autorizado.
- Comunicación autenticada y cifrada.
- Reconexión automática.
- Panel de equipos conectados.
- Supervisión mediante miniaturas.
- Visualización individual de pantallas.
- Mensajería básica.
- Bloqueo y desbloqueo autorizado.
- Indicadores visibles de supervisión.
- Gestión básica del aula.
- Instalación y configuración sencillas.

El alcance definitivo se establecerá mediante
los requisitos y las pruebas de viabilidad.

## 14. Alcance futuro

El proyecto podrá incorporar progresivamente:

- Asistencia y control remoto autorizado.
- Demostración de pantalla del docente.
- Transferencia de archivos.
- Distribución y recolección de trabajos.
- Administración de grupos.
- Restricciones de aplicaciones y navegación.
- Encuestas y cuestionarios.
- Inventario de equipos.
- Reportes de actividades administrativas.
- Administración de múltiples aulas.
- Actualizaciones automáticas.
- Compatibilidad con otros sistemas operativos.

La incorporación de estas funcionalidades dependerá
de su viabilidad, prioridad y seguridad.

## 15. Principios fundamentales

### Facilidad de uso

La aplicación deberá reducir la complejidad de
instalación, configuración y operación cotidiana.

### Conectividad automática

Edunex no deberá exigir direcciones IP estáticas
ni configuraciones manuales de direcciones IP
para su funcionamiento habitual.

El sistema deberá admitir redes con asignación
dinámica de direcciones mediante DHCP.

Cada instalación tendrá una identidad persistente
independiente de su dirección IP.

Los equipos deberán poder redescubrirse y recuperar
sus conexiones autorizadas después de cambios de IP.

La conectividad dependerá de las capacidades y
políticas de la infraestructura de red existente.

Edunex no modificará las configuraciones de red
de los equipos ni evadirá restricciones
institucionales para establecer conexiones.

### Seguridad

Las conexiones y operaciones deberán estar
autenticadas, autorizadas y protegidas.

### Privacidad y transparencia

La supervisión deberá ser visible y limitarse
a dispositivos y entornos educativos autorizados.

### Independencia de Internet

Las funcionalidades esenciales deberán operar
mediante la red local sin depender de servicios
externos.

### Eficiencia

El sistema deberá procurar un consumo razonable
de recursos y adaptarse a las capacidades de
las computadoras escolares.

### Código abierto

El proyecto buscará permitir el acceso, estudio,
modificación y distribución de su código fuente
conforme a la licencia seleccionada.

### Modularidad

La arquitectura deberá facilitar el mantenimiento,
las pruebas y la incorporación de funcionalidades.

### Accesibilidad

La interfaz deberá utilizar elementos claros,
legibles y comprensibles para sus usuarios.

## 16. Límites de uso

Edunex está destinado a la gestión de dispositivos
dentro de entornos educativos autorizados.

El proyecto no contempla:

- Supervisión encubierta.
- Captura de pulsaciones del teclado.
- Obtención de contraseñas o credenciales.
- Acceso a dispositivos no autorizados.
- Evasión de controles de seguridad del sistema.
- Evasión de restricciones de red institucionales.
- Transmisión de información a servidores externos
  sin autorización.
- Almacenamiento permanente de capturas de pantalla
  como comportamiento predeterminado.

La implementación deberá respetar las políticas
institucionales y los requisitos de privacidad
aplicables al entorno educativo.

## 17. Propuesta de valor

Edunex buscará diferenciarse mediante la combinación
de las siguientes características:

- Gratuidad.
- Código abierto.
- Interfaz moderna.
- Configuración simplificada.
- Descubrimiento automático de equipos.
- Identificación independiente de la dirección IP.
- Funcionamiento local.
- Comunicación segura.
- Arquitectura modular.
- Desarrollo orientado a necesidades educativas.

Estas características constituyen objetivos de
diseño y deberán validarse durante el desarrollo.

## 18. Tecnologías principales

| Componente | Tecnología |
| --- | --- |
| Lenguaje principal | Rust |
| Aplicación unificada | Tauri 2 |
| Interfaz de usuario | React y TypeScript |
| Herramienta frontend | Vite |
| Backend y componentes auxiliares | Rust nativo |
| Gestor de dependencias Rust | Cargo |
| Gestor de dependencias frontend | npm |
| Control de versiones | Git |
| Plataforma de colaboración | GitHub |

Las bibliotecas específicas se seleccionarán durante
la etapa de arquitectura e ingeniería.

## 19. Metodología de desarrollo

Edunex utilizará una metodología incremental
e iterativa.

Las funcionalidades se desarrollarán, probarán
y documentarán progresivamente.

El proyecto avanzará mediante bloques de trabajo
sin asignar duraciones fijas a cada etapa.

La planificación y el seguimiento se mantendrán
en ROADMAP.md, mientras que los cambios relevantes
se documentarán en CHANGELOG.md.

## 20. Objetivos temporales

- Primera entrega objetivo: 6 de enero de 2027.
- Fecha límite de referencia: 11 de enero de 2027.

Las fechas representan objetivos de planificación.

La entrega para uso real estará condicionada
a la validación de la seguridad, estabilidad
y funcionamiento en condiciones representativas
del aula.

## 21. Referencias del proyecto

Las siguientes aplicaciones serán investigadas
durante la formulación y el diseño técnico:

- NetSupport School.
- Veyon.
- RustDesk.

Edunex será un proyecto independiente y no
representará una distribución oficial ni una
afiliación con dichas aplicaciones.

## 22. Estado del documento

- Revisión: 0.5.
- Estado: Definición inicial.

Este documento establece la identidad y los
objetivos generales de Edunex.

Las decisiones específicas de implementación
se desarrollarán en los documentos de requisitos,
arquitectura, diseño e investigación.

## 23. Gestión de cuentas y sesiones

### Roles de funcionamiento

Edunex contará con dos roles principales:

- Docente: incluye las funciones administrativas
  de Edunex y las herramientas de gestión del aula.
- Estudiante: incluye las funciones de conexión,
  comunicación y participación en el aula.

No existirá un rol administrativo independiente
del docente en el alcance inicial.

Los permisos administrativos de Edunex no
implican permisos administrativos de Windows.

### Cuentas locales

El modo docente utilizará cuentas locales
protegidas mediante nombre de usuario y contraseña.

La creación y administración de cuentas deberá
realizarse mediante procedimientos autorizados.

El modo estudiante no requerirá cuentas
individuales obligatorias.

Las cuentas no dependerán de servicios externos,
correo electrónico ni conexión a Internet.

### Persistencia de sesiones

Edunex permitirá mantener iniciada la sesión
del docente después de cerrar la aplicación,
apagar o reiniciar la computadora.

La persistencia será configurable y estará
habilitada inicialmente como opción predeterminada.

Las sesiones persistentes deberán utilizar
credenciales de sesión protegidas y revocables.

El cierre de sesión manual, la eliminación de
la cuenta y el cambio de contraseña deberán
invalidar las sesiones correspondientes.

### Cuentas recordadas

Edunex permitirá recordar perfiles locales
para facilitar posteriores inicios de sesión.

Los perfiles podrán incluir:

- Nombre del docente.
- Nombre de usuario.
- Preferencias personales.
- Información visual del perfil.

Recordar una cuenta no implicará almacenar
su contraseña original.

El usuario podrá seleccionar una cuenta recordada
sin volver a introducir su nombre de usuario.

### Administración de cuentas

Edunex permitirá:

- Crear cuentas mediante autorización.
- Editar el perfil personal.
- Cambiar la contraseña.
- Administrar la persistencia de sesión.
- Bloquear temporalmente la aplicación.
- Cerrar sesión.
- Olvidar cuentas recordadas.
- Eliminar cuentas locales.

La eliminación de cuentas requerirá autenticación
y confirmación explícita.

Las cuentas eliminadas deberán dejar de aparecer
en el selector de perfiles y perder sus sesiones
y credenciales de acceso correspondientes.

La eliminación de la última cuenta de docente
deberá dejar protegidas las operaciones
administrativas hasta una nueva configuración
autorizada.

### Seguridad de cuentas

Las contraseñas no deberán almacenarse
en texto plano.

Las sesiones persistentes deberán protegerse
mediante mecanismos seguros del sistema operativo.

El sistema deberá contemplar la limitación de
intentos de autenticación, la revocación de
sesiones y la recuperación local autorizada.

La autenticación del docente será independiente
de la autorización criptográfica entre equipos.

Crear una cuenta de docente no otorgará acceso
automático a dispositivos del aula.

## 24. Rendimiento y visualización

Edunex diferenciará la supervisión simultánea
mediante miniaturas de la visualización individual.

La supervisión general priorizará la estabilidad,
la eficiencia y el consumo moderado de ancho de banda.

La visualización individual contemplará opciones
configurables de:

- Automática (opción predeterminada).
- Máxima frecuencia disponible.
- 5 FPS.
- 10 FPS.
- 15 FPS.
- 30 FPS.
- 60 FPS.
- 90 FPS.
- 120 FPS.
- 144 FPS.

Las opciones estarán disponibles mediante un selector
desplegable dentro de la configuración de visualización.

El modo automático buscará un equilibrio entre calidad,
fluidez y consumo de recursos.

El modo máximo buscará la mayor frecuencia sostenible
según las capacidades del hardware y de la red.

Los valores específicos representarán límites máximos
de frecuencia, sujetos a las capacidades reales
de transmisión y visualización.

El sistema podrá utilizar perfiles de ahorro,
equilibrado, rendimiento y automático.

La frecuencia efectiva dependerá de las capacidades
de captura, codificación, transmisión, decodificación
y visualización.

Se evaluará la aceleración por hardware y el uso
de códecs de video durante la etapa de ingeniería.

Ninguna frecuencia superior a 30 FPS se considerará
un requisito obligatorio para la primera entrega.

La licencia seleccionada para Edunex es GNU GPL v3.0.

La compatibilidad de bibliotecas y componentes
de terceros deberá verificarse antes de incorporarlos.

# Edunex — Requisitos funcionales

## 1. Convenciones

- RF: Requisito funcional.
- P0: Indispensable.
- P1: Ampliación prioritaria.
- P2: Incorporación posterior.

## 2. Instalación y configuración

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-001 | P0 | Distribuir Edunex mediante un único instalador. |
| RF-002 | P0 | Permitir seleccionar el modo docente o estudiante. |
| RF-003 | P0 | Conservar el modo después de reiniciar. |
| RF-004 | P0 | Proteger los cambios de modo mediante autorización. |
| RF-005 | P0 | Presentar un asistente de configuración inicial. |
| RF-006 | P1 | Facilitar el despliegue masivo autorizado. |

## 3. Cuentas y sesiones

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-007 | P0 | Crear cuentas locales autorizadas de docente. |
| RF-008 | P0 | Autenticar mediante usuario y contraseña. |
| RF-009 | P0 | Asociar permisos administrativos al docente. |
| RF-010 | P0 | Conservar sesiones mediante mecanismos protegidos. |
| RF-011 | P0 | Permitir configurar la persistencia de sesión. |
| RF-012 | P0 | Recordar perfiles sin almacenar contraseñas originales. |
| RF-013 | P0 | Mostrar un selector de cuentas recordadas. |
| RF-014 | P0 | Permitir editar el perfil personal. |
| RF-015 | P0 | Permitir cambiar la contraseña. |
| RF-016 | P0 | Permitir cerrar sesión. |
| RF-017 | P0 | Permitir olvidar una cuenta recordada. |
| RF-018 | P0 | Permitir eliminar cuentas con autenticación. |
| RF-019 | P0 | Revocar sesiones de cuentas eliminadas. |
| RF-020 | P0 | Permitir bloquear temporalmente Edunex. |
| RF-021 | P0 | Proteger operaciones si no existe un docente autorizado. |

El modo estudiante no requerirá cuentas individuales
obligatorias.

La creación de perfiles nuevos y la recuperación
de cuentas deberán estar protegidas.

## 4. Conectividad y dispositivos

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-022 | P0 | Descubrir instalaciones Edunex dentro de una LAN autorizada. |
| RF-023 | P0 | Evitar la exigencia de direcciones IP estáticas. |
| RF-024 | P0 | Asignar una identidad persistente a cada instalación. |
| RF-025 | P0 | Identificar equipos después de cambios de IP. |
| RF-026 | P0 | Autorizar el emparejamiento de dispositivos. |
| RF-027 | P0 | Verificar criptográficamente las identidades. |
| RF-028 | P0 | Establecer conexiones autenticadas y cifradas. |
| RF-029 | P0 | Detectar disponibilidad y desconexiones. |
| RF-030 | P0 | Recuperar conexiones autorizadas automáticamente. |
| RF-031 | P0 | Permitir revocar dispositivos vinculados. |
| RF-032 | P0 | Mostrar errores de conectividad comprensibles. |
| RF-033 | P0 | Limitar descubrimiento y conexión a redes permitidas. |

Descubrir un dispositivo no otorgará permisos de acceso.

## 5. Gestión de aulas

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-034 | P0 | Crear y configurar aulas. |
| RF-035 | P0 | Asignar equipos autorizados a un aula. |
| RF-036 | P0 | Mostrar equipos disponibles y desconectados. |
| RF-037 | P0 | Conservar nombres y configuraciones de equipos. |
| RF-038 | P0 | Seleccionar uno o varios dispositivos. |
| RF-039 | P1 | Organizar equipos en grupos. |
| RF-040 | P2 | Administrar múltiples aulas de forma avanzada. |

## 6. Supervisión de pantallas

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-041 | P0 | Capturar pantallas únicamente bajo supervisión autorizada. |
| RF-042 | P0 | Mostrar miniaturas actualizadas de los equipos. |
| RF-043 | P0 | Ajustar el tamaño de las miniaturas. |
| RF-044 | P0 | Abrir una visualización individual. |
| RF-045 | P0 | Finalizar la visualización individual. |
| RF-046 | P0 | Mostrar un indicador visible de supervisión. |
| RF-047 | P0 | Limitar la frecuencia de las transmisiones. |
| RF-048 | P0 | Permitir una modalidad de calidad automática. |
| RF-049 | P1 | Permitir seleccionar resoluciones avanzadas. |
| RF-050 | P1 | Ofrecer visualización individual a 60 FPS, según viabilidad. |
| RF-051 | P2 | Incorporar frecuencias de 90, 120 y 144 FPS. |
| RF-052 | P2 | Incorporar una modalidad de frecuencia máxima avanzada. |
| RF-053 | P1 | Permitir selección de monitores en equipos multimonitor. |

La frecuencia de visualización será configurable
mediante un selector desplegable.

Las opciones objetivo serán:

- Automática.
- Máxima frecuencia disponible.
- 5 FPS.
- 10 FPS.
- 15 FPS.
- 30 FPS.
- 60 FPS.
- 90 FPS.
- 120 FPS.
- 144 FPS.

Las opciones avanzadas estarán disponibles cuando
su implementación y validación sean satisfactorias.

## 7. Comunicación y gestión de atención

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-054 | P0 | Enviar mensajes a equipos individuales. |
| RF-055 | P0 | Enviar mensajes a múltiples equipos autorizados. |
| RF-056 | P0 | Mostrar avisos en el modo estudiante. |
| RF-057 | P0 | Bloquear temporalmente pantallas autorizadas. |
| RF-058 | P0 | Liberar el bloqueo temporal. |
| RF-059 | P0 | Recuperar el equipo de forma segura ante desconexiones. |
| RF-060 | P1 | Permitir solicitudes de asistencia. |

## 8. Asistencia y demostración

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-061 | P1 | Iniciar asistencia remota autorizada. |
| RF-062 | P1 | Mostrar un indicador visible de control remoto. |
| RF-063 | P1 | Finalizar el control remoto. |
| RF-064 | P1 | Compartir la pantalla del docente. |
| RF-065 | P1 | Mostrar demostraciones en equipos seleccionados. |
| RF-066 | P1 | Finalizar las demostraciones. |

La asistencia requerirá autorización y estará limitada
a las operaciones correspondientes a una sesión activa.

## 9. Gestión de archivos

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-067 | P1 | Transferir archivos a equipos autorizados. |
| RF-068 | P1 | Distribuir materiales educativos. |
| RF-069 | P1 | Recoger actividades de estudiantes. |
| RF-070 | P1 | Mostrar progreso y resultado de transferencias. |
| RF-071 | P1 | Permitir cancelar transferencias. |

Las transferencias utilizarán ubicaciones autorizadas
y comprobarán la integridad de los archivos.

## 10. Administración avanzada

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-072 | P2 | Administrar aplicaciones permitidas. |
| RF-073 | P2 | Administrar restricciones de navegación. |
| RF-074 | P2 | Reiniciar equipos autorizados. |
| RF-075 | P2 | Apagar equipos autorizados. |
| RF-076 | P2 | Encender equipos compatibles mediante Wake-on-LAN. |
| RF-077 | P2 | Consultar inventario básico de hardware y software. |

Las operaciones disruptivas requerirán confirmación.

## 11. Evaluación educativa

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-078 | P2 | Crear encuestas. |
| RF-079 | P2 | Crear cuestionarios básicos. |
| RF-080 | P2 | Recopilar respuestas. |
| RF-081 | P2 | Generar reportes educativos. |

## 12. Diagnóstico y configuración

| ID | Prioridad | Requisito |
| --- | --- | --- |
| RF-082 | P0 | Mostrar el estado de conexión. |
| RF-083 | P0 | Mostrar causas de errores conocidas. |
| RF-084 | P0 | Configurar preferencias de usuario. |
| RF-085 | P0 | Conservar configuraciones localmente. |
| RF-086 | P0 | Mostrar la versión de Edunex. |
| RF-087 | P1 | Mostrar información de rendimiento y latencia. |
| RF-088 | P1 | Permitir personalizar la apariencia. |
| RF-089 | P1 | Incorporar soporte completo de español e inglés. |
| RF-090 | P2 | Incorporar actualizaciones automáticas seguras. |

## 13. Estado

Total inicial: 90 requisitos funcionales.

Todos los requisitos se encuentran pendientes de
implementación y validación.

El catálogo es evolutivo y podrá incorporar requisitos
adicionales conforme avance el proyecto.

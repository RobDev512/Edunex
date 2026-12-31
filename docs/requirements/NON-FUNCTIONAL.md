# Edunex — Requisitos no funcionales

## 1. Convenciones

RNF identifica los requisitos no funcionales.

Las metas de rendimiento deberán validarse mediante
pruebas y mediciones reproducibles.

## 2. Rendimiento y eficiencia

| ID | Requisito |
| --- | --- |
| RNF-001 | Mantener un consumo razonable de CPU. |
| RNF-002 | Mantener un consumo razonable de memoria. |
| RNF-003 | Limitar el ancho de banda de las miniaturas. |
| RNF-004 | Diferenciar miniaturas y visualización individual. |
| RNF-005 | Adaptar la calidad según la disponibilidad de recursos. |
| RNF-006 | Evitar acumulaciones ilimitadas de imágenes pendientes. |
| RNF-007 | Mantener una interfaz receptiva durante las transmisiones. |
| RNF-008 | Priorizar la estabilidad sobre la frecuencia máxima. |
| RNF-009 | Evaluar una capacidad orientativa de 30 estudiantes. |
| RNF-010 | Evaluar captura y codificación aceleradas por hardware. |

## 3. Seguridad

| ID | Requisito |
| --- | --- |
| RNF-011 | Utilizar autenticación para operaciones administrativas. |
| RNF-012 | No almacenar contraseñas en texto plano. |
| RNF-013 | Utilizar mecanismos mantenidos de hash de contraseñas. |
| RNF-014 | Proteger los secretos persistentes mediante el sistema operativo. |
| RNF-015 | Utilizar sesiones revocables. |
| RNF-016 | Cifrar las comunicaciones que transporten datos sensibles. |
| RNF-017 | Verificar identidades y permisos antes de operaciones remotas. |
| RNF-018 | Rechazar dispositivos no autorizados. |
| RNF-019 | Evitar credenciales predeterminadas universales. |
| RNF-020 | Limitar intentos repetidos de autenticación. |
| RNF-021 | Proteger el almacenamiento de configuraciones sensibles. |
| RNF-022 | Utilizar privilegios mínimos necesarios. |
| RNF-023 | No desarrollar criptografía propia. |
| RNF-024 | Validar mensajes y tamaños de datos recibidos. |

## 4. Privacidad

| ID | Requisito |
| --- | --- |
| RNF-025 | Limitar la supervisión a dispositivos autorizados. |
| RNF-026 | Mostrar indicadores visibles durante la supervisión. |
| RNF-027 | No almacenar permanentemente capturas por defecto. |
| RNF-028 | No registrar contraseñas ni secretos en logs. |
| RNF-029 | Limitar los datos almacenados a los necesarios. |
| RNF-030 | Permitir revocar accesos y sesiones. |
| RNF-031 | Limitar el uso a entornos educativos autorizados. |
| RNF-032 | Evitar recopilación de datos para servicios externos. |

El despliegue escolar deberá contar con autorización
institucional, información clara a los usuarios y las
garantías de privacidad aplicables a estudiantes menores.

## 5. Fiabilidad

| ID | Requisito |
| --- | --- |
| RNF-033 | Recuperar conexiones después de interrupciones temporales. |
| RNF-034 | Gestionar cambios de dirección IP. |
| RNF-035 | Manejar desconexiones inesperadas. |
| RNF-036 | Evitar que un equipo desconectado bloquee el panel general. |
| RNF-037 | Recuperar de manera segura operaciones de bloqueo temporal. |
| RNF-038 | Conservar configuraciones después de reinicios. |
| RNF-039 | Gestionar errores de captura sin cerrar toda la aplicación. |
| RNF-040 | Mantener mensajes de error claros. |

## 6. Usabilidad y accesibilidad

| ID | Requisito |
| --- | --- |
| RNF-041 | Ofrecer una instalación y configuración sencillas. |
| RNF-042 | Evitar la configuración manual habitual de direcciones IP. |
| RNF-043 | Utilizar interfaces diferenciadas por modo. |
| RNF-044 | Mantener controles claros y consistentes. |
| RNF-045 | Proporcionar información visual sobre los estados. |
| RNF-046 | Utilizar español como idioma inicial. |
| RNF-047 | Preparar el sistema para internacionalización. |
| RNF-048 | Permitir adaptar la interfaz a distintas resoluciones. |

## 7. Compatibilidad e independencia

| ID | Requisito |
| --- | --- |
| RNF-049 | Orientar el desarrollo inicial a Windows x64. |
| RNF-050 | Comprobar compatibilidad en Windows 10 y 11 según dependencias. |
| RNF-051 | Mantener compatibilidad con Ethernet y Wi-Fi. |
| RNF-052 | No requerir Internet para funciones esenciales. |
| RNF-053 | No exigir un servidor externo en el funcionamiento habitual. |
| RNF-054 | Respetar las restricciones institucionales de red. |

## 8. Mantenibilidad y calidad

| ID | Requisito |
| --- | --- |
| RNF-055 | Utilizar una arquitectura modular. |
| RNF-056 | Separar interfaz, red, seguridad y captura. |
| RNF-057 | Mantener documentación técnica actualizada. |
| RNF-058 | Utilizar control de versiones mediante Git. |
| RNF-059 | Incorporar pruebas unitarias y de integración. |
| RNF-060 | Aplicar herramientas de calidad de código. |
| RNF-061 | Revisar las dependencias antes de incorporarlas. |
| RNF-062 | Mantener compatibilidad con la licencia de Edunex. |

## 9. Distribución

| ID | Requisito |
| --- | --- |
| RNF-063 | Distribuir Edunex mediante un instalador unificado. |
| RNF-064 | Documentar los requisitos de instalación. |
| RNF-065 | Mantener un versionado identificable. |
| RNF-066 | Facilitar la desinstalación autorizada. |

## 10. Validación

Antes de la primera entrega se deberá comprobar:

- Funcionamiento entre dos equipos independientes.
- Descubrimiento sin IP estáticas.
- Reconexión después de cambios de IP.
- Funcionamiento con Internet desconectado.
- Rechazo de equipos no autorizados.
- Inicio y cierre de sesiones.
- Persistencia configurable.
- Revocación de cuentas y dispositivos.
- Supervisión de múltiples equipos.
- Visualización individual.
- Mensajería.
- Recuperación segura de bloqueos temporales.
- Consumo de CPU, memoria y ancho de banda.
- Instalación en computadoras representativas del aula.

Los resultados se documentarán durante las etapas
de arquitectura, implementación y validación.

## 11. Estado

Total inicial: 66 requisitos no funcionales.

Las metas específicas podrán ajustarse después de
obtener mediciones de los prototipos.

Los requisitos todavía no se consideran satisfechos.

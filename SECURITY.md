# Seguridad de Edunex

## Estado

Edunex se encuentra en desarrollo y todavía no dispone
de una versión estable apta para producción.

Las pruebas existentes no constituyen una auditoría
integral de seguridad.

## Principios

- Autenticación y autorización independientes.
- Contraseñas protegidas mediante Argon2id.
- Comunicaciones autenticadas entre dispositivos.
- Emparejamiento autorizado previamente.
- Privilegios mínimos.
- Supervisión visible y autorizada.
- Protección de credenciales y datos locales.
- Revocación de sesiones y dispositivos.

## Limitaciones actuales

La protección de los modos de funcionamiento, las sesiones
persistentes y la autorización entre equipos todavía
requieren integración.

Edunex no debe desplegarse en entornos educativos reales
hasta validar esos mecanismos.

## Reporte de vulnerabilidades

No publicar contraseñas, claves privadas, datos personales
ni información de estudiantes en reportes públicos.

Las vulnerabilidades deberán comunicarse de forma privada
al responsable del proyecto.

El canal formal de divulgación de vulnerabilidades se
establecerá antes de la primera distribución pública.

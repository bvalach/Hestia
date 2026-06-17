# Public Documentation Policy

Esta politica define que se puede publicar sobre Hestia sin comprometer a su
autora, a sus usuarios ni el know-how operativo que no necesita estar en abierto.

## Principio

La documentacion publica debe ayudar a las personas a instalar, entender,
proteger y auditar Hestia. No debe funcionar como diario interno, exposicion de
infraestructura real ni guia ofensiva.

## Publicable

- Arquitectura de alto nivel.
- Limites de despliegue: local, on-device u on-prem controlado.
- Controles defensivos y buenas practicas de configuracion.
- Comandos de desarrollo necesarios para construir y probar el proyecto.
- Ejemplos con rutas ficticias, datos demo y tokens claramente falsos.
- Politicas de reporte privado y mantenimiento.

## No Publicable

- Rutas locales reales, nombres de usuario, nombres de empresa o documentos
  privados.
- Tokens, claves, hashes de artefactos privados, logs o capturas sin sanitizar.
- Diarios de desarrollo con resultados de pruebas locales, puertos vivos,
  modelos instalados o errores de entorno.
- Hallazgos internos con suficiente detalle para reproducir un abuso contra una
  version no actualizada.
- Procedimientos paso a paso para explotar un fallo. La version publica debe
  explicar impacto y mitigacion, no servir como receta.

## Como Escribir Riesgos Sin Dar Malas Ideas

Preferir:

```text
La API local debe permanecer en loopback salvo configuracion explicita. Si se
habilita acceso LAN, exige token, restringe origenes y registra clientes.
```

Evitar:

```text
Secuencia exacta de peticiones, rutas y condiciones que permitirian abusar de una
instalacion mal configurada.
```

## Versiones Internas

Si hace falta conservar detalle tecnico para mantenimiento, guardalo fuera de la
documentacion publica:

- `project-status.md` para diario local, ignorado por Git.
- `docs/private/` para auditorias internas, tambien ignorado.
- Sistemas privados de gestion de incidencias o notas cifradas.

## Revision Antes De Publicar

Antes de publicar una captura, informe o release:

- buscar `/Users/`, rutas absolutas, nombres propios y nombres de empresa;
- buscar `token`, `secret`, `password`, `api_key`, `Authorization` y similares;
- confirmar que los ejemplos usan placeholders;
- confirmar que las mitigaciones defensivas siguen siendo claras;
- mover a privado cualquier analisis que sea mas util para atacar que para
  proteger.

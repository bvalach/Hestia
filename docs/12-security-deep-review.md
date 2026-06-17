# Security Review Summary

Fecha: 2026-06-17

## Proposito Publico

Este documento resume la revision de seguridad de Hestia en formato publicable.
La version publica conserva los riesgos, decisiones y medidas defensivas que
ayudan a proteger una instalacion local, pero omite rutas reales, diarios de
prueba, artefactos internos y pasos detallados que no son necesarios para operar
el proyecto con seguridad.

## Alcance

Se revisaron las superficies principales de Hestia:

- API local y limites de exposicion;
- configuracion local y secretos;
- proyectos, adjuntos y recuperacion documental;
- biblioteca de modelos y runners locales;
- interprete de codigo;
- integracion continua y control de versiones.

El resultado debe leerse dentro del limite de despliegue de Hestia: herramienta
local, on-device u on-prem controlada. No es una certificacion de seguridad ni
habilita el uso como servicio publico multitenant.

## Estado Publicable De Riesgos

| Area | Riesgo | Estado publico |
| --- | --- | --- |
| Exposicion API | Uso accidental fuera de loopback o sin controles locales adecuados. | Mitigado para LAN mediante opt-in y token; aceptado en loopback para uso local normal. |
| CORS y navegador local | Paginas locales o abiertas por el usuario pueden interactuar con servicios de la maquina si se relajan origenes. | Mitigado con origenes configurados y validaciones de peticiones. |
| Proyectos y rutas | Manifiestos o entradas manipuladas pueden intentar salir de los limites del proyecto. | Mitigado con validacion de rutas y fronteras de proyecto. |
| Adjuntos y RAG | Documentos maliciosos o demasiado grandes pueden inducir instrucciones falsas o consumo excesivo. | Mitigado con limites de formato, tamano, extraccion y tratamiento de chunks como evidencia no confiable. |
| Modelos y runners | Modelos o binarios locales no confiables amplian la frontera de confianza. | Mitigado parcialmente con raiz de modelos configurada, registro de modelos y recomendacion de procedencia verificable. |
| Interprete de codigo | Codigo generado por modelos puede intentar leer datos no previstos, usar red o agotar recursos. | Mitigado con contenedor restringido, sin red por defecto, limites de recursos y artefactos auditables. |
| Secretos y Git | Configuracion local, proyectos, logs o modelos podrian filtrarse por commit accidental. | Mitigado con `.gitignore`, hook pre-commit, escaneo de secretos en CI y politica documental. |
| Dependencias | Dependencias transitivas pueden quedar no mantenidas o recibir advisories. | Mitigado con auditoria automatizada y revision periodica. |

## Medidas Defensivas Aplicadas

- API local por defecto en loopback.
- Exposicion LAN condicionada a configuracion explicita y token.
- Origenes CORS configurados, sin comodines amplios por defecto.
- Configuracion sensible fuera de Git.
- Raiz local de modelos configurada e ignorada.
- Adjuntos copiados al proyecto y tratados como datos no confiables.
- RAG presentado como evidencia, no como autoridad.
- Interprete de codigo ejecutado como calculadora acotada, no como shell general.
- `.gitignore` y hook local para bloquear secretos, logs, proyectos, modelos y
  diarios privados.
- CI con checks de Rust/frontend, auditoria RustSec y escaneo de secretos.

## Recomendaciones Para Usuarios

- Mantener Hestia en uso local/on-prem controlado.
- No exponer la API a LAN salvo necesidad clara; si se expone, usar token largo,
  origenes restringidos y red de confianza.
- Tratar modelos descargados, adjuntos y prompts externos como entradas no
  confiables.
- Revisar el contexto RAG antes de aceptar respuestas sensibles.
- No incluir datos personales, documentos privados ni tokens en ejemplos,
  capturas o issues publicos.
- Mantener actualizadas dependencias, runners y Docker/Podman.
- Usar backups cifrados para proyectos reales.

## Que Queda Fuera De Esta Version Publica

Los detalles de reproduccion de hallazgos, rutas locales, logs de pruebas,
artefactos de escaneo e incidencias internas deben mantenerse en canales
privados. Si se publica un aviso de seguridad concreto, debe hacerse tras
coordinar una mitigacion y siguiendo `SECURITY.md`.

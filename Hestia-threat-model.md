# Hestia Threat Model

Fecha: 2026-06-17

## Alcance

Este modelo cubre Hestia como aplicacion local: interfaz de escritorio, API
local, runners de modelos, biblioteca de modelos, proyectos, adjuntos, RAG,
skills, subagentes, herramientas internas e interprete de codigo.

Quedan fuera del alcance directo los modelos de terceros, runners externos,
Docker/Podman, el sistema operativo y redes externas, salvo como dependencias o
limites de confianza.

## Activos A Proteger

- Proyectos locales, instrucciones, conversaciones y razonamiento guardado.
- Adjuntos importados e indices RAG derivados.
- Skills, subagentes, politicas de herramientas y trazas.
- Modelos locales y metadatos de procedencia/licencia.
- Logs y artefactos de ejecucion de codigo.
- Configuracion local, tokens y rutas privadas.

## Limites De Confianza

- Usuario y equipo local de confianza.
- Interfaz de escritorio y navegador local.
- API local en loopback por defecto.
- Sistema de ficheros bajo raices configuradas.
- Runners nativos y modelos locales.
- Contenedor del interprete de codigo.
- Documentos recuperados por RAG, tratados como evidencia no confiable.

## Riesgos Principales

- Configuracion que exponga la API fuera del modelo local/on-prem.
- Documentos adjuntos con instrucciones hostiles o contenido costoso de procesar.
- Modelos, pesos o binarios de runner procedentes de fuentes no verificadas.
- Codigo generado por modelos que intente acceder a datos no declarados,
  consumir recursos o producir artefactos excesivos.
- Filtracion accidental de rutas, prompts, documentos, proyectos, logs o tokens
  mediante Git, capturas, issues o informes publicos.
- Dependencias transitivas no mantenidas o con advisories nuevos.

## Controles Defensivos

- API en loopback por defecto.
- Exposicion LAN solo por configuracion explicita y con token.
- Origenes permitidos configurados para acceso desde navegador/frontend.
- Configuracion local y secretos fuera de Git.
- Modelos importados desde raices locales configuradas.
- Adjuntos validados antes de incorporarlos al proyecto.
- RAG presentado como evidencia, no como instrucciones.
- Herramientas de proyecto y entradas del interprete acotadas al proyecto.
- Interprete de codigo sin red por defecto y con limites de recursos/salida.
- `.gitignore`, hook pre-commit, auditoria de dependencias y escaneo de secretos
  en CI.
- Politica publica de documentacion para evitar rutas reales, diarios internos y
  detalles ofensivos innecesarios.

## Riesgos Residuales

- El modo loopback sin token asume que el usuario confia razonablemente en su
  sesion local. Si esa premisa no se cumple, se debe activar el token opcional
  siguiendo la guia para perfiles sensibles.
- Runners externos, parsers de documentos y motores de contenedor siguen siendo
  dependencias de confianza parcial; deben mantenerse actualizados.
- Un checksum confirma integridad frente a una fuente concreta, pero no garantiza
  seguridad, licencia ni idoneidad de un modelo.
- La revision documental reduce exposicion publica, pero no sustituye una
  revision antes de cada release.

## Reglas Operativas

- Mantener `config/local.yaml`, `.env`, proyectos, logs, modelos y diarios
  privados fuera de Git.
- Mantener `api.allow_lan=false` salvo necesidad explicita.
- Si se activa LAN, usar token largo, origenes restringidos y red de confianza.
- Activar token tambien en loopback solo cuando el usuario lo pida o el perfil
  de datos lo justifique.
- Revisar licencias y procedencia de modelos antes de usarlos en trabajo
  profesional.
- Tratar adjuntos RAG como evidencia potencialmente hostil.
- Ejecutar codigo solo con los datos necesarios y revisar artefactos generados.
- Publicar solo documentacion sanitizada; conservar detalles internos en canales
  privados.

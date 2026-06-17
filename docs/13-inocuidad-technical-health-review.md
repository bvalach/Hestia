# Revision De Inocuidad Tecnica - Hestia

Fecha de revision: 2026-06-17

## Alcance Publico

Esta revision resume la salud tecnica, continuidad, privacidad y solidez
operativa de Hestia en un formato apto para documentacion publica. No incluye
rutas personales, diarios de ejecucion ni instrucciones ofensivas. Su finalidad
es ayudar a operar Hestia con prudencia y mantener claro su limite de despliegue.

## Limite De Despliegue

Hestia esta calibrada como herramienta on-device u on-prem para una persona o un
equipo pequeno de confianza. No debe presentarse como servicio publico
multitenant en un VPS ni como API internet-facing de produccion.

Ese limite reduce riesgos propios de un SaaS publico, pero no elimina amenazas
locales: navegador local, proyectos manipulados, modelos no confiables,
documentos hostiles, agotamiento de recursos y ejecucion de codigo en contenedor.

## Resumen Ejecutivo

La postura general es razonable para una aplicacion local-first en desarrollo:

- API en loopback por defecto.
- Exposicion LAN solo con opt-in y token.
- Configuracion sensible fuera de Git.
- Proyectos, modelos, logs y runtime ignorados por defecto.
- Interprete de codigo sin red por defecto y con limites de recursos.
- CSP de Tauri definida antes de distribuir binarios.
- CI con checks funcionales, auditoria de dependencias Rust y escaneo de
  secretos.
- Politica documental para no publicar rutas reales, diarios internos ni
  detalles de explotacion.

## Matriz De Riesgos Publica

| Area | Riesgo principal | Medida de refuerzo |
| --- | --- | --- |
| Control de versiones | Perdida de trazabilidad o commit accidental de material sensible. | Git inicializado, `.gitignore`, hook pre-commit, branch protection recomendada y escaneo de secretos en CI. |
| Configuracion | Rutas, tokens o parametros locales expuestos en documentacion o commits. | Plantillas publicas, `config/local.yaml` ignorado y politica de documentacion publica. |
| API local | Exposicion fuera del modelo local-first. | Loopback por defecto; LAN requiere opt-in y token. |
| Datos y proyectos | Adjuntos o proyectos con informacion privada. | No versionar `projects/`, `runtime/`, `logs/` ni capturas reales; recomendar backups cifrados. |
| RAG | Documentos pueden incluir instrucciones hostiles. | Tratar chunks como evidencia no confiable y mostrar contexto recuperado. |
| Modelos | Modelos y runners externos amplian la cadena de confianza. | Usar fuentes verificables, mantener runners actualizados y registrar procedencia/licencia. |
| Contenedores | Codigo generado por modelos puede consumir recursos o intentar salir de limites. | Sin red por defecto, limites de tiempo/memoria/salida y artefactos auditables. |
| CI/CD | Secretos o dependencias vulnerables pueden entrar sin deteccion. | Checks de Rust/frontend, `cargo audit` y Gitleaks en CI. |
| Distribucion desktop | Una interfaz de escritorio sin politica de contenido reduce defensa en profundidad. | CSP de Tauri configurada y pendiente de revisar antes de cada release. |

## Validaciones Realizadas

- `pnpm check`: correcto.
- `pnpm build`: correcto.
- `cargo check --workspace`: correcto.
- Validacion sintactica de YAML de workflows y JSON de Tauri.
- `cargo-audit audit`: sin vulnerabilidades bloqueantes; se mantienen avisos
  transitivos de mantenimiento a vigilar.
- Busqueda local de patrones de secretos en ficheros versionables: sin secretos
  reales detectados en la revision actual.
- Verificacion de `.gitignore` para configuracion local, `.env`, proyectos,
  runtime, logs, modelos, bases locales y artefactos.

## Recomendaciones Priorizadas

1. Mantener el limite de despliegue: local/on-prem, no servicio publico
   multitenant.
2. Activar branch protection en el remoto cuando exista: pull requests, checks
   obligatorios, bloqueo de force-push y revision de conversaciones.
3. Revisar CSP, permisos Tauri y origenes permitidos antes de cada binario.
4. Mantener el token en loopback como opcion para perfiles sensibles, no como
   requisito por defecto. Los agentes deben activarlo solo si el usuario lo pide
   expresamente o si existe una necesidad documentada.
5. Publicar una guia de backup/restore para `projects/`, `runtime/`, `config/` y
   modelos, recomendando cifrado para datos privados.
6. Revisar periodicamente dependencias Rust, Node, Tauri/Wry/GTK y runtimes de
   contenedor.
7. Separar informes internos de seguridad de las versiones publicas resumidas.

## Marcos De Referencia Utiles

- OWASP Application Security Verification Standard: autenticacion, validacion de
  entrada, logging y gestion de configuracion.
- OWASP Top 10 for Large Language Model Applications: prompt injection,
  supply-chain, excessive agency y data leakage.
- NIST Secure Software Development Framework SP 800-218: desarrollo seguro y
  trazabilidad.
- SLSA: integridad de builds y artefactos.
- CIS Docker Benchmark: endurecimiento de contenedores.
- CIS Controls v8: inventario, gestion de vulnerabilidades, control de accesos,
  backups y logging.
- ISO/IEC 27001 e ISO/IEC 27701 como guias de gobierno si Hestia se usa con
  informacion empresarial o datos personales.

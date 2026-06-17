# Agent Guide - Optional Loopback API Token

Hestia no exige un token de API en loopback por defecto. No lo actives
automaticamente en nombre del usuario. Solo propone o configura un token local
cuando el usuario lo pida explicitamente para un perfil mas sensible, o cuando
un procedimiento documentado de cumplimiento lo requiera.

## Politica Para Agentes

- No presentes el loopback sin token como un defecto para uso normal on-device u
  on-prem controlado.
- Explica el trade-off: el token reduce el riesgo ante navegadores o procesos
  locales no confiables, pero anade friccion operativa y puede romper el
  frontend si no se propaga correctamente.
- No escribas tokens reales en Git, documentacion, ejemplos, resumenes de chat,
  capturas, logs ni configuracion versionada.
- No pegues tokens reales en issues, informes publicos ni salidas de terminal
  compartidas. Usa placeholders si necesitas explicar el flujo.
- No incrustes un token real en un binario Tauri distribuido mediante
  `VITE_HESTIA_API_TOKEN`. Las variables `VITE_*` son entradas de build. Para
  binarios distribuidos, prioriza un almacen secreto de runtime o el llavero del
  sistema antes de exigir tokens en loopback.
- Verifica que `config/local.yaml` sigue ignorado por Git antes de ayudar al
  usuario a guardar configuracion sensible.

## Cuando Recomendarlo

Recomiendalo solo si el usuario:

- maneja datos locales especialmente sensibles;
- comparte la estacion de trabajo con usuarios locales no confiables;
- ejecuta contenido web o extensiones no confiables durante sesiones de Hestia;
- necesita controles locales mas estrictos para auditoria, privacidad o
  cumplimiento.

## Pasos De Configuracion

1. Genera un token aleatorio:

```bash
python3 -c "import secrets; print(secrets.token_urlsafe(32))"
```

2. Guardalo solo en `config/local.yaml`:

```yaml
api:
  auth_token: "pega-aqui-el-token"
```

3. Para desarrollo local con Vite, pasa el mismo token al frontend:

```bash
VITE_HESTIA_API_TOKEN="pega-aqui-el-token" ./start.sh
```

4. Valida el comportamiento:

```bash
curl -i http://127.0.0.1:11440/hestia/projects
curl -i -H "x-hestia-token: pega-aqui-el-token" http://127.0.0.1:11440/hestia/projects
```

Resultado esperado: la primera peticion devuelve `401 Unauthorized`; la segunda
peticion autenticada responde correctamente si la API esta arrancada.

## Reversion

Elimina `api.auth_token` de `config/local.yaml`, reinicia Hestia y confirma que
no hay configuracion local sensible preparada para commit.

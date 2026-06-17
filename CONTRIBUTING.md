# Contributing To Hestia

Gracias por considerar una contribucion. Hestia es local-first y trata datos,
modelos y ejecuciones de codigo como superficies sensibles; por eso se prioriza
claridad, trazabilidad y cambios pequenos.

## Development Setup

Requisitos locales:

- Rust estable,
- Node.js 20 o superior,
- `pnpm`,
- Docker o runtime compatible si vas a probar el interprete de codigo,
- `llama.cpp` o MLX si vas a probar runners reales.

Comandos basicos:

```bash
pnpm install
pnpm check
pnpm build
cargo fmt
cargo test
```

Tambien puedes usar el dev container incluido en `.devcontainer/`.

## Change Guidelines

- Mantén los cambios acotados al problema.
- No subas `config/local.yaml`, `runtime/`, `projects/`, `logs/`, modelos ni
  documentos privados.
- Actualiza schemas si cambias contratos Markdown/YAML o JSON.
- Si usas un diario operativo local, mantenlo en un fichero ignorado por Git.
- Añade ejemplos seguros bajo `examples/`, nunca datos reales.

## Public Documentation Safety

- La documentacion publica debe ayudar a configurar, auditar y proteger Hestia,
  pero no debe incluir rutas reales, nombres personales, datos de empresa,
  tokens, capturas sin sanitizar ni diarios de pruebas locales.
- Evita publicar recetas ofensivas paso a paso. Describe el riesgo, el impacto y
  la mitigacion defensiva suficiente para que una persona pueda protegerse.
- Los informes internos de auditoria pueden vivir en `docs/private/` o en notas
  locales ignoradas; las versiones publicas deben ser resumidas y sanitizadas.

## Security

Reporta vulnerabilidades de forma privada siguiendo `SECURITY.md`.

Las contribuciones que amplien herramientas, MCP, descargas o ejecucion de codigo
deben incluir:

- limites de permisos,
- trazas auditables,
- comportamiento por defecto seguro,
- pruebas o smoke tests que cubran el nuevo flujo.

## Pull Request Checklist

- `cargo fmt` ejecutado.
- `cargo test` correcto.
- `pnpm check` correcto.
- `pnpm build` correcto si tocaste frontend.
- Documentacion o schemas actualizados cuando cambie el contrato publico.

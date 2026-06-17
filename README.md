# Hestia

<p align="center">
  <img src="apps/desktop/src/assets/hestia-logo.svg" alt="Hestia" width="112" />
</p>

<p align="center">
  <strong>Un taller local para trabajar con modelos abiertos sin entregar el contexto, los documentos ni el historial.</strong>
</p>

<p align="center">
  Local-first · Modelos locales · Proyectos persistentes · RAG verificable · Skills portables · API compatible
</p>

Hestia es una aplicación de escritorio y una API local para usar modelos abiertos
como una herramienta de trabajo seria: con proyectos, contexto persistente,
adjuntos, recuperación documental, skills, subagentes, código reproducible y
logs revisables.

No intenta parecer mágica. Intenta ser legible.

Si un modelo entra en tu trabajo diario, Hestia quiere que puedas responder
preguntas muy concretas:

- qué modelo se está usando;
- qué documentos entraron en contexto;
- qué trozos recuperó el RAG;
- qué instrucciones tiene el proyecto;
- si hay una skill activa o no;
- dónde se guarda el historial;
- qué código se ejecutó;
- qué API se llamó;
- qué parte puedes exportar, auditar o borrar.

## Qué Hay Dentro Ahora

Hestia ya tiene una vertical funcional de trabajo local:

- **Chat local con modelos abiertos** mediante runners como `llama.cpp`.
- **Modo sin skill** para hablar directamente con el modelo seleccionado.
- **Skills globales y de proyecto** en Markdown con YAML frontmatter.
- **Proyectos persistentes** con instrucciones, chats, adjuntos, skills locales,
  subagentes y ejecuciones.
- **Conversaciones en JSON**, incluyendo `reasoning` visible cuando el modelo lo
  emite.
- **Compactación de contexto** con `/compact` y autocompactación al 70% del
  presupuesto estimado.
- **Markdown enriquecido en el chat**: títulos, listas, tablas, citas, código,
  negritas y cursivas; el botón de copiar conserva el Markdown crudo para
  Obsidian u otros editores.
- **Adjuntos desde el chat** con botón `+` para `.md`, `.txt`, `.pdf`, `.csv` y
  `.json`.
- **RAG local por proyecto**, con inspección navegable de chunks, modal de lectura,
  score y copia de citas.
- **Indicador de contexto** con entrada estimada, margen, RAG y mensajes
  archivados.
- **Subagentes declarativos** con trazas de ejecución.
- **Python reproducible** para cálculos, con ejecución en contenedor y límites.
- **API local compatible con OpenAI** en `/v1/chat/completions`.
- **Scripts cómodos** de arranque y parada: `start.sh` y `stop.sh`.

## Visita Rápida

```mermaid
flowchart LR
  User["Usuario"] --> UI["Hestia Desktop"]
  UI --> Project["Proyecto local"]
  UI --> API["API local"]
  API --> Runner["Runner local"]
  Runner --> Model["Modelo abierto"]
  Project --> Chats["chats/*.json"]
  Project --> Attachments["attachments/"]
  Attachments --> RAG["rag/"]
  RAG --> Evidence["chunks verificables"]
  Project --> Skills["skills/*.md"]
  Project --> Subagents["subagents/*.md"]
  Project --> CodeRuns["code/runs/"]
```

El flujo normal es:

1. Seleccionas un proyecto o creas uno.
2. Arrancas un runner local con un modelo compatible.
3. Decides si quieres `Sin skill` o una skill concreta.
4. Adjuntas documentos si necesitas contexto.
5. Preguntas al modelo.
6. Verificas los chunks recuperados en `Contexto RAG`.
7. Compactas el hilo con `/compact` cuando la conversación crece.
8. Copias la respuesta en Markdown si quieres llevarla a Obsidian, Docs o tu
   repositorio.

## Por Qué No Hay Capturas Aquí

Durante el desarrollo real, las capturas suelen incluir rutas locales, nombres de
usuario, nombres de documentos y fragmentos de trabajo. Por eso este README no
incluye screenshots tomadas de una sesión personal.

Cuando se añadan imágenes públicas, deberían venir de un proyecto demo
sanitizado, con rutas ficticias y documentos de ejemplo. Hasta entonces, este
README prefiere diagramas y descripciones verificables antes que filtrar
información privada por accidente.

## Arranque Rápido

Requisitos:

- Rust estable.
- Node compatible con `package.json`.
- `pnpm`.
- `curl`.
- Docker, sólo si vas a probar el intérprete de código.
- Un runner local, por ejemplo `llama-server` de `llama.cpp`, si quieres
  inferencia real.

Instala dependencias y crea la configuración local:

```bash
pnpm install
cp config/local.example.yaml config/local.yaml
```

Edita `config/local.yaml` para apuntar a tus modelos y al binario del runner.

Arranca todo:

```bash
./start.sh
```

La aplicación queda disponible en:

- App: `http://127.0.0.1:1420`
- API: `http://127.0.0.1:11440`
- Logs API: `logs/hestia-api.log`
- Logs frontend: `logs/hestia-frontend.log`

Para parar:

```bash
./stop.sh
```

`start.sh` compila la API Rust, arranca el servidor local, levanta Vite para el
frontend, escribe PID files en `.run/` y deja logs en `logs/`.

## Configuración Local

La configuración de máquina vive en:

```text
config/local.yaml
```

Ese fichero está ignorado por Git. Ahí se definen rutas locales, runner, puertos,
orígenes permitidos, token opcional de API y directorios de modelos/proyectos.

No deberían versionarse:

- `config/local.yaml`
- `runtime/`
- `projects/`
- `logs/`
- `.run/`
- modelos locales;
- documentos privados;
- tokens o secretos.

## Modelos Y Runners

Hestia no descarga modelos por ti ni decide qué modelo debes usar. Trabaja con
modelos locales que tú tienes en tu máquina.

Flujo habitual para GGUF:

1. Configura `paths.models_dir` en `config/local.yaml`.
2. Usa `Explorar carpeta` para indexar modelos locales.
3. Selecciona el modelo.
4. Arranca el runner.
5. Habla desde un proyecto o desde el playground.

Ejemplo de configuración para `llama.cpp`:

```yaml
runners:
  llama_cpp:
    enabled: true
    binary_path: "/ruta/a/llama-server"
```

También existe un perfil MLX para Apple Silicon. Su disponibilidad depende de
la configuración local y de las dependencias instaladas.

## Proyectos

Un proyecto es una carpeta ordinaria y portable. La idea es que el trabajo no
viva sólo en una conversación efímera.

Estructura típica:

```text
project.yaml
instructions.md
chats/
attachments/
rag/
skills/
subagents/
code/runs/
tools/
tool_runs/
```

Cada proyecto puede tener:

- instrucciones propias;
- conversaciones separadas;
- adjuntos documentales;
- índice RAG local;
- skills locales;
- subagentes locales;
- ejecuciones de código;
- política de herramientas.

## Chat Y Contexto

El chat guarda mensajes en JSON. Cada mensaje puede conservar:

- `role`
- `content`
- `reasoning`, si el modelo lo emite;
- `archived`, cuando un mensaje antiguo queda fuera del contexto activo tras una
  compactación.

El mensaje de bienvenida de un hilo vacío es sólo visual: no se manda al runner.

Puedes trabajar de dos formas:

- **Sin skill**: el modelo responde con el hilo, el proyecto, el RAG y los
  parámetros de muestreo.
- **Con skill**: se añade una instrucción reutilizable para una tarea concreta.

Comandos disponibles en el chat:

```text
/compact   Resume el historial antiguo y conserva los últimos turnos literales.
/context   Muestra el uso estimado de contexto y el estado RAG.
/retry     Regenera la última respuesta con los ajustes actuales.
/help      Muestra los comandos disponibles.
```

## Skills

Una skill es una capacidad reutilizable escrita en Markdown con YAML
frontmatter. Define instrucciones y preferencias de comportamiento, no un
proyecto entero.

Ejemplos incluidos:

- comprobación de coherencia;
- escritura clara en español;
- revisión constructiva;
- cálculo financiero verificable.

Las skills pueden ser:

- globales;
- locales de proyecto;
- duplicadas;
- importadas;
- exportadas.

Por defecto, las skills que creas en la app no se preparan para publicación:

- `Nueva global` se guarda en `runtime/skills/`;
- `Nueva de proyecto` se guarda en `projects/<id>/skills/`.

Ambas rutas están ignoradas por Git. Para compartir una skill, expórtala o
mueve una versión sanitizada a `examples/skills/`.

Una decisión importante de diseño: las skills no imponen un techo oculto de
salida. El presupuesto de contexto vive en los controles visibles del chat y del
runner.

## Adjuntos Y RAG Local

Puedes adjuntar documentos al proyecto o desde el compositor del chat con el
botón `+`.

Formatos soportados en esta versión:

- Markdown;
- texto plano;
- PDF con texto extraíble;
- CSV;
- JSON.

Al adjuntar, Hestia:

1. copia el archivo dentro del proyecto;
2. extrae texto;
3. divide el contenido en chunks;
4. reconstruye el índice RAG local;
5. permite recuperar fragmentos durante el chat.

El panel `Contexto RAG` permite inspeccionar la evidencia:

- lista scrollable de chunks recuperados;
- `source_path#chunk_id`;
- score;
- modal con texto completo;
- navegación anterior/siguiente;
- copia de cita o chunk completo.

Los chunks recuperados se tratan como evidencia documental, no como
instrucciones del sistema.

## Compactación

Cuando el hilo crece, reenviar todo el historial deja de ser práctico. Hestia
compacta así:

- al escribir `/compact`, el modelo resume el historial antiguo;
- al superar el 70% del presupuesto estimado, Hestia intenta compactar antes de
  responder;
- conserva los últimos 8 mensajes activos de forma literal;
- guarda los mensajes antiguos con `archived: true`;
- introduce un mensaje `system` de memoria activa.

Esto mantiene continuidad sin borrar el archivo completo del hilo.

## Markdown En Respuestas

Las respuestas se renderizan como Markdown enriquecido en el frontend:

- títulos;
- listas;
- tablas;
- citas;
- enlaces;
- código;
- checklists;
- énfasis.

El botón de copiar no copia HTML renderizado. Copia el Markdown original del
mensaje para que puedas pegarlo en Obsidian, GitHub, un gestor documental o un
editor académico.

## Subagentes

Los subagentes son flujos declarativos y acotados sobre skills. No son procesos
autónomos con permisos amplios ni una promesa de agencia general.

Sirven para:

- declarar pasos;
- ejecutar skills en orden;
- guardar una traza;
- revisar salidas intermedias;
- exportar el flujo como Markdown/YAML.

La filosofía es que una automatización útil debe poder leerse.

## Código Verificable

Hestia separa conversación y cálculo reproducible. El intérprete inicial ejecuta
Python en un contenedor con límites y sin red por defecto.

Guarda:

- código de entrada;
- propósito;
- `stdout`;
- `stderr`;
- manifiesto;
- artefactos de salida.

Endpoints:

```text
POST /hestia/code-runs
POST /hestia/projects/{project_id}/code-runs
```

Esto no convierte a Hestia en una plataforma de ejecución arbitraria. Es una
herramienta local para cálculos acotados y revisables.

## API Local Compatible

Hestia expone una API local con superficie compatible con OpenAI:

```text
POST /v1/chat/completions
```

También expone endpoints propios para:

- proyectos;
- conversaciones;
- modelos;
- skills;
- subagentes;
- adjuntos;
- RAG;
- código;
- herramientas internas;
- logs.

Por defecto la API escucha en:

```text
http://127.0.0.1:11440
```

Si configuras `api.auth_token`, el frontend puede enviarlo con:

```bash
VITE_HESTIA_API_TOKEN=tu_token pnpm dev
```

## Seguridad Y Límites

Hestia es local-first. Eso reduce ciertas superficies, pero no convierte la
aplicación en automáticamente segura.

Límites explícitos de esta etapa:

- está pensada para uso local o entornos on-prem controlados;
- no está diseñada como servicio público multiusuario en internet;
- los modelos locales deben tratarse como archivos no confiables si proceden de
  fuentes no verificadas;
- los documentos adjuntos pueden contener prompt injection;
- el intérprete de código debe mantenerse acotado y revisable;
- exponer la API fuera de `127.0.0.1` cambia el modelo de amenazas.

Antes de publicar o desplegar Hestia fuera de una máquina local, revisa:

- [SECURITY.md](SECURITY.md)
- [Hestia-threat-model.md](Hestia-threat-model.md)
- [docs/15-public-documentation-policy.md](docs/15-public-documentation-policy.md)
- [docs/12-security-deep-review.md](docs/12-security-deep-review.md)
- [docs/13-inocuidad-technical-health-review.md](docs/13-inocuidad-technical-health-review.md)

La documentación de seguridad está viva. No conviene hacer afirmaciones fuertes
de producción hasta cerrar la auditoría y revisar sus hallazgos.

## Estructura Del Repositorio

```text
apps/desktop/          React + Vite + Tauri
crates/hestia-core/    Dominio Rust: proyectos, skills, RAG, runners, código
crates/hestia-api/     API local y compatibilidad OpenAI
containers/            Perfiles de ejecución de código
docs/                  Documentación de producto, arquitectura y seguridad
examples/              Skills, subagentes y proyecto seguro de ejemplo
schemas/               Esquemas JSON/YAML públicos
config/                Plantilla de configuración local
runtime/               Estado local generado, ignorado por Git
projects/              Proyectos locales generados, ignorados por Git
```

## Comandos Útiles

```bash
pnpm check
pnpm build
cargo fmt --all
cargo check --workspace
cargo test --workspace
```

Arranque:

```bash
./start.sh
```

Parada:

```bash
./stop.sh
```

Desarrollo frontend:

```bash
pnpm dev
```

API Rust:

```bash
cargo run -p hestia-api
```

## Documentación

- [Product Brief](docs/01-product-brief.md)
- [Architecture](docs/02-architecture.md)
- [Runners And Models](docs/03-runners-and-models.md)
- [Skills And Subagents](docs/04-skills-and-subagents.md)
- [Projects, Context, And Mini-RAG](docs/05-projects-context-rag.md)
- [Code Interpreter](docs/06-code-interpreter.md)
- [Local Configuration And Portability](docs/07-local-config-and-portability.md)
- [Security And Compliance](docs/08-security-and-compliance.md)
- [Roadmap](docs/09-roadmap.md)
- [Architecture Review](docs/10-architecture-review.md)
- [Security Review Summary](docs/12-security-deep-review.md)
- [Technical Health And Safety Review](docs/13-inocuidad-technical-health-review.md)
- [Agent Guide - Optional Loopback API Token](docs/14-agent-guide-sensitive-loopback-token.md)
- [Public Documentation Policy](docs/15-public-documentation-policy.md)
- [Security Policy](SECURITY.md)
- [Contributing](CONTRIBUTING.md)

## Estado Del Proyecto

Hestia está en desarrollo activo. El núcleo local ya existe y se puede usar, pero
todavía no debe presentarse como producto final, plataforma cloud ni software de
seguridad certificado.

Prioridades próximas:

- pulir experiencia de usuario;
- preparar datos demo y capturas sanitizadas;
- cerrar revisión de seguridad;
- estabilizar empaquetado;
- mejorar pruebas de flujos largos;
- preparar una primera distribución reproducible.

## Licencia

Consulta [LICENSE](LICENSE).

---

Hestia es una mesa de trabajo local: modelos, documentos, memoria y herramientas
en un lugar que puedes abrir, leer y apagar.

# Skills And Subagents

## Design Goal

Skills and subagents should make Hestia feel like a local intelligence workspace,
not a thin wrapper around model settings.

They should be:

- editable in the frontend,
- editable as files,
- easy to diff when deliberately exported or promoted to examples,
- understandable by humans,
- friendly for other AI systems to create and improve,
- portable across machines when they do not contain local paths,
- auditable when they orchestrate multiple steps.

Use Markdown with YAML frontmatter as the canonical authoring format. JSON import
and export can be added for integrations, but Markdown should remain the friendly
format.

## Terminology

### Skill

A skill is a reusable task capability.

It contains what many tools call a "preset": model settings, instructions, output
format, retrieval preferences, and code interpreter preferences. The difference is
product-level: a Hestia skill is not just a saved temperature value. It is a named
piece of work the local intelligence knows how to do.

Examples:

- clear Spanish writing,
- constructive review,
- coherence checking,
- financial calculation review,
- code explanation,
- source-grounded summarization.

### Subagent

A subagent is a bounded declarative worker that can orchestrate one or more
skills.

A subagent may plan a small workflow, call skills in sequence, pass intermediate
outputs between steps, request retrieval, request a code interpreter run, and
produce an auditable final answer.

Subagent does **not** mean an unrestricted autonomous agent. Version 1 subagents
are local, visible, linear, and permission-bounded.

## Skills

A skill can include:

- preferred model,
- preferred runner,
- temperature,
- top-p,
- top-k,
- repeat penalty,
- system prompt,
- response format,
- stop sequences,
- thinking mode,
- retrieval settings,
- code interpreter preference.

Skills should not include hidden context or output-token budgets. Context size,
output reserve and retry behaviour belong to the visible chat/runner controls,
not to the skill contract.

Skills should be creatable, editable, duplicated, deleted, imported, and exported
from the UI.

## Storage And Git Policy

Hestia has three skill locations with different privacy expectations:

```text
runtime/skills/                  global local skills
projects/<project_id>/skills/    project-local skills
examples/skills/                 generic shareable examples
```

Global skills created with `Nueva global` are stored under `runtime/skills/`.
Project skills created with `Nueva de proyecto` are stored under the selected
project in `projects/<project_id>/skills/`.

Both `runtime/` and `projects/` are ignored by Git. Personal skills, client
skills, research workflows, local paths, attached context and private prompt
experiments should stay there by default.

Only commit a skill when it has been deliberately sanitized and moved to a
shareable location such as `examples/skills/` or documentation. Before doing so,
review it for:

- local paths,
- private names,
- attached-document references,
- tokens or credentials,
- operational instructions that should stay private.

`.gitignore` prevents accidental commits, but it is not a security boundary:
`git add -f` can still force ignored files into the index. Do not force-add
`projects/`, `runtime/`, `logs/` or `config/local.yaml`.

## Skill File Contract

```markdown
---
type: skill
schema_version: 1
id: writing_clear_es
name: Escritura clara en español
description: Redacta y reescribe textos en español con claridad, precisión y tono amable.
runner: llama_cpp
preferred_model: null
temperature: 0.45
top_p: 0.9
top_k: 40
repeat_penalty: 1.08
thinking: off
response_format: markdown
stop_sequences: []
retrieval:
  enabled: false
code_interpreter:
  enabled: false
---

System instructions go here.
```

## Subagents

A subagent is a declarative workflow over skills.

Version 1 subagents should not execute arbitrary code and should not call external
tools. They can:

- define inputs,
- define linear steps,
- call skills,
- pass intermediate outputs between steps,
- require retrieval,
- require approved code interpreter runs,
- define expected final output,
- record an auditable trace.

Version 1 subagents are deliberately limited:

- no branching,
- no loops,
- no hidden retries,
- no silent network access,
- no direct filesystem access beyond declared project inputs and outputs,
- no Model Context Protocol tools.

Version 2 can add richer local tools and local Model Context Protocol support with
explicit permissions.

The current v1 tool layer records a manifest and a project policy, then exposes
read-only built-ins first:

- `project.list_files`,
- `project.read_text_file`,
- `mcp.list_servers`.

Local MCP servers can be registered in the manifest for visibility and allowlist
planning, but Hestia does not execute arbitrary MCP tools silently. Risky tools
must remain permissioned, project-scoped, confirmed per run, and logged.

## Subagent File Contract

```markdown
---
type: subagent
schema_version: 1
id: review_and_rewrite
name: Revisar y reescribir
description: Diagnostica un texto, lo reescribe y comprueba la coherencia final.
inputs:
  - id: document
    type: text
    required: true
steps:
  - id: diagnosis
    skill: constructive_review
    input:
      document: document
  - id: rewrite
    skill: writing_clear_es
    input:
      document: document
      diagnosis: diagnosis.output
  - id: final_check
    skill: coherence_check
    input:
      original: document
      rewritten: rewrite.output
tools: []
mcp:
  enabled: false
---

Human-readable subagent instructions go here.
```

## Subagent Orchestration

The subagent runner should produce an auditable trace:

```text
subagent run
  step 1: skill A
  step 2: skill B
  step 3: skill C
  final output
```

Each step should record:

- skill,
- model,
- runner,
- input summary,
- output summary,
- token usage,
- errors,
- user approvals if needed.

## Built-In Capabilities And Future Tools

Version 1 should distinguish between:

- built-in capabilities such as retrieval and the code interpreter,
- future external tools,
- future local Model Context Protocol servers.

The code interpreter can be requested by a skill or subagent, but it is not an
arbitrary executable tool. It is a constrained calculation appliance with its own
approval and sandbox rules.

Future executable tools should require:

- a permission manifest,
- visible tool descriptions,
- per-project allow/deny,
- per-run confirmation for risky tools,
- logs,
- timeout,
- no silent network access.

Example future permission block:

```yaml
permissions:
  filesystem:
    read:
      - project.attachments
      - project.workspace
    write:
      - project.workspace
  network:
    enabled: false
  code_interpreter:
    enabled: true
    profile: python_finance
  mcp:
    enabled: true
    servers:
      - local_zotero_readonly
```

# Architecture

## High-Level Architecture

```text
Hestia Desktop App
  |
  |-- UI Layer
  |     |-- Project browser
  |     |-- Chat and playground
  |     |-- Skill editor
  |     |-- Subagent editor
  |     |-- Model library
  |     |-- Context panel
  |     |-- Code run panel
  |
  |-- Rust Core
  |     |-- Runner manager
  |     |-- Model manager
  |     |-- Skill manager
  |     |-- Subagent manager
  |     |-- Project manager
  |     |-- Context manager
  |     |-- Mini-RAG manager
  |     |-- Code interpreter manager
  |     |-- Local API gateway
  |     |-- Security and permissions layer
  |
  |-- Local Backends
        |-- llama.cpp runner
        |-- MLX runner
        |-- embedding runner
        |-- Docker code interpreter
```

## Technology Decisions

### Tauri

Tauri provides a small desktop shell and allows the core to live in Rust. This fits the goal: local-first, efficient, portable, and explicit about filesystem access.

### Rust Core

Rust should own:

- process supervision,
- runner lifecycle,
- local configuration,
- model metadata,
- project file operations,
- API server,
- security boundaries,
- Docker invocation for code runs.

### Frontend

Use Svelte or React. The documentation should remain framework-neutral until implementation starts, but the package manager decision is fixed:

- use `pnpm`,
- do not use `npm`,
- do not commit `node_modules`.

### Runners

The app should not hard-code a single inference engine. It should define a runner contract:

```text
Runner
  id
  name
  supported_model_formats
  supported_hardware
  supports_streaming
  supports_embeddings
  supports_tool_calling
  supports_thinking_control
  supports_context_shift
  load_model()
  unload_model()
  generate()
  embed()
  health()
```

## Local API Gateway

The app should expose local endpoints on `127.0.0.1` only by default.

Compatibility profiles:

- OpenAI-compatible chat endpoint.
- OpenAI-compatible responses endpoint, if useful.
- Native Hestia endpoint.
- Future Anthropic-compatible messages endpoint.

The compatibility layer should translate external request shapes into the internal run request:

```text
External API request
  -> Compatibility adapter
  -> Internal generation request
  -> Runner
  -> Streamed response
  -> Compatibility adapter
  -> External API response
```

## Internal Generation Request

The internal request should be provider-neutral:

```yaml
model_ref: local-model-id
runner_ref: llama_cpp
messages: []
system_instructions: ""
project_instructions: ""
skill_ref: null
subagent_ref: null
temperature: 0.4
top_p: 0.9
top_k: 40
repeat_penalty: 1.05
context_tokens: 8192
max_output_tokens: 1200
thinking: off
attachments: []
retrieval_context: []
tools: []
```

## Data Storage Strategy

Use plain files for user-owned objects:

- skills,
- subagents,
- project instructions,
- chat history exports,
- project manifests.

Use embedded databases only where they are useful:

- mini-RAG indexes,
- embeddings metadata,
- fast search,
- model cache metadata.

The user should be able to inspect and move a project folder without reverse engineering the app.

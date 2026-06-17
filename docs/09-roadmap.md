# Roadmap

## Phase 0: Documentation And Product Contract

Goal: define the product before writing code.

Deliverables:

- product brief,
- architecture,
- runner contract,
- skill format,
- subagent format,
- project folder format,
- local configuration policy,
- code interpreter policy,
- security assumptions.

## v0.1: Minimum Sovereign Slice

Goal: ship the smallest build that is **genuinely useful to its own author** and
already delivers the sovereignty promise. This is a vertical cut across the phases
below, not a parallel track. Everything else is deliberately deferred.

In scope for v0.1:

- Tauri shell + Rust core + `pnpm` frontend setup,
- import and load a local GGUF model through the `llama.cpp` runner,
- chat with streaming,
- core sampling controls (temperature, top-p, top-k, repeat penalty, context
  tokens, reserved/maximum output tokens),
- skills (create, edit, duplicate, delete, import, export) as Markdown + YAML,
- the Docker code interpreter with the Python finance profile (no network,
  resource limits, output size cap, read-only copy-in inputs),
- the model-to-code-to-answer loop for verifiable calculation,
- all machine-specific configuration kept in ignored files.

Explicitly deferred past v0.1:

- mini-RAG and document retrieval (the Ágora),
- subagents and subagent orchestration,
- the MLX runner,
- the second API-compatibility profile (ship one, not two),
- tools and local MCP.

De-risk first (headless, before polishing the UI): runner process supervision
(ports, zombies, crash recovery, health), SSE streaming translation, and the
Docker sandbox boundaries. These are where the project actually breaks; validate
them as small command-line prototypes before investing in the GUI.

The phases below describe the longer arc once v0.1 is shipping.

## Phase 1: Local Model Playground

Goal: useful local chat with visible settings.

Features:

- Tauri app shell,
- Rust core,
- `pnpm` frontend setup,
- GGUF import,
- `llama.cpp` runner,
- chat with streaming,
- model start/stop,
- temperature,
- top-p,
- top-k,
- repeat penalty,
- context tokens,
- reserved output tokens,
- maximum output tokens,
- thinking control where supported,
- performance metrics.

## Phase 2: Skills And API Compatibility

Goal: reusable behavior and external app compatibility.

Features:

- skill CRUD in UI,
- Markdown/YAML skill import/export,
- local API server,
- OpenAI-compatible profile,
- API request logs,
- model/skill selection through API.

Explicitly deferred:

- Anthropic-compatible profile,
- additional compatibility surfaces.

## Phase 3: Projects And Subagents

Goal: move from isolated chats to structured work.

Features:

- project folders,
- editable `instructions.md`,
- multiple chats per project,
- local project skills,
- local project subagents,
- subagent CRUD in UI,
- subagent orchestration over skills,
- subagent run trace.

## Phase 4: Mini-RAG

Goal: chat with project documents.

Features:

- project attachments,
- text extraction,
- chunking,
- local embeddings,
- project-local index,
- retrieval controls,
- citations,
- prompt-injection boundaries.

## Phase 5: Code Interpreter

Goal: reliable calculation without mental arithmetic hallucinations.

Features:

- Docker profiles,
- Python finance profile,
- no-network default,
- resource limits,
- visible code,
- visible files,
- stored run artifacts,
- model-to-code-to-answer loop.

## Phase 6: MLX Runner

Goal: better Apple Silicon support.

Features:

- MLX model import,
- MLX runner lifecycle,
- capability matrix,
- performance comparison with GGUF on Mac,
- runner-specific controls.

## Phase 7: Tools And Local MCP

Goal: controlled local tool use.

Features:

- tool permission manifest,
- local Model Context Protocol server support,
- read-only tools first,
- project allowlists,
- per-run approval for risky tools,
- audit logs.

## Phase 8: Community Readiness

Goal: make the project useful to others.

Features:

- contribution guide,
- schema files,
- example skills,
- example subagents,
- safe sample project,
- reproducible development container,
- signed releases,
- documentation site.

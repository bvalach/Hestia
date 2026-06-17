# Runners And Models

## Supported Model Formats

Version 1 supports:

- GGUF through `llama.cpp`.
- MLX-compatible model folders through a configurable MLX runner.

The app should treat model format and runner as separate concepts. A model is an artifact; a runner is the executable backend that loads it.

## Model Metadata

Every model entry should track:

- stable id,
- display name,
- local path,
- source URL,
- source repository,
- format,
- quantization,
- parameter count if known,
- context window if known,
- license,
- license acceptance status,
- checksum,
- file size,
- required memory estimate,
- compatible runners,
- tags,
- notes.

## Model Library

The model library should support:

- import local file,
- import local folder,
- download from URL,
- download from configured catalog,
- validate checksum,
- rescan model directories,
- delete local copy,
- reveal model file,
- mark favorite,
- set default runner.

For safety, local import and recursive scan are constrained to `paths.models_dir`. The runner start endpoint also resolves the requested model against the registered library before launching `llama.cpp` or MLX, so a client cannot start a native process with an arbitrary filesystem path.

## Download Policy

Downloads should be explicit and visible.

Before download, show:

- model name,
- size,
- format,
- license,
- source,
- destination,
- expected disk space,
- whether authentication is required.

No authentication token should be committed. Tokens belong in the local gitignored configuration or the operating system keychain.

## Runner Capability Matrix

The UI should show only controls that make sense for the active runner and model.
The API exposes this through `GET /hestia/runners`; the UI uses the active runner
to filter compatible models.

Example capabilities:

```yaml
runner: llama_cpp
formats:
  - gguf
hardware:
  - cpu
  - metal
  - cuda
features:
  streaming: true
  embeddings: model_dependent
  tool_calling: prompt_or_template_dependent
  thinking_control: limited
  context_control: true
```

```yaml
runner: mlx
formats:
  - mlx
hardware:
  - apple_silicon
features:
  streaming: true
  embeddings: model_dependent
  tool_calling: model_dependent
  thinking_control: model_dependent
  context_control: true
```

## Thinking Control

Expose a simple control:

```text
Thinking: Off | Balanced | Deep
```

Internally, this maps differently depending on model and runner:

- a real model parameter when supported,
- a prompt template when no native parameter exists,
- disabled when unsupported.

The UI should make unsupported states clear without overwhelming the user.

## Performance Metrics

Track per run:

- time to first token,
- tokens per second,
- prompt tokens,
- completion tokens,
- total tokens,
- context used,
- memory estimate,
- runner,
- model,
- skill,
- subagent,
- project.

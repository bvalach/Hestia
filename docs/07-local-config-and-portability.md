# Local Configuration And Portability

## Core Requirement

The repository must be shareable with the community without exposing the user's machine, secrets, private paths, model directories, document folders, tokens, or project data.

All machine-specific configuration belongs in ignored files.

## Configuration Strategy

Commit examples:

- `config/local.example.yaml`
- documented environment variables,
- safe defaults.

Do not commit:

- `config/local.yaml`,
- `.env`,
- local model paths,
- tokens,
- project folders,
- project-local skills,
- runtime/global local skills,
- downloaded models,
- indexes,
- logs.

## Local Data Layout

Current local writable locations:

```text
config/local.yaml        machine configuration, ignored
runtime/skills/          global skills created in this machine, ignored
runtime/subagents/       global/local runtime subagents, ignored
projects/<id>/           project state, ignored
projects/<id>/skills/    project-local skills, ignored
projects/<id>/subagents/ project-local subagents, ignored
projects/<id>/chats/     conversation JSON, ignored
projects/<id>/attachments/ attached documents, ignored
projects/<id>/rag/       local indexes/chunks, ignored
logs/                    local logs, ignored
```

Shareable examples live elsewhere:

```text
examples/skills/
examples/subagents/
```

Treat `examples/` as public material. Only move a skill or subagent there after
removing private context, paths, document names, prompts, client names, tokens
and operational details that should not be published.

## Configuration Load Order

Suggested load order:

1. built-in defaults,
2. committed app config,
3. `config/local.yaml`,
4. environment variables,
5. command-line overrides if needed.

## Path Policy

Use variables instead of committed absolute paths.

Good:

```yaml
models_dir: "${HOME}/Hestia/models"
projects_dir: "${HOME}/Hestia/projects"
```

Bad:

```yaml
models_dir: "/absolute/private/path/models"
```

For local model discovery, `models_dir` is not just documentation: Hestia only
imports, scans and starts models inside that configured root. Use a local
directory controlled by the user, for example:

```yaml
models_dir: "${HOME}/Hestia/models"
```

## Local Secrets

Potential secrets:

- Hugging Face token,
- private model repository tokens,
- optional remote provider keys,
- future MCP credentials.

Preferred storage:

- operating system keychain,
- local gitignored config,
- environment variables.

Never commit secrets.

## Community-Friendly Artifacts

These should be shareable:

- generic skills,
- generic subagents,
- schemas,
- documentation,
- safe examples,
- runner adapters,
- UI components,
- test fixtures without private data.

These should not be shareable by default:

- private projects,
- global local skills in `runtime/skills/`,
- project-local skills in `projects/<id>/skills/`,
- local chats,
- attached documents,
- model files,
- embeddings,
- logs with sensitive prompts,
- machine-local configuration.

## Example Local Config

See `config/local.example.yaml`.

To use it locally later:

```text
copy config/local.example.yaml to config/local.yaml
edit local paths
keep config/local.yaml ignored
```

## API Local Security

Loopback local development can run without a token:

```yaml
api:
  host: "127.0.0.1"
  allow_lan: false
  auth_token:
```

If the API is exposed to the LAN, configure a long local token and pass the same
value to the frontend as `VITE_HESTIA_API_TOKEN`. For highly sensitive local
profiles, an optional loopback token can also be enabled deliberately; see
`14-agent-guide-sensitive-loopback-token.md`.

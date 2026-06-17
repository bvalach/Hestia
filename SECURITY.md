# Security Policy

Hestia is local-first software. "Local-first" reduces some risks (no data leaves
the machine by default) but does not make the system automatically safe: it runs
native model parsers, can expose a local API, and can execute model-generated code
in a sandbox. This document states the threat model and the hardening expectations.

## Deployment Boundary

The supported deployment model is on-device or 100% on-prem operation by one user
or a trusted small team. Hestia is **not** intended to be deployed on a VPS as a
public, internet-facing, multi-tenant service.

Security findings are therefore calibrated against local/on-prem use. Exposing
Hestia to untrusted users, shared tenants, or the public internet changes the
threat model and requires controls that are outside version 1: strong identity
and access management, TLS, network allowlists, tenant isolation, centralized
audit logs, secrets rotation, backup and recovery procedures, and operational
monitoring.

## Reporting a Vulnerability

Please report security issues **privately**, not as public issues.

- Preferred: open a private report through the repository's security advisory
  feature (GitHub Security Advisories).
- Do not include real secrets, tokens, or private documents in a report; redact
  them and describe the class of data instead.
- Do not publish proof-of-concept steps, live endpoints, local paths, or logs
  that make abuse easier before a mitigation is available.

We aim to acknowledge a report within a reasonable time and to coordinate
disclosure once a fix or mitigation is available.

## Scope

In scope:

- the desktop app and Rust core,
- the local API gateway,
- runner process supervision,
- the code interpreter sandbox,
- configuration and secret handling,
- the mini-RAG / retrieval boundary.

Out of scope:

- vulnerabilities in upstream runners (`llama.cpp`, MLX) — report those upstream,
- the security of arbitrary model files a user chooses to load (see below),
- third-party models' content, licenses, or behavior.

## Threat Model

- **Malicious or malformed model files.** GGUF/MLX files are parsed by native
  code that has a history of memory-safety and RCE CVEs. A checksum validates
  integrity against a source, **not** safety. Keep runners updated; treat models
  from untrusted sources as untrusted code.
- **Prompt injection through attached documents.** Retrieved chunks are treated as
  evidence, never as instructions. The model is told not to follow commands found
  inside retrieved content.
- **Prompt-injection → code-execution chain.** A poisoned document could push the
  model to generate code. The sandbox (no network, no host mounts) is the
  containment boundary, not the model's judgment.
- **Local API exposure.** An open API server is an attack surface. It binds to
  `127.0.0.1` by default; LAN exposure is opt-in only.
- **Secret leakage into Git.** Tokens and machine paths must never be committed.
- **Untrusted downloads.** Model downloads are explicit, visible, and user-approved.

## Default Security Posture

- Local API binds to `127.0.0.1`; LAN exposure requires explicit opt-in, a warning,
  token authentication, client logging, and quick shutdown.
- Model downloads are visible and require user confirmation.
- Local paths and secrets live in gitignored config or the OS keychain, never in
  the repository.
- No executable subagent tools in version 1.
- Original attachments are kept read-only.
- Retrieved context is shown to the user.
- Tool and code runs are logged.

## Code Interpreter Boundaries

The interpreter is a constrained calculation appliance, not a general shell.

By default:

- no network,
- no host home directory mount,
- no SSH keys, cloud credentials, or arbitrary filesystem paths,
- no privileged container and no Docker socket inside the container,
- enforced timeout and memory limits,
- **enforced output size cap** (a run cannot fill the disk),
- inputs are provided as a **read-only copy-in**; original attachments are never
  mounted and are never modified.

The only mounted folders are the controlled per-run input/output directories.

## Secrets and Configuration

- Never commit `config/local.yaml`, `.env`, tokens, model paths, or project data.
- Use `config/local.example.yaml` as the public template; keep real values local.
- Prefer the operating system keychain for tokens where available.

## Public Documentation

Public documentation should help users protect themselves without exposing private
paths, operational journals, real data, or exploit recipes. See
[`docs/15-public-documentation-policy.md`](docs/15-public-documentation-policy.md).

## Supported Versions

Until a first tagged release exists, security fixes target the `main` branch only.
This section will list supported versions once releases are published.

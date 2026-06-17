# Architecture Review

## Purpose

This document is a public, constructive review of Hestia's architecture. It keeps
the design trade-offs that help contributors understand the project, but avoids
private naming conventions, internal work logs, and overly detailed failure
recipes.

## Verdict

Hestia has a coherent local-first architecture: user-owned files, a Rust core,
a desktop UI, local runners, project-scoped context, and explicit security
boundaries. The main architectural risk is not the absence of ideas; it is
keeping the implementation small enough that the useful local workflow remains
understandable, testable, and safe.

## Strengths

- Clear local/on-prem deployment boundary.
- Plain-file project model for user-owned artifacts.
- Runner abstraction rather than hard-coding one backend.
- RAG boundary that treats retrieved text as evidence, not authority.
- Code interpreter treated as a constrained calculation appliance.
- Public schemas and examples for portable skills/subagents.
- Security posture documented before distribution.

## Principal Design Risks

### Scope Creep

The product combines chat, projects, RAG, skills, subagents, model management,
API compatibility and code execution. Each feature is useful, but the combined
surface can become hard to secure and maintain.

Recommended discipline:

- ship one complete local workflow before adding broad integrations;
- prefer linear, auditable flows over hidden automation;
- keep optional surfaces disabled until they have explicit permissions and logs.

### Runner Lifecycle

Local runners are external processes. The architecture should continue to treat
runner start/stop, health checks, crashes, port conflicts and streaming failures
as first-class concerns, not UI details.

Recommended discipline:

- keep runner state explicit;
- fail visibly when a runner cannot start;
- log enough to debug locally without exposing private prompts or paths in public
  reports.

### API Compatibility Surface

Compatibility endpoints are valuable because they let local tools reuse Hestia,
but every additional profile increases maintenance and testing burden.

Recommended discipline:

- keep the internal generation request provider-neutral;
- support one compatibility profile thoroughly before adding more;
- document differences and unsupported fields rather than silently approximating
  behavior.

### Sandbox Runtime

The code interpreter is security-sensitive. Docker is a practical first runtime,
but the product contract should keep room for Podman, microVMs or other local
sandboxes later.

Recommended discipline:

- separate development containers from runtime code-execution containers;
- maintain no-network defaults;
- require bounded inputs, outputs, time and memory;
- avoid broad host mounts.

### Subagent Boundaries

Subagents are useful when they are visible and bounded. They become risky when
they drift into hidden autonomous execution.

Recommended discipline:

- keep version 1 subagents linear;
- avoid loops, branching and hidden retries until there is a strong need;
- require explicit tool permissions, project allowlists and per-run logs for any
  future executable tool use.

## Documentation Gaps To Keep Closed

- Context budgeting should state what is dropped or summarized first when the
  context is full.
- RAG indexes should record embedding model, version and reindex requirements.
- Unsupported model/runner capabilities should be visible in the UI.
- Release notes should distinguish local-development status from distribution
  readiness.
- Public docs should follow [Public Documentation Policy](15-public-documentation-policy.md).

## Public Repository Notes

- Keep examples synthetic.
- Keep local configuration, projects, logs, models and operational journals out
  of Git.
- Use `SECURITY.md` for coordinated vulnerability reporting.
- Treat threat-model documents as defensive guidance, not exploit write-ups.

# Product Brief

## Working Name

Hestia.

## One-Line Definition

A local-first desktop workspace for managing models, skills, subagents, projects, attached documents, and safe calculation with local language models.

## Target Users

- Individual professionals handling private documents.
- Researchers who need reproducible local workflows.
- Small businesses that cannot send sensitive data to cloud systems by default.
- Developers who want a local OpenAI-compatible endpoint, with Anthropic compatibility later.
- Advanced users who want editable, shareable skills and bounded subagents without proprietary lock-in.

## User Promise

You can work with local models through a friendly interface while keeping the important parts visible and editable: model, runner, skill, subagent, settings, system instructions, project instructions, attachments, retrieved context, and calculation environment.

## Key Product Principles

- Local first, cloud optional only if explicitly configured later.
- Plain files over opaque databases when the user benefits from portability.
- Machine-specific configuration stays gitignored.
- Skills and subagents are readable by people and editable by other AI systems.
- The model should not calculate mentally when a code interpreter is available.
- Tools and code execution require explicit boundaries.
- Good defaults, but advanced controls remain accessible.
- No dependency on `npm`; use `pnpm` for frontend package management.

## First-Class Workflows

1. Load or download a model.
2. Select a skill.
3. Adjust temperature, context, and output tokens.
4. Start a project.
5. Add instructions and documents.
6. Chat with citations from project attachments.
7. Run calculations in a hardened interpreter when needed.
8. Save useful behavior as a skill or subagent.
9. Expose the local model through an OpenAI-compatible API.

## Product Shape

The application should feel like a professional control room, not a toy chat. The first screen should be the actual working surface:

- left: projects and chats,
- center: active chat or playground,
- right: model, skill, subagent, context, and performance controls,
- lower or secondary panel: documents, citations, code runs, logs.

## Version 1 Decision

Version 1 should be simple but structurally honest:

- one desktop app,
- one core service,
- pluggable runners,
- declarative skills,
- declarative subagents,
- local projects,
- local indexes,
- local API gateway,
- Docker-based code interpreter.

This avoids a premature platform while keeping the shape ready for community contributions.

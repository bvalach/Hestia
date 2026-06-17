# Projects, Context, And Mini-RAG

## Project Concept

A project is a portable working folder. It can contain several chats, project instructions, attachments, local skills, local subagents, mini-RAG indexes, and code runs.

Project folders should be understandable without launching the app.

## Suggested Project Structure

```text
ProjectName/
  project.yaml
  instructions.md
  chats/
    2026-06-16_chat_001.jsonl
  attachments/
    source_document.pdf
    notes.md
  skills/
    local_skill.md
  subagents/
    local_subagent.md
  rag/
    index.sqlite
    manifest.json
  code/
    runs/
      2026-06-16_run_001/
        input/
        output/
        manifest.json
  tools/
    policy.yaml
  tool_runs/
    2026-06-16_tool_001.json
  exports/
```

## Project Instructions

Every project should have an editable `instructions.md`.

These instructions are not hidden system prompts. They are user-owned project context, visible and editable from the frontend.

Use cases:

- research paper,
- financial analysis,
- business plan,
- codebase exploration,
- company documentation,
- personal knowledge work.

## Context Layers

The app should separate context into visible layers:

1. Model/system instructions.
2. Skill instructions.
3. Subagent instructions.
4. Project instructions.
5. Chat history.
6. Pinned notes.
7. Retrieved document chunks.
8. Code interpreter results.
9. User message.

The UI should show what is being sent to the model and why.

## Context Controls

Controls:

- context window,
- reserved output tokens,
- maximum output tokens,
- included history length,
- pinned instructions,
- document retrieval on/off,
- number of retrieved chunks,
- compression on/off,
- thinking mode.

## Conversation Memory

Do not confuse chat history with memory.

Version 1 should support:

- chat history,
- pinned project instructions,
- optional summary of previous messages.

Future versions can support long-term memory, but that should be explicit and project-scoped by default.

## Mini-RAG

Mini-RAG should initially work only on documents attached to the active project.

Version 1 pipeline:

1. Add attachment.
2. Extract text.
3. Split into chunks.
4. Generate local embeddings.
5. Store index in the project folder.
6. Retrieve relevant chunks during chat.
7. Show citations to source file and chunk.

Keep it small and robust. Do not start with an enterprise retrieval platform.

## Retrieval Result Contract

```yaml
retrieved_context:
  - source_id: source_document.pdf
    source_path: attachments/source_document.pdf
    chunk_id: chunk_00042
    score: 0.82
    text: "Relevant excerpt..."
    page: 12
```

## Attached Documents

Supported first:

- Markdown,
- plain text,
- PDF with extractable text,
- CSV,
- JSON.

Later:

- DOCX,
- XLSX,
- OCR,
- images.

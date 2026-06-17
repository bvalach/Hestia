---
type: subagent
schema_version: 1
id: review_and_rewrite
name: Revisar y reescribir
description: Diagnostica un texto, lo reescribe, comprueba fidelidad y entrega una versión final pulida.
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
  - id: coherence
    skill: coherence_check
    input:
      original: document
      rewritten: rewrite.output
  - id: final_pass
    skill: writing_clear_es
    input:
      document: rewrite.output
      coherence_notes: coherence.output
tools: []
mcp:
  enabled: false
---

Este subagent convierte una revisión de texto en un flujo auditable:

1. Diagnostica problemas antes de tocar el texto.
2. Reescribe con una skill de escritura clara.
3. Comprueba que la versión revisada conserva el sentido del original.
4. Aplica una pasada final sólo si la comprobación detecta ajustes necesarios.

La salida final debe incluir la versión revisada y, si procede, una lista breve de cambios importantes.

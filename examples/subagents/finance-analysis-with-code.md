---
type: subagent
schema_version: 1
id: finance_analysis_with_code
name: Análisis financiero con cálculo
description: Usa una skill financiera y el intérprete de código para evitar cálculos alucinados.
inputs:
  - id: question
    type: text
    required: true
  - id: data_files
    type: attachments
    required: false
steps:
  - id: plan
    skill: finance_calculation_review
    input:
      question: question
      data_files: data_files
  - id: calculate
    skill: finance_calculation_review
    requires_code_interpreter: true
    input:
      question: question
      plan: plan.output
      data_files: data_files
  - id: answer
    skill: finance_calculation_review
    input:
      question: question
      calculation: calculate.output
tools:
  - code_interpreter
mcp:
  enabled: false
---

Este subagent se usa cuando una pregunta financiera requiere cálculo verificable.

Regla principal: si la respuesta depende de números, el modelo debe usar el intérprete de código y no resolver mentalmente.

La respuesta final debe separar:

- datos de entrada,
- supuestos,
- método,
- resultados,
- limitaciones.

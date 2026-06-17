# Code Interpreter

## Why It Is Necessary

Language models should not calculate complex results mentally. For finance, statistics, forecasting, optimization, and data cleaning, the model should delegate calculation to a controlled code interpreter.

The code interpreter is not an optional toy feature. It is a correctness feature.

## Design Principle

Run code in a hardened Docker environment, not directly on the user's machine.

The model can propose code, but execution must happen inside a bounded container with clear inputs and outputs.

## Version 1 Scope

The code interpreter should support:

- Python calculations,
- CSV/JSON/Parquet inputs,
- generated tables,
- generated charts,
- plain text logs,
- timeout,
- memory limit,
- no network by default,
- project-scoped temporary workspace,
- visible input and output files.

## Hard Boundaries

By default:

- no network,
- no host home directory mount,
- no direct write access to original attachments,
- no access to SSH keys,
- no access to cloud credentials,
- no access to arbitrary filesystem paths,
- no privileged container,
- no Docker socket inside the container.

The only mounted folders should be controlled project run folders:

```text
project/code/runs/<run_id>/input
project/code/runs/<run_id>/output
```

Each run stores a `manifest.json`, `stdout.txt`, `stderr.txt`, the submitted code
as `input/main.py`, and a list of output files. This makes the model-to-code run
auditable after the chat turn.

## Execution Flow

```text
model requests calculation
  -> app prepares a code run
  -> user sees purpose and files
  -> container starts with limits
  -> code executes
  -> outputs are captured
  -> result summary is returned to chat
  -> full run is stored in project/code/runs/
```

## Docker Profiles

Profiles should be declared, not improvised:

```yaml
profiles:
  python_finance:
    image: hestia/python-finance:local
    network: none
    memory: 2g
    cpus: 2
    timeout_seconds: 120
    allowed_inputs:
      - csv
      - json
      - parquet
      - txt
    allowed_outputs:
      - csv
      - json
      - png
      - svg
      - txt
      - md
```

## Repository Dockerization

The repository itself should be dockerized for reproducible development and testing.

This is separate from the runtime code interpreter:

- development containers make the app easier to build consistently,
- interpreter containers make model-generated calculations safer.

Both matter, but they are different security domains.

The repository includes:

- `.devcontainer/` for development reproducibility,
- `containers/python-finance/Dockerfile` for the runtime interpreter image.

## User Experience

The user should never see a vague "tool used" message only. They should see:

- why code was needed,
- which files were used,
- what code ran,
- what output was produced,
- whether the run had network access,
- resource limits,
- errors.

## First Finance Use Case

A local model answering a financial question should:

1. identify that calculation is needed,
2. ask or infer the required inputs,
3. generate code,
4. run the code in the finance profile,
5. inspect results,
6. answer with calculated values and caveats.

This avoids hallucinated arithmetic and gives the user an auditable trail.

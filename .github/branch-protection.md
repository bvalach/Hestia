# Recommended Branch Protection

Hestia is a local-first project, but the repository should still be operated as
a protected software supply-chain asset.

Recommended GitHub settings for `main`:

- Require pull request before merging.
- Require approvals from at least one reviewer.
- Require status checks to pass before merging:
  - `Rust checks`
  - `Frontend checks`
  - `Rust dependency audit`
  - `Secret scan`
- Require branches to be up to date before merging.
- Require conversation resolution before merging.
- Require linear history.
- Block force pushes.
- Block branch deletion.
- Restrict who can push directly to `main` if the repository has multiple
  maintainers.
- Prefer signed commits or signed tags for releases.

Local repository guardrails:

- Use `.githooks/pre-commit` via `git config core.hooksPath .githooks`.
- Keep `pull.ff only` enabled to avoid accidental merge commits.
- Never commit `config/local.yaml`, `.env`, runtime data, logs, projects, local
  models, downloaded models, generated indexes, or code-run sandboxes.

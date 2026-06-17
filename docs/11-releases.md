# Release Process

Hestia is not tagged yet, but the repository now has a release policy so public
builds can be reproduced and audited.

## Release Gate

Before tagging:

```bash
cargo fmt --check
cargo test
pnpm check
pnpm build
```

For desktop bundles, also run the Tauri build on the target platform once final
icons and signing identities are available.

## Artifacts

Release artifacts should include:

- source archive,
- desktop bundle when available,
- checksums file,
- signature for the checksums file,
- release notes with runner versions tested.

## Checksums

Generate SHA-256 checksums from the release artifact directory:

```bash
shasum -a 256 * > SHA256SUMS
```

## Signing

Use a maintainer-controlled signing key. A typical flow is:

```bash
gpg --detach-sign --armor SHA256SUMS
```

The public key fingerprint should be published in the release notes and in the
repository documentation before the first signed release.

## Local-First Release Notes

Every release should state:

- supported operating systems,
- tested `llama.cpp` version,
- tested MLX version when applicable,
- whether the code interpreter Docker image changed,
- any schema migrations,
- security-relevant changes.

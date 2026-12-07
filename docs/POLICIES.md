<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Policies

Engineering policies for `staticdatagen`: minimum toolchain floor,
versioning, output stability, determinism, deprecations, security, and
supply-chain baselines. Where another document summarizes a rule, this
file is authoritative.

## Minimum supported Rust version (MSRV)

| Crate | MSRV | Edition | Enforcement |
| :--- | :--- | :--- | :--- |
| `staticdatagen` | **1.89.0** | 2021 | `rust-version = "1.89.0"` in `Cargo.toml`, verified on every push by the `msrv` and `toolchain (1.89.0)` CI jobs |

- **Why 1.89.0:** shared toolchain floor across the maintainer's Rust
  crates (`metadata-gen`, `html-generator`, `staticweaver`, `oxml`,
  `http-handle`, `langweave`, `euxis-commons`), matching the highest
  requirement in the dependency graph.
- **When it may rise:** only in a release, never silently, recorded
  under `### Changed` in [`CHANGELOG.md`](../CHANGELOG.md) with the
  dependency or language reason, updating `Cargo.toml`, CI workflows,
  `README.md`, and this page in the same commit.
- **Linux distributions:** no compatibility claim is made about the
  Rust compiler packaged in distribution LTS releases without an
  explicit distribution-to-toolchain verification matrix.

## Platform verification

| Target | OS | Verified in CI |
| :--- | :--- | :--- |
| `x86_64-unknown-linux-gnu` | Linux | Build, test, clippy, coverage, Miri, fuzz replay, release archive |
| `aarch64-unknown-linux-gnu` | Linux (ARM64) | Release cross-compilation archive |
| `x86_64-unknown-linux-musl` | Linux (static musl) | Release static archive |
| `x86_64-apple-darwin` | macOS (Intel) | Release cross-compilation archive |
| `aarch64-apple-darwin` | macOS (Apple Silicon) | Test suite and release archive |
| `x86_64-pc-windows-msvc` | Windows | Test suite and release archive |

## Versioning

- Releases follow [SemVer 2.0.0](https://semver.org/) and increment
  strictly by `+0.0.1` (`0.0.34` -> `0.0.35`, progressing through
  `0.0.999` before `0.1.0`).
- Under Cargo's pre-1.0 rules, `0.0.x` releases may carry breaking
  changes. Every breaking change is marked in `CHANGELOG.md`, and
  `cargo-semver-checks` runs on every pull request so signature changes
  are never accidental.
- Version-bearing files (`Cargo.toml`, `Cargo.lock`, `CITATION.cff`,
  `CHANGELOG.md`, and documentation install snippets) are checked by
  `scripts/verify-release-versions.sh` before tagging.

## Output stability

Generated site output is part of the public contract:

- Changing what `compile()`, `extract_metadata`, `generate_metatags`, or
  any artefact generator produces for identical input (HTML structure,
  attribute escaping, XML element ordering, JSON keys, or file layout)
  is treated as a **breaking change** even when no Rust type or function
  signature changes.
- Output changes caused by security fixes (for example HTML quote
  escaping in `0.0.31` or strict path containment in `0.0.32`) are
  called out explicitly under `### Security` and `### Changed` in
  `CHANGELOG.md`.

## Determinism

Two builds of the same `content/` and `templates/` directories produce
byte-identical output across filesystems (APFS, ext4, NTFS) and across
sequential and Rayon-parallel compilation paths. Directory traversal is
sorted lexicographically (`WalkDir::sort_by_file_name`,
[ADR-0002](adr/0002-sorted-directory-walk.md)), and downstream tag and
navigation structures use total ordering.

## Deprecation policy

- Public items slated for removal or contract replacement are marked
  `#[deprecated(since = "0.0.X", note = "use ... instead")]` and kept
  working for at least two releases and 90 days before removal.
- Security fixes that cannot safely preserve insecure behaviour may take
  effect immediately and document the behavioural delta in
  `CHANGELOG.md`.

## Safety, panic, and complexity posture

- `#![forbid(unsafe_code)]` at the crate root ([ADR-0001](adr/0001-zero-unsafe-policy.md)).
- `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]`
  prevents `unwrap` and `expect` panics in library code.
- Production functions are gated by `scripts/complexity-gate.py` against
  per-function ceilings (McCabe cyclomatic <= 10, SonarSource cognitive
  <= 15, Halstead difficulty <= 30, SLOC <= 60, and <= 500 production
  lines per file). Existing legacy offenders live in
  `scripts/complexity-baseline.json`, which may only shrink.
- Dependencies are gated by `scripts/dependency-gate.py` (`docs/DEPENDENCIES.md`),
  `cargo deny`, `cargo audit`, and `cargo vet --locked` with a
  monotonically non-increasing exemption baseline.

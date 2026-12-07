<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Contributing to staticdatagen

Contributions are welcome. This guide covers prerequisites, branch and
commit conventions, verification gates, and pull request expectations.

## Prerequisites

- **Rust 1.89.0+** (`rust-version` in `Cargo.toml`).
- Git with SSH or GPG [commit signing](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits)
  and DCO sign-off (`git commit -S -s`).
- For the full local gate (`make verify`): `cargo-deny`, `cargo-vet`
  (`>= 0.10.2`), `cargo-audit`, `rust-code-analysis-cli` (`0.0.25`),
  `uv`, and `npx`. See [`DEVELOPMENT.md`](DEVELOPMENT.md) for nightly
  coverage and Miri commands.

## Getting started

```sh
git clone https://github.com/sebastienrousseau/staticdatagen.git
cd staticdatagen
make verify
```

## Branch naming

Release iteration work lands on `feat/vX.Y.Z` (exactly `+0.0.1` above
 the current crate version) and targets `main` through a single active
release pull request. External contributors may use Conventional
Commits-prefixed topic branches on their fork:

| Prefix | Use when | Example |
| :--- | :--- | :--- |
| `feat/` | Adding user-visible behaviour or release iteration | `feat/v0.0.35` |
| `fix/` | Fixing an observable defect | `fix/unescape-double-decode` |
| `perf/` | Speeding up code without behaviour change | `perf/single-pass-escape` |
| `refactor/` | Restructuring code without behaviour change | `refactor/split-validators` |
| `docs/` | Documentation-only changes | `docs/migration-guide` |
| `test/` | Tests-only changes | `test/cover-context-arms` |
| `ci/` | CI, build, or supply-chain workflow changes | `ci/clusterfuzzlite` |
| `chore/` | Routine maintenance and dependency updates | `chore/update-lockfile` |

## Making changes

1. Read [`AGENTS.md`](AGENTS.md) and [`docs/POLICIES.md`](docs/POLICIES.md)
   before editing code.
2. Match the style of neighbouring modules and keep every touched
   function within the complexity ceilings (cyclomatic <= 10, cognitive
   <= 15, Halstead <= 30, SLOC <= 60, file <= 500 production lines).
3. **Ship tests in the same commit** as any behaviour change. Regression
   fixes include the failing input (`fuzz/regressions/<target>/` for
   fuzzer findings).
4. Add no new third-party dependency without explicit maintainer approval
   recorded in [`docs/DEPENDENCIES.md`](docs/DEPENDENCIES.md).
5. Run the single verification gate before pushing:

```sh
make verify
```

## Commit messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

- Header: `<type>: <imperative summary>` (50 characters maximum).
- Body: explain WHAT and WHY, wrapped at 72 characters.
- Trailers: `Signed-off-by:` (`git commit -s`) on every commit, plus
  `Assisted-by: <agent>:<model> [<tools>]` when an AI assistant helped.
- No em dashes in commit messages, PR descriptions, or documentation.

## Pull requests

- Follow [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md):
  two-line BLUF separated by a blank line, `## Highlights ⭐️`,
  `## What's Changed`, `## Validation`, `## Checksums`, and
  `**Full Changelog**`.
- Keep changes surgical: separate structural cleanups from behavioural
  changes in distinct atomic commits.
- All CI checks must be green (`CI`, `Quality`, `Fuzz`, `Scorecard`).

## Code standards

- `#![forbid(unsafe_code)]` across the crate ([ADR-0001](docs/adr/0001-zero-unsafe-policy.md)).
- `#![deny(missing_docs)]` and `RUSTDOCFLAGS='-D warnings' cargo doc`:
  every public item carries a summary, runnable `# Examples`, and
  `# Errors` (plus `# Panics` if applicable).
- `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]`:
  library code never panics on `unwrap` or `expect`.
- Architectural decisions affecting output layout, public API, dependency
  baselines, or safety invariants require an [ADR](docs/adr/README.md)
  using [`docs/adr/TEMPLATE.md`](docs/adr/TEMPLATE.md).

## Reporting issues and security vulnerabilities

Open bug reports on GitHub with a minimal reproducible content directory,
expected vs actual output, `rustc --version`, and crate version.

**Do not file public issues for security vulnerabilities.** Report them
privately per [`SECURITY.md`](SECURITY.md).

## License

Contributions are dual-licensed under [Apache-2.0](LICENSE-APACHE) or
[MIT](LICENSE-MIT), matching the project license.

<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# AGENTS.md: staticdatagen

Rules for anyone, human or automated agent, modifying this repository.
The portfolio standard (`~/Code/AGENTS.md`) also applies; where this file
is stricter or more specific, this file wins.

## What staticdatagen is

`staticdatagen` is the pure-Rust structured-data and site-compilation
library underneath Shokunin (`ssg`) and custom Rust static-site pipelines.
From one Markdown content tree (with YAML, TOML, or JSON front matter)
and an HTML layout folder, `compile()` and the per-artefact generators
emit HTML pages, RSS 2.0 feeds, XML and Google News sitemaps, PWA
manifests (`manifest.json`), `robots.txt`, `humans.txt`, `security.txt`,
Open Graph, Twitter Card, JSON-LD, tag archive pages, plain-text views,
and `CNAME` records.

Two properties are load-bearing:

1. **Deterministic output:** two builds of the same content produce
   byte-identical output on every filesystem and across sequential and
   Rayon-parallel paths ([ADR-0002](docs/adr/0002-sorted-directory-walk.md)).
2. **Zero `unsafe` and strict path containment:** `#![forbid(unsafe_code)]`
   at the crate root ([ADR-0001](docs/adr/0001-zero-unsafe-policy.md)), no
   `unwrap`/`expect` in non-test library code, and every untrusted path
   contained under its root via `euxis-commons::path::safe_join`
   ([ADR-0003](docs/adr/0003-path-sanitisation-boundary.md)).

## Rules

1. **Hygiene first.** Clear open Dependabot PRs, security advisories
   (constraining affected dependencies in `Cargo.toml` so vulnerable
   versions cannot resolve), open issues, and red CI before starting
   other work.
2. **Versioning and branches.** Releases increment strictly by **+0.0.1**
   (`0.0.34` -> `0.0.35`; `0.1.0` follows `0.0.999`). Work lands on a
   single `feat/v<next-version>` branch targeting `main`, sequenced by
   atomic commits, never by side branches or PRs into `feat/*`. Commit or
   stash everything (untracked files included) before switching branches,
   and inspect `git status` before staging.
3. **Output stability.** A change to what `compile()`,
   `extract_metadata`, `generate_metatags`, or any generator emits for
   given input is a **breaking change** even when no Rust signature
   moves; see [`docs/POLICIES.md`](docs/POLICIES.md).
4. **Tests and regressions.** Every behaviour change lands with its test
   in the same commit; a regression fix lands with the input that found
   it (including `fuzz/regressions/<target>/` for fuzzer crashes).
5. **Complexity ceilings.** New or touched functions must stay within
   McCabe cyclomatic <= 10, SonarSource cognitive <= 15, Halstead
   difficulty <= 30, SLOC <= 60, and <= 500 production lines per file.
   `scripts/complexity-baseline.json` records existing offenders and may
   only shrink (`python3 scripts/complexity-gate.py --update`).
6. **Dependencies.** Add no third-party dependency of any kind (crate,
   CI action, container image, or tool) without explicit maintainer
   approval of that named dependency recorded in
   [`docs/DEPENDENCIES.md`](docs/DEPENDENCIES.md).
   `scripts/dependency-baseline.json` and
   `supply-chain/exemptions-baseline.txt` may only shrink.
7. **Commits and prose.** Conventional commits (`<type>: <subject>`, <=
   50 characters, body wrapped at <= 72 characters), SSH-signed, carrying
   the human's `Signed-off-by:` and an `Assisted-by:` trailer when an
   agent helped. Use zero em dashes in drafted prose, commit messages, PR
   bodies, or release notes. Claims in docs must be backed by repository
   evidence.

## The one command

```bash
make verify
```

`make verify` runs formatting, clippy (`-D warnings`), the full test and
doctest suite, `cargo doc` (`-D warnings`), markdownlint, codespell,
REUSE 3.3 lint, the README template check, the intra-doc link checker,
the complexity and dependency baseline gates,
`scripts/verify-release-versions.sh`, the Cargo feature powerset check,
committed fuzz seed replay, `cargo deny`, `cargo vet --locked`, and
`cargo audit`.

## Leave alone without explicit maintainer direction

- Force pushes, history rewrites, tag deletion, or re-tagging.
- Merging pull requests into `main` or publishing to crates.io.
- Changing MSRV (`1.89.0`), Cargo feature flags, or the public API
  surface without an [ADR](docs/adr/README.md) and explicit approval.
- `LICENSE-*`, `KEYS.asc`, and `supply-chain/imports.lock` (written by
  `cargo vet`, never hand-edited).

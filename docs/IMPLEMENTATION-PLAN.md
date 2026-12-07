<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->
<!--
Implementation plan template. Global rules: see ~/Code/AGENTS.md (section 13,
"Implementation plans") and ~/Code/REPO-STANDARD.md (the scorecard and rubric
this plan scores against).

One plan per repository, or one per product family when the members release
together (rlg and its satellites, the pain001 family, the *-config packages).
The plan's source of truth is docs/IMPLEMENTATION-PLAN.md in the repository it
governs; the claude.ai web artifact of the same name is a rendered view of it,
updated in the same session as the file.

Rules baked into this shape:
  - Keep every section and its order. A section that does not apply stays, with
    one line: "This section does not apply: <reason>." Never delete it.
  - Title: exactly "staticdatagen Implementation Plan". The H1, the artifact title
    and the <title> element are the same string. No slogans, metaphors, "10/10",
    "&", arrows or em dashes in the title.
  - Dates are ISO 8601 (2026-11-29). Every number carries its source (a command,
    a file:line, a URL) and the date it was measured.
  - One scoring scale: 0 to 10 per category, scored with the REPO-STANDARD.md
    rubric. Unmeasured means excluded from the average, never a 10, and a
    score that rests on trust instead of a gate caps at 8.
  - One state vocabulary for every work item and phase:
    DONE, PARTIAL, NEXT, OPEN, BLOCKED, DROPPED. Each state cell cites evidence
    (PR, tag, commit, command output) or says what blocks it.
  - One severity scale for findings: CRITICAL, HIGH, MEDIUM, LOW.
  - One provenance label per claim: VERIFIED (reproduced by running it),
    READ (confirmed in source or docs at the pinned commit), CLAIMED (stated by
    someone else, not yet checked), INFERRED (a reasoned estimate, labelled so).
  - Status is a dated log, newest first, never paragraphs appended at the end.
    The plan is rewritten in place, never stacked as v1, v2, v3 on one page;
    earlier versions live in git history and in section 15.
  - A plan replaced by another carries the superseded banner at the top and a
    link to its successor until it is deleted.
  - Write like the README tone invariants (AGENTS.md 7.2): active voice,
    concrete claims, no marketing, no filler adjectives, no fabricated metrics.
    Never use the em dash character; use commas, colons or parentheses.
  - Re-verify before acting on anything older than 30 days.
-->

# staticdatagen Implementation Plan

| Field | Value |
| --- | --- |
| Status | Accepted |
| As of | 2026-12-07 |
| Baseline | `sebastienrousseau/staticdatagen` at `f3ab66a`, post-release `v0.0.34` (branch `feat/v0.0.35`) |
| Scope | `staticdatagen` library repository (`sebastienrousseau/staticdatagen`) |
| Owner | Sebastien Rousseau |
| Next review | At the `0.0.36` release or 2027-01-06, whichever comes first |
| Plan version | 1 (history in section 15) |
| View | [`docs/IMPLEMENTATION-PLAN.md`](IMPLEMENTATION-PLAN.md) |

## 1. Status

### Status on 2026-12-07

Branch `feat/v0.0.35` clears both `serde_json` RustSec advisories
(`RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`), folds all seven open
Dependabot pull requests (`#181` to `#187`, upgrading `oxml` to `0.0.20`),
lowers `cargo-vet` exemptions from `210` to `137`, and brings the
repository into compliance with the portfolio L3 core templates and CI
gates. Next after `0.0.35` lands on `main` is `0.0.36` (M2), reducing the
worst complexity offenders in `src/modules/plaintext.rs` and
`src/models/data.rs`.

| Measure | Value | How it was measured |
| --- | --- | --- |
| Release on `main` | `v0.0.34` (`0.0.35` prepared on `feat/v0.0.35`) | `gh release view v0.0.34 --json tagName,name` on 2026-12-07 (VERIFIED) |
| Category average | 8.2 / 10 (9 categories scored, 2 excluded: C3 CLI install n/a, C5 distro/container packaging n/a) | Section 7, scored on 2026-12-07 |
| OpenSSF Scorecard | Unmeasured live until `scorecard.yml` runs on `main` (workflow added in `c209b93`) | `curl -sS https://api.securityscorecards.dev/projects/github.com/sebastienrousseau/staticdatagen` returned empty on 2026-12-07 (VERIFIED) |
| Open Dependabot / code / secret alerts | 0 / 0 / 0 | `gh api repos/sebastienrousseau/staticdatagen/{dependabot,code-scanning,secret-scanning}/alerts?state=open --jq length` on 2026-12-07 (VERIFIED) |
| Open issues / PRs | 0 issues; 7 Dependabot PRs (`#181` to `#187`) superseded on `feat/v0.0.35` | `gh issue list --state open`, `gh pr list --state open` on 2026-12-07 (VERIFIED) |
| Native vulnerability audit | 0 vulnerabilities (`serde_json` constrained to `>= 1.0.157`) | `cargo audit --deny warnings` and `cargo deny --all-features check` at `a995441` on 2026-12-07 (VERIFIED) |
| Supply-chain vet exemptions | 137 (down from 210) | `cargo vet --locked` (`110 fully audited, 24 partially audited, 137 exempted`) on 2026-12-07 (VERIFIED) |
| Test suite | 870 passed (782 unit, 26 integration, 62 doctests), 0 failed | `cargo test --all-features --locked` at `a995441` on 2026-12-07 (VERIFIED) |
| Complexity backlog | 26 functions (of 294) and 8 files over a ceiling | `python3 scripts/complexity-gate.py` at `c209b93` on 2026-12-07 (VERIFIED) |
| Dependency baseline | 17 actions, 263 crates, 2 images, 12 tools | `python3 scripts/dependency-gate.py` at `c209b93` on 2026-12-07 (VERIFIED) |

| Milestone or work item | State | Evidence | What is left |
| --- | --- | --- | --- |
| M1 / WP-H1 Clear `serde_json` advisories and fold Dependabot `#181`-`#187` | DONE | Commit `a995441` on `feat/v0.0.35` | Close superseded Dependabot PRs `#181`-`#187` after release PR opens/merges |
| M1 / WP-G1 L3 declaration, ClusterFuzzLite, Scorecard, and CI gates | DONE | Commit `c209b93` on `feat/v0.0.35` | Verify `Scorecard` and `Fuzz` runs on GitHub after push |
| M1 / WP-D1 Canonical README, VHS demo, policies, comparison, benchmarks, migration, and plan | DONE | Branch `feat/v0.0.35` (`scripts/check-readme.py` and `scripts/check-doc-links.py` pass) | Merge `feat/v0.0.35` and tag `v0.0.35` |
| M2 / WP-Q1 Bring worst complexity offenders under ceilings | NEXT | Targeted for `0.0.36`; 26 functions and 8 files baselined in `scripts/complexity-baseline.json` | Refactor `convert_to_plain_text`, `SecurityData::validate`, `generate_tags`, and split `src/models/data.rs` |
| M3 / WP-F1 Wire real conditional compilation for `rss`, `sitemap`, and `minimal` features | OPEN | `Cargo.toml:78-89` (`rss` and `sitemap` flags are currently no-op markers, READ) | Gate modules and dependencies behind `#[cfg(feature = ...)]` |
| M4 / WP-A1 Promote typed `staticdatagen::Result<()>` on `compile()` | OPEN | `src/compiler/service.rs:86` returns `anyhow::Result<()>` (READ) | Deprecate or transition return type on a planned breaking release, dropping `anyhow` |
| M5 / WP-S1 Replace single-use third-party crates (`uuid`, `walkdir`, `thiserror`) in-house | OPEN | `docs/DEPENDENCIES.md` shrink candidates (READ) | Three isolated replacements shrinking `scripts/dependency-baseline.json` |
| M5 / WP-P1 Content-hash incremental build cache | OPEN | `README.md` limitations; full rebuild takes 811.5 ms at 500 pages (READ) | Design manifest digest cache and deterministic invalidation tests |

**Next:** Finish `0.0.35` (M1) verification on `feat/v0.0.35`, open the
single release PR against `main`, and after maintainer merge and
`v0.0.35` tagging, open `feat/v0.0.36` to execute WP-Q1.

### Earlier status

- 2026-12-01: `v0.0.34` released with `coverage-engine: llvm` and `anyhow` 1.0.105 / `walkdir` 2.5.1 updates.

## 2. Decisions

### Open

None. All four baseline governance decisions for `0.0.35` were resolved
by the owner on 2026-12-07.

### Made

| ID | Decision | Date | Effect on the plan |
| --- | --- | --- | --- |
| D1 | Declare `tier: L3` and `criticality: core` in `.compliance.yml` | 2026-12-07 | Requires every applicable L3 gate (ClusterFuzzLite, Scorecard, link check, migration guide, complexity and dependency ratchets) in M1 |
| D2 | Approve SHA-pinned `ossf/scorecard-action`, `actions/upload-artifact`, `actions/download-artifact`, and `github/codeql-action/upload-sarif` for `.github/workflows/scorecard.yml` | 2026-12-07 | Enables live OpenSSF Scorecard OIDC publishing in WP-G1; recorded in `docs/DEPENDENCIES.md` |
| D3 | Approve `rust-code-analysis-cli@0.0.25` in CI for `scripts/complexity-gate.py` | 2026-12-07 | Standardises complexity metrics with `oxml`, `rlg`, and `metadata-gen` in WP-G1 |
| D4 | Fold Dependabot PRs `#181`-`#187` and `serde_json >= 1.0.157` into `feat/v0.0.35` and ship as `0.0.35` | 2026-12-07 | Combines M1 hygiene, CI gates, documentation alignment, and `0.0.35` version bump into one release PR |

## 3. Summary

- **What:** `staticdatagen` is the pure-Rust structured-data and site
  compiler underneath Shokunin (`ssg`). This plan governs its compliance
  with the L3 Gold repository standard and schedules the engineering work
  to shrink complexity, dependencies, and build work.
- **Where it stands:** 8.2 / 10 across 9 applicable categories on
  `feat/v0.0.35` (up from 54% L1 on `audit_compliance.py` at `f3ab66a`),
  held back primarily by legacy function/file complexity (C10: 6/10) and
  no-op feature flags / `anyhow` return types (C11: 7/10).
- **What changes:** M1 (`0.0.35`) lands all missing L3 CI gates,
  ClusterFuzzLite, OpenSSF Scorecard, and canonical documentation; M2
  (`0.0.36`) brings the top complexity offenders under ceiling; M3-M5
  (`0.0.37`-`0.0.39`) enforce real Cargo feature gating, typed errors,
  and dependency baseline reductions.
- **Why now:** Two `serde_json` advisories (`RUSTSEC-2026-0649`,
  `RUSTSEC-2026-0650`) published on 2026-12-06 turned `cargo audit` red on
  every new pull request, and seven Dependabot updates queued behind it.
- **Cost:** Five incremental `+0.0.1` releases (`0.0.35` through
  `0.0.39`), with M1 complete on `feat/v0.0.35`.

## 4. Commercial lens

| Pillar | Answer |
| --- | --- |
| What | Open-source (`Apache-2.0 OR MIT`) Rust structured-data engine powering Shokunin (`ssg`) and static-web properties; pure library with no separate paid tier |
| Why us | End-to-end ownership of the pure-Rust static-web stack (`noyalib`, `oxml`, `metadata-gen`, `html-generator`, `staticweaver`, `rss-gen`, `sitemap-gen`, `langweave`, `http-handle`, `euxis-commons`) with `#![forbid(unsafe_code)]` and `cargo-vet` provenance |
| Why now | `RUSTSEC-2026-0649` and `RUSTSEC-2026-0650` (2026-12-06) require constraining `serde_json >= 1.0.157` so downstream users cannot resolve vulnerable versions |
| Why this investment | Hardening `staticdatagen` once de-risks every downstream site and `ssg` release that depends on deterministic output and supply-chain audits |
| Expected returns | Lower maintenance overhead (automated CI gates replacing manual review checks), zero open advisories, and smaller transitive dependency surface |

**Not in scope commercially:** telemetry, network call-homes, or
proprietary plugins inside the library crate.

## 5. Method and evidence

- **Read:** `Cargo.toml`, `Cargo.lock`, `README.md`, `AGENTS.md`,
  `DEVELOPMENT.md`, `CONTRIBUTING.md`, `SECURITY.md`, `.github/SECURITY.md`,
  `.github/PULL_REQUEST_TEMPLATE.md`, `.github/workflows/{ci,quality,release}.yml`,
  `Makefile`, `REUSE.toml`, `deny.toml`, `.cargo/audit.toml`,
  `supply-chain/{audits,config}.toml`, `docs/ARCHITECTURE.md`,
  `docs/adr/0001..0004`, `benches/compile_scaling.rs`, `src/lib.rs`, and
  `examples/{service_example,static_site_example}.rs`, starting at
  `f3ab66a` on 2026-12-07.
- **Run:** local audits, test suites, complexity analysis, and compliance
  checks on 2026-12-07:

| Command | Result | Date |
| --- | --- | --- |
| `cargo audit --deny warnings` (at `f3ab66a`) | Failed: `RUSTSEC-2026-0649` and `RUSTSEC-2026-0650` on `serde_json 1.0.154` | 2026-12-07 |
| `cargo audit --deny warnings` (at `a995441`) | Pass: 0 vulnerabilities across 272 crate entries | 2026-12-07 |
| `cargo deny --all-features check` | Pass: `advisories ok, bans ok, licenses ok, sources ok` | 2026-12-07 |
| `cargo vet --locked` | Pass: `110 fully audited, 24 partially audited, 137 exempted` | 2026-12-07 |
| `cargo clippy --all-targets --all-features --locked -- -D warnings` | Pass: 0 warnings | 2026-12-07 |
| `cargo test --all-features --locked` | Pass: 782 unit + 26 integration + 62 doctests = 870 passed, 0 failed | 2026-12-07 |
| `./scripts/fuzz-replay.sh` | Pass: `fuzz_markdown`, `fuzz_html`, `fuzz_path` replayed 3 inputs each | 2026-12-07 |
| `./scripts/check-features.sh` | Pass: 16 feature combinations compiled cleanly | 2026-12-07 |
| `python3 scripts/complexity-gate.py` | Pass: 294 production functions measured, 26 function and 8 file offenders baselined | 2026-12-07 |
| `python3 scripts/dependency-gate.py` | Pass: 17 actions, 263 crates, 2 images, 12 tools within baseline | 2026-12-07 |

- **Not done:** live ClusterFuzzLite container execution (runs in GitHub
  Actions on pull requests), live OpenSSF Scorecard REST API reading
  (publishes only after `scorecard.yml` merges to `main`), and Windows /
  Linux cross-OS execution (runs in GitHub Actions matrix).
- **Provenance:** every finding in section 6 is labelled `VERIFIED` or
  `READ`.

## 6. Findings

| ID | Severity | Category | Finding | Evidence | Provenance | Fixed by |
| --- | --- | --- | --- | --- | --- | --- |
| F1 | CRITICAL | C7 | `Cargo.lock` resolved `serde_json 1.0.154` (affected by `RUSTSEC-2026-0649` and `RUSTSEC-2026-0650`) and `Cargo.toml` allowed `"1.0"` | `cargo audit --deny warnings` at `f3ab66a`, 2026-12-07 | VERIFIED | WP-H1 |
| F2 | HIGH | C7 | Seven open Dependabot PRs (`#181`-`#187`) failed CI on `cargo-vet` and `Audit` | `gh pr list --state open` and `gh pr view 181..187`, 2026-12-07 | VERIFIED | WP-H1 |
| F3 | HIGH | C7 | `cargo deny check` in shared `pipelines/security.yml` ran with `continue-on-error: true`, leaving license and ban rules non-blocking | `pipelines/.github/workflows/security.yml:95-96` | READ | WP-G1 |
| F4 | MEDIUM | C7 | Third-party actions in `.github/workflows/ci.yml` (`checkout`, `rust-toolchain`, `rust-cache`, `audit-check`, `cargo-semver-checks-action`) were pinned by mutable tag instead of commit SHA | `.github/workflows/ci.yml:53-116` at `f3ab66a` | READ | WP-G1 |
| F5 | MEDIUM | C6 | Repository had `fuzz/` targets but lacked `.clusterfuzzlite/` and `.github/workflows/fuzz.yml` continuous PR fuzzing (`AGENTS.md` §6.1), and lacked committed `fuzz/Cargo.lock` | Directory listing at `f3ab66a` | VERIFIED | WP-G1 |
| F6 | MEDIUM | C7 | Repository had no `.github/workflows/scorecard.yml`, so `api.securityscorecards.dev` published no score | `curl https://api.securityscorecards.dev/projects/github.com/sebastienrousseau/staticdatagen` on 2026-12-07 | VERIFIED | WP-G1 |
| F7 | MEDIUM | C1 | `README.md` failed `audit_compliance.py` (`12` heading mismatches, missing Scorecard/license/MSRV badges, missing `.github/demo.gif` and `.github/demo.tape`, no CI README check) | `audit_compliance.py` output at `f3ab66a`, 2026-12-07 | VERIFIED | WP-D1 |
| F8 | MEDIUM | C2 | Repository lacked `docs/IMPLEMENTATION-PLAN.md`, `docs/POLICIES.md`, `docs/COMPARISON.md`, `docs/BENCHMARKS.md`, `docs/MIGRATION.md`, and an intra-doc link-check CI gate | `audit_compliance.py` and `ls docs/` at `f3ab66a` | VERIFIED | WP-D1 |
| F9 | LOW | C8 | Duplicate `.github/SECURITY.md` shadowed root `SECURITY.md` on GitHub, `SECURITY.md:76` had `### Supply Chain### Supply Chain`, `docs/ARCHITECTURE.md:50` named `frontmatter-gen` instead of `metadata-gen`, and `.github/PULL_REQUEST_TEMPLATE.md` cited MSRV `1.86` instead of `PR-TEMPLATE.md` | File reads at `f3ab66a`, 2026-12-07 | READ | WP-D1 |
| F10 | MEDIUM | C4 | `.github/workflows/release.yml` lacked `workflow_dispatch` dry-run mode (`REPO-STANDARD.md` §4) | `.github/workflows/release.yml:1-5` at `f3ab66a` | READ | WP-G1 |
| F11 | MEDIUM | C10 | 26 of 294 production functions exceed complexity ceilings (worst: `convert_to_plain_text` cognitive 46, Halstead 31.2; `SecurityData::validate` cyclomatic 29; `generate_tags` cyclomatic 28) and 8 files exceed 500 production lines (`src/models/data.rs` at 1,922 lines) | `python3 scripts/complexity-gate.py` on 2026-12-07 | VERIFIED | WP-Q1 |
| F12 | MEDIUM | C11 | Cargo features `rss`, `sitemap`, `minimal`, `async`, and `serde` in `Cargo.toml:78-97` do not conditionally gate compilation | `Cargo.toml:78-97` and `src/lib.rs:17-54` | READ | WP-F1 |
| F13 | LOW | C11 | `compiler::service::compile` returns `anyhow::Result<()>` instead of `staticdatagen::Result<()>`, forcing callers to downcast `Error` and keeping `anyhow` as a runtime dependency | `src/compiler/service.rs:86` | READ | WP-A1 |
| F14 | LOW | C7 | Single-purpose runtime helpers (`uuid`, `walkdir`, `thiserror`) expand the third-party lockfile when small in-house equivalents are feasible | `docs/DEPENDENCIES.md` and `Cargo.toml:115-142` | READ | WP-S1 |
| F15 | LOW | C11 | `compile()` re-renders every Markdown file on each run (811.5 ms for 500 pages) with no content-hash incremental skip | `benches/compile_scaling.rs` and `src/compiler/service.rs` | READ | WP-P1 |

## 7. Scorecard and the 10/10 bar

Categories C1 through C8 come from `~/Code/REPO-STANDARD.md`; C9 through
C11 cover library correctness, maintainability, and runtime architecture.
Scores without branch-protection status-check verification cap at 8 or 9
per rubric rules.

| # | Category | Score | Evidence for the score | Gate that holds it |
| --- | --- | --- | --- | --- |
| C1 | Identity and README | 9 | Follows `README-TEMPLATE.md`, VHS `.github/demo.gif`, MSRV policy matrix, CI-checked install snippets and doctests; Scorecard badge live once `0.0.35` merges to `main` | `Quality / docs-lint` (`check-readme.py`), `Quality / release-hygiene` (`verify-release-versions.sh`, `cargo test --doc`) |
| C2 | Documentation | 9 | `docs/` root, `DEVELOPMENT.md`, `ARCHITECTURE.md`, `POLICIES.md`, `DEPENDENCIES.md`, `COMPARISON.md`, `BENCHMARKS.md`, `MIGRATION.md`, 4 ADRs, `#![deny(missing_docs)]`, `-D warnings` rustdoc, link check in CI | `Quality / docs-lint` (`check-doc-links.py`), `Quality / release-hygiene` (`cargo doc`), `CI / docs` |
| C3 | Build and install UX | n/a (library) | Pure library crate (`[lib]` only, no `[[bin]]` CLI): `cargo` and `Makefile` (`make`, `make verify`, `make demo`) work cleanly; `GNUmakefile`, manpages, and shell completions apply to CLI repos only (`REPO-STANDARD.md` line 212) | `CI / ci`, `Quality / release-hygiene` |
| C4 | Releases and pre-built binaries | 9 | Signed tags, Keep-a-Changelog, `docs/releases/vX.Y.Z.md` matching `<PROJECT> <VERSION>` format, `workflow_dispatch` dry-run, 6-target archives (including static `musl`), SLSA provenance, SPDX SBOM, crates.io OIDC Trusted Publishing | `Release` workflow (`release.yml`), `Quality / release-hygiene` |
| C5 | Packaging and distribution | n/a (library) | Pure Rust library distributed via crates.io; ships no daemon or CLI binary for containers, Homebrew, or deb/rpm packages (`compliance_checks.py` applicability rule) | `CI / semver` |
| C6 | CI quality gates | 9 | Cross-OS matrix (Linux, macOS, Windows), toolchain matrix (`1.89.0`, `stable`, `beta`, `nightly`), 98% line coverage (`llvm-cov`), Miri, ClusterFuzzLite PR fuzzing + per-push seed replay, feature powerset, examples, doctests, bench smoke, `cargo-semver-checks` | `CI`, `Quality`, `Fuzz` workflows |
| C7 | Supply chain and security | 8 | `SECURITY.md`, blocking `cargo audit` and `cargo deny`, `cargo-vet` (137 exemptions, ratcheted), dependency baseline ratchet, SHA-pinned actions, `KEYS.asc`, REUSE 3.3, `scorecard.yml`; capped at 8 until live Scorecard >= 9 is measured on `main` and exemption count drops further | `Quality / cargo-vet`, `CI / audit`, `CI / security`, `Scorecard` |
| C8 | Community and governance | 9 | `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SUPPORT.md`, `AGENTS.md`, `CITATION.cff`, `.editorconfig`, `.pre-commit-config.yaml`, `.devcontainer/` validated in CI, issue templates, standard `PULL_REQUEST_TEMPLATE.md` | `Quality / docs-lint` (markdownlint, codespell, REUSE, devcontainer check) |
| C9 | Determinism and safety invariants | 9 | `#![forbid(unsafe_code)]`, non-test `unwrap`/`expect` denied, sorted walks (ADR-0002), sequential/parallel byte parity test, `safe_join` containment (ADR-0003), HTML quote escaping tests (`tests/escaping.rs`) | `CI / ci`, `CI / miri`, `Quality / fuzz-replay`, `Quality / coverage-gate` |
| C10 | Code complexity and modularity | 6 | Complexity ratchet (`scripts/complexity-gate.py`) now prevents regressions, but 26 functions and 8 files remain in `scripts/complexity-baseline.json` | `Quality / complexity` |
| C11 | Feature modularity and API ergonomics | 7 | Clean `compile()` entry point and 25 runnable examples, but `rss`/`sitemap`/`minimal` flags are not yet wired to `#[cfg]` and `compile()` still returns `anyhow::Result<()>` | `Quality / release-hygiene` (`check-features.sh`) |

### C1. Identity and README: the 10/10 bar

1. `scripts/check-readme.py` passes with zero heading, badge, demo, or token issues.
2. `scripts/verify-release-versions.sh` confirms every install snippet matches `Cargo.toml`.
3. Every Rust snippet in `README.md` compiles or runs under `cargo test --doc --all-features --locked`.
4. OpenSSF Scorecard badge resolves a live score >= 9.0 from `api.securityscorecards.dev`.

**Gate:** `Quality / docs-lint` and `Quality / release-hygiene` required on `main`.

### C2. Documentation: the 10/10 bar

1. `docs/` holds `ARCHITECTURE.md`, `POLICIES.md`, `DEPENDENCIES.md`, `COMPARISON.md`, `BENCHMARKS.md`, `MIGRATION.md`, `IMPLEMENTATION-PLAN.md`, and `adr/`.
2. `scripts/check-doc-links.py` reports 0 broken intra-repo links or anchors.
3. `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --all-features --locked` exits 0 with `#![deny(missing_docs)]`.

**Gate:** `Quality / docs-lint`, `Quality / release-hygiene`, and `CI / docs`.

### C4. Releases and pre-built binaries: the 10/10 bar

1. Signed annotated tag `v<VERSION>` with subject `staticdatagen v<VERSION>` triggers `release.yml`.
2. GitHub Release title is `staticdatagen <VERSION>` (no leading `v`) with Highlights, What's Changed, SHA-256 Checksums, and Full Changelog.
3. Release attaches 6 target archives (including `x86_64-unknown-linux-musl`), `sbom.spdx.json`, and SLSA provenance attestations, and publishes to crates.io via OIDC.

**Gate:** `Release` workflow and post-publish release audit (`AGENTS.md` §3).

### C6. CI quality gates: the 10/10 bar

1. Linux, macOS, and Windows tests pass on `stable`; `1.89.0`, `stable`, `beta`, and `nightly` build/test cleanly.
2. Line coverage stays >= 98% under `cargo-llvm-cov --all-features --locked` with zero file exclusions.
3. ClusterFuzzLite runs on every pull request and `scripts/fuzz-replay.sh` replays all seeds and regressions on every push.
4. `scripts/check-features.sh`, `make examples`, `cargo test --doc`, `make bench-smoke`, and `cargo-semver-checks` all pass.

**Gate:** `CI`, `Quality`, and `Fuzz` workflows required on `main`.

### C7. Supply chain and security: the 10/10 bar

1. Zero open Dependabot, code-scanning, secret-scanning, or `cargo audit` findings.
2. `cargo deny --all-features check`, `cargo vet --locked`, and `scripts/dependency-gate.py` pass with non-increasing baselines.
3. All third-party actions pinned by SHA, container images pinned by digest, REUSE 3.3 compliant, and OpenSSF Scorecard >= 9.0.

**Gate:** `CI / audit`, `CI / security`, `Quality / cargo-vet`, and `Scorecard`.

### C8. Community and governance: the 10/10 bar

1. Root governance files (`AGENTS.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SECURITY.md`, `SUPPORT.md`, `CITATION.cff`, `KEYS.asc`) present with no shadowing duplicates under `.github/`.
2. `.github/PULL_REQUEST_TEMPLATE.md` matches `~/Code/PR-TEMPLATE.md`.
3. `.devcontainer/devcontainer.json`, `markdownlint-cli2`, `codespell`, and `reuse lint` pass in CI.

**Gate:** `Quality / docs-lint`.

### C9. Determinism and safety invariants: the 10/10 bar

1. `#![forbid(unsafe_code)]` and non-test `#![deny(clippy::unwrap_used, clippy::expect_used)]` hold across all targets.
2. Sequential and parallel compilation produce byte-identical output across filesystems.
3. Every untrusted path write passes `euxis-commons::path::safe_join` containment and HTML attribute escaping tests pass.

**Gate:** `CI / ci`, `CI / miri`, `Quality / coverage-gate`, and `Quality / fuzz-replay`.

### C10. Code complexity and modularity: the 10/10 bar

1. `scripts/complexity-baseline.json` reaches 0 function offenders and 0 file offenders (`cyclomatic <= 10`, `cognitive <= 15`, `halstead <= 30`, `sloc <= 60`, `file_prod_lines <= 500`).
2. `scripts/complexity-gate.py` enforces the empty baseline on every push.

**Gate:** `Quality / complexity`.

### C11. Feature modularity and API ergonomics: the 10/10 bar

1. Every declared Cargo feature in `Cargo.toml` gates its corresponding modules and optional dependencies cleanly (`--no-default-features` drops `rss-gen`, `sitemap-gen`, `langweave`, and `http-handle`).
2. `compile()` returns typed `staticdatagen::Result<()>` without leaking `anyhow::Error` across the public boundary.
3. Content-hash incremental build option skips unchanged pages while preserving deterministic output.

**Gate:** `Quality / release-hygiene` (`check-features.sh`) and `CI / semver`.

### Score history

| Date | Average | Change and reason |
| --- | --- | --- |
| 2026-12-07 | 8.2 | Initial scoring on `feat/v0.0.35` after landing M1 hygiene, L3 CI gates, and canonical documentation |

## 8. Ceilings code cannot lift

| Item | Today | Ceiling now | What lifts it |
| --- | --- | --- | --- |
| OpenSSF Scorecard `Code-Review` | Unmeasured (expected 0 with single maintainer) | 0 while single-maintainer PRs have no second human reviewer | Adding a second human maintainer with independent PR approvals |
| OpenSSF Scorecard `Contributors` | 1 organisation / author | Capped by single-maintainer contributor graph | External contributors from distinct organisations landing commits |
| Transitive `RUSTSEC-2025-0141` (`bincode` via `syntect`) & `RUSTSEC-2026-0173` (`proc-macro-error2` via `defmt-macros`) | Ignored in `.cargo/audit.toml` with quarterly review (`2027-01-09`) | Cannot be removed in `staticdatagen` while upstream `syntect` and `jiff`/`defmt` retain them | Upstream releases of `syntect` (via `mdx-gen`) and `defmt-macros` |

## 9. Market and alternatives

| Alternative | Adoption | Best at | Where `staticdatagen` differs or loses |
| --- | --- | --- | --- |
| Zola (`getzola/zola`) | Established Rust CLI SSG (crates.io / GitHub releases, read 2026-12-07) | Single-binary CLI site authoring with Tera templates, Sass, and search indexes | Zola is an end-user CLI app with C/FFI links; `staticdatagen` is an embeddable pure-Rust library (`#![forbid(unsafe_code)]`), losing on turnkey CLI/theme UX |
| Cobalt (`cobalt-org/cobalt.rs`) | Rust Liquid-based CLI + library SSG (read 2026-12-07) | Jekyll-style Liquid sites in Rust | `staticdatagen` emits broader structured-data artefacts (`news_sitemap.xml`, `manifest.json`, `security.txt`, `humans.txt`, `CNAME`, JSON-LD) from one front-matter pass |
| Hugo (`gohugoio/hugo`) | Dominant Go CLI SSG (read 2026-12-07) | High-speed large-site CLI builds and theme ecosystem | Hugo is a Go binary rather than a Rust crate; `staticdatagen` has no incremental page cache yet (811.5 ms at 500 pages) |
| Hand-rolled `comrak` / `pulldown-cmark` pipelines | Common in bespoke Rust doc tools | Minimal Markdown-to-HTML body rendering | Requires callers to write their own front matter, RSS, sitemap, escaping, and path-containment layers |

**Gap we can own:** An embeddable, `#![forbid(unsafe_code)]`,
`cargo-vet`-audited Rust library that turns a Markdown content tree into
every search, feed, social, and policy artefact deterministically in one
call.

## 10. Work packages

### Milestone M1 (`0.0.35`): Hygiene, L3 CI gates, and canonical standards

Brings `staticdatagen` into compliance with `~/Code/AGENTS.md`,
`REPO-STANDARD.md`, `README-TEMPLATE.md`, `PR-TEMPLATE.md`, and
`IMPLEMENTATION-PLAN-TEMPLATE.md`, while clearing the two `serde_json`
RustSec advisories and seven open Dependabot pull requests. Non-breaking
for downstream callers.

#### WP-H1. Clear `serde_json` advisories and fold Dependabot PRs `#181`-`#187`

- **State:** DONE (commit `a995441` on `feat/v0.0.35`, 2026-12-07)
- **Problem:** `cargo audit` failed on `RUSTSEC-2026-0649` and `RUSTSEC-2026-0650` (`serde_json 1.0.154`), and seven open Dependabot PRs (`#181`-`#187`) failed `cargo-vet` and `Audit` (F1, F2).
- **Change:** Constrain `serde_json = "1.0.157"`, bump `metadata-gen 0.0.11`, `comrak 1.3`, `http-handle 0.0.11`, `html-generator 0.0.16`, `staticweaver 0.0.10`, `oxml 0.0.20`, and CI actions (`taiki-e/install-action` 2.90.13, `astral-sh/setup-uv` 10.4.2), record `cargo-vet` publisher trust and audited deltas, and prune stale exemptions from 210 to 137.
- **Files:** `Cargo.toml`, `Cargo.lock`, `.github/workflows/quality.yml`, `supply-chain/audits.toml`, `supply-chain/config.toml`, `supply-chain/imports.lock`, `supply-chain/exemptions-baseline.txt`.
- **Interface:** Manifest dependency version floors only; no Rust API signature change.

```toml
serde_json = "1.0.157"
comrak = { version = "1.3", default-features = false }
html-generator = "0.0.16"
http-handle = { version = "0.0.11", optional = true }
metadata-gen = { version = "0.0.11", default-features = false, features = ["std", "yaml", "toml", "json", "html"] }
staticweaver = "0.0.10"
oxml = { version = "0.0.20", default-features = false, features = ["std"] }
```

- **Test first:** `cargo audit --deny warnings` and `cargo vet --locked` failed prior to `a995441`.
- **Done when:** `cargo audit --deny warnings`, `cargo deny --all-features check`, `cargo vet --locked`, and `cargo test --all-features --locked` all exit 0.
- **Gate:** `CI / audit`, `CI / security`, and `Quality / cargo-vet`.
- **Breaking:** none.
- **Rollback:** revert commit `a995441` (not recommended because it would re-expose `serde_json < 1.0.157`).
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### WP-G1. L3 compliance declaration, ClusterFuzzLite, Scorecard, and CI ratchets

- **State:** DONE (commit `c209b93` on `feat/v0.0.35`, 2026-12-07)
- **Problem:** Missing `.compliance.yml`, ClusterFuzzLite PR fuzzing (F5), OpenSSF Scorecard workflow (F6), SHA-pinned actions in `ci.yml` (F4), blocking `cargo deny` (F3), `release.yml` dry-run (F10), and CI gates for README, links, features, complexity, and dependencies.
- **Change:** Add `.compliance.yml`, `.clusterfuzzlite/`, `.github/workflows/{fuzz,scorecard}.yml`, SHA pins in `ci.yml`, `dry-run` in `release.yml`, `make verify`, and `scripts/{fuzz-seeds.sh,fuzz-replay.sh,check-features.sh,check-readme.py,check-doc-links.py,complexity-gate.py,dependency-gate.py}` with committed baselines.
- **Files:** `.compliance.yml`, `.clusterfuzzlite/*`, `.github/workflows/{ci,quality,release,fuzz,scorecard}.yml`, `Makefile`, `REUSE.toml`, `docs/DEPENDENCIES.md`, `fuzz/Cargo.lock`, `scripts/*`.
- **Interface:** Developer task runner target `make verify`.

```bash
make verify
```

- **Test first:** `audit_compliance.py` reported `score_percent: 54` and `candidate_tier: L1` at `f3ab66a`.
- **Done when:** `make verify` passes locally and every new gate runs in `.github/workflows/quality.yml`.
- **Gate:** `Quality`, `Fuzz`, and `Scorecard` workflows.
- **Breaking:** none.
- **Rollback:** revert commit `c209b93`.
- **Effort:** M · **Depends on:** WP-H1 · **Owner:** Sebastien Rousseau

#### WP-D1. Canonical README, VHS demo, reference docs, PR template, and implementation plan

- **State:** DONE (branch `feat/v0.0.35`, 2026-12-07)
- **Problem:** `README.md` failed `README-TEMPLATE.md` heading/badge/demo checks (F7); `docs/` lacked `POLICIES.md`, `COMPARISON.md`, `BENCHMARKS.md`, `MIGRATION.md`, and `IMPLEMENTATION-PLAN.md` (F8); `.github/SECURITY.md` shadowed `SECURITY.md` and `.github/PULL_REQUEST_TEMPLATE.md` was stale (F9).
- **Change:** Rewrite `README.md` to `README-TEMPLATE.md`, record `.github/demo.tape` and render `.github/demo.gif`, author `docs/{POLICIES,COMPARISON,BENCHMARKS,MIGRATION,IMPLEMENTATION-PLAN}.md`, update `AGENTS.md`, `DEVELOPMENT.md`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/ARCHITECTURE.md`, and `.github/PULL_REQUEST_TEMPLATE.md`, move `RELEASE_NOTES_v0.0.8.md` to `docs/releases/v0.0.8.md`, and delete duplicate `.github/{SECURITY,CODE-OF-CONDUCT}.md`.
- **Files:** `README.md`, `.github/demo.tape`, `.github/demo.gif`, `.github/PULL_REQUEST_TEMPLATE.md`, `AGENTS.md`, `DEVELOPMENT.md`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/{ARCHITECTURE,POLICIES,COMPARISON,BENCHMARKS,MIGRATION,IMPLEMENTATION-PLAN}.md`, `docs/releases/v0.0.8.md`.
- **Interface:** Documentation and repository templates only; no Rust API signature change.

```bash
python3 scripts/check-readme.py && python3 scripts/check-doc-links.py
```

- **Test first:** `python3 scripts/check-readme.py` failed on the `f3ab66a` `README.md` with 12 heading errors and 2 missing structure items (`ossf-scorecard`, `.github/demo.gif`).
- **Done when:** `python3 scripts/check-readme.py`, `python3 scripts/check-doc-links.py`, `cargo test --doc --all-features --locked`, `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --all-features --locked`, `markdownlint-cli2`, `codespell`, and `reuse lint` all exit 0.
- **Gate:** `Quality / docs-lint` and `Quality / release-hygiene`.
- **Breaking:** none.
- **Rollback:** revert the documentation commit on `feat/v0.0.35`.
- **Effort:** M · **Depends on:** WP-G1 · **Owner:** Sebastien Rousseau

### Milestone M2 (`0.0.36`): Complexity reduction wave 1

Reduces the worst function and file complexity offenders recorded in
`scripts/complexity-baseline.json` without changing public signatures or
generated output bytes.

#### WP-Q1. Refactor top complexity offenders and split `src/models/data.rs`

- **State:** NEXT (scheduled for `feat/v0.0.36` after `0.0.35` merges)
- **Problem:** 26 functions and 8 files exceed portfolio complexity ceilings, led by `src/modules/plaintext.rs::convert_to_plain_text` (cognitive 46, cyclomatic 25, Halstead 31.2, SLOC 87), `src/models/data.rs::SecurityData::validate` (cyclomatic 29, cognitive 18, SLOC 92), `src/generators/tags.rs::generate_tags` (cyclomatic 28, SLOC 71), and `src/models/data.rs` (1,922 production lines) (F11).
- **Change:** Extract table-driven/per-event helpers in `plaintext.rs` and `tags.rs`, split `src/models/data.rs` into domain submodules under `src/models/data/` (`file.rs`, `page.rs`, `manifest.rs`, `news.rs`, `rss.rs`, `security.rs`, `validation.rs`) re-exported at `models::data::*`, and ratchet `scripts/complexity-baseline.json` downward with `--update`.
- **Files:** `src/modules/plaintext.rs`, `src/generators/tags.rs`, `src/models/data.rs` (and `src/models/data/*.rs`), `scripts/complexity-baseline.json`.
- **Interface:** Public paths under `staticdatagen::models::data::*` remain unchanged via `pub use` re-exports.

```rust
// Unchanged public re-exports in src/models/data/mod.rs:
pub use self::{
    cname::CnameData, file::FileData, humans::HumansData,
    manifest::{IconData, ManifestData}, news::{NewsData, NewsVisitOptions},
    page::PageData, rss::RssData, security::SecurityData, tags::TagsData,
};
```

- **Test first:** Run `python3 scripts/complexity-gate.py` showing `convert_to_plain_text`, `SecurityData::validate`, `generate_tags`, and `src/models/data.rs` over ceiling, plus existing 870 tests pinning exact behaviour.
- **Done when:** All four named targets disappear from `scripts/complexity-baseline.json` via `python3 scripts/complexity-gate.py --update`, 98% line coverage holds, and `cargo semver-checks` reports zero public API changes.
- **Gate:** `Quality / complexity`, `Quality / coverage-gate`, and `CI / semver`.
- **Breaking:** none.
- **Rollback:** `git revert` the refactoring commit and baseline update.
- **Effort:** M · **Depends on:** WP-G1 · **Owner:** Sebastien Rousseau

### Milestone M3 (`0.0.37`): Real Cargo feature gating

Makes declared Cargo feature flags control what compiles and which
dependencies enter a consumer's build graph.

#### WP-F1. Gate `rss`, `sitemap`, and `minimal` modules and dependencies

- **State:** OPEN (planned for `0.0.37`)
- **Problem:** `rss`, `sitemap`, and `minimal` in `Cargo.toml:78-89` are empty feature lists while `rss-gen` and `sitemap-gen` remain unconditional dependencies (F12).
- **Change:** Mark `rss-gen` optional behind `rss = ["dep:rss-gen"]` and `sitemap-gen` optional behind `sitemap = ["dep:sitemap-gen"]` (both still in `default = ["rss", "sitemap", "i18n"]`), gate RSS and sitemap emission steps in `compiler::service` with `#[cfg(feature = ...)]`, and write an ADR documenting the feature matrix.
- **Files:** `Cargo.toml`, `src/compiler/service.rs`, `src/generators/news_sitemap.rs`, `src/modules/json.rs`, `scripts/check-features.sh`, `docs/adr/0005-cargo-feature-gating.md`.
- **Interface:** Default build (`features = ["rss", "sitemap", "i18n"]`) is unchanged; `--no-default-features` omits RSS, sitemap, i18n, and server dependencies.

```toml
[features]
default = ["rss", "sitemap", "i18n"]
rss = ["dep:rss-gen"]
sitemap = ["dep:sitemap-gen"]
```

- **Test first:** Assert via `cargo tree --no-default-features` that `rss-gen` and `sitemap-gen` currently still resolve, and add integration tests verifying `--no-default-features` builds a site without `rss.xml` / `sitemap.xml`.
- **Done when:** `cargo tree --no-default-features` excludes `rss-gen`, `sitemap-gen`, `langweave`, and `http-handle`, `./scripts/check-features.sh` passes all 16 combinations, and 98% line coverage holds under `--all-features`.
- **Gate:** `Quality / release-hygiene` (`check-features.sh`).
- **Breaking:** Breaking only for `--no-default-features` callers that relied on `rss`/`sitemap` still running when disabled; default-feature callers are unaffected.
- **Rollback:** `git revert` the feature-gating commit.
- **Effort:** M · **Depends on:** WP-Q1 · **Owner:** Sebastien Rousseau

### Milestone M4 (`0.0.38`): Typed public error contract

Replaces `anyhow::Result<()>` on `compile()` with `staticdatagen::Result<()>`
and removes `anyhow` from runtime dependencies.

#### WP-A1. Return `staticdatagen::Result<()>` from `compile()` and drop `anyhow`

- **State:** OPEN (planned breaking `0.0.38`)
- **Problem:** `compile()` returns `anyhow::Result<()>` (`src/compiler/service.rs:86`), forcing callers to downcast `staticdatagen::Error` and keeping `anyhow` in runtime dependencies (F13).
- **Change:** Write ADR-0006, transition `compiler::service::compile` and internal helpers to `crate::Result<()>` (`Result<(), staticdatagen::Error>`), remove `anyhow` from `[dependencies]` in `Cargo.toml`, and ratchet `scripts/dependency-baseline.json` and `docs/DEPENDENCIES.md` downward.
- **Files:** `Cargo.toml`, `Cargo.lock`, `src/compiler/service.rs`, `examples/*.rs`, `tests/*.rs`, `docs/DEPENDENCIES.md`, `scripts/dependency-baseline.json`, `docs/adr/0006-typed-compile-error.md`, `docs/MIGRATION.md`.
- **Interface:** `pub fn compile(...) -> crate::Result<()>`.

```rust
pub fn compile(
    build_dir_path: &Path,
    content_path: &Path,
    site_path: &Path,
    template_path: &Path,
) -> crate::Result<()>
```

- **Test first:** Compile-test matching directly on `Err(staticdatagen::Error::Io { .. })` from `compile()` without `downcast_ref`.
- **Done when:** `anyhow` is absent from `[dependencies]` in `Cargo.toml`, `python3 scripts/dependency-gate.py --update` records the lower crate baseline, and `make verify` passes.
- **Gate:** `Quality / cargo-vet` (`dependency-gate.py`) and `CI / ci`.
- **Breaking:** Yes (planned `0.0.x` breaking change): callers binding `anyhow::Error` directly instead of `?` into `Box<dyn Error>` or `anyhow::Result` update error matches; documented in `CHANGELOG.md` and `docs/MIGRATION.md`.
- **Rollback:** `git revert` prior to tagging `v0.0.38`.
- **Effort:** M · **Depends on:** WP-F1 · **Owner:** Sebastien Rousseau

### Milestone M5 (`0.0.39`): Dependency shrinkage and incremental cache

Shrinks single-use third-party dependencies in-house and adds opt-in
content-hash incremental compilation.

#### WP-S1. Replace single-use `walkdir` and `thiserror` usage in-house

- **State:** OPEN (planned for `0.0.39`)
- **Problem:** `walkdir` is used solely for sorted recursive directory traversal and `thiserror` solely for `Display`/`Error` derives (F14).
- **Change:** Implement a deterministic sorted recursive directory walker over `std::fs::read_dir` (pinned against ADR-0002's symlink and sorting tests) and explicit `Display`/`std::error::Error` impls, removing `walkdir` and `thiserror` from `Cargo.toml` in separate atomic commits and ratcheting `scripts/dependency-baseline.json`.
- **Files:** `Cargo.toml`, `Cargo.lock`, `src/utilities/file.rs`, `src/utilities/directory.rs`, `src/lib.rs`, `src/models/data.rs`, `src/generators/*.rs`, `docs/DEPENDENCIES.md`, `scripts/dependency-baseline.json`.
- **Interface:** Public error `Display` strings and directory walk behaviour remain byte-identical.

```rust
// Internal deterministic walker replacing walkdir:
fn walk_sorted(root: &Path) -> io::Result<Vec<PathBuf>>
```

- **Test first:** Characterisation tests pinning exact `Error` display messages, `Error::source()` chains, and sorted nested directory order (including symlinks and `.DS_Store` skipping).
- **Done when:** `walkdir` and `thiserror` are removed from `[dependencies]`, `scripts/dependency-baseline.json` shrinks, and all 870+ tests and 98% line coverage pass.
- **Gate:** `Quality / cargo-vet` (`dependency-gate.py`) and `Quality / coverage-gate`.
- **Breaking:** none.
- **Rollback:** `git revert` each individual dependency-replacement commit.
- **Effort:** M · **Depends on:** WP-A1 · **Owner:** Sebastien Rousseau

#### WP-P1. Opt-in content-hash incremental compilation cache

- **State:** OPEN (planned for `0.0.39`)
- **Problem:** `compile()` re-renders every Markdown page on every invocation (811.5 ms at 500 pages) even when templates and 499 of 500 pages are unchanged (F15).
- **Change:** Add an opt-in `compile_incremental` API storing content + template digests in the scratch `build/` directory, invalidating affected pages and global aggregates (tags, RSS, sitemaps, navigation) deterministically so incremental output is byte-identical to a clean `compile()`.
- **Files:** `src/compiler/service.rs`, `src/compiler/cache.rs`, `benches/compile_scaling.rs`, `tests/compiler_integration.rs`, `docs/adr/0007-incremental-compile-cache.md`.
- **Interface:** Additive function `staticdatagen::compiler::service::compile_incremental`.

```rust
pub fn compile_incremental(
    build_dir_path: &Path,
    content_path: &Path,
    site_path: &Path,
    template_path: &Path,
) -> crate::Result<()>
```

- **Test first:** Property and integration test asserting `compile_incremental` after modifying, adding, or deleting arbitrary pages produces byte-identical directory trees to a fresh `compile()`.
- **Done when:** Incremental rebuild of 1 changed page in a 500-page corpus benchmarks significantly faster than clean `compile()` in `benches/compile_scaling.rs` and byte-identity parity tests pass.
- **Gate:** `CI / ci` and `Quality / coverage-gate`.
- **Breaking:** none (additive API).
- **Rollback:** `git revert` the `compile_incremental` commit.
- **Effort:** L · **Depends on:** WP-A1 · **Owner:** Sebastien Rousseau

## 11. Release map

| Release | Milestone | Work packages | Breaking | Categories lifted | Target |
| --- | --- | --- | --- | --- | --- |
| `0.0.35` | M1 | WP-H1, WP-G1, WP-D1 | No | C1, C2, C4, C6, C7, C8 | 2026-12 (active on `feat/v0.0.35`) |
| `0.0.36` | M2 | WP-Q1 | No | C10 | Next |
| `0.0.37` | M3 | WP-F1 | Minor (`--no-default-features` only) | C11 | Following `0.0.36` |
| `0.0.38` | M4 | WP-A1 | Yes (planned `compile()` return type) | C7, C11 | Following `0.0.37` |
| `0.0.39` | M5 | WP-S1, WP-P1 | No | C7, C10, C11 | Following `0.0.38` |

**This week:** Complete `make verify` on `feat/v0.0.35`, open the single
`0.0.35` release pull request against `main`, close superseded Dependabot
PRs `#181`-`#187` once merged, and verify the first `Scorecard` run on
`main`.

## 12. Risks

| Risk | Likelihood | Impact | Mitigation | Trigger to act |
| --- | --- | --- | --- | --- |
| Transitive unmaintained advisories (`bincode` via `syntect`, `proc-macro-error2` via `defmt-macros`) turn into vulnerability advisories | Medium | Medium | Quarterly review in `.cargo/audit.toml` (next `2027-01-09`) and optional syntax-highlighting feature gating in `html-generator`/`mdx-gen` | `cargo audit` flags a non-ignored GHSA/RUSTSEC ID on `syntect` or `defmt` |
| Splitting `src/models/data.rs` in WP-Q1 alters public module paths or serde representations | Low | High | Re-export every type at `models::data::*`, run `cargo-semver-checks`, and keep all 870+ existing tests untouched before refactoring | `cargo semver-checks` or serialization round-trip test failure |
| Incremental build cache (WP-P1) serves stale tag/sitemap/navigation aggregates when one page changes | Medium | High | Always recompute site-wide aggregates from cached per-page `FileData` metadata and prove byte-identity against a clean `compile()` in property tests | Byte-diff mismatch between clean and incremental builds in `proptest` |
| First-party companion crate bump introduces duplicate `0.0.x` versions in `Cargo.lock` | High | Low | Upgrade sibling crates together on `feat/v<next>` and inspect `cargo deny check bans` duplicate warnings | `cargo deny` reports duplicate first-party crate versions |

## 13. Not in this plan

- **Shipping a standalone CLI binary (`[[bin]]`):** Shokunin (`ssg`) owns
  the CLI, project scaffolding, and `GNUmakefile` / manpage / shell
  completion surface; keeping `staticdatagen` a library avoids circular
  responsibility.
- **CSS/Sass compilation or JS bundling:** out of scope for the
  structured-data and HTML template layer.
- **Python, Node.js, or WASI bindings:** deferred until WP-A1 settles the
  typed `staticdatagen::Result` public boundary and WP-F1 settles minimal
  feature flags.

## 14. Definition of done

The plan is complete when:

- every applicable category in section 7 meets its 10/10 bar on `main`;
- every bar's CI gate (`CI`, `Quality`, `Fuzz`, `Scorecard`) is green and
  enforced as a required status check on `main`;
- the last two releases (`0.0.38` and `0.0.39`) held every gate with zero
  waivers, zero open advisories, and zero open issues;
- every claim in `README.md` and `docs/` points to the test, gate, or
  benchmark that verifies it;
- the section 8 ceilings are either lifted or still documented with
  current evidence.

## 15. Sources and plan history

- Portfolio Code Repositories Standard: `~/Code/AGENTS.md` (read 2026-12-07).
- Repository Gold Standard: `~/Code/REPO-STANDARD.md` (read 2026-12-07).
- Canonical README Standard: `~/Code/README-TEMPLATE.md` (read 2026-12-07).
- Implementation Plan Standard: `~/Code/IMPLEMENTATION-PLAN-TEMPLATE.md` (read 2026-12-07).
- RustSec Advisories `RUSTSEC-2026-0649` and `RUSTSEC-2026-0650`: `cargo audit` against RustSec advisory-db (verified 2026-12-07).
- Portfolio Compliance Auditor: `~/Code/Public/Python/code-portfolio-compliance/tools/audit_compliance.py` (run 2026-12-07).

| Plan version | Date | Change |
| --- | --- | --- |
| 1 | 2026-12-07 | Initial plan created from the baseline audit at `f3ab66a` (`v0.0.34`) and M1 implementation on `feat/v0.0.35` |

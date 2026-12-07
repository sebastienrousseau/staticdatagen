<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Developing staticdatagen

The single entry point for working on this repository. User-facing
documentation lives in [`README.md`](README.md) and [`docs/`](docs/);
engineering policies live in [`docs/POLICIES.md`](docs/POLICIES.md);
contribution etiquette lives in [`CONTRIBUTING.md`](CONTRIBUTING.md);
and agent invariants live in [`AGENTS.md`](AGENTS.md). This file covers
the local toolchain, task map, and reproducing every CI gate.

## Toolchain

| What | Version | Why |
| :--- | :--- | :--- |
| Rust stable | `rust-version` (`1.89.0`) or later | MSRV, enforced by Cargo and CI |
| Rust nightly | recent nightly | Miri, coverage (`cargo-llvm-cov`), and `cargo-fuzz` |
| `cargo-deny`, `cargo-vet`, `cargo-audit` | `cargo-vet` **0.10.2+** | Supply-chain gates (`trusted-publisher` entries require `cargo-vet >= 0.10.2`) |
| `rust-code-analysis-cli` | `0.0.25` | Per-function complexity ceiling gate (`scripts/complexity-gate.py`) |
| `cargo-llvm-cov` | latest | 98% line coverage gate |
| `uv` (`uvx`) and `npx` | any | `reuse`, `codespell`, and `markdownlint-cli2` for documentation lint |
| `vhs` (optional) | latest | Re-rendering `.github/demo.gif` from `.github/demo.tape` via `make demo` |

```bash
git clone https://github.com/sebastienrousseau/staticdatagen
cd staticdatagen
make verify     # runs every local CI check
```

## Task map

| Task | Command |
| :--- | :--- |
| Fast inner loop (`check + clippy + test`) | `make` |
| Full local CI verification gate | `make verify` |
| Full test suite (unit, integration, doctests) | `make test` |
| Clippy / rustfmt | `make clippy` / `make fmt` |
| Docs lint (markdownlint, codespell, REUSE 3.3) | `make lint` |
| README template compliance | `make readme` |
| Markdown link and anchor check | `make links` |
| Complexity ceiling ratchet | `make complexity` |
| Dependency baseline and inventory check | `make deps` |
| Feature combination check | `make features` |
| Fuzz seed & regression replay (stable Rust) | `make fuzz-replay` |
| Rustdoc with `-D warnings` | `make doc` |
| 98% line coverage gate (nightly) | `make coverage` |
| Miri undefined-behaviour suite (nightly) | `make miri` |
| Runnable examples | `make examples` |
| Criterion benchmark smoke check | `make bench-smoke` |
| Version-bearing files check | `make versions` |
| Supply chain (`deny` / `vet` / `audit`) | `make deny` / `make vet` / `make audit` |
| Re-render README terminal demo GIF | `make demo` |

## Reproducing the CI gates

CI spans four workflows:

- [`ci.yml`](.github/workflows/ci.yml): cross-platform tests (Linux,
  macOS, Windows), MSRV (`1.89.0`), nightly, RustSec advisory checks,
  CodeQL, Miri, `cargo-semver-checks`, and API docs deployment.
- [`quality.yml`](.github/workflows/quality.yml): 98% line coverage,
  `1.89.0`/stable/beta toolchain matrix, fuzz corpus replay, docs lint,
  README template check, intra-doc link-check, devcontainer validation,
  blocking `cargo deny`, `cargo vet` ratchet, dependency and complexity
  baselines, version consistency, feature powerset, examples, doctests,
  and benchmark smoke tests.
- [`fuzz.yml`](.github/workflows/fuzz.yml): coverage-guided fuzzing on
  pull requests via ClusterFuzzLite (`.clusterfuzzlite/`).
- [`scorecard.yml`](.github/workflows/scorecard.yml): OpenSSF Scorecard
  analysis and SARIF publishing.

| CI job | Local reproduction | Notes |
| :--- | :--- | :--- |
| `ci` (`fmt`, `clippy`, `test`) | `make fmt && make clippy && make test` | |
| `coverage-gate` | `make coverage` | Nightly; 98% lines, no exclusions |
| `miri` | `make miri` | Nightly; six non-I/O and macro module filters |
| `fuzz-replay` | `make fuzz-replay` | Builds `fuzz/` on stable and replays `fuzz/corpus/*` and `fuzz/regressions/*` |
| `docs-lint` | `make lint && make readme && make links` | British spellings are house style (`.codespellrc`) |
| `cargo-vet` | `make deny && make vet && make deps` | Exemption count must not exceed `supply-chain/exemptions-baseline.txt` |
| `complexity` | `make complexity` | Ratchets against `scripts/complexity-baseline.json` |
| `release-hygiene` | `make versions && make features && make examples && make bench-smoke && make doc` | |
| `audit` | `make audit` | Reads `.cargo/audit.toml` |

## Coverage: the threshold and why

The gate is **98% lines**, measured with
`cargo llvm-cov --all-features --locked --fail-under-lines 98`, with **no
exclusions**. The crate is a library with no binary entry point and no
target-gated glue, so every module is reachable from tests.

What remains uncovered is defensive: error arms for conditions already
excluded by callers and OS filesystem fault paths.

## Test layout

- `src/**` `#[cfg(test)]`: unit and `proptest` suites next to the code.
- `tests/`: end-to-end integration, HTML escaping, metadata output, and
  small-stack autolink regression suites.
- `examples/`: 25 runnable examples exercised in CI (`make examples`).
- `benches/`: three Criterion suites (`criterion_benchmark`,
  `compile_scaling`, `performance_stress_test`), smoke-tested in CI.
- `fuzz/`: three libFuzzer targets (`fuzz_markdown`, `fuzz_html`,
  `fuzz_path`). `fuzz/corpus/<target>` holds committed seeds and
  `fuzz/regressions/<target>` holds fixed-bug inputs; both replay on
  every push via `scripts/fuzz-replay.sh` and feed ClusterFuzzLite via
  `.clusterfuzzlite/build.sh`.

## Release model

Versions increment strictly by `+0.0.1` on `feat/v<next-version>`. Before
tagging, run `make verify` (which includes `make versions` across
`Cargo.toml`, `Cargo.lock`, `CITATION.cff`, `CHANGELOG.md`, and every
install snippet) and prepare `docs/releases/vX.Y.Z.md` with the
`## Highlights ⭐️` bullets.

Tags are signed and annotated (`git tag -s vX.Y.Z -m "staticdatagen vX.Y.Z"`),
using the key in [`KEYS.asc`](KEYS.asc), and GitHub Release titles use
`staticdatagen X.Y.Z` (without a leading `v`). [`release.yml`](.github/workflows/release.yml)
also supports a `workflow_dispatch` `dry-run` mode to validate target
archives before tagging.

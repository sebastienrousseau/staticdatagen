<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Dependencies

`staticdatagen` keeps third-party dependencies to the strict minimum
(portfolio `AGENTS.md` section 11). Every dependency is code we ship
without having written it; each must earn its place, and the committed
baseline may only shrink.

`scripts/dependency-gate.py` enforces this in `make verify` and CI. It
counts four kinds against `scripts/dependency-baseline.json`:

| Kind | Counted from |
| :--- | :--- |
| Crates | Registry and git packages in `Cargo.lock` and `fuzz/Cargo.lock` |
| Actions | `uses:` references in `.github/` |
| Container images | `FROM` lines in Dockerfiles and `.devcontainer/devcontainer.json` |
| Tools | `install-action` `tool:`, `cargo install`, `npx`, `uvx`, and `.pre-commit-config.yaml` repos |

The gate fails on any item absent from `scripts/dependency-baseline.json`
and on any direct crate below that lacks a row in this inventory.
Removing a dependency always passes; run
`python3 scripts/dependency-gate.py --update` to ratchet the baseline
down.

## Adding a dependency

No new dependency of any kind lands without the maintainer's explicit
approval of that named dependency after reviewing what it does, why an
in-house implementation is worse, how many lockfile entries it adds, who
publishes it, and its advisory history. Record approved additions in the
table below before recording a new baseline.

## Approved additions

| Dependency | Kind | Approved | Why |
| :--- | :--- | :--- | :--- |
| `google/clusterfuzzlite/actions/build_fuzzers` & `run_fuzzers` | action (`.github/workflows/fuzz.yml`) | 2026-12-07 | Pre-approved portfolio fuzzing standard (`AGENTS.md` §6.1) for continuous PR coverage-guided fuzzing |
| `gcr.io/oss-fuzz-base/base-builder-rust` | container image (`.clusterfuzzlite/Dockerfile`) | 2026-12-07 | Pre-approved ClusterFuzzLite Rust builder image (`AGENTS.md` §6.1), pinned by SHA-256 digest |
| `ossf/scorecard-action`, `actions/upload-artifact`, `actions/download-artifact`, `github/codeql-action/upload-sarif` | actions (`.github/workflows/scorecard.yml`) | 2026-12-07 | Explicitly approved by maintainer to publish OpenSSF Scorecard results via OIDC (`scorecard.dev` only accepts attestations from `ossf/scorecard-action`) |
| `rust-code-analysis-cli` 0.0.25 | tool (CI `quality.yml`) | 2026-12-07 | Explicitly approved by maintainer to measure per-function McCabe, Cognitive, Halstead, and SLOC ceilings uniformly with `oxml`, `rlg`, and `metadata-gen` |

## Direct crates

First-party companion crates share the maintainer's zero-`unsafe` and
trusted-publishing posture (`supply-chain/audits.toml`). "Shrink" flags
third-party candidates for future in-house replacement, ordered
worst-first.

| Crate | Scope | Why | Shrink |
| :--- | :--- | :--- | :--- |
| `anyhow` | runtime | Public return type of `compile()` (`anyhow::Result<()>`) | Candidate on a planned breaking release: promote `staticdatagen::Result` (#73) |
| `comrak` | runtime | CommonMark / GFM parsing in `utilities::directory::create_comrak_options` and plaintext conversion (`default-features = false`) | |
| `criterion` | dev | Benchmark harnesses (`criterion_benchmark`, `compile_scaling`, `performance_stress_test`) | |
| `euxis-commons` | runtime (first-party) | Path containment boundary (`commons::path::safe_join`, zero transitive deps) | |
| `html-generator` | runtime (first-party) | Markdown-to-accessible-HTML rendering pipeline | |
| `http-handle` | runtime, optional (`server`, first-party) | Optional local preview HTTP server (`staticdatagen::Server`), off by default | |
| `idna` | runtime | RFC 5891 IDNA punycode normalization and domain validation in `generators::cname` | |
| `langweave` | runtime, optional (`i18n`, first-party) | Translation lookup engine behind `locales` (`i18n` feature) | |
| `libfuzzer-sys` | fuzz (`fuzz/Cargo.toml`) | Pre-approved libFuzzer harness (`AGENTS.md` §6.1) for `fuzz_markdown`, `fuzz_html`, and `fuzz_path` | |
| `log` | runtime | Structured build progress and diagnostic facade | |
| `metadata-gen` | runtime (first-party) | YAML, TOML, and JSON front-matter extraction and SEO `<meta>` tag generation | |
| `oxml` | runtime (first-party) | Zero-`unsafe`, zero-dependency XML emitter/parser for RSS and sitemaps | |
| `proptest` | dev | Property-based invariants for path sanitization, date parsing, and news sitemaps | |
| `rayon` | runtime | Data-parallel page compilation for sites above the 24-page threshold | |
| `regex` | runtime & fuzz | Content preprocessing and HTML post-processing patterns | Candidate: hand-written single-pass byte scanners where patterns are fixed |
| `rss-gen` | runtime (first-party) | RSS 2.0 feed validation and serialization | |
| `serde` | runtime | Derive-based serialization/deserialization for models and manifests | |
| `serde_json` | runtime | Web app manifest (`manifest.json`) and JSON-LD structured-data serialization (`>= 1.0.157`) | |
| `sitemap-gen` | runtime (first-party) | XML sitemap construction | |
| `staticweaver` | runtime (first-party) | Layout template rendering engine | |
| `tempfile` | dev | Isolated temporary site directories in unit, integration, and benchmark suites | |
| `thiserror` | runtime | `std::error::Error` and `Display` derives on `Error`, `DataError`, and generator error enums | Candidate: manual `Display` + `Error` impls (~80 lines, drops proc-macro) |
| `time` | runtime | RFC 2822 and ISO 8601 / RFC 3339 date parsing and formatting | |
| `url` | runtime | Canonical permalink, sitemap, manifest, and `security.txt` URL validation | |
| `uuid` | runtime | Random v4 identifier generation (`generate_unique_string`) | Candidate: 16 OS-random bytes formatted as RFC 4122 v4 |
| `walkdir` | runtime | Deterministic recursive directory traversal (`WalkDir::sort_by_file_name`, ADR-0002) | Candidate: ~50-line recursive `fs::read_dir` + sort |

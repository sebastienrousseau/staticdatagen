<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# `staticdatagen` architecture

How the crate is structured, for contributors. User-facing usage lives in
[`README.md`](../README.md) and engineering policies live in
[`docs/POLICIES.md`](POLICIES.md); this document explains the pipeline,
module boundaries, and invariants.

## Layout

```text
staticdatagen/
├── src/
│   ├── lib.rs          # public surface, re-exports, typed Error builders
│   ├── compiler/       # site orchestration: read content, render, write site
│   ├── generators/     # artefact writers: cname, humans, manifest, news_sitemap, tags
│   ├── models/         # data contracts: FileData, PageData, SecurityData, validation
│   ├── modules/        # transforms: navigation, plaintext, postprocessor, preprocessor, robots, security, json
│   ├── locales/        # i18n translation lookups (langweave)
│   ├── macros/         # declarative directory, metadata, logging, and shell helpers
│   └── utilities/      # backup, dates, directory, element, file, security, uuid, write
├── tests/              # end-to-end compiler, escaping, metadata, and stack suites
├── examples/           # 25 runnable examples built and executed in CI
├── benches/            # Criterion suites: throughput, compile_scaling, stress
├── fuzz/               # libFuzzer targets, seed corpus, regression inputs
├── .clusterfuzzlite/   # ClusterFuzzLite container and build recipe
├── docs/               # architecture, policies, dependencies, comparison, benchmarks, migration, ADRs, plan
├── scripts/            # version, README, link, feature, complexity, dependency, and fuzz gates
└── supply-chain/       # cargo-vet audits, config, imports.lock, exemptions baseline
```

## The pipeline

`compiler::service::compile` turns a content directory and template
directory into a finished static site in one call:

```mermaid
flowchart TD
    Content["content/"] --> Add["utilities::file::add (sorted directory walk)"]
    Add --> ProcessFile["compiler::service::process_file (metadata-gen, html-generator, staticweaver)"]
    ProcessFile --> FileData["models::data::FileData"]
    FileData --> TagAggregation["compiler::service::generate_tags_html (tag index and archives)"]
    FileData --> AuxFiles["Auxiliary generators (sitemap, RSS, CNAME, manifest, humans, robots, security)"]
    TagAggregation --> Write["utilities::write::write_files_to_build_directory (safe_join containment)"]
    AuxFiles --> Write
    Write --> Site["site/ (atomic output directory)"]
```

1. **Walk the content directory** with `WalkDir::sort_by_file_name` so
   entry order never depends on the host filesystem
   ([ADR-0002](adr/0002-sorted-directory-walk.md)).
2. **Extract front matter and body** through `metadata-gen` (YAML via
   `noyalib`, TOML, and JSON).
3. **Preprocess** Markdown class annotations and image attributes.
4. **Render** Markdown to accessible HTML through `html-generator` and
   apply layouts with `staticweaver` (parallelised across cores with
   `rayon` once the page count reaches the 24-page threshold).
5. **Post-process** generated HTML markup.
6. **Emit site artefacts**: `sitemap.xml` (`sitemap-gen`),
   `news_sitemap.xml`, `rss.xml` (`rss-gen`), `manifest.json`,
   `humans.txt`, `robots.txt`, `security.txt`, `CNAME`, tag pages, and
   plain-text/JSON views.
7. **Write atomically under the trusted root**, checking every untrusted
   relative path with `euxis-commons::path::safe_join`.

## Companion crates

`staticdatagen` composes focused first-party Rust crates
([ADR-0004](adr/0004-family-crates-over-monolith.md)):

| Crate | Role in pipeline |
| :--- | :--- |
| `metadata-gen` | YAML, TOML, and JSON front-matter extraction and `<meta>` tag generation |
| `html-generator` | Markdown to accessible, SEO-ready HTML |
| `staticweaver` | HTML template rendering engine |
| `rss-gen` | RSS 2.0 feed construction and validation |
| `sitemap-gen` | XML sitemap generation |
| `oxml` | Zero-`unsafe` XML serialization and parsing |
| `langweave` | Optional translation lookup engine (`i18n` feature) |
| `http-handle` | Optional preview HTTP server (`server` feature) |
| `euxis-commons` | Shared path-containment primitive (`commons::path::safe_join`) |

See [`docs/DEPENDENCIES.md`](DEPENDENCIES.md) for the complete dependency
inventory and baseline policy.

## Determinism

Two builds of identical inputs produce byte-identical output on any OS
and filesystem, and across sequential (< 24 pages) and parallel (>= 24
pages) execution. Downstream golden-file suites and reproducible site
deployments rely on this invariant.

## Path safety

Every path constructed from content filenames, front matter, or caller
records is validated against its trusted root
([ADR-0003](adr/0003-path-sanitisation-boundary.md)):

| Boundary | Trusted root | Untrusted input | On violation |
| :--- | :--- | :--- | :--- |
| `utilities::write::write_files_to_build_directory` | build directory | `FileData::name` | `Err`, nothing written |
| `utilities::directory::move_output_directory_to` | `public_dir` | `site_name` | `Err`, nothing removed or moved |
| `modules::navigation` | build directory | page name | entry omitted from menu |
| `models::data::validation::join_under` | caller's root | relative path | `DataError::SecurityValidation` |
| `utilities::security::sanitize_path` | relative path check | whole path | `Err` |

## Verification layers

- **Unit & property tests**: `src/**` `#[cfg(test)]` and
  `proptest-regressions/`.
- **Integration tests**: `tests/` exercising full site builds, HTML
  attribute escaping, metadata output, and small-stack autolink parsing.
- **Fuzzing**: `fuzz/` targets run under ClusterFuzzLite on pull requests
  and replay committed seeds/regressions on every push.
- **Coverage**: 98% line threshold enforced by `cargo-llvm-cov` with no
  file exclusions.

## Further reading

- [`docs/adr/README.md`](adr/README.md) for architectural decision records.
- [`docs/POLICIES.md`](POLICIES.md) for MSRV, SemVer, and output stability.
- [`DEVELOPMENT.md`](../DEVELOPMENT.md) for reproducing every CI gate.

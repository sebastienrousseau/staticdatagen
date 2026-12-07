<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

<p align="center">
  <img src="https://cloudcdn.pro/staticdatagen/v1/logos/staticdatagen.svg" alt="staticdatagen logo" width="128" />
</p>

<h1 align="center">staticdatagen</h1>

<p align="center">
  The pure-Rust structured-data and site-compilation library for static websites: HTML, RSS, XML and News sitemaps, Open Graph, Twitter Cards, JSON-LD, and PWA manifests from one content tree, with zero <code>unsafe</code> code.
</p>

<p align="center">
  <a href="https://github.com/sebastienrousseau/staticdatagen/actions"><img src="https://img.shields.io/github/actions/workflow/status/sebastienrousseau/staticdatagen/ci.yml?style=for-the-badge&logo=github" alt="Build" height="28" /></a>
  <a href="https://crates.io/crates/staticdatagen"><img src="https://img.shields.io/crates/v/staticdatagen.svg?style=for-the-badge&color=fc8d62&logo=rust" alt="Registry" height="28" /></a>
  <a href="https://docs.rs/staticdatagen"><img src="https://img.shields.io/badge/docs.rs-staticdatagen-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/sebastienrousseau/staticdatagen"><img src="https://img.shields.io/ossf-scorecard/github.com/sebastienrousseau/staticdatagen?style=for-the-badge&label=OpenSSF%20Scorecard&logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="LICENSE-APACHE"><img src="https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue.svg?style=for-the-badge" alt="License: Apache-2.0 OR MIT" height="28" /></a>
  <a href="https://github.com/sebastienrousseau/staticdatagen/blob/main/docs/POLICIES.md"><img src="https://img.shields.io/badge/rust-1.89.0%2B-93450a.svg?style=for-the-badge&logo=rust" alt="Rust 1.89.0 or later" height="28" /></a>
  <a href="https://www.bestpractices.dev/projects/14539"><img src="https://img.shields.io/cii/level/14539?style=for-the-badge&label=OpenSSF%20Best%20Practices&logo=openssf" alt="OpenSSF Best Practices" height="28" /></a>
  <a href="https://codecov.io/gh/sebastienrousseau/staticdatagen"><img src="https://img.shields.io/codecov/c/github/sebastienrousseau/staticdatagen?style=for-the-badge&logo=codecov" alt="Coverage" height="28" /></a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sebastienrousseau/staticdatagen/main/.github/demo.gif" alt="staticdatagen terminal demo compiling Markdown content and templates into a full static site with manifest, security.txt, CNAME, humans.txt, RSS, and sitemaps" width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install): Cargo dependency, feature flags, source checkout
- [Requirements](#requirements): minimum toolchain policy, platforms
- [Quick Start](#quick-start): compile a site in ten lines

**The staticdatagen ecosystem**

- [The staticdatagen ecosystem](#the-staticdatagen-ecosystem): `staticdatagen` and its companion crates

**Library reference**

- [Capabilities at a glance](#capabilities-at-a-glance): the current surface by theme
- [Ecosystem comparison](#ecosystem-comparison): short matrix; full table at [`docs/COMPARISON.md`](docs/COMPARISON.md)
- [Benchmarks](#benchmarks): headline numbers; full table at [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md)
- [Features](#features): module-level capability list and Cargo feature flags
- [Configuration](#configuration): core options, front-matter keys, and API usage
- [Examples](#examples): 25 runnable examples

**Operational**

- [When not to use staticdatagen](#when-not-to-use-staticdatagen): limitations
- [Development](#development): `make` targets, fuzzing, CI gates
- [Security](#security): safety invariants, containment, and supply chain
- [Documentation](#documentation): all reference docs
- [Stability guarantees](#stability-guarantees): SemVer axis, output stability, minimum toolchain discipline
- [License](#license)

---

## Install

### As a Rust library

```toml
[dependencies]
staticdatagen = "0.0.35"
```

Or from the command line:

```bash
cargo add staticdatagen
```

With the optional preview server (`staticdatagen::Server`, backed by
`http-handle`):

```toml
[dependencies]
staticdatagen = { version = "0.0.35", features = ["server"] }
```

From source:

```bash
git clone https://github.com/sebastienrousseau/staticdatagen.git
cd staticdatagen
make
```

---

## Requirements

- **Minimum toolchain policy:** Rust **1.89.0 or later**, declared via
  `rust-version` in `Cargo.toml` and verified on every push in CI. Raising
  the floor happens only in a release with its reason recorded in
  [`CHANGELOG.md`](CHANGELOG.md) and [`docs/POLICIES.md`](docs/POLICIES.md).
  No claim is made about Linux distribution LTS compilers without an
  explicit distribution mapping table.
- **Platforms:** tested on Linux (`x86_64-unknown-linux-gnu`,
  `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-gnu`), macOS
  (`aarch64-apple-darwin`, `x86_64-apple-darwin`), and Windows
  (`x86_64-pc-windows-msvc`).
- **Runtime prerequisites:** none. Default builds are pure Rust with zero
  C/FFI links and perform local filesystem I/O only.

| Crate | Minimum toolchain (MSRV) | Edition | CI verification |
| :--- | :--- | :--- | :--- |
| `staticdatagen` | **1.89.0** | 2021 | Dedicated `1.89.0`, `stable`, `beta`, and `nightly` jobs across Linux, macOS, and Windows |

---

## Quick Start

```rust,no_run
use staticdatagen::compile;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    // Inputs:
    //   - `content/`   Markdown files with YAML, TOML, or JSON front matter
    //   - `templates/` HTML layout templates (e.g. `page.html`)
    // Outputs (atomically moved from scratch `build/` to `public/`):
    //   - `public/index.html`, `public/<page>/index.html`, `public/sitemap.xml`,
    //     `public/news_sitemap.xml`, `public/rss.xml`, `public/manifest.json`,
    //     `public/robots.txt`, `public/humans.txt`, `public/security.txt`, `public/CNAME`
    compile(
        Path::new("build"),
        Path::new("content"),
        Path::new("public"),
        Path::new("templates"),
    )?;
    Ok(())
}
```

Pre-flight checklist for `content/`:

- Each `.md` file carries YAML (`---`), TOML (`+++`), or JSON (`{...}`)
  front matter.
- Front matter sets at least `title`, `description`, and `permalink`.
- Optional keys include `layout` (defaults to `"page"`), `author`,
  `changefreq`, `last_modified`, `tags`, `cname`, `og:image`, and
  `twitter:image`.
- Subdirectories are walked recursively in deterministic sorted order;
  locale trees (`content/fr/`, `content/_posts/de/`) preserve their URL
  prefix.

---

## The staticdatagen ecosystem

`staticdatagen` is the orchestration and structured-data crate in a
modular family of pure-Rust static-web libraries
([ADR-0004](docs/adr/0004-family-crates-over-monolith.md)):

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| `staticdatagen` | Site compiler and structured-data generators | Turn Markdown + templates into HTML, feeds, sitemaps, manifests, and policy files |
| `metadata-gen` | YAML, TOML, and JSON front-matter parser and `<meta>` builder | Single-pass metadata extraction, Open Graph, and Twitter Cards |
| `html-generator` | Markdown-to-HTML renderer | Accessible, SEO-ready HTML body rendering |
| `staticweaver` | Template rendering engine | Applying `page.html` and custom layouts |
| `rss-gen` | RSS 2.0 feed builder and validator | Standards-compliant syndication feeds |
| `sitemap-gen` | XML sitemap builder | Search-engine URL indexing |
| `oxml` | Zero-`unsafe`, zero-dependency XML toolkit | Underlying XML serialization and parsing |
| `langweave` | Multilingual translation lookup engine | Optional `i18n` locale helper (`locales` module) |
| `http-handle` | Lightweight static HTTP preview server | Optional local preview server (`server` feature) |
| `euxis-commons` | Shared security and path containment primitives | Trusted-root path joining (`commons::path::safe_join`) |

Downstream CLI consumers such as
[Shokunin (`ssg`)](https://crates.io/crates/ssg) layer a command-line UX
on top of `staticdatagen`.

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Site compilation | End-to-end `compile()` from Markdown + layouts to atomic output directory | Stable |
| Parallel execution | Automatic `rayon` cross-core compilation at >= 24 pages, sequential below 24 | Stable |
| Deterministic output | Sorted directory walks (`WalkDir::sort_by_file_name`) and total ordering ([ADR-0002](docs/adr/0002-sorted-directory-walk.md)) | Stable |
| Feeds & sitemaps | `rss.xml`, `sitemap.xml`, and Google News `news_sitemap.xml` | Stable |
| Web & policy files | `manifest.json` (PWA), `robots.txt`, `humans.txt`, `security.txt`, and `CNAME` (IDNA) | Stable |
| Taxonomies & views | Tag aggregation (`tags/index.html`), navigation menus, plain-text and JSON views | Stable |
| Memory & path safety | `#![forbid(unsafe_code)]`, no non-test `unwrap`/`expect`, `safe_join` containment | Enforced in CI |
| Internationalisation | Recursive locale trees plus optional `langweave`-backed `locales` module (`i18n`) | Stable |

---

## Ecosystem comparison

`staticdatagen` targets developers embedding static-site and
structured-data compilation inside a Rust program, rather than end users
looking for a standalone CLI application.

| Project | Interface | Structured-data emitters | `#![forbid(unsafe_code)]` |
| :--- | :---: | :---: | :---: |
| **staticdatagen** | Rust library | HTML, RSS, XML/News sitemaps, PWA manifest, `robots`/`humans`/`security.txt`, `CNAME`, tags | Yes |
| **Shokunin (`ssg`)** | CLI + library | Built on `staticdatagen` | Yes |
| **Zola** | CLI binary | HTML, Sass, Atom/RSS, sitemap, search index | No (C/FFI deps) |
| **Cobalt** | CLI + library | HTML, Liquid, RSS, sitemap | Partial |

See [`docs/COMPARISON.md`](docs/COMPARISON.md) for the evidence and complete matrix.

---

## Benchmarks

`benches/compile_scaling.rs` times `compile()` over synthetic Markdown
corpora with realistic YAML front matter and asserts `result.is_ok()` on
every iteration so failed builds cannot skew timings. Corpus file creation
is excluded via Criterion's `iter_batched`.

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| 12 pages (sequential, `< 24` threshold) | 16.1 ms | Apple Silicon laptop, load avg ~6 (`cargo bench --bench compile_scaling`) |
| 50 pages (parallel, `rayon`) | 57.4 ms | Apple Silicon laptop, load avg ~6 (`cargo bench --bench compile_scaling`) |
| 200 pages (parallel, `rayon`) | 241.9 ms | Apple Silicon laptop, load avg ~6 (`cargo bench --bench compile_scaling`) |
| 500 pages (parallel, `rayon`) | 811.5 ms | Apple Silicon laptop, load avg ~6 (`cargo bench --bench compile_scaling`) |

See [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) for methodology and full results.

---

## Features

### Public modules

| Module | Purpose |
| :--- | :--- |
| `compiler` | Orchestrator (`compiler::service::compile`): directory walk, front matter, rendering, and atomic output |
| `generators` | Independently callable artefact emitters: `cname`, `humans`, `manifest`, `news_sitemap`, `tags` |
| `models` | Data contracts and validators: `FileData`, `PageData`, `CnameData`, `ManifestData`, `SecurityData` |
| `modules` | Cross-cutting passes: `navigation`, `plaintext`, `postprocessor`, `preprocessor`, `robots`, `security`, `json` |
| `utilities` | Helpers: `backup`, `dates`, `directory`, `element`, `file`, `security` (path containment), `uuid`, `write` |
| `locales` | Translation lookups via `langweave` (enabled by the `i18n` feature) |
| `macros` | Declarative helpers: `macro_create_directories!`, `macro_cleanup_directories!`, `macro_metadata_option!`, `macro_log_info!` |

### Cargo feature flags

Every feature combination is dual-licensed under `Apache-2.0 OR MIT` and
checked in CI by `scripts/check-features.sh`.

| Feature | Default | Pulls in | Behaviour |
| :--- | :---: | :--- | :--- |
| `rss` | Yes | none | RSS feed emission flag (currently always compiled in; per-feature gating tracked for a future breaking release) |
| `sitemap` | Yes | none | Sitemap and News sitemap flag (currently always compiled in) |
| `i18n` | Yes | `langweave` | Enables the `locales` translation module |
| `server` | No | `http-handle` | Re-exports `staticdatagen::Server` for local preview hosting |
| `full` | No | `rss`, `sitemap`, `i18n`, `server` | Enables every optional feature including the preview server |
| `minimal` | No | none | Reserved minimal profile flag |
| `async` | No | none | Reserved async profile flag |
| `serde` | No | none | Reserved flag (`serde` derives are always available) |

---

## Configuration

`compile(build_dir, content_dir, site_dir, template_dir)` is driven by
four directory paths and per-page front matter:

| Front-matter key | Type | Purpose |
| :--- | :--- | :--- |
| `title` | string | Page `<title>`, Open Graph, Twitter Card, and RSS item title |
| `description` | string | Meta description, RSS item summary, and JSON-LD description |
| `permalink` | URL | Canonical URL used across `<link rel="canonical">`, sitemap, RSS, and `robots.txt` |
| `layout` | string | Template stem under `templates/` (without `.html`; defaults to `"page"`) |
| `author` | string | RSS `<author>`, `humans.txt`, and JSON-LD `author` |
| `changefreq` | string | Sitemap `<changefreq>` hint |
| `last_modified` | RFC 3339 / RFC 2822 | Sitemap `<lastmod>` and News sitemap timestamp |
| `tags` | comma-separated | Aggregated into `tags/index.html` with HTML-escaped attributes |
| `og:image`, `twitter:image` | URL | Social preview card images |
| `cname` | hostname | Validated (RFC 5891 IDNA) and emitted to `CNAME` |
| `news_genres`, `news_keywords`, `news_publication_date` | strings | Google News sitemap metadata |

<details>
<summary><b>Error handling and downcasting</b></summary>

`compile()` currently returns `anyhow::Result<()>`; downcast to inspect
typed [`staticdatagen::Error`](https://docs.rs/staticdatagen/latest/staticdatagen/enum.Error.html)
variants:

```rust,no_run
use staticdatagen::{compile, Error};
use std::path::Path;

fn main() {
    let result = compile(
        Path::new("build"),
        Path::new("content"),
        Path::new("public"),
        Path::new("templates"),
    );

    match result {
        Ok(()) => println!("Site built."),
        Err(e) => match e.downcast_ref::<Error>() {
            Some(Error::Io { context, .. }) => eprintln!("I/O failed: {context}"),
            Some(Error::Template(msg)) => eprintln!("Template error: {msg}"),
            Some(Error::ContentProcessing { message, .. }) => {
                eprintln!("Content error: {message}");
            }
            Some(Error::Config(msg)) => eprintln!("Config error: {msg}"),
            Some(Error::Other(msg)) => eprintln!("Error: {msg}"),
            None => eprintln!("Wrapped error: {e:#}"),
        },
    }
}
```

</details>

<details>
<summary><b>Constructing typed errors, UUIDs, and reading <code>VERSION</code></b></summary>

```rust
use staticdatagen::{generate_unique_string, Error, ErrorSeverity, VERSION};

let err = Error::content_processing_builder()
    .message("Invalid front matter")
    .context("expected key `title`")
    .severity(ErrorSeverity::Error)
    .build();
assert!(matches!(err, Error::ContentProcessing { .. }));

let id_a = generate_unique_string();
let id_b = generate_unique_string();
assert_eq!(id_a.len(), 36);
assert_ne!(id_a, id_b);
assert!(!VERSION.is_empty());
```

</details>

<details>
<summary><b>Serving a built site (<code>server</code> feature)</b></summary>

```rust,ignore
use staticdatagen::Server;
use std::path::Path;

let _server = Server::new("127.0.0.1:3000", Path::new("public"));
```

</details>

---

## Examples

25 runnable examples live under [`examples/`](examples/) and are built and
executed on every push in CI (`make examples`):

| Surface | Example | Command |
| :--- | :--- | :--- |
| End-to-end | `service_example.rs` | `cargo run --example service_example` |
| End-to-end | `compiler_example.rs` | `cargo run --example compiler_example` |
| End-to-end | `static_site_example.rs` | `cargo run --example static_site_example` |
| End-to-end | `lib_example.rs` | `cargo run --example lib_example` |
| Generator | `cname_example.rs` | `cargo run --example cname_example` |
| Generator | `humans_example.rs` | `cargo run --example humans_example` |
| Generator | `manifest_example.rs` | `cargo run --example manifest_example` |
| Generator | `news_sitemap_example.rs` | `cargo run --example news_sitemap_example` |
| Generator | `tags_example.rs` | `cargo run --example tags_example` |
| Generator | `security_example.rs` | `cargo run --example security_example` |
| Generator | `robots_example.rs` | `cargo run --example robots_example` |
| Module | `navigation_example.rs` | `cargo run --example navigation_example` |
| Module | `plaintext_example.rs` | `cargo run --example plaintext_example` |
| Module | `postprocessor_example.rs` | `cargo run --example postprocessor_example` |
| Module | `preprocessor_example.rs` | `cargo run --example preprocessor_example` |
| Module | `json_example.rs` | `cargo run --example json_example` |
| Models | `data_example.rs` | `cargo run --example data_example` |
| Utilities | `backup_example.rs` | `cargo run --example backup_example` |
| Utilities | `directory_example.rs` | `cargo run --example directory_example` |
| Utilities | `element_example.rs` | `cargo run --example element_example` |
| Utilities | `file_example.rs` | `cargo run --example file_example` |
| Utilities | `uuid_example.rs` | `cargo run --example uuid_example` |
| Utilities | `write_example.rs` | `cargo run --example write_example` |
| i18n | `locales_de_example.rs` | `cargo run --example locales_de_example --features i18n` |
| i18n | `locales_fr_example.rs` | `cargo run --example locales_fr_example --features i18n` |

---

## When not to use staticdatagen

- **You want a standalone CLI static site generator with themes and Sass:**
  use [Shokunin (`ssg`)](https://crates.io/crates/ssg),
  [Zola](https://www.getzola.org/), [Cobalt](https://cobalt-org.github.io/),
  or [Hugo](https://gohugo.io/). `staticdatagen` is a Rust library crate
  and ships no CLI binary or CSS/JS bundler.
- **You need non-Rust language bindings today:** Python, Node.js, and
  WASI Component Model bindings are not published yet.
- **You need sub-page incremental caching:** `compile()` currently
  re-renders the full content directory on each invocation (parallelised
  across cores via `rayon` at >= 24 pages).

---

## Development

```bash
git clone https://github.com/sebastienrousseau/staticdatagen.git
cd staticdatagen
make verify     # single gate: fmt, clippy, test, doc, lint, readme, links, complexity, deps, versions, features, fuzz-replay, deny, vet, audit
make coverage   # 98% line coverage gate (nightly + cargo-llvm-cov)
make miri       # Miri undefined-behaviour checks (nightly)
make demo       # re-render .github/demo.gif from .github/demo.tape
```

CI enforces every local check across [`ci.yml`](.github/workflows/ci.yml),
[`quality.yml`](.github/workflows/quality.yml),
[`fuzz.yml`](.github/workflows/fuzz.yml), and
[`scorecard.yml`](.github/workflows/scorecard.yml). See
[`DEVELOPMENT.md`](DEVELOPMENT.md) and [`CONTRIBUTING.md`](CONTRIBUTING.md)
for toolchain details and commit-signing setup.

---

## Security

- **Memory safety:** `#![forbid(unsafe_code)]` at the crate root
  ([ADR-0001](docs/adr/0001-zero-unsafe-policy.md)), verified by Miri on
  every push.
- **Panic discipline:** `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]`
  forbids `unwrap` and `expect` in library code.
- **Path containment & HTML escaping:** every untrusted output path is
  checked against its root via `euxis-commons::path::safe_join`
  ([ADR-0003](docs/adr/0003-path-sanitisation-boundary.md)), and generated
  navigation/tag attributes escape `&`, `<`, `>`, `"`, and `'`.
- **Continuous fuzzing:** three libFuzzer targets (`fuzz_markdown`,
  `fuzz_html`, `fuzz_path`) run under ClusterFuzzLite on pull requests and
  replay committed seed and regression corpora on every push.
- **Supply chain:** blocking `cargo audit`, `cargo deny`, `cargo vet --locked`
  with a ratcheted exemption floor, `scripts/dependency-gate.py`,
  SHA-pinned CI actions, signed commits, signed tags verified against
  [`KEYS.asc`](KEYS.asc), and REUSE 3.3 licensing.

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- API reference (docs.rs): <https://docs.rs/staticdatagen>
- Crate registry (crates.io): <https://crates.io/crates/staticdatagen>
- Developer guide: [`DEVELOPMENT.md`](DEVELOPMENT.md)
- Architecture guide: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Engineering policies (MSRV, SemVer, output stability): [`docs/POLICIES.md`](docs/POLICIES.md)
- Dependency inventory: [`docs/DEPENDENCIES.md`](docs/DEPENDENCIES.md)
- Ecosystem comparison: [`docs/COMPARISON.md`](docs/COMPARISON.md)
- Benchmarks: [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md)
- Migration guide: [`docs/MIGRATION.md`](docs/MIGRATION.md)
- Architecture Decision Records: [`docs/adr/README.md`](docs/adr/README.md)
- Implementation plan: [`docs/IMPLEMENTATION-PLAN.md`](docs/IMPLEMENTATION-PLAN.md)
- Changelog: [`CHANGELOG.md`](CHANGELOG.md)

---

## Stability guarantees

- **Versioning:** [SemVer 2.0.0](https://semver.org/), incrementing
  strictly by `+0.0.1` (`0.0.34` -> `0.0.35`, reaching `0.1.0` only after
  `0.0.999`). During `0.0.x`, breaking changes are permitted on patch
  increments, checked via `cargo-semver-checks`, and called out in
  [`CHANGELOG.md`](CHANGELOG.md).
- **Output stability:** generated HTML, XML feeds, sitemaps, manifests,
  and ordering are part of the contract. Any change to what a build emits
  for identical content is treated as breaking even when no Rust signature
  moves.
- **Determinism:** two builds of the same inputs produce byte-identical
  output across platforms and filesystems; divergence is treated as a bug.
- **Deprecations:** deprecated items carry `#[deprecated]` naming their
  replacement and remain functional for at least two releases and 90 days
  before removal.
- **Minimum toolchain discipline:** MSRV (`1.89.0`) only rises in a
  documented release entry, never silently; see
  [`docs/POLICIES.md`](docs/POLICIES.md).

---

## License

Dual-licensed under [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT), at your option.

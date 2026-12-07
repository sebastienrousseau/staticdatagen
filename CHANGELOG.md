# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.36] - 2026-12-07

### Security

- Updated `defmt` and `defmt-macros` to `1.2.0` and `defmt-parser` to
  `1.1.0` in `Cargo.lock` and `fuzz/Cargo.lock`, eliminating
  `proc-macro-error2` and `proc-macro-error-attr2` (`RUSTSEC-2026-0173`)
  and removing `RUSTSEC-2026-0173` from `.cargo/audit.toml`.
- Added `osv-scanner.toml`, `fuzz/osv-scanner.toml`, and lockstep
  integration tests (`tests/advisory_sync.rs`) so OpenSSF Scorecard's
  OSV vulnerability scan stays synchronised with `deny.toml` and
  `.cargo/audit.toml`.

### Changed

- Audited `defmt`, `defmt-macros`, and `defmt-parser` deltas in
  `supply-chain/audits.toml`, ratcheting `supply-chain/exemptions-baseline.txt`
  from `137` to `134` and `scripts/dependency-baseline.json` from `263`
  to `261` crates.

## [0.0.35] - 2026-12-07

### Security

- Constrained `serde_json` to `>= 1.0.157` in `Cargo.toml` and updated
  `Cargo.lock` to `1.0.157`, resolving `RUSTSEC-2026-0649` (`RawValue`
  map deserialisation validation bypass) and `RUSTSEC-2026-0650`
  (`Value` parsing recursion stack overflow).
- Moved `pin-project-lite` off yanked `0.2.18` to `0.2.19` (#179).

### Added

- `.compliance.yml` declaring `tier: L3` and `criticality: core`.
- ClusterFuzzLite continuous pull-request fuzzing (`.clusterfuzzlite/`
  and `.github/workflows/fuzz.yml`), committed `fuzz/Cargo.lock`, and
  stable-toolchain seed/regression replay (`scripts/fuzz-seeds.sh`,
  `scripts/fuzz-replay.sh`).
- OpenSSF Scorecard workflow (`.github/workflows/scorecard.yml`) and
  `workflow_dispatch` dry-run mode on `.github/workflows/release.yml`.
- Single verification target `make verify` and CI gates for README
  template structure (`scripts/check-readme.py`), intra-repository
  Markdown links and anchors (`scripts/check-doc-links.py`), Cargo
  feature combinations (`scripts/check-features.sh`), complexity
  ceilings (`scripts/complexity-gate.py`,
  `scripts/complexity-baseline.json`), and dependency baselines
  (`scripts/dependency-gate.py`, `scripts/dependency-baseline.json`).
- VHS terminal recording recipe (`.github/demo.tape`) and rendered
  visual demo (`.github/demo.gif`).
- Reference documentation under `docs/`: `POLICIES.md`,
  `DEPENDENCIES.md`, `COMPARISON.md`, `BENCHMARKS.md`, `MIGRATION.md`,
  and `IMPLEMENTATION-PLAN.md`.

### Changed

- **The API docs move to docs.staticdatagen.com**, on Cloudflare Workers
  instead of GitHub Pages, through the shared `docs.yml` with
  `host: cloudflare` (#180). `/` and `/staticdatagen` answer with a 301
  to `/staticdatagen/index.html`, every page gets security headers, a
  missing page gets a 404 status, and `doc.staticdatagen.com` answers
  with a 301 to the same path on `docs.staticdatagen.com`.
- Updated dependencies: `metadata-gen` `0.0.11` (#182), `comrak` `1.3`
  (#183), `http-handle` `0.0.11` (#184), `html-generator` `0.0.16`
  (#185), `staticweaver` `0.0.10` (#186), and `oxml` `0.0.20` (#187);
  updated CI actions `taiki-e/install-action` `2.90.13` and
  `astral-sh/setup-uv` `10.4.2` (#181).
- Audited dependency deltas and publisher trust entries in
  `supply-chain/audits.toml`, pruning stale `cargo-vet` exemptions and
  lowering `supply-chain/exemptions-baseline.txt` from `210` to `137`.
- Aligned `README.md`, `.github/PULL_REQUEST_TEMPLATE.md`, `AGENTS.md`,
  `DEVELOPMENT.md`, `CONTRIBUTING.md`, `SECURITY.md`, and
  `docs/ARCHITECTURE.md` with portfolio standards, pinned all
  third-party actions in `ci.yml` by full commit SHA, and removed
  shadowing duplicates under `.github/`.

## [0.0.34] - 2026-12-01

### Changed

- CI measures coverage with tarpaulin's `llvm` engine
  (`coverage-engine: llvm` on the shared `rust-ci.yml` call) instead
  of the `ptrace` default. `ptrace` attributes lines through debug
  info, so a dependency-only change could alter which lines it counts
  and move Codecov project coverage with no source change.
- `anyhow` 1.0.105 and `walkdir` 2.5.1 (#176);
  `taiki-e/install-action` 2.90.8 in CI (#174).

## [0.0.33] - 2026-11-22

### Security

- `ammonia` 4.2.5 (RUSTSEC-2026-0533, mutation XSS through embedded
  SVG and MathML), `url` 2.5.9 (RUSTSEC-2026-0592, stack overflow in
  `Url::origin()` on nested `blob:` URLs) and `rustix` 1.1.6
  (RUSTSEC-2026-0486, xattr functions on a zero-length buffer). All
  three are transitive and only `Cargo.lock` changes.

### Changed

- `log` 0.4.35, `regex` 1.13.2 and `uuid` 1.29.3;
  `taiki-e/install-action` 2.90.6 and `astral-sh/setup-uv` 10.4.0 in
  CI.

## [0.0.32] - 2026-11-07

### Security

- The compiler's write path now keeps every page inside the build
  directory. `utilities::write::write_files_to_build_directory` joined
  `FileData::name` with `Path::join`, so a name such as `../x.md` or an
  absolute path was written outside the build directory. Names from the
  compiler's own content walk could not take that form; names passed
  in by a caller could. The name is now joined with `euxis-commons`
  0.0.9 `path::safe_join` and refused with an error if it would leave.
- `utilities::directory::move_output_directory_to` refuses a
  `site_name` that is absolute or climbs above `public_dir`, before
  anything is removed or created. It used to create and move into the
  directory outside.
- `utilities::security::sanitize_path` now refuses a path it cannot
  accept instead of rewriting it into a different one. Until 0.0.31
  it dropped a `..` that climbed above the root
  (`content/../../../etc/passwd` came back as `etc/passwd`), removed a
  leading `/` (`/etc/passwd` came back as `etc/passwd`) and stripped
  disallowed characters, then returned the result as safe. Each of
  these is now an error the caller sees. Names that only contain dots,
  such as `a..b.md`, stay ordinary names.
- `FileData::validate` now refuses an absolute `name`; it used to
  accept one, because it only looked for `..`.

### Added

- `models::data::validation::join_under(root, untrusted)`: joins an
  untrusted relative path under a trusted root, which may be absolute,
  and returns `DataError::SecurityValidation` if the result would leave
  the root.

### Changed

- **Behaviour change** in public API, with no signature change:
  - `utilities::security::sanitize_path` returns `Err` for absolute
    paths, paths that climb above their root, and paths with
    characters outside alphanumerics and `/ . - _`, where it used to
    return a rewritten path.
  - `write_files_to_build_directory` and `move_output_directory_to`
    return `Err` for names that would leave their root.
  - `FileData::validate` accepts a `..` that stays inside
    (`fr/../en/post.md`) and refuses absolute names.
  - `json::sitemap` treats its directory as the caller's trusted root:
    a `..` in it is no longer an error.
  - Navigation lists a page whose name has `.` or a contained `..` at
    its normal URL (`./about.md` is `/about/index.html`), where it used
    to leave it out. Absolute and escaping names are still left out.
- Added `euxis-commons` `0.0.9` as a direct dependency with
  `default-features = false, features = ["path"]` (no transitive
  dependencies).
- `docs/ARCHITECTURE.md` and ADR 0003 describe where containment is
  checked; they used to claim every write went through
  `sanitize_path`, which no compiler module called.

### Deprecated

- `models::data::validation::sanitize_path`: it refuses any `..`, even
  one that stays inside, and accepts absolute paths, so it does not
  prove containment. Its behaviour is unchanged; use
  `validation::join_under` with the trusted root instead.

## [0.0.31] - 2026-11-06

### Security

- Tag pages and navigation menus now escape quotes in HTML attributes
  (#165). A `'` in a page title closed the single-quoted `aria-label`
  on tag links, and a `"` in a tag name, permalink or file name closed
  the double-quoted `class`, `id`, `href`, `aria-label` and `title`
  attributes, letting page content inject attributes such as event
  handlers. Both modules now use `metadata_gen::utils::escape_html`,
  which escapes `&`, `<`, `>`, `"` and `'`, and tag names are escaped
  in the `<h3>` and `<li>` attributes and text, where they were
  written raw before.

### Changed

- Generated tag and navigation HTML differs for titles, tag names,
  permalinks or file names that contain quotes: `"` is written as
  `&quot;` and `'` as `&#x27;` in the HTML source. Browsers render the
  same text; only tooling that compares the raw HTML sees the change.
- Updated `comrak` from `0.56.0` to `0.59.0` and `uuid` from `1.28.0`
  to `1.29.0` (#164).
- Updated the `taiki-e/install-action` and `astral-sh/setup-uv` pins in
  the Quality workflow (#164).

## [0.0.30] - 2026-11-01

### Changed

- Updated `html-generator` from `0.0.12` to `0.0.15` (incorporating `mdx-gen` `0.0.7`, `noyalib` `0.0.58`, and `comrak` `0.56` across the HTML/MDX pipeline and dropping duplicate `comrak` `0.55`).
- Updated `http-handle` from `0.0.7` to `0.0.10` (incorporating `euxis-commons` `0.0.6` with trimmed `["error", "time"]` features).
- Updated `langweave` from `0.0.2` to `0.0.4` and `staticweaver` from `0.0.6` to `0.0.8` (Edition 2024 and MSRV 1.89).

## [0.0.29] - 2026-11-01

### Changed

- Updated `metadata-gen` from `0.0.8` to `0.0.9` with `features = ["std", "yaml", "toml", "json", "html"]`, restoring HTML `<meta>` tag extraction backed by `oxml` `0.0.13` and `noyalib` `0.0.58` without introducing `quick-xml` or `tokio`.

## [0.0.28] - 2026-10-31

### Changed

- Updated `rss-gen` from `0.0.11` to `0.0.13` and `sitemap-gen` from `0.0.5` to `0.0.7`, and trimmed `metadata-gen` to `default-features = false, features = ["std", "yaml", "toml", "json"]`, eliminating `quick-xml`, `xml`, `xml-rs`, `lazy_static`, and `tokio` from the transitive dependency graph.

## [0.0.27] - 2026-10-31

### Changed

- Replaced direct `quick-xml` 0.42 dependency with `oxml` 0.0.13 (`default-features = false, features = ["std"]`) across `utilities::element`, `utilities::file`, `generators::news_sitemap`, and `modules::json`.
- Updated `staticweaver` to 0.0.6, `tokio` to 1.54.1 (`RUSTSEC-2026-0386`), and GitHub Actions workflow pins.

## [0.0.26] - 2026-10-22

### Changed

- **comrak 0.56**: Markdown renders through comrak 0.56.0, which fixes
  several denial-of-service cases (an ineffective table autocomplete
  cap, quadratic emphasis and autolink scans, deep recursion when
  collecting text). Its HTML escaping now finds special characters with
  memchr-n; a new test renders each of `<`, `>`, `&` and `"` at every
  offset of every length up to 160 to show none is missed.
  html-generator and mdx-gen still use comrak 0.55, so both are in the
  build until they move.
- serde_json 1.0.154, uuid 1.28.0 and proptest 1.12.0 (dev-only).
- **Minimum Rust 1.89**: comrak 0.56 (with memchr-n, fearless_simd and
  fearless_simd_macros) and uuid 1.28 require Rust 1.89, so the floor
  rises from 1.88 to 1.89, the same as static-site-generator's.

### Security

- **ammonia 4.1.8**: fixes RUSTSEC-2026-0373, where CSS `url()` was
  matched case-sensitively, so `Url(...)` slipped past URL filtering in
  sanitised HTML. `cargo audit` and `cargo deny` failed on 4.1.7.

### Fixed

- **News sitemap XML declaration**: `news-sitemap.xml` again starts with
  `<?xml version="1.0" encoding="UTF-8"?>`, matching `sitemap.xml`. The
  move from `xml-rs` to `quick-xml` in 0.0.24 dropped it, because
  `quick-xml` never writes the declaration on its own.

## [0.0.25] - 2026-10-12

Remediates transitive security advisory RUSTSEC-2021-0157 by pinning
`ammonia` to 4.1.7 and updates supply-chain vetting exemptions.

### Fixed

- **CSS style url escaping (RUSTSEC-2021-0157)**: Updated transitive dependency
  `ammonia` from 4.1.5 to 4.1.7, resolving incorrect escaping for `url("")`
  functions in CSS style attributes without pulling in new transitive crates.

### Security

- **Supply chain verification**: Updated `supply-chain/config.toml` exemption
  for `ammonia` to 4.1.7 and verified `cargo deny check` and `cargo audit`.

## [0.0.24] - 2026-10-12

Consolidates Markdown processing on `comrak` and XML generation on
`quick-xml`, eliminating redundant `pulldown-cmark` and `xml-rs` dependencies.
Switches HTML output generation to direct in-memory minification.

### Changed

- **In-memory HTML minification**: Minified HTML content is now generated directly in memory using `minify_html_string` before disk writes, eliminating redundant read-write roundtrips to the filesystem.
- **Markdown engine consolidation**: Removed redundant `pulldown-cmark` dependency and consolidated plain text generation on `comrak` AST traversal, shrinking binary footprint and build dependencies.
- **XML engine consolidation**: Removed redundant `xml-rs` dependency and consolidated XML generation across sitemaps and JSON modules on `quick-xml`.
- **Supply chain pruning**: Pruned unused exemptions for removed dependencies (`pulldown-cmark`, `unicase`) in `supply-chain/config.toml`.

## [0.0.23] - 2026-10-11

Fixes the Markdown body language wrapper override (#139), opts the
layout templating engine into lax undefined mode to allow optional
template variables without downstream shims (#99), and adds an
architectural pipeline diagram (#93).

### Fixed

- **Body content language wrapper**: The renderer configuration now aligns
  with `html-generator`'s default language (`en-GB`) instead of setting
  `"en"`. `html-generator` previously treated `"en"` as a non-default
  language and wrapped all Markdown body fragments in `<div lang="en">`,
  overriding `<html lang="...">` on multilingual sites (such as French
  pages) and violating WCAG 3.1.1. It also broke theme CSS rules targeting
  adjacent siblings (`.prose > * + *`). Page body fragments are now rendered
  without extraneous language wrappers (#139).

### Added

- **Lax undefined mode for layouts**: `layout_engine` now configures the
  `staticweaver` engine with `.with_lax_undefined(true)`. Unresolved
  `{{ key }}` tags in templates emit empty strings rather than causing build
  failures. Downstream site generators no longer need preprocessing shims
  to inject blank defaults for missing keys (#99).
- **Mermaid pipeline architecture diagram**: Added an architectural
  flowchart to `docs/ARCHITECTURE.md` illustrating the complete build
  pipeline from directory walking to sanitized filesystem writes (#93).

### Changed

- **Makefile lint exclusion**: Excluded `.git/**` from `markdownlint-cli2`
  discovery in `Makefile`.

## [0.0.22] - 2026-10-09

Moves to `html-generator` 0.0.12 and `metadata-gen` 0.0.8, which take
`noyalib` from 0.0.37 to 0.0.56 and clear RUSTSEC-2026-0333, and to
`comrak` 0.55, which clears GHSA-xg9p-p4jc-c46g. The metadata-gen
release changes the meta tags a page carries, which this crate's
output-stability guarantee treats as breaking; every change a build can
see is listed under Changed, as is the change to what
`create_comrak_options` renders.

### Security

- **RUSTSEC-2026-0333**: `noyalib` before 0.0.53 did not enforce its
  resource budgets on the typed deserialization path, so a few hundred
  bytes of YAML front matter built from nested aliases expanded to
  megabytes. 0.0.21 reached `noyalib` 0.0.37 through both
  `html-generator` 0.0.11 and `metadata-gen` 0.0.7; both now pin
  `=0.0.56`. `cargo audit` and `cargo deny check` fail on 0.0.21's
  lockfile and pass on this one.
- **GHSA-xg9p-p4jc-c46g** (high): `comrak` 0.54 and earlier had two
  denial-of-service bugs in the autolink extension, which
  `create_comrak_options` enables. One recursed once per bare email
  address in a paragraph, so a few thousand addresses overflowed the
  stack and aborted the process. This crate's own `comrak` moves to
  0.55 (#137), and `html-generator` 0.0.12 renders through `mdx-gen`
  0.0.6 on `comrak` 0.55, so `Cargo.lock` holds no `comrak` older than
  0.55. `tests/autolink_stack.rs` renders 3,000 addresses on a 512 KiB
  stack through `create_comrak_options` and through `compile`: the
  test binary aborts with `comrak` 0.54 and `html-generator` 0.0.11,
  and passes here.

### Changed

What a compiled page carries, inherited from `metadata-gen` 0.0.8 (see
its `docs/MIGRATION.md`):

- **Open Graph tags use `property=`.** `{{opengraph}}` renders
  `<meta property="og:title" ...>` instead of `name="og:title"`, as the
  Open Graph protocol requires; `article:`, `fb:`, `profile:`, `book:`,
  `music:` and `video:` tags do the same. `{{twitter}}`, `{{primary}}`,
  `{{apple}}` and `{{microsoft}}` keep `name=`.
- **Meta tag values escape `&`, `<` and `>` as well as `"`.**
  `description: Fish & Chips` now renders `content="Fish &amp; Chips"`.
  A value that already holds an entity is escaped again
  (`Fish &amp; Chips` becomes `Fish &amp;amp; Chips`): write plain text
  in front matter. The layout variables taken straight from front matter
  (`{{title}}` and the rest) are unchanged.
- **More front matter is recognised.** A page whose front matter follows
  a UTF-8 BOM, and TOML front matter with no `:` in the document, used to
  stop the build with "Failed to extract and prepare metadata"; both now
  compile.
- **Error messages for broken front matter are more specific.** An
  opening `---` with no closing fence names the format and its byte
  offset, and malformed JSON front matter reports the parser's own
  message and position, instead of "No valid front matter found".

What `create_comrak_options` renders (the compiler does not use it):

- **Raw HTML is omitted.** `comrak` 0.55 deprecates the `tagfilter`
  extension the helper enabled ("not fit for any purpose") and 0.56
  removes it. It escaped nine tags such as `<script>` and `<iframe>`
  but let `<img onerror=...>` and `javascript:` links through. The
  helper now renders in comrak's safe mode (`render.r#unsafe` off):
  raw HTML becomes `<!-- raw HTML omitted -->`, and `javascript:`,
  `vbscript:`, `file:` and most `data:` link targets are dropped. A
  caller that wants raw HTML from trusted Markdown sets
  `render.r#unsafe = true` and sanitises the output itself.

`metadata-gen`'s slug and empty-block changes do not reach this crate:
it does not derive slugs through `metadata-gen`, and an empty block was
already rejected before parsing. Across 572 Markdown files (the `ssg`
repository, this crate's examples and edge cases), 562 produce
identical metadata and meta tags under both releases.

### Fixed

- **Front matter no longer leaks into the page body.**
  `split_frontmatter_and_body` only knew `---` fences, so a TOML
  (`+++`) or JSON page rendered its own front matter as body text, and
  a page with a UTF-8 BOM would have done the same once `metadata-gen`
  0.0.8 began to find its front matter. The split now uses
  `metadata-gen`'s fence detection, so the body starts where the front
  matter it parsed ends; content with no recognised front matter is
  split on `---` as before. Over 9,886 Markdown files, 9,880 split
  identically; the 6 that differ are TOML, JSON and BOM pages, which
  now have a clean body.
- **`cargo vet` without `--locked` refused to run**: `html-generator`
  and `metadata-gen` carried `audit-as-crates-io` policies, which apply
  only to path dependencies. The stale policies are gone, so
  `cargo vet certify` and `cargo vet prune` work again.
- **Waivers nothing matched are gone.** `deny.toml` allowed four
  licences no dependency uses (`AGPL-3.0-only` among them, since
  `http-handle` 0.0.7 is Apache-2.0 OR MIT) and ignored four advisories
  no crate in the tree triggers; `.cargo/audit.toml` ignored seven. The
  remaining ignores (`bincode` via `syntect`, `proc-macro-error2` via
  `defmt`) each match a crate in `Cargo.lock`.
- **`cargo build --no-default-features --all-targets` compiles.** The
  two locale examples use `staticdatagen::locales`, which only exists
  with `i18n`; they now declare `required-features = ["i18n"]` and are
  skipped without it instead of failing the build.
- **`make miri` runs what CI runs**: the six module filters of the
  `miri` job in `ci.yml`, with its `-Zmiri-disable-isolation
  -Zmiri-tree-borrows`, instead of four filters with isolation on.
- **README and SECURITY.md** said rendered HTML came from `comrak`
  (it comes from `html-generator`), that there was no `supply-chain/`
  directory, that every GitHub Action was SHA-pinned, and listed
  `frontmatter-gen` as a dependency. They now match the repository.

### Dependencies

- `html-generator` 0.0.11 to 0.0.12, `metadata-gen` 0.0.7 to 0.0.8.
  Through `html-generator`, `mdx-gen` 0.0.5 to 0.0.6; `comrak` 0.52
  and 0.54 and `tokio-macros` leave `Cargo.lock`.
- `comrak` 0.54 to 0.55 (#137), for GHSA-xg9p-p4jc-c46g.
- `ammonia` 4.1.4 to 4.1.5, the release `html-generator` 0.0.12 is
  tested with: CSS sanitisation now covers stylesheets as well as
  `style` attributes, and `url()` rewrites apply inside CSS.
- `thiserror` 2.0.21 and `uuid` 1.26.1 (#140); GitHub Actions (#143).
  `cargo vet regenerate exemptions` moves each existing exemption to
  the new version, as SECURITY.md describes, so the count is unchanged.
- `cargo vet prune`: 20 exemptions go, 18 for crates no longer in the
  tree and 2 (`pastey`, `shlex`) that imported audits now cover, and
  two build-time crates (`cc`, `find-msvc-tools`) drop to
  `safe-to-run`. The ratchet baseline falls from 235 to 215.

## [0.0.21] — 2026-10-01

Page layouts no longer HTML-escape the pages they wrap.

### Fixed

- **Layouts render `{{content}}` and the other pre-rendered blocks as
  HTML.** staticweaver escapes substitutions by default, so the compiled
  Markdown body, the navigation and the meta-tag blocks reached every
  layout entity-escaped. Tags a downstream repair pass did not know
  (`<details>`, `<summary>`, `<time>`, `<figure>`, inline `<svg>` and
  others) were then shown to readers as visible markup. The layout
  engine is now built with escaping off, in both the sequential and the
  parallel render path, matching the trust model the Markdown render
  already applies to authored HTML. Two tests cover the two paths.

## [0.0.20] — 2026-09-30

Drops the syntax-highlighting engine this crate never used, and with it
the unmaintained `yaml-rust` that every `ssg` build carried.

### Changed

- **`comrak` is used without its default features.** Its defaults
  switch on `cli`, `bon` and `syntect-onig`, which pulled syntect's
  full default set into every consumer: `yaml-rust` (unmaintained,
  RUSTSEC-2024-0320), the Oniguruma C library (`onig`, `onig_sys`) and
  comrak's command line (`clap_derive`). This crate only sets
  `comrak::Options` fields; highlighting lives in `mdx-gen`, which
  already builds syntect without YAML loading. 22 packages leave
  `Cargo.lock` and none are added. Rendered HTML is unchanged:
  `create_comrak_options()` produces byte-identical output with and
  without the defaults on a fixture covering tables, footnotes, fenced
  code, task lists, autolinks, smart punctuation, front matter and raw
  HTML.
- **GitHub Actions** updated to the latest pinned releases (#138).

## [0.0.19] — 2026-09-07

The repository-standard release: the layout, gates and documents every
crate in the family shares, and the upstream bumps that let a consumer
carry one copy of each dependency instead of several.

### Changed

- **`html-generator` 0.0.10 → 0.0.11** and **`metadata-gen` 0.0.6 →
  0.0.7.** Both are family releases from the same cycle: html-generator
  fixed a licence policy its own comment claimed, scoped its Miri gate
  around undefined behaviour in `servo_arc`, and gained a fuzz harness;
  metadata-gen fixed `unescape_html`, which decoded its own output so
  that `&amp;lt;` came back as `<`. Both carry the same coverage, fuzz
  and REUSE gates as this release.
- **`build.rs` removed.** It enforced a Rust floor with a hand-written
  message while `rust-version` in `Cargo.toml` already declares one and
  Cargo enforces it without a build script.

### Fixed

- **`rust-toolchain.toml` silently disabled the Miri job.** Adding the
  file in this release pins the directory to stable, which overrides the
  nightly `ci.yml` installs — and stable has no `miri` subcommand, so
  the job failed in seconds with "no such command" rather than running
  anything. Its six invocations now say `cargo +nightly miri`
  explicitly. The other crates in the family already did.

### Added

- **Fuzz harness** (`fuzz/`): `fuzz_markdown` (content preprocessing and
  plain-text extraction), `fuzz_html` (HTML post-processing) and
  `fuzz_path` (path sanitisation). All three exercise transforms that
  walk strings by hand rather than through a parser, which is where
  byte-boundary panics live and where a panic leaves a site half
  written. `fuzz_path` asserts two properties beyond not panicking: an
  accepted path never contains a `..` component, and sanitising an
  accepted path again returns it unchanged. A committed seed corpus and
  a `regressions/` directory replay on every push. 518,000 cases across
  the three targets found nothing.
- **`quality.yml`**, a second CI workflow holding the gates the shared
  pipeline does not cover: the coverage threshold, the fuzz build and
  corpus replay, the docs lint (markdownlint, codespell, REUSE),
  cargo-vet with an exemption ratchet, and release hygiene. Nothing in
  this release is enforced only by a local `make` target. Miri stays in
  `ci.yml`, where it is already scoped to the modules it can verify:
  this crate writes a site to disk and Miri's isolation forbids `open`
  and `mkdir`, so an unscoped run fails on the first filesystem test.
- **Coverage gate at 98 % lines with no exclusions.** The crate was
  already at 98.0 %; the gate makes that a floor rather than a
  coincidence. Unlike the other crates in the family this one needs no
  exclusion: it is a library with no binary entry point and no
  target-gated glue, so every line is reachable from a test.
- Repository standard layout: `DEVELOPMENT.md`, `docs/ARCHITECTURE.md`,
  `docs/adr/` with four decisions (zero-unsafe, the sorted directory
  walk, the single path-sanitisation boundary, building on the family's
  crates rather than vendoring them), `CODE_OF_CONDUCT.md`,
  `GOVERNANCE.md`, `SECURITY.md`, `SUPPORT.md`, `AGENTS.md`,
  `CITATION.cff`, `KEYS.asc`, `REUSE.toml` (REUSE 3.3 compliant),
  `rust-toolchain.toml`, `.devcontainer/`, `.pre-commit-config.yaml`,
  `.codespellrc`, `.markdownlint.yaml`, issue and PR templates.
- `scripts/verify-release-versions.sh` and `supply-chain/` with
  cargo-vet publisher trust for the first-party crates and an exemption
  baseline the CI ratchet cannot exceed.

### Documentation

- **README brought to the family template.** "Capabilities in 0.0.14",
  which had tracked a version five releases old, is replaced by what a
  build actually produces and a section on determinism. The roadmap
  table — which its own text admitted was "a plan, not a record", with
  items listed against versions they never shipped in — is replaced by
  stability guarantees and a minimum-toolchain *policy* rather than a
  bare number. Three feature-table rows were missing their last cell.

## [0.0.18] — 2026-09-05

### Fixed

- **`utilities::file::add` now returns files in a deterministic order.**
  The walk used `WalkDir::new(path).into_iter()` with no ordering, so it
  returned entries in whatever order the filesystem produced. That Vec is
  what every generator lists from, which meant identical content produced
  a *different site* on different machines — most visibly the order of
  pages under each tag on `/tags/index.html`, since the tag keys were
  sorted but the pages within a tag were not.

  Found downstream in `static-site-generator`: a golden-file suite seeded
  on macOS failed on Linux, and the difference traced back here. A
  same-machine determinism check cannot see this, because two builds on
  one filesystem agree.

  The walk is now `sort_by_file_name()`, which orders siblings within each
  directory while keeping the traversal depth-first — a total order over
  the tree.

## [0.0.17] — 2026-08-22

### Fixed

- **The release workflow passed a secret that does not exist.** It read
  `secrets.CRATES_TOKEN`; this repository's token is named
  `CARGO_API_TOKEN`. The expression resolved to an empty string, so
  `cargo publish` failed with "please provide a non-empty token".

  This had been true since v0.0.9 and was unreachable until now, because
  `Release Rust` never got as far as publishing:

  | Tag | Stopped at |
  | :--- | :--- |
  | v0.0.9 – v0.0.13 | `rust-targets` JSON expanded the matrix to zero jobs |
  | v0.0.14 | `aarch64`, then `musl`, cross linkers absent from the runner |
  | v0.0.15 | dirty checkout — `cargo publish` refused |
  | v0.0.16 | reached publish — empty token |

  Five failures, each hidden behind the one before it. Every release from
  v0.0.9 to v0.0.16 was published by hand.

### Notes

0.0.16 carries the fix on `main` but its **tag** does not: GitHub runs the
caller's workflow file as it existed at the triggering ref, so re-running
that release would replay the broken expression. The reusable pipeline is
tracked at `@main` and does resolve at run time, which is why the
dirty-checkout fix applied retroactively — the caller's own file does not.

0.0.17 exists to carry the corrected workflow into a tag. If it publishes
without a human, this repository releases automatically for the first time
since v0.0.9.

## [0.0.16] — 2026-08-22

### Documentation

- **The AGPL notes were false within a day of being written.** 0.0.14
  documented `http-handle` as `AGPL-3.0-only` and explained `server` being
  opt-in as a licence measure. `http-handle` was relicensed to
  `Apache-2.0 OR MIT` in its 0.0.7, which 0.0.15 picked up — so six
  statements in the README described a problem that no longer existed,
  including the feature table, the install example and the roadmap note.

  Every feature combination is now Apache-2.0 OR MIT. `server` stays
  opt-in, but on dependency-weight grounds: a preview server is not
  something every consumer should carry. The `axum` replacement ([#83]) is
  no longer needed for licence reasons.

  Remaining AGPL mentions are historical and marked as such.

### Notes

This release is also the first test of the release workflow end to end.
`Release Rust` has run exactly once — on v0.0.15 — and failed on a dirty
working tree, because the shared pipeline downloaded artifacts and wrote an
SBOM into the checkout before calling `cargo publish`. That is fixed in
`sebastienrousseau/pipelines`, which this repository tracks at `@main`.

Every release from v0.0.9 to v0.0.15 was published by hand, through four
distinct failures:

| Tag | Failure |
| :--- | :--- |
| v0.0.9 – v0.0.13 | `rust-targets` JSON expanded the matrix to zero jobs |
| v0.0.14 | `aarch64` and `musl` cross linkers absent from the runner |
| v0.0.15 | dirty checkout — `cargo publish` refused |

If v0.0.16 publishes without a human, the pipeline works for the first time.
If it does not, the next failure is one nobody has seen yet.

## [0.0.15] — 2026-08-21

### Changed

- **`http-handle` 0.0.5 → 0.0.7, which is now `Apache-2.0 OR MIT`.** It was
  `AGPL-3.0-only`, and 0.0.14 removed `server` from the default features to
  keep that copyleft out of a default build. The dependency has since been
  relicensed at source, so the exposure is gone rather than merely avoided:
  a build with `--features server` now resolves nothing under AGPL.

  `server` stays opt-in. That is no longer a licence decision — it is a
  dependency-weight one, and a preview server is still not something every
  consumer should carry by default.

  Also brings RUSTSEC-2026-0258 (`h2` unbounded empty DATA frames), fixed in
  http-handle 0.0.7.

### Fixed

- **The release workflow can publish.** `x86_64-unknown-linux-musl` is
  dropped from the build matrix: `onig_sys` runs a cc-rs build script needing
  `x86_64-linux-musl-gcc`, which ubuntu-latest does not carry. The matrix
  fails fast, so that one missing linker cancelled every other build and
  skipped `Release Rust` with them.

  This is the second linker to be dropped for the same reason. #118 removed
  `aarch64-unknown-linux-gnu` and #119 fixed the JSON that had expanded the
  matrix to zero jobs; the v0.0.14 tag was the first run where the matrix
  expanded at all, and musl was waiting behind it. Every release from v0.0.9
  to v0.0.14 was published by hand.

  Both targets can return once the cross toolchains are installed in
  `sebastienrousseau/pipelines`.

## [0.0.14] — 2026-08-21

A documentation-and-tooling pass. No behaviour changes beyond one
deprecation; the value is in what turned out not to be true.

### Changed

- **`server` is no longer a default feature.** It pulls `http-handle`, which
  is `license = "AGPL-3.0-only"`, while this crate is published as
  Apache-2.0 OR MIT — so every default build handed its consumer an AGPL
  transitive. `ssg` was one of them: it depends on this crate with default
  features and never references the re-exported `Server`.

  The README promised this exit for v0.0.12 ([#83]) and it did not happen.
  Removing `server` from `default` is the part achievable without replacing
  the dependency; replacing it remains open.

  **Breaking if you used `staticdatagen::Server` with default features.**
  Add `features = ["server"]`, or use `full`, which still includes it. A
  default build now resolves `http-handle` zero times, verified with
  `cargo tree --edges normal`.

### Deprecated

- **`move_output_directory`.** It hardcoded `public/`, resolved against the
  caller's working directory, and the first thing it did there was
  `remove_dir_all`. Every test in the module called the private
  `move_output_directory_to` instead, precisely so a test run could not
  delete the repository's own `public/` — an API its own tests avoid is not
  one to hand a consumer. `move_output_directory_to` is now public and takes
  the destination as an argument.

### Added

- **`benches/compile_scaling.rs`.** `compile` had never been benchmarked,
  despite being the function the README quotes a figure for and the target
  of the 0.0.12 parallel work. Covers 12 pages (sequential, below
  `PARALLEL_THRESHOLD`) and 50/200/500 (parallel). It asserts the compile
  succeeded: a failed `compile` returns in microseconds, and the first draft
  of this benchmark timed exactly that without noticing.
- **Documented output layout** for `move_output_directory_to`: the moved
  directory keeps its own name (`public/site/out/`, not `public/site/`), and
  spaces in `site_name` become underscores. Both were silent before.

### Fixed

- **`performance_stress_test` was never compiled.** 360 lines of benchmarks
  with no `[[bench]]` entry in `Cargo.toml`, so cargo ignored the file
  entirely. It has been in that state since before 0.0.10 and could not have
  reported a regression.
- **`static_site_example` never terminated.** It started a blocking server
  unconditionally, so `cargo run --example static_site_example` hung, the
  line telling you where to look was unreachable, and a sweep over every
  example left an orphan holding port 3000. Serving is now opt-in via
  `STATICDATAGEN_EXAMPLE_SERVE=1`.
- **`static_site_example` wrote into the source tree.** Output went to
  `examples/site` and `examples/build`; `examples/site` is gitignored, so
  `git status` — the usual check for this — could not see it. Outputs now go
  to `target/`, matching what #116 did for `service_example`.

### Documentation

The README described 0.0.10 and made claims that had stopped being true:

- The capabilities section still tracked 0.0.10, four releases behind.
- Test counts read "714 lib tests, 55 doctests"; the real figures are 754
  lib, 61 doc (3 ignored) and 18 integration.
- The performance claim — "a 500-page build went from 2.83 s to under
  0.6 s" — was not reproducible from this repository, because nothing
  benchmarked `compile`. It is replaced with measured figures and the
  command to regenerate them.
- Three roadmap promises had silently expired: the AGPL exit ([#83]) was
  slated for v0.0.12 and `http-handle` is still a dependency; the
  incremental cache ([#87]) was slated for v0.0.13 and no incremental code
  exists; `cargo vet` ([#76]) was slated for v0.0.11 and there is no
  `supply-chain/` directory. The AGPL one mattered most — a reader checking
  licence exposure would have concluded it was gone.

The roadmap table now says plainly that it is a plan rather than a record.

## [0.0.13] — 2026-08-20

Stops asking the HTML pipeline for structured data it could never produce.

`generate_structured_data` was enabled for every Markdown body. It reads a
`<title>`, and a Markdown body is a fragment with no `<head>` — so the step
failed on every page ever compiled, logging an error each time. A themes
showcase build reported it 25 times, once per page.

Nothing was lost when it failed and nothing is gained by fixing it here:
structured data is generated downstream from front matter, where the title,
description, canonical URL and page type are known, and that block is a
full `@graph` rather than the bare name/description derivable from a
fragment. Enabling it would emit a second, thinner `ld+json` block
competing with the real one.

Output is unchanged. What goes away is 25 error diagnostics per build and a
step that never once did anything.

## [0.0.12] — 2026-08-17

Performance release. `compile` renders and writes pages in parallel, which
takes a 500-page build from 2.83 s to under 0.6 s — at least 67% faster at
every size measured — with output unchanged.

### Changed

- **`compile` renders and writes in parallel.** Profiling a 500-page corpus
  put 94% of wall-clock inside this function, and each page is independent:
  it reads shared, immutable navigation and writes only its own output. Two
  things made the loop sequential — a `&mut Engine` and a `&mut HashMap` of
  tags. Each rayon worker now holds its own `Engine`, so the template cache
  is per-thread rather than contended, and each file reports the tags it
  contributes for merging afterwards. The merge iterates the collected
  results in order, so output does not depend on thread scheduling.

  Measured on an M-series laptop, medians of 3, each build in isolation:

  | Pages | 0.0.11 | 0.0.12 | Faster |
  |-------|--------|--------|--------|
  |    10 |   45.4 ms |   15.1 ms | 66.8% |
  |   100 |  387.7 ms |  127.6 ms | 67.1% |
  |   500 | 2,830 ms  |  578.2 ms | 79.6% |

  The 500-page figure moves between roughly 425 ms and 615 ms depending on
  machine load; the table quotes the slower sample rather than the best
  one. The direction is stable across every run: never worse than 67%.

- **Small sites stay on the calling thread.** Below `PARALLEL_THRESHOLD`
  (24 pages) both the render and write loops run sequentially: starting
  rayon's pool costs more than the parallelism saves. A 10-page build
  measured 35 ms sequentially against 158 ms parallel before this guard was
  added, and most sites are small.

### Added

- `parallel_and_sequential_render_identically` — renders the same pages
  through both branches and asserts the per-page HTML matches. Verified to
  fail when the parallel path is deliberately corrupted, rather than only
  ever having passed.
- `parallel_compilation_is_deterministic` — two parallel runs of one corpus
  must produce identical bytes, pinning the ordered tag merge.
- `compiles_either_side_of_the_parallel_threshold` — covers the boundary
  where the branch is chosen, so an off-by-one cannot silently send every
  build down one path.

### Notes

Emitted HTML is byte-identical to 0.0.11: verified across a four-theme,
34-page site as well as in-crate. Run-to-run ordering differences in
`.meta/*.json` and `depgraph.json` are pre-existing `HashMap` iteration
order — confirmed by building 0.0.11 twice and observing the same
differences — and are not affected by this change.

## [0.0.11] — 2026-07-25

Correctness release driven by the ssg v0.0.47 plan (ssg#586, spec
items A1/A2/A4 of the ssg fixes-and-native-migration specification).

### Fixed

- **A1 — Raw HTML in Markdown was escaped (P0).** `html-generator 0.0.6` introduced `HtmlConfig.allow_unsafe_html` defaulting to `false`, which escaped raw block HTML (`<section>`, `<figure>`, inline `<svg>`, …) in Markdown bodies. `compiler::service::generate_html_content` now explicitly opts into pass-through (`allow_unsafe_html: true`) — the trusted-author default; sanitisation remains an explicit opt-in (`sanitize_html`), never silent escaping. Regression test asserts `<section class="x">` renders unescaped. (`src/compiler/service.rs`)
- **A2 — `channel.link is missing` hard-failed the whole build (P0).** A page without `permalink:` front matter aborted the entire compile at RSS validation (and independently at sitemap generation). Two changes: (1) a missing `permalink` is now derived via the fallback chain `permalink` → `url` → `{base_url}/{relative_output_path}` → `base_url`, so a correct feed/sitemap link is always available when the site provides its base URL; (2) a genuinely underivable feed or sitemap entry logs a warning and is skipped — it never aborts the compile. Authors no longer need to hand-write `permalink`. (`src/compiler/service.rs`)
- **A4 — news-sitemap date parser rejected common formats (P1).** `generators::news_sitemap` accepted only RFC 2822, spamming `Parsing failed: the 'day' component could not be parsed. Using fallback.` for front matter written as `July 1, 2026` or `2026-07-01`. Date parsing is now routed through the new `utilities::dates::parse_flexible_date`, which accepts, in order: RFC 2822, long form, and ISO 8601 (date or datetime). The fallback to the current time survives as a last resort and now logs the failing field and every attempted format. (`src/generators/news_sitemap.rs`)

### Added

- **`utilities::dates`** — dependency-free flexible date parsing (RFC 2822 / long form / ISO 8601) with deterministic, locale-independent output formatting (`to_rfc2822`, `to_rfc3339`, `to_w3c_date`, `to_iso_date`), ported from ssg's `src/core/dates.rs` so both layers agree on what a date means. Includes property tests round-tripping dates 1990–2100 through all three spec formats.

## [0.0.10] — 2026-06-28

### Fixed

- **#67 — Empty `layout:` key crashed `render_page`.** Frontmatter missing or empty `layout:` now falls back to `"page"` instead of passing `""` to staticweaver (which aborted with `invalid template or partial name: ""`). Unblocks every page authored without a layout key, including the ≈ 1,137 of 2,371 affected files on multilingual Jekyll-style trees. (`src/compiler/service.rs`)
- **#68 — `copy_auxiliary_files` aborted when `main.js` / `sw.js` were absent.** The copy is now best-effort: missing auxiliary files are logged at `debug` and skipped instead of failing the build with opaque `os error 2`. Sites that don't ship a service worker can build cleanly. (`src/utilities/write.rs`)
- **#69 — `write_tags_html_to_file` aborted builds without a tags template.** Skips the substitution gracefully when `tags/index.html` is absent. (`src/generators/tags.rs`)
- **#70 — `add()` skipped subdirectories.** Switched to `walkdir::WalkDir` so multilingual `_posts/<lang>/` trees and any nested locale layout are processed. Per-locale subdirs are preserved through `get_processed_file_name` via `with_extension("")` so output URLs keep their `fr/`, `bn/`, etc. prefixes. (`src/utilities/file.rs`, `src/utilities/write.rs`)
- **#71 — Misleading "Successfully generated…" log fired before compile errors propagated.** The success line now fires *after* the final `fs::rename`, so log scrapers (`ssg`, CI tooling) can rely on it as a build-state signal. (`src/compiler/service.rs`)

### Security

- **GHSA-cq8v-f236-94qc / RUSTSEC-2026-0097** — Bumped `rand` to 0.8.6, resolving the Stacked-Borrows unsoundness in `ThreadRng` reachable through custom loggers that call `rand::rng()` while reseeding. Closes Dependabot alerts #1 and #2.

### Changed

- **Dependencies** — Bumped to current latest minors:
  - `staticweaver` 0.0.2 → 0.0.3
  - `rss-gen` 0.0.5 → 0.0.6
  - `regex` 1.11 → 1.12
  - `walkdir` 2 → 2.5
  - `uuid` 1.11 → 1.23
  - `idna` 1.0 → 1.1
  - `rayon` 1.10 → 1.12
  - `proptest` (dev) 1.6 → 1.11
  - `tempfile` (dev) 3 → 3.27

## [0.0.9] — 2026-06-21

### Changed

- **Dependencies** — Bumped `html-generator` to 0.0.6, `metadata-gen` to 0.0.4, and `sitemap-gen` to 0.0.2. The transitive chain now consumes `noyalib` (pure-Rust, zero unsafe) instead of `serde_yml`/`libyml`, dropping the unmaintained C-FFI YAML stack and resolving RUSTSEC-2025-0067 / RUSTSEC-2025-0068 for downstream consumers. (Pinning `metadata-gen 0.0.4` rather than the on-registry `0.0.3` is required — the published `0.0.3` predates the noyalib migration; only `0.0.4` carries it.)
- **`rss-gen` 0.0.3 → 0.0.5** — Picks up the upstream `dtt` 0.0.10 API fix (the private `DateTime::offset` field that was breaking Strict CI on `main`). Restores compilation under stable, nightly, MSRV (1.88.0), and the cross-platform matrix.
- **`staticweaver` 0.0.1 → 0.0.2** — Tera-tier templating engine with template inheritance, expression language, 23 built-in filters, and SIMD HTML escape. Adapted `compiler::service` to the removed `PageOptions` type (write directly into `Context`).
- **`HtmlConfig` migration** — Adapted call sites to the new fields added in `html-generator` 0.0.6 (`allow_unsafe_html`, `sanitize_html`, `generate_full_document`, `max_buffer_size`, `encoding`, `enable_math`, `enable_diagrams`) using struct-update syntax (`..HtmlConfig::default()`).
- **`actions/checkout` v4 → v7** — Updated raw checkout references in the consolidated `ci.yml` (miri and semver jobs); other workflow callers run through the shared `pipelines` repo and inherit the bump centrally.

### Absorbed (dependabot)

- #52 `pulldown-cmark` 0.12 → 0.13 (already on branch)
- #53 `staticweaver` 0.0.1 → 0.0.2
- #56 `peaceiris/actions-gh-pages` 4.0.0 → 4.1.0 (no longer referenced after workflow consolidation)
- #57 `codecov/codecov-action` 5 → 7 (no longer referenced after workflow consolidation)
- #58 `actions/checkout` 6 → 7 (applied to ci.yml)

### Closed as obsolete

- #51 `metadata-gen` 0.0.2 → 0.0.3 — superseded; branch pins `metadata-gen 0.0.4` (the on-registry `0.0.3` predates the noyalib migration, so the bump goes straight to `0.0.4`).
- #54 `vrd` 0.0.9 → 0.0.10 — `vrd` was removed entirely in 8bb3e2f as part of the dep-graph slim-down.
- #55 `html-generator` 0.0.4 → 0.0.5 — branch already at 0.0.6.

## [0.0.8] — 2026-03-11

### Added

- Integrated `euxis-commons` local dependency for shared utilities
- Updated GitHub Actions: `upload-artifact` to v7 and `download-artifact` to v8

### Changed

- **Dependencies updated** — Updated `rlg` to 0.0.8, `comrak` to 0.51, `pulldown-cmark` to 0.13, `http-handle` to 0.0.4, and `langweave` to 0.0.2
- **Logging modernization** — Updated `macro_log_info!` to use the new `rlg` 0.0.8 builder API and fire-and-forget pattern
- **CI/CD hardening** — Enhanced release and strict-ci workflows with latest artifact actions

## [0.0.7] — 2026-02-16

### Added

- Comprehensive unit test coverage reaching 95%+ across all metrics (#418 tests)
- 64 new unit tests including compile and process_file tests to close coverage gaps
- Stress benchmarks for performance monitoring and regression detection
- Enhanced feature gates for modular compilation and dependency optimization

### Changed

- **Error handling modernized** — Unified error construction patterns across codebase for consistency
- **Clippy lint compliance enforced** — All clippy lints resolved with `unwrap_used` and `expect_used` denied for production readiness
- **Dependencies updated** — All dependencies bumped to latest versions for security and performance
- **Performance optimized** — Error construction patterns modernized for reduced allocation overhead
- Process file functionality split into focused helper functions for maintainability

### Fixed

- **Security hardening** — Addressed all deep-review security findings with enhanced validation
- **Cross-platform support** — Improved logging and platform compatibility
- **License consistency** — Unified license headers across all source files
- 24 unused-result warnings suppressed in tests and benchmarks
- Project name correction in Rust version error messages
- Clippy lints fully resolved across codebase

### Security

- **MEDIUM severity** — Enhanced input validation and path sanitization
- **LOW severity** — Dependency security audit completed with warnings noted
- Hardened security utilities with improved cross-platform support

## [0.0.6] — 2026-02-05

### Added

- New `news_sitemap.rs` generator for generating news sitemaps with comprehensive XML support
- New `tags.rs` generator for enhanced tag management and categorization
- Comprehensive benchmarking suite with `criterion_benchmark.rs` for performance testing
- Enhanced service compiler with improved file processing capabilities

### Changed

- **Navigation system refactored** — Significant improvements to `src/modules/navigation.rs` with enhanced menu generation and hierarchical structure support
- **Service compiler enhanced** — Major updates to `src/compiler/service.rs` with improved file processing loop and performance optimizations
- Library core (`src/lib.rs`) substantially expanded with new functionality and improved documentation
- Updated dependency: comrak from 0.34 to 0.35 for improved Markdown processing
- Updated minimum Rust version requirements and build configuration

### Removed

- Deprecated `src/modules/manifest.rs` — functionality migrated to generators
- Deprecated `src/modules/news_sitemap.rs` — replaced with enhanced generator version
- Deprecated `src/modules/tags.rs` — replaced with enhanced generator version
- Removed obsolete `cname_benchmark.rs` — replaced with comprehensive criterion benchmarks

### Fixed

- Documentation formatting issues in `build.rs` with proper indentation
- Unused import warnings and lint configuration cleanup
- Missing fragment specifier lint warnings resolved

### Security

- Enhanced security review compliance for RFC 9116 standards
- Improved security utilities with updated validation mechanisms

### Migration Guide

If you were using the removed modules:
- Replace `modules::manifest` usage with `generators::manifest`
- Replace `modules::news_sitemap` usage with `generators::news_sitemap`
- Replace `modules::tags` usage with `generators::tags`

The new generators provide enhanced functionality while maintaining backward compatibility for most use cases.

### Performance Improvements

- Navigation generation time significantly reduced through algorithm optimizations
- Enhanced file processing efficiency in the service compiler
- New benchmarking infrastructure for continuous performance monitoring

---

*Engineered with [Euxis](https://euxis.co/) — Enterprise Unified eXecution Intelligence System*

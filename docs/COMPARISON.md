<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Ecosystem comparison

`staticdatagen` is an embeddable Rust **library** for the structured-data
and compilation layer of static websites (HTML pages, RSS 2.0, XML and
Google News sitemaps, `manifest.json`, `robots.txt`, `humans.txt`,
`security.txt`, JSON-LD, Open Graph, Twitter Cards, tag indexes, and
`CNAME`), rather than a standalone CLI site generator. It serves as the
data and artefact engine underneath tools such as Shokunin (`ssg`) and
custom Rust publishing pipelines.

## Comparison matrix

| Project | Role | Primary interface | Structured-data emitters | `#![forbid(unsafe_code)]` | Multilingual content walk |
| :--- | :--- | :--- | :--- | :---: | :---: |
| **`staticdatagen`** | Embeddable Rust library | `staticdatagen::compile` + per-artefact generators | HTML, RSS, sitemap, News sitemap, PWA manifest, `robots.txt`, `humans.txt`, `security.txt`, `CNAME`, tag pages, plaintext | Yes | Yes (preserves locale subdirectories + optional `langweave` `i18n`) |
| **Shokunin (`ssg`)** | Full CLI + library static site generator | CLI (`ssg`) + Rust crate | Built on top of `staticdatagen` and companion crates | Yes | Yes |
| **Zola** | Standalone CLI static site generator | CLI (`zola build`, `zola serve`) | HTML, Sass, Tera templates, Atom/RSS, sitemap, search index | No (binary app with C/FFI deps for Sass/onig) | Yes |
| **Cobalt** | Standalone CLI + library static site generator | CLI (`cobalt build`) + Rust crate | HTML, Liquid templates, RSS, sitemap | Partial | Manual collection layout |
| **`comrak` / `pulldown-cmark` alone** | Markdown parser / HTML renderer | Rust library | Markdown AST and HTML body only (no front matter, feeds, sitemaps, or site files) | No (`comrak` uses Ragel `unsafe` scanners) | Caller builds directory walk |

## Architectural distinction

1. **Library vs CLI application:** Zola and Hugo ship end-user CLIs,
   asset pipelines, and opinionated theme systems. `staticdatagen`
   exposes Rust data structures (`FileData`, `PageData`, `SecurityData`,
   `CnameConfig`, `ManifestConfig`, `HumansConfig`) and modular
   generators so a Rust binary or custom build tool can invoke the full
   `compile()` pipeline or call individual emitters directly.
2. **Single metadata pass:** Front matter (YAML via `noyalib`, TOML, or
   JSON via `metadata-gen`) is extracted once per content file and reused
   across HTML meta tags, RSS feeds, standard and Google News sitemaps,
   PWA manifests, and policy files (`robots.txt`, `humans.txt`,
   `security.txt`), avoiding drift between page markup and crawler feeds.
3. **Supply-chain posture:** Direct dependencies are audited or
   publisher-trusted via `cargo-vet` (`supply-chain/`), XML emission uses
   zero-`unsafe` `oxml`, YAML front matter uses pure-Rust `noyalib`
   (replacing legacy C-FFI `libyml`), and path containment uses
   `euxis-commons::path::safe_join`.

## Choosing the right tool

- Choose **`staticdatagen`** when building a custom static-site tool,
  documentation compiler, or structured-data generator in Rust that needs
  deterministic filesystem output and individually callable metadata
  emitters.
- Choose **`ssg` (Shokunin)**, **Zola**, **Cobalt**, or **Hugo** when you
  want a ready-to-run command-line static site generator with built-in
  CLI scaffolding and live-reload authoring commands.

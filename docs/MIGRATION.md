<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Migration Guide

How to adopt `staticdatagen` from a hand-rolled static pipeline or adapt
existing Rust callers across pre-1.0 behavioural updates.

## 1. From hand-rolled Markdown + XML pipelines

Projects that combine `pulldown-cmark` or `comrak` with manual string
templates for `sitemap.xml`, `rss.xml`, and `<meta>` tags typically read
front matter multiple times and maintain separate URL/escaping rules per
output format.

With `staticdatagen`, point `compile()` at four directories:

```rust,no_run
use staticdatagen::compile;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    compile(
        Path::new("build"),     // scratch build workspace
        Path::new("content"),   // Markdown files with --- / +++ / { front matter
        Path::new("public"),    // final output directory
        Path::new("templates"), // HTML layout templates (e.g. page.html)
    )?;
    Ok(())
}
```

### Mapping front-matter fields

| Hand-rolled concept | `staticdatagen` front-matter key | Output artefacts fed |
| :--- | :--- | :--- |
| Page title | `title` | `<title>`, `og:title`, `twitter:title`, RSS `<item><title>`, tag index |
| Summary / excerpt | `description` | `<meta name="description">`, `og:description`, RSS `<description>`, JSON-LD |
| Canonical URL | `permalink` | `<link rel="canonical">`, `sitemap.xml`, `rss.xml`, `robots.txt` |
| Template filename | `layout` (without `.html`, defaults to `"page"`) | Layout lookup under `templates/<layout>.html` |
| Publication / edit timestamp | `last_modified` (RFC 3339 or RFC 2822) | `sitemap.xml` `<lastmod>`, `news_sitemap.xml` |
| Topic taxonomy | `tags` (comma-separated) | `tags/index.html` and tag archive views |
| Custom domain | `cname` | Root `CNAME` record |

If you only want individual structured-data generators without adopting
`compile()` for your HTML templates, call the generators under
`staticdatagen::generators::{cname, humans, manifest, news_sitemap, tags}`
and `staticdatagen::modules::{navigation, plaintext, robots, security}`
directly.

## 2. Upgrading across `staticdatagen` 0.0.x releases

### Moving to `>= 0.0.32` (strict path containment)

- **What changed:** `utilities::security::sanitize_path`,
  `utilities::write::write_files_to_build_directory`, and
  `utilities::directory::move_output_directory_to` now return `Err` when
  given an absolute path, a path containing `..` that climbs out of its
  trusted root, or disallowed characters, instead of silently stripping
  leading `/` or `..` segments.
- **`models::data::validation::sanitize_path` deprecated:** replace calls
  to `models::data::validation::sanitize_path(untrusted)` with
  `models::data::validation::join_under(trusted_root, untrusted)`.

### Moving to `>= 0.0.31` (HTML attribute quote escaping)

- **What changed:** navigation menus and tag pages escape `"` as
  `&quot;` and `'` as `&#x27;` across titles, tag names, permalinks, and
  filenames. Browsers render identical text; update golden-file tests
  that compare raw HTML bytes on fixtures containing quotes.

### Moving to `>= 0.0.14` (`server` feature is opt-in)

- **What changed:** `staticdatagen::Server` (re-exporting `http-handle`)
  moved out of `default` features so library consumers that only build
  files do not pull an HTTP server dependency.
- **Action:** if your crate imports `staticdatagen::Server`, enable the
  `server` feature explicitly:

```toml
[dependencies]
staticdatagen = { version = "0.0.36", features = ["server"] }
```

## 3. Standalone CLI static site generators

If you want a command-line binary (`build`, `serve`, scaffolding) rather
than a Rust library API:

- Use **Shokunin (`ssg`)** (`cargo install ssg --locked`) if you want a
  CLI static site generator built on the same Rust structured-data stack.
- Use **Zola**, **Cobalt**, or **Hugo** if you need integrated Sass
  compilation, asset fingerprinting, or third-party theme ecosystems out
  of the box.

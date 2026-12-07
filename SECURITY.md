<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :---: |
| 0.0.x (latest release) | Yes |

## Reporting a Vulnerability

Report security vulnerabilities privately through
[GitHub private vulnerability reporting](https://github.com/sebastienrousseau/staticdatagen/security/advisories/new).

Do not open a public issue or pull request for security reports.

Include:

- A description of the vulnerability and its impact.
- Minimal steps or input files to reproduce.
- Affected crate versions and feature flags.
- Any suggested fix or mitigation (optional).

Expect an initial response within 48 hours and a remediation plan within
7 days of confirmation.

## Security Design

`staticdatagen` reads Markdown and front-matter content and writes a
static site tree to disk. Path containment, HTML attribute escaping, and
front-matter/template parsing are the primary security boundaries.

- `#![forbid(unsafe_code)]`: zero `unsafe` blocks, enforced by the
  compiler ([ADR-0001](docs/adr/0001-zero-unsafe-policy.md)).
- `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]`:
  non-test library paths cannot panic via `unwrap` or `expect`.
- Pure-Rust default stack: no C FFI dependencies and no network I/O in
  default builds (the optional `server` feature is off by default).

### Path safety

Every path derived from content, front matter, or site configuration is
joined under its trusted root with `euxis-commons::path::safe_join`
([ADR-0003](docs/adr/0003-path-sanitisation-boundary.md)) and rejected
with an error (never silently rewritten) if it is absolute or climbs
above the root. `utilities::security::sanitize_path` additionally
restricts characters to alphanumerics and `/ . - _`.

`fuzz_path` and `proptest` suites assert two invariants beyond panic
freedom: accepted paths contain no `..` traversal component, and
sanitising an accepted path is idempotent.

### Generated output

Content renders through `staticweaver` layouts, and navigation/tag
generators escape `&`, `<`, `>`, `"`, and `'` via
`metadata_gen::utils::escape_html` so page titles, tag names, and
permalinks cannot break out of HTML attributes.

Raw HTML inside trusted author Markdown bodies passes through by design
(`allow_unsafe_html` in `html-generator`) so authors can embed
`<section>`, `<figure>`, and inline SVG. Untrusted third-party Markdown
must be sanitised before reaching `compile()`;
`utilities::directory::create_comrak_options` uses Comrak's safe mode,
which omits raw HTML.

Directory traversal is sorted with `WalkDir::sort_by_file_name`
([ADR-0002](docs/adr/0002-sorted-directory-walk.md)), producing
byte-identical builds across filesystems.

### Fuzzing

`fuzz/` defines three libFuzzer targets (`fuzz_markdown`, `fuzz_html`,
`fuzz_path`). Continuous coverage-guided fuzzing runs on pull requests
via ClusterFuzzLite (`.clusterfuzzlite/` and `.github/workflows/fuzz.yml`),
and `scripts/fuzz-replay.sh` replays every committed seed and regression
input on every push.

### Supply Chain

- Blocking `cargo-deny` (advisories, licenses, bans, sources) and
  `cargo-audit` checks in CI. Published advisories on direct dependencies
  are constrained in `Cargo.toml` so vulnerable versions cannot resolve.
- Dependency provenance tracked with `cargo-vet` (`supply-chain/`), with
  a CI ratchet preventing `supply-chain/exemptions-baseline.txt` from
  growing.
- Monotonically non-increasing dependency baseline enforced by
  `scripts/dependency-gate.py` and documented in
  [`docs/DEPENDENCIES.md`](docs/DEPENDENCIES.md).
- `Cargo.lock` and `fuzz/Cargo.lock` committed and built with `--locked`
  in CI.
- Third-party GitHub Actions pinned by full commit SHA across workflows,
  ClusterFuzzLite builder image pinned by SHA-256 digest, and OpenSSF
  Scorecard published via `.github/workflows/scorecard.yml`.
- REUSE 3.3 / SPDX licensing verified on every push.

### Commit Integrity

Commits on `main` and release tags are cryptographically signed. The
release-signing public key is published in [`KEYS.asc`](KEYS.asc):

```text
4B7F16C909C7A8EE9BED338A4F047EDF5F90F638
```

Signing key `Sebastien Rousseau <sebastian.rousseau@gmail.com>`,
ed25519, signing-only, expires 2028-08-16. Verify the fingerprint out of
band before trusting it.

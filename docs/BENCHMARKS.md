<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Benchmarks

`staticdatagen` ships three Criterion benchmark suites under
[`benches/`](../benches/), all smoke-tested on every push in CI
(`cargo bench --all-features --locked -- --test`).

## Suites

| Suite | File | What it measures |
| :--- | :--- | :--- |
| End-to-end compile scaling | [`benches/compile_scaling.rs`](../benches/compile_scaling.rs) | `compiler::service::compile` across 12, 50, 200, and 500 Markdown pages |
| Component microbenchmarks | [`benches/criterion_benchmark.rs`](../benches/criterion_benchmark.rs) | Individual generators, metadata extraction, navigation, and path sanitization |
| Stress workloads | [`benches/performance_stress_test.rs`](../benches/performance_stress_test.rs) | Large batch CNAME, tag aggregation, and content transformation throughput |

## End-to-end `compile` scaling

`benches/compile_scaling.rs` generates a synthetic corpus of `N` Markdown
documents in a `tempfile::TempDir`, each carrying realistic YAML front
matter (`title`, `description`, `permalink`, `layout: page`, `author`,
`changefreq`, `tags`) and multi-paragraph Markdown bodies, plus a
matching `templates/page.html` layout.

Two methodological rules prevent false measurements:

1. **Setup is excluded from timing:** writing `N` Markdown source files
   to disk happens inside Criterion's `iter_batched` setup closure
   (`BatchSize::PerIteration`), so only `compile()` itself is timed.
2. **Success is asserted on every iteration:** `assert!(result.is_ok())`
   guards against timing a fast error return (for example a missing
   layout template returning `Err` in microseconds).

### Recorded medians (`compile_scaling`)

Recorded on an Apple Silicon laptop under normal workstation load (load
average ~6; treat as a conservative upper bound rather than an idle-host
peak):

| Corpus size | Execution path | Median wall time | Notes |
| ---: | :--- | ---: | :--- |
| 12 pages | Sequential (calling thread) | 16.1 ms | Below the 24-page `PARALLEL_THRESHOLD`; avoids Rayon pool overhead on small sites |
| 50 pages | Parallel (`rayon`) | 57.4 ms | Cross-core Markdown rendering, metadata generation, and page assembly |
| 200 pages | Parallel (`rayon`) | 241.9 ms | Linear scaling across pages and tag aggregation |
| 500 pages | Parallel (`rayon`) | 811.5 ms | Full 500-page site plus RSS, sitemaps, manifest, navigation, and auxiliary files |

Both sequential and parallel paths emit byte-identical output; the test
`compiler::service::tests::parallel_and_sequential_render_identically`
verifies parity across the 24-page threshold.

## Reproducing locally

Run the full scaling suite:

```bash
cargo bench --bench compile_scaling
```

Run all benchmark suites in smoke-check mode (verifies compilation and a
single execution of every benchmark without full statistical sampling):

```bash
make bench-smoke
```

# POSIX-compatible Makefile for staticdatagen
# Works on macOS, Linux, and WSL without modification.
#
# Usage:
#   make             - run check + clippy + test (fast inner loop)
#   make verify      - single verification gate (every local CI check)
#   make test        - run all tests (all features, locked)
#   make clippy      - run clippy lints, warnings denied
#   make fmt         - check formatting
#   make lint        - docs lint: markdownlint + codespell + REUSE
#   make readme      - verify README.md against README-TEMPLATE.md
#   make links       - check intra-repository Markdown links and anchors
#   make complexity  - enforce per-function and per-file complexity ceilings
#   make deps        - enforce dependency baseline and inventory
#   make features    - check Cargo feature combinations
#   make fuzz-replay - build fuzz targets on stable and replay committed seeds
#   make deny        - cargo-deny supply-chain checks
#   make vet         - cargo-vet provenance check (--locked)
#   make audit       - cargo-audit advisory check
#   make doc         - build documentation with warnings denied
#   make coverage    - line/function coverage via cargo-llvm-cov (nightly)
#   make miri        - run the lib test suite under Miri (nightly)
#   make fuzz        - build every fuzz target and replay corpus (cargo-fuzz)
#   make examples    - run every example to completion
#   make bench-smoke - compile and run each bench once, no measurement
#   make versions    - every version-bearing file agrees with Cargo.toml
#   make demo        - render .github/demo.gif from .github/demo.tape via VHS
#   make sbom        - generate a software bill of materials
#   make clean       - remove build artifacts

.PHONY: all verify check clippy test fmt lint readme links complexity deps features fuzz-replay deny vet audit doc coverage miri fuzz examples bench-smoke versions demo sbom clean

all: check clippy test

verify: fmt clippy test doc lint readme links complexity deps versions features fuzz-replay deny vet audit

check:
	cargo check --all-features --all-targets --locked

clippy:
	cargo clippy --all-features --all-targets --locked -- -D warnings

test:
	cargo test --all-features --locked

fmt:
	cargo fmt --all -- --check

lint:
	npx --yes markdownlint-cli2 "**/*.md" "!target/**" "!fuzz/**" "!node_modules/**" "!.git/**"
	uvx codespell
	uvx --with chardet reuse lint

readme:
	python3 scripts/check-readme.py

links:
	python3 scripts/check-doc-links.py

complexity:
	python3 scripts/complexity-gate.py

deps:
	python3 scripts/dependency-gate.py

features:
	./scripts/check-features.sh

fuzz-replay:
	./scripts/fuzz-replay.sh

deny:
	cargo deny --all-features check

vet:
	cargo vet --locked

audit:
	cargo audit --deny warnings

doc:
	RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --all-features --locked

coverage:
	cargo +nightly llvm-cov --all-features --locked --fail-under-lines 98

MIRIFLAGS_CI = -Zmiri-disable-isolation -Zmiri-tree-borrows

miri:
	MIRIFLAGS="$(MIRIFLAGS_CI)" cargo +nightly miri test models -- --skip proptest
	MIRIFLAGS="$(MIRIFLAGS_CI)" cargo +nightly miri test utilities::element
	MIRIFLAGS="$(MIRIFLAGS_CI)" cargo +nightly miri test utilities::uuid
	MIRIFLAGS="$(MIRIFLAGS_CI)" cargo +nightly miri test locales
	MIRIFLAGS="$(MIRIFLAGS_CI)" cargo +nightly miri test macros::directory
	MIRIFLAGS="$(MIRIFLAGS_CI)" cargo +nightly miri test macros::custom

fuzz:
	cd fuzz && cargo +nightly fuzz build
	cd fuzz && for t in $$(cargo +nightly fuzz list); do \
	  cargo +nightly fuzz run "$$t" -- -runs=0 "corpus/$$t" "regressions/$$t" || exit 1; \
	done

examples:
	@for f in examples/*.rs; do \
	  name=$$(basename "$$f" .rs); \
	  echo "== $$name"; cargo run --quiet --all-features --locked --example "$$name" || exit 1; \
	done

bench-smoke:
	cargo bench --all-features --locked -- --test

versions:
	./scripts/verify-release-versions.sh

demo:
	vhs .github/demo.tape

sbom:
	cargo tree --edges normal --prefix depth --format '{p} {l}' > SBOM.txt
	@echo "SBOM written to SBOM.txt"

clean:
	cargo clean

<!-- SPDX-FileCopyrightText: 2024 - 2026 staticdatagen contributors -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->
<!--
PR description template. Global rule: see ~/Code/AGENTS.md section 4 "PR Descriptions"
and section 3 "Key Release Invariants".
  - Start directly with a two-line BLUF separated by a blank line:
    line 1 begins with "This PR " and states what it does;
    line 2 states why it matters or the outcome.
  - Never use the em dash character in the title or body. Use commas, colons,
    parentheses, or a spaced hyphen instead.
  - Direct, concrete, human prose: no filler, no tool-attribution footer.
-->

This PR announces what it does in one plain line.

State why it matters or the outcome in one plain line.

## Highlights ⭐️

* **Headline**: One or two plain sentences on what changed for the user.
* **Headline**: One or two plain sentences.

## What's Changed

* `type: commit subject` by @sebastienrousseau

## Validation

* `make verify`: result, with test counts.
* `cargo package --list --locked`: clean packaged file list.

## Checksums

SHA-256 of the artifacts produced on this branch:

```text
<sha256>  <artifact-path>
```

**Full Changelog**: https://github.com/sebastienrousseau/staticdatagen/compare/v0.0.34...v0.0.35

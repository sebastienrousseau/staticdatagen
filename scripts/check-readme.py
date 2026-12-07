#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2024 - 2026 staticdatagen contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Verify README.md follows the canonical template (~/Code/README-TEMPLATE.md).

Checks required level-2 headings in exact template order, ensures no
{{UPPER_SNAKE_CASE}} placeholder remains unresolved outside code blocks,
verifies header structure (SPDX comment, centered logo and h1, OpenSSF
Scorecard badge, and .github/demo.gif), and confirms the ecosystem table
lists staticdatagen and its first-party companion crates without duplicates.

Usage: python3 scripts/check-readme.py [README.md]
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

HEADINGS = [
    "Contents",
    "Install",
    "Requirements",
    "Quick Start",
    "The {project} ecosystem",
    "Capabilities at a glance",
    "Ecosystem comparison",
    "Benchmarks",
    "Features",
    "Configuration",
    "Examples",
    "When not to use {project}",
    "Development",
    "Security",
    "Documentation",
    "Stability guarantees",
    "License",
]

# REUSE-IgnoreStart
STRUCTURE = [
    "<!-- SPDX-License-Identifier:",
    '<p align="center">',
    '<h1 align="center">',
    "ossf-scorecard",
    ".github/demo.gif",
]
# REUSE-IgnoreEnd

REQUIRED_ECOSYSTEM_ROWS = {
    "staticdatagen",
    "metadata-gen",
    "html-generator",
    "staticweaver",
    "rss-gen",
    "sitemap-gen",
    "langweave",
    "http-handle",
    "oxml",
    "euxis-commons",
}


def strip_code(text: str) -> str:
    no_fences = re.sub(r"(?ms)^[ \t]*(```|~~~).*?^[ \t]*\1[ \t]*$", "", text)
    return re.sub(r"`[^`\n]*`", "", no_fences)


def problems(text: str) -> list[str]:
    found: list[str] = []
    prose = strip_code(text)
    found += [
        f"unresolved token {tok}"
        for tok in re.findall(r"\{\{\s*[A-Z][A-Z0-9_]*\s*\}\}", prose)
    ]
    h1 = re.search(r'<h1 align="center">([^<]+)</h1>', text)
    if not h1:
        return found + ["centered project <h1> missing"]
    project = h1.group(1).strip()
    want = [h.format(project=project) for h in HEADINGS]
    have = re.findall(r"(?m)^## (.+?)\s*$", text)
    if have != want:
        found += [f"missing heading: {h}" for h in want if h not in have]
        found += [f"unexpected heading: {h}" for h in have if h not in want]
        if set(have) == set(want):
            found.append("headings are out of the template order")
    found += [f"missing structure: {item}" for item in STRUCTURE if item not in text]

    section = re.search(rf"(?ms)^## The {re.escape(project)} ecosystem\s*$(.*?)^## ", text)
    rows = re.findall(r"(?m)^\| (?:\*\*)?\[?`?([a-z0-9-]+)`?\]?", section.group(1)) if section else []
    rows = [r for r in rows if r not in {"component"}]
    missing_rows = sorted(REQUIRED_ECOSYSTEM_ROWS - set(rows))
    found += [f"ecosystem table lacks {name}" for name in missing_rows]
    found += [
        f"ecosystem table lists {name} twice"
        for name in sorted(set(rows))
        if rows.count(name) > 1
    ]
    return found


def main() -> int:
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "README.md"
    text = path.read_text(encoding="utf-8")
    issues = problems(text)
    for issue in issues:
        print(f"FAIL {path}: {issue}")
    if not issues:
        print(f"ok: {path} follows the README template")
    return 1 if issues else 0


if __name__ == "__main__":
    sys.exit(main())

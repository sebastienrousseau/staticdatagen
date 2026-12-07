#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2024 - 2026 staticdatagen contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Verify that every intra-repository Markdown link and anchor resolves.

Checks across every tracked .md file (outside target/, fuzz/, node_modules/):
  * in-page #anchors resolve to a Markdown or HTML heading/anchor in the file
  * relative file paths point to an existing file or directory
  * cross-file path#anchor links resolve to a heading in the target .md file
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKIP = {".git", "target", "node_modules", "fuzz"}


def strip_non_prose(text: str) -> str:
    no_fences = re.sub(r"(?ms)^[ \t]*(```|~~~).*?^[ \t]*\1[ \t]*$", "", text)
    no_comments = re.sub(r"(?s)<!--.*?-->", "", no_fences)
    return re.sub(r"`[^`\n]*`", "", no_comments)


def slugify(heading: str) -> str:
    slug = heading.strip().lower()
    slug = slug.replace("`", "")
    slug = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", slug)
    slug = re.sub(r"<[^>]+>", "", slug)
    slug = re.sub(r"[^\w\s-]", "", slug)
    return re.sub(r"\s+", "-", slug.strip())


def anchors_for(text: str) -> set[str]:
    clean = re.sub(r"(?ms)^[ \t]*(```|~~~).*?^[ \t]*\1[ \t]*$", "", text)
    clean = re.sub(r"(?s)<!--.*?-->", "", clean)
    seen: dict[str, int] = {}
    found: set[str] = set()

    def record(raw: str) -> None:
        base = slugify(raw)
        if not base:
            return
        count = seen.get(base, 0)
        seen[base] = count + 1
        found.add(base if count == 0 else f"{base}-{count}")

    for match in re.finditer(r"(?m)^#{1,6}\s+(.+?)\s*$", clean):
        record(match.group(1))
    for match in re.finditer(r"<h[1-6][^>]*>(.*?)</h[1-6]>", clean, flags=re.I | re.S):
        record(match.group(1))
    for match in re.finditer(r'\bid=["\']([^"\']+)["\']', clean):
        found.add(match.group(1))
    return found


def main() -> int:
    files = sorted(p for p in ROOT.rglob("*.md") if not (SKIP & set(p.parts)))
    cache = {p.resolve(): p.read_text(encoding="utf-8") for p in files}
    heads = {p: anchors_for(t) for p, t in cache.items()}

    problems: list[str] = []
    for path, text in cache.items():
        rel = path.relative_to(ROOT.resolve())
        prose = strip_non_prose(text)
        for match in re.finditer(r"!?\[[^\]]*\]\(([^)\s]+)(?:\s+[\"'][^\"']*[\"'])?\)", prose):
            target = match.group(1)
            if target.startswith(("http://", "https://", "mailto:", "data:")):
                continue
            file_part, _, frag = target.partition("#")
            if not file_part:
                if frag and frag not in heads[path]:
                    problems.append(f"{rel}: missing in-page anchor #{frag}")
                continue
            if file_part.startswith("/") and rel.parts[:2] == ("examples", "content"):
                stem = file_part.strip("/")
                if stem.endswith("/index.html"):
                    stem = stem[: -len("/index.html")]
                dest = (ROOT / "examples" / "content" / f"{stem or 'index'}.md").resolve()
            else:
                dest = (path.parent / file_part).resolve()
            if not dest.exists():
                problems.append(f"{rel}: broken path {file_part}")
            elif frag and dest.suffix == ".md" and dest in heads:
                if frag not in heads[dest]:
                    problems.append(f"{rel}: {file_part} has no heading #{frag}")

    if problems:
        print(f"FAIL: {len(problems)} broken markdown link(s):")
        for item in problems:
            print(f"  {item}")
        return 1
    print(f"ok: all markdown links resolve ({len(files)} files)")
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2024 - 2026 staticdatagen contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Hold production Rust code to the portfolio complexity ceilings (AGENTS.md §0.4).

Per function:
  * Cyclomatic (McCabe) <= 10
  * Cognitive (SonarSource) <= 15
  * Halstead difficulty <= 30
  * Source lines of code (SLOC) <= 60
Per file:
  * Production lines <= 500 (excluding inline #[cfg(test)] modules)

Existing functions and files over a ceiling are recorded in
scripts/complexity-baseline.json. The gate fails if a new offender appears or
a baselined offender gets worse on any metric. `--update` only shrinks or
removes entries (recording improvements) and refuses to add new offenders or
raise existing numbers (AGENTS.md §1.6).

Usage: python3 scripts/complexity-gate.py [--init | --update]
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASELINE = ROOT / "scripts" / "complexity-baseline.json"
CEILINGS = {"cyclomatic": 10, "cognitive": 15, "halstead": 30, "sloc": 60}
FILE_CEILING = 500
TEST_MOD = re.compile(r"#\[cfg\((?:all\()?\s*test\b[^\]]*\]\s*(?:pub\s+)?mod\s+\w+\s*\{")


def tool() -> str:
    found = shutil.which("rust-code-analysis-cli")
    if not found:
        sys.exit(
            "rust-code-analysis-cli is not on PATH; install it with\n"
            "    cargo install rust-code-analysis-cli@0.0.25 --locked"
        )
    return found


def test_ranges(text: str) -> list[tuple[int, int]]:
    """1-based line ranges of inline `#[cfg(test)] mod ... { ... }` blocks."""
    ranges: list[tuple[int, int]] = []
    for match in TEST_MOD.finditer(text):
        depth, idx = 0, match.end() - 1
        while idx < len(text):
            depth += {"{": 1, "}": -1}.get(text[idx], 0)
            if depth == 0:
                break
            idx += 1
        start = text.count("\n", 0, match.start()) + 1
        ranges.append((start, text.count("\n", 0, idx) + 1))
    return ranges


def measure_file(path: Path) -> tuple[dict[str, dict[str, float | int]], int]:
    rel = path.relative_to(ROOT).as_posix()
    text = path.read_text(encoding="utf-8")
    out = subprocess.run(
        [tool(), "-m", "-O", "json", "-p", str(path)],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    skip = test_ranges(text)
    total_lines = text.count("\n") + 1
    test_lines = sum(b - a + 1 for a, b in skip)
    prod_lines = total_lines - test_lines
    funcs: dict[str, dict[str, float | int]] = {}
    seen: dict[str, int] = {}

    def walk(node: dict, scope: list[str]) -> None:
        name = node.get("name") or "?"
        is_fn = node.get("kind") == "function" and name != "<anonymous>"
        if is_fn and not any(a <= node["start_line"] <= b for a, b in skip):
            metrics = node["metrics"]
            qual = "::".join(scope + [name])
            seen[qual] = seen.get(qual, 0) + 1
            suffix = f"#{seen[qual]}" if seen[qual] > 1 else ""
            key = f"{rel}::{qual}{suffix}"
            funcs[key] = {
                "cyclomatic": round(metrics["cyclomatic"]["sum"]),
                "cognitive": round(metrics["cognitive"]["sum"]),
                "halstead": round(metrics["halstead"].get("difficulty") or 0, 1),
                "sloc": round(metrics["loc"]["sloc"]),
                "line": node["start_line"],
            }
        inner = (
            scope + [name]
            if node.get("kind") in ("impl", "trait", "mod", "function") and not is_fn and name != "?"
            else scope
        )
        for child in node.get("spaces", []):
            walk(child, inner)

    walk(json.loads(out), [])
    return funcs, prod_lines


def measure() -> tuple[dict, dict, dict[str, int]]:
    funcs: dict = {}
    files: dict[str, int] = {}
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if path.name == "tests.rs":
            continue
        fn_map, prod_lines = measure_file(path)
        funcs.update(fn_map)
        if prod_lines > FILE_CEILING:
            files[path.relative_to(ROOT).as_posix()] = prod_lines
    offenders = {
        key: {metric: val[metric] for metric in CEILINGS}
        for key, val in funcs.items()
        if any(val[metric] > ceiling for metric, ceiling in CEILINGS.items())
    }
    return funcs, offenders, files


def check(funcs: dict, offenders: dict, files: dict[str, int], base: dict) -> list[str]:
    problems: list[str] = []
    for key, metrics in sorted(offenders.items()):
        where = f"{key} (line {funcs[key]['line']})"
        old = base.get("functions", {}).get(key)
        if old is None:
            over = [f"{m} {metrics[m]} > {CEILINGS[m]}" for m in CEILINGS if metrics[m] > CEILINGS[m]]
            problems.append(f"new offender {where}: {', '.join(over)}")
            continue
        worse = [
            f"{m} {old[m]} -> {metrics[m]}"
            for m in CEILINGS
            if metrics[m] > old[m] and metrics[m] > CEILINGS[m]
        ]
        if worse:
            problems.append(f"regressed {where}: {', '.join(worse)}")
    for path, lines in sorted(files.items()):
        old_lines = base.get("files", {}).get(path)
        if old_lines is None:
            problems.append(f"new file over {FILE_CEILING} production lines: {path} ({lines})")
        elif lines > old_lines:
            problems.append(f"file grew: {path} {old_lines} -> {lines} production lines")
    return problems


def write_baseline(offenders: dict, files: dict[str, int]) -> None:
    payload = {
        "ceilings": {**CEILINGS, "file_prod_lines": FILE_CEILING},
        "functions": offenders,
        "files": files,
    }
    BASELINE.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def main(argv: list[str]) -> int:
    funcs, offenders, files = measure()
    if "--init" in argv and not BASELINE.exists():
        write_baseline(offenders, files)
        print(f"baseline initialized: {len(offenders)} functions, {len(files)} files")
        return 0
    base = json.loads(BASELINE.read_text(encoding="utf-8"))
    if "--update" in argv:
        problems = check(funcs, offenders, files, base)
        if problems:
            for item in problems:
                print(f"FAIL {item}")
            print("refusing --update: fix regressions in code rather than raising the baseline")
            return 1
        shrunk_fns = {
            k: {m: min(v[m], base["functions"][k][m]) for m in CEILINGS}
            for k, v in offenders.items()
            if k in base["functions"]
        }
        shrunk_files = {
            k: min(v, base["files"][k])
            for k, v in files.items()
            if k in base["files"]
        }
        write_baseline(shrunk_fns, shrunk_files)
        print(f"baseline updated: {len(shrunk_fns)} functions, {len(shrunk_files)} files")
        return 0

    problems = check(funcs, offenders, files, base)
    for item in problems:
        print(f"FAIL {item}")
    fixed = sorted(set(base.get("functions", {})) - set(offenders)) + sorted(
        set(base.get("files", {})) - set(files)
    )
    for key in fixed:
        print(f"improved {key}: run `python3 scripts/complexity-gate.py --update` to shrink baseline")
    print(
        f"complexity: {len(funcs)} production functions measured; "
        f"{len(offenders)} over a ceiling (baseline {len(base.get('functions', {}))}); "
        f"{len(files)} files over {FILE_CEILING} production lines (baseline {len(base.get('files', {}))})"
    )
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

#!/usr/bin/env python3
"""Comprueba que los enlaces/recursos relativos de la documentación viva resuelven.

Solo revisa los documentos vivos (raíz + docs/*.md); `docs/historial/` es archivo congelado
y sus enlaces pueden estar rotos a propósito (el contenido se movió de sitio).
Uso: python3 scripts/check_docs_links.py
"""
from __future__ import annotations

import re
import sys
import urllib.parse
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

ROOT_DOCS = [
    "README.md",
    "AGENTS.md",
    "CLAUDE.md",
    "CONTRIBUTING.md",
    "CODE_OF_CONDUCT.md",
    "SECURITY.md",
    "AUTHORS.md",
    "CHANGELOG.md",
    "THIRD-PARTY-NOTICES.md",
]
# `CLAUDE.md` usa la importación `@AGENTS.md` (no es un enlace Markdown): no lleva URLs.

SKIP_PREFIXES = ("http://", "https://", "mailto:", "data:", "javascript:", "#", "tel:")

LINK_RE = re.compile(r"\]\(([^)]+)\)")
IMG_RE = re.compile(r"""<img[^>]+src=["']([^"']+)["']""", re.IGNORECASE)
INLINE_CODE_RE = re.compile(r"`[^`]*`")


def live_docs() -> list[Path]:
    docs = [ROOT / name for name in ROOT_DOCS if (ROOT / name).exists()]
    docs += sorted((ROOT / "docs").glob("*.md"))
    return docs


def targets(line: str) -> list[str]:
    line = INLINE_CODE_RE.sub("", line)
    found = [m.group(1).strip() for m in LINK_RE.finditer(line)]
    found += [m.group(1).strip() for m in IMG_RE.finditer(line)]
    return found


def clean_target(raw: str) -> str:
    raw = raw.strip()
    if raw.startswith("<") and ">" in raw:
        raw = raw[1 : raw.index(">")]
    elif " " in raw:
        raw = raw.split(" ", 1)[0]
    raw = raw.split("#", 1)[0]
    return urllib.parse.unquote(raw)


def check(doc: Path) -> list[str]:
    errors: list[str] = []
    in_fence = False
    for lineno, line in enumerate(doc.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.lstrip()
        if stripped.startswith("```") or stripped.startswith("~~~"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        for raw in targets(line):
            if not raw or raw.startswith(SKIP_PREFIXES):
                continue
            path = clean_target(raw)
            if not path:
                continue
            dest = (doc.parent / path).resolve()
            if not dest.exists():
                errors.append(f"{doc.relative_to(ROOT)}:{lineno}: no existe {raw!r}")
    return errors


def main() -> int:
    docs = live_docs()
    errors: list[str] = []
    for doc in docs:
        errors.extend(check(doc))
    if errors:
        print("Enlaces internos rotos:", file=sys.stderr)
        for err in errors:
            print(f"  {err}", file=sys.stderr)
        return 1
    print(f"Enlaces internos OK ({len(docs)} documentos)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

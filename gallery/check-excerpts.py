#!/usr/bin/env python3
"""Check that every framed excerpt matches the file it was taken from.

An excerpt is a line linking to `path:first-last`, then a code fence. The fence
must hold exactly those lines, byte for byte. A fence of C without such a line
above it is reported too, so nothing gets quoted from memory.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LABEL = re.compile(rb"^\[`([^`:]+):(\d+)(?:-(\d+))?`\]\(([^)#]+)#L(\d+)(?:-L(\d+))?\)")
FENCE = re.compile(rb"^(`{3,})(\w*)$")
SKIP = {"build", "target", ".git"}


def pages():
    for page in sorted(ROOT.rglob("*.md")):
        if not SKIP & set(page.relative_to(ROOT).parts):
            yield page


def check(page):
    lines = page.read_bytes().split(b"\n")
    label, i = None, 0
    while i < len(lines):
        fence = FENCE.match(lines[i])
        if not fence:
            found = LABEL.match(lines[i])
            label = found if found else (label if not lines[i].strip() else None)
            i += 1
            continue
        end = i + 1
        while end < len(lines) and lines[end] != fence[1]:
            end += 1
        where = f"{page.relative_to(ROOT)}:{i + 1}"
        if label:
            path, first, last, target, link_first, link_last = label.groups()
            last, link_last = last or first, link_last or link_first
            source = ROOT / path.decode()
            wanted = source.read_bytes().split(b"\n")[int(first) - 1 : int(last)] if source.is_file() else None
            if wanted is None:
                yield where, f"{path.decode()} does not exist"
            elif lines[i + 1 : end] != wanted:
                yield where, f"does not match {path.decode()}:{first.decode()}-{last.decode()}"
            elif (page.parent / target.decode()).resolve() != source or (link_first, link_last) != (first, last):
                yield where, "the link goes somewhere other than the label says"
            else:
                yield where, None
        elif fence[2] in (b"c", b"h"):
            yield where, "C without a label saying where it is from"
        label, i = None, end + 1


def main():
    results = [r for page in pages() for r in check(page)]
    wrong = [r for r in results if r[1]]
    for where, problem in wrong:
        print(f"{where}: {problem}", file=sys.stderr)
    print(f"{len(results) - len(wrong)} excerpts match their source, {len(wrong)} do not.")
    return bool(wrong)


sys.exit(main())

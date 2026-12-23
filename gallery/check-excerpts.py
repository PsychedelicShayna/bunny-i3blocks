#!/usr/bin/env python3
"""Check that every framed excerpt matches the file it was taken from.

An excerpt is a line linking to `path:first-last`, then a code fence. The fence
must hold exactly those lines, byte for byte. Fenced code without such a line
above it is reported too, so nothing gets quoted from memory, and so is a label
or a fence this script cannot read. It does not look for code shown any other way,
such as <pre>.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LABEL = re.compile(rb"^\[`([^`:]+):(\d+)(?:-(\d+))?`\]\(([^)#]+)#L(\d+)(?:-L(\d+))?\)")
LIKE_A_LABEL = re.compile(rb"\[`[^`]*:\d[\d-]*`\]\(")
CLOSE = re.compile(rb"^ {0,3}(`{3,}|~{3,})[ \t]*\r?$")
FENCE = re.compile(rb"^(`{3,}|~{3,})\s*([^\s`]*)[^`]*$")
NESTED_FENCE = re.compile(rb"^[\s>*+-]+(?:`{3,}|~{3,})")
# Outside the gallery, only commands and settings may go without a label.
NOT_SOURCE = {b"sh", b"ini", b"toml"}
SKIP = {"build", "target", ".git"}
# Shayna's own notes hang here as they are. They quote nothing.
NOTES = ROOT / "shared" / "docs"


def compare(label, quoted, page, root):
    path, first, last, target, link_first, link_last = label.groups()
    last, link_last = last or first, link_last or link_first
    name, source = path.decode(), root / path.decode()
    if not source.is_file():
        return f"{name} does not exist"
    lines = source.read_bytes().removesuffix(b"\n").split(b"\n")
    if not 1 <= int(first) <= int(last) <= len(lines):
        return f"{name} has no lines {int(first)} to {int(last)}"
    if quoted != lines[int(first) - 1 : int(last)]:
        return f"does not match {name}:{int(first)}-{int(last)}"
    if (page.parent / target.decode()).resolve() != source or (link_first, link_last) != (first, last):
        return "the link goes somewhere other than the label says"
    return None


def check(page, root=ROOT):
    """Yield (line number, problem) for every excerpt; the problem is None when it is right."""
    lines = page.read_bytes().split(b"\n")
    in_gallery = page.parent == root / "gallery"
    label, i = None, 0
    while i < len(lines):
        fence = FENCE.match(lines[i])
        if not fence and NESTED_FENCE.match(lines[i]):
            yield i + 1, "a code fence inside something else, where Markdown changes what is shown"
            label, i = None, i + 1
            continue
        if not fence:
            if lines[i].strip():
                if label:
                    yield label_at, "a label with no code under it"
                label, label_at = LABEL.match(lines[i]), i + 1
                if not label and LIKE_A_LABEL.search(lines[i]):
                    yield label_at, "a label this script cannot read"
            i += 1
            continue
        end = i + 1
        while end < len(lines) and not ((close := CLOSE.match(lines[end])) and close[1].startswith(fence[1])):
            end += 1
        if end == len(lines):
            yield i + 1, "a code fence that never closes"
        elif label:
            yield i + 1, compare(label, lines[i + 1 : end], page, root)
        elif in_gallery or fence[2] not in NOT_SOURCE:
            yield i + 1, "code without a label saying where it is from"
        label, i = None, end + 1
    if label:
        yield label_at, "a label with no code under it"


def main():
    pages = (p for p in sorted(ROOT.rglob("*.md")) if not SKIP & set(p.relative_to(ROOT).parts) and NOTES not in p.parents)
    results = [(page.relative_to(ROOT), *r) for page in pages for r in check(page)]
    wrong = [r for r in results if r[2]]
    for page, line, problem in wrong:
        print(f"{page}:{line}: {problem}", file=sys.stderr)
    print(f"{len(results) - len(wrong)} excerpts match their source, {len(wrong)} do not.")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Hang a few crooked frames and see whether check-excerpts.py notices."""

import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("check_excerpts", Path(__file__).with_name("check-excerpts.py"))
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)

GOOD = "[`a.c:1-2`](../a.c#L1-L2) · committed 2026-01-01\n\n```c\none\n\n```\n"


class Frames(unittest.TestCase):
    def problems(self, page, folder="gallery"):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root).resolve()
            (root / folder).mkdir()
            (root / "a.c").write_bytes(b"one\n\nthree\n")
            (root / folder / "README.md").write_bytes(page.encode())
            return [problem for _, problem in checker.check(root / folder / "README.md", root)]

    def crooked(self, page, problem, **where):
        found = self.problems(page, **where)
        self.assertTrue(any(p and problem in p for p in found), found)

    def test_good(self):
        self.assertEqual(self.problems(GOOD + "\n" + GOOD), [None, None])
        self.assertEqual(self.problems("```sh\nmake\n```\n", folder="room"), [])

    def test_wrong_code(self):
        self.crooked(GOOD.replace("one", "two"), "does not match")
        self.crooked(GOOD.replace("one", "one "), "does not match")

    def test_space_after_the_fence(self):
        self.assertEqual(self.problems(GOOD.replace("```c", "```c ") + GOOD), [None, None])
        self.crooked(GOOD.replace("```c", "```c ").replace("one", "two") + GOOD, "does not match")

    def test_a_close_that_does_not_close(self):
        for close in ("    ```", "``` `", "``"):
            self.crooked(GOOD.removesuffix("```\n") + close + "\nwrong\n```\n", "does not match")

    def test_frames_inside_something_else(self):
        self.crooked("> " + GOOD.removesuffix("\n").replace("\n", "\n> ") + "\n", "inside something else")
        self.crooked(GOOD.replace("```", "  ```"), "inside something else")

    def test_other_kinds_of_link(self):
        for label in ("[`a.c:1-2`][a]", "[`a.c:1-2`] (../a.c#L1-L2)", "[`a.c:1–2`](../a.c#L1-L2)"):
            self.crooked(f"{label}\n\n```sh\nwrong\n```\n", "cannot read", folder="room")

    def test_a_label_in_the_middle_of_a_line(self):
        self.crooked("From " + GOOD.replace("```c", "```sh"), "cannot read", folder="room")

    def test_windows_line_endings(self):
        self.crooked(GOOD.replace("\n", "\r\n"), "does not match")

    def test_unreadable_label(self):
        self.crooked(GOOD.replace("#L1-L2", "#L1-2").replace("```c", "```sh"), "cannot read", folder="room")

    def test_lines_that_do_not_exist(self):
        for span in ("3-4", "0-1", "2-1"):
            first, last = span.split("-")
            self.crooked(GOOD.replace("1-2", span).replace("L1-L2", f"L{first}-L{last}"), "has no lines")

    def test_wrong_link(self):
        self.crooked(GOOD.replace("#L1-L2", "#L2-L3"), "somewhere other")

    def test_missing_pieces(self):
        for language in ("python", "rust", ""):
            self.crooked(f"```{language}\nx\n```\n", "without a label", folder="room")
        self.crooked("```\nx\n```\n", "without a label")
        self.crooked(GOOD.removesuffix("```\n"), "never closes")
        self.crooked("[`a.c:1`](../a.c#L1)\n\nNo code.\n", "no code under it")


if __name__ == "__main__":
    unittest.main()

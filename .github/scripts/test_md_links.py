"""Tests for md_links.py."""
import unittest

import md_links as M


def bad(text, rel="ROADMAP.md"):
    return [t for _, t in M.broken(rel, text)]


class Links(unittest.TestCase):
    def test_existing_files_and_anchors_pass(self):
        self.assertEqual(bad("[a](CONTRIBUTING.md) [b](rattle/docs/THREAT_MODEL.md#scope) [c](/README.md)"), [])

    def test_relative_to_the_file(self):
        self.assertEqual(bad("[t](THREAT_MODEL.md)", "rattle/docs/x.md"), [])
        self.assertEqual(bad("[t](THREAT_MODEL.md)"), ["THREAT_MODEL.md"])

    def test_web_mail_anchor_and_code_are_skipped(self):
        text = "[w](https://x.invalid/none.md) [m](mailto:a@b.invalid) [h](#top) `[c](nope.md)`\n```\n[f](nope.md)\n```\n"
        self.assertEqual(bad(text), [])

    def test_titles_and_angle_brackets(self):
        self.assertEqual(bad('[a](nope.md "title") [b](<gone.md>)'), ["nope.md", "gone.md"])

    def test_the_tree_has_no_broken_links(self):
        self.assertEqual(M.main([]), 0)


if __name__ == "__main__":
    unittest.main()

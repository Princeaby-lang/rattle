import unittest

import support_matrix as sm

LEGEND = {"yes": ["Y", "Works"], "plan": ["P", "Planned"]}


def data(cells):
    return {"legend": LEGEND, "grids": [{"id": "g", "title": "T", "columns": ["A", "B"],
                                         "rows": [{"capability": "Runs", "cells": cells}]}]}


class SupportMatrix(unittest.TestCase):
    def test_markdown_and_html_carry_the_same_cells_and_links(self):
        d = data([["yes", "native", 15], ["plan", "", 0]])
        md, page = sm.render(d, "md"), sm.render(d, "html")
        self.assertIn("| **Runs** | [Y native](https://github.com/openrattleorg/rattle/issues/15) | P |", md)
        self.assertIn('<td class="s-yes"><a href="https://github.com/openrattleorg/rattle/issues/15">Y native</a></td><td class="s-plan">P</td>', page)

    def test_a_row_with_the_wrong_width_or_an_unknown_status_is_refused(self):
        with self.assertRaises(ValueError):
            sm.render(data([["yes", "", 0]]), "md")
        with self.assertRaises(ValueError):
            sm.render(data([["yes", "", 0], ["maybe", "", 0]]), "html")

    def test_splice_keeps_text_outside_the_markers(self):
        out = sm.splice(f"a {sm.START}old{sm.END} b", f"{sm.START}new{sm.END}")
        self.assertEqual(out, f"a {sm.START}new{sm.END} b")


if __name__ == "__main__":
    unittest.main()

import unittest

import fork_table as ft


def row(name, ahead, contributors=1, stars=0):
    return {"name": name, "ahead": ahead, "contributors": contributors, "stars": stars}


class ForkTable(unittest.TestCase):
    def test_rank_puts_most_commits_first_then_contributors_then_stars(self):
        rows = ft.rank([row("a/x", 3), row("b/x", 9), row("c/x", 3, 2), row("d/x", 3, 2, 5)])
        self.assertEqual([r["name"] for r in rows], ["b/x", "d/x", "c/x", "a/x"])

    def test_claim_holds_only_when_we_lead(self):
        self.assertEqual(ft.problems([row(ft.OURS, 70), row("o/x", 23)]), [])
        self.assertTrue(ft.problems(ft.rank([row(ft.OURS, 20), row("o/x", 23)])))
        self.assertTrue(ft.problems([]))

    def test_splice_replaces_only_between_markers_and_escapes(self):
        page = f"head {ft.START}old{ft.END} tail"
        out = ft.splice(page, ft.render([row(ft.OURS, 5), row("<b>/x", 1)]))
        self.assertTrue(out.startswith("head ") and out.endswith(" tail"))
        self.assertNotIn("old", out)
        self.assertIn("&lt;b&gt;/x", out)
        self.assertIn('<tr class="ours"><td>1</td>', out)
        self.assertEqual(out.count(ft.START), 1)


if __name__ == "__main__":
    unittest.main()

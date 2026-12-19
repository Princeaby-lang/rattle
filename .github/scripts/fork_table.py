"""Rebuild the site's fork comparison table from the GitHub API.

The page says Open Rattles is the most actively maintained fork of Rattle.
This script keeps that sentence honest: it ranks every fork of
anthropics/rattle by commits on its default branch that upstream lacks,
writes the top rows between the forks markers in the page, and fails
when openrattles/rattle is not first, so the deploy stops instead of
publishing a false claim.

Usage: fork_table.py [PAGE]   (default site/index.html; needs gh, GH_TOKEN)
"""
import html
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UPSTREAM = "anthropics/rattle"
OURS = "openrattles/rattle"
START, END = "<!-- forks:start -->", "<!-- forks:end -->"
TOP = 10


def gh(path):
    out = subprocess.run(["gh", "api", "--paginate", "--slurp", path],
                         check=True, capture_output=True, text=True).stdout
    pages = json.loads(out)
    return [x for page in pages for x in page] if isinstance(pages[0], list) else pages[0]


def measure(fork, upstream_pushed):
    """Commits ahead, distinct authors of them and stars, or None if nothing new."""
    if fork["pushed_at"] <= upstream_pushed:
        return None
    owner, branch = fork["owner"]["login"], fork["default_branch"]
    try:
        cmp = gh(f"repos/{UPSTREAM}/compare/main...{owner}:{fork['name']}:{branch}")
    except subprocess.CalledProcessError:
        return None
    if not cmp["ahead_by"]:
        return None
    authors = {(c.get("author") or {}).get("login") or c["commit"]["author"]["email"]
               for c in cmp["commits"]}
    return {"name": fork["full_name"], "ahead": cmp["ahead_by"],
            "contributors": len(authors), "stars": fork["stargazers_count"]}


def rank(rows):
    return sorted(rows, key=lambda r: (-r["ahead"], -r["contributors"], -r["stars"], r["name"]))


def render(rows):
    lines = [START, "<table class=\"forks\">",
             "<thead><tr><th>#</th><th>Fork</th><th>Commits ahead of upstream</th>"
             "<th>Contributors</th><th>Stars</th></tr></thead>", "<tbody>"]
    for i, r in enumerate(rows, 1):
        name = html.escape(r["name"])
        mine = ' class="ours"' if r["name"] == OURS else ""
        lines.append(f"<tr{mine}><td>{i}</td><td><a href=\"https://github.com/{name}\">{name}</a></td>"
                     f"<td>{r['ahead']}</td><td>{r['contributors']}</td><td>{r['stars']}</td></tr>")
    lines += ["</tbody>", "</table>", END]
    return "\n".join(lines)


def splice(page, table):
    a, b = page.index(START), page.index(END) + len(END)
    return page[:a] + table + page[b:]


def problems(rows):
    if not rows or rows[0]["name"] != OURS:
        lead = rows[0]["name"] if rows else "nobody"
        return [f"{OURS} is not the most active fork ({lead} leads): fix the claim on the page"]
    return []


def main(argv):
    rel = argv[0] if argv else "site/index.html"
    up = gh(f"repos/{UPSTREAM}")
    forks = gh(f"repos/{UPSTREAM}/forks?per_page=100")
    rows = rank([r for f in forks if (r := measure(f, up["pushed_at"]))])[:TOP]
    bad = problems(rows)
    for msg in bad:
        print(f"::error file={rel}::{msg}")
    if bad:
        return 1
    page = ROOT / rel
    page.write_text(splice(page.read_text(encoding="utf-8"), render(rows)), encoding="utf-8")
    print(f"fork-table: {len(forks)} forks, top {len(rows)} written")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

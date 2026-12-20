"""Render the support grid from site/support.json into the site and the README.

One data file, three readers: the web page gets HTML tables; README.md
gets one SVG picture per grid, which shrinks to fit a phone screen
(GitHub scrolls a wide Markdown table sideways and its styles cannot be
changed), with the linked Markdown table folded under it. With --check it only
reports drift, so CI fails when someone edits one copy by hand. 
Usage: support_matrix.py [--check]
"""
import html
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "site/support.json"
ISSUES = "https://github.com/openrattleorg/rattle/issues/"
START, END = "<!-- support:start -->", "<!-- support:end -->"
TARGETS = {"site/index.html": "html", "README.md": "md"}
FILL = {"yes": "#d3efd6", "dev": "#fbefc0", "plan": "#ead9c6", "research": "#e6dcf3"}
FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
HEAD_W, COL_W, LINE, PAD = 230, 128, 17, 9


def svg_path(grid):
    return f"site/support-{grid['id']}.svg"


def wrap(text, width):
    """Greedy word wrap by character count; SVG text has no wrapping of its own."""
    lines, line = [], ""
    for word in text.split():
        if line and len(line) + 1 + len(word) > width:
            lines.append(line)
            line = word
        else:
            line = f"{line} {word}".strip()
    return lines + [line] if line else lines


def render_svg(legend, grid):
    """One grid as a standalone SVG, sized by its content and scaled by the reader."""
    cols = grid["columns"]
    width = HEAD_W + COL_W * len(cols)
    out, y = [], 0

    def text_lines(x, top, lines, weight=400):
        for i, line in enumerate(lines):
            out.append(f'<text x="{x}" y="{top + PAD + 13 + i * LINE}" font-weight="{weight}">{html.escape(line)}</text>')

    heads = [wrap(c, 15) for c in cols]
    head_h = max(map(len, heads)) * LINE + 2 * PAD
    for i, lines in enumerate(heads):
        text_lines(HEAD_W + i * COL_W + PAD, head_h - 2 * PAD - len(lines) * LINE + PAD, lines, 700)
    y = head_h
    out.append(f'<rect x="0" y="{y - 2}" width="{width}" height="2" fill="#000"/>')
    for row in grid["rows"]:
        cells = [[legend[s][1]] + wrap(note, 15) for s, note, _ in row["cells"]]
        name = wrap(row["capability"], 28)
        h = max(len(name), *map(len, cells)) * LINE + 2 * PAD
        text_lines(PAD, y, name, 700)
        for i, ((status, _, _), lines) in enumerate(zip(row["cells"], cells)):
            x = HEAD_W + i * COL_W
            out.append(f'<rect x="{x + 1}" y="{y + 1}" width="{COL_W - 2}" height="{h - 2}" fill="{FILL[status]}"/>')
            text_lines(x + PAD, y, lines[:1], 700)
            text_lines(x + PAD, y + LINE, lines[1:])
        y += h
    title = html.escape(grid["title"])
    return "\n".join([
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {y}" width="{width}" height="{y}" role="img" aria-label="{title}">',
        f"<title>{title}</title>",
        f'<rect width="{width}" height="{y}" fill="#fff"/>',
        f'<g font-family="{FONT}" font-size="14" fill="#1a1a1a">',
        *out, "</g>", "</svg>", ""])


def cell_text(legend, cell, fmt):
    status, note, issue = cell
    icon = legend[status][0]
    text = f"{icon} {note}".strip() if note else icon
    if fmt == "html":
        text = html.escape(text)
        return f'<a href="{ISSUES}{issue}">{text}</a>' if issue else text
    return f"[{text}]({ISSUES}{issue})" if issue else text


def legend_line(legend, fmt):
    parts = [f"{icon} {words}" for icon, words in legend.values()]
    text = " · ".join(parts)
    return f'<p class="legend">{html.escape(text)}</p>' if fmt == "html" else text


def render(data, fmt):
    legend = data["legend"]
    out = [START]
    if fmt == "md":
        out.append("")
    out.append(legend_line(legend, fmt))
    for grid in data["grids"]:
        width = len(grid["columns"])
        for row in grid["rows"]:
            if len(row["cells"]) != width:
                raise ValueError(f"{grid['id']}: '{row['capability']}' has {len(row['cells'])} cells, not {width}")
            for status, _, _ in row["cells"]:
                if status not in legend:
                    raise ValueError(f"{grid['id']}: unknown status {status!r}")
        if fmt == "html":
            out.append(f"<h3>{html.escape(grid['title'])}</h3>")
            out.append('<div class="scroll"><table class="support">')
            heads = "".join(f"<th>{html.escape(c)}</th>" for c in grid["columns"])
            out.append(f"<thead><tr><th></th>{heads}</tr></thead><tbody>")
            for row in grid["rows"]:
                cells = "".join(f'<td class="s-{c[0]}">{cell_text(legend, c, fmt)}</td>' for c in row["cells"])
                out.append(f"<tr><th>{html.escape(row['capability'])}</th>{cells}</tr>")
            out.append("</tbody></table></div>")
        else:
            alt = html.escape(grid["title"])
            out += ["", f"**{grid['title']}**", "",
                    f'<a href="{svg_path(grid)}"><img src="{svg_path(grid)}" alt="{alt}" width="100%"></a>',
                    "", "<details><summary>The same grid, with a link to each tracking issue</summary>", ""]
            out.append("| | " + " | ".join(grid["columns"]) + " |")
            out.append("|---" * (width + 1) + "|")
            for row in grid["rows"]:
                cells = " | ".join(cell_text(legend, c, fmt) for c in row["cells"])
                out.append(f"| **{row['capability']}** | {cells} |")
            out += ["", "</details>"]
    if fmt == "md":
        out.append("")
    out.append(END)
    return "\n".join(out)


def splice(text, block):
    a, b = text.index(START), text.index(END) + len(END)
    return text[:a] + block + text[b:]


def main(argv):
    check = "--check" in argv
    data = json.loads(DATA.read_text(encoding="utf-8"))
    stale = []
    wanted = {rel: (lambda rel=rel, fmt=fmt: splice((ROOT / rel).read_text(encoding="utf-8"), render(data, fmt)))
              for rel, fmt in TARGETS.items()}
    for grid in data["grids"]:
        wanted[svg_path(grid)] = lambda grid=grid: render_svg(data["legend"], grid)
    for rel, make in wanted.items():
        path = ROOT / rel
        old = path.read_text(encoding="utf-8") if path.exists() else None
        new = make()
        if new != old:
            stale.append(rel)
            if not check:
                path.write_text(new, encoding="utf-8")
    if check:
        for rel in stale:
            print(f"::error file={rel}::support grid differs from site/support.json; run .github/scripts/support_matrix.py")
        return 1 if stale else 0
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

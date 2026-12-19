#!/usr/bin/env python3
"""Fail a PR that touches the trusted base without saying why the change is sound.

The trusted paths are the patterns in .github/CODEOWNERS other than `*`.
A PR that changes a file under one of them must have a `## Soundness`
section in its description with some text that is not a template comment.

CI runs this from the base branch's checkout, so a PR is judged by the
script and the CODEOWNERS list it would change, never by its own copies.

Usage: trusted_base.py BASE_REV HEAD_REV   (PR body in $PR_BODY)
       trusted_base.py --paths FILE...     (print the trusted ones; for tests)
"""
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# The only pattern forms trusted() understands. Anything else would match
# nothing and silently leave its paths untrusted, so it is refused.
FORMS = (
    re.compile(r"^/[^*?\[\]]+/$"),      # /dir/
    re.compile(r"^/[^*?\[\]]*[^/]$"),   # /file
    re.compile(r"^\*\*/[^*?\[\]/]+/?$"),  # **/name or **/dir/
)


class BadPattern(ValueError):
    pass


def patterns(text=None):
    if text is None:
        text = (ROOT / ".github/CODEOWNERS").read_text()
    out = []
    for n, line in enumerate(text.splitlines(), 1):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        pat = line.split()[0]
        if pat == "*":
            continue
        if not any(form.match(pat) for form in FORMS):
            raise BadPattern(f"CODEOWNERS line {n}: {pat!r} is not /dir/, /file or **/name")
        out.append(pat)
    return out


def trusted(path, pats):
    for pat in pats:
        if pat.startswith("**/"):
            part = pat[3:]
            if part.endswith("/"):
                if ("/" + path).find("/" + part) >= 0:
                    return True
            elif path == part or path.endswith("/" + part):
                return True
        elif pat.endswith("/"):
            if path.startswith(pat[1:]):
                return True
        elif path == pat[1:]:
            return True
    return False


def soundness_text(body):
    body = re.sub(r"<!--.*?-->", "", body or "", flags=re.S)
    m = re.search(r"^##\s+Soundness\s*$(.*?)(?=^##\s|\Z)", body, flags=re.M | re.S | re.I)
    return m.group(1).strip() if m else ""


def main(argv):
    try:
        pats = patterns()
    except BadPattern as e:
        print(f"::error file=.github/CODEOWNERS::{e}")
        return 2
    if argv[:1] == ["--paths"]:
        for p in argv[1:]:
            if trusted(p, pats):
                print(p)
        return 0
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    diff = subprocess.run(
        ["git", "diff", "--name-only", "-z", "--no-renames", f"{argv[0]}...{argv[1]}"],
        cwd=ROOT, check=True, capture_output=True, text=True).stdout
    files = [f for f in diff.split("\0") if f]
    hit = [f for f in files if trusted(f, pats)]
    print(f"trusted-base: {len(files)} files changed, {len(hit)} in the trusted base")
    if not hit:
        return 0
    for f in hit[:50]:
        print(f"  {f}")
    if len(hit) > 50:
        print(f"  ... and {len(hit) - 50} more")
    if soundness_text(os.environ.get("PR_BODY", "")):
        print("trusted-base: the PR explains why the change is sound")
        return 0
    print("::error::This PR changes the trusted base. Add a `## Soundness` section to the PR "
          "description saying why the change is sound (see CONTRIBUTING.md, The trusted base).")
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

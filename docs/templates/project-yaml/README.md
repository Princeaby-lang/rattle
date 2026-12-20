# Project YAML templates

Blank copies of the YAML documents this repository keeps at its root
(`TODO.yaml`, `MISTAKES.yaml`, `REDTEST-CHECKLIST.yaml` and the rest). They
are for **your** project: an app, library or tool written in Rattle. Our own
filled copies sit at the root of this repository, so you can see each one in
use.

## For the human

You need not copy anything: the first `antt check` of a project inside a git
repository writes any of these files that are missing to the repository root,
and never overwrites one you already have. Set `ANTT_NO_PROJECT_YAML=1` to stop
it. Or copy this folder's YAML files into the root yourself and hand them to
your coding agent. You fill nothing in yourself. Delete any file you do not
want; none depends on another except where a row cites a key.

## For the agent

You own these files for your project. Fill them from your own repository, never
from ours: our rows describe the Rattle compiler and proof checker, not your app.

1. If `antt check` has not already written them, copy every `*.yaml` here to
   your repository root. Keep `schema:` and
   `document:` as they are; tools key on them.
2. Fill `DOCUMENTATION.yaml` first: list every root document you keep.
3. Build `REDTEST-CHECKLIST.yaml` from `git ls-files`. Every tracked file lands
   in exactly one class. Write a small generator with a `--check` mode, commit
   it beside the checklist and run the check in CI, as
   `.github/scripts/redtest_checklist.py` does here. The `skills/redtest`
   skill in this repository is the procedure.
4. List every feature in `FUNCTIONALITY-CHECKLIST.yaml`, Yes or No, next to
   what your reference has. A missing feature is a No row there, never a
   TODO row; copy `.github/scripts/functionality_checklist.py` to check it.
5. Add a `TODO.yaml` row for each piece of open work, with a command that
   succeeds once the work is done.
6. When a bug is fixed, add a `MISTAKES.yaml` lesson and name the test, gate
   or workflow that fails if it comes back. A lesson with no check does not
   stop the next agent. Copy `.github/scripts/mistakes.py` from this
   repository and run it in CI: it fails when a lesson has no guard, when a
   guard file or test is gone, and when a `Mistake: KEY` commit trailer has
   no lesson (`--add-stubs` writes a TODO lesson for you to fill).
7. Record `/optimize` rulings (see `skills/optimize`) in `OPTIMIZE.yaml`,
   one final status each: implemented, kept or rejected.
8. Keep only open items. Delete a TODO row, audit finding or question once it
   is done, and let git history keep the record.
9. Tell your user what you filled and what you left open.

Each file opens with comments saying what goes in it. Lines starting with `#`
are guidance; delete them once the file is filled, if you like.

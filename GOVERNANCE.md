# How Open Rattle is run

Open Rattle has one lead maintainer today, [@noler-projects](https://github.com/noler-projects). This file says how decisions are made now and how that changes as more people join. It is short on purpose: we add rules when there are people to use them.

## Decisions now

| Question | Who decides | How |
|---|---|---|
| Does a PR merge? | The merge bot, for PRs touching only open paths; otherwise a maintainer of that area (MAINTAINERS) | Bot: CI green and [automerge_gate.py](.github/scripts/automerge_gate.py) clean. Maintainer: review on the PR, CI green; the lead for areas with nobody else |
| Does an RFC get accepted? | The lead, after comments on the PR | [rfcs/README.md](rfcs/README.md) |
| Does a trusted-base change merge? | The lead, with a written soundness argument | [CONTRIBUTING.md](CONTRIBUTING.md), "trusted base" |
| Project direction and the roadmap | The lead, in the open | [ROADMAP.md](ROADMAP.md) and its tracking issues |

The lead's own changes go through PRs and CI like anyone else's.

## Becoming a reviewer, then a maintainer

| Step | How you get there |
|---|---|
| Contributor | Your first merged PR |
| Reviewer (`R:` in MAINTAINERS) | Several merged PRs in an area and some useful reviews there. Open a PR adding yourself; the area's maintainer approves it |
| Maintainer (`M:`) | Months as a reviewer, with sound judgement on what merges. The lead and that area's maintainers approve it; you get merge rights for that area |

AI agents can contribute, but `R:` and `M:` lines name people. A person answers for what they approve.

## Disagreements

Talk it through on the issue or PR. If that does not settle it, the area's maintainer decides; for the trusted base, the lead. The lead can be overruled only by the lead changing their mind, so make your case in writing.

## If the lead is away

If the lead is silent for 30 days, maintainers of an area may keep merging green PRs in their area. If nobody else has merge rights, the project is stalled, and the Apache 2.0 license lets anyone carry the work on. We would rather it went on here: becoming a maintainer (above) is how you prevent that.

## Changing this file

By PR, decided by the lead. When there are three or more maintainers, this file will move to decision by consensus of the maintainers, as Rust's teams and the Linux subsystems do.

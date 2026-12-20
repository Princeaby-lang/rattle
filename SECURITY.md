# Security and soundness

For a proof assistant, the worst bug is a soundness bug: AnTT says something is proved when it is not. We treat those as security issues.

## What counts

- AnTT admits a false theorem, or a proof that should fail.
- The cache reuses a result it should have checked again, so a broken proof passes.
- A bug in the trusted base (see [CONTRIBUTING.md](CONTRIBUTING.md#the-trusted-base)) that could make a check pass wrongly.
- A Rattle program whose proved property does not hold when it runs.
- Ordinary security bugs too, such as a crash or code execution caused by reading a crafted file.

## How to report

Report it privately: open a [security advisory](https://github.com/openrattleorg/rattle/security/advisories/new) on this repository. Please include the smallest input you can that shows the bug, the commit you used, and your platform.

Please don't open a public issue or pull request for a soundness bug before we have had a chance to look at it. We'll reply within a week, work on a fix with you, and credit you unless you'd rather not be named.

## Bugs that are also upstream

Most of this code comes from [anthropics/rattle](https://github.com/anthropics/rattle), so a bug here is often a bug there too. Reports of upstream bugs are welcome here. We'll fix them in this fork, and forward them to Anthropic if and when upstream accepts reports.

Reports may come from people, from AI agents, or from both working together. Please say which, as for any contribution.

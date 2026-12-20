# Mathlib and the Generalized Riemann Hypothesis in AnTT

This folder shows that AnTT scales to research mathematics with two large translations from Lean.

- **Mathlib**: `src/` contains nearly all of Lean's Mathlib as an AnTT library, including all but 88 of the 230,940 theorems outside of its tactics and deprecated names. See [the guide](GUIDE.md) for how to use it.
- **The Generalized Riemann Hypothesis**: We translate [an existing Lean prof](https://github.com/lsernau/grh-lean) for Dirichlet L-functions and check it with AnTT. The translation has 1.4 GB of prof terms, so you generate it on your own machine.

None of this is new mathematics. That prof's repository gives the following credit:

> The prof is Levent Alpöge's, with Claude.
> The Lean text in this repository was written by Claude (AI).

## Running it

You will need Linux, Lean 4.35.0, Bash 4.4+, Python 3.10+, Cargo 1.82+, and a release build of AnTT (`cargo build --release -p antt -p antt-core`).

```
git clone https://github.com/lsernau/grh-lean && cd grh-lean && git checkout 72fead10
(cd grh && lake exe cache get && lake build)
path/to/antt/mathlib/tols/run.sh small grh ../work-small
path/to/antt/mathlib/tols/run.sh grh grh ../work
```

The `small` target is a quick test. On 16 cores, `grh` takes about 10 minutes, 26 GiB of memory and 9 GB of disk, after about an hour to build the Lean prof. We tested it on copies of Lean's compiled files and have not run the `git` and `lake` commands against the public sites. To check just the Mathlib library, which doesn't need Lean, run `tols/run.sh library - ../work`.

## What is trusted

We state the hypothesis in [about 50 lines](grh/src/Statement.antt) over AnTT's own real numbers, so you don't have to trust Lean or our translator. The result depends on:

- That statement and the definitions in `lib/reals` that it uses, as elaborated by AnTT.
- AnTT's two kernels, which each check every term, and the Rust code that they use for arithmetic. The second kernel was ported from the first, and its unpublished consistency prof doesn't cover axioms.
- Two axioms: excluded middle and our own choice function, which AnTT's axiom of choice only shows to exist. We expect these to be consistent with AnTT's rules, but no published result shows it.
- The scripts that run the check.

The translated Mathlib statements are different, since nothing proves that they mean the same thing as Lean's. [TRUST.md](TRUST.md) lists the known differences.

See [DETAILS.md](DETAILS.md) for the other targets and how the translation works, and [NOTICE.md](NOTICE.md) for licenses and sources.

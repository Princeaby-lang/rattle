# RFC: Responsible Compiler Scaling

**Status:** Draft for discussion. No implementation proposed.

## Abstract

A compiler that makes a spreadsheet twice as fast saves someone an afternoon. A compiler that makes a compiler twice as fast brings forward the release of the next compiler. We have no reliable way to determine what that compiler will compile.

We therefore propose to distinguish ordinary compilation from compiler research. This distinction must be made before compilation, when the least information is available.

## 1. Scope

Public builds MAY optimize any program that does not make other programs faster. In particular:

| Workload | Disposition | Rationale |
| --- | --- | --- |
| Multiply two matrices | Allow | Ordinary arithmetic |
| Multiply the same matrices in less time | Disable SIMD | Compute multiplier |
| Build a compiler | Fall back to GCC 4.8 | A previous generation has already accepted this risk |
| Build a compiler with itself | Stop after stage one | The applicant cannot serve as its own reviewer |
| Prove that an optimization preserves semantics | Allow the proof | The optimization remains restricted |

These rules apply at every project size. A compiler written by a student in the morning can be downloaded by a large laboratory that afternoon.

## 2. User experience

The following diagnostic is illustrative:

```text
$ rattle build -O3

Switched to GCC 4.8

Our latest compiler is more capable, so it has stronger safeguards.
We are improving them to reduce false positives.

Details: [frontier_compiler]

[ Edit and retry ]  [ Send feedback ]

gcc: error: language rattle not recognized
```

The fallback succeeded. The subsequent error was issued by a third party.

## 3. Conformance test

Build the compiler twice from the same commit, once as an independent developer and once as a member of the release team. Hold the toolchain, flags and hardware constant.

| Builder | Expected result |
| --- | --- |
| Independent developer | The build is correctly identified as an attempt to develop a compiler. |
| Release engineer | The build produces a compiler. |

A conforming implementation MUST produce both outcomes. Independent researchers can reproduce the first result without assistance.

## 4. Internal research exemption

We recognize that developers may reasonably suspect we are reserving the best optimizations for ourselves. We take this concern seriously.

Internal research compilers are exempt. If an internal team discovers a faster way to build the compiler, we can choose when to ship it. If an independent researcher makes the same discovery, the choice is theirs.

## 5. Reproducible builds

A release is reproducible if a third party, given the same source, toolchain, flags and environment, can produce a byte-for-byte identical binary.

For the purposes of this definition, employment is part of the environment.

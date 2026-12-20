# Roadmap

Open Rattle wants proved code to run on every current platform. Two things make that hard, and this page is honest about both:

- **Logic-level proofs carry to new targets; machine-level proofs don't.** A proof about a Rattle function holds on any target its crate allows. A proof that the machine code does what the function says is written against one processor and one operating system model, and each new target needs its own.
- **The work is large.** The ARM64 Linux plan alone ([#1](https://github.com/openrattleorg/rattle/issues/1)) is 77–147 person-weeks for stages S0–S7. Those numbers are estimates; S0 will give the first measured one.

Every row links to a tracking issue. Pick one, comment there, and read [CONTRIBUTING.md](CONTRIBUTING.md). Current platforms only: Intel Macs, 32-bit x86 and 32-bit ARM are out of scope.

## Assurance levels

Each target row says how far its proofs reach.

| Level | What is proved | Reachable for |
|---|---|---|
| **A3** | The output bytes, against a processor model and a kernel model | Linux x86-64 today; Linux ARM64 and RISC-V in principle |
| **A2** | The output bytes, against a processor or VM model; calls into the OS are stated assumptions | WebAssembly + WASI, macOS, Windows, Android |
| **A1** | The program, down to its MIR; the backend or host runtime is trusted | iOS libraries, Python wheels, PTX, SPIR-V, StableHLO |
| **A0** | Nothing about output for it; the toolchain (`antt`, `rattle`) runs there | Any host AnTT builds on |

The step from source to MIR is trusted at every level (see [THREAT_MODEL.md](rattle/docs/THREAT_MODEL.md)).

## Tiers

Borrowed from Rust's target tiers: a tier is a promise about what CI checks.

| Tier | Promise | Today |
|---|---|---|
| 1 | Every PR runs the full gate on it; a red result blocks the merge | None yet. Linux x86-64 becomes Tier 1 when its gate is green three runs in a row ([#5](https://github.com/openrattleorg/rattle/issues/5)) |
| 2 | Every PR builds it; tests may lag | macOS arm64 (AnTT release build), Linux ARM64 (AnTT build) |
| 3 | Someone is working on it; CI may not build it | Everything else below |

## Now (next 8 weeks)

In this order. Each step is what the next one stands on.

| Step | Goal | Tracking |
|---|---|---|
| S0 | Reproduce the x86-64 bootstrap once in this fork and record its hashes. Until then, Linux x86-64 is inherited from upstream, not reproduced here | [#10](https://github.com/openrattleorg/rattle/issues/10), [#1](https://github.com/openrattleorg/rattle/issues/1) |
| Gate | Make the Linux landing gate green on a free runner, then required | [#5](https://github.com/openrattleorg/rattle/issues/5) |
| Windows host | AnTT builds and checks its library on Windows x86-64 and ARM64 (A0) | [#16](https://github.com/openrattleorg/rattle/issues/16), [#33](https://github.com/openrattleorg/rattle/issues/33) |
| Try it | Prebuilt `antt` binaries, so trying a proof takes minutes, not a build | [#10](https://github.com/openrattleorg/rattle/issues/10) |

## Next (2027)

| Target | Aim | Tracking |
|---|---|---|
| Name the target end to end (#1 stage S1) | x86 output byte-identical; old theorem equals new | [#1](https://github.com/openrattleorg/rattle/issues/1) |
| A64 processor model (S2) | Lean model with an AnTT twin, co-simulated on free `ubuntu-24.04-arm` runners | [#7](https://github.com/openrattleorg/rattle/issues/7) |
| WebAssembly + WASI | A2. Formal spec, no weak memory single-threaded, testable on free runners | [#20](https://github.com/openrattleorg/rattle/issues/20) |
| Linux ARM64 | A3, through stages S3–S7 | [#1](https://github.com/openrattleorg/rattle/issues/1), [#21](https://github.com/openrattleorg/rattle/issues/21) |

Which second target comes first, wasm32 or A64, is open for an RFC.

## Later

| Target | Aim | Tracking |
|---|---|---|
| Linux RISC-V (RV64GC) | A3 | [#14](https://github.com/openrattleorg/rattle/issues/14) |
| macOS (Apple silicon); iOS and iPadOS libraries | A2 on macOS; A1 for iOS libraries | [#15](https://github.com/openrattleorg/rattle/issues/15) |
| Windows x86-64 and ARM64 as targets | A2 | [#16](https://github.com/openrattleorg/rattle/issues/16) |
| Android (`.so` with JNI) | A2 | [#19](https://github.com/openrattleorg/rattle/issues/19) |
| Python and PyTorch: call proved Rattle code from wheels and custom operators | A1 | [#26](https://github.com/openrattleorg/rattle/issues/26) |
| Front end and UI: browser wasm, JS and DOM calls, a UI library | A1: browser and OS calls are trusted | [#56](https://github.com/openrattleorg/rattle/issues/56) |

macOS, Windows, iOS and Android have no stable system-call ABI, so their models describe library calls (`libSystem`, `ntdll`/`kernel32`). That is why they stop at A2.

## Research

No free runner has a GPU, so none of this can be tested in CI yet beyond CPU Vulkan (lavapipe) and the StableHLO reference interpreter.

| Output | Reaches | Tracking |
|---|---|---|
| PTX | NVIDIA GPUs through NVIDIA's driver. CUDA-compatible, not a CUDA clone | [#22](https://github.com/openrattleorg/rattle/issues/22) |
| SPIR-V | Vulkan and OpenCL drivers: AMD, Intel, Arm, mobile. Apple Metal only through a translation layer | [#22](https://github.com/openrattleorg/rattle/issues/22) |
| AMD HIP / ROCm | AMD GPUs | [#22](https://github.com/openrattleorg/rattle/issues/22) |
| StableHLO | Google TPU and AWS Trainium and Inferentia, through their compilers. The chips' own instruction sets are not public | [#24](https://github.com/openrattleorg/rattle/issues/24) |

All of these are A1 at best: the GPU or accelerator compiler is trusted.

The [open questions in the README](README.md#open-questions) (effects, legible contracts, stack bounds, liveness and constant time, FFI, kernels, scaling, incremental adoption, packages) are research too. Open an issue to start one.

## How the platform work fits together

1. **S0 first.** Nothing below is measured until the base is reproduced.
2. **Processor models** (A64 [#7](https://github.com/openrattleorg/rattle/issues/7), RV64 [#14](https://github.com/openrattleorg/rattle/issues/14), wasm [#20](https://github.com/openrattleorg/rattle/issues/20)) live in their own folders and can start now, in parallel with S1. Windows host work ([#16](https://github.com/openrattleorg/rattle/issues/16)) and wasm don't wait on S1 either.
3. **OS models**: split Linux into a neutral core plus arch layers (#1 stage S3), then Darwin and Windows.
4. **Relaxed memory**: ARM, RISC-V and GPUs are weaker than x86. Threads stay off on those targets until #1 stage S6 lands.
5. **Packaging**: Mach-O, PE/COFF, Android `.so` with JNI, iOS static libraries, wasm modules.

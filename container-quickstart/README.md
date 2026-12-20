# Rattle Container Quickstart

A ready-made dev container for trying Rattle on machines that aren't x86-64 Linux, such as Apple Silicon Macs, Intel Macs and Windows (Docker Desktop). It has two sample programs. The container builds Rattle at commit `3237c14` ("Initial release", 17 Dec 2026).

> Rattle is a research preview: unmaintained, not security audited, and not for production.

## Why a container?

Rattle only supports **x86-64 Linux with AVX2**. Its compiler is itself an x86-64 Linux binary, so it can't run natively on macOS. The dev container runs `linux/amd64` Ubuntu, which Docker Desktop on Apple Silicon emulates with Rosetta. Rosetta provides AVX2, so that works, but AVX-512 is missing, so the AVX-512 demos (such as zlib's assembly variant) won't run.

## Requirements

- Docker Desktop with **Rosetta for x86/amd64 emulation** turned on (Settings > General), and **about 32 GiB of memory** for the VM (Settings > Resources). The compiler bootstrap asks for 32 GiB, and everyday builds ask for 16 GiB.
- **About 15 GB of free disk** for the toolchain, the build stages and the Bazel cache (all kept in Docker volumes).
- VS Code with the Dev Containers extension, or the `devcontainer` CLI.

## Getting started

1. Open this `container-quickstart/` folder (not the repo root) in VS Code and choose **Reopen in Container**. Creating the container clones Rattle at the pinned commit into the `rattle-toolchain` volume (about 1 GB).
2. Build the compiler once, in the container's terminal:

   ```sh
   scripts/setup-rattle.sh
   ```

   Upstream says this takes 4 to 6 hours on 12 native x86 cores. On an M4 Pro (14 cores, 35 GiB for Docker) under Rosetta it took 2 h 47 m. It builds AnTT with Cargo, uses AnTT to build a first compiler, then has the compiler rebuild itself until two O3 builds match byte for byte. The log goes to `/opt/rattle/bootstrap.log`. The result lives in a volume, so you only do this once per machine.
3. Run the samples:

   ```sh
   bazel run //hello          # proves the program safe, builds it and prints a greeting
   bazel run //verified_max   # checks a hand-written proof of a contract, then runs
   ```

   The first build also checks Rattle's logic and standard library, which took about 4.5 minutes on the M4 Pro. After that, `verified_max` builds in about 12 seconds.

   To watch the prover catch a bug, swap the branches in `max` (`if x < y { x } else { y }`). The build fails with a counterexample: x = 0, y = 2 returns 0, but the contract requires 2.

## What's here

| Path | What it is |
|---|---|
| `hello/` | Hello world. `main` prints, which is IO, so it is marked `#[unconfined]`. |
| `verified_max/` | `max` with an `ensures` contract (`src/`), the spec it refers to (`specs/`, in AnTT) and the proof (`proofs/`). Change `max` to return `x`, and the build fails. |
| `MODULE.bazel` | Uses Rattle from `/opt/rattle/rattle`, like the repo's `tests/outside` example. |
| `.devcontainer/` | The amd64 image (gcc, GNU tools, rustup, Bazelisk) and three named volumes: toolchain, rustup and Bazel cache. |
| `scripts/setup-rattle.sh` | Fetches Rattle at the pinned commit and runs its bootstrap. |

## Learn more (in `/opt/rattle`)

- `rattle/docs/GUIDE.md`: the language guide
- `antt/docs/primer.md`: AnTT, the proof language behind contracts
- `rattle/tests/first_programs/`: small programs in the Rust dialect, which need no proofs
- `skills/`: two Agent Skills for working on Rattle with an AI model

Iterating faster: `bazel run //verified_max:verified_max.dev` rechecks only what changed. `proved = False` in a rule, or `rattle build --unproved`, skips proofs, and then Rattle guarantees nothing about the build.

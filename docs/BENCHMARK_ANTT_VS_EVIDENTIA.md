# Side-by-Side Comparison: Anthropic Rattle/AnTT vs. Omega/Evidentia OMEV02

What this document gives you: a reproducible, evidence-backed technical comparison of Anthropic's `anthropics/rattle` (AnTT proof assistant and `omega` linear-arithmetic solver) against Omega/Evidentia OMEV02 (pure seeded `.om` compiler and byte-replayable proof kernel). All measured numbers are labeled by exact hardware, commit, binary digest, and exit status. No cross-CPU timings are presented as an apples-to-apples speed race.

> **Scope & Status Summary**
> - **AnTT (`antt` + `antt-core`)**: `MEASURED` on Google Colab Pro+ High-RAM (`x86_64`, 8-core `AMD EPYC 7B12`, `50 GiB` RAM, Linux).
> - **Omega/Evidentia (`omc-macos`, `evidentia_kernel_v2`, `evidentia_store`, `evidentia_interval_core`)**: `MEASURED` on Apple Silicon (`arm64`, macOS).
> - **Same-silicon `x86_64` Omega replay on Colab `AMD EPYC 7B12`**: `NOT_RUN` (automated file upload into Google Colab is blocked by session protection; awaiting manual upload of the `433 KB` bundle to finish the matching cell).
> - **Full Rattle compiler bootstrap (`rattle/bootstrap.sh`)**: `NOT_RUN` (documented as 4 to 6 hours and 32 GiB RAM on x86-64 Linux).

---

## 1. Revisions & Artifacts

| System | Repository / Revision | Key Digests (SHA-256) | Platform |
|---|---|---|---|
| **Rattle / AnTT** | `anthropics/rattle` commit `3237c1496b` (`2026-12-17T18:59:25Z`, `Initial release`) | `rustc 1.99.0-nightly (d453bdd8f 2026-08-14)` (`nightly-2026-08-15`), `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true` | `x86_64` Linux (`AMD EPYC 7B12`, 8 vCPU, `50 GiB` RAM) |
| **Omega compiler (`omc`)** | `drakestapleton/omega-mv` commit `713d2c51b` | `omc-macos`: `cbaa69a0590cb1fe7aea9c0e224231502c315fb9604dd46574f796e627951f85`; `omc-x86_64`: `7e56203be1392140da0590ce3036932b5ce2ebfe917ae9c03323e0e742c6a990` | `arm64` macOS (`omc-macos` measured); `x86_64` Linux (`NOT_RUN`) |
| **Evidentia v2** | `omega-evidentia` commit `5dffb6c` | `ledger.omev2`: `201258e759e89b5520522156d6ca247d9aa225ba523efc197e79dbfa0669741b` (`slab_merkle_root=595c1fbd85c1d02e47ad552016de3e5990797e04a34f175a283fe37f828317f8`) | `arm64` macOS |

---

## 2. Architecture & Trust-Boundary Comparison

| Dimension | Anthropic Rattle + AnTT | Omega + Evidentia OMEV02 |
|---|---|---|
| **Bootstrap root** | Cargo + Rust nightly (`1.99.0-nightly`) + C compiler (`mimalloc`) + 501,743-line Rust AnTT + Bazel | **408-byte seed** (`seed0 -> hex1 -> asm2 -> om4 -> omc`), zero C/Rust/Cargo on the bootstrap path |
| **Proof foundation** | Cartesian cubical type theory, HITs, univalence, optional `lem`/`ac` (consistency with cubical model unproved) | Pure `.om` iterative dependent type checker (`.evp` -> `.omev2`), explicit axiom mask and `--no-axioms --require-root` |
| **Checker footprint** | `17,238`-line `kernels/judge` inside `501,743`-line Rust repo; `antt` binary `54M`, `antt-core` `6.3M` | `12,423`-line `evidentia_kernel_v2.om` -> `371 KB` native binary (Dec 18 build; Dec 13 build was `467 KB`) |
| **Floating-point / numeric strategy** | `f64` Schnorr-Euchner LLL hints over exact `Int` in `omega` (`linear/reduce.rs`); `ℝ` + `ε` margin specs in `examples/ray_tracer` (`1e-9` plain, `3e-5` AVX2/AVX-512) | **Zero floating point inside proof core**; exact outward-rounded `Q28` (`Q = 2^28`) integer dyadic intervals (`evidentia_interval_core.om`) |
| **Independent replay** | `kernels/proved` rechecks via `antt-core`; **Lean proof, Charon/Aeneas patches, translation script, old kernel, reference checker, and most tests are unpublished** | Open `.evp` + `.omev2` byte replay directly in `evidentia_kernel_v2` |
| **Self-hosting proof status** | `rattle/bootstrap.sh` prints: `"Stages 4 and 5 are equal. The compiler is build/rattle, and no theorem covers it."` (`rattle` links ~140 unverified AnTT FFI axioms) | Determinism fixpoint via `seed/omega-from-seed.sh`; compiler correctness guarded separately by corpus, diff, and encoding suites (`verify-compiler.sh`) |
| **Documented cache / soundness record** | `soundness-record.md` reports >50% of known false accepts came through the cache; 4 closed proofs of `⊥` in `kernels/judge` (J2, J3, J4, J5) plus K2 in the old kernel | Content-addressed Merkle DAG (`slab_merkle_root`); 36/36 built-in adversarial negative controls pass in `--selftest` |
| **Target scope** | Userspace `x86-64` Linux (no glibc), tested against Lean `x86-model` (not proved; ~half of threaded tests skipped) | Multi-target (`AArch64`, `macOS`, `x86-64`, `WASM`, `SPIR-V`, `SM121`, `Xe`, `gfx942`) + bare-metal Aienux |
| **Repository status** | Single squashed commit; README states `"Research preview. Not maintained and not accepting contributions."` | Full git history, additions-only `evidence/` receipts |

---

## 3. Measured Results

### 3.1 AnTT (`MEASURED` on Colab Pro+ `AMD EPYC 7B12`, `x86_64`, 8 vCPU, `50 GiB` RAM)

| Benchmark / Control | Status | Wall Time | CPU / Details |
|---|---|---|---|
| Fetch `anthropics/rattle` tarball (`main.tar.gz`) | PASS | `18.794 s` | `127M` compressed (`git clone` reset with `rc=128`; tarball returned HTTP 200) |
| `cargo build --release -j 8 -p antt -p antt-core` | PASS | `17m 18.8s` (`1,038.8 s`) | `user 24m 47.954s`, `sys 0m 21.025s`, `0` warnings, `0` errors (`overflow-checks=true`) |
| Binary sizes | MEASURED | - | `target/release/antt`: `54M`; `target/release/antt-core`: `6.3M` |
| `antt check lib/native/src/OmegaExamples.antt` (cold cache) | PASS | `0.849 s` / `0.777 s` | `63` decls admitted, `0` rejected, `17` imports elaborated, `577` native-ext checks |
| `antt check lib/native/src/OmegaExamples.antt` (warm cache) | PASS | `0.078 s` / `0.079 s` | `2,634` kernel items admitted **on trust** (not rechecked) |
| `antt-core "$CACHE" --allow-native-ext nat` | PASS | `0.131 s` / `0.130 s` | `2,634` items checked, `567` took native answer, `passed` |
| `antt-core --show no_half "$CACHE" --allow-native-ext nat` | CLI note | `0.131 s` | `rc=1` (`no definition named no_half`) |
| Negative control: `bad : (a b : ℕ) → 2 * a ≡ 2 * b + 1` (`omega`) | PASS (rejected) | instant | `TacticRefused`, counterexample `a=1, b=0`, `rc=1` |
| Overflow true probes: `>2^64` and `>2^128` (`omega`) | PASS | `0.149 s` | `2` decls admitted, `0` rejected (`num_bigint::BigInt`) |
| Negative wraparound: `2^64 + a ≡ a` (`omega`) | PASS (rejected) | instant | `TacticRefused`, counterexample `a=0`, `rc=1` |

### 3.2 Omega / Evidentia (`MEASURED` on Apple Silicon `arm64`, macOS)

| Benchmark / Control | Status | Wall Time | CPU / Details |
|---|---|---|---|
| Staged x86-64 bundle (`omc-x86_64` + `evidentia_kernel_v2.om` + `evidentia_interval_core.om` + `ledger.omev2`) | MEASURED | - | `433 KB` compressed (vs `127 MB` Rattle tarball) |
| Compile `evidentia_kernel_v2.om` (`12,423` lines, `seed/out/omc-macos`) | PASS | `0.056 s` | `user 0.044s`, `sys 0.005s` -> `371 KB` Mach-O |
| Compile `evidentia_store.om` (`4,670` lines, `~/.local/bin/omc`) | PASS | `0.031 s` | `user 0.018s`, `sys 0.002s` -> `129 KB` Mach-O |
| Compile `evidentia_interval_core.om` (`548` lines, `~/.local/bin/omc`) | PASS | `0.013 s` | `user 0.004s`, `sys 0.003s` -> native Mach-O |
| **Combined compile (3 modules, `17,641` lines `.om`)** | PASS | **`0.100 s`** | `user 0.066s` total, single-threaded |
| `evidentia_kernel_v2 --selftest-univ` (`12` pos, `6` neg) | PASS | `0.003 s` | Verified on both Dec 13 (`467 KB`) and Dec 18 (`371 KB`) builds, `rc=0` |
| `evidentia_kernel_v2 --selftest-bigint` (`10` cases) | PASS | `0.003 s` | Verified on both builds, `rc=0` |
| `evidentia_kernel_v2 --selftest` (full M1D + **36/36 adversarial controls**) | PASS | `14.077 s` | `user 12.28s`, `sys 1.10s`, Dec 13 build, `rc=0` |
| `evidentia_kernel_v2 --verify-v2 ledger.omev2 --no-axioms` (`29` decls) | PASS | `0.008 s` | `axiom_mask=0`, `declared_axioms=NONE`, verified on both builds, `rc=0` |
| Tampered `ledger.omev2` (1 flipped byte at midpoint) | PASS (rejected) | `0.003 s` | `OMEV02_KERNEL_V2_REJECT rc=74` (`K_ERR_CORRUPT`) |
| `--neg-sorry` / `--neg-natdec` | PASS (rejected) | instant | `rc=71` (`K_ERR_SORRY`) / `rc=72` (`K_ERR_NATDEC`) |
| `evidentia_interval_core` (`38` outward-rounded Q28 checks) | PASS | `0.410 s` wall (`0.001s` user) | `q=268435456 checks=38 divzero_guard=OK interval_cross_guard=OK` |
| `evidentia_interval_core --neg-divzero` | PASS (rejected) | instant | Trap-free `[0, 4294967295]`, `rc=64` |
| `evidentia_interval_core --neg-interval-cross` | PASS (rejected) | instant | `net_lo=-80530636 net_hi=13421772 gate=INCONCLUSIVE`, `rc=65` |
| `IntervalCounts.omev2 --no-axioms` (historical slab) | PASS (rejected) | `0.458 s` | `rc=73` (`K_ERR_UNDECL_AX`) |
| `IntervalCounts.omev2` (axioms allowed, Dec 13 macOS binary) | **REJECT** | `6.455 s` | `rc=75` (`K_ERR_TYPE`, historical slab mismatch noted honestly; open for follow-up) |
| Older `~/.local/bin/omc` (`Dec 18 11:23`) on `evidentia_kernel_v2.om` | **FAIL** | `0.018 s` | `error 12` at line 3663 (chained `or`); resolved by newer `Dec 18 13:39` `omc-macos` |

### 3.3 Pending Same-Silicon Run
- `omc-x86_64` + `evidentia_kernel_v2` + `evidentia_interval_core` on Colab `AMD EPYC 7B12`: **`NOT_RUN`** (awaiting manual upload of `omega_x86_bench.tar.gz` into `/content/`).

---

## 4. Side-by-Side Code Examples

### 4.1 Proof / Math Surface

**AnTT (`antt/lib/native/src/OmegaExamples.antt`):**
```antt
a_quotient : (p n : ℕ) → p ≤ n * 8 → (p + 7) / 8 ≤ n
a_quotient p n h = omega

no_half : (a b : ℕ) → 2 * a ≡ 2 * b + 1 → ⊥
no_half a b h = omega
```

**Evidentia OMEV02 (`ledger.evp`):**
```lisp
def Ledger.pay (forall live Switch (forall allowed Switch (forall bits Switch Switch)))
  (fun live Switch (fun allowed Switch (fun bits Switch
    (Switch.and live (Switch.and allowed bits)))))

theorem Ledger.replayed
  (forall allowed Switch (forall bits Switch
    (Eq@1 Switch (Ledger.pay Switch.off allowed bits) Switch.off)))
  by cases
```

### 4.2 Floating-Point & Interval Math

**AnTT `omega` LLL reduction (`antt/crates/antt-tactics/src/linear/reduce.rs`):** uses `f64` strictly as a rounding hint while keeping `basis` and `by` in exact `Int`:
```rust
fn nearest(x: f64, e: i64) -> (Int, f64) {
    let cut = ((x.to_bits() >> 52 & 0x7ff) as i64 - 1023 + e - 60).max(0);
    let top = (x * power(e - cut)).round();
    (
        &Int::from(top as i128) * &Int::pow2(cut as u32),
        top * power(cut - e),
    )
}
```

**Omega Evidentia (`evidentia_interval_core.om`):** zero floating point inside the core; exact outward-rounded `Q28` (`Q = 2^28`) integer intervals with trap-free division by zero:
```om
fn iv_mul_lo a ulong b ulong to ulong
  if or gt a IV_MAX_SAFE gt b IV_MAX_SAFE
    ret 0
  end
  ret div mul a b IV_Q
end

fn iv_mul_hi a ulong b ulong to ulong
  if or gt a IV_MAX_SAFE gt b IV_MAX_SAFE
    ret IV_MAX_SAFE
  end
  ret div add mul a b IV_Q_M1 IV_Q
end

fn iv_div_lo a ulong b ulong to ulong
  if or eq b 0 or gt a IV_MAX_SAFE gt b IV_MAX_SAFE
    ret 0
  end
  ret div mul a IV_Q b
end

fn iv_div_hi a ulong b ulong to ulong
  if or eq b 0 or gt a IV_MAX_SAFE gt b IV_MAX_SAFE
    ret IV_MAX_SAFE
  end
  ret div add mul a IV_Q sub b 1 b
end
```

---

## 5. What We Recommend Adopting (Both Directions)

**Worth adopting from Rattle/AnTT:**
1. Untrusted hint generators paired with a tiny verified checker (`bootstrap/backend/` `Survey` pattern).
2. Opaque-by-default unfolding (`unfolding name`) + fully content-addressed early-cutoff caching.
3. Single-spec, multi-implementation verification (as in `examples/zlib` with inline AVX-512).
4. Mandatory `NAME.verdict.axioms` manifest and strict `proofs/` vs. `specs/` isolation.
5. Planted-fault mutation testing (`soundness-record.md` reported 4,710 of 7,081 planted faults caught in `kernels/judge`).
6. Explicit `CLAIM.md` / `COVERAGE.md` hardware assumption registries.

**Lessons from Rattle/AnTT to avoid:**
1. Do not rely on unverified incremental caches (over half of AnTT's known false accepts came through caches).
2. Do not allow 32-bit counter/index truncation anywhere in a checker or compiler (K2, J4, J5 yielded proofs of `⊥`).
3. Do not ship unpublished kernel proofs, translation scripts, or squashed single-commit histories.
4. Do not allow stack overflow or OOM to vacuously discharge `#[total]` contracts without explicit resource bounds.

---

## 6. Reproduction Commands

### AnTT (on x86-64 Linux, e.g. Colab Pro+ High-RAM)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
source "$HOME/.cargo/env"
rustup toolchain install nightly-2026-08-15 --profile minimal
curl -fSL https://github.com/anthropics/rattle/archive/refs/heads/main.tar.gz -o /content/rattle.tar.gz
mkdir -p /content/rattle && tar -xzf /content/rattle.tar.gz --strip-components=1 -C /content/rattle
cd /content/rattle/antt
time CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true cargo build --release -j 8 -p antt -p antt-core
CACHE=$(mktemp -d)
ANTT_CACHE_DIR="$CACHE" time ./target/release/antt check lib/native/src/OmegaExamples.antt
ANTT_CACHE_DIR="$CACHE" time ./target/release/antt check lib/native/src/OmegaExamples.antt
time ./target/release/antt-core "$CACHE" --allow-native-ext nat
```

### Omega / Evidentia (same commands on Linux `x86_64` using `omc-x86_64`, or macOS `arm64` using `omc-macos`)
```bash
time ./omc-x86_64 < evidentia_kernel_v2.om > evidentia_kernel_v2 && chmod +x evidentia_kernel_v2
time ./omc-x86_64 < evidentia_interval_core.om > evidentia_interval_core && chmod +x evidentia_interval_core
time ./evidentia_kernel_v2 --selftest-univ
time ./evidentia_kernel_v2 --selftest-bigint
time ./evidentia_kernel_v2 --selftest
time ./evidentia_kernel_v2 --verify-v2 ledger.omev2 --no-axioms
time ./evidentia_interval_core
./evidentia_interval_core --neg-divzero
./evidentia_interval_core --neg-interval-cross
```

---

## Agent Attribution & Provenance

- **Authorizer / Submitter:** Drake Stapleton (`@drakestapleton`)
- **Assisting Agent:** Antigravity (model family: Gemini Helium)
- **Date:** `2026-12-18` (UTC)
- **Upstream Recognition:** All Rattle, AnTT, and `x86-model` source excerpts, citations, and caveats come from `anthropics/rattle` commit `3237c1496b` (`Copyright 2026 Anthropic PBC`, Apache-2.0). We recognize that `anthropics/rattle` states it is an unmaintained research preview not accepting contributions; this document is submitted as a factual, reproducible benchmark artifact.

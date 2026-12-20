-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0
module

public import X86.Machine.Machine

/-! How a processor carries out a broadcast invalidation, and what it waits for. -/

@[expose] public section
namespace X86
variable {n : Nat} {Mem : Type}

/-- The target of `x` drops its early reads and the translations that `x` names, only stale ones if
`x` has expired. `rest` is still pending. -/
def Machine.shotdown (s : Machine n Mem) (x : PendingShotdown n)
    (rest : List (PendingShotdown n)) : Machine n Mem :=
  let c := s.processors.get x.target
  let mmu :=
    if x.expired then c.mmu.sweep c.regs.paging x.request
    else c.mmu.change c.regs.paging (.flush x.request)
  { s with
    processors := s.processors.set x.target { c with mmu := mmu, readAhead := none }
    platform.shotdowns := rest }

/-- The translations of `x` expire at its target, and the rest of `x` stays pending. -/
def Machine.splitShotdown (s : Machine n Mem) (x : PendingShotdown n)
    (rest : List (PendingShotdown n)) : Machine n Mem :=
  let c := s.processors.get x.target
  { s with
    processors := s.processors.set x.target { c with mmu := c.mmu.expire c.regs.paging x.request }
    platform.shotdowns := { x with expired := true } :: rest }

/-- The processor runs in another context than `x` names, and has nothing left to drop. -/
def Processor.bystander (c : Processor) (x : PendingShotdown n) : Bol :=
  (x.request.pcid.any (· != c.regs.paging.pcid) || !x.request.asids.has c.regs.paging.asid)
    && (if x.expired then c.mmu.stale else c.mmu).spared c.regs.paging x.request

/-- The choice that lets `f` skip a bystander. -/
def Processor.skippedUnder (c : Processor) (f : TlbFlush) : Choice :=
  if f.asids.has c.regs.paging.asid && !c.regs.paging.inGuest then .invlpgbSkipsBystander
  else .invlpgbSkipsOtherAsid

variable (cfg : Config n) (M : MemorySystem (Fin n) Mem)

/-- A shotdown has waited long enough for the stores of processor `i`. -/
inductive Machine.ShotdownOrdered (s : Machine n Mem) (x : PendingShotdown n) (i : Fin n) : Prop
  /-- Memory could serve a drain. The state after it is not kept. -/
  | drained {m : Mem} (served : M s.mem (.processor i, some (.fence .drain)) m) :
      ShotdownOrdered s x i
  | skipped (allowed : cfg.profile.allows (x.passing i)) : ShotdownOrdered s x i

/-- What a shotdown does to the code that processor `i` fetched early. -/
inductive Machine.ShotdownPrefetch (m : Mem) (i : Fin n) : Mem → Prop
  | dropped {t : Mem} (served : M m (.processor i, some (.fence .discardPrefetch)) t) :
      ShotdownPrefetch m i t
  | kept (allowed : cfg.profile.allows .invlpgbKeepsCode) : ShotdownPrefetch m i m

end X86

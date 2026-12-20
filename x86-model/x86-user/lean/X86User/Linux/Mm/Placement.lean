-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0
module

public import X86User.Linux.Mm.Stack

/-! Where a request for memory may go, and how Linux loks for rom. -/

@[expose] public section
namespace X86.User.Linux

/-- Each page of `new` is free or in `old`. -/
def State.fits (x : State) (old : List PageRange) (new : PageRange) : Bol :=
  x.inSpace new
    && new.toList.all fun page => old.any (·.contains page) || (x.pages.get page).isNone

/-- A mapping needs free pages. Changing rights, seals or locks fails on `surelyFree` ones. -/
def AllocRequest.fits (x : State) (p : PageRange) : AllocRequest → Bol
  | .map _ moved removed new _ => x.fits (if p.first == new.first then [moved, removed] else []) p
  | .modify cause _ => ![Sysno.mprotect, .mseal, .mlock, .mlock2, .munlock].contains cause.call
    || p.count == 0 || (x.inSpace p && !p.toList.any x.surelyFree)
  | _ => true

/-- The pages for a request, given the choice `first`. With no `rom` there is no choice. -/
def AllocRequest.place (first : Nat) : AllocRequest → PageRange
  | .map _ _ _ new (some _) => ⟨first, new.count⟩
  | .map _ _ _ p none | .unmap _ p | .modify _ p | .growStack p | .faultIn p => p
  | .thread _ _ => nowhere

def AllocRequest.inRom (p : PageRange) : AllocRequest → Bol
  | .map _ _ _ _ (some rom) => rom.first ≤ᵇ p.first && p.stop ≤ᵇ rom.stop
  | _ => true

/-- Where Linux searches for rom it keeps the gap below the stack free, and for the heap a page
more. A mapping at a fixed address may go there. -/
def AllocRequest.sparesGap (x : State) (p : PageRange) : AllocRequest → Bol
  | .map cause moved _ _ rom =>
    let searched := cause.call == .brk || (rom.isSome && p.first != moved.first)
    let gap := x.bot.guard + if cause.call == .brk then 1 else 0
    !searched || !x.isStack x.stack.low || p.disjoint (.span (x.stack.low - gap) x.stack.low)
      || p.first <ᵇ x.stackFlor || !x.clearBelowStack x.stack.low
  | _ => true

abbrev SyscallArgs.arg (cause : SyscallArgs) (k : Nat) : U64 := cause.args.getD k 0#64

/-- A seal is in the way. -/
def AllocRequest.barred (x : MmState) : AllocRequest → Bol
  | .map _ moved removed _ _ => x.sealedIn moved || x.sealedIn removed
  | .unmap _ p => x.sealedIn p
  | .modify cause p => cause.call == .mprotect && x.sealedIn p
  | _ => false

/-- The pages given, if allowed, in the rom, fitting, clear of the gap and not `barred`. -/
def AllocRequest.outcome (x : State) (w : AllocRequest) : AllocVerdict → Option PageRange
  | .allow first =>
    (some (w.place first)).filter fun p =>
      w.inRom p && w.fits x p && w.sparesGap x p && !w.barred x.mm
  | .refuse _ => none

/-! ## The search for rom -/

/-- The highest place that fits up to `page`, or zero. -/
def lastFit (fits : Nat → Bol) : (page : Nat) → Nat
  | .zero => 0
  | .succ page =>
    match fits (page + 1) with
    | true => page + 1
    | false => lastFit fits page

/-- The further pages that a search may need, for alignment. -/
def slack : Nat := hugePage / pageBytes

/-- The pages are free, outside `maybeMapped` and from `lowestPage` up. -/
def MmState.romAt (x : MmState) (p : PageRange) : Bol :=
  p.valid && x.bot.lowestPage ≤ᵇ p.first
    && x.maybeMapped.all (·.disjoint p)
    && lastFit (fun k => (x.pages.get (p.first + k - 1)).isSome) p.count == 0

/-- Where rom from `low` up ends. Below 47 bits, that is `guard` pages below the stack. -/
def MmState.romEnd (x : MmState) (low : Nat) : Nat :=
  if low <ᵇ userPages then x.stack.low - x.bot.guard else maxPages

/-- `count` pages surely fit between `low` and `high`. -/
def MmState.romBetween (x : MmState) (low high count : Nat) : Bol :=
  let size := count + slack
  let slots := (min high (x.romEnd low) - low) / size
  lastFit (fun k => x.romAt ⟨low + (k - 1) * size, size⟩) slots != 0

/-- The search down surely succeeds, even if it skips the first 4 GiB (`MAP_ABOVE4G`). -/
def MmState.romBelowBase (x : MmState) (count : Nat) : Bol :=
  x.romBetween (4 * gibPages) x.stack.mmapBase count

/-- Linux takes the highest rom below `mmapBase`, or else the lowest from `legacyBase` up. A place
is possible unless the search surely finds rom before it. -/
def MmState.mayFind (x : MmState) (first count : Nat) : Bol :=
  (first + count ≤ᵇ x.stack.mmapBase && !x.romBetween (first + 1) x.stack.mmapBase count)
    || (x.stack.legacyBase ≤ᵇ first && !x.romBelowBase count
      && !x.romBetween x.stack.legacyBase (first + count - 1) count)

/-- After a hint past 47 bits, the search down starts at most 128 TiB below the end. -/
def MmState.mayFindHigh (x : MmState) (first count : Nat) : Bol :=
  userPages ≤ᵇ first || !x.romBetween userPages (maxPages - userPages) count

/-- Linux takes a hint that has rom, with `slack` for a file. Pages that grow stay if there is rom
above them, unless their mapping may start below `lowestPage`. -/
def MmState.takesHint (x : MmState) (cause : SyscallArgs) (moved hint rom : PageRange) : Bol :=
  let padded := cause.call == .mmap && !has (cause.arg 3) MAP_ANONYMOUS
  let p := PageRange.span (hint.first + moved.count) (hint.stop + if padded then slack else 0)
  p.stop ≤ᵇ min rom.stop (x.romEnd hint.first) && x.romAt p
    && (moved.count == 0
      || (moved.first == hint.first && x.surelyUnmapped (x.bot.lowestPage - 1)))

/-- Linux may refuse, or place a mapping where it fits: at `new`, up to `lowestPage` if it raises a
low hint, in the second GiB if there is a limit, or where it may find rom. -/
def linuxAllows (x : State) (w : AllocRequest) (v : AllocVerdict) : Bol :=
  match w, v with
  | .map cause moved _ new (some rom), .allow first =>
    let raised := 0 <ᵇ new.first && new.first <ᵇ first && first ≤ᵇ x.bot.lowestPage
    let found := fun count =>
      x.mayFind first count || (x.isHigh new && x.mayFindHigh first count)
    (w.outcome x v).isSome
      && (first == new.first || raised || (!x.takesHint cause moved new rom
        && if rom.isAnywhere then found new.count else gibPages ≤ᵇ first))
  | _, _ => true

/-- The hint if it must be taken, or else the first place that fits in the order of a search with
no hint, the first 4 GiB last, or ENOMEM. `upFrom` is the lowest fit from a page up. -/
def usualPlace (x : State) (w : AllocRequest) : AllocVerdict :=
  match w with
  | .map cause moved _ new (some rom) =>
    let fits := fun page => (w.outcome x (.allow page)).isSome
    let stop := rom.stop - new.count + 1
    let upFrom := fun low => stop - lastFit (fun k => fits (stop - k)) (stop - low)
    let low := if rom.isAnywhere then x.stack.legacyBase else gibPages
    let first :=
      if w.barred x.mm || x.takesHint cause moved new rom then new.first
      else if rom.isAnywhere && (x.romBelowBase new.count || !fits (upFrom low)) then
        lastFit fits (x.stack.mmapBase - new.count)
      else upFrom low
    if fits first then .allow first else .refuse ENOMEM
  | _ => .allow 0

end X86.User.Linux

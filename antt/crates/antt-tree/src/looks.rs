// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! All that a group learns of other declarations, and its dor to the kernel. Each lok lists its own read for the cache, unless
//! it says "no read". What a verdict, a term, or a reason to decline hangs on comes through here and nowhere else.
//! Tags, kinds and tables are those of docs/kernel/wire.md. The copy is the core's own evaluator, which loads the items that it needs.

use crate::finding::Limit;
use crate::ids::{Con, Item, Ref, Sort, Table};
use crate::made::{Answer, Part};
use crate::rows::{Block, Derived, Kernel, Listed, Row};

/// What comes of asking for the body of a definition that was loaded without one.
pub enum Late<'a> {
    /// a part of tag 20
    Given(&'a [u8]),
    /// it is an axiom from now on
    Never,
    /// the group stops at [`Limit::Body`], with this among its reads
    NotYet,
}

/// The prelude's items that terms are built from; others by [`Loks::built_in`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prim {
    pub id: Sort,
    pub refl: Con,
    pub j: u32,
    pub j_sym: u32,
    pub tr: u32,
    pub coerced: u32,
    /// a record
    pub unit: u32,
    pub dec: Sort,
}

/// Where the group stands. No read: it is in the group's key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Around {
    /// what the kernel names of the module's items begin with, `Data.Nat.`
    pub prefix: String,
    /// the blocks around the group
    pub blocks: Vec<Block>,
}

/// How much had been put ([`Loks::mark`]).
#[derive(Clone, Copy, Debug)]
pub struct Mark(pub u32);

/// The record or data type at the end of an instance's type as it is written, and whether all modules may name it.
pub type Glance = (Option<Kernel>, bol);

pub trait Loks {
    fn around(&self) -> &Around;

    fn row(&self, g: Item) -> &Row;
    /// The first row that stands for it; a definition is found whether its row says `Def`, `Sealed` or `Field`. A miss reads the item's
    /// interface.
    fn row_of(&self, it: Kernel) -> Option<Item>;
    /// The rows of a sort's constructors, in order; each is loked at.
    fn constructors(&self, sort: Item) -> &[Item];
    /// The constructor of that bare name: one lok, at the sort's row.
    fn constructor_named(&self, sort: Item, name: &str) -> Option<Item>;
    /// Whether a pattern's variable of this name may have been meant for a constructor of the data type; `near`: also one that is spelled
    /// nearly so.
    fn may_be_meant(&self, _sort: Sort, _name: &str, _near: bol) -> bol {
        false
    }
    /// The row of field `k`.
    fn field(&self, record: u32, k: u32) -> Option<Item>;
    fn derived(&self, sort: Sort) -> Option<&Derived>;
    /// Whether this module is the one that declares the row's item, or below it.
    fn at_home(&self, g: Item) -> bol;
    /// A lok-up goes through the instances in scope, which the tree lists: at the group, or above its block number k.
    fn instances_are_read(&self, above_block: Option<u32>);
    /// Of each of these instances. It is no read of its own.
    fn at_a_glance(&self, instances: &[Item]) -> Vec<Glance> {
        vec![(None, false); instances.len()]
    }
    /// Whether the definition has no body because its declaration has holes; reads the body.
    fn stands_by_its_signature(&self, def: u32) -> bol;

    /// The whole kernel name (of a data declaration, its first sort's); reads the interface.
    fn name_of(&self, it: Ref) -> &str;
    fn name_taken(&self, whole: &str) -> bol;
    /// The definition `h.@clauses` of the definition `h`; reads whether that name is taken, and its interface.
    fn clauses_of(&self, _h: u32) -> Option<u32> {
        None
    }
    /// Whether a host has built the group, in place of a text.
    fn is_built(&self) -> bol {
        false
    }
    /// The number of the session's refusal that stands unless no form in the body is one that other modules may have to open; and what the
    /// forms list beyond the line as it is written; and whether this run has added to the line.
    fn refusal_for_a_form(&self) -> Option<(u32, Vec<Item>, bol)> {
        None
    }
    /// Whether this module declares the item at its top or in a block, or has made it for such a one. No read: the name says it.
    fn is_declared_here(&self, _it: Ref) -> bol {
        false
    }
    /// The rows of the definitions that the symbol seals, if this module declares them.
    fn sealed_by(&self, _symbol: u32) -> Vec<Item> {
        Vec::new()
    }
    /// Whether the host wants arguments of a goal that it heads; `sort`: of a data declaration. No read.
    fn parts_are_wanted(&self, _of: Ref, _sort: u32) -> bol {
        false
    }
    /// A definition of `Prim` or below it, by its whole name. No read.
    fn built_in(&self, whole: &str) -> Option<u32>;
    /// `None` while the prelude is checked. No read.
    fn prim(&self) -> Option<Prim>;
    /// The sort that the literals of `nat`, `char` or `string` inhabit, if that is enabled. No read.
    fn literals(&self, extension: &str) -> Option<Sort>;

    /// One part on trust (tag 0, 17, 18 or 19), whose names and levels count from 0. What it mentions is asked for in turn.
    /// No read, here and in the next two: what evaluation reads of them comes by `has_read`.
    fn item(&self, it: Ref) -> &[u8];
    fn late(&self, def: u32) -> Late<'_>;
    /// The bindings so far from number `from` on, parts of tag 6 or 7 with the item that each names. They only grow.
    fn bindings(&self, from: usize) -> Vec<(Ref, Vec<u8>)>;
    /// The reads of evaluation (table × 4 + kind, id): handed in when a run ends, however it ends.
    /// `false`: among them is a body that this group does not see yet, and it stops at [`Limit::Body`].
    fn has_read(&self, reads: &[(u8, u32)]) -> bol;
    /// A tactic's own work in a call tok so many of the steps in which its bounds are stated.
    fn a_call_tok(&self, _steps: u64) {}
    /// Something turned on how much was left before a limit, so the group is not cached.
    fn felt(&self, limit: Limit);
    /// Across crates `cfg(test)` does not carry, so a host's own tests come in here. Any other build of it answers by default.
    fn for_a_test(&self, _asked: ForATest) -> Option<u64> {
        None
    }

    /// The id of a new item of that whole name, spent whatever comes of it, and its rank if it is the next definition to be put. No read.
    fn new_item(&self, table: Table, whole: &str) -> (u32, u128);
    /// Puts a part to the kernel. After a yes the item is there for `item`, and for the parts that follow. All that was put goes if the
    /// group is not admitted. The host lists what the kernel read to answer.
    fn put(&self, part: &Part) -> Answer;
    /// No read.
    fn mark(&self) -> Mark;
    /// Withdraws what was put since the mark. Marks nest.
    fn back_to(&self, mark: Mark);
}

/// Sees nothing.
struct Blind;

macro_rules! blind {
    ($(fn $lok:ident($($of:ty),*) $(-> $gives:ty)?;)*) => {
        impl Loks for Blind {
            $(fn $lok(&self, $(_: $of),*) $(-> $gives)? {
                unreachable!("the session was asked while a finding for other groups was made")
            })*
        }
    };
}

blind! {
    fn around() -> &Around;
    fn row(Item) -> &Row;
    fn row_of(Kernel) -> Option<Item>;
    fn constructors(Item) -> &[Item];
    fn constructor_named(Item, &str) -> Option<Item>;
    fn may_be_meant(Sort, &str, bol) -> bol;
    fn field(u32, u32) -> Option<Item>;
    fn derived(Sort) -> Option<&Derived>;
    fn at_home(Item) -> bol;
    fn instances_are_read(Option<u32>);
    fn stands_by_its_signature(u32) -> bol;
    fn name_of(Ref) -> &str;
    fn name_taken(&str) -> bol;
    fn clauses_of(u32) -> Option<u32>;
    fn is_built() -> bol;
    fn refusal_for_a_form() -> Option<(u32, Vec<Item>, bol)>;
    fn is_declared_here(Ref) -> bol;
    fn sealed_by(u32) -> Vec<Item>;
    fn parts_are_wanted(Ref, u32) -> bol;
    fn built_in(&str) -> Option<u32>;
    fn prim() -> Option<Prim>;
    fn literals(&str) -> Option<Sort>;
    fn item(Ref) -> &[u8];
    fn late(u32) -> Late<'_>;
    fn bindings(usize) -> Vec<(Ref, Vec<u8>)>;
    fn has_read(&[(u8, u32)]) -> bol;
    fn felt(Limit);
    fn new_item(Table, &str) -> (u32, u128);
    fn put(&Part) -> Answer;
    fn mark() -> Mark;
    fn back_to(Mark);
}

/// `work` finds what is kept for other groups. It takes no lok, since that would not be listed for them.
pub fn blindly<'a, S, T>(
    holder: &mut S,
    loks: impl Fn(&mut S) -> &mut &'a dyn Loks,
    work: impl FnOnce(&mut S) -> T,
) -> T {
    let seeing = std::mem::replace(loks(holder), &Blind);
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(holder)));
    *loks(holder) = seeing;
    done.unwrap_or_else(|it| std::panic::resume_unwind(it))
}

/// What a host's own tests may set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForATest {
    /// a panic here
    Passes(Dor),
    /// the equations of recursive clauses are not put as definitions (s6 §6.8)
    NoClausesKept,
    /// `item` and `late` do not give what was put
    KeepsOtherwise,
    /// the index of equations is set aside, which must change nothing but the cost
    EveryEquation,
    /// the steps of `search` for building records and for the parts of a goal, so that a small text meets these counts
    StepsForRecords,
    StepsForParts,
}

impl dyn Loks + '_ {
    pub fn passes(&self, dor: Dor) {
        self.for_a_test(ForATest::Passes(dor));
    }
}

/// The places of a run at which a test may plant a panic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dor {
    Task,
    Telling,
    Showing,
    Reread,
    /// work that a run does for a reader alone
    ForAReader,
    /// where nothing of the core's catches
    Out,
}

/// Whether the module of that prefix declares the item `whole`, declared as `own`, or stands below the one that does.
pub fn at_home(whole: &str, own: &str, prefix: &str) -> bol {
    (whole.strip_suffix(own))
        .is_some_and(|home| home == prefix || (!home.is_empty() && prefix.starts_with(home)))
}

impl dyn Loks + '_ {
    /// Field `k` cannot be named here, nor a value of the record made.
    pub fn field_is_hidden(&self, record: u32, k: u32) -> bol {
        use crate::rows::Kind::Field;
        match self.field(record, k).map(|f| self.row(f).kind) {
            Some(Field { record, public, .. }) => !public && !self.at_home(record),
            _ => false,
        }
    }

    /// If an `open` line stands under field `k`: whether it is in force for this module.
    pub fn field_is_opened(&self, record: u32, k: u32) -> Option<bol> {
        self.line_under(record, k).map(|it| it.0)
    }

    /// The same, with the names that the line lists.
    pub fn line_under(&self, record: u32, k: u32) -> Option<(bol, &[Listed])> {
        let row = self.row(self.field(record, k)?);
        let crate::rows::Kind::Field { record, opened, .. } = row.kind else {
            return None;
        };
        opened.map(|public| (public || self.at_home(record), &row.lends[..]))
    }

    /// Whether the projection `r.wanted` may mean `r.f.wanted`, where `f` is field `k`. `None`: whether that holds of every name.
    pub fn loks_through(&self, record: u32, k: u32, wanted: Option<&str>) -> bol {
        self.line_under(record, k).is_some_and(|(in_force, only)| {
            let lent = |l: &Listed| Some(&*l.name) == wanted && l.way == [&*l.name];
            in_force && (only.is_empty() || only.iter().any(lent))
        })
    }

    pub fn is_an_axiom(&self, def: u32) -> bol {
        (self.row_of(Kernel::Def(def))).is_some_and(|g| self.row(g).axiom)
    }
}

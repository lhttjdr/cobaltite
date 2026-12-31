//! The table of MOVE, by which kinds of items one can be moved to another, for who has the two items in two programs: `check` asks it for a
//! written MOVE, and the IR for `CHAIN USING`, whose receiver is known only when the programs of a run are together (HRLHLHPDFA02,
//! design/calls.md, "The values of CHAIN USING").

use cobaltite_rules::{ItemKind, Pairs};

use crate::{ItemId, Program};

/// What the table takes an item for, with its words.
#[derive(Clone, Debug, PartialEq)]
pub struct InTable {
    pub(crate) kind: ItemKind,
    /// "numeric"
    pub(crate) name: &'static str,
    /// The same of a sending item: "a number with decimals".
    pub(crate) sent: &'static str,
}

/// What the table takes this item for, or a part of it. `None` for what it does not have: a level 66, a boolean item, an object reference.
pub fn in_table(program: &Program, item: ItemId, has_part: bool) -> Option<InTable> {
    crate::types::in_table(program, item, has_part)
}

/// Why no compiler of the dialect moves the one to the other, each with its name. `None` too where the table does not tell.
pub fn refused(table: &Pairs, (a, from): (&str, &InTable), (b, to): (&str, &InTable)) -> Option<String> {
    let what = if to.kind == ItemKind::Pointer { from.name } else { from.sent };
    (table.get(from.kind, to.kind) == Some(false)).then(|| format!("{a} is {what}, so it cannot be moved to {b}, which is {}", to.name))
}

//! Bytes whose value is not known, see `cobaltite_runtime::unknown`. The interpreter follows
//! them by these rules:
//!
//! - MOVE of characters to characters, which are not JUSTIFIED, moves them on: the bytes of
//!   the target which get bytes which are not known are not known either.
//! - Whatever is put into storage in another way is known.
//! - Any other use of bytes which are not known ends the program: those of [`uses`] of
//!   MOVE, COMPUTE and DIVIDE, all places of [`places`] of other operations, and those of a
//!   condition when it is evaluated. An operation whose storage is not all in it, such as
//!   READ, ends the program as long as anything is not known.
//! - EXEC SQL tells by itself which of its host variables it uses, and puts what is not
//!   known of the text of a dynamic statement into it as such.

use crate::undefined::{expression, inside, operand, place};
use crate::{Address, Operation, Phrase, Place, Region};

pub use crate::undefined::uses;

/// All places which an operation uses or changes, with what they depend on. `None` if it
/// has storage which is not in it, as that of a file or of the screen.
pub fn places(operation: &Operation) -> Option<Vec<&Place>> {
    let mut out = Vec::new();
    match operation {
        // What they put is put into all of their targets.
        Operation::Move { .. } | Operation::Compute { .. } | Operation::Divide { .. } | Operation::Display { .. } | Operation::Fill { .. } => out = uses(operation),
        Operation::Switch { .. } | Operation::Unlock { .. } | Operation::ForgetException | Operation::Alter { .. } | Operation::Fail(_) | Operation::SaveFrame(_) | Operation::RestoreFrame(_) | Operation::Count(_) => {}
        Operation::Pause { text } => operand(text, &mut out),
        Operation::Accept { to, .. } => inside(to, &mut out),
        Operation::Cancel { programs } => programs.iter().for_each(|o| operand(o, &mut out)),
        Operation::String { items, into, pointer } => {
            for (item, delimiter) in items {
                operand(item, &mut out);
                delimiter.iter().for_each(|d| operand(d, &mut out));
            }
            std::iter::once(into).chain(pointer).for_each(|p| place(p, &mut out));
        }
        Operation::Unstring { from, delimiters, into, pointer, tally } => {
            place(from, &mut out);
            delimiters.iter().for_each(|d| operand(&d.0, &mut out));
            for x in into {
                std::iter::once(&x.to).chain(&x.delimiter).chain(&x.count).for_each(|p| place(p, &mut out));
            }
            pointer.iter().chain(tally).for_each(|p| place(p, &mut out));
        }
        Operation::Tally { item, phrases } => {
            place(item, &mut out);
            for (p, counter) in phrases {
                phrase(p, &mut out);
                place(counter, &mut out);
            }
        }
        Operation::Replace { item, phrases } => {
            place(item, &mut out);
            for (p, by) in phrases {
                phrase(p, &mut out);
                operand(by, &mut out);
            }
        }
        Operation::Convert { item, from, to, region: r } => {
            place(item, &mut out);
            operand(from, &mut out);
            operand(to, &mut out);
            region(r, &mut out);
        }
        Operation::SetObject { to, from, .. } => std::iter::once(to).chain(from).for_each(|p| place(p, &mut out)),
        Operation::SetClass { to, .. } => place(to, &mut out),
        Operation::Point { to, at } => {
            to.iter().for_each(|p| place(p, &mut out));
            match at {
                Address::In(p) | Address::Of(p) => place(p, &mut out),
                Address::Program(o) => operand(o, &mut out),
                Address::Null => {}
            }
        }
        Operation::PointBy { pointer, by } => {
            place(pointer, &mut out);
            expression(by, &mut out);
        }
        Operation::Allocate { size, first, to, .. } => {
            expression(size, &mut out);
            first.iter().for_each(|o| operand(o, &mut out));
            to.iter().for_each(|p| place(p, &mut out));
        }
        Operation::Free { pointer } => place(pointer, &mut out),
        Operation::SortTable { table, .. } => place(table, &mut out),
        // EXEC SQL tells which of its host variables it uses.
        Operation::Sql(_) => {}
        // Their records, keys and status are not in them.
        Operation::Write { .. } | Operation::Rewrite { .. } | Operation::Release { .. } | Operation::Print { .. } | Operation::PrintPage { .. } => return None,
        Operation::Open { .. } | Operation::Close { .. } | Operation::Read { .. } | Operation::Delete { .. } | Operation::Start { .. } => return None,
        Operation::SortBegin { .. } | Operation::SortUsing { .. } | Operation::SortRecords { .. } | Operation::SortGiving { .. } => return None,
        Operation::SortEnd { .. } | Operation::Return { .. } => return None,
        Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } | Operation::SwitchPaths { .. } | Operation::MessageCount { .. } => return None,
        Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) | Operation::Outside(_) | Operation::Markup(_) => return None,
    }
    Some(out)
}

/// Whether a MOVE moves the characters of an item on as they are.
pub fn moves_characters(from: &Place, to: &Place) -> bool {
    use cobaltite_runtime::Kind;
    matches!(*from.kind, Kind::Text) && matches!(*to.kind, Kind::Text)
}

fn phrase<'a>(p: &'a Phrase, out: &mut Vec<&'a Place>) {
    p.pattern.iter().for_each(|o| operand(o, out));
    region(&p.region, out);
}

fn region<'a>(r: &'a Region, out: &mut Vec<&'a Place>) {
    r.before.iter().chain(&r.after).for_each(|o| operand(o, out));
}

/// The places which an operand uses, with what they depend on.
pub fn operand_uses(o: &crate::Operand) -> Vec<&Place> {
    let mut out = Vec::new();
    operand(o, &mut out);
    out
}

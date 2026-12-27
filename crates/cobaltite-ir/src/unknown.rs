//! Bytes whose value is not known, see `cobaltite_runtime::unknown`. The interpreter follows
//! them by these rules:
//!
//! - MOVE of characters to characters, which are not JUSTIFIED, moves them on: the bytes of
//!   the target which get bytes which are not known are not known either.
//! - Whatever is put into storage in another way is known.
//! - Any other use of bytes which are not known ends the program: those of [`uses`] of
//!   MOVE, COMPUTE and DIVIDE, all places of [`places`] of other operations, and those of a
//!   condition when it is evaluated. The statements for files use the storage of their file
//!   which [`places`] gives with it. An operation whose storage is not all in it, such as one
//!   for the screen or for messages, ends the program as long as anything is not known.
//! - EXEC SQL tells by itself which of its host variables it uses, and puts what is not
//!   known of the text of a dynamic statement into it as such.

use crate::undefined::{expression, inside, operand, place};
use crate::{Access, Address, Advance, File, FileId, Operation, Phrase, Place, Program, Reading, Region};

pub use crate::undefined::uses;

/// All places which an operation uses or changes, with what they depend on. `None` if it
/// has storage which is not in it, as that of the screen or of messages, or if it is for a
/// file, without `program` (as while it is lowered).
///
/// A statement for a file uses what the interpreter reads of the storage of its file
/// ([`file_uses`]); what it only puts there (FILE STATUS, LINAGE-COUNTER, the record which
/// READ and RETURN put into the area, the lengths) is known after it.
pub fn places<'a>(operation: &'a Operation, program: Option<&'a Program>) -> Option<Vec<&'a Place>> {
    let mut out = Vec::new();
    match operation {
        // What they put is put into all of their targets.
        Operation::Move { .. } | Operation::Compute { .. } | Operation::Divide { .. } | Operation::Display { .. } | Operation::Fill { .. } => out = uses(operation),
        Operation::Switch { .. } | Operation::Unlock { .. } | Operation::FreeRecordLocks | Operation::ForgetException | Operation::Alter { .. } | Operation::Fail(_) | Operation::SaveFrame(_) | Operation::RestoreFrame(_) | Operation::Count(_) => {}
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
        // It looks itself, where the CALL or INVOKE put the object.
        Operation::SetObject { returned: true, .. } => {}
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
        Operation::Open { file: id, .. }
        | Operation::Close { file: id, .. }
        | Operation::Read { file: id, .. }
        | Operation::Write { file: id, .. }
        | Operation::Rewrite { file: id, .. }
        | Operation::Delete { file: id, .. }
        | Operation::Start { file: id, .. }
        | Operation::Print { file: id, .. }
        | Operation::PrintPage { file: id, .. }
        | Operation::SortBegin { file: id, .. }
        | Operation::SortUsing { file: id, .. }
        | Operation::SortRecords { file: id, .. }
        | Operation::SortGiving { file: id, .. }
        | Operation::SortEnd { file: id, .. }
        | Operation::Release { file: id, .. }
        | Operation::Return { file: id } => {
            let program = program?;
            file_uses(operation, program.files.get(*id)?, program, &mut out)?
        }
        Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } | Operation::SwitchPaths { .. } | Operation::MessageCount { .. } => return None,
        Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) | Operation::Outside(_) | Operation::Markup(_) => return None,
    }
    Some(out)
}

/// What a statement for the file `f` reads of storage, as the interpreter does it
/// (`cobaltite-interp/src/files.rs` and `sorting.rs`):
///
/// - the item which ASSIGN names, which OPEN, and SORT and MERGE with USING and GIVING, read
///   for the name of the file, and each statement which fails for the name in its message;
/// - the values of LINAGE, at OPEN and WRITE;
/// - the record area which READ gives to the file, as a key is in it and a shorter record
///   leaves the rest of it as it was; which WRITE, REWRITE, DELETE and START give to it, and
///   the record which WRITE, REWRITE and RELEASE write;
/// - the RELATIVE KEY of READ by a key or of the previous record and of START, and of WRITE,
///   REWRITE and DELETE where the access is not sequential;
/// - the item of RECORD VARYING DEPENDING ON at WRITE, REWRITE and GIVING;
/// - the lines of WRITE ... ADVANCING and of a line of a report, and its text;
/// - SORT-RETURN, which SORT and MERGE look at before they begin, before GIVING and at their
///   end, where it tells that the program stopped them (`not_stopped`).
///
/// `None` if a file of SORT or MERGE is not there.
fn file_uses<'a>(operation: &'a Operation, f: &'a File, program: &'a Program, out: &mut Vec<&'a Place>) -> Option<()> {
    let file = |id: FileId| program.files.get(id);
    let sort_return = |out: &mut Vec<&'a Place>| {
        if !program.rules.sorts_without_files {
            program.sort_return.iter().for_each(|p| place(p, out));
        }
    };
    let assigned = |f: &'a File, out: &mut Vec<&'a Place>| operand(&f.assigned, out);
    let linage = |f: &'a File, out: &mut Vec<&'a Place>| {
        if let Some(l) = &f.linage {
            std::iter::once(&l.lines).chain(&l.footing).chain([&l.top, &l.bottom]).for_each(|e| expression(e, out));
        }
    };
    let number = |f: &'a File, updates: bool, out: &mut Vec<&'a Place>| {
        if let Some(k) = f.keyed.as_ref().filter(|k| !updates || k.access != Access::Sequential) {
            k.number.iter().for_each(|p| place(p, out));
        }
    };
    match operation {
        Operation::Open { .. } => {
            assigned(f, out);
            linage(f, out);
        }
        Operation::Close { .. } | Operation::PrintPage { .. } => assigned(f, out),
        Operation::Read { by, .. } => {
            assigned(f, out);
            place(&f.record, out);
            if matches!(by, Reading::Key(_)) {
                number(f, false, out);
            }
        }
        Operation::Write { record, advance, .. } => {
            assigned(f, out);
            linage(f, out);
            if let Some(Advance::Lines(e)) = advance {
                expression(e, out);
            }
            f.length.iter().chain([record, &f.record]).for_each(|p| place(p, out));
            number(f, true, out);
        }
        Operation::Rewrite { record, .. } => {
            assigned(f, out);
            f.length.iter().chain([record, &f.record]).for_each(|p| place(p, out));
            number(f, true, out);
        }
        Operation::Delete { .. } => {
            assigned(f, out);
            place(&f.record, out);
            number(f, true, out);
        }
        Operation::Start { .. } => {
            assigned(f, out);
            place(&f.record, out);
            number(f, false, out);
        }
        Operation::Print { lines, text, .. } => {
            assigned(f, out);
            expression(lines, out);
            text.iter().for_each(|p| place(p, out));
        }
        // The records of the work file are not in storage.
        Operation::SortRecords { .. } | Operation::Return { .. } => {}
        Operation::SortBegin { .. } | Operation::SortEnd { .. } => sort_return(out),
        Operation::SortUsing { from, .. } => assigned(file(*from)?, out),
        Operation::SortGiving { to, .. } => {
            sort_return(out);
            let to = file(*to)?;
            assigned(to, out);
            to.length.iter().for_each(|p| place(p, out));
        }
        Operation::Release { record, .. } => [record, &f.record].into_iter().for_each(|p| place(p, out)),
        _ => unreachable!("only the statements for files"),
    }
    Some(())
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

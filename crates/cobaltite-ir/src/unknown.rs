//! Bytes whose value is not known, see `cobaltite_runtime::unknown`. The interpreter follows
//! them by these rules:
//!
//! - MOVE of characters to characters, which are not JUSTIFIED, moves them on: the bytes of
//!   the target which get bytes which are not known are not known either.
//! - MOVE of a number of the SQLCA or ORACA of the program, as SQLERRD(3), by its own place, to a number, a numeric-edited
//!   item or characters ([`moves_number`]) moves it on as a whole: all of the target is not known. So a program can move it
//!   to an item of its own before it looks at SQLCODE.
//! - STRING, UNSTRING, INSPECT and the functions of [`moved_by_function`] move characters on too, and end the program where
//!   what they do depends on one which is not known ([`moved_on`]).
//! - Whatever is put into storage in another way is known.
//! - ADDRESS OF an item uses none of its bytes ([`addressed`]).
//! - Any other use of bytes which are not known ends the program: those of [`uses`] of
//!   MOVE, COMPUTE and DIVIDE, all places of [`places`] of other operations, and those of a
//!   condition when it is evaluated. The statements for files use the storage of their file
//!   which [`places`] gives with it.
//! - A statement for the screen, for messages, for XML and JSON, EXEC CICS, EXEC DLI and INVOKE
//!   end the program only if something which they read is not known. What tells where their
//!   storage is, and their names and numbers, is in [`places`] and [`end_places`]; the storage
//!   itself is checked where it is read, as how much of it they read is known only then. What
//!   they put into storage is known.
//! - EXEC SQL tells by itself which of its host variables it uses, and puts what is not
//!   known of the text of a dynamic statement into it as such.
//!
//! Compiled programs follow them by the same rules in a run which [`can_arise`] tells: what a statement of SQL leaves
//! unknown in the SQLCA and the ORACA, and in the host variables of a block of PL/SQL.

use cobaltite_runtime::calls::TextFunction;
use cobaltite_runtime::sql::{AreasUse, SqlAction};
use cobaltite_runtime::Kind;

use crate::undefined::{command_uses, expression, inside, operand, place};
use crate::{Access, Address, Advance, End, Ending, Expression, File, FileId, Given, Invoked, Markup, Operand, Operation, Outside, Passing, Phrase, Place, Program, Reading, Region, Returning, TextCall};

pub use crate::undefined::uses;

/// All places which an operation uses or changes, with what they depend on. Of a statement for
/// the screen there are none, and of one for messages, for XML and JSON or for the command line
/// and the environment those which it reads in any case: see above. `None` if it is for a file,
/// without `program` (as while it is lowered).
///
/// A statement for a file uses what the interpreter reads of the storage of its file
/// ([`file_uses`]); what it only puts there (FILE STATUS, LINAGE-COUNTER, the record which
/// READ and RETURN put into the area, the lengths) is known after it.
pub fn places<'a>(operation: &'a Operation, program: Option<&'a Program>) -> Option<Vec<&'a Place>> {
    let mut out = Vec::new();
    match operation {
        // What they put is put into all of their targets.
        Operation::Move { .. } | Operation::Compute { .. } | Operation::Divide { .. } | Operation::Display { .. } | Operation::Fill { .. } | Operation::CheckOccurrences { .. } => out = uses(operation),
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
            operand(from, &mut out);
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
        // The area of the CD is checked where it is read, as it is the program which tells where it is.
        Operation::Purge { .. } | Operation::MessageCount { .. } => {}
        Operation::Receive { into, .. } => inside(into, &mut out),
        Operation::Send { from, end, advance, .. } => {
            from.iter().for_each(|p| place(p, &mut out));
            if let Ending::Item(p) = end {
                place(p, &mut out);
            }
            if let Some(Advance::Lines(e)) = advance {
                expression(e, &mut out);
            }
        }
        Operation::SwitchPaths { key, .. } => operand(key, &mut out),
        Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) => {}
        Operation::Outside(o) => outside(o, &mut out),
        Operation::Markup(m) => markup(m, &mut out),
    }
    Some(out)
}

fn outside<'a>(o: &'a Outside, out: &mut Vec<&'a Place>) {
    match o {
        Outside::CountArguments(to) | Outside::NextArgument(to) | Outside::Line(to) | Outside::Value(to) => inside(to, out),
        Outside::Variable { name, to } => {
            operand(name, out);
            inside(to, out);
        }
        Outside::ChooseArgument(n) => expression(n, out),
        Outside::SetLine(o) | Outside::Name(o) | Outside::SetValue(o) => operand(o, out),
        Outside::SetVariable { name, value } => [name, value].into_iter().for_each(|o| operand(o, out)),
    }
}

/// Where the items of XML and JSON are, the numbers of occurrences of their tables, and the names
/// which they write.
fn markup<'a>(m: &'a Markup, out: &mut Vec<&'a Place>) {
    match m {
        Markup::Generate(g) => {
            std::iter::once(&g.into).chain(&g.count).chain([&g.from.place]).for_each(|p| inside(p, out));
            counts(&g.from.element, out);
            g.xml.iter().flat_map(|x| x.namespace.iter().chain(&x.prefix)).for_each(|o| operand(o, out));
        }
        Markup::ParseJson(p) => {
            [&p.text, &p.into.place].into_iter().for_each(|p| inside(p, out));
            counts(&p.into.element, out);
        }
        Markup::StartXml(p) => inside(&p.items.from, out),
    }
}

fn counts<'a>(e: &'a cobaltite_runtime::markup::Element<crate::cics::InProgram>, out: &mut Vec<&'a Place>) {
    e.occurs.iter().for_each(|t| expression(&t.count, out));
    e.items.iter().flatten().for_each(|i| counts(i, out));
}

/// What the end of a block uses of storage which has to be known, for those which the interpreter
/// does not follow otherwise: see above.
///
/// - EXEC CICS and EXEC DLI: what finds their storage, and their names and numbers. The program
///   which LINK and XCTL start gets the COMMAREA with what is not known of it.
/// - INVOKE: the object, the name of the method and all arguments, as a method of the class
///   library reads them.
/// - SORT with INPUT or OUTPUT PROCEDURE: SORT-RETURN.
/// - An event of XML PARSE: nothing, it is checked where the document is read.
pub fn end_places<'a>(end: &'a End, program: &'a Program) -> Vec<&'a Place> {
    let mut out = Vec::new();
    match end {
        End::Cics { .. } | End::Dli { .. } => out = command_uses(end),
        End::Invoke(i) => {
            if let Invoked::Object(p) = &i.target {
                place(p, &mut out);
            }
            i.method.iter().for_each(|o| operand(o, &mut out));
            match &i.cobol {
                Some(all) => all.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).for_each(|a| place(&a.place, &mut out)),
                None => i.arguments.iter().for_each(|a| place(&a.place, &mut out)),
            }
            if let Returning::Item(p) = &i.returning {
                inside(p, &mut out);
            }
        }
        End::StopSort { .. } if !program.rules.sorts_without_files => program.sort_return.iter().for_each(|p| place(p, &mut out)),
        _ => {}
    }
    out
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
        Operation::Release { record, .. } => f.length.iter().chain([record, &f.record]).for_each(|p| place(p, out)),
        _ => unreachable!("only the statements for files"),
    }
    Some(())
}

/// Whether a statement of these programs, those of a compiled run, can leave bytes which are not known: a field of the
/// SQLCA or the ORACA, as SQLERRD(3) of Pro*COBOL after an error (Programmer's Guide 10.2, 8-9), if a program looks at
/// it, or at all of the SQLCA, or moves or passes that; and the host variables of a block of PL/SQL, or of a dynamic
/// statement, which can be one (the targets of INTO after an exception, PL/SQL Language Reference 23, 7-2).
///
/// Of Db2 a field which the program names has to be in the answer, or the statement is refused; so only a copy of the SQLCA
/// can have one which is not known.
pub fn can_arise(programs: &[Program]) -> bool {
    let uses = AreasUse::of(programs.iter().map(|p| &p.sql_area));
    let all = uses.whole || uses.passes;
    let looks = all || uses.count || uses.state || uses.warnings || uses.offset || uses.message || uses.oraca_text || uses.oraca_statistics;
    programs.iter().any(|p| {
        // The SQLCODE is there in each SQLCA; the ORACA only where a statement of Pro*COBOL fills it.
        let has_area = p.sql_area.code.is_some() || p.sql_area.state.is_some() || p.sql_area.oraca.is_some();
        p.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| match o {
            Operation::Sql(s) => {
                let named = s.oracle.is_some() || s.open_esql.is_some();
                let is_block = s.oracle.is_some() && match s.action {
                    SqlAction::Execute => s.text.split_whitespace().next().is_some_and(|w| ["EXECUTE", "BEGIN", "DECLARE"].iter().any(|b| w.eq_ignore_ascii_case(b))),
                    SqlAction::Call | SqlAction::ExecutePrepared { .. } => true,
                    _ => false,
                };
                has_area && (all || named && looks) || is_block && !s.uses.is_empty()
            }
            _ => false,
        })
    })
}

/// The item which a MOVE moves on with what is not known of it: its characters as they are, or a number of the SQLCA as a whole.
pub fn moved<'a>(operation: &'a Operation, program: &Program) -> Option<&'a Place> {
    match operation {
        Operation::Move { from: Operand::Item(from), to } if to.iter().all(|t| moves_characters(from, t) || moves_number(program, from, t)) => Some(from),
        _ => None,
    }
}

/// Whether a MOVE from `from` to `to` moves a number of the SQLCA or ORACA of the program which a statement can leave
/// unknown into another form: then nothing of the target is known if the number is not. They are SQLERRD(3), SQLERRD(5) and
/// SQLERRML, and ORASTXTL, ORASFNML, ORASLNR and the statistics of the cursor cache. Only by the place of the field itself, with a subscript which is a number, so that
/// each way of running the program can tell it before it runs.
pub fn moves_number(program: &Program, from: &Place, to: &Place) -> bool {
    let area = &program.sql_area;
    let of_oraca = area.oraca.iter().flat_map(|o| [&o.text.0, &o.file.0, &o.line].into_iter().chain(&o.statistics));
    let mut numbers = area.count.iter().chain(&area.offset).chain(area.message.iter().map(|(length, _)| length)).chain(of_oraca);
    let at = |p: &Place| {
        let is_plain = p.cut.is_none() && p.slides.is_none() && p.part.is_none();
        let start = p.subscripts.iter().try_fold(p.address, |at, s| match &s.value {
            Expression::Number(n) => usize::try_from(n.to_integer()?.checked_sub(1)?).ok().map(|n| at + n * s.stride),
            _ => None,
        });
        start.filter(|_| is_plain).map(|start| (p.area.clone(), start, p.size))
    };
    program.oracle.is_some()
        && matches!(*from.kind, Kind::Number(_))
        && matches!(*to.kind, Kind::Number(_) | Kind::Edited(_) | Kind::Text)
        && at(from).is_some_and(|a| numbers.any(|n| at(n).as_ref() == Some(&a)))
}

/// The argument of a function which moves its characters on as they are, if some of them are not known: an item of
/// characters of TRIM, UPPER-CASE, LOWER-CASE and REVERSE, without reference modification of what it gives. See
/// `cobaltite_runtime::unknown::of_function`.
pub fn moved_by_function(f: &TextCall) -> Option<&Place> {
    use TextFunction::{LowerCase, Reverse, Trim, UpperCase};
    if f.is_national || f.part.is_some() || !matches!(f.function, Trim { .. } | UpperCase | LowerCase | Reverse) {
        return None;
    }
    match f.arguments.as_slice() {
        [Given::One(Operand::Item(p))] if matches!(*p.kind, Kind::Text) => Some(p),
        _ => None,
    }
}

/// The places which an operation can use though not all of their characters are known, as it moves them on, or checks
/// itself what it needs to know of them.
pub fn moved_on<'a>(operation: &'a Operation, program: &Program) -> Vec<&'a Place> {
    let text = |p: &Place| matches!(*p.kind, Kind::Text);
    let mut out: Vec<&Place> = Vec::new();
    match operation {
        Operation::Move { from: Operand::Item(_), .. } => out.extend(moved(operation, program)),
        // A function which moves the characters of its argument.
        Operation::Move { from: Operand::Function(f), to } if to.iter().all(text) => out.extend(moved_by_function(f)),
        // STRING of characters, with what it keeps of the target: it moves what is not known on, and ends the program if a
        // delimiter is to be found in it.
        Operation::String { items, into, .. } if text(into) => {
            out.push(into);
            for (item, _) in items {
                match item {
                    Operand::Item(i) if moves_characters(i, into) => out.push(i),
                    Operand::Function(f) => out.extend(moved_by_function(f)),
                    _ => {}
                }
            }
        }
        // UNSTRING of characters: it checks that where each piece ends is known, and moves what is not into fields of
        // characters. What it puts into the fields is known.
        Operation::Unstring { from: crate::Operand::Item(from), into, .. } if text(from) => {
            out.push(from);
            for x in into {
                out.extend(std::iter::once(&x.to).chain(&x.delimiter).chain(&x.count));
            }
        }
        // INSPECT of characters: it checks that what it finds does not depend on what is not known.
        Operation::Tally { item, .. } | Operation::Replace { item, .. } | Operation::Convert { item, .. } if text(item) => out.push(item),
        _ => {}
    }
    out
}

/// The place whose address an operation takes, which needs none of its bytes and no storage: ADDRESS OF a parameter which the
/// program was called without is null.
pub fn addressed(operation: &Operation) -> Option<&Place> {
    match operation {
        Operation::Point { at: Address::Of(p), .. } => Some(p),
        _ => None,
    }
}

/// The places whose bytes have to be known before an operation: [`places`] without those of [`moved_on`] and [`addressed`].
pub fn checked<'a>(operation: &'a Operation, program: &'a Program) -> Vec<&'a Place> {
    let mut out = places(operation, Some(program)).expect("the files of a statement are in its program");
    let others = moved_on(operation, program);
    out.retain(|p| !others.iter().copied().chain(addressed(operation)).any(|o| std::ptr::eq(*p, o)));
    out
}

/// The same before the end of a block. The arguments of a CALL are not among them: the program which is called
/// checks what it uses of them. Those of a routine which is not of the run are checked where it is called.
pub fn checked_at_end<'a>(end: &'a End, program: &'a Program) -> Vec<&'a Place> {
    match end {
        End::Switch { .. } => crate::undefined::end_uses(end),
        End::Call { program: name, .. } => operand_uses(name),
        End::Leave { given: Some(given), .. } => place_uses(given),
        // What it gives back. RETURN-CODE is a number, and what is not known is not moved into one.
        End::Leave { given: None, .. } if program.returning_storage.is_none() => program.returning.iter().flat_map(place_uses).collect(),
        _ => end_places(end, program),
    }
}

/// Whether a MOVE moves the characters of an item on as they are.
pub fn moves_characters(from: &Place, to: &Place) -> bool {
    matches!(*from.kind, Kind::Text) && matches!(*to.kind, Kind::Text)
}

fn phrase<'a>(p: &'a Phrase, out: &mut Vec<&'a Place>) {
    p.pattern.iter().for_each(|o| operand(o, out));
    region(&p.region, out);
}

fn region<'a>(r: &'a Region, out: &mut Vec<&'a Place>) {
    r.before.iter().chain(&r.after).for_each(|o| operand(o, out));
}

/// A place, with what it depends on.
pub fn place_uses(p: &Place) -> Vec<&Place> {
    let mut out = Vec::new();
    place(p, &mut out);
    out
}

/// The places which a number uses, with what they depend on.
pub fn expression_uses(e: &Expression) -> Vec<&Place> {
    let mut out = Vec::new();
    expression(e, &mut out);
    out
}

/// The places which an operand uses, with what they depend on.
pub fn operand_uses(o: &crate::Operand) -> Vec<&Place> {
    let mut out = Vec::new();
    operand(o, &mut out);
    out
}

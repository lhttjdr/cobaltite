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
//! - Any other use of bytes which are not known ends the program: all places of [`places`] of an operation, and those of a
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
//! unknown in the SQLCA and the ORACA, in the host variables of a block of PL/SQL, in those which get a NULL with
//! UNSAFE_NULL=YES, and in those which get a NULL without an indicator in a FETCH of OpenESQL (wyi1742952484157); and memory of CBL_ALLOC_MEM of Micro Focus which nothing was put into (design/mf-library-memory.md).

use cobaltite_runtime::calls::TextFunction;
use cobaltite_runtime::sql::{AreasUse, SqlAction, SqlNumber};
use cobaltite_runtime::Kind;

use crate::checks::{self, expression, operand, place, Moment};
use crate::pointers::Address;
use crate::{End, Expression, File, Given, Operand, Operation, Place, Program, TextCall};

/// All places which an operation uses or changes, with what they depend on ([`crate::checks`]). Of a statement for
/// the screen there are none, and of one for messages, for XML and JSON or for the command line
/// and the environment those which it reads in any case: see above. `None` if it is for a file,
/// without `program` (as while it is lowered).
///
/// A statement for a file uses what the interpreter reads of the storage of its file; what it only puts there (FILE STATUS,
/// LINAGE-COUNTER, the record which READ and RETURN put into the area, the lengths) is known after it.
pub fn places<'a>(operation: &'a Operation, program: Option<&'a Program>) -> Option<Vec<&'a Place>> {
    checks::of_operation(operation, program).map(checks::known)
}

/// What a WRITE uses beside [`places`] where it goes to the next page of a file with LINAGE ([`crate::checks`]).
pub fn page_places(file: &File) -> Vec<&Place> {
    checks::known(checks::of_page(file))
}

/// What the end of a block uses of storage which has to be known ([`crate::checks`]): the number of GO TO ... DEPENDING ON, the
/// name of what a CALL calls, and for those which the interpreter does not follow otherwise, see above:
///
/// - EXEC CICS and EXEC DLI: what finds their storage, and their names and numbers. The program
///   which LINK and XCTL start gets the COMMAREA with what is not known of it.
/// - INVOKE: the object, the name of the method and all arguments, as a method of the class
///   library reads them.
/// - SORT with INPUT or OUTPUT PROCEDURE: SORT-RETURN.
/// - An event of XML PARSE: nothing, it is checked where the document is read.
/// - GOBACK and EXIT PROGRAM: what they give back, which only a program which called this one uses.
///
/// What is in the arguments of a CALL is not among them, only what finds them, as their subscripts: the program which is called checks what it uses of them. Those of a routine which is
/// not of the run are checked where it is called.
pub fn end_places<'a>(end: &'a End, program: &'a Program) -> Vec<&'a Place> {
    checks::known(checks::of_end(program, end))
}

/// Whether a statement of these programs, those of a compiled run, can leave bytes which are not known: a field of the
/// SQLCA or the ORACA, as SQLERRD(3) of Pro*COBOL after an error (Programmer's Guide 10.2, 8-9), if a program looks at
/// it, or at all of the SQLCA, or moves or passes that; and the host variables of a block of PL/SQL, or of a dynamic
/// statement, which can be one (the targets of INTO after an exception, PL/SQL Language Reference 23, 7-2); and a host
/// variable which gets a NULL with UNSAFE_NULL=YES (Pro*COBOL Programmer's Guide 10.2, 5-4), or without an indicator in a
/// FETCH of OpenESQL (wyi1742952484157 of Visual COBOL 12.0), whatever the program looks at.
///
/// After a statement of Pro*COBOL whose FOR is 0 it is all of the SQLCA (Programmer's Guide 8.0.5, 10-12).
///
/// Of Db2 a field which the program names has to be in the answer, or the statement is refused; so only a copy of the SQLCA
/// can have one which is not known.
pub fn can_arise(programs: &[Program]) -> bool {
    let uses = AreasUse::of(programs.iter().map(|p| &p.sql_area));
    let all = uses.whole || uses.passes;
    let looks = all || uses.count || uses.state || uses.warnings || uses.offset || uses.message || uses.oraca_text || uses.oraca_statistics;
    // [MF] Memory of CBL_ALLOC_MEM, before something is put into it (UCA072).
    // And Hconn after MQCONN or MQCONNX failed.
    crate::library::can_allocate(programs.iter()) || crate::library::can_connect_to_mq(programs.iter()) || programs.iter().any(|p| {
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
                // A NULL for a host variable without an indicator, in the items of INTO or of a descriptor (5-4, 14-30). The indicators
                // of a descriptor are known only in the run.
                let leaves_null = s.oracle.is_some_and(|o| o.unsafe_null)
                    || s.goes_on_after_null() && (s.through.is_some() || s.into.iter().any(|h| h.indicator.is_none()));
                // FOR of 0 leaves all of the SQLCA so (USQ138), and SQLCODE is looked at in every program.
                let may_be_none = s.oracle.is_some() && s.rows.as_ref().is_some_and(|r| r.wanted.as_ref().is_some_and(|n| !matches!(n, SqlNumber::Constant(1..))));
                has_area && (all || named && looks || may_be_none) || is_block && !s.uses.is_empty() || leaves_null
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
        Operation::Tally { item: crate::Operand::Item(item), .. } | Operation::Replace { item, .. } | Operation::Convert { item, .. } if text(item) => out.push(item),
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

/// The places whose bytes have to be known at this moment of an operation: [`places`] without those of [`moved_on`] and [`addressed`].
/// `first`: its [`crate::when::first_at_turn`].
pub fn checked<'a>(operation: &'a Operation, program: &'a Program, first: usize, moment: Moment) -> Vec<&'a Place> {
    let mut out = checks::known(checks::at(operation, program, first, moment));
    let others = moved_on(operation, program);
    out.retain(|p| !others.iter().copied().chain(addressed(operation)).any(|o| std::ptr::eq(*p, o)));
    out
}

/// Whether a MOVE moves the characters of an item on as they are.
pub fn moves_characters(from: &Place, to: &Place) -> bool {
    matches!(*from.kind, Kind::Text) && matches!(*to.kind, Kind::Text)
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

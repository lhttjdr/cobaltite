//! Bytes of a record area which READ left undefined.
//!
//! By IBM the bytes of the record area after a record which READ gives and which is shorter
//! are undefined ("READ statement notes" in the Language Reference of 6.4), see
//! [`RestOfArea::Undefined`]. A program which uses them is in error. The interpreter, Java
//! and compiled programs find that error by the same rules, which are here:
//!
//! - A READ of a file which [`tracks`] marks the bytes after the record it gives, up to the
//!   end of the record area of the file, with the name of the file.
//! - What is put into storage is not marked any more, except that a MOVE which [`carries`] bytes
//!   gives the receiving items the marks of the bytes which it puts there.
//! - Before an operation the places of [`used`] which are [`is_watched`] must not have marks;
//!   in a condition the same holds for those of [`condition_uses`] of each comparison which is
//!   evaluated, and for WRITE and REWRITE for the part of the record which is written. A use of
//!   marked bytes ends the program with [`message`].
//! - Before an operation which is not followed ([`is_followed`]), such as ACCEPT, STRING, INSPECT and CALL, what it uses is
//!   checked ([`used`]). A mark goes only where and when a value is stored, by the code which stores it, or where the storage is gone,
//!   or before a CALL in what the program called can change ([`call_forgotten_before`]): no statement takes all marks of the
//!   program (design/checks-of-operations.md, "Where marks are taken away"). A program with a statement which can read or show
//!   bytes without asking for their marks, or which calls another program, does not carry marks with MOVE
//!   ([`carries_marks`]). Its operations which are followed,
//!   such as the copies for BY CONTENT, are checked as anywhere else.
//! - Before a CALL its arguments are checked ([`call_uses`]), and then only the marks of what the
//!   program called can change are forgotten ([`call_forgotten_before`]). What is after an argument
//!   in its record is checked when it is known what is called, as far as that reaches ([`reach_behind`],
//!   [`reach_of_answer`]). The item of RETURNING keeps its mark until it gets a value: whatever stores
//!   one there clears it, in each way ([`call_forgotten_before`]).
//! - Before another EXEC CICS command or an EXEC DLI command its names and numbers are checked
//!   ([`command_uses`]), and the bytes which it sends are checked where it takes them;
//!   it forgets no marks in advance, nor does EXEC SQL: the
//!   storage through which CICS, DL/I and SQL put data forgets the marks of the bytes put,
//!   and the storage through which SQL reads host variables checks them.
//!
//! Only places of [`watched`] are checked: the record areas of the files which can have marks,
//! which are in the program's own storage (see [`tracks`]), and where MOVE carries their bytes.
//!
//! [MF] ACCEPT ... FROM ENVIRONMENT leaves its item undefined when the variable is not there
//! (HRLHLHPDF801): it marks the item then, by the same rules, and the items of [`accepted`] are
//! watched too.
//!
//! [MF] READ NEXT or PREVIOUS of a relative file which comes to a locked record (9/068) marks its RELATIVE KEY, if that
//! has another number: no page tells which number it has then (UFI037, HRLHLHPDFB03). It is so for the files which
//! [`follows_number`] names, with the uses of statements for files too ([`number_uses`]); such a READ of
//! another file is refused itself. The mark stays with that item: no MOVE [`carries`] it, so that one which moves the
//! item on, also in a group, uses it. A statement which can leave the item as it was takes the mark away only
//! where it puts something there ([`call_forgotten`]).
//!
//! JSON PARSE marks JSON-STATUS where no page tells what it has after a null for an item with INDICATING (UXJ032,
//! UXJ033): only for a program which reads it itself ([`untold`]). Statements which are not followed keep this mark, as
//! nothing but JSON PARSE changes the register. Java has no marks for it: `CobolMarkup.told` reads the register there.

use std::borrow::Cow;
use std::ops::Range;

use cobaltite_runtime::cics::CicsCommand;
use cobaltite_runtime::files::Organization;
use cobaltite_runtime::Kind;

use cobaltite_rules::Surroundings;

use cobaltite_runtime::markup::AtNull;

use crate::checks::{self, expression, inside, operand, Check, Moment};
use crate::{Area, Condition, End, Expression, File, FileId, Markup, Operand, Operation, Outside, Place, Position, Program, Reading, Relation, RestOfArea, Rules, Unit};

/// Whether READ can leave bytes of the record area of this file undefined: by the rule
/// [`RestOfArea::Undefined`], except for lines, which are always followed by spaces
/// ("Reading records from line-sequential files" in the Programming Guide of 6.4). Only
/// records which the program describes as shorter than the area are followed, and only in
/// the program's own storage.
pub fn tracks(rules: &Rules, file: &File) -> bool {
    rules.rest_of_area == RestOfArea::Undefined
        && file.smallest < file.record.size
        && !file.is_for_sort
        && file.outer.is_none()
        && file.record.area == Area::Own
        && !matches!(file.organization, Organization::Lines | Organization::Print)
}

/// What ends a program when a READ of a file which can leave bytes undefined, but whose record
/// area is not in the program's own storage, gives a shorter record: the GLOBAL file of a program
/// around this one, or an EXTERNAL file. Those bytes are not followed (only the program's own
/// storage is watched), so such a READ is refused rather than letting the rest be used unchecked
/// ("READ statement notes" in the Language Reference of 6.4). `None` for files which [`tracks`]
/// and those whose rest is never undefined.
pub fn refused_short(rules: &Rules, file: &File) -> Option<String> {
    let can_leave = rules.rest_of_area == RestOfArea::Undefined
        && file.smallest < file.record.size
        && !file.is_for_sort
        && !matches!(file.organization, Organization::Lines | Organization::Print);
    if !can_leave || tracks(rules, file) {
        return None;
    }
    let whose = match file.record.area {
        Area::External(_) => "EXTERNAL",
        _ if file.outer.is_some() => "GLOBAL in a program around this one",
        _ => "not in the storage of the program",
    };
    let name = &file.name;
    Some(format!(
        "not supported: READ {name} gave a record shorter than its record area, whose rest is undefined (\"READ statement notes\" in the Language Reference of 6.4), and {name} is {whose}: that rest is followed only in the record areas of the program's own files"
    ))
}

/// [MF] HOSTFD: whether the record area of the file can have marks of bytes which nothing has filled since OPEN: it
/// is the program's own storage and there only while the file is open (`File::area_while_open`, HRCDRHCDIR8S).
pub fn holds_marks(file: &File) -> bool {
    file.area_while_open && file.outer.is_none() && file.record.area == Area::Own
}

/// [MF] The relative files of a program whose RELATIVE KEY can be marked after READ NEXT or PREVIOUS came to a locked
/// record, as each use of it is checked. `global` tells for each file whether programs in this one use it too. Of
/// others the READ is refused at the lock (UFI037). A file is followed if
///
/// - it can have locks (a clause, a directive or an OPEN has it shared, or it is EXTERNAL) and is read with NEXT or
///   PREVIOUS;
/// - its RELATIVE KEY is an item of the program's own storage, neither in a table nor in the record of a file, which
///   has one place in each call and which no other program and no pointer reaches: not GLOBAL or EXTERNAL, not in the
///   LOCAL-STORAGE, not an item of RETURNING, not one whose address is taken;
/// - the program has no statement whose uses are not known before it is executed: for the screen, for messages, for XML
///   and JSON, EXEC CICS, EXEC DLI, INVOKE, and USE FOR DEBUGGING.
pub fn followed_numbers(program: &Program, global: &[bool]) -> Vec<FileId> {
    let operations = || program.blocks.iter().flat_map(|b| &b.operations).map(|(o, _)| o);
    let reads = |id: FileId| operations().any(|o| matches!(*o, Operation::Read { file, by: Reading::Next | Reading::Previous, .. } if file == id));
    let is_opened_shared = |id: FileId| operations().any(|o| matches!(*o, Operation::Open { file, locking: Some(_), .. } if file == id));
    let is_followed = |id: FileId, f: &File| {
        let Some(number) = f.keyed.as_ref().and_then(|k| k.number.as_ref()) else { return false };
        let can_lock = f.record_locks.is_some() && (f.shares_file.is_some() || f.external.is_some() || is_opened_shared(id));
        if !can_lock || f.outer.is_some() || global.get(id) != Some(&false) || !reads(id) {
            return false;
        }
        let e = number.extent();
        let apart = |r: &Range<usize>| r.end <= e.start || e.end <= r.start;
        let is_plain = number.area == Area::Own && number.subscripts.is_empty() && number.cut.is_none() && number.slides.is_none() && number.part.is_none() && number.item.is_some();
        is_plain
            && program.global_storage.iter().chain(&program.local).chain(program.frames.iter().flatten()).all(apart)
            && program.returning.iter().chain(program.by_value.iter().flatten()).chain(program.files.iter().map(|f| &f.record)).all(|p| p.area != Area::Own || apart(&p.extent()))
    };
    let mut out: Vec<FileId> = (program.files.iter().enumerate()).filter(|(id, f)| is_followed(*id, f)).map(|(id, _)| id).collect();
    if out.is_empty() {
        return out;
    }
    let is_unknown = |o: &Operation| {
        matches!(
            o,
            Operation::DisplayOnScreen(_)
                | Operation::AcceptOnScreen(_)
                | Operation::CallForScreen(_)
                | Operation::Receive { .. }
                | Operation::Send { .. }
                | Operation::Purge { .. }
                | Operation::MessageCount { .. }
                | Operation::Markup(_)
        )
    };
    let is_unknown_end = |e: &End| matches!(e, End::Cics { .. } | End::Dli { .. } | End::Invoke(_) | End::XmlEvent(_) | End::Debug { .. });
    if !matches!(program.unit, Unit::Program) || operations().any(is_unknown) || program.blocks.iter().any(|b| is_unknown_end(&b.end)) {
        out.clear();
    }
    out
}

/// [MF] Whether the RELATIVE KEY of the file `file` of `program` is marked after a locked record: it is one of
/// [`Program::followed_numbers`]. Not if a CALL passes it, or something before it in the same
/// record, BY REFERENCE and a program called could read it later, which is not checked: some program of the run
/// [`keeps_addresses`], which `keeps_addresses` tells, or this one can be called again, and read on, before the program
/// which has the item came back.
pub fn follows_number(program: &Program, file: FileId, keeps_addresses: bool) -> bool {
    if !program.followed_numbers.contains(&file) {
        return false;
    }
    let number = program.files[file].keyed.as_ref().and_then(|k| k.number.as_ref());
    let is_passed = || number.is_some_and(|n| program.blocks.iter().any(|b| passed_by_reference(&b.end).any(|a| reaches(program, a, n))));
    !(keeps_addresses || program.is_recursive) || !is_passed()
}

/// Whether a program can keep where an argument is after it came back: it takes or sets the address of a LINKAGE item
/// ([`Program::addresses_linkage`]), or [MF] keeps links with STICKY-LINKAGE ([`Program::keeps_links`]), so that a parameter which a call does not pass is
/// the argument of the call before (HRCDRHCDIR6S).
pub fn keeps_addresses(program: &Program) -> bool {
    program.addresses_linkage || program.keeps_links().is_some()
}

/// The RELATIVE KEYs of [`Program::followed_numbers`].
fn numbers(program: &Program) -> impl Iterator<Item = &Place> {
    program.followed_numbers.iter().filter_map(|&f| program.files[f].keyed.as_ref()?.number.as_ref())
}

/// What a CALL passes BY REFERENCE.
fn passed_by_reference(end: &End) -> impl Iterator<Item = &Place> {
    let arguments = match end {
        End::Call { arguments, .. } | End::Activate { arguments, .. } => arguments.as_slice(),
        _ => &[],
    };
    arguments.iter().filter(|a| matches!(a.passing, crate::Passing::Reference)).map(|a| &a.place)
}

/// Whether a program which gets `argument` BY REFERENCE can reach the item `number`: it is in it, or after it in the
/// same record ([`crate::Argument::end`]).
fn reaches(program: &Program, argument: &Place, number: &Place) -> bool {
    let (a, n) = (argument.extent(), number.extent());
    let same_record = || program.records.iter().any(|r| r.contains(&a.start) && r.contains(&n.start));
    argument.area == Area::Own && a.start < n.end && (n.start < a.end || same_record())
}

/// [MF] What a statement uses of the RELATIVE KEYs of [`Program::followed_numbers`]: beside what [`uses`] tells, one which is also
/// the item of ASSIGN, which a statement for its file reads for a message.
pub fn number_uses<'a>(program: &'a Program, operation: &'a Operation) -> Vec<&'a Place> {
    let is_other = |o: &Operation| matches!(o, Operation::SwitchPaths { .. }) || crate::unknown::places(o, None).is_none();
    if program.followed_numbers.is_empty() || !is_other(operation) {
        return Vec::new();
    }
    let mut out = crate::unknown::places(operation, Some(program)).unwrap_or_default();
    out.retain(|p| is_number(program, p));
    out
}

/// Whether a place has bytes of a RELATIVE KEY of [`Program::followed_numbers`].
pub fn is_number(program: &Program, p: &Place) -> bool {
    let e = p.extent();
    p.area == Area::Own && numbers(program).any(|n| n.extent().start < e.end && e.start < n.extent().end)
}

/// [MF] HOSTFD: whether READ of the file leaves the rest of its record area after a shorter record undefined
/// (HRLHLHPDFB02 of Enterprise Developer 2.1), the point UFI041: where [`holds_marks`], and not for lines, which are
/// always followed by spaces.
pub fn rest_in_doubt(file: &File) -> bool {
    holds_marks(file) && !matches!(file.organization, Organization::Lines | Organization::Print)
}

/// Whether some file of the program [`tracks`] or [`holds_marks`], it has items of [`accepted`], or the RELATIVE KEY of
/// one of its files is followed ([`followed_numbers`]), or something is one of [`untold`].
pub fn has_tracked(program: &Program) -> bool {
    program.files.iter().any(|f| tracks(&program.rules, f) || holds_marks(f)) || !program.followed_numbers.is_empty() || accepted(program).next().is_some() || untold(program).next().is_some()
}

/// The same without JSON-STATUS and what the routines for byte-stream files leave, whose use Java checks by itself.
pub fn has_tracked_items(program: &Program) -> bool {
    program.files.iter().any(|f| tracks(&program.rules, f) || holds_marks(f)) || !program.followed_numbers.is_empty() || accepted(program).next().is_some()
}

/// [MF] The items of ACCEPT ... FROM ENVIRONMENT, which are undefined when the variable is not there.
pub fn accepted(program: &Program) -> impl Iterator<Item = &Place> {
    let is_mf = program.rules.surroundings == Surroundings::MicroFocus;
    program.blocks.iter().flat_map(|b| &b.operations).filter_map(move |(o, _)| match o {
        Operation::Outside(Outside::Variable { to, .. }) if is_mf => Some(to),
        _ => None,
    })
}

/// JSON-STATUS of each JSON PARSE which can leave it with a value which no page tells (UXJ032, UXJ033), and what the routines
/// for byte-stream files leave so ([`of_byte_files`]).
pub fn untold(program: &Program) -> impl Iterator<Item = &Place> {
    program.blocks.iter().flat_map(|b| &b.operations).filter_map(|(o, _)| match o {
        Operation::Markup(m) => match &**m {
            Markup::ParseJson(p) if p.indicating.at_null == AtNull::AtUse => Some(&p.status),
            _ => None,
        },
        _ => None,
    }).chain(of_byte_files(program)).chain(results(program))
}

/// [MF] The results of functions of the user, and in a function its returning item: undefined until the function gives it a value
/// (HRLHLHDPF602, the point UCA081).
pub fn results(program: &Program) -> impl Iterator<Item = &Place> {
    let own = program.returning.as_ref().filter(|_| matches!(program.unit, crate::Unit::Function));
    let of_functions = program.blocks.iter().filter_map(|b| match &b.end {
        End::Activate { result, .. } => Some(result),
        _ => None,
    });
    own.into_iter().chain(of_functions)
}

/// [MF] The place of the point UCA081: a look at the returning item of a function which nothing has given a value, in the function or in the
/// statement which refers to it (HRLHLHDPF602, HRLHLHCPRO01U052).
pub fn no_value_text(function: &Program) -> String {
    let item = function.returning.as_ref().map_or("", |r| r.name.as_str());
    format!("not supported: the returning item {item} of the function {} is used, but nothing has given it a value in this activation; MOVE a value to it first, also in front of a CALL which passes it", function.name)
}

/// [MF] Whether a place is in the returning item of the function which `program` is. As an item of UNSTRING it gets all of its characters, or
/// keeps its mark; as that of STRING it gets some.
fn is_returning(program: &Program, p: &Place) -> bool {
    matches!(program.unit, crate::Unit::Function) && program.returning.as_ref().is_some_and(|r| r.area == p.area)
}

/// [MF] RETURN-CODE and the items after RETURNING which can have a status that is not told (UCA051, UCA053, UCA057, UCA058), and the
/// arguments which can be one (UCA059; design/mf-library-byte-streams.md, design/mf-library-files.md).
pub fn of_byte_files(program: &Program) -> impl Iterator<Item = &Place> {
    let of_calls = crate::library::byte_file_calls(program).flat_map(|(e, arguments, returning)| {
        let status = match returning {
            Some(crate::Returning::Item(to)) => Some(to),
            _ => None,
        };
        status.into_iter().chain(crate::library::untold_buffer(e, arguments))
    });
    program.follows_statuses.then_some(&program.return_code).into_iter().chain(of_calls)
}

/// [MF] The item which a condition compares with 0 for being equal: of a status which is not 0, and whose number is not told, that
/// is known (HRCLRHCALL7J).
pub fn compared_with_zero(condition: &Condition) -> Option<&Place> {
    let is_zero = |e: &Expression| matches!(e, Expression::Number(n) if n.value == 0);
    match condition {
        Condition::Numbers(Expression::Item(p), Relation::Equal | Relation::NotEqual, zero) if is_zero(zero) => Some(p),
        Condition::Numbers(zero, Relation::Equal | Relation::NotEqual, Expression::Item(p)) if is_zero(zero) => Some(p),
        Condition::Observed { inner, .. } => compared_with_zero(inner),
        _ => None,
    }
}

/// Why a program ends which uses undefined bytes.
pub use cobaltite_runtime::undefined::text as message;

/// Whether a place can have undefined bytes: one with bytes of [`watched`].
pub fn is_watched(program: &Program, place: &Place) -> bool {
    overlaps(&program.watched, place) || is_unset(program, place)
}

/// [MF] The bytes of [`Program::unset`] which the operations of a block can use, one list for each, and its end: `None` for an end which calls.
#[derive(Clone, Debug, Default)]
pub struct UnsetUses {
    pub operations: Vec<Box<[Range<usize>]>>,
    pub end: Option<Box<[Range<usize>]>>,
}

#[allow(clippy::wildcard_enum_match_arm, reason = "every other condition leaves places through condition_uses")]
fn leaves<'a>(c: &'a Condition, out: &mut Vec<&'a Place>) {
    match c {
        Condition::Not(c) | Condition::Observed { inner: c, .. } => leaves(c, out),
        Condition::And(a, b) | Condition::Or(a, b) => {
            leaves(a, out);
            leaves(b, out);
        }
        _ => out.extend(condition_uses(c)),
    }
}

/// [MF] The bytes of [`Program::unset`] which each activation stores before anything else can use them: what the first statements of the program store
/// one after another, along PERFORMs and GO TOs, up to the first which decides or calls. An activation which begins at an ENTRY has not come there.
#[allow(clippy::wildcard_enum_match_arm, reason = "every other operation stores nothing at once")]
fn set_at_first(program: &Program) -> Vec<Range<usize>> {
    let (mut set, mut used): (Vec<Range<usize>>, Vec<Range<usize>>) = (Vec::new(), Vec::new());
    if !program.entries.is_empty() {
        return set;
    }
    let is_whole = |p: &Place| p.subscripts.is_empty() && p.part.is_none() && p.cut.is_none() && p.slides.is_none();
    let (mut at, mut performed, mut seen) = (program.entry, Vec::new(), 0);
    'blocks: while seen < 1000 {
        seen += 1;
        let block = &program.blocks[at];
        for (o, _) in &block.operations {
            if tells_later(o) {
                break 'blocks;
            }
            used.extend(uses(program, o).into_iter().filter(|p| is_unset(program, p)).map(|p| p.extent()));
            let stored: Vec<Range<usize>> = match o {
                Operation::Move { to, .. } => to.iter().filter(|t| is_whole(t) && is_unset(program, t)).map(|t| t.address..t.address + t.size).collect(),
                Operation::Fill { to, pieces } if is_whole(to) && is_unset(program, to) => pieces.iter().map(|(n, b)| to.address + n..to.address + n + b.len()).collect(),
                _ => Vec::new(),
            };
            set.extend(stored.into_iter().filter(|r| !used.iter().any(|u| u.start < r.end && r.start < u.end)));
        }
        at = match &block.end {
            End::Jump(to) => *to,
            End::Perform { first, last, then, .. } => {
                performed.push((*last, *then));
                *first
            }
            End::Return { procedure, next } => match performed.last() {
                Some((last, then)) if last == procedure => {
                    let then = *then;
                    performed.pop();
                    then
                }
                _ => *next,
            },
            _ => break,
        };
    }
    set
}

fn tells_later(o: &Operation) -> bool {
    matches!(o, Operation::Sql(_) | Operation::Markup(_) | Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) | Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } | Operation::SwitchPaths { .. } | Operation::MessageCount { .. } | Operation::Outside(_))
}

/// These bytes without those.
pub fn without(all: &[Range<usize>], gone: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut out = all.to_vec();
    for g in gone {
        out = out.iter().flat_map(|u| [u.start..u.end.min(g.start), u.start.max(g.end)..u.end]).filter(|r| r.start < r.end).collect();
    }
    out
}

/// [MF] Of [`Program::unset`] the bytes which some statement can read: the others need no mark. All, if a statement tells only while it runs what it reads.
pub fn unset_which_is_read(program: &Program) -> Vec<Range<usize>> {
    if program.unset.is_empty() {
        return Vec::new();
    }
    let left = without(&program.unset, &set_at_first(program));
    if left.is_empty() {
        return left;
    }
    let end_tells_later = |e: &End| matches!(e, End::Cics { .. } | End::Dli { .. } | End::Invoke(_) | End::XmlEvent(_));
    if program.blocks.iter().any(|b| end_tells_later(&b.end) || b.operations.iter().any(|(o, _)| tells_later(o))) {
        return left;
    }
    let mut read: Vec<Range<usize>> = Vec::new();
    let mut add = |places: Vec<&Place>| read.extend(places.into_iter().filter(|p| is_unset(program, p)).map(|p| p.extent()));
    for b in &program.blocks {
        b.operations.iter().for_each(|(o, _)| add(uses(program, o)));
        add(end_uses(program, &b.end));
        if let End::Branch { condition, .. } = &b.end {
            let mut all = Vec::new();
            leaves(condition, &mut all);
            add(all);
        }
    }
    program.files.iter().for_each(|f| add(page_uses(f)));
    read.sort_by_key(|r| r.start);
    let mut joined: Vec<Range<usize>> = Vec::new();
    for r in read {
        match joined.last_mut().filter(|l| r.start <= l.end) {
            Some(l) => l.end = l.end.max(r.end),
            None => joined.push(r),
        }
    }
    let part = |u: &Range<usize>, r: &Range<usize>| u.start.max(r.start)..u.end.min(r.end);
    left.iter().flat_map(|u| joined.iter().map(|r| part(u, r)).filter(|p| p.start < p.end).collect::<Vec<_>>()).collect()
}

pub fn unset_uses(program: &Program) -> Vec<UnsetUses> {
    if program.unset.is_empty() {
        return Vec::new();
    }
    let of = |places: Vec<&Place>| -> Box<[Range<usize>]> {
        let mut out: Vec<Range<usize>> = places.into_iter().filter(|p| is_unset(program, p)).map(|p| p.extent()).collect();
        out.sort_by_key(|r| (r.start, r.end));
        out.dedup();
        out.into()
    };
    program.blocks.iter().map(|b| UnsetUses {
        // A place which the operation fills (`unset_filled`) is no use of `unset` there either: when it is the only one,
        // `is_quiet_for` stays true and `look_before` is not called at each turn (a buffer behind a STRING in a loop).
        operations: b
            .operations
            .iter()
            .map(|(o, _)| {
                let filled = unset_filled(program, o);
                let uses = uses(program, o);
                of(uses.into_iter().filter(|p| !filled.iter().any(|f| std::ptr::eq(*f, *p))).collect())
            })
            .collect(),
        end: called(&b.end).is_none().then(|| {
            let mut all = end_uses(program, &b.end);
            if let End::Branch { condition, .. } = &b.end {
                leaves(condition, &mut all);
            }
            of(all)
        }),
    }).collect()
}

/// [MF] Whether a place has bytes of [`Program::unset`].
pub fn is_unset(program: &Program, place: &Place) -> bool {
    let e = place.extent();
    place.area == Area::Own && program.unset.iter().any(|r| r.start < e.end && e.start < r.end)
}

/// Whether all which an operation changes in storage is followed, so that marks stay.
pub fn is_followed(operation: &Operation) -> bool {
    matches!(
        operation,
        Operation::Move { .. }
            | Operation::Compute { .. }
            | Operation::Divide { .. }
            | Operation::Display { .. }
            | Operation::Fill { .. }
            | Operation::CheckOccurrences { .. }
            | Operation::Open { .. }
            | Operation::Close { .. }
            | Operation::DeleteFile { .. }
            | Operation::Read { .. }
            | Operation::Write { .. }
            | Operation::Rewrite { .. }
            | Operation::Release { .. }
            | Operation::Delete { .. }
            | Operation::Start { .. }
            | Operation::Unlock { .. }
            | Operation::FreeRecordLocks
            | Operation::Alter { .. }
            | Operation::Switch { .. }
            | Operation::ForgetException
            | Operation::Shares { .. }
    )
}

/// The same for the end of a block.
pub fn end_is_followed(end: &End) -> bool {
    matches!(
        end,
        End::Jump(_)
            | End::Branch { .. }
            | End::Altered { .. }
            | End::Switch { .. }
            | End::Perform { .. }
            | End::Debug { .. }
            | End::Return { .. }
            | End::Declare { .. }
    )
}

/// The places whose bytes an operation uses, in order ([`crate::checks`]): its sources, and all which subscripts, reference
/// modification and OCCURS DEPENDING ON of its places use. WRITE and REWRITE use the part of the record which is written,
/// and JSON GENERATE, XML GENERATE and the PARSE statements the items which they come to: both are looked at when they are read.
/// Items which only get something, as those of ACCEPT, SET and RETURNING of ALLOCATE, and the item of ADDRESS OF are not used,
/// but what finds them is.
/// [MF] Nor is a RELATIVE KEY of [`Program::followed_numbers`] which is an item of UNSTRING ... INTO, DELIMITER IN or COUNT IN:
/// it gets all of its characters, or keeps its mark. The same of the returning item of a function; of that of STRING the characters which
/// are filled lose their marks where they are filled, and the others keep them.
pub fn uses<'a>(program: &'a Program, operation: &'a Operation) -> Vec<&'a Place> {
    let all = checks::of_operation(operation, Some(program)).expect("the files of a statement are in its program");
    without_filled(program, operation, checks::defined(all))
}

/// These places of an operation, without those which it fills as a whole: see [`uses`].
fn without_filled<'a>(program: &'a Program, operation: &'a Operation, mut out: Vec<&'a Place>) -> Vec<&'a Place> {
    if let Operation::Unstring { into, .. } = operation {
        let is_number = |p: &Place| p.area == Area::Own && numbers(program).any(|n| n.extent() == p.extent());
        let is_whole = |p: &Place| p.part.is_none() && p.subscripts.is_empty() && (is_number(p) || is_returning(program, p));
        let filled: Vec<&Place> = into.iter().flat_map(|x| std::iter::once(&x.to).chain(&x.delimiter).chain(&x.count)).filter(|p| is_whole(p)).collect();
        out.retain(|p| !filled.iter().any(|f| std::ptr::eq(*f, *p)));
    }
    if let Operation::String { into, .. } = operation {
        out.retain(|p| !(std::ptr::eq(*p, into) && is_returning(program, into)));
    }
    out
}

/// [MF] The places an operation fills whose bytes include bytes of [`Program::unset`]: the item INTO of STRING, and the
/// receivers, DELIMITER and COUNT of UNSTRING. Their unset bytes are no use of the place, in a program with other marks too;
/// the other marks they have are still asked. The bytes which STRING writes are defined, those it leaves keep the mark.
#[allow(clippy::wildcard_enum_match_arm, reason = "only STRING and UNSTRING fill a place which holds no value")]
pub fn unset_filled<'a>(program: &'a Program, operation: &'a Operation) -> Vec<&'a Place> {
    match operation {
        Operation::String { into, .. } if is_unset(program, into) => vec![into],
        Operation::Unstring { into, .. } => into.iter().flat_map(|x| std::iter::once(&x.to).chain(&x.delimiter).chain(&x.count)).filter(|p| is_unset(program, p)).collect(),
        _ => Vec::new(),
    }
}

/// What a WRITE uses beside [`uses`] where it goes to the next page of a file with LINAGE: the values of LINAGE
/// ([`crate::checks`]).
pub fn page_uses(file: &File) -> Vec<&Place> {
    checks::defined(checks::of_page(file))
}

/// What an end which calls passes: the name of what it calls, if it is in storage; each argument,
/// with whether the program or method called gets it BY REFERENCE (and so can change it and reach
/// the rest of its record); and the item of RETURNING. `None` for an end which does not call.
///
/// - CALL, with its arguments as they are passed ("CALL statement", pp. 320 and 321 of the
///   Language Reference of 6.4).
/// - INVOKE: "Arguments specified in an INVOKE statement must be passed BY VALUE" ("BY VALUE
///   phrase", p. 363), so the method gets their values and changes none of them; [MF] those which
///   it gets as a program gets those of a CALL ([`crate::Invoke::cobol`]) are passed as CALL passes
///   them.
/// - EXEC CICS LINK and XCTL with COMMAREA: "the data area is passed, and you must give it the name
///   DFHCOMMAREA in the receiving program" (LINK, COMMAREA option, p. 391 of the CICS TS 5.3
///   Application Programming Reference, SC34-7402), so the program started works in that area, as
///   with BY REFERENCE.
pub struct Called<'a> {
    pub name: Option<&'a Operand>,
    pub arguments: Vec<(&'a Place, bool)>,
    pub returning: Option<&'a Place>,
}

pub fn called(end: &End) -> Option<Called<'_>> {
    fn as_call(arguments: &[crate::Argument]) -> Vec<(&Place, bool)> {
        let passed = arguments.iter().filter(|a| !matches!(a.passing, crate::Passing::Omitted));
        passed.map(|a| (&a.place, matches!(a.passing, crate::Passing::Reference))).collect()
    }
    fn item(r: &crate::Returning) -> Option<&Place> {
        match r {
            crate::Returning::Item(p) => Some(p),
            crate::Returning::Nothing => None,
        }
    }
    match end {
        End::Call { program, arguments, returning, .. } => {
            Some(Called { name: Some(program), arguments: as_call(arguments), returning: returning.as_ref().and_then(item) })
        }
        End::Activate { arguments, result, .. } => Some(Called { name: None, arguments: as_call(arguments), returning: Some(result) }),
        End::Invoke(i) => {
            let arguments = match &i.cobol {
                Some(arguments) => as_call(arguments),
                None => i.arguments.iter().map(|s| (&s.place, false)).collect(),
            };
            Some(Called { name: i.method.as_ref(), arguments, returning: item(&i.returning) })
        }
        End::Cics { command, .. } if matches!(command.command, CicsCommand::Link | CicsCommand::Xctl) => {
            let commarea = command.options.iter().filter(|(name, _)| name == "COMMAREA");
            let arguments = commarea.filter_map(|(_, v)| match v {
                cobaltite_runtime::cics::Value::Area(a) => Some((&a.place, true)),
                _ => None,
            });
            Some(Called { name: None, arguments: arguments.collect(), returning: None })
        }
        _ => None,
    }
}

/// What an end which calls ([`called`]) uses before the program or method is called: the places of
/// its arguments, which it gets with what is in them, and what the name of the program or method is
/// in. BY REFERENCE the item "occupies the same storage area as the data item in the called
/// program", and BY CONTENT that gets its value ("CALL statement", pp. 320 and 321 of the Language
/// Reference of 6.4); BY VALUE "the value of the argument is passed" (INVOKE, "BY VALUE phrase",
/// p. 363). Bytes which READ left undefined are used so when they are passed: no program called
/// carries their marks, as only the places of its own [`watched`] are checked in it, and its
/// LINKAGE items are not.
///
/// The program called can reach more: BY REFERENCE the rest of the record of an argument
/// ([`crate::Argument::end`]). LINK, XCTL, INVOKE and a function of the user use the whole record
/// then. For a CALL the record is [`Check::Behind`], which is left out before the CALL
/// ([`end_uses_before_call`]): as many bytes as what is called reaches are asked for when that is known
/// ([`reach_behind`]). Through the address of a parameter the program called
/// reaches it too: such a run is refused ([`refused_calls`]). And a CALL uses the records of GLOBAL
/// files, which a program contained in this one uses as its own, whatever it calls.
///
/// [MF] A routine which Cobaltite executes uses only the bytes which it reads, and asks for them itself: what is passed BY REFERENCE
/// or BY CONTENT, and what else the program called could reach, is [`Check::Given`], which [`end_uses_of_routine`] leaves out. Where
/// an argument is, its subscripts and OCCURS DEPENDING ON, is used by every CALL, and so is a number BY VALUE.
pub(crate) fn call_uses<'a>(program: &'a Program, end: &'a End) -> Vec<Check<'a>> {
    let mut out = Vec::new();
    let found = |p: &'a Place| {
        let mut places = Vec::new();
        inside(p, &mut places);
        places.into_iter().map(Check::Defined)
    };
    if let Some((e, arguments, _)) = crate::library::byte_file_call(program, end) {
        // What it only gets is not used, but what finds it is.
        for (p, a) in e.parameters.iter().zip(arguments) {
            out.extend(found(&a.place));
            match p.usage {
                cobaltite_rules::libraries::Usage::Written => {}
                cobaltite_rules::libraries::Usage::Length => out.push(Check::Defined(&a.place)),
                _ => out.push(Check::Given(&a.place)),
            }
        }
        return out;
    }
    let Some(c) = called(end) else { return out };
    if let Some(name) = c.name {
        let mut places = Vec::new();
        operand(name, &mut places);
        out.extend(places.into_iter().map(Check::Defined));
    }
    let is_value = |p: &Place| matches!(end, End::Call { arguments, .. } if arguments.iter().any(|a| std::ptr::eq(&a.place, p) && matches!(a.passing, crate::Passing::Value(_))));
    for &(p, _) in &c.arguments {
        out.extend(found(p));
        out.push(if is_value(p) { Check::Defined(p) } else { Check::Given(p) });
    }
    let overlap = |a: &Place, b: &Place| a.area == b.area && a.extent().start < b.extent().end && b.extent().start < a.extent().end;
    for r in program.files.iter().filter(|f| tracks(&program.rules, f)).map(|f| &f.record) {
        let passed = c.arguments.iter().any(|&(a, by_reference)| by_reference && overlap(a, r));
        let is_call = matches!(end, End::Call { .. });
        let global = is_call && program.global_storage.iter().any(|g| g.start < r.extent().end && r.extent().start < g.end);
        if global || passed && !is_call {
            out.push(Check::Given(r));
        } else if passed {
            out.push(Check::Behind(r));
        }
    }
    // [MF] A RELATIVE KEY after an argument, in the same record: the program called can reach it.
    out.extend(numbers(program).filter(|n| passed_by_reference(end).any(|a| reaches(program, a, n))).map(Check::Given));
    out
}

/// How far what a CALL calls can reach from the start of an argument, never past the end of its record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Bytes(usize),
    /// To the end of the record of the argument.
    ToEnd,
}

/// Whether a program of the run has a file which [`tracks`]: without one no argument has undefined bytes after it which READ left.
pub fn can_leave_short<'a>(programs: impl IntoIterator<Item = &'a Program>) -> bool {
    programs.into_iter().any(|p| p.files.iter().any(|f| tracks(&p.rules, f)))
}

/// How far the program `called` reaches from the start of `argument`, which it gets as its parameter `n`, or `None` if nothing after
/// the argument has to be asked for. What the parameter describes at most counts ([`Program::parameter_sizes`]), and not what the program
/// does with it: the items of both "must describe the same number of character positions" (p. 320 of the Language Reference of 6.4) and
/// "must contain the same number of bytes" (p. 261). An argument for which there is no parameter reaches nothing.
pub fn reach_behind(caller: &Program, argument: &crate::Argument, called: &Program, n: usize) -> Option<Reach> {
    let size = *called.parameter_sizes.get(n)?;
    if !can_have_rest(caller, argument) {
        return None;
    }
    match size {
        None => Some(Reach::ToEnd),
        // A length which only the run tells is asked for.
        Some(size) => argument.place.known_size().is_none_or(|known| size > known).then_some(Reach::Bytes(size)),
    }
}

/// The same for something else than a program, whose parameters are not known: what `[[calls]]` of a description tells, DL/I and MQ.
pub fn reach_of_answer(caller: &Program, argument: &crate::Argument) -> Option<Reach> {
    can_have_rest(caller, argument).then_some(Reach::ToEnd)
}

/// Whether there can be bytes after an argument which READ left undefined and which what is called reaches: it is BY REFERENCE, and no
/// copy, and is in the record of a file which [`tracks`], or in a parameter, whose storage a program before can have in one. A MOVE carries
/// marks to other storage only in a program without a CALL ([`carries_marks`]). A parameter whose address is taken or set is not one of
/// these: such a run is refused before it starts ([`refused_calls`]).
fn can_have_rest(caller: &Program, argument: &crate::Argument) -> bool {
    let a = &argument.place;
    let is_in = |r: &Place| r.area == a.area && a.extent().start < r.extent().end && r.extent().start < a.extent().end;
    matches!(argument.passing, crate::Passing::Reference)
        && !argument.is_copy
        && match a.area {
            Area::Parameter(_) | Area::OuterParameter(..) => true,
            Area::Own => caller.files.iter().any(|f| tracks(&caller.rules, f) && is_in(&f.record)),
            _ => false,
        }
}

/// The ends which call ([`called`]) of a run which are refused before the run: those which pass BY
/// REFERENCE an item of a record which READ can leave shorter ([`tracks`]), when a program of the
/// run takes or sets the address of a LINKAGE item ([`Program::addresses_linkage`]). The program
/// called can keep that address of the record ("ADDRESS OF", p. 19 of the Language Reference of
/// 6.4) and read the record through it in a later call, after another READ left its rest undefined
/// ("READ statement notes"), which is not followed. For each the index of the program, the
/// position of the end and why.
pub fn refused_calls(programs: &[Program]) -> Vec<(usize, Position, String)> {
    let mut out = Vec::new();
    if !programs.iter().any(|p| p.addresses_linkage) {
        return out;
    }
    let overlap = |a: &Place, b: &Place| a.area == b.area && a.extent().start < b.extent().end && b.extent().start < a.extent().end;
    for (i, program) in programs.iter().enumerate() {
        let records: Vec<&Place> = program.files.iter().filter(|f| tracks(&program.rules, f)).map(|f| &f.record).collect();
        for b in &program.blocks {
            let Some(c) = called(&b.end) else { continue };
            if let Some((a, _)) = c.arguments.iter().find(|&&(a, by_reference)| by_reference && records.iter().any(|r| overlap(a, r))) {
                let text = format!(
                    "not supported: {} is passed BY REFERENCE, and a program of the run takes the address of a LINKAGE item: a program called could keep the address of the record (\"ADDRESS OF\", p. 19 of the Language Reference of 6.4) and read it later, when a shorter record left its rest undefined (\"READ statement notes\"), which is not followed",
                    a.name
                );
                out.push((i, b.end_position.clone(), text));
            }
        }
    }
    out
}

/// What an end which calls ([`called`]) can change of the storage of the program which calls, so
/// that only the marks of those bytes are forgotten: each argument BY REFERENCE (and the COMMAREA
/// of LINK), and the item of RETURNING; nothing of what INVOKE passes BY VALUE. All other marks
/// stay, so that what is not followed is refused rather than let through: what the program called
/// puts after the end of an argument, in the rest of its record ([`crate::Argument::end`]), or by a
/// statement which is not followed into a GLOBAL, EXTERNAL or addressed record
/// ([`Program::global_storage`]), keeps its marks, and a later use of those bytes is refused.
///
/// [MF] An item of RETURNING which is or has a RELATIVE KEY of [`Program::followed_numbers`] is not told: it keeps its
/// mark if the program is not called, as with ON EXCEPTION, and loses it where it gets what the program gives back.
pub fn call_forgotten<'a>(program: &Program, end: &'a End) -> Vec<&'a Place> {
    // The interpreter, compiled programs and Java forget the marks of what such a routine puts somewhere, and only of that.
    if crate::library::byte_file_call(program, end).is_some() {
        return Vec::new();
    }
    let Some(c) = called(end) else { return Vec::new() };
    let mut out: Vec<&Place> = c.arguments.iter().filter(|(_, by_reference)| *by_reference).map(|(p, _)| *p).collect();
    out.extend(c.returning.filter(|p| !is_number(program, p)));
    out
}

/// The same before the CALL is made. In a program which can have undefined bytes (a file which [`tracks`] or [`holds_marks`], or an item of
/// [`accepted`]) the item of RETURNING of a CALL or INVOKE is not told: "If an EXCEPTION or OVERFLOW occurs, identifier-5 is not changed" (p. 323 of
/// the Language Reference of 6.4), so it loses its marks where it gets the value, and what is after an argument can be it.
pub fn call_forgotten_before<'a>(program: &Program, end: &'a End) -> Vec<&'a Place> {
    let mut out = call_forgotten(program, end);
    let can_be_undefined = || program.files.iter().any(|f| tracks(&program.rules, f) || holds_marks(f)) || accepted(program).next().is_some() || !program.unset.is_empty();
    if matches!(end, End::Call { .. } | End::Invoke(_)) && can_be_undefined() {
        let returning = called(end).and_then(|c| c.returning);
        out.retain(|p| !returning.is_some_and(|r| std::ptr::eq(*p, r)));
    }
    out
}

/// What finds a place: what its subscripts, reference modification and OCCURS DEPENDING ON use. One list for all statements: the walk
/// (`checks::inside`) from which [`crate::checks`] takes it too, which also keeps what is only read as a number.
pub fn finds(place: &Place) -> Vec<&Place> {
    let mut out: Vec<&Place> = Vec::new();
    inside(place, &mut out);
    out
}

/// What an EXEC CICS command, or an EXEC DLI command, uses to find its storage, and its names and numbers, but not the storage which
/// it sends or receives. Of one which does not call ([`called`]) it is what [`end_uses`] has: what the command uses of
/// the program's items before it is done, checked before the command, which then forgets no marks:
/// the interpreter and compiled programs forget those of the bytes which the
/// command puts into storage, where it puts them.
///
/// These are the names and numbers in items, which the command reads whole, and what the
/// subscripts, reference modification and OCCURS DEPENDING ON of each data area use. The bytes
/// which the command sends from a data area are checked where they are taken, exactly those
/// (`sent` of the CICS and DL/I storage of cobaltite-description): with LENGTH, FLENGTH,
/// FROMLENGTH or SEGLENGTH they can be fewer than the item has, or go on past it to the end of its
/// record, and a subscript or reference modification moves them.
///
/// - EXEC CICS: FROM of WRITEQ TS "Specifies the data to be written to temporary storage" (p. 864
///   of the CICS TS 5.3 Application Programming Reference, SC34-7402-00), and so FROM of WRITEQ TD,
///   SEND, START, PUT CONTAINER, WRITE and REWRITE FILE and WEB SEND, COMMAREA of RETURN, RIDFLD,
///   and the others which a command takes. INTO and what the command sets (SET, RESP, RESP2,
///   LENGTH as a target) are received.
/// - EXEC DLI: the I/O area of a segment of ISRT, REPL, DLET and LOAD (FROM), as many bytes as the
///   segment has, the KEYS of a segment, FROM of LOG (by its LENGTH) and the areas of CHKP and
///   SYMCHKP, and the first bytes of ID of XRST; the values of WHERE are names. INTO and
///   KEYFEEDBACK of the GET commands and of RETRIEVE are received ("EXEC DLI commands" of IMS
///   Application Programming APIs).
pub(crate) fn command_uses(end: &End) -> Vec<&Place> {
    use cobaltite_runtime::cics::Value as C;
    let mut out: Vec<&Place> = Vec::new();
    match end {
        End::Cics { command, .. } => {
            for (_, value) in &command.options {
                match value {
                    C::Name(n, _) => operand(n, &mut out),
                    C::Area(a) => out.extend(finds(&a.place)),
                    C::Number(e) => expression(e, &mut out),
                    C::Target(t) => out.extend(finds(t)),
                    C::None | C::Label(_) => {}
                }
            }
            command.resp.iter().chain(&command.resp2).for_each(|t| out.extend(finds(t)));
        }
        End::Dli { command, .. } => {
            command.pcb.iter().for_each(|e| expression(e, &mut out));
            for s in &command.segments {
                for v in std::iter::once(&s.name).chain(&s.lock) {
                    dli_value(v, &mut out);
                }
                if let Some(a) = &s.area {
                    out.extend(finds(&a.place));
                }
                s.length.iter().for_each(|e| expression(e, &mut out));
                for c in s.conditions.iter().flatten() {
                    operand(&c.value, &mut out);
                    c.length.iter().for_each(|e| expression(e, &mut out));
                }
                if let Some((a, n)) = &s.keys {
                    out.extend(finds(&a.place));
                    n.iter().for_each(|e| expression(e, &mut out));
                }
            }
            command.options.iter().for_each(|(_, v)| dli_value(v, &mut out));
        }
        _ => {}
    }
    out
}

fn dli_value<'a>(v: &'a cobaltite_runtime::dli::Value<crate::cics::InProgram>, out: &mut Vec<&'a Place>) {
    use cobaltite_runtime::dli::Value as D;
    match v {
        D::Text(n) => operand(n, out),
        D::Area(a) => out.extend(finds(&a.place)),
        D::Number(e) => expression(e, out),
        D::None => {}
    }
}

/// The places of [`uses`], each with only the bytes which the operation looks at. A MOVE which
/// [`carries`] its bytes does not look at those of its sending item: their marks go with them to
/// the receiving items instead, and only what its subscripts, reference modification and OCCURS
/// DEPENDING ON use is used. In a program which does not carry marks (see [`carries_marks`]) a
/// MOVE of characters to characters which are not JUSTIFIED uses of a longer item only as many
/// bytes as the longest target has: "excess characters on the right are truncated after the
/// receiving item is filled" ("Elementary moves", p. 403 of the Language Reference of 6.4), and a
/// move with a group is such a move ("Group moves", p. 405). With them the places of [`number_uses`].
pub fn used<'a>(program: &'a Program, operation: &'a Operation) -> Vec<Cow<'a, Place>> {
    with_numbers(program, operation, as_moved(program, operation, uses(program, operation)))
}

/// Those of [`used`] which are asked at this moment of the operation. `first`: its [`crate::when::first_at_turn`].
pub fn used_at<'a>(program: &'a Program, operation: &'a Operation, first: usize, moment: Moment) -> Vec<Cow<'a, Place>> {
    let all = checks::defined(checks::at(operation, program, first, moment));
    let out = as_moved(program, operation, without_filled(program, operation, all));
    match moment {
        Moment::Before => with_numbers(program, operation, out),
        // No operation with a receiver which waits is one of those of `number_uses`.
        Moment::Turn(_) => out,
    }
}

/// These places of an operation, each with only the bytes which it looks at.
fn as_moved<'a>(program: &'a Program, operation: &'a Operation, uses: Vec<&'a Place>) -> Vec<Cow<'a, Place>> {
    let mut out: Vec<Cow<Place>> = uses.into_iter().map(Cow::Borrowed).collect();
    if let Operation::Move { from: Operand::Item(from), to } = operation {
        if first_element_copy(operation).is_some() || carries(program, from, to) {
            out.retain(|p| !std::ptr::eq(&**p, from));
        } else if let Some(n) = moved_bytes(from, to) {
            if let Some(i) = out.iter().position(|p| std::ptr::eq(&**p, from)) {
                // The first bytes of it, at the same place.
                out[i] = Cow::Owned(Place { size: n, ..from.clone() });
            }
        }
    }
    out
}

fn with_numbers<'a>(program: &'a Program, operation: &'a Operation, mut out: Vec<Cow<'a, Place>>) -> Vec<Cow<'a, Place>> {
    let numbers: Vec<&Place> = number_uses(program, operation).into_iter().filter(|n| !out.iter().any(|p| std::ptr::eq(&**p, *n))).collect();
    out.extend(numbers.into_iter().map(Cow::Borrowed));
    out
}

/// How many bytes of `from` a MOVE to `to` uses, if not all: the length of the longest target,
/// when all are characters which are not JUSTIFIED and `from` is too, with lengths which do not
/// change. A target whose OCCURS DEPENDING ON is at its end counts with its longest length.
fn moved_bytes(from: &Place, to: &[Place]) -> Option<usize> {
    let plain = |p: &Place| *p.kind == Kind::Text && p.part.is_none() && p.slides.is_none();
    if !plain(from) || from.cut.is_some() || !to.iter().all(plain) {
        return None;
    }
    let n = to.iter().map(|t| t.size).max()?;
    (n < from.size).then_some(n)
}

/// Whether a MOVE from the item `from` puts its bytes into each of `to` as they are, so that
/// what is undefined of them is so in the receiving items, and is an error only where they are
/// used later. That is a move of characters to characters, whose data "is aligned at the leftmost
/// character position, and (if necessary) truncated or padded with spaces at the right"
/// ("Alignment rules", p. 174 of the Language Reference of 6.4; "excess characters on the right
/// are truncated", "Elementary moves", p. 403), or with JUSTIFIED "aligned at the rightmost
/// character position", the leftmost truncated or filled with spaces ("JUSTIFIED clause",
/// p. 198); and a group move, which "is treated as though it were an alphanumeric-to-alphanumeric
/// elementary move" also to a numeric or edited item, "without consideration for the individual
/// elementary items" ("Group moves", p. 405). The IR makes the receiving items of a group move
/// characters, so both are moves of [`Kind::Text`] to [`Kind::Text`] or [`Kind::RightText`].
/// Only in a program which [`carries_marks`], and only into its own storage which no other program
/// uses: not into LINKAGE, EXTERNAL or GLOBAL items ([`Program::global_storage`]); a MOVE to those
/// uses its sending item. So does one of a RELATIVE KEY of [`Program::followed_numbers`], or of a group with it.
pub fn carries(program: &Program, from: &Place, to: &[Place]) -> bool {
    let own = |t: &Place| t.area == Area::Own && !program.global_storage.iter().any(|r| r.start < t.extent().end && t.extent().start < r.end);
    program.carries_undefined && !is_number(program, from) && *from.kind == Kind::Text && to.iter().all(|t| matches!(*t.kind, Kind::Text | Kind::RightText) && own(t))
}

/// [MF] Whether the operation is the copy which FASTINIT makes in INITIALIZE: the bytes of the FILLER items of the first element of a table
/// go to the same items of the other elements (HRLHLHPDF90B). Both places are `FILLER` in the storage of the initialized item, without an
/// item of their own: in the program's own storage, a file record, a LINKAGE or BASED parameter, a GLOBAL or EXTERNAL item. Their bytes
/// go as they are and the marks of undefined bytes go with them, with no use of the source; the interpreter, compiled programs and Java
/// carry them, also in a program which does not [carry](carries) marks of a MOVE.
pub fn first_element_copy(operation: &Operation) -> Option<(&Place, &Place)> {
    let Operation::Move { from: Operand::Item(from), to } = operation else { return None };
    let [to] = &to[..] else { return None };
    let is_filler = |p: &Place| p.item.is_none() && p.name == "FILLER";
    (is_filler(from) && is_filler(to) && from.area == to.area).then_some((from, to))
}

/// Whether marks can go with a MOVE in this program: when none of its statements can read or show bytes without asking for their
/// marks ([`reads_unasked`]), and none lets a program run which sees and changes storage which is not followed here
/// ([`lets_marks_go`]). In a program with one of these a MOVE uses its sending item, so that undefined bytes are told there.
///
/// [`Program::carries_undefined`] is this only for the first program of a run, where the run
/// starts; another program carries no marks if it [`can_return`] ([`not_first`]).
pub fn carries_marks(program: &Program) -> bool {
    program.blocks.iter().all(|b| b.operations.iter().all(|(o, _)| !reads_unasked(o)) && !lets_marks_go(&b.end))
}

/// Whether a statement can read or show bytes without asking whether they are undefined, or names an item which the program does not have.
fn reads_unasked(operation: &Operation) -> bool {
    match operation {
        // They change only some characters of their items ("STRING statement", p. 461 of the Language Reference of 6.4).
        Operation::String { .. } | Operation::Unstring { .. } | Operation::Tally { .. } | Operation::Replace { .. } | Operation::Convert { .. } => true,
        // ACCEPT from the arguments or the environment can leave its item as it is, and so can JSON PARSE and XML PARSE.
        Operation::Outside(_) | Operation::Markup(_) => true,
        // Its field shows what the item has.
        Operation::AcceptOnScreen(_) => true,
        // The area of a CD is not asked for undefined bytes.
        Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } | Operation::SwitchPaths { .. } | Operation::MessageCount { .. } => true,
        // The receiver of its MOVEs is `(line of a report)`, a name which tells a user nothing.
        Operation::Print { .. } => true,
        // Java passes an argument of a section through a variable, which has no marks.
        Operation::SaveFrame(_) => true,
        // It is in a program with SaveFrame, or with Print.
        Operation::RestoreFrame(_) | Operation::PrintPage { .. } => false,
        // They ask for each item which they read (`checks`), or read none.
        Operation::Move { .. } | Operation::Compute { .. } | Operation::Divide { .. } | Operation::Display { .. } | Operation::Fill { .. }
        | Operation::CheckOccurrences { .. } | Operation::Open { .. } | Operation::Close { .. } | Operation::DeleteFile { .. }
        | Operation::Read { .. } | Operation::Write { .. } | Operation::Rewrite { .. } | Operation::Delete { .. } | Operation::Start { .. }
        | Operation::Unlock { .. } | Operation::FreeRecordLocks | Operation::Alter { .. } | Operation::Switch { .. } | Operation::ForgetException
        | Operation::Shares { .. } | Operation::Accept { .. } | Operation::Point { .. } | Operation::PointBy { .. } | Operation::Allocate { .. }
        | Operation::Free { .. } | Operation::SetObject { .. } | Operation::SetClass { .. } | Operation::Pause { .. } | Operation::Count(_)
        | Operation::Fail(_) | Operation::Sql(_) | Operation::Cancel { .. } => false,
        // The records of a sort are asked for at RELEASE and in the files.
        Operation::SortBegin { .. } | Operation::SortUsing { .. } | Operation::SortRecords { .. } | Operation::SortDeclared { .. }
        | Operation::SortGiving { .. } | Operation::SortEnd { .. } | Operation::SortTable { .. } | Operation::Release { .. } | Operation::Return { .. } => false,
        // They ask where they read an item, and for what finds it (`screens.rs`).
        Operation::DisplayOnScreen(_) | Operation::CallForScreen(_) => false,
    }
}

/// Whether the end of a block lets a program run which sees and changes storage which is not followed here. Only these: XML PARSE and
/// the end of a SORT come back to this program. With `false` for one of these a program with a CALL would carry marks, and go on where it has
/// to stop (MUF-139, MUF-237, MLM-147).
fn lets_marks_go(end: &End) -> bool {
    match end {
        End::Call { .. } | End::Invoke(_) | End::Activate { .. } => true,
        End::Cics { command, .. } => matches!(command.command, CicsCommand::Link | CicsCommand::Xctl),
        End::Jump(_) | End::Branch { .. } | End::Altered { .. } | End::Switch { .. } | End::Perform { .. } | End::Debug { .. } | End::Return { .. }
        | End::Declare { .. } | End::Stop { .. } | End::Leave { .. } | End::Chain { .. } | End::Dli { .. } | End::XmlEvent(_) | End::StopSort { .. } => false,
    }
}

/// For a program which is not the first of the run: it carries no marks if it can go back to the
/// program which called it ([`can_return`]). What is called there changes storage which is not
/// followed, also what this program carried marks into, its own WORKING-STORAGE, which
/// keeps its contents until the program is called again. The first program, where the run
/// starts, is not called back to: carrying marks, it has no CALL, so no other program runs.
pub fn not_first(program: &mut Program) {
    if program.carries_undefined && can_return(program) {
        program.carries_undefined = false;
        program.watched = watched(program);
    }
}

/// Whether the program can go back to a program which called it: with PROCEDURE DIVISION USING,
/// or when a GOBACK, an EXIT PROGRAM or the end of the procedure division ([`End::Leave`]) can be
/// reached. What can be reached is taken widely: from the start, each ENTRY and each procedure,
/// which PERFORM, ALTER, declaratives and HANDLE of EXEC CICS go to, along every end.
pub fn can_return(program: &Program) -> bool {
    if !program.parameters.is_empty() {
        return true;
    }
    let mut stack: Vec<usize> = std::iter::once(program.entry)
        .chain(program.entries.iter().map(|e| e.start))
        .chain(program.procedure_starts.iter().copied())
        .chain(program.files.iter().flat_map(|f| f.declaratives.iter().map(|d| d.first)))
        .chain(program.blocks.iter().flat_map(|b| b.operations.iter()).filter_map(|(o, _)| match o {
            Operation::SortBegin { after, .. } | Operation::Alter { to: after, .. } => Some(*after),
            _ => None,
        }))
        .collect();
    let mut seen = vec![false; program.blocks.len()];
    while let Some(b) = stack.pop() {
        if b >= seen.len() || std::mem::replace(&mut seen[b], true) {
            continue;
        }
        let end = &program.blocks[b].end;
        match end {
            End::Leave { .. } => return true,
            End::Stop { .. } => {}
            End::Jump(to) => stack.push(*to),
            End::Branch { yes, no, .. } => stack.extend([*yes, *no]),
            End::Altered { otherwise, .. } => stack.push(*otherwise),
            End::Switch { targets, otherwise, .. } => stack.extend(targets.iter().copied().chain([*otherwise])),
            End::Perform { first, then, .. } | End::Debug { first, then, .. } => stack.extend([*first, *then]),
            End::Return { next, .. } | End::StopSort { next, .. } => stack.push(*next),
            End::Declare { then, otherwise, .. } => stack.extend([*then, *otherwise]),
            End::XmlEvent(x) => stack.extend([x.first, x.ask, x.done]),
            End::Call { then, otherwise, .. } => stack.extend(std::iter::once(*then).chain(*otherwise)),
            End::Chain { otherwise, .. } => stack.extend(otherwise.iter().copied()),
            End::Cics { then, .. } | End::Dli { then, .. } | End::Activate { then, .. } => stack.push(*then),
            End::Invoke(i) => stack.extend(std::iter::once(i.then).chain(i.otherwise)),
        }
    }
    false
}

/// What an operation puts something into, as far as its places are told here: for Java, which defines the item of ACCEPT and of SET of an
/// object before the statement, and for the graph (`flow_trace.rs`). It says nothing about marks: `run`, compiled programs and Java define
/// the bytes where and when they store them, so what gets nothing keeps its marks (design/checks-of-operations.md, "Where marks are
/// taken away"). None is told where nothing of the program is stored, or where who stores it defines it and the places are told elsewhere
/// (`unknown::places`).
///
/// - STRING, UNSTRING and INSPECT use all of their receiving items before ([`uses`]). One can still have a mark then, whose use is only told, as
///   that of what INITIALIZE passed over: it goes where the statement stores a byte (`Marks::defines`, and `Marks::put_back` for INSPECT), and
///   stays on the others. [MF] Those which are not used are not told here: an item of UNSTRING which is or has a RELATIVE KEY of [`Program::followed_numbers`], and the returning item of
///   a function, which lose their marks where they are filled.
/// - ACCEPT puts an item into the whole of its own, as MOVE does. ACCEPT FROM ARGUMENT-VALUE without a next argument leaves its item as it is.
/// - PAUSE, the counts of coverage and failures change nothing.
pub fn stored_into<'a>(program: &Program, operation: &'a Operation) -> Vec<&'a Place> {
    match operation {
        Operation::Accept { to, .. } => vec![to],
        Operation::String { into, pointer, .. } => std::iter::once(into).filter(|p| !is_returning(program, p)).chain(pointer).collect(),
        Operation::Unstring { into, pointer, tally, .. } => into
            .iter()
            .flat_map(|x| std::iter::once(&x.to).chain(x.delimiter.as_ref()).chain(x.count.as_ref()))
            .chain(pointer)
            .chain(tally)
            .filter(|p| !is_number(program, p) && !is_returning(program, p))
            .collect(),
        Operation::Tally { item, phrases } => {
            let item = match item {
                Operand::Item(p) => Some(p),
                _ => None,
            };
            item.into_iter().chain(phrases.iter().map(|(_, c)| c)).collect()
        }
        Operation::Replace { item, .. } | Operation::Convert { item, .. } => vec![item],
        Operation::Outside(o) => match o {
            Outside::CountArguments(to) | Outside::Line(to) | Outside::Value(to) | Outside::Variable { to, .. } => vec![to],
            _ => Vec::new(),
        },
        // SET of pointers, also those which CALL passes: it puts an address into its pointers.
        Operation::Point { to, .. } => to.iter().collect(),
        // ALLOCATE puts the address into the pointers, and what INITIALIZED fills is storage of its own.
        Operation::Allocate { to, .. } => to.iter().collect(),
        // SET UP BY and DOWN BY: the pointer is used, and gets its new address.
        Operation::PointBy { pointer, .. } => vec![pointer],
        // The check of a reference after RETURNING, which changes nothing.
        Operation::SetObject { returned: true, .. } => Vec::new(),
        Operation::SetObject { to, .. } | Operation::SetClass { to, .. } => vec![to],
        Operation::Pause { .. } | Operation::CheckOccurrences { .. } | Operation::Count(_) | Operation::Fail(_) => Vec::new(),
        // EXEC SQL: what it puts into storage the interpreter, compiled programs and Java put through
        // `bytes_mut` of their SQL storage (`Memory`), which forgets the marks of those bytes there, and
        // only of those; a host variable which gets nothing, as one for a NULL or after NOT FOUND, keeps
        // its marks. What it reads of storage, its input host variables ("You use input host variables
        // to pass data to the database", Pro*COBOL Programmer's Guide 10.2, 2-5), also those of the
        // cursor it opens, of FROM, FOR, ABSOLUTE, of LOB buffers, descriptors and SQLDAs, is checked
        // where it is read (`bytes` of that storage), as many rows of a host table as it sends.
        Operation::Sql(_) => Vec::new(),
        // JSON and XML: the same, as each way of running puts what they give through one function (`change` of their storage), and
        // reads each item with another (`bytes`), which looks for marks. After an exception their items keep both.
        Operation::Markup(_) => Vec::new(),
        // Told in `unknown::places`, and defined where they are stored.
        Operation::Move { .. } | Operation::Compute { .. } | Operation::Divide { .. } | Operation::Fill { .. }
        // The record area where it is filled, opened or gone; a FILE STATUS and a RELATIVE KEY where they are set.
        | Operation::Open { .. } | Operation::Close { .. } | Operation::DeleteFile { .. } | Operation::Read { .. } | Operation::Write { .. }
        | Operation::Rewrite { .. } | Operation::Delete { .. } | Operation::Start { .. } | Operation::Unlock { .. }
        // The record of the SD, where one came. SORT stores nothing else than SORT-RETURN and a FILE STATUS.
        | Operation::Return { .. } | Operation::Release { .. } | Operation::SortBegin { .. } | Operation::SortUsing { .. }
        | Operation::SortRecords { .. } | Operation::SortDeclared { .. } | Operation::SortGiving { .. } | Operation::SortEnd { .. }
        // The marks of a table go with its occurrences (`Marks::reorder`); the pointer of FREE gets NULL, where it is stored.
        | Operation::SortTable { .. } | Operation::Free { .. }
        // The marks go with the bytes of the frame.
        | Operation::SaveFrame(_) | Operation::RestoreFrame(_)
        // INTO as many bytes as came; the area of the CD after it was written.
        | Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } | Operation::SwitchPaths { .. } | Operation::MessageCount { .. }
        // What is put into an item from the screen, where it is put.
        | Operation::AcceptOnScreen(_) | Operation::DisplayOnScreen(_) | Operation::CallForScreen(_)
        // Nothing of the program is stored.
        | Operation::Display { .. } | Operation::FreeRecordLocks | Operation::ForgetException | Operation::Switch { .. }
        | Operation::Alter { .. } | Operation::Print { .. } | Operation::PrintPage { .. } | Operation::Shares { .. }
        | Operation::Cancel { .. } => Vec::new(),
    }
}

/// Whether this is the special register JSON-STATUS.
pub fn is_json_status(place: &Place) -> bool {
    place.item.is_none() && place.name == "JSON-STATUS"
}

/// Whether a receiving item of a MOVE which [`carries`] gets the bytes from the right.
pub fn is_justified(to: &Place) -> bool {
    *to.kind == Kind::RightText
}

/// The storage which can have undefined bytes: the record areas of the files which [`tracks`],
/// the items of [`accepted`] and [`untold`], the RELATIVE KEYs of [`followed_numbers`], and the receiving items of each MOVE which [`carries`] bytes of
/// these, and so on. Each place with all occurrences of its tables. Empty if the program has
/// nothing which [`has_tracked`].
pub fn watched(program: &Program) -> Vec<(Area, Range<usize>)> {
    if !has_tracked(program) {
        return Vec::new();
    }
    let mut out: Vec<(Area, Range<usize>)> = program.files.iter().filter(|f| tracks(&program.rules, f) || holds_marks(f)).map(|f| (Area::Own, f.record.address..f.record.address + f.record.size)).collect();
    out.extend(accepted(program).chain(numbers(program)).chain(untold(program)).map(|a| (a.area, a.extent())));
    let moves: Vec<(&Place, &[Place])> = (program.blocks.iter().flat_map(|b| &b.operations))
        .filter_map(|(o, _)| match o {
            Operation::Move { from: Operand::Item(from), to } if carries(program, from, to) => Some((from, to.as_slice())),
            _ => None,
        })
        .collect();
    let mut done = vec![false; moves.len()];
    loop {
        let mut grew = false;
        for (i, (from, to)) in moves.iter().enumerate() {
            if !done[i] && overlaps(&out, from) {
                done[i] = true;
                grew = true;
                out.extend(to.iter().map(|t| (t.area, t.extent())));
            }
        }
        if !grew {
            return out;
        }
    }
}

fn overlaps(watched: &[(Area, Range<usize>)], p: &Place) -> bool {
    let e = p.extent();
    watched.iter().any(|(a, r)| *a == p.area && r.start < e.end && e.start < r.end)
}

/// The places which one comparison uses ([`crate::checks`]). For NOT, AND and OR it is
/// nothing: their conditions are evaluated in turn, and only as far as they matter.
pub fn condition_uses(condition: &Condition) -> Vec<&Place> {
    checks::defined(checks::of_condition(condition))
}

/// The places which the end of a block uses before it goes on ([`crate::checks`]): what a CALL, INVOKE, LINK or XCTL passes
/// ([`call_uses`]), what another command of EXEC CICS and EXEC DLI needs ([`command_uses`]), the expression of GO TO ...
/// DEPENDING ON, the subscripts for USE FOR DEBUGGING, and the item of GOBACK, EXIT PROGRAM or STOP RUN GIVING of Micro Focus, whose
/// bytes go into the system area.
pub fn end_uses<'a>(program: &'a Program, end: &'a End) -> Vec<&'a Place> {
    checks::defined(checks::of_end(program, end))
}

/// The same before the CALL is made: `run`, compiled programs and Java ask for what is after an argument of a CALL in its record when it is known what is
/// called ([`reach_behind`], [`reach_of_answer`]): without the records of its arguments.
pub fn end_uses_before_call<'a>(program: &'a Program, end: &'a End) -> Vec<&'a Place> {
    checks::defined_before_call(checks::of_end(program, end))
}

/// The same for the CALL of a routine which Cobaltite executes, so not where a program of the user, an entry point or an answer of
/// `[[calls]]` has the name: without the arguments BY REFERENCE and BY CONTENT, of which the routine asks for the bytes it reads.
/// After it only the marks of what the routine puts are forgotten, and not [`call_forgotten`].
pub fn end_uses_of_routine<'a>(program: &'a Program, end: &'a End) -> Vec<&'a Place> {
    checks::defined_for_routine(checks::of_end(program, end))
}

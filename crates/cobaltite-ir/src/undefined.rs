//! Bytes of a record area which READ left undefined.
//!
//! By IBM the bytes of the record area after a record which READ gives and which is shorter
//! are undefined ("READ statement notes" in the Language Reference of 6.4), see
//! [`RestOfArea::Undefined`]. A program which uses them is in error. The interpreter, Java
//! and compiled programs find that error by the same rules, which are here:
//!
//! - A READ of a file which [`tracks`] marks the bytes after the record it gives, up to the
//!   end of the record area of the file, with the name of the file.
//! - What is put into storage is not marked any more.
//! - Before an operation the places of [`used`] which are [`is_watched`] must not have marks;
//!   in a condition the same holds for those of [`condition_uses`] of each comparison which is
//!   evaluated, and for WRITE and REWRITE for the part of the record which is written. A use of
//!   marked bytes ends the program with [`message`].
//! - All marks are forgotten before each operation of a statement which [`forgetting`] has,
//!   and before each end which is not [`end_is_followed`]: those of statements which change
//!   storage in ways which are not followed, such as ACCEPT, STRING, INSPECT and CALL.
//!
//! Only places of the program's own storage are checked: that is where the record areas of
//! the files which can have marks are, see [`tracks`].
//!
//! [MF] ACCEPT ... FROM ENVIRONMENT leaves its item undefined when the variable is not there
//! (HRLHLHPDF801): it marks the item then, by the same rules, and the items of [`accepted`] are
//! watched too. As the ACCEPT is not followed, the marks before it are forgotten first.

use std::borrow::Cow;
use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_runtime::files::Organization;
use cobaltite_runtime::{Decimal, Kind};

use cobaltite_rules::Surroundings;

use crate::{Area, Condition, End, Expression, File, Given, Operand, Operation, Outside, Part, Place, Position, Program, RestOfArea, Rules};

/// Where a statement is: the file, the line and the column of its [`Position`].
pub type At = (Option<Rc<str>>, i32, i32);

pub fn at(p: &Position) -> At {
    (p.file.clone(), p.line, p.column)
}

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

/// Whether some file of the program [`tracks`], or it has items of [`accepted`].
pub fn has_tracked(program: &Program) -> bool {
    program.files.iter().any(|f| tracks(&program.rules, f)) || accepted(program).next().is_some()
}

/// [MF] The items of ACCEPT ... FROM ENVIRONMENT, which are undefined when the variable is not there.
pub fn accepted(program: &Program) -> impl Iterator<Item = &Place> {
    let is_mf = program.rules.surroundings == Surroundings::MicroFocus;
    program.blocks.iter().flat_map(|b| &b.operations).filter_map(move |(o, _)| match o {
        Operation::Outside(Outside::Variable { to, .. }) if is_mf => Some(to),
        _ => None,
    })
}

/// Why a program ends which uses undefined bytes.
pub use cobaltite_runtime::undefined::text as message;

/// Whether a place can have undefined bytes: one which starts in the record area of a file
/// which [`tracks`], or which has bytes of an item of [`accepted`].
pub fn is_watched(program: &Program, place: &Place) -> bool {
    (place.area == Area::Own
        && program.files.iter().any(|f| tracks(&program.rules, f) && (f.record.address..f.record.address + f.record.size).contains(&place.address)))
        || accepted(program).any(|a| a.area == place.area && a.address < place.address + place.size && place.address < a.address + a.size)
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
            | Operation::Open { .. }
            | Operation::Close { .. }
            | Operation::Read { .. }
            | Operation::Write { .. }
            | Operation::Rewrite { .. }
            | Operation::Delete { .. }
            | Operation::Start { .. }
            | Operation::Unlock { .. }
            | Operation::Alter { .. }
            | Operation::Switch { .. }
            | Operation::ForgetException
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

/// The statements before whose operations all marks are forgotten: those with an operation or
/// an end which is not followed. Empty if no file of the program [`tracks`].
pub fn forgetting(program: &Program) -> HashSet<At> {
    let mut out = HashSet::new();
    if !has_tracked(program) {
        return out;
    }
    for b in &program.blocks {
        out.extend(b.operations.iter().filter(|(o, _)| !is_followed(o)).map(|(_, p)| at(p)));
        if !end_is_followed(&b.end) {
            out.insert(at(&b.end_position));
        }
    }
    out
}

/// The places whose bytes an operation which [`is_followed`] uses, in order: its sources, and
/// all which subscripts, reference modification and OCCURS DEPENDING ON of its places use.
/// WRITE and REWRITE use the part of the record which is written, which is only known when
/// they are executed.
pub fn uses(operation: &Operation) -> Vec<&Place> {
    let mut out = Vec::new();
    match operation {
        Operation::Move { from, to } => {
            operand(from, &mut out);
            to.iter().for_each(|t| inside(t, &mut out));
        }
        Operation::Compute { value, stores, .. } => {
            expression(value, &mut out);
            for s in stores {
                inside(&s.to, &mut out);
                s.with.iter().for_each(|e| expression(e, &mut out));
            }
        }
        Operation::Divide { dividend, divisor, quotient, remainder, .. } => {
            expression(dividend, &mut out);
            expression(divisor, &mut out);
            inside(&quotient.to, &mut out);
            quotient.with.iter().for_each(|e| expression(e, &mut out));
            inside(remainder, &mut out);
        }
        Operation::Display { items, .. } => items.iter().for_each(|i| operand(i, &mut out)),
        Operation::Fill { to, .. } => inside(to, &mut out),
        _ => {}
    }
    out
}

/// The places of [`uses`], each with only the bytes which the operation uses of it. A MOVE of
/// characters to characters which are not JUSTIFIED fills each target from the left and leaves
/// out what is longer than it: "excess characters on the right are truncated after the
/// receiving item is filled" (alphanumeric receiving items under "Elementary moves", p. 403 of
/// the Language Reference of 6.4), and a move with a group is such a move ("Group moves",
/// p. 405). So of a longer item only as many bytes as the longest target has are used.
pub fn used(operation: &Operation) -> Vec<Cow<'_, Place>> {
    let mut out: Vec<Cow<Place>> = uses(operation).into_iter().map(Cow::Borrowed).collect();
    if let Operation::Move { from: Operand::Item(from), to } = operation {
        if let Some(n) = moved_bytes(from, to) {
            if let Some(i) = out.iter().position(|p| std::ptr::eq(&**p, from)) {
                let number = |n: usize| Expression::Number(Decimal::new(n as i128, 0));
                let part = Part { start: number(1), length: Some(number(n)), width: 1, may_be_empty: false };
                out[i] = Cow::Owned(Place { part: Some(Box::new(part)), ..from.clone() });
            }
        }
    }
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

/// The places which a comparison or a class condition uses. For NOT, AND and OR it is
/// nothing: their conditions are evaluated in turn, and only as far as they matter.
pub fn condition_uses(condition: &Condition) -> Vec<&Place> {
    let mut out = Vec::new();
    match condition {
        Condition::Numbers(a, _, b) => {
            expression(a, &mut out);
            expression(b, &mut out);
        }
        Condition::Texts(a, _, b) => {
            operand(a, &mut out);
            operand(b, &mut out);
        }
        Condition::Class(p, _) | Condition::Characters(p, _) => place(p, &mut out),
        // What it observes is the condition itself.
        Condition::Observed { inner, .. } => return condition_uses(inner),
        Condition::Like(a, b, _) => {
            operand(a, &mut out);
            operand(b, &mut out);
        }
        _ => {}
    }
    out
}

/// The places which the end of a block uses before it goes on.
pub fn end_uses(end: &End) -> Vec<&Place> {
    let mut out = Vec::new();
    if let End::Switch { on, .. } = end {
        expression(on, &mut out);
    }
    out
}

/// A place and what it depends on.
pub(crate) fn place<'a>(p: &'a Place, out: &mut Vec<&'a Place>) {
    inside(p, out);
    out.push(p);
}

/// What the bytes of a place depend on.
pub(crate) fn inside<'a>(p: &'a Place, out: &mut Vec<&'a Place>) {
    for s in &p.subscripts {
        expression(&s.value, out);
    }
    if let Some(slides) = &p.slides {
        slides.before.iter().chain(slides.strides.iter().flatten()).chain(&slides.size).for_each(|c| cut(c, out));
    }
    if let Some(c) = &p.cut {
        cut(c, out);
    }
    if let Some(part) = &p.part {
        expression(&part.start, out);
        part.length.iter().for_each(|e| expression(e, out));
    }
}

fn cut<'a>(c: &'a crate::Cut, out: &mut Vec<&'a Place>) {
    expression(&c.count, out);
    c.within.iter().for_each(|c| cut(c, out));
}

pub(crate) fn expression<'a>(e: &'a Expression, out: &mut Vec<&'a Place>) {
    match e {
        Expression::Item(p) => place(p, out),
        Expression::Function(f) => {
            f.text.iter().for_each(|o| operand(o, out));
            for n in &f.numbers {
                match n {
                    Given::One(e) => expression(e, out),
                    Given::Every(e) => every(e, out),
                }
            }
            for t in &f.texts {
                match t {
                    Given::One(o) => operand(o, out),
                    Given::Every(e) => every(e, out),
                }
            }
        }
        Expression::Negate(e) => expression(e, out),
        Expression::Binary { left, right, .. } => {
            expression(left, out);
            expression(right, out);
        }
        Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
    }
}

pub(crate) fn operand<'a>(o: &'a Operand, out: &mut Vec<&'a Place>) {
    match o {
        Operand::Item(p) => place(p, out),
        Operand::Function(f) => {
            for a in &f.arguments {
                match a {
                    Given::One(o) => operand(o, out),
                    Given::Every(e) => every(e, out),
                }
            }
            f.numbers.iter().for_each(|e| expression(e, out));
            if let Some(part) = &f.part {
                expression(&part.start, out);
                part.length.iter().for_each(|e| expression(e, out));
            }
        }
        Operand::Text(_) | Operand::National(_) | Operand::Number(..) | Operand::Figurative(_) => {}
    }
}

/// ALL as a subscript: the first occurrence, and the numbers of occurrences.
fn every<'a>(e: &'a crate::Every, out: &mut Vec<&'a Place>) {
    for t in &e.tables {
        expression(&t.count, out);
    }
    place(&e.place, out);
}

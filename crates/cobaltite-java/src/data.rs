//! The data: which items are needed, what they are called in Java, and the
//! fields and classes for them.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Area, Condition, Cut, End, Every, Expression, FileId, FirstValue, Given, Operand, Operation, Part, Phrase, Place, Pointers, Region};
use cobaltite_runtime::{move_to, Editing, Figurative, Kind, Number, Signs, Repr, SignPlace, Source};
use cobaltite_semantics::{Category, DataItem, Definition, ItemId, Section, Usage};

use crate::areas::{first_of, Areas};
use crate::names::{camel, class_name, common_prefix, without_prefix, Scope, AREA, IMPORTED, JAVA_LANG};
use crate::nest::Program;
use crate::stored::Format;
use crate::syntax::{error, position, Result};
use crate::texts::quoted;
use crate::{comments, Translator};

/// A program in another one starts with those of that.
#[derive(Clone, Default)]
pub(crate) struct Fields {
    pub names: HashMap<ItemId, String>,
    /// Of groups.
    pub classes: HashMap<ItemId, String>,
    /// By the program which has it, and the COBOL name.
    pub indexes: HashMap<(usize, String), String>,
    /// The field `xIsSet` of each index which is looked at (T1350), by the program which has it and the index's COBOL name.
    pub index_set: HashMap<(usize, String), String>,
    /// The same, by the program which has it and the address of the byte which says whether the call SET it.
    pub flag_set: HashMap<(usize, usize), String>,
    /// The fields and methods for the places of reports, see `reports.rs`.
    pub report_places: HashMap<(usize, String), String>,
    pub report_lines: Vec<(String, usize)>,
    pub report_items: Vec<crate::reports::ReportItem>,
    /// The methods for the routines of reports, by their procedures in the IR, with their first blocks.
    pub report_routines: std::collections::BTreeMap<usize, (usize, String)>,
    /// The objects of the programs in it.
    pub programs: HashMap<usize, String>,
    /// The methods for level 88.
    pub condition_names: HashMap<usize, String>,
    /// Groups which need a method for that.
    pub read_as_text: HashSet<ItemId>,
    pub set_as_text: HashSet<ItemId>,
    pub initialized: HashSet<ItemId>,
    /// The same for those with an OCCURS DEPENDING ON which is not all used.
    pub counted: HashSet<ItemId>,
    /// The names of fields of the program, and of its methods.
    pub top: Scope,
    pub methods: Scope,
    /// Records which are used, and where they are in memory. Parameters are
    /// elsewhere.
    pub records: Vec<(ItemId, Option<usize>)>,
    /// Other descriptions of the same storage, which are not used.
    pub hidden: HashSet<ItemId>,
    pub areas: Areas,
    /// What sets the values in tables of groups which do not all start with
    /// the same ones.
    pub starts: Vec<String>,
    /// Variables of loops, which nothing else uses.
    pub locals: HashSet<Definition>,
    /// The method which sets the LOCAL-STORAGE SECTION for each call.
    pub start_local_storage: Option<String>,
    /// For each file its field, and the record which is used.
    pub files: Vec<String>,
    /// The items which are keys of files, or the first parts of them, by the
    /// program with the file, the file, the key and the length.
    pub keys: HashMap<(usize, FileId, usize, usize), ItemId>,
    pub file_records: Vec<Option<ItemId>>,
    /// The field of each file of this program; `files` has what its statements write, which is a method for an EXTERNAL one.
    pub file_fields: Vec<String>,
    /// Records which have no field, see `find_passing_records`.
    pub passing: HashSet<ItemId>,
    /// The field with the order of PROGRAM COLLATING SEQUENCE, a `Cobol.Order`.
    pub collation: Option<String>,
    /// EXTERNAL records, which are areas: the index of each in the `externals` of the IR.
    pub externals: HashMap<ItemId, usize>,
}

impl Fields {
    /// An item with all it is in, from the outside.
    pub fn chain(&self, p: &Program, item: ItemId) -> Vec<ItemId> {
        let mut out: Vec<ItemId> = std::iter::successors(Some(item), |&i| p.items[i].parent).collect();
        out.reverse();
        out
    }

    /// Where a record is in memory, if it is there.
    pub fn base_of(&self, record: ItemId) -> Option<usize> {
        self.records.iter().find(|r| r.0 == record)?.1
    }
}

/// What programs need of the classes of those around them.
pub(crate) struct Needs {
    read_as_text: HashSet<ItemId>,
    set_as_text: HashSet<ItemId>,
    initialized: HashSet<ItemId>,
    views_initialized: HashSet<ItemId>,
    counted: HashSet<ItemId>,
    views_counted: HashSet<ItemId>,
    conditions: HashMap<usize, Condition>,
    return_code: bool,
    markup_registers: BTreeSet<&'static str>,
}

/// The item whose description an item has: itself, or the one item which it
/// RENAMES.
pub(crate) fn description_of(p: &Program, item: ItemId) -> ItemId {
    match p.items[item].renames {
        Some((first, last)) if first == last => description_of(p, first),
        _ => item,
    }
}

/// The bytes of an index: 4 bytes, or 2 with OLDINDEX of Micro Focus, whose digits fit those bytes (see `index` in cobaltite-ir).
pub(crate) fn index_number(p: &Program) -> Number {
    let native = Repr::Native { is_little: p.is_little_endian };
    match p.index_bytes {
        Some(2) => Number { repr: native, signed: false, ..Number::counter(4) },
        _ => Number { repr: native, ..Number::counter(9) },
    }
}

/// How a numeric item in fixed point is stored, if it is one which Java has a
/// type for.
pub(crate) fn number_of_item(p: &Program, item: ItemId) -> Option<Number> {
    let i = &p.items[item];
    if let Some((first, _)) = i.renames.filter(|(a, b)| a == b) {
        return number_of_item(p, first);
    }
    // In 2 bytes with OLDINDEX of Micro Focus, see `index` in cobaltite-ir.
    if i.usage == Usage::Index {
        return Some(index_number(p));
    }
    let native = Repr::Native { is_little: p.is_little_endian };
    // SQL-CONTEXT of Pro*COBOL: as `cobaltite-ir` has it, a handle of S9(9) COMP.
    if i.usage.sql_pseudo() == Some(cobaltite_semantics::SqlPseudo::Context) {
        return Some(Number { repr: if p.cuts_binaries { Repr::Binary } else { Repr::WholeBinary }, digits: 9, scale: 0, signed: true, signs: Signs::Ascii });
    }
    if let Some((digits, signed)) = i.layout.and_then(|l| i.usage.as_native(l.size)) {
        return Some(Number { repr: native, digits, scale: 0, signed, signs: Signs::Ascii });
    }
    // As the intermediate representation has them: COMP-5 and COMP-X which keep the last bytes, and
    // BINARY (n) of Micro Focus with n bytes.
    let wrapped = |is_little| Repr::Wrapped { is_little: is_little && p.is_little_endian };
    if i.usage_bytes.is_some() {
        let picture = i.picture.as_ref().filter(|x| x.category == Category::Numeric && !i.blank_when_zero)?;
        let repr = cobaltite_ir::binary_repr(&i.usage, p.cuts_binaries, p.wraps_binaries, p.is_little_endian)?;
        return Some(Number { repr, digits: picture.digits, scale: picture.scale, signed: picture.signed, signs: Signs::Ascii });
    }
    let comp5_number = matches!(i.usage, Usage::NativeBinary)
        && match p.settings.rules.comp_5_characters {
            Some(cobaltite_rules::Comp5Characters::Number) => true,
            Some(cobaltite_rules::Comp5Characters::NumberWithoutLevel88) => !i.has_conditions,
            _ => false,
        };
    let compx_number = matches!(i.usage, Usage::CompX) && p.wraps_binaries;
    if comp5_number || compx_number {
        let picture = i.picture.as_ref().filter(|_| !i.blank_when_zero)?;
        let repr = if p.wraps_binaries { wrapped(i.usage == Usage::NativeBinary) } else { native };
        // PIC X(2) COMP-X is a number with 2 bytes, which holds all they hold; DISPLAY shows 4 digits (Number::digits_shown).
        // GnuCOBOL's PIC X(n) COMP-5 has the digits m of the table (2, 4, 7, 9, 12, 14, 16, 18).
        return match picture.category {
            Category::Numeric => Some(Number { repr, digits: picture.digits, scale: picture.scale, signed: picture.signed, signs: Signs::Ascii }),
            Category::Alphanumeric if (1..=16).contains(&picture.positions) => {
                let digits = if p.wraps_binaries { Number::digits_held(picture.positions as usize) } else { Number::digits_of_alphanumeric(picture.positions as usize).unwrap_or(Number::digits_held(picture.positions as usize)) };
                Some(Number { repr, digits, scale: 0, signed: false, signs: Signs::Ascii })
            }
            _ => None,
        };
    }
    let picture = i.picture.as_ref().filter(|x| x.category == Category::Numeric && !i.blank_when_zero)?;
    let repr = match i.usage {
        Usage::Display => Repr::Zoned(match i.sign.map(|s| (s.leading, s.separate)) {
            None | Some((false, false)) => SignPlace::Last,
            Some((true, true)) => SignPlace::Leading,
            Some((false, true)) => SignPlace::Trailing,
            Some((true, false)) => SignPlace::First,
        }),
        Usage::Packed => Repr::Packed,
        // A digit in each byte: COMP of RM/COBOL, COMP-2 with COMP2"DECIMAL".
        Usage::Decimal => Repr::Decimal,
        // Packed without a sign, as COMP-6 of RM/COBOL, whose picture has no S.
        Usage::Other(ref u) if !picture.signed && matches!(p.rules.storage.usage(u), Some(cobaltite_semantics::UsageSize::TwoDigitsPerByte | cobaltite_semantics::UsageSize::PackedBySign)) => Repr::UnsignedPacked,
        Usage::Binary => Repr::Binary,
        // [MF] COMP-6"1".
        Usage::Other(ref u) if p.rules.storage.usage(u) == Some(&cobaltite_semantics::UsageSize::AsComp) => Repr::Binary,
        Usage::NativeBinary => native,
        _ => return None,
    };
    Some(Number { repr, digits: picture.digits, scale: picture.scale, signed: picture.signed, signs: Signs::Ascii })
}

pub(crate) fn is_national(i: &DataItem) -> bool {
    i.usage == Usage::National && i.picture.as_ref().is_some_and(|p| matches!(p.category, Category::National | Category::NationalEdited))
}

pub(crate) fn is_text(i: &DataItem) -> bool {
    let is_display = i.usage == Usage::Display
        && i.picture.as_ref().is_some_and(|p| {
            use Category::*;
            matches!(p.category, Alphabetic | Alphanumeric | AlphanumericEdited | NumericEdited | ExternalFloat)
                || (p.category == Numeric && i.blank_when_zero)
        });
    // USAGE NCHAR and JAPANESE of Micro Focus are only their bytes: the intermediate
    // representation refuses all which uses one of them by itself, as the interpreter does not
    // know their code page, so only the groups with them are used.
    // [GC] PIC X(n) COMP-5 which is no number (a level 88, or GC+GCOS) is the characters of its bytes.
    let is_binary_text = i.usage == Usage::NativeBinary
        && i.picture.as_ref().is_some_and(|p| p.category == Category::Alphanumeric);
    is_display || is_national(i) || is_binary_text || matches!(&i.usage, Usage::Other(u) if u == "NCHAR" || u == "JAPANESE")
}

pub(crate) fn size_of(i: &DataItem) -> usize {
    i.layout.map_or(0, |l| l.size as usize)
}

/// What is set for a file: the FILE STATUS and the RELATIVE KEY.
pub(crate) fn places_of_file(f: &cobaltite_ir::File) -> impl Iterator<Item = &Place> {
    f.status.iter().chain(&f.length).chain(f.keyed.as_ref().and_then(|k| k.number.as_ref()))
}

/// The places in the parts of the program which can be translated.
pub(crate) fn places(p: &cobaltite_ir::Program) -> Vec<&Place> {
    places_in(p, &p.blocks.iter().collect::<Vec<_>>())
}

/// The same with only these blocks of it.
pub(crate) fn places_in<'p>(p: &'p cobaltite_ir::Program, blocks: &[&'p cobaltite_ir::Block]) -> Vec<&'p Place> {
    let mut out = Vec::new();
    p.files.iter().flat_map(places_of_file).for_each(|s| place(s, &mut out));
    // The item with the name of a file.
    p.files.iter().for_each(|f| operand(&f.assigned, &mut out));
    // The numbers of lines of LINAGE.
    for l in p.files.iter().filter_map(|f| f.linage.as_ref()) {
        [&l.lines, &l.top, &l.bottom].into_iter().chain(&l.footing).for_each(|e| expression(e, &mut out));
    }
    for b in blocks {
        b.operations.iter().for_each(|(o, _)| operation_places(o, &mut out));
        end_places(&b.end, &mut out);
    }
    // EXEC SQL: its host variables and the areas of its statements.
    p.cursors.iter().for_each(|c| c.each_place(&mut |p| out.push(p)));
    p.sql_area.each_place(&mut |p| out.push(p));
    out
}

/// The items with the numbers of occurrences, and what these depend on.
fn counts<'p>(c: &'p Cut, out: &mut Vec<&'p Place>) {
    expression(&c.count, out);
    c.within.iter().for_each(|c| counts(c, out));
}

/// The places of an operation.
pub(crate) fn operation_places<'p>(o: &'p Operation, out: &mut Vec<&'p Place>) {
    match o {
        Operation::Move { from, to } => {
            operand(from, out);
            to.iter().for_each(|t| place(t, out));
        }
        Operation::Compute { value, stores, .. } => {
            expression(value, out);
            for s in stores {
                place(&s.to, out);
                s.with.iter().for_each(|e| expression(e, out));
            }
        }
        Operation::Divide { dividend, divisor, quotient, remainder, .. } => {
            expression(dividend, out);
            expression(divisor, out);
            place(&quotient.to, out);
            place(remainder, out);
        }
        Operation::Display { items, .. } | Operation::Cancel { programs: items } => items.iter().for_each(|i| operand(i, out)),
        Operation::Fill { to, .. } | Operation::Accept { to, .. } => place(to, out),
        Operation::CheckOccurrences { cut, .. } => counts(cut, out),
        Operation::String { items, into, pointer } => {
            for (item, delimiter) in items {
                operand(item, out);
                delimiter.iter().for_each(|d| operand(d, out));
            }
            std::iter::once(into).chain(pointer).for_each(|p| place(p, out));
        }
        Operation::Unstring { from, delimiters, into, pointer, tally } => {
            operand(from, out);
            delimiters.iter().for_each(|d| operand(&d.0, out));
            let fields = into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter).chain(&f.count));
            fields.chain(pointer).chain(tally).for_each(|p| place(p, out));
        }
        Operation::Tally { item, phrases } => {
            operand(item, out);
            for (p, counter) in phrases {
                phrase(p, out);
                place(counter, out);
            }
        }
        Operation::Replace { item, phrases } => {
            place(item, out);
            for (p, by) in phrases {
                phrase(p, out);
                operand(by, out);
            }
        }
        Operation::Convert { item, from, to, region: r } => {
            place(item, out);
            operand(from, out);
            operand(to, out);
            region(r, out);
        }
        Operation::Start { size, .. } => size.iter().for_each(|e| expression(e, out)),
        Operation::Write { record, advance, .. } => {
            place(record, out);
            if let Some(cobaltite_ir::Advance::Lines(n)) = advance {
                expression(n, out);
            }
        }
        Operation::Rewrite { record, .. } | Operation::Release { record, .. } => place(record, out),
        Operation::Point { to, at } => {
            to.iter().for_each(|t| place(t, out));
            address(at, out);
        }
        Operation::PointBy { pointer, by } => {
            place(pointer, out);
            expression(by, out);
        }
        Operation::Allocate { size, first, to, .. } => {
            expression(size, out);
            first.iter().for_each(|o| operand(o, out));
            to.iter().for_each(|t| place(t, out));
        }
        Operation::Free { pointer } => place(pointer, out),
        Operation::SetObject { to, from, .. } => std::iter::once(to).chain(from).for_each(|p| place(p, out)),
        Operation::SetClass { to, .. } => place(to, out),
        Operation::Sql(s) => s.each_place(&mut |p| out.push(p)),
        // Without the special registers, which are fields of their own and no items.
        Operation::Markup(m) => {
            crate::markup::items(m).into_iter().for_each(|p| place(p, out));
            crate::markup::names(m).into_iter().for_each(|o| operand(o, out));
            crate::markup::counts(m).into_iter().for_each(|e| expression(e, out));
        }
        Operation::Outside(what) => match what {
            cobaltite_ir::Outside::CountArguments(to) | cobaltite_ir::Outside::NextArgument(to) | cobaltite_ir::Outside::Line(to) | cobaltite_ir::Outside::Value(to) => place(to, out),
            cobaltite_ir::Outside::Variable { name, to } => {
                operand(name, out);
                place(to, out);
            }
            cobaltite_ir::Outside::ChooseArgument(n) => expression(n, out),
            cobaltite_ir::Outside::SetLine(o) | cobaltite_ir::Outside::Name(o) | cobaltite_ir::Outside::SetValue(o) => operand(o, out),
            cobaltite_ir::Outside::SetVariable { name, value } => {
                operand(name, out);
                operand(value, out);
            }
        },
        // These are refused where the statement is.
        // Without a place, or with one which is not told here.
        Operation::Count { .. } | Operation::Pause { .. } | Operation::Unlock { .. } | Operation::FreeRecordLocks { .. } | Operation::ForgetException { .. }
        | Operation::Switch { .. } | Operation::Alter { .. } | Operation::Open { .. } | Operation::Close { .. } | Operation::DeleteFile { .. }
        | Operation::Read { .. } | Operation::Print { .. } | Operation::PrintPage { .. } | Operation::Shares { .. } | Operation::Fail { .. }
        | Operation::SaveFrame { .. } | Operation::RestoreFrame { .. } | Operation::Delete { .. } | Operation::SortBegin { .. } | Operation::SortUsing { .. }
        | Operation::SortRecords { .. } | Operation::SortGiving { .. } | Operation::SortDeclared { .. } | Operation::SortEnd { .. } | Operation::SortTable { .. }
        | Operation::Return { .. } | Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } | Operation::SwitchPaths { .. }
        | Operation::MessageCount { .. } | Operation::DisplayOnScreen { .. } | Operation::AcceptOnScreen { .. } | Operation::CallForScreen { .. } => {}
    }
}

pub(crate) fn address<'p>(a: &'p cobaltite_ir::Address, out: &mut Vec<&'p Place>) {
    match a {
        cobaltite_ir::Address::Of(p) | cobaltite_ir::Address::In(p) => place(p, out),
        cobaltite_ir::Address::Program(o) | cobaltite_ir::Address::Outermost(o) => operand(o, out),
        cobaltite_ir::Address::Null => {}
    }
}

/// The places whose addresses a condition compares, which looks at none of their bytes.
pub(crate) fn addressed<'p>(c: &'p Condition, out: &mut Vec<&'p Place>) {
    match c {
        Condition::And(a, b) | Condition::Or(a, b) => [a, b].into_iter().for_each(|c| addressed(c, out)),
        Condition::Not(c) => addressed(c, out),
        Condition::Observed { inner, .. } => addressed(inner, out),
        Condition::Addresses(a, _, b) => {
            for a in [a, b] {
                if let cobaltite_ir::Address::Of(p) = a {
                    out.push(p);
                }
            }
        }
        Condition::Always(_)
        | Condition::Numbers(..)
        | Condition::Texts(..)
        | Condition::MixedTexts(..)
        | Condition::MayBeBetween { .. }
        | Condition::Same(..)
        | Condition::Class(..)
        | Condition::Characters(..)
        | Condition::Switch(..)
        | Condition::Debugging
        | Condition::Failed
        | Condition::Succeeded
        | Condition::AreaKept
        | Condition::Sql(_)
        | Condition::Fail(_)
        | Condition::Like(..)
        | Condition::Omitted(_)
        | Condition::Called
        | Condition::InstanceOf { .. } => {}
    }
}

/// The places which the end of a block uses.
pub(crate) fn end_places<'p>(end: &'p End, out: &mut Vec<&'p Place>) {
    match end {
        End::Branch { condition: c, .. } => condition(c, out),
        End::Switch { on, .. } => expression(on, out),
        End::Call { program, arguments, returning, .. } => {
            operand(program, out);
            for a in arguments {
                place(&a.place, out);
                if let cobaltite_ir::Passing::Value(from) = &a.passing {
                    operand(from, out);
                }
            }
            if let Some(cobaltite_ir::Returning::Item(to)) = returning {
                place(to, out);
            }
        }
        End::Invoke(i) => {
            if let cobaltite_ir::Invoked::Object(p) = &i.target {
                place(p, out);
            }
            i.method.iter().for_each(|m| operand(m, out));
            i.arguments.iter().for_each(|a| place(&a.place, out));
            for a in i.cobol.iter().flatten() {
                place(&a.place, out);
                if let cobaltite_ir::Passing::Value(from) = &a.passing {
                    operand(from, out);
                }
            }
            if let cobaltite_ir::Returning::Item(to) = &i.returning {
                place(to, out);
            }
        }
        _ => {}
    }
}

pub(crate) fn phrase<'p>(p: &'p Phrase, out: &mut Vec<&'p Place>) {
    p.pattern.iter().for_each(|o| operand(o, out));
    region(&p.region, out);
}

fn region<'p>(r: &'p Region, out: &mut Vec<&'p Place>) {
    r.before.iter().chain(&r.after).for_each(|o| operand(o, out));
}

pub(crate) fn place<'p>(p: &'p Place, out: &mut Vec<&'p Place>) {
    out.push(p);
    p.subscripts.iter().for_each(|s| expression(&s.value, out));
    p.cut.iter().for_each(|c| expression(&c.count, out));
    p.part.iter().for_each(|p| part(p, out));
}

/// The item with the subscript ALL, and what tells how many occurrences its tables have.
fn every<'p>(e: &'p Every, out: &mut Vec<&'p Place>) {
    place(&e.place, out);
    e.tables.iter().for_each(|t| expression(&t.count, out));
}

fn part<'p>(p: &'p Part, out: &mut Vec<&'p Place>) {
    expression(&p.start, out);
    p.length.iter().for_each(|e| expression(e, out));
}

pub(crate) fn operand<'p>(o: &'p Operand, out: &mut Vec<&'p Place>) {
    match o {
        Operand::Item(p) => place(p, out),
        Operand::Function(f) => {
            for a in &f.arguments {
                match a {
                    Given::One(a) => operand(a, out),
                    Given::Every(e) => every(e, out),
                }
            }
            f.numbers.iter().for_each(|n| expression(n, out));
            f.part.iter().for_each(|p| part(p, out));
        }
        Operand::Text(_) | Operand::National(_) | Operand::Number(..) | Operand::Figurative(_) => {}
    }
}

pub(crate) fn expression<'p>(e: &'p Expression, out: &mut Vec<&'p Place>) {
    match e {
        Expression::Item(p) => place(p, out),
        Expression::Negate(e) => expression(e, out),
        Expression::Binary { left, right, .. } => {
            expression(left, out);
            expression(right, out);
        }
        Expression::Function(f) => {
            f.text.iter().for_each(|t| operand(t, out));
            for n in &f.numbers {
                match n {
                    Given::One(e) => expression(e, out),
                    Given::Every(e) => every(e, out),
                }
            }
            for t in &f.texts {
                match t {
                    Given::One(t) => operand(t, out),
                    Given::Every(e) => every(e, out),
                }
            }
        }
        Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
    }
}

pub(crate) fn condition<'p>(c: &'p Condition, out: &mut Vec<&'p Place>) {
    match c {
        Condition::Not(c) => condition(c, out),
        Condition::And(a, b) | Condition::Or(a, b) => {
            condition(a, out);
            condition(b, out);
        }
        Condition::Numbers(a, _, b) => {
            expression(a, out);
            expression(b, out);
        }
        Condition::Texts(a, _, b) | Condition::MixedTexts(a, _, b, _) => {
            operand(a, out);
            operand(b, out);
        }
        Condition::Class(p, _) | Condition::Characters(p, _) => place(p, out),
        Condition::Addresses(a, _, b) => {
            address(a, out);
            address(b, out);
        }
        Condition::MayBeBetween { low, high } => {
            for (subject, bound, _) in std::iter::once(low).chain(high) {
                operand(subject, out);
                operand(bound, out);
            }
        }
        Condition::Same(a, b) => std::iter::once(a).chain(b).for_each(|p| place(p, out)),
        // They look at no item, or are refused before their places matter.
        Condition::Always(_)
        | Condition::Switch(..)
        | Condition::Debugging
        | Condition::Failed
        | Condition::Succeeded
        | Condition::AreaKept
        | Condition::Sql(_)
        | Condition::Fail(_)
        | Condition::Like(..)
        | Condition::Omitted(_)
        | Condition::Called
        | Condition::InstanceOf { .. }
        | Condition::Observed { .. } => {}
    }
}

impl<'a> Translator<'a> {
    // -- what is needed ------------------------------------------------------

    pub fn find_fields(&mut self) {
        let p = self.program;
        // Those which programs in it use of its own are the same for it.
        let mut own_places: Vec<&Place> = Vec::new();
        for (id, l) in self.programs_below() {
            own_places.extend(places(l).into_iter().filter(|p| self.world.owner(id, p.area) == self.id));
        }
        let places = own_places;
        self.fields.records.clear();
        self.find_passing_records();
        // Where a READ can leave a rest, it is that of the field of a record: then all records of the file go through fields.
        for (file, f) in p.files.iter().enumerate().filter(|(file, _)| self.can_leave_rest(*file)).collect::<Vec<_>>() {
            let records = places.iter().filter_map(|q| Some(self.fields.chain(p, q.item?)[0])).filter(|r| p.items[*r].file == Some(file));
            if records.into_iter().any(|r| !self.fields.passing.contains(&r)) {
                self.fields.passing.retain(|r| !f.records.contains(r));
            }
        }
        let mut bases: HashMap<ItemId, Option<usize>> = HashMap::new();
        let mut used: HashSet<ItemId> = HashSet::new();
        for place in &places {
            let Some(item) = place.item else { continue };
            let chain = self.fields.chain(p, item);
            if self.fields.passing.contains(&chain[0]) {
                continue;
            }
            let offset = p.items[item].layout.map_or(0, |l| l.offset as usize);
            // The address is that of the first occurrence of the tables whose subscripts it has.
            // INITIALIZE with an item after BY moves to the others at their addresses, without
            // their subscripts (see `element_of`): those are after the start, and the first is not.
            // A subscript of which only the last digits count (`last_digits` of the lowering) is behind the start of its item.
            let cut = match (&*place.kind, &place.part, p.items[item].layout) {
                (Kind::Number(n), None, Some(l)) if matches!(n.repr, Repr::Zoned(_)) => (l.size as usize).saturating_sub(place.size),
                _ => 0,
            };
            let base = matches!(place.area, Area::Own | Area::Outer(_)).then(|| place.address - offset - cut);
            match bases.get(&chain[0]) {
                Some(&Some(b)) if base.is_some_and(|a| a > b) => {}
                _ => {
                    bases.insert(chain[0], base);
                }
            }
            if let Area::External(n) = place.area {
                self.fields.externals.insert(chain[0], n.own);
            }
            used.extend(chain);
        }
        // A record where a pointer says is there when only its address is used.
        for b in &self.ir.based {
            let is_used = places.iter().any(|q| q.item.is_none() && q.area == b.pointer.area && q.address == b.pointer.address);
            let first = b.records[0];
            if is_used && !self.is_section_parameter(first) && p.has(first) && !b.records.iter().any(|r| used.contains(r)) {
                bases.entry(first).or_insert(None);
                used.insert(first);
            }
        }
        for (item, address) in self.find_keys(&used) {
            let chain = self.fields.chain(p, item);
            bases.insert(chain[0], Some(address));
            used.extend(chain);
        }
        // The parameters of the first program are areas, which the description of the input fills.
        if self.id == 0 {
            for n in 0..self.ir.parameters.len() {
                let Some(item) = crate::sharing::parameter_of(p, self.ir, n) else { continue };
                let chain = self.fields.chain(p, item);
                if self.fields.passing.contains(&chain[0]) {
                    continue;
                }
                bases.entry(chain[0]).or_insert(None);
                used.extend(chain);
            }
        }
        // The interpreter makes each EXTERNAL record of the program when it loads it, also one which the program does
        // not use, and so finds then one which is described longer than in a program before (`Machine::external`,
        // `external_record` of cobaltite-runtime): so does Java, when it makes the object of the program.
        for d in self.ir.data.iter().filter(|d| d.groups.is_empty()) {
            let Area::External(n) = d.area else { continue };
            let is_it = |i: &ItemId| {
                let x = &p.items[*i];
                x.external && x.parent.is_none() && x.file.is_none() && x.name.as_deref().is_some_and(|m| m.to_uppercase() == d.name)
            };
            if let Some(record) = p.own_items.clone().find(is_it) {
                self.fields.externals.entry(record).or_insert(n.own);
                bases.entry(record).or_insert(None);
                used.insert(record);
            }
        }
        // What is read into the record of an EXTERNAL file is there for the other programs with it, also if this one does not name the record.
        // With SAME RECORD AREA it is there for the other files, whose cut-off last record leaves the rest of it.
        for (id, l) in self.programs_below() {
            for (o, _) in l.blocks.iter().flat_map(|b| &b.operations) {
                let Operation::Read { file, .. } = o else { continue };
                let (owner, file) = self.home_of(id, *file);
                if owner != self.id {
                    continue;
                }
                let f = &self.ir.files[file];
                if f.external.is_none() && f.shares_record && self.can_leave_rest(file) {
                    let is_with = |l: &cobaltite_ir::File| l.outer.is_none() && l.shares_record && (&l.record.area, l.record.address) == (&f.record.area, f.record.address);
                    let mut records = p.files.iter().zip(&self.ir.files).filter(|(_, l)| is_with(l)).flat_map(|(g, _)| &g.records);
                    if let Some(&record) = p.files[file].records.first().filter(|_| !records.any(|r| used.contains(r))) {
                        bases.insert(record, Some(f.record.address));
                        used.insert(record);
                    }
                    continue;
                }
                if f.external.is_none() || p.files[file].records.iter().any(|r| used.contains(r)) {
                    continue;
                }
                let (Some(&record), Area::External(n)) = (p.files[file].records.first(), self.ir.files[file].record.area) else { continue };
                self.fields.externals.insert(record, n.own);
                bases.insert(record, None);
                used.insert(record);
            }
        }
        let in_use = self.find_redefinitions(&used);
        self.find_areas(&used, &in_use, &bases);
        self.find_filled();
        self.find_loop_variables();

        self.fields.records = (0..p.items.len()).filter_map(|i| Some((i, *bases.get(&i)?))).collect();
        // The special registers of JSON and XML are fields of the outermost program (`markup.rs`).
        if self.programs_below().iter().any(|(_, l)| l.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| matches!(o, Operation::Markup(_)))) {
            crate::markup::REGISTERS.iter().for_each(|r| self.fields.top.reserve(r.1));
        }
        // The fields of the system area, which are written with the others.
        if crate::calls::gives(self.ir) {
            ["givenArea", "isGiven", "givenKind", "areaKind", "givenName", "areaName"].iter().for_each(|f| self.fields.top.reserve(f));
        }
        if self.world.tells_leaving(self.id) {
            self.fields.top.reserve("leftAt");
        }
        let mut classes = Scope::with(&[
            "Cobol", "CobolFile", "KeyedFile", "CobolSort", "CobolSwitches", "HexFloat", "Functions", "CobolSql", "CobolMarkup", "CobolDescription", "CobolDatabase", "CobolLibrary", "Unspecified", "Paragraph",
        ]);
        JAVA_LANG.iter().chain(&IMPORTED).for_each(|n| classes.reserve(n));
        self.world.classes.iter().for_each(|c| drop(classes.add(c)));
        self.find_files(&used);
        for first in self.fields.areas.firsts() {
            let i = &p.items[first];
            if i.parent.is_none() && p.has(first) {
                let several = i.file.filter(|&f| p.files[f].records.iter().filter(|r| used.contains(r)).count() > 1);
                let cobol = several.map_or(i.name.as_deref().unwrap_or("FILLER"), |f| &self.ir.files[f].name);
                let name = self.fields.top.add_item(&format!("{cobol}-AREA"));
                self.fields.areas.name(first, name);
            }
        }
        for (record, _) in self.fields.records.clone() {
            let mut top = std::mem::take(&mut self.fields.top);
            self.name_item(record, "", &mut top, &mut classes);
            self.fields.top = top;
        }
        self.name_checked_areas(&mut classes);
        self.fields.collation = self.ir.collation.as_ref().map(|_| self.fields.top.add("collation"));
        for place in places.iter().filter(|p| p.item.is_none() && p.name != "RETURN-CODE" && !matches!(p.area, Area::External(_))) {
            let key = (self.id, place.name.clone());
            let is_index = p.own_indexes.clone().any(|i| p.indexes[i].name == place.name);
            if is_index && !self.fields.indexes.contains_key(&key) {
                let name = self.fields.top.add_item(&place.name);
                self.fields.indexes.insert(key, name);
            }
        }
        // The indexes of each call which the program looks at, and the field `xIsSet` beside each (T1350).
        for u in self.ir.unset_indexes.clone() {
            let Some(cobol) = self.program.indexes.get(self.program.own_indexes.start + u.index).map(|x| x.name.clone()) else { continue };
            let Some(field) = self.fields.indexes.get(&(self.id, cobol.clone())).cloned() else { continue };
            let set = format!("{field}IsSet");
            self.fields.index_set.insert((self.id, cobol), set.clone());
            self.fields.flag_set.insert((self.id, u.flag), set);
        }
        self.name_report_storage();
        self.name_report_routines();
        let mut scopes: HashMap<ItemId, Scope> = HashMap::new();
        for i in p.own_conditions.clone() {
            let c = &p.conditions[i];
            let short = without_prefix(&c.name);
            let name = format!("is{}", class_name(short.strip_prefix("IS-").unwrap_or(short)));
            let scope = match p.items[c.item].parent {
                Some(g) => scopes.entry(g).or_insert_with(|| {
                    let mut scope = Scope::with(&AREA);
                    let accessors = p.items[g].children.iter().filter(|&&c| self.is_accessor(c));
                    let names: Vec<&String> = accessors.filter_map(|c| self.fields.names.get(c)).collect();
                    names.into_iter().for_each(|n| drop(scope.add(n)));
                    scope
                }),
                None => &mut self.fields.methods,
            };
            self.fields.condition_names.insert(i, scope.add(&name));
        }
        for i in (0..self.world.parents.len()).filter(|&i| self.world.parents[i] == Some(self.id)) {
            let name = self.fields.top.add(&camel(&self.world.all[i].1.name));
            self.fields.programs.insert(i, name);
        }
    }

    /// [MF] The classes for the areas of the records which are where a pointer says, as `run` names each of them in its
    /// message where it has no address (`Areas::checked`).
    fn name_checked_areas(&mut self, classes: &mut Scope) {
        if self.ir.rules.pointers != Pointers::MicroFocus || self.is_method() {
            return;
        }
        let ir = self.ir;
        let used = self.based_records();
        for b in &ir.based {
            for &record in b.records.iter().filter(|r| used.contains(r)) {
                if self.fields.areas.with(record).is_some() && self.fields.areas.checked(record).is_none() {
                    let cobol = self.program.items[record].name.as_deref().unwrap_or("FILLER");
                    let class = classes.add(&format!("{}Storage", class_name(without_prefix(cobol))));
                    self.fields.areas.check(record, class, b.name.clone());
                }
            }
        }
    }

    fn name_item(&mut self, item: ItemId, prefix: &str, scope: &mut Scope, classes: &mut Scope) {
        let i = &self.program.items[item];
        let cobol = i.name.as_deref().unwrap_or("FILLER");
        let short = cobol.strip_prefix(prefix).unwrap_or(cobol);
        if i.parent.is_some() && self.fields.areas.at(item).is_some() {
            self.fields.areas.name(item, scope.add_item(&format!("{short}-AREA")));
        }
        let name = if self.is_accessor(item) {
            let has_text = i.usage == Usage::ObjectReference || self.fields.areas.tested.contains(&item);
            if i.parent.is_none() { self.fields.methods.add_method(short, has_text) } else { scope.add_method(short, has_text) }
        } else {
            scope.add_item(short)
        };
        self.fields.names.insert(item, name);
        if i.is_group() {
            let name = classes.add(&class_name(without_prefix(cobol)));
            self.fields.classes.insert(item, name);
            let mut inner = if self.is_viewed(item) { Scope::with(&AREA) } else { Scope::default() };
            let names: Vec<&str> = i.children.iter().filter_map(|&c| self.program.items[c].name.as_deref()).collect();
            let prefix = common_prefix(&names);
            for c in self.items_in(item) {
                self.name_item(c, prefix, &mut inner, classes);
            }
        }
    }

    /// Of several descriptions of the same storage those which are used, by
    /// the first one. The others are hidden.
    fn find_redefinitions(&mut self, used: &HashSet<ItemId>) -> HashMap<ItemId, Vec<ItemId>> {
        let p = self.program;
        let mut all: HashMap<ItemId, Vec<ItemId>> = HashMap::new();
        for i in p.own_items.clone() {
            let item = &p.items[i];
            if item.redefines.is_some() && item.level != 66 {
                let first = first_of(p, i);
                // [RM] It then begins at the FILLER byte before that (Language Reference 12, p. 139), and an area here begins
                // where its first description does.
                let at = |i: ItemId| p.items[i].layout.map(|l| l.offset);
                if at(i).zip(at(first)).is_some_and(|(own, there)| own < there) {
                    let name = item.name.as_deref().unwrap_or("FILLER");
                    let text = format!("not supported in Java: {name}, which redefines an item with SYNCHRONIZED RIGHT and the FILLER byte before it");
                    self.fail(crate::Error { position: position(&item.node), text });
                }
                all.entry(first).or_insert_with(|| vec![first]).push(i);
            }
        }
        let mut out = HashMap::new();
        for (first, others) in all {
            let in_use: Vec<ItemId> = others.iter().copied().filter(|i| used.contains(i)).collect();
            let is_shown = |i: &ItemId| if in_use.is_empty() { *i == first } else { in_use.contains(i) };
            self.fields.hidden.extend(others.iter().filter(|i| !is_shown(i)));
            out.insert(first, in_use);
        }
        out
    }

    /// The variables of PERFORM VARYING which are used only in the loops.
    fn find_loop_variables(&mut self) {
        let p = self.program;
        let mut loops: HashMap<Definition, Vec<Rc<Tree>>> = HashMap::new();
        let mut excluded: HashSet<Definition> = HashSet::new();
        // The variables which one PERFORM has, if there are several.
        let mut together: Vec<Vec<Definition>> = Vec::new();
        for perform in p.named(&["performStatement"]) {
            let Some(phrase) = perform.child_named("varying") else { continue };
            let is_plain = perform.has_child("nestedStatements") && !phrase.has_child("testPosition");
            let afters = phrase.children_named("after");
            let mut variables = Vec::new();
            let mut has_element = false;
            for (level, v) in std::iter::once(&phrase).chain(&afters).enumerate() {
                let Some(target) = v.child_named("identifier") else { continue };
                // An element of a table is none, and neither is its subscript, which the loop does not set.
                if target.tokens().iter().any(|t| t.text() == "(") {
                    has_element = true;
                    continue;
                }
                let variable = self.defined_in(&target);
                let from = v.child_named("from").map(|f| self.defined_in(&f)).unwrap_or_default();
                for d in variable {
                    variables.push(d);
                    // An outer loop cannot see what an inner one declares.
                    let is_seen_outside = p.references.iter().any(|(name, of)| {
                        *of == d
                            && is_inside(name, &phrase)
                            && afters.iter().position(|a| is_inside(name, a)).map_or(0, |i| i + 1) < level
                    });
                    if is_seen_outside {
                        excluded.insert(d);
                    }
                    let all = loops.entry(d).or_default();
                    let is_nested = all.iter().any(|l| is_inside(&perform, l));
                    if !is_plain || is_nested || from.contains(&d) {
                        excluded.insert(d);
                    }
                    all.push(perform.clone());
                }
            }
            if has_element {
                // One `for` either declares all of its variables or sets fields.
                excluded.extend(variables.iter().copied());
            }
            if !afters.is_empty() {
                together.push(variables);
            }
        }
        excluded.extend(&p.used_inside);
        let used_inside = p.used_inside.iter().filter_map(|d| match d {
            Definition::Condition(c) => Some(Definition::Item(p.conditions[*c].item)),
            _ => None,
        });
        excluded.extend(used_inside);
        for (name, d) in &p.references {
            match (*d, loops.get(d)) {
                (Definition::Condition(c), _) => {
                    excluded.insert(Definition::Item(p.conditions[c].item));
                }
                (_, Some(all)) if !all.iter().any(|l| is_inside(name, l)) => {
                    excluded.insert(*d);
                }
                _ => {}
            }
        }
        // In COBOL a loop which is performed by another one changes its item.
        for (d, all) in &loops {
            let units: Vec<Option<usize>> = all
                .iter()
                .map(|l| self.units.iter().position(|u| u.sentences.iter().any(|s| is_inside(l, s))))
                .collect();
            for (l, unit) in all.iter().zip(&units) {
                let reached = self.reached_from(l, unit.unwrap_or(0));
                if units.iter().flatten().any(|u| reached.contains(u)) {
                    excluded.insert(*d);
                }
            }
        }
        excluded.extend(p.implicit.iter().map(|&i| Definition::Item(i)));
        // A lambda of Java cannot read a variable which the head of a `for` changes.
        excluded.extend(self.read_by_looks());
        let is_alone = |d: &Definition| match d {
            Definition::Item(i) => {
                let shares = p.items.iter().any(|x| x.redefines == Some(*i))
                    || p.items[*i].redefines.is_some()
                    || self.fields.areas.is_member(*i);
                // Others can set those of files and parameters.
                let is_own = p.items[*i].file.is_none() && !p.is_given(*i);
                is_own && p.has(*i) && p.items[*i].parent.is_none() && !p.items[*i].is_group() && !shares
            }
            Definition::Index(i) => p.own_indexes.contains(i),
            _ => false,
        };
        let mut locals: HashSet<Definition> =
            loops.into_keys().filter(|d| !excluded.contains(d) && is_alone(d)).collect();
        // One `for` either declares all of its variables or sets fields.
        while let Some(mixed) = together
            .iter()
            .find(|all| all.iter().any(|d| locals.contains(d)) && !all.iter().all(|d| locals.contains(d)))
        {
            locals.retain(|d| !mixed.contains(d));
        }
        self.fields.locals = locals;
    }

    // -- fields and classes --------------------------------------------------

    /// The fields of the program, with what belongs to them, and the classes
    /// for groups.
    pub fn declarations(&mut self) -> (Vec<String>, Vec<String>) {
        self.spread_texts();
        let (mut fields, mut classes) = (Vec::new(), Vec::new());
        self.class_declarations(&mut fields);
        if self.has_program_object() {
            let class = &self.class;
            fields.push("    /** What others call. It keeps its data from one call to the next. */".into());
            fields.push(format!("    static {class} program = new {class}();"));
            // Once it is made: CANCEL before that does nothing (Cobol.isLoaded).
            fields.push(format!("    static {{\n        Cobol.loaded({});\n    }}", crate::encoded::quoted_text(class)));
            if self.world.is_called_statically(self.id) {
                // As long as the program is there: see Cobol.calledAs.
                fields.push("    /** How it was called, if at all: true if dynamically. */".into());
                fields.push("    static Boolean calledDynamically;".into());
            }
            fields.push(String::new());
        }
        let (mut local, mut local_names) = (Vec::new(), Vec::new());
        for (item, _) in self.fields.records.clone() {
            let from = fields.len();
            // [MF] See `objects.rs`.
            let is_shared = self.is_shared_by_invocations(item);
            let is_declared = !self.fields.hidden.contains(&item) && !self.fields.locals.contains(&Definition::Item(item)) && !self.inherited.contains(&item);
            if is_declared {
                // Who calls the program sets its parameters, also in an area which is declared with another record of it (CALLS-947, CALLS-1043).
                let is_given = self.is_given(item) || self.fields.areas.with(item).is_some_and(|a| a.members.iter().any(|&m| self.is_given(m)));
                let access = match () {
                    _ if is_shared => "private static ",
                    _ if is_given || self.has_inherited_data() => "",
                    _ => "private ",
                };
                self.declare(item, "    ", access, &mut fields, &mut classes);
            }
            let starts = std::mem::take(&mut self.fields.starts);
            if !starts.is_empty() {
                fields.push(if is_shared { "    static {" } else { "    {" }.into());
                fields.extend(starts.into_iter().map(|s| format!("        {s}")));
                fields.push("    }".into());
            }
            if self.fields.start_local_storage.is_some() && self.is_per_call(item) {
                let (declared, starts, names) = set_later(fields.split_off(from));
                fields.extend(declared);
                local.extend(starts);
                local_names.extend(names);
            }
        }
        for i in self.program.own_indexes.clone() {
            let cobol_name = self.program.indexes[i].name.clone();
            if let Some(name) = self.fields.indexes.get(&(self.id, cobol_name.clone())).cloned() {
                if !self.fields.locals.contains(&Definition::Index(i)) {
                    // With spaces, the four bytes, or two with OLDINDEX of Micro Focus, are 0x20 in any order.
                    // [MF] With INIT-BY-TYPE those of the tables of the WORKING-STORAGE SECTION are 1 (GUID-FC6FFD2F).
                    let is_working = self.program.items[self.record_of(self.program.indexes[i].item)].section == Section::WorkingStorage;
                    let first = match self.ir.rules.first_value {
                        _ if self.program.init_by_type && is_working => " = 1".to_string(),
                        FirstValue::Initialized => " = 1".to_string(),
                        FirstValue::Spaces if self.program.index_bytes == Some(2) => " = 0x2020".to_string(),
                        FirstValue::Spaces => " = 0x20202020".to_string(),
                        FirstValue::Byte(b) if self.program.index_bytes == Some(2) => format!(" = 0x{b:02x}{b:02x}"),
                        FirstValue::Byte(b) => format!(" = 0x{b:02x}{b:02x}{b:02x}{b:02x}"),
                        FirstValue::LowValues => String::new(),
                    };
                    let per_call = self.program.index_is_of_each_call(i, self.ir.is_recursive);
                    if per_call && self.fields.start_local_storage.is_some() {
                        // An index of each call is set anew by `startLocalStorage` and kept by `saveFrame`.
                        fields.push(format!("    private int {name};"));
                        let value = if first.is_empty() { " = 0".to_string() } else { first };
                        local.push(format!("        {name}{value};"));
                        local_names.push(name.clone());
                    } else {
                        fields.push(format!("    private int {name}{first};"));
                    }
                }
                // The byte which says that the index was SET is a field of its own also where the loop declares the index itself:
                // it is false at the start of each call and kept with the call (T1350).
                if let Some(set) = self.fields.index_set.get(&(self.id, cobol_name.clone())).cloned() {
                    fields.push(format!("    private boolean {set};"));
                    local.push(format!("        {set} = false;"));
                    local_names.push(set.clone());
                }
            }
        }
        if let Err(e) = self.report_declarations(&mut fields) {
            self.fail(e);
        }
        if let Some(name) = &self.any_end {
            fields.push(format!("    /** The PERFORMs which have not come back. The end of the range of any of them does, and ends those after it. */\n    private final Cobol.AnyEnd {name} = new Cobol.AnyEnd();"));
        }
        for (kind, name) in &self.counters {
            fields.push(format!("    /** Counts for a loop which can come to itself again. */\n    private {kind} {name};"));
        }
        fields.extend(self.sql_statements.iter().cloned());
        if let (Some(name), Some(order)) = (&self.fields.collation, &self.ir.collation) {
            fields.push("    /** PROGRAM COLLATING SEQUENCE: the order in which texts are compared. */".into());
            fields.push(format!("    private static final Cobol.Order {name} = {};", self.order_of(order)));
        }
        if let Some(name) = &self.arguments_given {
            fields.push("    /** How many arguments the CALL had: a parameter without one cannot be used. */".into());
            fields.push(format!("    int {name} = Integer.MAX_VALUE;"));
        }
        for (&n, name) in &self.behind {
            fields.push(format!("    /** The record from {} on, which the CALL passed a part of; null if READ can leave nothing undefined there. */", self.ir.parameters[n]));
            fields.push(format!("    Cobol.Area {name};"));
        }
        if self.uses_return_code && self.ir.own_return_code {
            // In 8 bytes with RTNCODE-SIZE"8" (HRCDRHCDIR5S), as `field_type` has it.
            let java = if self.ir.return_code.size == 8 { "long" } else { "int" };
            let access = if self.is_called() { "" } else { "private " };
            fields.push(format!("    {access}{java} returnCode;"));
            // The marks of its bytes: what a routine for byte-stream files did not tell (UCA051, UCA053), and what a move of
            // characters carries to RETURN-CODE (a group move, or one from a record which READ left undefined).
            fields.push("    /** The marks of the bytes of RETURN-CODE. */".into());
            fields.push(format!("    {access}final Cobol.Area {} = new Cobol.Area({});", crate::library::CODE_MARKS, self.ir.return_code.size));
        }
        if self.program.parent.is_none() {
            fields.extend(self.markup_registers.iter().map(|name| format!("    private int {name};")));
        }
        if crate::calls::gives(self.ir) {
            let code = if self.uses_return_code { crate::calls::return_code_in_area(self.ir, "returnCode") } else { "0".into() };
            fields.push("    /** The system area of Micro Focus, if GIVING of GOBACK or EXIT PROGRAM put a number there. */".into());
            fields.push("    private long givenArea;\n    private boolean isGiven;".into());
            fields.push("    /** The type and usage of what GIVING put there, and of what systemArea() gave. */\n    private String givenKind;\n    String areaKind;".into());
            fields.push("    /** The name of what GIVING put there, and of what systemArea() gave, for messages. */\n    private String givenName;\n    String areaName;".into());
            let return_code = crate::encoded::quoted_text(&self.ir.return_code.name);
            let comp_5 = cobaltite_ir::system_area(self.ir).map(|a| crate::calls::area_kind(&Kind::Number(a.1), self.ir.rules.is_little_endian)).unwrap_or_default();
            let passes = match self.ir.follows_statuses && self.uses_return_code {
                true => {
                    fields.push(format!("    /** The same as {} for what systemArea() gave. */\n    final Cobol.Area {} = new Cobol.Area(1);", crate::library::CODE_MARKS, crate::library::AREA_MARKS));
                    format!("        Cobol.passes(isGiven ? null : {}, {});\n", crate::library::CODE_MARKS, crate::library::AREA_MARKS)
                }
                false => String::new(),
            };
            fields.push(format!("    /** What the program gave back, else its RETURN-CODE, once. */\n    long systemArea() {{\n{passes}        long area = isGiven ? givenArea : {code};\n        areaKind = isGiven ? givenKind : \"{comp_5}\";\n        areaName = isGiven ? givenName : {return_code};\n        isGiven = false;\n        return area;\n    }}"));
        }
        if self.world.tells_leaving(self.id) {
            fields.push("    /** Where the program was left, for a message about what it gave back. */\n    String leftAt;".into());
        }
        self.declare_files(&mut fields);
        let inner = (0..self.world.all.len()).filter(|&i| self.world.parents[i] == Some(self.id));
        let closing: Vec<usize> = inner.clone().filter(|&i| self.files_of(i)).collect();
        // [MF] Not of a class: see `objects.rs`.
        let is_program = |i: usize| matches!(self.world.all[i].1.unit, cobaltite_ir::Unit::Program);
        for (i, class) in self.world.classes.iter().enumerate().filter(|(i, _)| self.world.parents[*i] == Some(self.id) && is_program(*i)) {
            let field = &self.fields.programs[&i];
            fields.push(format!("    private {class} {field} = new {class}();"));
            // [MF] See `starts_anew_after_entering`. Its parameter tells it from the methods for names of the program.
            if self.world.calls_back && self.world.all[i].1.is_initial {
                fields.push(format!("\n    private void startAnew({class} before) {{\n        {field} = new {class}();\n    }}\n"));
            }
        }
        if let Some(name) = &self.fields.start_local_storage {
            fields.push("\n    /** These data are new for each call. */".into());
            fields.push(format!("    private void {name}() {{"));
            fields.extend(local);
            fields.push("    }".into());
        }
        self.forgetting(&mut fields);
        self.frame_methods(&local_names, &mut fields);
        if self.closes_files {
            fields.push("\n    /** For CANCEL: the files which are still open. */".into());
            fields.push("    void closeFiles() {".into());
            // EXTERNAL ones only by some rules.
            let is_closed = |f: &&cobaltite_ir::File| f.outer.is_none() && !f.is_for_sort && (f.external.is_none() || self.ir.rules.cancel_closes_externals);
            for (id, (name, f)) in self.fields.files.iter().zip(&self.ir.files).enumerate().filter(|(_, (_, f))| is_closed(f)) {
                self.close_left(id, name, f, &mut fields);
            }
            fields.extend(closing.iter().map(|i| format!("        {}.closeFiles();", self.fields.programs[i])));
            fields.push("    }".into());
        }
        self.copy_method(&mut fields);
        self.own_files_of_object(&mut fields);
        fields.append(&mut self.fields.areas.methods);
        for (item, _) in self.fields.records.clone() {
            self.condition_methods(item, "    ", "private ", &mut fields);
        }
        fields.push(String::new());
        (fields, classes)
    }

    /// This program and those in it, by their numbers.
    pub fn programs_below(&self) -> Vec<(usize, &'a cobaltite_ir::Program)> {
        let world = self.world;
        (0..world.all.len()).filter(|&i| world.is_in(i, self.id)).map(|i| (i, world.all[i].1)).collect()
    }

    /// What this program needs of those around it, after its statements were
    /// written.
    pub fn needs(&self) -> Needs {
        let is_other = |i: &&ItemId| !self.program.has(**i);
        let others = |all: &HashSet<ItemId>| all.iter().filter(is_other).copied().collect();
        Needs {
            read_as_text: others(&self.fields.read_as_text),
            set_as_text: others(&self.fields.set_as_text),
            initialized: others(&self.fields.initialized),
            views_initialized: others(&self.fields.areas.initialized),
            counted: others(&self.fields.counted),
            views_counted: others(&self.fields.areas.counted),
            conditions: self.conditions.iter().filter(|(c, _)| !self.program.own_conditions.contains(c)).map(|(c, k)| (*c, k.clone())).collect(),
            return_code: self.uses_return_code && !self.ir.own_return_code,
            markup_registers: self.markup_registers.clone(),
        }
    }

    pub fn add_needs(&mut self, n: Needs) {
        self.fields.read_as_text.extend(n.read_as_text);
        self.fields.set_as_text.extend(n.set_as_text);
        self.fields.initialized.extend(n.initialized);
        self.fields.areas.initialized.extend(n.views_initialized);
        self.fields.counted.extend(n.counted);
        self.fields.areas.counted.extend(n.views_counted);
        self.conditions.extend(n.conditions);
        self.uses_return_code |= n.return_code;
        self.markup_registers.extend(n.markup_registers);
    }

    /// Whether there are data which are new for each call.
    pub fn has_local_storage(&self) -> bool {
        (self.is_called() || self.ir.is_recursive)
            && (self.fields.records.iter().any(|r| self.is_per_call(r.0) && !self.fields.hidden.contains(&r.0))
                || self.program.own_indexes.clone().any(|i| self.program.index_is_of_each_call(i, self.ir.is_recursive)))
    }

    /// Whether each call has a record of its own, as at first: LOCAL-STORAGE, and in a recursive
    /// program those of DECLARE and of parameterized sections, as in the interpreter.
    fn is_per_call(&self, record: ItemId) -> bool {
        self.program.items[record].section == Section::LocalStorage
            || self.ir.is_recursive && self.program.locals.iter().any(|l| l.item == record)
    }

    /// Groups in groups need the same methods as these.
    fn spread_texts(&mut self) {
        let p = self.program;
        let below = |all: &HashSet<ItemId>| -> HashSet<ItemId> {
            let mut stack: Vec<ItemId> = all.iter().copied().collect();
            let mut out = HashSet::new();
            while let Some(i) = stack.pop() {
                if p.items[i].is_group() && out.insert(i) {
                    stack.extend(&p.items[i].children);
                }
            }
            out
        };
        self.fields.read_as_text = below(&self.fields.read_as_text);
        self.fields.set_as_text = below(&self.fields.set_as_text);
        // Down to the table, which has groups that are cleared as a whole.
        let mut stack: Vec<ItemId> = self.fields.counted.iter().copied().collect();
        while let Some(i) = stack.pop() {
            let (counted, whole): (Vec<ItemId>, Vec<ItemId>) =
                p.items[i].children.iter().partition(|&&c| self.table_in(c).is_some_and(|t| t != c));
            self.fields.counted.extend(&counted);
            stack.extend(counted);
            self.fields.initialized.extend(whole);
        }
        self.fields.initialized = below(&self.fields.initialized);
    }

    /// The table with an OCCURS DEPENDING ON at the end of an item, or which it
    /// is.
    pub fn table_in(&self, item: ItemId) -> Option<ItemId> {
        let i = &self.program.items[item];
        if i.occurs.is_some() {
            return i.occurs.filter(|o| o.variable).map(|_| item);
        }
        i.children.iter().find_map(|&c| self.table_in(c))
    }

    fn declare(&mut self, item: ItemId, indent: &str, access: &str, out: &mut Vec<String>, classes: &mut Vec<String>) {
        if self.fields.areas.is_member(item) {
            return self.declare_member(item, indent, access, out, classes);
        }
        let i = &self.program.items[item];
        let is_needed = i.parent.is_none_or(|g| {
            self.fields.read_as_text.contains(&g) || self.fields.set_as_text.contains(&g)
        });
        if i.name.is_none() && !i.is_group() && !is_needed {
            return;
        }
        let is_set_later = self.fields.start_local_storage.is_some() && i.section == Section::LocalStorage && i.parent.is_none();
        let name = self.fields.names[&item].clone();
        let mut about = self.comments.before(&i.node);
        let beside = self.comments.beside(i.name_node.as_ref().unwrap_or(&i.node));
        let mut lines = Vec::new();
        if i.is_group() {
            let class = self.fields.classes[&item].clone();
            lines.push(match i.occurs.and_then(|o| o.max) {
                None => format!("{access}final {class} {name} = new {class}();"),
                Some(n) => {
                    format!("{access}final {class}[] {name} = Cobol.table(new {class}[{n}], {class}::new);")
                }
            });
            self.class_of(item, classes);
        } else {
            match self.elementary(item, &name) {
                Ok(Some(all)) => lines.extend(all.into_iter().enumerate().map(|(n, l)| {
                    if n == 0 { format!("{access}{l}") } else { l }
                })),
                Ok(None) => return,
                Err(e) => return self.fail(e),
            }
        }
        about.extend(number_of_item(self.program, item).and_then(|n| crate::numbers::scale_note(&n)));
        match beside {
            Some(b) if about.is_empty() && lines.len() == 1 && !is_set_later => lines[0].push_str(&format!(" // {b}")),
            other => about.extend(other),
        }
        comments::javadoc(&about, indent, out);
        out.extend(lines.into_iter().map(|l| format!("{indent}{l}")));
    }

    /// `None` if Java has nothing for it, and it is not used.
    fn elementary(&mut self, item: ItemId, name: &str) -> Result<Option<Vec<String>>> {
        let i = &self.program.items[item];
        let number = self.format(item);
        let java = match number.and_then(|n| n.java(size_of(i))) {
            _ if i.usage.is_pointer() || i.usage == Usage::ObjectReference => "long",
            Some(java) => java,
            None if is_text(i) => "String",
            None => {
                self.leave_out(item, name);
                return Ok(None);
            }
        };
        let all = match i.usage.is_pointer() {
            true => self.first_pointers(item),
            // [MF] None at first.
            false if i.usage == Usage::ObjectReference => vec!["0".to_string(); i.occurs.and_then(|o| o.max).unwrap_or(1) as usize],
            false => self.initial_values(item, number)?,
        };
        let Some(count) = i.occurs.and_then(|o| o.max) else {
            let value = if all[0] == "0" { String::new() } else { format!(" = {}", all[0]) };
            return Ok(Some(vec![format!("{java} {name}{value};")]));
        };
        if all.iter().any(|v| *v != all[0]) {
            let mut lines = vec![format!("final {java}[] {name} = {{")];
            let mut line = String::from("   ");
            for v in &all {
                if line.len() + v.len() > 96 {
                    lines.push(std::mem::replace(&mut line, "   ".into()));
                }
                line.push_str(&format!(" {v},"));
            }
            lines.push(line);
            lines.push("};".into());
            return Ok(Some(lines));
        }
        let mut lines = vec![format!("final {java}[] {name} = new {java}[{count}];")];
        if all[0] != "0" {
            lines.push(format!("{{ Arrays.fill({name}, {}); }}", all[0]));
        }
        Ok(Some(lines))
    }

    pub fn leave_out(&mut self, item: ItemId, name: &str) {
        self.position = position(&self.program.items[item].node);
        self.note(format!("{name} is left out: there is nothing for its type, and nothing uses it"));
    }

    /// Where an item is in each of the tables around it, with the path to it.
    /// `base` is the place of its record, if that is in memory.
    pub fn places_of(&self, item: ItemId, base: Option<usize>) -> Vec<(Option<usize>, String)> {
        let p = self.program;
        let chain = self.fields.chain(p, item);
        let offset = p.items[item].layout.map_or(0, |l| l.offset as usize);
        let mut outer = vec![(base.map(|b| b + offset), String::new())];
        for &g in &chain[..chain.len() - 1] {
            let name = &self.fields.names[&g];
            let Some(l) = p.items[g].layout.filter(|_| p.items[g].occurs.is_some()) else {
                outer.iter_mut().for_each(|o| o.1.push_str(&format!("{name}.")));
                continue;
            };
            let all = |(a, path): &(Option<usize>, String)| {
                let one = |n: usize| (a.map(|a| a + n * l.size as usize), format!("{path}{name}[{n}]."));
                (0..l.occurrences as usize).map(one).collect::<Vec<_>>()
            };
            outer = outer.iter().flat_map(all).collect();
        }
        outer
    }

    /// Those of all occurrences, as they are in memory when the program
    /// starts.
    fn initial_values(&mut self, item: ItemId, number: Option<Format>) -> Result<Vec<String>> {
        let p = self.program;
        let i = &p.items[item];
        let chain = self.fields.chain(p, item);
        let (Some(layout), Some(base)) = (i.layout, self.fields.records.iter().find(|r| r.0 == chain[0])) else {
            return error(&i.node, "the place of this item is not known");
        };
        let size = layout.size as usize;
        let none = number.and_then(|n| n.zero(size)).unwrap_or("\"\"".into());
        let Some(base) = base.1 else {
            return Ok(vec![none; layout.occurrences as usize]);
        };
        let outer = self.places_of(item, Some(base));
        let name = &self.fields.names[&item];
        let values = |start: usize| -> Result<Vec<String>> {
            (0..layout.occurrences as usize)
                .map(|n| {
                    let bytes = &self.ir.memory[start + n * size..][..size];
                    // A number whose bytes are not one is in an area if it can be used before it
                    // is set (`assigned.rs`). Else what it has at first is never seen, unless
                    // it is only used by its value: then it has what they are read as.
                    let is_by_value = self.fields.areas.by_value.contains(&item);
                    let is_never_seen = !crate::assigned::has_value_everywhere(i) && !is_by_value && number.is_some_and(|n| !crate::assigned::is_number(n, bytes));
                    match number {
                        _ if is_never_seen => Ok(none.clone()),
                        Some(n) => match n.constant(bytes) {
                            Some(value) => Ok(value),
                            None => error(&i.node, "its VALUE is not a valid number"),
                        },
                        None => {
                            let end = bytes.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
                            Ok(quoted(&bytes[..end]))
                        }
                    }
                })
                .collect()
        };
        let all = outer.iter().filter_map(|o| o.0).map(values).collect::<Result<Vec<_>>>()?;
        if all.iter().all(|v| *v == all[0]) {
            return Ok(all.into_iter().next().expect("one at least"));
        }
        let mut starts = Vec::new();
        for ((_, path), values) in outer.iter().zip(&all) {
            for (n, value) in values.iter().enumerate().filter(|(_, v)| **v != none) {
                let index = if i.occurs.is_some() { format!("[{n}]") } else { String::new() };
                starts.push(format!("{path}{name}{index} = {value};"));
            }
        }
        self.fields.starts.extend(starts);
        Ok(vec![none; all[0].len()])
    }

    fn class_of(&mut self, group: ItemId, classes: &mut Vec<String>) {
        let inner = "        ";
        let (mut fields, mut below) = (Vec::new(), Vec::new());
        let outer = std::mem::take(&mut self.fields.areas.methods);
        for &c in &self.program.items[group].children {
            if !self.fields.hidden.contains(&c) {
                self.declare(c, inner, "", &mut fields, &mut below);
            }
        }
        fields.extend(std::mem::replace(&mut self.fields.areas.methods, outer));
        for &c in &self.program.items[group].children {
            self.condition_methods(c, inner, "", &mut fields);
        }
        for (is_needed, method) in [
            (self.fields.read_as_text.contains(&group), Self::text_method as fn(&mut Self, ItemId) -> Result<Vec<String>>),
            (self.fields.set_as_text.contains(&group), Self::set_method),
            (self.fields.initialized.contains(&group), |t, g| t.initialize_method(g, false)),
            (self.fields.counted.contains(&group), |t, g| t.initialize_method(g, true)),
        ] {
            if is_needed {
                fields.push(String::new());
                match method(self, group) {
                    Ok(lines) => fields.extend(lines.into_iter().map(|l| format!("{inner}{l}"))),
                    Err(e) => self.fail(e),
                }
            }
        }
        classes.push(String::new());
        let access = if self.is_given(group) { "" } else { "private " };
        classes.push(format!("    {access}static class {} {{", self.fields.classes[&group]));
        classes.extend(fields);
        classes.push("    }".into());
        classes.extend(below);
    }

    /// Whether it is one, or a part of one.
    pub fn is_parameter(&self, item: ItemId) -> bool {
        self.program.items[self.fields.chain(self.program, item)[0]].section == Section::Linkage
    }

    /// Whether the callers of the program set it, or what it is a part of.
    pub fn is_given(&self, item: ItemId) -> bool {
        self.program.is_given(self.fields.chain(self.program, item)[0])
    }

    /// For the level 88 conditions of an item which are used.
    pub fn condition_methods(&mut self, item: ItemId, indent: &str, access: &str, out: &mut Vec<String>) {
        for (id, c) in self.program.conditions.iter().enumerate().filter(|(_, c)| c.item == item) {
            let Some(condition) = self.conditions.get(&id).cloned() else { continue };
            self.relative = true;
            let test = self.test(&condition, false);
            self.relative = false;
            let test = match test {
                Ok(t) => t,
                Err(e) => return self.fail(e),
            };
            let mut about = self.comments.before(&c.node);
            about.extend(self.comments.beside(&c.node));
            out.push(String::new());
            comments::javadoc(&about, indent, out);
            out.push(format!("{indent}{access}boolean {}() {{", self.fields.condition_names[&id]));
            out.push(format!("{indent}    return {};", test.code));
            out.push(format!("{indent}}}"));
        }
    }

    /// For INITIALIZE, also of as many occurrences of the last table as are
    /// used.
    fn initialize_method(&mut self, group: ItemId, counted: bool) -> Result<Vec<String>> {
        let mut lines = initialize_head(counted);
        for &c in &self.program.items[group].children {
            let i = &self.program.items[c];
            // [MF] The CONSTANT of its type keeps its value (HRLHLHPDF90B).
            if i.keeps_constant {
                continue;
            }
            let table = self.table_in(c).filter(|_| counted);
            if let Some(id) = self.fields.areas.at(c) {
                if table.is_some() {
                    return error(&i.node, "not supported in Java: INITIALIZE of a group with this item");
                }
                let area = format!("{}.", self.fields.areas.area(id).name);
                lines.extend(self.clearing(c, &area)?.into_iter().map(|l| format!("    {l}")));
                continue;
            }
            if self.fields.hidden.contains(&c) || i.redefines.is_some() || (i.name.is_none() && !i.is_group()) {
                continue;
            }
            let name = self.fields.names[&c].clone();
            if i.is_group() {
                lines.push(match i.occurs {
                    None if table.is_some() => format!("    {name}.initialize(count);"),
                    None => format!("    {name}.initialize();"),
                    Some(_) if table.is_some() => {
                        format!("    Arrays.stream({name}, 0, count).forEach({}::initialize);", self.fields.classes[&c])
                    }
                    Some(_) => format!("    Arrays.stream({name}).forEach({}::initialize);", self.fields.classes[&c]),
                });
                continue;
            }
            // [MF] Object references are as pointers.
            let is_pointer = i.usage.is_pointer() || i.usage == Usage::ObjectReference;
            if is_pointer && !self.initializes_pointers() {
                continue;
            }
            let value = match i.usage {
                _ if is_pointer => "0".to_string(),
                _ => match self.initialized(c) {
                    Some(value) => value,
                    None => return error(&i.node, "not supported in Java: INITIALIZE of a group with this item"),
                },
            };
            lines.push(match i.occurs {
                None => format!("    {name} = {value};"),
                Some(_) if table.is_some() => format!("    Arrays.fill({name}, 0, count, {value});"),
                Some(_) => format!("    Arrays.fill({name}, {value});"),
            });
        }
        lines.push("}".into());
        Ok(lines)
    }

    /// What INITIALIZE gives an item.
    pub fn initialized(&self, item: ItemId) -> Option<String> {
        let i = &self.program.items[item];
        if i.usage == Usage::ObjectReference {
            return Some("0L".into());
        }
        if let Some(n) = self.format(item) {
            // Not an index.
            let is_number = i.picture.is_some() || matches!(n, Format::Floating(_));
            return n.zero(size_of(i)).filter(|_| is_number);
        }
        let picture = i.picture.as_ref()?;
        // An edited zero, or spaces with slashes in them.
        let is_plain = matches!(picture.category, Category::Alphabetic | Category::Alphanumeric) && is_text(i);
        if is_plain {
            return Some("\"\"".into());
        }
        self.edited_initial(item).map(|bytes| quoted(&bytes))
    }

    /// The bytes which INITIALIZE puts into an edited item: an edited zero, or
    /// spaces with the characters which its picture inserts, as in the IR.
    pub fn edited_initial(&self, item: ItemId) -> Option<Vec<u8>> {
        let i = &self.program.items[item];
        let picture = i.picture.as_ref()?;
        let numeric = || cobaltite_ir::editing_of(&self.program.pictures, picture, i.blank_when_zero).ok();
        let (editing, source) = match picture.category {
            Category::NumericEdited => (numeric()?, Figurative::Zero),
            Category::Numeric if i.blank_when_zero => (numeric()?, Figurative::Zero),
            Category::AlphanumericEdited => (Editing::text(&picture.text).ok()?, Figurative::Space),
            _ => return None,
        };
        let mut bytes = vec![0; size_of(i)];
        move_to(&Kind::Edited(editing), &mut bytes, Source::Figurative(&source)).ok()?;
        Some(bytes)
    }
}

/// The start of a method for INITIALIZE.
pub(crate) fn initialize_head(counted: bool) -> Vec<String> {
    let (more, parameter) = if counted { (" Of the table at the end only so many.", "int count") } else { ("", "") };
    vec![format!("/** Sets numbers to zero, and text to spaces.{more} */"), format!("void initialize({parameter}) {{")]
}

/// From fields with their values: the fields without them, and the statements
/// which set them.
fn set_later(lines: Vec<String>) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (mut fields, mut statements, mut names) = (Vec::new(), Vec::new(), Vec::new());
    let mut lines = lines.into_iter().flat_map(|l| l.lines().map(str::to_string).collect::<Vec<_>>());
    while let Some(line) = lines.next() {
        let text = line.trim();
        if text == "{" {
            statements.extend(lines.by_ref().take_while(|l| l != "    }"));
        } else if let Some(statement) = text.strip_prefix("{ ").and_then(|t| t.strip_suffix(" }")) {
            statements.push(format!("        {statement}"));
        } else if text.starts_with("private ") {
            let declared = line.replacen(" final ", " ", 1);
            let (start, value) = match declared.split_once(" = ") {
                Some((start, value)) => (start.to_string(), value.to_string()),
                None => {
                    let (start, rest) = declared.split_once(';').expect("the end of a declaration");
                    (start.to_string(), format!("0;{rest}"))
                }
            };
            let (kind, name) = start.trim()["private ".len()..].rsplit_once(' ').expect("a type and a name");
            if value == "{" {
                statements.push(format!("        {name} = new {kind} {{"));
                for l in lines.by_ref() {
                    statements.push(format!("    {l}"));
                    if l == "    };" {
                        break;
                    }
                }
            } else {
                statements.push(format!("        {name} = {value}"));
            }
            names.push(name.to_string());
            fields.push(format!("{start};"));
        } else {
            fields.push(line);
        }
    }
    (fields, statements, names)
}

pub(crate) fn is_inside(node: &Rc<Tree>, other: &Rc<Tree>) -> bool {
    std::iter::successors(Some(node.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, other))
}

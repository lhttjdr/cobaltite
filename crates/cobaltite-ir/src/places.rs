//! The places in a lowered program which the translation to Java can have. Java and the lowering ask here alike, so that both find the same
//! records which a subscript can reach ([`reaches_record`], `behind.rs`).
//!
//! It is not [`crate::unknown::places`]: what a statement uses of the storage of its file, and what the statements which Java refuses
//! use, is not in it.

use cobaltite_runtime::statements::Reach;

use crate::*;

/// [MF] Whether the subscripts of a place can lead to anything in its record: with NOBOUND and NOBOUNDOPT, unless all are literals
/// (HRCDRHCDIR1I).
pub fn reaches_record(p: &Place) -> bool {
    p.subscripts.iter().any(|s| s.within.is_some_and(|w| w.reach == Reach::Record)) && p.subscripts.iter().any(|s| literal(&s.value).is_none())
}

/// The number which an expression is, if that is an integer.
pub fn literal(e: &Expression) -> Option<i128> {
    match e {
        Expression::Number(n) => n.to_integer(),
        _ => None,
    }
}

/// What is set for a file: the FILE STATUS and the RELATIVE KEY.
pub fn places_of_file(f: &File) -> impl Iterator<Item = &Place> {
    f.status.iter().chain(&f.length).chain(f.keyed.as_ref().and_then(|k| k.number.as_ref()))
}

/// The places in the parts of the program which can be translated.
pub fn places(p: &Program) -> Vec<&Place> {
    places_in(p, &p.blocks.iter().collect::<Vec<_>>())
}

/// The same with only these blocks of it.
pub fn places_in<'p>(p: &'p Program, blocks: &[&'p Block]) -> Vec<&'p Place> {
    let mut out = Vec::new();
    p.files.iter().flat_map(places_of_file).for_each(|s| place(s, &mut out));
    // The item with the name of a file.
    p.files.iter().for_each(|f| operand(&f.assigned, &mut out));
    // The numbers of lines of LINAGE.
    for l in p.files.iter().filter_map(|f| f.linage.as_ref()) {
        [&l.lines, &l.top, &l.bottom].into_iter().chain(&l.footing).for_each(|e| expression(e, &mut out));
    }
    // Not what only a debugging run has: Java has none, and both have to find the same.
    for b in blocks.iter().filter(|b| !b.debugging) {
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
pub fn operation_places<'p>(o: &'p Operation, out: &mut Vec<&'p Place>) {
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
            if let Some(Advance::Lines(n)) = advance {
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
            markup_items(m).into_iter().for_each(|p| place(p, out));
            markup_names(m).into_iter().for_each(|o| operand(o, out));
            markup_counts(m).into_iter().for_each(|e| expression(e, out));
        }
        Operation::Outside(what) => match what {
            Outside::CountArguments(to) | Outside::NextArgument(to) | Outside::Line(to) | Outside::Value(to) => place(to, out),
            Outside::Variable { name, to } => {
                operand(name, out);
                place(to, out);
            }
            Outside::ChooseArgument(n) => expression(n, out),
            Outside::SetLine(o) | Outside::Name(o) | Outside::SetValue(o) => operand(o, out),
            Outside::SetVariable { name, value } => {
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

pub fn address<'p>(a: &'p Address, out: &mut Vec<&'p Place>) {
    match a {
        Address::Of(p) | Address::In(p) => place(p, out),
        Address::Program(o) | Address::Outermost(o) => operand(o, out),
        Address::Null => {}
    }
}

/// The places whose addresses a condition compares, which looks at none of their bytes.
pub fn addressed<'p>(c: &'p Condition, out: &mut Vec<&'p Place>) {
    match c {
        Condition::And(a, b) | Condition::Or(a, b) => [a, b].into_iter().for_each(|c| addressed(c, out)),
        Condition::Not(c) => addressed(c, out),
        Condition::Observed { inner, .. } => addressed(inner, out),
        Condition::Addresses(a, _, b) => {
            for a in [a, b] {
                if let Address::Of(p) = a {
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
pub fn end_places<'p>(end: &'p End, out: &mut Vec<&'p Place>) {
    match end {
        End::Branch { condition: c, .. } => condition(c, out),
        End::Switch { on, .. } => expression(on, out),
        End::Call { program, arguments, returning, .. } => {
            operand(program, out);
            for a in arguments {
                place(&a.place, out);
                if let Passing::Value(from) = &a.passing {
                    operand(from, out);
                }
            }
            if let Some(Returning::Item(to)) = returning {
                place(to, out);
            }
        }
        End::Invoke(i) => {
            if let Invoked::Object(p) = &i.target {
                place(p, out);
            }
            i.method.iter().for_each(|m| operand(m, out));
            i.arguments.iter().for_each(|a| place(&a.place, out));
            for a in i.cobol.iter().flatten() {
                place(&a.place, out);
                if let Passing::Value(from) = &a.passing {
                    operand(from, out);
                }
            }
            if let Returning::Item(to) = &i.returning {
                place(to, out);
            }
        }
        _ => {}
    }
}

pub fn phrase<'p>(p: &'p Phrase, out: &mut Vec<&'p Place>) {
    p.pattern.iter().for_each(|o| operand(o, out));
    region(&p.region, out);
}

fn region<'p>(r: &'p Region, out: &mut Vec<&'p Place>) {
    r.before.iter().chain(&r.after).for_each(|o| operand(o, out));
}

pub fn place<'p>(p: &'p Place, out: &mut Vec<&'p Place>) {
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

pub fn operand<'p>(o: &'p Operand, out: &mut Vec<&'p Place>) {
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

pub fn expression<'p>(e: &'p Expression, out: &mut Vec<&'p Place>) {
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

pub fn condition<'p>(c: &'p Condition, out: &mut Vec<&'p Place>) {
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

// -- XML and JSON -------------------------------------------------------------------------------

/// The items of a group which a statement for XML or JSON uses one by one.
pub fn element_places<'p>(e: &'p Element, out: &mut Vec<&'p Place>) {
    out.push(&e.place);
    out.extend(e.indicators.iter().map(|i| &i.place));
    e.items.iter().flatten().for_each(|i| element_places(i, out));
}

/// The numbers of occurrences of its tables.
pub fn markup_counts(m: &Markup) -> Vec<&Expression> {
    fn of<'p>(e: &'p Element, out: &mut Vec<&'p Expression>) {
        out.extend(e.occurs.as_ref().map(|t| &t.count));
        e.items.iter().flatten().for_each(|i| of(i, out));
    }
    let mut out = Vec::new();
    match m {
        Markup::Generate(g) => of(&g.from.element, &mut out),
        Markup::ParseJson(p) => of(&p.into.element, &mut out),
        Markup::StartXml(_) => {}
    }
    out
}

/// The items with a namespace and its prefix.
pub fn markup_names(m: &Markup) -> Vec<&Operand> {
    match m {
        Markup::Generate(g) => g.xml.iter().flat_map(|f| f.namespace.iter().chain(&f.prefix)).collect(),
        _ => Vec::new(),
    }
}

/// All items of a statement, without the special registers.
pub fn markup_items(m: &Markup) -> Vec<&Place> {
    let mut out = Vec::new();
    match m {
        Markup::Generate(g) => {
            out.extend(std::iter::once(&g.into).chain(&g.count).chain([&g.from.place]));
            element_places(&g.from.element, &mut out);
        }
        Markup::ParseJson(p) => {
            out.extend([&p.text, &p.into.place]);
            element_places(&p.into.element, &mut out);
        }
        Markup::StartXml(_) => {}
    }
    out
}

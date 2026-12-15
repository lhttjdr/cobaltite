//! Parameters, CALL and CANCEL.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::ByValue;
use cobaltite_runtime::{Decimal, Floating, Number, Repr};
use cobaltite_semantics::{Definition, ItemId, Section};

use crate::lower::Lowerer;
use crate::operands::Value;
use crate::pointers::pointer_in;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, only, text_of, unsupported, upper, Result};
use crate::*;

/// What is in the header of the procedure division.
#[derive(Default)]
pub(crate) struct Header {
    pub parameters: Vec<ItemId>,
    pub by_value: Vec<ItemId>,
    pub returning: Option<ItemId>,
}

/// How the arguments of a phrase are passed.
#[derive(Clone, Copy, PartialEq)]
enum By {
    Reference,
    Content,
    Value,
}

/// Whether the first byte of a binary number is the last one, or `None` for others.
pub fn is_little(n: &Number) -> Option<bool> {
    match n.repr {
        Repr::Binary | Repr::WholeBinary => Some(false),
        Repr::Native | Repr::Integer => Some(true),
        Repr::Wrapped { is_little } => Some(is_little),
        Repr::Zoned(_) | Repr::Packed | Repr::National(_) => None,
    }
}

impl Lowerer<'_> {
    pub fn header(&self, division: &Rc<Tree>) -> Result<Header> {
        let mut out = Header::default();
        let Some(header) = division.child_named("header") else { return unsupported(division) };
        let mut all = nodes(&header);
        if let Some(r) = all.pop_if(|n| n.is_node_named("returning")) {
            out.returning = Some(self.returned_by_header(&r)?);
        }
        let groups = match all.as_slice() {
            [] if out.returning.is_some() || upper(&header).trim_end_matches(['.', ' ']) == "PROCEDURE DIVISION" => return Ok(out),
            [using] if using.is_node_named("using") && upper(using).starts_with("USING ") => nodes(using),
            _ => return unsupported(&header),
        };
        for g in groups {
            let by_value = g.is_node_named("byValue");
            if by_value {
                self.needs("run.by-value", &g)?;
            } else if !g.is_node_named("byReference") {
                return unsupported(&g);
            }
            for a in nodes(&g) {
                let name = only(&*only(&a)?)?;
                if !a.is_node_named("arg") || !name.is_node_named("dataName") {
                    return unsupported(&a);
                }
                let item = self.linkage_item(&name)?;
                if out.returning == Some(item) {
                    return error(&name, format!("{} cannot be a parameter and after RETURNING", upper(&name)));
                }
                out.parameters.push(item);
                if by_value {
                    out.by_value.push(item);
                }
            }
        }
        Ok(out)
    }

    fn linkage_item(&self, name: &Tree) -> Result<ItemId> {
        match self.definition(name)? {
            Some(Definition::Item(i)) if self.program.items[i].section == Section::Linkage => Ok(i),
            _ => error(name, format!("{} is not in the LINKAGE SECTION", upper(name))),
        }
    }

    fn returned_by_header(&self, node: &Rc<Tree>) -> Result<ItemId> {
        self.needs("run.by-value", node)?;
        let name = only(node)?;
        if !upper(node).starts_with("RETURNING ") || !name.is_node_named("dataName") {
            return unsupported(node);
        }
        if self.rules.passes_integers() {
            return error(node, "not supported: RETURNING in the header, as cobc does not give its item any storage");
        }
        if self.program.parent.is_some() && !self.is_method() {
            return error(node, "a program in another one cannot have RETURNING");
        }
        let item = self.linkage_item(&name)?;
        let i = &self.program.items[item];
        if i.parent.is_some() || i.redefines.is_some() {
            return error(node, format!("{} after RETURNING must have level 01 or 77, and no REDEFINES", upper(&name)));
        }
        Ok(item)
    }

    /// What the header tells of parameters BY VALUE and RETURNING, when it is known where
    /// items are.
    pub fn passed_in_header(&self) -> Result<(Vec<Option<Place>>, Option<Place>)> {
        let by_value = |&i: &ItemId| {
            let node = &self.program.items[i].node;
            self.by_value.contains(&i).then(|| self.record(i, node).and_then(|p| self.check_by_value(p, i, node))).transpose()
        };
        let returning = self.returning.map(|i| self.record(i, &self.program.items[i].node)).transpose()?;
        Ok((self.parameters.iter().map(by_value).collect::<Result<_>>()?, returning))
    }

    fn check_by_value(&self, p: Place, item: ItemId, node: &Tree) -> Result<Place> {
        let area = self.address_size().unwrap_or(0);
        if self.rules.by_value == ByValue::SystemArea {
            // It is as the argument is described, which is passed in the system area.
            if matches!(&*p.kind, Kind::Floating(_)) || p.size > area {
                return error(node, format!("the parameter {} is BY VALUE, and so has to have at most {area} bytes, and not be in floating point", p.name));
            }
            return Ok(p);
        }
        let is_right = match &*p.kind {
            // cobc gives others the bytes of a COMP-5 item as well, which are another number there.
            Kind::Number(n) if self.rules.passes_integers() => is_little(n).is_some_and(|little| little || p.size == 1) && p.size <= 8,
            Kind::Number(n) => is_little(n).is_some(),
            Kind::Floating(_) => true,
            Kind::Text | Kind::RightText => !self.rules.passes_integers() && p.size == 1 && !self.program.items[item].is_group(),
            // Only IBM has them.
            Kind::National | Kind::RightNational => p.size == 2 && !self.program.items[item].is_group(),
            Kind::Pointer(_) | Kind::Object => true,
            Kind::Edited(_) | Kind::NationalEdited(_) | Kind::Dbcs => false,
        };
        if is_right {
            return Ok(p);
        }
        let what = if self.rules.passes_integers() { "COMP-5, COMP-1 or COMP-2" } else { "binary, COMP-1, COMP-2 or one character" };
        error(node, format!("the parameter {} is BY VALUE, and so has to be {what}", p.name))
    }

    /// The program which CALL names, or a pointer to it.
    fn called_program(&self, node: &Rc<Tree>) -> Result<Operand> {
        match self.pointer_target(node)? {
            Some(p) if pointer_in(&p).is_some_and(|p| p.of_program) => Ok(Operand::Item(p)),
            Some(p) => error(node, format!("{} cannot be called, as it is not a pointer to a program", p.name)),
            None => self.name_of_program(node),
        }
    }

    /// The name of a program to call.
    pub fn name_of_program(&self, node: &Rc<Tree>) -> Result<Operand> {
        let name = if matches!(node.name(), Some("alphanumericLiteral" | "alphanumeric")) { self.literal(node)? } else { self.operand(node)? };
        match name {
            Operand::Item(p) if !matches!(&*p.kind, Kind::Text) => {
                error(node, format!("{} cannot have the name of a program", p.name))
            }
            Operand::National(t) => match cobaltite_runtime::characters_of_national(&t) {
                Ok(t) => Ok(Operand::Text(t)),
                Err(_) => unsupported(node),
            },
            Operand::Item(_) | Operand::Text(_) => Ok(name),
            _ => unsupported(node),
        }
    }

    pub fn call(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut program, mut arguments) = (None, Vec::new());
        let (mut failed, mut called, mut returning) = (None, None, None);
        for n in nodes(s) {
            match n.name().unwrap_or_default() {
                "programName" => program = Some(self.called_program(&only(&n)?)?),
                "using" => {
                    for group in nodes(&n) {
                        let by = match group.name().unwrap_or_default() {
                            "byReference" => By::Reference,
                            "byContent" => By::Content,
                            "byValue" => By::Value,
                            _ => return unsupported(&group),
                        };
                        for a in nodes(&group) {
                            if !a.is_node_named("arg") {
                                return unsupported(&a);
                            }
                            arguments.push(self.argument(&a, by, s)?);
                        }
                    }
                }
                "onException" | "onOverflow" if nodes(&n).len() == 1 => failed = Some(part(&n, "nestedStatements")?),
                "notOnException" => called = Some(part(&n, "nestedStatements")?),
                "giving" => returning = Some(self.returning_phrase(&n)?),
                "end" => {}
                _ => return unsupported(&n),
            }
        }
        let Some(program) = program else { return unsupported(s) };
        if let Operand::Text(number) = &program {
            if self.call_for_screen(number, &arguments, s)? {
                return Ok(());
            }
        }
        if called.is_none() && failed.as_ref().and_then(misplaced).is_some() {
            self.needs("run.on-exception-after-display", s)?;
        }
        if let Some(phrase) = failed.as_ref().filter(|_| called.is_none() && !self.rules.display_has_exceptions).and_then(misplaced) {
            called = Some(part(&phrase, "nestedStatements")?);
            self.taken.push(phrase);
        }
        let after = self.block();
        let then = if called.is_some() { self.block() } else { after };
        let otherwise = failed.is_some().then(|| self.block());
        self.end(End::Call { program, arguments, returning, then, otherwise }, s, after);
        self.body(then, called, after, s, context);
        self.body(otherwise.unwrap_or(after), failed, after, s, context);
        Ok(())
    }

    fn returning_phrase(&self, n: &Rc<Tree>) -> Result<Returning> {
        self.needs("run.by-value", n)?;
        if n.has_child("omitted") {
            return Ok(Returning::Nothing);
        }
        let name = only(n)?;
        let is_plain = upper(n).starts_with("RETURNING ") && !upper(n).starts_with("RETURNING INTO ");
        if !(is_plain || self.rules.by_value != ByValue::AsDescribed) || !name.is_node_named("identifier") {
            return unsupported(n);
        }
        if let Some(p) = self.pointer_target(&name)? {
            if self.rules.passes_integers() {
                return error(&name, format!("not supported: the pointer {} after RETURNING, as it does not get an address from cobc", p.name));
            }
            return Ok(Returning::Item(p));
        }
        let to = self.target(&name)?;
        if to.part.is_some() {
            return error(&name, format!("a part of {} cannot be after RETURNING", to.name));
        }
        if self.rules.passes_integers() && !matches!(&*to.kind, Kind::Number(_) | Kind::Floating(_)) {
            return error(&name, format!("{} after RETURNING has to be a number", to.name));
        }
        Ok(Returning::Item(to))
    }

    fn argument(&mut self, a: &Rc<Tree>, by: By, s: &Tree) -> Result<Argument> {
        if a.has_child("omitted") {
            self.needs("run.by-value", a)?;
            if by == By::Value {
                return unsupported(a);
            }
            let place = self.temporary("OMITTED", 0);
            return Ok(Argument { end: self.end_of(&place), place, passing: Passing::Omitted, is_copy: false });
        }
        let node = &only(a)?;
        if by == By::Value {
            return self.value_argument(node, s);
        }
        let is_length = self.length_of(node).is_some();
        let value = self.value(node)?;
        if let Some(at) = self.as_address(&value) {
            return self.passed_pointer(node, at, by == By::Reference, s);
        }
        let Value::Operand(operand) = value else { return unsupported(node) };
        let (size, from) = match operand {
            Operand::Item(place) if by == By::Reference => {
                return Ok(Argument { end: self.end_of(&place), place, passing: Passing::Reference, is_copy: false });
            }
            // Its bytes as they are.
            Operand::Item(p) => (p.size, Operand::Item(Place { kind: Rc::new(Kind::Text), ..p })),
            Operand::Text(t) | Operand::National(t) => (t.len(), Operand::Text(t)),
            Operand::Number(n, digits) if is_length || self.rules.passes_integers() => {
                self.needs("run.by-value", node)?;
                let place = self.number_to_pass(n, digits, (is_length, false), node, s)?;
                return Ok(Argument { end: self.end_of(&place), place, passing: Passing::Reference, is_copy: true });
            }
            _ => return unsupported(node),
        };
        Ok(self.copied(node, size, Rc::new(Kind::Text), from, Passing::Reference, s))
    }

    /// With a copy for the program.
    fn copied(&mut self, node: &Tree, size: usize, kind: Rc<Kind>, from: Operand, passing: Passing, s: &Tree) -> Argument {
        let place = Place { kind, ..self.temporary(&text_of(node), size) };
        self.add(Operation::Move { from, to: vec![place.clone()] }, s);
        Argument { end: self.end_of(&place), place, passing, is_copy: true }
    }

    /// A pointer, ADDRESS OF or NULL.
    fn passed_pointer(&mut self, node: &Rc<Tree>, at: Address, by_reference: bool, s: &Tree) -> Result<Argument> {
        let place = match (&at, by_reference) {
            (Address::In(p), true) => p.clone(),
            // The program gets the special register, and can change it.
            (Address::Of(_), true) if !self.rules.has_gnucobol_pointers() => self.passed_register(node)?,
            // For cobc it does not.
            (Address::In(_) | Address::Of(_), _) => {
                let place = self.passed_address(node, at, s)?;
                return Ok(Argument { end: self.end_of(&place), place, passing: Passing::Reference, is_copy: true });
            }
            _ => return unsupported(node),
        };
        Ok(Argument { end: self.end_of(&place), place, passing: Passing::Reference, is_copy: false })
    }

    /// A numeric literal or the length of an item, as the number which a program gets: for
    /// GnuCOBOL a COMP-5 item of 4 or 8 bytes without the decimal point, and BY VALUE always
    /// of 8. For Micro Focus BY VALUE one of COMP-5 with a sign, which fills the system area,
    /// also without the decimal point (HRLHLHPDF804). Otherwise a binary one of 4 bytes, which
    /// for IBM is unsigned for a length.
    fn number_to_pass(&mut self, n: Decimal, digits: u32, (is_length, is_value): (bool, bool), node: &Tree, s: &Tree) -> Result<Place> {
        let is_integer = self.rules.passes_integers() || is_value && self.rules.by_value == ByValue::SystemArea;
        let (number, size, digits) = if self.rules.passes_integers() {
            if i64::try_from(n.value).is_err() {
                return error(node, format!("{} is too large to be passed", text_of(node)));
            }
            let is_short = !is_value && n.scale <= 0 && i32::try_from(n.value).is_ok();
            let (digits, size) = if is_short { (9, 4) } else { (18, 8) };
            (Number::counter(digits), size, digits)
        } else if is_integer {
            // One paragraph of the manual has signed BINARY in place of COMP-5, but the syntax
            // rules tell COMP-5, and that a program which describes it without a sign gets a
            // large number for a negative one: that is the order of the bytes of COMP-5.
            let Some(area) = self.address_size() else { return error(node, "the length of addresses is not known") };
            let fits = match area {
                4 => i32::try_from(n.value).is_ok(),
                8 => i64::try_from(n.value).is_ok(),
                _ => return error(node, format!("not supported: a system area of {area} bytes")),
            };
            if !fits {
                return error(node, format!("{} does not fit in the {area} bytes in which it is passed BY VALUE", text_of(node)));
            }
            let digits = if area == 4 { 10 } else { 19 };
            (Number::counter(digits), area, digits)
        } else {
            if n.scale > 0 || digits > 9 {
                return error(node, format!("{} cannot be passed BY VALUE: it has to be an integer with at most 9 digits", text_of(node)));
            }
            let signed = !is_length || self.rules.by_value == ByValue::SystemArea;
            (Number { repr: Repr::Binary, signed, ..Number::counter(9) }, 4, 9)
        };
        let place = Place { kind: Rc::new(Kind::Number(number)), ..self.temporary(&text_of(node), size) };
        let from = Operand::Number(Decimal::new(n.value, if is_integer { 0 } else { n.scale }), digits);
        self.add(Operation::Move { from, to: vec![place.clone()] }, s);
        Ok(place)
    }

    fn value_argument(&mut self, node: &Rc<Tree>, s: &Tree) -> Result<Argument> {
        self.needs("run.by-value", node)?;
        let text = text_of(node);
        let is_length = self.length_of(node).is_some();
        if let Some(n) = self.floating_literal(node).filter(|_| !is_length) {
            if self.rules.passes_integers() {
                return error(node, "not supported: a literal in floating point BY VALUE, as cobc passes something else");
            }
            if self.rules.by_value == ByValue::SystemArea {
                return error(node, "a number in floating point cannot be passed BY VALUE");
            }
            let kind = Kind::Floating(if self.rules.has_binary_floats { Floating::Long } else { Floating::HexadecimalLong });
            let from = Operand::Number(n?, 16);
            return Ok(self.copied(node, 8, Rc::new(kind), from.clone(), Passing::Value(from), s));
        }
        let value = self.value(node)?;
        if let Some(at) = self.as_address(&value) {
            if self.rules.has_gnucobol_pointers() && !matches!(at, Address::In(_)) {
                return error(node, "not supported: an address BY VALUE which is not in a pointer, as cobc passes something else");
            }
            let from = match &at {
                Address::In(p) => p.clone(),
                _ => Place { name: text.clone(), ..self.passed_address(node, at.clone(), s)? },
            };
            let place = self.passed_address(node, at, s)?;
            return Ok(Argument { end: self.end_of(&place), place, passing: Passing::Value(Operand::Item(from)), is_copy: true });
        }
        let Value::Operand(operand) = value else { return unsupported(node) };
        let given = match operand {
            Operand::Figurative(Figurative::Zero) => Operand::Number(Decimal::new(0, 0), 1),
            other => other,
        };
        let (size, kind, from) = match &given {
            Operand::Number(n, digits) => {
                let place = self.number_to_pass(*n, *digits, (is_length, true), node, s)?;
                return Ok(Argument { end: self.end_of(&place), place, passing: Passing::Value(given.clone()), is_copy: true });
            }
            Operand::Item(p) if self.rules.by_value == ByValue::SystemArea => {
                let area = self.address_size().unwrap_or(0);
                if matches!(&*p.kind, Kind::Floating(_)) {
                    return error(node, format!("{text} cannot be passed BY VALUE, as it is in floating point"));
                }
                if p.part.is_some() {
                    return error(node, format!("not supported: a part of {} BY VALUE", p.name));
                }
                if p.size > area {
                    return error(node, format!("{text} cannot be passed BY VALUE, as it has more than {area} bytes"));
                }
                // Binary numbers become COMP-5, and the program which is called has them in the
                // usage of its parameter: the same as giving them that usage at once. The bytes
                // are copied as they are, as a MOVE could cut a binary number to its picture.
                let bytes = Operand::Item(Place { kind: Rc::new(Kind::Text), ..p.clone() });
                let mut a = self.copied(node, p.size, Rc::new(Kind::Text), bytes, Passing::Value(given.clone()), s);
                a.place.kind = p.kind.clone();
                return Ok(a);
            }
            Operand::Item(p) => match (&*p.kind, self.rules.passes_integers()) {
                (Kind::Floating(_), _) => (p.size, p.kind.clone(), given.clone()),
                (Kind::Number(n), true) => {
                    if n.digits > 18 {
                        return error(node, format!("not supported: {text} BY VALUE, as it has more than 18 digits"));
                    }
                    // The decimal point does not count, and of most items only 4 bytes are used.
                    let mut from = Place { kind: Rc::new(Kind::Number(Number { scale: 0, ..*n })), ..p.clone() };
                    if is_little(n).is_none() {
                        let short = self.counter(&text, 9);
                        self.add(Operation::Move { from: Operand::Item(from), to: vec![short.clone()] }, s);
                        from = short;
                    }
                    (8, Rc::new(Kind::Number(Number::counter(18))), Operand::Item(from))
                }
                // cobc takes it as BY CONTENT, and says so.
                (_, true) => {
                    let from = Operand::Item(Place { kind: Rc::new(Kind::Text), ..p.clone() });
                    return Ok(self.copied(node, p.size, Rc::new(Kind::Text), from, Passing::Reference, s));
                }
                (Kind::Number(n), false) if is_little(n).is_some() => (p.size, p.kind.clone(), given.clone()),
                (Kind::Text | Kind::RightText | Kind::National | Kind::RightNational | Kind::Number(_), false) if self.is_one_character(p) => {
                    let kind = Rc::new(if p.kind.is_national() { Kind::National } else { Kind::Text });
                    let from = Operand::Item(Place { kind: kind.clone(), ..p.clone() });
                    (width(p), kind, from)
                }
                _ => return error(node, format!("{text} cannot be passed BY VALUE: it has to be binary, COMP-1, COMP-2 or one character")),
            },
            Operand::Text(t) if self.rules.passes_integers() => {
                return Ok(self.copied(node, t.len(), Rc::new(Kind::Text), given.clone(), Passing::Reference, s));
            }
            // Those of more than 7 characters are not allowed, and these too need to fit.
            Operand::Text(t) | Operand::National(t) if self.rules.by_value == ByValue::SystemArea => {
                let area = self.address_size().unwrap_or(0);
                if t.len() > area {
                    return error(node, format!("{text} cannot be passed BY VALUE, as it has more than {area} bytes"));
                }
                let kind = if matches!(given, Operand::National(_)) { Kind::National } else { Kind::Text };
                (t.len(), Rc::new(kind), given.clone())
            }
            Operand::Text(t) if t.len() == 1 => (1, Rc::new(Kind::Text), given.clone()),
            Operand::National(t) if t.len() == 2 => (2, Rc::new(Kind::National), given.clone()),
            Operand::Figurative(_) if self.rules.by_value == ByValue::AsDescribed => (1, Rc::new(Kind::Text), given.clone()),
            _ => return unsupported(node),
        };
        Ok(self.copied(node, size, kind, from, Passing::Value(given.clone()), s))
    }

    /// An alphanumeric or national item of one character, or such a part of an item.
    fn is_one_character(&self, p: &Place) -> bool {
        match &p.part {
            Some(part) => matches!(&part.length, Some(Expression::Number(n)) if n.to_integer() == Some(1)),
            None => {
                let is_group = p.item.is_some_and(|i| self.owner(p).program.items[i].is_group());
                p.size == width(p) && !is_group && !matches!(&*p.kind, Kind::Number(_))
            }
        }
    }

    pub fn cancel(&mut self, s: &Rc<Tree>) -> Result<()> {
        let programs = nodes(s).iter().map(|n| self.name_of_program(n)).collect::<Result<Vec<_>>>()?;
        self.add(Operation::Cancel { programs }, s);
        Ok(())
    }
}

/// The bytes of one character.
fn width(p: &Place) -> usize {
    if p.kind.is_national() { 2 } else { 1 }
}

/// For IBM a DISPLAY does not have this phrase, so one after it belongs to the
/// CALL. The grammar, which is for all dialects, gives it to the DISPLAY.
pub(crate) fn misplaced(body: &Rc<Tree>) -> Option<Rc<Tree>> {
    let last = nodes(body).pop().filter(|n| n.is_node_named("statement"))?;
    last.child_named("displayStatement")?.child_named("notOnException")
}

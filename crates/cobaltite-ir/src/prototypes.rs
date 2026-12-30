//! [MF] Call prototypes (`cobaltite_semantics::prototypes`): what is wrong with one, which is not lowered, as it is never
//! executed (HRLHLHPDF601), and the arguments of a CALL which are passed as its prototype tells (HRLHLHDPF602).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Decimal, Number, Repr, Signs};
use cobaltite_semantics as sem;
use sem::prototypes::{Binary, Delimited, Derived, Formal};
use sem::{Category, Certainty, Usage};

use crate::calls::By;
use crate::lower::Lowerer;
use crate::operands::Value;
use crate::syntax::{error, only, position, text_of, unsupported, Result};
use crate::*;

/// All that the bytes of a binary number hold, not what its picture tells.
fn whole(n: &Number, is_little: bool, size: usize) -> Rc<Kind> {
    Rc::new(Kind::Number(Number { repr: Repr::Wrapped { is_little }, digits: Number::digits_held(size), scale: 0, signed: n.signed, signs: Signs::Ascii }))
}

/// What was found wrong or not understood in a program before it is lowered, as `Lowerer::check` has it: of a prototype, which is
/// never lowered, and of all programs where a data description is wrong.
pub(crate) fn errors(p: &sem::Program) -> Vec<Error> {
    if let Some((node, text)) = sem::source_units::cause(p) {
        return vec![Error { position: position(node), text: text.into() }];
    }
    let mut out: Vec<Error> = Vec::new();
    let mut fail = |position: Position, text: String| {
        let e = Error { position, text };
        if !out.contains(&e) {
            out.push(e);
        }
    };
    for (node, why) in &p.refused {
        fail(position(node), why.clone());
    }
    for n in sem::not_understood(&p.node).iter().filter(|n| !crate::sql::is_only_text(n)) {
        let at = n.tokens.first().map(|t| {
            let p = t.start();
            Position { file: p.resource().cloned(), line: p.linenumber, column: p.position_in_line, copied_at: None }
        });
        fail(at.unwrap_or_default(), format!("not understood: {}{}", n.text(), n.advice()));
    }
    for e in crate::syntax::errors_of_gaps(p) {
        fail(e.position, e.text);
    }
    // A literal which is no integer has a result which the manual tells, so it is no error, as in `Lowerer::check`.
    for i in p.issues.iter().filter(|i| i.certainty == Certainty::Sure && i.id != sem::ids::MOVES_NOT_INTEGER) {
        fail(position(&i.node), i.text.clone());
    }
    let copies = crate::syntax::copies(&p.node.root());
    for e in &mut out {
        if e.position.copied_at.is_none() {
            e.position.copied_at = copies.at(&e.position);
        }
    }
    out
}

impl Lowerer<'_> {
    /// An argument of a CALL which has a call prototype. `size` is that of SIZE.
    pub(crate) fn prototyped_argument(&mut self, a: &Rc<Tree>, derived: &Derived, size: Option<usize>, s: &Tree) -> Result<Argument> {
        let by = match derived.passing {
            sem::calls::Passing::Reference => By::Reference,
            sem::calls::Passing::Content => By::Content,
            sem::calls::Passing::Value => By::Value,
        };
        if a.has_child("omitted") {
            return self.argument(a, by, size, s);
        }
        let node = only(a)?;
        if let Some(delimited) = derived.delimited {
            return self.delimited_argument(&node, delimited, s);
        }
        if let Some(binary) = &derived.binary {
            return self.binary_argument(&node, binary, s);
        }
        if let Some(formal) = &derived.converted {
            return self.converted_argument(&node, formal, s);
        }
        if let Some(size) = derived.size {
            self.needs("run.by-value", &node)?;
            let given = match self.value(&node)? {
                Value::Operand(Operand::Figurative(Figurative::Zero)) => Operand::Number(Decimal::new(0, 0), 1),
                Value::Operand(operand) => operand,
                _ => return unsupported(&node),
            };
            let Operand::Number(n, digits) = &given else { return unsupported(&node) };
            let is_length = self.length_of(&node).is_some();
            let place = self.number_to_pass(*n, *digits, (is_length, true), Some(size as usize), &node, s)?;
            return Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Value(given), is_copy: true, null: false, below_01: false  });
        }
        self.argument(a, by, size, s)
    }

    /// DELIMITED: a copy which has x"00" after it. With BY SIZE that is right after the copy, otherwise right after its last
    /// character which is not a space (HRLHLHDPF602). The rest of the copy are spaces. Of a whole formal parameter which is
    /// omitted no copy is made, and it is passed on as omitted (HRLHLHPDF60L, general rule 1c, see `copies_parameter`).
    fn delimited_argument(&mut self, node: &Rc<Tree>, delimited: Delimited, s: &Tree) -> Result<Argument> {
        if self.is_ebcdic() {
            return error(node, crate::ebcdic::not_yet("an argument for a DELIMITED parameter of a call prototype"));
        }
        let at = position(node);
        let nothing = format!(
            "{} is passed to a DELIMITED parameter of a call prototype, whose x\"00\" comes after the last character which is not a space, and has only spaces (HRLHLHDPF602)",
            text_of(node)
        );
        let argument = match self.value_or_dbcs_literal(node)?.0 {
            Value::Operand(Operand::Text(mut t)) => {
                let length = t.len();
                let end = match delimited {
                    Delimited::BySize => length,
                    Delimited::AfterText => t.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1),
                };
                if end == 0 && length > 0 {
                    if let Err(text) = self.decide("UCA036", &nothing) {
                        return error(node, text);
                    }
                }
                t.push(b' ');
                t[end] = 0;
                self.copied(node, length + 1, Rc::new(Kind::Text), Operand::Text(t), Passing::Reference, s)
            }
            Value::Operand(Operand::Item(p)) => {
                let item = Operand::Item(Place { kind: Rc::new(Kind::Text), ..p });
                let size = match &item {
                    Operand::Item(p) => p.size,
                    _ => return unsupported(node),
                };
                // First x"00" and spaces, which are not the spaces of UCA036 if the copy is then not made.
                let argument = self.copied(node, size + 1, Rc::new(Kind::Text), Operand::Text(vec![0]), Passing::Reference, s);
                self.copies_parameter(&argument.place, &item);
                self.add(Operation::Move { from: item.clone(), to: vec![argument.place.clone()] }, s);
                let text = match delimited {
                    Delimited::BySize => item,
                    Delimited::AfterText => {
                        if let Err(text) = self.decide("UCA036", &nothing) {
                            let copy = Operand::Item(argument.place.clone());
                            let is_empty = Condition::Texts(copy, Relation::Equal, Operand::Figurative(Figurative::Space));
                            self.when(is_empty, s, |l| l.add(Operation::Fail(text), s));
                        }
                        Operand::Function(Box::new(TextCall {
                            function: TextFunction::Trim { start: false, end: true },
                            arguments: vec![Given::One(item)],
                            numbers: Vec::new(),
                            part: None,
                            is_national: false,
                        }))
                    }
                };
                let items = vec![(text, None), (Operand::Text(vec![0]), None)];
                self.add(Operation::String { items, into: argument.place.clone(), pointer: None }, s);
                argument
            }
            _ => return unsupported(node),
        };
        self.prototype_copies.push(at);
        Ok(argument)
    }

    /// An argument BY CONTENT of CALL ... AS which is not described as the parameter: what is passed is described as the
    /// parameter, and gets the argument by a COMPUTE without ROUNDED if the parameter is numeric, else by a MOVE (HRLHLHDPF602,
    /// general rules of formats 1 and 3; HRLHLHPDF620S005).
    fn converted_argument(&mut self, node: &Rc<Tree>, formal: &Formal, s: &Tree) -> Result<Argument> {
        self.needs_order_of(&formal.usage, node)?;
        let kind = self.kind_of_formal(formal).or_else(|why| error(node, format!("not supported: {} as an argument of CALL by the header of the program, whose parameter {why}", text_of(node))))?;
        let is_number = matches!(kind, Kind::Number(_));
        let Value::Operand(from) = self.value(node)? else { return unsupported(node) };
        let place = Place { kind: Rc::new(kind), ..self.temporary(&text_of(node), formal.size as usize) };
        self.for_the_call(&place);
        if is_number {
            let value = match from {
                Operand::Figurative(Figurative::Zero) => Expression::Number(Decimal::new(0, 0)),
                Operand::Number(n, _) => Expression::Number(n),
                Operand::Item(p) if matches!(&*p.kind, Kind::Number(_)) => Expression::Item(p),
                _ => return unsupported(node),
            };
            self.assign(place.clone(), value, s);
        } else {
            self.move_to(from, vec![(place.clone(), node.clone())], s)?;
        }
        self.prototype_copies.push(position(node));
        Ok(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Reference, is_copy: true, null: false, below_01: false  })
    }

    /// The kind of a parameter of another program, as `kind_of` has it for an item.
    fn kind_of_formal(&self, formal: &Formal) -> std::result::Result<Kind, String> {
        let Some(picture) = &formal.picture else { return Err(format!("has USAGE {:?} and no picture", formal.usage)) };
        let repr = match formal.usage {
            Usage::Display => Repr::Zoned(crate::lower::sign_place(formal.sign)),
            Usage::Packed => Repr::Packed,
            Usage::Binary | Usage::NativeBinary | Usage::CompX if !formal.blank_when_zero && self.rules.wraps_binaries => {
                return self.kind_of_parameter(&Binary { usage: formal.usage.clone(), picture: picture.clone(), size: formal.size });
            }
            _ => return Err(format!("has USAGE {:?}", formal.usage)),
        };
        self.kind_by_picture(picture, repr, formal.blank_when_zero, formal.justified)
    }

    /// A binary item BY VALUE for a binary parameter of another size or usage: with PROTOTYPE"RELAXED", the default, "If the value
    /// is too large, it is truncated" (HRCDRHCDIR7K). What is passed is described as the parameter.
    fn binary_argument(&mut self, node: &Rc<Tree>, binary: &Binary, s: &Tree) -> Result<Argument> {
        self.needs("run.by-value", node)?;
        self.needs("run.comp-5", node)?;
        self.needs_order_of(&binary.usage, node)?;
        let Value::Operand(Operand::Item(from)) = self.value(node)? else { return unsupported(node) };
        let Kind::Number(own) = *from.kind else { return unsupported(node) };
        let Some(own_is_little) = cobaltite_runtime::is_little(&own) else { return unsupported(node) };
        let (size, area) = (binary.size as usize, self.address_size().unwrap_or(0));
        self.fits_untold_area(from.size.max(size), &format!("{} BY VALUE, or the parameter of the call prototype", text_of(node)), node)?;
        if from.size > area || size > area {
            return error(node, format!("{} cannot be passed BY VALUE, as it or the parameter of the call prototype has more than {area} bytes (HRLHLHPDF804)", text_of(node)));
        }
        let kind = self.kind_of_parameter(binary).or_else(|why| error(node, format!("not supported: the parameter of the call prototype {why}")))?;
        let Kind::Number(parameter) = kind else { return unsupported(node) };
        let Some(is_little) = cobaltite_runtime::is_little(&parameter) else { return unsupported(node) };
        let from = Operand::Item(Place { kind: whole(&own, own_is_little, from.size), ..from });
        let mut argument = self.copied(node, size, whole(&parameter, is_little, size), from, Passing::Reference, s);
        argument.place.kind = Rc::new(kind);
        argument.passing = Passing::Value(Operand::Item(argument.place.clone()));
        self.prototype_copies.push(position(node));
        Ok(argument)
    }

    /// A binary item after RETURNING where the prototype has one of another size or usage, with PROTOTYPE"RELAXED", the default: "If
    /// the value is too large, it is truncated" (HRCDRHCDIR7K). What the program gets is a place described as the one of the
    /// prototype, with the value of the item, as both are the same storage (HRLHLHDPF602). That place, and what stores in the item
    /// what is in it when the program has come back.
    pub(crate) fn prototyped_returning(&mut self, to: &Place, binary: &Binary, is_first: bool, s: &Tree) -> Result<(Place, Operation)> {
        let giving = s.child_named("giving");
        let node = giving.as_deref().unwrap_or(s);
        self.needs("run.comp-5", node)?;
        self.needs_order_of(&binary.usage, node)?;
        let what = format!("{} of a CALL whose call prototype has a binary item of another size or usage there (HRCDRHCDIR7K)", text_of(node));
        if is_first {
            return error(node, format!("not supported: {what}, with the call convention 1024, by which it is the first parameter (HHMXCHMIXL19)"));
        }
        let (size, area) = (binary.size as usize, self.address_size().unwrap_or(0));
        self.fits_untold_area(to.size.max(size), &what, node)?;
        if to.size > area || size > area {
            return error(node, format!("not supported: {what}, as one of the two has more than {area} bytes, the most which that page allows"));
        }
        let Kind::Number(own) = *to.kind else { return unsupported(node) };
        let kind = self.kind_of_parameter(binary).or_else(|why| error(node, format!("not supported: the item after RETURNING of the call prototype {why}")))?;
        let Kind::Number(parameter) = kind else { return unsupported(node) };
        let Some((own_is_little, is_little)) = cobaltite_runtime::is_little(&own).zip(cobaltite_runtime::is_little(&parameter)) else { return unsupported(node) };
        if matches!(to.area, Area::Based(_) | Area::OuterBased(..)) {
            return error(node, format!("not supported: {what}, as a pointer tells where {} is, which the program can change", to.name));
        }
        let to = &self.settled(to, s);
        let place = Place { kind: Rc::new(kind), ..self.temporary(&to.name, size) };
        self.for_the_call(&place);
        let there = Place { kind: whole(&parameter, is_little, size), ..place.clone() };
        let here = Place { kind: whole(&own, own_is_little, to.size), ..to.clone() };
        self.add(Operation::Move { from: Operand::Item(here.clone()), to: vec![there.clone()] }, s);
        self.prototype_copies.push(position(node));
        Ok((place, Operation::Move { from: Operand::Item(there), to: vec![here] }))
    }

    /// The same place, whose subscripts and counts of OCCURS DEPENDING ON are what they are now: the item of RETURNING is
    /// where it was at the CALL, whatever the program changes (HRLHLHDPF602).
    fn settled(&mut self, to: &Place, s: &Tree) -> Place {
        let mut to = to.clone();
        for subscript in &mut to.subscripts {
            self.settle(&mut subscript.value, s);
        }
        if let Some(slides) = &mut to.slides {
            slides.before.iter_mut().chain(slides.strides.iter_mut().flatten()).chain(&mut slides.size).for_each(|c| self.settle_cut(c, s));
        }
        if let Some(cut) = &mut to.cut {
            self.settle_cut(cut, s);
        }
        to
    }

    fn settle_cut(&mut self, cut: &mut Cut, s: &Tree) {
        self.settle(&mut cut.count, s);
        cut.within.iter_mut().for_each(|c| self.settle_cut(c, s));
    }

    /// Puts the number into a place of the program's own, which the expression then is.
    pub(crate) fn settle(&mut self, value: &mut Expression, s: &Tree) {
        if matches!(value, Expression::Number(_)) {
            return;
        }
        let kind = Rc::new(Kind::Number(self.native(18)));
        let now = Place { kind, ..self.temporary(crate::held::NUMBER_HELD, 8) };
        self.for_the_call(&now);
        let then = std::mem::replace(value, Expression::Item(now.clone()));
        self.assign(now, then, s);
    }

    /// Asks for the order of the bytes of a parameter of BINARY, COMP or COMP-4, as the kind of an item does.
    fn needs_order_of(&self, usage: &Usage, node: &Tree) -> Result<()> {
        if *usage == Usage::Binary { self.needs("run.binary-byte-order", node) } else { Ok(()) }
    }

    /// The kind of a parameter of the prototype, which is an item of another program, as `kind_of` has it for an item.
    fn kind_of_parameter(&self, binary: &Binary) -> std::result::Result<Kind, String> {
        let repr = match binary.usage {
            Usage::Binary if self.rules.cuts_binaries => Repr::Binary,
            Usage::Binary => Repr::WholeBinary,
            _ => Repr::Wrapped { is_little: binary.usage == Usage::NativeBinary && self.rules.is_little_endian },
        };
        if binary.picture.category == Category::Alphanumeric {
            return Ok(Kind::Number(Number { repr, digits: Number::digits_held(binary.size as usize), scale: 0, signed: false, signs: Signs::Ascii }));
        }
        self.kind_by_picture(&binary.picture, repr, false, false)
    }
}

//! What a statement evaluates once and one of its receivers can change (`held.rs` and `when.rs` of cobaltite-ir, design/evaluate-when.md).
//!
//! cobaltite-ir puts it into hidden items before the first receiver. Java has no storage for a copy of bytes, so here a number is a local
//! variable, and what is read from a copy is read from the item itself before the first receiver is changed:
//!
//! - [`read_originals`] gives each reading of a copy the place of the item, once for the whole program and before anything looks at it. The
//!   operation which made the copy stays as a mark of where that is.
//! - What a MOVE sends is taken into variables at that mark, as each kind of receiver needs it (`move_kept` in `sent.rs`).
//! - A function whose argument was copied gets one variable with its value ([`Translator::declare_part`]).

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::held::{copied, copied_part, is_held_item, is_sender_copy, located_functions, ARGUMENT_HELD, NUMBER_HELD, RESULT_HELD, SENDER_HELD};
use cobaltite_ir::when::{known, Known, Look, Which};
use cobaltite_ir::{self as ir, Area, End, Expression, Operand, Operation, Part, Place};
use cobaltite_runtime::{Figurative, Kind};

use crate::encoded::quoted_text;
use crate::looks::has_own_looks;
use crate::numbers::{is_scaled, storage, Num, Type, PRIMARY};
use crate::places::{floating_of, number_of};
use crate::syntax::{position, Result};
use crate::Translator;

/// A copy of the bytes of an item.
struct Copied {
    address: usize,
    size: usize,
    /// The operand whose bytes these are, as characters.
    from: Place,
    is_sender: bool,
}

impl Copied {
    fn has(&self, p: &Place) -> bool {
        p.item.is_none() && p.area == Area::Own && !is_held_item(p) && (self.address..self.address + self.size.max(1)).contains(&p.address)
    }

    /// The place in the item of the program which `p` reads in the copy.
    fn original(&self, p: &Place) -> Place {
        let from = &self.from;
        let is_table = !self.is_sender && from.part.is_none() && (from.size != p.size || !p.subscripts.is_empty() || from.cut.is_some() && p.cut.is_none());
        if !is_table {
            // A part with a length was copied alone, and starts at 1 there.
            let part = from.part.clone().or_else(|| p.part.clone());
            return Place { name: p.name.clone(), kind: p.kind.clone(), part, ..from.clone() };
        }
        // The copy of a table with the subscript ALL: the argument keeps its own subscripts.
        let mut original = Place { area: from.area, address: from.address + (p.address - self.address), item: from.item, ..p.clone() };
        for s in &mut original.subscripts {
            if let Some(within) = &mut s.within {
                (within.from, within.to) = (from.address, from.address + self.size);
            }
        }
        original
    }
}

/// Lets each reading of a copy of bytes read the item itself. The operation which makes a copy only marks the place: it sends spaces, so
/// that nothing takes the item for one whose characters are used. Gives, by the address of its copy, each part
/// which can be longer than that, with the size of the copy. A function keeps in `copies` that its arguments were copied.
pub(crate) fn read_originals(l: &mut ir::Program, for_each_place: impl Fn(&mut ir::Program, &mut dyn FnMut(&mut Place)), of_call: impl Fn(&mut Expression, &mut dyn FnMut(&mut Place))) -> HashMap<usize, (Place, usize)> {
    let (mut copies, mut parts) = (Vec::new(), HashMap::new());
    for (o, _) in l.blocks.iter_mut().flat_map(|b| &mut b.operations) {
        for (name, is_sender) in [(SENDER_HELD, true), (ARGUMENT_HELD, false)] {
            if let Some((from, to)) = copied(o, name) {
                copies.push(Copied { address: to.address, size: to.size, from: from.clone(), is_sender });
            }
        }
        if let (Some((part, size)), Some((_, to))) = (copied_part(o), copied(o, SENDER_HELD).or_else(|| copied(o, ARGUMENT_HELD))) {
            parts.insert(to.address, (part.clone(), size));
        }
        if let Operation::Move { from, to } = o {
            if to.first().is_some_and(is_copy) {
                *from = Operand::Figurative(Figurative::Space);
            }
        }
    }
    if copies.is_empty() {
        return parts;
    }
    let mut read = |p: &mut Place| {
        // What a copy was made of can be found by the copy of an argument.
        while let Some(copy) = copies.iter().find(|c| c.has(p)) {
            *p = copy.original(p);
        }
    };
    for_each_place(l, &mut read);
    for (part, _) in parts.values_mut() {
        let mut now = Expression::Item(part.clone());
        of_call(&mut now, &mut read);
        if let Expression::Item(now) = now {
            *part = now;
        }
    }
    parts
}

/// Whether a place is the hidden item with a copy of bytes.
fn is_copy(p: &Place) -> bool {
    is_held_item(p) && (p.name == SENDER_HELD || p.name == ARGUMENT_HELD)
}

/// Whether an operation only marks where bytes were copied.
pub(crate) fn is_mark(o: &Operation) -> bool {
    matches!(o, Operation::Move { to, .. } if to.first().is_some_and(is_copy))
}

/// Whether an operation keeps a number which tells where an operand is, as it is before the statement.
pub(crate) fn is_number_held(o: &Operation) -> bool {
    matches!(o, Operation::Compute { stores, .. } if matches!(&stores[..], [store] if is_held_item(&store.to) && store.to.name == NUMBER_HELD))
}

/// What a MOVE sends to several kinds of receivers, one of which can change it.
pub(crate) struct Kept<'a> {
    /// The line where it is taken.
    pub first: usize,
    /// What the first operation sends, which is not taken before.
    pub from: Option<&'a Operand>,
}

/// Whether an operation keeps something, for the operations after it, which tells where their operands are.
fn is_place_held(o: &Operation) -> bool {
    is_number_held(o) || is_mark(o) && !is_sender_copy(o)
}

/// Whether an operation changes something of the program, of those which a MOVE has.
fn is_changing(o: &Operation) -> bool {
    matches!(o, Operation::Move { .. } | Operation::Compute { .. } | Operation::Point { .. }) && !is_number_held(o) && !is_mark(o)
}

/// The address of the copy of an argument, if the operation marks where that is made.
fn argument_copy(o: &Operation) -> Option<usize> {
    let Operation::Move { to, .. } = o else { return None };
    to.first().filter(|p| is_held_item(p) && p.name == ARGUMENT_HELD).map(|p| p.address)
}

/// The operations of a part of a statement which are written, in the order of the interpreter.
fn written<'a>(part: &[&'a Operation]) -> Vec<&'a Operation> {
    part.iter().copied().filter(|o| !matches!(o, Operation::Shares { .. }) && !ir::is_not_all_digits(o) && !is_mark(o)).collect()
}

/// What the looks before a statement look at.
pub(crate) struct Looks<'a> {
    pub operations: Vec<&'a Operation>,
    pub ends: Vec<&'a End>,
}

impl<'a> Translator<'a> {
    /// All operations of a statement, in parts. After the first part, which is all of it for most, a new one begins where an earlier one has
    /// changed something and a number is kept, or the operands are checked: at a further group of MOVE CORRESPONDING or of SET.
    pub(crate) fn statement_parts(&self, s: &Rc<Tree>) -> Vec<Vec<&'a Operation>> {
        let all = self.operations.get(&crate::key(&position(s))).cloned().unwrap_or_default();
        let mut parts = vec![Vec::new()];
        let mut has_changed = false;
        for o in all {
            let begins = is_place_held(o) || matches!(o, Operation::Shares { pairs, .. } if pairs.iter().all(|p| p.late.is_none()));
            if begins && has_changed && (s.is_node_named("moveStatement") || s.is_node_named("setStatement")) {
                parts.push(Vec::new());
                has_changed = false;
            }
            has_changed |= is_changing(o);
            parts.last_mut().expect("there is one").push(o);
        }
        parts
    }

    /// Whether the statement can keep numbers.
    fn holds(s: &Rc<Tree>) -> bool {
        matches!(s.name().unwrap_or_default(), "moveStatement" | "setStatement" | "stringStatement" | "unstringStatement" | "inspectStatement" | "addStatement" | "subtractStatement" | "initializeStatement")
    }

    /// Before the part `n` of a statement: the looks at its places. Where one of them needs what the part keeps, that is declared first
    /// ([`known`]). All those of INITIALIZE stand behind what it keeps, without
    /// asking for each of its operations, which can be 100000.
    pub(crate) fn begin_part(&mut self, s: &Rc<Tree>, n: usize, part: &[&'a Operation], ends: Vec<&'a End>) -> Result<()> {
        let (held, all_others): (Vec<_>, Vec<_>) = written(part).into_iter().partition(|o| Self::holds(s) && is_number_held(o));
        // Each of the others can have its looks before itself: here stand those of the first one.
        let rest = match has_own_looks(s) {
            true => all_others.iter().copied().take(if self.divides_as_acos(s) { 0 } else { 1 }).collect(),
            false => all_others.clone(),
        };
        self.looked.extend(held.iter().chain(&rest));
        let all = self.operations(s);
        let is_filled = |o: &'a Operation| {
            let number = all.iter().position(|x| std::ptr::eq(*x, o)).expect("it is one of them");
            let mut places = Vec::new();
            crate::data::operation_places(o, &mut places);
            // What a SET sends can be a hidden number itself, and not only have one in its subscript.
            places.iter().any(|p| is_held_item(p) || known(s, &all, number, Which::Sent, p, Look::Place) == Known::Filled)
        };
        // A later part always stands where its places are known.
        let is_initialize = s.is_node_named("initializeStatement");
        if n == 0 && (held.is_empty() || !is_initialize && !all_others.iter().any(|o| is_filled(o))) {
            self.looks_before(s, &Looks { operations: [held, rest].concat(), ends })?;
        } else {
            // The number which a SET sends is taken at a place which the numbers before it tell: each is looked at before its own variable.
            let is_set = s.is_node_named("setStatement");
            if !is_set {
                self.looks_before(s, &Looks { operations: held, ends: Vec::new() })?;
            }
            self.declare_numbers(s, n, is_set)?;
            self.looks_before(s, &Looks { operations: rest, ends })?;
        }
        if !has_own_looks(s) {
            return Ok(());
        }
        self.looks_of_copies(part)?;
        // Those of the others are taken before each of them.
        for (i, o) in all_others.into_iter().enumerate() {
            if self.sends_copy(o) || i == 0 && !self.divides_as_acos(s) {
                self.take_marks(s, o)?;
            }
        }
        Ok(())
    }

    /// Declares the variables of the part `n` of a statement, once.
    pub(crate) fn declare_part(&mut self, s: &Rc<Tree>, n: usize) -> Result<()> {
        self.declare_numbers(s, n, false)
    }

    /// `looks`: with the looks of each number before it.
    fn declare_numbers(&mut self, s: &Rc<Tree>, n: usize, looks: bool) -> Result<()> {
        let at = crate::key(&position(s));
        let is_done = self.held.as_ref().is_some_and(|(statement, done)| *statement == at && *done > n);
        if is_done || !Self::holds(s) {
            return Ok(());
        }
        self.held = Some((at, n + 1));
        let parts = self.statement_parts(s);
        let Some(part) = parts.get(n) else { return Ok(()) };
        for &o in part.iter().filter(|o| is_number_held(o)) {
            let Operation::Compute { value, stores, .. } = o else { unreachable!("it keeps a number") };
            if looks {
                self.looks_before(s, &Looks { operations: vec![o], ends: Vec::new() })?;
            }
            self.declare_number(value, &stores[0].to, s)?;
        }
        // No variable is too short, but the interpreter and compiled programs stop there.
        for o in part.iter().filter(|o| is_mark(o)) {
            let Operation::Move { to, .. } = o else { continue };
            let Some((p, size)) = to.first().and_then(|p| self.program.held_parts.get(&p.address)).cloned() else { continue };
            let Some(Part { start, length: Some(length), width, .. }) = p.part.as_deref() else { continue };
            let (start, length) = (self.integer_of_part(start)?.code, self.integer_of_part(length)?.code);
            self.method.line(format!("Cobol.copyFits({}, {start}, {length}, {});", quoted_text(&p.name), size / width));
        }
        // Behind the numbers, as one can tell where the argument is.
        let made: Vec<usize> = part.iter().filter_map(|o| argument_copy(o)).collect();
        if made.is_empty() {
            return Ok(());
        }
        for f in parts[n..].iter().flatten().copied().flat_map(located_functions) {
            let key = function_key(f);
            // Another part makes the copies of the others.
            if !f.copies.iter().any(|a| made.contains(a)) || self.held_values.contains_key(&key) {
                continue;
            }
            let n = self.number(&Expression::Function(Box::new(f.clone())))?;
            let name = self.method.names.add("value");
            self.method.line(format!("{} {name} = {};", n.kind.name(), n.code));
            self.held_values.insert(key, Num { code: name, precedence: PRIMARY, literal: None, ..n });
        }
        Ok(())
    }

    fn declare_number(&mut self, value: &Expression, to: &Place, s: &Rc<Tree>) -> Result<()> {
        // As `item_held` of cobaltite-ir makes them where the number has room there.
        let is_native = number_of(to).is_some_and(|n| matches!(n.repr, cobaltite_runtime::Repr::Native { .. }) && !is_scaled(&n));
        let mut sent = None;
        let (java, code) = match value {
            // One which can be more than its PICTURE is told if it is no `int`, as everywhere where an `int` is needed.
            _ if is_native => {
                let value = match self.number(value)? {
                    n if n.scale == 0 && (n.kind == Type::Big || matches!(value, Expression::Function(_)) || self.has_filled(value)) => self.integer_of_part(value)?,
                    n => n,
                };
                // The receivers of a SET get what the item can have, and not what the hidden number has room for.
                sent = s.is_node_named("setStatement").then(|| value.clone());
                (value.kind.name().to_string(), value.code)
            }
            Expression::Item(p) if ["moveStatement", "setStatement", "initializeStatement"].iter().any(|n| s.is_node_named(n)) => match number_of(p).map(storage) {
                // The digits which its field has, in the type which the variable has as an item of this kind.
                Some(n) => {
                    let Some((kind, _)) = self.field_type_of(&n, to) else { return self.no(format!("the PICTURE of {}", p.name)) };
                    let digits = self.number(&Expression::Item(Place { kind: Rc::new(Kind::Number(n)), ..p.clone() }))?;
                    let code = match (kind, digits.kind) {
                        (Type::Big, _) => digits.big(),
                        (_, Type::Big) => format!("{}.{}Value()", digits.primary(), kind.name()),
                        (kind, own) if kind < own => format!("({}) {}", kind.name(), digits.primary()),
                        _ => digits.code,
                    };
                    (kind.name().to_string(), code)
                }
                None if floating_of(p).is_some() => ("var".to_string(), self.path(p)?),
                None => return self.no(format!("the PICTURE of {}", p.name)),
            },
            _ => return self.no("a subscript, a position or a length which the statement changes, of an item with P in its PICTURE or with more than 18 digits"),
        };
        let name = self.method.names.add("at");
        self.method.line(format!("{java} {name} = {code};"));
        if let Some(n) = sent {
            self.numbers_sent.insert(to.address, Num { code: name.clone(), precedence: PRIMARY, literal: None, ..n });
        }
        self.temporaries.insert(to.address, name);
        Ok(())
    }

    /// Before the operations of a MOVE: what has no variable in Java.
    pub(crate) fn refuse_unheld(&mut self, all: &[&'a Operation]) -> Result<()> {
        let results = |o: &'a Operation| -> Vec<&'a Place> {
            match o {
                Operation::Move { to, .. } => to.iter().collect(),
                Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
                _ => Vec::new(),
            }
        };
        let targets: Vec<&'a Place> = all.iter().flat_map(|o| results(o)).filter(|p| p.item.is_none() && p.area == Area::Own).collect();
        let has_no_variable = |p: &&&Place| p.name == RESULT_HELD && number_of(p).is_none() && !matches!(&*p.kind, Kind::Text | Kind::RightText);
        if let Some(p) = targets.iter().find(has_no_variable) {
            let receiver = all.iter().find_map(|o| match o {
                Operation::Move { from: Operand::Item(from), to } if from.item.is_none() && from.area == Area::Own && from.address == p.address => to.first(),
                _ => None,
            });
            let name = receiver.map_or("a receiver", |r| r.name.as_str());
            return self.no(format!("MOVE of a function to {name}, which is edited or in floating point, and to RETURN-CODE, which numbers it"));
        }
        Ok(())
    }

    /// The operations of a MOVE which send what was copied before the first of them.
    pub(crate) fn copies_sent(&self, s: &Rc<Tree>) -> Vec<&'a Operation> {
        let mut out = Vec::new();
        if !s.is_node_named("moveStatement") {
            return out;
        }
        let at = |o: &'a Operation| match o {
            Operation::Move { from: Operand::Item(p), .. } if !is_mark(o) => Some((p.area, p.address, p.item)),
            _ => None,
        };
        for part in self.statement_parts(s) {
            let mut all = part.into_iter().skip_while(|o| !is_sender_copy(o)).filter(|o| at(o).is_some());
            let Some(first) = all.next() else { continue };
            out.extend(all.filter(|o| at(o) == at(first)));
        }
        out
    }

    /// The operand which a later operation of the MOVE sends, if it was copied before the first receiver got it.
    pub(crate) fn is_kept(&mut self, from: &'a Operand) -> bool {
        let Some(kept) = &mut self.kept else { return false };
        let Operand::Item(p) = from else { return false };
        match kept.from {
            None => {
                kept.from = Some(from);
                false
            }
            Some(first) => !std::ptr::eq(first, from) && matches!(first, Operand::Item(q) if (q.area, q.address, q.item) == (p.area, p.address, p.item)),
        }
    }
}

/// What a function is known by, with its arguments and the copies of them: one which is evaluated at the turn of a receiver has none.
pub(crate) fn function_key(f: &ir::NumberCall) -> String {
    format!("{:?}", Expression::Function(Box::new(f.clone())))
}

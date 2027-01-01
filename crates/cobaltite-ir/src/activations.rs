//! [MF] References to functions of the user, which `cobaltite_semantics::user_functions` finds (design/mf-user-functions.md).
//!
//! The activation of a statement stands in front of its operations, as that of a section used as a function does ([`crate::sections`]): the
//! arguments by content are put into hidden items, the block ends with [`End::Activate`], and the statement is lowered as if the hidden
//! item with the result stood in the place of the reference.
//!
//! What needs places is refused here, before the run: an operand or a receiver which the function can reach, and a function which can go
//! beyond a parameter; and what a reference can read of the arguments of one before with STICKY-LINKAGE"2", beside anything which can tell
//! the order.

use std::collections::BTreeSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Figurative, Kind};
use cobaltite_semantics as sem;
use sem::user_functions::{alone, is_below, links, links_read, receivers, Activation, Link, Reads, Way, REMEDY};
use sem::Definition;

use crate::length::Length;
use crate::lower::Lowerer;
use crate::operands::{binary, Value};
use crate::reach::Reached;
use crate::syntax::{error, only, parts, position, shortened, unsupported, Part, Result};
use crate::unknown::place_uses;
use crate::{Area, Argument, End, Error, Expression, Operand, Operator, Passing, Place, Program, Unit};

/// What the statement which is lowered has for a reference.
pub(crate) struct Activated {
    /// The hidden item with the result.
    place: Place,
    /// The reference modifier behind the arguments.
    modifier: Option<Rc<Tree>>,
    /// The returning item is a group.
    is_group: bool,
}

/// The key of a prepared and of a live activation: the node of the reference.
pub(crate) type PreparedKey = *const Tree;

/// Two functions whose order no page tells (design/mf-user-functions.md, MUF-277).
pub(crate) fn two_functions(a: &str, b: &str) -> String {
    format!("not supported yet: the functions {a} and {b} in one statement; MOVE the result of the first to an item in a statement before, and use the item")
}

/// The activations of a statement prepared at its start: places, checks and the hidden result, without an operation.
pub(crate) struct Prepared {
    pub(crate) a: Activation,
    reached: Rc<Reached>,
    arguments: Vec<Argument>,
    /// Content arguments in order: the copy, and the argument node which fills it.
    copies: Vec<(Place, Rc<Tree>)>,
    result: Place,
    is_group: bool,
    /// The value which UCA081 accepted for a returning item without one.
    fill: Option<Figurative>,
    /// It stands in a block.
    is_emitted: bool,
}

/// `cobaltite test`: each reference to a function of the user, which a unit test does not take yet.
pub fn in_unit_test(programs: &[Program]) -> Vec<Error> {
    let ends = programs.iter().flat_map(|p| &p.blocks);
    ends.filter_map(|b| match &b.end {
        End::Activate { function, .. } => Some(Error { position: b.end_position.clone(), text: not_yet(function, "in a unit test", "test a program without a reference to it, or run this one with cobaltite run") }),
        _ => None,
    })
    .collect()
}

/// The words of the gate, as in `cobaltite_semantics::user_functions`.
fn not_yet(name: &str, what: &str, remedy: &str) -> String {
    let more = if remedy.is_empty() { String::new() } else { format!("; {remedy}") };
    format!("not supported yet: the function {name} {what}{more}")
}

/// Whether a subscript of `p` is no number.
fn has_computed_subscript(p: &Place) -> bool {
    p.subscripts.iter().any(|s| !matches!(s.value, Expression::Number(_)))
}

impl Lowerer<'_> {
    /// Whether the unit is a function of the user.
    pub(crate) fn is_user_function(&self) -> bool {
        sem::user_functions::is_function(self.program)
    }

    /// Starts a statement: conditions and `EVALUATE` prepare their activations, others run both steps now.
    pub(crate) fn start_activations(&mut self, s: &Rc<Tree>) -> Result<()> {
        match s.name() {
            Some("ifStatement" | "performStatement" | "searchStatement" | "evaluateStatement") => self.prepare_activations(s),
            _ => self.activate(s),
        }
    }

    /// Prepares the activations of `s`: their places, checks and hidden results, without adding an operation.
    pub(crate) fn prepare_activations(&mut self, s: &Rc<Tree>) -> Result<()> {
        let program = self.program;
        let activations: Vec<Activation> = program.activations.iter().filter(|a| Rc::ptr_eq(&a.statement, s)).cloned().collect();
        for a in activations {
            // The function stands in front, or the source is refused (`check.functions.place`).
            let Some(callee) = self.callees.get(&a.function).cloned() else {
                return error(&a.node, format!("internal error: the function {} was not lowered before the unit which refers to it", a.name));
            };
            if self.coverage {
                return error(&a.node, not_yet(&a.name, "with coverage", "run it without coverage"));
            }
            let mut by_reference = Vec::new();
            for argument in a.arguments.iter().filter(|x| x.way == Way::Reference) {
                by_reference.push(self.any_place(&alone(&argument.node), Length::Passed)?);
            }
            for (place, argument) in by_reference.iter().zip(a.arguments.iter().filter(|x| x.way == Way::Reference)) {
                self.check_subscripts_beside(place, &argument.node, &a.name)?;
            }
            let reached = Rc::new(self.reached_by(&a, &by_reference));
            // From left to right (vka1742953022502).
            let mut places = by_reference.into_iter();
            let mut arguments = Vec::new();
            let mut copies = Vec::new();
            for argument in &a.arguments {
                let (place, is_copy) = match argument.way {
                    Way::Reference => (places.next().expect("each has its place"), false),
                    Way::Content => {
                        let parameter = callee.record(argument.parameter, &argument.node, Length::Sent)?;
                        let name = format!("the argument for {} of {}", parameter.name, a.name);
                        let copy = Place { item: None, kind: parameter.kind.clone(), ..self.temporary(&name, parameter.size, crate::lower::Lifetime::Statement) };
                        copies.push((copy.clone(), argument.node.clone()));
                        (copy, true)
                    }
                };
                arguments.push(Argument { length: crate::ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Reference, is_copy, null: false, below_01: false });
            }
            let Some(returning) = callee.returning else { return unsupported(&a.node) };
            let is_group = callee.program.items[returning].is_group();
            let returning = callee.record(returning, &a.node, Length::Sent)?;
            let result = Place { item: None, kind: returning.kind.clone(), ..self.temporary(&a.name, returning.size, crate::lower::Lifetime::Statement) };
            // With a level which accepts the point the item has a value from the start; else each look at it before the function gave it
            // one is refused where it is.
            let place = format!("not supported: the returning item {} of the function {}, which can be without a value", returning.name, a.name);
            let fill = match self.decide("UCA081", &place).is_ok() {
                true => Some(if matches!(&*result.kind, Kind::Number(_)) { Figurative::Zero } else { Figurative::Space }),
                false => None,
            };
            // The statement can lower its operands and conditions before the activation is reached.
            self.activated.insert(Rc::as_ptr(&a.node), Activated { place: result.clone(), modifier: a.modifier.clone(), is_group });
            self.prepared.insert(Rc::as_ptr(&a.node), Prepared { a, reached, arguments, copies, result, is_group, fill, is_emitted: false });
        }
        Ok(())
    }

    /// Emits a prepared activation in the block where it is reached. `own`: what is written beside it. `outside`: what the page
    /// inserts or reads again there, which only matters for a function which does more than compute its result.
    pub(crate) fn emit_activation(&mut self, key: PreparedKey, own: &[Rc<Tree>], outside: &[Rc<Tree>], node: &Rc<Tree>) -> Result<()> {
        let Some(p) = self.prepared.get_mut(&key) else {
            return error(node, "internal error: an activation which was not prepared for its statement");
        };
        p.is_emitted = true;
        let a = p.a.clone();
        let reached = p.reached.clone();
        let arguments = p.arguments.clone();
        let copies = p.copies.clone();
        let result = p.result.clone();
        let is_group = p.is_group;
        let fill = p.fill.clone();
        self.check_beside(own, &a, &receivers(&a.statement), &reached)?;
        if !a.computes_only {
            self.check_beside(outside, &a, &receivers(&a.statement), &reached)?;
        }
        self.check_links_beside(&own.iter().chain(outside).cloned().collect::<Vec<_>>(), &a, node)?;
        // From left to right (vka1742953022502).
        for (copy, argument) in &copies {
            self.fill_argument(copy.clone(), argument, &a.statement)?;
        }
        if let Some(value) = fill {
            self.move_to(Operand::Figurative(value), vec![(result.clone(), a.node.clone())], &a.statement)?;
        }
        let then = self.block();
        self.end(End::Activate { function: a.name.clone(), arguments, result: result.clone(), then }, node, then);
        self.activated.insert(Rc::as_ptr(&a.node), Activated { place: result, modifier: a.modifier.clone(), is_group });
        Ok(())
    }

    /// The activation of the function which `s` refers to, in front of the operations of `s` (statements other than conditions and
    /// `EVALUATE`).
    pub(crate) fn activate(&mut self, s: &Rc<Tree>) -> Result<()> {
        self.prepare_activations(s)?;
        let keys: Vec<PreparedKey> = self
            .program
            .activations
            .iter()
            .filter(|a| Rc::ptr_eq(&a.statement, s) && self.prepared.contains_key(&(Rc::as_ptr(&a.node) as PreparedKey)))
            .map(|a| Rc::as_ptr(&a.node) as PreparedKey)
            .collect();
        for key in keys {
            self.emit_activation(key, std::slice::from_ref(s), &[], s)?;
        }
        Ok(())
    }

    pub(crate) fn computes_only(&self, key: PreparedKey) -> bool {
        self.prepared.get(&key).is_some_and(|p| p.a.computes_only)
    }

    /// The first activation below these nodes, in source order, whose function does more than compute its result.
    pub(crate) fn impure_under(&self, nodes: &[Rc<Tree>]) -> Option<PreparedKey> {
        self.prepared_under(nodes).find(|&key| !self.computes_only(key))
    }

    /// The same, also one which gives an argument that a reference in `read` leaves out: whether it was activated can be seen there.
    pub(crate) fn impure_or_kept_under(&self, nodes: &[Rc<Tree>], read: &BTreeSet<Link>) -> Option<PreparedKey> {
        let is_kept = |key: &PreparedKey| self.prepared.get(key).is_some_and(|p| !links(self.model, &p.a).writes.is_disjoint(read));
        self.prepared_under(nodes).find(|key| !self.computes_only(*key) || !read.is_empty() && is_kept(key))
    }

    pub(crate) fn prepared_name(&self, key: PreparedKey) -> String {
        self.prepared.get(&key).map_or_else(String::new, |p| p.a.name.clone())
    }

    /// Each prepared activation of a statement has to stand in a block, else its result would be read without one.
    pub(crate) fn all_emitted(&self, s: &Rc<Tree>) -> Result<()> {
        match self.prepared.values().find(|p| !p.is_emitted) {
            Some(p) => error(s, format!("internal error: the function {} is not activated in its statement", p.a.name)),
            None => Ok(()),
        }
    }

    /// The prepared activations below these nodes, in source order.
    pub(crate) fn prepared_under(&self, roots: &[Rc<Tree>]) -> std::vec::IntoIter<PreparedKey> {
        let keys: Vec<PreparedKey> = self
            .program
            .activations
            .iter()
            .filter(|a| self.prepared.contains_key(&(Rc::as_ptr(&a.node) as PreparedKey)) && roots.iter().any(|r| is_below(&a.node, r)))
            .map(|a| Rc::as_ptr(&a.node) as PreparedKey)
            .collect();
        keys.into_iter()
    }

    /// An argument by content: the copy gets it as by COMPUTE without ROUNDED, or as by MOVE (HRLHLHPDF620S005).
    fn fill_argument(&mut self, to: Place, node: &Rc<Tree>, s: &Rc<Tree>) -> Result<()> {
        if matches!(&*to.kind, Kind::Number(_)) {
            return self.compute_into(to, s, |l| l.number_of_argument(node));
        }
        let Value::Operand(from) = self.value_of(node)? else { return unsupported(node) };
        self.move_to(from, vec![(to, node.clone())], s)
    }

    /// The number which an argument is. `X - 1` in the place of a subscript is an expression there.
    fn number_of_argument(&self, node: &Rc<Tree>) -> Result<Expression> {
        if !node.is_node_named("subscript") {
            return self.raw(&only(node)?);
        }
        match parts(&*only(node)?).as_slice() {
            [Part::Node(n)] => self.raw(n),
            [Part::Node(a), Part::Word(w), Part::Node(b)] if w == "+" => Ok(binary(Operator::Add, self.raw(a)?, self.raw(b)?)),
            [Part::Node(a), Part::Word(w), Part::Node(b)] if w == "-" => Ok(binary(Operator::Subtract, self.raw(a)?, self.raw(b)?)),
            _ => unsupported(node),
        }
    }

    /// The item which stands for a reference in the statement, if `node` is one, with the part which its modifier takes.
    pub(crate) fn activated_place(&self, node: &Rc<Tree>) -> Option<Result<Place>> {
        if self.activated.is_empty() {
            return None;
        }
        let mut n = node.clone();
        loop {
            if let Some(Activated { place, modifier, is_group: _ }) = self.activated.get(&Rc::as_ptr(&n)) {
                return Some(match modifier {
                    Some(m) => self.with_part(place.clone(), m),
                    None => Ok(place.clone()),
                });
            }
            let inner = match n.name()? {
                "identifier" | "identifier_format1" | "identifier_format2" | "conditionName" | "argument" | "operand" | "sending" | "identifierAtom" => {
                    n.children().into_iter().find(|c| c.is_node() && !c.is_node_named("referenceModifier"))?
                }
                _ => return None,
            };
            n = inner;
        }
    }

    /// Whether the returning item is a group, if `p` is the whole result of a function of the user in the statement which is lowered: a hidden item
    /// does not tell it. `None` for every other place.
    pub(crate) fn result_is_group(&self, p: &Place) -> Option<bool> {
        if p.item.is_some() || p.area != Area::Own || p.part.is_some() {
            return None;
        }
        self.activated.values().find(|a| a.place.address == p.address).map(|a| a.is_group)
    }

    /// What a refusal of the number of a function among characters adds in a statement with a function of the user: the way out. A
    /// number with decimals goes to characters from a numeric-edited item only (HRLHLHPDFA02).
    pub(crate) fn remedy_beside_activation(&self) -> String {
        if self.activated.is_empty() { String::new() } else { "; MOVE its result to a numeric item, for decimals to a numeric-edited one, in a statement before, and use the item".into() }
    }

    // -- what the function can reach -------------------------------------------

    /// Refuses what stands beside the reference and what the function can reach: it is not told whether the statement takes its value before
    /// the function or after it. The arguments themselves are fixed when they are evaluated. `scope`: the nodes to look at, of one of the
    /// two lists of [`Self::emit_activation`]: what is written beside the reference, or what the page inserts or reads again.
    fn check_beside(&self, scope: &[Rc<Tree>], a: &Activation, receivers: &[(Rc<Tree>, bool)], reached: &Reached) -> Result<()> {
        for root in scope {
            self.check_beside_in(root, a, receivers, reached)?;
        }
        Ok(())
    }

    fn check_beside_in(&self, node: &Rc<Tree>, a: &Activation, receivers: &[(Rc<Tree>, bool)], reached: &Reached) -> Result<()> {
        if Rc::ptr_eq(node, &a.node) {
            for m in node.children_named("referenceModifier") {
                self.check_beside_in(&m, a, receivers, reached)?;
            }
            return Ok(());
        }
        for c in node.children().iter().filter(|c| c.is_node()) {
            if Rc::ptr_eq(c, &a.node) {
                for m in c.children_named("referenceModifier") {
                    self.check_beside_in(&m, a, receivers, reached)?;
                }
                continue;
            }
            if c.name().is_some_and(|n| n == "statement" || n == "nestedStatements" || n.ends_with("Statement")) {
                continue;
            }
            if let Some((_, is_operand)) = receivers.iter().find(|(r, _)| Rc::ptr_eq(r, c)) {
                self.check_receiver_beside(c, *is_operand, a, reached)?;
                continue;
            }
            // The name of another reference is no operand; its arguments are.
            let is_name = (c.is_node_named("identifier") || c.is_node_named("qualifiedDataName")) && !self.prepared.values().any(|p| is_below(&p.a.node, c)) && !is_below(&a.node, c);
            // A condition-name stands for its item, and a switch is what a program which is called can set.
            let condition = if is_name { self.condition_name(c) } else { None };
            if is_name && a.can_call && self.switch_condition(c)?.is_some() {
                return error(c, not_yet(&a.name, &format!("can change the operand {} beside it", shortened(c)), REMEDY));
            }
            let place = match is_name {
                true if condition.is_some() => Some(self.conditional_variable(c, condition.expect("asked"), Length::Sent)?),
                true if self.is_item(c) => Some(self.any_place(c, Length::Sent)?),
                // An index or a register, which only what is called can change. A name without a place has none.
                true if a.can_call && self.section_value(c).is_none() => self.any_place(c, Length::Sent).ok(),
                _ => None,
            };
            let Some(place) = place else {
                self.check_beside_in(c, a, receivers, reached)?;
                continue;
            };
            self.check_subscripts_beside(&place, c, &a.name)?;
            if let Some(used) = place_uses(&place).into_iter().find(|u| self.is_reached(u, reached)) {
                let name = if std::ptr::eq(used, &place) { shortened(c) } else { used.name.clone() };
                return error(c, not_yet(&a.name, &format!("can change the operand {name} beside it"), REMEDY));
            }
        }
        Ok(())
    }

    /// The same of a receiver: one which is only stored into gets its value after the function came back, but where it is has to be the same.
    fn check_receiver_beside(&self, node: &Rc<Tree>, is_operand: bool, a: &Activation, by: &Reached) -> Result<()> {
        let place = self.any_place(node, Length::Sent)?;
        self.check_subscripts_beside(&place, node, &a.name)?;
        let receiver = shortened(node);
        let mut reached = place_uses(&place).into_iter().filter(|u| (is_operand || !std::ptr::eq(*u, &place)) && self.is_reached(u, by));
        if let Some(used) = reached.next() {
            let what = match std::ptr::eq(used, &place) {
                true => format!("can change the receiver {receiver}, which is an operand too"),
                false => format!("can change {}, which tells where the receiver {receiver} is", used.name),
            };
            return error(node, not_yet(&a.name, &what, REMEDY));
        }
        Ok(())
    }

    /// Refuses `a` beside what a link of STICKY-LINKAGE"2" can tie it to: a parameter which is left out is still the argument of a reference
    /// before (HRCDRHCDIR6S), which nothing in the statement names (design/mf-user-functions.md, "Functions beside operands and each other",
    /// rule 3). `nodes`: what stands beside `a`, what the page inserts or reads again there included.
    fn check_links_beside(&self, nodes: &[Rc<Tree>], a: &Activation, node: &Rc<Tree>) -> Result<()> {
        let mine = links(self.model, a);
        // The page evaluates what stands in an argument first.
        let is_apart = |o: &Activation| !is_below(&o.node, &a.node) && !is_below(&a.node, &o.node);
        let others: Vec<&Activation> = self.prepared_under(nodes).filter_map(|key| self.prepared.get(&key)).map(|p| &p.a).filter(|o| is_apart(o)).collect();
        if let Some(reads) = mine.reads {
            if let Some(o) = others.first() {
                return error(&o.node, self.reads_beside(a, reads, &o.node));
            }
            if !a.computes_only {
                for root in nodes {
                    if let Some((at, name)) = self.item_beside(root, a)? {
                        return error(&at, self.reads_beside_name(a, reads, &name));
                    }
                }
            }
        }
        for o in others {
            let theirs = links(self.model, o);
            if let Some(reads) = theirs.reads {
                return error(&o.node, self.reads_beside(o, reads, &a.node));
            }
            // Which of the two stays the argument of a later reference depends on their order.
            if !mine.writes.is_disjoint(&theirs.writes) && links_read(self.model).iter().any(|l| mine.writes.contains(l) && theirs.writes.contains(l)) {
                let at = |x: &Activation| self.program.activations.iter().position(|y| Rc::ptr_eq(&x.node, &y.node));
                let (first, second) = if at(a) < at(o) { (a, o) } else { (o, a) };
                return error(node, two_functions(&first.name, &second.name));
            }
        }
        Ok(())
    }

    fn reads_beside(&self, a: &Activation, reads: Reads, beside: &Rc<Tree>) -> String {
        self.reads_beside_name(a, reads, &shortened(beside))
    }

    /// The words for a reference which can read a link.
    fn reads_beside_name(&self, a: &Activation, reads: Reads, beside: &str) -> String {
        match reads {
            Reads::LeftOut((function, parameter)) => {
                let f = &self.model.programs[function];
                let q = f.items[parameter].name.clone().unwrap_or_default().to_uppercase();
                let what = format!("beside {beside}, as the argument for {q} of {} is left out there and is that of a reference before with STICKY-LINKAGE\"2\"", f.name.to_uppercase());
                not_yet(&a.name, &what, &format!("give the argument, or {REMEDY}"))
            }
            Reads::Calls => {
                let what = format!("beside {beside}, as it calls a program, which can use the argument of a reference before with STICKY-LINKAGE\"2\"");
                not_yet(&a.name, &what, REMEDY)
            }
        }
    }

    /// The first item which stands below `node` beside `a`, and its name: each identifier but a constant. The arguments of `a` are none, and
    /// of a receiver which is only stored into what tells where it is.
    fn item_beside(&self, node: &Rc<Tree>, a: &Activation) -> Result<Option<(Rc<Tree>, String)>> {
        if Rc::ptr_eq(node, &a.node) {
            for m in node.children_named("referenceModifier") {
                if let Some(found) = self.item_beside(&m, a)? {
                    return Ok(Some(found));
                }
            }
            return Ok(None);
        }
        if let Some((_, is_operand)) = receivers(&a.statement).iter().find(|(r, _)| Rc::ptr_eq(r, node)) {
            if *is_operand {
                return Ok(Some((node.clone(), shortened(node))));
            }
            let place = self.any_place(node, Length::Sent)?;
            let used = place_uses(&place).into_iter().find(|u| !std::ptr::eq(*u, &place)).map(|u| u.name.clone());
            return Ok(used.map(|name| (node.clone(), name)));
        }
        let is_identifier = node.is_node_named("identifier") || node.is_node_named("qualifiedDataName");
        let has_function = is_below(&a.node, node) || node.has_child("identifier_format1") || node.has_child("functionWithoutKeyword");
        if is_identifier && !has_function {
            let is_constant = self.name(node).is_ok_and(|n| matches!(self.resolved(&n.node), Ok(Some(t)) if matches!(t.definition, Definition::Constant(_))));
            return Ok((!is_constant).then(|| (node.clone(), shortened(node))));
        }
        for c in node.children().iter().filter(|c| c.is_node()) {
            if c.name().is_some_and(|n| n == "statement" || n == "nestedStatements" || n.ends_with("Statement")) {
                continue;
            }
            if let Some(found) = self.item_beside(c, a)? {
                return Ok(Some(found));
            }
        }
        Ok(None)
    }

    /// Whether an identifier is an item. An index, a constant, a condition-name and a register are nothing which a function without a CALL can change.
    fn is_item(&self, node: &Rc<Tree>) -> bool {
        let Ok(name) = self.name(node) else { return false };
        matches!(self.resolved(&name.node), Ok(Some(t)) if matches!(t.definition, Definition::Item(_)))
    }

    // -- what goes beyond an item ----------------------------------------------

    /// Whether nothing checks where a subscript goes, nor cuts it (HRCDRHCDIR1H, HRCDRHCDIR1I).
    fn has_free_subscripts(&self) -> bool {
        let settings = &self.program.settings;
        settings.rules.composite_subscripts == Some(true) && !settings.checks_bounds && !settings.cuts_subscripts
    }

    /// With NOBOUND and NOBOUNDOPT an operand of the statement can be another storage than its table shows.
    fn check_subscripts_beside(&self, place: &Place, node: &Rc<Tree>, function: &str) -> Result<()> {
        if self.has_free_subscripts() && place_uses(place).into_iter().any(has_computed_subscript) {
            let what = format!("beside {}, whose subscript is not checked with NOBOUNDOPT", shortened(node));
            return error(node, not_yet(function, &what, "give BOUND"));
        }
        Ok(())
    }

    /// In a function: a table on a parameter whose subscript is not checked can go on in the storage behind the argument (HRLHLHEXAM04).
    /// `name` is the name of the item, `area` that of its record.
    pub(crate) fn check_table_of_function(&self, area: &Area, subscripts: &[Expression], name: &Tree) -> Result<()> {
        let is_own = matches!(area, Area::Own | Area::External(_));
        if is_own || !self.is_user_function() || !self.has_free_subscripts() || subscripts.iter().all(|s| matches!(s, Expression::Number(_))) {
            return Ok(());
        }
        let written = name.parent().filter(|p| p.is_node_named("qualifiedDataName")).map_or_else(|| shortened(name), |p| shortened(&p));
        let what = format!("has {written}, whose subscript is not checked with NOBOUNDOPT");
        error(name, not_yet(&self.program.name, &what, "give BOUND in front of the function"))
    }

    /// In a function: a part of a LINKAGE item which can end behind it, `m`. From 3.0 on SSRANGE"2" checks its end; before, a table does,
    /// whose subscript is checked (HRCDRHCDIR6Q, the point UDI073).
    pub(crate) fn check_part_of_function(&self, item: &str, m: &Rc<Tree>) -> Result<()> {
        if !self.is_user_function() {
            return Ok(());
        }
        let written = m.parent().map_or_else(|| shortened(m), |p| shortened(&p));
        let remedy = match self.program.settings.rules.dialect().ssrange_2_checks_parts {
            false => format!("a table which redefines {item}, 01 V REDEFINES {item} with 05 C PIC X OCCURS, has the characters as C (I)"),
            true => "with SSRANGE\"2\" in the function its end is checked".into(),
        };
        error(m, not_yet(&self.program.name, &format!("has {written}, which can go beyond {item}"), &remedy))
    }

    /// The errors of all programs of a source with one which is told of its functions: nothing else which lowering would tell of it is
    /// about the source as it is meant, as a reference which is not taken is a data name with subscripts to the parser.
    pub(crate) fn of_functions(model: &sem::Model) -> Option<Vec<Error>> {
        let of_gate = |text: &str| text.starts_with("not supported yet: the function");
        let ids = [sem::ids::FUNCTIONS_NAME, sem::ids::FUNCTIONS_HEADER, sem::ids::FUNCTIONS_ARGUMENT, sem::ids::FUNCTIONS_PLACE];
        let is_told = model.programs.iter().any(|p| p.issues.iter().any(|i| ids.contains(&i.id)) || p.refused.iter().any(|(_, text)| of_gate(text)));
        if !is_told {
            return None;
        }
        let mut out: Vec<Error> = Vec::new();
        for p in &model.programs {
            let refused = p.refused.iter().map(|(node, text)| Error { position: position(node), text: text.clone() });
            let sure = p.issues.iter().filter(|i| i.certainty == sem::Certainty::Sure).map(|i| Error { position: position(&i.node), text: i.text.clone() });
            for e in refused.chain(sure) {
                if !out.contains(&e) {
                    out.push(e);
                }
            }
        }
        Some(out)
    }
}

/// The programs of the model which are lowered, in the order in which the lowering gives them: none for the prototypes of Micro Focus, and the
/// functions of the user behind the programs.
pub fn lowered_order(model: &sem::Model) -> Vec<usize> {
    let is_function = |i: &usize| sem::user_functions::is_function(&model.programs[*i]);
    let all = || (0..model.programs.len()).filter(|&i| !model.programs[i].is_prototype());
    all().filter(|i| !is_function(i)).chain(all().filter(is_function)).collect()
}

/// Puts the functions of the user behind the programs, so that the first program starts the run: `places` has where each program of the
/// model is in `programs`.
pub(crate) fn behind_programs(programs: Vec<Program>, places: &mut [Option<usize>]) -> Vec<Program> {
    let is_function = |p: &Program| matches!(p.unit, Unit::Function);
    let mut order: Vec<usize> = (0..programs.len()).filter(|&i| !is_function(&programs[i])).collect();
    order.extend((0..programs.len()).filter(|&i| is_function(&programs[i])));
    for place in places.iter_mut().flatten() {
        *place = order.iter().position(|i| i == place).expect("each is there once");
    }
    let mut all: Vec<Option<Program>> = programs.into_iter().map(Some).collect();
    order.into_iter().map(|i| all[i].take().expect("each is taken once")).collect()
}

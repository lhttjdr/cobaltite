//! [MF] Bit data items: USAGE BIT (HRLHLHPDF40Q) and bit groups (HRLHLHPDF40V), whose places are bits.
//!
//! They are executed in VALUE, MOVE, INITIALIZE, DISPLAY, condition-names, relation conditions with equal and not equal, and in
//! the boolean expressions of `booleans.rs`.
//! Only the functions here give a place as bits ([`Lowerer::bits_place`]); everywhere else [`Lowerer::kind_of`] refuses the
//! item, so that no statement takes the bytes which have its bits for the item.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{charset, move_to, Bits};
use cobaltite_semantics::{self as sem, Category, Definition, ItemId, Target, Usage};

use crate::booleans::{is_boolean_call, positions, Positions};
use crate::initialize::Step;
use crate::length::Length;
use crate::lower::{source_of, Lowerer};
use crate::national::DbcsLiteral;
use crate::operands::{unquoted, Value};
use crate::syntax::{error, nodes, only, shortened, text_of, unsupported, upper, Result};
use crate::*;

/// What a VALUE clause gives an occurrence of a bit data item or bit group: its address, its bits there, and the value.
pub(crate) type BitValue = (usize, Bits, Operand);

/// Where they are executed.
pub(crate) const EXECUTED: &str = "VALUE, MOVE, INITIALIZE, DISPLAY, COMPUTE, EVALUATE, boolean expressions, INTEGER-OF-BOOLEAN, condition-names and \
                                   conditions with = and NOT = yet";

/// INITIALIZE makes no more than so many of them.
const MOST_MOVES: usize = 100_000;

/// Why a b"" literal is refused where a boolean one is needed.
const BINARY_IS_A_NUMBER: &str =
    "as a number, which it is without BINLIT\"BOOLEAN\" or an item of PICTURE 1 before it, and after BINLIT\"NUMERIC\" (GUID-9B910ADC)";

impl Lowerer<'_> {
    // -- which items they are ------------------------------------------------

    /// Whether an item of this program is a bit data item or a bit group.
    pub(crate) fn is_bits(&self, id: ItemId) -> bool {
        let item = &self.program.items[id];
        let has_bits = if item.is_group() { item.bit_group } else { item.usage == Usage::Bit };
        has_bits && item.renames.is_none() && self.program.settings.rules.has_micro_focus_bits()
    }

    /// The first bit data item in `id`, or itself.
    pub(crate) fn bits_in(&self, id: ItemId) -> Option<ItemId> {
        let mut todo = vec![id];
        while let Some(i) = todo.pop() {
            if self.is_bits(i) && !self.program.items[i].is_group() {
                return Some(i);
            }
            todo.extend(self.program.items[i].children.iter().rev());
        }
        None
    }

    fn name_of_item(&self, id: ItemId) -> &str {
        self.program.items[id].name.as_deref().unwrap_or("FILLER")
    }

    /// Why a bit data item or bit group is refused where none of the functions here takes it.
    pub(crate) fn bits_not_here(&self, id: ItemId) -> String {
        let what = if self.program.items[id].is_group() { "is a bit group (HRLHLHPDF40V)" } else { "has USAGE BIT (HRLHLHPDF40Q)" };
        format!(
            "not supported: {} here, as it {what}, and Cobaltite executes bit data items only in {EXECUTED}",
            self.name_of_item(id)
        )
    }

    /// Why a record with the bit data item `id` in it, or itself, is refused if one of them has JUSTIFIED.
    pub(crate) fn justified_bits(&self, id: ItemId) -> Option<String> {
        let item = &self.program.items[id];
        if self.is_bits(id) && item.justified {
            return Some(format!("{} has USAGE BIT, and JUSTIFIED cannot be specified for a boolean data item (GUID-653C3E8B)", self.name_of_item(id)));
        }
        item.children.iter().find_map(|&c| self.justified_bits(c))
    }

    /// Why a level 66 which starts or ends with a bit data item or bit group is refused: its bytes can have bits of others.
    pub(crate) fn bits_renamed(&self, (first, last): (ItemId, ItemId)) -> Option<String> {
        let id = [first, last].into_iter().find(|&i| self.is_bits(i))?;
        Some(format!("starts or ends with the bit data item {}, whose bytes can have bits of other items (HHPFCHPERF1K)", self.name_of_item(id)))
    }

    /// The bits of one occurrence, in the bytes of its layout.
    pub(crate) fn bits_of(&self, id: ItemId, node: &Tree) -> Result<Bits> {
        match self.layout(id, node)?.bits {
            Some(b) => Ok(Bits { first: b.first, length: b.length }),
            None => error(node, format!("which bits {} has is not known", self.name_of_item(id))),
        }
    }

    // -- places and literals ---------------------------------------------------

    /// The place of a bit data item or bit group which `node` names, as bits; `None` if it is something else.
    pub(crate) fn bits_place(&self, node: &Rc<Tree>) -> Result<Option<Place>> {
        if !self.program.settings.rules.has_micro_focus_bits() {
            return Ok(None);
        }
        let mut named = node.clone();
        while matches!(named.name(), Some("operand" | "sending" | "identifierAtom" | "numericAtom" | "arithmeticExpression")) {
            let Ok(inner) = only(&named) else { return Ok(None) };
            named = inner;
        }
        // What is no name, or no known one, is told where other operands are lowered.
        let Ok(name) = self.name(&named) else { return Ok(None) };
        let Ok(Some(Target { program, definition: Definition::Item(id) })) = self.resolved(&name.node) else { return Ok(None) };
        if !self.around(program).is_some_and(|(_, there)| there.is_bits(id)) {
            return Ok(None);
        }
        if let Some(part) = &name.modifier {
            return error(part, format!("{} is a bit data item, which cannot have reference modification (GUID-653C3E8B)", upper(&name.node)));
        }
        let place = self.bits_place_of(program, id, &name.node, self.subscripts(&name.subscripts)?)?;
        self.dereferenced_place(place, &name.node).map(Some)
    }

    /// The same for the bit item `id` of this program or one around it, by the name at `name`.
    pub(crate) fn bits_place_of(&self, program: sem::ProgramId, id: ItemId, name: &Tree, subscripts: Vec<Expression>) -> Result<Place> {
        let Some((_, there)) = self.around(program) else { return unsupported(name) };
        there.bits_shown.set(Some(id));
        let place = self.place_in(Some(Target { program, definition: Definition::Item(id) }), name, subscripts, Length::Sent);
        there.bits_shown.set(None);
        let place = place?;
        if place.varies() {
            return error(name, format!("not supported: {}, a bit data item whose place depends on an OCCURS DEPENDING ON", place.name));
        }
        Ok(place)
    }

    /// The item of a level 88, if that is a bit data item or bit group, with the subscripts given to the condition-name.
    pub(crate) fn conditional_bits(&self, node: &Rc<Tree>, (program, condition): (sem::ProgramId, usize)) -> Result<Option<Place>> {
        let Some((_, there)) = self.around(program) else { return Ok(None) };
        let id = there.program.conditions[condition].item;
        if !there.is_bits(id) {
            return Ok(None);
        }
        let name = self.name(node)?;
        if name.modifier.is_some() {
            return unsupported(node);
        }
        self.bits_place_of(program, id, &name.node, self.subscripts(&name.subscripts)?).map(Some)
    }

    /// Whether the b"" literal which `node` is, or has, is a boolean one, see `sem::Program::boolean_literals`.
    pub(crate) fn is_boolean_literal(&self, node: &Tree) -> bool {
        let boolean = &self.program.boolean_literals;
        !boolean.is_empty() && (boolean.contains(&(node as *const Tree as usize)) || node.children().iter().any(|c| c.is_node() && self.is_boolean_literal(c)))
    }

    /// The digits of the b"" literal which `node` is, or of the one which is the value of the constant which it names, where that is
    /// a number and no boolean (BINLIT, GUID-9B910ADC).
    pub(crate) fn binary_digits(&self, node: &Rc<Tree>) -> Result<Option<String>> {
        if !self.program.settings.rules.has_micro_focus_bits() {
            return Ok(None);
        }
        let written = |text: &str| text.trim().to_uppercase().strip_prefix('B').and_then(unquoted).map(Option::unwrap_or_default);
        let text = text_of(node);
        if let Some(digits) = written(&text) {
            return Ok(Some(digits).filter(|_| !self.is_boolean_literal(node)));
        }
        let is_word = !text.trim().is_empty() && text.trim().chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
        if !is_word || !matches!(node.name(), Some("identifier" | "conditionName" | "identifierAtom" | "numericAtom" | "name" | "integer" | "numeric" | "operand" | "arithmeticExpression")) {
            return Ok(None);
        }
        let mut identifier = node.clone();
        while !identifier.is_node_named("identifier") {
            let [one] = &nodes(&identifier)[..] else { return Ok(None) };
            identifier = one.clone();
        }
        // LINAGE-COUNTER and SELF have no name of data, and so are no constant.
        let Ok(name) = self.name(&identifier) else { return Ok(None) };
        let Some(Target { program, definition: Definition::Constant(i) }) = self.resolved(&name.node)? else { return Ok(None) };
        let Some((_, there)) = self.around(program) else { return Ok(None) };
        let constant = &there.program.constants[i];
        Ok(written(&constant.value).filter(|_| !there.is_boolean_literal(&constant.node)))
    }

    /// [MF] The number which `node` is as a b"" literal: "NUMERIC", the default of BINLIT, treats them as numeric (GUID-9B910ADC), and
    /// their digits are those in base 2, as `b"101010"` is the 42 of `h"2a"` (GUID-B2EFD991). Only for a place where the size of
    /// the number as characters does not count: no page tells it, nor the most digits, the point UDI083. H"" has at most 16
    /// hexadecimal digits, 64 binary ones (HRLHLHCLANU014F002).
    pub(crate) fn binary_number(&self, node: &Rc<Tree>) -> Result<Option<Operand>> {
        let Some(digits) = self.binary_digits(node)? else { return Ok(None) };
        if digits.is_empty() || !digits.bytes().all(|c| matches!(c, b'0' | b'1')) {
            return error(node, format!("{} is no binary literal, which has only the digits 0 and 1 (GUID-9B910ADC)", shortened(node)));
        }
        if digits.len() > 64 {
            return self.binary_size_untold(node, &format!("it has {} digits, and H\"\" has at most 64 binary ones (HRLHLHCLANU014F002)", digits.len()));
        }
        let n = u64::from_str_radix(&digits, 2).expect("at most 64 digits 0 and 1");
        Ok(Some(Operand::Number(Decimal::new(n.into(), 0), n.to_string().len() as u32)))
    }

    /// Refuses a b"" literal which is a number, for the point UDI083, which no level accepts.
    pub(crate) fn binary_size_untold<T>(&self, node: &Tree, why: &str) -> Result<T> {
        let place = format!("not supported: {} as a number here, as {why}", shortened(node));
        match self.decide("UDI083", &place) {
            Err(text) => error(node, text),
            Ok(value) => unreachable!("UDI083 has no value, so the registry accepts none: {value}"),
        }
    }

    /// [`Self::value`] where a number is needed, also a b"" literal which is one.
    pub(crate) fn number_value(&self, node: &Rc<Tree>) -> Result<Value> {
        match self.binary_number(node)? {
            Some(number) => Ok(Value::Operand(number)),
            None => self.value(node),
        }
    }

    /// [`Self::value_or_dbcs_literal`] of an operand which is compared, or is moved: also a b"" literal which is a number, which
    /// the caller has to check with [`Self::takes_binary`].
    pub(crate) fn compared_value(&self, node: &Rc<Tree>) -> Result<(Value, DbcsLiteral)> {
        match self.binary_number(node)? {
            Some(number) => Ok((Value::Operand(number), DbcsLiteral::Binary)),
            None => self.value_or_dbcs_literal(node),
        }
    }

    /// Refuses a comparison of a b"" literal which is a number with what is none.
    pub(crate) fn takes_binary(&self, a: &(Value, DbcsLiteral), b: &(Value, DbcsLiteral), node: &Tree) -> Result<()> {
        for (one, other) in [(a, b), (b, a)] {
            if one.1 != DbcsLiteral::Binary {
                continue;
            }
            match &other.0 {
                Value::Expression(_) | Value::Operand(Operand::Number(..) | Operand::Figurative(Figurative::Zero)) => {}
                Value::Operand(Operand::Item(p)) if matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_)) => {}
                Value::Operand(Operand::Item(p)) if matches!(&*p.kind, Kind::ExternalFloat(_)) => {
                    return error(node, format!("not yet: comparison with the external floating-point item {}: {}", p.name, crate::external_float::COMPARISON));
                }
                Value::Operand(Operand::Item(p)) if matches!(&*p.kind, Kind::Bits(_)) => {
                    return error(node, format!("not supported: comparing {} with a b\"\" literal {BINARY_IS_A_NUMBER}", p.name));
                }
                _ if other.1 == DbcsLiteral::Boolean => return error(node, format!("not supported: comparing a boolean literal with a b\"\" literal {BINARY_IS_A_NUMBER}")),
                _ => return self.binary_size_untold(node, "it is compared with characters, and no page tells how many it has"),
            }
        }
        Ok(())
    }

    /// Why a b"" literal is refused which is a number, by BINLIT, or is where no boolean literal is taken.
    pub(crate) fn binary_literal_refused<T>(&self, node: &Tree) -> Result<T> {
        let why = match self.is_boolean_literal(node) {
            true => "here, as it is a boolean literal (HRLHLHPDF40G)",
            false => BINARY_IS_A_NUMBER,
        };
        error(node, format!("not supported: {} {why}", shortened(node)))
    }

    /// A boolean literal, as `B"1010"`, or ALL with one: its characters 0 and 1. `None` if it is something else, also a b""
    /// literal which is a number (BINLIT, GUID-9B910ADC).
    fn boolean_literal(&self, node: &Tree) -> Result<Option<Operand>> {
        if !self.program.settings.rules.has_micro_focus_bits() {
            return Ok(None);
        }
        let text = upper(node);
        let written = text.trim();
        let (is_all, literal) = match written.strip_prefix("ALL ") {
            Some(rest) => (true, rest.trim_start()),
            None => (false, written),
        };
        let Some(Some(digits)) = literal.strip_prefix('B').and_then(unquoted) else { return Ok(None) };
        if !self.is_boolean_literal(node) {
            return Ok(None);
        }
        if digits.is_empty() || !digits.bytes().all(|c| matches!(c, b'0' | b'1')) {
            return error(node, format!("{literal} is no boolean literal, which has only the characters 0 and 1 (HRLHLHPDF40G)"));
        }
        let characters = digits.bytes().map(charset::local).collect();
        Ok(Some(if is_all { Operand::Figurative(Figurative::All(characters)) } else { Operand::Text(characters) }))
    }

    /// A bit data item, a bit group, a boolean literal or FUNCTION BOOLEAN-OF-INTEGER, and whether it is the literal; `None` if it
    /// is something else.
    pub(crate) fn bit_value(&self, node: &Rc<Tree>) -> Result<Option<(Operand, DbcsLiteral)>> {
        if let Some(literal) = self.boolean_literal(node)? {
            return Ok(Some((literal, DbcsLiteral::Boolean)));
        }
        if let Some(function) = self.boolean_function(node, false)? {
            return Ok(Some((function, DbcsLiteral::No)));
        }
        Ok(self.bits_place(node)?.map(|p| (Operand::Item(p), DbcsLiteral::No)))
    }

    /// An operand of a relation, also as a selection subject or object of EVALUATE: also a boolean value, or [MF] a DBCS literal.
    pub(crate) fn relation_operand(&self, node: &Rc<Tree>) -> Result<(Value, DbcsLiteral)> {
        match self.boolean_operand(node)? {
            Some((operand, literal)) => Ok((Value::Operand(operand), literal)),
            None => self.compared_value(node),
        }
    }

    /// The literal of a VALUE clause of a bit data item, or of a level 88 of one: a boolean literal, also with ALL, or ZERO.
    pub(crate) fn boolean_value(&self, node: &Rc<Tree>) -> Result<Operand> {
        if let Some(literal) = self.boolean_literal(node)? {
            return Ok(literal);
        }
        match text_of(node).trim().to_uppercase().as_str() {
            "ZERO" | "ZEROS" | "ZEROES" => Ok(Operand::Figurative(Figurative::Zero)),
            t if t.strip_prefix("ALL ").unwrap_or(t).trim_start().strip_prefix('B').and_then(unquoted).is_some() => self.binary_literal_refused(node),
            _ => error(
                node,
                format!("{} cannot be the VALUE of a bit data item, which is a boolean literal as B\"1110\", ALL with one, or ZERO (HRLHLHPDF40G, HRLHLHPDF40R)", text_of(node)),
            ),
        }
    }

    // -- VALUE -----------------------------------------------------------------

    /// What the VALUE clause of a bit data item or bit group gives each occurrence.
    pub(crate) fn initial_bits(&self, id: ItemId) -> Result<Vec<BitValue>> {
        let item = &self.program.items[id];
        let Some(clause) = &item.value_clause else { return Ok(Vec::new()) };
        let [one] = &nodes(clause)[..] else { return unsupported(clause) };
        let (bits, value) = (self.bits_of(id, &item.node)?, self.boolean_value(one)?);
        self.fits_bits(&value, bits, clause)?;
        Ok(self.everywhere(id, Vec::new())?.into_iter().map(|(address, _)| (address, bits, value.clone())).collect())
    }

    /// Refuses a VALUE of more positions than the item has.
    pub(crate) fn fits_bits(&self, value: &Operand, bits: Bits, node: &Tree) -> Result<()> {
        match value {
            Operand::Text(t) if t.len() > usize::from(bits.length) => error(node, "the VALUE is longer than the item"),
            _ => Ok(()),
        }
    }

    /// Puts them into the storage at the start, bit by bit, as other items can have bits of the same bytes.
    pub(crate) fn put_bit_values(&mut self, memory: &mut [u8]) {
        for (address, bits, value) in std::mem::take(&mut self.bit_values) {
            let end = address + (usize::from(bits.first) + usize::from(bits.length)).div_ceil(8);
            move_to(&Kind::Bits(bits), &mut memory[address..end], source_of(&value)).expect("a boolean value");
        }
    }

    // -- MOVE ------------------------------------------------------------------

    /// A MOVE in which what is sent or a receiver has bits; `false` if none has.
    pub(crate) fn moves_bits(&mut self, from: &Rc<Tree>, to: &[Rc<Tree>], s: &Rc<Tree>) -> Result<bool> {
        if !self.program.settings.rules.has_micro_focus_bits() {
            return Ok(false);
        }
        let sent = self.bit_value(from)?;
        let places = to.iter().map(|n| self.bits_place(n)).collect::<Result<Vec<_>>>()?;
        if sent.is_none() && places.iter().all(Option::is_none) {
            return Ok(false);
        }
        let sent = match sent {
            Some((operand, _)) => operand,
            None => match self.sent_value(from, s)? {
                (_, DbcsLiteral::Binary) => return self.binary_literal_refused(from),
                (Value::Operand(operand), _) => operand,
                _ => return error(from, format!("not supported: moving {} to a bit data item", text_of(from))),
            },
        };
        let mut receivers = Vec::new();
        for (node, place) in to.iter().zip(places) {
            let place = match place {
                Some(p) => p,
                None => self.target(node)?,
            };
            receivers.push((place, node.clone()));
        }
        self.move_bits(sent, self.boolean_literal(from)?.is_some(), receivers, s)?;
        Ok(true)
    }

    /// Adds such a MOVE. `is_literal`: what is sent is a boolean literal.
    ///
    /// A boolean item receives a boolean one, the figurative constants of boolean characters, and an alphanumeric one, whose
    /// other characters are an error; it goes to boolean, alphanumeric and alphanumeric-edited items, with conversion, and
    /// "any necessary alignment and zero filling" (HRLHLHPDFA02), on the right (HHPTCHPTIP05).
    ///
    /// It is one operation, as subscripts of what is sent are evaluated "only once, immediately before data is moved to the
    /// first of the receiving operands" (HRLHLHPDFA02), and a receiver can change them, or what is sent.
    pub(crate) fn move_bits(&mut self, from: Operand, is_literal: bool, to: Vec<(Place, Rc<Tree>)>, s: &Rc<Tree>) -> Result<()> {
        let is_literal = is_literal || is_boolean_call(&from);
        let has_bits = |p: &Place| matches!(&*p.kind, Kind::Bits(_));
        let as_bytes = |p: Place| Place { kind: Rc::new(Kind::Text), ..p };
        // Between others `move_to` asks.
        for (place, node) in &to {
            match &from {
                _ if is_literal => self.needs_plain_group(place, node)?,
                Operand::Item(p) if has_bits(p) => self.needs_plain_group(place, node)?,
                Operand::Item(p) if has_bits(place) => self.needs_plain_group(p, node)?,
                _ => {}
            }
        }
        if !is_literal && !matches!(&from, Operand::Item(p) if has_bits(p)) {
            let from_group = matches!(&from, Operand::Item(p) if self.is_group_of(p));
            let mut all = Vec::new();
            for (place, node) in to {
                all.push(match has_bits(&place) {
                    // A group: "without conversion".
                    true if from_group => {
                        self.has_whole_bytes(&place, &node, "a MOVE of a group to it")?;
                        (as_bytes(place), node)
                    }
                    true => {
                        self.can_be_bits(&from, &place.name, &node)?;
                        (place, node)
                    }
                    false => (place, node),
                });
            }
            return self.move_to_all(from, all, s);
        }
        let (mut characters, mut groups) = (Vec::new(), Vec::new());
        for (place, node) in to {
            match &from {
                _ if has_bits(&place) => characters.push(place),
                Operand::Item(p) if self.is_group_of(&place) => {
                    self.has_whole_bytes(p, &node, "a MOVE of it to a group")?;
                    groups.push(place);
                }
                _ if self.is_group_of(&place) => return self.bits_with_group(if is_boolean_call(&from) { "a boolean value" } else { "a boolean literal" }, &node, "a MOVE of it to a group"),
                _ => {
                    let is_alphanumeric = matches!(&*place.kind, Kind::Text | Kind::RightText | Kind::Edited(_)) && place.kind.numeric_editing().is_none();
                    if !is_alphanumeric || self.is_alphabetic(&place) {
                        return error(
                            &node,
                            format!("a boolean item cannot be moved to {}: only boolean, alphanumeric and alphanumeric-edited items and groups can receive one (HRLHLHPDFA02)", place.name),
                        );
                    }
                    characters.push(place);
                }
            }
        }
        match (from, characters.is_empty(), groups.is_empty()) {
            (Operand::Item(p), false, false) => error(s, format!("not supported: one MOVE of {}, a bit data item, to groups and to other items, as only to the others it is converted (HRLHLHPDFA02)", p.name)),
            (Operand::Item(p), true, _) => {
                self.add(Operation::Move { from: Operand::Item(as_bytes(p)), to: groups }, s);
                Ok(())
            }
            (from, ..) => {
                self.add(Operation::Move { from, to: characters }, s);
                Ok(())
            }
        }
    }

    /// Whether what has no bits can be moved to a bit data item (HRLHLHPDFA02).
    pub(crate) fn can_be_bits(&self, from: &Operand, name: &str, node: &Tree) -> Result<()> {
        let are_boolean = |t: &[u8]| t.iter().all(|&c| c == charset::local(b'0') || c == charset::local(b'1'));
        match from {
            Operand::Item(p) if matches!(&*p.kind, Kind::Text | Kind::RightText) && !self.is_alphabetic(p) => Ok(()),
            Operand::Text(t) | Operand::Figurative(Figurative::All(t)) if are_boolean(t) => Ok(()),
            Operand::Figurative(Figurative::Zero) => Ok(()),
            o if is_boolean_call(o) => Ok(()),
            Operand::Text(_) => error(node, format!("only the characters 0 and 1 can be moved to {name}, a bit data item (HRLHLHPDFA02)")),
            Operand::Function(_) => error(node, format!("not supported: moving what a function gives to {name}, a bit data item")),
            _ => error(
                node,
                format!(
                    "this cannot be moved to {name}, a bit data item: only a boolean or alphanumeric item, a literal of the characters 0 and 1, ZERO or \
                     ALL with such a literal can (HRLHLHPDFA02)"
                ),
            ),
        }
    }

    /// Whether REPLACING BOOLEAN can give it to bit data items, whichever these are.
    pub(crate) fn can_replace_bits(&self, from: &Operand, node: &Tree) -> Result<()> {
        self.needs_plain_groups(from, from, node)?;
        match from {
            Operand::Item(p) if matches!(&*p.kind, Kind::Bits(_)) || self.is_group_of(p) => Ok(()),
            _ => self.can_be_bits(from, "an item of the category BOOLEAN", node),
        }
    }

    pub(crate) fn is_group_of(&self, place: &Place) -> bool {
        place.item.is_some() && self.is_plain_group(place)
    }

    fn is_alphabetic(&self, place: &Place) -> bool {
        let items = &self.owner(place).program.items;
        let Some(item) = place.item.filter(|_| place.part.is_none()) else { return false };
        let item = items[item].renames.map_or(item, |(first, _)| first);
        items[item].picture.as_ref().is_some_and(|p| p.category == Category::Alphabetic)
    }

    /// Refuses a bit item with a group, unless it has whole bytes, which are then those of the group.
    fn has_whole_bytes(&self, bits: &Place, node: &Tree, what: &str) -> Result<()> {
        match &*bits.kind {
            Kind::Bits(b) if b.is_whole() => Ok(()),
            _ => self.bits_with_group(&bits.name, node, what),
        }
    }

    /// The point UDT056, which no level accepts, as no value is recorded for it.
    fn bits_with_group<T>(&self, name: &str, node: &Tree, what: &str) -> Result<T> {
        match self.decide("UDT056", &format!("not supported: {name} with an alphanumeric group: {what}")) {
            Err(text) => error(node, text),
            Ok(value) => unreachable!("UDT056 has no value, so the registry accepts none: {value}"),
        }
    }

    // -- comparisons -------------------------------------------------------------

    /// A comparison with a bit data item or a boolean literal: "testing for equal or not equal" (HHPTCHPTIP05), of operands of
    /// the same usage (HRLHLHPDF60A), so the other is a bit data item, a boolean literal, or a figurative constant of boolean
    /// characters. `None` if neither operand is one of the two.
    pub(crate) fn compared_bits(&self, a: &(Value, DbcsLiteral), relation: Relation, b: &(Value, DbcsLiteral), node: &Tree) -> Result<Option<Condition>> {
        let is_bit_item = |v: &(Value, DbcsLiteral)| match &v.0 {
            Value::Operand(Operand::Item(p)) => matches!(&*p.kind, Kind::Bits(_)),
            Value::Operand(o) => is_boolean_call(o),
            _ => false,
        };
        let is_literal = |v: &(Value, DbcsLiteral)| v.1 == DbcsLiteral::Boolean;
        if ![a, b].iter().any(|v| is_bit_item(v) || is_literal(v)) {
            return Ok(None);
        }
        if !matches!(relation, Relation::Equal | Relation::NotEqual) {
            return error(node, "bit data items and boolean literals can only be tested for equal or not equal (HHPTCHPTIP05)");
        }
        for (one, other) in [(a, b), (b, a)] {
            if let Value::Operand(Operand::Item(group)) = &one.0 {
                self.needs_plain_group(group, node)?;
                if self.is_group_of(group) {
                    let name = match &other.0 {
                        Value::Operand(Operand::Item(p)) => p.name.as_str(),
                        Value::Operand(o) if is_boolean_call(o) => "a boolean value",
                        _ => "a boolean literal",
                    };
                    return self.bits_with_group(name, node, &format!("comparing it with {}", group.name));
                }
            }
        }
        let positions = |v: &(Value, DbcsLiteral)| match &v.0 {
            Value::Operand(o) => positions(o, is_literal(v)),
            _ => None,
        };
        let (Some(first), Some(second), true) = (positions(a), positions(b), is_bit_item(a) || is_bit_item(b)) else {
            return error(
                node,
                "a bit data item is compared only with another one, a boolean literal, ZERO, or ALL with a boolean literal, as the operands must have \
                 the same usage (HRLHLHPDF60A), and a boolean literal only with a bit data item",
            );
        };
        let (Value::Operand(a), Value::Operand(b)) = (&a.0, &b.0) else { unreachable!("only operands have positions") };
        let (mut a, mut b) = (a.clone(), b.clone());
        if first != Positions::Any && second != Positions::Any && (first != second || first == Positions::Varying) {
            let (first, second) = (first.told(), second.told());
            let place = format!("not supported: comparing a bit data item with one or with a boolean literal of another length, of {first} and {second} positions");
            if let Err(text) = self.decide("UDT055", &place) {
                return error(node, text);
            }
            (a, b) = self.same_positions(a, b);
        }
        Ok(Some(Condition::Texts(a, relation, b)))
    }

    // -- INITIALIZE --------------------------------------------------------------

    /// INITIALIZE of the bit data items in `item`, which is at `place`: ZEROES, or what REPLACING BOOLEAN gives (HRLHLHPDF90B).
    /// Those without a name and those which redefine others are left out, as in any group.
    pub(crate) fn initialize_bits(&self, place: &Place, item: ItemId, replacing: Option<&[(String, Operand, Rc<Tree>, bool)]>, steps: &mut Vec<Step>, s: &Rc<Tree>) -> Result<()> {
        let mut all = Vec::new();
        self.owner(place).bit_items_in(item, 0, &mut all)?;
        if all.is_empty() {
            return Ok(());
        }
        if place.varies() {
            return error(s, format!("not supported: INITIALIZE of {}, which has bit data items and is of variable length", place.name));
        }
        let given = replacing.map(|all| all.iter().find(|r| r.0 == "BOOLEAN"));
        let (value, node) = match given {
            None => (Operand::Figurative(Figurative::Zero), s.clone()),
            Some(Some(r)) => (r.1.clone(), r.2.clone()),
            Some(None) => return Ok(()),
        };
        let mut to = Vec::new();
        for (offset, id) in all {
            to.push((self.bit_item_at(place, id, offset)?, node.clone()));
        }
        // As one MOVE after the other: REPLACING can give an item which is in the group.
        if matches!(value, Operand::Item(_)) {
            steps.extend(to.into_iter().map(|(to, node)| Step::Bits { from: value.clone(), to, node }));
            return Ok(());
        }
        // Whether a constant can be moved to them was asked where it is written.
        steps.push(Step::Constant { from: value, to: to.into_iter().map(|(p, _)| p).collect() });
        Ok(())
    }

    /// The bit data item `id` of the group at `place`, `offset` bytes after its start, as bits.
    pub(crate) fn bit_item_at(&self, place: &Place, id: ItemId, offset: usize) -> Result<Place> {
        let owner = self.owner(place);
        let bits = owner.bits_of(id, &owner.program.items[id].node)?;
        owner.part_of(place, id, offset, Kind::Bits(bits))
    }

    /// The named bit data items of one occurrence of `id`, and where they are.
    fn bit_items_in(&self, id: ItemId, at: usize, out: &mut Vec<(usize, ItemId)>) -> Result<()> {
        if self.bits_in(id).is_none() {
            return Ok(());
        }
        let item = &self.program.items[id];
        if !item.is_group() {
            if out.len() >= MOST_MOVES {
                return error(&item.node, format!("not supported: INITIALIZE of more than {MOST_MOVES} bit data items"));
            }
            out.push((at, id));
            return Ok(());
        }
        let start = self.layout(id, &item.node)?.offset;
        for &c in item.children.iter().filter(|&&c| self.is_initialized(c, true) && self.bits_in(c).is_some()) {
            let l = self.layout(c, &self.program.items[c].node)?;
            for n in 0..l.occurrences {
                self.bit_items_in(c, at + (l.offset - start + n * l.size) as usize, out)?;
            }
        }
        Ok(())
    }
}

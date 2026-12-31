//! INITIALIZE, STRING, UNSTRING and INSPECT.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::of_dialect::StringReceivers;
use cobaltite_rules::{InspectTrailing, UnstringItems};
use cobaltite_runtime::{move_to, Fault, Repr};
use cobaltite_semantics::{self as sem, Category, ItemId, Usage};

use crate::functions::function_in;
use crate::initialize::Step;
use crate::length::Length;
use crate::lower::{source_of, zero_or_space, Lowerer};
use crate::statements::{check_move, part};
use crate::syntax::{error, nodes, parts, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// INITIALIZE makes no more than so many of them.
const MOST_MOVES: usize = 100_000;

/// Which categories INITIALIZE REPLACING is for, and what their items get.
/// INITIALIZE ... REPLACING: the category, what its items get, and [MF] whether that is a DBCS literal.
type Replacing = Vec<(String, Operand, Rc<Tree>, bool)>;

/// For Micro Focus, the addresses which INITIALIZE ... REPLACING DATA-POINTER or
/// PROGRAM-POINTER gives: whether they are for program pointers, and the address.
type Addresses = Vec<(bool, Address, Rc<Tree>)>;

/// [MF] The phrases of INITIALIZE besides REPLACING (HRLHLHPDF90B).
#[derive(Default)]
struct Phrases {
    /// WITH FILLER: also the elementary items without a name.
    fillers: bool,
    /// VALUE: the items which have a VALUE clause, of the category here, or of all with `Some(None)`.
    values: Option<Option<(String, Operand, Rc<Tree>, bool)>>,
    /// DEFAULT: all which neither VALUE nor REPLACING is for.
    default: bool,
}

impl Phrases {
    fn are_given(&self) -> bool {
        self.fillers || self.values.is_some() || self.default
    }
}

/// What INITIALIZE gives an elementary item.
enum Given<'r> {
    /// The bytes of its VALUE clause.
    Value(Vec<u8>),
    Replacing(&'r (String, Operand, Rc<Tree>, bool)),
    /// ZERO or SPACE.
    Default,
}

/// Why INSPECT with an external floating-point item, inspected or in a phrase, is refused.
fn inspect_external_float(name: &str) -> String {
    format!("not yet: INSPECT with the external floating-point item {name}: the page allows it (HRLHLHPDF90C)")
}

impl Lowerer<'_> {
    /// An item or literal of which the characters are used.
    pub fn characters(&self, node: &Rc<Tree>) -> Result<Operand> {
        self.characters_of(self.operand(node)?, node)
    }

    /// The same for an operand which is known already.
    pub fn characters_of(&self, operand: Operand, node: &Tree) -> Result<Operand> {
        if operand.is_national() || operand.is_dbcs() {
            return error(node, format!("not supported: {} here, which has national or DBCS characters", text_of(node)));
        }
        match &operand {
            Operand::Number(..) => error(node, format!("{} has to be in quotes here", text_of(node))),
            Operand::Figurative(Figurative::All(_)) => unsupported(node),
            Operand::Item(p) => match &*p.kind {
                Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_)) || n.scale != 0 => {
                    if self.is_native_number(p) {
                        Ok(Operand::Item(self.bytes_of_native(p)))
                    } else {
                        error(node, format!("{} has to be an integer with USAGE DISPLAY here", p.name))
                    }
                }
                Kind::Floating(_) => error(node, format!("{} has to be an integer with USAGE DISPLAY here", p.name)),
                // [MF] External floating-point items as characters of INSPECT, STRING, UNSTRING or a function (the functions
                // refuse earlier in `functions.rs`). The page of INSPECT allows them (HRLHLHPDF90C).
                Kind::ExternalFloat(_) if node.ancestor("inspectStatement").is_some() => error(node, inspect_external_float(&p.name)),
                Kind::ExternalFloat(_) => {
                    let statement = if node.ancestor("stringStatement").is_some() {
                        "STRING"
                    } else if node.ancestor("unstringStatement").is_some() {
                        "UNSTRING"
                    } else {
                        ""
                    };
                    let text = match statement.is_empty() {
                        true => format!("not yet: the external floating-point item {} used as characters: no Micro Focus page tells it", p.name),
                        false => format!("not yet: {statement} with the external floating-point item {}: no Micro Focus page tells it", p.name),
                    };
                    error(node, text)
                }
                _ => Ok(operand),
            },
            _ => Ok(operand),
        }
    }

    /// The same for INSPECT, which does not look at signs. For GnuCOBOL that is
    /// so only for the item itself: it finds the bytes of others as they are.
    fn inspected(&self, node: &Rc<Tree>) -> Result<Operand> {
        let operand = self.text_with_dbcs(node)?;
        match &operand {
            Operand::Item(Place { name, kind, .. }) if !self.rules.is_limited() && is_signed(kind) => {
                error(node, format!("not supported: {name} in a phrase of INSPECT, as it has a sign"))
            }
            _ => Ok(operand),
        }
    }

    fn inspected_item(&self, node: &Rc<Tree>) -> Result<Place> {
        match self.text_with_dbcs(node)? {
            Operand::Item(p) => Ok(p),
            _ => unsupported(node),
        }
    }

    /// An item for an integer, such as that of a POINTER phrase.
    fn integer_item(&self, node: &Rc<Tree>) -> Result<Place> {
        let place = self.place(node, Length::Sent)?;
        match &*place.kind {
            Kind::Number(n) if n.scale == 0 => Ok(place),
            _ => error(node, format!("{} is not an integer", place.name)),
        }
    }

    // -- INITIALIZE ----------------------------------------------------------

    pub fn initialize(&mut self, s: &Rc<Tree>) -> Result<()> {
        let (mut targets, mut replacing, mut addresses) = (Vec::new(), None, Addresses::new());
        let mut phrases = Phrases::default();
        let has_phrases = self.program.settings.rules.initialize_phrases == Some(true);
        let is_mf = self.rules.pointers == Pointers::MicroFocus;
        // Object references of Micro Focus are as pointers here (HRLHLHPDF90B): what REPLACING
        // OBJECT-REFERENCE sets them to, NULL for NIL.
        let has_objects = is_mf && self.is_micro_focus_objects();
        let mut objects: Option<Option<Place>> = None;
        for p in parts(s) {
            let n = match p {
                Part::Word(w) if w == "INITIALIZE" => continue,
                Part::Word(_) => return unsupported(s),
                Part::Node(n) => n,
            };
            match n.name().unwrap_or_default() {
                "identifier" => targets.push(n),
                "replacing" => {
                    let mut all = Replacing::new();
                    for e in n.children_named("entry") {
                        let [category, node] = nodes(&e).try_into().or_else(|_| unsupported(&e))?;
                        match upper(&category).as_str() {
                            // A SET of each such item to identifier-2, which has to be valid
                            // (HRLHLHPDF90B).
                            c @ ("DATA-POINTER" | "PROGRAM-POINTER") if is_mf => {
                                let of_program = c == "PROGRAM-POINTER";
                                let at = match self.as_address(&self.value(&node)?) {
                                    // ADDRESS OF PROGRAM is an identifier which only cannot receive (HRLHLHCLANU045F012).
                                    Some(at @ (Address::In(_) | Address::Of(_) | Address::Outermost(_))) => at,
                                    _ => return error(&node, format!("{} is not a pointer, which REPLACING {c} needs", upper(&node))),
                                };
                                if crate::pointers::is_of_program(&at).is_some_and(|x| x != of_program) {
                                    return error(&node, format!("an item of the category {c} cannot be set to {}", upper(&node)));
                                }
                                addresses.push((of_program, at, node));
                            }
                            "OBJECT-REFERENCE" if has_objects => {
                                let from = match self.object_target(&node)? {
                                    Some(p) => Some(p),
                                    None if self.is_nil(&node) => None,
                                    None => return error(&node, format!("{} is not an object reference, which REPLACING OBJECT-REFERENCE needs", upper(&node))),
                                };
                                objects = Some(from);
                            }
                            "DATA-POINTER" | "PROGRAM-POINTER" | "FUNCTION-POINTER" | "OBJECT-REFERENCE" => {
                                return error(&e, format!("not supported: INITIALIZE with REPLACING {}", upper(&category)));
                            }
                            // [MF] BOOLEAN: as a MOVE to the bit data items (HRLHLHPDF90B, HRLHLHPDFA02).
                            c @ "BOOLEAN" if self.program.settings.rules.has_micro_focus_bits() => {
                                let operand = match self.bit_value(&node)? {
                                    Some((operand, _)) => operand,
                                    None => self.operand(&node)?,
                                };
                                self.can_replace_bits(&operand, &node)?;
                                all.push((c.to_string(), operand, node, false));
                            }
                            c => {
                                // [MF] A b"" literal is a number for numeric items (GUID-9B910ADC), whose size does not count there.
                                let number = if matches!(c, "NUMERIC" | "NUMERIC-EDITED") { self.binary_number(&node)? } else { None };
                                let (operand, is_dbcs) = match number {
                                    Some(number) => (number, false),
                                    None => self.operand_or_dbcs_literal(&node)?,
                                };
                                all.push((c.to_string(), operand, node, is_dbcs));
                            }
                        }
                    }
                    // [MF] "NCHAR and JAPANESE may not be specified together or in conjunction with DBCS or
                    // NATIONAL" (HRLHLHEDBC0W; additional-topics-49.htm of COBOL 3.2).
                    let nchar = all.iter().filter(|r| matches!(r.0.as_str(), "NCHAR" | "JAPANESE")).count();
                    if nchar > 1 || nchar == 1 && all.iter().any(|r| matches!(r.0.as_str(), "DBCS" | "NATIONAL")) {
                        return error(&n, "REPLACING NCHAR and JAPANESE cannot be given together, nor with DBCS or NATIONAL (HRLHLHEDBC0W)");
                    }
                    // [MF] They are of the NCHAR extension, which the directive NCHAR or JAPANESE turns on (HRLHLHEDBC01,
                    // HRCDRHCDIR4J); without it no item is of the category NCHAR, and no page tells what they do then.
                    if let Some(r) = all.iter().find(|r| matches!(r.0.as_str(), "NCHAR" | "JAPANESE")).filter(|_| !self.program.settings.nchar) {
                        return error(
                            &r.2,
                            format!(
                                "not supported: INITIALIZE with REPLACING {} without the directive NCHAR, which turns on the extension of the category NCHAR (HRLHLHEDBC01, HRLHLHEDBC0W)",
                                r.0
                            ),
                        );
                    }
                    replacing = Some(all);
                }
                // The pages of the other dialects are not done yet.
                "withFiller" if has_phrases => phrases.fillers = true,
                "toDefault" if has_phrases => phrases.default = true,
                "toValue" if has_phrases => {
                    let Some(category) = n.child_named("categoryName") else { return unsupported(&n) };
                    phrases.values = Some(match upper(&category).as_str() {
                        "ALL" => None,
                        c @ ("DATA-POINTER" | "PROGRAM-POINTER" | "FUNCTION-POINTER" | "OBJECT-REFERENCE" | "BOOLEAN") => {
                            return error(&n, format!("not supported: INITIALIZE with {c} TO VALUE"));
                        }
                        c => Some((c.to_string(), Operand::Figurative(Figurative::Space), category.clone(), false)),
                    });
                }
                _ => return unsupported(&n),
            }
        }
        // For Micro Focus the level and INITPTR tell whether pointers are set (HRLHLHPDF90B, GUID-71314EC2).
        let sets_pointers = !is_mf || self.program.settings.initializes_pointers();
        let is_fast = is_mf && self.program.settings.fast_init;
        // Whether pointers and object references get a value here at all: not with REPLACING of other categories.
        let (asks_pointers, asks_objects) = (is_mf && (replacing.is_none() || !addresses.is_empty()), is_mf && (replacing.is_none() || objects.is_some()));
        // Nothing is added yet: what a later step uses can have to be held before the first one.
        let mut steps = Vec::new();
        for t in targets {
            if phrases.are_given() {
                self.has_plain_items(&t)?;
            }
            if let Some(place) = self.bits_place(&t)? {
                self.can_initialize(&place, &t)?;
                let item = place.item.expect("it is an item");
                if is_fast {
                    self.spread_first_elements(&place, item, &mut steps, s)?;
                }
                self.initialize_bits(&place, item, replacing.as_deref(), &mut steps, s)?;
                continue;
            }
            if let Some(p) = self.pointer_target(&t)? {
                self.can_initialize(&p, &t)?;
                if self.rules.pointers == Pointers::Ibm {
                    return error(&t, format!("INITIALIZE cannot be used for {}, which is a pointer", p.name));
                }
                if let Err(why) = self.program.settings.initialize_asks(&p.name, asks_pointers, false) {
                    return error(&t, why);
                }
                if !sets_pointers {
                    continue;
                }
                let is_of_program = crate::pointers::pointer_in(&p).is_some_and(|p| p.of_program);
                match &replacing {
                    None => steps.push(Step::Point { to: vec![p], at: Address::Null, node: s.clone() }),
                    Some(_) => {
                        if let Some((_, at, node)) = addresses.iter().find(|a| a.0 == is_of_program) {
                            steps.push(Step::Point { to: vec![p], at: at.clone(), node: node.clone() });
                        }
                    }
                }
                continue;
            }
            if let Some(p) = self.object_target(&t)? {
                self.can_initialize(&p, &t)?;
                if !has_objects {
                    return error(&t, format!("INITIALIZE cannot be used for {}, which is an object reference", p.name));
                }
                if let Err(why) = self.program.settings.initialize_asks(&p.name, false, asks_objects) {
                    return error(&t, why);
                }
                match (&replacing, &objects) {
                    _ if !sets_pointers => {}
                    (None, _) => steps.push(Step::Object { to: p, from: None }),
                    (Some(_), Some(from)) => steps.push(Step::Object { to: p, from: from.clone() }),
                    (Some(_), None) => {}
                }
                continue;
            }
            // [MF] A parameter `ANY LENGTH`: INITIALIZE sets its characters to SPACE, and nothing else.
            let any_length = self.changeable(&t, Length::Sent)?;
            if self.is_any_length(&any_length) {
                if phrases.are_given() || replacing.is_some() {
                    return error(&t, format!("not supported: INITIALIZE of {}, ANY LENGTH, with a phrase, which Cobaltite does not take yet: MOVE the value to it", any_length.name));
                }
                steps.push(Step::Constant { from: Operand::Figurative(Figurative::Space), to: vec![any_length] });
                continue;
            }
            let (place, unused) = self.initialized(&t)?;
            // [MF] INITIALIZE of an external floating-point item, or of a part of one: no page tells its initial value.
            {
                let behind_part = place.part.is_some()
                    && place.item.and_then(|id| self.kind_of(id).ok()).is_some_and(|k| crate::external_float::is_external_float(&k));
                if crate::external_float::place_external_float(&place) || behind_part {
                    return error(&t, format!(
                        "not yet: INITIALIZE of {}: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out)",
                        place.name
                    ));
                }
            }
            // HRLHLHPDF40F, general rule 4b: also where all occurrences are set the number has to be within the range.
            if let Some(cut) = unused {
                steps.push(Step::Check { cut: *cut, name: place.name.clone() });
            }
            if place.part.is_some() && phrases.are_given() {
                return error(&t, format!("not supported: INITIALIZE of a part of {} with FILLER, VALUE or DEFAULT", place.name));
            }
            if place.part.is_some() && replacing.is_none() {
                steps.push(Step::Constant { from: Operand::Figurative(Figurative::Space), to: vec![place] });
                continue;
            }
            let owner = self.owner(&place);
            let item = place.item.filter(|&i| {
                let item = &owner.program.items[i];
                place.part.is_none() && item.renames.is_none() && item.usage != Usage::Index
            });
            let Some(item) = item else { return unsupported(&t) };
            // [MF] INITIALIZE of a group or table which has an external floating-point item: no page tells its initial value
            // (before `zero_or_space` would give it spaces).
            {
                let owner = self.owner(&place);
                let mut stack = vec![item];
                let mut found = None;
                while let Some(id) = stack.pop() {
                    if let Ok(kind) = owner.kind_of(id) {
                        if crate::external_float::is_external_float(&kind) {
                            found = Some((id, owner.program.items[id].name.clone().unwrap_or_else(|| "FILLER".to_string())));
                            break;
                        }
                    }
                    if owner.program.items[id].is_group() {
                        stack.extend(owner.program.items[id].children.iter().copied().filter(|&c| owner.program.items[c].redefines.is_none()));
                    }
                }
                if let Some((id, of)) = found {
                    let text = match id == item {
                        true => format!("not yet: INITIALIZE of {}: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out)", place.name),
                        false => format!(
                            "not yet: INITIALIZE of {}, which has {of}: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out)",
                            place.name
                        ),
                    };
                    return error(&t, text);
                }
            }
            if is_mf {
                let (pointers, objects) = self.owner(&place).addresses_in(item);
                self.program.settings.initialize_asks(&place.name, asks_pointers && pointers, asks_objects && objects).or_else(|why| error(&t, why))?;
            }
            if is_fast {
                self.spread_first_elements(&place, item, &mut steps, s)?;
            }
            // [MF] COMP without a value: a number after BY goes by MOVE, which refuses at run time
            // one which does not fit a binary item (HRCDRHCDIR1Z).
            let comp = self.program.settings.comp_overflow_is_undefined();
            // [MF] REPLACING NCHAR or JAPANESE BY an alphanumeric literal: as a MOVE to the items of the
            // category NCHAR, which converts the characters of one byte (HRLHLHEDBC0Y).
            let nchar = self.program.settings.nchar;
            let converts = |r: &(String, Operand, Rc<Tree>, bool)| {
                nchar && matches!(r.0.as_str(), "NCHAR" | "JAPANESE") && !r.3 && !matches!(r.1, Operand::Figurative(Figurative::Space))
            };
            if replacing.iter().flatten().any(|r| matches!(r.1, Operand::Item(_)) || comp && matches!(r.1, Operand::Number(..)) || converts(r)) {
                self.initialize_by_moves(&place, item, replacing.as_deref().unwrap_or_default(), &phrases, sets_pointers, &mut steps, s)?;
            } else {
                let pieces = self.owner(&place).initial(item, &replacing, &phrases, sets_pointers)?;
                steps.push(match pieces.is_empty() {
                    // As with REPLACING of a category which no item has. Where nothing can be undefined it is dropped at the end.
                    true => Step::PassOver { to: place.clone() },
                    false => Step::Fill { to: place.clone(), pieces },
                });
                self.initialize_bits(&place, item, replacing.as_deref(), &mut steps, s)?;
            }
            if sets_pointers && !addresses.is_empty() {
                self.set_pointers_in(&place, item, &addresses, &mut steps, s)?;
            }
            if let (true, Some(from)) = (sets_pointers, &objects) {
                self.set_objects_in(&place, item, from.clone(), &mut steps, s)?;
            }
        }
        self.add_steps(steps, s)
    }

    /// REPLACING DATA-POINTER or PROGRAM-POINTER: a SET of each pointer of the category in
    /// the group (HRLHLHPDF90B).
    fn set_pointers_in(&self, place: &Place, item: ItemId, addresses: &Addresses, steps: &mut Vec<Step>, s: &Rc<Tree>) -> Result<()> {
        if place.cut.is_some() {
            return error(s, format!("not supported: INITIALIZE with REPLACING of pointers for {}, which is of variable length", place.name));
        }
        let mut all = Vec::new();
        self.owner(place).elementary(item, 0, true, false, &mut all)?;
        for (of_program, at, node) in addresses {
            let mut to = Vec::new();
            for &(offset, id) in &all {
                let owner = self.owner(place);
                if owner.is_bits(id) {
                    continue;
                }
                let kind = owner.kind_of(id)?;
                if matches!(kind, Kind::Pointer(p) if p.of_program == *of_program) {
                    to.push(owner.part_of(place, id, offset, kind)?);
                }
            }
            if !to.is_empty() {
                steps.push(Step::Point { to, at: at.clone(), node: node.clone() });
            }
        }
        Ok(())
    }

    /// [MF] REPLACING OBJECT-REFERENCE: a SET of each object reference in the group
    /// (HRLHLHPDF90B).
    fn set_objects_in(&self, place: &Place, item: ItemId, from: Option<Place>, steps: &mut Vec<Step>, s: &Rc<Tree>) -> Result<()> {
        if place.cut.is_some() {
            return error(s, format!("not supported: INITIALIZE with REPLACING OBJECT-REFERENCE for {}, which is of variable length", place.name));
        }
        let mut all = Vec::new();
        self.owner(place).elementary(item, 0, true, false, &mut all)?;
        for &(offset, id) in &all {
            let owner = self.owner(place);
            if owner.is_bits(id) {
                continue;
            }
            let kind = owner.kind_of(id)?;
            if matches!(kind, Kind::Object) {
                let to = owner.part_of(place, id, offset, kind)?;
                steps.push(Step::Object { to, from: from.clone() });
            }
        }
        Ok(())
    }

    /// The elementary item `id` of the group at `place`, `offset` bytes after its start.
    pub(crate) fn part_of(&self, place: &Place, id: ItemId, offset: usize, kind: Kind) -> Result<Place> {
        let item = &self.program.items[id];
        Ok(Place {
            name: item.name.clone().unwrap_or_else(|| "FILLER".into()),
            address: place.address + offset,
            size: self.layout(id, &item.node)?.size as usize,
            kind: kind.into(),
            item: Some(id),
            ..place.clone()
        })
    }

    /// FASTINIT of Micro Focus: in each table of groups in the item, the first element gives
    /// what is in its FILLER items, pointers and object references to the other elements
    /// (HRLHLHPDF90B). A table in a table does so in the first element of the outer one first,
    /// which then gives all of it to the others. This is before the items are set.
    fn spread_first_elements(&self, place: &Place, item: ItemId, steps: &mut Vec<Step>, s: &Rc<Tree>) -> Result<()> {
        let mut copies = Vec::new();
        self.owner(place).first_elements(item, 0, &mut copies, s)?;
        if copies.is_empty() {
            return Ok(());
        }
        if place.cut.is_some() {
            return error(s, format!("not supported: INITIALIZE with FASTINIT of {}, which is of variable length", place.name));
        }
        for (from, to, size) in copies {
            let bytes = |address: usize| Place { name: "FILLER".into(), address: place.address + address, size, kind: Rc::new(Kind::Text), item: None, ..place.clone() };
            steps.push(Step::Copy { from: bytes(from), to: bytes(to), item });
        }
        Ok(())
    }

    /// The bytes which FASTINIT copies in item `id`, which is `at` bytes after the start of what
    /// INITIALIZE goes through: from where, to where, and how many.
    fn first_elements(&self, id: ItemId, at: usize, out: &mut Vec<(usize, usize, usize)>, s: &Tree) -> Result<()> {
        let item = &self.program.items[id];
        let start = self.layout(id, &item.node)?.offset;
        for &c in item.children.iter().filter(|&&c| self.program.items[c].redefines.is_none() && self.program.items[c].is_group()) {
            let l = self.layout(c, &self.program.items[c].node)?;
            if l.moves {
                return error(s, "not supported: INITIALIZE with FASTINIT of a table after one with OCCURS DEPENDING ON");
            }
            let first = at + (l.offset - start) as usize;
            self.first_elements(c, first, out, s)?;
            if l.occurrences < 2 {
                continue;
            }
            let mut kept = Vec::new();
            self.kept(c, first, &mut kept)?;
            for n in 1..l.occurrences as usize {
                for &(from, size) in &kept {
                    if out.len() >= MOST_MOVES {
                        return error(s, format!("not supported: INITIALIZE with FASTINIT which copies more than {MOST_MOVES} pieces"));
                    }
                    out.push((from, from + n * l.size as usize, size));
                }
            }
        }
        Ok(())
    }

    /// Where the FILLER items, pointers and object references of one occurrence of the group
    /// `id` are, which is `at` bytes after the start of what INITIALIZE goes through. Those next
    /// to each other are one.
    fn kept(&self, id: ItemId, at: usize, out: &mut Vec<(usize, usize)>) -> Result<()> {
        let item = &self.program.items[id];
        let start = self.layout(id, &item.node)?.offset;
        for &c in item.children.iter().filter(|&&c| self.program.items[c].redefines.is_none()) {
            let child = &self.program.items[c];
            let l = self.layout(c, &child.node)?;
            let is_kept = child.name.is_none() || self.pointer_usage(&child.usage).is_some() || child.usage == Usage::ObjectReference;
            for n in 0..l.occurrences as usize {
                let first = at + (l.offset - start) as usize + n * l.size as usize;
                if child.is_group() {
                    self.kept(c, first, out)?;
                } else if is_kept && self.is_bits(c) {
                    return error(&child.node, "not supported: INITIALIZE with FASTINIT of a table with a bit data item without a name (HRLHLHPDF90B)");
                } else if is_kept {
                    match out.last_mut() {
                        Some((from, size)) if *from + *size == first => *size += l.size as usize,
                        _ => out.push((first, l.size as usize)),
                    }
                }
            }
        }
        Ok(())
    }

    /// With items after BY: a MOVE for each elementary item, as their values
    /// are only known then.
    fn initialize_by_moves(
        &self,
        place: &Place,
        item: ItemId,
        replacing: &[(String, Operand, Rc<Tree>, bool)],
        phrases: &Phrases,
        sets_pointers: bool,
        steps: &mut Vec<Step>,
        s: &Rc<Tree>,
    ) -> Result<()> {
        if place.cut.is_some() {
            return error(s, format!("not supported: INITIALIZE with an item after BY for {}, which is of variable length", place.name));
        }
        let mut all = Vec::new();
        self.owner(place).elementary(item, 0, sets_pointers, phrases.fillers, &mut all)?;
        for (offset, id) in all {
            let owner = self.owner(place);
            if owner.is_bits(id) {
                if let Some((_, value, node, _)) = replacing.iter().find(|r| r.0 == "BOOLEAN") {
                    let to = self.bit_item_at(place, id, offset)?;
                    steps.push(Step::Bits { from: value.clone(), to, node: node.clone() });
                }
                continue;
            }
            let (item, kind) = (&owner.program.items[id], owner.kind_of(id)?);
            // Pointers get a SET, see set_pointers_in.
            if let Kind::Pointer(_) | Kind::Object = kind {
                continue;
            }
            let given = owner.given(id, item, &kind, Some(replacing), phrases)?;
            let to = owner.part_of(place, id, offset, kind)?;
            let (value, node, is_dbcs) = match given {
                None => continue,
                Some(Given::Value(bytes)) => {
                    steps.push(Step::Fill { to, pieces: vec![(0, bytes)] });
                    continue;
                }
                Some(Given::Default) => {
                    let value = Operand::Figurative(zero_or_space(&to.kind).clone());
                    steps.push(Step::Move { from: value, to, node: s.clone(), is_dbcs: false });
                    continue;
                }
                Some(Given::Replacing((_, value, node, is_dbcs))) => (value, node, is_dbcs),
            };
            steps.push(Step::Move { from: value.clone(), to, node: node.clone(), is_dbcs: *is_dbcs });
        }
        Ok(())
    }

    /// The items of one occurrence which INITIALIZE sets, and where they are. Pointers are
    /// among them if `sets_pointers`, see [`Self::is_initialized`], and those without a name with `fillers`.
    fn elementary(&self, id: ItemId, at: usize, sets_pointers: bool, fillers: bool, out: &mut Vec<(usize, ItemId)>) -> Result<()> {
        let item = &self.program.items[id];
        if !item.is_group() {
            if out.len() >= MOST_MOVES {
                return error(&item.node, format!("not supported: INITIALIZE of more than {MOST_MOVES} items with an item after BY"));
            }
            out.push((at, id));
            return Ok(());
        }
        let start = self.layout(id, &item.node)?.offset;
        for &c in item.children.iter().filter(|&&c| self.is_receiver(c, sets_pointers, fillers)) {
            let l = self.layout(c, &self.program.items[c].node)?;
            for n in 0..l.occurrences {
                self.elementary(c, at + (l.offset - start + n * l.size) as usize, sets_pointers, fillers, out)?;
            }
        }
        Ok(())
    }

    /// Whether INITIALIZE of a group comes to a pointer in it, and to an object reference.
    fn addresses_in(&self, id: ItemId) -> (bool, bool) {
        let item = &self.program.items[id];
        let own = (self.pointer_usage(&item.usage).is_some() && !item.is_group(), item.usage == Usage::ObjectReference && !item.is_group());
        let children = item.children.iter().filter(|&&c| self.is_initialized(c, true));
        children.map(|&c| self.addresses_in(c)).fold(own, |a, b| (a.0 || b.0, a.1 || b.1))
    }

    /// Whether INITIALIZE of a group is also for this item in it. Pointers are left out for IBM,
    /// and for Micro Focus unless `sets_pointers`; object references are only there for IBM,
    /// which leaves them out (HRLHLHPDF90B: for Micro Focus they are set as pointers are).
    pub(crate) fn is_initialized(&self, id: ItemId, sets_pointers: bool) -> bool {
        self.is_receiver(id, sets_pointers, false)
    }

    /// The same, with `fillers` also for an elementary item without a name.
    fn is_receiver(&self, id: ItemId, sets_pointers: bool, fillers: bool) -> bool {
        let item = &self.program.items[id];
        let is_unnamed = item.name.is_none() && !item.is_group() && !fillers;
        let is_ibm = self.rules.pointers == Pointers::Ibm;
        let is_pointer = self.pointer_usage(&item.usage).is_some() || item.usage == Usage::ObjectReference && !is_ibm;
        let is_left = is_pointer && (is_ibm || !sets_pointers) || item.usage == Usage::ObjectReference && is_ibm;
        // [MF] An item of a type with CONSTANT is no valid receiving operand of a MOVE (HRLHLHPDF90B).
        item.redefines.is_none() && item.usage != Usage::Index && !is_unnamed && !is_left && !item.keeps_constant
    }

    /// [MF] Refuses pointers, object references and bit data items in what INITIALIZE with FILLER, VALUE or DEFAULT names: not yet.
    fn has_plain_items(&self, node: &Rc<Tree>) -> Result<()> {
        let refused = |name: &str| error(node, format!("not supported: INITIALIZE of {name} with FILLER, VALUE or DEFAULT, as it has pointers, object references or bit data items"));
        if self.bits_place(node)?.is_some() || self.pointer_target(node)?.is_some() || self.object_target(node)?.is_some() {
            return refused(&text_of(node));
        }
        let place = self.changeable(node, Length::Sent)?;
        let owner = self.owner(&place);
        let mut waiting: Vec<ItemId> = place.item.into_iter().collect();
        while let Some(id) = waiting.pop() {
            let item = &owner.program.items[id];
            if !item.is_group() && (owner.pointer_usage(&item.usage).is_some() || item.usage == Usage::ObjectReference || owner.is_bits(id)) {
                return refused(&place.name);
            }
            waiting.extend(item.children.iter().filter(|&&c| owner.program.items[c].redefines.is_none()));
        }
        Ok(())
    }

    /// What an elementary item gets, or `None`: the VALUE phrase comes first, then REPLACING, and then DEFAULT, which also holds if
    /// neither of the others is there (HRLHLHPDF90B, the sending operand of the implicit statements).
    fn given<'r>(&self, id: ItemId, item: &sem::DataItem, kind: &Kind, replacing: Option<&'r [(String, Operand, Rc<Tree>, bool)]>, phrases: &Phrases) -> Result<Option<Given<'r>>> {
        let is_named = match &phrases.values {
            Some(Some(category)) => self.replacement(item, kind, std::slice::from_ref(category))?.is_some(),
            all => all.is_some(),
        };
        if is_named && item.value.is_some() {
            // All occurrences have the same.
            let bytes = self.initial_value(id)?.into_iter().next().map(|(_, bytes)| bytes);
            return Ok(bytes.map(Given::Value));
        }
        if let Some(found) = replacing.map(|all| self.replacement(item, kind, all)).transpose()?.flatten() {
            return Ok(Some(Given::Replacing(found)));
        }
        let is_plain = replacing.is_none() && phrases.values.is_none();
        Ok((is_plain || phrases.default).then_some(Given::Default))
    }

    /// What one occurrence of an item gets.
    fn initial(&self, id: ItemId, replacing: &Option<Replacing>, phrases: &Phrases, sets_pointers: bool) -> Result<Vec<(usize, Vec<u8>)>> {
        let item = &self.program.items[id];
        let layout = self.layout(id, &item.node)?;
        let mut out: Vec<(usize, Vec<u8>)> = Vec::new();
        // [MF] Each gets a MOVE of its bits, see `initialize_bits`.
        if self.is_bits(id) {
            return Ok(out);
        }
        if !item.is_group() {
            let kind = self.kind_of(id)?;
            // NULL; with REPLACING they get a SET, see set_pointers_in.
            if let Kind::Pointer(_) | Kind::Object = kind {
                return Ok(if replacing.is_none() { vec![(0, vec![0; layout.size as usize])] } else { out });
            }
            let value = match self.given(id, item, &kind, replacing.as_deref(), phrases)? {
                None => return Ok(out),
                Some(Given::Value(bytes)) => return Ok(vec![(0, bytes)]),
                Some(Given::Default) => Operand::Figurative(zero_or_space(&kind).clone()),
                Some(Given::Replacing((_, value, node, is_dbcs))) => {
                    let name = item.name.as_deref().unwrap_or("FILLER");
                    // [MF] As a MOVE of the literal.
                    let number = self.number_of_literal(value, name, &kind, layout.size as usize, node, node)?;
                    let value = number.as_ref().unwrap_or(value);
                    match &kind {
                        // [MF] A DBCS literal or SPACE (HRLHLHDBCS16, HRLHLHDBCS01U777).
                        Kind::Dbcs(Some(_), ..) if *is_dbcs || matches!(value, Operand::Figurative(Figurative::Space)) => {}
                        Kind::Dbcs(Some(_), ..) => {
                            return error(node, format!("this cannot be moved to {name}, which is of class DBCS: only a DBCS literal or SPACE can (HRLHLHDBCS16, HRLHLHDBCS01U777)"));
                        }
                        _ => check_move(value, name, &kind, node)?,
                    }
                    value.clone()
                }
            };
            let mut bytes = vec![0; layout.size as usize];
            if kind.is_national() {
                self.check_characters(&value, &item.node)?;
            }
            self.moves_into_float(&kind, &value, &item.node)?;
            match cobaltite_runtime::with_nearest_floats(self.rules.rounds_moved_floats, || move_to(&kind, &mut bytes, source_of(&value))) {
                Ok(()) => {}
                Err(Fault::DbcsSpace) => return error(&item.node, format!("INITIALIZE: {}", Fault::DbcsSpace)),
                Err(_) => return error(&item.node, "the value which it gets from INITIALIZE is not a number"),
            }
            out.push((0, bytes));
            return Ok(out);
        }
        for &c in &item.children {
            let child = &self.program.items[c];
            if !self.is_receiver(c, sets_pointers, phrases.fillers) {
                continue;
            }
            let pieces = self.initial(c, replacing, phrases, sets_pointers)?;
            let l = self.layout(c, &child.node)?;
            for n in 0..l.occurrences {
                let start = (l.offset - layout.offset + n * l.size) as usize;
                for (offset, bytes) in &pieces {
                    match out.last_mut() {
                        Some((at, last)) if *at + last.len() == start + offset => last.extend(bytes),
                        _ => out.push((start + offset, bytes.clone())),
                    }
                }
            }
        }
        Ok(out)
    }

    // -- STRING and UNSTRING -------------------------------------------------

    pub fn string(&mut self, s: &Rc<Tree>) -> Result<()> {
        // Fujitsu: BY CSV-FORMAT or TSV-FORMAT, which is not done.
        if s.has_child("separatedValues") {
            return unsupported(s);
        }
        // Those which are still without their delimiter.
        let (mut items, mut waiting) = (Vec::new(), Vec::new());
        // How many items each DELIMITED phrase has.
        let mut phrases = Vec::new();
        let (mut into, mut pointer, mut receiver) = (None, None, None);
        let mut phrase = String::new();
        for p in parts(s) {
            match p {
                Part::Word(w) => match w.as_str() {
                    "SIZE" => {
                        phrases.push(waiting.len());
                        items.extend(waiting.drain(..).map(|i| (i, None)));
                    }
                    "DELIMITED" | "INTO" | "POINTER" => phrase = w,
                    "STRING" | "BY" | "WITH" => {}
                    _ => return unsupported(s),
                },
                Part::Node(n) if matches!(n.name(), Some("onOverflow" | "notOnOverflow" | "end")) => {}
                Part::Node(n) => match phrase.as_str() {
                    "INTO" => {
                        let place = self.changed(&n)?;
                        if crate::external_float::place_external_float(&place) {
                            return error(&n, format!("not yet: STRING with the external floating-point item {}: no Micro Focus page tells it", place.name));
                        }
                        into = Some(place);
                        receiver = Some(n.clone());
                    }
                    "POINTER" => pointer = Some(self.integer_item(&n)?),
                    "DELIMITED" if !waiting.is_empty() => {
                        let delimiter = self.text_with_dbcs(&n)?;
                        phrases.push(waiting.len());
                        items.extend(waiting.drain(..).map(|i| (i, Some(delimiter.clone()))));
                        phrase.clear();
                    }
                    _ => {
                        let item = self.text_with_dbcs(&n)?;
                        self.refuse_native_characters(&n, &item)?;
                        waiting.push(item);
                        phrase.clear();
                    }
                },
            }
        }
        phrases.push(waiting.len());
        items.extend(waiting.into_iter().map(|i| (i, None)));
        let (Some(into), Some(receiver)) = (into, receiver) else { return unsupported(s) };
        // [GC] A COMP-5 number without a sign and decimals is the bytes of the characters which STRING writes (GCX-069).
        let into = if self.is_native_number(&into) { self.bytes_of_native(&into) } else { into };
        let rules = &self.program.settings.rules;
        if let Err(why) = string_receiver(rules, &into.kind) {
            let place = format!("{} cannot be the target of STRING: {why}", into.name);
            // [MF] A number of USAGE DISPLAY there is the point UDT043: no page tells what the compiler does with the
            // program, as the books of messages give no severity (HRERRHSERR01) and none names it. `unguaranteed`
            // moves the characters as ISO and IBM do.
            if !(rules.dialect().string_receivers == StringReceivers::Point && is_display_number(&into.kind, false)) {
                return error(&receiver, place);
            }
            if let Err(text) = self.decide("UDT043", &place) {
                return error(&receiver, text);
            }
        }
        let space = dbcs_space(&into.kind);
        self.check_dbcs_text(space, items.iter_mut().flat_map(|(i, d)| std::iter::once(i).chain(d.iter_mut())), s, "HRLHLHDBCS19")?;
        if space.is_none() {
            self.same_usage(into.kind.is_national(), items.iter().flat_map(|(i, d)| std::iter::once(i).chain(d)), s)?;
        }
        self.add_with_held(Operation::String { items, into, pointer }, &phrases, s)
    }

    pub fn unstring(&mut self, s: &Rc<Tree>) -> Result<()> {
        // Fujitsu: BY CSV-FORMAT or TSV-FORMAT, which is not done.
        if s.has_child("separatedValues") {
            return unsupported(s);
        }
        let (mut from, mut delimiters, mut into) = (None, Vec::new(), Vec::<Field>::new());
        let (mut pointer, mut tally, mut all) = (None, None, false);
        let mut phrase = String::new();
        let items = self.rules.unstring_items;
        for p in parts(s) {
            let n = match p {
                Part::Word(w) => {
                    match w.as_str() {
                        "ALL" => all = true,
                        "BY" | "IN" | "OR" | "WITH" => {}
                        "UNSTRING" | "DELIMITED" | "INTO" | "DELIMITER" | "COUNT" | "POINTER" | "TALLYING" => phrase = w,
                        _ => return unsupported(s),
                    }
                    continue;
                }
                Part::Node(n) if matches!(n.name(), Some("onOverflow" | "notOnOverflow" | "end")) => continue,
                Part::Node(n) => n,
            };
            match (phrase.as_str(), into.last_mut()) {
                // [MF] A function which gives characters is an item which only cannot be a receiver (HRLHLHPDF792). [IBM] It "can be
                // specified anywhere ... that a data item of class and category alphanumeric is permitted" (p. 498 of SC27-8713-03);
                // [ISO] X3.23a-1989, A-11, syntax rule 3. [GC] So is a literal (measured with cobc 3.2).
                ("UNSTRING", _) if items.takes_functions() && function_in(&n).is_some() => from = Some(self.characters(&n)?),
                ("UNSTRING", _) if items == UnstringItems::AnyUsageAndFloating && n.is_node_named("literal") => from = Some(self.text_with_dbcs(&n)?),
                ("UNSTRING", _) => {
                    let place = self.place(&n, Length::Sent)?;
                    from = Some(Operand::Item(if self.is_native_number(&place) { self.bytes_of_native(&place) } else { place }));
                }
                ("DELIMITED", _) => {
                    let delimiter = self.text_with_dbcs(&n)?;
                    self.refuse_native_characters(&n, &delimiter)?;
                    delimiters.push((delimiter, std::mem::take(&mut all)));
                }
                ("INTO", _) => into.push(Field { to: self.receiver(&n, true)?, delimiter: None, count: None }),
                ("DELIMITER", Some(last)) => {
                    last.delimiter = Some(self.receiver(&n, false)?);
                    phrase = "INTO".into();
                }
                ("COUNT", Some(last)) => {
                    last.count = Some(self.integer_item(&n)?);
                    phrase = "INTO".into();
                }
                ("POINTER", _) => pointer = Some(self.integer_item(&n)?),
                ("TALLYING", _) => tally = Some(self.integer_item(&n)?),
                _ => return unsupported(s),
            }
        }
        let Some(from) = from.filter(|_| !into.is_empty()) else { return unsupported(s) };
        let (name, space) = match &from {
            Operand::Item(from) => {
                if crate::external_float::place_external_float(from) {
                    return error(s, format!("not yet: UNSTRING with the external floating-point item {}: no Micro Focus page tells it", from.name));
                }
                if matches!(&*from.kind, Kind::Number(_) | Kind::Floating(_)) {
                    return error(s, format!("{} is a number, which UNSTRING cannot take apart", from.name));
                }
                if matches!(*from.kind, Kind::Dbcs(None, ..)) {
                    return error(s, format!("not supported: UNSTRING of {}, which has DBCS characters", from.name));
                }
                (from.name.clone(), dbcs_space(&from.kind))
            }
            Operand::Function(_) => ("a function".into(), from.dbcs_space()),
            _ => ("a literal".into(), from.dbcs_space()),
        };
        // The page counts the characters of the receiver, which are those of its picture only with USAGE DISPLAY. [GC] As many as it has
        // bytes (measured with cobc 3.2).
        if let Some(f) = into.iter().find(|f| delimiters.is_empty() && items != UnstringItems::AnyUsageAndFloating && matches!(&*f.to.kind, Kind::Number(n) if !is_shown_as_stored(n.repr))) {
            let place = format!("not supported: UNSTRING into {} without DELIMITED BY, as its USAGE is not DISPLAY and the page of UNSTRING does not tell how many characters such an item takes (HRLHLHPDFC0B)", f.to.name);
            if let Err(text) = self.decide("UAR019", &place) {
                return error(s, text);
            }
        }
        self.check_dbcs_text(space, delimiters.iter_mut().map(|d| &mut d.0), s, "HRLHLHDBCS1A")?;
        // [MF] The pieces are moved as by MOVE (HRLHLHDBCS10), which would pad an alphanumeric item
        // with DBCS spaces, or a DBCS item with half of one (HRLHLHDBCS16).
        if let Some(p) = into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter)).find(|p| dbcs_space(&p.kind).is_some() != space.is_some()) {
            return error(s, format!("not supported: UNSTRING of {} into {}, as one is of class DBCS and the other not, and the MOVE of a piece could need padding which HRLHLHDBCS16 does not tell", name, p.name));
        }
        if space.is_some() {
            return self.add_with_held(Operation::Unstring { from, delimiters, into, pointer, tally }, &[], s);
        }
        let is_national = from.is_national();
        self.same_usage(is_national, delimiters.iter().map(|d| &d.0), s)?;
        if into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter)).any(|p| p.kind.is_national() != is_national) {
            return error(s, "either all items and literals of this statement have national characters, or none");
        }
        self.add_with_held(Operation::Unstring { from, delimiters, into, pointer, tally }, &[], s)
    }

    /// What can get a piece of a text (`is_piece`), or a delimiter. [GC] A piece can go into any of them (measured with cobc 3.2).
    /// [MF] It can go into a number of any USAGE but
    /// floating point, and into an edited item: rule 4 of HRLHLHPDFC0B, in place of rules 2 and 3, forbids these only for
    /// delimiters.
    fn receiver(&self, node: &Rc<Tree>, is_piece: bool) -> Result<Place> {
        let place = self.changed(node)?;
        let is_any = is_piece && self.rules.unstring_items.takes_any_usage();
        match &*place.kind {
            Kind::Floating(_) if is_piece && self.rules.unstring_items == UnstringItems::AnyUsageAndFloating => Ok(place),
            Kind::Edited(_) if is_any => Ok(place),
            Kind::Number(n) if is_any && n.scale >= 0 => Ok(place),
            Kind::Edited(_) | Kind::NationalEdited(_) | Kind::Dbcs(_, cobaltite_runtime::DbcsForm::Edited(_), _) => {
                error(node, format!("not supported: UNSTRING into the edited {}", place.name))
            }
            Kind::Dbcs(None, ..) => error(node, format!("not supported: {} here, which has DBCS characters", place.name)),
            Kind::Number(n) if !is_shown_as_stored(n.repr) || n.scale < 0 => {
                error(node, format!("{} has to have USAGE DISPLAY here", place.name))
            }
            Kind::Floating(_) => error(node, format!("{} has to have USAGE DISPLAY here", place.name)),
            Kind::ExternalFloat(_) => error(node, format!("not yet: UNSTRING with the external floating-point item {}: no Micro Focus page tells it", place.name)),
            _ => Ok(place),
        }
    }

    // -- INSPECT -------------------------------------------------------------

    pub fn inspect(&mut self, s: &Rc<Tree>) -> Result<()> {
        let target = part(s, "identifier")?;
        // [MF] INSPECT of an external floating-point item: the page allows it (HRLHLHPDF90C), not done yet.
        if let Ok(p) = self.place(&target, Length::Sent) {
            if crate::external_float::place_external_float(&p) {
                return error(&target, inspect_external_float(&p.name));
            }
        }
        // Format 3 is executed as two statements, one after the other: the first one waits for the second.
        let is_one = nodes(s).len() == 2;
        let mut tally = None;
        for n in nodes(s).into_iter().filter(|n| !n.is_node_named("identifier")) {
            if n.is_node_named("tallyingPhrase") {
                // It only sends, so it can be a function.
                let item = match self.text_with_dbcs(&target)? {
                    item @ (Operand::Item(_) | Operand::Function(_)) => item,
                    _ => return unsupported(&target),
                };
                let mut phrases = self.tallying(&n)?;
                self.check_trailing(phrases.iter().map(|(p, _)| (p, None)), is_one, &n)?;
                let space = item.dbcs_space();
                self.check_dbcs_text(space, phrases.iter_mut().flat_map(|p| operands_mut(&mut p.0)), &n, "HRLHLHDBCS15")?;
                if space.is_none() {
                    self.same_usage(item.is_national(), phrases.iter().flat_map(|p| operands(&p.0)), &n)?;
                }
                match is_one {
                    true => self.add_tally(item, phrases, s)?,
                    false => tally = Some((item, phrases)),
                }
                continue;
            }
            let item = self.inspected_item(&target)?;
            match n.name().unwrap_or_default() {
                "replacingPhrase" => {
                    let mut phrases = self.replacing(&n)?;
                    self.check_trailing(phrases.iter().map(|(p, by)| (p, Some(by))), is_one, &n)?;
                    let space = dbcs_space(&item.kind);
                    self.check_dbcs_text(space, phrases.iter_mut().flat_map(|(p, by)| operands_mut(p).chain([by])), &n, "HRLHLHDBCS15")?;
                    if space.is_none() {
                        let all = phrases.iter().flat_map(|p| operands(&p.0).chain([&p.1]));
                        self.same_usage(item.kind.is_national(), all, &n)?;
                    }
                    match tally.take() {
                        Some(tally) => self.add_tally_and_replace(tally, (item, phrases), s)?,
                        None => self.add(Operation::Replace { item, phrases }, s),
                    }
                }
                "convertingPhrase" => {
                    let mut all = nodes(&n).into_iter();
                    let (Some(from), Some(to)) = (all.next(), all.next()) else { return unsupported(&n) };
                    let (mut from, mut to) = (self.inspected(&from)?, self.inspected(&to)?);
                    same_size(&from, &to, &n)?;
                    let mut region = Region::default();
                    for l in all {
                        self.location(&l, &mut region)?;
                    }
                    let space = dbcs_space(&item.kind);
                    let all = [&mut from, &mut to].into_iter().chain(region.before.iter_mut()).chain(region.after.iter_mut());
                    self.check_dbcs_text(space, all, &n, "HRLHLHDBCS15")?;
                    if space.is_none() {
                        let all = [&from, &to].into_iter().chain(&region.before).chain(&region.after);
                        self.same_usage(item.kind.is_national(), all, &n)?;
                    }
                    self.add(Operation::Convert { item, from, to, region }, s);
                }
                _ => return unsupported(s),
            }
        }
        Ok(())
    }

    /// What INSPECT does with TRAILING: `types.inspect-trailing`. The books of IBM, ISO 1985 and RM/COBOL up to 9 have none; that of
    /// RM/COBOL 12, whose BEFORE and AFTER count from the end, is not done.
    fn trailing(&self) -> InspectTrailing {
        self.program.settings.rules.inspect_trailing.unwrap_or(InspectTrailing::None)
    }

    /// [MF] TRAILING is a format of its own: one phrase without BEFORE and AFTER, whose items and literals "must be
    /// single-character items" (HRLHLHPDF90C, format 5). Each phrase comes with what is after BY.
    fn check_trailing<'p>(&self, phrases: impl Iterator<Item = (&'p Phrase, Option<&'p Operand>)>, is_one: bool, node: &Tree) -> Result<()> {
        let phrases: Vec<_> = phrases.collect();
        if self.trailing() != InspectTrailing::Format || !phrases.iter().any(|(p, _)| p.search == Search::Trailing) {
            return Ok(());
        }
        let [(phrase, by)] = phrases[..] else { return error(node, NOT_ALONE) };
        if !is_one || phrase.region.before.is_some() || phrase.region.after.is_some() {
            return error(node, NOT_ALONE);
        }
        match phrase.pattern.iter().chain(by).all(is_single) {
            true => Ok(()),
            false => error(node, "what is after TRAILING, and after its BY, has to be a single character (HRLHLHPDF90C, format 5)"),
        }
    }

    fn location(&self, node: &Rc<Tree>, region: &mut Region) -> Result<()> {
        let [text] = nodes(node).try_into().or_else(|_| unsupported(node))?;
        let is_before = upper(node).starts_with("BEFORE");
        let phrase = if is_before { &mut region.before } else { &mut region.after };
        if phrase.is_some() {
            return unsupported(node);
        }
        *phrase = Some(self.inspected(&text)?);
        Ok(())
    }

    fn tallying(&self, node: &Rc<Tree>) -> Result<Vec<(Phrase, Place)>> {
        let (mut out, mut counter) = (Vec::new(), None);
        for n in nodes(node) {
            if n.is_node_named("qualifiedDataName") || n.is_node_named("identifier") {
                counter = Some(self.integer_item(&n)?);
                continue;
            }
            let Some(counter) = &counter else { return unsupported(node) };
            out.extend(self.phrases_of(&n)?.into_iter().map(|(p, _)| (p, counter.clone())));
        }
        Ok(out)
    }

    fn replacing(&self, node: &Rc<Tree>) -> Result<Vec<(Phrase, Operand)>> {
        let mut out = Vec::new();
        for n in nodes(node) {
            for (phrase, by) in self.phrases_of(&n)? {
                let Some(by) = by else { return unsupported(&n) };
                let one = Operand::Figurative(Figurative::Space);
                same_size(phrase.pattern.as_ref().unwrap_or(&one), &by, &n)?;
                out.push((phrase, by));
            }
        }
        Ok(out)
    }

    /// `CHARACTERS ...` or `ALL "A" ... "B" ...`, with what comes after BY.
    fn phrases_of(&self, node: &Rc<Tree>) -> Result<Vec<(Phrase, Option<Operand>)>> {
        let mut out: Vec<(Phrase, Option<Operand>)> = Vec::new();
        let (mut search, mut is_by) = (Search::Characters, false);
        let phrase = |search, pattern| (Phrase { search, pattern, region: Region::default() }, None);
        for p in parts(node) {
            match p {
                Part::Word(w) => match w.as_str() {
                    "CHARACTERS" => out.push(phrase(Search::Characters, None)),
                    "ALL" => search = Search::All,
                    "LEADING" => search = Search::Leading,
                    "FIRST" => search = Search::First,
                    "TRAILING" if self.trailing() != InspectTrailing::None => search = Search::Trailing,
                    "BY" => is_by = true,
                    _ => return unsupported(node),
                },
                Part::Node(n) if n.is_node_named("locationPhrase") => {
                    let Some((phrase, _)) = out.last_mut() else { return unsupported(node) };
                    self.location(&n, &mut phrase.region)?;
                }
                Part::Node(n) if std::mem::take(&mut is_by) => {
                    let Some((_, by)) = out.last_mut() else { return unsupported(node) };
                    let operand = self.inspected(&n)?;
                    self.refuse_native_characters(&n, &operand)?;
                    *by = Some(operand);
                }
                Part::Node(n) => {
                    let operand = self.inspected(&n)?;
                    self.refuse_native_characters(&n, &operand)?;
                    out.push(phrase(search, Some(operand)));
                }
            }
        }
        Ok(out)
    }
}

impl Lowerer<'_> {
    /// What REPLACING gives an elementary item, if it does. [MF] Those of class DBCS of the directive DBCS
    /// are of the categories DBCS, NATIONAL and NATIONAL-EDITED (HRLHLHDBCS14); a DBCS literal is only
    /// for them (HRLHLHDBCS16). With NCHAR, PIC N is of the category NCHAR (HRLHLHEDBC0W).
    fn replacement<'r>(&self, item: &sem::DataItem, kind: &Kind, all: &'r [(String, Operand, Rc<Tree>, bool)]) -> Result<Option<&'r (String, Operand, Rc<Tree>, bool)>> {
        let name = item.name.as_deref().unwrap_or("FILLER");
        if let Kind::Dbcs(Some(_), ..) = kind {
            let mut found = all.iter().filter(|r| matches!(r.0.as_str(), "DBCS" | "NATIONAL" | "NATIONAL-EDITED"));
            let first = found.next();
            // REPLACING NCHAR or JAPANESE: "data items of category NCHAR" are initialized (HRLHLHEDBC0W;
            // additional-topics-49.htm of COBOL 3.2); the two do not go together, nor with DBCS or NATIONAL,
            // see `initialize`, but NATIONAL-EDITED may be there too, which names no item of the category NCHAR.
            let nchar = all.iter().find(|r| matches!(r.0.as_str(), "NCHAR" | "JAPANESE"));
            if self.program.settings.nchar && nchar.is_some() {
                return Ok(nchar);
            }
            // With NCHAR, PIC N is of the category NCHAR, which only REPLACING NCHAR or JAPANESE initializes
            // (HRLHLHEDBC0W).
            if let (true, Some(r)) = (self.program.settings.nchar, first) {
                return error(
                    &r.2,
                    format!("not supported: INITIALIZE of {name} with REPLACING {}, as with NCHAR it is of the category NCHAR, which only REPLACING NCHAR or JAPANESE initializes (HRLHLHEDBC0W)", r.0),
                );
            }
            if self.program.settings.nchar {
                return Ok(None);
            }
            if let (Some(_), Some(r)) = (first, found.next()) {
                return error(&r.2, format!("not supported: INITIALIZE of {name} with REPLACING of more than one of DBCS, NATIONAL and NATIONAL-EDITED, as HRLHLHDBCS14 does not tell which"));
            }
            return Ok(first);
        }
        let category = category(item, kind);
        match all.iter().find(|r| r.0 == category) {
            Some(r) if r.3 => error(&r.2, format!("not supported: moving a DBCS literal to {name}, which is not of class DBCS, as the page does not mix them (HRLHLHDBCS16)")),
            found => Ok(found),
        }
    }
}

/// The name which REPLACING has for it.
fn category(item: &sem::DataItem, kind: &Kind) -> &'static str {
    let is_alphabetic = item.picture.as_ref().is_some_and(|p| p.category == Category::Alphabetic);
    match kind {
        Kind::Number(_) | Kind::Floating(_) => "NUMERIC",
        k if k.numeric_editing().is_some() => "NUMERIC-EDITED",
        Kind::National | Kind::RightNational => "NATIONAL",
        Kind::NationalEdited(_) => "NATIONAL-EDITED",
        Kind::Dbcs(..) => "DBCS",
        Kind::Edited(_) => "ALPHANUMERIC-EDITED",
        _ if is_alphabetic => "ALPHABETIC",
        _ => "ALPHANUMERIC",
    }
}

const NOT_ALONE: &str = "not supported: INSPECT with TRAILING and also BEFORE, AFTER or another phrase, which its format does not have (HRLHLHPDF90C, format 5)";

/// All which a phrase of INSPECT has.
fn operands(p: &Phrase) -> impl Iterator<Item = &Operand> {
    p.pattern.iter().chain(&p.region.before).chain(&p.region.after)
}

fn operands_mut(p: &mut Phrase) -> impl Iterator<Item = &mut Operand> {
    p.pattern.iter_mut().chain(p.region.before.iter_mut()).chain(p.region.after.iter_mut())
}

/// Whether a number has a character for each of its digits.
fn is_shown_as_stored(repr: Repr) -> bool {
    matches!(repr, Repr::Zoned(_) | Repr::National(_))
}

/// [MF] The DBCS space of an item of class DBCS of the directive DBCS.
fn dbcs_space(kind: &Kind) -> Option<[u8; 2]> {
    match kind {
        Kind::Dbcs(space, ..) => *space,
        _ => None,
    }
}

/// Whether STRING can put its characters into an item of this kind in the dialect of `syntax`, or the rule
/// which forbids it. Each dialect has its own:
///
/// - [MF] identifier-3 "must represent an elementary alphanumeric data item without editing symbols or the
///   JUSTIFIED clause" (HRLHLHPDFC07 of Enterprise Developer 2.1 to 2.3, rule 3 of the ja page; NE 3.0
///   lrpdfc.htm; VC 12.0 hTLo1dF188xJCHq_aJW34Q). No version or icon allows a number.
/// - [ISO] COBOL 85 asks only for USAGE DISPLAY, neither edited nor JUSTIFIED (ANSI X3.23-1985 6.25.3, VI-131,
///   syntax rules 2 and 4); 2002 adds NATIONAL (ISO/IEC FCD 1989:2001 14.10.39.2, syntax rules 1 and 4; CD 1.2
///   2009 14.9.39.2). The characters are moved as from alphanumeric to alphanumeric, without space filling
///   (general rule 4a), so into a number its bytes.
/// - [IBM] All identifiers but the pointer DISPLAY, DISPLAY-1 or NATIONAL; identifier-3 not numeric-edited,
///   alphanumeric-edited, national-edited or external floating point, and not JUSTIFIED (Enterprise COBOL 4.2
///   Language Reference, STRING statement, p. 462).
/// - [GC] cobc 3.2 takes a number of USAGE DISPLAY with every -std and puts the bytes there: "12" "34" into
///   PIC 9(010) VALUE 0 gives 1234000000. It also puts the bytes into edited and JUSTIFIED items as they are,
///   left-justified: "abcdef" into X/XX is abcd (measured). Binary and national edited items are not done.
/// - [RM] The usage "must be DISPLAY", and identifier-3 is neither edited nor JUSTIFIED (Language Reference 12, PDF p. 441).
fn string_receiver(rules: &cobaltite_rules::Rules, kind: &Kind) -> std::result::Result<(), String> {
    if matches!(kind, Kind::Text | Kind::National | Kind::Dbcs(Some(_), cobaltite_runtime::DbcsForm::Left, _)) {
        return Ok(());
    }
    // COBOL 85 has no national items; 2002, IBM and GnuCOBOL take USAGE NATIONAL too.
    let takes = match rules.dialect().string_receivers {
        StringReceivers::Display => is_display_number(kind, false),
        StringReceivers::DisplayOrNational => is_display_number(kind, true),
        StringReceivers::Characters => is_display_number(kind, true) || matches!(kind, Kind::Edited(_) | Kind::RightText),
        StringReceivers::None | StringReceivers::Point => false,
    };
    if takes {
        return Ok(());
    }
    let (family, version) = rules.dialect_for_texts();
    match family {
        "MF" => Err("identifier-3 must be an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause (HRLHLHPDFC07)".into()),
        "ISO" if version == Some("1985") => Err("identifier-3 must be of USAGE DISPLAY, and neither edited nor JUSTIFIED (ANSI X3.23-1985 6.25.3, VI-131, syntax rules 2 and 4)".into()),
        "ISO" => Err("identifier-3 must be of USAGE DISPLAY or NATIONAL, and neither edited nor JUSTIFIED (ISO/IEC FCD 1989:2001 14.10.39.2, syntax rules 1 and 4)".into()),
        "GC" => Err("not supported: a binary, packed, floating-point or national edited item there".into()),
        "RM" => Err("identifier-3 must be of USAGE DISPLAY, and neither edited nor JUSTIFIED (RM/COBOL Language Reference 12, PDF p. 441)".into()),
        "IBM" => Err("identifier-3 must be of usage DISPLAY, DISPLAY-1 or NATIONAL, neither edited nor external floating point, and not JUSTIFIED (Enterprise COBOL 4.2 Language Reference, STRING statement, p. 462)".into()),
        _ => Err("Cobaltite takes there only an alphanumeric, national or DBCS item which is not JUSTIFIED, as the rules for other receivers were looked up only in the manuals of Micro Focus, ISO, IBM, RM/COBOL and GnuCOBOL".into()),
    }
}

/// A number of USAGE DISPLAY, or with `national` of USAGE NATIONAL too, whose bytes are characters.
fn is_display_number(kind: &Kind, national: bool) -> bool {
    matches!(kind, Kind::Number(n) if matches!(n.repr, Repr::Zoned(_)) || national && matches!(n.repr, Repr::National(_)))
}

fn is_signed(kind: &Kind) -> bool {
    matches!(kind, Kind::Number(n) if n.signed)
}

/// How many characters an operand of INSPECT has, if that is known before the program runs.
fn length(o: &Operand) -> Option<usize> {
    match o {
        // Otherwise it is known when the program runs.
        Operand::Item(p) if p.part.is_some() || p.varies() => None,
        Operand::Item(p) => match &*p.kind {
            // Without its sign.
            Kind::Number(n) => Some(n.digits_shown(p.size) as usize),
            k => Some(p.size / if k.is_wide() { 2 } else { 1 }),
        },
        Operand::Function(_) => None,
        Operand::Text(t) => Some(t.len()),
        Operand::National(t) => Some(t.len() / 2),
        _ => Some(1),
    }
}

/// Whether an operand of INSPECT has one character whenever the program runs, as `X(3:1)`.
fn is_single(o: &Operand) -> bool {
    match o {
        Operand::Item(p) => match p.part.as_deref() {
            Some(part) => matches!(&part.length, Some(Expression::Number(n)) if n.value == 1 && n.scale == 0),
            None => length(o) == Some(1),
        },
        _ => length(o) == Some(1),
    }
}

/// `by` can be a figurative constant for any number of characters. Others are
/// one character.
fn same_size(a: &Operand, by: &Operand, node: &Tree) -> Result<()> {
    match (length(a), length(by)) {
        _ if matches!(by, Operand::Figurative(_)) => Ok(()),
        (Some(a), Some(b)) if a != b => error(node, format!("{a} characters cannot be replaced by {b}")),
        _ => Ok(()),
    }
}

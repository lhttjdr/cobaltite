//! INITIALIZE, STRING, UNSTRING and INSPECT.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{move_to, Fault, Repr};
use cobaltite_semantics::{self as sem, Category, ItemId, Usage};

use crate::lower::{source_of, zero_or_space, Lowerer};
use crate::statements::{check_move, part};
use crate::syntax::{error, nodes, parts, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// INITIALIZE makes no more than so many of them.
const MOST_MOVES: usize = 100_000;

/// Which categories INITIALIZE REPLACING is for, and what their items get.
type Replacing = Vec<(String, Operand, Rc<Tree>)>;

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
                    error(node, format!("{} has to be an integer with USAGE DISPLAY here", p.name))
                }
                Kind::Floating(_) => error(node, format!("{} has to be an integer with USAGE DISPLAY here", p.name)),
                _ => Ok(operand),
            },
            _ => Ok(operand),
        }
    }

    /// The same for INSPECT, which does not look at signs. For GnuCOBOL that is
    /// so only for the item itself: it finds the bytes of others as they are.
    fn inspected(&self, node: &Rc<Tree>) -> Result<Operand> {
        let operand = self.characters_with_national(node)?;
        match &operand {
            Operand::Item(Place { name, kind, .. }) if !self.rules.is_limited() && is_signed(kind) => {
                error(node, format!("not supported: {name} in a phrase of INSPECT, as it has a sign"))
            }
            _ => Ok(operand),
        }
    }

    fn inspected_item(&self, node: &Rc<Tree>) -> Result<Place> {
        match self.characters_with_national(node)? {
            Operand::Item(p) => Ok(p),
            _ => unsupported(node),
        }
    }

    /// An item for an integer, such as that of a POINTER phrase.
    fn integer_item(&self, node: &Rc<Tree>) -> Result<Place> {
        let place = self.place(node)?;
        match &*place.kind {
            Kind::Number(n) if n.scale == 0 => Ok(place),
            _ => error(node, format!("{} is not an integer", place.name)),
        }
    }

    // -- INITIALIZE ----------------------------------------------------------

    pub fn initialize(&mut self, s: &Rc<Tree>) -> Result<()> {
        let (mut targets, mut replacing) = (Vec::new(), None);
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
                        // These would be a SET of each such item (HRLHLHPDF90B).
                        if matches!(upper(&category).as_str(), "DATA-POINTER" | "PROGRAM-POINTER" | "FUNCTION-POINTER" | "OBJECT-REFERENCE") {
                            return error(&e, format!("not supported: INITIALIZE with REPLACING {}", upper(&category)));
                        }
                        all.push((upper(&category), self.operand(&node)?, node));
                    }
                    replacing = Some(all);
                }
                _ => return unsupported(&n),
            }
        }
        for t in targets {
            if let Some(p) = self.pointer_target(&t)? {
                // For Micro Focus they are made NULL from MF15 on, which DIALECT"MF" is, as
                // the directive INITPTR is on by default (HRLHLHPDF90B and its page).
                if self.rules.pointers == cobaltite_rules::Pointers::Ibm {
                    return error(&t, format!("INITIALIZE cannot be used for {}, which is a pointer", p.name));
                }
                if replacing.is_none() {
                    self.add(Operation::Point { to: vec![p], at: Address::Null }, s);
                }
                continue;
            }
            if let Some(p) = self.object_target(&t)? {
                return error(&t, format!("INITIALIZE cannot be used for {}, which is an object reference", p.name));
            }
            let place = self.initialized(&t)?;
            if place.part.is_some() && replacing.is_none() {
                self.add(Operation::Move { from: Operand::Figurative(Figurative::Space), to: vec![place] }, s);
                continue;
            }
            let owner = self.owner(&place);
            let item = place.item.filter(|&i| {
                let item = &owner.program.items[i];
                place.part.is_none() && item.renames.is_none() && item.usage != Usage::Index
            });
            let Some(item) = item else { return unsupported(&t) };
            if replacing.iter().flatten().any(|r| matches!(r.1, Operand::Item(_))) {
                self.initialize_by_moves(&place, item, replacing.as_deref().unwrap_or_default(), s)?;
                continue;
            }
            let pieces = owner.initial(item, &replacing)?;
            if !pieces.is_empty() {
                self.add(Operation::Fill { to: place, pieces }, s);
            }
        }
        Ok(())
    }

    /// With items after BY: a MOVE for each elementary item, as their values
    /// are only known then.
    fn initialize_by_moves(&mut self, place: &Place, item: ItemId, replacing: &[(String, Operand, Rc<Tree>)], s: &Rc<Tree>) -> Result<()> {
        if place.cut.is_some() {
            return error(s, format!("not supported: INITIALIZE with an item after BY for {}, which is of variable length", place.name));
        }
        let mut all = Vec::new();
        self.owner(place).elementary(item, 0, &mut all)?;
        for (offset, id) in all {
            let owner = self.owner(place);
            let (item, kind) = (&owner.program.items[id], owner.kind_of(id)?);
            // Pointers are only changed without REPLACING.
            if let Kind::Pointer(_) = kind {
                continue;
            }
            let category = category(item, &kind);
            let Some((_, value, node)) = replacing.iter().find(|r| r.0 == category) else { continue };
            let to = Place {
                name: item.name.clone().unwrap_or_else(|| "FILLER".into()),
                address: place.address + offset,
                size: owner.layout(id, &item.node)?.size as usize,
                kind: kind.into(),
                item: Some(id),
                ..place.clone()
            };
            self.move_to(value.clone(), vec![(to, node.clone())], s)?;
        }
        Ok(())
    }

    /// The items of one occurrence which INITIALIZE sets, and where they are.
    fn elementary(&self, id: ItemId, at: usize, out: &mut Vec<(usize, ItemId)>) -> Result<()> {
        let item = &self.program.items[id];
        if !item.is_group() {
            if out.len() >= MOST_MOVES {
                return error(&item.node, format!("not supported: INITIALIZE of more than {MOST_MOVES} items with an item after BY"));
            }
            out.push((at, id));
            return Ok(());
        }
        let start = self.layout(id, &item.node)?.offset;
        for &c in item.children.iter().filter(|&&c| self.is_initialized(c)) {
            let l = self.layout(c, &self.program.items[c].node)?;
            for n in 0..l.occurrences {
                self.elementary(c, at + (l.offset - start + n * l.size) as usize, out)?;
            }
        }
        Ok(())
    }

    /// Whether INITIALIZE of a group is also for this item in it.
    fn is_initialized(&self, id: ItemId) -> bool {
        let item = &self.program.items[id];
        let is_unnamed = item.name.is_none() && !item.is_group();
        let is_left =
            self.pointer_usage(&item.usage).is_some() && self.rules.pointers == cobaltite_rules::Pointers::Ibm || item.usage == Usage::ObjectReference;
        item.redefines.is_none() && item.usage != Usage::Index && !is_unnamed && !is_left
    }

    /// What one occurrence of an item gets.
    fn initial(&self, id: ItemId, replacing: &Option<Replacing>) -> Result<Vec<(usize, Vec<u8>)>> {
        let item = &self.program.items[id];
        let layout = self.layout(id, &item.node)?;
        let mut out: Vec<(usize, Vec<u8>)> = Vec::new();
        if !item.is_group() {
            let kind = self.kind_of(id)?;
            if let Kind::Pointer(_) = kind {
                return Ok(if replacing.is_none() { vec![(0, vec![0; layout.size as usize])] } else { out });
            }
            let value = match replacing {
                None => Operand::Figurative(zero_or_space(&kind).clone()),
                Some(all) => {
                    let category = category(item, &kind);
                    let Some((_, value, node)) = all.iter().find(|r| r.0 == category) else { return Ok(out) };
                    check_move(value, item.name.as_deref().unwrap_or("FILLER"), &kind, node)?;
                    value.clone()
                }
            };
            let mut bytes = vec![0; layout.size as usize];
            if kind.is_national() {
                self.check_characters(&value, &item.node)?;
            }
            match move_to(&kind, &mut bytes, source_of(&value)) {
                Ok(()) => {}
                Err(Fault::DbcsSpace) => return error(&item.node, format!("INITIALIZE: {}", Fault::DbcsSpace)),
                Err(_) => return error(&item.node, "the value which it gets from INITIALIZE is not a number"),
            }
            out.push((0, bytes));
            return Ok(out);
        }
        for &c in &item.children {
            let child = &self.program.items[c];
            if !self.is_initialized(c) {
                continue;
            }
            let pieces = self.initial(c, replacing)?;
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
        // Those which are still without their delimiter.
        let (mut items, mut waiting) = (Vec::new(), Vec::new());
        let (mut into, mut pointer) = (None, None);
        let mut phrase = String::new();
        for p in parts(s) {
            match p {
                Part::Word(w) => match w.as_str() {
                    "SIZE" => items.extend(waiting.drain(..).map(|i| (i, None))),
                    "DELIMITED" | "INTO" | "POINTER" => phrase = w,
                    "STRING" | "BY" | "WITH" => {}
                    _ => return unsupported(s),
                },
                Part::Node(n) if matches!(n.name(), Some("onOverflow" | "notOnOverflow" | "end")) => {}
                Part::Node(n) => match phrase.as_str() {
                    "INTO" => into = Some(self.changed(&n)?),
                    "POINTER" => pointer = Some(self.integer_item(&n)?),
                    "DELIMITED" if !waiting.is_empty() => {
                        let delimiter = self.characters_with_national(&n)?;
                        items.extend(waiting.drain(..).map(|i| (i, Some(delimiter.clone()))));
                        phrase.clear();
                    }
                    _ => {
                        waiting.push(self.characters_with_national(&n)?);
                        phrase.clear();
                    }
                },
            }
        }
        items.extend(waiting.into_iter().map(|i| (i, None)));
        let Some(into) = into else { return unsupported(s) };
        if !matches!(&*into.kind, Kind::Text | Kind::National) {
            return error(s, format!("{} cannot be the target of STRING", into.name));
        }
        self.same_usage(into.kind.is_national(), items.iter().flat_map(|(i, d)| std::iter::once(i).chain(d)), s)?;
        self.add(Operation::String { items, into, pointer }, s);
        Ok(())
    }

    pub fn unstring(&mut self, s: &Rc<Tree>) -> Result<()> {
        let (mut from, mut delimiters, mut into) = (None, Vec::new(), Vec::<Field>::new());
        let (mut pointer, mut tally, mut all) = (None, None, false);
        let mut phrase = String::new();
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
                ("UNSTRING", _) => from = Some(self.place(&n)?),
                ("DELIMITED", _) => delimiters.push((self.characters_with_national(&n)?, std::mem::take(&mut all))),
                ("INTO", _) => into.push(Field { to: self.receiver(&n)?, delimiter: None, count: None }),
                ("DELIMITER", Some(last)) => {
                    last.delimiter = Some(self.receiver(&n)?);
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
        if matches!(&*from.kind, Kind::Number(_) | Kind::Floating(_)) {
            return error(s, format!("{} is a number, which UNSTRING cannot take apart", from.name));
        }
        if *from.kind == Kind::Dbcs {
            return error(s, format!("not supported: UNSTRING of {}, which has DBCS characters", from.name));
        }
        let is_national = from.kind.is_national();
        self.same_usage(is_national, delimiters.iter().map(|d| &d.0), s)?;
        if into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter)).any(|p| p.kind.is_national() != is_national) {
            return error(s, "either all items and literals of this statement have national characters, or none");
        }
        self.add(Operation::Unstring { from, delimiters, into, pointer, tally }, s);
        Ok(())
    }

    /// What can get a piece of a text.
    fn receiver(&self, node: &Rc<Tree>) -> Result<Place> {
        let place = self.changed(node)?;
        match &*place.kind {
            Kind::Edited(_) | Kind::NationalEdited(_) => {
                error(node, format!("not supported: UNSTRING into the edited {}", place.name))
            }
            Kind::Dbcs => error(node, format!("not supported: {} here, which has DBCS characters", place.name)),
            Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_) | Repr::National(_)) || n.scale < 0 => {
                error(node, format!("{} has to have USAGE DISPLAY here", place.name))
            }
            Kind::Floating(_) => error(node, format!("{} has to have USAGE DISPLAY here", place.name)),
            _ => Ok(place),
        }
    }

    // -- INSPECT -------------------------------------------------------------

    pub fn inspect(&mut self, s: &Rc<Tree>) -> Result<()> {
        let target = part(s, "identifier")?;
        for n in nodes(s) {
            let item = self.inspected_item(&target)?;
            match n.name().unwrap_or_default() {
                "identifier" => {}
                "tallyingPhrase" => {
                    let phrases = self.tallying(&n)?;
                    self.same_usage(item.kind.is_national(), phrases.iter().flat_map(|p| operands(&p.0)), &n)?;
                    self.add(Operation::Tally { item, phrases }, s);
                }
                "replacingPhrase" => {
                    let phrases = self.replacing(&n)?;
                    let all = phrases.iter().flat_map(|p| operands(&p.0).chain([&p.1]));
                    self.same_usage(item.kind.is_national(), all, &n)?;
                    self.add(Operation::Replace { item, phrases }, s);
                }
                "convertingPhrase" => {
                    let mut all = nodes(&n).into_iter();
                    let (Some(from), Some(to)) = (all.next(), all.next()) else { return unsupported(&n) };
                    let (from, to) = (self.inspected(&from)?, self.inspected(&to)?);
                    same_size(&from, &to, &n)?;
                    let mut region = Region::default();
                    for l in all {
                        self.location(&l, &mut region)?;
                    }
                    let all = [&from, &to].into_iter().chain(&region.before).chain(&region.after);
                    self.same_usage(item.kind.is_national(), all, &n)?;
                    self.add(Operation::Convert { item, from, to, region }, s);
                }
                _ => return unsupported(s),
            }
        }
        Ok(())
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
            if n.is_node_named("qualifiedDataName") {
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
                    "BY" => is_by = true,
                    _ => return unsupported(node),
                },
                Part::Node(n) if n.is_node_named("locationPhrase") => {
                    let Some((phrase, _)) = out.last_mut() else { return unsupported(node) };
                    self.location(&n, &mut phrase.region)?;
                }
                Part::Node(n) if std::mem::take(&mut is_by) => {
                    let Some((_, by)) = out.last_mut() else { return unsupported(node) };
                    *by = Some(self.inspected(&n)?);
                }
                Part::Node(n) => out.push(phrase(search, Some(self.inspected(&n)?))),
            }
        }
        Ok(out)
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
        Kind::Dbcs => "DBCS",
        Kind::Edited(_) => "ALPHANUMERIC-EDITED",
        _ if is_alphabetic => "ALPHABETIC",
        _ => "ALPHANUMERIC",
    }
}

/// All which a phrase of INSPECT has.
fn operands(p: &Phrase) -> impl Iterator<Item = &Operand> {
    p.pattern.iter().chain(&p.region.before).chain(&p.region.after)
}

fn is_signed(kind: &Kind) -> bool {
    matches!(kind, Kind::Number(n) if n.signed)
}

/// `by` can be a figurative constant for any number of characters. Others are
/// one character.
fn same_size(a: &Operand, by: &Operand, node: &Tree) -> Result<()> {
    let size = |o: &Operand| match o {
        // Otherwise it is known when the program runs.
        Operand::Item(p) if p.part.is_some() || p.varies() => None,
        Operand::Item(p) => match &*p.kind {
            // Without its sign.
            Kind::Number(n) => Some(n.digits as usize),
            k => Some(p.size / if k.is_national() { 2 } else { 1 }),
        },
        Operand::Function(_) => None,
        Operand::Text(t) => Some(t.len()),
        Operand::National(t) => Some(t.len() / 2),
        _ => Some(1),
    };
    match (size(a), size(by)) {
        _ if matches!(by, Operand::Figurative(_)) => Ok(()),
        (Some(a), Some(b)) if a != b => error(node, format!("{a} characters cannot be replaced by {b}")),
        _ => Ok(()),
    }
}

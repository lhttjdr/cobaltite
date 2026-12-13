//! From the semantic model to the intermediate representation: the data, and
//! what holds the rest together.

use std::collections::HashMap;
use std::rc::Rc;

use koopa_core::trees::Tree;
use koopa_runtime::{move_to, Editing, Kind, Number, Repr, SignPlace, Source};
use koopa_semantics as sem;
use sem::{Category, Certainty, Definition, ItemId, Outcome, Section, Usage};

use crate::syntax::*;
use crate::*;

#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// The one the model was made for. Only the rules of IBM are known.
    pub dialect: sem::Dialect,
    /// Whether the source is in UTF-8. If not, the bytes of characters other
    /// than ASCII are not known, and they are not accepted in literals.
    pub utf8: bool,
}

/// The digits of the largest numbers, with ARITH(COMPAT).
const MAX_ITEM_DIGITS: u32 = 18;

/// More than any compiler allows.
const MAX_MEMORY: u64 = 1 << 31;

pub(crate) struct Lowerer<'a> {
    pub program: &'a sem::Program,
    id: sem::ProgramId,
    utf8: bool,
    outcomes: HashMap<*const Tree, &'a Outcome>,
    /// Where level 01 and 77 items start. Not for those of the LINKAGE SECTION
    /// which are not parameters.
    records: HashMap<ItemId, (Area, usize)>,
    /// Where records of the program itself end, by where they start.
    extents: HashMap<usize, usize>,
    parameters: Vec<ItemId>,
    local: Vec<Range<usize>>,
    /// For each file of the program; `None` if it is not supported.
    pub files: Vec<Option<File>>,
    indexes: Vec<usize>,
    size: usize,
    pub return_code: Place,
    pub blocks: Vec<Block>,
    /// The one which operations are added to.
    pub current: BlockId,
    /// For each section and paragraph.
    pub starts: Vec<BlockId>,
    pub ends: Vec<BlockId>,
    /// Phrases which belong to another statement than the one they are in.
    pub taken: Vec<Rc<Tree>>,
    pub errors: Vec<Error>,
}

/// Makes programs from those of the model: one for each, in the same order.
pub fn lower(model: &sem::Model, options: Options) -> std::result::Result<Vec<Program>, Vec<Error>> {
    let whole = |text: &str| vec![Error { position: Position::default(), text: text.into() }];
    if options.dialect != sem::Dialect::Ibm {
        return Err(whole("only the rules of IBM Enterprise COBOL are known"));
    }
    if model.programs.is_empty() {
        return Err(whole("there is no program"));
    }
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    for id in 0..model.programs.len() {
        match program(model, id, options.utf8) {
            Ok(p) => out.push(p),
            Err(all) => {
                // What is in a program is in the one which contains it as well.
                for e in all {
                    if !errors.contains(&e) {
                        errors.push(e);
                    }
                }
            }
        }
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}

/// Puts the programs of several source files together.
pub fn join(files: Vec<Vec<Program>>) -> Vec<Program> {
    let mut out: Vec<Program> = Vec::new();
    for programs in files {
        let before = out.len();
        out.extend(programs.into_iter().map(|p| Program { parent: p.parent.map(|i| i + before), ..p }));
    }
    out
}

fn program(model: &sem::Model, id: sem::ProgramId, utf8: bool) -> std::result::Result<Program, Vec<Error>> {
    let p = &model.programs[id];
    let wrong = |text: String| vec![Error { position: position(&p.node), text }];
    let Some(heading) = below(&p.node, "programIdParagraph").filter(|_| !p.is_object) else {
        return Err(wrong(format!("not supported: {} is not a program", p.name)));
    };
    let Some(division) = below(&p.node, "procedureDivision") else {
        return Err(wrong(format!("{} has no PROCEDURE DIVISION", p.name)));
    };
    let says = |word: &str| parts(&heading).iter().any(|p| matches!(p, crate::syntax::Part::Word(w) if w == word));
    if says("RECURSIVE") {
        return Err(wrong(format!("not supported: {} is RECURSIVE", p.name)));
    }
    let mut l = Lowerer {
        program: p,
        id,
        utf8,
        outcomes: p.references.iter().map(|r| (Rc::as_ptr(&r.node), &r.outcome)).collect(),
        records: HashMap::new(),
        extents: HashMap::new(),
        parameters: Vec::new(),
        local: Vec::new(),
        files: Vec::new(),
        indexes: Vec::new(),
        size: 0,
        return_code: hidden("RETURN-CODE", 0, 4),
        blocks: Vec::new(),
        current: 0,
        starts: Vec::new(),
        ends: Vec::new(),
        taken: Vec::new(),
        errors: Vec::new(),
    };
    l.check();
    l.parameters = l.header(&division).unwrap_or_else(|e| {
        l.fail(e);
        Vec::new()
    });
    l.storage();
    let values = l.initial_values();
    l.describe_files();
    l.entry_and_procedures(&division);
    l.check_files();
    if !l.errors.is_empty() {
        return Err(l.errors);
    }
    let mut memory = vec![0; l.size];
    for (address, bytes) in values {
        memory[address..address + bytes.len()].copy_from_slice(&bytes);
    }
    Ok(Program {
        name: program_name(&p.name),
        parent: p.parent,
        is_common: says("COMMON"),
        is_initial: p.is_initial,
        parameters: l.parameters.iter().map(|&i| p.items[i].name.clone().unwrap_or_default()).collect(),
        files: l.files.into_iter().flatten().collect(),
        memory,
        local: l.local,
        blocks: l.blocks,
        entry: 0,
        procedures: p.procedures.iter().map(|x| x.name.clone()).collect(),
        return_code: l.return_code,
    })
}

/// It can be written as a literal.
fn program_name(name: &str) -> String {
    name.trim_matches(['"', '\'']).trim().to_uppercase()
}

fn hidden(name: &str, address: usize, digits: u32) -> Place {
    let kind = Rc::new(Kind::Number(Number::counter(digits)));
    let size = if digits <= 4 { 2 } else if digits <= 9 { 4 } else { 8 };
    Place { name: name.into(), area: Area::Own, address, size, kind, subscripts: Vec::new(), part: None, item: None }
}

impl Lowerer<'_> {
    pub fn fail(&mut self, e: Error) {
        if !self.errors.iter().any(|x| x.position == e.position && x.text == e.text) {
            self.errors.push(e);
        }
    }

    /// What was found wrong or not understood before.
    fn check(&mut self) {
        for n in sem::not_understood(&self.program.node) {
            let at = n.tokens.first().map(|t| {
                let p = t.start();
                Position { file: p.resource().cloned(), line: p.linenumber, column: p.position_in_line }
            });
            self.fail(Error { position: at.unwrap_or_default(), text: format!("not understood: {}", n.text()) });
        }
        for g in &self.program.gaps {
            self.fail(Error { position: position(g), text: format!("something is missing here: {}", text_of(g)) });
        }
        for i in self.program.issues.iter().filter(|i| i.certainty == Certainty::Sure) {
            self.fail(Error { position: position(&i.node), text: i.text.clone() });
        }
    }

    // -- memory --------------------------------------------------------------

    /// A number for the program's own use.
    pub fn counter(&mut self, name: &str, digits: u32) -> Place {
        let place = hidden(name, self.size, digits);
        self.size += place.size;
        place
    }

    /// Characters for the program's own use.
    pub fn temporary(&mut self, name: &str, size: usize) -> Place {
        let place = Place { size, kind: Rc::new(Kind::Text), ..hidden(name, self.size, 4) };
        self.size += size;
        place
    }

    fn storage(&mut self) {
        let number = Number { repr: Repr::Binary, ..Number::counter(4) };
        self.return_code = Place { kind: Rc::new(Kind::Number(number)), ..self.counter("RETURN-CODE", 4) };
        let p = self.program;
        for (i, item) in p.items.iter().enumerate() {
            if item.parent.is_some() || item.section == Section::Other {
                continue;
            }
            let name = item.name.as_deref().unwrap_or("FILLER");
            // Those of a file share their storage.
            let shares = item.redefines.or_else(|| item.file.map(|f| p.files[f].records[0]).filter(|&r| r != i));
            let shared = shares.and_then(|r| self.records.get(&r)).copied();
            let place = match (item.section, shared) {
                (_, Some(place)) => place,
                (Section::Linkage, None) => match self.parameters.iter().position(|&x| x == i) {
                    Some(n) => (Area::Parameter(n), 0),
                    None => continue,
                },
                _ => (Area::Own, self.size),
            };
            let Some(layout) = item.layout else {
                let text = format!("the length of {name} is not known");
                self.fail(Error { position: position(&item.node), text });
                continue;
            };
            if item.external {
                self.fail(Error { position: position(&item.node), text: format!("not supported: {name} is EXTERNAL") });
            }
            if place.1 as u64 + layout.total() > MAX_MEMORY {
                self.fail(Error { position: position(&item.node), text: "there is too much data".into() });
                return;
            }
            self.records.insert(i, place);
            if place.0 == Area::Own {
                let end = place.1 + layout.total() as usize;
                self.size = self.size.max(end);
                let extent = self.extents.entry(place.1).or_default();
                *extent = end.max(*extent);
                if item.section == Section::LocalStorage {
                    self.local.push(place.1..end);
                }
            }
        }
        for i in 0..p.indexes.len() {
            let address = self.counter(&p.indexes[i].name, 9).address;
            self.indexes.push(address);
        }
    }

    fn initial_values(&mut self) -> Vec<(usize, Vec<u8>)> {
        let p = self.program;
        let mut out = Vec::new();
        for (i, item) in p.items.iter().enumerate() {
            let is_own = self.records.get(&p.record_of(i)).is_some_and(|r| r.0 == Area::Own);
            if item.value.is_none() || !is_own {
                continue;
            }
            match self.initial_value(i) {
                Ok(values) => out.extend(values),
                Err(e) => self.fail(e),
            }
        }
        out
    }

    /// The bytes of all occurrences.
    fn initial_value(&self, id: ItemId) -> Result<Vec<(usize, Vec<u8>)>> {
        let item = &self.program.items[id];
        let clause = item.node.child_named("valueClause").expect("the clause of the value");
        let literal = match nodes(&clause).as_slice() {
            [one] => self.literal(one)?,
            _ => return unsupported(&clause),
        };
        let (kind, layout) = (self.kind(id)?, self.layout(id, &item.node)?);
        let mut bytes = vec![0; layout.size as usize];
        // It is not edited, nor put to the right.
        let kind = match &*kind {
            Kind::Number(n) => {
                let number = match &literal {
                    Operand::Number(n, _) => *n,
                    Operand::Figurative(koopa_runtime::Figurative::Zero) => koopa_runtime::Decimal::ZERO,
                    _ => return error(&clause, "a number needs a numeric VALUE"),
                };
                if (number.is_negative() && !n.signed) || !n.put(&mut bytes, number, false, true) {
                    return error(&clause, "the VALUE does not fit the PICTURE");
                }
                None
            }
            _ => Some(Kind::Text),
        };
        if let Some(kind) = kind {
            match &literal {
                Operand::Number(..) => return error(&clause, "only a number can have a numeric VALUE"),
                Operand::Text(t) if t.len() > bytes.len() => return error(&clause, "the VALUE is longer than the item"),
                _ => {}
            }
            if move_to(&kind, &mut bytes, source_of(&literal)).is_err() {
                return unsupported(&clause);
            }
        }
        let mut addresses = vec![self.records[&self.program.record_of(id)].1 + layout.offset as usize];
        for (stride, max) in self.tables(id)? {
            addresses = addresses.iter().flat_map(|a| (0..max as usize).map(move |n| a + n * stride)).collect();
        }
        Ok(addresses.into_iter().map(|a| (a, bytes.clone())).collect())
    }

    /// The tables an item is in, from the outermost: the size and number of
    /// occurrences.
    fn tables(&self, id: ItemId) -> Result<Vec<(usize, u64)>> {
        let items = &self.program.items;
        let mut out = Vec::new();
        let mut at = Some(id);
        while let Some(i) = at {
            if items[i].occurs.is_some() {
                let l = self.layout(i, &items[i].node)?;
                out.push((l.size as usize, l.occurrences));
            }
            at = items[i].parent;
        }
        out.reverse();
        Ok(out)
    }

    pub fn layout(&self, id: ItemId, node: &Tree) -> Result<sem::Layout> {
        let item = &self.program.items[id];
        let name = item.name.as_deref().unwrap_or("FILLER");
        match item.layout {
            None => error(node, format!("the length of {name} is not known")),
            Some(l) if l.moves => error(node, format!("not supported: {name} is after an OCCURS DEPENDING ON")),
            Some(l) => Ok(l),
        }
    }

    /// Whether the length of a group depends on a number of occurrences.
    fn varies(&self, id: ItemId) -> bool {
        let varies = |i: ItemId| self.program.items[i].occurs.is_some_and(|o| o.variable) || self.varies(i);
        self.program.items[id].children.iter().any(|&c| varies(c))
    }

    fn kind(&self, id: ItemId) -> Result<Rc<Kind>> {
        self.kind_of(id).map(Rc::new)
    }

    pub fn kind_of(&self, id: ItemId) -> Result<Kind> {
        let item = &self.program.items[id];
        let name = item.name.as_deref().unwrap_or("FILLER");
        let no = |what: String| error(&item.node, format!("not supported: {name} {what}"));
        if let Some((first, last)) = item.renames {
            return if first == last { self.kind_of(first) } else { Ok(Kind::Text) };
        }
        if item.is_group() {
            return Ok(Kind::Text);
        }
        if item.usage == Usage::Index {
            return Ok(Kind::Number(Number::counter(9)));
        }
        let Some(picture) = &item.picture else { return no(format!("has USAGE {:?}", item.usage)) };
        let edited = |e: std::result::Result<Editing, String>| e.map(Kind::Edited).or_else(no);
        let repr = match item.usage {
            Usage::Display => {
                let place = match item.sign {
                    None => SignPlace::Last,
                    Some(s) => match (s.leading, s.separate) {
                        (true, true) => SignPlace::Leading,
                        (false, true) => SignPlace::Trailing,
                        (true, false) => SignPlace::First,
                        (false, false) => SignPlace::Last,
                    },
                };
                Repr::Zoned(place)
            }
            Usage::Packed => Repr::Packed,
            Usage::Binary => Repr::Binary,
            Usage::NativeBinary => Repr::Native,
            _ => return no(format!("has USAGE {:?}", item.usage)),
        };
        let comma = self.program.pictures.decimal_point_is_comma;
        let numeric =
            || edited(Editing::numeric(&picture.text, picture.digits, picture.scale, comma, item.blank_when_zero));
        Ok(match picture.category {
            Category::Numeric if picture.digits > MAX_ITEM_DIGITS => {
                return no(format!("has more than {MAX_ITEM_DIGITS} digits"));
            }
            // The clause makes it numeric-edited.
            Category::Numeric if item.blank_when_zero => numeric()?,
            Category::Numeric => {
                Kind::Number(Number { repr, digits: picture.digits, scale: picture.scale, signed: picture.signed })
            }
            Category::NumericEdited => numeric()?,
            Category::Alphabetic | Category::Alphanumeric if item.justified => Kind::RightText,
            Category::Alphabetic | Category::Alphanumeric => Kind::Text,
            Category::AlphanumericEdited => edited(Editing::text(&picture.text))?,
            _ => return no(format!("has the picture {}", picture.text)),
        })
    }

    // -- names ---------------------------------------------------------------

    /// What a name stands for, if it is in this program and not built in.
    pub fn definition(&self, name: &Tree) -> Result<Option<Definition>> {
        match self.outcomes.get(&std::ptr::from_ref(name)) {
            Some(Outcome::Resolved(t)) if t.program == self.id => Ok(Some(t.definition)),
            Some(Outcome::Resolved(_)) => {
                error(name, format!("not supported: {}, which belongs to another program", upper(name)))
            }
            Some(Outcome::BuiltIn) => Ok(None),
            Some(Outcome::Ambiguous(_)) => error(name, format!("{} is ambiguous", upper(name))),
            _ => error(name, format!("{} is not defined", upper(name))),
        }
    }

    /// An item or an index, with subscripts.
    pub fn place_of(&self, definition: Option<Definition>, name: &Tree, subscripts: Vec<Expression>) -> Result<Place> {
        let text = upper(name);
        let alone = |place: Place| {
            if subscripts.is_empty() { Ok(place) } else { error(name, format!("{text} cannot have subscripts")) }
        };
        let id = match definition {
            Some(Definition::Item(i)) => i,
            Some(Definition::Index(i)) => return alone(hidden(&text, self.indexes[i], 9)),
            None if text == "RETURN-CODE" => return alone(self.return_code.clone()),
            _ => return error(name, format!("not supported: {text} here")),
        };
        let Some(&(area, record)) = self.records.get(&self.program.record_of(id)) else {
            return error(name, format!("not supported: {text}, as it does not have storage of its own, nor is it a parameter"));
        };
        if self.varies(id) {
            return error(name, format!("not supported: {text} has an OCCURS DEPENDING ON in it"));
        }
        let tables = self.tables(id)?;
        if tables.len() != subscripts.len() {
            let text = format!("{text} needs {} subscripts, not {}", tables.len(), subscripts.len());
            return error(name, text);
        }
        let layout = self.layout(id, name)?;
        let one = |((stride, max), value)| Subscript { value, max, stride };
        Ok(Place {
            name: text,
            area,
            address: record + layout.offset as usize,
            size: layout.size as usize,
            kind: self.kind(id)?,
            subscripts: tables.into_iter().zip(subscripts).map(one).collect(),
            part: None,
            item: Some(id),
        })
    }

    /// A whole record.
    pub fn record(&self, id: ItemId, node: &Tree) -> Result<Place> {
        self.place_of(Some(Definition::Item(id)), node, Vec::new()).map(|p| Place {
            name: self.program.items[id].name.clone().unwrap_or_else(|| "FILLER".into()),
            ..p
        })
    }

    /// Where the record ends which a place is in, see [`Argument::end`].
    pub fn end_of(&self, place: &Place) -> Option<usize> {
        let Area::Own = place.area else { return None };
        let record = place.item.map(|i| self.records[&self.program.record_of(i)].1);
        Some(record.map_or(place.address + place.size, |r| self.extents[&r]))
    }

    pub fn bytes_of(&self, text: &str, node: &Tree) -> Result<Vec<u8>> {
        if !self.utf8 && !text.is_ascii() {
            return error(node, "not supported: characters other than ASCII, unless the source is in UTF-8");
        }
        Ok(text.as_bytes().to_vec())
    }
}

pub(crate) fn source_of(operand: &Operand) -> Source<'_> {
    match operand {
        Operand::Item(_) => unreachable!("not a constant"),
        Operand::Text(t) => Source::Text(t),
        Operand::Number(n, digits) => Source::Literal(*n, *digits),
        Operand::Figurative(f) => Source::Figurative(f),
    }
}

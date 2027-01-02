//! Pointers: ADDRESS OF, SET, ALLOCATE and FREE.
//!
//! A record of the LINKAGE SECTION whose address is set, and a BASED one, is wherever the
//! [`Based::pointer`] for it says. That is also what ADDRESS OF has as a special register. If
//! the record is a parameter, a call sets it.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::Overlapping;
use cobaltite_runtime::pointer::RecordNumber;
use cobaltite_runtime::{is_little, Decimal, Kind, Pointer};
use cobaltite_semantics as sem;
use sem::is_program_address;
use sem::{Definition, ItemId, Section, Target, Usage};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::operands::{decimals, shape, Value};
use crate::statements::check_move;
use crate::syntax::{below, error, only, parts, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// A record which is where a pointer says.
#[derive(Clone, Debug)]
pub struct Based {
    /// That of the parameter, if one is among the records.
    pub name: String,
    /// All records which are at the pointer, in the items of the semantic model's program: the first is the one which the
    /// others redefine. See [`Based::has`] and [`Program::based_with`].
    pub records: Vec<ItemId>,
    /// In the program's own data.
    pub pointer: Place,
    /// Which of the parameters it is. A call makes the pointer have its address.
    pub parameter: Option<usize>,
    /// Each call makes the pointer NULL: Micro Focus without STICKY-LINKAGE unlinks the records
    /// of the LINKAGE SECTION which are not parameters (HRCDRHCDIR6S). With STICKY-LINKAGE"1"
    /// only the parameters of the entry point which is called are, and others keep their address.
    pub unlinked: bool,
    /// A call which does not pass the parameter keeps its address: STICKY-LINKAGE"2" of Micro Focus, with which
    /// all records of the LINKAGE SECTION keep their links unless the program is in its initial state, at its first
    /// call or after a CANCEL, when they are NULL (HRCDRHCDIR6S).
    pub kept: bool,
    /// A call of an entry point of an ENTRY statement keeps its address: STICKY-LINKAGE"1", with which only the items after
    /// USING of the entry point called lose their links (HRCDRHCDIR6S), see [`Program::is_taken_at`]. So does a CALL of the
    /// program keep that of a parameter which only an ENTRY names.
    pub kept_at_entry: bool,
}

/// The binary items of a storage of which ADDRESS OF takes the address, or that of something in it, and of each record which is where a
/// pointer says: of all records which begin there.
#[derive(Clone, Debug)]
pub struct RecordNumbers {
    /// One of these records, for the address where they begin.
    pub record: Place,
    /// The items of it which ADDRESS OF names, as [`Place::item`] has them.
    pub named: Vec<ItemId>,
    pub numbers: Vec<RecordNumber>,
}

impl Program {
    /// Which of [`Program::numbers_of_records`] the record of this place has, whose address is taken.
    pub fn numbers_with(&self, place: &Place) -> Option<usize> {
        let item = place.item?;
        self.numbers_of_records.iter().position(|r| r.record.area.is_same_description(place.area) && r.named.contains(&item))
    }
}

/// What a pointer is set to, or compared with.
#[derive(Clone, Debug)]
pub enum Address {
    Null,
    /// What a pointer has in it.
    In(Place),
    /// Where something is. It can be something without an address.
    Of(Place),
    /// Where a program starts, which has this name.
    Program(Operand),
    /// [MF] ADDRESS OF PROGRAM: of the outermost program with this name, or NULL (HRLHLHCLANU045F012).
    Outermost(Operand),
}

impl Based {
    /// Whether the record is at this pointer: a parameter, and all which it redefines or which redefine it.
    pub fn has(&self, record: ItemId) -> bool {
        self.records.contains(&record)
    }
}

/// The names of which a statement has the address, or sets it.
pub(crate) fn with_address(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    match node.name().unwrap_or_default() {
        // [MF] The item has the name of a program, and its own address is not taken.
        "addressOf" if is_program_address(node) => {}
        "addressOf" | "dataAddressIdentifier" => out.extend(below(node, "dataName")),
        "allocateStatement" => out.extend(node.child_named("qualifiedDataName").and_then(|n| below(&n, "dataName"))),
        // ADDRESS OF X in an option of EXEC CICS, whose words are all of it.
        "execCICSStatement" => {
            for option in node.children_named("cicsStatement").iter().flat_map(|s| s.children_named("option")) {
                let inner = option.children().into_iter().filter(|c| c.is_node()).filter_map(|c| c.child_named("value"));
                for v in option.child_named("value").into_iter().chain(inner) {
                    let words = v.children_named("cobolWord");
                    for w in words.windows(3).filter(|w| upper(&w[0]) == "ADDRESS" && upper(&w[1]) == "OF") {
                        out.push(w[2].clone());
                    }
                }
            }
        }
        _ => {}
    }
    node.children().iter().filter(|c| c.is_node()).for_each(|c| with_address(c, out));
}

/// NULL and NULLS.
pub(crate) fn is_null(node: &Tree) -> bool {
    matches!(upper(node).as_str(), "NULL" | "NULLS")
}

pub(crate) fn pointer_in(place: &Place) -> Option<Pointer> {
    if let Kind::Pointer(p) = &*place.kind { Some(*p) } else { None }
}

/// What of data a pointer is to, or whether it is one to a program. NULL is both.
pub(crate) fn is_of_program(address: &Address) -> Option<bool> {
    match address {
        Address::Null => None,
        Address::In(p) => pointer_in(p).map(|p| p.of_program),
        Address::Of(_) => Some(false),
        Address::Program(_) | Address::Outermost(_) => Some(true),
    }
}

impl Lowerer<'_> {
    /// Whether an item is a pointer, and to what.
    pub fn pointer_usage(&self, usage: &Usage) -> Option<Pointer> {
        let of_program = match usage {
            Usage::Pointer => false,
            Usage::ProcedurePointer => true,
            Usage::Other(u) => match u.as_str() {
                "POINTER-32" => false,
                u if u.starts_with("FUNCTION-POINTER") || u.starts_with("PROGRAM-POINTER") => true,
                _ => return None,
            },
            _ => return None,
        };
        Some(Pointer { is_little: self.rules.has_little_pointers(), of_program })
    }

    pub fn needs_pointers(&self, node: &Tree) -> Result<()> {
        self.uses_pointers.set(true);
        self.needs("run.pointers", node)
    }

    /// For a pointer to data.
    fn pointer(&mut self, name: &str, lifetime: crate::lower::Lifetime) -> Result<Place> {
        let node = &self.program.node;
        let Some(size) = self.address_size() else { return error(node, "the length of addresses is not known") };
        let pointer = Pointer { is_little: self.rules.has_little_pointers(), of_program: false };
        Ok(Place { kind: Rc::new(Kind::Pointer(pointer)), ..self.temporary(name, size, lifetime) })
    }

    /// A record which is where a pointer says. Gives its area.
    pub fn based_record(&mut self, id: ItemId, parameter: Option<usize>) -> Result<Area> {
        let node = &self.program.items[id].node;
        self.needs_pointers(node)?;
        let name = self.program.items[id].name.clone().unwrap_or_else(|| "FILLER".into());
        let item = &self.program.items[id];
        let lifetime = match item.section {
            cobaltite_semantics::Section::LocalStorage => crate::lower::Lifetime::Call,
            _ => crate::lower::Lifetime::Program,
        };
        let pointer = self.pointer(&format!("ADDRESS OF {name}"), lifetime)?;
        let unlinked = parameter.is_none() && item.section == Section::Linkage && !self.is_based(id) && self.program.settings.keeps_links == Some(false);
        let kept = parameter.is_some() && self.program.settings.keeps_all_links;
        let kept_at_entry = parameter.is_some() && self.keeps_links_at_entries();
        self.based.push(Based { name, records: vec![id], pointer, parameter, unlinked, kept, kept_at_entry });
        Ok(Area::Based(self.based.len() - 1))
    }

    /// [MF] Whether a CALL of an ENTRY statement of the program keeps the links of its parameters: STICKY-LINKAGE, "1" or "2"
    /// (HRCDRHCDIR6S).
    pub fn keeps_links_at_entries(&self) -> bool {
        self.program.settings.keeps_links == Some(true) && crate::syntax::below(&self.program.node, "entryStatement").is_some()
    }

    pub fn is_based(&self, id: ItemId) -> bool {
        self.program.items[id].node.has_child("basedClause")
    }

    /// The special register ADDRESS OF for a record whose address can be set. `node` has
    /// the name of it.
    fn register_of(&self, node: &Rc<Tree>) -> Result<(Place, Place)> {
        self.needs_pointers(node)?;
        self.register_for(self.any_place(node, Length::Sent)?, node)
    }

    /// The same for a record which is at `place`.
    pub(crate) fn register_for(&self, place: Place, node: &Rc<Tree>) -> Result<(Place, Place)> {
        self.needs_pointers(node)?;
        let wrong = || {
            let what = if self.rules.has_gnucobol_pointers() { "a BASED one or one of the LINKAGE SECTION" } else { "one of the LINKAGE SECTION" };
            error(node, format!("the address of {} cannot be set: it has to be a whole record, {what}", place.name))
        };
        let owner = self.owner(&place);
        let Some(id) = place.item.filter(|_| place.part.is_none()) else { return wrong() };
        let item = &owner.program.items[id];
        if item.parent.is_some() || item.renames.is_some() {
            return wrong();
        }
        if owner.returning == Some(id) {
            return error(node, format!("not supported: setting the address of {}, which is after RETURNING", place.name));
        }
        if let Some(why) = owner.address_not_given(id, &place) {
            return error(node, format!("not supported yet: setting the address of {}, {why}", place.name));
        }
        // The register has the name which the statement has: with a parameter which redefines the record that is not its own.
        let named = |pointer: Place| Place { name: format!("ADDRESS OF {}", item.name.as_deref().unwrap_or("FILLER")), ..pointer };
        match place.area {
            Area::Based(n) => Ok((named(self.based[n].pointer.clone()), place)),
            Area::OuterBased(..) if self.rules.has_gnucobol_pointers() => {
                error(node, format!("not supported: setting the address of {}, which is in another program, as cobc cannot compile it", place.name))
            }
            Area::OuterBased(up, n) => Ok((named(self.seen(owner.based[n].pointer.clone(), up)), place)),
            _ => wrong(),
        }
    }

    /// The special registers which a statement sets that gives the record of `node` an address: that of the record first, and with
    /// it its place. More than one where UCA078 is accepted, see `one_storage.rs`.
    fn registers_of(&self, node: &Rc<Tree>) -> Result<(Vec<Place>, Place)> {
        let (pointer, place) = self.register_of(node)?;
        let others = self.moved_with(&place);
        Ok((std::iter::once(pointer).chain(others).collect(), place))
    }

    /// `ADDRESS OF X`, which gets what a CALL gives back: the registers besides that of X which get it too.
    pub(crate) fn others_returned(&self, address: &Rc<Tree>) -> Result<Vec<Place>> {
        Ok(self.registers_of(&only(address)?)?.0.split_off(1))
    }

    /// `ADDRESS OF X`
    pub fn address_of(&self, node: &Rc<Tree>) -> Result<Address> {
        self.needs_pointers(node)?;
        if is_program_address(node) {
            return self.address_of_program(node);
        }
        let item = only(node)?;
        let is_plain = parts(node).iter().all(|p| match p {
            Part::Word(w) => matches!(w.as_str(), "ADDRESS" | "OF" | "IN"),
            Part::Node(n) => n.is_node_named("identifier"),
        });
        if !is_plain {
            return unsupported(node);
        }
        let place = self.any_place(&item, Length::Start)?;
        let owner = self.owner(&place);
        let Some(id) = place.item else { return error(node, format!("not supported: the address of {}", place.name)) };
        if !self.rules.has_gnucobol_pointers() {
            if owner.program.items[id].renames.is_some() {
                return error(node, format!("{} has level 66, so there is no ADDRESS OF it", place.name));
            }
            // For Micro Focus an item can be anywhere in the DATA DIVISION (HRLHLHCLANU020).
            let is_ibm = self.rules.pointers == crate::Pointers::Ibm;
            if is_ibm && owner.program.items[owner.program.record_of(id)].section == Section::File {
                return error(node, format!("there is no ADDRESS OF {}, as it is in the FILE SECTION", place.name));
            }
        }
        self.keeps_numbers(&place, id);
        Ok(Address::Of(place))
    }

    /// Puts the binary items of the storage of `place`, the item `id`, into [`Program::numbers_of_records`].
    fn keeps_numbers(&self, place: &Place, id: ItemId) {
        if !self.rules.is_little_endian || !self.describes_sqlda() {
            return;
        }
        let owner = self.owner(place);
        let record = owner.program.record_of(id);
        let Some(own) = owner.program.items[id].layout else { return };
        let Some(address) = place.address.checked_sub(own.offset as usize) else { return };
        let mut all = self.numbers_of_records.borrow_mut();
        if let Some(r) = all.iter_mut().find(|r| r.record.area.is_same_description(place.area) && r.record.address == address) {
            if !r.named.contains(&id) {
                r.named.push(id);
            }
            return;
        }
        let kind = if record == id { place.kind.clone() } else { Rc::new(Kind::Text) };
        all.extend(owner.numbers_of_storage(record, (place.area, address), kind).map(|r| RecordNumbers { named: vec![id], ..r }));
    }

    /// The records of the LINKAGE SECTION and those which are BASED have lists too, as two of them can be at one address: the run
    /// then knows each which is there. Called once the statements are lowered.
    pub(crate) fn keeps_numbers_of_based(&self) {
        if self.based.is_empty() || !self.rules.is_little_endian || !self.describes_sqlda() {
            return;
        }
        let mut all = self.numbers_of_records.borrow_mut();
        for (n, b) in self.based.iter().enumerate() {
            let area = Area::Based(n);
            if !all.iter().any(|r| r.record.area == area) {
                let kind = self.kind_with_any_characters(b.records[0]).map_or_else(|_| Rc::new(Kind::Text), Rc::new);
                all.extend(self.numbers_of_storage(b.records[0], (area, 0), kind));
            }
        }
    }

    /// The binary items of the storage which begins with `record`, at `(area, address)`: of all records which begin there, as those
    /// which redefine it at level 01 and the others of its file do. `None` if there are none.
    fn numbers_of_storage(&self, record: ItemId, (area, address): (Area, usize), kind: Rc<Kind>) -> Option<RecordNumbers> {
        let items = &self.program.items;
        let layout = items[record].layout?;
        let at = self.records.get(&record);
        let mut records: Vec<ItemId> = self.records.iter().filter(|(_, r)| Some(*r) == at).map(|(&i, _)| i).collect();
        records.sort_unstable();
        let numbers: Vec<RecordNumber> = records.into_iter().flat_map(|r| self.numbers_in(r)).collect();
        if numbers.is_empty() {
            return None;
        }
        // The first one, where the record itself is a table.
        let first = |stride| Subscript { index: None, value: Expression::Number(Decimal::new(1, 0)), max: layout.occurrences, stride, within: None, is_asked: true };
        let subscripts = items[record].occurs.iter().map(|_| first(layout.size as usize)).collect();
        let name = items[record].name.clone().unwrap_or_else(|| "FILLER".into());
        let record = Place { name, area, address, size: layout.size as usize, kind, subscripts, cut: None, slides: None, part: None, item: Some(record) };
        Some(RecordNumbers { record, named: Vec::new(), numbers })
    }

    /// Whether the program sees an SQLDA of Db2 or OpenESQL: an item SQLDATA which is a pointer.
    fn describes_sqlda(&self) -> bool {
        self.outwards().any(|l| {
            let is_seen = |i: ItemId| std::ptr::eq(l, self) || l.program.items[l.program.record_of(i)].global;
            let is_it = |i: ItemId| l.program.items[i].name.as_deref() == Some("SQLDATA") && l.pointer_usage(&l.program.items[i].usage).is_some_and(|p| !p.of_program);
            (0..l.program.items.len()).any(|i| is_it(i) && is_seen(i))
        })
    }

    /// The binary items of 2, 4 and 8 bytes of a record, but those behind an OCCURS DEPENDING ON, whose place moves.
    fn numbers_in(&self, record: ItemId) -> Vec<RecordNumber> {
        let mut out = Vec::new();
        self.add_numbers(record, &mut Vec::new(), &mut false, &mut out);
        out
    }

    fn add_numbers(&self, id: ItemId, occurs: &mut Vec<(usize, u64)>, is_behind: &mut bool, out: &mut Vec<RecordNumber>) {
        let items = &self.program.items;
        let item = &items[id];
        // Level 66 has the storage of others.
        if item.renames.is_some() || *is_behind {
            return;
        }
        // One occurrence can be shorter than another, so those after the first have no fixed place.
        let varies = item.occurs.is_some() && self.has_variable_table_in(id);
        let Some(layout) = item.layout.filter(|l| !l.moves && !varies) else {
            *is_behind = true;
            return;
        };
        let is_table = item.occurs.is_some();
        if is_table {
            occurs.push((layout.size as usize, layout.occurrences));
        }
        if item.is_group() {
            item.children.iter().for_each(|&c| self.add_numbers(c, occurs, is_behind, out));
        } else if matches!(layout.size, 2 | 4 | 8) {
            if let Ok(Kind::Number(n)) = self.kind_with_any_characters(id) {
                if let Some(is_little) = is_little(&n) {
                    let name = item.name.clone().unwrap_or_else(|| "FILLER".into());
                    out.push(RecordNumber { name, usage: self.written_usage(id), offset: layout.offset as usize, size: layout.size as usize, is_little, occurs: occurs.clone() });
                }
            }
        }
        if is_table {
            occurs.pop();
        }
        *is_behind |= item.occurs.as_ref().is_some_and(|o| o.variable);
    }

    /// Whether a table with DEPENDING ON is in the item, itself left out.
    fn has_variable_table_in(&self, id: ItemId) -> bool {
        let items = &self.program.items;
        items[id].children.iter().any(|&c| items[c].occurs.as_ref().is_some_and(|o| o.variable) || self.has_variable_table_in(c))
    }

    /// USAGE as the program writes it, of the item or of a group around it.
    fn written_usage(&self, id: ItemId) -> String {
        let items = &self.program.items;
        let clause = std::iter::successors(Some(id), |&i| items[i].parent).find_map(|i| items[i].node.child_named("usageClause"));
        clause.and_then(|c| below(&c, "usageOperand")).map_or_else(|| "COMP".into(), |u| upper(&u).trim().to_string())
    }

    /// [MF] `ADDRESS OF PROGRAM S`: that of the outermost program with the name, or NULL (HRLHLHCLANU045F012; design/mf-program-address.md).
    fn address_of_program(&self, node: &Rc<Tree>) -> Result<Address> {
        self.has_program_address(node)?;
        let given = only(node)?;
        if let Some(Target { program, definition: Definition::Other(i) }) = self.name(&given).ok().and_then(|n| self.resolved(&n.node).ok().flatten()) {
            if self.outwards().any(|l| l.id == program && l.program.others[i].kind == "program") {
                return error(node, format!("not supported: {}, a program prototype of the REPOSITORY (HRLHLHCLANU045F012)", text_of(node)));
            }
        }
        let name = self.name_of_program(&given)?;
        self.is_no_cut_program(&name, "ADDRESS OF PROGRAM", node)?;
        self.not_cut(name, node, "ADDRESS OF PROGRAM").map(Address::Outermost)
    }

    /// Refuses ADDRESS OF PROGRAM where the dialect or its level does not have it.
    fn has_program_address(&self, node: &Rc<Tree>) -> Result<()> {
        if self.rules.surroundings != cobaltite_rules::Surroundings::MicroFocus {
            return unsupported(node);
        }
        let name = only(node).map(|n| text_of(&n)).unwrap_or_default();
        self.before_net_express_4("ADDRESS OF PROGRAM", &name, self.dialect().address_of_program, "lrclan").map_or(Ok(()), |why| error(node, why))
    }

    /// Refuses ADDRESS OF PROGRAM as a receiver: the page has it as a value alone.
    pub(crate) fn is_no_program_address(&self, node: &Rc<Tree>) -> Result<()> {
        if !is_program_address(node) {
            return Ok(());
        }
        self.has_program_address(node)?;
        error(node, format!("{} gets no value: it can only be read (HRLHLHCLANU045F012)", text_of(node)))
    }

    /// The address which a value is, if it is one.
    pub fn as_address(&self, value: &Value) -> Option<Address> {
        match value {
            Value::Address(a) => Some(a.clone()),
            Value::Operand(Operand::Item(p)) if pointer_in(p).is_some() => Some(Address::In(p.clone())),
            _ => None,
        }
    }

    /// A pointer which is changed: an item, or `ADDRESS OF X`. `None` if it is something else.
    pub fn pointer_target(&self, node: &Rc<Tree>) -> Result<Option<Place>> {
        self.is_no_program_address(node)?;
        if node.is_node_named("addressOf") {
            return self.register_of(&only(node)?).map(|(pointer, _)| Some(pointer));
        }
        let Ok(name) = self.name(node) else { return Ok(None) };
        match self.resolved(&name.node) {
            Ok(Some(Target { definition: Definition::Item(_), .. })) => {}
            _ => return Ok(None),
        }
        Ok(Some(self.any_place(node, Length::Sent)?).filter(|p| pointer_in(p).is_some()))
    }

    // -- SET and MOVE --------------------------------------------------------

    /// Those of the targets which are pointers get the address; the others are given back.
    pub fn set_pointers(&mut self, targets: Vec<Rc<Tree>>, value: &Rc<Tree>, s: &Rc<Tree>) -> Result<Vec<Rc<Tree>>> {
        let (mut to, mut others) = (Vec::new(), Vec::new());
        for t in targets {
            self.is_no_program_address(&t)?;
            if t.is_node_named("addressOf") {
                to.extend(self.registers_of(&only(&t)?)?.0);
                continue;
            }
            match self.pointer_target(&t)? {
                Some(p) => to.push(p),
                None => others.push(t),
            }
        }
        if to.is_empty() {
            return Ok(others);
        }
        let at = match value.name().unwrap_or_default() {
            "null" => Address::Null,
            "entry" => self.entry_address(value)?,
            _ => match self.as_address(&self.value(value)?) {
                Some(a) => a,
                None => return error(value, format!("{} is not an address", upper(value))),
            },
        };
        // [IBM] "only once as the first step in executing that statement" (Enterprise COBOL 6.4 Language Reference, PDF p. 95). For Micro
        // Focus each is found at its turn (ISO/IEC FCD 1989:2001, PDF p. 550), and so is one which a register moves, not yet by p. 95.
        if self.program.settings.overlapping_operands() == Some(Overlapping::Ibm) {
            self.hold_receivers(&mut to, s)?;
        }
        self.point(to, at, value, s)?;
        Ok(others)
    }

    /// `ENTRY 'SUB'`
    fn entry_address(&self, node: &Rc<Tree>) -> Result<Address> {
        let name = self.name_of_program(&only(node)?)?;
        self.is_no_cut_program(&name, "SET ... TO ENTRY", node)?;
        self.not_cut(name, node, "ENTRY").map(Address::Program)
    }

    pub fn point(&mut self, to: Vec<Place>, at: Address, node: &Tree, s: &Tree) -> Result<()> {
        for p in &to {
            let of_program = pointer_in(p).is_some_and(|p| p.of_program);
            if is_of_program(&at).is_some_and(|x| x != of_program) {
                let what = if of_program { "program" } else { "data item" };
                return error(node, format!("{} can only have the address of a {what}", p.name));
            }
        }
        self.add(Operation::Point { to, at }, s);
        Ok(())
    }

    /// SET ... UP BY, or DOWN BY, if the target is a pointer. Gives whether it is. `value`: where `by` is in the source.
    pub fn move_pointer(&mut self, target: &Rc<Tree>, by: &Expression, value: &Rc<Tree>, down: bool, s: &Rc<Tree>) -> Result<bool> {
        let Some(pointer) = self.pointer_target(target)? else { return Ok(false) };
        if !self.rules.moves_pointers_up() {
            return error(s, format!("{} is a pointer, and they cannot go up or down", pointer.name));
        }
        if target.is_node_named("addressOf") || pointer_in(&pointer).is_some_and(|p| p.of_program) {
            return unsupported(s);
        }
        if (0..self.program.files.len()).any(|f| self.program.has_record_words(f)) {
            return error(s, "not supported: a pointer which goes up or down with RDW, as it could lead to the 4 bytes before the record area of a file, where RDW puts the length of the record, which only a subscript reaches here (HRCDRHCDIR95)");
        }
        if by.is_float() || matches!(by, Expression::Number(n) if n.scale > 0) {
            return error(value, "not supported: this number for a pointer to go up or down by, as it is not an integer");
        }
        self.add(Operation::PointBy { pointer, by: if down { Expression::Negate(Box::new(by.clone())) } else { by.clone() } }, s);
        Ok(true)
    }

    /// MOVE with addresses, which does what SET does: GnuCOBOL and [MF] have it (HRLHLHPDFA02 of Enterprise Developer 2.1; `s` is the
    /// statement, `sent` tells its sender). `None` if there is none.
    pub fn move_address(&mut self, sent: impl Fn() -> String, from: &Value, to: &[Rc<Tree>], s: &Rc<Tree>) -> Result<Option<()>> {
        let as_set = sem::pointer_coercion::moves_as_set(&self.program.settings);
        let Some(at) = self.as_address(from) else {
            // A receiver which is a pointer item is refused by its kind.
            return match to.iter().find(|t| as_set && t.is_node_named("addressOf")) {
                Some(t) => error(t, format!("{} is not an address, so it cannot be moved to {} (HRLHLHPDFA02)", sent(), upper(t))),
                None => Ok(None),
            };
        };
        if let Some(why) = self.program.settings.rules.pointer_in_move_refused() {
            // `check` tells the same.
            return if self.program.issues.iter().any(|i| i.text == why && Rc::ptr_eq(&i.node, s)) { Ok(Some(())) } else { error(s, why) };
        }
        if !as_set && !self.rules.has_gnucobol_pointers() {
            return error(s, "a pointer cannot be in a MOVE, only in SET");
        }
        let mut targets = Vec::new();
        for t in to {
            if as_set && t.is_node_named("addressOf") {
                self.is_no_program_address(t)?;
                // All records which move along, as with SET.
                targets.extend(self.registers_of(&only(t)?)?.0);
                continue;
            }
            let Some(p) = self.pointer_target(t)? else { return error(t, format!("{} is not a pointer, so no address can be moved to it", upper(t))) };
            targets.push(p);
        }
        if as_set {
            self.same_program_pointers(&sent, &at, &targets, s)?;
        }
        self.point(targets, at, s, s).map(Some)
    }

    /// [MF] "If the sending or receiving item is a program-pointer ... all other operands of the MOVE statement must be of the same type or,
    /// in the case of the sending item, NULL" (HRLHLHPDFA02). What is a pointer to data is left to [`Self::point`].
    fn same_program_pointers(&self, sent: &dyn Fn() -> String, at: &Address, to: &[Place], s: &Rc<Tree>) -> Result<()> {
        let Address::In(from) = at else { return Ok(()) };
        let usage = |p: &Place| p.item.filter(|_| pointer_in(p).is_some_and(|p| p.of_program)).map(|i| self.owner(p).written_usage(i));
        let Some(of_sender) = usage(from) else { return Ok(()) };
        match to.iter().find_map(|p| Some((p, usage(p).filter(|u| *u != of_sender)?))) {
            Some((p, u)) => error(s, format!("{} is {u}, and {} {of_sender}: both need the same type in a MOVE (HRLHLHPDFA02)", p.name, sent())),
            None => Ok(()),
        }
    }

    // -- ALLOCATE and FREE ---------------------------------------------------

    pub fn allocate(&mut self, s: &Rc<Tree>) -> Result<()> {
        self.needs_pointers(s)?;
        let is_gnucobol = self.rules.has_gnucobol_pointers();
        let (mut record, mut size, mut first, mut to) = (None, None, None, Vec::new());
        let (mut initialized, mut last) = (false, String::new());
        for p in parts(s) {
            match p {
                Part::Word(w) => {
                    match w.as_str() {
                        "ALLOCATE" | "CHARACTERS" | "TO" | "LOC" | "RETURNING" => {}
                        "INITIALIZED" => initialized = true,
                        _ => return unsupported(s),
                    }
                    last = w;
                }
                Part::Node(n) => match last.as_str() {
                    "ALLOCATE" if n.is_node_named("arithmeticExpression") => size = Some(self.bytes_to_allocate(&n)?),
                    "ALLOCATE" => {
                        let (pointers, place) = self.registers_of(&n)?;
                        let id = place.item.expect("it is a record");
                        if is_gnucobol && !self.owner(&place).is_based(id) {
                            return error(&n, format!("{} has to be BASED for ALLOCATE", place.name));
                        }
                        if self.owner(&place).program.is_unbounded(id) {
                            let text = format!("{} cannot be in ALLOCATE, as it has OCCURS UNBOUNDED: ALLOCATE ... CHARACTERS and SET ADDRESS OF give it storage (GUID-EE81BF4C; Enterprise COBOL 6.5 Language Reference, p. 321)", place.name);
                            return error(&n, text);
                        }
                        to.extend(pointers);
                        size = Some(Expression::Number(cobaltite_runtime::Decimal::new(self.owner(&place).layout(id, &n)?.total() as i128, 0)));
                        record = Some((place, id));
                    }
                    "TO" => {
                        let value = self.operand(&n)?;
                        let is_text = match &value {
                            Operand::Text(_) => true,
                            Operand::Figurative(f) => *f != Figurative::Zero,
                            Operand::Item(p) => matches!(&*p.kind, Kind::Text),
                            _ => false,
                        };
                        if !is_text {
                            return error(&n, format!("{} has to be alphanumeric after INITIALIZED TO", upper(&n)));
                        }
                        check_move(&value, "the storage", &Kind::Text, &n)?;
                        first = Some(value);
                    }
                    // Where it is on the mainframe. There is only one place here, and 64 is
                    // for LP(64).
                    "LOC" => {
                        if !matches!(text_of(&n).as_str(), "24" | "31") {
                            return error(&n, "LOC has to be 24 or 31 without the compiler option LP(64)");
                        }
                    }
                    "RETURNING" => match self.pointer_target(&n)? {
                        Some(p) if pointer_in(&p).is_some_and(|p| !p.of_program) => to.push(p),
                        _ => return error(&n, format!("{} has to have USAGE POINTER", upper(&n))),
                    },
                    _ => return unsupported(s),
                },
            }
        }
        let (Some(size), false) = (size, to.is_empty()) else { return unsupported(s) };
        let pieces = match &record {
            Some(_) if first.is_some() => return unsupported(s),
            Some((place, id)) if initialized => self.owner(place).allocated(*id)?,
            _ => Vec::new(),
        };
        self.add(Operation::Allocate { size, first, pieces, to }, s);
        Ok(())
    }

    fn bytes_to_allocate(&self, node: &Rc<Tree>) -> Result<Expression> {
        let mut e = self.integer_of(self.number_value(node)?, node)?;
        let wanted = decimals(&e);
        shape(&mut e, wanted, crate::rules::most_digits(&self.rules));
        if e.is_float() || has_quotient(&e) {
            return error(node, "not supported: dividing or floating point for the length of ALLOCATE");
        }
        if wanted > 0 && self.rules.has_gnucobol_pointers() {
            return error(node, "not supported: a length with decimals for ALLOCATE, as it is not known what cobc does with it");
        }
        Ok(e)
    }

    pub fn free(&mut self, s: &Rc<Tree>) -> Result<()> {
        self.needs_pointers(s)?;
        let is_gnucobol = self.rules.has_gnucobol_pointers();
        for p in parts(s) {
            match p {
                Part::Word(w) if w == "FREE" || is_gnucobol && matches!(w.as_str(), "ADDRESS" | "OF") => {}
                Part::Word(_) => return error(s, "FREE needs a pointer, not ADDRESS OF"),
                Part::Node(n) => {
                    let place = self.any_place(&n, Length::Sent)?;
                    let is_based = is_gnucobol && place.item.is_some_and(|i| self.owner(&place).is_based(i));
                    let pointer = match pointer_in(&place) {
                        Some(_) if is_based => return error(&n, format!("not supported: FREE for {}, which is BASED and a pointer", place.name)),
                        Some(p) if !p.of_program => place,
                        _ if is_based => self.register_of(&n)?.0,
                        _ => return error(&n, format!("FREE cannot be used for {}", place.name)),
                    };
                    self.add(Operation::Free { pointer }, s);
                }
            }
        }
        Ok(())
    }

    /// With INITIALIZED: what a record has in it after ALLOCATE.
    fn allocated(&self, record: ItemId) -> Result<Vec<(usize, Vec<u8>)>> {
        let items = &self.program.items;
        let is_gnucobol = self.rules.has_gnucobol_pointers();
        let mut out = Vec::new();
        for i in (0..items.len()).filter(|&i| self.program.record_of(i) == record && items[i].renames.is_none()) {
            let item = &items[i];
            let around = || std::iter::successors(Some(i), |&i| items[i].parent);
            if around().any(|i| items[i].redefines.is_some()) {
                continue;
            }
            // For cobc it is as a record of the WORKING-STORAGE SECTION is at first. For
            // IBM as after INITIALIZE WITH FILLER ALL TO VALUE THEN TO DEFAULT.
            if item.value.is_some() && (is_gnucobol || !item.is_group()) {
                if self.pointer_usage(&item.usage).is_none() {
                    out.extend(self.initial_value(i)?);
                }
                continue;
            }
            let in_value = is_gnucobol && around().skip(1).any(|i| items[i].value.is_some());
            if item.is_group() || in_value || item.usage == Usage::Index || self.pointer_usage(&item.usage).is_some() {
                continue;
            }
            if is_gnucobol {
                out.extend(self.slack_after(i));
            }
            out.extend(self.cleared_value(i)?);
        }
        // cobc sets indexes to zero, as all bytes are anyway.
        Ok(out)
    }

    // -- values --------------------------------------------------------------

    /// A pointer with an address, for CALL.
    pub fn passed_address(&mut self, node: &Tree, at: Address, s: &Tree) -> Result<Place> {
        let name = text_of(node);
        let place = match &at {
            Address::In(p) => Place { kind: p.kind.clone(), ..self.temporary(&name, p.size, crate::lower::Lifetime::Statement) },
            _ => self.pointer(&name, crate::lower::Lifetime::Statement)?,
        };
        self.add(Operation::Point { to: vec![place.clone()], at }, s);
        Ok(place)
    }

    /// The special register which BY REFERENCE ADDRESS OF passes.
    pub fn passed_register(&self, node: &Rc<Tree>) -> Result<Place> {
        self.register_of(&only(node)?).map(|(pointer, _)| pointer)
    }

    pub fn compared_addresses(&self, a: &Value, relation: Relation, b: &Value, node: &Rc<Tree>) -> Result<Condition> {
        let (Some(a), Some(b)) = (self.as_address(a), self.as_address(b)) else {
            return error(node, "an address can only be compared with another one, or with NULL");
        };
        self.needs_pointers(node)?;
        if let (Address::Null, Address::Null) = (&a, &b) {
            return error(node, "NULL cannot be compared with NULL");
        }
        if is_of_program(&a).zip(is_of_program(&b)).is_some_and(|(a, b)| a != b) {
            return error(node, "the address of a program cannot be compared with that of data");
        }
        if !self.rules.has_gnucobol_pointers() && !matches!(relation, Relation::Equal | Relation::NotEqual) {
            return error(node, "addresses can only be equal or not");
        }
        Ok(Condition::Addresses(a, relation, b))
    }

    /// For DISPLAY.
    pub fn displayed_address(&self, at: Address, node: &Rc<Tree>) -> Result<Operand> {
        match at {
            // HRLHLHPDF40Q: pointers can only be named in SET, conditions, CALL, and USING of the
            // PROCEDURE DIVISION and of ENTRY.
            Address::In(p) if self.rules.pointers == crate::Pointers::MicroFocus => {
                error(node, format!("{} is a pointer, which can only be in SET, a condition, CALL or USING, not in DISPLAY", p.name))
            }
            Address::In(p) if self.rules.has_gnucobol_pointers() || pointer_in(&p).is_some_and(|p| !p.of_program) => Ok(Operand::Item(p)),
            Address::In(p) => error(node, format!("{} cannot be displayed, as it has the address of a program", p.name)),
            _ => unsupported(node),
        }
    }

    /// An item, also if it is a pointer, for its length.
    pub fn measured(&self, node: &Rc<Tree>) -> Result<Operand> {
        match self.value(node)? {
            Value::Address(Address::In(p)) => Ok(Operand::Item(p)),
            Value::Operand(o) => Ok(o),
            _ => unsupported(node),
        }
    }
}

fn has_quotient(e: &Expression) -> bool {
    match e {
        Expression::Binary { operator: Operator::Divide | Operator::Power, .. } => true,
        Expression::Binary { left, right, .. } => has_quotient(left) || has_quotient(right),
        Expression::Negate(e) => has_quotient(e),
        Expression::Function(_) => true,
        _ => false,
    }
}

impl Lowerer<'_> {
    /// [MF] Pointer Dereferencing (6fVuN8Enwj7ZJXsKAYELdw of Visual COBOL 12.0, la9sNSuv1cVrJ577_SFSKA
    /// of 10.0): the storage of a TYPEDEF at the address in a pointer is a record where a pointer
    /// says, one for each TYPEDEF and pointer, whose own pointer gets the address in that pointer
    /// right before each statement which uses it (see [`Self::point_dereferences`]).
    pub(crate) fn dereferencing(&mut self) {
        let p = self.program;
        let mut made: std::collections::HashMap<(ItemId, ItemId), usize> = std::collections::HashMap::new();
        for d in &p.dereferences {
            let Ok(Some(Target { definition: Definition::Item(pointer), .. })) = self.resolved(&d.pointer) else { continue };
            let n = match made.get(&(d.record, pointer)) {
                Some(&n) => n,
                None => match self.based_record(d.record, None) {
                    Ok(Area::Based(n)) => {
                        made.insert((d.record, pointer), n);
                        n
                    }
                    Ok(_) => continue,
                    Err(e) => {
                        self.fail(e);
                        continue;
                    }
                },
            };
            self.dereferenced.insert(Rc::as_ptr(&d.node), (n, d.pointer.clone()));
        }
    }

    /// The place of an item of a TYPEDEF, which is where a pointer says, if the name is that of a
    /// dereferencing.
    pub(crate) fn dereferenced_place(&self, mut place: Place, name: &Rc<Tree>) -> Result<Place> {
        let Some(&(n, _)) = self.dereferenced.get(&Rc::as_ptr(name)) else { return Ok(place) };
        let Some(item) = place.item else { return unsupported(name) };
        let Some(&(_, start)) = self.records.get(&self.program.record_of(item)) else { return unsupported(name) };
        if place.varies() {
            return error(name, format!("not supported: {}, at the address in a pointer, as an OCCURS DEPENDING ON is in its TYPEDEF", place.name));
        }
        place.area = Area::Based(n);
        place.address -= start;
        Ok(place)
    }

    /// Before a statement, the records of the TYPEDEFs at the addresses in the pointers which
    /// it dereferences get those addresses: SET ADDRESS OF typedef TO pointer. Not of PERFORM,
    /// whose conditions are tested again after the statements it performs may have changed the
    /// pointer.
    pub(crate) fn point_dereferences(&mut self, statement: &Rc<Tree>) -> Result<()> {
        if self.dereferenced.is_empty() {
            return Ok(());
        }
        let p = self.program;
        let mut done = Vec::new();
        for d in &p.dereferences {
            let owner = std::iter::successors(d.node.parent(), |n| n.parent()).find(|n| n.is_node_named("statement"));
            if !owner.is_some_and(|o| Rc::ptr_eq(&o, statement)) {
                continue;
            }
            let Some((n, pointer)) = self.dereferenced.get(&Rc::as_ptr(&d.node)).cloned() else { continue };
            if statement.child_named("performStatement").is_some() {
                let text = format!(
                    "not supported: {}, the storage at the address in a pointer, in PERFORM, whose condition is tested again after the pointer may have changed",
                    text_of(&d.node)
                );
                return error(&d.node, text);
            }
            if done.contains(&n) {
                continue;
            }
            done.push(n);
            let at = self.any_place(&pointer, Length::Sent)?;
            self.add(Operation::Point { to: vec![self.based[n].pointer.clone()], at: Address::In(at) }, statement);
        }
        Ok(())
    }

    /// [MF] Whether the AT of DISPLAY or ACCEPT is that of Pointer Dereferencing, not a position
    /// on the screen.
    pub(crate) fn is_dereferencing_at(&self, at: &Tree) -> bool {
        sem::at_pointer(at).is_some_and(|p| self.program.dereferences.iter().any(|d| Rc::ptr_eq(&d.pointer, &p)))
    }
}

/// The bytes of the smallest pointer of the programs of a run.
pub fn pointer_size<'a>(programs: impl Iterator<Item = &'a crate::Program>) -> usize {
    programs.map(|p| p.pointer_size).min().unwrap_or(8)
}

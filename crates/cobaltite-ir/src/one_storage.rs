//! The address of a record of the LINKAGE SECTION which has one storage with parameters by REDEFINES (`design/calls.md`, "The
//! address of an item which a parameter redefines").
//!
//! The storage has the address, not the item: a record and all which redefine it are at one pointer, whichever of them a statement
//! names. Without a parameter `storage` of `lower.rs` gives all which are addressed the pointer of the first of them, where the record
//! which they redefine has none.
//!
//! With one parameter all records of the storage are where its pointer says: SET ADDRESS OF one of them moves all (Enterprise
//! COBOL 6.4 Language Reference, pp. 225, 264; HRLHLHPDF40K, HRLHLHPDFC03). With several, no page tells where the others are then:
//! the point UCA078, which is decided before the storage is laid out.
//!
//! [MF] With STICKY-LINKAGE an item which is not after USING keeps its link (HRCDRHCDIR6S), which the parameter with its storage
//! does not: the point as well, but where a statement gives the item an address and only one of the two is used.

use std::collections::{BTreeSet, HashMap, HashSet};

use cobaltite_core::trees::Tree;
use cobaltite_semantics as sem;
use sem::{Access, Definition, ItemId, Outcome, ProgramId, Section, Target};

use crate::lower::Lowerer;
use crate::syntax::{below, nodes, position, upper};
use crate::*;

/// What a statement does with the address of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
enum How {
    /// The address is only used: it gives the record no storage.
    Read,
    /// The record gets an address: SET, ALLOCATE, and for Micro Focus CALL with RETURNING or GIVING ADDRESS OF (HRLHLHPDF804).
    Set,
    /// BY REFERENCE ADDRESS OF a record: the program which is called gets the address and can give another one.
    Passed,
    /// An option of EXEC CICS gives it one: the command and the option.
    Commanded(String),
    /// INVOKE with it, which is refused for each item.
    Invoked,
}

impl How {
    /// Whether the statement gives the record an address, so that it can be used as data (Enterprise COBOL 6.4 Language
    /// Reference, p. 264; HRLHLHPDFC03).
    fn receives_address(&self) -> bool {
        *self != How::Read
    }

    /// Whether it does so without a use of the address which the record has.
    fn sets(&self) -> bool {
        matches!(self, How::Set | How::Commanded(_))
    }
}

/// A use of the address of a record, not of its length.
#[derive(Clone, Debug)]
struct Asked {
    program: ProgramId,
    record: ItemId,
    how: How,
}

/// What all programs do with the addresses of records, by the program which has the record.
#[derive(Debug, Default)]
pub(crate) struct Addresses {
    /// The records of which a statement of any program has the address, or sets it; also its length, which needs a pointer too.
    pub addressed: HashSet<(ProgramId, ItemId)>,
    /// Those which a statement gives an address.
    given: HashSet<(ProgramId, ItemId)>,
    /// The names after ADDRESS OF, and those of which only the length is asked: no use of the data.
    not_data: HashSet<*const Tree>,
    /// In the order of the source.
    asked: Vec<Asked>,
    /// The records which are used: by their name, an item in them, a condition-name, RENAMES or OCCURS DEPENDING ON, also in EXEC
    /// SQL and EXEC CICS. Not by their name after USING, nor their length.
    used: HashSet<(ProgramId, ItemId)>,
    /// Those of them which are used otherwise than by a statement which sets their address.
    used_but_set: HashSet<(ProgramId, ItemId)>,
    /// For each program, the storage which a statement gives to another program, a method or a section, by its first item
    /// (`cobaltite_semantics::given::reachable`).
    pub given_away: Vec<BTreeSet<ItemId>>,
}

impl Addresses {
    pub(crate) fn of(model: &sem::Model) -> Addresses {
        let mut out = Addresses { given_away: sem::given::reachable(model), ..Addresses::default() };
        // For each name with uses: whether each is of the length alone, and whether EXEC CICS gives an address.
        let mut uses: HashMap<*const Tree, (bool, bool)> = HashMap::new();
        for u in model.programs.iter().flat_map(|p| &p.uses) {
            let (is_length, is_given) = uses.entry(Rc::as_ptr(&u.node)).or_insert((true, false));
            *is_length &= u.access == Access::Length;
            *is_given |= u.new_address.is_some();
        }
        for p in &model.programs {
            let mut names = Vec::new();
            crate::pointers::with_address(&p.node, &mut names);
            let items: HashMap<*const Tree, (ProgramId, ItemId)> = p.references.iter().filter_map(|r| Some((Rc::as_ptr(&r.node), item_of(model, &r.outcome)?))).collect();
            let mut set: HashSet<*const Tree> = HashSet::new();
            for name in &names {
                let Some(&(program, item)) = items.get(&Rc::as_ptr(name)) else { continue };
                let owner = &model.programs[program];
                let record = owner.record_of(item);
                out.addressed.insert((program, record));
                out.not_data.insert(Rc::as_ptr(name));
                if sem::measures(name) {
                    continue;
                }
                let is_given = uses.get(&Rc::as_ptr(name)).is_some_and(|u| u.1);
                let how = how(name, is_given, owner.items[item].parent.is_none());
                if how.receives_address() {
                    out.given.insert((program, record));
                }
                if how.sets() {
                    set.insert(Rc::as_ptr(name));
                }
                if how != How::Invoked {
                    out.asked.push(Asked { program, record, how });
                }
            }
            for r in &p.references {
                let Some((program, item)) = item_of(model, &r.outcome) else { continue };
                let is_length = sem::measures(&r.node) || uses.get(&Rc::as_ptr(&r.node)).is_some_and(|u| u.0);
                if is_length {
                    out.not_data.insert(Rc::as_ptr(&r.node));
                } else if !is_only_named(&r.node) {
                    let record = (program, model.programs[program].record_of(item));
                    out.used.insert(record);
                    if !set.contains(&Rc::as_ptr(&r.node)) {
                        out.used_but_set.insert(record);
                    }
                }
            }
        }
        out
    }
}

/// The item of a name, or that of a condition-name.
fn item_of(model: &sem::Model, outcome: &Outcome) -> Option<(ProgramId, ItemId)> {
    let Outcome::Resolved(Target { program, definition }) = *outcome else { return None };
    match definition {
        Definition::Item(i) => Some((program, i)),
        Definition::Condition(c) => Some((program, model.programs[program].conditions[c].item)),
        _ => None,
    }
}

/// Whether the name only stands after USING of the header or of ENTRY, or in a clause which describes an item: what it redefines or
/// renames, or the key of a table.
fn is_only_named(name: &Rc<Tree>) -> bool {
    let mut at = name.parent();
    while let Some(node) = at {
        match node.name().unwrap_or_default() {
            "dependingOn" | "statement" => return false,
            "entryStatement" => return true,
            "header" => return node.parent().is_some_and(|p| p.is_node_named("procedureDivision")),
            "redefinesClause" | "renamesClause" | "occursClause" => return true,
            _ => {}
        }
        at = node.parent();
    }
    false
}

/// What the statement does whose name after ADDRESS OF this is. `is_given`: an option of EXEC CICS which gives an address.
/// `is_record`: the item is a record.
fn how(name: &Rc<Tree>, is_given: bool, is_record: bool) -> How {
    let mut at = name.clone();
    while let Some(parent) = at.parent() {
        match parent.name().unwrap_or_default() {
            "addressOf" => {
                let Some(around) = parent.parent() else { return How::Read };
                // [MF] A part of a record, or an item in it, is passed as a copy (HRLHLHPDF804).
                let is_whole = is_record && below(&parent, "referenceModifier").is_none();
                return match around.name().unwrap_or_default() {
                    _ if sem::pointer_coercion::gets_address(&parent) => How::Set,
                    // For Micro Focus; it is refused for IBM.
                    "giving" => How::Set,
                    "invokeStatement" => How::Invoked,
                    "arg" if is_whole && around.parent().is_some_and(|p| p.is_node_named("byReference")) => How::Passed,
                    _ => How::Read,
                };
            }
            "allocateStatement" => return How::Set,
            "cicsStatement" if is_given => {
                let command = parent.child_named("command").map(|c| upper(&c)).unwrap_or_default();
                let option = name.ancestor("option").and_then(|o| nodes(&o).first().map(|n| upper(n))).unwrap_or_default();
                let option = option.split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default();
                return How::Commanded(format!("{command} {option}"));
            }
            "dataAddressIdentifier" | "statement" => return How::Read,
            _ => {}
        }
        at = parent;
    }
    How::Read
}

/// `A and B`, `A, B and C`
fn listed(names: &[String]) -> String {
    match names {
        [all @ .., last] if !all.is_empty() => format!("{} and {last}", all.join(", ")),
        _ => names.concat(),
    }
}

impl Lowerer<'_> {
    /// Whether the item is a record of the LINKAGE SECTION.
    fn is_linkage_record(&self, item: ItemId) -> bool {
        let item = &self.program.items[item];
        item.section == Section::Linkage && item.parent.is_none()
    }

    /// The records of the LINKAGE SECTION with the storage of `first`, which the others redefine, in the order of the source.
    fn of_storage(&self, first: ItemId) -> Vec<ItemId> {
        (0..self.program.items.len()).filter(|&i| self.is_linkage_record(i) && self.redefined_record(i) == first).collect()
    }

    /// The parameters with that storage, in the order of [`Program::parameters`].
    fn parameters_of_storage(&self, first: ItemId) -> Vec<ItemId> {
        let all = self.parameters.iter().chain(&self.entry_parameters).copied();
        all.filter(|&p| self.is_linkage_record(p) && self.redefined_record(p) == first).collect()
    }

    /// The parameter to which a record belongs: itself, or the first one which it redefines. `None`: it belongs to no single one.
    fn belongs_to(&self, record: ItemId) -> Option<ItemId> {
        std::iter::successors(Some(record), |&i| self.program.items[i].redefines).find(|&i| self.number_of_parameter(i).is_some())
    }

    /// Whether no rule of these is for the program: a method of Micro Focus, whose parameters are not looked at here, and GnuCOBOL.
    fn is_not_looked_at(&self) -> bool {
        self.is_micro_focus_method() || self.rules.has_gnucobol_pointers()
    }

    /// Decides the point UCA078 for each storage of several parameters, before the storage is laid out, which needs the answer.
    pub(crate) fn decide_addresses(&mut self) {
        if self.is_not_looked_at() {
            return;
        }
        let addresses = self.unknown.addresses.clone();
        let name = |i: ItemId| self.program.items[i].name.as_deref().unwrap_or("FILLER").to_uppercase();
        let (mut accepted, mut apart, mut errors) = (HashSet::new(), HashSet::new(), Vec::new());
        for first in (0..self.program.items.len()).filter(|&i| self.is_linkage_record(i) && self.program.items[i].redefines.is_none()) {
            let parameters = self.parameters_of_storage(first);
            if let [parameter] = parameters[..] {
                match self.decide_kept_link(first, parameter, &addresses) {
                    Ok(true) => drop(apart.insert(first)),
                    Ok(false) => {}
                    Err(e) => errors.push(e),
                }
                continue;
            }
            if parameters.is_empty() {
                continue;
            }
            let asked: Vec<&Asked> = addresses.asked.iter().filter(|a| a.program == self.id && self.redefined_record(a.record) == first).collect();
            let used: HashSet<ItemId> = self.of_storage(first).into_iter().filter(|&r| addresses.used.contains(&(self.id, r))).filter_map(|r| self.belongs_to(r)).collect();
            // Whether it matters where another parameter is than the one to which the record belongs.
            let counts = |a: &Asked| match self.belongs_to(a.record) {
                Some(own) => used.iter().any(|&p| p != own),
                // It is at one argument or the other, so an address which a program gets is open in any case.
                None => matches!(a.how, How::Read | How::Passed) || !used.is_empty(),
            };
            let names = listed(&parameters.iter().map(|&p| name(p)).collect::<Vec<_>>());
            let elsewhere = asked.iter().filter(|a| counts(a)).find_map(|a| match &a.how {
                How::Passed => Some((a.record, format!("BY REFERENCE ADDRESS OF {}", name(a.record)), "the called program")),
                How::Commanded(option) => Some((a.record, format!("EXEC CICS {option}(ADDRESS OF {})", name(a.record)), "the command")),
                _ => None,
            });
            if let Some((record, what, who)) = elsewhere {
                let text = format!("not supported yet: {what}, as {names} are parameters with one storage: {who} sets one address, and each of them has its own");
                errors.push(Error { position: position(&self.program.items[record].node), text });
                continue;
            }
            let Some(record) = asked.iter().filter(|a| counts(a)).map(|a| a.record).min() else { continue };
            let place = format!("not supported: the address of {}, as the parameters {names} have one storage by REDEFINES: no page tells where each of them is then", name(record));
            match self.decide("UCA078", &place) {
                Ok(_) => {
                    accepted.insert(first);
                }
                Err(text) => errors.push(Error { position: position(&self.program.items[record].node), text }),
            }
        }
        self.moved_together = accepted;
        self.kept_apart = apart;
        errors.into_iter().for_each(|e| self.fail(e));
    }

    /// [MF] The point UCA078 for the only parameter of a storage with STICKY-LINKAGE: what belongs to no parameter keeps its link
    /// from one CALL to the next (HRCDRHCDIR6S), and the parameter gets that of its argument, though both are one storage
    /// (HRLHLHPDF40K). It is no question where a statement gives the record an address and only one of them is used: then the
    /// record has a pointer of its own (`kept_apart`), or both have that of the parameter.
    /// Gives whether the record has a pointer of its own.
    fn decide_kept_link(&self, first: ItemId, parameter: ItemId, addresses: &Addresses) -> std::result::Result<bool, Error> {
        if self.program.settings.keeps_links != Some(true) || self.redefining_parameter(first).is_none() {
            return Ok(false);
        }
        let of_none = |r: ItemId| self.redefined_record(r) == first && self.belongs_to(r).is_none();
        let asked: Vec<&Asked> = addresses.asked.iter().filter(|a| a.program == self.id && of_none(a.record)).collect();
        let Some(record) = asked.iter().map(|a| a.record).min() else { return Ok(false) };
        if asked.iter().any(|a| a.how.receives_address()) {
            let records = self.of_storage(first);
            if !records.iter().any(|&r| !of_none(r) && addresses.used.contains(&(self.id, r))) {
                return Ok(true);
            }
            if !records.iter().any(|&r| of_none(r) && addresses.used_but_set.contains(&(self.id, r))) {
                return Ok(false);
            }
        }
        let name = |i: ItemId| self.program.items[i].name.as_deref().unwrap_or("FILLER").to_uppercase();
        let (item, parameter) = (name(record), name(parameter));
        let place = format!(
            "not supported: the address of {item}, as the parameter {parameter} has the same storage by REDEFINES and STICKY-LINKAGE keeps the link of \
             {item} apart from that of {parameter}: no page tells where each of them is then"
        );
        self.decide("UCA078", &place).map(|_| false).map_err(|text| Error { position: position(&self.program.items[record].node), text })
    }

    /// The parameter whose place this record of the LINKAGE SECTION has, which is no parameter and which that one redefines, if
    /// the address of the record, or of another one which redefines it, is used. With several such parameters it is the last one
    /// after USING where UCA078 is accepted; else the record has a pointer of its own. So it has where STICKY-LINKAGE keeps its link
    /// and the parameter is not used (`decide_kept_link`).
    pub(crate) fn redefining_parameter(&self, record: ItemId) -> Option<ItemId> {
        if self.is_micro_focus_method() || !self.is_linkage_record(record) || self.program.items[record].redefines.is_some() || self.number_of_parameter(record).is_some() || self.kept_apart.contains(&record) {
            return None;
        }
        let one = match self.parameters_of_storage(record)[..] {
            [one] => one,
            [.., last] if self.moved_together.contains(&record) => last,
            _ => return None,
        };
        let of_one = self.of_storage(record);
        let is_used = of_one.iter().any(|&i| i != one && self.is_addressed(i)) && of_one.iter().all(|&i| self.returning != Some(i));
        is_used.then_some(one)
    }

    /// [GC] Whether a record of the LINKAGE SECTION which redefines nothing is at a pointer because the address of one which redefines
    /// it is set or asked: for cobc 3.2 all of a storage has one address, and all of it can be used as data (measured).
    pub(crate) fn shares_address_gc(&self, record: ItemId) -> bool {
        self.rules.has_gnucobol_pointers() && self.of_storage(record).into_iter().any(|r| self.is_addressed(r))
    }

    /// Whether a statement gives a record of the storage of `first` an address, so that all of it has that one (Enterprise COBOL 6.4
    /// Language Reference, pp. 225, 443; HRLHLHPDF40K, HRLHLHPDFC03).
    pub(crate) fn has_given_address(&self, first: ItemId) -> bool {
        self.of_storage(first).into_iter().any(|r| self.unknown.addresses.given.contains(&(self.id, r)))
    }

    /// Why the storage of a record which redefines another cannot get an address: its first record has storage but no pointer, or a
    /// parameter of a method of Micro Focus has the storage. `place` is where the record is.
    pub(crate) fn address_not_given(&self, record: ItemId, place: &Place) -> Option<String> {
        self.program.items[record].redefines?;
        let first = self.redefined_record(record);
        let name = |i: ItemId| self.program.items[i].name.as_deref().unwrap_or("FILLER").to_uppercase();
        if self.returning == Some(first) {
            return Some(format!("as it redefines {}, which is after RETURNING", name(first)));
        }
        if !self.is_micro_focus_method() {
            return None;
        }
        match self.parameters_of_storage(first)[..] {
            [] => None,
            // [MF] The parameter has a pointer where the program uses its own address.
            [parameter] if parameter == first => (!matches!(place.area, Area::Based(_))).then(|| format!("as it redefines {}, which is a parameter of a method", name(first))),
            [parameter, ..] => Some(format!("as it redefines {}, and the parameter {} of the method has the same storage", name(first), name(parameter))),
        }
    }

    /// Whether a parameter is where a pointer says though its own address is not used: that of a record which belongs to it is, or
    /// a statement which sets the address of another record of the storage sets that of this one too.
    pub(crate) fn is_moved_with_others(&self, parameter: ItemId) -> bool {
        if self.is_not_looked_at() || !self.is_linkage_record(parameter) {
            return false;
        }
        let first = self.redefined_record(parameter);
        self.moved_together.contains(&first) || self.of_storage(first).into_iter().any(|r| self.is_addressed(r) && self.belongs_to(r) == Some(parameter))
    }

    /// Whether a record cannot be used as data though it has a place: a parameter redefines it, or what it redefines, or a statement
    /// gives another record of the storage an address, and that of this one is only read, which gives it no storage (Enterprise COBOL
    /// 6.4 Language Reference, p. 264; HRLHLHPDF307).
    pub(crate) fn is_only_asked_for(&self, record: ItemId, name: &Tree) -> bool {
        let addresses = &self.unknown.addresses;
        if self.rules.has_gnucobol_pointers() || !self.is_linkage_record(record) || self.returning == Some(record) || addresses.not_data.contains(&std::ptr::from_ref(name)) {
            return false;
        }
        let is_given = |i: ItemId| addresses.given.contains(&(self.id, i));
        let first = self.redefined_record(record);
        let is_shared = match self.parameters_of_storage(first).is_empty() {
            true => self.has_given_address(first),
            false => !self.is_micro_focus_method(),
        };
        is_shared
            && self.belongs_to(record).is_none()
            && !std::iter::successors(Some(record), |&i| self.program.items[i].redefines).any(is_given)
    }

    /// What to do where [`Self::is_only_asked_for`] refuses the use of a record, if one parameter has its storage. With STICKY-LINKAGE both cannot be
    /// used: UCA078.
    pub(crate) fn use_in_its_place(&self, record: ItemId, name: &Tree) -> Option<String> {
        if !self.is_only_asked_for(record, name) {
            return None;
        }
        let [parameter] = self.parameters_of_storage(self.redefined_record(record))[..] else { return None };
        let of = |i: ItemId| self.program.items[i].name.as_deref().unwrap_or("FILLER").to_uppercase();
        let (record, parameter) = (of(record), of(parameter));
        Some(match self.program.settings.keeps_links == Some(true) {
            true => format!("; the parameter {parameter} has its storage, and only {parameter} can be used"),
            false => format!("; the parameter {parameter} has its storage: use {parameter}, or write SET ADDRESS OF {record} TO ADDRESS OF {parameter} before it"),
        })
    }

    /// The records at each pointer, when all have their place.
    pub(crate) fn note_records(&mut self) {
        for (n, based) in self.based.iter_mut().enumerate() {
            let mut records: Vec<ItemId> = self.records.iter().filter(|(_, place)| place.0 == Area::Based(n)).map(|(&i, _)| i).collect();
            records.sort_unstable();
            if !records.is_empty() {
                based.records = records;
            }
        }
    }

    /// The other pointers which a statement sets that gives the record at `place` an address: those of the other parameters with
    /// its storage, where UCA078 is accepted. As this program sees them.
    pub(crate) fn moved_with(&self, place: &Place) -> Vec<Place> {
        let (up, own) = match place.area {
            Area::Based(n) => (0, n),
            Area::OuterBased(up, n) => (up, n),
            _ => return Vec::new(),
        };
        let owner = self.owner(place);
        let first = owner.redefined_record(owner.based[own].records[0]);
        if !owner.moved_together.contains(&first) {
            return Vec::new();
        }
        let is_other = |n: usize, b: &Based| n != own && b.parameter.is_some() && owner.redefined_record(b.records[0]) == first;
        owner.based.iter().enumerate().filter(|(n, b)| is_other(*n, b)).map(|(_, b)| self.seen(b.pointer.clone(), up)).collect()
    }
}

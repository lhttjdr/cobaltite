//! Storage which the program looks at in several ways: the records of a file,
//! items with REDEFINES, and numbers which may not be valid.
//!
//! It is a `Cobol.Area`, which has the characters as they are in COBOL. Each
//! of its descriptions is a *view*: a class with methods which get and set
//! items in the area. A table is a method with an index. An item which is not
//! a group, or is a table, is a method of the class which has the area.

use std::collections::{HashMap, HashSet};

use cobaltite_ir::{Condition, End, Operand, Operation, Place, Returning};
use cobaltite_runtime::{figurative_bytes, Class, Figurative, Repr, SignPlace};
use cobaltite_semantics::ItemId;

use crate::calls::set_places;
use crate::data::{is_text, number_of_item, size_of};
use crate::nest::Program;
use crate::places::{leaves_range, literal, number_of, reaches_record};
use crate::syntax::{error, Result};
use crate::texts::quoted;
use crate::{comments, Translator};

#[derive(Clone)]
pub(crate) struct Area {
    /// What the others redefine: the area is at its place.
    pub first: ItemId,
    /// Those which are used.
    pub members: Vec<ItemId>,
    /// The field for it.
    pub name: String,
    pub size: usize,
}

#[derive(Clone, Default)]
pub(crate) struct Areas {
    all: Vec<Area>,
    /// By their members.
    by_member: HashMap<ItemId, usize>,
    /// Items which the program sets.
    set: HashSet<ItemId>,
    /// Numbers with IS NUMERIC: their characters may be anything.
    pub tested: HashSet<ItemId>,
    /// Numbers which are in an area as their bytes are not a number at the start.
    pub unset: HashMap<ItemId, crate::assigned::Unset>,
    /// Numbers whose bytes are not a number at the start, but which are only used by their
    /// values: a field has what `Number::get` reads from them (`assigned.rs`).
    pub by_value: HashSet<ItemId>,
    /// Storage whose bytes something else than its own numbers can set, so that binary items in it can hold more than
    /// their PICTURE (`filled.rs`). Also of areas which are part of others.
    pub filled: HashSet<ItemId>,
    /// Groups with INITIALIZE.
    pub initialized: HashSet<ItemId>,
    /// The same for those with an OCCURS DEPENDING ON which is not all used.
    pub counted: HashSet<ItemId>,
    /// [MF] Records whose items subscripts can lead out of their tables (`places::reaches_record`), or out of their own range in a
    /// table of tables (`places::leaves_range`): who calls the methods of these looks at the indexes.
    pub reaching: HashSet<ItemId>,
    /// The methods for the items of the class which is being written.
    pub methods: Vec<String>,
    /// [MF] The areas of records which are where a pointer says, by their numbers: the class of each, and the name by which
    /// a message tells that it has no address.
    checked: HashMap<usize, (String, String)>,
}

impl Areas {
    pub fn is_member(&self, item: ItemId) -> bool {
        self.by_member.contains_key(&item)
    }

    /// The area which is where this item is.
    pub fn at(&self, first: ItemId) -> Option<usize> {
        self.all.iter().position(|a| a.first == first && !a.members.is_empty())
    }

    /// These records are one area, that of the first of them which has one: also those which the program does not use.
    fn join(&mut self, records: &[ItemId]) {
        if let Some(area) = records.iter().find_map(|r| self.by_member.get(r).copied()) {
            records.iter().for_each(|&r| _ = self.by_member.entry(r).or_insert(area));
        }
    }

    /// What is first in each of those which have no name yet.
    pub fn firsts(&self) -> Vec<ItemId> {
        self.all.iter().filter(|a| !a.members.is_empty() && a.name.is_empty()).map(|a| a.first).collect()
    }

    pub fn area(&self, id: usize) -> &Area {
        &self.all[id]
    }

    /// The area with this record of a file.
    pub fn with(&self, record: ItemId) -> Option<&Area> {
        self.by_member.get(&record).map(|&a| &self.all[a])
    }

    pub fn name(&mut self, first: ItemId, name: String) {
        if let Some(a) = self.at(first) {
            self.all[a].name = name;
        }
    }

    /// The class which the area with this record has of its own, and the name of the record.
    pub fn checked(&self, record: ItemId) -> Option<&(String, String)> {
        self.by_member.get(&record).and_then(|a| self.checked.get(a))
    }

    pub fn check(&mut self, record: ItemId, class: String, name: String) {
        if let Some(&a) = self.by_member.get(&record) {
            self.checked.insert(a, (class, name));
        }
    }

    /// The field of the area which has this item, if it has been named.
    pub fn field_name(&self, item: ItemId) -> Option<&str> {
        self.by_member.get(&item).map(|&a| self.all[a].name.as_str()).filter(|n| !n.is_empty())
    }
}

/// [MF] The class of the area of a record which is where a pointer says. A use of its bytes while it has no address names
/// the record, as `run` does; its parts keep the class. ADDRESS OF and SET ADDRESS OF use no bytes.
fn checked_class(class: &str, record: &str) -> Vec<String> {
    let mut out = vec![
        String::new(),
        "    /** The storage of a record which is where a pointer says. */".to_string(),
        format!("    static class {class} extends Cobol.Area {{"),
        format!("        {class}(int size) {{"),
        "            super(size, true);".into(),
        "        }".into(),
        String::new(),
        format!("        {class}(Cobol.Area other) {{"),
        "            super(other);".into(),
        "        }".into(),
        String::new(),
        "        @Override".into(),
        "        void checkAddress() {".into(),
        format!("            Cobol.hasStorage(this, {});", crate::encoded::quoted_text(record)),
        "        }".into(),
    ];
    for (name, parameters, arguments) in [
        ("part", "int position, int size", "position, size"),
        ("reached", "int position, int size", "position, size"),
        ("reaching", "int size", "size"),
        ("within", "int by, int size", "by, size"),
        ("shifted", "int by", "by"),
    ] {
        out.extend([
            String::new(),
            "        @Override".into(),
            format!("        Cobol.Area {name}({parameters}) {{"),
            format!("            return new {class}(super.{name}({arguments}));"),
            "        }".into(),
        ]);
    }
    out.push("    }".into());
    out
}

/// The first one of those which describe the same storage.
pub(crate) fn first_of(p: &Program, item: ItemId) -> ItemId {
    std::iter::successors(Some(item), |&i| p.items[i].redefines).last().expect("at least itself")
}

/// The descriptions of the storage at `first` which its area has: those which the program uses. Where it names none of them, or the
/// storage has only one, that is `own`, the item for which it is asked.
fn members_of(in_use: &HashMap<ItemId, Vec<ItemId>>, first: ItemId, own: ItemId) -> Vec<ItemId> {
    in_use.get(&first).filter(|m| !m.is_empty()).cloned().unwrap_or_else(|| vec![own])
}

/// The places which get characters, and not a number, from an operation. The interpreter keeps the characters which are put there, and
/// looks at them only when a number is used. Only digits are the same as the numbers which they stand for: those which DISPLAY numbers
/// without a separate sign show for themselves.
pub(crate) fn set_as_characters<'o>(p: &Program, o: &'o Operation) -> Vec<&'o Place> {
    let changed = match o {
        Operation::Fill { .. } | Operation::Compute { .. } | Operation::Divide { .. } => Vec::new(),
        Operation::Move { from: Operand::Figurative(f), to } => {
            let one = if let Figurative::All(text) | Figurative::AllNational(text) = f { text.len() } else { 1 };
            let is_digits = figurative_bytes(f, one).iter().all(u8::is_ascii_digit);
            to.iter().filter(|t| !is_digits || !zoned_only(p, t.item)).collect()
        }
        o => crate::calls::changed_by(o),
    };
    changed.into_iter().filter(|p| number_of(p).is_none()).collect()
}

/// Whether all numbers in a group are zoned and without a separate sign.
fn zoned_only(p: &Program, group: Option<ItemId>) -> bool {
    let Some(group) = group else { return false };
    match number_of_item(p, group) {
        Some(n) => matches!(n.repr, Repr::Zoned(SignPlace::Last | SignPlace::First)),
        None => p.items[group].children.iter().all(|&c| zoned_only(p, Some(c))),
    }
}

impl Translator<'_> {
    /// Whether methods get and set it.
    pub fn is_viewed(&self, item: ItemId) -> bool {
        self.fields.chain(self.program, item).iter().any(|&i| self.fields.areas.is_member(i))
    }

    /// What is in a group, with the RENAMES at its end.
    pub fn items_in(&self, group: ItemId) -> Vec<ItemId> {
        let items = &self.program.items;
        let renames = (group..items.len()).filter(|&i| items[i].renames.is_some() && items[i].parent == Some(group));
        items[group].children.iter().copied().chain(renames).collect()
    }

    /// Whether a method gets it, and not a field.
    pub fn is_accessor(&self, item: ItemId) -> bool {
        let i = &self.program.items[item];
        (!i.is_group() || i.occurs.is_some()) && self.is_viewed(item)
    }

    /// Which storage has to be an area. `in_use` has those of several
    /// descriptions which are used, by the first one.
    pub fn find_areas(&mut self, used: &HashSet<ItemId>, in_use: &HashMap<ItemId, Vec<ItemId>>, bases: &HashMap<ItemId, Option<usize>>) {
        let p = self.program;
        // Whether bytes are a number, which decides some of the areas, is as the run reads them: by the rule of the run (`run_unit.rs`).
        self.world.run[self.id].in_force();
        // All records at one pointer are one area, whichever of them needs it: the address is set there. So before the others.
        let at_pointers: Vec<Vec<ItemId>> = self.ir.based.iter().map(|b| b.records.clone()).filter(|r| p.has(r[0]) && !self.is_section_parameter(r[0])).collect();
        let mut without_area = HashSet::new();
        for records in at_pointers {
            let members: Vec<ItemId> = records.iter().copied().filter(|r| used.contains(r)).collect();
            // A parameter of which the program uses nothing, nor its address, has no field to be given to.
            if members.is_empty() {
                without_area.extend(records);
                continue;
            }
            self.add_views(records[0], members);
            self.fields.areas.join(&records);
        }
        let shared = &self.world.sharing.areas[self.id];
        let read: HashSet<usize> = (self.ir.blocks.iter().flat_map(|b| &b.operations))
            .filter_map(|(o, _)| match o {
                Operation::Read { file, .. } | Operation::Return { file } => Some(*file),
                _ => None,
            })
            .collect();
        for (n, (f, file)) in p.files.iter().zip(&self.ir.files).enumerate().filter(|(_, (_, l))| l.outer.is_none()) {
            let records: Vec<ItemId> = f.records.iter().copied().filter(|r| used.contains(r)).collect();
            let is_shared = !records.is_empty() && shared.contains(&f.records[0]);
            // What is written can then be longer than the record which is named.
            let has_whole = file.length.is_some() || self.has_whole_area(file);
            let is_shorter = |r: &ItemId| has_whole && size_of(&p.items[*r]) < file.record.size;
            // READ can leave bytes of it undefined, which only an area knows.
            let tracks = cobaltite_ir::undefined::tracks(&self.ir.rules, file);
            // What is read can have any characters where the record has numbers.
            let with_numbers: Vec<ItemId> = match read.contains(&n) {
                true => records.iter().copied().filter(|&r| self.has_numbers(r)).collect(),
                false => Vec::new(),
            };
            if file.shares_record {
                // SAME RECORD AREA: one area has the records of all of them.
                let at = (&file.record.area, file.record.address);
                let together = p.files.iter().zip(&self.ir.files).filter(|(_, l)| l.outer.is_none() && l.shares_record && (&l.record.area, l.record.address) == at);
                let (mut all, mut size, mut first) = (Vec::new(), 0, None);
                // The record which is described first, as the area is declared before it.
                for (g, l) in together {
                    first = first.into_iter().chain(g.records.first().copied()).min();
                    all.extend(g.records.iter().copied().filter(|r| used.contains(r)));
                    size = size.max(l.record.size);
                }
                // The area is declared before the first one.
                all.sort_unstable();
                self.fields.areas.filled.extend(&all);
                self.add_area(first.expect("a file with records"), all, size);
            } else if records.len() > 1 || is_shared || records.iter().any(is_shorter) || ((tracks || file.area_while_open || self.has_longer_area(n)) && !records.is_empty()) || !with_numbers.is_empty() || (file.external.is_some() && !records.is_empty()) {
                if read.contains(&n) || records.len() > 1 || is_shared || file.external.is_some() {
                    self.fields.areas.filled.extend(&records);
                }
                self.add_area(f.records[0], records, file.record.size);
            }
            let mut numbers = HashSet::new();
            with_numbers.into_iter().for_each(|r| self.zoned_below(r, &mut numbers));
            self.fields.areas.tested.extend(numbers);
        }
        // EXTERNAL records are the same storage in all programs.
        let mut externals: Vec<ItemId> = self.fields.externals.keys().copied().filter(|r| !is_record_of_file(p, *r)).collect();
        externals.sort_unstable();
        for first in externals {
            let members = members_of(in_use, first, first);
            // They start with bytes which are no number, as those without a value below, and other programs put there what they like.
            let mut numbers = HashSet::new();
            members.iter().for_each(|&m| self.with_characters(m, &mut numbers));
            self.fields.areas.tested.extend(numbers);
            self.add_views(first, members);
        }
        for (&first, members) in in_use {
            // Who calls the program knows only the first one.
            let is_parameter = p.is_given(first) && p.items[first].parent.is_none();
            if members.len() > 1 || (is_parameter && !members.is_empty() && members != &[first]) {
                self.add_views(first, members.clone());
            }
        }
        self.find_reaching(in_use);
        let renamed = used.iter().filter(|&&i| p.items[i].renames.is_some()).map(|&i| self.fields.chain(p, i)[0]);
        // Of the records of a file the first one may not be used.
        let is_record = |i: &ItemId| p.files.iter().any(|f| f.records.contains(i));
        let others: Vec<ItemId> = renamed.chain(shared.iter().copied().filter(|i| !is_record(i))).collect();
        // The number in 16 bytes without a sign can be too large to be read, but not to be stored (`Fault::HighestBit`):
        // the methods of an area tell so where the interpreter does.
        // Those which a CALL or a MOVE only passes on have their characters, as in the interpreter, also in a group whose
        // items the program does not name. BINARY has more than its PICTURE only where something else sets its bytes.
        let (given, is_read_inside) = self.given_to_others();
        let is_sixteen = |i: &ItemId| {
            size_of(&p.items[*i]) == 16 && number_of_item(p, *i).is_some_and(|n| !n.signed && (n.repr == Repr::Binary || n.holds_bytes()))
        };
        let is_wide = |i: &ItemId| {
            let chain = self.fields.chain(p, *i);
            let record = &p.items[chain[0]];
            let is_shown = used.contains(i)
                || p.items[*i].renames.is_none() && chain.iter().any(|x| used.contains(x)) && !chain.iter().any(|x| self.fields.hidden.contains(x));
            let is_set = p.is_given(chain[0]) || (is_read_inside && record.file.is_some()) || chain.iter().any(|x| given.contains(x));
            is_shown && (is_set || number_of_item(p, *i).is_some_and(|n| n.repr != Repr::Binary))
        };
        let sixteen: Vec<ItemId> = p.own_items.clone().filter(is_sixteen).collect();
        let wide: Vec<ItemId> = sixteen.iter().copied().filter(is_wide).collect();
        self.fields.areas.tested.extend(sixteen.into_iter().filter(|i| used.contains(i)));
        let halves = self.items_with_halves(used, in_use);
        self.fields.areas.tested.extend(&halves);
        for item in others.into_iter().chain(self.items_with_any_characters()).chain(wide) {
            let first = first_of(p, item);
            self.add_views(first, members_of(in_use, first, item));
        }
        for item in halves {
            let first = first_of(p, item);
            self.add_own_views(first, members_of(in_use, first, item));
        }
        // Characters which a program called puts there stay as they are, and are looked at only where a number is used.
        for record in p.own_items.clone().filter(|r| p.items[*r].parent.is_none() && used.contains(r)) {
            let base = bases.get(&record).copied().flatten().unwrap_or(0);
            let mut numbers = HashSet::new();
            self.with_characters(record, &mut numbers);
            numbers.retain(|&i| self.world.gets_characters(self.id, record, &self.all_occurrences(i, base)));
            if !numbers.is_empty() {
                let first = first_of(p, record);
                self.add_views(first, members_of(in_use, first, record));
                self.fields.areas.tested.extend(numbers);
            }
        }
        // What a pointer reaches gets any characters through another description, so its zoned numbers keep theirs.
        for record in p.own_items.clone().filter(|&r| p.items[r].parent.is_none() && self.world.is_at_address(self.id, r)) {
            let mut zoned = HashSet::new();
            match number_of_item(p, record) {
                Some(n) if matches!(n.repr, Repr::Zoned(_)) => _ = zoned.insert(record),
                Some(_) => {}
                None => self.zoned_below(record, &mut zoned),
            }
            self.fields.areas.tested.extend(zoned.into_iter().filter(|i| used.contains(i)));
        }
        // Numbers whose bytes are not a number until they are set.
        let (unset, by_value) = self.unset_numbers(bases);
        for (item, why) in unset {
            // The field of a binary number has room for what its bytes are at the start.
            if by_value.contains(&item) {
                self.fields.areas.filled.insert(item);
                continue;
            }
            let first = first_of(p, item);
            // Of descriptions which the program does not name only the first one is there.
            if first != item && in_use.get(&first).is_some_and(Vec::is_empty) {
                continue;
            }
            self.add_views(first, members_of(in_use, first, item));
            // Its characters are copied as they are, as by a CALL, also those of a packed
            // number, which are spaces without a VALUE for Micro Focus (run.data-without-value).
            if number_of_item(p, item).is_some_and(|n| matches!(n.repr, Repr::Zoned(_) | Repr::Packed | Repr::UnsignedPacked)) {
                self.fields.areas.tested.insert(item);
            }
            self.fields.areas.unset.insert(item, why);
        }
        self.fields.areas.by_value.extend(by_value);
        // A parameter which is or has zoned numbers has the bytes of the argument, which need
        // not be numbers when it is called (run.invalid-zoned), and of which a BY CONTENT copy
        // may only have a part. They are read only where the program reads them, as in the
        // interpreter, so it is an area.
        // [MF] So is the item of RETURNING, which has the bytes of the one of the CALL or INVOKE, unless the
        // program sets it first.
        for n in 0..=self.ir.parameters.len() {
            let Some(item) = crate::sharing::parameter_of(p, self.ir, n) else { continue };
            let is_value = self.ir.by_value.get(n).is_some_and(Option::is_some);
            let mut zoned = HashSet::new();
            match number_of_item(p, item) {
                Some(n) if matches!(n.repr, Repr::Zoned(_)) => _ = zoned.insert(item),
                Some(_) => {}
                None => self.zoned_below(item, &mut zoned),
            }
            // So is one with packed numbers, as those of items without a VALUE given to the
            // CALL (run.data-without-value), unless the program sets them all first: then it
            // reads none of the bytes of the argument (`sets_parameter_first`).
            let has_packed = self.has_packed(item) && !self.sets_parameter_first(n);
            let has_zoned = !zoned.is_empty() && (n < self.ir.parameters.len() || !self.sets_parameter_first(n));
            if used.contains(&item) && !is_value && (has_zoned || has_packed) {
                self.add_views(item, members_of(in_use, item, item));
                self.fields.areas.tested.extend(zoned);
            }
        }
        // INITIALIZE REPLACING of a group with OCCURS or REDEFINES in it puts the bytes which the IR
        // has into its area, as the interpreter does: only those of the items of the categories
        // named, in all occurrences, and none for those which redefine others.
        let replacing: HashSet<crate::At> = crate::syntax::all_named(&p.node, &["initializeStatement"])
            .iter()
            .filter(|s| s.has_child("replacing"))
            .map(|s| crate::key(&crate::syntax::position(s)))
            .collect();
        for b in self.lowered_below().flat_map(|l| &l.blocks) {
            for (o, at) in &b.operations {
                let Operation::Fill { to: Place { item: Some(group), part: None, cut: None, .. }, .. } = o else { continue };
                if replacing.contains(&crate::key(at)) && p.items[*group].is_group() && !self.elementary_in(*group, &mut Vec::new()) {
                    let first = first_of(p, self.fields.chain(p, *group)[0]);
                    self.add_own_views(first, members_of(in_use, first, first));
                }
            }
        }
        // INITIALIZE of a group is for the first description of a storage.
        for b in self.lowered_below().flat_map(|l| &l.blocks) {
            for (o, _) in &b.operations {
                if let Operation::Fill { to: Place { item: Some(group), .. }, .. } = o {
                    for (&first, members) in in_use {
                        let is_inside = self.fields.chain(p, first).contains(group) && first != *group;
                        if is_inside && !members.is_empty() && members != &[first] {
                            self.add_views(first, members.clone());
                        }
                    }
                }
            }
        }
        // What a MOVE carries undefined bytes to is watched (`cobaltite_ir::undefined::watched`):
        // only an area knows them.
        let mut carried: Vec<ItemId> = Vec::new();
        for (o, _) in self.ir.blocks.iter().flat_map(|b| &b.operations) {
            let Operation::Move { from: Operand::Item(from), to } = o else { continue };
            if cobaltite_ir::undefined::carries(self.ir, from, to) && cobaltite_ir::undefined::is_watched(self.ir, from) {
                carried.extend(to.iter().filter_map(|t| t.item).filter(|&i| p.has(i)).map(|i| first_of(p, self.fields.chain(p, i)[0])));
            }
        }
        // [MF] So are the items of ACCEPT ... FROM ENVIRONMENT, also elementary ones of level 01.
        let accepted = cobaltite_ir::undefined::accepted(self.ir).filter_map(|t| t.item).filter(|&i| p.has(i));
        carried.extend(accepted.map(|i| first_of(p, self.fields.chain(p, i)[0])));
        // [MF] So is a RELATIVE KEY which a locked record leaves in doubt (`cobaltite_ir::undefined::followed_numbers`).
        let mut numbers = Vec::new();
        for item in self.ir.followed_numbers.iter().filter_map(|&f| self.ir.files[f].keyed.as_ref()?.number.as_ref()?.item).filter(|&i| p.has(i)) {
            let first = first_of(p, self.fields.chain(p, item)[0]);
            carried.push(first);
            numbers.push((first, item));
        }
        carried.sort_unstable();
        carried.dedup();
        for r in carried {
            let own = numbers.iter().find(|(first, _)| *first == r).map_or(r, |&(_, item)| self.fields.chain(p, item)[0]);
            self.add_views(r, members_of(in_use, r, own));
        }
        // What a pointer can point into, or where one says, has the bytes of an area.
        let mut pointed: Vec<ItemId> = self.pointed_records().into_iter().collect();
        pointed.sort_unstable();
        for r in pointed.into_iter().filter(|r| !without_area.contains(r)) {
            self.add_views(r, members_of(in_use, r, r));
        }
        // A record with OCCURS UNBOUNDED has no storage of its own.
        let unbounded: Vec<ItemId> = p.own_items.clone().filter(|&r| p.items[r].parent.is_none() && p.is_unbounded_group(r)).collect();
        for r in unbounded {
            self.add_views(r, members_of(in_use, r, r));
        }
        // EXEC SQL reads and sets the bytes of its host variables (`sql.rs`), also those of the
        // programs in this one which are its data (GLOBAL).
        let mut sql_items: Vec<ItemId> = self.programs_below().into_iter().flat_map(|(_, l)| crate::sql::sql_records(self.program, l)).filter(|&i| self.program.has(i)).collect();
        sql_items.sort_unstable();
        sql_items.dedup();
        // What it stores into them is a number of their PICTURE, but for the point USQ097 (`fill_binaries`).
        for r in sql_items {
            self.add_own_views(r, members_of(in_use, r, r));
        }
        // [MF] What the routines of the library read and change by its bytes, which need not be those of a number (`library.rs`).
        let mut library_items: Vec<ItemId> = self.programs_below().into_iter().flat_map(|(_, l)| crate::library::records(self.program, l)).filter(|&i| self.program.has(i)).collect();
        library_items.sort_unstable();
        library_items.dedup();
        for r in library_items {
            self.add_views(r, members_of(in_use, r, r));
        }
        // The same for JSON and XML (`markup.rs`). COUNT and JSON PARSE can store more than a PICTURE has.
        let mut markup_items: Vec<(ItemId, bool)> = self.programs_below().into_iter().flat_map(|(_, l)| crate::markup::records(self.program, l)).filter(|r| self.program.has(r.0)).collect();
        markup_items.sort_unstable_by_key(|(i, is_set)| (*i, !is_set));
        markup_items.dedup_by_key(|r| r.0);
        for (r, is_set) in markup_items {
            let members = members_of(in_use, r, r);
            if is_set { self.add_views(r, members) } else { self.add_own_views(r, members) }
        }
        // A parameter BY REFERENCE of a parameterized section is the storage of its argument
        // (`sections.rs`).
        for r in self.shared_by_sections() {
            self.add_views(r, members_of(in_use, r, r));
        }
        // FASTINIT copies the bytes of FILLER items in the first element of a table to the others.
        let mut fast: Vec<ItemId> = Vec::new();
        for (o, _) in self.ir.blocks.iter().flat_map(|b| &b.operations) {
            let Some((from, _)) = fast_copy(o) else { continue };
            let size = |r: &ItemId| p.items[*r].layout.map_or(0, |l| (l.size * l.occurrences) as usize);
            let found = bases.iter().find(|(r, b)| b.is_some_and(|b| b <= from.address && from.address < b + size(r)));
            fast.extend(found.map(|(r, _)| *r));
        }
        fast.sort_unstable();
        fast.dedup();
        for r in fast {
            self.add_own_views(r, members_of(in_use, r, r));
        }
        // [MF] What INVOKE passes, and the item after its RETURNING, which a method of the class
        // library reads, or puts characters into (`objects.rs`): also of the programs in it, as
        // methods, which use the data of the object or class object which has it, and get its
        // areas.
        let mut invoked: Vec<ItemId> = Vec::new();
        for b in self.lowered_below().flat_map(|l| &l.blocks) {
            let End::Invoke(i) = &b.end else { continue };
            let returning = match &i.returning {
                cobaltite_ir::Returning::Item(to) => Some(to),
                _ => None,
            };
            let places = i.cobol.iter().flatten().map(|a| &a.place).chain(returning);
            invoked.extend(places.filter(|p| !matches!(&*p.kind, cobaltite_runtime::Kind::Object)).filter_map(|p| p.item).filter(|&i| p.has(i)));
        }
        invoked.sort_unstable();
        invoked.dedup();
        for item in invoked {
            let first = first_of(p, item);
            self.add_views(first, members_of(in_use, first, item));
        }
        // The parameters of the first program are filled from the description of the input
        // (`CobolSql.parameters`), which can leave part of them not known. The last one is that of RETURNING.
        if self.id == 0 {
            for n in 0..=self.ir.parameters.len() {
                let Some(item) = crate::sharing::parameter_of(p, self.ir, n) else { continue };
                self.add_views(item, members_of(in_use, item, item));
            }
        }
        // All which is in a view is one as well.
        let chain = |i: ItemId| self.fields.chain(p, i);
        let has_outer = |i: ItemId| chain(i).iter().any(|&o| o != i && self.fields.areas.is_member(o));
        let inner: Vec<ItemId> = self.fields.areas.by_member.keys().copied().filter(|&i| has_outer(i)).collect();
        for i in inner {
            let a = self.fields.areas.by_member.remove(&i).expect("a member");
            self.fields.areas.all[a].members.clear();
        }
        self.fields.areas.set = self.lowered_below().flat_map(set_places).filter_map(|p| p.item).collect();
        // INITIALIZE REPLACING of a group which is no area sets those of its items which are one by one (`initialize_replacing`).
        for (o, at) in self.lowered_below().flat_map(|l| &l.blocks).flat_map(|b| &b.operations) {
            let Operation::Fill { to: Place { item: Some(group), part: None, cut: None, .. }, pieces } = o else { continue };
            let mut items = Vec::new();
            if !replacing.contains(&crate::key(at)) || !p.has(*group) || !p.items[*group].is_group() || self.is_viewed(*group) || !self.elementary_in(*group, &mut items) {
                continue;
            }
            let start = |i: ItemId| p.items[i].layout.map_or(0, |l| l.offset as usize);
            let is_set = |i: ItemId| pieces.iter().any(|(at, bytes)| (*at..at + bytes.len()).contains(&(start(i) - start(*group))));
            self.fields.areas.set.extend(items.into_iter().map(|(i, _)| i).filter(|&i| is_set(i)));
        }
        self.find_leaving();
    }

    /// [MF] The records which are bytes and have a table of tables, whose subscripts are looked at together (BOUND, HRCDRHCDIR1H). A record
    /// which is no area has its tables as arrays, and Java stops at a subscript outside its own range there, not yet otherwise.
    fn find_leaving(&mut self) {
        let p = self.program;
        let (mut reaching, mut numbers, mut filled) = (HashSet::new(), HashSet::new(), HashSet::new());
        for (id, l) in self.programs_below() {
            for q in crate::data::places(l).into_iter().filter(|q| leaves_range(q) && q.subscripts.len() > 1 && self.world.owner(id, q.area) == self.id) {
                let Some(item) = q.item else { continue };
                let chain = self.fields.chain(p, item);
                if !p.has(chain[0]) || !p.items[chain[0]].is_group() || !self.fields.areas.is_member(chain[0]) {
                    continue;
                }
                reaching.insert(chain[0]);
                // Where the table has nothing but this item, each place in it is one of its occurrences. Otherwise it can be a part of
                // another one, whose characters need not be a number.
                let Some(table) = chain.iter().position(|&i| p.items[i].occurs.is_some()) else { continue };
                if chain[table..chain.len() - 1].iter().any(|&g| p.items[g].children.len() != 1) {
                    self.with_characters(chain[table], &mut numbers);
                    filled.insert(chain[0]);
                }
            }
        }
        self.fields.areas.reaching.extend(reaching);
        self.fields.areas.tested.extend(numbers);
        self.fields.areas.filled.extend(filled);
    }

    /// [MF] Records with a table whose subscripts can lead to what is behind it (NOBOUND and NOBOUNDOPT, HRCDRHCDIR1I): a number there
    /// can then have any characters. Not a record which is a table with one subscript and has nothing behind it.
    fn find_reaching(&mut self, in_use: &HashMap<ItemId, Vec<ItemId>>) {
        let p = self.program;
        let mut found: std::collections::BTreeMap<ItemId, usize> = std::collections::BTreeMap::new();
        for (id, l) in self.programs_below() {
            for q in crate::data::places(l).into_iter().filter(|q| reaches_record(q) && self.world.owner(id, q.area) == self.id) {
                let (Some(item), Some(within)) = (q.item, q.subscripts.iter().find_map(|s| s.within)) else { continue };
                let record = self.fields.chain(p, item)[0];
                if !p.has(record) || self.fields.passing.contains(&record) {
                    continue;
                }
                let offset = p.items[item].layout.map_or(0, |l| l.offset as usize);
                // Of a parameter, or a record at an address, only the run knows where it ends.
                let is_open = within.to >= i64::MAX as usize;
                let end = if is_open { 0 } else { within.to - (q.address - offset) };
                let own = p.items[record].layout.map_or(0, |l| (l.size * l.occurrences) as usize);
                if !is_open && p.items[record].occurs.is_some() && q.subscripts.len() == 1 && end <= own {
                    continue;
                }
                let known = found.entry(record).or_default();
                *known = end.max(*known);
            }
        }
        for (record, end) in found {
            let first = first_of(p, record);
            self.add_views(first, members_of(in_use, first, record));
            // A description which is not used can be longer.
            if p.items[record].file.is_none() {
                if let Some(&a) = self.fields.areas.by_member.get(&record) {
                    let area = &mut self.fields.areas.all[a];
                    area.size = area.size.max(end);
                }
            }
            let mut numbers = HashSet::new();
            self.with_characters(record, &mut numbers);
            self.fields.areas.tested.extend(numbers);
            self.fields.areas.reaching.insert(record);
        }
    }

    fn add_views(&mut self, first: ItemId, members: Vec<ItemId>) {
        self.fields.areas.filled.extend(&members);
        self.add_own_views(first, members);
    }

    /// The same for storage in which there are only numbers as its items store them.
    fn add_own_views(&mut self, first: ItemId, members: Vec<ItemId>) {
        let all = |i: &ItemId| self.program.items[*i].layout.map_or(0, |l| (l.size * l.occurrences) as usize);
        let size = members.iter().chain([&first]).map(all).max().unwrap_or(0);
        self.add_area(first, members, size);
    }

    fn add_area(&mut self, first: ItemId, members: Vec<ItemId>, size: usize) {
        if members.iter().any(|&m| self.fields.areas.is_member(m)) {
            return;
        }
        let areas = &mut self.fields.areas;
        areas.by_member.extend(members.iter().map(|&m| (m, areas.all.len())));
        areas.all.push(Area { first, members, name: String::new(), size });
    }

    /// Numbers with IS NUMERIC, and groups with numbers which get constants
    /// which are none.
    fn items_with_any_characters(&mut self) -> Vec<ItemId> {
        fn tested(c: &Condition, out: &mut HashSet<ItemId>) {
            match c {
                Condition::Not(c) => tested(c, out),
                Condition::And(a, b) | Condition::Or(a, b) => {
                    tested(a, out);
                    tested(b, out);
                }
                Condition::Class(p, Class::Numeric) if number_of(p).is_some() => out.extend(p.item),
                _ => {}
            }
        }
        let mut out = Vec::new();
        let mut numbers = HashSet::new();
        for b in self.lowered_below().flat_map(|l| &l.blocks) {
            for (o, _) in &b.operations {
                // INSPECT REPLACING and CONVERTING change the digits of a zoned number with a sign, whose
                // sign stays as it is, also on a zero (`Number::put_characters`).
                if let Operation::Replace { item, .. } | Operation::Convert { item, .. } = o {
                    if number_of(item).is_some_and(|n| n.signed && matches!(n.repr, Repr::Zoned(_))) && item.part.is_none() {
                        numbers.extend(item.item);
                    }
                }
                let as_characters: Vec<ItemId> = set_as_characters(self.program, o).into_iter().filter_map(|p| p.item).collect();
                // A MOVE from a group puts its characters into a number, as they are.
                numbers.extend(as_characters.iter().filter(|&&i| number_of_item(self.program, i).is_some()));
                out.extend(as_characters.into_iter().filter(|&i| self.program.items[i].is_group() && self.has_numbers(i)));
            }
            // [MF] A part of a number after RETURNING gets characters, which need not be digits.
            let returning = match &b.end {
                End::Call { returning, .. } => returning.as_ref(),
                End::Invoke(i) => Some(&i.returning),
                _ => None,
            };
            if let Some(Returning::Item(Place { item: Some(i), part: Some(_), .. })) = returning {
                numbers.extend(number_of_item(self.program, *i).map(|_| *i));
            }
            if let End::Branch { condition, .. } = &b.end {
                tested(condition, &mut numbers);
            }
        }
        for &group in &out {
            self.zoned_below(group, &mut numbers);
        }
        out.extend(&numbers);
        self.fields.areas.tested.extend(numbers);
        out.retain(|&i| self.program.has(i));
        out
    }

    /// The bytes of an item with all occurrences of the tables around it, where `base` is the address of its record.
    fn all_occurrences(&self, item: ItemId, base: usize) -> std::ops::Range<usize> {
        let items = &self.program.items;
        let outermost = self.fields.chain(self.program, item).into_iter().find(|&i| items[i].occurs.is_some()).unwrap_or(item);
        items[outermost].layout.map_or(0..0, |l| base + l.offset as usize..base + (l.offset + l.size * l.occurrences) as usize)
    }

    /// Whether it is a packed number, or a group which has one.
    fn has_packed(&self, item: ItemId) -> bool {
        match number_of_item(self.program, item) {
            Some(n) => matches!(n.repr, Repr::Packed | Repr::UnsignedPacked),
            None => self.program.items[item].children.iter().any(|&c| self.has_packed(c)),
        }
    }

    /// The zoned numbers in a group which can have any characters: DISPLAY and the
    /// like use those, as in the interpreter.
    fn zoned_below(&self, group: ItemId, out: &mut HashSet<ItemId>) {
        for &c in &self.program.items[group].children {
            match number_of_item(self.program, c) {
                Some(n) if matches!(n.repr, Repr::Zoned(_)) => {
                    out.insert(c);
                }
                Some(_) => {}
                None => self.zoned_below(c, out),
            }
        }
    }

    /// The zoned and packed numbers of an item: it, or those in it.
    fn with_characters(&self, item: ItemId, out: &mut HashSet<ItemId>) {
        match number_of_item(self.program, item) {
            Some(n) if matches!(n.repr, Repr::Zoned(_) | Repr::Packed | Repr::UnsignedPacked) => _ = out.insert(item),
            Some(_) => {}
            None => self.program.items[item].children.iter().for_each(|&c| self.with_characters(c, out)),
        }
    }

    // -- what is in the area -------------------------------------------------

    /// What INITIALIZE puts into an item, or one occurrence of it: at these
    /// offsets in it.
    fn cleared(&self, item: ItemId) -> Result<Vec<(usize, Vec<u8>)>> {
        let i = &self.program.items[item];
        let size = size_of(i);
        if i.usage.is_pointer() || i.usage == cobaltite_semantics::Usage::ObjectReference {
            // NULL, if INITIALIZE sets pointers.
            return Ok(if self.initializes_pointers() { vec![(0, vec![0; size])] } else { Vec::new() });
        }
        if !i.is_group() {
            let mut bytes = vec![b' '; size];
            if let Some(n) = self.format(item) {
                n.clear(&mut bytes);
            } else if let Some(edited) = self.edited_initial(item) {
                bytes = edited;
            } else if self.initialized(item).is_none() {
                return error(&i.node, "not supported in Java: INITIALIZE of a group with this item");
            }
            return Ok(vec![(0, bytes)]);
        }
        let mut out: Vec<(usize, Vec<u8>)> = Vec::new();
        for &c in &i.children {
            let child = &self.program.items[c];
            if child.redefines.is_some() || child.keeps_constant || (child.name.is_none() && !child.is_group()) {
                continue;
            }
            let (Some(l), Some(own)) = (child.layout, i.layout) else { continue };
            self.clear_all(c, (l.offset - own.offset) as usize, &mut out)?;
        }
        Ok(out)
    }

    /// All occurrences of an item which starts here.
    fn clear_all(&self, item: ItemId, start: usize, out: &mut Vec<(usize, Vec<u8>)>) -> Result<()> {
        let Some(l) = self.program.items[item].layout else { return Ok(()) };
        let pieces = self.cleared(item)?;
        for n in 0..l.occurrences {
            for (offset, bytes) in &pieces {
                let here = start + (n * l.size) as usize + offset;
                match out.last_mut() {
                    Some((at, last)) if *at + last.len() == here => last.extend(bytes),
                    _ => out.push((here, bytes.clone())),
                }
            }
        }
        Ok(())
    }

    /// The statements for INITIALIZE. `area` is in front of the method.
    pub fn clearing(&self, item: ItemId, area: &str) -> Result<Vec<String>> {
        let put = |(at, bytes): &(usize, Vec<u8>)| {
            format!("{area}put({}, {}, {});", at + 1, bytes.len(), characters(bytes))
        };
        let mut out = Vec::new();
        if area.is_empty() {
            out = self.cleared(item)?;
        } else {
            self.clear_all(item, 0, &mut out)?;
        }
        Ok(out.iter().map(put).collect())
    }

    /// The same for a group of whose last table only `count` occurrences are
    /// used.
    fn clearing_up_to_count(&self, group: ItemId) -> Result<Vec<String>> {
        let table = self.table_in(group).expect("is why it is needed");
        let (Some(own), Some(l)) = (self.program.items[group].layout, self.program.items[table].layout) else { return Ok(Vec::new()) };
        let start = (l.offset - own.offset) as usize;
        let put = |at: String, bytes: &[u8]| format!("put({at}, {}, {});", bytes.len(), characters(bytes));
        let mut out = Vec::new();
        for (at, bytes) in self.cleared(group)?.iter().filter(|(at, _)| *at < start) {
            out.push(put((at + 1).to_string(), &bytes[..bytes.len().min(start - at)]));
        }
        let least = self.program.items[table].occurs.and_then(|o| o.min).unwrap_or(0);
        let place = crate::encoded::quoted_text(&format!("the number of occurrences in {} is ", self.program.items[group].name.as_deref().unwrap_or("FILLER")));
        out.push(format!("if (count < 0 || count > {}) {{", l.occurrences));
        out.push(format!("    throw new IndexOutOfBoundsException({place} + count + \", and has to be from {least} to {}\");", l.occurrences));
        out.push("}".into());
        out.push("for (int i = 0; i < count; i++) {".into());
        let one = self.cleared(table)?;
        out.extend(one.iter().map(|(at, bytes)| format!("    {}", put(format!("{} + {} * i", start + at + 1, l.size), bytes))));
        out.push("}".into());
        Ok(out)
    }

    /// The characters of an item, with all of its occurrences, as they are
    /// when the program starts, as the interpreter has them. Where they are not in the storage
    /// of the program they are those of zeros and spaces.
    fn starting(&self, item: ItemId, at: Option<usize>, bytes: &mut [u8]) -> Result<()> {
        let i = &self.program.items[item];
        let Some(own) = i.layout else { return Ok(()) };
        // Also the bytes which SYNCHRONIZED leaves free, which can be filled (`Lowerer::slack_after`).
        if let Some(there) = at.and_then(|a| self.ir.memory.get(a..a + bytes.len())) {
            bytes.copy_from_slice(there);
            return Ok(());
        }
        let size = own.size.max(1) as usize;
        for (n, bytes) in bytes.chunks_exact_mut(size).take(own.occurrences as usize).enumerate() {
            let at = at.map(|a| a + n * size);
            for &c in &i.children {
                let child = &self.program.items[c];
                let Some(l) = child.layout.filter(|_| child.redefines.is_none()) else { continue };
                let start = (l.offset - own.offset) as usize;
                let end = start + (l.size * l.occurrences) as usize;
                self.starting(c, at.map(|a| a + start), &mut bytes[start..end])?;
            }
            if i.is_group() {
                continue;
            }
            let there = at.map(|a| &self.ir.memory[a..a + bytes.len()]);
            let number = self.format(item);
            match there {
                Some(there) => bytes.copy_from_slice(there),
                None => {
                    if let Some(n) = number {
                        n.clear(bytes);
                    }
                }
            }
        }
        Ok(())
    }

    /// The EXTERNAL record which an area is, if it is one: of the data, or of
    /// an EXTERNAL file.
    fn external_of(&self, first: ItemId) -> Option<&cobaltite_ir::External> {
        let ir = self.ir;
        if let Some(&n) = self.fields.externals.get(&first) {
            return Some(&ir.externals[n]);
        }
        let (_, file) = self.program.files.iter().zip(&ir.files).find(|(f, _)| f.records.contains(&first))?;
        let name = cobaltite_ir::externals::external_name(file)?;
        ir.externals.iter().find(|e| e.of_file && e.name == name)
    }

    /// The field for an area.
    fn declare_area(&mut self, id: usize, indent: &str, access: &str) -> Result<String> {
        let area = &self.fields.areas.all[id];
        let (first, size, name, area_members) = (area.first, area.size, area.name.clone(), area.members.clone());
        if let Some(e) = self.external_of(first) {
            let key = cobaltite_ir::externals::key(self.world.all.iter().map(|a| a.1), self.ir, e);
            let (shorter, program) = (self.ir.rules.externals_can_be_shorter, crate::encoded::quoted_text(&self.ir.name));
            let (record, key) = (crate::encoded::quoted_text(&e.name), quoted(key.as_bytes()));
            let nulls: String = e.nulls.iter().map(|(at, size)| format!(", {}, {size}", at + 1)).collect();
            return Ok(format!("{indent}{access}final Cobol.Area {name} = Cobol.external({record}, {key}, {}, {}, {program}, {shorter}{nulls});", e.size, e.first));
        }
        let record = self.fields.chain(self.program, area.members[0])[0];
        // [MF] A class of its own, which tells the name of the record where it has no address.
        if let Some((class, _)) = self.fields.areas.checked(record) {
            return Ok(format!("{indent}{access}final {class} {name} = new {class}({size});"));
        }
        // One with OCCURS UNBOUNDED is only the storage of an argument, or that of a pointer.
        if self.based_records().contains(&record) || self.program.is_unbounded_group(record) {
            return Ok(format!("{indent}{access}final Cobol.Area {name} = Cobol.Area.unset({size});"));
        }
        let places = self.places_of(first, self.fields.base_of(record));
        let end = self.program.items[first].layout.map_or(0, |l| (l.size * l.occurrences) as usize);
        // Where data without a VALUE has one byte (`run.data-without-value`), what is behind the first description of a record of
        // data has that byte: HRCDRHCDIR2L fills "each undefined byte" with the character given (spaces, or the byte of
        // DEFAULTBYTE; 64 is named for the space of EBCDIC). That is so for Micro Focus, RM/COBOL and GnuCOBOL with GC+MF,
        // GC+ACU or GC+RM; for IBM it is X"00", as the storage has. The storage of `run` and compiled programs has X"00" there,
        // not yet corrected (SHS-150), so Java follows the page. Not in the record area of a file, which has the byte in all of
        // it, nor where a subscript can reach (`find_reaching`). The bytes which a VALUE puts there stay (GC+MF, GC+RM).
        let record_of_data = self.program.items[first].parent.is_none() && self.program.items[first].file.is_none();
        let is_reached = area_members.iter().any(|m| self.fields.areas.reaching.contains(m));
        let default_byte = self.ir.rules.first_value.byte(|b| b);
        let keeps_default = record_of_data && !is_reached && default_byte.is_some();
        let valued: Vec<std::ops::Range<usize>> = if keeps_default {
            let first_root = first_of(self.program, record);
            (0..self.program.items.len())
                .filter(|&i| self.program.items[i].value.is_some() && first_of(self.program, self.fields.chain(self.program, i)[0]) == first_root)
                .map(|i| self.all_occurrences(i, 0))
                .collect()
        } else {
            Vec::new()
        };
        let mut all = Vec::new();
        for (start, _) in &places {
            let mut bytes = vec![b' '; size];
            self.starting(first, *start, &mut bytes[..end])?;
            // Behind the first description, which another one or the record area of a file can be longer than: the storage of the
            // interpreter too, with the end of the VALUE of a group, or what WRITE of a shorter record gives to the file.
            if let (Some(a), true) = (start, end < size) {
                // Not expected: the lowering reserves the storage as long as the longest description, and that of a record
                // area as long as the clause (cobaltite-ir lower.rs, `storage`, `longest_by_clause`, capped at MAX_MEMORY).
                // An invariant, so no test reaches the error; it keeps a broken invariant from giving spaces.
                let Some(there) = self.ir.memory.get(a + end..a + size) else {
                    let text = format!("the storage of {} ends before its area, which is {size} long", self.program.items[first].name.as_deref().unwrap_or("the record"));
                    return error(&self.program.items[first].node, text);
                };
                bytes[end..].copy_from_slice(there);
                if let Some(byte) = default_byte.filter(|_| keeps_default) {
                    for (at, b) in bytes.iter_mut().enumerate().skip(end) {
                        if !valued.iter().any(|r| r.contains(&at)) {
                            *b = byte;
                        }
                    }
                }
            }
            all.push(characters(&bytes));
        }
        let mut more = String::new();
        if all.iter().any(|b| *b != all[0]) {
            let lines = places.iter().zip(&all).map(|((_, path), text)| format!("{path}{name}.set({text});"));
            self.fields.starts.extend(lines);
        } else if all[0] != "\"\"" {
            more = format!(", {}", all[0]);
        }
        Ok(format!("{indent}{access}final Cobol.Area {name} = new Cobol.Area({size}{more});"))
    }

    // -- views ---------------------------------------------------------------

    /// Declares a member of an area, after the area if it is the first one.
    pub fn declare_member(&mut self, item: ItemId, indent: &str, access: &str, out: &mut Vec<String>, classes: &mut Vec<String>) {
        let id = self.fields.areas.by_member[&item];
        let area = self.fields.areas.area(id);
        let name = area.name.clone();
        if area.members[0] == item {
            match self.declare_area(id, indent, access) {
                Ok(line) => out.push(line),
                Err(e) => return self.fail(e),
            }
            if let Some((class, record)) = self.fields.areas.checked.get(&id) {
                classes.extend(checked_class(class, record));
            }
        }
        let i = &self.program.items[item];
        if i.is_group() && i.occurs.is_none() {
            let size = size_of(i);
            let all = if size == self.fields.areas.area(id).size { name } else { format!("{name}.part(1, {size})") };
            self.declare_view(item, &all, indent, access, out, classes);
        } else {
            let start = i.layout.map_or(0, |l| l.offset);
            let mut methods = Vec::new();
            self.accessors(item, start, &format!("{name}."), indent, access, &mut methods, classes);
            self.fields.areas.methods.extend(methods);
        }
    }

    /// The field for a group which is a view on this area.
    fn declare_view(&mut self, item: ItemId, area: &str, indent: &str, access: &str, out: &mut Vec<String>, classes: &mut Vec<String>) {
        let (name, class) = (self.fields.names[&item].clone(), self.fields.classes[&item].clone());
        comments::javadoc(&self.comments_of(item), indent, out);
        out.push(format!("{indent}{access}final {class} {name} = new {class}({area});"));
        self.view(item, classes);
    }

    fn comments_of(&mut self, item: ItemId) -> Vec<String> {
        let i = &self.program.items[item];
        let mut about = self.comments.before(&i.node);
        about.extend(self.comments.beside(i.name_node.as_ref().unwrap_or(&i.node)));
        about
    }

    /// The `Cobol.Area` which has an item, and nothing else.
    pub fn area_of(&mut self, item: ItemId, p: &Place) -> Result<String> {
        crate::lines::subscripts(self.method.lines.current, p, &self.ir.files);
        let items = &self.program.items;
        let i = &items[item];
        let (Some(own), None) = (i.layout, i.renames) else { return self.no(format!("CALL with {}", p.name)) };
        if let Some(mut indexes) = self.reached_indexes(p)? {
            let code = match i.parent.filter(|_| !i.is_group()) {
                None if i.is_group() => self.path_with(item, indexes),
                // A record which is an elementary item in a table.
                None => {
                    let Some(area) = self.fields.areas.with(item).map(|a| a.name.clone()) else { return self.no(format!("CALL with {}", p.name)) };
                    format!("{area}.reached(1 + {} * {}, {})", own.size, indexes.pop().expect("the one of the record"), own.size)
                }
                Some(group) => {
                    let last = if i.occurs.is_some() { indexes.pop() } else { None };
                    let position = own.offset - items[group].layout.map_or(0, |l| l.offset) + 1;
                    let around = self.path_with(group, indexes);
                    match last {
                        Some(index) => format!("{around}.reached({position} + {} * {index}, {})", own.size, own.size),
                        None => format!("{around}.part({position}, {})", own.size),
                    }
                }
            };
            return self.part_of_area(item, p, code, own.size as usize);
        }
        let code = if i.is_group() {
            // The length by an OCCURS DEPENDING ON is that of the part, see `part_of_area`.
            let is_beyond = p.part.as_ref().is_some_and(|part| part.can_leave_item);
            self.path(&Place { part: None, cut: p.cut.clone().filter(|_| !is_beyond), ..p.clone() })?
        } else {
            let is_member = self.fields.areas.is_member(item);
            // What it is in, without the subscript of its own.
            let around = i.parent.map(|g| {
                let count = self.fields.chain(self.program, g).iter().filter(|&&g| items[g].occurs.is_some()).count();
                Place { item: Some(g), part: None, subscripts: p.subscripts.iter().take(count).cloned().collect(), ..p.clone() }
            });
            let (area, start, size) = if is_member {
                let area = self.fields.areas.with(item).expect("a member");
                (area.name.clone(), own.offset, area.size)
            } else {
                let layout = i.parent.and_then(|g| items[g].layout).expect("it is in a group of the area");
                (String::new(), layout.offset, 0)
            };
            let mut code = around.map(|g| self.path(&g)).transpose()?.unwrap_or_default();
            if !code.is_empty() && !area.is_empty() {
                code.push('.');
            }
            code += &area;
            let position = own.offset - start + 1;
            let last = if i.occurs.is_some() { p.subscripts.last() } else { None };
            match last {
                Some(s) => {
                    // The area only knows where what the item is in ends, and something else can be behind the table there. [MF] In a
                    // table of tables, and with NOBOUND and NOBOUNDOPT, that may be reached (HRCDRHCDIR1H, HRCDRHCDIR1I): what it is in
                    // is a part of the outermost table, or of the record.
                    let reaches = s.within.is_some_and(|w| p.subscripts.len() > 1 || w.reach == cobaltite_runtime::statements::Reach::Record);
                    let index = match (literal(&s.value), reaches) {
                        (Some(_), _) => self.index(&s.value)?,
                        (None, true) => self.reaching_occurrence(&s.value, s.max, own.size as usize, &p.name)?,
                        (None, false) => self.checked_occurrence(&s.value, s.max, &p.name)?,
                    };
                    format!("{code}.part({position} + {} * {index}, {})", own.size, own.size)
                }
                None if is_member && size == own.size as usize => code,
                None => format!("{code}.part({position}, {})", own.size),
            }
        };
        self.part_of_area(item, p, code, own.size as usize)
    }

    /// The part of a place in the area `code` of its item, if it has one.
    fn part_of_area(&mut self, item: ItemId, p: &Place, code: String, size: usize) -> Result<String> {
        let Some(part) = &p.part else { return Ok(code) };
        if let Some(length) = part.length.as_ref().filter(|_| part.can_leave_item) {
            let record = self.record_of(item);
            let all = self.area_of(record, &Place { item: Some(record), part: None, subscripts: Vec::new(), cut: None, slides: None, ..p.clone() })?;
            let (start, length) = (self.position(&part.start)?, self.position(length)?);
            let is_at_address = matches!(p.area, cobaltite_ir::Area::Based(_) | cobaltite_ir::Area::OuterBased(..));
            let name = crate::encoded::quoted_text(&p.name);
            // A group with an OCCURS DEPENDING ON has the occurrences which there are, whose number is looked at first.
            let code = match &p.cut {
                Some(cut) => format!("Cobol.inUse({code}, {})", self.length_after(0, p, cut)?),
                None => code,
            };
            return Ok(format!("Cobol.behind({code}, {all}, {start}, {length}, {}, {name}, {is_at_address})", part.width));
        }
        let (start, length, _) = self.part(part, size)?;
        Ok(format!("{code}.part({start}, {length})"))
    }

    /// The methods for an item in an area. `start` is the offset of the area,
    /// and `area` comes before its methods.
    #[allow(clippy::too_many_arguments)]
    fn accessors(
        &mut self,
        item: ItemId,
        start: u64,
        area: &str,
        indent: &str,
        access: &str,
        out: &mut Vec<String>,
        classes: &mut Vec<String>,
    ) {
        let i = &self.program.items[item];
        let Some(l) = i.layout else { return };
        let name = self.fields.names[&item].clone();
        let (position, size) = (l.offset - start + 1, l.size);
        let count = self.program.most_occurrences(item);
        // Whether a subscript is good was looked at together with the others (`reached_indexes`).
        let is_reaching = count.is_some() && self.fields.areas.reaching.contains(&self.fields.chain(self.program, item)[0]);
        let reached = format!("{area}reached({position} + {size} * i, {size}).");
        let area = if is_reaching { &reached } else { area };
        let at = match count {
            Some(_) if is_reaching => "1".to_string(),
            Some(n) => format!("{position} + {size} * Objects.checkIndex(i, {n})"),
            None => position.to_string(),
        };
        let (index, more) = if count.is_some() { ("int i", "int i, ") } else { ("", "") };
        let mut about = self.comments_of(item);
        about.extend(self.fields.areas.unset.get(&item).map(|u| u.text().to_string()));
        about.extend(number_of_item(self.program, item).and_then(|n| crate::numbers::scale_note(&n)));
        let mut method = |about: &[String], head: String, body: String| {
            out.push(String::new());
            comments::javadoc(about, indent, out);
            out.push(format!("{indent}{access}{head} {{"));
            out.push(format!("{indent}    {body};"));
            out.push(format!("{indent}}}"));
        };
        if i.is_group() {
            let class = self.fields.classes[&item].clone();
            method(&about, format!("{class} {name}({index})"), format!("return new {class}({area}part({at}, {size}))"));
            return self.view(item, classes);
        }
        let number = self.format(item).and_then(|n| Some((n, n.java(size as usize)?)));
        // Several items with RENAMES are like a group.
        let is_text = match i.renames {
            Some((a, b)) => a != b || self.program.items[a].is_group() || is_text(&self.program.items[a]),
            None => is_text(i),
        };
        // National characters keep their bytes, the spaces of two bytes at the end too: the getter does not strip
        // the way `get` strips the character X'20', which is half of one of them.
        let get = if crate::data::is_national(i) { format!("{area}part({at}, {size}).text()") } else { format!("{area}get({at}, {size})") };
        let little = self.ir.rules.has_little_pointers();
        let quoted_name = crate::encoded::quoted_text(i.name.as_deref().unwrap_or_default());
        let (java, value, code) = match number {
            _ if i.usage.is_pointer() => (
                "long",
                format!("Cobol.pointerOf({area}part({at}, {size}).text(), {little})"),
                format!("Cobol.pointerBytes(value, {size}, {little}, {quoted_name})"),
            ),
            // The number of the object, the high byte first, as `put_object` of the interpreter; 0 for NULL.
            _ if i.usage == cobaltite_semantics::Usage::ObjectReference => (
                "long",
                format!("Cobol.pointerOf({area}part({at}, {size}).text(), false)"),
                format!("Cobol.pointerBytes(value, {size}, false, {quoted_name})"),
            ),
            Some((n, java)) => match (n.decoded(size as usize, &get, i.name.as_deref().unwrap_or("FILLER")), n.encoded(size as usize, "value")) {
                (Some(value), Some(code)) => (java, value, code),
                _ => return self.leave_out(item, &name),
            },
            None if is_text => ("String", get, "value".to_string()),
            None => return self.leave_out(item, &name),
        };
        let setter = setter(&name);
        method(&about, format!("{java} {name}({index})"), format!("return {value}"));
        if self.fields.areas.set.contains(&item) || (self.is_given(item) && i.parent.is_none()) {
            method(&[], format!("void {setter}({more}{java} value)"), format!("{area}put({at}, {size}, {code})"));
        }
        let is_reference = i.usage == cobaltite_semantics::Usage::ObjectReference;
        if is_reference || self.fields.areas.tested.contains(&item) {
            let about = [if is_reference { "Its bytes." } else { "Its characters, also if they are not a number." }.to_string()];
            method(&about, format!("String {name}Text({index})"), format!("return {area}part({at}, {size}).text()"));
            if !is_reference && self.fields.areas.set.contains(&item) {
                let about = ["Puts characters there, also if they are not a number.".to_string()];
                let text_setter = crate::areas::setter(&format!("{name}Text"));
                method(&about, format!("void {text_setter}({more}String value)"), format!("{area}put({at}, {size}, value)"));
            }
        }
    }

    /// The class for a group in an area.
    fn view(&mut self, group: ItemId, classes: &mut Vec<String>) {
        let inner = "        ";
        let class = self.fields.classes[&group].clone();
        let start = self.program.items[group].layout.map_or(0, |l| l.offset);
        let (mut fields, mut methods, mut below) = (Vec::new(), Vec::new(), Vec::new());
        for c in self.items_in(group) {
            let i = &self.program.items[c];
            if self.fields.hidden.contains(&c) || (i.name.is_none() && !i.is_group()) {
                continue;
            }
            if i.is_group() && i.occurs.is_none() {
                let l = i.layout.map_or((0, 0), |l| (l.offset - start + 1, l.size));
                self.declare_view(c, &format!("part({}, {})", l.0, l.1), inner, "", &mut fields, &mut below);
            } else {
                self.accessors(c, start, "", inner, "", &mut methods, &mut below);
            }
        }
        for c in self.items_in(group) {
            self.condition_methods(c, inner, "", &mut methods);
        }
        for counted in [false, true] {
            let needed = if counted { &self.fields.areas.counted } else { &self.fields.areas.initialized };
            if !needed.contains(&group) {
                continue;
            }
            methods.push(String::new());
            methods.extend(crate::data::initialize_head(counted).into_iter().map(|l| format!("{inner}{l}")));
            let lines = if counted { self.clearing_up_to_count(group) } else { self.clearing(group, "") };
            match lines {
                Ok(lines) => methods.extend(lines.into_iter().map(|l| format!("{inner}    {l}"))),
                Err(e) => self.fail(e),
            }
            methods.push(format!("{inner}}}"));
        }
        let access = if self.is_given(group) { "" } else { "private " };
        let base = self.fields.areas.checked(self.record_of(group)).map_or("Cobol.Area", |c| c.0.as_str()).to_string();
        classes.extend([String::new(), format!("    {access}static class {class} extends {base} {{")]);
        classes.extend(fields);
        classes.push(String::new());
        classes.push(format!("{inner}{class}(Cobol.Area area) {{"));
        classes.push(format!("{inner}    super(area);"));
        classes.push(format!("{inner}}}"));
        classes.extend(methods);
        classes.push("    }".into());
        classes.extend(below);
    }
}

/// A text for these characters, without the spaces at the end. What is in it
/// several times, as in a table, is written once.
pub(crate) fn characters(bytes: &[u8]) -> String {
    let bytes = &bytes[..bytes.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1)];
    let (mut parts, mut start, mut at) = (Vec::new(), 0, 0);
    while at < bytes.len() {
        let rest = &bytes[at..];
        let covered = |n: usize| (n + rest[n..].iter().zip(rest).take_while(|(a, b)| a == b).count()) / n * n;
        let longest = (1..=(rest.len() / 3).min(500)).map(|n| (covered(n), n)).filter(|&(all, n)| all >= 3 * n && all >= 24);
        let Some((all, n)) = longest.max_by_key(|&(all, n)| (all, std::cmp::Reverse(n))) else {
            at += 1;
            continue;
        };
        if start < at {
            parts.push(quoted(&bytes[start..at]));
        }
        parts.push(format!("{}.repeat({})", quoted(&rest[..n]), all / n));
        at += all;
        start = at;
    }
    if start < at || parts.is_empty() {
        parts.push(quoted(&bytes[start..at]));
    }
    crate::encoded::concatenated(&parts)
}

/// The name of the method which sets what another one gets.
pub(crate) fn setter(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or(String::new(), |c| format!("set{}{}", c.to_uppercase(), chars.as_str()))
}

/// `target = value`, where the target can be in an area: what gets it is
/// turned into what sets it.
pub(crate) fn assigned(target: &str, value: &str) -> String {
    // JSON-STATUS, which a CALL can give back: what is put into it is told.
    if let Some(field) = target.strip_prefix("CobolMarkup.told(").and_then(|t| t.strip_suffix(')')) {
        return format!("{field} = {value}");
    }
    let Some((owner, name, arguments)) = method_in(target) else { return format!("{target} = {value}") };
    let comma = if arguments.is_empty() { "" } else { ", " };
    format!("{owner}{}({arguments}{comma}{value})", setter(name))
}

/// The start of the call which puts characters into a number in an area, from what
/// gets its value: the characters, and `)`, come after it.
pub(crate) fn characters_setter(target: &str) -> Option<String> {
    let (owner, name, arguments) = method_in(target)?;
    let comma = if arguments.is_empty() { "" } else { ", " };
    Some(format!("{owner}{}({arguments}{comma}", setter(&format!("{name}Text"))))
}

/// The characters of a number in an area, from what gets its value.
pub(crate) fn text_of_number(target: &str) -> Option<String> {
    let (owner, name, arguments) = method_in(target)?;
    Some(format!("{owner}{name}Text({arguments})"))
}

/// What is before the name of the method called last, the name, and its
/// arguments; nothing if it is not a method.
fn method_in(code: &str) -> Option<(&str, &str, &str)> {
    let inside = code.strip_suffix(')')?;
    let mut depth = 0;
    let open = inside.char_indices().rev().find(|&(_, c)| {
        match c {
            ')' => depth += 1,
            '(' if depth == 0 => return true,
            '(' => depth -= 1,
            _ => {}
        }
        false
    })?;
    let start = inside[..open.0].rfind('.').map_or(0, |i| i + 1);
    Some((&inside[..start], &inside[start..open.0], &inside[open.0 + 1..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assignments() {
        assert_eq!(assigned("a.b[i]", "1"), "a.b[i] = 1");
        assert_eq!(assigned("a.b()", "1"), "a.setB(1)");
        assert_eq!(assigned("total(c.d(i) - 1)", "x"), "setTotal(c.d(i) - 1, x)");
        assert_eq!(assigned("a.b(c.d()).e()", "x"), "a.b(c.d()).setE(x)");
        assert_eq!(text_of_number("a.b(1)").as_deref(), Some("a.bText(1)"));
    }

    #[test]
    fn repeated_characters() {
        assert_eq!(characters(b"  "), "\"\"");
        assert_eq!(characters(b"AB 000  "), "\"AB 000\"");
        assert_eq!(characters(&b"AB  01CD  ".repeat(4)), "\"AB  01CD  \".repeat(3) + \"AB  01CD\"");
        assert_eq!(characters(&[b"X".as_slice(), &[b'0'; 30], b"Y"].concat()), "\"X\" + \"0\".repeat(30) + \"Y\"");
    }
}

/// Whether an item is one of the records of a file.
fn is_record_of_file(p: &Program, item: ItemId) -> bool {
    p.files.iter().any(|f| f.records.contains(&item))
}

/// A MOVE which FASTINIT of Micro Focus adds to INITIALIZE: the bytes of a FILLER item of the
/// first element of a table to the same item of another element, as places in the group without
/// an item of their own.
pub(crate) fn fast_copy(o: &Operation) -> Option<(&Place, &Place)> {
    let Operation::Move { from: Operand::Item(from), to } = o else { return None };
    let [to] = &to[..] else { return None };
    let is_filler = |p: &Place| p.item.is_none() && p.name == "FILLER" && p.area == cobaltite_ir::Area::Own;
    (is_filler(from) && is_filler(to)).then_some((from, to))
}

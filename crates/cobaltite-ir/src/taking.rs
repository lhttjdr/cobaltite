//! Which parameter gets which argument of a CALL, by the names after USING of the header or of the ENTRY statement which is
//! called.
//!
//! [MF] A name can stand twice in USING, and an item can be a parameter beside the item which it redefines (HRLHLHDPF602
//! forbids neither); the records of one record area are one storage as well. No page tells which argument counts where a CALL gives such a parameter two storages: the points
//! UCA066 and UCA067, which are asked at the CALL. A CALL which gives both the same storage leaves nothing open.
//! [IBM] "the last value passed" counts (Enterprise COBOL 6.4 Language Reference, p. 261), and each name has its own
//! argument. The other dialects have neither, see `Lowerer::header`.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::unspecified::{registry, Decision, Notice};
use cobaltite_semantics::{Definition, ItemId, Section};

use crate::calls::passed_as;
use crate::lower::Lowerer;
use crate::syntax::{error, parts, position, unsupported, upper, Part, Result};
use crate::*;

/// The names after USING of a header or an ENTRY statement.
#[derive(Clone, Debug, Default)]
pub struct Takes {
    /// For each name, in their order: the number of its parameter, see [`Program::entry_parameters`]. That of a name
    /// which is there twice is there twice.
    pub numbers: Vec<usize>,
    /// For each name, if it is BY VALUE: what it is described as.
    pub by_value: Vec<Option<Place>>,
    /// For each name: the first item which has its storage, by REDEFINES or as a record of the same record area.
    pub storages: Vec<ItemId>,
    /// [MF] No page tells what a parameter with two storages has: the points UCA066 and UCA067.
    pub is_open: bool,
}

/// The arguments of a CALL by the numbers of the parameters.
#[derive(Clone, Debug)]
pub struct Taken {
    /// Those which no name of the header takes are after all parameters.
    pub arguments: Vec<Argument>,
    /// As [`Program::by_value`], but for the entry point which is called.
    pub by_value: Vec<Option<Place>>,
    /// The parameters which the entry point does not have, or for which the CALL has no argument: `arguments` has OMITTED there.
    pub left_out: Vec<usize>,
    pub asks: Vec<Ask>,
}

/// Two arguments of the CALL which one parameter, or two with the same storage, get: something is open if their storages differ.
#[derive(Clone, Debug)]
pub struct Ask {
    /// Indexes into the arguments of the CALL.
    pub first: usize,
    pub second: usize,
    /// The two storages are known to differ; otherwise it depends on where the arguments are when the CALL is executed.
    pub is_known: bool,
    /// What a CALL with two storages does: the text it ends with, or the warning of a level which accepts it.
    pub decision: std::result::Result<Notice, String>,
}

/// Whether the argument can be a formal parameter of `caller` which was omitted, whole or as its copy: then it is passed on as
/// omitted (HRLHLHPDF60L, general rule 1c), which only the run tells. As `whole_parameter` of the interpreter.
fn may_be_omitted(caller: &Program, a: &Argument) -> bool {
    if a.is_copy {
        return matches!(a.place.area, Area::Own) && caller.parameter_copies.iter().any(|(at, _)| *at == a.place.address);
    }
    matches!(a.passing, Passing::Reference) && matches!(a.place.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..))
}

/// Whether two arguments of a CALL in `caller` are the same storage; `None`: that depends on the run.
fn is_same_storage(caller: &Program, a: &Argument, b: &Argument) -> Option<bool> {
    let is_copy = |a: &Argument| a.is_copy || matches!(a.passing, Passing::Value(_));
    match (&a.passing, &b.passing) {
        (Passing::Omitted, Passing::Omitted) => return Some(true),
        (Passing::Omitted, _) => return (!may_be_omitted(caller, b)).then_some(false),
        (_, Passing::Omitted) => return (!may_be_omitted(caller, a)).then_some(false),
        // Two which are omitted are both nowhere.
        _ if (is_copy(a) || is_copy(b)) && !(may_be_omitted(caller, a) && may_be_omitted(caller, b)) => return Some(false),
        _ if is_copy(a) || is_copy(b) => return None,
        _ => {}
    }
    let is_plain = |p: &Place| p.subscripts.is_empty() && p.part.is_none() && p.slides.is_none();
    if !is_plain(&a.place) || !is_plain(&b.place) {
        return None;
    }
    let is_fixed = |area: Area| matches!(area, Area::Own | Area::External(_));
    match a.place.area == b.place.area {
        true if a.place.address == b.place.address => Some(true),
        _ if is_fixed(a.place.area) && is_fixed(b.place.area) => Some(false),
        _ => None,
    }
}

impl Program {
    /// The number of all parameters, those of ENTRY statements included, and that of the item of RETURNING.
    fn all_parameters(&self) -> usize {
        match self.entry_parameters.len() {
            0 => self.parameters.len(),
            n => self.parameters.len() + 1 + n,
        }
    }

    /// The item of parameter `n`, if the rules know the omitted-argument condition ([`Program::parameter_items`]).
    pub fn parameter_item(&self, n: usize) -> Option<ItemId> {
        self.parameter_items.get(n).copied().or_else(|| self.entry_parameters.get(n.checked_sub(self.parameters.len() + 1)?).map(|p| p.item))
    }

    /// What the names after USING of the header take, or of the entry point `entry`.
    pub fn takes_at(&self, entry: Option<usize>) -> &Takes {
        entry.map_or(&self.takes, |k| &self.entries[k].takes)
    }

    /// Whether a CALL of its header, or of its entry point `entry`, names the parameter `n`.
    pub fn is_taken_at(&self, entry: Option<usize>, n: usize) -> bool {
        self.takes_at(entry).numbers.contains(&n)
    }
}

/// The `arguments` of a CALL of `called`, or of its entry point `entry`, for its parameters; `None` where they are
/// those in their order already. The rules and the policy are those of `caller`, the program which calls. An argument which
/// another one replaces is compared with its parameter all the same. For the header of a program for CICS the arguments are
/// in the order of its parameters, DFHCOMMAREA first, whatever the order in the header is ([`Lowerer::cics_header`]).
pub fn taken(caller: &Program, called: &Program, entry: Option<usize>, arguments: &[Argument]) -> std::result::Result<Option<Taken>, String> {
    let (rule, policy) = (caller.rules.by_value, &caller.unspecified);
    let takes = called.takes_at(entry);
    let is_in_order = takes.numbers.iter().enumerate().all(|(i, &n)| i == n);
    let shares = takes.is_open && (0..takes.storages.len()).any(|i| takes.storages[..i].contains(&takes.storages[i]));
    if entry.is_none() && is_in_order && !shares && (called.entry_parameters.is_empty() || arguments.len() <= takes.numbers.len()) {
        return Ok(None);
    }
    let all = called.all_parameters();
    let mut given: Vec<Option<usize>> = vec![None; all];
    for (i, (&n, _)) in takes.numbers.iter().zip(arguments).enumerate() {
        if let Some(before) = given[n].replace(i) {
            passed_as(rule, called, n, takes.by_value.get(before).map(Option::as_ref), &arguments[before], !matches!(arguments[before].passing, Passing::Omitted))?;
        }
    }
    let whom = match entry {
        Some(k) => format!("ENTRY {} of {}", called.entries[k].name, called.name),
        None => called.name.clone(),
    };
    let mut asks = Vec::new();
    let count = if takes.is_open { takes.storages.len().min(arguments.len()) } else { 0 };
    for second in 0..count {
        for first in 0..second {
            let is_twice = takes.numbers[first] == takes.numbers[second];
            // Of a name which is there more than once only the last argument is compared with that of the other name.
            let is_last = |i: usize| given[takes.numbers[i]] == Some(i);
            if takes.storages[first] != takes.storages[second] || !is_last(second) || !is_twice && !is_last(first) {
                continue;
            }
            let Some(is_known) = (match is_same_storage(caller, &arguments[first], &arguments[second]) {
                Some(true) => None,
                Some(false) => Some(true),
                None => Some(false),
            }) else {
                continue;
            };
            let names = [first, second].map(|i| called.parameter_name(takes.numbers[i]));
            let (code, what) = match is_twice {
                true => ("UCA066", format!("{} is more than once after USING of {whom}", names[0])),
                false => ("UCA067", format!("{} and {}, which have the same storage, are both after USING of {whom}", names[0], names[1])),
            };
            let place = format!(
                "not supported: {what}, and the CALL gives them two storages, {} as argument {} and {} as argument {}: no page tells which one counts (HRLHLHDPF602)",
                arguments[first].place.name,
                first + 1,
                arguments[second].place.name,
                second + 1
            );
            let decision = match registry().decide(code, policy) {
                Decision::Refuse(r) => Err(r.with(&place)),
                Decision::Accept { notice, .. } => Ok(notice),
            };
            asks.push(Ask { first, second, is_known, decision });
        }
    }
    let nothing = || {
        let place = Place { size: 0, kind: Rc::new(Kind::Text), ..crate::lower::hidden("OMITTED", 0, 4) };
        Argument { place, passing: Passing::Omitted, end: None, is_copy: false, null: false }
    };
    // Without an entry point of its own list the CALL has no more arguments than before.
    let last = match called.entry_parameters.is_empty() {
        true => given.iter().rposition(Option::is_some).map_or(0, |n| n + 1),
        false => all,
    };
    let left_out = (0..last).filter(|&n| given[n].is_none()).collect();
    let mut by_value: Vec<Option<Place>> = given[..last].iter().map(|g| g.and_then(|i| takes.by_value[i].clone())).collect();
    let mut out: Vec<Argument> = given[..last].iter().map(|g| g.map_or_else(nothing, |i| arguments[i].clone())).collect();
    // What no name of the header takes is evaluated all the same, and nothing reads it. That of an ENTRY is not passed.
    if entry.is_none() && arguments.len() > takes.numbers.len() {
        let more = &arguments[takes.numbers.len()..];
        by_value.truncate(out.len());
        out.extend_from_slice(more);
    }
    Ok(Some(Taken { arguments: out, by_value, left_out, asks }))
}

/// The first CALL which is known to give two storages, before the run: see `refused_calls`.
pub(crate) fn known_doubt(taken: Option<Taken>) -> Option<String> {
    taken?.asks.into_iter().filter(|a| a.is_known).find_map(|a| a.decision.err())
}

/// A parameter which only ENTRY statements name, see [`Program::entry_parameters`].
#[derive(Clone, Debug)]
pub struct EntryParameter {
    pub name: String,
    pub item: ItemId,
}

/// The names after USING of a header or an ENTRY statement while a program is lowered.
#[derive(Clone, Debug, Default)]
pub(crate) struct Named {
    /// Each item, and whether it is BY VALUE.
    pub items: Vec<(ItemId, bool)>,
    /// Those which are not in the LINKAGE SECTION; `number` is that of the parameter.
    pub copied: Vec<CopiedParameter>,
}

/// The most names after USING of Micro Focus (HRLHLHDPF602, HRLHLHPDF902).
const MOST_NAMES: usize = 62;

impl Lowerer<'_> {
    /// The number of a parameter, as [`Area::Parameter`] has it.
    pub(crate) fn number_of_parameter(&self, item: ItemId) -> Option<usize> {
        let of_entries = || self.entry_parameters.iter().position(|&i| i == item).map(|k| self.parameters.len() + 1 + k);
        self.parameters.iter().position(|&i| i == item).or_else(of_entries)
    }

    /// Whether a name can be there twice, or beside the item it redefines, in the USING at `at`: `name` is the second one, and
    /// `items` has those before it.
    pub(crate) fn check_repeated(&self, items: &[(ItemId, bool)], item: ItemId, name: &Tree) -> Result<()> {
        let (family, version) = self.program.settings.rules.dialect_for_texts();
        let is_gnucobol = self.rules.passes_integers();
        let word = upper(name);
        if is_gnucobol && self.program.items[item].redefines.is_some() {
            return error(name, format!("{word} after USING has REDEFINES, which a parameter cannot have (measured with cobc 3.2)"));
        }
        let is_twice = items.iter().any(|&(i, _)| i == item);
        let other = items.iter().find(|&&(i, _)| i != item && self.redefined_record(i) == self.redefined_record(item));
        if !is_twice && other.is_none() {
            return Ok(());
        }
        let what = match other {
            Some(&(i, _)) if !is_twice => format!("{word} beside {}, which has the same storage,", self.program.items[i].name.as_deref().unwrap_or("FILLER")),
            _ => format!("{word} more than once"),
        };
        if is_gnucobol {
            return error(name, format!("{what} after USING, which cobc 3.2 refuses (measured)"));
        }
        let is_program = !self.is_method() && !self.program.node.is_node_named("functionDefinition");
        match family {
            "MF" | "IBM" if is_program => Ok(()),
            "MF" | "IBM" => error(name, format!("not supported: {what} after USING of a method or a function, which is only executed for programs")),
            _ => error(name, format!("not supported: {what} after USING by the rules of {family}{}, which is only executed for Micro Focus and IBM", version.map_or(String::new(), |v| format!(" {v}")))),
        }
    }

    /// A program for CICS gets DFHEIBLK and DFHCOMMAREA before the others, and CICS passes nothing else. So an item which redefines
    /// DFHCOMMAREA is the second parameter with that storage, also where the header does not name DFHCOMMAREA.
    pub(crate) fn no_repeated_names(&self, division: &Tree) -> Result<()> {
        // DFHCOMMAREA is one of them also where the header does not name it.
        let added = self.parameters.iter().filter(|&&p| self.names.iter().all(|n| n.0 != p));
        let all: Vec<ItemId> = self.names.iter().map(|n| n.0).chain(added.copied()).map(|i| self.redefined_record(i)).collect();
        let is_repeated = (0..all.len()).any(|i| all[..i].contains(&all[i]));
        match is_repeated {
            true => error(division, "not supported: a name more than once after USING, or beside the item which it redefines, in a program for CICS"),
            false => Ok(()),
        }
    }

    /// The record whose storage the item has by its REDEFINES.
    pub(crate) fn redefined_record(&self, item: ItemId) -> ItemId {
        std::iter::successors(Some(item), |&i| self.program.items[i].redefines).last().unwrap_or(item)
    }

    /// The first item with the storage of this one: the record which it redefines, or outside the LINKAGE SECTION, where the
    /// parameters are copies, the first one which was put at the same place, as the records of an FD and of the files of SAME
    /// RECORD AREA are.
    fn first_with_storage(&self, item: ItemId) -> ItemId {
        let first = self.redefined_record(item);
        let Some(at) = self.records.get(&item).filter(|_| self.program.items[item].section != Section::Linkage) else { return first };
        self.records.iter().filter(|(_, place)| *place == at).map(|(&i, _)| i).min().unwrap_or(first)
    }

    /// [MF] Not more than 62 names (HRLHLHDPF602, HRLHLHPDF902).
    pub(crate) fn check_number_of_names(&self, count: usize, at: &Tree) -> Result<()> {
        match self.program.settings.rules.dialect_for_texts().0 == "MF" && count > MOST_NAMES {
            true => error(at, format!("{count} names after USING, of which there can be at most {MOST_NAMES} (HRLHLHDPF602, HRLHLHPDF902)")),
            false => Ok(()),
        }
    }

    /// Not for Micro Focus, see `addressed_beside_parameters`: the only parameter which redefines this item of the LINKAGE
    /// SECTION, which is no parameter, if the address of the item, or of another one which redefines it, is used. Both are one
    /// storage, that of the argument until SET ADDRESS OF gives another: an operand of SET ADDRESS OF can be used, and so can
    /// what redefines it (Enterprise COBOL 6.4 Language Reference, p. 264).
    pub(crate) fn redefining_parameter(&self, record: ItemId) -> Option<ItemId> {
        let items = &self.program.items;
        let is_record = |i: ItemId| items[i].section == Section::Linkage && items[i].parent.is_none();
        let is_mf = self.program.settings.rules.dialect_for_texts().0 == "MF";
        if is_mf || self.is_method() || !is_record(record) || items[record].redefines.is_some() || self.number_of_parameter(record).is_some() {
            return None;
        }
        let of_one: Vec<ItemId> = (0..items.len()).filter(|&i| is_record(i) && self.redefined_record(i) == record).collect();
        let mut parameters = of_one.iter().copied().filter(|&i| self.number_of_parameter(i).is_some());
        let only = parameters.next().filter(|_| parameters.next().is_none())?;
        let is_used = of_one.iter().any(|&i| i != only && self.is_addressed(i)) && of_one.iter().all(|&i| self.returning != Some(i));
        is_used.then_some(only)
    }

    /// An item of the LINKAGE SECTION which is no parameter, whose address is used, and which a parameter redefines: the
    /// parameter has its own argument here. For Micro Focus no page tells whether it goes with the item when SET ADDRESS OF
    /// gives that one storage (HRLHLHPDF307, HRLHLHPDFC03). For IBM it does (`redefining_parameter`), but with several such
    /// parameters no page tells which.
    pub(crate) fn addressed_beside_parameters(&self) -> Vec<Error> {
        if self.is_method() {
            return Vec::new();
        }
        let items = &self.program.items;
        let all: Vec<ItemId> = self.parameters.iter().chain(&self.entry_parameters).copied().filter(|&p| items[p].section == Section::Linkage).collect();
        let name = |i: ItemId| items[i].name.as_deref().unwrap_or("FILLER").to_uppercase();
        let is_it = |i: usize| items[i].section == Section::Linkage && items[i].parent.is_none() && !all.contains(&i) && self.returning != Some(i) && self.is_addressed(i);
        let mut out = Vec::new();
        for i in (0..items.len()).filter(|&i| is_it(i)) {
            let of_one: Vec<ItemId> = all.iter().copied().filter(|&p| self.redefined_record(p) == self.redefined_record(i)).collect();
            // Where it redefines a parameter it is that one's storage.
            if of_one.is_empty() || of_one.iter().any(|p| self.records.get(p) == self.records.get(&i)) {
                continue;
            }
            let text = match self.program.settings.rules.dialect_for_texts().0 {
                "MF" => format!(
                    "not supported: the address of {}, which is not after USING, beside the parameter {} with the same storage: no page tells whether \
                     the parameter goes with it (HRLHLHPDF307, HRLHLHPDFC03)",
                    name(i),
                    name(of_one[0])
                ),
                _ => format!(
                    "not supported: the address of {}, which is not after USING, beside {} parameters which redefine it: no page tells which of them go \
                     with it (Enterprise COBOL 6.4 Language Reference, pp. 261, 264)",
                    name(i),
                    of_one.len()
                ),
            };
            out.push(Error { position: position(&items[i].node), text });
        }
        out
    }

    /// What [`Takes`] tells of these names, when it is known where items are.
    pub(crate) fn takes_of(&self, items: &[(ItemId, bool)]) -> Result<Takes> {
        Ok(Takes {
            numbers: items.iter().map(|&(i, _)| self.number_of_parameter(i).expect("it is a parameter")).collect(),
            by_value: items.iter().map(|&(i, by_value)| by_value.then(|| self.value_parameter(i)).transpose()).collect::<Result<_>>()?,
            storages: items.iter().map(|&(i, _)| self.first_with_storage(i)).collect(),
            is_open: self.program.settings.rules.dialect_for_texts().0 == "MF",
        })
    }

    /// [MF] The names after USING of the ENTRY statement `s` of format 1 (HRLHLHPDF902): `BY REFERENCE` and `BY VALUE` hold for
    /// the names up to the next of them, and without one the names are BY REFERENCE. Adds the items which are no parameters yet.
    pub(crate) fn entry_names(&mut self, s: &Rc<Tree>) -> Result<Named> {
        let mut out = Named::default();
        let mut by_value = false;
        let mut is_after_using = false;
        for part in parts(s) {
            match part {
                Part::Node(n) if !is_after_using && matches!(n.name(), Some("literal" | "mnemonicName")) => {}
                Part::Node(n) if n.is_node_named("byReference") => by_value = false,
                Part::Node(n) if n.is_node_named("byValue") => {
                    self.needs("run.by-value", &n)?;
                    by_value = true;
                }
                Part::Node(n) if is_after_using && n.is_node_named("dataName") => {
                    let item = match self.definition(&n)? {
                        Some(Definition::Item(i)) => i,
                        _ => return error(&n, format!("{} is not in the LINKAGE SECTION", upper(&n))),
                    };
                    let is_copied = self.copied_parameter(&n, 0)?;
                    let (level, section) = (self.program.items[item].level, self.program.items[item].section);
                    if is_copied.is_none() && section != Section::Linkage {
                        return error(&n, format!("{} is not in the LINKAGE SECTION", upper(&n)));
                    }
                    if self.program.items[item].parent.is_some() || !matches!(level, 1 | 77) {
                        return error(&n, format!("the parameter {} must have level 01 or 77 (HRLHLHPDF902)", upper(&n)));
                    }
                    self.check_repeated(&out.items, item, &n)?;
                    if self.returning == Some(item) || self.returning_is_first && self.has_giving && self.parameters.first() == Some(&item) {
                        return error(&n, format!("not supported: {} after USING of ENTRY, which is after RETURNING of the header", upper(&n)));
                    }
                    let number = self.number_of_parameter(item).unwrap_or_else(|| {
                        self.entry_parameters.push(item);
                        self.parameters.len() + self.entry_parameters.len()
                    });
                    if let Some(c) = is_copied.filter(|_| out.items.iter().all(|&(i, _)| i != item)) {
                        out.copied.push(CopiedParameter { number, ..c });
                    }
                    out.items.push((item, by_value));
                }
                Part::Node(_) => return unsupported(s),
                Part::Word(w) => match w.to_uppercase().as_str() {
                    "USING" => is_after_using = true,
                    "RETURNING" | "GIVING" => return error(s, "ENTRY with RETURNING, which only format 2 of call prototypes has (HRLHLHPDF902)"),
                    w @ ("ANY" | "DELIMITED" | "REPEATED" | "CONSTANT") => return error(s, format!("ENTRY with {w}, which only format 2 of call prototypes has (HRLHLHPDF902)")),
                    _ => {}
                },
            }
        }
        self.check_number_of_names(out.items.len(), s)?;
        Ok(out)
    }

    /// [MF] The names after USING of all ENTRY statements of the program, before its storage is laid out: each has the storage of a
    /// parameter. Not in a program for CICS or IMS, nor where ENTRY itself is refused: `micro_focus_entry` tells that.
    pub(crate) fn names_of_entries(&mut self, division: &Rc<Tree>) {
        if !self.dialect().entry_points || self.program.parent.is_some() || self.cics_area.is_some() || self.starts_at_entry {
            return;
        }
        let mut all = Vec::new();
        entries_below(division, &mut all);
        for s in all {
            match self.entry_names(&s) {
                Ok(named) => {
                    self.entry_names.insert(Rc::as_ptr(&s), Some(named));
                }
                Err(e) => {
                    self.entry_names.insert(Rc::as_ptr(&s), None);
                    self.fail(e);
                }
            }
        }
    }
}

/// The ENTRY statements in `node`, but not those of programs in it.
fn entries_below(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    match node.name() {
        Some("entryStatement") => out.push(node.clone()),
        Some("sourceUnit") => {}
        _ => node.children().iter().for_each(|c| entries_below(c, out)),
    }
}

//! CALL, and the programs which are called.
//!
//! A program which is called is a class with one object, which keeps its data
//! from one call to the next. That of a program in another one is in the object
//! of the outer one. Its parameters are fields: who calls it sets them, and
//! takes back those which the program can change. Where that is not the same as
//! sharing the storage, they do share it: see `sharing.rs`. No program can be
//! called again before it came back.

use cobaltite_description::services::{no_address, no_call};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir as ir;
use cobaltite_ir::{Address, ByValue, End, Operand, Operation, Passing, Place, Returning};
use cobaltite_rules::libraries::{self, Library};
use cobaltite_runtime::letters::{self, Doubt, Finding, InCapitals, Look, Reading, Wanted};
use cobaltite_runtime::programs::{several_entries, several_programs, By, ByName, Way};
use cobaltite_runtime::{move_to, Kind, Repr, Source};
use cobaltite_semantics::ItemId;

use crate::areas::assigned;
use crate::data::size_of;
use crate::nest::Program;
use crate::numbers::{is_scaled, Num, Type, PRIMARY, UNARY};
use crate::places::{floating_of, number_of};
use crate::sharing::{parameter_of, Sharing};
use crate::statements::{overlaps, Reach};
use crate::stored::Format;
use crate::syntax::{all_named, body, error, position, unsupported, Result};
use crate::texts::Text;
use crate::{key, names, Error, Translator};

/// What `CALL` has besides the program.
pub(crate) struct Call<'a> {
    /// What BY CONTENT copies.
    pub copies: Vec<(&'a Place, &'a Operand)>,
    /// What BY CONTENT copies of a pointer, or of an address.
    pub addresses: Vec<(&'a Place, &'a ir::Address)>,
    pub arguments: &'a [ir::Argument],
    pub returning: Option<&'a Returning>,
}

impl<'a> Call<'a> {
    pub(crate) fn copy_of(&self, p: &Place) -> Option<&'a Operand> {
        self.copies.iter().find(|c| p.item.is_none() && c.0.address == p.address).map(|c| c.1)
    }

    pub(crate) fn address_of(&self, p: &Place) -> Option<&'a ir::Address> {
        self.addresses.iter().find(|c| p.item.is_none() && c.0.address == p.address).map(|c| c.1)
    }

    /// The same for a routine which gives nothing back.
    pub(crate) fn without_returning(&self) -> Call<'a> {
        Call { copies: self.copies.clone(), addresses: self.addresses.clone(), arguments: self.arguments, returning: None }
    }
}

/// What the programs have to know of each other.
#[derive(Default)]
pub(crate) struct World<'a> {
    pub all: Vec<(&'a Program, &'a ir::Program)>,
    /// Which of the sources which are translated together each is of, from 0.
    pub models: Vec<usize>,
    /// The program which contains each, if there is one.
    pub parents: Vec<Option<usize>>,
    pub classes: Vec<String>,
    called: HashSet<usize>,
    /// Those which another program calls (a call of itself does not count): the first program is still the one which
    /// starts the run, also when it calls itself (T1350).
    called_by_other: HashSet<usize>,
    /// As programs find them, see `ProgramNames::defined`.
    names: Vec<String>,
    /// Programs of IBM which are not in others and are called with a literal and NODYNAM:
    /// see `Program::calls_statically`.
    called_statically: BTreeSet<usize>,
    /// All which each calls, also through others, without INVOKE and the GLOBAL declaratives which are performed for its
    /// files: one which is called again by these alone is found when it happens (`executed::Running`).
    pub reached: Vec<BTreeSet<usize>>,
    /// Those which each can call by a name in an item.
    by_item: Vec<Vec<usize>>,
    /// Some program uses the special register.
    pub uses_return_code: bool,
    pub sharing: Sharing,
    /// [MF] A program of the run calls CBL_ALLOC_MEM.
    pub allocates: bool,
    /// The CALLs with fewer arguments than parameters.
    pub missing: crate::missing::Missing,
    /// [MF] Some program uses Callback, entryCallback, the ExceptionManager or SortedCollection of
    /// the class library, which call methods and programs: they can be entered from the runtime.
    pub calls_back: bool,
    /// [MF] Some program uses SortedCollection.
    pub sorts: bool,
    /// [MF] The first program is a test suite, which the test runner calls (`called_by_runner`).
    pub unit_test: bool,
    /// [MF] Some program uses COBOLComp5, cobolcompx or SignedCobolComp5, or "asCOMP5Object", whose
    /// instances hold numbers in the order of COMP-5 or COMP-X.
    pub numbers: bool,
    /// The rules of the whole run by which each is translated, see `run_unit.rs`.
    pub run: Vec<crate::run_unit::RunRules>,
    /// [MF] The programs which keep where they were left, see `find_told`.
    tells_leaving: HashSet<usize>,
    /// Some program has a file of which READ can leave bytes undefined (`undefined::can_leave_short`).
    pub leaves_short: bool,
    /// The parameters of each program for which a CALL tells in which storage they are: see `undefined::carried`.
    pub carried: Vec<BTreeSet<usize>>,
}

/// A parameter of a program.
#[derive(Clone)]
pub(crate) struct Parameter {
    pub item: ItemId,
    /// The field for it, or what gets it, if the program uses it.
    pub name: Option<String>,
    /// It is a `Cobol.Area`.
    pub is_area: bool,
    /// It is at the place of what the program is called with.
    pub is_shared: bool,
    pub size: usize,
    /// It has OCCURS UNBOUNDED, so that `size` is that of no argument.
    pub is_unbounded: bool,
    /// The program can change it.
    pub changes: bool,
    /// The program stores a number into all of it before it reads it or ends: what it is
    /// called with is of no use to it (`Translator::sets_parameter_first`).
    pub is_set_first: bool,
}

/// How to call a program.
pub(crate) struct Interface<'a> {
    program: &'a Program,
    ir: &'a ir::Program,
    pub parameters: Vec<Parameter>,
    /// The fields of the sections of the DECLARATIVES, by their numbers.
    pub declaratives: HashMap<usize, String>,
    /// What is after RETURNING in the header.
    pub returning: Option<Parameter>,
    /// The field which gets the number of arguments, see `missing.rs`.
    arguments_given: Option<String>,
    /// The fields which get the storage that a parameter is in, by its number: see `undefined::carried`.
    pub behind: BTreeMap<usize, String>,
}

impl<'a> World<'a> {
    /// The errors have the index of the program which they are about.
    pub fn of(all: Vec<(&'a Program, &'a ir::Program)>) -> std::result::Result<World<'a>, Vec<(usize, Error)>> {
        let mut errors = Vec::new();
        let mut out = World { parents: all.iter().map(|(p, _)| p.parent).collect(), allocates: ir::library::can_allocate(all.iter().map(|(_, l)| *l)), ..World::default() };
        let mut classes = names::program_scope();
        for (i, (p, lowered)) in all.iter().enumerate() {
            let name = lowered.name.clone();
            // Programs with the same name are refused only where a literal names them, or end the run there (`names_shared`).
            let is_program = |l: &ir::Program| matches!(l.unit, ir::Unit::Program);
            if (0..i).any(|j| out.names[j] == name && out.parents[j] == p.parent && !(is_program(lowered) && is_program(all[j].1))) {
                errors.extend(error::<()>(&p.node, format!("there are several programs {}", lowered.name)).err().map(|e| (i, e)));
            }
            out.names.push(name);
            // From the name as it is written: that of a module can be cut. The one after AS is that for the system (HRLHLHPDFX02).
            let outside = lowered.name_without_as.as_ref().map(|_| &lowered.name);
            out.classes.push(match lowered.unit {
                // [MF] Their names are those of the runtime: see `objects.rs`.
                ir::Unit::Factory => "Factory".into(),
                ir::Unit::Object => "Instance".into(),
                _ => classes.add(&names::class_name(outside.unwrap_or(&lowered.written_name))),
            });
            let is_code = |p: &&Place| p.item.is_none() && p.name == "RETURN-CODE";
            out.uses_return_code |= crate::data::places(lowered).iter().any(is_code);
            // [MF] The status of a routine for byte-stream files goes to the system too (HRCLRHCALL18).
            out.uses_return_code |= lowered.follows_statuses || out.allocates;
            // For GnuCOBOL RETURNING of a CALL can get the RETURN-CODE of the program.
            let gets_code = |b: &ir::Block| matches!(b.end, End::Call { returning: Some(Returning::Item(_)), .. });
            out.uses_return_code |= lowered.rules.passes_integers() && lowered.blocks.iter().any(gets_code);
            for b in &lowered.blocks {
                let set = b.operations.iter().filter_map(|(o, _)| match o {
                    ir::Operation::SetClass { class, .. } => Some(class.as_str()),
                    _ => None,
                });
                let sent = match &b.end {
                    End::Invoke(i) => match &i.target {
                        ir::Invoked::Class(c) => Some(c.as_str()),
                        _ => None,
                    },
                    _ => None,
                };
                // [MF] "signal" of a component invokes the methods of other components.
                if let End::Invoke(i) = &b.end {
                    if let Some(Operand::Text(name)) = &i.method {
                        let method = crate::encoded::literal_name(lowered, name).unwrap_or_default();
                        let method = method.as_str();
                        out.calls_back |= method.eq_ignore_ascii_case("signal");
                        // "asCOMP5Object" of CharacterArray and ByteArray gives back an instance of
                        // COBOLComp5 (clchar03, clbyar03).
                        out.numbers |= method.eq_ignore_ascii_case("asCOMP5Object");
                    }
                }
                for class in set.chain(sent) {
                    out.calls_back |= crate::objects::CALLING_BACK.contains(&class);
                    out.sorts |= class == cobaltite_runtime::objects::SORTED;
                    out.numbers |= [cobaltite_runtime::objects::COMP5, cobaltite_runtime::objects::COMPX, cobaltite_runtime::objects::SCOMP5].contains(&class);
                }
            }
        }
        out.all = all;
        let calls = |i: usize| -> BTreeSet<usize> {
            out.all[i].1.blocks.iter().flat_map(|b| out.called_by_literal(i, &b.end)).collect()
        };
        let mut direct: Vec<BTreeSet<usize>> = (0..out.all.len()).map(calls).collect();
        // An item can have the name of any program, but those which called
        // this one cannot be called again.
        let by_item = |i: usize| -> Vec<usize> {
            let items = out.all[i].1.blocks.iter().filter_map(|b| if let End::Call { program: Operand::Item(p), .. } = &b.end { Some(is_pointer(p)) } else { None });
            let (by_pointer, by_name): (Vec<bool>, Vec<bool>) = items.partition(|is_pointer| *is_pointer);
            if by_pointer.is_empty() && by_name.is_empty() {
                return Vec::new();
            }
            let mut found = if by_name.is_empty() { Vec::new() } else { out.called_by_name(i) };
            if !by_pointer.is_empty() {
                found.extend(out.with_addresses());
                found.sort_unstable();
                found.dedup();
            }
            found.into_iter().filter(|&j| !out.is_in(i, j) && !reached_from(j, &direct).contains(&i)).collect()
        };
        let by_item: Vec<Vec<usize>> = (0..out.all.len()).map(by_item).collect();
        direct.iter_mut().zip(&by_item).for_each(|(d, more)| d.extend(more));
        out.by_item = by_item;
        out.called = direct.iter().flatten().copied().collect();
        out.called_by_other = direct.iter().enumerate().flat_map(|(i, d)| d.iter().filter(move |&&j| j != i).copied()).collect();
        // [MF] GIVING of GOBACK or EXIT PROGRAM sets the RETURN-CODE of a program whose CALL has no GIVING (HRLHLHPDF804), and
        // so what the system gets, also where no program names it.
        let gets_area = |i: usize| {
            let is_plain = |b: &ir::Block| matches!(b.end, End::Call { returning: None, .. });
            out.all[i].1.blocks.iter().any(is_plain) && direct[i].iter().any(|&j| gives(out.all[j].1))
        };
        let is_given = (0..out.all.len()).any(gets_area);
        out.uses_return_code |= is_given;
        for (i, (_, lowered)) in out.all.iter().enumerate().filter(|(_, (_, l))| l.calls_statically) {
            let literals = lowered.blocks.iter().filter_map(|b| match &b.end {
                End::Call { program: Operand::Text(name), .. } => out.find(i, By::Call, &crate::encoded::literal_name(lowered, name).ok()?, false),
                _ => None,
            });
            // SET ... TO ENTRY finds a program as CALL does.
            let entries = program_names(lowered).filter_map(|name| out.find(i, By::Entry, &crate::encoded::literal_name(lowered, name).ok()?, false)).collect::<Vec<_>>();
            let literals = literals.chain(entries);
            let outer: Vec<usize> = literals.filter(|&j| out.parents[j].is_none() && is_ibm(out.all[j].1)).collect();
            out.called_statically.extend(outer);
        }
        for (i, (p, lowered)) in out.all.iter().enumerate() {
            let reached = reached_from(i, &direct);
            // The programs around one are executed as well. A recursive program can call itself,
            // also through others: see `recursion.rs`.
            let again = |j: &usize| out.is_in(i, *j) && !(*j == i && lowered.is_recursive);
            if reached.iter().any(again) {
                let text = format!("not supported in Java: {} can be called again before it came back", lowered.name);
                errors.extend(error::<()>(&p.node, text).err().map(|e| (i, e)));
            }
            out.reached.push(reached);
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        out.find_sharing(&direct);
        out.tells_leaving = out.find_told();
        out.leaves_short = ir::undefined::can_leave_short(out.all.iter().map(|(_, l)| *l));
        out.carried = if out.leaves_short { crate::undefined::carried(&out) } else { vec![BTreeSet::new(); out.all.len()] };
        Ok(out)
    }

    /// [MF] The programs which can give back something without the type and usage of an item after RETURNING, or what need not be a
    /// number to RETURN-CODE: the interpreter finds it when they come back, so the message has the place of their GOBACK or EXIT
    /// PROGRAM, and not of the CALL. For other compilers the programs with a numeric-edited item after RETURNING, whose characters
    /// need not be what its picture shows, or with a number which has digits, whose bytes need not be a number.
    fn find_told(&self) -> HashSet<usize> {
        let mut told = HashSet::new();
        for (i, (_, lowered)) in self.all.iter().enumerate().filter(|(_, (_, l))| l.rules.by_value != ByValue::SystemArea) {
            for b in &lowered.blocks {
                let End::Call { program, returning: Some(Returning::Item(to)), .. } = &b.end else { continue };
                if matches!(&*to.kind, Kind::Edited(e) if e.is_numeric) || has_digits(&to.kind) {
                    told.extend(self.programs_called(i, program));
                }
            }
        }
        for (i, (_, lowered)) in self.all.iter().enumerate().filter(|(_, (_, l))| l.rules.by_value == ByValue::SystemArea) {
            for b in &lowered.blocks {
                let (called, to) = match &b.end {
                    End::Call { program, returning, .. } if !matches!(returning, Some(Returning::Nothing)) => {
                        let mut called = self.programs_called(i, program);
                        if let Operand::Text(_) = program {
                            called.extend(self.called_by_literal(i, &b.end).into_iter().filter(|id| !called.contains(id)).collect::<Vec<_>>());
                        }
                        let to = match returning {
                            Some(Returning::Item(to)) => Some(to),
                            _ => None,
                        };
                        (called, to)
                    }
                    End::Invoke(invoke) => match &invoke.returning {
                        Returning::Item(to) => (self.methods_invoked(i, invoke), Some(to)),
                        _ => continue,
                    },
                    _ => continue,
                };
                let little = lowered.rules.is_little_endian;
                let wanted = to.map(|to| area_kind(&to.kind, little));
                let differs = |id: &usize| {
                    let kinds = area_of(self.all[*id].1).and_then(|_| kinds_given(self.all[*id].1, little));
                    kinds.is_some_and(|k| k.iter().any(|x| x != wanted.as_ref().unwrap_or(&k[0])))
                };
                told.extend(called.into_iter().filter(differs));
            }
        }
        told
    }

    /// Whether the program keeps in `leftAt` where it was left.
    pub(crate) fn tells_leaving(&self, program: usize) -> bool {
        self.tells_leaving.contains(&program)
    }

    /// [`World::of`] the programs with their lowered forms, called by the test runner too in a
    /// unit test.
    pub fn with(programs: &'a [Program], lowered: &'a [ir::Program], unit_test: bool) -> std::result::Result<World<'a>, Vec<(usize, Error)>> {
        let mut world = World::of(programs.iter().zip(lowered).collect())?;
        world.missing = crate::missing::Missing::of(&world);
        if unit_test {
            world.called_by_runner();
        }
        world.run = crate::run_unit::rules_of_runs(&world)?;
        Ok(world)
    }

    pub fn is_called(&self, program: usize) -> bool {
        self.called.contains(&program)
    }

    /// Whether a run can start with the program: its class gets `main`. Any other is for other
    /// programs to call.
    pub fn starts(&self, id: usize) -> bool {
        let (program, lowered) = self.all[id];
        // The first program of the run, with parameters which nobody calls, is still what runs:
        // `cobaltite run` starts it as its main program.
        let is_main = id == 0 && !self.called_by_other.contains(&id);
        let is_for_calls = self.called_by_other.contains(&id)
            || (!is_main && (!lowered.parameters.is_empty() || lowered.returning.is_some()))
            || program.parent.is_some()
            // [MF] The PROCEDURE DIVISION of a class, which `Cobol.Objects` executes.
            || matches!(lowered.unit, ir::Unit::Class { .. });
        !is_for_calls
    }

    /// [MF] The first program is a test suite, which the test runner calls, and which gives it
    /// the code of each call.
    pub fn called_by_runner(&mut self) {
        self.called.insert(0);
        self.called_by_other.insert(0);
        self.uses_return_code = true;
        self.unit_test = true;
    }

    /// Whether a program of IBM is called with a literal and NODYNAM, so that its class
    /// keeps how it was called.
    pub fn is_called_statically(&self, program: usize) -> bool {
        self.called_statically.contains(&program)
    }

    /// [MF] Whether a SET ... TO ENTRY can give the address of entry point `k` of program `id`: by its name, or by one in an item.
    fn has_address(&self, id: usize, k: usize) -> bool {
        self.all.iter().enumerate().any(|(i, (_, l))| {
            let is_dynamic = !l.calls_statically;
            l.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| match o {
                Operation::Point { at: Address::Program(Operand::Text(name)), .. } => crate::encoded::literal_name(l, name)
                    .is_ok_and(|name| self.findings(i, By::Entry, &name, None, is_dynamic).contains(&Finding::Entry(id, k))),
                Operation::Point { at: Address::Program(_), .. } => true,
                _ => false,
            })
        })
    }

    /// The program which a CALL with a literal in a program finds, [MF] or that of an entry point of an ENTRY statement. None
    /// where several have the name, as the CALL ends the run; [MF] two where the readings of a name without quotation marks do not agree.
    pub(crate) fn called_by_literal(&self, program: usize, end: &End) -> Vec<usize> {
        let End::Call { program: Operand::Text(name), letters, .. } = end else { return Vec::new() };
        let lowered = self.all[program].1;
        // A name of bytes which are no characters is refused where the CALL is translated.
        let Ok(name) = crate::encoded::literal_name(lowered, name) else { return Vec::new() };
        let in_capitals = letters.as_ref().and_then(|l| l.name_in_capitals.as_ref());
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        let wanted = Wanted { name: &name, in_capitals, by: By::Call, is_dynamic: !lowered.calls_statically };
        // A CALL by the name of the file of the program which starts the run ends at UCA083, as it is there by its own name: it calls nothing.
        let by_file = cobaltite_runtime::letters::findings(&programs, &lowered.rules, program, &wanted) == [Finding::Nothing];
        let found = self.findings(program, By::Call, &name, in_capitals, !lowered.calls_statically);
        found
            .into_iter()
            .filter_map(|f| if let Finding::Program(id) | Finding::Entry(id, _) = f { Some(id) } else { None })
            .filter(|&id| !(by_file && id == 0))
            .collect()
    }

    /// Those which a CALL by a name in an item can be for.
    pub(crate) fn called_by_item(&self, program: usize) -> &[usize] {
        &self.by_item[program]
    }

    /// The programs which a CANCEL in a program can be for.
    pub(crate) fn cancelled_by(&self, program: usize, name: &Operand) -> Vec<usize> {
        match name {
            Operand::Text(name) => {
                let name = crate::encoded::literal_name(self.all[program].1, name).ok();
                name.map_or(Vec::new(), |name| programs_of(self.findings(program, By::Cancel, &name, None, true)))
            }
            // [MF] A copy of another program is only found by the name of its file.
            _ => self.seen_from(program, By::Cancel).into_iter().chain(self.with_files(program)).collect::<BTreeSet<usize>>().into_iter().collect(),
        }
    }

    /// The names which entry points of several programs have, each once: a statement which names one ends the run.
    fn entries_shared(&self) -> BTreeSet<String> {
        let outer = (0..self.all.len()).filter(|&i| self.parents[i].is_none());
        let names: Vec<&str> = outer.flat_map(|i| self.all[i].1.entries.iter().map(|e| e.name.as_str())).collect();
        names.iter().filter(|e| names.iter().filter(|n| n == e).count() > 1).map(|e| e.to_string()).collect()
    }

    /// The programs which a name stands for in another one, found as in the interpreter: several if they have the same name.
    /// `is_dynamic`: for a CALL which loads the program, or a CANCEL.
    fn named(&self, from: usize, by: By, name: &str, is_dynamic: bool) -> Vec<usize> {
        // [GC] Its own routine is before a program of the user, as in `find_program` of cobaltite-ir.
        if libraries::is_before_programs(self.all[from].1.library, name) {
            return Vec::new();
        }
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        cobaltite_runtime::programs::programs_named(&programs, self.all[from].1.rules.program_names, from, by, name, is_dynamic, Reading::AsWritten, Way::First)
    }

    /// [MF] What a name finds in a program by each reading of the names without quotation marks. `Err`: the point on the name in a SET ... TO ENTRY.
    fn look(&self, from: usize, wanted: &Wanted) -> std::result::Result<Look, Doubt> {
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        if libraries::is_before_programs(self.all[from].1.library, wanted.name) {
            return Ok(Look { written: Finding::Nothing, capitals: Finding::Nothing });
        }
        letters::look(&programs, &self.all[from].1.rules, from, wanted, None)
    }

    /// Whether the two ways to compare the name in a SET ... TO ENTRY do not find the same by this reading.
    fn look_in_two_ways(&self, from: usize, wanted: &Wanted, reading: Reading) -> bool {
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        letters::look(&programs, &self.all[from].1.rules, from, wanted, Some(reading)).is_err()
    }

    /// All which it can find.
    fn findings(&self, from: usize, by: By, name: &str, in_capitals: Option<&InCapitals>, is_dynamic: bool) -> Vec<Finding> {
        if libraries::is_before_programs(self.all[from].1.library, name) {
            return Vec::new();
        }
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        let found = letters::findings(&programs, &self.all[from].1.rules, from, &Wanted { name, in_capitals, by, is_dynamic });
        if by != By::Call || found != [Finding::Nothing] || self.extension_named(name).is_some() {
            return found;
        }
        // [MF] Then the program whose file has the name.
        match self.by_file(from, name, is_dynamic) {
            Ok(None) => found,
            Ok(Some(id)) => vec![Finding::Program(id)],
            Err(_) => vec![Finding::SeveralPrograms],
        }
    }

    /// [MF] The program whose file has the name of a CALL or CANCEL in `from`, which nothing else has (`by_file` of cobaltite-runtime). `Err`: several.
    fn by_file(&self, from: usize, name: &str, is_dynamic: bool) -> std::result::Result<Option<usize>, String> {
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        cobaltite_runtime::programs::by_file(&programs, ir::programs::caller(self.all[from].1), name, is_dynamic, cobaltite_description::services::is_routine)
    }

    /// [MF] Whether the file of a program has a name of its own.
    pub(crate) fn has_file(&self, id: usize) -> bool {
        self.all[id].1.file_name.is_some()
    }

    /// [MF] Whether a run notes by which name a program is there: its file has a name of its own, or a file tells it from others of its name.
    pub(crate) fn is_noted(&self, id: usize) -> bool {
        self.has_file(id) || cobaltite_runtime::programs::Named::ranked_file(self.all[id].1).is_some() && self.has_namesake(id)
    }

    pub(crate) fn has_noted(&self) -> bool {
        (0..self.all.len()).any(|i| self.is_noted(i))
    }

    /// [MF] The lines before a CALL or CANCEL, `verb`, of a program by its own name: the run ends if another one of that name is there
    /// (`no_other_copy` of cobaltite-runtime).
    fn no_other(&self, id: usize, verb: &str) -> Vec<String> {
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        let line = |other: usize| {
            let text = cobaltite_runtime::programs::other_copy(&programs, id, other, verb);
            format!("Cobol.LoadedAs.noOther(\"{}\", {});", self.classes[other], crate::encoded::quoted_text(&text))
        };
        cobaltite_runtime::programs::namesakes(&programs, id).into_iter().map(line).collect()
    }

    /// [MF] The programs which a statement in `from` can find by a name in an item which is that of their file.
    fn with_files(&self, from: usize) -> Vec<usize> {
        let is_micro_focus = self.all[from].1.rules.surroundings == cobaltite_rules::Surroundings::MicroFocus;
        (0..self.all.len()).filter(|&i| is_micro_focus && self.has_file(i)).collect()
    }

    /// [MF] Whether the file of another of these programs has the name of that of this one, as `by_file` compares them: a CALL of it ends the run.
    fn is_file_shared(&self, from: usize, all: &[usize], id: usize) -> bool {
        let p = self.all[from].1;
        let any = p.windows == Some(true) && !p.rules.program_names.has_case();
        let file = self.all[id].1.file_name.as_deref().unwrap_or_default();
        all.iter().any(|&i| {
            let other = self.all[i].1.file_name.as_deref().unwrap_or_default();
            i != id && (file == other || any && file.to_uppercase() == other.to_uppercase())
        })
    }

    /// [MF] The text of UCA083 for a CALL or CANCEL, `verb`, of the program by this name while it is there by the other one, for a statement in `from`.
    fn two_names(&self, from: usize, id: usize, verb: &str, by: ByName) -> String {
        let there = if by == ByName::Own { ByName::File } else { ByName::Own };
        let told = cobaltite_runtime::programs::one_name(self.all[id].1, verb, by, Some(there), &self.all[from].1.unspecified);
        crate::encoded::quoted_text(&told.expect_err("the point has no value to take"))
    }

    /// [MF] The test of the name `shown` of an item for the file of a program, for a statement in `from`.
    fn is_file(&self, from: usize, id: usize, shown: &str) -> String {
        let p = self.all[from].1;
        let referenced = |name: &str| p.rules.program_names.referenced(name, true, true);
        let fold = match (referenced("a").as_str(), referenced("A").as_str()) {
            ("A", _) => "u",
            (_, "a") => "l",
            _ => "",
        };
        let is_any = p.windows == Some(true) && !p.rules.program_names.has_case();
        let file = crate::encoded::quoted_text(self.all[id].1.file_name.as_deref().unwrap_or_default());
        let library = p.library.map_or("", |l| l.kind());
        format!("Cobol.LoadedAs.isFile({shown}, {file}, \"{fold}\", {is_any}, CobolLibrary.routine(\"{library}\"))")
    }

    /// The text with which the run ends at a doubt, for the name `shown`.
    fn doubt(&self, from: usize, wanted: &Wanted, doubt: Doubt, prototype: Option<(&str, &InCapitals)>, shown: &str) -> String {
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        let text = letters::text_shown(&programs, &self.all[from].1.rules, from, wanted, doubt, prototype, shown);
        self.ends_with(from, &text)
    }

    /// A level which accepts the point is refused before anything is translated (`letters.rs`).
    fn ends_with(&self, from: usize, text: &str) -> String {
        letters::refused(text, &self.all[from].1.unspecified).unwrap_or_else(|| text.to_string())
    }

    /// Whether a name of a program of the run is open.
    pub(crate) fn has_open_names(&self) -> bool {
        self.all.iter().any(|(_, l)| l.name_in_capitals.is_some())
    }

    pub(crate) fn is_open(&self, id: usize) -> bool {
        self.all[id].1.name_in_capitals.is_some()
    }

    /// The program which a name stands for, or with what the run ends if several have it.
    fn lookup(&self, from: usize, by: By, name: &str, is_dynamic: bool) -> std::result::Result<Option<usize>, String> {
        match self.named(from, by, name, is_dynamic)[..] {
            [] => Ok(None),
            [one] => Ok(Some(one)),
            _ => Err(several_programs(name)),
        }
    }

    /// Whether this end is the CALL, by a literal, of a routine which Java executes: of the library of Micro Focus, of the unit tests or
    /// of SQLLIB. Such a CALL has its looks in `looks_of_routine`, and none before the statement.
    pub(crate) fn calls_routine(&self, program: usize, end: &End) -> bool {
        let End::Call { program: Operand::Text(name), .. } = end else { return false };
        crate::encoded::literal_name(self.all[program].1, name).is_ok_and(|name| self.is_routine(program, &name))
    }

    /// The same for the name which the literal gives: no program, entry point or class extension has it, as `call_program` looks for them.
    fn is_routine(&self, program: usize, name: &str) -> bool {
        let lowered = self.all[program].1;
        let is_dynamic = !lowered.calls_statically;
        let is_executed = libraries::executed(lowered.library, name).is_some() || cobaltite_runtime::unit_test::routine(name).is_some() || crate::sql::sqllib_named(lowered, name).is_some();
        is_executed && self.findings(program, By::Call, name, None, is_dynamic).iter().all(|f| *f == Finding::Nothing) && self.extension_named(name).is_none()
    }

    /// The program which a name stands for, if one alone has it.
    fn find(&self, from: usize, by: By, name: &str, is_dynamic: bool) -> Option<usize> {
        self.lookup(from, by, name, is_dynamic).ok().flatten()
    }

    /// The statements by which a name in an item can find another program: a CALL, as a CANCEL, and a SET ... TO ENTRY, whose name
    /// FOLD-CALL-NAME does not affect.
    const BY: [By; 2] = [By::Call, By::Entry];

    /// Whether a program of IBM is not in another one, and one in `from` or around it has its name: another name can become
    /// that of its module.
    fn is_hidden(&self, from: usize, i: usize) -> bool {
        self.parents[i].is_none() && is_ibm(self.all[i].1) && self.named(from, By::Call, &self.names[i], true).first().is_some_and(|&j| self.parents[j].is_some())
    }

    /// Whether another program which is not in one has the name of this one, which is not either.
    fn has_namesake(&self, i: usize) -> bool {
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        !cobaltite_runtime::programs::namesakes(&programs, i).is_empty()
    }

    /// The names in an item by which a statement `of` in `from` finds several programs, which ends the run, each once, and
    /// whether the programs are those which are not in others. [MF] A CALL or CANCEL can find one of them by the name of its file, where the
    /// other statements find several.
    fn names_shared(&self, from: usize, of: By) -> BTreeSet<(String, bool)> {
        let is_told = |name: &str| matches!(of, By::Call | By::Cancel) && self.named(from, By::Call, name, true).len() == 1;
        let mut out = BTreeSet::new();
        for i in (0..self.all.len()).filter(|&i| matches!(self.all[i].1.unit, ir::Unit::Program)) {
            let name = &self.names[i];
            for by in Self::BY.into_iter().filter(|_| !is_told(name)) {
                if let [first, _, ..] = self.named(from, by, name, true)[..] {
                    out.insert((name.clone(), self.parents[first].is_none()));
                }
            }
            if self.is_hidden(from, i) && self.has_namesake(i) {
                out.insert((name.clone(), true));
            }
        }
        out
    }

    /// [MF] The names which several outermost programs have, each once, for an ADDRESS OF PROGRAM of an item: whatever program it is in.
    fn outermost_shared(&self) -> BTreeSet<(String, bool)> {
        let programs: Vec<&ir::Program> = self.all.iter().map(|(_, l)| *l).collect();
        let is_shared = |name: &String| {
            let wanted = cobaltite_rules::Pointed { name: name.clone(), folds_program: false };
            cobaltite_runtime::programs::outermost_programs(&programs, &wanted, Reading::AsWritten).len() > 1
        };
        self.names.iter().filter(|n| is_shared(n)).map(|n| (n.clone(), true)).collect()
    }

    /// The programs of which a pointer can have the address, wherever the CALL of it is: those which a SET ... TO ENTRY or an ADDRESS OF PROGRAM
    /// of the run names, and where one has the name in an item each which is not in another one, but those with one name, which gives none. A
    /// contained program of the name does not hide them, as the pointer has no name.
    fn with_addresses(&self) -> Vec<usize> {
        let mut found = BTreeSet::new();
        for (i, (_, l)) in self.all.iter().enumerate() {
            for (name, by, _) in ir::programs::program_addresses(l).into_iter().filter_map(|(address, _)| ir::programs::named_by(address)) {
                let Operand::Text(name) = name else {
                    let is_one = |i: usize| self.parents[i].is_none() && matches!(self.all[i].1.unit, ir::Unit::Program) && !self.has_namesake(i);
                    return (0..self.all.len()).filter(|&i| is_one(i)).collect();
                };
                // Bytes which are no characters are refused where the statement is translated.
                let Ok(name) = crate::encoded::literal_name(l, name) else { continue };
                // That of an entry point is one of its program.
                let of = |f| if let Finding::Program(id) | Finding::Entry(id, _) = f { Some(id) } else { None };
                found.extend(self.findings(i, by, &name, None, !l.calls_statically).into_iter().filter_map(of).filter(|&id| self.parents[id].is_none()));
            }
        }
        found.into_iter().collect()
    }

    /// All programs which can be called by their names in an item in another one. For IBM
    /// that is also one which is not in another program, whose module has the name of one in
    /// this program: another name can become that of the module. `of`: the statement. [MF] A SET ... TO ENTRY finds none of several programs of
    /// one name, of which a CALL finds that in the file of the name.
    fn seen_from(&self, program: usize, of: By) -> Vec<usize> {
        let shared = if of == By::Entry { self.names_shared(program, of) } else { BTreeSet::new() };
        let is_shared = |i: usize| shared.contains(&(self.names[i].clone(), self.parents[i].is_none()));
        let is_hidden = |i: usize| self.is_hidden(program, i) && !self.has_namesake(i);
        let is_found = |i: usize| {
            let names = [Some(&self.names[i]), self.all[i].1.name_in_capitals.as_ref().map(|c| &c.name)];
            names.into_iter().flatten().any(|name| Self::BY.iter().any(|&by| self.findings(program, by, name, None, true).contains(&Finding::Program(i))))
        };
        (0..self.all.len()).filter(|&i| (is_found(i) || is_hidden(i)) && !is_shared(i)).collect()
    }

    /// Those which a CALL by a name in an item finds: [MF] by the names of files too, which alone find a copy of another program.
    fn called_by_name(&self, from: usize) -> Vec<usize> {
        let by_files = self.with_files(from).into_iter().filter_map(|i| self.all[i].1.file_name.as_deref());
        let by_files = by_files.flat_map(|file| programs_of(self.findings(from, By::Call, file, None, true)));
        self.seen_from(from, By::Call).into_iter().chain(by_files).collect::<BTreeSet<usize>>().into_iter().collect()
    }

    /// The program which has the RETURN-CODE of program `i`: itself, or the one around it which shares its own.
    fn owner_of_code(&self, i: usize) -> usize {
        std::iter::successors(Some(i), |&i| self.parents[i].filter(|_| !self.all[i].1.own_return_code)).last().expect("it has itself")
    }

    /// Whether what is executed for a CALL or INVOKE can tell a copy of a place without an item, such as RETURN-CODE, from it. That
    /// is one storage for an outermost program and those in it, but RETURN-CODE of Micro Focus, which each program has (CALLS-012). It can where one of them changes it and the parameter
    /// is used, or the parameter is changed (`changes`) and one of them reads it. RETURN-CODE is so also without its name: a CALL
    /// without RETURNING or GIVING changes it, and STOP RUN, and the end of a program which another one in there calls, read it.
    /// LINAGE-COUNTER is changed by WRITE and OPEN (`changed_in`).
    fn tells_register(&self, caller: usize, id: usize, a: &Place, changes: bool) -> bool {
        let outermost = |i: usize| std::iter::successors(Some(i), |&i| self.parents[i]).last();
        let is_code = is_return_code(a);
        let is_it = |i: usize, q: &Place| {
            let is_one = is_code || crate::markup::register(a).is_some() || self.owner(i, q.area) == self.owner(caller, a.area);
            // Each file has a LINAGE-COUNTER, all with the same name.
            let is_same = !is_linage_counter(a) || q.address == a.address;
            q.item.is_none() && q.name == a.name && is_one && is_same
        };
        let reached = self.sharing.reached(id);
        // The caller too, where it is called again.
        reached.iter().chain([&id]).any(|&i| {
            let piece = self.sharing.piece(i);
            if outermost(piece.program) != outermost(caller) || is_code && self.owner_of_code(piece.program) != self.owner_of_code(caller) {
                return false;
            }
            let (p, blocks) = (self.all[piece.program].1, self.blocks_of(piece));
            let sets = blocks.iter().any(|b| matches!(b.end, End::Call { returning: None, .. }));
            let reads = blocks.iter().any(|b| match &b.end {
                End::Stop { given } => given.is_none(),
                End::Leave { given, .. } => given.is_none() && (i != id || reached.contains(&id)),
                _ => false,
            });
            let is_changed = is_code && sets || changed_in(p, &blocks).into_iter().any(|q| is_it(piece.program, q));
            is_changed || changes && (is_code && reads || crate::data::places_in(p, &blocks).into_iter().any(|q| is_it(piece.program, q)))
        })
    }

    /// Those which a CALL in a program can be for.
    pub fn programs_called(&self, program: usize, name: &Operand) -> Vec<usize> {
        match name {
            Operand::Text(name) => crate::encoded::literal_name(self.all[program].1, name)
                .map_or(Vec::new(), |name| programs_of(self.findings(program, By::Call, &name, None, !self.all[program].1.calls_statically)))
                .into_iter()
                .collect(),
            _ => self.by_item[program].clone(),
        }
    }
}

/// All programs which this one calls, also through others.
pub(crate) fn reached_from(i: usize, direct: &[BTreeSet<usize>]) -> BTreeSet<usize> {
    let (mut reached, mut stack) = (BTreeSet::new(), vec![i]);
    while let Some(j) = stack.pop() {
        stack.extend(direct[j].iter().filter(|&&k| reached.insert(k)));
    }
    reached
}

impl<'a> Translator<'a> {
    /// Whether it is for other programs to call, and not one to start with.
    pub fn is_called(&self) -> bool {
        !self.world.starts(self.id)
    }

    /// Whether the class of a program which is not in another has the object which others call:
    /// [MF] also for an entryCallback, with which the class library calls it (clentr08).
    pub fn has_program_object(&self) -> bool {
        self.program.parent.is_none()
            && matches!(self.ir.unit, ir::Unit::Program)
            && (self.world.is_called(self.id) || self.world.calls_back || self.world.has_file(self.id) && self.world.starts(self.id))
    }

    pub fn calls_others(&self) -> bool {
        !self.world.sharing.reached(self.id).is_empty() || self.invokes()
    }

    /// Whether it uses files, or a program does which it calls.
    pub fn has_files(&self) -> bool {
        let sharing = &self.world.sharing;
        let all = sharing.reached(self.id).iter().chain([&self.id]);
        all.into_iter().any(|&i| !self.interfaces[sharing.piece(i).program].ir.files.is_empty())
    }

    pub fn interface(&self) -> Interface<'a> {
        let p = self.program;
        let sharing = &self.world.sharing;
        let described = |item: ItemId, n: usize, changes: bool, is_set_first: bool| {
            let is_shared = sharing.shared[self.id].contains(&n);
            // An elementary item which redefines another one, or which is a later record of a record area, is read and set by
            // methods: its storage is the area of the first one (CALLS-937, CALLS-1043).
            // One whose address is used is all of that area as well, which has the address (CALLS-1150).
            let is_addressed = sharing.addressed[self.id].contains(&n);
            let of_first = || self.fields.areas.with(item).filter(|_| is_addressed || self.is_accessor(item));
            let is_own = self.fields.areas.at(item).is_some();
            // One which is where a pointer says: the CALL sets that pointer, which is in the area of all records there, and never
            // the view of a group nor the item.
            let based = self.ir.based_with(item).filter(|b| b.parameter.is_some());
            let area = match based {
                Some(b) => b.records.iter().find_map(|&r| self.fields.areas.with(r)),
                None => self.fields.areas.at(item).map(|a| self.fields.areas.area(a)).or_else(of_first),
            };
            Parameter {
                item,
                name: area.map(|a| &a.name).or(self.fields.names.get(&item).filter(|_| based.is_none())).cloned(),
                is_area: area.is_some(),
                is_shared,
                size: area.filter(|_| is_own).map_or(size_of(&p.items[item]), |a| a.size),
                is_unbounded: p.is_unbounded_group(item),
                changes,
                is_set_first,
            }
        };
        let parameter = |(n, &(_, changes)): (usize, &(bool, bool))| {
            match parameter_of(p, self.ir, n) {
                Some(item) => described(item, n, changes, self.sets_parameter_first(n)),
                // An item in a record has no storage as a parameter: a statement which uses it is refused by the IR, so it is one which
                // the program does not use, as in the interpreter (CALLS-1906).
                None => {
                    let item = crate::sharing::item_of_no_record(p, self.ir, n).expect("the IR found it in the LINKAGE SECTION");
                    let size = size_of(&p.items[item]);
                    Parameter { item, name: None, is_area: false, is_shared: false, size, is_unbounded: false, changes: false, is_set_first: false }
                }
            }
        };
        let n = self.ir.parameters.len();
        let is_set_first = self.ir.returning_storage.is_some() && self.sets_parameter_first(n);
        let returning = self.ir.returning.as_ref().map(|r| described(r.item.expect("it is an item"), n, true, is_set_first));
        let declaratives = self.declaratives.clone();
        let parameters = sharing.parameters[self.id].iter().enumerate().map(parameter).collect();
        Interface { program: p, ir: self.ir, returning, parameters, declaratives, arguments_given: self.arguments_given.clone(), behind: self.behind.clone() }
    }

    /// [MF] The programs which an entryCallback can call from this program, by their names in an
    /// item, as a CALL finds them: a function of the name, for `Cobol.Objects.entries`.
    pub(crate) fn entries(&self) -> String {
        let programs: Vec<usize> = self.world.seen_from(self.id, By::Call).into_iter().filter(|&i| matches!(self.world.all[i].1.unit, ir::Unit::Program)).collect();
        let shared = self.world.names_shared(self.id, By::Call);
        let (named, is_apart) = self.letters((By::Call, false), "name.trim()", "name.trim()", &programs, &shared);
        let label = |n: &str, is_outer: bool| crate::texts::quoted(if is_apart && !is_outer { format!("/{n}") } else { n.to_string() }.as_bytes());
        let label_of = |i: usize| if self.world.is_open(i) { format!("\"{}\"", open_label(i)) } else { label(&self.world.names[i], self.world.parents[i].is_none()) };
        let cases: String = programs.iter().map(|&i| format!("case {} -> {}; ", label_of(i), self.object_of(i))).collect();
        let shared = shared.iter().map(|(n, is_outer)| label(n, *is_outer)).collect::<Vec<_>>().join(", ");
        let several = match shared.is_empty() {
            true => String::new(),
            false => format!("case {shared} -> throw new IllegalStateException({} + name.trim()); ", crate::encoded::quoted_text(&several_programs(""))),
        };
        format!("name -> switch ({named}) {{ {cases}{several}default -> null; }}")
    }

    /// [MF] For `Cobol.Objects.several`: the names which a CALL finds by the names of the files alone, for "active" and "finalize" of an entryCallback,
    /// which name no file. `None`: there is no such name.
    pub(crate) fn several_called_back(&self) -> Option<String> {
        let world = self.world;
        let told = |&i: &usize| world.parents[i].is_none() && matches!(world.all[i].1.unit, ir::Unit::Program) && world.has_namesake(i);
        let programs = world.seen_from(self.id, By::Call);
        let names: BTreeSet<&str> = programs.iter().filter(|i| told(i)).map(|&i| world.names[i].as_str()).collect();
        if names.is_empty() {
            return None;
        }
        let (named, _) = self.letters((By::Call, false), "name.trim()", "name.trim()", &programs, &world.names_shared(self.id, By::Call));
        let names = names.into_iter().map(|n| crate::texts::quoted(n.as_bytes())).collect::<Vec<_>>().join(", ");
        Some(format!("name -> switch ({named}) {{ case {names} -> {} + name.trim(); default -> null; }}", crate::encoded::quoted_text(&several_programs(""))))
    }

    /// [MF] The name `text` of an item, which has no spaces around it, as it is in the cases for programs which are not in others and for
    /// entry points, and whether those of contained programs have a "/" before them: where the letters of the others count or are folded
    /// otherwise, and those of a contained program never count (HRLHLHPDFX02), which is looked for first.
    ///
    /// `by`: what the statement is, and whether a CALL has a phrase for a program which is not there. `shown`: the name for messages.
    fn letters(&self, (by, has_phrase): (By, bool), text: &str, shown: &str, programs: &[usize], shared: &BTreeSet<(String, bool)>) -> (String, bool) {
        use cobaltite_rules::ProgramNames::*;
        let world = self.world;
        let apart = || {
            let inner = programs.iter().filter(|&&i| world.parents[i].is_some()).map(|&i| world.names[i].as_str());
            let inner: BTreeSet<&str> = inner.chain(shared.iter().filter(|(_, is_outer)| !is_outer).map(|(n, _)| n.as_str())).collect();
            match inner.is_empty() {
                true => (text.to_string(), false),
                false => (format!("Cobol.containedApart({text}{})", inner.iter().map(|n| format!(", {}", crate::texts::quoted(n.as_bytes()))).collect::<String>()), true),
            }
        };
        let (key, is_apart) = match self.ir.rules.program_names {
            OuterCase => apart(),
            UpperCaseButSet | LowerCaseButSet if matches!(by, By::Entry | By::Address) => apart(),
            LowerCase if matches!(by, By::Entry | By::Address) => {
                let (key, is_apart) = apart();
                (self.name_of_set(&key, by), is_apart)
            }
            LowerCase | LowerCaseButSet => (format!("Cobol.lowerCase({text})"), false),
            SameCase | IbmLongMixed => (text.to_string(), false),
            AnyCase | UpperCaseButSet | IbmCompat | IbmLongUpper => (format!("Cobol.upperCase({text})"), false),
        };
        let open = self.open_keys(by, is_apart);
        if open.is_empty() {
            return (key, is_apart);
        }
        let groups: String = open.iter().flatten().map(|t| format!(", {}", crate::encoded::quoted_text(t))).collect();
        let key = match by {
            By::Cancel => {
                let classes = (0..world.all.len()).filter(|&i| world.is_open(i)).map(|i| format!("java.util.Map.entry(\"{}\", \"{}\")", open_label(i), world.classes[i]));
                format!("Cobol.Letters.cancel({key}, {shown}, java.util.Map.ofEntries({}){groups})", classes.collect::<Vec<_>>().join(", "))
            }
            By::Entry | By::Address => format!("Cobol.Letters.find({key}, {shown}, true{groups})"),
            By::Call | By::Chain => format!("Cobol.Letters.find({key}, {shown}, {}{groups})", goes_on(false, has_phrase)),
        };
        (key, is_apart)
    }

    /// The names by which a statement finds not the same by each reading of the names without quotation marks: the name, the label of what it
    /// finds as they are written and in capitals, the text of the point, and whether something else than a program answers a CALL of it.
    /// `is_apart`: whether the names of contained programs have a "/" in the cases.
    fn open_keys(&self, by: By, is_apart: bool) -> Vec<[String; 5]> {
        let world = self.world;
        let mut keys = BTreeSet::new();
        for (_, l) in world.all.iter().filter(|(_, l)| l.name_in_capitals.is_some()) {
            keys.extend([Some(&l.name), l.name_in_capitals.as_ref().map(|c| &c.name)].into_iter().flatten().cloned());
        }
        let label = |f: &Finding, key: &str| match *f {
            Finding::Nothing => String::new(),
            Finding::Program(id) if world.is_open(id) => open_label(id),
            Finding::Program(id) if is_apart && world.parents[id].is_some() => format!("/{}", world.names[id]),
            Finding::Program(id) => world.names[id].clone(),
            Finding::Entry(..) => key.to_string(),
            Finding::SeveralPrograms => format!("!{}", several_programs("")),
            Finding::SeveralEntries => format!("!{}", several_entries("")),
        };
        let of = |key: String| {
            let wanted = Wanted { name: &key, in_capitals: None, by, is_dynamic: true };
            // The name in a SET ... TO ENTRY which is compared in two ways is asked before (`name_of_set`).
            let programs: Vec<&ir::Program> = world.all.iter().map(|(_, l)| *l).collect();
            let find = |reading| letters::find_by(&programs, &self.ir.rules, self.id, &wanted, reading, Way::First);
            let look = Look { written: find(Reading::AsWritten), capitals: find(Reading::InCapitals) };
            let doubt = if look.agrees() { String::new() } else { world.doubt(self.id, &wanted, look.doubt().expect("they do not agree"), None, "\u{1}") };
            let answered = if by == By::Call && self.answers(&key) { ANSWERED } else { "" };
            [label(&look.written, &key), label(&look.capitals, &key), doubt, answered.to_string(), key]
        };
        keys.into_iter().map(of).map(|[w, c, doubt, answered, key]| [key, w, c, doubt, answered]).collect()
    }

    /// The name in a SET ... TO ENTRY with NOCASE and FOLD-CALL-NAME"LOWER", which is the point UCA082 where it finds something in one of the
    /// two ways to compare it alone.
    fn name_of_set(&self, key: &str, by: By) -> String {
        let world = self.world;
        let outer = || (0..world.all.len()).filter(|&i| world.parents[i].is_none() && matches!(world.all[i].1.unit, ir::Unit::Program));
        let kind = |l: &ir::Program| if l.rules.program_names == cobaltite_rules::ProgramNames::LowerCase { 'l' } else { 'o' };
        let mut stored: Vec<String> = Vec::new();
        for l in outer().map(|i| world.all[i].1) {
            match &l.name_in_capitals {
                Some(c) => stored.extend([format!("wo:{}", l.name), format!("co:{}", c.name)]),
                None => stored.push(format!("b{}:{}", kind(l), l.name)),
            }
        }
        // ADDRESS OF PROGRAM finds no entry point.
        stored.extend(outer().filter(|_| by == By::Entry).map(|i| world.all[i].1).flat_map(|l| l.entries.iter().map(move |e| format!("b{}:{}", kind(l), e.name))));
        let text = world.ends_with(self.id, &letters::set_text(by, "\u{1}", "\u{2}"));
        let stored: String = stored.iter().map(|n| format!(", {}", crate::encoded::quoted_text(n))).collect();
        format!("Cobol.Letters.ofSet({key}, {}{stored})", crate::encoded::quoted_text(&text))
    }

    /// The object of a program, as this one finds it.
    fn object_of(&self, id: usize) -> String {
        if let Some(invoked) = &self.invoked {
            return invoked.clone();
        }
        match self.world.parents[id] {
            Some(_) => self.fields.programs[&id].clone(),
            None => format!("{}.program", self.world.classes[id]),
        }
    }

    pub fn call_program(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let ends = self.ends.get(&key(&position(s)));
        let found = ends.into_iter().flatten().find_map(|e| match e {
            End::Call { program, arguments, returning, otherwise, letters, .. } => Some((program, arguments, returning, otherwise, letters.as_deref())),
            _ => None,
        });
        let Some((program, arguments, returning, otherwise, letters)) = found else { return unsupported(s) };
        if otherwise.is_some() {
            let phrase = s.child_named("onException").or_else(|| s.child_named("onOverflow"));
            if phrase.is_some_and(|p| !all_named(&p, &["notOnException"]).is_empty()) {
                return self.no("NOT ON EXCEPTION after a DISPLAY");
            }
        }
        let copies = self.operations(s).into_iter().filter_map(|o| match o {
            Operation::Move { from, to } => Some((&to[0], from)),
            _ => None,
        });
        let addresses = self.operations(s).into_iter().filter_map(|o| match o {
            Operation::Point { to, at } if to.len() == 1 => Some((&to[0], at)),
            _ => None,
        });
        let call = Call { copies: copies.collect(), addresses: addresses.collect(), arguments, returning: returning.as_ref() };
        if arguments.iter().any(|a| matches!(a.passing, Passing::Omitted)) {
            // NULL passes a null address too (`null_argument` of the IR).
            return self.no("CALL with OMITTED or NULL, which pass a null address");
        }
        let called = match program {
            Operand::Text(called) => Some(self.name_of_literal(called, "CALL")?),
            _ => None,
        };
        // A routine asks for its arguments itself (`looks_of_routine`), and none of them can be omitted.
        if !called.as_ref().is_some_and(|name| self.world.is_routine(self.id, name)) {
            if let Some(name) = self.passes_on_omittable(arguments) {
                return self.no(passed_on_text(&name));
            }
            self.check_copied(&call)?;
        }
        let called = match (&called, program) {
            (Some(called), _) => called,
            (None, Operand::Item(name)) => return self.call_by_item(s, name, &call),
            _ => return unsupported(s),
        };
        let in_capitals = letters.and_then(|l| l.name_in_capitals.as_ref());
        let wanted = Wanted { name: called, in_capitals, by: By::Call, is_dynamic: !self.ir.calls_statically };
        let look = self.world.look(self.id, &wanted).expect("only the name of a SET ... TO ENTRY is compared in two ways");
        let prototype = letters.and_then(|l| l.prototype.as_ref());
        let named = |reading| wanted.name_by(reading);
        if look.agrees() {
            return self.call_finding(&look.written, called, &call, s, otherwise.is_some(), (prototype, true));
        }
        let found = self.found_label(&look, &wanted, goes_on(self.answers(called), otherwise.is_some()));
        // Two different things: what comes after the CALL is once there.
        if look.written != Finding::Nothing && look.capitals != Finding::Nothing {
            self.method.open(&format!("if ({found}.equals(\"c\"))"));
            let first = self.apart(|t| t.call_finding(&look.capitals, named(Reading::InCapitals), &call, s, otherwise.is_some(), (prototype, false)))?;
            self.method.close(" else {");
            self.method.indent += 1;
            let second = self.apart(|t| t.call_finding(&look.written, named(Reading::AsWritten), &call, s, otherwise.is_some(), (prototype, false)))?;
            self.method.close("");
            let reach = first.or(second);
            return Ok(if matches!(reach, Reach::Yes) { self.phrase(body(s, "notOnException").as_ref()) } else { reach });
        }
        let (finding, own, other) = match look.written == Finding::Nothing {
            true => (&look.capitals, named(Reading::InCapitals), named(Reading::AsWritten)),
            false => (&look.written, named(Reading::AsWritten), named(Reading::InCapitals)),
        };
        self.method.open(&format!("if (!{found}.isEmpty())"));
        let first = self.apart(|t| t.call_finding(finding, own, &call, s, otherwise.is_some(), (prototype, true)))?;
        self.method.close(" else {");
        self.method.indent += 1;
        // By the other reading there is no such program; that it is not among the given ones is not to be told, as it is by this one.
        let notes = self.notes.len();
        let second = self.apart(|t| t.call_finding(&Finding::Nothing, other, &call, s, otherwise.is_some(), (prototype, true)))?;
        let missing = format!("CALL of {other}, which is not among the given programs");
        let added = self.notes.split_off(notes);
        self.notes.extend(added.into_iter().filter(|n| !n.text.starts_with(&missing)));
        self.method.close("");
        Ok(first.or(second))
    }

    /// Code in a block of its own, whose variables are not there after it.
    fn apart<T>(&mut self, of: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let names = self.method.names.clone();
        let made = of(self);
        self.method.names = names;
        made
    }

    /// [MF] Whether something else than a program of the run answers a CALL of this name, which then goes on without one (UCA082).
    fn answers(&self, called: &str) -> bool {
        let answering = cobaltite_description::given::Answering {
            library: self.ir.library,
            // Java refuses one with answers, and has neither IBM MQ nor DL/I.
            description: None,
            has_case: self.ir.rules.program_names.has_case(),
            is_oracle: self.ir.oracle.is_some(),
            is_unit_test: self.world.unit_test,
            has_mq: false,
        };
        self.extension_called(called).is_some() || answering.answers(called)
    }

    /// [MF] What the name in a literal finds, as the run tells it: "w" as it is written, "c" in capitals, or "" for nothing.
    fn found_label(&self, look: &Look, wanted: &Wanted, goes_on: &str) -> String {
        let label = |f: &Finding, own: &str| if *f == Finding::Nothing { String::new() } else { own.to_string() };
        let of = [String::new(), label(&look.written, "w"), label(&look.capitals, "c"), self.world.doubt(self.id, wanted, look.doubt().expect("they do not agree"), None, "\u{1}"), String::new()];
        let of: String = of.iter().map(|t| format!(", {}", crate::encoded::quoted_text(t))).collect();
        format!("Cobol.Letters.find(\"\", {}, {goes_on}{of})", crate::encoded::quoted_text(wanted.name))
    }

    /// A CALL by a literal which finds this. `letters`: a call prototype which counts by one reading alone, and whether NOT ON EXCEPTION is
    /// done here.
    fn call_finding(&mut self, finding: &Finding, called: &str, call: &Call<'a>, s: &Rc<Tree>, has_phrase: bool, letters: (Option<&ir::CallPrototype>, bool)) -> Result<Reach> {
        let (prototype, is_whole) = letters;
        if let Some(p) = prototype.filter(|_| matches!(finding, Finding::Program(_) | Finding::Entry(..)) || *finding == Finding::Nothing && self.answers(called)) {
            let wanted = Wanted { name: called, in_capitals: None, by: By::Call, is_dynamic: !self.ir.calls_statically };
            let text = self.world.doubt(self.id, &wanted, Doubt::Prototype(p.counts), Some((&p.name, &p.in_capitals)), called);
            let not_yet = letters::without_prototype(called, &p.name, &p.in_capitals, p.counts);
            let [text, not_yet] = [text, not_yet].map(|t| crate::encoded::quoted_text(&t));
            self.method.line(format!("Cobol.Letters.prototype({}, {text}, {not_yet});", p.counts == Reading::InCapitals));
        }
        let id = match *finding {
            Finding::Program(id) => id,
            Finding::SeveralPrograms => return Ok(self.ends_here(&several_programs(called))),
            Finding::SeveralEntries => return Ok(self.ends_here(&several_entries(called))),
            Finding::Entry(id, k) => {
                self.call_entry(id, k, call)?;
                return Ok(if is_whole { self.phrase(body(s, "notOnException").as_ref()) } else { Reach::Yes });
            }
            Finding::Nothing => return self.call_missing(called, call, s, (has_phrase, is_whole)),
        };
        self.calls_own(id);
        self.call_known(id, call, s, (has_phrase, is_whole))
    }

    /// [MF] Notes that a CALL finds the program by its own name, if its file has another one.
    fn calls_own(&mut self, id: usize) {
        self.no_other(id, "CALL");
        if self.world.has_file(id) {
            self.method.line(format!("Cobol.LoadedAs.calls(\"{}\", {});", self.world.classes[id], self.world.two_names(self.id, id, "CALL", ByName::Own)));
        }
    }

    fn no_other(&mut self, id: usize, verb: &str) {
        for line in self.world.no_other(id, verb) {
            self.method.line(line);
        }
    }

    /// [MF] Notes that a CALL finds the program by the name of its file.
    fn calls_file(&mut self, id: usize) {
        self.method.line(format!("Cobol.LoadedAs.callsFile(\"{}\", {});", self.world.classes[id], self.world.two_names(self.id, id, "CALL", ByName::File)));
    }

    /// A CALL by a literal of a program which is found. `has_phrase`: it has ON EXCEPTION; `is_whole`: NOT ON EXCEPTION is done here.
    fn call_known(&mut self, id: usize, call: &Call<'a>, s: &Rc<Tree>, (has_phrase, is_whole): (bool, bool)) -> Result<Reach> {
        let name = &self.world.names[id];
        if has_phrase && !self.world.is_open(id) {
            self.note(format!("what to do if {name} cannot be called is left out, as it is always there"));
        }
        if let Some(why) = self.cannot_miss(id, call.arguments.len()) {
            return self.no(format!("CALL of {name} {why}"));
        }
        if self.not_passed(id, call.arguments, call.returning).is_none() && !self.is_as_in_header(id, call) {
            return self.no(format!("CALL of {name} with BY VALUE or RETURNING where its header has something else"));
        }
        self.called_as(id, !self.ir.calls_statically);
        self.call_one(id, call)?;
        Ok(if is_whole { self.phrase(body(s, "notOnException").as_ref()) } else { Reach::Yes })
    }

    /// A CALL by a literal of a name which no program and no entry point has.
    fn call_missing(&mut self, called: &str, call: &Call<'a>, s: &Rc<Tree>, phrases: (bool, bool)) -> Result<Reach> {
        let (arguments, returning) = (call.arguments, call.returning);
        // [MF] The name of a class extension is that of its file, which CLASS-CONTROL gives (17.3).
        if let Some(k) = self.extension_called(called) {
            if !arguments.is_empty() || returning.is_some() {
                return self.no(self.extension_call_text(k));
            }
            self.method.line(format!("Cobol.Objects.register({}.KIND);", self.world.classes[k]));
            return Ok(self.phrase(body(s, "notOnException").as_ref()));
        }
        // [MF] A routine of the run-time library which is executed (`library.rs`).
        if let Some(e) = libraries::executed(self.ir.library, called) {
            self.call_library(e, call)?;
            return Ok(self.phrase(body(s, "notOnException").as_ref()));
        }
        // [MF] A unit test routine of the Micro Focus Unit Testing Framework, as in the
        // interpreter after a class extension.
        if let Some(routine) = cobaltite_runtime::unit_test::routine(called) {
            let reach = self.call_unit_routine(routine, call)?;
            return Ok(if matches!(reach, Reach::Yes) { self.phrase(body(s, "notOnException").as_ref()) } else { reach });
        }
        // A routine of the SQLLIB of Pro*COBOL, as `call_oracle` of the interpreter.
        if let Some(routine) = crate::sql::sqllib_named(self.ir, called) {
            if let Some(text) = self.returning_from(&routine, returning) {
                self.method.line(format!("throw new IllegalStateException({});", crate::encoded::quoted_text(&text)));
                return Ok(Reach::No);
            }
            self.sqllib(&routine, call)?;
            return Ok(self.phrase(body(s, "notOnException").as_ref()));
        }
        // [MF] The program whose file has the name, before anything looks at the arguments.
        match self.world.by_file(self.id, called, !self.ir.calls_statically) {
            Ok(None) => self.not_given(called, s, call),
            Ok(Some(id)) => {
                self.calls_file(id);
                self.call_known(id, call, s, phrases)
            }
            Err(text) => Ok(self.ends_here(&text)),
        }
    }

    /// [MF] A CALL by the name in an item, `shown`, which nothing else has: each program whose file can have it, `here` those which can be called.
    /// Leaves a block open for a name which no file has; gives whether any file is there and whether a branch calls a program (so the switch can complete).
    fn open_files(&mut self, here: &[usize], shown: &str, call: &Call) -> Result<(bool, bool)> {
        let world = self.world;
        let all = world.with_files(self.id);
        let mut comes_back = false;
        for (n, &id) in all.iter().enumerate() {
            let test = world.is_file(self.id, id, shown);
            if n > 0 {
                self.method.close(&format!(" else if ({test}) {{"));
                self.method.indent += 1;
            } else {
                self.method.open(&format!("if ({test})"));
            }
            if world.is_file_shared(self.id, &all, id) {
                let text = crate::encoded::quoted_text(&several_programs(""));
                self.method.line(format!("if (true) {{\n    throw new IllegalStateException({text} + {shown});\n}}"));
            } else if !here.contains(&id) {
                self.method.line(format!("if (true) {{\n    throw new IllegalStateException({shown} + \" cannot be called here\");\n}}"));
            } else {
                self.calls_file(id);
                self.called_as(id, true);
                let names = self.method.names.clone();
                self.by_item = true;
                let called = self.call_one(id, call);
                self.by_item = false;
                called?;
                self.method.names = names;
                comes_back = true;
            }
        }
        if !all.is_empty() {
            self.method.close(" else {");
            self.method.indent += 1;
        }
        Ok((!all.is_empty(), comes_back))
    }

    /// [MF] For "invoke" of an entryCallback: the program which it finds by its own name is there by that, and else the one whose file has the name.
    /// "active" and "finalize" ask by the own name alone.
    pub(crate) fn files_called_back(&mut self) -> Option<String> {
        let world = self.world;
        let all = world.with_files(self.id);
        let noted: Vec<usize> = (0..world.all.len()).filter(|&i| all.contains(&i) || world.is_noted(i) && !world.has_file(i)).collect();
        if noted.is_empty() {
            return None;
        }
        let (name, found, message) = (self.method.names.add("name"), self.method.names.add("found"), self.method.names.add("message"));
        let own = |&i: &usize| {
            let mut lines = world.no_other(i, "CALL");
            if world.has_file(i) {
                lines.push(format!("Cobol.LoadedAs.calls(\"{}\", {});", world.classes[i], world.two_names(self.id, i, "CALL", ByName::Own)));
            }
            format!("if ({found} == {}) {{ {} }} ", self.object_of(i), lines.join(" "))
        };
        let file = |&i: &usize| {
            let test = world.is_file(self.id, i, &message);
            match world.is_file_shared(self.id, &all, i) {
                true => format!("if ({test}) throw new IllegalStateException({} + {message}.trim()); ", crate::encoded::quoted_text(&several_programs(""))),
                false => format!("if ({test}) {{ Cobol.LoadedAs.callsFile(\"{}\", {}); return {}; }} ", world.classes[i], world.two_names(self.id, i, "CALL", ByName::File), self.object_of(i)),
            }
        };
        Some(format!("({name}, {found}) -> {{ String {message} = Cobol.Objects.textOfUtf8({name}); if ({found} != null) {{ {}return {found}; }} {}return null; }}", noted.iter().map(own).collect::<String>(), all.iter().map(file).collect::<String>()))
    }

    /// A CALL which ends the run when it is executed, whatever its phrases are.
    fn ends_here(&mut self, text: &str) -> Reach {
        self.method.line(format!("throw new IllegalStateException({});", crate::encoded::quoted_text(text)));
        Reach::No
    }

    /// The same where javac has to take the statements after it for reachable.
    fn may_end_here(&mut self, text: &str) {
        self.method.line(format!("if (true) {{\n    throw new IllegalStateException({});\n}}", crate::encoded::quoted_text(text)));
    }

    /// The case of a `switch` for these names in an item, each of which several programs or entry points have, as `several`
    /// tells: it ends the run. `shown` has the name.
    fn case_of_several(&mut self, names: Vec<String>, several: fn(&str) -> String, shown: &str) {
        if !names.is_empty() {
            let text = crate::encoded::quoted_text(&several(""));
            self.method.line(format!("case {} -> throw new IllegalStateException({text} + {shown});", cases(names)));
        }
    }

    /// Why the CALL of a routine of the run-time system ends the run, if an item is after its RETURNING, for which it has
    /// no value: the point UCA040, as in the interpreter. If a level accepts it, the item keeps its value, and the runtime
    /// tells the warning when the run ends.
    pub(crate) fn returning_from(&mut self, routine: &str, returning: Option<&Returning>) -> Option<String> {
        let Some(Returning::Item(to)) = returning else { return None };
        match cobaltite_description::services::returning_from(routine, &to.name, &self.ir.unspecified) {
            Err(text) => Some(text),
            Ok(notice) => {
                self.method.line(format!("Cobol.noted({});", crate::encoded::quoted_text(&notice.text)));
                None
            }
        }
    }

    /// Before a CALL of a name which no program has: the items which it gives are checked, as `check_known` of the
    /// interpreter does.
    fn check_given(&mut self, called: &str, call: &Call<'a>) -> Result<()> {
        // A copy BY CONTENT has the bytes of what it copies; one of a literal is known.
        let given: Vec<&Place> = call
            .arguments
            .iter()
            .filter(|a| !matches!(a.passing, Passing::Omitted))
            .filter_map(|a| match call.copy_of(&a.place) {
                Some(Operand::Item(p)) => Some(p),
                Some(_) => None,
                None => Some(&a.place),
            })
            .collect();
        given.into_iter().try_for_each(|place| self.known_argument(called, place))
    }

    /// Ends the run if a byte of this argument is not known.
    pub(crate) fn known_argument(&mut self, called: &str, place: &Place) -> Result<()> {
        if self.tracks_unknown() {
            for line in self.known_places(&[place], crate::looks::Form::Before)? {
                self.method.line(line);
            }
        }
        let Some(item) = place.item.filter(|_| self.has_sql()) else { return Ok(()) };
        // Only the items of a `Cobol.Area` can have bytes which are not known, as EXEC SQL marks those.
        if self.is_viewed(item) {
            return self.look_at_marks(item, place);
        }
        self.check_no_member_inside(called, place)
    }

    /// Refuses an argument which is no `Cobol.Area` and has one inside, which EXEC SQL can leave unknown.
    pub(crate) fn check_no_member_inside(&self, called: &str, place: &Place) -> Result<()> {
        match place.item.is_some_and(|item| self.has_member_inside(item)) {
            true => self.no(format!("CALL of {called}, which is not among the given programs, with {}, which has items which EXEC SQL can leave unknown", place.name)),
            false => Ok(()),
        }
    }

    /// A CALL of a program which is not among those translated together does what it does in the
    /// interpreter when no description of the input tells of the program (`call` of cobaltite-interp):
    /// the items which it gives are checked first, as `check_known` there, since one whose bytes are not
    /// known (a parameter which the description of the input tells only in part, or what EXEC SQL left)
    /// ends the run; then the phrase ON EXCEPTION or ON OVERFLOW is done, or else the run ends with
    /// "there is no program". The calls of IMS (CBLTDLI, AIBTDLI) and of IBM MQ (MQ...), which the interpreter makes
    /// with a description of the input, are refused, as Java makes neither.
    fn not_given(&mut self, called: &str, s: &Rc<Tree>, call: &Call<'a>) -> Result<Reach> {
        let upper = called.trim().to_ascii_uppercase();
        if matches!(upper.as_str(), "CBLTDLI" | "AIBTDLI") || upper.starts_with("MQ") {
            let text = format!("CALL of {called}, which is not among the given programs");
            // [MF] A program has the name by the other reading of UCA082, so only a run with a description, which could answer it, ends here.
            let is_given = self.world.findings(self.id, By::Call, called, None, !self.ir.calls_statically).iter().any(|f| *f != Finding::Nothing);
            if !is_given {
                return self.no(text);
            }
            let text = crate::encoded::quoted_text(&format!("not supported in Java: {text}"));
            self.method.line(format!("if (CobolDescription.given()) throw new IllegalStateException({text});"));
        }
        self.check_given(called, call)?;
        // A routine of the library which Cobaltite does not have ends the run, also with ON EXCEPTION (`lacks_routine`).
        if let Some(text) = self.lacks_routine(called, "CALL") {
            self.method.line(format!("throw new IllegalStateException({});", crate::encoded::quoted_text(&text)));
            return Ok(Reach::No);
        }
        // With a description of the input the interpreter looks there next (`call_described`), and ends the run if
        // nothing there tells of the program (`Calls::next` of cobaltite-description, given.rs), also with ON
        // EXCEPTION; Java refuses a description which tells of calls (`calls`), and main reads one whenever it is given.
        let text = crate::encoded::quoted_text(&format!("there is no program {called:?}, and nothing about it in the description of the input"));
        self.method.line(format!("if (CobolDescription.given()) throw new IllegalStateException({text});"));
        self.note(format!(
            "CALL of {called}, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it"
        ));
        let other = body(s, "onException").or_else(|| body(s, "onOverflow"));
        if other.is_some() {
            return Ok(self.phrase(other.as_ref()));
        }
        let text = crate::encoded::quoted_text(&cobaltite_runtime::statements::no_program(called));
        self.method.line(format!("throw Cobol.error(new IllegalStateException({text}));"));
        Ok(Reach::No)
    }

    /// Why the run ends at a CALL or SET ... TO ENTRY of a name which no program has, as `lacks_routine` of the interpreter,
    /// with what helps in Java.
    fn lacks_routine(&self, name: &str, statement: &str) -> Option<String> {
        let is_given = self.world.all.iter().any(|(_, l)| matches!(l.unit, ir::Unit::Program) && l.name == name);
        libraries::refused(self.ir.library, name, statement, is_given, libraries::Way::Java)
    }

    /// The line which does that for a name in an item, if the dialect has a library.
    fn refuses_routine(&self, called: &str, statement: &str) -> Option<String> {
        let library = self.ir.library.filter(|l| matches!(l, Library::MicroFocus | Library::GnuCobol | Library::Ibm))?;
        // Only GnuCOBOL has a routine before a program of the user, which the text says then.
        let given = self.world.all.iter().filter(|(_, l)| library == Library::GnuCobol && matches!(l.unit, ir::Unit::Program));
        let given: String = given.map(|(_, l)| format!(", {}", crate::encoded::quoted_text(&l.name))).collect();
        Some(format!("CobolLibrary.refuse(\"{}\", {called}, \"{statement}\"{given});", library.kind()))
    }

    /// Whether an item of a `Cobol.Area` is in this one, which is not in one itself.
    fn has_member_inside(&self, item: ItemId) -> bool {
        self.program.items[item].children.iter().any(|&c| self.fields.areas.is_member(c) || self.has_member_inside(c))
    }

    /// WHENEVER ... DO CALL of Pro*COBOL: the CALL which ends the block of the statement, with
    /// what it does BY CONTENT in the operations of the block before it.
    pub(crate) fn call_action(&mut self, action: &'a ir::Block, end: &'a End) -> Result<()> {
        let End::Call { program, arguments, returning, .. } = end else { return self.no("WHENEVER ... DO CALL") };
        let copies: Vec<(&'a Place, &'a Operand)> = action
            .operations
            .iter()
            .filter_map(|(o, _)| match o {
                Operation::Move { from, to } => to.first().map(|to| (to, from)),
                _ => None,
            })
            .collect();
        let addresses: Vec<(&'a Place, &'a ir::Address)> = action
            .operations
            .iter()
            .filter_map(|(o, _)| match o {
                Operation::Point { to, at } if to.len() == 1 => to.first().map(|to| (to, at)),
                _ => None,
            })
            .collect();
        let call = Call { copies, addresses, arguments, returning: returning.as_ref() };
        let Operand::Text(called) = program else { return self.no("WHENEVER ... DO CALL of a program whose name is in an item") };
        self.check_copied(&call)?;
        let called = &self.name_of_literal(called, "CALL")?;
        let wanted = Wanted { name: called, in_capitals: None, by: By::Call, is_dynamic: !self.ir.calls_statically };
        let look = self.world.look(self.id, &wanted).expect("only the name of a SET ... TO ENTRY is compared in two ways");
        // [MF] Such a CALL has no phrase, so it settles the reading which finds the program, or ends the run (UCA082).
        if !look.agrees() {
            let found = self.found_label(&look, &wanted, goes_on(self.answers(called), false));
            self.method.open(&format!("switch ({found})"));
            self.method.switches += 1;
            for (label, finding) in [("w", &look.written), ("c", &look.capitals)] {
                if *finding != Finding::Nothing {
                    self.method.open(&format!("case \"{label}\" ->"));
                    self.apart(|t| match *finding {
                        Finding::Program(id) => t.call_action_of(id, &call),
                        Finding::SeveralPrograms => {
                            t.may_end_here(&several_programs(called));
                            Ok(())
                        }
                        // As where both readings find it.
                        _ => t.no(format!("CALL of {called}, which is not among the given programs")),
                    })?;
                    self.method.close("");
                }
            }
            let none = crate::encoded::quoted_text(&cobaltite_runtime::statements::no_program(called));
            self.method.line(format!("default -> throw Cobol.error(new IllegalStateException({none}));"));
            self.method.switches -= 1;
            self.method.close("");
            return Ok(());
        }
        let found = match look.one() {
            Some(&Finding::Program(id)) => Some(id),
            Some(Finding::SeveralPrograms) => {
                self.may_end_here(&several_programs(called));
                return Ok(());
            }
            _ => None,
        };
        let Some(id) = found else {
            // [MF] The routine of the library ends the run when the action is done: before the file.
            if let Some(text) = self.lacks_routine(called, "CALL") {
                self.may_end_here(&text);
                return Ok(());
            }
            // [MF] The program whose file has the name, as for a CALL.
            match self.world.by_file(self.id, called, !self.ir.calls_statically) {
                Ok(Some(id)) => {
                    self.calls_file(id);
                    return self.call_action_of(id, &call);
                }
                Ok(None) => {}
                Err(text) => {
                    self.may_end_here(&text);
                    return Ok(());
                }
            }
            return self.no(format!("CALL of {called}, which is not among the given programs"));
        };
        self.calls_own(id);
        self.call_action_of(id, &call)
    }

    fn call_action_of(&mut self, id: usize, call: &Call<'a>) -> Result<()> {
        let name = &self.world.names[id];
        if let Some(why) = self.cannot_miss(id, call.arguments.len()) {
            return self.no(format!("CALL of {name} {why}"));
        }
        if !self.is_as_in_header(id, call) {
            return self.no(format!("CALL of {name} with BY VALUE or RETURNING where its header has something else"));
        }
        self.called_as(id, !self.ir.calls_statically);
        self.call_one(id, call)
    }

    /// [MF] A CALL of an entry point of an ENTRY statement, which the look found as the
    /// interpreter finds it: only after the program itself was called, and not after a CANCEL since,
    /// which makes a new object (HRPGRHPROG03 of Visual COBOL 11.0). As in the interpreter, the
    /// items after USING of the CALL are not given to the program.
    fn call_entry(&mut self, id: usize, k: usize, call: &Call) -> Result<()> {
        let name = self.world.names[id].clone();
        let entry = self.world.all[id].1.entries[k].name.clone();
        if id == self.id || self.world.reached[id].contains(&self.id) {
            return self.no(format!("{name} can be called again before it came back"));
        }
        if let Some(why) = self.cannot_miss(id, 0) {
            return self.no(format!("CALL of the entry point {entry} of {name} {why}"));
        }
        let call = Call { copies: Vec::new(), addresses: Vec::new(), arguments: &[], returning: call.returning };
        if !self.is_as_in_header(id, &call) {
            return self.no(format!("CALL of the entry point {entry} with RETURNING where the header of {name} has something else"));
        }
        let object = self.object_of(id);
        let text = crate::encoded::quoted_text(&cobaltite_runtime::programs::entry_before_program(&entry, &name));
        self.method.line(format!("if (!{object}.isCalled) {{\n    throw new IllegalStateException({text});\n}}"));
        self.entering = Some(k);
        self.call_one(id, &call)
    }

    /// GIVING of GOBACK or EXIT PROGRAM, for Micro Focus: the system area gets a number, which
    /// the program which called gets after GIVING of its CALL or in its RETURN-CODE, and the
    /// system if this program runs first (HRLHLHPDF804, HRLHLHPDF907). EXIT PROGRAM goes on
    /// in a program which was not called.
    pub fn give_back(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let (is_exit, is_stop) = (s.is_node_named("exitStatement"), s.is_node_named("stopStatement"));
        let ends = self.ends.get(&key(&position(s)));
        let given = ends.into_iter().flatten().find_map(|e| match e {
            End::Leave { given: Some(g), .. } | End::Stop { given: Some(g) } => Some(g.clone()),
            _ => None,
        });
        let Some(given) = given else { return unsupported(s) };
        if self.goes_on(s) {
            return Ok(Reach::Yes);
        }
        if matches!(&*given.kind, Kind::Object) {
            return self.no(format!("GIVING of {}, an object reference, which has no bytes in Java", given.name));
        }
        // [MF] The records at the addresses in the pointers which the operand dereferences.
        for o in self.operations(s) {
            if let Operation::Point { to, at } = o {
                if to.iter().any(|t| self.based_at(t).is_some()) {
                    self.point(to, at)?;
                }
            }
        }
        // What the IR asks before it takes the item, of a length or of characters which are only known now, each with its text
        // in the operations, in this order; and the text of an end which is always reached.
        let mut texts = self.operations(s).into_iter().filter_map(|o| if let Operation::Fail(text) = o { Some(text.clone()) } else { None });
        let conditions: Vec<ir::Condition> = self.ends.get(&key(&position(s))).into_iter().flatten().filter_map(|e| if let End::Branch { condition, .. } = e { Some(condition.clone()) } else { None }).collect();
        for condition in conditions.iter().filter(|c| of_called(c).is_none()) {
            let Some(text) = texts.next() else { return unsupported(s) };
            let test = self.test(condition, false)?.code;
            self.method.line(format!("if ({test}) Cobol.fail({});", crate::encoded::quoted_text(&text)));
        }
        if let Some(text) = texts.next() {
            self.method.line(format!("throw new IllegalStateException({});", crate::encoded::quoted_text(&text)));
            return Ok(Reach::No);
        }
        // The status of the run is what a MOVE gives, a caller gets the bytes.
        let moved = self.operations(s).into_iter().find_map(|o| match o {
            Operation::Move { from: Operand::Item(_), to } if matches!(to[..], [Place { ref kind, .. }] if matches!(**kind, Kind::Number(_))) => Some(to[0].clone()),
            _ => None,
        });
        let from = self.operations(s).into_iter().find_map(|o| match o {
            Operation::Move { from, .. } => Some(from.clone()),
            _ => None,
        });
        let address = self.operations(s).into_iter().find_map(|o| match o {
            Operation::Point { to, at } if to.iter().all(|t| self.based_at(t).is_none()) => Some(at.clone()),
            _ => None,
        });
        // And whether it is an int in Java already.
        let (value, is_int) = match from {
            // GIVING ADDRESS OF: the area has the address, if it fits.
            None if address.is_some() => {
                let value = self.pointer_value(address.as_ref().expect("it is there"))?;
                match given.size < 8 {
                    true => (format!("(int) Cobol.fitted({value}, {}, {})", given.size, crate::encoded::quoted_text(&given.name)), true),
                    false => (value, false),
                }
            }
            Some(Operand::Number(n, _)) => match n.to_integer() {
                Some(n) => (format!("{n}L"), false),
                None => return unsupported(s),
            },
            Some(from @ Operand::Item(_)) if moved.is_some() => {
                let area = moved.expect("it is there");
                // A group is moved by its bytes, which are COMP-5.
                let group = match &from {
                    Operand::Item(p) if p.part.is_none() && p.item.is_some_and(|i| self.program.items[i].is_group() || self.program.items[i].renames.is_some_and(|(first, last)| first != last || self.program.items[first].is_group())) => Some(p),
                    _ => None,
                };
                if let Some(p) = group {
                    let bytes = self.bytes_of(&Place { kind: Rc::new(Kind::Text), ..p.clone() })?.full;
                    let cast = match p.size {
                        2 => "(short) ",
                        4 => "(int) ",
                        _ if given.size < 8 => "(int) ",
                        _ => "",
                    };
                    return self.end_giving(&given, format!("{cast}Cobol.pointerOf({bytes}, {})", self.ir.rules.is_little_endian), !cast.is_empty(), is_exit, is_stop);
                }
                let n = self.numeric(&from)?;
                let is_int = given.size < 8 || n.kind == Type::Int && n.scale == 0;
                (self.stored_any(n, &area, false)?, is_int)
            }
            // The address in an item of USAGE POINTER.
            Some(Operand::Item(p)) if matches!(*given.kind, Kind::Pointer(_)) => {
                let value = self.pointer_value(&Address::In(Place { kind: given.kind.clone(), ..p.clone() }))?;
                match given.size < 8 {
                    true => (format!("(int) ({value})"), true),
                    false => (value, false),
                }
            }
            Some(Operand::Item(p)) => {
                // The item has the bytes of the area.
                let item = Place { kind: given.kind.clone(), ..p.clone() };
                let v = match is_comp_5(&item, self.ir.rules.is_little_endian) {
                    true => Some(self.number(&ir::Expression::Item(item.clone()))?),
                    false => None,
                };
                // Not that of `item`, which with reference modification is the size of the whole item.
                match (v, given.size) {
                    // An int becomes a long as it is.
                    (Some(v), _) if v.kind == Type::Int || v.kind == Type::Long && given.size == 8 => (v.code, v.kind == Type::Int),
                    (Some(v), 4) if v.kind == Type::Long => (format!("(int) {}", v.at(UNARY)), true),
                    // Others by their bytes, as COMP-5 of the size of the area would have them.
                    _ => {
                        let mut bytes = self.bytes_of(&p)?.full;
                        let little = self.ir.rules.is_little_endian;
                        // An alphanumeric item shorter than the area is at its start (HRLHLHPDF907).
                        let size = area_of(self.ir).unwrap_or(given.size);
                        if given.size < size {
                            bytes = format!("{bytes} + \"\\0\".repeat({})", size - given.size);
                        }
                        match size {
                            4 => (format!("(int) Cobol.pointerOf({bytes}, {little})"), true),
                            _ => (format!("Cobol.pointerOf({bytes}, {little})"), false),
                        }
                    }
                }
            }
            _ => return self.no("GIVING of an address"),
        };
        self.end_giving(&given, value, is_int, is_exit, is_stop)
    }

    /// The end of a statement with GIVING whose value is known: of the run, or of this program. `is_int`: the value is an int in Java.
    fn end_giving(&mut self, given: &Place, value: String, is_int: bool, is_exit: bool, is_stop: bool) -> Result<Reach> {
        if is_stop {
            // The system gets the low 4 bytes of the area, whichever program ends the run.
            let value = if is_int { value } else { format!("(int) ({value})") };
            self.method.line(format!("throw new Cobol.StopRun({value});"));
            return Ok(Reach::No);
        }
        self.method.line(format!("givenArea = {value};"));
        self.method.line(format!("givenKind = \"{}\";", kind_given(self.ir, given)));
        // What it is, for the message when the item after RETURNING of the CALL does not have its type and usage.
        self.method.line(format!("givenName = {};", crate::encoded::quoted_text(&given.name)));
        self.method.line("isGiven = true;");
        if self.is_called() {
            if is_exit {
                self.close_on_exit();
            }
            return Ok(self.go_back());
        }
        if !self.units[self.method.unit].is_last {
            self.method.line("throw new Cobol.StopRun((int) systemArea());");
            return Ok(Reach::No);
        }
        Ok(self.end_run())
    }

    /// Whether ON EXCEPTION of a CALL can be done: the name of the program is in an item, or nothing given has the name in the
    /// literal, as `call` finds it, which then does the phrase (`not_given`).
    pub(crate) fn can_miss_program(&self, s: &Rc<Tree>) -> bool {
        let is_dynamic = !self.ir.calls_statically;
        let is_given = |called: &str, in_capitals: Option<&InCapitals>| {
            !self.world.findings(self.id, By::Call, called, in_capitals, is_dynamic).contains(&Finding::Nothing)
                || self.extension_called(called).is_some()
                || cobaltite_runtime::unit_test::routine(called).is_some()
                || crate::sql::sqllib_named(self.ir, called).is_some()
        };
        let ends = self.ends.get(&key(&position(s)));
        ends.into_iter().flatten().any(|e| match e {
            End::Call { program: Operand::Item(_), .. } => true,
            End::Call { program: Operand::Text(called), letters, .. } => {
                let in_capitals = letters.as_ref().and_then(|l| l.name_in_capitals.as_ref());
                self.name_of_literal(called, "CALL").is_ok_and(|called| !is_given(&called, in_capitals))
            }
            _ => false,
        })
    }

    /// Up to which parameter a program uses them: a CALL with fewer arguments gives it less than it uses. Without an
    /// argument, a parameter whose address it uses has none, which is no such use.
    pub(crate) fn needed(&self, id: usize) -> usize {
        let to = &self.interfaces[id];
        let is_based = |p: &Parameter| to.ir.based_with(p.item).is_some_and(|b| b.parameter.is_some());
        // [MF] One which is not in the LINKAGE SECTION is given its value only by a CALL of the program itself, see `call_one`.
        let is_needed = |n: &usize| {
            let p = &to.parameters[*n];
            p.name.is_some() && !is_based(p) && !crate::sharing::is_copied(to.ir, *n)
        };
        (0..to.parameters.len()).rev().find(is_needed).map_or(0, |n| n + 1)
    }

    /// Why the run ends when the CALL is made, as in the interpreter, and nothing of it is done: an argument is not passed as the header has
    /// its parameter, BY VALUE or not, or is not described as it (HRLHLHPDF804).
    /// With the number of that argument: those after it are not looked at.
    pub(crate) fn not_passed(&self, id: usize, arguments: &[ir::Argument], returning: Option<&Returning>) -> Option<(usize, String)> {
        let (rule, to) = (self.ir.rules.by_value, self.interfaces[id].ir);
        // What the RETURNING of both does not fit in comes first. A length which is only known when the program is executed is checked then, see
        // `settled_part`.
        let length = match returning {
            Some(Returning::Item(a)) if a.known_size().is_none() => cobaltite_ir::given_size(rule, to).ok().flatten(),
            _ => None,
        };
        cobaltite_ir::check_returning(rule, to, returning, length).ok()?;
        let mut arguments = arguments.iter().take(to.parameters.len()).enumerate();
        arguments.find_map(|(i, a)| cobaltite_ir::passed(rule, to, &to.by_value, i, a, !matches!(a.passing, Passing::Omitted)).err().map(|text| (i, text)))
    }

    /// Whether a program can be called with these items, or ends the run when it is. [MF] How much there is behind a part which can go
    /// beyond its item is looked at when the program is called (`Cobol.shareFrom`).
    fn fits(&self, id: usize, call: &Call) -> bool {
        let is_beyond = |a: &Place| a.part.as_ref().is_some_and(|part| part.can_leave_item);
        let parameters = self.interfaces[id].parameters.iter();
        self.cannot_miss(id, call.arguments.len()).is_none()
            && (self.not_passed(id, call.arguments, call.returning).is_some()
                || self.is_as_in_header(id, call) && parameters.zip(call.arguments).all(|(p, a)| p.name.is_none() || p.size <= a.place.size || is_beyond(&a.place)))
    }

    /// Whether both have the same arguments BY VALUE, and the same after RETURNING.
    pub(crate) fn is_as_in_header(&self, id: usize, call: &Call) -> bool {
        let there = self.interfaces[id].ir;
        let mut by_value = call.arguments.iter().zip(&there.by_value);
        // For Micro Focus the item after GIVING gets the system area, as COMP-5 of its size.
        let area = area_of(there).filter(|_| self.ir.rules.by_value == ByValue::SystemArea);
        if let (Some(size), Some(Returning::Item(to))) = (area, call.returning) {
            // Its type and usage are checked when the program comes back, as the interpreter does.
            // A length which is only known when the program is executed is checked then, see `settled_part`.
            let fits = to.known_size().is_none_or(|own| own == size || cobaltite_ir::check_returning(ByValue::SystemArea, there, call.returning, None).is_ok());
            return fits && by_value.all(|(a, p)| matches!(a.passing, Passing::Value(_)) == p.is_some());
        }
        let returns_the_same = match (call.returning, &there.returning) {
            (Some(Returning::Item(to)), Some(from)) => to.known_size().is_none_or(|own| own == from.size) && to.kind == from.kind,
            (Some(Returning::Nothing), _) => true,
            // For GnuCOBOL what is after RETURNING gets the RETURN-CODE of the program.
            (Some(Returning::Item(_)), None) => self.ir.rules.passes_integers(),
            (to, from) => to.is_some() == from.is_some(),
        };
        returns_the_same && by_value.all(|(a, p)| matches!(a.passing, Passing::Value(_)) == p.is_some())
    }

    /// A `switch` with all programs whose name the item can have.
    fn call_by_item(&mut self, s: &Rc<Tree>, name: &Place, call: &Call) -> Result<Reach> {
        let other = body(s, "onException").or_else(|| body(s, "onOverflow"));
        if other.is_some() && s.has_child("notOnException") {
            return self.no("CALL of a program whose name is in an item, with both ON EXCEPTION and NOT ON EXCEPTION");
        }
        let names = &self.world.names;
        let is_pointer = is_pointer(name);
        let seen = if is_pointer { self.world.with_addresses() } else { self.world.seen_from(self.id, By::Call) };
        let seen_all = seen.clone();
        let (here, not_here): (Vec<usize>, Vec<usize>) =
            seen.into_iter().partition(|i| self.world.by_item[self.id].contains(i) && self.fits(*i, call));
        // [MF] Those by the names of their files: a copy of another program has no case of its own.
        let with_files = self.world.with_files(self.id).into_iter().filter(|i| self.world.by_item[self.id].contains(i) && self.fits(*i, call)).collect::<Vec<_>>();
        let all = |of: &[usize]| of.iter().map(|&i| names[i].as_str()).collect::<Vec<_>>();
        let mut note = format!("this can call {}", if here.is_empty() { "nothing".into() } else { all(&here).join(", ") });
        if not_here.iter().any(|&i| !self.world.is_in(self.id, i)) {
            note += &format!("; {} cannot be called from here, or need other items", all(&not_here).join(", "));
        }
        self.note(note + ". Programs which were not given are not found");

        // Through a pointer: the program which has that address.
        let text = match is_pointer {
            true => crate::encoded::quoted_text(&name.name),
            false => self.text_of(name)?.code,
        };
        // The name which the item has, as messages tell it.
        let mut shown = text.clone();
        // Those which several programs have: a pointer cannot have the address of one of them.
        let mut shared = Vec::new();
        let (named, label): (String, Box<dyn Fn(usize) -> String + 'a>) = match is_pointer {
            true => {
                let classes = &self.world.classes;
                (format!("Cobol.Addresses.called({}, {text})", self.path(name)?), Box::new(move |i| classes[i].clone()))
            }
            false => {
                let (named, label, several, called) = self.as_called((By::Call, other.is_some()), &text, &name.name, &seen_all, self.world.names_shared(self.id, By::Call))?;
                shown = called;
                shared = several;
                (named, Box::new(label))
            }
        };
        // A program in another one has no address.
        let here: Vec<usize> = here.into_iter().filter(|&i| !is_pointer || self.world.parents[i].is_none()).collect();
        // Whether a program can come back: else javac wants nothing after a `switch` whose cases all end elsewhere.
        let mut comes_back = !here.is_empty();
        self.method.open(&format!("switch ({named})"));
        self.method.switches += 1;
        for &id in &here {
            self.method.open(&format!("case \"{}\" ->", label(id)));
            // Each has its own variables.
            let names = self.method.names.clone();
            // Through a pointer it was found already.
            if !is_pointer {
                self.calls_own(id);
                self.called_as(id, true);
            } else if self.world.has_file(id) {
                self.method.line(format!("Cobol.LoadedAs.callsByPointer(\"{}\");", self.world.classes[id]));
            }
            self.by_item = true;
            let called = self.call_one(id, call);
            self.by_item = false;
            called?;
            self.method.names = names;
            self.method.close("");
        }
        // [MF] Or an entry point of an ENTRY statement, if no program has the name; through a pointer one whose address a
        // SET ... TO ENTRY can give.
        let mut not_entered = Vec::new();
        let labels: Vec<String> = seen_all.iter().map(|&i| label(i)).chain(shared.iter().cloned()).collect();
        let several: Vec<String> = self.world.entries_shared().into_iter().filter(|e| !labels.contains(e)).collect();
        let entries: Vec<(usize, usize, String)> = match is_pointer {
            true => self.entries_but(&[]).into_iter().filter(|e| self.world.has_address(e.0, e.1)).map(|(j, k, _)| (j, k, format!("{}#{k}", self.world.classes[j]))).collect(),
            false => self.entries_but(&[labels, several.clone()].concat()),
        };
        for (j, k, entry) in entries {
            let is_other = is_pointer && !self.is_as_in_header(j, &Call { copies: Vec::new(), addresses: Vec::new(), arguments: &[], returning: call.returning });
            if j == self.id || self.world.reached[j].contains(&self.id) || self.cannot_miss(j, 0).is_some() || is_other {
                not_entered.push(entry);
                continue;
            }
            self.method.open(&format!("case \"{entry}\" ->"));
            let names = self.method.names.clone();
            self.call_entry(j, k, call)?;
            self.method.names = names;
            self.method.close("");
            comes_back = true;
        }
        // A pointer cannot have the address of one of these.
        if !is_pointer {
            self.case_of_several(several, several_entries, &shown);
        }
        self.case_of_several(shared, several_programs, &shown);
        let fail = |why: &str| format!("throw new IllegalStateException({shown} + \" {why}\");");
        // A pointer without a program is no missing program: a limit (design/exit-status.md).
        let none = || match is_pointer {
            true => fail("is not among the programs"),
            false => format!("throw Cobol.error(new IllegalStateException({shown} + \" is not among the programs\"));"),
        };
        let not_here = not_here.iter().map(|&i| label(i)).chain(not_entered);
        let cases = cases(not_here.collect());
        if !cases.is_empty() {
            self.method.line(format!("case {cases} -> {}", fail("cannot be called here")));
        }
        // [MF] Or a class extension, whose CALL registers its methods (17.3).
        let extensions = if is_pointer { Vec::new() } else { self.extensions() };
        // With a description of the input a program which is not among them ends the run, also with ON EXCEPTION, as
        // in `not_given`; the name as the interpreter writes it (`{name:?}`, `CobolSql.debug`).
        let undescribed = (!is_pointer).then(|| {
            // A routine of the library before that, as in `not_given`.
            let refuses = self.refuses_routine(&shown, "CALL").map_or(String::new(), |line| line + "\n");
            format!("{refuses}if (CobolDescription.given()) throw new IllegalStateException(\"there is no program \" + CobolSql.debug(Cobol.charsOfUtf8({shown})) + \", and nothing about it in the description of the input\");")
        });
        let reach = match &other {
            Some(_) => {
                self.method.open("default ->");
                if !extensions.is_empty() {
                    let with_items = !call.arguments.is_empty() || call.returning.is_some();
                    self.method.open(&format!("if (!Cobol.Objects.register(Cobol.charsOfUtf8({shown}), {with_items}, {}))", extensions.join(", ")));
                }
                let (has_files, files_come_back) = (!is_pointer).then(|| self.open_files(&with_files, &shown, call)).transpose()?.unwrap_or((false, false));
                if let Some(line) = &undescribed {
                    self.method.line(line.clone());
                }
                let reach = self.phrase(other.as_ref());
                if has_files {
                    self.method.close("");
                    comes_back |= files_come_back;
                }
                if !extensions.is_empty() {
                    self.method.close("");
                    comes_back = true;
                }
                self.method.close("");
                reach
            }
            None if !extensions.is_empty() => {
                let with_items = !call.arguments.is_empty() || call.returning.is_some();
                self.method.open("default ->");
                self.method.open(&format!("if (!Cobol.Objects.register(Cobol.charsOfUtf8({shown}), {with_items}, {}))", extensions.join(", ")));
                let (has_files, _) = (!is_pointer).then(|| self.open_files(&with_files, &shown, call)).transpose()?.unwrap_or((false, false));
                if let Some(line) = &undescribed {
                    self.method.line(line.clone());
                }
                self.method.line(none());
                if has_files {
                    self.method.close("");
                }
                self.method.close("");
                self.method.close("");
                comes_back = true;
                Reach::Yes
            }
            None => match &undescribed {
                Some(line) => {
                    self.method.open("default ->");
                    let (has_files, files_come_back) = self.open_files(&with_files, &shown, call)?;
                    self.method.line(line.clone());
                    self.method.line(none());
                    if has_files {
                        self.method.close("");
                        comes_back |= files_come_back;
                    }
                    self.method.close("");
                    Reach::No
                }
                None => {
                    self.method.line(format!("default -> {}", none()));
                    Reach::No
                }
            },
        };
        self.method.switches -= 1;
        self.method.close("");
        if !comes_back {
            return Ok(reach);
        }
        let after = self.phrase(body(s, "notOnException").as_ref());
        Ok(if other.is_some() { Reach::Yes.or(reach) } else { after })
    }

    /// The name of a program in an item, as it is in the cases for it, which are `programs`,
    /// and the case of each program. For IBM it is that of a module for those which are not in
    /// another one. If one in this program has the same name, those of modules get a "/"
    /// before them: the item finds the one in this program only by its own name, as the
    /// interpreter does.
    ///
    /// The third of what this gives are the cases of the names which several programs have ([`World::names_shared`]).
    ///
    /// `by`: what the statement is, and whether a CALL has a phrase for a program which is not there.
    ///
    /// `shared`: the names which several programs have there (`World::names_shared`).
    ///
    /// The name is read first, into a variable, in the encoding of the source (`encoded.rs`): the
    /// last of what this gives.
    fn as_called(&mut self, by: (By, bool), text: &str, item: &str, programs: &[usize], shared: BTreeSet<(String, bool)>) -> Result<(String, impl Fn(usize) -> String + use<'a>, Vec<String>, String)> {
        let decoded = self.name_in_item(text, crate::encoded::Named::Program, item)?;
        let called = self.method.names.add("called");
        self.method.line(format!("String {called} = {decoded};"));
        let text = called.as_str();
        let world = self.world;
        let names = self.ir.rules.program_names;
        let of = |is_outer: bool| {
            let alone = programs.iter().filter(move |&&i| world.parents[i].is_none() == is_outer).map(|&i| world.names[i].as_str());
            alone.chain(shared.iter().filter(move |(_, o)| *o == is_outer).map(|(n, _)| n.as_str())).collect::<Vec<_>>()
        };
        let (inner, outer) = (of(false), of(true));
        let letters = (!is_ibm(self.ir)).then(|| self.letters(by, text, text, programs, &shared));
        // Which of them have a "/": for IBM those which are not in others.
        let (is_apart, is_outer_apart) = match &letters {
            Some((_, is_apart)) => (*is_apart, false),
            None => (outer.iter().any(|n| inner.contains(n)), true),
        };
        let several = shared.iter().map(|(n, is_outer)| if is_apart && *is_outer == is_outer_apart { format!("/{n}") } else { n.clone() }).collect::<Vec<_>>();
        let label = move |i: usize| match is_apart && world.parents[i].is_none() == is_outer_apart {
            _ if world.is_open(i) => open_label(i),
            true => format!("/{}", world.names[i]),
            false => world.names[i].clone(),
        };
        if let Some((named, _)) = letters {
            return Ok((named, label, several, called));
        }
        let quoted: String = inner.iter().map(|n| format!(", \"{n}\"")).collect();
        let function = if is_apart { "calledApart" } else { "calledName" };
        Ok((format!("Cobol.{function}({text}, {}{quoted})", !names.has_case()), label, several, called))
    }

    /// Notes how a program of IBM is called, if it is also called with a literal and NODYNAM.
    fn called_as(&mut self, id: usize, is_dynamic: bool) {
        if self.world.called_statically.contains(&id) {
            let class = &self.world.classes[id];
            self.method.line(format!("{class}.calledDynamically = Cobol.calledAs(\"{}\", {class}.calledDynamically, {is_dynamic});", self.world.names[id]));
        }
    }

    /// CANCEL of a program. For IBM it does nothing if the program, which is not in another
    /// one, was not called dynamically: see the CANCEL statement in its Language Reference.
    /// Its address is not good any more, but for GnuCOBOL it is.
    fn cancel_one(&mut self, id: usize) {
        let world = self.world;
        // One of IBM which was not called dynamically, as the main program: CANCEL does nothing, whether it is running or not.
        if world.parents[id].is_none() && is_ibm(world.all[id].1) && !world.is_called(id) {
            return;
        }
        // One which is called with a literal and NODYNAM is only checked if it was called dynamically too.
        if !world.is_called_statically(id) {
            self.check_not_running(id);
        }
        let forgets = !self.ir.rules.has_gnucobol_pointers() && self.world.all.iter().any(|(_, l)| program_names(l).next().is_some() || has_program_addresses(l));
        // One which nothing calls has nothing to start anew: its class has no object for calls.
        if !(world.is_called(id) || world.calls_back) {
            if forgets {
                self.forget_address(id);
            }
            return;
        }
        // A program which is not in another and was not called yet has nothing to cancel, as in the interpreter:
        // its class is not touched, which would make its object, and so its EXTERNAL records (T0312).
        let is_outer = self.world.parents[id].is_none() && self.invoked.is_none();
        if is_outer {
            self.method.open(&format!("if (Cobol.isLoaded({}))", crate::encoded::quoted_text(&self.world.classes[id])));
        }
        // Its address is gone also if it was never called (HRLHLHPDF804).
        let is_apart = forgets && is_outer && !self.world.called_statically.contains(&id);
        self.cancel_loaded(id, forgets && !is_apart);
        if is_outer {
            self.method.close("");
        }
        if is_apart {
            self.forget_address(id);
        }
    }

    fn forget_address(&mut self, id: usize) {
        self.method.line(format!("Cobol.Addresses.cancelled(\"{}\");", self.world.classes[id]));
    }

    /// CANCEL of a program which has not come back is an error (HRLHLHPDF805), told as the interpreter tells it. Whether it is one, the run
    /// tells, where it can be (`executed::Running`).
    fn check_not_running(&mut self, id: usize) {
        if self.world.sharing.running.is_cancelled(self.id, id) {
            let text = cobaltite_runtime::programs::cancelled_before_it_came_back(&self.world.all[id].1.name);
            self.method.line(format!("Cobol.checkNotRunning(\"{}\", {});", self.world.classes[id], crate::encoded::quoted_text(&text)));
        }
    }

    /// The same, of a program whose object is there.
    fn cancel_loaded(&mut self, id: usize, forgets: bool) {
        if self.world.is_open(id) {
            self.method.line(format!("Cobol.Letters.cancelled(\"{}\");", self.world.classes[id]));
        }
        if self.world.called_statically.contains(&id) {
            self.method.open(&format!("if (Boolean.TRUE.equals({}.calledDynamically))", self.world.classes[id]));
            self.check_not_running(id);
            self.start_anew(id);
            self.memory_ends(id);
            if forgets {
                self.forget_address(id);
            }
            self.method.close("");
        } else {
            self.start_anew(id);
            self.memory_ends(id);
            if forgets {
                self.forget_address(id);
            }
        }
    }

    /// SET ... TO ENTRY: the address of a program, the same each time, as in the interpreter.
    /// One in another program has none; for GnuCOBOL an unknown name gives NULL.
    pub(crate) fn program_address(&mut self, name: &Operand) -> Result<String> {
        let gnucobol = self.ir.rules.has_gnucobol_pointers();
        let is_micro_focus = self.ir.rules.pointers == cobaltite_rules::Pointers::MicroFocus;
        let of = |t: &Self, id: usize| format!("Cobol.Addresses.ofProgram(\"{}\")", t.world.classes[id]);
        match name {
            Operand::Text(called) => self.address_of_literal(called, By::Entry, false),
            Operand::Item(p) => {
                let seen = self.world.seen_from(self.id, By::Entry);
                let text = self.text_of(p)?.code;
                let (named, label, shared, called) = self.as_called((By::Entry, true), &text, &p.name, &seen, self.world.names_shared(self.id, By::Entry))?;
                let address = self.method.names.add("address");
                self.method.line(format!("long {address};"));
                self.method.open(&format!("switch ({named})"));
                self.method.switches += 1;
                for &id in &seen {
                    self.method.open(&format!("case \"{}\" ->", label(id)));
                    if self.world.parents[id].is_some() {
                        let name = &self.world.names[id];
                        self.method.line(format!("throw new IllegalStateException(\"not supported: the address of {name}, which is in another program\");"));
                    } else {
                        self.called_as(id, true);
                        let code = of(self, id);
                        self.method.line(format!("{address} = {code};"));
                    }
                    self.method.close("");
                }
                // [MF] Or an entry point of an ENTRY statement, if no program has the name.
                let labels: Vec<String> = seen.iter().map(|&id| label(id)).chain(shared.iter().cloned()).collect();
                let several: Vec<String> = self.world.entries_shared().into_iter().filter(|e| !labels.contains(e)).collect();
                for (j, k, entry) in self.entries_but(&[labels, several.clone()].concat()) {
                    let code = self.address_of_entry((j, k));
                    self.method.line(format!("case \"{entry}\" -> {address} = {code};"));
                }
                self.case_of_several(several, several_entries, &called);
                self.case_of_several(shared, several_programs, &called);
                self.method.open("default ->");
                if let Some(line) = self.refuses_routine(&called, "SET ... TO ENTRY") {
                    self.method.line(line);
                }
                match gnucobol {
                    true => self.method.line(format!("{address} = 0L;")),
                    false if is_micro_focus => self.method.line(format!("{address} = CobolLibrary.addressOfEntry({called});")),
                    false => self.method.line(format!("throw Cobol.error(new IllegalStateException(\"there is no program \" + Cobol.debug({called})));")),
                }
                self.method.close("");
                self.method.switches -= 1;
                self.method.close("");
                Ok(address)
            }
            _ => self.no("SET TO ENTRY of this"),
        }
    }

    /// The same for the name in a literal, [MF] and of ADDRESS OF PROGRAM (`by`). In a condition nothing may come before the statement, so
    /// that of a program or NULL alone is there.
    fn address_of_literal(&mut self, called: &[u8], by: By, in_condition: bool) -> Result<String> {
        let statement = if by == By::Address { "ADDRESS OF PROGRAM" } else { "SET ... TO ENTRY" };
        let shown = self.name_of_literal(called, statement)?;
        let wanted = Wanted { name: &shown, in_capitals: None, by, is_dynamic: !self.ir.calls_statically };
        let programs: Vec<&ir::Program> = self.world.all.iter().map(|(_, l)| *l).collect();
        let find = |reading, way| letters::find_by(&programs, &self.ir.rules, self.id, &wanted, reading, way);
        let [written, capitals] = [Reading::AsWritten, Reading::InCapitals].map(|r| find(r, Way::First));
        let ends = |f: &Finding| *f == Finding::SeveralPrograms || *f == Finding::Nothing && (self.lacks_routine(&shown, statement).is_some() || no_address(&shown).is_some());
        if in_condition && (written != capitals || self.world.look_in_two_ways(self.id, &wanted, Reading::AsWritten) || ends(&written)) {
            return self.no(format!("ADDRESS OF PROGRAM {shown} in a condition, as the run would end there"));
        }
        // [MF] The name is compared in two ways with NOCASE and FOLD-CALL-NAME"LOWER": the point UCA082 where they do not find the same.
        let two_ways = [Reading::AsWritten, Reading::InCapitals].map(|r| self.world.look_in_two_ways(self.id, &wanted, r));
        if two_ways.contains(&true) {
            let text = self.world.doubt(self.id, &wanted, Doubt::NameOfSet, None, &shown);
            match two_ways {
                [true, true] => {
                    self.may_end_here(&text);
                    return Ok("0L".into());
                }
                [is_written, _] => {
                    let text = crate::encoded::quoted_text(&text);
                    self.method.line(format!("if (Cobol.Letters.capitals == null || Cobol.Letters.capitals == {}) {{\n    throw new IllegalStateException({text});\n}}", !is_written));
                }
            }
        }
        if written != capitals {
            let look = Look { written, capitals };
            let found = self.found_label(&look, &wanted, "true");
            let address = self.method.names.add("address");
            self.method.line(format!("long {address};"));
            self.method.open(&format!("switch ({found})"));
            self.method.switches += 1;
            for (label, finding) in [("w", &look.written), ("c", &look.capitals), ("", &Finding::Nothing)] {
                if label.is_empty() || *finding != Finding::Nothing {
                    self.method.open(&if label.is_empty() { "default ->".to_string() } else { format!("case \"{label}\" ->") });
                    let code = self.apart(|t| t.address_of_finding(finding, &shown, by))?;
                    self.method.line(format!("{address} = {code};"));
                    self.method.close("");
                }
            }
            self.method.switches -= 1;
            self.method.close("");
            return Ok(address);
        }
        self.address_of_finding(&written, &shown, by)
    }

    /// [MF] ADDRESS OF PROGRAM (HRLHLHCLANU045F012; design/mf-program-address.md, "In Java"): the address of the outermost program with the name,
    /// or NULL. `in_condition`: it is an operand of a condition.
    pub(crate) fn outermost_address(&mut self, name: &Operand, in_condition: bool) -> Result<String> {
        let p = match name {
            Operand::Text(called) => return self.address_of_literal(called, By::Address, in_condition),
            Operand::Item(_) if in_condition => return self.no("ADDRESS OF PROGRAM with a name in an item, in a condition"),
            Operand::Item(p) => p,
            _ => return self.no("ADDRESS OF PROGRAM of this"),
        };
        let world = self.world;
        let shared = world.outermost_shared();
        let is_one = |i: usize| world.parents[i].is_none() && matches!(world.all[i].1.unit, ir::Unit::Program) && !shared.contains(&(world.names[i].clone(), true));
        let programs: Vec<usize> = (0..world.all.len()).filter(|&i| is_one(i)).collect();
        let text = self.text_of(p)?.code;
        let (named, label, shared, called) = self.as_called((By::Address, true), &text, &p.name, &programs, shared)?;
        let address = self.method.names.add("address");
        self.method.line(format!("long {address};"));
        self.method.open(&format!("switch ({named})"));
        self.method.switches += 1;
        for &id in &programs {
            self.method.open(&format!("case \"{}\" ->", label(id)));
            self.called_as(id, true);
            self.method.line(format!("{address} = Cobol.Addresses.ofProgram(\"{}\");", world.classes[id]));
            self.method.close("");
        }
        self.case_of_several(shared, several_programs, &called);
        self.method.open("default ->");
        if let Some(line) = self.refuses_routine(&called, "ADDRESS OF PROGRAM") {
            self.method.line(line);
        }
        self.method.line(format!("CobolLibrary.refuseAddress({called});"));
        // The name is known when it runs.
        let told = cobaltite_runtime::programs::not_given("\u{1}", Some(&p.name));
        let (before, after) = told.split_once('\u{1}').expect("it has the name");
        self.method.line(format!("Cobol.noted({} + {called} + {});", crate::encoded::quoted_text(before), crate::encoded::quoted_text(after)));
        self.method.line(format!("{address} = 0L;"));
        self.method.close("");
        self.method.switches -= 1;
        self.method.close("");
        Ok(address)
    }

    /// The address of what the name `shown` in a literal finds.
    fn address_of_finding(&mut self, finding: &Finding, shown: &str, by: By) -> Result<String> {
        let ends = |t: &mut Self, text: &str| {
            t.may_end_here(text);
            Ok("0L".into())
        };
        match *finding {
            Finding::Program(id) if self.world.parents[id].is_some() => self.no(format!("the address of {shown}, which is in another program")),
            Finding::Program(id) => {
                self.called_as(id, !self.ir.calls_statically);
                Ok(format!("Cobol.Addresses.ofProgram(\"{}\")", self.world.classes[id]))
            }
            Finding::SeveralPrograms => ends(self, &several_programs(shown)),
            Finding::Entry(id, k) => Ok(self.address_of_entry((id, k))),
            Finding::SeveralEntries => ends(self, &several_entries(shown)),
            Finding::Nothing if by == By::Address => {
                if let Some(text) = self.lacks_routine(shown, "ADDRESS OF PROGRAM").or_else(|| no_address(shown)) {
                    return ends(self, &text);
                }
                // One which neither reading finds is told before the run.
                let wanted = Wanted { name: shown, in_capitals: None, by, is_dynamic: !self.ir.calls_statically };
                if self.world.look(self.id, &wanted).is_ok_and(|look| look.written != Finding::Nothing || look.capitals != Finding::Nothing) {
                    self.method.line(format!("Cobol.noted({});", crate::encoded::quoted_text(&cobaltite_runtime::programs::not_given(shown, None))));
                }
                Ok("0L".into())
            }
            Finding::Nothing => match self.lacks_routine(shown, "SET ... TO ENTRY") {
                Some(text) => ends(self, &text),
                None if self.ir.rules.has_gnucobol_pointers() => Ok("0L".into()),
                None if self.ir.rules.pointers == cobaltite_rules::Pointers::MicroFocus => Ok(match no_call(shown) {
                    Some(why) => format!("Cobol.Addresses.ofRoutine({})", crate::encoded::quoted_text(&why)),
                    None => format!("Cobol.Addresses.ofMissing({})", crate::encoded::quoted_text(shown)),
                }),
                None => self.no(format!("the address of {shown}, which is not among the given programs")),
            },
        }
    }

    /// [MF] The address of an entry point of an ENTRY statement, if its program was called and not cancelled since, as in
    /// the interpreter. A program which is not loaded is not touched, which would make its object.
    fn address_of_entry(&self, (id, k): (usize, usize)) -> String {
        let class = &self.world.classes[id];
        let why = cobaltite_runtime::pointer::unavailable(&self.world.all[id].1.entries[k].name, &self.world.all[id].1.name);
        // The class of a program which nothing calls has no object, and it was never called.
        let is_called = match !self.world.starts(id) || self.world.calls_back {
            true => format!("Cobol.isLoaded(\"{class}\") && {class}.program.isCalled"),
            false => "false".into(),
        };
        format!("Cobol.Addresses.ofEntry(\"{class}\", {k}, {is_called}, {})", crate::encoded::quoted_text(&why))
    }

    /// [MF] The entry points of ENTRY statements: the program, the number and the name, without those which have the name of
    /// a program.
    fn entries_but(&self, programs: &[String]) -> Vec<(usize, usize, String)> {
        let points = (0..self.world.all.len()).filter(|&j| self.world.parents[j].is_none());
        let all = points.flat_map(|j| self.world.all[j].1.entries.iter().enumerate().map(move |(k, e)| (j, k, e.name.clone())));
        all.filter(|(_, _, e)| !programs.contains(e)).collect()
    }

    pub(crate) fn call_one(&mut self, id: usize, call: &Call) -> Result<()> {
        let entering = self.entering.take();
        if self.world.is_open(id) {
            self.method.line(format!("Cobol.Letters.enters(\"{}\");", self.world.classes[id]));
        }
        self.returned_at = None;
        let interfaces = self.interfaces.clone();
        let to = &interfaces[id];
        let name = &self.world.names[id];
        // As in the interpreter: RETURN-CODE of other sizes through the system area (HRCDRHCDIR5S) ends the run when the
        // CALL is made, and nothing of it is done. `if (true)` keeps the statements after it reachable for javac.
        if let Err(text) = cobaltite_ir::check_return_codes(self.ir, to.ir, call.returning) {
            let text = crate::encoded::quoted_text(&text);
            self.method.line(format!("if (true) {{\n    throw new IllegalStateException({text});\n}}"));
            return Ok(());
        }
        let settled = self.settled_part(id, call)?;
        let call = &Call { copies: call.copies.clone(), addresses: call.addresses.clone(), arguments: call.arguments, returning: settled.as_ref().or(call.returning) };
        if let Some((number, text)) = self.not_passed(id, call.arguments, call.returning) {
            let text = crate::encoded::quoted_text(&text);
            let copied: Vec<&Place> = call.copies.iter().filter_map(|(_, from)| if let Operand::Item(p) = from { Some(p) } else { None }).collect();
            // What can end the run before that is done first.
            let error = match self.before_argument(&copied, call.arguments, number)? {
                before if before.is_empty() => format!("new IllegalStateException({text})"),
                before => format!("Cobol.failure({text}, {})", before.join(", ")),
            };
            self.method.line(format!("if (true) {{\n    throw {error};\n}}"));
            return Ok(());
        }
        // [MF] What Java has in other forms than its bytes.
        if let Some(Returning::Item(a)) = call.returning.filter(|_| self.invoked.is_none() && self.ir.rules.by_value == ByValue::SystemArea) {
            // Items with national or DBCS characters are refused before: by the lowering, and in `translate`.
            if matches!(&*a.kind, Kind::Object) {
                return self.no(format!("CALL of {name} with {} after RETURNING, which is an object reference", a.name));
            }
        }
        // What BY CONTENT and BY VALUE copy has to be there, also if the program which is called does not use it: Java makes no copy then.
        let is_used = |a: &Place| call.arguments.iter().zip(&to.parameters).any(|(x, p)| std::ptr::eq(&x.place, a) && p.name.is_some());
        let copied: Vec<&Place> = call.arguments.iter().map(|a| &a.place).filter(|a| call.copy_of(a).is_some()).collect();
        if copied.iter().any(|a| !is_used(a)) {
            copied.into_iter().filter_map(|a| call.copy_of(a)).try_for_each(|from| self.check_given_operand(from))?;
        }
        // [MF] The program starts with a MOVE of what each parameter which is not in its LINKAGE SECTION is called with.
        let missing = to.ir.copied_parameters.iter().find(|c| entering.is_none() && !c.is_overwritten && c.number >= call.arguments.len());
        if let Some(c) = missing {
            let text = cobaltite_runtime::statements::missing_parameter(&to.ir.parameters[c.number]);
            self.method.line(format!("if (true) {{\n    throw Cobol.error(new IllegalStateException({}));\n}}", crate::encoded::quoted_text(&text)));
            return Ok(());
        }
        // Nothing of an argument is read here.
        if !self.arguments_checked {
            let given: Vec<&Place> = call.arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).map(|a| &a.place).collect();
            let areas = self.areas_which_can_miss(&given);
            self.check_there(&areas);
        }
        let copy_of = |p: &Place| call.copy_of(p);
        // The program gets the storage, and so also what is after the last
        // occurrence of an OCCURS DEPENDING ON.
        // A part which can have no characters (SSRANGE(ZLEN) of IBM, SSRANGE"3" of Micro Focus) is not passed here yet,
        // BY REFERENCE nor BY CONTENT.
        let may_be_empty = |p: &Place| p.part.as_ref().is_some_and(|part| part.may_be_empty);
        for x in call.arguments {
            let copied = match call.copy_of(&x.place) {
                Some(Operand::Item(from)) => may_be_empty(from),
                _ => false,
            };
            if may_be_empty(&x.place) || copied {
                return self.no(format!("CALL with a part of {} whose length can be 0 at run time (SSRANGE(ZLEN) of IBM, SSRANGE\"3\" of Micro Focus)", x.place.name));
            }
        }
        let is_overwritten = |n: usize| to.ir.copied_parameters.iter().any(|c| c.number == n && c.is_overwritten);
        let passed = call.arguments.iter().zip(&to.parameters).enumerate().filter(|(n, (_, p))| p.name.is_some() && !is_overwritten(*n)).map(|(_, x)| x);
        let mut passed: Vec<(Place, &Passing, &Parameter)> =
            passed.map(|(a, p)| (Place { cut: None, ..a.place.clone() }, &a.passing, p)).collect();
        if let Some((_, a)) = call.arguments.iter().enumerate().find(|(n, _)| self.world.cannot_share(self.id, id, *n)) {
            return self.no_call(format!("{name} gets {}, an object reference which something else there is too, and Java copies it", a.place.name));
        }
        // RETURN-CODE and other registers are no items, and so no `Cobol.Area` which is shared.
        let registers: Vec<(&Place, bool)> =
            passed.iter().filter(|(a, _, _)| a.item.is_none() && copy_of(a).is_none() && call.address_of(a).is_none()).map(|(a, _, p)| (a, p.changes)).collect();
        if let Some((a, _)) = registers.iter().find(|(a, changes)| self.world.tells_register(self.id, id, a, *changes)) {
            return self.no_call(format!("{name} gets {} BY REFERENCE, which is used or set there other than by the parameter, and Java copies it", a.name));
        }
        if registers.iter().any(|(a, changes)| *changes && is_linage_counter(a)) {
            return self.no_call(format!("{name} gets LINAGE-COUNTER BY REFERENCE and changes it, and Java cannot set it"));
        }
        let is_twice = |(i, (a, changes)): (usize, &(&Place, bool))| registers[i + 1..].iter().any(|(b, other)| (*changes || *other) && a.area == b.area && overlaps(a, b));
        if let Some((_, (a, _))) = registers.iter().enumerate().find(|&(i, r)| is_twice((i, r))) {
            return self.no_call(format!("{name} gets {} BY REFERENCE twice, and Java copies it", a.name));
        }
        // An argument is the occurrence which it is when the CALL is made, whatever happens to its subscripts there.
        for (a, _, p) in &mut passed {
            let comes_back = p.changes && copy_of(&*a).is_none() && call.address_of(a).is_none();
            if comes_back && self.can_move(id, call, a) && self.shared_storage(p, a)?.is_none() {
                *a = self.held_place(a, true)?;
            }
        }

        let class = self.world.classes[id].clone();
        let mut object = self.object_of(id);
        let is_outer = self.world.parents[id].is_none();
        if is_outer && (!passed.is_empty() || call.returning.is_some() || self.world.uses_return_code) {
            // A name without case, as one in Japanese, would be that of the class, and hide it.
            let camel = names::camel(name);
            let camel = if camel == class { format!("{camel}Program") } else { camel };
            object = self.method.names.add(&camel);
            self.method.line(format!("{class} {object} = {class}.program;"));
        }
        // A call of a recursive program which can be running: it gets a frame of its own.
        let is_known = id == self.id || self.world.reached[id].contains(&self.id);
        let is_found = is_known || self.world.sharing.running.called.contains(&(self.id, id));
        let has_addresses = crate::executed::has_addresses(to.ir);
        let is_again = self.invoked.is_none() && to.ir.is_recursive && is_found && (is_known || !has_addresses);
        // Only through a GLOBAL declarative or a method: whether it is running is known when the CALL is made.
        let is_counted = self.invoked.is_none() && self.world.sharing.running.is_counted(id);
        if is_counted && is_found && !is_again {
            self.method.line(not_running(&class, to.ir));
        }
        // As in the interpreter, whose storage for such a call has no addresses.
        if is_again && has_addresses {
            return self.no(format!("a CALL of {name}, which can be running and uses pointers or parameters BY REFERENCE of sections"));
        }
        let frame = self.method.names.add("frame");
        if is_again {
            self.method.line(format!("Object[] {frame} = {object}.saveFrame();"));
        }
        let is_based = |p: &Parameter| to.ir.based_with(p.item).is_some_and(|b| b.parameter.is_some());
        // The parameters of a program which can be running can be what the call gives, in another order: all of it is read,
        // and each view of shared storage made, before any of them is given something.
        self.keeps_given = is_again;
        let mut later: Vec<String> = Vec::new();
        let (returned_to, returned) = self.give_returning(id, call, &object)?;
        self.returned_at = returned_to.clone();
        // The subscripts of another item after RETURNING count as they are here too, before the program can change them.
        let found = match call.returning {
            Some(Returning::Item(a)) if self.invoked.is_none() && returned_to.is_none() && cobaltite_ir::holds_returning_subscripts(&self.ir.rules) => Some(Returning::Item(self.held_returning(a)?)),
            _ => None,
        };
        let returning = found.as_ref().or(call.returning);
        self.check_have_storage(call)?;
        // So are the subscripts of what the program does not use, or only sets. A CALL has checked its copies before.
        if self.invoked.is_some() {
            self.check_copied(call)?;
        }
        // All of the storage of a table with OCCURS DEPENDING ON is passed, and the number of occurrences has to be one which it can have, also
        // if the program reads it. The arguments are checked in their order, as the interpreter does it: with such a table each of them here.
        let has_cut = call.arguments.iter().any(|x| x.place.cut.is_some());
        for (n, x) in call.arguments.iter().enumerate() {
            let is_read = to.parameters.get(n).is_some_and(|p| p.name.is_some() && !p.is_set_first);
            if copy_of(&x.place).is_some() || call.address_of(&x.place).is_some() {
                if let Some(cut) = &x.place.cut {
                    self.check_counts(&x.place.name, cut)?;
                }
            } else if !is_read || has_cut {
                self.check_occurrence(&x.place)?;
            }
        }
        for (a, passing, p) in &passed {
            if is_based(p) {
                continue;
            }
            if a.part.is_some() && call.arguments.iter().any(|x| x.place.cut.is_some() && x.place.name == a.name) {
                return self.no(format!("CALL with a part of {}, whose length depends on an item", a.name));
            }
            if let Some(at) = call.address_of(a).filter(|_| is_same_pointer(&self.interfaces[id], p, a)) {
                let value = self.pointer_value(at)?;
                let name = p.name.as_ref().expect("a parameter which is used");
                self.method.line(format!("{object}.{name} = {value};"));
                continue;
            }
            let code = match copy_of(a) {
                Some(Operand::Number(..)) => self.give_number(id, p, a, copy_of(a), &object)?,
                Some(_) if matches!(passing, Passing::Value(_)) => self.give_value(id, p, a, passing, &object)?,
                Some(Operand::Item(from)) => {
                    // What is not known in an SQLCA goes with its characters (`unknown.rs`).
                    let taken = if p.is_area { self.take_not_known(from)? } else { None };
                    let code = self.pass(id, p, from, &object)?;
                    let Some(taken) = taken else {
                        match is_again {
                            true => later.push(code),
                            false => self.method.line(code + ";"),
                        }
                        continue;
                    };
                    let marks = format!("{taken}.to({object}.{})", p.name.as_ref().expect("a parameter which is used"));
                    if is_again {
                        later.extend([code, marks]);
                    } else {
                        self.method.line(code + ";");
                        self.method.line(marks + ";");
                    }
                    self.method.line(format!("{taken}.back();"));
                    continue;
                }
                Some(from) => {
                    let text = self.text(from, 1)?;
                    self.give(id, p, &a.name, text, &object)?
                }
                None => match self.shared_storage(p, a)? {
                    // [MF] The program has the storage from there on, also where the part is shorter than the parameter.
                    Some(area) if !p.is_unbounded && a.part.as_ref().is_some_and(|part| part.can_leave_item) => {
                        let area = self.shared_view(area);
                        let (first, size) = self.piece_behind(a.item.expect("an item which is shared"), a)?;
                        format!("Cobol.shareFrom({object}.{}, {area}, {first}, {size})", p.name.as_ref().expect("a parameter which is used"))
                    }
                    // One whose address is used also knows the piece of storage, for that.
                    Some(area) if self.world.sharing.addressed[id].contains(&parameter_number(to, p)) => {
                        let (first, size) = self.piece_code(a.item.expect("an item which is shared"))?;
                        let share = if p.is_unbounded { "shareUnbounded" } else { "shareWith" };
                        format!("Cobol.{share}({object}.{}, {area}, {first}, {size})", p.name.as_ref().expect("a parameter which is used"))
                    }
                    Some(area) => {
                        let area = self.shared_view(area);
                        let name = p.name.as_ref().expect("a parameter which is used");
                        if self.world.sharing.behind[id].contains(&parameter_number(to, p)) {
                            let (first, size) = self.piece_behind(a.item.expect("an item which is shared"), a)?;
                            format!("Cobol.shareWith({object}.{name}, {area}, {first}, {size})")
                        } else {
                            format!("{object}.{name}.shareWith({area})")
                        }
                    }
                    // Its bytes need not be a number, and the program does not read them.
                    None if p.is_set_first && !p.is_area && p.size == a.size && a.part.is_none() => continue,
                    None => match self.text_to_parameter(id, call, p, a)? {
                        Some(text) => self.give(id, p, &a.name, text, &object)?,
                        None => self.pass(id, p, a, &object)?,
                    },
                },
            };
            match is_again {
                true => later.push(code),
                false => self.method.line(code + ";"),
            }
        }
        // [MF] After the arguments, as in the interpreter (`place_returning`), for a method too.
        if let Some(a) = self.returned_at.clone() {
            self.check_returned_is_there(&a)?;
        }
        // What is after them, now that it is known what is called.
        self.check_behind(id, call)?;
        later.extend(self.give_behind(id, call, &object)?);
        self.keeps_given = false;
        for code in later.into_iter().chain(returned) {
            self.method.line(code + ";");
        }
        let mut copies = self.tell_addresses(id, call, &object, entering.is_some())?;
        // A copy for a parameter whose address is used is gone after the call, as in the
        // interpreter, and has the address of a piece of its own.
        for (a, _, p) in &passed {
            if copy_of(a).is_some() && p.is_shared && self.world.sharing.addressed[id].contains(&parameter_number(to, p)) {
                copies.push(format!("Cobol.rootOf({object}.{})", p.name.as_ref().expect("a parameter which is used")));
            }
        }
        // [MF] For "active" of a Callback or entryCallback.
        let is_entered = self.world.calls_back && matches!(to.ir.unit, ir::Unit::Method(_) | ir::Unit::Program);
        if is_entered {
            self.method.line(format!("Cobol.Objects.running({object}, {object}.receiver());"));
        }
        // How many arguments it gets. A call which can be running gets its number back.
        let given = to.arguments_given.as_ref().filter(|_| self.invoked.is_none()).map(|field| format!("{object}.{field}"));
        let given_before = given.as_ref().filter(|_| is_again).map(|_| self.method.names.add("argumentsBefore"));
        if let (Some(given), Some(before)) = (&given, &given_before) {
            self.method.line(format!("int {before} = {given};"));
        }
        if let Some(given) = &given {
            self.method.line(format!("{given} = {};", call.arguments.len()));
        }
        let left_before = (is_again && self.world.tells_leaving(id)).then(|| self.method.names.add("leftBefore"));
        if let Some(before) = &left_before {
            self.method.line(format!("String {before} = {object}.leftAt;"));
        }
        let run = match entering {
            Some(k) => format!("{object}.enterAt({k});"),
            None => format!("{object}.run();"),
        };
        if is_counted {
            self.method.line(counted(&class, &run));
        } else {
            self.method.line(run);
        }
        if let (Some(given), Some(before)) = (&given, &given_before) {
            self.method.line(format!("{given} = {before};"));
        }
        if is_entered {
            self.method.line("Cobol.Objects.ranOut();");
        }
        for c in copies {
            self.method.line(format!("{c}.forget();"));
        }
        // What it gives back is taken before its frame is given back.
        let mut backs: HashMap<ItemId, String> = HashMap::new();
        if is_again {
            let mut given: Vec<&Parameter> = Vec::new();
            for (a, _, p) in &passed {
                if p.changes && !is_based(p) && copy_of(a).is_none() && call.address_of(a).is_none() && self.shared_storage(p, a)?.is_none() {
                    given.push(p);
                }
            }
            if let (Some(Returning::Item(a)), Some(p)) = (call.returning, &to.returning) {
                if !self.is_same_storage(p, a)? {
                    given.push(p);
                }
            }
            for p in given {
                let Some(field) = &p.name else { continue };
                // Of a group or an area its characters.
                let text = if p.is_area || to.program.items[p.item].is_group() { ".text()" } else { "" };
                let back = self.method.names.add("back");
                self.method.line(format!("var {back} = {object}.{field}{text};"));
                backs.insert(p.item, back);
            }
        }
        // The one which was running goes on, and can still come to the end of its statements.
        let mut left_at = format!("{object}.leftAt");
        if let Some(before) = left_before {
            left_at = self.method.names.add("leftAt");
            self.method.line(format!("String {left_at} = {object}.leftAt;"));
            self.method.line(format!("{object}.leftAt = {before};"));
        }
        // The LOCAL-STORAGE of the call which has ended, before the call around it gets its own back.
        if self.world.forgets(id).0 {
            self.method.line(format!("{object}.forgetLocalStorage();"));
        }
        if is_again {
            self.method.line(format!("{object}.restoreFrame({frame});"));
        }
        // What it did to its parameters comes back first: what it gives back is stored after its end, also into an item which
        // is, or is in, one of the arguments, or into RETURN-CODE as one (HRLHLHPDF804).
        for (a, _, p) in &passed {
            if p.changes && !is_based(p) && copy_of(a).is_none() && call.address_of(a).is_none() && self.shared_storage(p, a)?.is_none() {
                let code = self.take_back(id, p, a, &object, backs.get(&p.item).cloned())?;
                self.method.line(code + ";");
            }
        }
        // For Micro Focus: the system area, which GIVING of GOBACK or EXIT PROGRAM, or else
        // the RETURN-CODE of the program, put there (HRLHLHPDF804, HRLHLHPDF907).
        let area = area_of(to.ir).filter(|_| self.ir.rules.by_value == ByValue::SystemArea);
        let gives = gives(to.ir);
        if let Some(size) = area.filter(|_| gives || matches!(call.returning, Some(Returning::Item(_)))) {
            let given = if gives {
                format!("{object}.systemArea()")
            } else if self.world.uses_return_code {
                self.uses_return_code = true;
                let widen = if to.ir.return_code.size == 8 { "" } else { "(long) " };
                return_code_in_area(to.ir, &if to.ir.own_return_code { format!("{widen}{object}.returnCode") } else { format!("{widen}returnCode") })
            } else {
                "0L".into()
            };
            let area = self.method.names.add("area");
            self.method.line(format!("long {area} = {given};"));
            let half = 1u128 << (8 * size - 1);
            let little = self.ir.rules.is_little_endian;
            let Some(kinds) = kinds_given(to.ir, little) else { return self.no(format!("the system area of {name}")) };
            let comp_5 = kinds[0].clone();
            let kind_of_area = if gives { format!("{object}.areaKind") } else { format!("\"{comp_5}\"") };
            // GIVING of the CALL names an item of that type and usage (HRLHLHPDF804).
            let is_short = |r: &Returning| matches!(r, Returning::Item(a) if a.known_size().is_some_and(|own| own < size));
            if let Some(Returning::Item(a)) = returning.filter(|r| is_short(r) || kinds.iter().any(|k| k.starts_with("text-"))) {
                self.takes_given(id, a, &object)?;
            } else if let Some(Returning::Item(a)) = returning {
                let wanted = area_kind(&a.kind, little);
                if kinds.len() > 1 || kinds[0] != wanted {
                    // The message names what was given back, RETURN-CODE or the item after GIVING, as the
                    // interpreter's `not_of_type` does (T0312): `areaName` of the program tells which.
                    let text = match gives {
                        // The words of `not_of_type`, around the name which is only known when the program comes back.
                        true => format!(
                            "{} + {object}.areaName + {}",
                            crate::encoded::quoted_text(&format!("{} gives back ", to.ir.name)),
                            crate::encoded::quoted_text(&format!(", but {} after RETURNING does not have its type and usage", a.name))
                        ),
                        false => crate::encoded::quoted_text(&cobaltite_ir::not_of_type(&to.ir.name, &to.ir.return_code, a)),
                    };
                    let error = match self.world.tells_leaving(id) {
                        true => format!("Cobol.at({left_at}, {text})"),
                        false => format!("new IllegalStateException({text})"),
                    };
                    self.method.line(format!("if (!\"{wanted}\".equals({kind_of_area})) {{\n    throw {error};\n}}"));
                }
            }
            // RETURN-CODE gets it as a MOVE of what was given.
            let (mut area_code, mut limit) = (area.clone(), half);
            if call.returning.is_none() && gives && (self.world.uses_return_code || kinds.iter().any(|k| k.starts_with("text-"))) {
                let bytes = format!("Cobol.pointerBytes({}, {size}, {little}, \"\")", if size < 8 { format!("({area} & 0xFFFFFFFFL)") } else { area.clone() });
                if let Some((on, cases)) = self.moves_of_given(id, &comp_5, &object, &bytes)? {
                    let code = self.method.names.add("code");
                    let value = format!("switch ({on}) {{\n    {}\n    default -> {area};\n}};", cases.join("\n    "));
                    if self.world.tells_leaving(id) {
                        // What is no number is told where the program was left, by the name of what it gave back.
                        self.method.line(format!("long {code};\ntry {{\n    {code} = {}\n}} catch (IllegalArgumentException e) {{\n    throw Cobol.notGiven({bytes}, {object}.areaName, {left_at});\n}}", value.replace('\n', "\n    ")));
                    } else {
                        self.method.line(format!("long {code} = {value}"));
                    }
                    area_code = code;
                    // A number without a sign can be larger than those of the area.
                    limit = 1 << (8 * size).min(63);
                }
            }
            let area = area_code;
            let value = match returning {
                // An address, which GIVING ADDRESS OF gave.
                Some(Returning::Item(a)) if matches!(&*a.kind, Kind::Pointer(_)) => {
                    let address = if size < 8 { format!("({area} & 0xFFFFFFFFL)") } else { area.clone() };
                    let code = self.address_given(a, &address)?;
                    self.method.line(code + ";");
                    None
                }
                // Its bytes, which are COMP-5 of the same size there.
                Some(Returning::Item(a)) if is_comp_5(a, little) => match number_of(a).map(|n| (n.signed, size)) {
                    Some((true, 4)) => Some((a.clone(), Num::new(format!("(int) {area}"), UNARY, Type::Int, half, 0, true))),
                    Some((true, _)) => Some((a.clone(), Num::new(area, PRIMARY, Type::Long, half, 0, true))),
                    Some((false, 4)) => Some((a.clone(), Num::new(format!("({area} & 0xFFFFFFFFL)"), PRIMARY, Type::Long, 2 * half - 1, 0, false))),
                    _ => {
                        let bytes = format!("Cobol.pointerBytes({area}, {size}, {little}, \"\")");
                        let code = self.put_bytes(a, &bytes)?;
                        self.method.line(code + ";");
                        None
                    }
                },
                // Of others the bytes, as the item is described as what was given. A text without the spaces at its
                // end, as in `take_back`.
                Some(Returning::Item(a)) if a.part.is_some() => {
                    let value = if size < 8 { format!("({area} & 0xFFFFFFFFL)") } else { area.clone() };
                    let mut bytes = format!("Cobol.pointerBytes({value}, {size}, {little}, \"\")");
                    let own = a.known_size().unwrap_or(size);
                    if own < size {
                        bytes += &format!(".substring(0, {own})");
                    }
                    let code = self.moved_text(Text::known(bytes, own), a)?;
                    self.method.line(code + ";");
                    None
                }
                Some(Returning::Item(a)) => {
                    let value = if size < 8 { format!("({area} & 0xFFFFFFFFL)") } else { area.clone() };
                    let mut bytes = format!("Cobol.pointerBytes({value}, {size}, {little}, \"\")");
                    if a.size < size {
                        bytes += &format!(".substring(0, {})", a.size);
                    }
                    let keeps_all = a.item.is_some_and(|i| self.program.items[i].is_group()) || Format::of(a).is_some() || matches!(&*a.kind, Kind::Pointer(_));
                    let code = self.put_bytes(a, &if keeps_all { bytes } else { format!("Cobol.strip({bytes})") })?;
                    self.method.line(code + ";");
                    None
                }
                // A MOVE of COMP-5 of its size.
                None if self.world.uses_return_code => {
                    self.uses_return_code = true;
                    Some((self.ir.return_code.clone(), Num::new(area, PRIMARY, Type::Long, limit, 0, true)))
                }
                _ => None,
            };
            if let Some((to, value)) = value {
                let code = assigned(&self.path(&to)?, &self.stored_any(value, &to, false)?);
                self.method.line(code + ";");
            }
            // [MF] What a routine did not tell of the RETURN-CODE goes with it, or is asked where it is stored (UCA051, UCA053).
            if to.ir.follows_statuses && self.ir.follows_statuses && to.ir.own_return_code {
                let marks = if gives { crate::library::AREA_MARKS } else { crate::library::CODE_MARKS };
                match call.returning {
                    None => {
                        self.uses_return_code = true;
                        self.method.line(format!("Cobol.passes({object}.{marks}, {});", crate::library::CODE_MARKS));
                    }
                    Some(_) => self.method.line(format!("Cobol.used({object}.{marks}, \"RETURN-CODE\");")),
                }
            }
        }
        if self.world.uses_return_code && to.ir.own_return_code && call.returning.is_none() && !gives {
            self.uses_return_code = true;
            let (from, own) = (&to.ir.return_code, self.ir.return_code.clone());
            let code = return_code_in_area(to.ir, &format!("{object}.returnCode"));
            if self.ir.rules.by_value != ByValue::SystemArea && !cobaltite_ir::is_same_number(from, &own) {
                // Of another dialect, by a MOVE: S9(4) of IBM keeps four digits (Enterprise COBOL 6.4 Language Reference, p. 24).
                let (java, max) = if from.size == 8 { (Type::Long, i64::MAX as u128 + 1) } else { (Type::Int, i32::MAX as u128 + 1) };
                let value = self.stored_any(Num::new(code, PRIMARY, java, max, 0, true), &own, false)?;
                self.method.line(format!("returnCode = {value};"));
            } else {
                // The low 4 bytes of one of 8 (HRCDRHCDIR5S).
                let cut = if own.size < from.size { "(int) " } else { "" };
                self.method.line(format!("returnCode = {cut}{code};"));
            }
            if to.ir.follows_statuses && self.ir.follows_statuses {
                self.method.line(format!("Cobol.passes({object}.{0}, {0});", crate::library::CODE_MARKS));
            }
        }
        if let (Some(Returning::Item(a)), Some(p)) = (returning, &to.returning) {
            if p.name.is_some() {
                let mut a = returned_to.unwrap_or_else(|| Place { cut: None, ..a.clone() });
                // Another compiler than Micro Focus: "the rules for the MOVE statement are used" (Enterprise COBOL 6.5 Language Reference,
                // CALL, RETURNING phrase, p. 332), so the characters of an edited item are edited once more.
                let is_edited = matches!(&*a.kind, Kind::Edited(_) | Kind::NationalEdited(_)) && to.ir.returning_storage.is_none()
                    && !cobaltite_ir::returns_bytes(to.ir.rules.by_value, &a.kind);
                if is_edited {
                    // The first of the two steps can change what a subscript of the item has.
                    a = self.held_returning(&a)?;
                }
                // Bytes which are no number are found when the program comes back, as by the interpreter.
                if p.is_area && to.ir.returning_storage.is_none() && has_digits(&a.kind) {
                    let bytes = backs.get(&p.item).cloned().unwrap_or_else(|| format!("{object}.{}.text()", p.name.as_ref().expect("a parameter which is used")));
                    if let Some(value) = Format::of_item(&to.ir.rules, to.program, p.item).and_then(|n| n.decoded(p.size, &bytes, to.program.items[p.item].name.as_deref().unwrap_or("FILLER"))) {
                        let given = crate::encoded::quoted_text(to.ir.returning.as_ref().map_or("", |r| &r.name));
                        let given_back = self.method.names.add("givenBack");
                        self.method.line(format!("try {{\n    var {given_back} = {value};\n}} catch (IllegalArgumentException e) {{\n    throw Cobol.notGiven({bytes}, {given}, {left_at});\n}}"));
                    }
                }
                if !self.is_same_storage(p, &a)? {
                    let from = backs.get(&p.item).cloned();
                    // [MF] The same storage, which the CALL copies: all the bytes come back. Else the value is moved.
                    let code = match to.ir.returning_storage {
                        Some(_) if a.part.is_some() => {
                            let text = self.text_left(id, p, &object, from)?;
                            self.moved_text(Text::known(text, p.size), &a)?
                        }
                        Some(_) => self.take_back(id, p, &a, &object, from)?,
                        None => self.take_returned(id, p, &a, &object, from)?,
                    };
                    self.method.line(code + ";");
                }
                if is_edited {
                    let mut code = self.moved(&Operand::Item(a.clone()), &a)? + ";";
                    if matches!(&*a.kind, Kind::Edited(e) if e.is_numeric) {
                        // Characters which its picture does not show are found when the program comes back.
                        let (bytes, given) = (self.bytes_of(&a)?.code, to.ir.returning.as_ref().map_or("", |r| &r.name));
                        let given = crate::encoded::quoted_text(given);
                        code = format!("try {{\n    {code}\n}} catch (NumberFormatException e) {{\n    throw Cobol.notGiven({bytes}, {given}, {left_at});\n}}");
                    }
                    self.method.line(code);
                }
            } else if to.ir.returning_storage.is_none() {
                return self.no(format!("CALL with RETURNING of {name}, which does not set what it returns"));
            }
        }
        if let (Some(Returning::Item(a)), None, None) = (returning, &to.returning, area) {
            if !is_outer {
                return self.no(format!("CALL with RETURNING of {name}, which is contained in another program"));
            }
            // A MOVE of its RETURN-CODE, which an int holds, or a long with RTNCODE-SIZE"8" (HRCDRHCDIR5S).
            let code = format!("{object}.returnCode");
            let code = match floating_of(a) {
                Some(_) => assigned(&self.path(a)?, &code),
                None => {
                    let target = self.path(a)?;
                    let (java, max) = if to.ir.return_code.size == 8 { (Type::Long, i64::MAX as u128 + 1) } else { (Type::Int, i32::MAX as u128 + 1) };
                    let value = self.stored_any(Num::new(code, PRIMARY, java, max, 0, true), a, false)?;
                    assigned(&target, &value)
                }
            };
            self.method.line(code + ";");
        }
        // The item of RETURNING has its value now (`undefined::call_forgotten_before`); that of INVOKE is told where `invoke` ends.
        if let (Some(Returning::Item(a)), None, true) = (returning, &self.invoked, self.tracks_undefined()) {
            self.defines(a, crate::looks::Form::There)?;
        }
        if to.ir.is_initial {
            self.memory_outlives(id);
            self.start_anew(id);
        }
        Ok(())
    }

    /// [MF] The check of what program `id` gave back, where `to` after RETURNING or one of the items given back is shorter than the
    /// system area ([`cobaltite_ir::refused_given`]): by the type and usage and the name of what was given.
    fn takes_given(&mut self, id: usize, to: &Place, object: &str) -> Result<()> {
        let there = self.world.all[id].1;
        let mut cases: Vec<(String, String)> = Vec::new();
        let mut taken: Vec<String> = Vec::new();
        for b in &there.blocks {
            let End::Leave { given: Some(g), .. } = &b.end else { continue };
            let label = format!("\"{} \" + {}", kind_given(there, g), crate::encoded::quoted_text(&g.name));
            match cobaltite_ir::refused_given(there, g, to) {
                None => taken.push(label),
                Some(text) if !cases.iter().any(|c| c.0 == label) => cases.push((label, text)),
                Some(_) => {}
            }
        }
        // Without GIVING it is the RETURN-CODE, as COMP-5 of the size of the area.
        if let Ok((size, number)) = cobaltite_ir::system_area(there) {
            let code = Place { kind: Rc::new(Kind::Number(number)), size, ..there.return_code.clone() };
            let label = format!("\"{} \" + {}", kind_given(there, &code), crate::encoded::quoted_text(&code.name));
            if let Some(text) = cobaltite_ir::refused_given(there, &code, to).filter(|_| !taken.contains(&label) && !cases.iter().any(|c| c.0 == label)) {
                cases.push((label, text));
            }
        }
        for (label, text) in cases {
            let text = crate::encoded::quoted_text(&text);
            self.method.line(format!("if (({label}).equals({object}.areaKind + \" \" + {object}.areaName)) {{\n    throw new IllegalStateException({text});\n}}"));
        }
        Ok(())
    }

    /// [MF] What a `switch` has to tell apart where RETURN-CODE gets what a program gave back, as a MOVE of it (HRLHLHPDF804),
    /// and its cases: all but a number which the area has as its value already. `None` if there are only those. A CALL of a name
    /// in an item can be for any program, so what is no number ends the run only where it is given back.
    fn moves_of_given(&self, id: usize, comp_5: &str, object: &str, bytes: &str) -> Result<Option<(String, Vec<String>)>> {
        let name = self.world.names[id].clone();
        let mut given: Vec<(String, &Place)> = Vec::new();
        for b in &self.world.all[id].1.blocks {
            let End::Leave { given: Some(g), .. } = &b.end else { continue };
            let kind = kind_given(self.world.all[id].1, g);
            if !given.iter().any(|(k, x)| *k == kind && x.kind == g.kind && x.name == g.name) {
                given.push((kind, g));
            }
        }
        let is_value = |kind: &str, g: &Place| kind == comp_5 && number_of(g).is_some_and(|n| n.scale == 0 && n.signed);
        if given.iter().all(|(kind, g)| is_value(kind, g)) {
            return Ok(None);
        }
        // Items of one type and usage can still be described differently, as PIC 9(4) and PIC S9(2)V99: then by the name too.
        let differ = |(kind, g): &(String, &Place)| kind == comp_5 && !is_value(kind, g) || given.iter().any(|(k, x)| k == kind && x.kind != g.kind)
            // The text of a refusal has the name.
            || kind.starts_with("text-");
        let by_name = given.iter().any(differ);
        let mut cases: Vec<(String, String)> = Vec::new();
        for (kind, g) in &given {
            if is_value(kind, g) {
                continue;
            }
            if let Some(text) = cobaltite_ir::refused_return_code(self.world.all[id].1, g, &self.ir.unspecified) {
                let label = if by_name { format!("\"{kind} \" + {}", crate::encoded::quoted_text(&g.name)) } else { format!("\"{kind}\"") };
                let code = format!("throw new IllegalStateException({})", crate::encoded::quoted_text(&text));
                if !cases.iter().any(|c| c.0 == label) {
                    cases.push((label, code));
                }
                continue;
            }
            // As a MOVE has it, without what is after the point. Of 8 bytes without a sign the low 64 bits, as RETURN-CODE keeps them.
            let value = match &*g.kind {
                Kind::Number(n) => {
                    // Of one which has room for more than its PICTURE all its bits, and of one with P the digits.
                    let repr = if n.repr == Repr::WholeBinary { Repr::Native { is_little: false } } else { n.repr };
                    let (n, scale) = (crate::numbers::storage(cobaltite_runtime::Number { repr, ..*n }), if is_scaled(n) { n.scale } else { 0 });
                    let shift = if scale == 0 { String::new() } else { format!(".movePointLeft({scale})") };
                    crate::stored::decimal(&n, g.size, bytes, &g.name).map(|code| code + &shift)
                }
                Kind::Floating(_) => Format::of(g).and_then(|f| f.decoded(g.size, bytes, &g.name)).filter(|code| code.starts_with("Cobol.")).map(|code| format!("Cobol.exact({code})")),
                Kind::Edited(e) if e.is_numeric => {
                    let name = if e.others_are_zero() { "deEditOrZero" } else { "deEdit" };
                    Some(format!("Cobol.{name}({bytes}, {}, {})", crate::texts::quoted(&e.codes()), e.scale()))
                }
                // Characters are an unsigned integer, and the bytes of an address are taken as characters.
                Kind::Text | Kind::RightText | Kind::Pointer(_) | Kind::Edited(_) | Kind::Dbcs(..) => Some(format!("Cobol.number({bytes}, 38)")),
                Kind::National | Kind::RightNational | Kind::NationalEdited(_) | Kind::Bits(_) | Kind::Object => None,
                // [MF] An external floating-point item gives no number in the system area yet (slice 2).
                Kind::ExternalFloat(_) => None,
            };
            // `give_back` refuses an object reference, and only that program is told of. The IR refuses national items, bits and
            // hexadecimal floating point for Micro Focus, the only one with a system area.
            if matches!(&*g.kind, Kind::Object) {
                continue;
            }
            let Some(value) = value else { return self.no(format!("internal error: no MOVE to RETURN-CODE of {}, which {name} gives back", g.name)) };
            let code = format!("{value}.longValue()");
            let label = if by_name { format!("\"{kind} \" + {}", crate::encoded::quoted_text(&g.name)) } else { format!("\"{kind}\"") };
            match cases.iter().find(|c| c.0 == label) {
                // The name of an item has those of its groups where it is there twice, so it has one description.
                Some(c) if c.1 != code => return self.no(format!("internal error: two descriptions of {}, which {name} gives back", g.name)),
                Some(_) => {}
                None => cases.push((label, code)),
            }
        }
        let on = if by_name { format!("{object}.areaKind + \" \" + {object}.areaName") } else { format!("{object}.areaKind") };
        Ok(Some((on, cases.into_iter().map(|(label, code)| format!("case {label} -> {code};")).collect())))
    }

    /// The program and those in it, and in these.
    fn with_contained(&self, id: usize) -> Vec<usize> {
        let mut out = vec![id];
        let mut i = 0;
        while let Some(&outer) = out.get(i) {
            out.extend((0..self.world.parents.len()).filter(|&c| self.world.parents[c] == Some(outer)));
            i += 1;
        }
        out
    }

    /// [MF] CANCEL: what the program and those in it have from CBL_ALLOC_MEM goes with them (HRCLRHCALL1B).
    fn memory_ends(&mut self, id: usize) {
        if self.world.allocates {
            let owners: Vec<String> = self.with_contained(id).into_iter().map(|i| crate::encoded::quoted_text(&self.world.classes[i])).collect();
            self.method.line(format!("Cobol.Addresses.ended({});", owners.join(", ")));
        }
    }

    /// [MF] The end of an INITIAL program, whose memory is the point UCA077.
    fn memory_outlives(&mut self, id: usize) {
        if !self.world.allocates {
            return;
        }
        for i in self.with_contained(id) {
            let program = self.world.all[i].1;
            let point = crate::library::decided("UCA077", &program.unspecified, &cobaltite_runtime::memory::of_initial(&program.name));
            self.method.line(format!("Cobol.Addresses.outlives({}, {point});", crate::encoded::quoted_text(&self.world.classes[i])));
        }
    }

    /// The next call of a program starts with its data as they were at first.
    fn start_anew(&mut self, id: usize) {
        let object = self.object_of(id);
        if self.world.forgets(id).1 {
            self.method.line(format!("{object}.forgetStorage();"));
        }
        if self.files_of(id) {
            self.closed.push(id);
            self.method.line(format!("{object}.closeFiles();"));
        }
        self.method.line(format!("{object} = new {}();", self.world.classes[id]));
    }

    /// Whether two places can be the same storage, whatever their subscripts
    /// are.
    pub fn can_overlap(&self, a: &Place, b: &Place) -> bool {
        self.world.can_overlap(self.id, a, b)
    }

    /// The `Cobol.Area` with an item, if the parameter is to be the same.
    fn shared_storage(&mut self, p: &Parameter, a: &Place) -> Result<Option<String>> {
        let Some(item) = a.item.filter(|&i| p.is_shared && self.is_viewed(i)) else { return Ok(None) };
        // [MF] How much there is behind a part which can go beyond its item is looked at when the program runs (`Cobol.shareFrom`).
        let is_beyond = a.part.as_ref().is_some_and(|part| part.can_leave_item);
        if p.size > a.size && !p.is_unbounded && !is_beyond {
            return self.no(format!("CALL with {}, which is shorter than the parameter", a.name));
        }
        self.area_of(item, a).map(Some)
    }

    /// Whether the parameter is the storage of the item during the call, so that nothing is copied back.
    fn is_same_storage(&mut self, p: &Parameter, a: &Place) -> Result<bool> {
        Ok(self.shared_storage(p, &Place { cut: None, ..a.clone() })?.is_some())
    }

    /// `value`, in a local variable if the program which is called can be running: see `keeps_given`.
    pub(crate) fn kept(&mut self, value: String) -> String {
        if !self.keeps_given {
            return value;
        }
        let name = self.method.names.add("before");
        self.method.line(format!("var {name} = {value};"));
        name
    }

    /// The area which a parameter is to share. If the program which is called can be running, `area` can be a parameter of
    /// it, which gets other storage: then a view of the storage which it is now.
    fn shared_view(&mut self, area: String) -> String {
        if !self.keeps_given {
            return area;
        }
        let name = self.method.names.add("view");
        self.method.line(format!("Cobol.Area {name} = {area}.shifted(0);"));
        name
    }

    /// Refuses a CALL. An INVOKE, and a CALL of a name in an item, end the run when they are made, as the method or program
    /// is only one which they can be for; for the CALL a note tells it.
    fn no_call(&mut self, text: String) -> Result<()> {
        let statement = match (self.invoked.is_some(), self.by_item) {
            (true, _) => "INVOKE",
            (false, true) => {
                self.note(format!("the run ends here if it is this program: {text}"));
                "CALL"
            }
            (false, false) => return self.no(format!("CALL: {text}")),
        };
        let text = crate::encoded::quoted_text(&format!("not supported in Java: {statement}: {text}"));
        self.method.line(format!("if (true) {{\n    throw new IllegalStateException({text});\n}}"));
        Ok(())
    }

    /// Whether the program or method which is called can change a subscript of a place.
    fn can_move(&self, id: usize, call: &Call, a: &Place) -> bool {
        let mut subscripts = Vec::new();
        a.subscripts.iter().for_each(|s| crate::data::expression(&s.value, &mut subscripts));
        let given = |q: &Place| call.arguments.iter().any(|x| call.copy_of(&x.place).is_none() && self.can_overlap(q, &x.place));
        subscripts.into_iter().any(|q| is_return_code(q) || is_linage_counter(q) || given(q) || self.world.has_aliases(self.id, q) || self.world.is_changed_in(self.id, &[id], q))
    }

    /// What a CALL copies BY CONTENT or BY VALUE, or has the address of, is found before the program is looked for, whether
    /// there is one and whether it uses the parameter or not.
    fn check_copied(&mut self, call: &Call) -> Result<()> {
        let copied = call.copies.iter().filter_map(|(_, from)| if let Operand::Item(p) = from { Some(p) } else { None });
        let addressed = call.addresses.iter().filter_map(|(_, at)| if let ir::Address::Of(p) = at { Some(p) } else { None });
        let places: Vec<Place> = copied.chain(addressed).cloned().collect();
        places.iter().try_for_each(|p| self.check_occurrence(p))
    }

    /// Ends the program here if a subscript of this place, the number of occurrences which its length depends on, or its reference
    /// modification is out of range now.
    pub(crate) fn check_occurrence(&mut self, a: &Place) -> Result<()> {
        let Some(cut) = &a.cut else {
            let held = self.held_place(a, true)?;
            if let (Some(part), None) = (&held.part, held.known_size()) {
                self.measured_part(&held, part, held.size / part.width)?;
            }
            return Ok(());
        };
        self.held_place(&Place { cut: None, part: None, ..a.clone() }, true)?;
        let Some(part) = &a.part else { return self.check_counts(&a.name, cut) };
        // Within the occurrences which are there.
        let length = self.length_after(0, a, cut)?;
        let name = self.method.names.add("size");
        self.method.line(format!("int {name} = {};", if part.width == 1 { length } else { format!("({length}) / {}", part.width) }));
        cut.within.iter().try_for_each(|c| self.check_counts(&a.name, c))?;
        self.measured_part(a, part, name)?;
        Ok(())
    }

    /// The place with each subscript which is no literal in a local variable, declared here: the occurrence which it is
    /// now, whatever the program which is called does to the subscripts. One out of range ends the program here. The same for
    /// where its reference modification starts. `reaches`: where it can be out of its own range (`leaves_range`), that is
    /// looked at where the place is used.
    fn held_place(&mut self, a: &Place, reaches: bool) -> Result<Place> {
        let mut a = a.clone();
        let is_reached = a.item.is_some_and(|i| self.is_reached(i));
        for s in &mut a.subscripts {
            s.value = self.held_occurrence(s, &a.name, reaches && can_leave(s, is_reached))?;
        }
        self.hold_part(&mut a)?;
        Ok(a)
    }

    /// [MF] The same for the item after RETURNING of a CALL or INVOKE: where subscripts which can be out of their own range lead to is looked
    /// at here, before the statement does anything, as run does (`held_subscripts`).
    pub(crate) fn held_returning(&mut self, a: &Place) -> Result<Place> {
        let is_reached = a.item.is_some_and(|i| self.is_reached(i));
        let mut held = self.held_place(&Place { part: None, ..a.clone() }, is_reached)?;
        if let Some(last) = self.reached_indexes(&held)?.and_then(|all| all.last().cloned()) {
            self.method.line(format!("{last};"));
        }
        held.part = a.part.clone();
        self.hold_part(&mut held)?;
        Ok(held)
    }

    /// Where the reference modification of a place starts, in a local variable, if it is no literal and the size of the place is known.
    fn hold_part(&mut self, a: &mut Place) -> Result<()> {
        if let Some(part) = a.part.clone().filter(|part| part.can_leave_item && a.known_size().is_some()) {
            let start = match crate::places::literal(&part.start) {
                Some(_) => part.start.clone(),
                None => {
                    let start = self.integer_of_part(&part.start)?.code;
                    let at = self.method.names.add("at");
                    self.method.line(format!("int {at} = {start};"));
                    self.local_number(at)
                }
            };
            if let Some(length) = part.length.clone() {
                if self.found_beyond(a, &part, start.clone(), length)? {
                    a.part = Some(Box::new(ir::Part { start, ..*part }));
                    return Ok(());
                }
            }
        }
        if let (Some(size), whole) = (a.known_size(), a.size) {
            if let Some(part) = a.part.as_mut().filter(|part| crate::places::literal(&part.start).is_none()) {
                let start = self.integer_of_part(&part.start)?.code;
                let at = self.method.names.add("at");
                self.method.line(format!("int {at} = {start};"));
                let (name, least) = (crate::encoded::quoted_text(&a.name), if part.may_be_empty { 0 } else { 1 });
                self.method.line(format!("Cobol.checkPartOf({name}, {at}, {}, {least}, {});", size / part.width, whole / part.width));
                part.start = self.local_number(at);
            }
        }
        Ok(())
    }

    /// A subscript of the item `name` in a local variable, declared here, or the literal which it is.
    fn held_occurrence(&mut self, s: &ir::Subscript, name: &str, reaches: bool) -> Result<ir::Expression> {
        if crate::places::literal(&s.value).is_some() {
            return Ok(s.value.clone());
        }
        let index = match reaches {
            // Where that leads to is looked at where the place is used.
            true => self.reaching_occurrence(&s.value, s.max, s.stride, name)?,
            false => self.checked_occurrence(&s.value, s.max, name)?,
        };
        let at = self.method.names.add("at");
        self.method.line(format!("int {at} = {index} + 1;"));
        Ok(self.local_number(at))
    }

    /// The local variable `name`, an `int`, as an expression of the IR.
    pub(crate) fn local_number(&mut self, name: String) -> ir::Expression {
        // As the places which the IR makes for itself, far from those.
        let address = usize::MAX - self.temporaries.len();
        self.temporaries.insert(address, name.clone());
        let kind = Rc::new(Kind::Number(cobaltite_runtime::Number::counter(9)));
        let area = ir::Area::Own;
        ir::Expression::Item(Place { name, area, address, size: 4, kind, subscripts: Vec::new(), cut: None, slides: None, part: None, item: None })
    }

    /// Where a part starts and how many characters it has, in local variables, which are declared here. The program ends here if it is not
    /// within the item `a`, which has `whole` characters, or [MF] in the storage there if it can go beyond the item.
    pub(crate) fn measured_part(&mut self, a: &Place, part: &ir::Part, whole: impl std::fmt::Display) -> Result<(String, String)> {
        let (at, length) = (self.method.names.add("at"), self.method.names.add("length"));
        let start = self.integer_of_part(&part.start)?.code;
        self.method.line(format!("int {at} = {start};"));
        let code = match &part.length {
            Some(length) => self.integer_of_part(length)?.code,
            None => format!("{whole} - {at} + 1"),
        };
        self.method.line(format!("int {length} = {code};"));
        let least = if part.may_be_empty { 0 } else { 1 };
        let (start, count) = (self.local_number(at.clone()), self.local_number(length.clone()));
        if !self.found_beyond(a, part, start, count)? {
            self.method.line(format!("Cobol.checkPartOf({}, {at}, {length}, {least}, {whole});", crate::encoded::quoted_text(&a.name)));
        }
        Ok((at, length))
    }

    /// [MF] For a part which can go beyond its item: ends the program here if it is not in the storage there. False if Java looks for
    /// it in the item only.
    fn found_beyond(&mut self, a: &Place, part: &ir::Part, start: ir::Expression, length: ir::Expression) -> Result<bool> {
        if !part.can_leave_item {
            return Ok(false);
        }
        let part = Some(Box::new(ir::Part { start, length: Some(length), ..part.clone() }));
        let Some(code) = self.based_part(&Place { part, cut: None, ..a.clone() })? else { return Ok(false) };
        self.method.line(format!("{code};"));
        Ok(true)
    }

    /// [MF] The item after RETURNING of an INVOKE, with its subscripts and its part as they are now: see [`Self::held_place`]. Here the
    /// length of the part is in a local variable too if no number in the program tells it.
    pub(crate) fn held_for_invoke(&mut self, a: &Place) -> Result<Place> {
        let mut a = self.held_returning(a)?;
        if let (Some(part), None) = (a.part.clone(), a.known_size()) {
            let (at, length) = self.measured_part(&a, &part, a.size / part.width)?;
            let start = self.local_number(at);
            a.part = Some(Box::new(ir::Part { start, length: Some(self.local_number(length)), ..*part }));
        }
        Ok(a)
    }

    /// [MF] The item after RETURNING of a CALL or INVOKE of program `id`, if it is a part whose length no number in the program tells: with
    /// where it starts in a local variable, declared here, and the length which it has to have. The program ends here if it is not within its
    /// item, longer than the system area (UCA022), or not as long as what is given back (HRLHLHPDF804), as in the interpreter.
    fn settled_part(&mut self, id: usize, call: &Call) -> Result<Option<Returning>> {
        let by_value = self.ir.rules.by_value;
        let there = self.interfaces[id].ir;
        let Some(Returning::Item(a)) = call.returning.filter(|_| cobaltite_ir::holds_returning_subscripts(&self.ir.rules)) else { return Ok(None) };
        let (Some(part), None, Ok(Some(size))) = (&a.part, a.known_size(), cobaltite_ir::given_size(by_value, there)) else { return Ok(None) };
        let mut a = self.held_returning(&Place { cut: None, part: None, ..a.clone() })?;
        let (width, whole) = (part.width, a.size / part.width);
        let (at, length) = self.measured_part(&a, part, whole)?;
        let bytes = if width == 1 { length.clone() } else { format!("{length} * {width}") };
        let ends = |test: String, text: String| {
            let (before, after) = text.split_once('\u{1}').unwrap_or((&text, ""));
            let mut code = crate::encoded::quoted_text(before);
            if text.contains('\u{1}') {
                code += &format!(" + {} + {}", if width == 1 { length.clone() } else { format!("({bytes})") }, crate::encoded::quoted_text(after));
            }
            format!("if ({test}) {{\n    throw new IllegalStateException({code});\n}}")
        };
        // INVOKE has no system area.
        if let Some(area) = self.ir.system_area.filter(|_| self.invoked.is_none()) {
            let text = cobaltite_ir::beyond_system_area(&a.name, '\u{1}', area, &self.ir.unspecified);
            self.method.line(ends(format!("{bytes} > {area}"), text));
        }
        self.method.line(ends(format!("{bytes} != {size}"), cobaltite_ir::not_of_size(by_value, there, &a, '\u{1}')));
        let start = self.local_number(at);
        let length = ir::Expression::Number(cobaltite_runtime::Decimal::new((size / width) as i128, 0));
        a.part = Some(Box::new(ir::Part { start, length: Some(length), may_be_empty: false, ..(**part).clone() }));
        Ok(Some(Returning::Item(a)))
    }

    /// A place with its subscripts as [`Self::held_place`] has them, and the start and the length of its reference modification in local
    /// variables too, which are looked at where the part is used.
    pub(crate) fn held_at(&mut self, p: &Place) -> Result<Place> {
        let mut p = p.clone();
        let is_reached = p.item.is_some_and(|i| self.is_reached(i));
        for s in &mut p.subscripts {
            s.value = self.held_occurrence(s, &p.name, can_leave(s, is_reached))?;
        }
        if let Some(part) = &mut p.part {
            for (e, name) in std::iter::once((&mut part.start, "start")).chain(part.length.as_mut().map(|e| (e, "length"))) {
                if crate::places::literal(e).is_some() {
                    continue;
                }
                let value = self.integer_of_part(e)?;
                let name = self.method.names.add(name);
                self.method.line(format!("int {name} = {};", value.code));
                *e = self.local_number(name);
            }
        }
        Ok(p)
    }

    /// A parameter whose address the program uses is where the argument is, and has its address,
    /// as the interpreter gives them when the program starts: in the order of the records.
    /// `is_entry`: an entry point of an ENTRY statement is called.
    fn tell_addresses(&mut self, id: usize, call: &Call, object: &str, is_entry: bool) -> Result<Vec<String>> {
        let mut copies = Vec::new();
        let interfaces = self.interfaces.clone();
        let to = &interfaces[id];
        for b in &to.ir.based {
            let Some(n) = b.parameter else { continue };
            let field = to.parameters.get(n).and_then(|p| p.name.clone());
            let (address, from_copy) = match call.arguments.get(n) {
                // [MF] STICKY-LINKAGE"2": a parameter which the call does not pass keeps its link (HRCDRHCDIR6S), which
                // the field of the class keeps from the call before, and NULL at the first call and after CANCEL.
                // With "1" so do those of the program when an ENTRY is called, which has no USING here. A link to a copy
                // BY CONTENT of the call before ends the run when the parameter is not passed, as in the interpreter.
                None if b.kept || is_entry && b.kept_at_entry => {
                    if let Some(field) = &field {
                        let value = if b.kept { "2" } else { "1" };
                        let text = cobaltite_ir::programs::kept_copy(&b.name, value);
                        self.method.line(format!("if ({object}.{field}.fromCopy()) throw new IllegalStateException({});", crate::encoded::quoted_text(&text)));
                    }
                    continue;
                }
                None => ("0L".to_string(), false),
                // A copy BY CONTENT or BY VALUE is a piece of storage of its own, until the
                // program comes back.
                Some(a) if call.copy_of(&a.place).is_some() => {
                    let size = a.place.size;
                    let bytes = match call.copy_of(&a.place).expect("a copy") {
                        // The bytes as they are, or a value of the same description.
                        Operand::Item(from) if from.size == size && (from.kind == a.place.kind || matches!(&*from.kind, Kind::Text)) => self.bytes_of(from)?.full,
                        Operand::Number(n, digits) => {
                            let mut bytes = vec![0; size];
                            if cobaltite_runtime::with_nearest_floats(self.ir.rules.rounds_moved_floats, || move_to(&a.place.kind, &mut bytes, Source::Literal(*n, *digits))).is_err() {
                                return self.no(format!("CALL with {} for {}", a.place.name, b.name));
                            }
                            crate::texts::quoted(&bytes)
                        }
                        from @ (Operand::Text(_) | Operand::Figurative(_)) if matches!(&*a.place.kind, Kind::Text) => self.text(from, size)?.code,
                        _ => return self.no(format!("CALL with a copy of {} for {}, whose address {} uses, which is not described as it", a.place.name, b.name, self.world.names[id])),
                    };
                    let copy = self.method.names.add("copy");
                    self.method.line(format!("Cobol.Area {copy} = new Cobol.Area({size}, {bytes});"));
                    copies.push(copy.clone());
                    (format!("Cobol.address({copy}, {copy}, 0, {size})"), true)
                }
                Some(a) if call.address_of(&a.place).is_some() || a.place.item.is_none() => {
                    return self.no(format!("CALL with a copy of {} for {}, whose address {} uses, as Java does not give addresses to copies", a.place.name, b.name, self.world.names[id]));
                }
                Some(a) => {
                    if a.place.item.is_some_and(|i| self.is_based_outside(self.record_of(i))) {
                        return self.no(crate::pointers::passed_from_outside(&a.place.name));
                    }
                    let address = self.pointer_value(&Address::Of(Place { cut: None, ..a.place.clone() }))?;
                    // Without the rules of GnuCOBOL what has no address cannot be passed: here a parameter of this program, as
                    // `check_have_storage` has the other records.
                    let record = a.place.item.map(|i| self.record_of(i));
                    let address = match record.and_then(|r| self.ir.based_with(r)).filter(|b| b.parameter.is_some()) {
                        Some(b) if !self.ir.rules.has_gnucobol_pointers() => format!("Cobol.argumentAt({address}, {})", crate::encoded::quoted_text(&b.name)),
                        _ => address,
                    };
                    (address, false)
                }
            };
            match field {
                Some(field) => self.method.line(format!("{object}.{field}.pointTo({address}, {from_copy});")),
                // The address is given all the same.
                None if address != "0L" => self.method.line(format!("{address};")),
                None => {}
            }
        }
        Ok(copies)
    }

    /// The Java type of the field of a parameter which is a number.
    fn parameter_type(&self, id: usize, p: &Parameter) -> Option<&'static str> {
        let to = &self.interfaces[id];
        Format::of_item(&to.ir.rules, to.program, p.item)?.java(p.size)
    }

    /// The value of an item in the Java type of the field of a parameter, where both hold the same number or pointer. None
    /// where the bytes have to be given instead.
    fn value_for(&mut self, id: usize, p: &Parameter, a: &Place) -> Result<Option<String>> {
        let is_pointer = is_same_pointer(&self.interfaces[id], p, a);
        if !is_pointer && !is_same_number(&self.interfaces[id], p, a) {
            return Ok(None);
        }
        let there = self.parameter_type(id, p);
        let here = self.format_of(a).and_then(|f| f.java(a.size));
        let code = self.path(a)?;
        Ok(if is_pointer { Some(code) } else { here.zip(there).and_then(|(here, there)| as_type(code, here, there)) })
    }

    /// [MF] What gives the item of RETURNING of the program what is in the one of the CALL or INVOKE: they are the same
    /// storage (`cobaltite_ir::Program::returning_storage`). Where something else can see it during the call, such as a
    /// parameter with the same argument, Java shares it as well (`sharing.rs`); else it copies it before the call and, by
    /// `take_back`, after it. Object references cannot be shared: refused, unless nothing can tell (`is_told_apart`). The place is
    /// that of the item, whose occurrence is found here once. No code if the program does not use the item, or sets it
    /// before it reads it or ends.
    fn give_returning(&mut self, id: usize, call: &Call, object: &str) -> Result<(Option<Place>, Option<String>)> {
        let interfaces = self.interfaces.clone();
        let to = &interfaces[id];
        let (Some(Returning::Item(a)), Some(p), Some(_)) = (call.returning, &to.returning, to.ir.returning_storage) else { return Ok((None, None)) };
        let a = self.held_returning(&Place { cut: None, ..a.clone() })?;
        let Some(name) = p.name.as_ref() else { return Ok((Some(a), None)) };
        let shared = self.is_same_storage(p, &a)?;
        for (k, (x, q)) in call.arguments.iter().zip(&to.parameters).enumerate() {
            let is_reference = matches!(x.passing, Passing::Reference) && !x.is_copy && q.name.is_some();
            if is_reference && self.can_overlap(&a, &x.place) && !(shared && self.is_same_storage(q, &x.place)?) && (q.changes || is_told_apart(to.ir, k)) {
                return self.no(format!("CALL or INVOKE of {} with {} after USING BY REFERENCE and {} after RETURNING, which are the same storage (HRLHLHDPF602), and which Java copies here", self.world.names[id], x.place.name, a.name));
            }
        }
        if let Some(area) = self.shared_storage(p, &a)? {
            // One whose address is used also knows the piece of storage, for that.
            let code = if self.world.sharing.addressed[id].contains(&parameter_number(to, p)) {
                let (first, size) = self.piece_code(a.item.expect("an item which is shared"))?;
                format!("Cobol.shareWith({object}.{name}, {area}, {first}, {size})")
            } else {
                let area = self.shared_view(area);
                match self.world.sharing.behind[id].contains(&parameter_number(to, p)) {
                    true => {
                        let (first, size) = self.piece_behind(a.item.expect("an item which is shared"), &a)?;
                        format!("Cobol.shareWith({object}.{name}, {area}, {first}, {size})")
                    }
                    false => format!("{object}.{name}.shareWith({area})"),
                }
            };
            return Ok((Some(a), Some(code)));
        }
        if p.is_set_first && !p.is_area && p.size == a.size {
            return Ok((Some(a), None));
        }
        // [MF] ADDRESS OF a record: its address, which is no field. Only here, as `value_for` refuses it as an argument.
        if !self.is_method() && self.based_at(&a).is_some() && is_pointer_item(&interfaces[id], p, &a) {
            let value = self.pointer_value(&Address::In(a.clone()))?;
            if p.is_area {
                // The pointer has an area there, as it is redefined or its own address is used: it gets the bytes.
                let little = self.ir.rules.has_little_pointers();
                let bytes = format!("Cobol.pointerBytes({value}, {}, {little}, {})", p.size, crate::encoded::quoted_text(&a.name));
                let code = self.give(id, p, &a.name, Text::known(bytes, p.size), object)?;
                return Ok((Some(a), Some(code)));
            }
            let code = assigned(&format!("{object}.{name}"), &self.kept(value));
            return Ok((Some(a), Some(code)));
        }
        if let Some(value) = self.value_for(id, p, &a)? {
            let code = assigned(&format!("{object}.{name}"), &self.kept(value));
            return Ok((Some(a), Some(code)));
        }
        let text = self.bytes_of(&a)?;
        let code = self.give(id, p, &a.name, text, object)?;
        Ok((Some(a), Some(code)))
    }

    /// The pointer `to`, or the record whose address it is, gets `address`, which a program gave back.
    fn address_given(&mut self, to: &Place, address: &str) -> Result<String> {
        match self.based_at(to).filter(|_| !self.is_method()) {
            Some(record) => {
                self.check_not_parameter(record)?;
                Ok(format!("{}.pointTo({address})", self.area_name(record)?))
            }
            None => Ok(assigned(&self.path(to)?, address)),
        }
    }

    /// Gives the parameter what is in an item.
    fn pass(&mut self, id: usize, p: &Parameter, a: &Place, object: &str) -> Result<String> {
        // BY CONTENT has a number as its characters.
        let number = a.item.and_then(|i| self.format(i)).filter(|_| a.part.is_none());
        let a = &match number {
            Some(n) => Place { kind: Rc::new(n.kind()), ..a.clone() },
            None => a.clone(),
        };
        if let Some(value) = self.value_for(id, p, a)? {
            let name = p.name.as_ref().expect("a parameter which is used");
            return Ok(assigned(&format!("{object}.{name}"), &self.kept(value)));
        }
        let text = self.bytes_of(a)?;
        self.give(id, p, &a.name, text, object)
    }

    /// Gives the parameter what is BY VALUE. Its copy in `a` is of no use here.
    fn give_value(&mut self, id: usize, p: &Parameter, a: &Place, passing: &Passing, object: &str) -> Result<String> {
        let there = Format::of_item(&self.interfaces[id].ir.rules, self.interfaces[id].program, p.item);
        match passing {
            Passing::Value(Operand::Item(from)) if is_same_pointer(&self.interfaces[id], p, from) => self.pass(id, p, from, object),
            Passing::Value(Operand::Item(from)) if there.is_some() && there.map(Format::kind) == Format::of(from).map(Format::kind) && p.size == from.size => {
                self.pass(id, p, from, object)
            }
            Passing::Value(Operand::Item(from)) if there.is_none() && p.size == 1 && a.size == 1 => {
                let text = self.bytes_of(from)?;
                self.give(id, p, &a.name, text, object)
            }
            Passing::Value(from @ (Operand::Text(_) | Operand::Figurative(_))) if there.is_none() && p.size == 1 => {
                let text = self.text(from, 1)?;
                self.give(id, p, &a.name, text, object)
            }
            _ => self.no(format!("CALL with {} BY VALUE, which is not described as the parameter", a.name)),
        }
    }

    /// Gives the parameter the bytes of a numeric literal, or of a length.
    fn give_number(&mut self, id: usize, p: &Parameter, a: &Place, number: Option<&Operand>, object: &str) -> Result<String> {
        let interface = &self.interfaces[id];
        let there = Format::of_item(&interface.ir.rules, interface.program, p.item).filter(|_| !p.is_area);
        let is_value = interface.ir.by_value.iter().flatten().any(|v| v.item == Some(p.item));
        let code = there.zip(number).and_then(|(there, number)| {
            let Operand::Number(n, digits) = number else { return None };
            let mut bytes = vec![0; a.size];
            cobaltite_runtime::with_nearest_floats(self.ir.rules.rounds_moved_floats, || move_to(&a.kind, &mut bytes, Source::Literal(*n, *digits))).ok()?;
            let order = |k: &Kind| if let Kind::Number(n) = k { ir::is_little(n) } else { None };
            if is_value && !self.ir.rules.passes_integers() {
                let same = *a.kind == there.kind() || order(&a.kind).is_some() && order(&there.kind()).is_some();
                if !same || p.size != a.size {
                    return None;
                }
                if order(&a.kind) != order(&there.kind()) {
                    bytes.reverse();
                }
            }
            there.constant(bytes.get(..p.size)?)
        });
        let target = format!("{object}.{}", p.name.as_ref().expect("a parameter which is used"));
        code.map_or_else(|| self.no(format!("CALL with {}, which is not described as the parameter", a.name)), |code| Ok(assigned(&target, &code)))
    }

    /// Gives the parameter these characters.
    pub(crate) fn give(&mut self, id: usize, p: &Parameter, a: &str, text: Text, object: &str) -> Result<String> {
        let interfaces = self.interfaces.clone();
        let there = interfaces[id].program;
        let i = &there.items[p.item];
        let size = p.size;
        let cobol = i.name.as_deref().unwrap_or_default();
        if p.is_unbounded {
            // As long as what it gets.
            let (target, size) = (format!("{object}.{}", p.name.as_ref().expect("a parameter which is used")), text.size);
            let code = self.kept(text.code);
            return Ok(format!("Cobol.shareUnbounded({target}, new Cobol.Area({size}, {code}), 0, {size})"));
        }
        if size > text.size {
            return self.no(format!("CALL with {a}, which is shorter than {cobol}"));
        }
        // [MF] A program which goes beyond the parameter has the rest of the copy there, which is as long as the argument.
        if p.is_shared && self.world.sharing.behind[id].contains(&parameter_number(&interfaces[id], p)) && text.size != crate::texts::UNBOUNDED {
            let target = format!("{object}.{}", p.name.as_ref().expect("a parameter which is used"));
            let all = self.kept(text.full);
            return Ok(format!("Cobol.shareWith({target}, new Cobol.Area({n}, {all}), 0, {n})", n = text.size));
        }
        // One whose length only the run knows is no text here: `find_shared` makes its parameter the storage (`Cobol.shareFrom`), and
        // a copy of it has the size of the item (`argument_of` of cobaltite-ir).
        if text.size == crate::texts::UNBOUNDED {
            return self.no(format!("internal error: CALL with the bytes of a part of {a} whose length is not known"));
        }
        // [MF] What is behind the parameter can be read there too (`Sharing::reaching`).
        if self.world.sharing.reaching[id].contains(&parameter_number(&interfaces[id], p)) && p.is_area && p.is_shared && !self.world.sharing.addressed[id].contains(&parameter_number(&interfaces[id], p)) {
            let code = self.kept(text.code);
            return Ok(format!("{object}.{}.shareWith(new Cobol.Area({}, {code}))", p.name.as_ref().expect("a parameter which is used"), text.size));
        }
        let code = if size < text.size { format!("Cobol.part({}, {}, 1, {size})", text.code, text.size) } else { text.code };
        let code = self.kept(code);
        let target = format!("{object}.{}", p.name.as_ref().expect("a parameter which is used"));
        if p.is_area {
            let is_addressed = self.world.sharing.addressed[id].contains(&parameter_number(&interfaces[id], p));
            return Ok(match p.is_shared {
                true if is_addressed => format!("Cobol.shareWith({target}, new Cobol.Area({size}, {code}), 0, {size})"),
                true => format!("{target}.shareWith(new Cobol.Area({size}, {code}))"),
                false => format!("{target}.set({code})"),
            });
        }
        if i.is_group() {
            self.demands.push((id, p.item, true));
            return Ok(format!("{target}.set({code})"));
        }
        let code = match Format::of_item(&self.ir.rules, there, p.item) {
            None => Some(code),
            Some(n) => n.decoded(size, &code, i.name.as_deref().unwrap_or("FILLER")),
        };
        code.map_or_else(|| self.no(format!("{cobol} as a parameter")), |code| Ok(assigned(&target, &code)))
    }

    /// The bytes which the program left in the parameter, as a text with the spaces at its end.
    fn text_left(&mut self, id: usize, p: &Parameter, object: &str, from: Option<String>) -> Result<String> {
        let interfaces = self.interfaces.clone();
        let there = interfaces[id].program;
        let i = &there.items[p.item];
        let is_kept = from.is_some();
        let source = from.unwrap_or_else(|| format!("{object}.{}", p.name.as_ref().expect("a parameter which is used")));
        if i.is_group() || p.is_area {
            if !p.is_area {
                self.demands.push((id, p.item, false));
            }
            return Ok(if is_kept { source } else { format!("{source}.text()") });
        }
        match Format::of_item(&self.ir.rules, there, p.item) {
            None => Ok(format!("Cobol.pad({source}, {})", p.size)),
            Some(n) => n.encoded(p.size, &source).map_or_else(|| self.no(format!("{} as a parameter", i.name.as_deref().unwrap_or_default())), Ok),
        }
    }

    /// Gives an item what the program left in the parameter.
    fn take_back(&mut self, id: usize, p: &Parameter, a: &Place, object: &str, from: Option<String>) -> Result<String> {
        let interfaces = self.interfaces.clone();
        let there = interfaces[id].program;
        let i = &there.items[p.item];
        let size = p.size;
        let is_kept = from.is_some();
        let source = from.unwrap_or_else(|| format!("{object}.{}", p.name.as_ref().expect("a parameter which is used")));
        if is_same_pointer(&interfaces[id], p, a) {
            return self.address_given(a, &source);
        }
        // The same where the pointer has an area there: the address is made of its bytes.
        if !self.is_method() && self.based_at(a).is_some() && is_pointer_item(&interfaces[id], p, a) {
            let text = if is_kept { source } else { format!("{source}.text()") };
            let address = format!("Cobol.pointerOf({text}, {})", self.ir.rules.has_little_pointers());
            return self.address_given(a, &address);
        }
        if is_same_number(&interfaces[id], p, a) {
            let there = self.parameter_type(id, p);
            let here = self.format_of(a).and_then(|f| f.java(a.size));
            if let Some(code) = there.zip(here).and_then(|(there, here)| as_type(source.clone(), there, here)) {
                return Ok(assigned(&self.path(a)?, &code));
            }
        }
        if a.part.is_some() {
            return self.no(format!("CALL with a part of {}, which the program changes", a.name));
        }
        // As for other texts, the spaces at the end are only for groups.
        let is_group = a.item.is_some_and(|i| self.program.items[i].is_group());
        let keeps_all = size < a.size || is_group || Format::of(a).is_some() || matches!(&*a.kind, Kind::Pointer(_));
        let code = if i.is_group() || p.is_area {
            if !p.is_area {
                self.demands.push((id, p.item, false));
            }
            let full = if is_kept { source } else { format!("{source}.text()") };
            if keeps_all { full } else { format!("Cobol.strip({full})") }
        } else {
            match Format::of_item(&self.ir.rules, there, p.item) {
                None => source,
                Some(n) => match n.encoded(p.size, &source) {
                    Some(code) => code,
                    None => return self.no(format!("{} as a parameter", i.name.as_deref().unwrap_or_default())),
                },
            }
        };
        if size < a.size {
            let old = self.bytes_of(a)?.code;
            let all = format!("Cobol.replace({old}, {}, 1, {size}, {code})", a.size);
            return self.put_bytes(a, &all);
        }
        self.put_bytes(a, &code)
    }

    /// The same for RETURNING, which is a MOVE of what the program returns: a binary number is cut to the PICTURE.
    fn take_returned(&mut self, id: usize, p: &Parameter, a: &Place, object: &str, from: Option<String>) -> Result<String> {
        let number = number_of(a).filter(|n| n.repr == Repr::Binary && a.part.is_none());
        let Some(number) = number else { return self.take_back(id, p, a, object, from) };
        let item = ir::Expression::Item(a.clone());
        if is_same_number(&self.interfaces[id], p, a) && number.scale >= 0 {
            let there = self.parameter_type(id, p);
            let here = self.format_of(a).and_then(|f| f.java(a.size));
            let source = from.clone().unwrap_or_else(|| format!("{object}.{}", p.name.as_ref().expect("a parameter which is used")));
            if let Some(code) = there.zip(here).and_then(|(there, here)| as_type(source, there, here)) {
                let mut value = self.number(&item)?;
                value.code = code;
                return Ok(assigned(&self.path(a)?, &self.stored(value, a, false)?));
            }
        }
        // The first of the two steps can change what a subscript of the item has.
        let a = &self.held_returning(a)?;
        let item = ir::Expression::Item(a.clone());
        let line = self.take_back(id, p, a, object, from)?;
        self.method.line(line + ";");
        let value = self.number(&item)?;
        Ok(assigned(&self.path(a)?, &self.stored(value, a, false)?))
    }

    pub fn cancel(&mut self, s: &Rc<Tree>) -> Result<()> {
        for o in self.operations(s) {
            let Operation::Cancel { programs } = o else { return unsupported(s) };
            for p in programs {
                let name = match p {
                    Operand::Text(name) => name,
                    Operand::Item(name) => {
                        self.cancel_by_item(name)?;
                        continue;
                    }
                    _ => return unsupported(s),
                };
                let name = self.name_of_literal(name, "CANCEL")?;
                let wanted = Wanted { name: &name, in_capitals: None, by: By::Cancel, is_dynamic: true };
                let look = self.world.look(self.id, &wanted).expect("only the name of a SET ... TO ENTRY is compared in two ways");
                if !look.agrees() {
                    self.cancel_open(&look, &wanted);
                    continue;
                }
                let found = match self.world.lookup(self.id, By::Cancel, &name, true) {
                    Ok(found) => found,
                    Err(text) => {
                        self.may_end_here(&text);
                        continue;
                    }
                };
                // [MF] Of two files with the name no CALL can have found one.
                let by_file = if found.is_none() { self.world.by_file(self.id, &name, true).ok().flatten() } else { None };
                if let Some(id) = by_file {
                    self.cancels_file(id);
                    continue;
                }
                let Some(id) = found else {
                    self.note(format!("CANCEL of {name} is left out, as it is not among the given programs"));
                    continue;
                };
                self.cancels(id);
            }
        }
        Ok(())
    }

    /// CANCEL of a program by its own name.
    fn cancels(&mut self, id: usize) {
        self.no_other(id, "CANCEL");
        if self.world.has_file(id) {
            self.method.line(format!("Cobol.LoadedAs.cancels(\"{}\", {});", self.world.classes[id], self.world.two_names(self.id, id, "CANCEL", ByName::Own)));
        }
        self.cancel_one(id);
    }

    /// [MF] CANCEL of a program by the name of its file: it does nothing for one which is not there.
    fn cancels_file(&mut self, id: usize) {
        self.method.open(&format!("if (Cobol.LoadedAs.cancelsFile(\"{}\", {}))", self.world.classes[id], self.world.two_names(self.id, id, "CANCEL", ByName::File)));
        self.cancel_one(id);
        self.method.close("");
    }

    /// [MF] CANCEL of a name whose readings do not agree (UCA082).
    fn cancel_open(&mut self, look: &Look, wanted: &Wanted) {
        let label = |f: &Finding, own: &str| match f {
            Finding::Nothing => String::new(),
            Finding::Program(_) => own.to_string(),
            _ => format!("!{}", several_programs("")),
        };
        let of = [String::new(), label(&look.written, "w"), label(&look.capitals, "c"), self.world.doubt(self.id, wanted, look.doubt().expect("they do not agree"), None, "\u{1}"), String::new()];
        let of: String = of.iter().map(|t| format!(", {}", crate::encoded::quoted_text(t))).collect();
        let found = [("w", &look.written), ("c", &look.capitals)].into_iter().filter_map(|(l, f)| if let Finding::Program(id) = f { Some((l, *id)) } else { None });
        let found: Vec<(&str, usize)> = found.collect();
        let classes: Vec<String> = found.iter().map(|(l, id)| format!("\"{l}\", \"{}\"", self.world.classes[*id])).collect();
        let key = format!("Cobol.Letters.cancel(\"\", {}, java.util.Map.of({}){of})", crate::encoded::quoted_text(wanted.name), classes.join(", "));
        self.method.open(&format!("switch ({key})"));
        for (label, id) in found {
            self.method.open(&format!("case \"{label}\" ->"));
            self.cancels(id);
            self.method.close("");
        }
        self.method.line("default -> { }");
        self.method.close("");
    }

    /// A `switch` with all programs whose name the item can have.
    fn cancel_by_item(&mut self, name: &Place) -> Result<()> {
        let seen = self.world.seen_from(self.id, By::Cancel);
        let text = self.text_of(name)?.code;
        let (named, label, shared, called) = self.as_called((By::Cancel, true), &text, &name.name, &seen, self.world.names_shared(self.id, By::Cancel))?;
        self.method.open(&format!("switch ({named})"));
        for id in seen {
            self.method.open(&format!("case \"{}\" ->", label(id)));
            self.cancels(id);
            self.method.close("");
        }
        self.case_of_several(shared, several_programs, &called);
        self.method.open("default ->");
        let world = self.world;
        let from = self.id;
        let files = world.with_files(from);
        let members: Vec<usize> = files.iter().copied().filter(|&i| !world.is_file_shared(from, &files, i)).collect();
        for id in members {
            self.method.open(&format!("if ({})", world.is_file(from, id, &called)));
            self.cancels_file(id);
            self.method.close("");
        }
        self.method.close("");
        self.method.close("");
        self.note("CANCEL of programs which were not given does nothing".into());
        Ok(())
    }

    /// Whether a program, or one in it, has files.
    pub fn files_of(&self, id: usize) -> bool {
        let world = self.world;
        (0..world.all.len()).any(|i| world.is_in(i, id) && world.all[i].1.files.iter().any(|f| f.outer.is_none()))
    }
}

/// Whether the run goes on where a CALL finds no program, in Java: with a description of the input the phrase is not reached (`not_given`).
fn goes_on(is_answered: bool, has_phrase: bool) -> &'static str {
    match (is_answered, has_phrase) {
        (true, _) => "true",
        (_, true) => "!CobolDescription.given()",
        _ => "false",
    }
}

/// The mark of a name in `Cobol.Letters` which a routine or a class extension answers too.
const ANSWERED: &str = "answered";

/// The label of a program whose name is open, for the names of an item: no name of a program has this character.
fn open_label(id: usize) -> String {
    format!("#{id}")
}

fn programs_of(findings: Vec<Finding>) -> Vec<usize> {
    findings.into_iter().filter_map(|f| if let Finding::Program(id) = f { Some(id) } else { None }).collect()
}

/// The labels of a `case` for these names.
fn cases(names: Vec<String>) -> String {
    names.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", ")
}

/// The names of programs after SET ... TO ENTRY in a program.
fn program_names(p: &ir::Program) -> impl Iterator<Item = &[u8]> {
    p.blocks.iter().flat_map(|b| &b.operations).filter_map(|(o, _)| match o {
        Operation::Point { at: Address::Program(Operand::Text(name)), .. } => Some(name.as_slice()),
        _ => None,
    })
}

/// Whether a place is the special register RETURN-CODE, which is no item.
pub(crate) fn is_return_code(p: &Place) -> bool {
    p.item.is_none() && p.name == "RETURN-CODE"
}

/// Before a program is called which can be running: ends the run as the interpreter does.
pub(crate) fn not_running(class: &str, program: &ir::Program) -> String {
    let (check, text) = match program.is_recursive {
        true => ("checkNotRunning", cobaltite_runtime::statements::called_again_with_pointers(&program.name)),
        false => ("checkNotCalledAgain", cobaltite_runtime::statements::called_again(&program.name)),
    };
    format!("Cobol.{check}(\"{class}\", {});", crate::encoded::quoted_text(&text))
}

/// `run`, which starts a program that is counted while it is running.
pub(crate) fn counted(class: &str, run: &str) -> String {
    format!("Cobol.enters(\"{class}\");\ntry {{\n    {run}\n}} finally {{\n    Cobol.leaves(\"{class}\");\n}}")
}

/// Whether a place is the special register LINAGE-COUNTER of a file.
fn is_linage_counter(p: &Place) -> bool {
    p.item.is_none() && p.name == "LINAGE-COUNTER"
}

/// Whether the item of a CALL is a pointer, and not one with a name.
fn is_pointer(p: &Place) -> bool {
    matches!(&*p.kind, Kind::Pointer(_))
}

/// Whether a program uses the addresses of programs.
fn has_program_addresses(p: &ir::Program) -> bool {
    !ir::programs::program_addresses(p).is_empty()
}

/// Whether both are stored in the same way, so that the value is enough.
/// Whether both are pointers, which Java passes as they are.
fn is_same_pointer(to: &Interface, p: &Parameter, a: &Place) -> bool {
    !p.is_area && is_pointer_item(to, p, a)
}

/// Whether both are pointers, also where the parameter has an area, which has the bytes of one.
fn is_pointer_item(to: &Interface, p: &Parameter, a: &Place) -> bool {
    matches!(&*a.kind, Kind::Pointer(_)) && to.program.items[p.item].usage.is_pointer()
}

fn is_same_number(to: &Interface, p: &Parameter, a: &Place) -> bool {
    let there = Format::of_item(&to.ir.rules, to.program, p.item);
    a.part.is_none() && !p.is_area && there.is_some() && there.map(Format::kind) == Format::of(a).map(Format::kind) && p.size == a.size
}

/// A value of the Java type `from` as one of `to`, both of fields for numbers which are stored in the same way: one of
/// them can have room for all the bytes of COMP ([`Program::filled`]). `None` if it might not fit.
fn as_type(code: String, from: &str, to: &str) -> Option<String> {
    match (from, to) {
        _ if from == to => Some(code),
        ("int", "long") => Some(code),
        ("int" | "long", "BigDecimal") => Some(format!("BigDecimal.valueOf({code})")),
        _ => None,
    }
}

/// What the program sets, or what others can set for it, also EXEC SQL: its host variables, and the SQLCA and other areas
/// of its statements. LINAGE-COUNTER is set by OPEN and WRITE, which do not name it.
pub(crate) fn changed_in<'p>(p: &'p ir::Program, blocks: &[&'p ir::Block]) -> Vec<&'p Place> {
    let mut out = set_in(p, blocks);
    let mut has_sql = false;
    for (o, _) in blocks.iter().flat_map(|b| &b.operations) {
        match o {
            Operation::Sql(s) => {
                s.each_changed(&mut |p| out.push(p));
                has_sql = true;
            }
            Operation::Open { file, .. } | Operation::Write { file, .. } => out.extend(p.files[*file].linage.iter().map(|l| &l.counter)),
            _ => {}
        }
    }
    if has_sql {
        p.sql_area.each_place(&mut |p| out.push(p));
    }
    out
}

/// The same without EXEC SQL, which puts bytes into the areas and needs no method for that.
pub(crate) fn set_places(p: &ir::Program) -> Vec<&Place> {
    set_in(p, &p.blocks.iter().collect::<Vec<_>>())
}

/// [`set_places`] of only these blocks of the program.
fn set_in<'p>(p: &'p ir::Program, blocks: &[&'p ir::Block]) -> Vec<&'p Place> {
    let mut out: Vec<&Place> = p.files.iter().flat_map(crate::data::places_of_file).collect();
    for b in blocks {
        for (o, _) in &b.operations {
            out.extend(changed_by(o));
        }
        if let End::Call { arguments, returning, .. } = &b.end {
            out.extend(arguments.iter().map(|a| &a.place));
            if let Some(Returning::Item(to)) = returning {
                out.push(to);
            }
        }
        // [MF] The method gets the arguments as a program which is called.
        if let End::Invoke(i) = &b.end {
            out.extend(i.cobol.iter().flatten().map(|a| &a.place));
            if let Returning::Item(to) = &i.returning {
                out.push(to);
            }
        }
    }
    out
}

/// Without what files change. Nothing else is translated if it changes
/// something.
pub(crate) fn changed_by(o: &Operation) -> Vec<&Place> {
    match o {
        Operation::Move { to, .. } => to.iter().collect(),
        Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
        Operation::Divide { quotient, remainder, .. } => vec![&quotient.to, remainder],
        Operation::Fill { to, .. } | Operation::Accept { to, .. } => vec![to],
        Operation::Outside(what) => what.to().into_iter().collect(),
        Operation::String { into, pointer, .. } => std::iter::once(into).chain(pointer).collect(),
        Operation::Unstring { into, pointer, tally, .. } => {
            let fields = into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter).chain(&f.count));
            fields.chain(pointer).chain(tally).collect()
        }
        Operation::Tally { phrases, .. } => phrases.iter().map(|p| &p.1).collect(),
        Operation::Replace { item, .. } | Operation::Convert { item, .. } => vec![item],
        Operation::Point { to, .. } => to.iter().collect(),
        Operation::PointBy { pointer, .. } | Operation::Free { pointer } => vec![pointer],
        Operation::Allocate { to, .. } => to.iter().collect(),
        Operation::SetObject { to, .. } | Operation::SetClass { to, .. } => vec![to],
        Operation::Markup(m) => crate::markup::changed(m),
        _ => Vec::new(),
    }
}

/// Whether a program has the PGMNAME options of IBM.
fn is_ibm(p: &ir::Program) -> bool {
    use ir::ProgramNames::*;
    matches!(p.rules.program_names, IbmCompat | IbmLongUpper | IbmLongMixed)
}

/// [MF] `code`, the RETURN-CODE of `p`, as it is in its system area: a MOVE to COMP-5 of the size of the area
/// (HRLHLHPDF804), which with RTNCODE-SIZE"8" and addresses of 4 bytes keeps its low 4 bytes, as in the
/// interpreter.
pub(crate) fn return_code_in_area(p: &ir::Program, code: &str) -> String {
    match area_of(p) {
        Some(4) if p.return_code.size == 8 => format!("((long) (int) {code})"),
        _ => code.to_string(),
    }
}

/// For Micro Focus a program without RETURNING in its header gives back the system area,
/// which has the size of an address (HRLHLHPDF804): this size.
pub(crate) fn area_of(p: &ir::Program) -> Option<usize> {
    p.system_area.filter(|_| p.rules.by_value == ByValue::SystemArea && p.returning.is_none())
}

/// Whether GIVING of GOBACK or EXIT PROGRAM puts something into the system area of a
/// program, so that its class keeps that.
pub(crate) fn gives(p: &ir::Program) -> bool {
    area_of(p).is_some() && p.blocks.iter().any(|b| matches!(b.end, End::Leave { given: Some(_), .. }))
}

/// [`area_kind`] of what `program` gives back in `given`, with its size for an alphanumeric item shorter than the system area.
fn kind_given(program: &ir::Program, given: &Place) -> String {
    let kind = area_kind(&given.kind, program.rules.is_little_endian);
    let is_short = area_of(program).is_some_and(|size| given.size < size);
    if is_short { format!("{kind}-{}", given.size) } else { kind }
}

/// What a program can leave in its system area, by [`area_kind`]: COMP-5, as its RETURN-CODE is there, and then what GIVING of GOBACK or
/// EXIT PROGRAM gives.
fn kinds_given(p: &ir::Program, is_little_endian: bool) -> Option<Vec<String>> {
    let (_, number) = cobaltite_ir::system_area(p).ok()?;
    let mut kinds = vec![area_kind(&Kind::Number(number), is_little_endian)];
    for b in &p.blocks {
        if let End::Leave { given: Some(g), .. } = &b.end {
            let kind = kind_given(p, g);
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
    }
    Some(kinds)
}

/// What tells the type and usage of what is in the system area, as
/// [`cobaltite_ir::is_of_type`] tells them apart.
pub(crate) fn area_kind(kind: &Kind, is_little_endian: bool) -> String {
    match kind {
        Kind::Number(n) => match n.repr {
            Repr::Zoned(_) => "display",
            Repr::National(_) => "national",
            Repr::Packed => "packed",
            Repr::UnsignedPacked => "unsigned-packed",
            Repr::Decimal => "decimal",
            Repr::Binary | Repr::WholeBinary => "binary",
            Repr::Native { .. } | Repr::Integer { .. } => "comp-5",
            Repr::Wrapped { is_little } if is_little == is_little_endian => "comp-5",
            Repr::Wrapped { .. } => "comp-x",
        }
        .into(),
        Kind::Text | Kind::RightText => "text".into(),
        Kind::National | Kind::RightNational => "national-text".into(),
        Kind::Floating(f) => format!("{f:?}"),
        Kind::ExternalFloat(e) => format!("external-{}-{}-{}-{}-{}", e.digits, e.before, e.point as u8, e.sign as u8, e.exponent_sign as u8),
        Kind::Pointer(p) => format!("pointer-{}", p.of_program),
        other => format!("{:?}", std::mem::discriminant(other)),
    }
}

/// Whether a program can use its parameter `n` after its item of RETURNING, or with it: then it matters whether they are
/// one storage or two. If not, and if it does not change the parameter, copies of the same item do the same. True where
/// the way through the program is not followed here.
fn is_told_apart(program: &ir::Program, n: usize) -> bool {
    if program.uses_pointers || program.holds_host_variables || !program.based.is_empty() || !program.entries.is_empty() {
        return true;
    }
    let is_in = |places: &[&Place], n: usize| places.iter().any(|p| p.area == ir::Area::Parameter(n));
    // Where each procedure can go on after its end: after each PERFORM of it.
    let mut after: HashMap<ir::ProcedureId, Vec<ir::BlockId>> = HashMap::new();
    for b in &program.blocks {
        if let End::Perform { last, then, .. } = &b.end {
            after.entry(*last).or_default().push(*then);
        }
    }
    let mut seen = HashSet::new();
    let mut work = vec![(program.entry, false)];
    while let Some((block, mut returned)) = work.pop() {
        if !seen.insert((block, returned)) {
            continue;
        }
        let b = &program.blocks[block];
        for (o, _) in &b.operations {
            let mut places = Vec::new();
            crate::data::operation_places(o, &mut places);
            if returned && is_in(&places, n) {
                return true;
            }
            returned |= is_in(&places, program.parameters.len());
        }
        let mut places = Vec::new();
        crate::data::end_places(&b.end, &mut places);
        if returned && is_in(&places, n) {
            return true;
        }
        // What a CALL or INVOKE reads itself, its target, names, subscripts and what it copies, it reads before the item of
        // RETURNING can be set. An argument BY REFERENCE what is called can use after that.
        let (arguments, to) = match &b.end {
            End::Call { arguments, returning, .. } => (&arguments[..], returning.as_ref()),
            End::Invoke(i) => (i.cobol.as_deref().unwrap_or_default(), Some(&i.returning)),
            _ => (&[][..], None),
        };
        let mut given: Vec<&Place> = arguments.iter().filter(|x| matches!(x.passing, Passing::Reference) && !x.is_copy).map(|x| &x.place).collect();
        let is_passed = is_in(&given, n);
        if let Some(Returning::Item(to)) = to {
            given.push(to);
        }
        returned |= is_in(&given, program.parameters.len());
        if returned && is_passed {
            return true;
        }
        let next = match &b.end {
            End::Jump(to) => vec![*to],
            End::Branch { yes, no, .. } => vec![*yes, *no],
            End::Switch { targets, otherwise, .. } => targets.iter().copied().chain([*otherwise]).collect(),
            End::Perform { first, .. } => vec![*first],
            End::Return { procedure, next } => after.get(procedure).into_iter().flatten().copied().chain([*next]).collect(),
            End::Call { then, otherwise, .. } => otherwise.iter().copied().chain([*then]).collect(),
            End::Chain { otherwise, .. } => otherwise.iter().copied().collect(),
            // Refused before.
            End::Activate { then, .. } => vec![*then],
            End::Invoke(i) => i.otherwise.iter().copied().chain([i.then]).collect(),
            End::Leave { or, .. } => or.iter().copied().collect(),
            End::Stop { .. } => Vec::new(),
            End::Altered { .. } | End::Debug { .. } | End::Declare { .. } | End::StopSort { .. } | End::XmlEvent(_) | End::Cics { .. } | End::Dli { .. } => return true,
        };
        work.extend(next.into_iter().map(|to| (to, returned)));
    }
    false
}

/// The number of a parameter of a program.
pub(crate) fn parameter_number(to: &Interface, p: &Parameter) -> usize {
    // That of RETURNING is after them, see `parameter_of`.
    to.parameters.iter().position(|q| q.item == p.item).unwrap_or(to.parameters.len())
}

/// Whether a condition asks for a program which was called (true), or for one which was not (false).
fn of_called(c: &ir::Condition) -> Option<bool> {
    match c {
        ir::Condition::Called => Some(true),
        ir::Condition::Not(c) if matches!(**c, ir::Condition::Called) => Some(false),
        _ => None,
    }
}

/// [MF] The blocks of GOBACK, EXIT PROGRAM and STOP RUN with GIVING which are for a program which was called, or for one which
/// was not (HRLHLHPDFC06, HRLHLHPDF907), while this one is the other: Java knows that when it is translated.
pub(crate) fn never_given(program: &ir::Program, is_called: bool) -> HashSet<ir::BlockId> {
    let blocks = &program.blocks;
    let given: HashSet<_> = blocks.iter().filter(|b| matches!(b.end, End::Leave { given: Some(_), .. } | End::Stop { given: Some(_) })).map(|b| crate::key(&b.end_position)).collect();
    // The blocks of the statement from this one on.
    let from = |start: ir::BlockId| {
        let at = crate::key(&blocks[start].end_position);
        let (mut seen, mut work) = (HashSet::new(), vec![start]);
        while let Some(b) = work.pop() {
            if crate::key(&blocks[b].end_position) != at || !seen.insert(b) {
                continue;
            }
            match &blocks[b].end {
                End::Jump(to) => work.push(*to),
                End::Branch { yes, no, .. } => work.extend([*yes, *no]),
                _ => {}
            }
        }
        seen
    };
    let mut never = HashSet::new();
    for b in blocks {
        let End::Branch { condition, yes, no } = &b.end else { continue };
        let Some(asks) = of_called(condition).filter(|_| given.contains(&crate::key(&b.end_position))) else { continue };
        let (taken, other) = if asks == is_called { (*yes, *no) } else { (*no, *yes) };
        let (here, there) = (from(taken), from(other));
        let only: Vec<ir::BlockId> = there.difference(&here).copied().collect();
        // Not EXIT PROGRAM itself, which leaves on one of the two sides.
        if !only.iter().any(|&b| matches!(blocks[b].end, End::Leave { .. } | End::Stop { .. })) {
            never.extend(only);
        }
    }
    never
}

/// Whether an item is COMP-5 of this machine, an integer, which so has the bytes of the
/// system area as they are. Only these get it here, and are given back with GIVING. RETURN-CODE is a number here,
/// whatever the order of its bytes.
fn is_comp_5(p: &Place, is_little_endian: bool) -> bool {
    if cobaltite_ir::is_register_code(p) {
        return true;
    }
    number_of(p).is_some_and(|n| {
        n.scale == 0
            && matches!(n.repr, Repr::Native { is_little } | Repr::Integer { is_little } | Repr::Wrapped { is_little } if is_little == is_little_endian)
    })
}

/// What Java does not do yet: `cobaltite run` passes on a formal parameter which is omitted as omitted (HRLHLHPDF60L,
/// general rule 1c), while Java would end the run where it is used.
pub(crate) fn passed_on_text(name: &str) -> String {
    format!(
        "passing on {name}, a formal parameter which can be omitted here, as the program which is called then finds it omitted \
         (HRLHLHPDF60L, general rule 1c), which Java does not do yet"
    )
}

/// [MF] Whether a subscript can be outside its own range (`places::leaves_range`): in a record whose methods leave that to who calls them
/// (`is_reached`), and with NOBOUND and NOBOUNDOPT.
fn can_leave(s: &ir::Subscript, is_reached: bool) -> bool {
    s.within.is_some_and(|w| is_reached || w.reach == cobaltite_runtime::statements::Reach::Record)
}

impl Translator<'_> {
    /// [MF] [GC] The name of a formal parameter of this program which an argument passes on whole, or is the copy of, as
    /// `passes_omitted` of the interpreter, if it can be omitted here: in the first program, whose parameters the
    /// description of the input can leave out, and a parameter whose ADDRESS OF is used, which a CALL or INVOKE need not
    /// give (`needed`). Other parameters which a program or method uses are given by every CALL and INVOKE which Java
    /// translates.
    pub(crate) fn passes_on_omittable(&self, arguments: &[ir::Argument]) -> Option<String> {
        let ir = self.ir;
        arguments.iter().find_map(|a| {
            let (n, is_based) = if a.is_copy {
                let n = ir.parameter_copies.iter().find(|(at, _)| matches!(a.place.area, ir::Area::Own) && *at == a.place.address).map(|&(_, n)| n)?;
                (n, ir.based.iter().any(|b| b.parameter == Some(n)))
            } else if !matches!(a.passing, Passing::Reference) || a.place.address != 0 || a.place.part.is_some() || !a.place.subscripts.is_empty() {
                return None;
            } else {
                match a.place.area {
                    ir::Area::Parameter(n) => (ir.parameter_items.get(n).filter(|&&i| a.place.item == Some(i)).map(|_| n)?, false),
                    ir::Area::Based(b) => (ir.based.get(b).filter(|b| a.place.item.is_some_and(|i| b.has(i))).and_then(|b| b.parameter).filter(|&n| ir.parameter_items.len() > n)?, true),
                    _ => return None,
                }
            };
            (self.id == 0 || is_based).then(|| ir.parameters[n].clone())
        })
    }
}

/// Whether an item is a number whose bytes need not be one: zoned, national or packed, not binary.
fn has_digits(kind: &Kind) -> bool {
    matches!(kind, Kind::Number(n) if matches!(n.repr, Repr::Zoned(_) | Repr::National(_) | Repr::Packed | Repr::UnsignedPacked))
}

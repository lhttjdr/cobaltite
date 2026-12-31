//! [MF] CALL of the routines of the run-time library which are executed (`cobaltite_runtime::library` and
//! `cobaltite_runtime::byte_files`; design/mf-library-text-logic.md, design/mf-library-byte-streams.md).

use std::ops::Range;
use std::path::PathBuf;

use cobaltite_ir::{library, undefined, unknown, Argument, End, Operand, Place, Returning};
use cobaltite_rules::libraries::{answered, below_level_01, executed, leads, Does, Executed, Usage};
use cobaltite_runtime::byte_files::{self, Caller, Located, Status};
use cobaltite_runtime::library::{execute, puts_back, At};
use cobaltite_runtime::files::os_path_of;
use cobaltite_runtime::memory::{self, Asked};
use cobaltite_runtime::outside::os_name;
use cobaltite_runtime::pointer::{no_more_addresses, Origin};
use cobaltite_runtime::statements;
use cobaltite_runtime::whole_files::FOLDER_NOT_UTF_8;
use cobaltite_runtime::{Decimal, Kind};
use cobaltite_rules::unspecified::{registry, Policy};

use crate::memory::{RETURNING, STORAGE};
use crate::pointers::Callable;
use crate::{Machine, Problem, Result1};

/// The item of the status, and where it is.
type StatusPlace<'p> = Option<(&'p Place, Range<usize>)>;

impl Machine<'_> {
    /// Whether a CALL of this name, which no program and no entry point has, is one of a routine which is executed: of the library,
    /// if no answer of `[[calls]]` is before it, of the unit tests, of SQLLIB for a program of Pro*COBOL, one of DL/I where it is
    /// executed (design/dli.md, "Which call it holds for"), or one of the MQI which the run makes (design/mqi.md). Such a routine asks for the bytes which it reads ([`Machine::argument_bytes`]), so its arguments BY REFERENCE and BY CONTENT are not looked at before.
    pub(crate) fn is_routine(&self, name: &str) -> bool {
        let program = &self.programs[self.current.program];
        match executed(program.library, name) {
            Some(_) => !self.is_described(name),
            None => answered(name).is_some() && (cobaltite_runtime::unit_test::routine(name).is_some() || program.oracle.is_some()) || self.asks_for_dli(name) || self.asks_for_mq(name),
        }
    }

    /// Whether this end is a CALL of such a routine, by a name which is defined and known. What else is wrong with the name is told where
    /// the CALL looks for it.
    pub(crate) fn calls_routine(&self, end: &End) -> bool {
        let End::Call { program: name, otherwise, letters, .. } = end else { return false };
        if let Operand::Item(p) = name {
            if matches!(&*p.kind, Kind::Pointer(_)) || self.check_known(&unknown::place_uses(p)).is_err() {
                return false;
            }
        }
        // The CALL settles the reading of a name without quotation marks, or ends the run, before anything asks for its arguments.
        let before = self.letters.get();
        let is_it = self.ends_at_letters(name, otherwise.is_some(), letters.as_deref()) || self.finds_routine(name, letters.as_deref());
        self.letters.set(before);
        is_it
    }

    fn finds_routine(&self, name: &Operand, letters: Option<&cobaltite_ir::CallLetters>) -> bool {
        let Ok(Callable::Described(called)) = self.callable(name, letters) else { return false };
        let is_extension = || self.programs.iter().any(|p| matches!(&p.unit, cobaltite_ir::Unit::Class { name: n, extends: Some(_), .. } if *n == called.to_lowercase()));
        matches!(self.entry_number(cobaltite_runtime::programs::By::Call, &called, self.is_dynamic(name)), Ok(None)) && !is_extension() && self.is_routine(&called)
    }

    /// The bytes of an argument which a routine reads, those at `range` of the item `name`: the only way in which one reads them. They
    /// have to be known and not undefined (design/mf-library-memory.md, "The bytes which a routine uses").
    pub(crate) fn argument_bytes(&self, range: Range<usize>, name: &str) -> Result<Vec<u8>, String> {
        if range.is_empty() {
            return Ok(Vec::new());
        }
        self.unknown.check(range.clone(), name)?;
        self.undefined.check(range.clone(), name, self.policy())?;
        Ok(self.memory.during(STORAGE, || self.memory[range].to_vec()))
    }

    /// Those up to the first which is not known or undefined, to look for the end of a text.
    pub(crate) fn known_argument_bytes(&self, range: Range<usize>) -> Vec<u8> {
        let first = [self.unknown.first(&range), self.undefined.first(&range)].into_iter().flatten().min();
        let end = first.map_or(range.end, |n| range.start + n);
        self.memory.during(STORAGE, || self.memory[range.start..end].to_vec())
    }

}

impl<'a> Machine<'a> {
    /// Where the status goes, found with its subscripts before the routine reads or changes anything: the item after RETURNING, or
    /// RETURN-CODE if the routine sets it (HRCLRHCALL18).
    fn place_of_status<'p>(&mut self, e: &Executed, returning: Option<&'p Returning>) -> Result1<StatusPlace<'p>>
    where
        'a: 'p,
    {
        let to: &'p Place = match returning {
            Some(Returning::Item(to)) => to,
            Some(Returning::Nothing) => return Ok(None),
            None if e.sets_return_code => {
                self.current.has_given_code = true;
                &self.programs[self.current.program].return_code
            }
            None => return Ok(None),
        };
        Ok(Some((to, self.memory.during(RETURNING, || self.range(to))?)))
    }
}

impl Machine<'_> {

    /// Executes the routine of this name, which no program and no entry point has, unless the description of the input tells
    /// what the call does. Gives whether it was one.
    pub(crate) fn call_library(&mut self, name: &str, arguments: &[Argument], returning: Option<&Returning>) -> Result1<bool> {
        let program = &self.programs[self.current.program];
        let Some(e) = executed(program.library, name).filter(|_| !self.is_described(name)) else { return Ok(false) };
        // Found before the run for a literal.
        if let Some(text) = library::refused_call(program, e, arguments, returning) {
            return Err(Problem::Text(text));
        }
        self.eib_outside(name, false, arguments)?;
        if e.does.is_memory() {
            return self.call_memory(e, arguments, returning).map(|()| true);
        }
        let mut at = Vec::new();
        let mut names = Vec::new();
        let mut numbers = Vec::new();
        for (p, a) in e.parameters.iter().zip(arguments) {
            let item = self.range(&a.place)?;
            if p.usage == Usage::Length {
                numbers.push((a, item));
                continue;
            }
            // Nothing comes after a copy which was made for the call.
            let end = if a.is_copy { item.end } else { self.argument_range(a)?.end };
            at.push(At { start: item.start, size: item.len(), room: end.saturating_sub(item.start) });
            names.push(&a.place.name);
        }
        let status = self.place_of_status(e, returning)?;
        let mut values = Vec::new();
        for (a, item) in numbers {
            let bytes = self.argument_bytes(item, &a.place.name).map_err(Problem::Text)?;
            values.push(statements::integer_of(&a.place.kind, &bytes, &a.place.name).map_err(Problem::Text)?);
        }
        let read = |which: usize, from: usize, n: usize| self.argument_bytes(at[which].start + from..at[which].start + from + n, names[which]);
        if e.does.is_file() {
            let done = byte_files::execute(e, &at, &values, &OfFiles { machine: self, at: &at, names: &names }).map_err(Problem::Text)?;
            return self.byte_file_done(done, &at, arguments, status).map(|()| true);
        }
        let encoding = program.source_encoding.as_deref();
        let changed = execute(e, &at, values.first().copied(), &read, &|| leads(encoding), self.policy()).map_err(Problem::Text)?;
        let start = at[changed.which].start + changed.start;
        let range = start..start + changed.bytes.len();
        match puts_back(e) {
            true => {
                self.unknown.knows(range.clone());
                self.undefined.put_back(start, &self.memory[range], &changed.bytes);
            }
            false => self.defines(&range),
        }
        self.memory[start..start + changed.bytes.len()].copy_from_slice(&changed.bytes);
        // The status, which is always 0 (HRCLRHCALL18).
        if let Some((to, range)) = status {
            self.defines(&range);
            statements::put_integer(&to.kind, &mut self.memory[range], 0, &to.name).map_err(Problem::Text)?;
        }
        Ok(true)
    }

    /// CBL_ALLOC_MEM and CBL_FREE_MEM (design/mf-library-memory.md), as `memory_call` of compiled programs.
    fn call_memory(&mut self, e: &'static Executed, arguments: &[Argument], returning: Option<&Returning>) -> Result1<()> {
        let policy = self.policy().clone();
        let pointer = &arguments[0].place;
        let Kind::Pointer(kind) = &*pointer.kind else { unreachable!("another one is refused") };
        let range = self.range(pointer)?;
        let numbers = arguments[1..].iter().map(|a| self.range(&a.place).map(|item| (a, item))).collect::<Result1<Vec<_>>>()?;
        let to = self.place_of_status(e, returning)?;
        let status = if e.does == Does::FreeMem {
            let address = kind.get(&self.argument_bytes(range, &pointer.name).map_err(Problem::Text)?);
            let status = to.as_ref().map(|(p, range)| (range.clone(), p.name.as_str()));
            let frees = memory::frees(e, address, &self.addresses.borrow(), status, &policy).map_err(Problem::Text)?;
            if frees {
                self.give_back(address);
            }
            0
        } else {
            let mut values = [memory::Value { number: 0, bytes: 0 }; 2];
            for (value, (a, item)) in values.iter_mut().zip(numbers) {
                let bytes = self.argument_bytes(item, &a.place.name).map_err(Problem::Text)?;
                let number = statements::integer_of(&a.place.kind, &bytes, &a.place.name).map_err(Problem::Text)?;
                *value = memory::Value { number, bytes: bytes.len() };
            }
            if arguments[0].below_01 {
                registry().decide("UCA074", &policy).noted().map_err(|r| Problem::Text(r.with(&below_level_01(&pointer.name))))?;
            }
            let shared = self.addresses.borrow().shared();
            let asked = memory::asked(e, values[0], values[1], shared, &policy).map_err(Problem::Text)?;
            let (status, given) = match asked {
                Asked::Status(status) => (status, None),
                Asked::Memory { size, is_shared, is_of_run } => match self.new_storage(Decimal::new(size, 0)) {
                    None => (memory::NO_MEMORY, None),
                    Some((block, address)) => {
                        let owner = (!is_of_run).then_some(self.current.program);
                        self.addresses.get_mut().is_of(address, Origin::Routine, owner, is_shared);
                        (0, Some((block, address)))
                    }
                },
            };
            let follows = *self.follows_not_known.get_or_init(|| unknown::can_arise(self.programs));
            match given {
                Some((block, address)) => {
                    if let Some(why) = memory::not_known(e, false, follows, &policy).map_err(Problem::Text)? {
                        self.unknown.mark(block, &why);
                    }
                    self.defines(&range);
                    if !kind.put(&mut self.memory[range], address) {
                        return Err(Problem::Text(no_more_addresses(&pointer.name)));
                    }
                }
                // A pointer which was NULL is NULL, whether it is left or set to NULL.
                None if self.unknown.check(range.clone(), "").is_err() || kind.get(&self.memory[range.clone()]) == 0 => {}
                None => {
                    if let Some(why) = memory::not_known(e, true, follows, &policy).map_err(Problem::Text)? {
                        self.unknown.mark(range, &why);
                    }
                }
            }
            status
        };
        let Some((to, range)) = to else { return Ok(()) };
        self.defines(&range);
        statements::put_integer(&to.kind, &mut self.memory[range], i128::from(status), &to.name).map_err(Problem::Text)
    }

    /// Before the INITIAL program `id` is unloaded: whether its memory, and that of the programs in it, is still there is UCA077.
    pub(crate) fn memory_outlives(&mut self, id: usize) {
        if !self.addresses.borrow().owned_by(id).is_empty() {
            let program = &self.programs[id];
            let refusal = memory::after_initial(&program.name, &program.unspecified);
            self.addresses.get_mut().outlive(id, refusal.as_deref());
        }
        for i in (0..self.programs.len()).filter(|&i| self.programs[i].parent == Some(id)) {
            self.memory_outlives(i);
        }
    }

    /// Stores what comes of a routine for byte-stream files, and follows what it does not tell. Where that is not followed, as of
    /// an item of a CALL whose routine is named in an item, the point is decided here and not where the item is used.
    fn byte_file_done(&mut self, done: byte_files::Done, at: &[At], arguments: &[Argument], status: StatusPlace) -> Result1<()> {
        let program = &self.programs[self.current.program];
        let decide = |code: &str, place: &str| registry().decide(code, self.policy()).noted().map(|_| ()).map_err(|r| Problem::Text(r.with(place)));
        let point = match &done.status {
            Status::Number(_) => None,
            Status::Failed(_, code, place) => Some((*code, place, true)),
            Status::Untold(place) => Some(("UCA051", place, false)),
        };
        let is_followed = |p: &Place| program.follows_statuses && undefined::is_watched(program, p);
        if let (Some((code, place, _)), Some((to, _))) = (point, &status) {
            if !is_followed(to) {
                decide(code, place)?;
            }
        }
        let buffer = done.untold_buffer.as_ref().filter(|b| !arguments[b.which].is_copy);
        let follows_buffer = buffer.is_some_and(|b| is_followed(&arguments[b.which].place));
        if let Some(b) = buffer.filter(|_| !follows_buffer) {
            decide(b.code, &b.place)?;
        }
        for changed in &done.changed {
            let start = at[changed.which].start + changed.start;
            let range = start..start + changed.bytes.len();
            self.defines(&range);
            self.memory[range].copy_from_slice(&changed.bytes);
        }
        if let Some(b) = buffer.filter(|_| follows_buffer) {
            let a = at[b.which];
            self.undefined.mark_point(a.start..a.start + a.size, b.code, &b.place, false);
        }
        if let Some((to, range)) = status {
            self.defines(&range);
            statements::put_integer(&to.kind, &mut self.memory[range.clone()], i128::from(done.status.number()), &to.name).map_err(Problem::Text)?;
            if let Some((code, place, is_failure)) = point.filter(|_| is_followed(to)) {
                self.undefined.mark_point(range, code, place, is_failure);
            }
        }
        Ok(())
    }
}

fn text_of(problem: Problem) -> String {
    match problem {
        Problem::Text(text) => text,
        other => format!("{other:?}"),
    }
}

/// What a routine for files asks for.
struct OfFiles<'a, 'm> {
    machine: &'a Machine<'m>,
    at: &'a [At],
    names: &'a [&'a String],
}

impl Caller for OfFiles<'_, '_> {
    fn read(&self, which: usize, from: usize, count: usize) -> Result<Vec<u8>, String> {
        let start = self.at[which].start + from;
        self.machine.argument_bytes(start..start + count, self.names[which])
    }

    fn known(&self, which: usize, from: usize, most: usize) -> Vec<u8> {
        let start = self.at[which].start + from;
        self.machine.known_argument_bytes(start..start + most)
    }

    fn starts(&self, bytes: &[u8]) -> Vec<bool> {
        cobaltite_core::util::character_starts_with(bytes, self.machine.programs[self.machine.current.program].source_encoding.as_deref())
    }

    fn locate(&self, name: &[u8], creating: bool) -> Result<Located, String> {
        let mapping = self.machine.programs[self.machine.current.program].name_mapping;
        let characters = self.machine.name_in_source(name, "the name of a file which a routine gets").map_err(text_of)?;
        Ok(byte_files::located(self.machine.located_name(name, characters, mapping, "the file of a CALL", creating).map_err(text_of)?))
    }

    fn folder(&self, name: &[u8]) -> Result<Option<PathBuf>, String> {
        if self.machine.described.as_ref().is_some_and(|d| !d.description().has_other_files) {
            return Ok(None);
        }
        let characters = self.machine.name_in_source(name, "the name of a folder which a routine gets").map_err(text_of)?;
        os_path_of(os_name(name, &characters)).map(Some).ok_or_else(|| FOLDER_NOT_UTF_8.to_string())
    }

    fn variable(&self, name: &[u8]) -> Result<Option<Vec<u8>>, String> {
        let characters = self.machine.name_in_source(name, "the name of an environment variable which a routine gets").map_err(text_of)?;
        self.machine.value_of_variable(&os_name(name, &characters))
    }

    fn policy(&self) -> &Policy {
        self.machine.policy()
    }
}

//! [MF] CALL of the routines of the run-time library which are executed (`cobaltite_runtime::library` and
//! `cobaltite_runtime::byte_files`; design/mf-library-text-logic.md, design/mf-library-byte-streams.md).

use std::path::PathBuf;

use cobaltite_ir::{library, undefined, Argument, Place, Returning};
use cobaltite_rules::libraries::{executed, leads, Usage};
use cobaltite_runtime::byte_files::{self, Caller, Located, Status};
use cobaltite_runtime::library::{execute, At};
use cobaltite_runtime::files::os_path_of;
use cobaltite_runtime::outside::os_name;
use cobaltite_runtime::statements;
use cobaltite_runtime::whole_files::FOLDER_NOT_UTF_8;
use cobaltite_rules::unspecified::{registry, Policy};

use crate::memory::{RETURNING, STORAGE};
use crate::{Machine, Problem, Result1};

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
        let mut at = Vec::new();
        let mut names = Vec::new();
        let mut values = Vec::new();
        for (p, a) in e.parameters.iter().zip(arguments) {
            let item = self.range(&a.place)?;
            if p.usage == Usage::Length {
                values.push(statements::integer_of(&a.place.kind, self.memory.during(STORAGE, || &self.memory[item]), &a.place.name).map_err(Problem::Text)?);
                continue;
            }
            // Nothing comes after a copy which was made for the call.
            let end = if a.is_copy { item.end } else { self.argument_range(a)?.end };
            at.push(At { start: item.start, size: item.len(), room: end.saturating_sub(item.start) });
            names.push(&a.place.name);
        }
        let read = |which: usize, n: usize| {
            let range = at[which].start..at[which].start + n;
            self.unknown.check(range.clone(), names[which])?;
            Ok(self.memory.during(STORAGE, || self.memory[range].to_vec()))
        };
        if e.does.is_file() {
            let done = byte_files::execute(e, &at, &values, &OfFiles { machine: self, at: &at, names: &names }).map_err(Problem::Text)?;
            return self.byte_file_done(done, &at, arguments, returning).map(|()| true);
        }
        let encoding = program.source_encoding.as_deref();
        let changed = execute(e, &at, values.first().copied(), &read, &|| leads(encoding), self.policy()).map_err(Problem::Text)?;
        let start = at[changed.which].start;
        self.memory[start..start + changed.bytes.len()].copy_from_slice(&changed.bytes);
        // The status, which is always 0 (HRCLRHCALL18).
        let status = match returning {
            Some(Returning::Item(to)) => Some(to),
            Some(Returning::Nothing) => None,
            None => e.sets_return_code.then_some(&program.return_code),
        };
        if let Some(to) = status {
            let range = self.memory.during(RETURNING, || self.range(to))?;
            statements::put_integer(&to.kind, &mut self.memory[range], 0, &to.name).map_err(Problem::Text)?;
        }
        Ok(true)
    }

    /// Stores what comes of a routine for byte-stream files, and follows what it does not tell. Where that is not followed, as of
    /// an item of a CALL whose routine is named in an item, the point is decided here and not where the item is used.
    fn byte_file_done(&mut self, done: byte_files::Done, at: &[At], arguments: &[Argument], returning: Option<&Returning>) -> Result1<()> {
        let program = &self.programs[self.current.program];
        let decide = |code: &str, place: &str| registry().decide(code, self.policy()).noted().map(|_| ()).map_err(|r| Problem::Text(r.with(place)));
        let status = match returning {
            Some(Returning::Item(to)) => Some(to),
            Some(Returning::Nothing) => None,
            None => Some(&program.return_code),
        };
        let point = match &done.status {
            Status::Number(_) => None,
            Status::Failed(_, code, place) => Some((*code, place, true)),
            Status::Untold(place) => Some(("UCA051", place, false)),
        };
        let is_followed = |p: &Place| program.follows_statuses && undefined::is_watched(program, p);
        if let (Some((code, place, _)), Some(to)) = (point, status) {
            if !is_followed(to) {
                decide(code, place)?;
            }
        }
        let buffer = done.untold_buffer.as_ref().filter(|b| !arguments[b.which].is_copy);
        let follows_buffer = buffer.is_some_and(|b| is_followed(&arguments[b.which].place));
        if let Some(b) = buffer.filter(|_| !follows_buffer) {
            decide(b.code, &b.place)?;
        }
        let status = status.map(|to| self.memory.during(RETURNING, || self.range(to)).map(|range| (to, range))).transpose()?;
        for changed in &done.changed {
            let start = at[changed.which].start;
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
    fn read(&self, which: usize, bytes: usize) -> Result<Vec<u8>, String> {
        let range = self.at[which].start..self.at[which].start + bytes;
        self.machine.unknown.check(range.clone(), self.names[which])?;
        Ok(self.machine.memory.during(STORAGE, || self.machine.memory[range].to_vec()))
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

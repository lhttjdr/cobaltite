//! [MF] CALL of the routines of the run-time library which are executed (`cobaltite_runtime::library`;
//! design/mf-library-text-logic.md).

use cobaltite_ir::{library, Argument, Returning};
use cobaltite_rules::libraries::{executed, leads, Usage};
use cobaltite_runtime::library::{execute, At};
use cobaltite_runtime::statements;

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
        let mut length = None;
        for (p, a) in e.parameters.iter().zip(arguments) {
            let item = self.range(&a.place)?;
            if p.usage == Usage::Length {
                length = Some(statements::integer_of(&a.place.kind, &self.memory[item], &a.place.name).map_err(Problem::Text)?);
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
            Ok(self.memory[range].to_vec())
        };
        let encoding = program.source_encoding.as_deref();
        let changed = execute(e, &at, length, &read, &|| leads(encoding), self.policy()).map_err(Problem::Text)?;
        let start = at[changed.which].start;
        self.memory[start..start + changed.bytes.len()].copy_from_slice(&changed.bytes);
        // The status, which is always 0 (HRCLRHCALL18).
        let status = match returning {
            Some(Returning::Item(to)) => Some(to),
            Some(Returning::Nothing) => None,
            None => e.sets_return_code.then_some(&program.return_code),
        };
        if let Some(to) = status {
            let range = self.range(to)?;
            statements::put_integer(&to.kind, &mut self.memory[range], 0, &to.name).map_err(Problem::Text)?;
        }
        Ok(true)
    }
}

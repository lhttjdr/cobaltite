//! Hitachi OpenTP1: CALL 'CBLDCRPC' and the other programs of its COBOL interface, with
//! `[opentp1]` in the description of the input, with `cobaltite_description::opentp1`, which tells
//! what each call does and refuses, naming the page of 3000-3-D55-A0, what is not executed.

use cobaltite_ir::{Argument, Operation};

use crate::description::opentp1::{self, Around, Does};
use crate::mq::Args;
use crate::{Machine, Problem, Result1};

impl Machine<'_> {
    /// Makes a call of a program of OpenTP1, if the description has `[opentp1]` and does not tell
    /// what the program does itself (`calls`). Gives whether it was one.
    pub(crate) fn call_opentp1(&mut self, name: &str, arguments: &[Argument]) -> Result1<bool> {
        let Some(o) = self.described.as_ref().and_then(|d| d.description.opentp1.clone()) else { return Ok(false) };
        let Some(p) = opentp1::program(name) else { return Ok(false) };
        if self.described.as_ref().is_some_and(|d| d.description.calls.iter().any(|c| c.program.trim().eq_ignore_ascii_case(name.trim()))) {
            return Ok(false);
        }
        // A CALL by a literal of such a program was refused before the run started; this one is
        // by an identifier.
        if let Some(text) = opentp1::refused_program(name) {
            return Err(Problem::Text(text));
        }
        debug_assert_eq!(p.does, Does::InPart);
        self.eib_outside(name, false, arguments)?;
        let has_sql = self.programs.iter().any(|p| p.blocks.iter().any(|b| b.operations.iter().any(|(o, _)| matches!(o, Operation::Sql(_)))));
        let programs = self.programs;
        let mut session = std::mem::take(&mut self.opentp1);
        let mut log = Vec::new();
        let result = opentp1::execute(name, &mut Args { m: self, arguments }, &mut session, &mut Around { opentp1: &o, has_sql, policy: &programs[0].unspecified, log: &mut log });
        self.opentp1 = session;
        self.errors.write_all(&log).map_err(|e| Problem::Text(e.to_string()))?;
        result.map_err(Problem::Text)?;
        Ok(true)
    }
}

/// With `[opentp1]`: the first CALL of the programs, by a literal, of a program of OpenTP1 of
/// which nothing is executed, so that the run does not start; or a run unit whose data are EBCDIC,
/// as the run takes the request and status codes as characters of ASCII only. A call which
/// `calls` of the description answers, or which finds a program or an entry point of the run, is
/// not one of OpenTP1, as at the CALL (`Machine::call`).
pub(crate) fn refused_call(programs: &[cobaltite_ir::Program], described: &[&str]) -> Option<(usize, cobaltite_ir::Position, String)> {
    use cobaltite_ir::programs::{find_entry, find_program};
    if programs.first().is_some_and(|p| p.ebcdic) {
        let text = "not supported: [opentp1] in a run unit whose data are EBCDIC (CHARSET\"EBCDIC\"): the run reads and sets the request and status codes of OpenTP1 (3000-3-D55-A0 PCBL0027) as characters of ASCII only; nothing was executed";
        return Some((0, cobaltite_ir::Position::default(), text.to_string()));
    }
    for (i, program) in programs.iter().enumerate() {
        for b in &program.blocks {
            let cobaltite_ir::End::Call { program: cobaltite_ir::Operand::Text(name), .. } = &b.end else { continue };
            let Ok(name) = std::str::from_utf8(name) else { continue };
            let Some(text) = opentp1::refused_program(name) else { continue };
            let (name, dynamic) = (name.trim(), !program.calls_statically);
            let is_program = !matches!(find_program(programs, i, name, dynamic), Ok(None)) || !matches!(find_entry(programs, name, dynamic), Ok(None));
            if is_program || described.iter().any(|c| c.trim().eq_ignore_ascii_case(name)) {
                continue;
            }
            return Some((i, b.end_position.clone(), text));
        }
    }
    None
}

//! [MF] CALL of an entry point which an ENTRY statement sets (HRLHLHPDF902 of Visual COBOL 11.0).

use cobaltite_ir::{BlockId, Returning};

use crate::{Machine, Problem, Result1};

impl<'a> Machine<'a> {
    /// The program and the entry point which a CALL of this name finds, if no program has the name.
    /// Only programs which are not in others have them (HRLHLHPDF902).
    pub(crate) fn entry_named(&self, name: &str, is_dynamic: bool) -> Result1<Option<(usize, BlockId)>> {
        let found = cobaltite_ir::programs::find_entry(self.programs, name, is_dynamic).map_err(Problem::Text)?;
        Ok(found.map(|(i, k)| (i, self.programs[i].entries[k].start)))
    }

    /// Calls an entry point. An entry point of an ENTRY statement can be called only after the main
    /// entry point, which the PROGRAM-ID names, was called (HRPGRHPROG03 of Visual COBOL 11.0), and that
    /// again after a CANCEL, which makes the program as it was before it was called. The arguments
    /// are not passed: an ENTRY with USING is refused.
    pub(crate) fn call_entry(&mut self, id: usize, start: BlockId, returning: Option<&'a Returning>, then: BlockId) -> Result1<BlockId> {
        let program = &self.programs[id];
        if !self.loaded[id].as_ref().is_some_and(|l| !l.is_cancelled) {
            let entry = program.entries.iter().find(|e| e.start == start).map_or("", |e| e.name.as_str());
            return Err(Problem::Text(cobaltite_runtime::programs::entry_before_program(entry, &program.name)));
        }
        self.check_call(id, returning)?;
        self.enter_program_at(id, Vec::new(), Vec::new(), returning, then, start)
    }
}

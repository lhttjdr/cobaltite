//! [MF] CALL of an entry point which an ENTRY statement sets (HRLHLHPDF902 of Visual COBOL 11.0).

use std::ops::Range;

use cobaltite_ir::{Argument, BlockId, Convention, Returning, Taken};
use cobaltite_runtime::programs::By;

use crate::{Machine, Problem, Result1};

impl<'a> Machine<'a> {
    /// The program and the number of the entry point which a CALL of this name finds, if no program has the name.
    /// Only programs which are not in others have them (HRLHLHPDF902).
    pub(crate) fn entry_number(&self, by: By, name: &str, is_dynamic: bool) -> Result1<Option<(usize, usize)>> {
        cobaltite_ir::programs::find_entry(self.programs, self.current.program, by, name, is_dynamic).map_err(Problem::Text)
    }

    /// Whether the program was called, and not cancelled since, so that its entry points can be used.
    pub(crate) fn has_available_entries(&self, id: usize) -> bool {
        self.loaded[id].as_ref().is_some_and(|l| !l.is_cancelled)
    }

    /// A CALL of an entry point, by its name or through a pointer. `convention`: [MF] see `cobaltite_ir::returning_first`.
    pub(crate) fn call_entry_with(
        &mut self,
        id: usize,
        entry: usize,
        arguments: &[Argument],
        returning: Option<&'a Returning>,
        convention: Convention,
        then: BlockId,
    ) -> Result1<BlockId> {
        // An ENTRY with RETURNING is refused.
        let with_first = self.returning_first(id, false, convention, arguments, returning)?;
        let (arguments, returning) = match &with_first {
            Some(all) => {
                self.pending_returned = self.returned_first(returning);
                (all.arguments.as_slice(), all.returning(returning))
            }
            None => (arguments, returning),
        };
        self.call_entry(id, entry, arguments, returning, then)
    }

    /// Calls an entry point. An entry point of an ENTRY statement can be called only after the main
    /// entry point, which the PROGRAM-ID names, was called (HRPGRHPROG03 of Visual COBOL 11.0), and that
    /// again after a CANCEL, which makes the program as it was before it was called. The arguments
    /// are those of the USING of the ENTRY.
    fn call_entry(&mut self, id: usize, entry: usize, arguments: &[Argument], returning: Option<&'a Returning>, then: BlockId) -> Result1<BlockId> {
        let program = &self.programs[id];
        if !self.has_available_entries(id) {
            return Err(Problem::Text(cobaltite_runtime::programs::entry_before_program(&program.entries[entry].name, &program.name)));
        }
        self.check_call(id, returning)?;
        cobaltite_ir::check_parameter_count(program, Some(entry), arguments.len()).map_err(Problem::Text)?;
        let (parameters, left_out) = self.arguments_for(id, Some(entry), arguments, None)?;
        let copies = self.copies_for(id, arguments)?;
        self.enter_program_at(id, parameters, copies, returning, then, Some(entry), &left_out)
    }

    /// Where the parameters of a program are for a CALL of its name, or of its entry point `entry`, and which of them that one does
    /// not have or the CALL does not give (`cobaltite_ir::taken`). What it reaches after an argument is not undefined then. `returned`: as for `parameters_for`.
    pub(crate) fn arguments_for(&mut self, id: usize, entry: Option<usize>, arguments: &[Argument], returned: Option<usize>) -> Result1<(Vec<Option<Range<usize>>>, Vec<usize>)> {
        let program = &self.programs[id];
        // The translator of CICS puts DFHEIBLK and DFHCOMMAREA into the USING of the header, not into that of an ENTRY.
        let arguments = match entry {
            None => self.without_eib(id, arguments)?,
            Some(_) => {
                self.needs_eib(id)?;
                arguments
            }
        };
        match cobaltite_ir::taken(&self.programs[self.current.program], program, entry, arguments).map_err(Problem::Text)? {
            None => {
                let parameters = self.parameters_for(id, arguments, &program.by_value, returned)?;
                self.check_behind(program, arguments, &parameters)?;
                Ok((parameters, Vec::new()))
            }
            Some(taken) => {
                let parameters = self.parameters_for(id, &taken.arguments, &taken.by_value, returned)?;
                self.asks_for_storages(&taken, arguments)?;
                self.check_behind(program, &taken.arguments, &parameters)?;
                Ok((parameters, taken.left_out))
            }
        }
    }

    /// [MF] The points UCA066 and UCA067, if the arguments are two storages.
    fn asks_for_storages(&self, taken: &Taken, arguments: &[Argument]) -> Result1<()> {
        // Nowhere, for a parameter of the program which calls that was omitted.
        let start = |a: &Argument| -> Result1<Option<usize>> {
            if matches!(a.passing, cobaltite_ir::Passing::Omitted) {
                return Ok(None);
            }
            match self.passes_omitted(a)? {
                Some(_) => Ok(None),
                None => Ok(Some(self.argument_range(a)?.start)),
            }
        };
        for ask in &taken.asks {
            // `second` is None for the returning item of a function reference: always a second storage.
            let is_two = match ask.second {
                Some(second) => ask.is_known || start(&arguments[ask.first])? != start(&arguments[second])?,
                None => true,
            };
            if is_two {
                match &ask.decision {
                    Ok(notice) => cobaltite_rules::unspecified::note(notice),
                    Err(text) => return Err(Problem::Text(text.clone())),
                }
            }
        }
        Ok(())
    }

    /// The copies made for a CALL, if a program of the run uses pointers or keeps the address of a host variable, or
    /// [MF] STICKY-LINKAGE"2" keeps links, also to copies, see `tell_addresses`.
    pub(crate) fn copies_for(&self, id: usize, arguments: &[Argument]) -> Result1<Vec<Range<usize>>> {
        let keeps = self.programs[id].based.iter().any(|b| b.kept);
        match keeps || self.programs.iter().any(|p| p.uses_pointers || p.holds_host_variables) {
            true => arguments.iter().filter(|a| a.is_copy).map(|a| self.range(&a.place)).collect(),
            false => Ok(Vec::new()),
        }
    }
}

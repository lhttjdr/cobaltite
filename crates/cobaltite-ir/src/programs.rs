//! Which program a CALL or CANCEL with a name finds. The interpreter finds it when the
//! statement is executed, and compiled programs when they are compiled, if the name is a literal.

use cobaltite_runtime::programs::Named;

use crate::{Program, Unit};

impl Named for Program {
    fn name(&self) -> &str {
        &self.name
    }

    fn parent(&self) -> Option<usize> {
        self.parent
    }

    fn is_common(&self) -> bool {
        self.is_common
    }

    fn is_program(&self) -> bool {
        matches!(self.unit, Unit::Program)
    }

    fn entries(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.name.as_str()).collect()
    }

    fn names(&self) -> cobaltite_rules::ProgramNames {
        self.rules.program_names
    }
}

/// [MF] The program and the entry point which a CALL of this name finds, if no program has it.
pub fn find_entry(programs: &[Program], name: &str, is_dynamic: bool) -> Result<Option<(usize, usize)>, String> {
    cobaltite_runtime::programs::find_entry(programs, name, is_dynamic)
}

/// Which program a name stands for, in the program `current`: one in this program, a COMMON one
/// in those around it, or one which is not in another. `is_dynamic`: for a CALL which loads the
/// program, or a CANCEL.
pub fn find_program(programs: &[Program], current: usize, name: &str, is_dynamic: bool) -> Result<Option<usize>, String> {
    cobaltite_runtime::programs::find_program(programs, programs[current].rules.program_names, current, name, is_dynamic)
}

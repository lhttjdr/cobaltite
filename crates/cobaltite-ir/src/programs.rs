//! Which program a CALL or CANCEL with a name finds. The interpreter finds it when the
//! statement is executed, and compiled programs when they are compiled, if the name is a literal.

use cobaltite_runtime::programs::Named;

use crate::{Address, End, Operand, Operation, Position, Program, Unit};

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
    // [GC] Its own routine is before a program of the user.
    if cobaltite_rules::libraries::is_before_programs(programs[current].library, name) {
        return Ok(None);
    }
    cobaltite_runtime::programs::find_program(programs, programs[current].rules.program_names, current, name, is_dynamic)
}

/// Whether a program which is given, in whatever source, has the name: for the text of a refusal of a routine which is
/// before it.
pub fn is_given(programs: &[Program], name: &str) -> bool {
    programs.iter().any(|p| matches!(p.unit, Unit::Program) && p.name == name)
}

/// Before the run: each CALL and SET ... TO ENTRY, by a literal, of a routine of the library which Cobaltite does not have
/// (`cobaltite_rules::libraries`): the index of the program, the position and the warning. The run ends at one which is
/// reached; a name in an item is looked at only there. `is_answered`: the description of the input tells what the call
/// of this program and name does.
pub fn missing_routines(programs: &[Program], is_answered: &dyn Fn(&Program, &str) -> bool) -> Vec<(usize, Position, String)> {
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        let mut look = |bytes: &[u8], statement: &str, position: &Position| {
            // What else is wrong with the name is told when the statement is executed.
            let Ok(name) = p.called_name(bytes) else { return };
            let is_dynamic = !p.calls_statically;
            let is_there = !matches!(find_program(programs, i, &name, is_dynamic), Ok(None)) || !matches!(find_entry(programs, &name, is_dynamic), Ok(None));
            if is_there || is_answered(p, &name) {
                return;
            }
            if let Some(text) = cobaltite_rules::libraries::warned(p.library, &name, statement, is_given(programs, &name)) {
                out.push((i, position.clone(), text));
            }
        };
        for b in &p.blocks {
            for (operation, position) in &b.operations {
                if let Operation::Point { at: Address::Program(Operand::Text(bytes)), .. } = operation {
                    look(bytes, "SET ... TO ENTRY", position);
                }
            }
            if let End::Call { program: Operand::Text(bytes), .. } = &b.end {
                look(bytes, "CALL", &b.end_position);
            }
        }
    }
    // A statement which is lowered more than once is told once.
    let mut seen = std::collections::HashSet::new();
    out.retain(|(i, at, text)| seen.insert((*i, format!("{at:?}"), text.clone())));
    out
}

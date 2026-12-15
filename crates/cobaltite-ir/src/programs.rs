//! Which program a CALL or CANCEL with a name finds. The interpreter finds it when the
//! statement is executed, and compiled programs when they are compiled, if the name is a literal.

use crate::{Program, Unit};

/// Which program a name stands for, in the program `current`: one in this program, a COMMON one
/// in those around it, or one which is not in another. `is_dynamic`: for a CALL which loads the
/// program, or a CANCEL.
pub fn find_program(programs: &[Program], current: usize, name: &str, is_dynamic: bool) -> Result<Option<usize>, String> {
    let names = programs[current].rules.program_names;
    let has_name = |p: &Program| matches!(p.unit, Unit::Program) && p.name == names.referenced(name, p.parent.is_none(), is_dynamic);
    let one = |is_it: &dyn Fn(&Program) -> bool| {
        let mut found = programs.iter().enumerate().filter(|(_, p)| has_name(p) && is_it(p)).map(|(i, _)| i);
        match (found.next(), found.next()) {
            (_, Some(_)) => Err(format!("there are several programs {name}")),
            (first, None) => Ok(first),
        }
    };
    let mut around = Some(current);
    while let Some(i) = around {
        let inside = one(&|p| p.parent == Some(i) && (i == current || p.is_common))?;
        if inside.is_some() {
            return Ok(inside);
        }
        around = programs[i].parent;
    }
    one(&|p| p.parent.is_none())
}

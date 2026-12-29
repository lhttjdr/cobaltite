//! Which program a CALL or CANCEL with a name finds. The interpreter finds it when the
//! statement is executed, and compiled programs when they are compiled, if the name is a literal.

use cobaltite_runtime::programs::Named;

use crate::{Area, End, Operand, Program, Unit};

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

/// What a CALL can find.
#[derive(Clone, Copy, PartialEq)]
enum Found {
    Program(usize),
    /// An entry point of this program.
    Entry(usize),
    Nothing,
    /// The name is only known when the program runs.
    Any,
}

impl Found {
    fn is_or_can_be(self, id: usize) -> bool {
        matches!(self, Found::Any) || self == Found::Program(id) || self == Found::Entry(id)
    }
}

/// [MF] The programs which can keep the link of a parameter to a copy, BY CONTENT or of a literal, which is gone after the call
/// it was made for, each with the value of STICKY-LINKAGE (HRCDRHCDIR6S). The interpreter refuses the call which would use
/// such a link; compiled programs and Java, which do not see it then, refuse these programs. A copy comes from a CALL of the
/// program itself, or of one which passes on what it was called with. With "1" a CALL has to enter it by an ENTRY too, as
/// only that keeps links.
pub fn keep_links_to_copies(programs: &[&Program]) -> Vec<(usize, &'static str)> {
    let kept: Vec<(usize, &'static str)> = programs.iter().enumerate().filter_map(|(i, p)| Some((i, p.keeps_links()?))).collect();
    if kept.is_empty() {
        return kept;
    }
    let find = |from: usize, name: &Operand| {
        let (Operand::Text(name), is_dynamic) = (name, !programs[from].calls_statically) else { return Found::Any };
        let Ok(name) = programs[from].name_of_bytes(name) else { return Found::Any };
        let name = name.trim_matches([' ', '\0']);
        match cobaltite_runtime::programs::find_program(programs, programs[from].rules.program_names, from, name, is_dynamic) {
            Ok(Some(i)) => return Found::Program(i),
            Ok(None) => {}
            Err(_) => return Found::Any,
        }
        match cobaltite_runtime::programs::find_entry(programs, name, is_dynamic) {
            Ok(found) => found.map_or(Found::Nothing, |(i, _)| Found::Entry(i)),
            Err(_) => Found::Any,
        }
    };
    let ends = || programs.iter().enumerate().flat_map(|(from, p)| p.blocks.iter().map(move |b| (from, &b.end)));
    let calls: Vec<_> = ends()
        .filter_map(|(from, end)| match end {
            End::Call { program, arguments, .. } => Some((from, find(from, program), arguments)),
            _ => None,
        })
        .collect();
    // A method can be called with a copy where any INVOKE passes one.
    let passes = |i: &crate::objects::Invoke| !i.arguments.is_empty() || i.cobol.iter().flatten().any(|a| a.is_copy);
    let invokes_with_copies = ends().any(|(_, end)| matches!(end, End::Invoke(i) if passes(i)));
    let mut gets: Vec<bool> = programs.iter().map(|p| invokes_with_copies && !matches!(p.unit, Unit::Program)).collect();
    loop {
        let before = gets.clone();
        for (from, found, arguments) in &calls {
            // Its own parameters, and those of the programs around it.
            let has_copies = std::iter::successors(Some(*from), |&i| programs[i].parent).any(|i| gets[i]);
            let is_own = |area: &Area| matches!(area, Area::Own | Area::Outer(_) | Area::External(_));
            if arguments.iter().any(|a| a.is_copy || has_copies && !is_own(&a.place.area)) {
                (0..programs.len()).filter(|&i| found.is_or_can_be(i)).for_each(|i| gets[i] = true);
            }
        }
        if gets == before {
            break;
        }
    }
    let is_entered = |id: usize| calls.iter().any(|(_, found, _)| matches!(found, Found::Any) || *found == Found::Entry(id));
    kept.into_iter().filter(|&(i, value)| gets[i] && (value == "2" || is_entered(i))).collect()
}

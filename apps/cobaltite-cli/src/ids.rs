//! The ids which the file of coverage has, those of the graph (docs/ai/graph-export/README.md, "Ids").

use cobaltite_ir::Program;

/// The ids of the procedures without their kind: `PROG/SEC`, `PROG/SEC/PARA` or `PROG//PARA`, with the names of the graph.
pub fn procedure_paths(program: &str, p: &Program) -> Vec<String> {
    let place = |i: usize| p.procedure_sections.get(i).copied().unwrap_or((false, None));
    let names = cobaltite_graph::procedure_names(p.procedures.iter().enumerate().map(|(i, name)| (name.to_uppercase(), place(i).0, place(i).1)));
    let path = |(i, name): (usize, &String)| match place(i) {
        (true, _) => format!("{program}/{name}"),
        (false, Some(s)) => format!("{program}/{}/{name}", names[s]),
        _ => format!("{program}//{name}"),
    };
    names.iter().enumerate().map(path).collect()
}

/// The ids of [`Program::statements`] of a program which was lowered with coverage.
pub fn statement_ids(program: &str, p: &Program) -> Vec<String> {
    let paths = procedure_paths(program, p);
    let of = |s: &cobaltite_ir::Statement| {
        // One of a section before its first paragraph is in the paragraph with an empty name.
        let is_section = |k: usize| p.procedure_sections.get(k).is_some_and(|s| s.0);
        let owner = s.procedure.map_or_else(|| format!("{program}//"), |k| if is_section(k) { format!("{}/", paths[k]) } else { paths[k].clone() });
        format!("statement:{owner}#{}", s.number.expect("with coverage each statement has its number"))
    };
    p.statements.iter().map(of).collect()
}

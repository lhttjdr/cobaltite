//! [MF] Refusals of CHAIN before anything runs (D2): a run with a program for CICS, with an EXTERNAL record or
//! file, or with EXEC SQL, which no page settles for CHAIN. And a CHAIN by the name of a file, not yet.

use cobaltite_runtime::letters::{Finding, Wanted};
use cobaltite_runtime::programs::By;
use crate::{End, Operand, Operation, Position, Program};

/// Whether any program of the run is for CICS.
pub fn has_cics(programs: &[Program]) -> bool {
    programs.iter().any(|p| p.cics.is_some())
}

/// Whether any program of the run has an EXTERNAL record or file.
pub fn has_external(programs: &[Program]) -> bool {
    programs
        .iter()
        .any(|p| !p.externals.is_empty() || p.files.iter().any(|f| crate::externals::external_name(f).is_some()))
}

/// Whether any program of the run has EXEC SQL.
pub fn has_sql(programs: &[Program]) -> bool {
    programs.iter().any(|p| p.blocks.iter().any(|b| b.operations.iter().any(|(o, _)| matches!(o, Operation::Sql(_)))))
}

/// Each CHAIN of the programs which the run refuses before anything runs: the index of the program, the position of
/// the CHAIN and why. A run with CICS, EXTERNAL data or files, or EXEC SQL, in any of its programs, is refused; in another
/// run each CHAIN of [`by_file`].
pub fn refused(programs: &[Program]) -> Vec<(usize, Position, String)> {
    if !programs.iter().any(has_chain) {
        return Vec::new();
    }
    let text = if has_cics(programs) {
        cobaltite_runtime::statements::chain_cics()
    } else if has_external(programs) {
        cobaltite_runtime::statements::chain_external()
    } else if has_sql(programs) {
        cobaltite_runtime::statements::chain_sql()
    } else {
        return by_file(programs);
    };
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        for b in &p.blocks {
            if matches!(b.end, End::Chain { .. }) {
                out.push((i, b.end_position.clone(), text.clone()));
            }
        }
    }
    out
}

/// [MF] Each CHAIN by a literal which no program and no entry point has as its name, but the file of a program (HRLHLHPDF806).
/// A name in an item is known only at the statement.
pub fn by_file(programs: &[Program]) -> Vec<(usize, Position, String)> {
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        for b in &p.blocks {
            let End::Chain { program: Operand::Text(bytes), .. } = &b.end else { continue };
            let Ok(name) = p.called_name(bytes) else { continue };
            let is_dynamic = !p.calls_statically;
            let wanted = Wanted { name: &name, in_capitals: None, by: By::Chain, is_dynamic };
            if crate::programs::findings(programs, i, &wanted) != [Finding::Nothing] {
                continue;
            }
            if let Some(text) = cobaltite_runtime::programs::chain_by_file(programs, crate::programs::caller(p), &name, is_dynamic) {
                out.push((i, b.end_position.clone(), text));
            }
        }
    }
    out
}

/// The first CHAIN of the programs, if the description of the input has `[opentp1]`, and why the run refuses it before
/// anything runs. The description is known only when a run starts, so [`refused`] does not have it.
pub fn refused_with_opentp1(programs: &[Program]) -> Option<(usize, Position, String)> {
    let mut all = programs.iter().enumerate().flat_map(|(i, p)| p.blocks.iter().map(move |b| (i, b)));
    all.find(|(_, b)| matches!(b.end, End::Chain { .. })).map(|(i, b)| (i, b.end_position.clone(), cobaltite_runtime::statements::chain_opentp1()))
}

/// Whether the program has a CHAIN statement.
pub fn has_chain(p: &Program) -> bool {
    p.blocks.iter().any(|b| matches!(b.end, End::Chain { .. }))
}

/// [MF] Literal CHAINs of the source which pass control to itself, to a contained program, or to an entry point of
/// a program (HRLHLHPDF806), refused at lowering.
pub fn lowering_refused(programs: &[Program]) -> Vec<(usize, Position, String)> {
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        for b in &p.blocks {
            let End::Chain { program: Operand::Text(bytes), .. } = &b.end else { continue };
            let Ok(name) = p.called_name(bytes) else { continue };
            let is_dynamic = !p.calls_statically;
            let wanted = Wanted { name: &name, in_capitals: None, by: By::Chain, is_dynamic };
            let findings = crate::programs::findings(programs, i, &wanted);
            let mut text = None;
            for finding in findings {
                match finding {
                    Finding::Program(id) if id == i => {
                        text = Some(cobaltite_runtime::statements::chain_self(&name));
                        break;
                    }
                    Finding::Program(id) if programs[id].parent.is_some() => {
                        text = Some(cobaltite_runtime::statements::chain_contained(&name));
                        break;
                    }
                    Finding::Entry(id, _) => {
                        text = Some(cobaltite_runtime::statements::chain_entry(&name, &programs[id].name));
                        break;
                    }
                    Finding::SeveralEntries => {
                        text = Some(cobaltite_runtime::programs::several_entries(&name));
                        break;
                    }
                    Finding::Program(_) | Finding::Nothing | Finding::SeveralPrograms => {}
                }
            }
            if let Some(text) = text {
                out.push((i, b.end_position.clone(), text));
            }
        }
    }
    out
}

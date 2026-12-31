//! [MF] The two readings of a program name without quotation marks with CASE: the point UCA082 (`cobaltite_runtime::letters`,
//! design/mf-names-of-programs.md). A run in Java stops at it. A level which accepts it is refused before anything is translated, as Java
//! cannot give its warning.

use cobaltite_ir::{self as ir, programs, End, Operand, Operation, Position};
use cobaltite_runtime::letters::{findings, is_accepted, Wanted};
use cobaltite_runtime::programs::By;

use crate::calls::World;

/// The statements which can be the point in a program whose policy accepts it: the program, the place and why.
pub(crate) fn refused(programs: &[ir::Program]) -> Vec<(usize, Position, String)> {
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate().filter(|(_, p)| is_accepted(&p.unspecified)) {
        let mut look = |name: &Operand, by: By, letters: Option<&ir::CallLetters>, at: &Position| {
            let is_doubt = match name {
                Operand::Text(bytes) => p.called_name(bytes).is_ok_and(|name| {
                    let in_capitals = letters.and_then(|l| l.name_in_capitals.as_ref());
                    let is_dynamic = by == By::Cancel || !p.calls_statically;
                    findings(programs, &p.rules, i, &Wanted { name: &name, in_capitals, by, is_dynamic }).len() > 1
                }),
                Operand::Item(item) if matches!(&*item.kind, cobaltite_runtime::Kind::Text) => matches!(by, By::Entry | By::Address) && p.rules.program_names == cobaltite_rules::ProgramNames::LowerCase,
                _ => false,
            };
            if is_doubt || letters.is_some_and(|l| l.prototype.is_some()) {
                let text = "not supported in Java yet: UCA082 is accepted, which Java does not follow, as it cannot give its warning; without a level for it a run in Java stops at the point";
                out.push((i, at.clone(), text.to_string()));
            }
        };
        for b in &p.blocks {
            for (o, at) in &b.operations {
                if let Operation::Cancel { programs } = o {
                    programs.iter().for_each(|name| look(name, By::Cancel, None, at));
                }
            }
            if let End::Call { program, letters, .. } = &b.end {
                look(program, By::Call, letters.as_deref(), &b.end_position);
            }
        }
        for (address, at) in programs::program_addresses(p) {
            if let Some((name, by, _)) = programs::named_by(address) {
                look(name, by, None, at);
            }
        }
    }
    out
}

/// What `main` does first where a name is open, or a file has a name of its own: nothing is settled yet, whatever a run before in the same JVM had.
pub(crate) fn start(world: &World, id: usize) -> Option<String> {
    let own = if world.is_open(id) { format!("\"{}\"", world.classes[id]) } else { String::new() };
    let letters = world.has_open_names().then(|| format!("        Cobol.Letters.start({own});"));
    // By which name each program is there whose file has another one (UCA083), or tells it from others of its name.
    let there = if world.is_noted(id) { format!("\"{}\"", world.classes[id]) } else { String::new() };
    let files = world.has_noted().then(|| format!("        Cobol.LoadedAs.start({there});"));
    let lines: Vec<String> = letters.into_iter().chain(files).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

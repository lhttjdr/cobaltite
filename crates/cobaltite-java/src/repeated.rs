//! [MF] [IBM] A name more than once after USING of the header (`cobaltite_ir::taken`): a Java method has each parameter once, so
//! each CALL of such a program gets the arguments of its parameters before anything is translated. What a run asks when the
//! CALL is executed, where its arguments are, Java does not know, so it is refused.

use cobaltite_ir::{self as ir, programs::findings, End, Operand, Position};
use cobaltite_runtime::letters::{Finding, Wanted};

const FOUND_LATER: &str = "not supported in Java: a CALL which finds its program when it is executed, where a program has a name more than once after USING";

/// Whether a name of the USING of the header is there more than once.
fn has_repeated(p: &ir::Program) -> bool {
    let numbers = &p.takes.numbers;
    (0..numbers.len()).any(|i| numbers[..i].contains(&numbers[i]))
}

/// Whether an item is a parameter beside one with the same storage, by REDEFINES or in one record area: a field of Java is one storage.
fn has_redefined(p: &ir::Program) -> bool {
    let all = &p.takes;
    (0..all.numbers.len()).any(|i| (0..i).any(|k| all.storages[k] == all.storages[i] && all.numbers[k] != all.numbers[i]))
}

/// Gives the CALLs of `programs` the arguments of the parameters. What is refused: the program, the place and why.
pub(crate) fn arranged(programs: &mut [ir::Program]) -> Vec<(usize, Position, String)> {
    let mut refused = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        // Where the program starts, which is what tells of its header.
        let at = p.blocks.first().map_or_else(Position::default, |b| b.end_position.clone());
        if let Some(e) = p.entries.iter().find(|e| !e.takes.numbers.is_empty()) {
            refused.push((i, at.clone(), format!("not supported in Java yet: ENTRY {} with USING (HRLHLHPDF902)", e.name)));
        }
        if has_redefined(p) {
            refused.push((i, at, format!("not supported in Java: {} has an item after USING beside one with the same storage, as a field of Java is one storage", p.name)));
        }
    }
    let mut changes = Vec::new();
    let all: &[ir::Program] = programs;
    for (i, p) in all.iter().enumerate() {
        for (k, b) in p.blocks.iter().enumerate() {
            let End::Call { program, arguments, letters, .. } = &b.end else { continue };
            let Operand::Text(bytes) = program else {
                if !all.iter().any(has_repeated) {
                    continue;
                }
                refused.push((i, b.end_position.clone(), FOUND_LATER.to_string()));
                continue;
            };
            // What else is wrong with the name is told elsewhere.
            let Ok(name) = p.called_name(bytes) else { continue };
            // [MF] By each reading of a name without quotation marks (UCA082).
            let wanted = Wanted { name: &name, in_capitals: ir::second_name(letters), by: cobaltite_runtime::programs::By::Call, is_dynamic: !p.calls_statically };
            let found: Vec<usize> = findings(all, i, &wanted).into_iter().filter_map(|f| if let Finding::Program(id) = f { Some(id) } else { None }).collect();
            if !found.iter().any(|&id| has_repeated(&all[id]) || has_redefined(&all[id])) {
                continue;
            }
            let [id] = found[..] else {
                refused.push((i, b.end_position.clone(), FOUND_LATER.to_string()));
                continue;
            };
            match ir::taken(p, &all[id], None, arguments) {
                Err(text) => refused.push((i, b.end_position.clone(), text)),
                Ok(None) => {}
                Ok(Some(taken)) => match taken.asks.first() {
                    None => changes.push((i, k, taken.arguments)),
                    Some(ask) => {
                        let text = match (&ask.decision, ask.is_known) {
                            (Err(text), true) => text.clone(),
                            (Err(_), false) => format!(
                                "not supported in Java: a CALL of {}, which has a name more than once after USING, with arguments of which only the run tells \
                                 whether they are one storage",
                                all[id].name
                            ),
                            (Ok(notice), _) => format!(
                                "not supported in Java yet: a CALL of {} which gives one parameter two storages: {} is accepted, which Java does not follow, as it \
                                 cannot give its warning",
                                all[id].name, notice.code
                            ),
                        };
                        refused.push((i, b.end_position.clone(), text));
                    }
                },
            }
        }
    }
    for (i, k, given) in changes {
        if let End::Call { arguments, .. } = &mut programs[i].blocks[k].end {
            *arguments = given;
        }
    }
    refused
}

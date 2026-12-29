//! [MF] A CALL of a routine of the run-time library which Cobaltite executes (`cobaltite_rules::libraries::executed`;
//! design/mf-library-text-logic.md): what is refused of it before the run, or at the CALL for a name in an item. The
//! interpreter, compiled programs and Java ask this.

use cobaltite_rules::libraries::{executed, is_length, shown, Executed, Given, Passed};
use cobaltite_runtime::Kind;

use crate::programs::{find_entry, find_program};
use crate::{is_little, Argument, End, Operand, Passing, Position, Program, Returning};

/// Why a CALL of `e` by `program` is refused with these arguments, if it is.
pub fn refused_call(program: &Program, e: &Executed, arguments: &[Argument], returning: Option<&Returning>) -> Option<String> {
    let name = shown(e.routine.name);
    if program.ebcdic && e.does.is_text() {
        return Some(format!("not supported: CALL {name} with CHARSET\"EBCDIC\", with which this routine is not supported (HRCLRHCALL13)"));
    }
    let given: Vec<Given> = arguments.iter().map(|a| given(program, a)).collect();
    if let Some((_, text)) = e.fault(&given) {
        return Some(format!("not supported: {text}"));
    }
    match returning {
        // The status is an integer (HRCLRHCALL18).
        Some(Returning::Item(to)) if !matches!(&*to.kind, Kind::Number(_)) => {
            Some(format!("not supported: {} after RETURNING of CALL {name}, which is no fixed-point number: the status is one (HRCLRHCALL18)", to.name))
        }
        _ => None,
    }
}

fn given(program: &Program, a: &Argument) -> Given {
    let place = &a.place;
    let varies = place.part.is_some() || place.cut.is_some() || place.slides.is_some();
    let passed = match &a.passing {
        Passing::Omitted => Passed::Omitted,
        Passing::Reference => Passed::Reference,
        Passing::Value(_) => Passed::Value,
    };
    let is_integer = matches!(&*place.kind, Kind::Number(n) if n.scale == 0 && is_little(n).is_some());
    let address = program.system_area.map(|s| s as u64);
    let length = matches!(passed, Passed::Value).then(|| is_integer && is_length(place.size as u64, address));
    Given { passed, size: (!varies).then_some(place.size as u64), is_length: length }
}

/// A CALL which is refused before the run.
#[derive(Clone, Debug)]
pub struct RefusedRoutine {
    /// The index of the program.
    pub program: usize,
    pub position: Position,
    /// The name which the CALL has: an answer of `[[calls]]` for it is before the routine, so that the CALL is not refused.
    pub name: String,
    pub text: String,
}

/// Before the run: each CALL by a literal, which no program and no entry point answers, of a routine which is executed, but not
/// so ([`refused_call`]).
pub fn refused_routines(programs: &[Program]) -> Vec<RefusedRoutine> {
    let mut out = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        for b in &p.blocks {
            let End::Call { program: Operand::Text(bytes), arguments, returning, .. } = &b.end else { continue };
            let Ok(name) = p.called_name(bytes) else { continue };
            let Some(e) = executed(p.library, &name) else { continue };
            let is_dynamic = !p.calls_statically;
            if !matches!(find_program(programs, i, &name, is_dynamic), Ok(None)) || !matches!(find_entry(programs, &name, is_dynamic), Ok(None)) {
                continue;
            }
            if let Some(text) = refused_call(p, e, arguments, returning.as_ref()) {
                out.push(RefusedRoutine { program: i, position: b.end_position.clone(), name, text });
            }
        }
    }
    out
}

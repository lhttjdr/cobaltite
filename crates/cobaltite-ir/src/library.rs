//! [MF] A CALL of a routine of the run-time library which Cobaltite executes (`cobaltite_rules::libraries::executed`;
//! design/mf-library-text-logic.md): what is refused of it before the run, or at the CALL for a name in an item. The
//! interpreter, compiled programs and Java ask this.

use cobaltite_rules::libraries::{all_executed, executed, is_length, shown, Does, Executed, Given, Library, Passed};
use cobaltite_runtime::Kind;

use crate::programs::{find_entry, find_program};
use crate::{is_little, Argument, End, Operand, Passing, Position, Program, Returning};

/// How the name of a file is mapped which a routine of the library gets: as the value of a data item in ASSIGN (gkf1742952583527 of
/// Visual COBOL 12.0 counts CBL_OPEN_FILE and CBL_CREATE_FILE among the uses of the mapping).
pub fn mapping(program: &Program) -> cobaltite_runtime::files::Mapping {
    program.name_mapping
}

/// Why a CALL of `e` by `program` is refused with these arguments, if it is.
pub fn refused_call(program: &Program, e: &Executed, arguments: &[Argument], returning: Option<&Returning>) -> Option<String> {
    let name = shown(e.routine.name);
    if let Some(page) = e.does.not_with_ebcdic().filter(|_| program.ebcdic) {
        return Some(format!("not supported: CALL {name} with CHARSET\"EBCDIC\", with which this routine is not supported ({page})"));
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

/// Finds the CALLs of the routines for byte-stream files in the programs of a run, and whether there can be one. RETURN-CODE goes
/// from program to program, so that all of them follow then what a status does not tell (UCA051, UCA053;
/// design/mf-library-byte-streams.md). For a name in an item the programs are searched for it; where it is made otherwise the
/// point is decided at the CALL.
pub fn follow_statuses(programs: &mut [Program]) {
    let is_file = |p: &Program, name: &str| executed(p.library, name).is_some_and(|e| e.does.is_file());
    let mut calls: Vec<Vec<crate::BlockId>> = Vec::new();
    let mut is_there = false;
    for (i, p) in programs.iter().enumerate() {
        let mut of_program = Vec::new();
        for (b, block) in p.blocks.iter().enumerate() {
            match &block.end {
                End::Call { program: Operand::Text(bytes), .. } => {
                    let Some(name) = p.called_name(bytes).ok().filter(|n| is_file(p, n)) else { continue };
                    let is_dynamic = !p.calls_statically;
                    if matches!(find_program(programs, i, &name, is_dynamic), Ok(None)) && matches!(find_entry(programs, &name, is_dynamic), Ok(None)) {
                        of_program.push(b);
                    }
                }
                End::Call { program: Operand::Item(_), .. } if p.library == Some(Library::MicroFocus) && !is_there => {
                    is_there = all_executed().iter().filter(|e| e.does.is_file()).any(|e| has_text(&p.memory, e.routine.name.as_bytes()));
                }
                _ => {}
            }
        }
        is_there |= !of_program.is_empty();
        calls.push(of_program);
    }
    for (p, calls) in programs.iter_mut().zip(calls) {
        let follows = is_there && p.library == Some(Library::MicroFocus);
        if follows != p.follows_statuses || calls != p.byte_file_calls {
            (p.follows_statuses, p.byte_file_calls) = (follows, calls);
            p.watched = crate::undefined::watched(p);
        }
    }
}

fn has_text(memory: &[u8], name: &[u8]) -> bool {
    memory.windows(name.len()).any(|w| w.eq_ignore_ascii_case(name))
}

/// The CALL of a routine for byte-stream files which this end is, with its arguments and what is after RETURNING.
pub fn byte_file_call<'a>(program: &'a Program, end: &'a End) -> Option<(&'static Executed, &'a [Argument], Option<&'a Returning>)> {
    if !program.byte_file_calls.iter().any(|&b| std::ptr::eq(&program.blocks[b].end, end)) {
        return None;
    }
    let End::Call { program: Operand::Text(name), arguments, returning, .. } = end else { return None };
    let e = executed(program.library, &program.called_name(name).ok()?)?;
    Some((e, arguments, returning.as_ref()))
}

/// Those CALLs of the program.
pub fn byte_file_calls(program: &Program) -> impl Iterator<Item = (&'static Executed, &[Argument], Option<&Returning>)> {
    program.byte_file_calls.iter().filter_map(move |&b| byte_file_call(program, &program.blocks[b].end))
}

/// The argument which can be a point after the CALL: the buffer of a CBL_READ_FILE where flags is 128 (UCA052), and the details of a
/// file which does not exist after CBL_CHECK_FILE_EXIST (UCA059).
pub fn untold_buffer<'a>(e: &Executed, arguments: &'a [Argument]) -> Option<&'a crate::Place> {
    let which = match e.does {
        Does::ReadFile => 4,
        Does::CheckFile => 1,
        _ => return None,
    };
    arguments.get(which).filter(|a| arguments.len() == e.parameters.len() && !a.is_copy).map(|a| &a.place)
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

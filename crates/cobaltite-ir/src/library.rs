//! [MF] A CALL of a routine of the run-time library which Cobaltite executes (`cobaltite_rules::libraries::executed`;
//! design/mf-library-text-logic.md): what is refused of it before the run, or at the CALL for a name in an item. The
//! interpreter, compiled programs and Java ask this.

use cobaltite_rules::libraries::{all_executed, below_level_01, executed, is_length, shown, Does, Executed, Given, Library, Passed};
use cobaltite_rules::unspecified::{registry, Decision};
use cobaltite_runtime::Kind;

use cobaltite_runtime::programs::By;

use crate::programs::{can_find, can_miss};
use crate::{is_little, Argument, End, Operand, Operation, Passing, Position, Program, Returning};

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
    if e.does == Does::AllocMem && arguments[0].below_01 {
        if let Decision::Refuse(r) = registry().decide("UCA074", &program.unspecified) {
            return Some(r.with(&below_level_01(&arguments[0].place.name)));
        }
    }
    match returning {
        // The status is an integer (HRCLRHCALL18).
        Some(Returning::Item(to)) if !matches!(&*to.kind, Kind::Number(_)) => {
            Some(format!("not supported: {} after RETURNING of CALL {name}, which is no fixed-point number: the status is one (HRCLRHCALL18)", to.name))
        }
        _ => None,
    }
}

/// Whether a program of the run can call CBL_ALLOC_MEM: by a literal, or by a name in an item where the storage of a program has
/// its text at first, or a statement has it in a literal, as MOVE to that item. Then the run follows the bytes which nothing was put into (UCA072), and the pointer after a status which is not 0
/// (UCA073); else both are decided at the CALL.
pub fn can_allocate<'a>(programs: impl Iterator<Item = &'a Program> + Clone) -> bool {
    let allocates = |p: &Program, name: &str| executed(p.library, name).is_some_and(|e| e.does == Does::AllocMem);
    can_call(programs.clone().filter(|p| p.library == Some(Library::MicroFocus)), programs, "CBL_ALLOC_MEM", allocates)
}

/// Whether a program of the run can call MQCONN or MQCONNX of the MQI, found in the same way. Then the run follows Hconn after a call which
/// failed, which IBM MQ leaves undefined (design/mqi.md, "Steps of `execute`"); else the item keeps what it had.
pub fn can_connect_to_mq<'a>(programs: impl Iterator<Item = &'a Program> + Clone) -> bool {
    // The text of the one is in that of the other.
    can_call(programs.clone(), programs, "MQCONN", |_, name| ["MQCONN", "MQCONNX"].iter().any(|n| name.trim().eq_ignore_ascii_case(n)))
}

/// Whether one of `callers` can call the routine which `is_it` tells: by a literal, or by a name in an item where the storage of a program of the
/// run has `name` at first, or a statement has it in a literal.
fn can_call<'a>(callers: impl Iterator<Item = &'a Program>, programs: impl Iterator<Item = &'a Program> + Clone, name: &str, is_it: impl Fn(&Program, &str) -> bool) -> bool {
    // Also as a program with EBCDIC data has it.
    let names = [name.as_bytes().to_vec(), in_ebcdic(name), in_ebcdic(&name.to_lowercase())];
    let mut calls = callers.flat_map(|p| p.blocks.iter().map(move |b| (p, &b.end)));
    let mut has_name = None;
    calls.any(|(p, end)| match end {
        End::Call { program: Operand::Text(bytes), .. } => p.called_name(bytes).is_ok_and(|n| is_it(p, &n)),
        End::Call { program: Operand::Item(_), .. } => *has_name.get_or_insert_with(|| programs.clone().any(|p| names.iter().any(|n| has_text(&p.memory, n) || puts_text(p, n)))),
        _ => false,
    })
}

fn in_ebcdic(text: &str) -> Vec<u8> {
    text.bytes().map(cobaltite_runtime::charset::to_ebcdic).collect()
}

/// Whether a statement of the program puts a literal with this text somewhere.
fn puts_text(program: &Program, name: &[u8]) -> bool {
    let has = |o: &Operand| operand_has_text(o, name);
    let pieces_have = |pieces: &[(usize, Vec<u8>)]| pieces.iter().any(|(_, bytes)| has_text(bytes, name));
    program.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| match o {
        Operation::Move { from, .. } => has(from),
        Operation::String { items, .. } => items.iter().any(|(item, _)| has(item)),
        Operation::Unstring { from, .. } => has(from),
        Operation::Replace { phrases, .. } => phrases.iter().any(|(_, by)| has(by)),
        Operation::Fill { pieces, .. } => pieces_have(pieces),
        Operation::Allocate { first, pieces, .. } => first.as_ref().is_some_and(has) || pieces_have(pieces),
        Operation::Count(_) | Operation::Compute { .. } | Operation::Divide { .. } | Operation::Accept { .. } | Operation::Display { .. }
        | Operation::Pause { .. } | Operation::Unlock { .. } | Operation::FreeRecordLocks | Operation::ForgetException | Operation::PassOver { .. }
        | Operation::CheckOccurrences { .. } | Operation::Switch { .. } | Operation::SetObject { .. } | Operation::SetClass { .. }
        | Operation::Point { .. } | Operation::PointBy { .. } | Operation::Free { .. } | Operation::Tally { .. } | Operation::Convert { .. }
        | Operation::Alter { .. } | Operation::Open { .. } | Operation::Close { .. } | Operation::DeleteFile { .. } | Operation::Read { .. }
        | Operation::Write { .. } | Operation::Print { .. } | Operation::PrintPage { .. } | Operation::Shares { .. } | Operation::Fail(_)
        | Operation::SaveFrame(_) | Operation::RestoreFrame(_) | Operation::Rewrite { .. } | Operation::Delete { .. } | Operation::Start { .. }
        | Operation::SortBegin { .. } | Operation::SortUsing { .. } | Operation::SortRecords { .. } | Operation::SortGiving { .. }
        | Operation::SortDeclared { .. } | Operation::SortEnd { .. } | Operation::SortTable { .. } | Operation::Release { .. }
        | Operation::Return { .. } | Operation::Cancel { .. } | Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. }
        | Operation::SwitchPaths { .. } | Operation::MessageCount { .. } | Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_)
        | Operation::CallForScreen(_) | Operation::Outside(_) | Operation::Markup(_) | Operation::Sql(_) => false,
    })
}

fn operand_has_text(o: &Operand, name: &[u8]) -> bool {
    match o {
        Operand::Text(bytes) => has_text(bytes, name),
        Operand::Figurative(cobaltite_runtime::Figurative::All(bytes)) => has_text(bytes, name),
        Operand::Function(f) => f.arguments.iter().any(|a| matches!(a, crate::Given::One(o) if operand_has_text(o, name))),
        _ => false,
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
    let is_short = is_integer && matches!(place.size, 1 | 2);
    let is_pointer = matches!(&*place.kind, Kind::Pointer(p) if !p.of_program) && address.is_none_or(|size| size == place.size as u64);
    Given { passed, size: (!varies).then_some(place.size as u64), is_length: length, is_short, is_pointer: Some(is_pointer) }
}

/// Finds the CALLs of the routines for byte-stream files in the programs of a run, and whether there can be one. RETURN-CODE goes
/// from program to program, so that all of them follow then what a status does not tell (UCA051, UCA053;
/// design/mf-library-byte-streams.md). For a name in an item the programs are searched for it; where it is made otherwise the
/// point is decided at the CALL. They follow RETURN-CODE too where a function of the user has a CALL: whether the unit which refers to it has the
/// code of that is not told (`cobaltite_runtime::undefined::Marks::code_of_function`).
pub fn follow_statuses(programs: &mut [Program]) {
    let is_file = |p: &Program, name: &str| executed(p.library, name).is_some_and(|e| e.does.is_file());
    let mut calls: Vec<Vec<crate::BlockId>> = Vec::new();
    let mut is_there = false;
    for (i, p) in programs.iter().enumerate() {
        let mut of_program = Vec::new();
        for (b, block) in p.blocks.iter().enumerate() {
            match &block.end {
                End::Call { program: Operand::Text(bytes), letters, .. } => {
                    let Some(name) = p.called_name(bytes).ok().filter(|n| is_file(p, n)) else { continue };
                    let is_dynamic = !p.calls_statically;
                    if can_miss(programs, i, By::Call, (&name, crate::second_name(letters)), is_dynamic) {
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
    let calls_in_function = |p: &Program| matches!(p.unit, crate::Unit::Function) && p.blocks.iter().any(|b| matches!(b.end, End::Call { .. }));
    is_there |= programs.iter().any(calls_in_function);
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

/// The argument which can be a point after the CALL: the details of a file which does not exist after CBL_CHECK_FILE_EXIST (UCA059).
pub fn untold_buffer<'a>(e: &Executed, arguments: &'a [Argument]) -> Option<&'a crate::Place> {
    if e.does != Does::CheckFile {
        return None;
    }
    arguments.get(1).filter(|a| arguments.len() == e.parameters.len() && !a.is_copy).map(|a| &a.place)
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
            let End::Call { program: Operand::Text(bytes), arguments, returning, letters, .. } = &b.end else { continue };
            let Ok(name) = p.called_name(bytes) else { continue };
            let Some(e) = executed(p.library, &name) else { continue };
            let is_dynamic = !p.calls_statically;
            if can_find(programs, i, By::Call, (&name, crate::second_name(letters)), is_dynamic) {
                continue;
            }
            if let Some(text) = refused_call(p, e, arguments, returning.as_ref()) {
                out.push(RefusedRoutine { program: i, position: b.end_position.clone(), name, text });
            }
        }
        for b in &p.blocks {
            let End::Chain { program: Operand::Text(bytes), .. } = &b.end else { continue };
            let Ok(name) = p.called_name(bytes) else { continue };
            if cobaltite_rules::libraries::what(p.library, &name).is_none() {
                continue;
            }
            let is_dynamic = !p.calls_statically;
            if can_find(programs, i, By::Chain, (&name, None), is_dynamic) {
                continue;
            }
            let is_given = crate::programs::is_given(programs, &name);
            if let Some(text) = cobaltite_rules::libraries::chain_refused(p.library, &name, is_given) {
                out.push(RefusedRoutine { program: i, position: b.end_position.clone(), name, text });
            }
        }
    }
    out
}

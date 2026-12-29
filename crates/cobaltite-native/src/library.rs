//! [MF] CALL of the routines of the run-time library which are executed, in a compiled program, as `cobaltite run` makes them:
//! both go through `cobaltite_runtime::library` (design/mf-library-text-logic.md).

use cobaltite_rules::libraries::{executed, leads, Usage};
use cobaltite_runtime::library::{execute, At};
use cobaltite_runtime::statements;
use serde::{Deserialize, Serialize};

use crate::{bytes, bytes_mut, Ctx};

/// A CALL which can be one of them.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LibraryMeta {
    /// The routines, by the names of the list, for which this CALL has other arguments or another item after RETURNING than
    /// the page, and why it is refused (`cobaltite_ir::library::refused_call`).
    pub refused: Vec<(String, String)>,
}

/// A CALL by a literal which is refused before the run, if no answer of `[[calls]]` has the name.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RefusedRoutine {
    pub program: u32,
    pub position: u32,
    pub name: String,
    pub text: String,
}

/// What [`cbl_library_call`] gets: where an argument is, the bytes of the item, those from its start to the end of the
/// storage which it is in, and its kind and name.
#[repr(C)]
pub struct Argument {
    ptr: *mut u8,
    size: u64,
    room: u64,
    kind: u32,
    name: u32,
}

impl Ctx {
    /// The first CALL of a routine which its page does not have so ends the run before the first statement.
    pub(crate) fn refuse_routines(&mut self) {
        let refused = self.meta.library_refused.iter().find(|r| !self.is_described(r.program, &r.name));
        if let Some(r) = refused.cloned() {
            self.position = r.position;
            self.fail(&r.text);
        }
    }
}

/// Whether the CALL `call` of [`crate::Meta::library`] in program `caller`, of a name which no program has, is one of a routine
/// which is executed: then [`cbl_library_call`] comes next. An answer of the description of the input is before it. Ends the
/// run if the routine is refused with these arguments.
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_library_is(ctx: &mut Ctx, caller: u32, call: u32, name: *const u8, len: u64) -> bool {
    let name = crate::programs::name_in(ctx, name, len);
    let Some(e) = executed(ctx.meta.programs[caller as usize].library, &name) else { return false };
    if ctx.is_described(caller, &name) {
        return false;
    }
    let refused = ctx.meta.library[call as usize].refused.iter().find(|(routine, _)| routine == e.routine.name).map(|(_, text)| text.clone());
    if let Some(text) = refused {
        ctx.fail(&text);
    }
    true
}

/// Executes the routine after [`cbl_library_is`], with `count` arguments, as many as it has parameters. `status` is the item
/// of RETURNING, or RETURN-CODE if `is_code`, or a null pointer: neither changes then.
///
/// # Safety
///
/// `name` has `len` bytes, `arguments` has `count` places, and each item its bytes, as the program gives them.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_library_call(
    ctx: &mut Ctx,
    caller: u32,
    name: *const u8,
    len: u64,
    arguments: *const Argument,
    count: u64,
    status: *mut u8,
    status_len: u64,
    status_kind: u32,
    is_code: bool,
) {
    let name = crate::programs::name_in(ctx, name, len);
    let program = &ctx.meta.programs[caller as usize];
    let e = executed(program.library, &name).expect("cbl_library_is came before");
    let arguments = std::slice::from_raw_parts(arguments, count as usize);
    let mut at = Vec::new();
    let mut names = Vec::new();
    let mut length = Ok(None);
    for (p, a) in e.parameters.iter().zip(arguments) {
        if p.usage == Usage::Length {
            length = statements::integer_of(ctx.kind(a.kind), bytes(a.ptr, a.size), ctx.text(a.name)).map(Some);
        } else {
            at.push(At { start: a.ptr as usize, size: a.size as usize, room: a.room as usize });
            names.push(ctx.text(a.name));
        }
    }
    // SAFETY: only what is within the storage of the argument is read, which `execute` checks before.
    let read = |which: usize, n: usize| {
        ctx.undefined.check_known(at[which].start as *const u8, n, names[which])?;
        Ok::<Vec<u8>, String>(bytes(at[which].start as *const u8, n as u64).to_vec())
    };
    let encoding = ctx.meta.source_encoding.as_deref();
    let changed = length.and_then(|length| execute(e, &at, length, &read, &|| leads(encoding), ctx.policy()));
    let changed = match changed {
        Ok(changed) => changed,
        Err(text) => ctx.fail(&text),
    };
    let (start, size) = (at[changed.which].start as *mut u8, changed.bytes.len() as u64);
    ctx.undefined.defines(start, size);
    bytes_mut(start, size).copy_from_slice(&changed.bytes);
    // The status, which is always 0 (HRCLRHCALL18).
    if status.is_null() || is_code && !e.sets_return_code {
        return;
    }
    ctx.undefined.defines(status, status_len);
    let kind = ctx.kind(status_kind).clone();
    if let Err(text) = statements::put_integer(&kind, bytes_mut(status, status_len), 0, if is_code { "RETURN-CODE" } else { "the item after RETURNING" }) {
        ctx.fail(&text);
    }
}

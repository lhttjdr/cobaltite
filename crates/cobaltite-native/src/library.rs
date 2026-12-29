//! [MF] CALL of the routines of the run-time library which are executed, in a compiled program, as `cobaltite run` makes them:
//! both go through `cobaltite_runtime::library` (design/mf-library-text-logic.md) and `cobaltite_runtime::byte_files`
//! (design/mf-library-byte-streams.md).

use std::cell::RefCell;
use std::path::PathBuf;

use cobaltite_rules::libraries::{executed, leads, Usage};
use cobaltite_rules::unspecified::{registry, Policy};
use cobaltite_runtime::byte_files::{self, Caller, Located, Status};
use cobaltite_runtime::library::{execute, At};
use cobaltite_runtime::files::os_path_of;
use cobaltite_runtime::outside::os_name;
use cobaltite_runtime::statements;
use cobaltite_runtime::whole_files::FOLDER_NOT_UTF_8;
use serde::{Deserialize, Serialize};

use crate::{bytes, bytes_mut, Ctx};

/// A CALL which can be one of them.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LibraryMeta {
    /// The routines, by the names of the list, for which this CALL has other arguments or another item after RETURNING than
    /// the page, and why it is refused (`cobaltite_ir::library::refused_call`).
    pub refused: Vec<(String, String)>,
    /// Whether the uses of the item which gets the status are checked, and for each argument whether those of its item are
    /// (`cobaltite_ir::undefined::of_byte_files`): else a point of it is decided at the CALL.
    #[serde(default)]
    pub follows_status: bool,
    #[serde(default)]
    pub follows_arguments: Vec<bool>,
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
    call: u32,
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
    let mut values = Ok(Vec::new());
    for (p, a) in e.parameters.iter().zip(arguments) {
        if p.usage == Usage::Length {
            let value = statements::integer_of(ctx.kind(a.kind), bytes(a.ptr, a.size), ctx.text(a.name));
            values = values.and_then(|mut all: Vec<i128>| value.map(|n| { all.push(n); all }));
        } else {
            at.push(At { start: a.ptr as usize, size: a.size as usize, room: a.room as usize });
            names.push(ctx.text(a.name));
        }
    }
    if e.does.is_file() {
        let policy = ctx.policy().clone();
        let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        let files = OfFiles { encoding: ctx.meta.source_encoding.clone(), ctx: RefCell::new(&mut *ctx), caller, at: &at, names: &names, policy };
        let done = values.and_then(|values| byte_files::execute(e, &at, &values, &files));
        drop(files);
        match done {
            Ok(done) => byte_file_done(ctx, call, done, &at, (status, status_len, status_kind, is_code)),
            Err(text) => ctx.fail(&text),
        }
        return;
    }
    // SAFETY: only what is within the storage of the argument is read, which `execute` checks before.
    let read = |which: usize, n: usize| {
        ctx.undefined.check_known(at[which].start as *const u8, n, names[which])?;
        Ok::<Vec<u8>, String>(bytes(at[which].start as *const u8, n as u64).to_vec())
    };
    let encoding = ctx.meta.source_encoding.as_deref();
    let changed = values.and_then(|values| execute(e, &at, values.first().copied(), &read, &|| leads(encoding), ctx.policy()));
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

/// As `byte_file_done` of the interpreter: stores what comes of the routine, and follows what it does not tell. `to`: the item of
/// the status, its size and its kind, and whether it is RETURN-CODE.
unsafe fn byte_file_done(ctx: &mut Ctx, call: u32, done: byte_files::Done, at: &[At], to: (*mut u8, u64, u32, bool)) {
    let (status, status_len, status_kind, is_code) = to;
    let meta = &ctx.meta.library[call as usize];
    let follows_status = meta.follows_status;
    let follows_buffer = done.untold_buffer.as_ref().is_some_and(|b| meta.follows_arguments.get(b.which) == Some(&true));
    let point = match &done.status {
        Status::Number(_) => None,
        Status::Failed(_, code, place) => Some((*code, place.as_str(), true)),
        Status::Untold(place) => Some(("UCA051", place.as_str(), false)),
    };
    let point = point.filter(|_| !status.is_null());
    let here = [point.filter(|_| !follows_status).map(|(code, place, _)| (code, place)), done.untold_buffer.as_ref().filter(|_| !follows_buffer).map(|b| (b.code, b.place.as_str()))];
    for (code, place) in here.into_iter().flatten() {
        let decided = registry().decide(code, ctx.policy()).noted().map(|_| ()).map_err(|r| r.with(place));
        if let Err(text) = decided {
            ctx.fail(&text);
        }
    }
    for changed in &done.changed {
        let (start, size) = (at[changed.which].start as *mut u8, changed.bytes.len() as u64);
        ctx.undefined.defines(start, size);
        bytes_mut(start, size).copy_from_slice(&changed.bytes);
    }
    if let Some(b) = done.untold_buffer.as_ref().filter(|_| follows_buffer) {
        ctx.undefined.mark_point(at[b.which].start as *const u8, at[b.which].size as u64, b.code, &b.place, false);
    }
    if status.is_null() {
        return;
    }
    ctx.undefined.defines(status, status_len);
    let kind = ctx.kind(status_kind).clone();
    let name = if is_code { "RETURN-CODE" } else { "the item after RETURNING" };
    if let Err(text) = statements::put_integer(&kind, bytes_mut(status, status_len), i128::from(done.status.number()), name) {
        ctx.fail(&text);
    }
    if let Some((code, place, is_failure)) = point.filter(|_| follows_status) {
        ctx.undefined.mark_point(status, status_len, code, place, is_failure);
    }
}

/// What a routine for files asks for.
struct OfFiles<'a> {
    ctx: RefCell<&'a mut Ctx>,
    caller: u32,
    at: &'a [At],
    names: &'a [String],
    encoding: Option<String>,
    policy: Policy,
}

impl Caller for OfFiles<'_> {
    fn read(&self, which: usize, n: usize) -> Result<Vec<u8>, String> {
        let start = self.at[which].start as *const u8;
        self.ctx.borrow().undefined.check_known(start, n, &self.names[which])?;
        // SAFETY: `byte_files` reads no more of an argument than its item has.
        Ok(unsafe { bytes(start, n as u64) }.to_vec())
    }

    fn starts(&self, bytes: &[u8]) -> Vec<bool> {
        cobaltite_core::util::character_starts_with(bytes, self.encoding.as_deref())
    }

    fn locate(&self, name: &[u8], creating: bool) -> Result<Located, String> {
        let mut ctx = self.ctx.borrow_mut();
        let mapping = ctx.meta.programs[self.caller as usize].name_mapping.expect("a program of Micro Focus has it");
        let characters = ctx.decoded_name(name, |_| "the name of a file which a routine gets".to_string());
        Ok(byte_files::located(ctx.located_name(name, characters, mapping, "the file of a CALL", creating)))
    }

    fn folder(&self, name: &[u8]) -> Result<Option<PathBuf>, String> {
        let mut ctx = self.ctx.borrow_mut();
        if ctx.is_without_other_files() {
            return Ok(None);
        }
        let characters = ctx.decoded_name(name, |_| "the name of a folder which a routine gets".to_string());
        os_path_of(os_name(name, &characters)).map(Some).ok_or_else(|| FOLDER_NOT_UTF_8.to_string())
    }

    fn variable(&self, name: &[u8]) -> Result<Option<Vec<u8>>, String> {
        let mut ctx = self.ctx.borrow_mut();
        let characters = ctx.decoded_name(name, |_| "the name of an environment variable which a routine gets".to_string());
        ctx.changed.value_of(&os_name(name, &characters), |n| ctx.variable_outside(n))
    }

    fn policy(&self) -> &Policy {
        &self.policy
    }
}

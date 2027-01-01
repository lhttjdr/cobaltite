//! [MF] CALL of the routines of the run-time library which are executed, in a compiled program, as `cobaltite run` makes them:
//! both go through `cobaltite_runtime::library` (design/mf-library-text-logic.md) and `cobaltite_runtime::byte_files`
//! (design/mf-library-byte-streams.md).

use std::cell::RefCell;
use std::ops::Range;
use std::path::PathBuf;

use cobaltite_rules::libraries::{answered, executed, leads, Does, Executed, Usage};
use cobaltite_rules::unspecified::{registry, Policy};
use cobaltite_runtime::byte_files::{self, Caller, Located, Status};
use cobaltite_runtime::library::{execute, puts_back, At};
use cobaltite_runtime::files::os_path_of;
use cobaltite_runtime::memory::{self, Asked};
use cobaltite_runtime::outside::os_name;
use cobaltite_runtime::pointer::{no_more_addresses, Origin};
use cobaltite_runtime::statements;
use cobaltite_runtime::whole_files::FOLDER_NOT_UTF_8;
use cobaltite_runtime::{Decimal, Kind};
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
    /// The name of the item after RETURNING, for CBL_FREE_MEM of the memory which it is in.
    #[serde(default)]
    pub returning: Option<String>,
    /// CBL_ALLOC_MEM: the pointer is below level 01, which a level accepts (UCA074).
    #[serde(default)]
    pub below_01: bool,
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

/// Whether a CALL in program `caller` of the name in an item, or of a literal which is given as one, is one of a routine which is
/// executed, as `calls_routine` of the interpreter: no program and no entry point has the name, and it is a routine of the library
/// which no answer of `[[calls]]` is before, of the unit tests, of SQLLIB if the program is one of Pro*COBOL (`is_oracle`), one
/// of DL/I where it is executed (design/dli.md, "Which call it holds for"), or one of the MQI which the run makes (design/mqi.md). Such a routine asks itself for the bytes which it reads.
/// What is wrong with the name is told where the CALL looks for it.
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_calls_routine(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, is_dynamic: bool, is_oracle: bool, has_phrase: bool) -> bool {
    if ctx.undefined.check_known(name, len as usize, "").is_err() {
        return false;
    }
    let from = &ctx.meta.programs[caller as usize];
    let Some(name) = ctx.name_if_read(bytes(name, len), from.library) else { return false };
    let is_routine = match executed(from.library, &name) {
        Some(_) => !ctx.is_described(caller, &name),
        None => answered(&name).is_some() && (cobaltite_runtime::unit_test::routine(&name).is_some() || is_oracle) || ctx.asks_for_dli(&name) || ctx.asks_for_mq(&name),
    };
    // The CALL settles the reading of a name without quotation marks, or ends the run, before anything asks for its arguments.
    let wanted = cobaltite_runtime::letters::Wanted { name: &name, in_capitals: None, by: cobaltite_runtime::programs::By::Call, is_dynamic };
    let before = ctx.letters;
    let ends = ctx.foresees_call(caller, &wanted, has_phrase);
    let is_it = ends || is_routine && ctx.is_no_program(caller, &name, is_dynamic);
    ctx.letters = before;
    is_it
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
    if is_code && e.sets_return_code {
        ctx.has_given_code[caller as usize] = true;
    }
    let arguments = std::slice::from_raw_parts(arguments, count as usize);
    if e.does.is_memory() {
        let item = (!status.is_null() && !is_code).then(|| status as usize..status as usize + status_len as usize);
        let given = memory_call(ctx, call, e, arguments, item).unwrap_or_else(|text| ctx.fail(&text));
        give_status(ctx, given, (status, status_len, status_kind, is_code));
        return;
    }
    let mut at = Vec::new();
    let mut names = Vec::new();
    let mut values = Ok(Vec::new());
    for (p, a) in e.parameters.iter().zip(arguments) {
        if p.usage == Usage::Length {
            let read = ctx.undefined.argument_bytes(a.ptr, a.size as usize, ctx.text(a.name), ctx.policy());
            let value = read.and_then(|bytes| statements::integer_of(ctx.kind(a.kind), &bytes, ctx.text(a.name)));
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
    let read = |which: usize, from: usize, n: usize| ctx.undefined.argument_bytes((at[which].start + from) as *const u8, n, names[which], ctx.policy());
    let encoding = ctx.meta.source_encoding.as_deref();
    let changed = values.and_then(|values| execute(e, &at, values.first().copied(), &read, &|| leads(encoding), ctx.policy()));
    let changed = match changed {
        Ok(changed) => changed,
        Err(text) => ctx.fail(&text),
    };
    let (start, size) = ((at[changed.which].start + changed.start) as *mut u8, changed.bytes.len() as u64);
    match puts_back(e) {
        true => {
            ctx.undefined.knows(start, size);
            ctx.undefined.put_back(start, bytes(start, size), &changed.bytes);
        }
        false => ctx.undefined.defines(start, size),
    }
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

/// CBL_ALLOC_MEM and CBL_FREE_MEM (design/mf-library-memory.md), as `call_memory` of the interpreter: the status. `status`: where the
/// item after RETURNING is.
unsafe fn memory_call(ctx: &mut Ctx, call: u32, e: &'static Executed, arguments: &[Argument], status: Option<Range<usize>>) -> Result<u16, String> {
    let policy = ctx.policy().clone();
    let pointer = &arguments[0];
    let Kind::Pointer(kind) = ctx.kind(pointer.kind).clone() else { unreachable!("another one is refused") };
    let name = ctx.text(pointer.name).to_string();
    if e.does == Does::FreeMem {
        let returning = ctx.meta.library[call as usize].returning.clone().unwrap_or_default();
        let address = kind.get(&ctx.undefined.argument_bytes(pointer.ptr, pointer.size as usize, &name, &policy)?);
        if memory::frees(e, address, &ctx.storage.addresses, status.map(|at| (at, returning.as_str())), &policy)? {
            ctx.give_back(address);
        }
        return Ok(0);
    }
    let mut values = [memory::Value { number: 0, bytes: 0 }; 2];
    for (value, a) in values.iter_mut().zip(&arguments[1..]) {
        let bytes = ctx.undefined.argument_bytes(a.ptr, a.size as usize, ctx.text(a.name), &policy)?;
        let number = statements::integer_of(ctx.kind(a.kind), &bytes, ctx.text(a.name))?;
        *value = memory::Value { number, bytes: a.size as usize };
    }
    if ctx.meta.library[call as usize].below_01 {
        registry().decide("UCA074", &policy).noted().map_err(|r| r.with(&cobaltite_rules::libraries::below_level_01(&name)))?;
    }
    let (status, given) = match memory::asked(e, values[0], values[1], ctx.storage.addresses.shared(), &policy)? {
        Asked::Status(status) => (status, None),
        Asked::Memory { size, is_shared, is_of_run } => match ctx.allocate(Decimal::new(size, 0)) {
            None => (memory::NO_MEMORY, None),
            Some((block, len, address)) => {
                let owner = (!is_of_run).then(|| ctx.running());
                ctx.storage.addresses.is_of(address, Origin::Routine, owner, is_shared);
                (0, Some((block as usize..block as usize + len, address)))
            }
        },
    };
    let follows = ctx.meta.follows_not_known;
    let item = pointer.ptr as usize..pointer.ptr as usize + pointer.size as usize;
    match given {
        Some((block, address)) => {
            if let Some(why) = memory::not_known(e, false, follows, &policy)? {
                ctx.undefined.not_known(block, &why);
            }
            ctx.undefined.defines(pointer.ptr, pointer.size);
            if !kind.put(bytes_mut(pointer.ptr, pointer.size), address) {
                return Err(no_more_addresses(&name));
            }
        }
        // A pointer which was NULL is NULL, whether it is left or set to NULL.
        None if ctx.undefined.check_known(pointer.ptr, item.len(), "").is_err() || kind.get(bytes(pointer.ptr, pointer.size)) == 0 => {}
        None => {
            if let Some(why) = memory::not_known(e, true, follows, &policy)? {
                ctx.undefined.not_known(item, &why);
            }
        }
    }
    Ok(status)
}

/// Stores the status, as `to` tells: the item, its size and its kind, and whether it is RETURN-CODE.
unsafe fn give_status(ctx: &mut Ctx, status: u16, to: (*mut u8, u64, u32, bool)) {
    let (ptr, len, kind, is_code) = to;
    if ptr.is_null() {
        return;
    }
    ctx.undefined.defines(ptr, len);
    let kind = ctx.kind(kind).clone();
    let name = if is_code { "RETURN-CODE" } else { "the item after RETURNING" };
    if let Err(text) = statements::put_integer(&kind, bytes_mut(ptr, len), i128::from(status), name) {
        ctx.fail(&text);
    }
}

impl Ctx {
    /// Before the INITIAL program `id` is unloaded, as `memory_outlives` of the interpreter (UCA077).
    pub(crate) fn memory_outlives(&mut self, id: usize) {
        if !self.storage.addresses.owned_by(id).is_empty() {
            let program = &self.meta.programs[id];
            let refusal = memory::after_initial(&program.name, &program.unspecified);
            self.storage.addresses.outlive(id, refusal.as_deref());
        }
        for i in (0..self.meta.programs.len()).filter(|&i| self.meta.programs[i].parent == Some(id as u32)).collect::<Vec<_>>() {
            self.memory_outlives(i);
        }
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
        let (start, size) = ((at[changed.which].start + changed.start) as *mut u8, changed.bytes.len() as u64);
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
    fn read(&self, which: usize, from: usize, count: usize) -> Result<Vec<u8>, String> {
        let start = (self.at[which].start + from) as *const u8;
        // SAFETY: `byte_files` reads no more of an argument than its item has.
        unsafe { self.ctx.borrow().undefined.argument_bytes(start, count, &self.names[which], &self.policy) }
    }

    fn known(&self, which: usize, from: usize, most: usize) -> Vec<u8> {
        // SAFETY: as above.
        unsafe { self.ctx.borrow().undefined.known_argument_bytes((self.at[which].start + from) as *const u8, most) }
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

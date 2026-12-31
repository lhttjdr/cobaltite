//! Hitachi OpenTP1: CALL 'CBLDCRPC' and the other programs of its COBOL interface in a compiled
//! program, with `[opentp1]` in the description of the input, as `cobaltite run` makes them:
//! both go through `cobaltite_description::opentp1::execute`, which tells what each call does
//! and refuses, naming the page of 3000-3-D55-A0, what is not executed.
//!
//! A compiled program executes the single-process base (S1) of `[opentp1]`:
//! [`OpenTp1::is_single_process`](cobaltite_description::opentp1::OpenTp1::is_single_process).
//! A description outside it ends before the first program starts (`described.rs`, D2).

use std::io::Write;

use cobaltite_description::opentp1::{self, data, Around, Next};

use crate::args::{Args, OMITTED};
use crate::Ctx;

/// What the compiler needs to know of the calls, so that it refuses the same as the interpreter.
pub use cobaltite_description::opentp1::{program, refused_program};

/// What a compiled program says when the shared code asks for a service program, which no
/// single-process description can need: it fails instead of panicking.
const INTERNAL: &str = "internal error: an [opentp1] description which compiled programs execute reached a service program or a main loop; nothing of the call was executed";

impl Ctx {
    /// With `[opentp1]` in the description of a single-process description: a run unit whose data
    /// are EBCDIC, the first CALL of a program of OpenTP1 by a literal which is refused, and a CHAIN end
    /// the run before it starts, as `cobaltite run` does. A description outside S1 gives the D2
    /// refusal in `make_parameters` of `described.rs` instead.
    pub(crate) fn prepare_opentp1_refused(&mut self) {
        let single = self.described.as_ref().and_then(|d| d.description.opentp1.as_ref()).is_some_and(opentp1::OpenTp1::is_single_process);
        if !single {
            return;
        }
        if self.meta.programs[0].ebcdic {
            self.fail_at(None, opentp1::EBCDIC);
        }
        let calls: Vec<String> = self.described.as_ref().map(|d| d.description.calls.iter().map(|c| c.program.trim().to_string()).collect()).unwrap_or_default();
        let refused = self.meta.opentp1_refused.iter().find(|(_, name, _)| !calls.iter().any(|c| c.eq_ignore_ascii_case(name.trim()))).cloned();
        if let Some((position, _, text)) = refused {
            self.fail_at(Some(position), &text);
        }
        if let Some((position, text)) = self.meta.opentp1_chain.clone() {
            self.fail_at(Some(position), &text);
        }
    }

    /// Before the run: the files of the host which have the DAM files and TAM tables of the
    /// description. Only for a single-process description; it has none, so nothing is opened or
    /// read here, and a description outside S1 gives the D2 refusal instead of a file error.
    pub(crate) fn prepare_opentp1(&mut self) {
        let Some(o) = self.described.as_ref().and_then(|d| d.description.opentp1.as_ref()).filter(|o| o.is_single_process()).cloned() else { return };
        match data::Files::new(&o) {
            Ok(files) => self.opentp1_files = files,
            Err(text) => self.not_given(&text),
        }
    }

    /// At the end of a run which did not fail, as the interpreter's `opentp1_ends`: a transaction
    /// which is open is committed, or rolled back if it can only roll back. With no file of the
    /// host in S1 this writes nothing.
    pub(crate) fn opentp1_ends(&mut self) -> Result<(), String> {
        let Some(open) = self.opentp1.own_transaction() else { return Ok(()) };
        let Some(o) = self.described.as_ref().and_then(|d| d.description.opentp1.clone()) else { return Ok(()) };
        // No program reaches this: with EXEC SQL in the run the first change is refused at its call, and S1 has no file.
        if self.opentp1_files.changes(open) && !self.meta.sql.is_empty() {
            return Err("internal error: a transaction of OpenTP1 changed DAM files or TAM tables in a run with EXEC SQL".into());
        }
        self.opentp1_files.ended(&o, open, !self.opentp1.rolls_back())
    }
}

/// Whether a CALL of a program which is not there, whose name is at `name`, is one of OpenTP1
/// which the run makes: the description has `[opentp1]`, `opentp1::program` names it, and its
/// `calls` do not answer the name, as the interpreter's `call_opentp1`. `0` for none of OpenTP1
/// (or none the description answers), `1` to execute it, `2` for a program which is refused and
/// whose CALL by an item or a pointer stops at the call ([`cbl_opentp1_refused_call`]).
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_opentp1_call_kind(ctx: *mut Ctx, name: *const u8, len: u64) -> i32 {
    let ctx = &mut *ctx;
    if ctx.described.as_ref().and_then(|d| d.description.opentp1.as_ref()).is_none() {
        return 0;
    }
    let name = crate::programs::name_in(ctx, name, len);
    if opentp1::program(&name).is_none() {
        return 0;
    }
    if ctx.described.as_ref().is_some_and(|d| d.description.calls.iter().any(|c| c.program.trim().eq_ignore_ascii_case(name.trim()))) {
        return 0;
    }
    match opentp1::refused_program(&name) {
        Some(_) => 2,
        None => 1,
    }
}

/// A CALL of a program of OpenTP1 which is refused, after [`cbl_opentp1_call_kind`] gave `2`: it
/// ends the run at the CALL's position with the text of the page, before RETURNING and EIB are
/// checked, as the interpreter's `call_opentp1`.
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_opentp1_refused_call(ctx: *mut Ctx, name: *const u8, len: u64) -> ! {
    let ctx = &mut *ctx;
    let name = crate::programs::name_in(ctx, name, len);
    match opentp1::refused_program(&name) {
        Some(text) => ctx.fail(&text),
        None => ctx.fail(INTERNAL),
    }
}

/// A CALL of a program of OpenTP1 after [`cbl_opentp1_call_kind`] gave `1`, in program `caller`:
/// `count` arguments, each at `ptrs` with `lens` bytes which the called program can reach (as
/// `argument_range`), the item itself `sizes` bytes long, of the kind `kinds` and the name `names`
/// (in [`crate::Meta::texts`]); those which are OMITTED have their bit [`OMITTED`] in `omitted`
/// (the `i`th at bit `i`) and a null address. `args` and `arg_count` are what program `caller`
/// was called with, for the items of its LINKAGE SECTION. The program goes on after the call.
///
/// # Safety
///
/// The arrays have `count` places each, and `args` has `arg_count`, as the program gives them.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_opentp1_call(
    ctx: *mut Ctx,
    caller: u32,
    name: *const u8,
    len: u64,
    ptrs: *const *mut u8,
    lens: *const u64,
    sizes: *const u64,
    kinds: *const u32,
    names: *const u32,
    count: u64,
    omitted: u64,
    args: *const *mut u8,
    arg_count: u64,
) {
    let ctx = &mut *ctx;
    let name = crate::programs::name_in(ctx, name, len);
    let arguments: Vec<crate::args::Argument> = (0..count as usize)
        .map(|i| crate::args::Argument {
            ptr: *ptrs.add(i),
            len: *lens.add(i),
            size: *sizes.add(i),
            kind: *kinds.add(i),
            name: *names.add(i),
            omitted: (i < 64 && omitted >> i & OMITTED != 0) || (*ptrs.add(i)).is_null(),
        })
        .collect();
    let called_with: Vec<usize> = (0..arg_count as usize).map(|i| *args.add(i) as usize).collect();
    let Some(o) = ctx.described.as_ref().and_then(|d| d.description.opentp1.clone()) else { ctx.fail(INTERNAL) };
    let policy = ctx.policy().clone();
    let has_sql = !ctx.meta.sql.is_empty();
    let now = ctx.time_now().ok();
    let mut session = std::mem::take(&mut ctx.opentp1);
    let mut files = std::mem::take(&mut ctx.opentp1_files);
    let mut log = Vec::new();
    let result = opentp1::execute(
        &name,
        &mut Args::new(ctx, caller as usize, &arguments, &called_with),
        &mut session,
        &mut Around { opentp1: &o, has_sql, atomic_update: o.atomic_update, in_subprogram: false, policy: &policy, log: &mut log, files: &mut files, now },
    );
    ctx.opentp1 = session;
    ctx.opentp1_files = files;
    if let Err(e) = ctx.errors.write_all(&log) {
        ctx.fail(&cobaltite_runtime::end_of_run::io_text(&e));
    }
    match result {
        Err(text) => ctx.fail(&text),
        Ok(Next::Done) => {}
        Ok(Next::Service(_) | Next::Xatmi(..) | Next::MainLoop(_) | Next::McfMainLoop(_)) => ctx.fail(INTERNAL),
    }
}

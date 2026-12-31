//! DL/I of IMS, with `cobaltite_description::dli::exec`, which the interpreter uses too. As for
//! EXEC CICS, the code gives with each EXEC DLI a function which finds where an option of it
//! is, when the runtime uses it ([`CicsLocate`]). The masks of the PCBs are storage of the
//! runtime, which the first program gets as its parameters, unless it is one for CICS.

use std::io::Write;
use std::ops::Range;

use cobaltite_description::dli::exec::{self, Commands, Counts, Executes, Given, Session, Units};
use cobaltite_description::executing::Problem;
use cobaltite_runtime::dli::Command;
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::Decimal;
use serde::{Deserialize, Serialize};

use crate::cics::{CicsLocate, CicsPlace, Compiled, NameOf, NumberOf, ARGUMENT, NUMBER, PLACE};
use crate::{bytes, bytes_mut, Ctx};

pub use cobaltite_description::dli::exec::is_dli_call;

/// A command, whose places are indexes into [`DliMeta::places`], as for EXEC CICS.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DliMeta {
    pub command: Command<Compiled>,
    /// The program which has it.
    pub program: u32,
    pub places: Vec<CicsPlace>,
}

fn text_of_problem(p: Problem) -> String {
    match p {
        Problem::Text(t) => t,
        Problem::Fault(f) => cobaltite_runtime::end_of_run::fault_text(&f),
        Problem::Output(e) => cobaltite_runtime::end_of_run::io_text(&e),
    }
}

impl Ctx {
    /// Makes the PCBs and the databases, if the description has them, as the interpreter's
    /// `prepare_dli`.
    /// The texts of `ims` are read again in the encoding of the source (`Description::with_ims_in`).
    pub(crate) fn prepare_dli(&mut self) -> Result<(), String> {
        let encoding = self.meta.source_encoding.clone();
        if let Some(d) = self.described.as_mut() {
            d.description.with_ims_in(encoding.as_deref()).map_err(|e| e.to_string())?;
        }
        let Some(ims) = self.described.as_ref().and_then(|d| d.description.ims.clone()) else { return Ok(()) };
        self.masks = (0..ims.pcbs.len()).map(|p| exec::first_mask(&ims, p).into_boxed_slice()).collect();
        let masks = self.masks.iter().map(|m| m.as_ptr() as usize..m.as_ptr() as usize + m.len()).collect();
        let is_cics = self.meta.programs[0].cics.is_some();
        self.dli = Session::new(ims, is_cics, masks)?;
        Ok(())
    }

    /// The PCBs which the first program gets, in their order: where they are and their lengths.
    pub(crate) fn pcb_parameters(&self) -> Result<Vec<(*mut u8, u64)>, String> {
        let program = &self.meta.programs[0];
        let count = program.parameters.len();
        if count > self.masks.len() {
            return Err(format!("{} has {count} parameters, but the PSB in the description of the input has only {} PCBs", program.name, self.masks.len()));
        }
        if let Some(i) = program.by_value.iter().position(|&b| b) {
            return Err(format!("{} has {} BY VALUE, but IMS passes a PCB", program.name, program.parameters[i]));
        }
        Ok(self.masks[..count].iter().map(|m| (m.as_ptr() as *mut u8, m.len() as u64)).collect())
    }

    /// Whether a CALL of this name, which no program has, is one of DL/I which asks itself for the bytes which it uses.
    pub(crate) fn asks_for_dli(&self, name: &str) -> bool {
        self.described.as_ref().is_some_and(|d| exec::asks_itself(name, &d.description, &self.dli))
    }

    /// Where the masks of the PCBs are, which have addresses.
    pub(crate) fn mask_with(&self, at: usize) -> Option<Range<usize>> {
        self.dli.areas().find(|r| r.contains(&at))
    }

    /// The run ends as it should: what the program did is committed.
    pub(crate) fn dli_ends(&mut self) -> Result<(), String> {
        DliRun { ctx: self, command: None }.dli_ends().map_err(text_of_problem)
    }

    /// A sync point of CICS, which also ends the PSB.
    pub(crate) fn dli_sync_point(&mut self, rolls_back: bool) -> Result<(), Problem> {
        DliRun { ctx: self, command: None }.dli_sync_point(rolls_back)
    }
}

/// What executes DL/I: a command, with the function of the program which finds its places and
/// what that gets; or none, at the end of the run and at a sync point.
struct DliRun<'a> {
    ctx: *mut Ctx,
    command: Option<(&'a DliMeta, CicsLocate, *const u8)>,
}

impl DliRun<'_> {
    fn ctx(&self) -> &Ctx {
        // SAFETY: see `cbl_dli`.
        unsafe { &*self.ctx }
    }

    #[allow(clippy::mut_from_ref)]
    fn ctx_mut(&self) -> &mut Ctx {
        // SAFETY: see `cbl_dli`: a command is executed by one function at a time.
        unsafe { &mut *self.ctx }
    }

    fn command(&self) -> (&DliMeta, CicsLocate, *const u8) {
        self.command.expect("only a command uses its places")
    }

    /// What [`CicsLocate`] puts at its last two pointers for place `which`, which gets `length`
    /// at the last first.
    fn located(&self, which: u32, mode: u32, length: u64) -> (*mut u8, u64) {
        let (_, locate, env) = self.command();
        let (mut ptr, mut len) = (std::ptr::null_mut(), length);
        // SAFETY: the function of the program for this command, with what it gets.
        unsafe { locate(self.ctx, env, which, mode, &mut ptr, &mut len) };
        (ptr, len)
    }

    fn place(&self, which: u32) -> Range<usize> {
        let (ptr, len) = self.located(which, PLACE, 0);
        ptr as usize..ptr as usize + len as usize
    }
}

impl Executes for DliRun<'_> {
    type Parts = Compiled;

    fn dli(&self) -> &Session {
        &self.ctx().dli
    }

    fn dli_mut(&mut self) -> &mut Session {
        &mut self.ctx_mut().dli
    }

    fn characters(&self, name: &NameOf, _: usize) -> Result<Vec<u8>, Problem> {
        Ok(match name {
            NameOf::Bytes(b) => b.clone(),
            NameOf::Item(which) => self.bytes(self.place(*which)).to_vec(),
        })
    }

    fn number(&self, n: &NumberOf) -> Result<Decimal, Problem> {
        let (_, h) = self.located(n.value, NUMBER, 0);
        Ok(self.ctx().decimal(h as u32))
    }

    fn area(&self, a: &u32) -> Result<Range<usize>, Problem> {
        // All of its bytes are there, as the interpreter's `argument_range` finds them.
        let size = self.command().0.places[*a as usize].size;
        let (ptr, room) = self.located(*a, ARGUMENT, size);
        Ok(ptr as usize..ptr as usize + room as usize)
    }

    fn area_length(&self, a: &u32) -> Result<usize, Problem> {
        Ok(self.place(*a).len())
    }

    fn block(&self, t: &u32) -> Result<Range<usize>, Problem> {
        Ok(self.place(*t))
    }

    fn bytes(&self, r: Range<usize>) -> &[u8] {
        // SAFETY: what the program found, or a mask, which goes on for so many bytes.
        unsafe { bytes(r.start as *const u8, r.len() as u64) }
    }

    /// Exactly the bytes sent, which can go on past the item (FROM without SEGLENGTH).
    fn sent(&self, a: &u32, r: Range<usize>) -> Result<(), Problem> {
        let (meta, _, _) = self.command();
        let name = &meta.places[*a as usize].name;
        let ctx = self.ctx();
        ctx.undefined.check_read(r.start as *const u8, r.len(), name, &ctx.meta.programs[meta.program as usize].unspecified).map_err(Problem::Text)
    }

    fn argument_bytes(&self, range: Range<usize>, name: &str) -> Result<Vec<u8>, Problem> {
        let ctx = self.ctx();
        // SAFETY: a part of what the program gave, or of a mask. The marks are kept by address, so this serves both.
        unsafe { ctx.undefined.argument_bytes(range.start as *const u8, range.len(), name, ctx.policy()) }.map_err(Problem::Text)
    }

    fn known_argument_bytes(&self, range: Range<usize>) -> Vec<u8> {
        // SAFETY: as `argument_bytes`.
        unsafe { self.ctx().undefined.known_argument_bytes(range.start as *const u8, range.len()) }
    }

    fn bytes_mut(&mut self, r: Range<usize>) -> &mut [u8] {
        // What DL/I puts there is not undefined any more, and only that (`undefined::end_forgotten`).
        self.ctx_mut().undefined.defines(r.start as *const u8, r.len() as u64);
        // SAFETY: as `bytes`.
        unsafe { bytes_mut(r.start as *mut u8, r.len() as u64) }
    }

    fn out(&mut self) -> &mut dyn Write {
        &mut *self.ctx_mut().out
    }

    fn time_now(&self) -> Result<Now, Problem> {
        self.ctx().time_now().map_err(Problem::Text)
    }

    fn counts(&mut self) -> Option<&mut Counts> {
        self.ctx_mut().described.as_mut().map(|d| &mut d.dli)
    }

    fn address_of(&self, at: usize) -> Result<u64, Problem> {
        self.ctx_mut().address_at(at, "the PCB").map_err(Problem::Text)
    }

    fn cics_commits(&mut self) {
        // SAFETY: as for the command.
        unsafe { crate::cics::cics_commits(self.ctx) }
    }
}

/// EXEC DLI: command `index` of [`crate::Meta::dli`], with the function of the program which
/// finds where its places are, and what that gets. The program goes on after it, or the run ends.
///
/// # Safety
///
/// As for [`crate::cics::cbl_cics`].
#[no_mangle]
pub unsafe extern "C" fn cbl_dli(ctx: *mut Ctx, index: u32, locate: CicsLocate, env: *const u8) {
    let all = &(*ctx).meta;
    let meta = &all.dli[index as usize];
    let mut run = DliRun { ctx, command: Some((meta, locate, env)) };
    if let Err(p) = run.exec_dli(&meta.command) {
        (*ctx).fail(&text_of_problem(p));
    }
}

/// Whether a CALL of a program which is not there is one of DL/I, as the interpreter's
/// `call_dli` tells: 'CBLTDLI' or 'AIBTDLI', when the description of the input has IMS and does
/// not tell of a program of that name.
///
/// # Safety
///
/// `ctx` is the context of the run, and the name is at `name`, `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_is_dli(ctx: *mut Ctx, name: *const u8, len: u64) -> bool {
    let name = crate::programs::name_in(&mut *ctx, name, len);
    (*ctx).described.as_ref().is_some_and(|d| exec::is_executed(&name, &d.description))
}

/// CALL 'CBLTDLI' or 'AIBTDLI', after [`cbl_is_dli`]: where its arguments are, up to the end of
/// their records, and the texts of their names, `count` of each. If the first one is a binary
/// number, it is the count of the rest: `kind` is its kind, and its length that of the item; else
/// `kind` is `u32::MAX`. The program goes on after it, or the run ends.
///
/// # Safety
///
/// `ptrs`, `lens` and `names` have `count` places each, as the program gives them.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_dli_call(ctx: *mut Ctx, name: *const u8, len: u64, ptrs: *const *mut u8, lens: *const u64, names: *const u32, count: u64, kind: u32) {
    let name = crate::programs::name_in(&mut *ctx, name, len);
    let given = |i: usize| Given { range: *ptrs.add(i) as usize..*ptrs.add(i) as usize + *lens.add(i) as usize, name: (*ctx).text(*names.add(i)).to_string() };
    let mut arguments: Vec<Given> = (0..count as usize).map(given).collect();
    let kind = (kind != u32::MAX).then(|| (*ctx).kind(kind).clone());
    let count = kind.as_ref().map(|k| (arguments.remove(0), k));
    let mut run = DliRun { ctx, command: None };
    if let Err(p) = exec::Calls::call_dli(&mut run, &name, count, &arguments) {
        (*ctx).fail(&text_of_problem(p));
    }
}

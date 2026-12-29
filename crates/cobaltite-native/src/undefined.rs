//! Bytes of record areas which READ left undefined, and bytes of a record area which nothing has
//! filled since OPEN with HOSTFD (HRCDRHCDIR8S), by the rules of `cobaltite_ir::undefined`, as the
//! interpreter keeps them. The program calls these functions only if a file of it can have such
//! bytes; the functions which put something into storage call [`Undefined::defines`] in any case.
//!
//! And bytes whose value is not known after a statement of SQL, by the rules of `cobaltite_ir::unknown`, in a run
//! whose code follows them ([`crate::Meta::follows_not_known`]). The functions which put something into storage and
//! leave the marks above to the code call [`Undefined::knows`].

use std::ops::Range;

use cobaltite_rules::unspecified::Policy;
use cobaltite_runtime::undefined::{Marks, Taken};
use cobaltite_runtime::unknown::Unknown;

use crate::Ctx;

/// What a compiled program knows about undefined bytes.
#[derive(Default)]
pub(crate) struct Undefined {
    marks: Marks,
    /// What the last READ which gave a record read: where the record area is, its length, the
    /// length of the record, and the file.
    pub(crate) read: Option<(usize, usize, usize, u32)>,
    /// The name of the record of the WRITE or REWRITE which follows, whose bytes are checked, and the
    /// program which has it.
    writing: Option<(u32, u32)>,
    /// The marks of the bytes which the MOVE being executed takes, see [`cbl_carry_take`].
    taken: Taken,
    /// [MF] HOSTFD (HRCDRHCDIR8S): where the record area of each file is while it is open, by its
    /// index in [`crate::Meta::files`].
    opened: Vec<Option<Range<usize>>>,
    /// What is not known after a statement of SQL.
    unknown: Unknown,
    /// What is not known of the bytes which the MOVE being executed takes, see [`cbl_not_known_take`].
    moved: Vec<(Range<usize>, String)>,
}

impl Undefined {
    /// [MF] HOSTFD (HRCDRHCDIR8S): the file `file` was opened, and the record area of `file` has
    /// nothing filled since.
    pub(crate) fn opened(&mut self, file: u32, range: Range<usize>, name: &str) {
        if self.opened.len() <= file as usize {
            self.opened.resize(file as usize + 1, None);
        }
        self.marks.opened(range.clone(), name);
        self.opened[file as usize] = Some(range);
    }

    /// [MF] HOSTFD: the file `file` was closed: the record area is no longer there, and the marks
    /// of its bytes are gone. Another file of the same name has its own record area.
    pub(crate) fn closed_file(&mut self, file: u32) {
        if let Some(range) = self.opened.get_mut(file as usize).and_then(|slot| slot.take()) {
            self.marks.defines(range);
        }
    }

    /// What is put there is not undefined any more.
    pub(crate) fn defines(&mut self, ptr: *const u8, len: u64) {
        if !self.marks.is_empty() {
            self.marks.defines(ptr as usize..ptr as usize + len as usize);
        }
        self.knows(ptr, len);
    }

    /// What is put there is known.
    pub(crate) fn knows(&mut self, ptr: *const u8, len: u64) {
        self.unknown.knows(ptr as usize..ptr as usize + len as usize);
    }

    /// What is there is not known, for this reason.
    pub(crate) fn not_known(&mut self, range: Range<usize>, why: &str) {
        self.unknown.mark(range, why);
    }

    /// Bytes which the runtime reads as `name`: they must be known.
    pub(crate) fn check_known(&self, ptr: *const u8, len: usize, name: &str) -> Result<(), String> {
        self.unknown.check(ptr as usize..ptr as usize + len, name)
    }

    /// Bytes which EXEC SQL reads of storage, as an input host variable: they must be known and not undefined.
    pub(crate) fn check_read(&self, ptr: *const u8, len: usize, name: &str, policy: &Policy) -> Result<(), String> {
        self.check_known(ptr, len, name)?;
        if self.marks.is_empty() {
            return Ok(());
        }
        self.marks.check(ptr as usize..ptr as usize + len, name, policy)
    }

    /// The item of ACCEPT ... FROM ENVIRONMENT, whose variable is not there.
    pub(crate) fn mark_accepted(&mut self, ptr: *const u8, len: u64) {
        self.marks.mark_accepted(ptr as usize..ptr as usize + len as usize);
    }

    pub(crate) fn has_read(&mut self, record: *const u8, size: usize, length: usize, file: u32) {
        self.read = Some((record as usize, size, length, file));
    }
}

impl Ctx {
    fn check(&mut self, start: usize, len: usize, name: u32, program: u32) {
        let result: Result<(), String> = {
            let policy = &self.meta.programs[program as usize].unspecified;
            self.undefined.marks.check(start..start + len, self.text(name), policy)
        };
        if let Err(text) = result {
            self.fail(&text);
        }
    }

    /// For the record of WRITE and REWRITE, which writes `written` bytes of it.
    pub(crate) fn check_written(&mut self, from: *const u8, length: u64, written: Option<usize>) {
        if let (Some((name, program)), Some(w)) = (self.undefined.writing.take(), written) {
            self.check(from as usize, w.min(length as usize), name, program);
        }
    }
}

/// The bytes of the item `name` are used.
#[no_mangle]
pub unsafe extern "C" fn cbl_used(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32, program: u32) {
    let ctx = &mut *ctx;
    if !ctx.undefined.marks.is_empty() {
        ctx.check(ptr as usize, len as usize, name, program);
    }
}

/// What INITIALIZE puts its bytes into.
#[no_mangle]
pub unsafe extern "C" fn cbl_defines(ctx: *mut Ctx, ptr: *const u8, len: u64) {
    (*ctx).undefined.defines(ptr, len);
}

/// [MF] HOSTFD (HRCDRHCDIR8S): the marks of READ and ACCEPT ... FROM ENVIRONMENT in this range are
/// forgotten; those of nothing filled since OPEN stay.
#[no_mangle]
pub unsafe extern "C" fn cbl_forget_reads(ctx: *mut Ctx, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    if !ctx.undefined.marks.is_empty() {
        ctx.undefined.marks.forget_reads(ptr as usize..ptr as usize + len as usize);
    }
}

/// [MF] HOSTFD (HRCDRHCDIR8S): `place` is an item of the record area of `file`, which is there only
/// while the file is open, and the file is not open: UFI039.
#[no_mangle]
pub unsafe extern "C" fn cbl_hostfd(ctx: *mut Ctx, program: u32, file: u32, place: u32) {
    let ctx = &mut *ctx;
    if ctx.files[file as usize].opened.is_open() {
        return;
    }
    let refused = {
        let policy = &ctx.meta.programs[program as usize].unspecified;
        cobaltite_rules::unspecified::registry().decide("UFI039", policy).noted().err()
    };
    if let Some(r) = refused {
        let text = r.with(ctx.text(place));
        ctx.fail(&text);
    }
}

/// The WRITE or REWRITE which follows checks the part of the record `name` which it writes.
#[no_mangle]
pub unsafe extern "C" fn cbl_writing(ctx: *mut Ctx, program: u32, name: u32) {
    (*ctx).undefined.writing = Some((name, program));
}

/// After a READ of a file which can leave bytes undefined: marks those after a shorter record.
#[no_mangle]
pub unsafe extern "C" fn cbl_read_marks(ctx: *mut Ctx) {
    let ctx = &mut *ctx;
    if let Some((start, size, length, file)) = ctx.undefined.read.take() {
        if length < size {
            let (name, rest) = (ctx.meta.files[file as usize].name.clone(), start + length..start + size);
            match ctx.meta.files[file as usize].area_while_open {
                true => ctx.undefined.marks.mark_rest(rest, &name),
                false => ctx.undefined.marks.mark(rest, &name),
            }
        }
    }
}

/// After a READ of a file which can leave bytes undefined where they are not followed
/// (`cobaltite_ir::undefined::refused_short`): a shorter record ends the program with `text`.
#[no_mangle]
pub unsafe extern "C" fn cbl_read_refused(ctx: *mut Ctx, text: u32) {
    let ctx = &mut *ctx;
    if let Some((_, size, length, _)) = ctx.undefined.read.take() {
        if length < size {
            let text = ctx.text(text).to_string();
            ctx.fail(&text);
        }
    }
}

/// Before a MOVE which carries the bytes of its sending item, at `ptr` and `len` long, as they are
/// (`cobaltite_ir::undefined::carries`): takes their marks. Those of ACCEPT ... FROM ENVIRONMENT
/// end the program, as the sending item `name` is used then.
#[no_mangle]
pub unsafe extern "C" fn cbl_carry_take(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    if ctx.undefined.marks.is_empty() {
        ctx.undefined.taken = Taken::default();
        return;
    }
    let taken = ctx.undefined.marks.take(ptr as usize..ptr as usize + len as usize, ctx.text(name));
    match taken {
        Ok(t) => ctx.undefined.taken = t,
        Err(text) => ctx.fail(&text),
    }
}

/// After that MOVE put them into the receiving item at `ptr`, `len` long, `justified` or not: it
/// gets their marks.
#[no_mangle]
pub unsafe extern "C" fn cbl_carry_put(ctx: *mut Ctx, ptr: *const u8, len: u64, justified: bool) {
    let u = &mut (*ctx).undefined;
    if !u.taken.is_empty() {
        u.marks.carry(&u.taken, ptr as usize..ptr as usize + len as usize, justified);
    }
}

/// Whether something in storage is not known, so that the code has to look at what an operation uses.
#[no_mangle]
pub unsafe extern "C" fn cbl_some_not_known(ctx: *mut Ctx) -> bool {
    !(*ctx).undefined.unknown.is_empty()
}

/// The bytes of the item `name` are used, which must be known.
#[no_mangle]
pub unsafe extern "C" fn cbl_known(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    if let Err(text) = ctx.undefined.check_known(ptr, len as usize, ctx.text(name)) {
        ctx.fail(&text);
    }
}

/// What the code itself, or a program which is called, puts there is known.
#[no_mangle]
pub unsafe extern "C" fn cbl_knows(ctx: *mut Ctx, ptr: *const u8, len: u64) {
    (*ctx).undefined.knows(ptr, len);
}

/// Before a MOVE which moves on what is not known (`cobaltite_ir::unknown::moved`), of `len` bytes at `ptr`: what is not
/// known of them.
#[no_mangle]
pub unsafe extern "C" fn cbl_not_known_take(ctx: *mut Ctx, ptr: *const u8, len: u64) {
    let u = &mut (*ctx).undefined;
    u.moved = u.unknown.taken(&(ptr as usize..ptr as usize + len as usize));
}

/// After that MOVE put them into the item at `ptr`, `len` long: what was not known is not known there either.
/// With `whole` it is another form of SQLERRD(3) (`cobaltite_ir::unknown::moves_count`), of which nothing is known.
#[no_mangle]
pub unsafe extern "C" fn cbl_not_known_put(ctx: *mut Ctx, ptr: *const u8, len: u64, whole: bool) {
    let u = &mut (*ctx).undefined;
    let range = ptr as usize..ptr as usize + len as usize;
    match u.moved.first() {
        Some((_, why)) if whole => u.unknown.mark(range, why),
        Some(_) => u.unknown.put(&u.moved, range),
        None => {}
    }
}

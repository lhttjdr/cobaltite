//! Bytes of record areas which READ left undefined, by the rules of `cobaltite_ir::undefined`,
//! as the interpreter keeps them. The program calls these functions only if a file of it can
//! have such bytes; the functions which put something into storage call
//! [`Undefined::defines`] in any case.

use cobaltite_runtime::undefined::{Marks, Taken};

use crate::Ctx;

/// What a compiled program knows about undefined bytes.
#[derive(Default)]
pub(crate) struct Undefined {
    marks: Marks,
    /// What the last READ which gave a record read: where the record area is, its length, the
    /// length of the record, and the file.
    pub(crate) read: Option<(usize, usize, usize, u32)>,
    /// The name of the record of the WRITE or REWRITE which follows, whose bytes are checked.
    writing: Option<u32>,
    /// The marks of the bytes which the MOVE being executed takes, see [`cbl_carry_take`].
    taken: Taken,
}

impl Undefined {
    /// What is put there is not undefined any more.
    pub(crate) fn defines(&mut self, ptr: *const u8, len: u64) {
        if !self.marks.is_empty() {
            self.marks.defines(ptr as usize..ptr as usize + len as usize);
        }
    }

    /// Bytes which EXEC SQL reads of storage, as an input host variable: they must not be undefined.
    pub(crate) fn check_read(&self, ptr: *const u8, len: usize, name: &str) -> Result<(), String> {
        if self.marks.is_empty() {
            return Ok(());
        }
        self.marks.check(ptr as usize..ptr as usize + len, name)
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
    fn check(&mut self, start: usize, len: usize, name: u32) {
        if let Err(text) = self.undefined.marks.check(start..start + len, self.text(name)) {
            self.fail(&text);
        }
    }

    /// For the record of WRITE and REWRITE, which writes `written` bytes of it.
    pub(crate) fn check_written(&mut self, from: *const u8, length: u64, written: Option<usize>) {
        if let (Some(name), Some(w)) = (self.undefined.writing.take(), written) {
            self.check(from as usize, w.min(length as usize), name);
        }
    }
}

/// The bytes of the item `name` are used.
#[no_mangle]
pub unsafe extern "C" fn cbl_used(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    if !ctx.undefined.marks.is_empty() {
        ctx.check(ptr as usize, len as usize, name);
    }
}

/// What INITIALIZE puts its bytes into.
#[no_mangle]
pub unsafe extern "C" fn cbl_defines(ctx: *mut Ctx, ptr: *const u8, len: u64) {
    (*ctx).undefined.defines(ptr, len);
}

/// The WRITE or REWRITE which follows checks the part of the record `name` which it writes.
#[no_mangle]
pub unsafe extern "C" fn cbl_writing(ctx: *mut Ctx, name: u32) {
    (*ctx).undefined.writing = Some(name);
}

/// After a READ of a file which can leave bytes undefined: marks those after a shorter record.
#[no_mangle]
pub unsafe extern "C" fn cbl_read_marks(ctx: *mut Ctx) {
    let ctx = &mut *ctx;
    if let Some((start, size, length, file)) = ctx.undefined.read.take() {
        if length < size {
            let name = ctx.meta.files[file as usize].name.clone();
            ctx.undefined.marks.mark(start + length..start + size, &name);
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

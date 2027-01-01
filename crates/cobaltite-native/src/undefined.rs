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
use cobaltite_runtime::calls::TextFunction;
use cobaltite_rules::libraries::shown;
use cobaltite_runtime::performs::KeptMarks;
use cobaltite_runtime::undefined::{self, Marks, Register, Taken};
use cobaltite_runtime::unknown::{self, Unknown};

use crate::Ctx;

/// What a compiled program knows about undefined bytes.
#[derive(Default)]
pub(crate) struct Undefined {
    pub(crate) marks: Marks,
    /// What the last READ which gave a record read: where the record area is, its length, the
    /// length of the record, and the file.
    pub(crate) read: Option<(usize, usize, usize, u32)>,
    /// The name of the record of the WRITE or REWRITE which follows, whose bytes are checked, and the
    /// program which has it.
    writing: Option<(u32, u32)>,
    /// The marks of the bytes which the MOVE being executed takes, see [`cbl_carry_take`].
    taken: Taken,
    /// [MF] The READ which follows marks the RELATIVE KEY of its file at a locked record, see [`cbl_follow_number`].
    follows: bool,
    /// [MF] HOSTFD (HRCDRHCDIR8S): where the record area of each file is while it is open, by its
    /// index in [`crate::Meta::files`].
    opened: Vec<Option<Range<usize>>>,
    /// What is not known after a statement of SQL.
    unknown: Unknown,
    /// What is not known of the bytes which the MOVE being executed takes, see [`cbl_not_known_take`].
    moved: NotKnown,
    /// The same of the next item, where the bytes go to it one by one, see [`Undefined::moves_over`].
    over: Option<NotKnown>,
    /// What is not known of the argument of the function which is called next, and then of what it gave, by its index in
    /// `Ctx::results`, see [`cbl_not_known_argument`].
    argument: Option<Argument>,
    results: Vec<(u32, NotKnown)>,
    /// The item which UNSTRING or INSPECT looks at, if something of it is not known.
    looked_at: Option<LookedAt>,
}

/// Parts of an item or a text from its start, which are not known, each with why.
type NotKnown = Vec<(Range<usize>, String)>;

struct Argument {
    bytes: Vec<u8>,
    taken: NotKnown,
    name: u32,
}

/// The item of an UNSTRING or INSPECT of which something is not known.
struct LookedAt {
    range: Range<usize>,
    name: u32,
    /// Which of its characters are not known, and why the first is not.
    positions: Vec<bool>,
    why: String,
    /// INSPECT REPLACING: what the phrases find is the same whatever those are, so that what they put is known.
    all_found: bool,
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

    /// [MF] Whether [`cbl_follow_number`] was called for this READ.
    pub(crate) fn follows_number(&mut self) -> bool {
        std::mem::take(&mut self.follows)
    }

    /// [MF] The RELATIVE KEY of `file` after READ NEXT or PREVIOUS came to a locked record with another number: UFI037.
    pub(crate) fn locked(&mut self, ptr: *const u8, len: u64, file: &str) {
        self.marks.locked(ptr as usize..ptr as usize + len as usize, file);
    }

    /// The file whose READ left some of these bytes undefined.
    pub(crate) fn left_by_read(&self, at: usize, len: usize) -> Option<&str> {
        self.marks.left_by_read(&(at..at + len))
    }

    /// What is put there is not undefined any more, and known.
    pub(crate) fn defines(&mut self, ptr: *const u8, len: u64) {
        self.is_defined(ptr, len);
        self.knows(ptr, len);
    }

    /// What is there is not undefined any more; whether it is known stays as it was.
    pub(crate) fn is_defined(&mut self, ptr: *const u8, len: u64) {
        if !self.marks.is_empty() {
            self.marks.defines(ptr as usize..ptr as usize + len as usize);
        }
    }

    /// See [`Marks::put_back`].
    pub(crate) fn put_back(&mut self, ptr: *const u8, was: &[u8], now: &[u8]) {
        self.marks.put_back(ptr as usize, was, now);
    }

    /// Whether a byte has a mark of what is undefined, also one whose use is only told.
    pub(crate) fn has_marks(&self, ptr: *const u8, len: u64) -> bool {
        self.marks.has_any(&(ptr as usize..ptr as usize + len as usize))
    }

    /// See [`Marks::reorder`].
    pub(crate) fn reorder(&mut self, start: usize, stride: usize, from: &[usize]) {
        self.marks.reorder(start, stride, from);
    }

    /// Whether the bytes are known and none has a mark of any kind.
    pub(crate) fn has_nothing(&self, ptr: *const u8, len: usize) -> bool {
        let range = ptr as usize..ptr as usize + len;
        self.unknown.first(&range).is_none() && !self.marks.has_any(&range)
    }

    /// The marks of these ranges of a frame, which a PERFORM keeps with their bytes.
    pub(crate) fn of_frame(&self, ranges: impl Iterator<Item = Range<usize>>) -> Option<KeptMarks> {
        KeptMarks::of(&self.marks, &self.unknown, ranges)
    }

    /// They have their bytes again, and the marks of these.
    pub(crate) fn frame_is_back(&mut self, kept: Option<KeptMarks>, ranges: impl Iterator<Item = Range<usize>>) {
        KeptMarks::give_back(kept, &mut self.marks, &mut self.unknown, ranges);
    }

    /// What is put there is known. Alone this is right only where the marks of undefined bytes go at another place: who calls it says where.
    pub(crate) fn knows(&mut self, ptr: *const u8, len: u64) {
        self.unknown.knows(ptr as usize..ptr as usize + len as usize);
    }

    /// What is there is not known, for this reason.
    pub(crate) fn not_known(&mut self, range: Range<usize>, why: &str) {
        self.unknown.mark(range, why);
    }

    /// What was put there has these parts which are not known, and the rest is known.
    pub(crate) fn puts(&mut self, ptr: *const u8, len: u64, taken: &[(Range<usize>, String)]) {
        self.unknown.put(taken, ptr as usize..ptr as usize + len as usize);
    }

    /// What is not known of an item which moves its characters on.
    pub(crate) fn taken(&self, ptr: *const u8, len: u64) -> Vec<(Range<usize>, String)> {
        match self.unknown.is_empty() {
            true => Vec::new(),
            false => self.unknown.taken(&(ptr as usize..ptr as usize + len as usize)),
        }
    }

    /// The `size` bytes at `at` are moved one by one to a place `distance` bytes behind their start.
    pub(crate) fn moves_over(&mut self, at: usize, size: usize, distance: usize) {
        if !self.unknown.is_empty() {
            self.over = Some(cobaltite_runtime::unknown::moved_over(&self.unknown.taken(&(at..at + size)), distance, size));
        }
    }

    /// What is not known of what a function gave.
    pub(crate) fn of_result(&self, id: u32) -> Vec<(Range<usize>, String)> {
        self.results.iter().find(|(i, _)| *i == id).map(|(_, taken)| taken.clone()).unwrap_or_default()
    }

    /// A function was not done, so what [`cbl_not_known_argument`] took is of no other one.
    pub(crate) fn gives_nothing(&mut self) {
        self.argument = None;
    }

    /// Before the operations which follow: the results of functions are gone.
    pub(crate) fn forgets_results(&mut self) {
        self.results.clear();
    }

    /// UNSTRING or INSPECT starts to look at the item `name`.
    pub(crate) fn looks_at(&mut self, ptr: *const u8, len: u64, name: u32) {
        self.looked_at = None;
        if self.unknown.is_empty() {
            return;
        }
        let range = ptr as usize..ptr as usize + len as usize;
        let within = self.unknown.within(&range);
        if let Some((_, why)) = within.first() {
            let positions = unknown::positions(&within, range.len());
            self.looked_at = Some(LookedAt { positions, why: why.to_string(), range: range.clone(), name, all_found: false });
        }
    }

    /// Bytes which the runtime reads as `name`: they must be known.
    pub(crate) fn check_known(&self, ptr: *const u8, len: usize, name: &str) -> Result<(), String> {
        self.unknown.check(ptr as usize..ptr as usize + len, name)
    }

    /// Bytes which EXEC SQL reads of storage, as an input host variable, or JSON and XML as an item: they must be known and not undefined.
    pub(crate) fn check_read(&self, ptr: *const u8, len: usize, name: &str, policy: &Policy) -> Result<(), String> {
        self.check_known(ptr, len, name)?;
        if self.marks.is_empty() {
            return Ok(());
        }
        self.marks.check(ptr as usize..ptr as usize + len, name, policy)
    }

    /// The bytes of an argument which a routine reads, those at `ptr` of the item `name`: the only way in which one reads them
    /// (design/mf-library-memory.md, "The bytes which a routine uses").
    ///
    /// # Safety
    ///
    /// The storage has them.
    pub(crate) unsafe fn argument_bytes(&self, ptr: *const u8, count: usize, name: &str, policy: &Policy) -> Result<Vec<u8>, String> {
        if count == 0 {
            return Ok(Vec::new());
        }
        self.check_read(ptr, count, name, policy)?;
        Ok(crate::bytes(ptr, count as u64).to_vec())
    }

    /// Those up to the first which is not known or undefined, to look for the end of a text.
    ///
    /// # Safety
    ///
    /// The storage has them.
    pub(crate) unsafe fn known_argument_bytes(&self, ptr: *const u8, most: usize) -> Vec<u8> {
        let range = ptr as usize..ptr as usize + most;
        let first = [self.unknown.first(&range), self.marks.first(&range)].into_iter().flatten().min();
        crate::bytes(ptr, first.unwrap_or(most) as u64).to_vec()
    }

    /// The item of ACCEPT ... FROM ENVIRONMENT, whose variable is not there.
    pub(crate) fn mark_accepted(&mut self, ptr: *const u8, len: u64) {
        self.marks.mark_accepted(ptr as usize..ptr as usize + len as usize);
    }

    /// [MF] See [`Marks::code_of_function`].
    pub(crate) fn code_of_function(&mut self, function: &Register, caller: &Register) -> Result<(), String> {
        self.marks.code_of_function(function, caller)
    }

    /// JSON-STATUS, where no page tells what it has.
    pub(crate) fn mark_untold(&mut self, ptr: *const u8, len: u64, text: &str) {
        self.marks.mark_untold(ptr as usize..ptr as usize + len as usize, text);
    }

    /// [MF] What a routine of the library left there is a point of the registry, as `Marks::mark_point`.
    pub(crate) fn mark_point(&mut self, ptr: *const u8, len: u64, code: &'static str, place: &str, is_failure: bool) {
        self.marks.mark_point(ptr as usize..ptr as usize + len as usize, code, place, is_failure);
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

    /// The marks of other causes only: the place is filled by the statement, so `unset` is no use ([`undefined::unset_filled`]).
    fn check_marks(&mut self, start: usize, len: usize, name: u32, program: u32) {
        let result: Result<(), String> = {
            let policy = &self.meta.programs[program as usize].unspecified;
            self.undefined.marks.check_without_unset(start..start + len, self.text(name), policy)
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

/// The program `called` gets the argument `argument` at `ptr` as its parameter `parameter` and reaches `reach` bytes from there, or with -1
/// all of the `len` to the end of its record (`cobaltite_ir::undefined::reach_behind`): READ must not have left them undefined.
///
/// # Safety
///
/// Only the addresses count.
#[no_mangle]
pub unsafe extern "C" fn cbl_used_behind(ctx: *mut Ctx, ptr: *const u8, len: u64, reach: i64, argument: u32, called: u32, parameter: u32) {
    let ctx = &mut *ctx;
    let count = u64::try_from(reach).map_or(len, |r| r.min(len)) as usize;
    let file = ctx.undefined.left_by_read(ptr as usize, count);
    let text = file.map(|file| undefined::text_behind(ctx.text(argument), ctx.text(called), ctx.text(parameter), file));
    if let Some(text) = text {
        ctx.fail(&text);
    }
}

/// Whether something else than a program answers a CALL in `program` of the name at `name`, which no program has, and no routine which asks for
/// its bytes itself: asked before it is found where the arguments are, as the interpreter does.
///
/// # Safety
///
/// `name` has `name_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_answered(ctx: *mut Ctx, program: u32, name: *const u8, name_len: u64) -> bool {
    let ctx = &mut *ctx;
    let is_oracle = ctx.meta.programs[program as usize].is_oracle;
    let called = crate::programs::name_in(ctx, name, name_len);
    ctx.answers(program, &called) && !crate::library::cbl_calls_routine(ctx, program, name, name_len, true, is_oracle, false)
}

/// What answers that CALL can reach all of the `len` bytes from the argument `argument` at `ptr` to the end of its record
/// (`cobaltite_ir::undefined::reach_of_answer`): READ must not have left them undefined.
///
/// # Safety
///
/// `name` has `name_len` bytes; of `ptr` only the address counts.
#[no_mangle]
pub unsafe extern "C" fn cbl_used_by_answer(ctx: *mut Ctx, name: *const u8, name_len: u64, ptr: *const u8, len: u64, argument: u32) {
    let ctx = &mut *ctx;
    let Some(file) = ctx.undefined.left_by_read(ptr as usize, len as usize).map(str::to_string) else { return };
    let called = crate::programs::name_in(ctx, name, name_len);
    let text = undefined::text_answered(ctx.text(argument), &shown(&called), &file);
    ctx.fail(&text);
}

/// [MF] The item `name` is compared with 0 for being equal: that is known of a status which is not 0 (`Marks::check_as`).
///
/// # Safety
///
/// As for [`cbl_used`].
#[no_mangle]
pub unsafe extern "C" fn cbl_used_with_zero(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32, program: u32) {
    let ctx = &mut *ctx;
    if ctx.undefined.marks.is_empty() {
        return;
    }
    let policy = &ctx.meta.programs[program as usize].unspecified;
    let checked = ctx.undefined.marks.check_as(ptr as usize..ptr as usize + len as usize, ctx.text(name), policy, true);
    if let Err(text) = checked {
        ctx.fail(&text);
    }
}

/// [MF] The number at `from` went to `to`: a RETURN-CODE and what a routine did not tell of it (`Marks::pass`).
///
/// # Safety
///
/// Only the addresses count.
#[no_mangle]
pub unsafe extern "C" fn cbl_passes(ctx: *mut Ctx, from: *const u8, from_len: u64, to: *const u8, to_len: u64) {
    let range = |ptr: *const u8, len: u64| ptr as usize..ptr as usize + len as usize;
    (*ctx).undefined.marks.pass(range(from, from_len), range(to, to_len));
}

/// What INITIALIZE puts its bytes into.
#[no_mangle]
pub unsafe extern "C" fn cbl_defines(ctx: *mut Ctx, ptr: *const u8, len: u64) {
    (*ctx).undefined.defines(ptr, len);
}

/// [MF] As [`cbl_used`], for a place which the statement fills: its marks of other causes are asked, those of LOCAL-STORAGE
/// without a VALUE are not a use ([`undefined::unset_filled`]).
#[no_mangle]
pub unsafe extern "C" fn cbl_used_marks(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32, program: u32) {
    let ctx = &mut *ctx;
    ctx.check_marks(ptr as usize, len as usize, name, program);
}

/// [MF] The bytes of the item `name` are used, in a program with no marks but those of LOCAL-STORAGE. Gives whether one of the `whole_len` bytes at
/// `whole`, where the item can be, still has no value.
#[no_mangle]
pub unsafe extern "C" fn cbl_used_unset(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32, program: u32, whole: *const u8, whole_len: u64) -> u8 {
    let whole_of = whole as usize..whole as usize + whole_len as usize;
    if !(*ctx).undefined.marks.is_unset(&whole_of) {
        return 0;
    }
    cbl_used(ctx, ptr, len, name, program);
    (*ctx).undefined.marks.is_unset(&(whole as usize..whole as usize + whole_len as usize)) as u8
}

/// [MF] The code stores into an item, and the same.
#[no_mangle]
pub unsafe extern "C" fn cbl_sets(ctx: *mut Ctx, ptr: *const u8, len: u64, whole: *const u8, whole_len: u64) -> u8 {
    (*ctx).undefined.defines(ptr, len);
    (*ctx).undefined.marks.is_unset(&(whole as usize..whole as usize + whole_len as usize)) as u8
}

/// [MF] See [`Marks::passed_on`].
#[no_mangle]
pub unsafe extern "C" fn cbl_passed_on(ctx: *mut Ctx, ptr: *const u8, len: u64) {
    (*ctx).undefined.marks.passed_on(ptr as usize..ptr as usize + len as usize);
}

/// Before INITIALIZE fills the item `name` at `ptr`, `len` long: what it leaves out can be used from then on ([`Marks::pass_over`]).
#[no_mangle]
pub unsafe extern "C" fn cbl_passed_over(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    ctx.undefined.marks.pass_over(ptr as usize..ptr as usize + len as usize, &ctx.meta.texts[name as usize]);
}

/// [MF] The item for the result of a function of the user, which is activated next: it has no value until the function gives it one
/// (UCA081). `text` tells so.
#[no_mangle]
pub unsafe extern "C" fn cbl_no_value(ctx: *mut Ctx, ptr: *const u8, len: u64, text: u32) {
    let ctx = &mut *ctx;
    let text = ctx.text(text).to_string();
    ctx.undefined.mark_point(ptr, len, "UCA081", &text, false);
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

/// [MF] The uses of the RELATIVE KEY of the file which the READ NEXT or PREVIOUS after this reads are followed
/// (`cobaltite_ir::undefined::follows_number`): at a locked record it is marked, and the READ is not refused.
#[no_mangle]
pub unsafe extern "C" fn cbl_follow_number(ctx: *mut Ctx) {
    (*ctx).undefined.follows = true;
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

/// Before the copy which FASTINIT of INITIALIZE makes from the FILLER items of the first element of a
/// table to another element (`cobaltite_ir::undefined::first_element_copy`), of `len` bytes at `ptr`:
/// takes their marks, also those of ACCEPT ... FROM ENVIRONMENT, which are not a use of the bytes: the
/// copy puts them on the receiving item as they are (HRLHLHPDF90B).
#[no_mangle]
pub unsafe extern "C" fn cbl_first_element_take(ctx: *mut Ctx, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    ctx.undefined.taken = if ctx.undefined.marks.is_empty() {
        Taken::default()
    } else {
        ctx.undefined.marks.kept(&(ptr as usize..ptr as usize + len as usize))
    };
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

/// Whether something in storage is undefined, so that the code has to look at what a statement uses.
#[no_mangle]
pub unsafe extern "C" fn cbl_some_undefined(ctx: *mut Ctx) -> bool {
    !(*ctx).undefined.marks.is_empty()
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

/// The same before a MOVE of what a function gave, which moves the characters of its argument on.
#[no_mangle]
pub unsafe extern "C" fn cbl_not_known_take_result(ctx: *mut Ctx, id: u32) {
    let u = &mut (*ctx).undefined;
    u.moved = u.of_result(id);
}

/// Before the call of a function which moves the characters of its argument on (`cobaltite_ir::unknown::moved_by_function`):
/// that is the item `name` at `ptr`, `len` long.
#[no_mangle]
pub unsafe extern "C" fn cbl_not_known_argument(ctx: *mut Ctx, ptr: *const u8, len: u64, name: u32) {
    let u = &mut (*ctx).undefined;
    let taken = u.taken(ptr, len);
    u.argument = (!taken.is_empty()).then(|| Argument { bytes: crate::bytes(ptr, len).to_vec(), taken, name });
}

impl Ctx {
    /// After a function gave `id`: what is not known of it, if [`cbl_not_known_argument`] was called before.
    pub(crate) fn gave(&mut self, function: TextFunction, id: u32) {
        let Some(Argument { bytes, taken, name }) = self.undefined.argument.take() else { return };
        match unknown::of_function(function, &bytes, taken, self.text(name)) {
            Ok(taken) => self.undefined.results.push((id, taken)),
            Err(text) => self.fail(&text),
        }
    }

    /// Ends the program where what it does with the item of [`Undefined::looks_at`] depends on what is not known of it, as
    /// `is_known` tells for these characters.
    pub(crate) fn has_to_know(&mut self, is_known: impl FnOnce(&Ctx, &[bool]) -> bool) {
        let Some(l) = &self.undefined.looked_at else { return };
        if !is_known(self, &l.positions) {
            let text = unknown::text(self.text(l.name), &l.why);
            self.fail(&text);
        }
    }

    /// INSPECT REPLACING: what the phrases find has to be the same whatever the characters are which are not known; then what
    /// they put is known. If each character is replaced by what it is, those which are not known stay so, and only where the
    /// phrases look has to be known.
    pub(crate) fn has_to_find(&mut self, by_phrase: bool) {
        let found = match (&self.undefined.looked_at, &self.inspecting) {
            (Some(l), Some(i)) => i.finds_the_same(&l.positions, by_phrase),
            _ => return,
        };
        if !found {
            self.has_to_know(|ctx, positions| {
                let i = ctx.inspecting.as_ref().expect("INSPECT started");
                i.replaces_by_position() && i.regions_are_known(positions)
            });
        }
        if let Some(l) = &mut self.undefined.looked_at {
            l.all_found = found;
        }
    }

    /// After INSPECT REPLACING put these characters.
    pub(crate) fn replaced(&mut self, replaced: &[Range<usize>]) {
        if let Some(l) = self.undefined.looked_at.take().filter(|l| l.all_found) {
            for r in replaced {
                self.undefined.unknown.knows(l.range.start + r.start..l.range.start + r.end);
            }
        }
    }

    /// After UNSTRING put `piece` of its item into the field at `ptr`, `len` long, which is characters if `is_text`: what is
    /// not known moves on, but not into a number.
    pub(crate) fn unstrung(&mut self, piece: Option<Range<usize>>, ptr: *const u8, len: u64, is_text: bool) {
        let taken = match (&self.undefined.looked_at, piece) {
            (Some(l), Some(p)) => self.undefined.unknown.taken(&(l.range.start + p.start..l.range.start + p.end)),
            _ => Vec::new(),
        };
        if let (Some((_, why)), Some(l), false) = (taken.first(), &self.undefined.looked_at, is_text) {
            let text = unknown::text(self.text(l.name), why);
            self.fail(&text);
        }
        self.undefined.puts(ptr, len, &taken);
    }
}

/// After that MOVE put them into the item at `ptr`, `len` long: what was not known is not known there either.
/// With `whole` it is another form of a number of the SQLCA (`cobaltite_ir::unknown::moves_number`), of which nothing is known.
#[no_mangle]
pub unsafe extern "C" fn cbl_not_known_put(ctx: *mut Ctx, ptr: *const u8, len: u64, whole: bool) {
    let u = &mut (*ctx).undefined;
    let range = ptr as usize..ptr as usize + len as usize;
    if let Some(over) = u.over.take() {
        return u.unknown.put(&over, range);
    }
    match u.moved.first() {
        Some((_, why)) if whole => u.unknown.mark(range, why),
        Some(_) => u.unknown.put(&u.moved, range),
        None => {}
    }
}

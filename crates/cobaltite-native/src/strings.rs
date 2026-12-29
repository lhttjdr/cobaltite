//! STRING, UNSTRING and INSPECT, step by step with `cobaltite_runtime::strings`, as the
//! interpreter does them. The program finds each item right before the step which needs it.

use cobaltite_runtime::statements::{self, Wrong};
use cobaltite_runtime::strings::{self, Inspecting, Stringing, Unstringing};
use cobaltite_runtime::text::Search;

use crate::{bytes, bytes_mut, Ctx, Outcome};

/// No delimiter, no POINTER and the like.
pub const NONE: u32 = u32::MAX;

impl Ctx {
    fn wrong(&mut self, w: Wrong) -> ! {
        match w {
            Wrong::Text(t) => self.fail(&t),
            Wrong::Fault(f) => self.fault(f),
        }
    }

    fn checked<T>(&mut self, r: Result<T, Wrong>) -> T {
        r.unwrap_or_else(|w| self.wrong(w))
    }

    /// The value of an item which counts, if there is one.
    unsafe fn integer_in(&mut self, kind: u32, ptr: *const u8, len: u64, name: u32) -> Option<i128> {
        if kind == NONE {
            return None;
        }
        let r = statements::integer_of(self.kind(kind), bytes(ptr, len), self.text(name));
        Some(self.checked(r.map_err(Wrong::Text)))
    }

    unsafe fn put_integer_in(&mut self, kind: u32, ptr: *mut u8, len: u64, name: u32, value: i128) {
        let r = statements::put_integer(self.kind(kind), bytes_mut(ptr, len), value, self.text(name));
        self.checked(r.map_err(Wrong::Text));
    }

    unsafe fn characters_of(&mut self, tag: u32, id: u32, ptr: *const u8, len: u64, national: bool) -> Vec<u16> {
        let r = strings::characters(self.source(tag, id, bytes(ptr, len)), national, 1);
        self.checked(r)
    }

    unsafe fn inspected_of(&mut self, tag: u32, id: u32, ptr: *const u8, len: u64, length: usize) -> Vec<u16> {
        let national = self.inspecting().is_national();
        let r = strings::inspected(self.source(tag, id, bytes(ptr, len)), national, length);
        self.checked(r)
    }

    fn inspecting(&mut self) -> &mut Inspecting {
        self.inspecting.as_mut().expect("INSPECT started")
    }
}

// -- STRING -------------------------------------------------------------------

/// Starts STRING into a target of `len` bytes, with POINTER if `pkind` is not [`NONE`]. Gives
/// whether it goes on.
#[no_mangle]
pub unsafe extern "C" fn cbl_string_start(ctx: *mut Ctx, national: bool, len: u64, pkind: u32, pptr: *const u8, plen: u64, pname: u32) -> bool {
    let ctx = &mut *ctx;
    ctx.outcome = Outcome::Failed;
    let pointer = ctx.integer_in(pkind, pptr, plen, pname);
    ctx.stringing = Stringing::start(national, len as usize, pointer);
    if ctx.stringing.is_some() {
        ctx.outcome = Outcome::Succeeded;
    }
    ctx.stringing.is_some()
}

/// Adds an item, up to a delimiter if `dtag` is not [`NONE`]. Gives whether it goes on.
#[no_mangle]
pub unsafe extern "C" fn cbl_string_item(
    ctx: *mut Ctx,
    tag: u32,
    id: u32,
    ptr: *const u8,
    len: u64,
    dtag: u32,
    did: u32,
    dptr: *const u8,
    dlen: u64,
    target: *mut u8,
    tlen: u64,
) -> bool {
    let ctx = &mut *ctx;
    let national = ctx.stringing.as_ref().expect("STRING started").national();
    let item = ctx.characters_of(tag, id, ptr, len, national);
    let delimiter = (dtag != NONE).then(|| ctx.characters_of(dtag, did, dptr, dlen, national));
    let s = ctx.stringing.as_mut().expect("STRING started");
    let fits = s.item(bytes_mut(target, tlen), &item, delimiter.as_deref());
    if !fits {
        ctx.outcome = Outcome::Failed;
    }
    fits
}

/// Puts the position into POINTER.
#[no_mangle]
pub unsafe extern "C" fn cbl_string_pointer(ctx: *mut Ctx, kind: u32, ptr: *mut u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    let value = ctx.stringing.as_ref().expect("STRING started").pointer();
    ctx.put_integer_in(kind, ptr, len, name, value);
}

// -- UNSTRING -----------------------------------------------------------------

/// Starts UNSTRING of the operand `id`, with POINTER if `pkind` is not [`NONE`]. Gives whether it
/// goes on.
#[no_mangle]
pub unsafe extern "C" fn cbl_unstring_start(ctx: *mut Ctx, national: bool, tag: u32, id: u32, ptr: *const u8, len: u64, pkind: u32, pptr: *const u8, plen: u64, pname: u32) -> bool {
    let ctx = &mut *ctx;
    ctx.outcome = Outcome::Failed;
    let text = strings::write(&ctx.characters_of(tag, id, ptr, len, national), national);
    let pointer = ctx.integer_in(pkind, pptr, plen, pname);
    ctx.unstringing = Unstringing::start(national, &text, pointer);
    ctx.unstringing.is_some()
}

fn unstringing(ctx: &mut Ctx) -> &mut Unstringing {
    ctx.unstringing.as_mut().expect("UNSTRING started")
}

#[no_mangle]
pub unsafe extern "C" fn cbl_unstring_delimiter(ctx: *mut Ctx, tag: u32, id: u32, ptr: *const u8, len: u64, all: bool) {
    let ctx = &mut *ctx;
    let national = unstringing(ctx).national();
    let text = ctx.characters_of(tag, id, ptr, len, national);
    unstringing(ctx).delimiter(text, all);
}

/// Whether there is something left for the next field.
#[no_mangle]
pub unsafe extern "C" fn cbl_unstring_more(ctx: *mut Ctx) -> bool {
    unstringing(&mut *ctx).has_more()
}

/// Puts the next piece into a field: 0 the field itself, 1 its DELIMITER IN, 2 its COUNT IN.
#[no_mangle]
pub unsafe extern "C" fn cbl_unstring_field(ctx: *mut Ctx, what: u32, kind: u32, ptr: *mut u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    let u = ctx.unstringing.as_mut().expect("UNSTRING started");
    let (kind, name, to) = (&ctx.meta.kinds[kind as usize], &ctx.meta.texts[name as usize], bytes_mut(ptr, len));
    let r = match what {
        0 => u.take(kind, to, name),
        1 => u.delimiter_in(kind, to, name),
        _ => u.count_in(kind, to, name),
    };
    ctx.checked(r);
    ctx.undefined.defines(ptr, len);
}

/// After the fields: whether all was taken.
#[no_mangle]
pub unsafe extern "C" fn cbl_unstring_end(ctx: *mut Ctx) {
    let ctx = &mut *ctx;
    if unstringing(ctx).is_done() {
        ctx.outcome = Outcome::Succeeded;
    }
}

/// Puts the position into POINTER (0), or adds the fields which got something to TALLYING (1).
#[no_mangle]
pub unsafe extern "C" fn cbl_unstring_count(ctx: *mut Ctx, what: u32, kind: u32, ptr: *mut u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    let value = match what {
        0 => unstringing(ctx).pointer(),
        _ => {
            let count = unstringing(ctx).count();
            ctx.integer_in(kind, ptr, len, name).expect("is an item") + count
        }
    };
    ctx.put_integer_in(kind, ptr, len, name, value);
}

// -- INSPECT ------------------------------------------------------------------

/// Starts INSPECT of an item.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_start(ctx: *mut Ctx, kind: u32, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    let kind = &ctx.meta.kinds[kind as usize];
    let r = Inspecting::start(kind, bytes(ptr, len), kind.is_wide());
    ctx.inspecting = Some(ctx.checked(r));
}

/// An operand of the next phrase: 0 its pattern, 1 BEFORE, 2 AFTER, 3 what CONVERTING
/// converts; 4 what REPLACING puts for the last phrase, 5 what CONVERTING converts to.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_operand(ctx: *mut Ctx, what: u32, tag: u32, id: u32, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    let length = match what {
        4 => ctx.inspecting().replaced_length(),
        5 => ctx.inspecting().from_length(),
        _ => 1,
    };
    let text = ctx.inspected_of(tag, id, ptr, len, length);
    let i = ctx.inspecting();
    let r = match what {
        0 => Ok(i.pattern = Some(text)),
        1 => Ok(i.before = Some(text)),
        2 => Ok(i.after = Some(text)),
        3 => Ok(i.convert_from(text)),
        4 => i.replacement(text),
        _ => i.convert_to(text),
    };
    ctx.checked(r);
}

/// A phrase of TALLYING or REPLACING, with the operands given for it: 0 CHARACTERS, 1 ALL,
/// 2 LEADING, 3 FIRST.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_phrase(ctx: *mut Ctx, search: u32) {
    let search = [Search::Characters, Search::All, Search::Leading, Search::First][search as usize];
    (*ctx).inspecting().phrase(search);
}

/// Finds what the phrases are for.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_search(ctx: *mut Ctx, program: u32) {
    let ctx = &mut *ctx;
    let by_phrase = ctx.rules(program).inspects_by_phrase;
    ctx.inspecting().search(by_phrase);
}

/// Adds to the counter of TALLYING phrase `i` what it found.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_tallied(ctx: *mut Ctx, i: u32, kind: u32, ptr: *mut u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    let value = ctx.integer_in(kind, ptr, len, name).expect("is an item") + ctx.inspecting().tallied(i as usize);
    ctx.put_integer_in(kind, ptr, len, name, value);
}

/// Replaces (0) or converts (1), and puts the characters back into the item.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_put(ctx: *mut Ctx, converts: bool, kind: u32, ptr: *mut u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    match converts {
        true => ctx.inspecting().convert(),
        false => ctx.inspecting().replace(),
    }
    let i = ctx.inspecting.as_ref().expect("INSPECT started");
    let r = i.put(&ctx.meta.kinds[kind as usize], bytes_mut(ptr, len), &ctx.meta.texts[name as usize]);
    ctx.checked(r);
}

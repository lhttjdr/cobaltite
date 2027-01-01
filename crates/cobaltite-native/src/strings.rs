//! STRING, UNSTRING and INSPECT, step by step with `cobaltite_runtime::strings`, as the
//! interpreter does them. The program finds each item right before the step which needs it.

use std::cell::Cell;

use cobaltite_runtime::statements::{self, Wrong};
use cobaltite_runtime::strings::{self, Inspecting, Stringing, Unstringing};
use cobaltite_runtime::text::Search;
use cobaltite_runtime::unknown::{self, Symbol};
use cobaltite_runtime::Kind;

use crate::{bytes, bytes_mut, Ctx, Outcome, ITEM, RESULT};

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
        // The statement read this number, which can have bytes that INITIALIZE passed over: their use is only told.
        self.undefined.defines(ptr, len);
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

/// Adds the item `name`, up to a delimiter if `dtag` is not [`NONE`]. Gives whether it goes on. `one_by_one`: it is a part of the
/// target, see [`Stringing::one_by_one`].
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
    name: u32,
    one_by_one: bool,
) -> bool {
    let ctx = &mut *ctx;
    let national = ctx.stringing.as_ref().expect("STRING started").national();
    let item = ctx.characters_of(tag, id, ptr, len, national);
    let delimiter = (dtag != NONE).then(|| ctx.characters_of(dtag, did, dptr, dlen, national));
    // What is not known of the characters it moves (`cobaltite_ir::unknown::moved_on`).
    let mut taken = match tag {
        ITEM => ctx.undefined.taken(ptr, len),
        RESULT => ctx.undefined.of_result(id),
        _ => Vec::new(),
    };
    // Where the delimiter is has to be known, whatever the characters which are not.
    if let (Some(d), Some((_, why))) = (&delimiter, taken.first()) {
        let seen = Cell::new(false);
        let parts: Vec<_> = taken.iter().map(|(r, why)| (r.clone(), why.as_str())).collect();
        let text = Symbol::text(&item, &unknown::positions(&parts, item.len()), &seen);
        cobaltite_runtime::text::before(&text, &Symbol::known(d, &seen));
        if seen.get() {
            let of = if tag == ITEM { ctx.text(name) } else { "the result of the function" };
            let text = unknown::text(of, why);
            ctx.fail(&text);
        }
    }
    let s = ctx.stringing.as_mut().expect("STRING started");
    let (at, width) = (s.at, if national { 2 } else { 1 });
    let fits = if one_by_one {
        let behind = s.behind(ptr as usize, target as usize);
        let (part, is_settled) = s.one_by_one(&item, delimiter.as_deref(), ptr as usize, target as usize..target as usize + tlen as usize);
        if !is_settled {
            if let Err(text) = cobaltite_runtime::shared::unsettled_delimiter(ctx.text(name), ctx.policy()) {
                ctx.fail(&text);
            }
        }
        if let Some(distance) = behind {
            taken = unknown::moved_over(&taken, distance * width, len as usize);
        }
        ctx.stringing.as_mut().expect("STRING started").item(bytes_mut(target, tlen), &part, None)
    } else {
        s.item(bytes_mut(target, tlen), &item, delimiter.as_deref())
    };
    let end = ctx.stringing.as_ref().expect("STRING started").at;
    let (from, size) = (target.add(at * width), ((end - at) * width) as u64);
    ctx.undefined.defines(from, size);
    ctx.undefined.puts(from, size, &taken);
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
/// goes on. `name` is that of the item.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_unstring_start(ctx: *mut Ctx, national: bool, tag: u32, id: u32, ptr: *const u8, len: u64, pkind: u32, pptr: *const u8, plen: u64, pname: u32, name: u32) -> bool {
    let ctx = &mut *ctx;
    ctx.undefined.looks_at(ptr, len, name);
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

/// [GC] The sender is what it is now, for the next field, see [`Unstringing::read_again`]; the delimiters follow.
#[no_mangle]
pub unsafe extern "C" fn cbl_unstring_again(ctx: *mut Ctx, tag: u32, id: u32, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    let national = unstringing(ctx).national();
    let text = strings::write(&ctx.characters_of(tag, id, ptr, len, national), national);
    unstringing(ctx).read_again(&text);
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
    // Where each piece ends has to be known.
    if what == 0 {
        ctx.has_to_know(|ctx, positions| ctx.unstringing.as_ref().expect("UNSTRING started").next_is_known(positions));
    }
    let u = ctx.unstringing.as_mut().expect("UNSTRING started");
    let (kind, name, to) = (&ctx.meta.kinds[kind as usize], &ctx.meta.texts[name as usize], bytes_mut(ptr, len));
    let r = match what {
        0 => u.take(kind, to, name),
        1 => u.delimiter_in(kind, to, name),
        _ => u.count_in(kind, to, name),
    };
    // That what is not known goes into a number is told before what it is not.
    match what {
        0 => {
            let (piece, is_text) = (u.piece(), matches!(kind, Kind::Text));
            ctx.unstrung(piece, ptr, len, is_text);
        }
        // The marks of undefined bytes go below, when it was stored.
        _ => ctx.undefined.knows(ptr, len),
    }
    ctx.checked(r);
    ctx.undefined.is_defined(ptr, len);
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

/// Starts INSPECT of the item `name`.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_start(ctx: *mut Ctx, kind: u32, ptr: *const u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    ctx.undefined.looks_at(ptr, len, name);
    let kind = &ctx.meta.kinds[kind as usize];
    let r = Inspecting::start(kind, bytes(ptr, len), kind.is_wide());
    ctx.inspecting = Some(ctx.checked(r));
}

/// Starts INSPECT TALLYING of what a function gave, which an operand is.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_start_text(ctx: *mut Ctx, national: bool, tag: u32, id: u32, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    let r = strings::inspected(ctx.source(tag, id, bytes(ptr, len)), national, 1);
    let text = ctx.checked(r);
    ctx.inspecting = Some(Inspecting::of_characters(text, national));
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
/// 2 LEADING, 3 FIRST, 4 TRAILING.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_phrase(ctx: *mut Ctx, search: u32) {
    let search = [Search::Characters, Search::All, Search::Leading, Search::First, Search::Trailing][search as usize];
    (*ctx).inspecting().phrase(search);
}

/// Finds what the phrases are for, of REPLACING or TALLYING. A count is only known if it is the same whatever the characters
/// which are not known.
#[no_mangle]
pub unsafe extern "C" fn cbl_inspect_search(ctx: *mut Ctx, program: u32, replaces: bool) {
    let ctx = &mut *ctx;
    let by_phrase = ctx.rules(program).inspects_by_phrase;
    match replaces {
        true => ctx.has_to_find(by_phrase),
        false => ctx.has_to_know(|ctx, positions| ctx.inspecting.as_ref().expect("INSPECT started").finds_the_same(positions, by_phrase)),
    }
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
        true => {
            // Each character becomes what it is converted to, so those which are not known stay so; only where it converts
            // has to be known.
            ctx.has_to_know(|ctx, positions| ctx.inspecting.as_ref().expect("INSPECT started").region_is_known(positions));
            ctx.inspecting().convert()
        }
        false => ctx.inspecting().replace(),
    }
    let i = ctx.inspecting.as_ref().expect("INSPECT started");
    let was = ctx.undefined.has_marks(ptr, len).then(|| bytes(ptr, len).to_vec());
    let r = i.put(&ctx.meta.kinds[kind as usize], bytes_mut(ptr, len), &ctx.meta.texts[name as usize]);
    if let Some(was) = was {
        ctx.undefined.put_back(ptr, &was, bytes(ptr, len));
    }
    let replaced = if converts { Vec::new() } else { i.replaced() };
    ctx.checked(r);
    ctx.replaced(&replaced);
}

//! Intrinsic functions, with `cobaltite_runtime::calls` as the interpreter has them. The program
//! finds the arguments in the interpreter's order and gives them to the function which it is
//! calling, one by one; functions in arguments have calls of their own, so there is a stack of
//! them. What a function which gives characters gives is kept until the next operation, and is
//! a source with the tag [`RESULT`].

use std::cell::Cell;

use cobaltite_rules::RunRules;
use cobaltite_runtime::calls::{self, NumberArguments, NumberFunction, Surroundings, TextArguments, TextFunction};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::statements::{self, Wrong};
use cobaltite_runtime::{display_as, figurative_bytes, Arithmetic, Collation, Decimal, Exact, Form, Source, Style};
use serde::{Deserialize, Serialize};

use crate::{bytes, cbl_n_item, integer, Ctx, Kept, Num};

/// What a compiled program has of each call of a function.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum CallMeta {
    /// `inner`: for `ShownNumber`, the function whose number it shows, if it is one.
    Text { function: TextFunction, is_national: bool, inner: Option<NumberFunction> },
    Number { function: NumberFunction, form: Form, texts_are_national: bool },
}

/// The arguments of a call which were given so far.
#[derive(Default)]
pub(crate) struct Frame {
    numbers: Vec<u32>,
    texts: Vec<Vec<u8>>,
    text: Option<Vec<u8>>,
    currency: Option<Vec<u8>>,
    integers: Vec<i128>,
    seconds: Option<Option<Decimal>>,
    /// For DISPLAY of an argument: the random numbers as they were before, and how much was
    /// shown before.
    random: u64,
    mark: usize,
}

/// What functions get from the run, for a program.
struct Around<'a> {
    ctx: &'a Ctx,
    program: usize,
}

impl Surroundings for Around<'_> {
    fn rules(&self) -> &RunRules {
        &self.ctx.meta.programs[self.program].rules
    }

    fn collation(&self) -> Option<&Collation> {
        self.ctx.meta.programs[self.program].collation.as_ref()
    }

    fn time(&self) -> Result<Now, Wrong> {
        self.ctx.time().map_err(Wrong::Text)
    }

    fn started(&self) -> Result<Now, Wrong> {
        self.ctx.started.map_or_else(|| self.ctx.time(), Ok).map_err(Wrong::Text)
    }

    fn random(&self) -> &Cell<u64> {
        &self.ctx.random
    }

    fn module(&self, caller: bool) -> Vec<u8> {
        match caller {
            false => self.ctx.meta.programs[self.program].name.clone().into_bytes(),
            true => self.ctx.callers.last().map_or(Vec::new(), |&p| self.ctx.meta.programs[p as usize].name.clone().into_bytes()),
        }
    }

    fn exception(&self, _: bool) -> Result<Vec<u8>, Wrong> {
        unreachable!("EXCEPTION-STATUS and EXCEPTION-FILE are not compiled")
    }
}

impl Ctx {
    fn frame(&mut self) -> &mut Frame {
        self.frames.last_mut().expect("a call started")
    }

    /// The characters of a source as an argument: those of a figurative constant once.
    pub(crate) unsafe fn argument(&self, tag: u32, id: u32, ptr: *const u8, len: u64) -> Vec<u8> {
        match self.source(tag, id, bytes(ptr, len)) {
            Source::Item(_, b) | Source::Text(b) | Source::National(b) => b.to_vec(),
            Source::Figurative(f) => figurative_bytes(f, 1),
            Source::Literal(..) => unreachable!("only those in quotes have characters"),
        }
    }

    fn result(&mut self, text: Vec<u8>, is_national: bool) -> u32 {
        self.results.push((text, is_national));
        self.results.len() as u32 - 1
    }

    fn wrong_in_call(&mut self, w: Wrong) -> ! {
        match w {
            Wrong::Text(t) => self.fail(&t),
            Wrong::Fault(f) => self.fault(f),
        }
    }
}

/// Starts the arguments of a call.
#[no_mangle]
pub unsafe extern "C" fn cbl_call_begin(ctx: *mut Ctx) {
    (&mut *ctx).frames.push(Frame::default());
}

/// A number which was computed, as an argument.
#[no_mangle]
pub unsafe extern "C" fn cbl_call_number(ctx: *mut Ctx, h: u32) {
    (&mut *ctx).frame().numbers.push(h);
}

/// The characters of a source: 0 one of the arguments, 1 the argument of those which have
/// one.
#[no_mangle]
pub unsafe extern "C" fn cbl_call_text(ctx: *mut Ctx, what: u32, tag: u32, id: u32, ptr: *const u8, len: u64) {
    let ctx = &mut *ctx;
    let text = ctx.argument(tag, id, ptr, len);
    match what {
        0 => ctx.frame().texts.push(text),
        _ => ctx.frame().text = Some(text),
    }
}

/// The currency sign: the last of the texts which were given, which is checked here.
#[no_mangle]
pub unsafe extern "C" fn cbl_call_currency(ctx: *mut Ctx, program: u32) {
    let ctx = &mut *ctx;
    let sign = ctx.frame().texts.pop();
    ctx.frame().texts.clear();
    match calls::currency_sign(&ctx.meta.programs[program as usize].rules, sign) {
        Ok(sign) => ctx.frame().currency = sign,
        Err(w) => ctx.wrong_in_call(w),
    }
}

/// A decimal as an integer, for CHAR and the date and the offset of FORMATTED-DATETIME.
#[no_mangle]
pub unsafe extern "C" fn cbl_call_integer(ctx: *mut Ctx, h: u32) {
    let ctx = &mut *ctx;
    let n = integer(ctx, h).unwrap_or_default();
    ctx.frame().integers.push(n);
}

/// The seconds of FORMATTED-DATETIME and the like, which were computed exactly.
#[no_mangle]
pub unsafe extern "C" fn cbl_call_seconds(ctx: *mut Ctx, h: u32) {
    let ctx = &mut *ctx;
    let seconds = Exact::of(ctx.num(h)).decimal();
    ctx.frame().seconds = Some(seconds);
}

/// Starts what the subscript ALL stands for.
#[no_mangle]
pub unsafe extern "C" fn cbl_every_begin(ctx: *mut Ctx) {
    (&mut *ctx).every = vec![0];
}

/// A table with the subscript ALL, from the outermost, whose count is `h`.
#[no_mangle]
pub unsafe extern "C" fn cbl_every_table(ctx: *mut Ctx, h: u32, least: u64, max: u64, is_point: bool, stride: u64, name: u32) {
    let ctx = &mut *ctx;
    match statements::all_occurrences(integer(ctx, h), least, max, is_point, ctx.text(name)) {
        Ok(n) => ctx.every = statements::every_offset(&ctx.every, n, stride as usize),
        Err(text) => ctx.fail(&text),
    }
}

/// Each place which ALL stands for: the first at `offset` of its area, which has `all` bytes
/// if it is a parameter, or else [`NONE`] as `u64`.
unsafe fn each(ctx: &mut Ctx, ptr: *const u8, len: u64, offset: u64, all: u64, name: u32, mut f: impl FnMut(&mut Ctx, *const u8)) {
    for o in std::mem::take(&mut ctx.every) {
        let last = offset + o as u64 + len;
        if all != u64::MAX && last > all {
            let text = statements::beyond_parameter(ctx.text(name), last as usize, all as usize);
            ctx.fail(&text);
        }
        f(ctx, ptr.add(o));
    }
}

/// The characters of each place which ALL stands for, as arguments.
#[no_mangle]
pub unsafe extern "C" fn cbl_every_texts(ctx: *mut Ctx, ptr: *const u8, len: u64, offset: u64, all: u64, name: u32) {
    each(&mut *ctx, ptr, len, offset, all, name, |ctx, p| {
        let text = bytes(p, len).to_vec();
        ctx.frame().texts.push(text);
    });
}

/// The number of each place which ALL stands for, as arguments, computed with `ty`.
#[no_mangle]
pub unsafe extern "C" fn cbl_every_numbers(ctx: *mut Ctx, ty: u32, kind: u32, ptr: *const u8, len: u64, offset: u64, all: u64, name: u32) {
    each(&mut *ctx, ptr, len, offset, all, name, |ctx, p| {
        let h = cbl_n_item(ctx, ty, kind, p, len, name);
        ctx.frame().numbers.push(h);
    });
}

/// Calls a function which gives characters with the arguments which were given. Gives what
/// it gave, as a source with the tag [`RESULT`].
#[no_mangle]
pub unsafe extern "C" fn cbl_text_function(ctx: *mut Ctx, program: u32, call: u32) -> u32 {
    let ctx = &mut *ctx;
    let frame = ctx.frames.pop().expect("a call started");
    let CallMeta::Text { function, is_national, inner } = ctx.meta.calls[call as usize].clone() else { unreachable!("gives characters") };
    if ctx.skips() {
        ctx.undefined.gives_nothing();
        return ctx.result(Vec::new(), is_national);
    }
    let around = Around { ctx: &*ctx, program: program as usize };
    let result = match function {
        TextFunction::ShownNumber => {
            let style = statements::style(around.rules());
            calls::shown_number(style, Exact::of(ctx.num(frame.numbers[0])), inner)
        }
        _ => {
            let a = TextArguments { texts: frame.texts, integers: frame.integers, seconds: frame.seconds };
            calls::text_function(&around, function, is_national, a)
        }
    };
    match result {
        Ok(text) => {
            let id = ctx.result(text, is_national);
            ctx.gave(function, id);
            id
        }
        Err(Wrong::Fault(f)) => {
            ctx.undefined.gives_nothing();
            ctx.arithmetic_fault(f);
            ctx.result(Vec::new(), is_national)
        }
        Err(Wrong::Text(t)) => ctx.fail(&t),
    }
}

/// Starts DISPLAY of an argument which a function of numbers stands for, for GnuCOBOL, after
/// [`cbl_call_begin`]: the arguments are computed twice, which has to give the same.
#[no_mangle]
pub unsafe extern "C" fn cbl_shown_begin(ctx: *mut Ctx) {
    let ctx = &mut *ctx;
    let (random, mark) = (ctx.random.get(), ctx.shown.len());
    let frame = ctx.frame();
    (frame.random, frame.mark) = (random, mark);
}

/// The random numbers are again as they were at [`cbl_shown_begin`].
#[no_mangle]
pub unsafe extern "C" fn cbl_shown_again(ctx: *mut Ctx) {
    let ctx = &mut *ctx;
    let random = ctx.frame().random;
    ctx.random.set(random);
}

/// What was shown of an argument since [`cbl_shown_begin`], as one of the texts.
#[no_mangle]
pub unsafe extern "C" fn cbl_call_shown(ctx: *mut Ctx) {
    let ctx = &mut *ctx;
    let mark = ctx.frame().mark;
    let text = ctx.shown.split_off(mark);
    ctx.frame().texts.push(text);
}

/// What DISPLAY shows of each place which ALL stands for, as texts.
#[no_mangle]
pub unsafe extern "C" fn cbl_every_shown(ctx: *mut Ctx, program: u32, kind: u32, ptr: *const u8, len: u64, offset: u64, all: u64, name: u32) {
    each(&mut *ctx, ptr, len, offset, all, name, |ctx, p| {
        crate::cbl_display_item(ctx, program, kind, p, len, name);
        cbl_call_shown(ctx);
    });
}

/// How DISPLAY shows the argument which a function of numbers stands for, for GnuCOBOL, as the
/// interpreter's `shown_argument` has it. For MEDIAN the numbers are the median, then each
/// argument; for ORD-MAX and ORD-MIN the integer is the place of the argument; for ABS there
/// are neither, and `is_floating` tells whether the argument is a floating point item.
#[no_mangle]
pub unsafe extern "C" fn cbl_shown_argument(ctx: *mut Ctx, program: u32, is_floating: bool) -> u32 {
    let ctx = &mut *ctx;
    let mut frame = ctx.frames.pop().expect("a call started");
    if ctx.skips() {
        return ctx.result(Vec::new(), false);
    }
    let place = match (&frame.numbers[..], &frame.integers[..]) {
        ([median, numbers @ ..], _) => {
            let median = Exact::of(ctx.num(*median));
            let place = numbers.iter().position(|&h| Exact::of(ctx.num(h)).order(median).is_eq()).filter(|_| numbers.len() % 2 == 1);
            let Some(place) = place else {
                let style = statements::style(&ctx.meta.programs[program as usize].rules);
                let text = cobaltite_runtime::display_computed(style, median, None);
                return ctx.result(text, false);
            };
            Some(place)
        }
        (_, [place]) => Some(*place as usize - 1),
        _ => None,
    };
    let text = match place {
        Some(place) => frame.texts.swap_remove(place),
        None => {
            let mut text = frame.texts.swap_remove(0);
            if let Some(at) = text.iter().position(|b| *b == b'-') {
                if is_floating {
                    text.remove(at);
                } else {
                    text[at] = b'+';
                }
            }
            text
        }
    };
    ctx.result(text, false)
}

/// For NOZWB of IBM: a signed zoned integer as DISPLAY shows it.
#[no_mangle]
pub unsafe extern "C" fn cbl_as_stored(ctx: *mut Ctx, kind: u32, ptr: *const u8, len: u64) -> u32 {
    let ctx = &mut *ctx;
    match display_as(Style::AsStored, ctx.kind(kind), bytes(ptr, len)) {
        Ok(text) => ctx.result(text, false),
        Err(f) => ctx.wrong_in_call(Wrong::Fault(f)),
    }
}

/// Reference modification of what a function gave, with the handles of where it starts and
/// of its length, or 0 for the rest. `may_be_empty` is that of the part.
#[no_mangle]
pub unsafe extern "C" fn cbl_result_part(ctx: *mut Ctx, id: u32, start: u32, length: u32, width: u64, may_be_empty: bool, name: u32) {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return;
    }
    let from = integer(ctx, start).unwrap_or(0);
    let length = (length != 0).then(|| integer(ctx, length).unwrap_or(0));
    let all = ctx.results[id as usize].0.len();
    match statements::reference_part(from, length, all, width as usize, may_be_empty, false, ctx.text(name)) {
        Ok(range) => {
            let text = &mut ctx.results[id as usize].0;
            *text = text[range].to_vec();
        }
        Err(text) => ctx.fail(&text),
    }
}

/// DISPLAY of what a function gave.
#[no_mangle]
pub unsafe extern "C" fn cbl_display_result(ctx: *mut Ctx, id: u32) {
    let ctx = &mut *ctx;
    let text = ctx.results[id as usize].0.clone();
    ctx.shown.extend(text);
}

/// Calls a function which gives a number, computed with `ty`, with the arguments which were
/// given.
#[no_mangle]
pub unsafe extern "C" fn cbl_number_function(ctx: *mut Ctx, program: u32, call: u32, ty: u32) -> u32 {
    let ctx = &mut *ctx;
    let frame = ctx.frames.pop().expect("a call started");
    if ctx.skips() {
        return 0;
    }
    let CallMeta::Number { function, form, texts_are_national } = ctx.meta.calls[call as usize].clone() else { unreachable!("gives a number") };
    let around = Around { ctx: &*ctx, program: program as usize };
    let result = crate::with_numbers!(ty, N => {
        let numbers = frame.numbers.iter().map(|&h| N::of(ctx.num(h)).clone()).collect();
        let a = NumberArguments { numbers, text: frame.text, texts: frame.texts, texts_are_national, currency: frame.currency };
        calls::number_function::<N>(&around, function, form, a).map(|n| n.kept())
    });
    match result {
        Ok(n) => ctx.keep(n),
        Err(Wrong::Fault(f)) => ctx.arithmetic_fault(f),
        Err(Wrong::Text(t)) => ctx.fail(&t),
    }
}

/// A number which a function computed with floating point or decimals, for one which is
/// computed with `ty`: as IBM has them.
#[no_mangle]
pub unsafe extern "C" fn cbl_n_from(ctx: *mut Ctx, h: u32, ty: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let d = match ctx.num(h) {
        Num::Float(f) => f.decimal().expect("has few digits"),
        Num::Decimal(d) => *d,
        _ => unreachable!("is computed with floating point or decimals"),
    };
    crate::with_numbers!(ty, N => { let n: N = d.into(); ctx.keep(n.kept()) })
}

//! The runtime of COBOL programs which `cobaltite compile` made into native code, with
//! `cobaltite-llvm`. The program owns its data and its flow of control, and calls these
//! functions for what statements do. They do it with the same functions of
//! `cobaltite-runtime` as the interpreter, so that compiled programs do exactly what
//! `cobaltite run` does. docs/native.md describes the interface.
//!
//! Every function takes the context which [`cbl_start`] made. Items are given as a pointer to
//! their bytes, their length, and the index of their description in [`Meta::kinds`]. Numbers
//! which are computed are kept in the context and given as a handle; a statement starts with
//! none. A program which goes wrong ends here, with the message which the interpreter gives.

#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]

mod calls;
mod meta;
mod strings;

use std::io::{self, BufRead, BufWriter, IsTerminal, Write};
use std::path::PathBuf;

use cobaltite_runtime::files::{self, Advance, Ending, OpenMode, Organization, SequentialFile, Status};
use cobaltite_runtime::output::Characters;
use cobaltite_runtime::statements::{self, NotAccepted};
use cobaltite_runtime::{
    class_test, compare, compare_floating, figurative_bytes, move_to, nearest_to_zero, Arithmetic, Class, Decimal, Exact, Fault, Float, Form,
    Forty, Kind, Source,
};

pub use calls::CallMeta;
pub use meta::{Constant, FileMeta, Meta, ProgramMeta, VERSION};
pub use strings::NONE;

/// A number which was computed, in the kind of arithmetic of its statement.
#[derive(Clone)]
enum Num {
    Forty(Forty),
    Exact(Exact),
    Float(Float),
    Decimal(Decimal),
}

/// Which kind of arithmetic: as `cobaltite_ir::arithmetic::Numbers`.
pub const FORTY: u32 = 0;
pub const EXACT: u32 = 1;
pub const FLOAT: u32 = 2;
pub const DECIMAL: u32 = 3;

/// How a source is given: an item, or one of [`Meta::constants`].
pub const ITEM: u32 = 0;
pub const CONSTANT: u32 = 1;
/// What a function gave, see `calls`.
pub const RESULT: u32 = 2;

/// Of the last operation which can fail, as in the interpreter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Succeeded,
    Failed,
    Error,
}

/// A file, as the interpreter's connector has it.
struct Connector {
    opened: SequentialFile,
    mode: Option<OpenMode>,
    is_locked: bool,
}

/// What a run of compiled programs has.
pub struct Ctx {
    meta: Meta,
    input: Box<dyn BufRead>,
    out: Box<dyn Write>,
    errors: Box<dyn Write>,
    nums: Vec<Num>,
    /// A fault of arithmetic in the statement, which can be a size error. Until the statement
    /// tells, all which computes does nothing.
    fault: Option<Fault>,
    /// The statement computes something, and faults are not the end yet.
    in_arithmetic: bool,
    is_checked: bool,
    zero_power: bool,
    outcome: Outcome,
    position: u32,
    /// The source of a MOVE, copied, and its description and name.
    moved: Vec<u8>,
    moved_from: (u32, u32, u32),
    /// What a DISPLAY has so far.
    shown: Vec<u8>,
    files: Vec<Connector>,
    /// The text statement which goes on.
    stringing: Option<cobaltite_runtime::strings::Stringing>,
    unstringing: Option<cobaltite_runtime::strings::Unstringing>,
    inspecting: Option<cobaltite_runtime::strings::Inspecting>,
    /// The calls of functions whose arguments are given, and what functions gave in the
    /// operation, with whether it is national.
    frames: Vec<calls::Frame>,
    results: Vec<(Vec<u8>, bool)>,
    /// The offsets of what the subscript ALL stands for.
    every: Vec<usize>,
    /// When the run started, and the state of RANDOM.
    started: cobaltite_runtime::functions::Now,
    random: std::cell::Cell<u64>,
}

/// Starts the run: reads what the program has, from `meta`.
#[no_mangle]
pub unsafe extern "C" fn cbl_start(meta: *const u8, length: usize) -> *mut Ctx {
    let bytes = std::slice::from_raw_parts(meta, length);
    let meta: Meta = match postcard::from_bytes(bytes) {
        Ok(m) => m,
        Err(e) => end_before(&format!("the program cannot be started: {e}")),
    };
    if meta.version != VERSION {
        end_before(&format!("the program was compiled for version {} of the runtime, which is {VERSION}", meta.version));
    }
    // As `cobaltite run` does.
    let stdout = io::stdout();
    let out: Box<dyn Write> = if stdout.is_terminal() { Box::new(Characters::new(stdout)) } else { Box::new(BufWriter::new(stdout)) };
    let stderr = io::stderr();
    let errors: Box<dyn Write> = if stderr.is_terminal() { Box::new(Characters::new(stderr)) } else { Box::new(stderr) };
    let files = meta.files.iter().map(|f| Connector { opened: opened(f), mode: None, is_locked: false }).collect();
    let ctx = Ctx {
        meta,
        input: Box::new(io::stdin().lock()),
        out,
        errors,
        nums: Vec::new(),
        fault: None,
        in_arithmetic: false,
        is_checked: false,
        zero_power: false,
        outcome: Outcome::Succeeded,
        position: u32::MAX,
        moved: Vec::new(),
        moved_from: (0, 0, 0),
        shown: Vec::new(),
        files,
        stringing: None,
        unstringing: None,
        inspecting: None,
        frames: Vec::new(),
        results: Vec::new(),
        every: Vec::new(),
        started: cobaltite_runtime::functions::now(),
        random: std::cell::Cell::new(0),
    };
    Box::into_raw(Box::new(ctx))
}

fn opened(f: &FileMeta) -> SequentialFile {
    SequentialFile::new(f.organization, f.record, f.rules).with_shortest(f.smallest).optional(f.is_optional)
}

fn end_before(text: &str) -> ! {
    eprintln!("{text}");
    std::process::exit(3)
}

impl Ctx {
    /// Ends the run as the interpreter does when a program goes wrong.
    fn fail(&mut self, text: &str) -> ! {
        let _ = self.close_all();
        let _ = self.out.flush();
        let where_ = match self.meta.positions.get(self.position as usize) {
            Some(&(place, line, column)) => {
                let (name, relative) = &self.meta.places[place as usize];
                let name = if *relative { from_here(name) } else { name.clone() };
                format!("{name}:{line}:{column}")
            }
            None => format!("{}:0:0", self.meta.places.first().map_or("", |p| &p.0)),
        };
        eprintln!("{where_}: {text}");
        std::process::exit(3)
    }

    fn fault(&mut self, fault: Fault) -> ! {
        self.fail(&fault.to_string())
    }

    fn text(&self, i: u32) -> &str {
        &self.meta.texts[i as usize]
    }

    fn kind(&self, i: u32) -> &Kind {
        &self.meta.kinds[i as usize]
    }

    fn rules(&self, program: u32) -> &cobaltite_rules::RunRules {
        &self.meta.programs[program as usize].rules
    }

    fn close_all(&mut self) -> io::Result<()> {
        let mut result = Ok(());
        for (c, f) in self.files.iter_mut().zip(&self.meta.files) {
            if c.opened.is_open() && c.opened.close() != files::OK {
                result = result.and(Err(io::Error::other(files::not_closed_text(&f.name))));
            }
        }
        result
    }

    fn keep(&mut self, n: Num) -> u32 {
        self.nums.push(n);
        self.nums.len() as u32
    }

    fn num(&self, h: u32) -> &Num {
        &self.nums[h as usize - 1]
    }

    /// A fault which can be a size error, or else is the end.
    fn arithmetic_fault(&mut self, fault: Fault) -> u32 {
        if !self.in_arithmetic {
            self.fault(fault);
        }
        self.fault.get_or_insert(fault);
        0
    }

    fn skips(&self) -> bool {
        self.fault.is_some()
    }

    fn source<'a>(&'a self, tag: u32, id: u32, bytes: &'a [u8]) -> Source<'a> {
        match tag {
            ITEM => Source::Item(&self.meta.kinds[id as usize], bytes),
            RESULT => match &self.results[id as usize] {
                (text, true) => Source::National(text),
                (text, false) => Source::Text(text),
            },
            _ => match &self.meta.constants[id as usize] {
                Constant::Text(t) => Source::Text(t),
                Constant::National(t) => Source::National(t),
                Constant::Number(n, digits) => Source::Literal(*n, *digits),
                Constant::Figurative(f) => Source::Figurative(f),
            },
        }
    }
}

/// Without the current folder, if it is in there, as `cobaltite run` shows the names of files.
fn from_here(file: &str) -> String {
    let here = std::env::current_dir().ok();
    let rest = here.as_ref().and_then(|h| std::path::Path::new(file).strip_prefix(h).ok());
    rest.map_or_else(|| file.to_string(), |r| r.display().to_string())
}

unsafe fn bytes<'a>(ptr: *const u8, len: u64) -> &'a [u8] {
    if len == 0 { &[] } else { std::slice::from_raw_parts(ptr, len as usize) }
}

unsafe fn bytes_mut<'a>(ptr: *mut u8, len: u64) -> &'a mut [u8] {
    if len == 0 { &mut [] } else { std::slice::from_raw_parts_mut(ptr, len as usize) }
}

/// The operation which is executed now, for messages.
#[no_mangle]
pub unsafe extern "C" fn cbl_at(ctx: *mut Ctx, position: u32) {
    let ctx = &mut *ctx;
    ctx.position = position;
    ctx.nums.clear();
    ctx.results.clear();
}

/// Ends the run with one of [`Meta::texts`].
#[no_mangle]
pub unsafe extern "C" fn cbl_fail(ctx: *mut Ctx, text: u32) -> ! {
    let ctx = &mut *ctx;
    let text = ctx.text(text).to_string();
    ctx.fail(&text)
}

/// Ends the run with the RETURN-CODE in this item, as STOP RUN or the end of the first program.
#[no_mangle]
pub unsafe extern "C" fn cbl_stop(ctx: *mut Ctx, kind: u32, ptr: *const u8, len: u64) -> ! {
    let ctx = &mut *ctx;
    if let Err(e) = ctx.out.flush().and_then(|_| ctx.errors.flush()) {
        ctx.fail(&e.to_string());
    }
    let bytes = bytes(ptr, len);
    let code = match ctx.kind(kind) {
        Kind::Number(n) => match n.get(bytes) {
            Ok(code) => code.value as i32,
            Err(_) => {
                let text = statements::not_a_number("RETURN-CODE", bytes);
                ctx.fail(&text)
            }
        },
        _ => unreachable!("RETURN-CODE is a number"),
    };
    if let Err(e) = ctx.close_all() {
        // As `cobaltite run` reports it, without a place.
        let _ = ctx.out.flush();
        eprintln!("{e}");
        std::process::exit(3);
    }
    std::process::exit(code as u8 as i32)
}

// -- numbers ------------------------------------------------------------------

macro_rules! with_numbers {
    ($ty:expr, $n:ident => $body:expr) => {
        match $ty {
            crate::FORTY => { type $n = cobaltite_runtime::Forty; $body }
            crate::EXACT => { type $n = cobaltite_runtime::Exact; $body }
            crate::FLOAT => { type $n = cobaltite_runtime::Float; $body }
            _ => { type $n = cobaltite_runtime::Decimal; $body }
        }
    };
}
pub(crate) use with_numbers;

trait Kept: Arithmetic {
    fn kept(self) -> Num;
    fn of(n: &Num) -> &Self;
}

macro_rules! kept {
    ($t:ident) => {
        impl Kept for $t {
            fn kept(self) -> Num {
                Num::$t(self)
            }
            fn of(n: &Num) -> &Self {
                match n {
                    Num::$t(x) => x,
                    _ => unreachable!("a statement computes with one kind of numbers"),
                }
            }
        }
    };
}
kept!(Forty);
kept!(Exact);
kept!(Float);
kept!(Decimal);

fn literal(lo: u64, hi: u64, scale: i32) -> Decimal {
    Decimal { value: ((hi as u128) << 64 | lo as u128) as i128, scale }
}

/// A numeric literal.
#[no_mangle]
pub unsafe extern "C" fn cbl_n_literal(ctx: *mut Ctx, ty: u32, lo: u64, hi: u64, scale: i32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let d = literal(lo, hi, scale);
    with_numbers!(ty, N => { let n: N = d.into(); ctx.keep(n.kept()) })
}

/// The number in an item which is numeric or in floating point.
#[no_mangle]
pub unsafe extern "C" fn cbl_n_item(ctx: *mut Ctx, ty: u32, kind: u32, ptr: *const u8, len: u64, name: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let bytes = bytes(ptr, len);
    let not_a_number = |ctx: &mut Ctx| -> ! {
        let text = statements::not_a_number(ctx.text(name), bytes);
        ctx.fail(&text)
    };
    match ctx.kind(kind).clone() {
        Kind::Floating(f) => {
            let Ok(number) = f.get(bytes) else { not_a_number(ctx) };
            with_numbers!(ty, N => match N::of_exact(number) {
                Some(n) => ctx.keep(n.kept()),
                None => ctx.arithmetic_fault(Fault::TooLarge),
            })
        }
        Kind::Number(n) => {
            let Ok(d) = n.get(bytes) else { not_a_number(ctx) };
            with_numbers!(ty, N => { let n: N = d.into(); ctx.keep(n.kept()) })
        }
        _ => unreachable!("expressions are made of numbers"),
    }
}

pub const ADD: u32 = 0;
pub const SUBTRACT: u32 = 1;
pub const MULTIPLY: u32 = 2;
pub const DIVIDE: u32 = 3;
pub const POWER: u32 = 4;

/// Two numbers with an operator, with the digits of the form at most.
#[no_mangle]
pub unsafe extern "C" fn cbl_n_binary(ctx: *mut Ctx, program: u32, ty: u32, operator: u32, a: u32, b: u32, integer: u32, decimals: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let form = Form { integer, decimals };
    let rules = *ctx.rules(program);
    with_numbers!(ty, N => {
        let (x, y) = (N::of(ctx.num(a)).clone(), N::of(ctx.num(b)).clone());
        let result = match operator {
            ADD => x.sum(&y, form),
            SUBTRACT => x.sum(&y.opposite(), form),
            MULTIPLY => x.product(&y, form),
            DIVIDE => x.quotient(&y, form),
            _ => {
                let is_exact = rules.is_exact();
                let has_none = !is_exact && (ctx.is_checked || rules.precision == cobaltite_rules::Precision::Forty);
                statements::power(&x, &y, form, is_exact, has_none).map(|(power, zero_power)| {
                    ctx.zero_power |= zero_power;
                    power
                })
            }
        };
        match result {
            Ok(n) => ctx.keep(n.kept()),
            Err(fault) => ctx.arithmetic_fault(fault),
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn cbl_n_negate(ctx: *mut Ctx, a: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let n = match ctx.num(a).clone() {
        Num::Forty(x) => Num::Forty(x.opposite()),
        Num::Exact(x) => Num::Exact(x.opposite()),
        Num::Float(x) => Num::Float(x.opposite()),
        Num::Decimal(x) => Num::Decimal(x.opposite()),
    };
    ctx.keep(n)
}

/// The same as a decimal, where it cannot have more digits than that.
#[no_mangle]
pub unsafe extern "C" fn cbl_n_decimal(ctx: *mut Ctx, a: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let d = match ctx.num(a).clone() {
        Num::Forty(x) => x.decimal(),
        Num::Exact(x) => x.decimal(),
        Num::Float(x) => Some(x.decimal().expect("has few digits")),
        Num::Decimal(x) => Some(x),
    };
    match d {
        Some(d) => ctx.keep(Num::Decimal(d)),
        None => ctx.fail("a number has more than 38 digits"),
    }
}

/// A statement starts to compute something, with ON SIZE ERROR if `checked`.
#[no_mangle]
pub unsafe extern "C" fn cbl_arithmetic(ctx: *mut Ctx, checked: bool) {
    let ctx = &mut *ctx;
    ctx.is_checked = checked;
    ctx.in_arithmetic = true;
    ctx.fault = None;
}

/// It is computed. Gives 1 if there is a value, or 0 after a size error.
#[no_mangle]
pub unsafe extern "C" fn cbl_computed(ctx: *mut Ctx, program: u32, checked: bool) -> u32 {
    let ctx = &mut *ctx;
    ctx.is_checked = false;
    ctx.in_arithmetic = false;
    // It still has a value.
    if std::mem::take(&mut ctx.zero_power) && checked {
        ctx.outcome = Outcome::Failed;
    }
    match ctx.fault.take() {
        None => 1,
        Some(fault) if statements::is_size_error(fault, checked, ctx.rules(program).ignores_division_by_zero) => {
            ctx.outcome = Outcome::Failed;
            0
        }
        Some(fault) => ctx.fault(fault),
    }
}

/// Puts a number into an item.
#[no_mangle]
pub unsafe extern "C" fn cbl_store(ctx: *mut Ctx, h: u32, kind: u32, ptr: *mut u8, len: u64, rounded: bool, checked: bool) {
    let ctx = &mut *ctx;
    let target = bytes_mut(ptr, len);
    let kind = ctx.kind(kind).clone();
    let fits = match ctx.num(h).clone() {
        Num::Forty(x) => statements::put_number(&kind, target, x, rounded, checked),
        Num::Exact(x) => statements::put_number(&kind, target, x, rounded, checked),
        Num::Float(x) => statements::put_number(&kind, target, x, rounded, checked),
        Num::Decimal(x) => statements::put_number(&kind, target, x, rounded, checked),
    };
    match fits {
        Ok(true) => {}
        Ok(false) => ctx.outcome = Outcome::Failed,
        Err(fault) => ctx.fault(fault),
    }
}

/// The start of COMPUTE and the like: gives whether one of the same statement before has
/// failed, if this one `continues` it.
#[no_mangle]
pub unsafe extern "C" fn cbl_compute_start(ctx: *mut Ctx, continues: bool) -> bool {
    let ctx = &mut *ctx;
    let failed = continues && ctx.outcome == Outcome::Failed;
    ctx.outcome = Outcome::Succeeded;
    failed
}

#[no_mangle]
pub unsafe extern "C" fn cbl_compute_end(ctx: *mut Ctx, failed: bool) {
    if failed {
        (*ctx).outcome = Outcome::Failed;
    }
}

/// Whether the last operation which can fail did so: 0 succeeded, 1 failed, 2 error.
#[no_mangle]
pub unsafe extern "C" fn cbl_outcome(ctx: *mut Ctx) -> u32 {
    match (*ctx).outcome {
        Outcome::Succeeded => 0,
        Outcome::Failed => 1,
        Outcome::Error => 2,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cbl_succeed(ctx: *mut Ctx) {
    (*ctx).outcome = Outcome::Succeeded;
}

/// DIVIDE with REMAINDER where intermediate results are limited, of two decimals. Puts the
/// quotient and the remainder into `quotient` and `rest`; gives 0 after a size error.
#[no_mangle]
pub unsafe extern "C" fn cbl_limited_division(
    ctx: *mut Ctx,
    program: u32,
    a: u32,
    b: u32,
    kind: u32,
    rounded: bool,
    checked: bool,
    quotient: *mut u32,
    rest: *mut u32,
) -> u32 {
    let c = &mut *ctx;
    if c.skips() {
        return cbl_computed(ctx, program, checked);
    }
    let (x, y) = (*Decimal::of(c.num(a)), *Decimal::of(c.num(b)));
    let decimals = statements::quotient_decimals(c.kind(kind));
    let most = c.rules(program).most_digits().expect("is limited");
    cbl_arithmetic(ctx, checked);
    let c = &mut *ctx;
    match statements::limited_division(x, y, decimals, rounded, most) {
        Ok((q, r)) => {
            *quotient = c.keep(Num::Decimal(q));
            *rest = c.keep(Num::Decimal(r));
        }
        Err(fault) => {
            c.arithmetic_fault(fault);
        }
    }
    cbl_computed(ctx, program, checked)
}

/// The whole quotient of a DIVIDE with REMAINDER where all digits count.
#[no_mangle]
pub unsafe extern "C" fn cbl_whole_quotient(ctx: *mut Ctx, a: u32, b: u32) -> u32 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let result = match (ctx.num(a).clone(), ctx.num(b).clone()) {
        (Num::Forty(x), Num::Forty(y)) => statements::whole_quotient(&x, &y).map(Num::Forty),
        (Num::Exact(x), Num::Exact(y)) => statements::whole_quotient(&x, &y).map(Num::Exact),
        _ => unreachable!("is for Micro Focus and GnuCOBOL"),
    };
    match result {
        Ok(n) => ctx.keep(n),
        Err(fault) => ctx.arithmetic_fault(fault),
    }
}

/// The remainder after the quotient of [`cbl_whole_quotient`] is stored into an item.
#[no_mangle]
pub unsafe extern "C" fn cbl_remainder(ctx: *mut Ctx, a: u32, b: u32, quotient: u32, kind: u32) -> u32 {
    let ctx = &mut *ctx;
    let scale = statements::quotient_scale(ctx.kind(kind));
    let result = match (ctx.num(a).clone(), ctx.num(b).clone(), ctx.num(quotient).clone()) {
        (Num::Forty(x), Num::Forty(y), Num::Forty(q)) => statements::remainder_after(&x, &y, &q, scale),
        (Num::Exact(x), Num::Exact(y), Num::Exact(q)) => statements::remainder_after(&x, &y, &q, scale),
        _ => unreachable!("is for Micro Focus and GnuCOBOL"),
    };
    match result {
        Ok(n) => ctx.keep(Num::Exact(n)),
        Err(fault) => ctx.fault(fault),
    }
}

/// Whether a DIVIDE with REMAINDER puts the remainder into its item after the quotient: not
/// after a size error, but for GnuCOBOL.
#[no_mangle]
pub unsafe extern "C" fn cbl_puts_remainder(ctx: *mut Ctx, program: u32) -> bool {
    let ctx = &*ctx;
    ctx.outcome != Outcome::Failed || ctx.rules(program).is_exact()
}

fn integer(ctx: &Ctx, h: u32) -> Option<i128> {
    match ctx.num(h) {
        Num::Decimal(d) => d.to_integer(),
        _ => unreachable!("is evaluated as a decimal"),
    }
}

/// The occurrence which a subscript stands for, from 0.
#[no_mangle]
pub unsafe extern "C" fn cbl_occurrence(ctx: *mut Ctx, h: u32, max: u64, name: u32) -> u64 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    match statements::occurrence(integer(ctx, h), max, ctx.text(name)) {
        Ok(n) => n as u64,
        Err(text) => ctx.fail(&text),
    }
}

/// How many occurrences a table has which OCCURS DEPENDING ON, with the count `h`.
#[no_mangle]
pub unsafe extern "C" fn cbl_occurrences(ctx: *mut Ctx, h: u32, max: u64, name: u32) -> u64 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    match statements::occurrences(integer(ctx, h), max, ctx.text(name)) {
        Ok(n) => n as u64,
        Err(text) => ctx.fail(&text),
    }
}

/// Puts bytes of INITIALIZE at `offset` of an item whose length changes.
#[no_mangle]
pub unsafe extern "C" fn cbl_fill(ptr: *mut u8, len: u64, offset: u64, from: *const u8, length: u64) {
    statements::fill(bytes_mut(ptr, len), offset as usize, bytes(from, length));
}

/// Reference modification of `size` bytes: gives the length and puts where it starts into
/// `start`. `length` is 0 if it is the rest.
#[no_mangle]
pub unsafe extern "C" fn cbl_part(ctx: *mut Ctx, from: u32, length: u32, size: u64, width: u64, name: u32, start: *mut u64) -> u64 {
    let ctx = &mut *ctx;
    *start = 0;
    if ctx.skips() {
        return size;
    }
    let from = integer(ctx, from).unwrap_or(0);
    let length = (length != 0).then(|| integer(ctx, length).unwrap_or(0));
    match statements::reference_part(from, length, size as usize, width as usize, ctx.text(name)) {
        Ok(range) => {
            *start = range.start as u64;
            range.len() as u64
        }
        Err(text) => ctx.fail(&text),
    }
}

/// An item of a parameter goes beyond what the program was called with.
#[no_mangle]
pub unsafe extern "C" fn cbl_beyond_parameter(ctx: *mut Ctx, name: u32, last: u64, all: u64) -> ! {
    let ctx = &mut *ctx;
    let text = statements::beyond_parameter(ctx.text(name), last as usize, all as usize);
    ctx.fail(&text)
}

/// The program was called without this parameter.
#[no_mangle]
pub unsafe extern "C" fn cbl_missing_parameter(ctx: *mut Ctx, name: u32) -> ! {
    let ctx = &mut *ctx;
    let text = statements::missing_parameter(ctx.text(name));
    ctx.fail(&text)
}

/// For GO TO ... DEPENDING ON: which of `count` targets, from 0, or `count` for none.
#[no_mangle]
pub unsafe extern "C" fn cbl_target(ctx: *mut Ctx, h: u32, count: u64) -> u64 {
    let ctx = &*ctx;
    let n = integer(ctx, h);
    n.and_then(|n| u64::try_from(n - 1).ok()).filter(|&n| n < count).unwrap_or(count)
}

fn ordering(o: std::cmp::Ordering) -> i32 {
    o as i32
}

/// How two numbers of the same kind compare: -1, 0 or 1.
#[no_mangle]
pub unsafe extern "C" fn cbl_order(ctx: *mut Ctx, a: u32, b: u32) -> i32 {
    let ctx = &*ctx;
    ordering(match (ctx.num(a), ctx.num(b)) {
        (Num::Forty(x), Num::Forty(y)) => x.order(y),
        (Num::Exact(x), Num::Exact(y)) => x.order(y),
        (Num::Float(x), Num::Float(y)) => x.order(y),
        // As the interpreter compares what it evaluated.
        (Num::Decimal(x), Num::Decimal(y)) => x.compare(*y),
        _ => unreachable!("both are computed alike"),
    })
}

/// How two numbers compare where one of them is in floating point, for GnuCOBOL. Both are
/// exact; `literal_first` if the first is a literal.
#[no_mangle]
pub unsafe extern "C" fn cbl_order_floating(ctx: *mut Ctx, a: u32, b: u32, literal_first: bool) -> i32 {
    let ctx = &*ctx;
    let value = |h| nearest_to_zero(Exact::of(ctx.num(h)));
    let (x, y) = (value(a), value(b));
    // A literal is always the second one.
    ordering(if literal_first { compare_floating(y, x).reverse() } else { compare_floating(x, y) })
}

// -- characters ---------------------------------------------------------------

/// How two sources compare as characters, in the order of the program: -1, 0 or 1.
#[no_mangle]
pub unsafe extern "C" fn cbl_compare(ctx: *mut Ctx, program: u32, at: u32, ai: u32, ap: *const u8, al: u64, bt: u32, bi: u32, bp: *const u8, bl: u64) -> i32 {
    let ctx = &mut *ctx;
    let result = compare(ctx.source(at, ai, bytes(ap, al)), ctx.source(bt, bi, bytes(bp, bl)), ctx.meta.programs[program as usize].collation.as_ref());
    match result {
        Ok(o) => ordering(o),
        Err(fault) => ctx.fault(fault),
    }
}

/// A class condition: 0 NUMERIC, 1 ALPHABETIC, 2 ALPHABETIC-LOWER, 3 ALPHABETIC-UPPER.
#[no_mangle]
pub unsafe extern "C" fn cbl_class(ctx: *mut Ctx, kind: u32, ptr: *const u8, len: u64, class: u32) -> bool {
    let ctx = &*ctx;
    let class = [Class::Numeric, Class::Alphabetic, Class::AlphabeticLower, Class::AlphabeticUpper][class as usize];
    class_test(ctx.kind(kind), bytes(ptr, len), class)
}

/// The source of a MOVE, which is copied first, as a target can overlap it.
#[no_mangle]
pub unsafe extern "C" fn cbl_move_from(ctx: *mut Ctx, tag: u32, id: u32, ptr: *const u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    ctx.moved = bytes(ptr, len).to_vec();
    ctx.moved_from = (tag, id, name);
}

/// Moves the source of [`cbl_move_from`] to an item.
#[no_mangle]
pub unsafe extern "C" fn cbl_move_to(ctx: *mut Ctx, kind: u32, ptr: *mut u8, len: u64) {
    let ctx = &mut *ctx;
    let (tag, id, name) = ctx.moved_from;
    let target = bytes_mut(ptr, len);
    let result = move_to(ctx.kind(kind), target, ctx.source(tag, id, &ctx.moved));
    match result {
        Ok(()) => {}
        Err(Fault::NotNumeric) if tag == ITEM => {
            let text = statements::not_a_number(ctx.text(name), &ctx.moved);
            ctx.fail(&text)
        }
        Err(fault) => ctx.fault(fault),
    }
}

// -- DISPLAY and ACCEPT ------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cbl_display_item(ctx: *mut Ctx, program: u32, kind: u32, ptr: *const u8, len: u64, name: u32) {
    let ctx = &mut *ctx;
    let bytes = bytes(ptr, len);
    let style = statements::style(ctx.rules(program));
    let comma_is_point = ctx.meta.programs[program as usize].comma_is_point;
    match statements::displayed_item(style, ctx.kind(kind), bytes, comma_is_point) {
        Ok(shown) => ctx.shown.extend(shown),
        Err(Fault::NotNumeric) => {
            let text = statements::not_a_number(ctx.text(name), bytes);
            ctx.fail(&text)
        }
        Err(fault) => ctx.fault(fault),
    }
}

#[no_mangle]
pub unsafe extern "C" fn cbl_display_constant(ctx: *mut Ctx, id: u32) {
    let ctx = &mut *ctx;
    let shown = match &ctx.meta.constants[id as usize] {
        Constant::Text(t) | Constant::National(t) => t.clone(),
        Constant::Figurative(cobaltite_runtime::Figurative::All(t) | cobaltite_runtime::Figurative::AllNational(t)) => t.clone(),
        Constant::Figurative(f) => figurative_bytes(f, 1),
        Constant::Number(..) => unreachable!("is displayed as it is written"),
    };
    ctx.shown.extend(shown);
}

#[no_mangle]
pub unsafe extern "C" fn cbl_display_end(ctx: *mut Ctx, newline: bool, to_errors: bool) {
    let ctx = &mut *ctx;
    let mut text = std::mem::take(&mut ctx.shown);
    if newline {
        text.push(b'\n');
    }
    let out = if to_errors { &mut ctx.errors } else { &mut ctx.out };
    if let Err(e) = out.write_all(&text) {
        let _ = ctx.close_all();
        eprintln!("{e}");
        std::process::exit(3);
    }
}

/// ACCEPT from the standard input: a line, or with a `record` length for IBM, records of so many
/// characters until the item is filled.
#[no_mangle]
pub unsafe extern "C" fn cbl_accept(ctx: *mut Ctx, program: u32, kind: u32, ptr: *mut u8, len: u64, name: u32, record: u64) {
    let ctx = &mut *ctx;
    // What was displayed before can be a question.
    if let Err(e) = ctx.out.flush() {
        ctx.fail(&e.to_string());
    }
    let converts = ctx.rules(program).accepts_numbers;
    let mut line = Vec::new();
    match ctx.input.read_until(b'\n', &mut line) {
        Ok(0) if !converts => ctx.fail("there is nothing more to ACCEPT"),
        Ok(_) => {}
        Err(e) => ctx.fail(&e.to_string()),
    }
    if record > 0 {
        if let Err(e) = statements::more_records(&mut *ctx.input, &mut line, len as usize, record as usize) {
            ctx.fail(&e.to_string());
        }
    }
    let kind = ctx.kind(kind).clone();
    match statements::accept_line(&kind, bytes_mut(ptr, len), &line, converts, ctx.text(name)) {
        Ok(()) => {}
        Err(NotAccepted::Fault(fault)) => ctx.fault(fault),
        Err(NotAccepted::Text(text)) => ctx.fail(&text),
    }
}

// -- files ---------------------------------------------------------------------

/// The FILE STATUS of a file, and its record area: the program gives them with each operation.
#[repr(C)]
pub struct Areas {
    /// Where the name of the file is: the bytes of the literal or item after ASSIGN.
    pub assigned: *const u8,
    pub assigned_length: u64,
    /// The FILE STATUS, or null.
    pub status: *mut u8,
    /// The area of the records, with the longest.
    pub record: *mut u8,
}

impl Ctx {
    fn path(&self, areas: &Areas) -> PathBuf {
        // SAFETY: the program gives the area of the name with its length.
        let name = unsafe { bytes(areas.assigned, areas.assigned_length) };
        let name = String::from_utf8_lossy(name);
        files::assigned_path(name.trim_end_matches([' ', '\0']), |n| std::env::var_os(n))
    }

    /// As `done` of the interpreter, without declaratives, which are not compiled yet.
    fn done(&mut self, what: &str, file: u32, areas: &Areas, status: Status, handled: bool) {
        if let Some(case) = files::not_known(status) {
            let text = files::not_known_text(what, &self.meta.files[file as usize].name, case);
            self.fail(&text);
        }
        self.outcome = match files::ending(status) {
            Ending::Succeeded => Outcome::Succeeded,
            Ending::Failed => Outcome::Failed,
            Ending::Error => Outcome::Error,
        };
        let is_open = self.outcome != Outcome::Succeeded && !(handled && self.outcome == Outcome::Failed);
        if !areas.status.is_null() {
            // SAFETY: a FILE STATUS has two bytes.
            unsafe { bytes_mut(areas.status, 2) }.copy_from_slice(&status);
        } else if is_open {
            let path = self.path(areas);
            let text = files::failed_text(what, &self.meta.files[file as usize].name, &path, status);
            self.fail(&text);
        }
    }

    /// If only another program writes an EXTERNAL file with ADVANCING, this one can do less with
    /// it than it looks like.
    fn check_print(&mut self, file: u32, what: &str, is_possible: bool) {
        let f = &self.meta.files[file as usize];
        if f.organization == Organization::Print && !is_possible {
            let text = files::print_only_text(what, &f.name);
            self.fail(&text);
        }
    }
}

pub const INPUT: u32 = 0;
pub const OUTPUT: u32 = 1;
pub const BOTH: u32 = 2;
pub const EXTEND: u32 = 3;

#[no_mangle]
pub unsafe extern "C" fn cbl_open(ctx: *mut Ctx, file: u32, areas: *const Areas, mode: u32, no_rewind: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let mode = [OpenMode::Input, OpenMode::Output, OpenMode::Both, OpenMode::Extend][mode as usize];
    let path = ctx.path(areas);
    ctx.check_print(file, "reading", matches!(mode, OpenMode::Output | OpenMode::Extend));
    let c = &mut ctx.files[file as usize];
    // It stays open as it was if it is already.
    if !c.opened.is_open() {
        c.mode = Some(mode);
    }
    let mut status = if c.is_locked { *b"38" } else { c.opened.open(&path, mode) };
    if no_rewind && status == files::OK {
        status = files::NO_TAPE;
    }
    ctx.done("opening", file, areas, status, false);
    let (c, f) = (&mut ctx.files[file as usize], &ctx.meta.files[file as usize]);
    if !c.opened.is_open() && !f.closed_files_have_modes {
        c.mode = None;
    }
}

pub const SIMPLE: u32 = 0;
pub const LOCK: u32 = 1;
pub const NO_REWIND: u32 = 2;
pub const REEL: u32 = 3;

#[no_mangle]
pub unsafe extern "C" fn cbl_close(ctx: *mut Ctx, file: u32, areas: *const Areas, how: u32) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let forgives_locked = ctx.meta.files[file as usize].rules.has_gnucobol_statuses;
    let c = &mut ctx.files[file as usize];
    let how = match how {
        // GnuCOBOL does not look for a tape then.
        REEL | NO_REWIND if forgives_locked && c.opened.is_missing() => SIMPLE,
        _ => how,
    };
    let closed = match how {
        REEL if c.opened.is_open() => files::OK,
        // With GnuCOBOL one which is locked can be closed again, and is not
        // locked any more if that is without LOCK.
        _ if c.is_locked && forgives_locked => files::OK,
        _ => c.opened.close(),
    };
    if closed == files::OK && how != REEL {
        c.is_locked = how == LOCK;
    }
    let is_tape_only = closed == files::OK && matches!(how, NO_REWIND | REEL);
    ctx.done("closing", file, areas, if is_tape_only { files::NO_TAPE } else { closed }, false);
    if how != REEL && !ctx.meta.files[file as usize].closed_files_have_modes {
        ctx.files[file as usize].mode = None;
    }
}

/// READ of the next record of a sequential file.
#[no_mangle]
pub unsafe extern "C" fn cbl_read(ctx: *mut Ctx, file: u32, areas: *const Areas, handled: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let size = ctx.meta.files[file as usize].record;
    let area = bytes_mut(areas.record, size as u64);
    let mut record = area.to_vec();
    let (status, _) = ctx.files[file as usize].opened.read(&mut record);
    // Otherwise the record stays as it is.
    if status[0] == b'0' {
        area.copy_from_slice(&record);
    }
    ctx.done("reading", file, areas, status, handled);
}

pub const NO_ADVANCING: u32 = 0;
pub const LINES: u32 = 1;
pub const PAGE: u32 = 2;

/// WRITE of a record of a sequential file. `lines` is a decimal for ADVANCING lines.
#[no_mangle]
pub unsafe extern "C" fn cbl_write(ctx: *mut Ctx, file: u32, areas: *const Areas, from: *const u8, length: u64, advance: u32, lines: u32, before: bool, handled: bool) {
    let (ctx, areas) = (&mut *ctx, &*areas);
    let advance = match advance {
        NO_ADVANCING => None,
        PAGE => Some(Advance::Page),
        _ => match integer(ctx, lines).and_then(|n| usize::try_from(n).ok()) {
            Some(lines) => Some(Advance::Lines(lines)),
            None => ctx.fail("the number of lines to advance is not valid"),
        },
    };
    let f = &ctx.meta.files[file as usize];
    let is_print = f.organization == Organization::Print;
    // For IBM the first byte could then be one which tells how to advance.
    ctx.check_print(file, "writing without ADVANCING to", is_print || f.rules.writes_without_line);
    let f = &ctx.meta.files[file as usize];
    let record = bytes(from, length);
    let is_text = matches!(f.organization, Organization::Lines | Organization::Print);
    let written = match record.len() < f.smallest && !is_text {
        // They belong to the file as they are, whatever is there.
        true if f.smallest == f.record => Some(bytes(areas.record, f.record as u64).to_vec()),
        true => None,
        false => Some(record.to_vec()),
    };
    let status = match written {
        Some(bytes) => ctx.files[file as usize].opened.write(&bytes, advance.map(|a| (a, before))),
        None => *b"44",
    };
    ctx.done("writing", file, areas, status, handled);
}

// -- PERFORM ---------------------------------------------------------------------

/// The PERFORM statements of a call of a program which have not come back yet: each with the
/// block at the end of which it is, the last procedure, and where it goes on.
pub struct Performs(Vec<(u32, u32, u32)>);

#[no_mangle]
pub extern "C" fn cbl_performs() -> *mut Performs {
    Box::into_raw(Box::new(Performs(Vec::new())))
}

#[no_mangle]
pub unsafe extern "C" fn cbl_performs_end(p: *mut Performs) {
    drop(Box::from_raw(p));
}

/// PERFORM at the end of the block `by`.
#[no_mangle]
pub unsafe extern "C" fn cbl_perform(p: *mut Performs, by: u32, last: u32, then: u32) {
    let all = &mut (*p).0;
    // If this one is still active it was left by a GO TO, as a PERFORM must not be executed
    // within itself. So all since then were left as well.
    if let Some(i) = all.iter().position(|x| x.0 == by) {
        all.truncate(i);
    }
    all.push((by, last, then));
}

/// The end of the procedure `procedure`: gives the block where the PERFORM goes on, or `next` if
/// none ends there.
#[no_mangle]
pub unsafe extern "C" fn cbl_return(p: *mut Performs, procedure: u32, next: u32) -> u32 {
    match (*p).0.pop_if(|x| x.1 == procedure) {
        Some((_, _, then)) => then,
        None => next,
    }
}

// -- switches -----------------------------------------------------------------

/// Whether a switch is on.
#[no_mangle]
pub unsafe extern "C" fn cbl_switch(ctx: *mut Ctx, number: u32) -> bool {
    let ctx = &*ctx;
    ctx.meta.switches[number as usize]
}

/// SET of a switch.
#[no_mangle]
pub unsafe extern "C" fn cbl_set_switch(ctx: *mut Ctx, number: u32, on: bool) {
    let ctx = &mut *ctx;
    ctx.meta.switches[number as usize] = on;
}

// -- the date and time, and classes of the program ---------------------------

/// ACCEPT FROM DATE and the like: `what` as [`cobaltite_runtime::functions::Clock`], from 0.
#[no_mangle]
pub unsafe extern "C" fn cbl_accept_clock(ctx: *mut Ctx, what: u32, kind: u32, ptr: *mut u8, len: u64) {
    use cobaltite_runtime::functions::{now, Clock};
    let ctx = &mut *ctx;
    let clock = [Clock::Date, Clock::LongDate, Clock::Day, Clock::LongDay, Clock::DayOfWeek, Clock::Time][what as usize];
    let (number, digits) = clock.of(&now());
    if let Err(fault) = move_to(ctx.kind(kind), bytes_mut(ptr, len), Source::Literal(Decimal::new(number, 0), digits)) {
        ctx.fault(fault);
    }
}

/// A class condition for a CLASS of the program, whose characters are the text constant `class`.
#[no_mangle]
pub unsafe extern "C" fn cbl_characters(ctx: *mut Ctx, ptr: *const u8, len: u64, class: u32) -> bool {
    let ctx = &*ctx;
    match &ctx.meta.constants[class as usize] {
        Constant::Text(all) => statements::in_class(bytes(ptr, len), all),
        _ => unreachable!("a class is a text"),
    }
}

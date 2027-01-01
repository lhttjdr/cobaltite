//! EXEC SQL, with `cobaltite_description::sql`, which the interpreter uses too. The code gives
//! with each statement a function which finds where a place of it is, when the statement uses
//! it, as the interpreter finds it only then ([`SqlLocate`]).

use cobaltite_description::sql::{self, Memory};
use cobaltite_runtime::pointer as addresses;
use cobaltite_runtime::sql::{AreasUse, Cursor, Occurrence, Sql, SqlArea, SqlOutcome};
use cobaltite_runtime::statements::{self, Wrong};
use cobaltite_runtime::{move_to, Decimal, Kind, Source};
use serde::{Deserialize, Serialize};

use crate::described::text_of;
use crate::{bytes, bytes_mut, Ctx, Meta};

/// A statement, whose places are indexes into [`SqlMeta::places`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SqlMeta {
    /// Which source its program is of.
    pub source: u32,
    /// The program which has the statement, in [`Meta::programs`], whose policy asks the points it reaches.
    pub program: u32,
    pub statement: Sql<u32>,
    /// Of OPEN, FETCH and CLOSE.
    pub cursor: Option<Cursor<u32>>,
    /// See `cobaltite_description::sql::Program::declared`.
    pub declared: Option<Vec<String>>,
    pub area: SqlArea<u32>,
    pub uses: AreasUse,
    /// What the arithmetic of the program computes the value of an item in floating point with,
    /// as `FORTY` and the others: for one of hexadecimal floating point which an SQLDA points to.
    pub floating: u32,
    pub places: Vec<SqlPlace>,
}

/// A place of a statement: [`SqlLocate`] finds where it is.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SqlPlace {
    pub name: String,
    /// In [`Meta::kinds`].
    pub kind: u32,
}

/// The function of the program which finds where place `which` of a statement is, when the
/// runtime uses it, as the interpreter finds a place only then: with what the call of the program
/// has (`env`), and, if `occurs`, with `occurrence` as its innermost subscript, as
/// [`Occurrence`] asks. It puts where the place is and its length at the last two pointers; or, if
/// `value`, for one of hexadecimal floating point, at the last the number which the arithmetic of
/// the program evaluates, as the interpreter's `hexadecimal`. The run ends there if the place
/// cannot be used, as a subscript out of range or a parameter which the program was not called
/// with.
pub type SqlLocate = unsafe extern "C" fn(*mut Ctx, *const u8, u32, bool, u64, bool, *mut *mut u8, *mut u64);

/// A place of a statement, which can be in another occurrence; or one at an address of an
/// SQLDA.
#[derive(Clone, Debug)]
pub(crate) enum Spot {
    Given { index: u32, occurrence: Option<u64> },
    /// `step`: one of a table, which [`Memory::table`] gave: the bytes from one to the next, how
    /// many there are, and which it is, from 1. `ptr` is where the first one is. `held`: the number of one which
    /// [`Memory::lasting`] gave, by which `Addresses::storage_at` tells whether its storage is still there.
    At { ptr: usize, size: usize, kind: Kind, name: String, step: Option<(usize, u64, u64)>, held: Option<u64> },
}

impl Occurrence for Spot {
    fn occurrence(&self, n: u64) -> Spot {
        match self {
            Spot::Given { index, .. } => Spot::Given { index: *index, occurrence: Some(n) },
            Spot::At { ptr, size, kind, name, step, held } => {
                let step = step.map(|(stride, count, _)| (stride, count, n));
                Spot::At { ptr: *ptr, size: *size, kind: kind.clone(), name: name.clone(), step, held: *held }
            }
        }
    }
}

/// The storage of a statement.
struct Storage<'a> {
    meta: &'a Meta,
    statement: &'a SqlMeta,
    /// What the function of the program which finds the places gets: see the safety of [`cbl_sql`].
    ctx: *mut Ctx,
    locate: SqlLocate,
    env: *const u8,
    addresses: &'a crate::pointers::Storage,
}

impl Storage<'_> {
    /// Bytes which SQL reads: those which READ left undefined end the program (`undefined::stored_into`).
    fn check_read(&self, ptr: *mut u8, len: usize, p: &Spot) -> Result<(), Wrong> {
        // SAFETY: see `cbl_sql`.
        let ctx = unsafe { &*self.ctx };
        let policy = &ctx.meta.programs[self.statement.program as usize].unspecified;
        ctx.undefined.check_read(ptr, len, self.name(p), policy).map_err(Wrong::Text)
    }

    /// What [`SqlLocate`] puts at its last two pointers for place `index`.
    fn located(&self, index: u32, occurrence: Option<u64>, value: bool) -> (*mut u8, u64) {
        let (mut ptr, mut len) = (std::ptr::null_mut(), 0);
        // SAFETY: the function of the program for this statement, with what it gets.
        unsafe { (self.locate)(self.ctx, self.env, index, occurrence.is_some(), occurrence.unwrap_or(0), value, &mut ptr, &mut len) };
        (ptr, len)
    }

    /// Where a place is, as the interpreter's `range` finds it.
    fn find(&self, s: &Spot) -> Result<(*mut u8, usize), Wrong> {
        if let Spot::At { held: Some(number), name, .. } = s {
            self.addresses.storage_at(*number, name)?;
        }
        match s {
            Spot::At { ptr, size, step: None, .. } => Ok((*ptr as *mut u8, *size)),
            Spot::At { ptr, size, name, step: Some((stride, count, n)), .. } => {
                let n = statements::occurrence(Some(*n as i128), *count, name)?;
                Ok(((ptr + n * stride) as *mut u8, *size))
            }
            Spot::Given { index, occurrence } => {
                let (ptr, len) = self.located(*index, *occurrence, false);
                Ok((ptr, len as usize))
            }
        }
    }
}

impl Memory for Storage<'_> {
    type Place = Spot;

    fn name<'a>(&'a self, p: &'a Spot) -> &'a str {
        match p {
            Spot::Given { index, .. } => &self.statement.places[*index as usize].name,
            Spot::At { name, .. } => name,
        }
    }

    fn kind<'a>(&'a self, p: &'a Spot) -> &'a Kind {
        match p {
            Spot::Given { index, .. } => &self.meta.kinds[self.statement.places[*index as usize].kind as usize],
            Spot::At { kind, .. } => kind,
        }
    }

    /// What SQL reads of storage, as an input host variable, must not be undefined (`undefined::stored_into`).
    fn bytes(&self, p: &Spot) -> Result<&[u8], Wrong> {
        let (ptr, size) = self.find(p)?;
        self.check_read(ptr, size, p)?;
        // SAFETY: see `find`.
        Ok(unsafe { bytes(ptr, size as u64) })
    }

    fn size(&self, p: &Spot) -> Result<usize, Wrong> {
        match p {
            // Also where its storage is gone, as the interpreter.
            Spot::At { size, .. } => Ok(*size),
            Spot::Given { .. } => Ok(self.find(p)?.1),
        }
    }

    fn bytes_part(&self, p: &Spot, offset: usize, length: usize) -> Result<&[u8], Wrong> {
        let (ptr, size) = self.find(p)?;
        if offset + length > size {
            return Err(Wrong::Text(format!("{} has {size} bytes, not {}", self.name(p), offset + length)));
        }
        // SAFETY: see `find`; it is within the place.
        let ptr = unsafe { ptr.add(offset) };
        self.check_read(ptr, length, p)?;
        // SAFETY: as above.
        Ok(unsafe { bytes(ptr, length as u64) })
    }

    /// What SQL puts there is not undefined any more, and only that (`undefined::stored_into`).
    fn bytes_mut(&mut self, p: &Spot) -> Result<&mut [u8], Wrong> {
        let (ptr, size) = self.find(p)?;
        // SAFETY: see `find` and `cbl_sql`.
        unsafe { (*self.ctx).undefined.defines(ptr, size as u64) };
        // SAFETY: see `find`.
        Ok(unsafe { bytes_mut(ptr, size as u64) })
    }

    fn bytes_mut_part(&mut self, p: &Spot, offset: usize, length: usize) -> Result<&mut [u8], Wrong> {
        let (ptr, size) = self.find(p)?;
        if offset + length > size {
            return Err(Wrong::Text(format!("{} has {size} bytes, not {}", self.name(p), offset + length)));
        }
        // SAFETY: see `find`; it is within the place.
        let ptr = unsafe { ptr.add(offset) };
        // SAFETY: see `find` and `cbl_sql`.
        unsafe { (*self.ctx).undefined.defines(ptr, length as u64) };
        // SAFETY: as above.
        Ok(unsafe { bytes_mut(ptr, length as u64) })
    }

    fn follows_not_known(&self) -> bool {
        self.meta.follows_not_known
    }

    fn mark_not_known(&mut self, p: &Spot, why: &str) -> Result<(), Wrong> {
        let (ptr, size) = self.find(p)?;
        // SAFETY: see `cbl_sql`.
        unsafe { (*self.ctx).undefined.not_known(ptr as usize..ptr as usize + size, why) };
        Ok(())
    }

    fn mark_not_known_part(&mut self, p: &Spot, offset: usize, length: usize, why: &str) -> Result<(), Wrong> {
        let (ptr, size) = self.find(p)?;
        let start = ptr as usize + offset.min(size);
        // SAFETY: see `cbl_sql`.
        unsafe { (*self.ctx).undefined.not_known(start..start + length.min(size - offset.min(size)), why) };
        Ok(())
    }

    fn not_known(&mut self, p: &Spot, why: &str) -> Result<(), Wrong> {
        // What `cobaltite_ir::unknown::can_arise` does not tell, as the rest of a VARRAW (USQ078): the code could not tell the
        // program which looks at it.
        Err(Wrong::Text(format!("not supported in a compiled program: {} would not be known, as it comes from {why}", self.name(p))))
    }

    fn not_known_part(&mut self, p: &Spot, _offset: usize, _length: usize, why: &str) -> Result<(), Wrong> {
        self.not_known(p, why)
    }

    fn hexadecimal(&self, p: &Spot) -> Result<Decimal, Wrong> {
        if let Spot::Given { index, occurrence } = p {
            let (ptr, len) = self.located(*index, *occurrence, false);
            self.check_read(ptr, len as usize, p)?;
            let (_, h) = self.located(*index, *occurrence, true);
            // SAFETY: the number which the function of the program has just made.
            return Ok(unsafe { (*self.ctx).decimal(h as u32) });
        }
        // One which an SQLDA points to, as the arithmetic of the program evaluates it.
        crate::floating_decimal(self.statement.floating, self.kind(p), self.bytes(p)?, self.name(p)).map_err(Wrong::Text)
    }

    fn at_address(&self, pointer: &Spot, size: usize, kind: Kind, name: &str) -> Result<Spot, Wrong> {
        let Kind::Pointer(p) = self.kind(pointer) else { unreachable!("it is a pointer") };
        let address = p.get(self.bytes(pointer)?);
        let range = self.addresses.storage_at(address, name)?;
        if range.len() < size {
            return Err(Wrong::Text(addresses::fewer_bytes(name, size, range.len())));
        }
        Ok(Spot::At { ptr: range.start, size, kind, name: name.to_string(), step: None, held: None })
    }

    fn at_number_address(&self, address: u64, size: usize, kind: Kind, name: &str) -> Result<Spot, Wrong> {
        let range = self.addresses.storage_at(address, name)?;
        if range.len() < size {
            return Err(Wrong::Text(addresses::fewer_bytes(name, size, range.len())));
        }
        Ok(Spot::At { ptr: range.start, size, kind, name: name.to_string(), step: None, held: None })
    }

    fn number_at(&self, pointer: &Spot, size: usize) -> Result<Vec<addresses::RecordNumber>, Wrong> {
        let Kind::Pointer(p) = self.kind(pointer) else { unreachable!("it is a pointer") };
        Ok(self.addresses.addresses.numbers_at(p.get(self.bytes(pointer)?), size))
    }

    fn lasting(&self, p: &Spot, occurs: Option<u64>) -> Result<Spot, Wrong> {
        // A place of this statement is by its number in it, which is another place in the
        // next: the place at its address stays, as the storage of the program does not move. It can be gone.
        let Spot::Given { index, occurrence } = p else { return Ok(p.clone()) };
        let (kind, name) = (self.kind(p).clone(), self.name(p).to_string());
        match (occurrence, occurs) {
            // A table, whose elements are one after the other.
            (None, Some(count)) => {
                let (first, size) = self.located(*index, Some(1), false);
                let stride = match count {
                    0 | 1 => size as usize,
                    _ => self.located(*index, Some(2), false).0 as usize - first as usize,
                };
                let all = first as usize..first as usize + (count.max(1) as usize - 1) * stride + size as usize;
                Ok(Spot::At { ptr: first as usize, size: size as usize, kind, name, step: Some((stride, count, 1)), held: Some(self.addresses.addresses.hold(all)) })
            }
            _ => {
                let (ptr, size) = self.find(p)?;
                let held = Some(self.addresses.addresses.hold(ptr as usize..ptr as usize + size));
                Ok(Spot::At { ptr: ptr as usize, size, kind, name, step: None, held })
            }
        }
    }

    fn is_there(&self, p: &Spot) -> bool {
        match p {
            Spot::At { held: Some(number), .. } => self.addresses.addresses.is_there(*number),
            _ => true,
        }
    }

    fn part_of(&self, p: &Spot, offset: usize, size: usize, kind: Kind) -> Spot {
        match p {
            Spot::At { ptr, name, step, held, .. } => Spot::At { ptr: ptr + offset, size, kind, name: name.clone(), step: *step, held: *held },
            Spot::Given { .. } => unreachable!("only of a place at an address"),
        }
    }

    fn table(&self, p: &Spot, count: u64, size: usize, kind: Kind) -> Spot {
        match p {
            Spot::At { ptr, name, held, .. } => Spot::At { ptr: *ptr, size, kind, name: name.clone(), step: Some((size, count, 1)), held: *held },
            Spot::Given { .. } => unreachable!("only of a place at an address"),
        }
    }
}

/// EXEC SQL: statement `index` of [`Meta::sql`], with the function of the program which finds
/// where its places are, and what that gets.
///
/// # Safety
///
/// `locate` is the function of the program for this statement, and `env` what it gets. While the
/// statement is executed, the session and the answers of the description are borrowed here, and
/// the metadata and the storage of addresses are read; `locate` gets the context too, and the
/// functions of the runtime which it calls only read these, change other fields of the context
/// (numbers, frames), or end the run.
#[no_mangle]
pub unsafe extern "C" fn cbl_sql(ctx: *mut Ctx, index: u32, locate: SqlLocate, env: *const u8) {
    let (meta, addresses) = (&(*ctx).meta, &(*ctx).storage);
    let statement = &meta.sql[index as usize];
    let Some(d) = (*ctx).described.as_mut() else { unreachable!("the run needs a description, see `needs_description`") };
    let mut storage = Storage { meta, statement, ctx, locate, env, addresses };
    let spot = &mut |&index: &u32| Spot::Given { index, occurrence: None };
    let (cursor, area) = (statement.cursor.as_ref().map(|c| c.map(spot)), statement.area.map(spot));
    let program = sql::Program { source: statement.source as usize, cursor: cursor.as_ref(), declared: statement.declared.clone(), area: &area, uses: statement.uses };
    let with = sql::With { memory: &mut storage, description: &d.description, session: &mut d.sql, given: &mut d.answers, seen: None };
    let statement = statement.statement.map(spot);
    if let Err(w) = sql::execute(with, &program, &statement) {
        (*ctx).fail(&text_of(w));
    }
}

/// Whether the last statement ended so, for WHENEVER: as [`SQL_NOT_FOUND`] and the others.
#[no_mangle]
pub extern "C" fn cbl_sql_ended(ctx: &mut Ctx, outcome: u32) -> bool {
    let outcome = [SqlOutcome::NotFound, SqlOutcome::Error, SqlOutcome::Warning][outcome as usize];
    match ctx.described.as_ref().map(|d| d.sql.ended_if_known(outcome)) {
        Some(Ok(ended)) => ended,
        // WHENEVER SQLWARNING after a block which gave a longer text than its host variable holds.
        Some(Err(why)) => ctx.fail(&why),
        None => false,
    }
}

/// Whether a CALL of a program which is not there is one of the SQLLIB of Pro*COBOL: SQLADR,
/// SQLPRC, SQLPR2 and SQLNUL (Pro*COBOL Programmer's Guide 10.2, 11-10, 11-14, 11-15),
/// SQLGLM and SQLGLS (8-9, 8-16), and SQLROWIDGET (4-27).
///
/// # Safety
///
/// `ctx` is the context of the run, and the name is at `name`, `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_is_oracle_call(ctx: *mut Ctx, name: *const u8, len: u64) -> bool {
    cobaltite_description::sql::is_oracle_routine(&crate::programs::name_in(&mut *ctx, name, len))
}

fn oracle_prefix(text: &str, size: usize) -> &str {
    let mut end = text.len().min(size);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// An argument of [`cbl_oracle_call`]: where its item is, its length, its kind and its name.
#[derive(Clone, Copy)]
struct OracleArgument {
    ptr: *mut u8,
    len: u64,
    kind: u32,
    name: u32,
}

/// The bytes of an argument which the routine reads, by the accessor of all routines.
fn oracle_bytes(ctx: &mut Ctx, arg: OracleArgument) -> Vec<u8> {
    // SAFETY: the program gives where the item is and its size.
    match unsafe { ctx.undefined.argument_bytes(arg.ptr, arg.len as usize, ctx.text(arg.name), ctx.policy()) } {
        Ok(bytes) => bytes,
        Err(text) => ctx.fail(&text),
    }
}

fn oracle_number(ctx: &mut Ctx, arg: OracleArgument, what: &str) -> i128 {
    let bytes = oracle_bytes(ctx, arg);
    let kind = ctx.kind(arg.kind).clone();
    if !matches!(kind, Kind::Number(_)) {
        ctx.fail(&format!("CALL of SQLLIB: {what} is not a number"));
    }
    match statements::integer_of(&kind, &bytes, what) {
        Ok(n) => n,
        Err(text) => ctx.fail(&text),
    }
}

fn oracle_need(ctx: &mut Ctx, routine: &str, have: usize, n: usize) {
    if have != n {
        ctx.fail(&format!("CALL \"{routine}\" needs {n} arguments, not {have}"));
    }
}

fn oracle_put_number(ctx: &mut Ctx, arg: OracleArgument, n: i128, what: &str) {
    let OracleArgument { ptr, len, kind, .. } = arg;
    let kind = ctx.kind(kind).clone();
    ctx.undefined.defines(ptr, len);
    if let Err(text) = statements::put_integer(&kind, unsafe { bytes_mut(ptr, len) }, n, what) {
        ctx.fail(&text);
    }
}

fn oracle_put_bytes(ctx: &mut Ctx, arg: OracleArgument, bytes: &[u8], what: &str) {
    let OracleArgument { ptr, len, kind, .. } = arg;
    let kind = ctx.kind(kind).clone();
    if !matches!(kind, Kind::Text | Kind::RightText) {
        ctx.fail(&format!("CALL \"{what}\": argument is not PIC X"));
    }
    ctx.undefined.defines(ptr, len);
    if let Err(fault) = move_to(&kind, unsafe { bytes_mut(ptr, len) }, Source::Text(bytes)) {
        ctx.fault(fault);
    }
}

/// The two bits of an argument of [`cbl_oracle_call`] in `passing`, the `i`th at `2 * i`: OMITTED
/// or NULL, which pass a null address, and BY VALUE. Others are 0.
pub const ORACLE_OMITTED: u64 = 1;
pub const ORACLE_BY_VALUE: u64 = 2;

/// How an argument of [`cbl_oracle_call`] is passed, after its two bits.
#[derive(Clone, Copy, PartialEq)]
enum OraclePassing {
    Omitted,
    Value,
    Reference,
}

/// CALL of a routine of the SQLLIB of Pro*COBOL, after [`cbl_is_oracle_call`], as the
/// interpreter's `call_oracle`:
/// the arguments of the call are at `ptrs`, with `lens` bytes, the kinds `kinds` and the names `names`, `count` of
/// them, and how each is passed in two bits of `passing` ([`ORACLE_OMITTED`], [`ORACLE_BY_VALUE`];
/// those after the 32nd are passed BY REFERENCE or BY CONTENT). The program goes on after the call.
///
/// # Safety
///
/// `ptrs`, `lens`, `kinds` and `names` have `count` places each, as the program gives them; the place of
/// an argument which is OMITTED or NULL is null.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cbl_oracle_call(ctx: *mut Ctx, name: *const u8, len: u64, ptrs: *const *mut u8, lens: *const u64, kinds: *const u32, names: *const u32, count: u64, passing: u64) {
    let routine = crate::programs::name_in(&mut *ctx, name, len).to_uppercase();
    let how = |i: usize| match passing.checked_shr(2 * i as u32).unwrap_or(0) & 3 {
        ORACLE_OMITTED => OraclePassing::Omitted,
        ORACLE_BY_VALUE => OraclePassing::Value,
        _ => OraclePassing::Reference,
    };
    // The runtime context of SQLROWIDGET can be a null address (4-27), which NULL and OMITTED
    // pass; the other routines take no argument which is OMITTED, as in the interpreter.
    let all: Vec<(OraclePassing, OracleArgument)> = (0..count as usize).map(|i| (how(i), OracleArgument { ptr: *ptrs.add(i), len: *lens.add(i), kind: *kinds.add(i), name: *names.add(i) })).collect();
    let kept: Vec<(OraclePassing, OracleArgument)> = all.into_iter().filter(|(how, _)| routine == "SQLROWIDGET" || *how != OraclePassing::Omitted).collect();
    let passed: Vec<OraclePassing> = kept.iter().map(|(how, _)| *how).collect();
    let args: Vec<OracleArgument> = kept.into_iter().map(|(_, a)| a).collect();
    let ctx = &mut *ctx;
    let (message, last) = ctx.described.as_ref().map(|d| (d.sql.last_message.clone(), d.sql.last_statement.clone())).unwrap_or((None, None));
    if let Some(why) = ctx.described.as_ref().and_then(|d| d.sql.unknown.clone()).filter(|_| matches!(routine.as_str(), "SQLGLM" | "SQLGLS")) {
        ctx.fail(&format!("CALL \"{routine}\" gives what is not known, as it comes from {why}"));
    }
    match routine.as_str() {
        // "A call to SQLADR stores the address of BUFFER in ADDRESS."
        "SQLADR" => {
            oracle_need(ctx, &routine, args.len(), 2);
            let address = match ctx.address_at(args[0].ptr as usize, "BUFFER of SQLADR") {
                Ok(a) => a,
                Err(text) => ctx.fail(&text),
            };
            oracle_put_number(ctx, args[1], address as i128, "ADDRESS");
        }
        // The high-order bit of VALUE-TYPE is the NULL status (11-15).
        "SQLNUL" => {
            oracle_need(ctx, &routine, args.len(), 3);
            let bits = (oracle_number(ctx, args[0], "VALUE-TYPE") & 0xFFFF) as u16;
            oracle_put_number(ctx, args[1], i128::from(bits & 0x7FFF), "TYPE-CODE");
            oracle_put_number(ctx, args[2], i128::from(bits & 0x8000 != 0), "NULL-STATUS");
        }
        // The precision in the next-higher byte, the scale a signed byte in the low one; a scale
        // of -127 is of the datatypes of Table 11-4 on 11-15, which SQLPRC gives as zero.
        "SQLPRC" | "SQLPR2" => {
            oracle_need(ctx, &routine, args.len(), 3);
            let len = oracle_number(ctx, args[0], "LENGTH");
            let precision = (len >> 8) & 0xFF;
            let scale = i128::from((len & 0xFF) as u8 as i8);
            let (p, s) = if routine == "SQLPRC" && scale == -127 { (0, 0) } else { (precision, scale) };
            oracle_put_number(ctx, args[1], p, "PRECISION");
            oracle_put_number(ctx, args[2], s, "SCALE");
        }
        // The ROWID of the last row inserted, updated or selected in a runtime context, or NULL
        // for the default one (Pro*COBOL Programmer's Guide 10.2, 4-27).
        "SQLROWIDGET" => {
            oracle_need(ctx, &routine, args.len(), 2);
            // A null address, or 0 BY VALUE, for the default context: `oracle_context` of the interpreter.
            let context = match passed[0] {
                OraclePassing::Omitted => None,
                how => {
                    let data = oracle_bytes(ctx, args[0]);
                    let kind = ctx.kind(args[0].kind).clone();
                    let found = match how {
                        OraclePassing::Value => sql::default_context_in(&kind, &data).map(|()| None),
                        _ => sql::context_in(&kind, &data).map(Some),
                    };
                    match found {
                        Ok(c) => c,
                        Err(text) => ctx.fail(&text),
                    }
                }
            };
            if passed[1] == OraclePassing::Omitted {
                ctx.fail("CALL \"SQLROWIDGET\" needs a universal ROWID, not a null address (Pro*COBOL Programmer's Guide 10.2, 4-27)");
            }
            let data = oracle_bytes(ctx, args[1]);
            let kind = ctx.kind(args[1].kind).clone();
            let rowid = match sql::handle_in(&kind, &data, "the universal ROWID") {
                Ok(h) => h,
                Err(text) => ctx.fail(&text),
            };
            let done = match ctx.described.as_mut() {
                Some(d) => d.sql.rowid_get(context, rowid),
                None => Err("CALL \"SQLROWIDGET\" needs a description of the input".to_string()),
            };
            if let Err(text) = done {
                ctx.fail(&text);
            }
        }
        "SQLGLM" => {
            oracle_need(ctx, &routine, args.len(), 3);
            let max = oracle_number(ctx, args[1], "MAX-SIZE");
            let size = args[0].len as usize;
            let limit = if max < 0 { 0 } else { usize::try_from(max).unwrap_or(usize::MAX).min(size).min(512) };
            let message = message.unwrap_or_default();
            // MSG-TEXT is PIC X, checked before the message, as in the interpreter and Java.
            if !matches!(ctx.kind(args[0].kind), Kind::Text | Kind::RightText) {
                ctx.fail("CALL \"SQLGLM\": argument is not PIC X");
            }
            // In bytes of the character set of NLS_LANG, as SQLERRMC (`sql::message_start_in`).
            let made = ctx.described.as_ref().map(|d| sql::message_start_in(&d.description, &message, d.sql.last_message_chars.as_ref(), limit));
            let bytes = match made {
                Some(Ok(bytes)) => bytes,
                Some(Err(text)) => ctx.fail(&text),
                None => oracle_prefix(&message, limit).as_bytes().to_vec(),
            };
            oracle_put_bytes(ctx, args[0], &bytes, "SQLGLM");
            oracle_put_number(ctx, args[2], bytes.len() as i128, "MSG-LENGTH");
        }
        "SQLGLS" => {
            oracle_need(ctx, &routine, args.len(), 3);
            let stmlen_in = oracle_number(ctx, args[1], "STMLEN");
            let size = args[0].len as usize;
            let valid = matches!(ctx.kind(args[0].kind), Kind::Text | Kind::RightText) && stmlen_in >= 0 && (stmlen_in as usize) <= size;
            // SQLSTM is PIC X, checked before the text, as in the interpreter and Java.
            if !matches!(ctx.kind(args[0].kind), Kind::Text | Kind::RightText) {
                ctx.fail("CALL \"SQLGLS\": argument is not PIC X");
            }
            // The bytes which Pro*COBOL has for the text, with the codes of the source
            // (`sql::statement_start_in`).
            let (bytes, code) = match (valid, last) {
                (true, Some(last)) => {
                    let limit = stmlen_in as usize;
                    let made = ctx.described.as_ref().map(|d| sql::statement_start_in(&d.description, &last, limit));
                    let bytes = match made {
                        Some(Ok(bytes)) => bytes,
                        Some(Err(text)) => ctx.fail(&text),
                        None => ctx.fail("internal error: CALL \"SQLGLS\" after a statement, which needs a description of the input"),
                    };
                    (bytes, last.code)
                }
                _ => (Vec::new(), 0),
            };
            oracle_put_bytes(ctx, args[0], &bytes, "SQLGLS");
            oracle_put_number(ctx, args[1], bytes.len() as i128, "STMLEN");
            oracle_put_number(ctx, args[2], code as i128, "SQLFC");
        }
        _ => ctx.fail(&format!("CALL \"{runtime}\": not a routine of SQLLIB which is known", runtime = routine)),
    }
}

/// The outcomes of [`cbl_sql_ended`].
pub const SQL_NOT_FOUND: u32 = 0;
pub const SQL_ERROR: u32 = 1;
pub const SQL_WARNING: u32 = 2;

impl Ctx {
    /// As `cobaltite run`, a run of programs with EXEC CICS, EXEC DLI or EXEC SQL needs a description of the input,
    /// which has the answers: else it ends before the first program starts.
    pub(crate) fn needs_description(&mut self) {
        if let (None, Some((position, text))) = (&self.described, self.meta.needs.clone()) {
            self.position = position;
            self.fail(&text);
        }
    }
}

//! EXEC SQL, with `cobaltite_description::sql`, which the interpreter uses too. The code gives
//! with each statement a function which finds where a place of it is, when the statement uses
//! it, as the interpreter finds it only then ([`SqlLocate`]).

use cobaltite_description::sql::{self, Memory};
use cobaltite_runtime::pointer as addresses;
use cobaltite_runtime::sql::{AreasUse, Cursor, Occurrence, Sql, SqlArea, SqlOutcome};
use cobaltite_runtime::statements::{self, Wrong};
use cobaltite_runtime::{Decimal, Kind};
use serde::{Deserialize, Serialize};

use crate::described::text_of;
use crate::{bytes, bytes_mut, Ctx, Meta};

/// A statement, whose places are indexes into [`SqlMeta::places`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SqlMeta {
    /// Which source its program is of.
    pub source: u32,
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
    /// many there are, and which it is, from 1. `ptr` is where the first one is.
    At { ptr: usize, size: usize, kind: Kind, name: String, step: Option<(usize, u64, u64)> },
}

impl Occurrence for Spot {
    fn occurrence(&self, n: u64) -> Spot {
        match self {
            Spot::Given { index, .. } => Spot::Given { index: *index, occurrence: Some(n) },
            Spot::At { ptr, size, kind, name, step } => {
                let step = step.map(|(stride, count, _)| (stride, count, n));
                Spot::At { ptr: *ptr, size: *size, kind: kind.clone(), name: name.clone(), step }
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
    /// What [`SqlLocate`] puts at its last two pointers for place `index`.
    fn located(&self, index: u32, occurrence: Option<u64>, value: bool) -> (*mut u8, u64) {
        let (mut ptr, mut len) = (std::ptr::null_mut(), 0);
        // SAFETY: the function of the program for this statement, with what it gets.
        unsafe { (self.locate)(self.ctx, self.env, index, occurrence.is_some(), occurrence.unwrap_or(0), value, &mut ptr, &mut len) };
        (ptr, len)
    }

    /// Where a place is, as the interpreter's `range` finds it.
    fn find(&self, s: &Spot) -> Result<(*mut u8, usize), Wrong> {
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

    fn bytes(&self, p: &Spot) -> Result<&[u8], Wrong> {
        let (ptr, size) = self.find(p)?;
        // SAFETY: see `find`.
        Ok(unsafe { bytes(ptr, size as u64) })
    }

    fn bytes_mut(&mut self, p: &Spot) -> Result<&mut [u8], Wrong> {
        let (ptr, size) = self.find(p)?;
        // SAFETY: see `find`.
        Ok(unsafe { bytes_mut(ptr, size as u64) })
    }

    fn not_known(&mut self, p: &Spot, why: &str) -> Result<(), Wrong> {
        // A compiled program keeps no mark of what is not known, so that it could not tell the
        // program which looks at the place.
        Err(Wrong::Text(format!("not supported in a compiled program: {} would not be known, as it comes from {why}", self.name(p))))
    }

    fn hexadecimal(&self, p: &Spot) -> Result<Decimal, Wrong> {
        if let Spot::Given { index, occurrence } = p {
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
        Ok(Spot::At { ptr: range.start, size, kind, name: name.to_string(), step: None })
    }

    fn at_number_address(&self, address: u64, size: usize, kind: Kind, name: &str) -> Result<Spot, Wrong> {
        let range = self.addresses.storage_at(address, name)?;
        if range.len() < size {
            return Err(Wrong::Text(addresses::fewer_bytes(name, size, range.len())));
        }
        Ok(Spot::At { ptr: range.start, size, kind, name: name.to_string(), step: None })
    }

    fn part_of(&self, p: &Spot, offset: usize, size: usize, kind: Kind) -> Spot {
        match p {
            Spot::At { ptr, name, step, .. } => Spot::At { ptr: ptr + offset, size, kind, name: name.clone(), step: *step },
            Spot::Given { .. } => unreachable!("only of a place at an address"),
        }
    }

    fn table(&self, p: &Spot, count: u64, size: usize, kind: Kind) -> Spot {
        match p {
            Spot::At { ptr, name, .. } => Spot::At { ptr: *ptr, size, kind, name: name.clone(), step: Some((size, count, 1)) },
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
    ctx.described.as_ref().is_some_and(|d| d.sql.ended(outcome))
}

/// The outcomes of [`cbl_sql_ended`].
pub const SQL_NOT_FOUND: u32 = 0;
pub const SQL_ERROR: u32 = 1;
pub const SQL_WARNING: u32 = 2;

impl Ctx {
    /// As `cobaltite run`, a run of programs with EXEC SQL needs a description of the input,
    /// which has the answers: else it ends before the first program starts.
    pub(crate) fn needs_description(&mut self) {
        if let (None, Some((position, text))) = (&self.described, self.meta.sql_needs.clone()) {
            self.position = position;
            self.fail(&text);
        }
    }
}

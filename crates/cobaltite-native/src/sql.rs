//! EXEC SQL, with `cobaltite_description::sql`, which the interpreter uses too. The code gives
//! with each statement where the areas of its host variables are; which places in them they
//! are is in the metadata.

use cobaltite_description::sql::{self, Memory};
use cobaltite_runtime::pointer as addresses;
use cobaltite_runtime::sql::{AreasUse, Cursor, Occurrence, Sql, SqlArea, SqlOutcome};
use cobaltite_runtime::statements::{self, Wrong};
use cobaltite_runtime::{Decimal, Kind};
use serde::{Deserialize, Serialize};

use crate::described::text_of;
use crate::pointers::cbl_gone;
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
    pub places: Vec<SqlPlace>,
}

/// A place of a statement. The code gives where its area starts, and how long a parameter is.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SqlPlace {
    pub name: String,
    /// In [`Meta::kinds`].
    pub kind: u32,
    /// Where it is in its area, and how many bytes it has.
    pub offset: u64,
    pub size: u64,
    /// For one in a parameter: the name of the parameter.
    pub parameter: Option<String>,
    /// Its innermost subscript, which [`Occurrence`] changes: the bytes from one occurrence to
    /// the next, how many there are, and which it is, from 0.
    pub last: Option<(u64, u64, u64)>,
}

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
    /// Where the area of each place starts, and the length of a parameter.
    bases: Vec<(*mut u8, u64)>,
    addresses: &'a crate::pointers::Storage,
}

impl Storage<'_> {
    /// Where a place is, as the interpreter's `range` finds it.
    fn find(&self, s: &Spot) -> Result<(*mut u8, usize), Wrong> {
        match s {
            Spot::At { ptr, size, step: None, .. } => Ok((*ptr as *mut u8, *size)),
            Spot::At { ptr, size, name, step: Some((stride, count, n)), .. } => {
                let n = statements::occurrence(Some(*n as i128), *count, name)?;
                Ok(((ptr + n * stride) as *mut u8, *size))
            }
            Spot::Given { index, occurrence } => {
                let p = &self.statement.places[*index as usize];
                let (base, all) = self.bases[*index as usize];
                if let Some(parameter) = &p.parameter {
                    if base.is_null() {
                        return Err(Wrong::Text(statements::missing_parameter(parameter)));
                    }
                    if std::ptr::eq(base, &cbl_gone) {
                        return Err(Wrong::Text(addresses::storage_gone(parameter)));
                    }
                }
                let mut offset = p.offset;
                if let (Some(n), Some((stride, max, first))) = (occurrence, p.last) {
                    let n = statements::occurrence(Some(*n as i128), max, &p.name)? as u64;
                    offset = offset - first * stride + n * stride;
                }
                let last = offset + p.size;
                if p.parameter.is_some() && last > all {
                    return Err(Wrong::Text(statements::beyond_parameter(&p.name, last as usize, all as usize)));
                }
                // SAFETY: within its area, as the code gave it.
                Ok((unsafe { base.add(offset as usize) }, p.size as usize))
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

    fn hexadecimal(&self, p: &Spot) -> Result<Decimal, Wrong> {
        // Only one which an SQLDA describes: others are not compiled.
        Err(Wrong::Text(format!("not supported in compiled programs: {}, which is of hexadecimal floating point", self.name(p))))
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

/// EXEC SQL: statement `index` of [`Meta::sql`], with where the area of each of its places
/// starts, and for a parameter how many bytes it has; a null pointer for a parameter which the
/// program was not called with.
#[no_mangle]
pub unsafe extern "C" fn cbl_sql(ctx: &mut Ctx, index: u32, bases: *const *mut u8, lengths: *const u64) {
    let statement = &ctx.meta.sql[index as usize];
    let count = statement.places.len();
    let bases = (0..count).map(|i| (*bases.add(i), *lengths.add(i))).collect();
    let Some(d) = ctx.described.as_mut() else { unreachable!("the run needs a description, see `needs_description`") };
    let mut storage = Storage { meta: &ctx.meta, statement, bases, addresses: &ctx.storage };
    let spot = &mut |&index: &u32| Spot::Given { index, occurrence: None };
    let (cursor, area) = (statement.cursor.as_ref().map(|c| c.map(spot)), statement.area.map(spot));
    let program = sql::Program { source: statement.source as usize, cursor: cursor.as_ref(), declared: statement.declared.clone(), area: &area, uses: statement.uses };
    let with = sql::With { memory: &mut storage, description: &d.description, session: &mut d.sql, given: &mut d.answers, seen: None };
    let statement = statement.statement.map(spot);
    if let Err(w) = sql::execute(with, &program, &statement) {
        ctx.fail(&text_of(w));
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

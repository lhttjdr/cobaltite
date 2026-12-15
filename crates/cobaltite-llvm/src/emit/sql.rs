//! EXEC SQL: the runtime executes a statement with `cobaltite_description::sql`, as the
//! interpreter does. The code gives it where the area of each place of the statement is; which
//! place in the area it is, is in the metadata. The interpreter finds a place only when the
//! statement uses it, which can be after it set something, so only places which are where they
//! are whatever the program did are compiled: without subscripts other than literals, reference
//! modification or OCCURS DEPENDING ON.

use cobaltite_ir::{declared_uses, Area, AreasUse, Expression, Operation, Place, Program, SqlOutcome};
use cobaltite_native::sql::{SqlMeta, SqlPlace};
use cobaltite_runtime::sql::{Host, HostValue, Query};
use cobaltite_runtime::Kind;

use super::Gen;

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare void @cbl_sql(ptr, i32, ptr, ptr)
declare i1 @cbl_sql_ended(ptr, i32)
";

/// Why the run needs a description of the input, as `cobaltite run` tells it.
const NEEDS_DESCRIPTION: &str = "EXEC SQL is only executed with a description of the input, which has what it gives";

/// Why a place of a statement is not compiled, if it is not.
fn not_compiled(p: &Place) -> Option<&'static str> {
    if p.part.is_some() || p.cut.is_some() || p.slides.is_some() || p.subscripts.iter().any(|s| constant(&s.value).is_none()) {
        return Some("EXEC SQL with a host variable which is subscripted by an item, reference-modified or moved by OCCURS DEPENDING ON");
    }
    if p.subscripts.iter().any(|s| !(1..=s.max).contains(&constant(&s.value).unwrap_or(0))) {
        return Some("EXEC SQL with a subscript out of range");
    }
    match p.area {
        Area::Own | Area::Outer(_) | Area::External(_) | Area::Parameter(_) => None,
        _ => Some("EXEC SQL with a host variable which is where a pointer says, or a parameter of a program around the one of the statement"),
    }
}

/// The value of a subscript which is a literal.
fn constant(e: &Expression) -> Option<u64> {
    match e {
        Expression::Number(d) => d.to_integer().and_then(|n| u64::try_from(n).ok()),
        _ => None,
    }
}

/// Whether a host variable is of hexadecimal floating point, whose value the interpreter
/// evaluates by the rules of arithmetic of the program.
fn is_hexadecimal(h: &Host<Place>) -> bool {
    matches!(&h.value, HostValue::Item(p) if matches!(&*p.kind, Kind::Floating(f) if f.is_hexadecimal()))
}

/// The position of the first EXEC SQL statement, in the order in which `cobaltite run` finds
/// it, and its program.
pub(super) fn first_statement(programs: &[Program]) -> Option<(usize, &cobaltite_ir::Position)> {
    programs.iter().enumerate().find_map(|(i, p)| {
        let mut all = p.blocks.iter().flat_map(|b| &b.operations);
        all.find(|(o, _)| matches!(o, Operation::Sql(_))).map(|(_, position)| (i, position))
    })
}

impl Gen<'_> {
    /// Tells the runtime that the run needs a description of the input.
    pub(super) fn sql_needs(&mut self) {
        if let Some((i, position)) = first_statement(self.programs) {
            let position = self.t.position(position, &self.sources[i]);
            self.t.meta.sql_needs = Some((position, NEEDS_DESCRIPTION.to_string()));
        }
    }

    pub(super) fn sql(&mut self, s: &cobaltite_ir::Sql) {
        let programs = self.programs;
        let id = self.program;
        let p = &programs[id];
        let cursor = s.action.cursor().map(|c| &p.cursors[c]);
        let query_uses = match cursor.map(|c| &c.query) {
            Some(Query::Text { uses, .. }) if matches!(s.action, cobaltite_ir::SqlAction::Open { .. }) => &uses[..],
            _ => &[],
        };
        if s.uses.iter().chain(query_uses).any(is_hexadecimal) {
            return self.refuse("EXEC SQL with a host variable of hexadecimal floating point");
        }
        let mut places: Vec<Place> = Vec::new();
        let mut add = |p: &Place| {
            places.push(p.clone());
            places.len() as u32 - 1
        };
        let statement = s.map(&mut add);
        let cursor = cursor.map(|c| c.map(&mut add));
        let area = p.sql_area.map(&mut add);
        if let Some(why) = places.iter().find_map(not_compiled) {
            return self.refuse(why);
        }
        let declared = match s.action {
            cobaltite_ir::SqlAction::Open { cursor } => declared_uses(programs, id, cursor).map(|all| all.iter().map(|h| h.name.clone()).collect()),
            _ => None,
        };
        let mut meta = Vec::new();
        for p in &places {
            // The code gives where the item is, or where its parameter starts.
            let mut offset = if matches!(p.area, Area::Parameter(_)) { p.address as u64 } else { 0 };
            let mut last = None;
            for sub in &p.subscripts {
                let n = constant(&sub.value).expect("is a literal") - 1;
                offset += n * sub.stride as u64;
                last = Some((sub.stride as u64, sub.max, n));
            }
            let parameter = match p.area {
                Area::Parameter(n) => Some(programs[id].parameters[n].clone()),
                _ => None,
            };
            meta.push(SqlPlace { name: p.name.clone(), kind: self.t.kind(&p.kind), offset, size: p.size as u64, parameter, last });
        }
        let index = self.t.meta.sql.len();
        self.t.meta.sql.push(SqlMeta {
            source: p.source as u32,
            statement,
            cursor,
            declared,
            area,
            uses: AreasUse::of(programs.iter().map(|p| &p.sql_area)),
            places: meta,
        });
        let count = places.len();
        let (bases, lengths) = (self.alloca(&format!("[{} x ptr]", count.max(1))), self.alloca(&format!("[{} x i64]", count.max(1))));
        for (i, p) in places.iter().enumerate() {
            let (base, length) = match p.area {
                // The runtime ends the run if the program was called without it, when the
                // statement uses it, as the interpreter does.
                Area::Parameter(n) => {
                    let (ptr, len, _) = self.parameter_if_present(n);
                    (ptr, len)
                }
                _ => {
                    let start = Place { subscripts: Vec::new(), ..p.clone() };
                    (self.place(&start).ptr, "0".to_string())
                }
            };
            let (b, l) = (self.value(), self.value());
            self.line(format!("{b} = getelementptr [{count} x ptr], ptr {bases}, i64 0, i64 {i}"));
            self.line(format!("store ptr {base}, ptr {b}"));
            self.line(format!("{l} = getelementptr [{count} x i64], ptr {lengths}, i64 0, i64 {i}"));
            self.line(format!("store i64 {length}, ptr {l}"));
        }
        self.line(format!("call void @cbl_sql(ptr %ctx, i32 {index}, ptr {bases}, ptr {lengths})"));
    }

    /// Whether the last statement ended so, for WHENEVER.
    pub(super) fn sql_ended(&mut self, outcome: SqlOutcome) -> String {
        let n = match outcome {
            SqlOutcome::NotFound => cobaltite_native::sql::SQL_NOT_FOUND,
            SqlOutcome::Error => cobaltite_native::sql::SQL_ERROR,
            SqlOutcome::Warning => cobaltite_native::sql::SQL_WARNING,
        };
        self.call("i1", "cbl_sql_ended", &format!("ptr %ctx, i32 {n}"))
    }
}

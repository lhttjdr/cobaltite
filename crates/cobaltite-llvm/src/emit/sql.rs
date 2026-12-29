//! EXEC SQL: the runtime executes a statement with `cobaltite_description::sql`, as the
//! interpreter does. The interpreter finds a place only when the statement uses it, which can be
//! after it set something, such as the count of OCCURS DEPENDING ON before the item after the
//! table; so the code gives the runtime a function of its own for each statement, `@sql<n>`,
//! which finds where a place is when the runtime asks, with what this call of the program has (see
//! `cobaltite_native::sql::SqlLocate`).

use cobaltite_ir::arithmetic;
use cobaltite_ir::{declared_uses, AreasUse, BlockId, End, Operation, Place, Program, SqlOutcome};
use cobaltite_native::sql::{SqlMeta, SqlPlace};
use cobaltite_runtime::Kind;

use super::{numbers, Gen};

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare void @cbl_sql(ptr, i32, ptr, ptr)
declare i1 @cbl_sql_ended(ptr, i32)
declare zeroext i1 @cbl_is_oracle_call(ptr, ptr, i64)
declare void @cbl_oracle_call(ptr, ptr, i64, ptr, ptr, ptr, ptr, i64, i64)
";

/// Why the run needs a description of the input, as `cobaltite run` tells it.
const CICS_NEEDS: &str = "EXEC CICS is only executed with a description of the input, which has what it gives";
const DLI_NEEDS: &str = "EXEC DLI is only executed with a description of the input, which has what IMS gives";
const SQL_NEEDS: &str = "EXEC SQL is only executed with a description of the input, which has what it gives";

/// Whether a host variable is of hexadecimal floating point, whose value the interpreter
/// evaluates by the rules of arithmetic of the program.
fn is_hexadecimal(p: &Place) -> bool {
    matches!(&*p.kind, Kind::Floating(f) if f.is_hexadecimal())
}

/// The position of the first EXEC SQL statement, in the order in which `cobaltite run` finds
/// it, and its program.
pub(super) fn first_statement(programs: &[Program]) -> Option<(usize, &cobaltite_ir::Position)> {
    programs.iter().enumerate().find_map(|(i, p)| {
        let mut all = p.blocks.iter().flat_map(|b| &b.operations);
        all.find(|(o, _)| matches!(o, Operation::Sql(_))).map(|(_, position)| (i, position))
    })
}

/// The same of EXEC CICS and EXEC DLI, which come before EXEC SQL: of each program first EXEC CICS. With the text.
fn first_command(programs: &[Program]) -> Option<(usize, &cobaltite_ir::Position, &'static str)> {
    programs.iter().enumerate().find_map(|(i, p)| {
        let cics = p.blocks.iter().find(|b| matches!(b.end, End::Cics { .. })).map(|b| (i, &b.end_position, CICS_NEEDS));
        cics.or_else(|| p.blocks.iter().find(|b| matches!(b.end, End::Dli { .. })).map(|b| (i, &b.end_position, DLI_NEEDS)))
    })
}

impl Gen<'_> {
    /// Tells the runtime that the run needs a description of the input.
    pub(super) fn needs_description(&mut self) {
        let programs = self.programs;
        let first = first_command(programs).or_else(|| first_statement(programs).map(|(i, position)| (i, position, SQL_NEEDS)));
        if let Some((i, position, text)) = first {
            let position = self.t.position(position, &self.sources[i]);
            self.t.meta.needs = Some((position, text.to_string()));
        }
    }

    pub(super) fn sql(&mut self, s: &cobaltite_ir::Sql) {
        let programs = self.programs;
        let id = self.program;
        let p = &programs[id];
        let cursor = s.action.cursor().map(|c| &p.cursors[c]);
        let mut places: Vec<Place> = Vec::new();
        let mut add = |p: &Place| {
            places.push(p.clone());
            places.len() as u32 - 1
        };
        let statement = s.map(&mut add);
        let cursor = cursor.map(|c| c.map(&mut add));
        let area = p.sql_area.map(&mut add);
        let declared = match s.action {
            cobaltite_ir::SqlAction::Open { cursor } => declared_uses(programs, id, cursor).map(|all| all.iter().map(|h| h.name.clone()).collect()),
            _ => None,
        };
        let meta = places.iter().map(|p| SqlPlace { name: p.name.clone(), kind: self.t.kind(&p.kind) }).collect();
        let index = self.t.meta.sql.len();
        self.t.meta.sql.push(SqlMeta {
            source: p.source as u32,
            program: id as u32,
            statement,
            cursor,
            declared,
            area,
            uses: AreasUse::of(programs.iter().map(|p| &p.sql_area)),
            floating: numbers(arithmetic::floating_with(self.rules())),
            places: meta,
        });
        let env = self.call_env();
        self.sql_locators.push((index, places));
        self.line(format!("call void @cbl_sql(ptr %ctx, i32 {index}, ptr @sql{index}, ptr {env})"));
    }

    /// The function which finds where place `%which` of statement `index` is, when the runtime
    /// uses it: as `cobaltite_native::sql::SqlLocate` tells.
    pub(super) fn sql_locator(&mut self, index: usize, places: &[Place]) {
        self.body.clear();
        self.allocas.clear();
        self.next = 0;
        let mut cases = String::new();
        for (which, p) in places.iter().enumerate() {
            let label = format!("place{which}");
            let _ = std::fmt::Write::write_fmt(&mut cases, format_args!(" i32 {which}, label %{label}"));
            self.start(&label);
            if p.subscripts.is_empty() {
                // As `cobaltite_ir::occurrence`, the occurrence of a place without subscripts is the place.
                self.sql_found(p, None);
            } else {
                let (given, one) = (self.label(), self.label());
                self.line(format!("br i1 %occurs, label %{given}, label %{one}"));
                self.start(&one);
                self.sql_found(p, None);
                self.start(&given);
                let n = self.call("i32", "cbl_n_literal", &format!("ptr %ctx, i32 {}, i64 %occurrence, i64 0, i32 0", cobaltite_native::DECIMAL));
                self.sql_found(p, Some(&n));
            }
        }
        let start = self.env_entry();
        let _ = std::fmt::Write::write_fmt(
            &mut self.functions,
            format_args!(
                "define internal void @sql{index}(ptr %ctx, ptr %env, i32 %which, i1 %occurs, i64 %occurrence, i1 %value, ptr %ptr, ptr %len) {{\nentry:\n{}{start}  switch i32 %which, label %none [{cases} ]\nnone:\n  unreachable\n{}}}\n\n",
                self.allocas, self.body
            ),
        );
    }

    /// Puts where place `p` is and its length at `%ptr` and `%len`; or, for one of hexadecimal
    /// floating point if `%value`, its number as the arithmetic of the program evaluates it, as the
    /// interpreter's `evaluate` does, as a number of the runtime at `%len`.
    fn sql_found(&mut self, p: &Place, last: Option<&str>) {
        if is_hexadecimal(p) {
            let (value, place) = (self.label(), self.label());
            self.line(format!("br i1 %value, label %{value}, label %{place}"));
            self.start(&value);
            let at = self.place_with(p, last);
            let kind = self.t.kind(&p.kind);
            let name = self.text(&p.name);
            // As `evaluate` of an item in floating point.
            let ty = numbers(arithmetic::floating_with(self.rules()));
            let n = self.call("i32", "cbl_n_item", &format!("ptr %ctx, i32 {}, i32 {kind}, ptr {}, i64 {}, i32 {name}", ty, at.ptr, at.len));
            let h = self.call("i32", "cbl_n_decimal", &format!("ptr %ctx, i32 {n}"));
            let wide = self.value();
            self.line(format!("{wide} = zext i32 {h} to i64"));
            self.line(format!("store i64 {wide}, ptr %len"));
            self.line("ret void");
            self.start(&place);
        }
        let at = self.place_with(p, last);
        self.line(format!("store ptr {}, ptr %ptr", at.ptr));
        self.line(format!("store i64 {}, ptr %len", at.len));
        self.line("ret void");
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

    /// A CALL of a routine of the SQLLIB of Pro*COBOL which is not there: SQLADR, SQLPRC, SQLPR2
    /// and SQLNUL (G 11-10, 11-14, 11-15), SQLGLM and SQLGLS (8-9, 8-16), SQLROWIDGET (4-27). If it
    /// is one, it does it and goes on to `then`; if not, it goes on to `no`.
    pub(super) fn oracle_call(&mut self, name: &str, length: &str, arguments: &[cobaltite_ir::Argument], returning: Option<&cobaltite_ir::Returning>, then: BlockId) {
        let (yes, no) = (self.label(), self.label());
        let is = self.call("i1", "cbl_is_oracle_call", &format!("ptr %ctx, ptr {name}, i64 {length}"));
        self.line(format!("br i1 {is}, label %{yes}, label %{no}"));
        self.start(&yes);
        self.returning_from(name, length, returning);
        self.eib_outside(false, name, length, false, arguments);
        // The runtime context of SQLROWIDGET can be a null address (4-27), which NULL and OMITTED
        // pass, or 0 BY VALUE: the bits of `passing` tell which arguments are passed so, as
        // `cbl_oracle_call` reads them.
        let args: Vec<_> = arguments.iter().collect();
        let count = args.len();
        let passing: u64 = args
            .iter()
            .take(32)
            .enumerate()
            .map(|(i, a)| match a.passing {
                cobaltite_ir::Passing::Omitted => cobaltite_native::sql::ORACLE_OMITTED << (2 * i),
                cobaltite_ir::Passing::Value(_) => cobaltite_native::sql::ORACLE_BY_VALUE << (2 * i),
                _ => 0,
            })
            .sum();
        let (ptrs, lens, kinds, names) =
            (self.alloca(&format!("[{} x ptr]", count.max(1))), self.alloca(&format!("[{} x i64]", count.max(1))), self.alloca(&format!("[{} x i32]", count.max(1))), self.alloca(&format!("[{} x i32]", count.max(1))));
        for (i, a) in args.iter().enumerate() {
            // The item itself, not the rest of its storage which a called program can reach; a
            // null address for one which is OMITTED or NULL.
            let (ptr, len) = if matches!(a.passing, cobaltite_ir::Passing::Omitted) {
                ("null".to_string(), "0".to_string())
            } else {
                let address = self.place(&a.place);
                (address.ptr, address.len)
            };
            let kind = self.t.kind(&a.place.kind);
            let (ps, ls, ks) = (self.value(), self.value(), self.value());
            self.line(format!("{ps} = getelementptr [{} x ptr], ptr {ptrs}, i64 0, i64 {i}", count.max(1)));
            self.line(format!("store ptr {ptr}, ptr {ps}"));
            self.line(format!("{ls} = getelementptr [{} x i64], ptr {lens}, i64 0, i64 {i}", count.max(1)));
            self.line(format!("store i64 {len}, ptr {ls}"));
            self.line(format!("{ks} = getelementptr [{} x i32], ptr {kinds}, i64 0, i64 {i}", count.max(1)));
            self.line(format!("store i32 {kind}, ptr {ks}"));
            let (text, ns) = (self.text(&a.place.name), self.value());
            self.line(format!("{ns} = getelementptr [{} x i32], ptr {names}, i64 0, i64 {i}", count.max(1)));
            self.line(format!("store i32 {text}, ptr {ns}"));
        }
        self.line(format!("call void @cbl_oracle_call(ptr %ctx, ptr {name}, i64 {length}, ptr {ptrs}, ptr {lens}, ptr {kinds}, ptr {names}, i64 {count}, i64 {})", passing as i64));
        let then = self.to(then);
        self.line(format!("br label %{then}"));
        self.start(&no);
    }
}

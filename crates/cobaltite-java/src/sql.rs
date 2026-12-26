//! EXEC SQL. What a statement does is in `CobolSql`, which has the rules of
//! `cobaltite_description::sql` in Java, method for method: the answers of a description of the
//! input, as `cobaltite run` gives them. The tests of the interpreter run in Java as well and keep
//! the two the same (crates/cobaltite-java/tests/sql.rs).
//!
//! The statement is a constant of the class: `cobaltite_runtime::sql::Sql` with its places as
//! numbers, in the JSON which serde makes of it, and the kind of each place. Where it is executed,
//! `CobolSql` gets a function which gives the `Cobol.Area` of a place when it uses it, as the
//! interpreter finds a place only then. The records of the places are areas for that (`areas.rs`).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{declared_uses_among, AreasUse, Condition, End, Expression, Place, Sql, SqlAction, SqlOutcome, Subscript};
use cobaltite_rules::oracle::Picx;
use cobaltite_runtime::sql::{Cursor, ExternalType, HostValue, SqlArea};
use cobaltite_runtime::{Decimal, Kind};
use cobaltite_semantics::ItemId;
use serde::Serialize;

use crate::syntax::{position, Result};
use crate::texts::quoted;
use crate::{key, Translator};

/// What `CobolSql.statement` reads: as `cobaltite_description::sql::Program` and the statement.
#[derive(Serialize)]
struct Statement<'a> {
    /// Which source its program is of, by the order of the sources which are translated.
    source: usize,
    statement: Sql2,
    cursor: Option<Cursor<u32>>,
    declared: Option<Vec<String>>,
    area: SqlArea<u32>,
    uses: AreasUse,
    places: Vec<PlaceOf<'a>>,
}

type Sql2 = cobaltite_runtime::sql::Sql<u32>;

#[derive(Serialize)]
struct PlaceOf<'a> {
    name: &'a str,
    kind: &'a Kind,
}

/// The host tables of a static block of PL/SQL of which an element that can be empty is an argument of a call which may not run
/// (docs/translation/java.md, T0686). The block of dynamic SQL is not known here. A number, a RAW of a fixed length and a CHARF are never empty.
fn elements_which_may_become_null(s: &Sql) -> Vec<&str> {
    let Some(oracle) = &s.oracle else { return Vec::new() };
    let mut words = s.text.split_whitespace();
    if !words.next().is_some_and(|w| w.eq_ignore_ascii_case("EXECUTE")) || !words.next().is_some_and(|w| w.eq_ignore_ascii_case("BEGIN") || w.eq_ignore_ascii_case("DECLARE")) {
        return Vec::new();
    }
    let found = crate::plsql::elements_of_calls_which_may_not_run(&s.text);
    let mut names: Vec<&str> = Vec::new();
    for h in s.uses.iter().filter(|h| h.occurs.is_some()) {
        let empty = match (&h.external, &h.value) {
            (Some(e), _) => matches!(
                e.kind,
                ExternalType::Varraw | ExternalType::LongVarraw | ExternalType::Varchar | ExternalType::LongVarchar | ExternalType::Varchar2 | ExternalType::String | ExternalType::CharZ
            ),
            (None, HostValue::Varying { .. }) => true,
            (None, HostValue::Item(p)) => oracle.picx == Picx::Varchar2 && !matches!(*p.kind, Kind::Number(_) | Kind::Floating(_) | Kind::Pointer(_) | Kind::Object),
        };
        let name = h.name.trim_start_matches(':');
        if empty && !names.contains(&name) && found.iter().any(|f| f.eq_ignore_ascii_case(name)) {
            names.push(name);
        }
    }
    names
}

/// The records which have the places of the EXEC SQL statements of a program: `CobolSql` reads
/// and sets their bytes.
pub(crate) fn sql_records(program: &crate::nest::Program, ir: &cobaltite_ir::Program) -> Vec<ItemId> {
    let mut items = Vec::new();
    for (o, _) in ir.blocks.iter().flat_map(|b| &b.operations) {
        if let cobaltite_ir::Operation::Sql(s) = o {
            s.map(&mut |p: &Place| items.extend(p.item));
        }
    }
    for c in &ir.cursors {
        c.map(&mut |p: &Place| items.extend(p.item));
    }
    ir.sql_area.map(&mut |p: &Place| items.extend(p.item));
    // The arguments of the routines of SQLLIB, which `CobolSql.sqllib` reads and sets.
    for b in &ir.blocks {
        if let End::Call { program: cobaltite_ir::Operand::Text(name), arguments, .. } = &b.end {
            if sqllib_routine(ir, name).is_some() {
                items.extend(arguments.iter().filter_map(|a| a.place.item));
            }
        }
    }
    let root = |mut item: ItemId| {
        while let Some(p) = program.items[item].parent {
            item = p;
        }
        item
    };
    let mut out: Vec<ItemId> = items.into_iter().map(root).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The routine of the SQLLIB of Pro*COBOL which a CALL of this name is, as `call_oracle` of the
/// interpreter finds it: SQLADR, SQLPRC, SQLPR2 and SQLNUL (Pro*COBOL Programmer's Guide 10.2,
/// 11-10, 11-14, 11-15), SQLGLM and SQLGLS (8-9, 8-16), SQLROWIDGET (4-27), only in a program of Pro*COBOL.
pub(crate) fn sqllib_routine(ir: &cobaltite_ir::Program, name: &[u8]) -> Option<String> {
    sqllib_named(ir, &crate::encoded::literal_name(ir, name).ok()?)
}

/// The same for a name read in the encoding of the source.
pub(crate) fn sqllib_named(ir: &cobaltite_ir::Program, name: &str) -> Option<String> {
    let routine = name.to_uppercase();
    let is_one = ["SQLADR", "SQLPRC", "SQLPR2", "SQLNUL", "SQLGLM", "SQLGLS", "SQLROWIDGET"].contains(&routine.as_str());
    (ir.oracle.is_some() && is_one).then_some(routine)
}

/// What `CobolSql.routine` reads: the arguments of a CALL of SQLLIB.
#[derive(Serialize)]
struct Routine<'a> {
    places: Vec<PlaceOf<'a>>,
}

impl<'a> Translator<'a> {
    /// A CALL of a routine of SQLLIB: its arguments, as the places of a statement, and for SQLADR
    /// the address of the first one.
    pub(crate) fn sqllib(&mut self, routine: &str, arguments: &'a [cobaltite_ir::Argument]) -> Result<()> {
        // 0 BY VALUE for the default runtime context (Pro*COBOL Programmer's Guide 10.2, 4-27),
        // which the interpreter and compiled programs take: `CobolSql.sqllib` is not told how an
        // argument is passed yet.
        if routine == "SQLROWIDGET" && arguments.first().is_some_and(|a| matches!(a.passing, cobaltite_ir::Passing::Value(_))) {
            return self.no("CALL \"SQLROWIDGET\" with the runtime context BY VALUE, 0 for the default one (Pro*COBOL Programmer's Guide 10.2, 4-27)");
        }
        let given: Vec<&cobaltite_ir::Argument> = arguments.iter().filter(|a| !matches!(a.passing, cobaltite_ir::Passing::Omitted)).collect();
        let places = given.iter().map(|a| PlaceOf { name: &a.place.name, kind: &a.place.kind }).collect();
        let json = serde_json::to_string(&Routine { places }).expect("it is made of what serde writes");
        let name = format!("SQLLIB_{}", self.sql_statements.len() + 1);
        self.sql_statements.push(format!("    /** CALL \"{routine}\" */\n    private static final CobolSql.Routine {name} = CobolSql.routine({});", quoted(json.as_bytes())));
        let address = match given.first() {
            Some(a) if routine == "SQLADR" => self.pointer_value(&cobaltite_ir::Address::Of(a.place.clone()))?,
            _ => "0L".into(),
        };
        let outer = self.sql_indices.take();
        self.sql_indices = Some(Vec::new());
        let cases: Vec<String> = given
            .iter()
            .enumerate()
            .map(|(which, a)| {
                let place = self.sql_place(&a.place);
                place.map(|p| format!("case {which} -> {p};"))
            })
            .collect::<Result<Vec<String>>>()?;
        let captured = self.sql_indices.take().unwrap_or_default();
        self.sql_indices = outer;
        for (local, expr) in &captured {
            self.method.line(format!("final int {local} = {expr};"));
        }
        self.method.open(&format!("CobolSql.sqllib({}, {name}, {address}, (which, occurrence) -> switch (which)", quoted(routine.as_bytes())));
        for c in cases {
            self.method.line(c);
        }
        self.method.line("default -> CobolSql.noPlace(which);");
        self.method.close(");");
        Ok(())
    }

    /// EXEC SQL: what it executes, if anything, and then what WHENEVER does for it. Each condition
    /// of WHENEVER is a branch which the IR ends the block of the statement with, whose `yes` is
    /// a block of this statement with the action, or the paragraph of GO TO.
    pub(crate) fn exec_sql(&mut self, s: &Rc<Tree>) -> Result<()> {
        for o in self.operations(s) {
            self.operation(o, s)?;
        }
        let at = key(&position(s));
        let ends = self.ends.get(&at).cloned().unwrap_or_default();
        for end in ends {
            let End::Branch { condition: Condition::Sql(outcome), yes, .. } = end else { continue };
            let ir = self.ir;
            let action = &ir.blocks[*yes];
            let is_own = key(&action.end_position) == at && action.operations.is_empty();
            let ended = self.sql_ended(*outcome);
            // GO TO: `yes` is the first block of a paragraph.
            if let Some(to) = ir.procedure_starts.iter().position(|&b| b == *yes) {
                let from = self.method.unit;
                let target = self.span(to).0;
                self.method.open(&format!("if ({ended})"));
                if target == from {
                    self.method.restarts = true;
                    self.method.line("continue restart;");
                } else {
                    let is_next = target > from && self.units[from + 1..target].iter().all(|u| u.is_empty);
                    if is_next && !self.comes_back(from..target) {
                        self.return_from_unit();
                    } else if self.ends_there(target) {
                        self.method.line(format!("{}();", self.units[target].method));
                    } else {
                        self.method.line(format!("return Paragraph.{};", self.units[target].constant));
                    }
                }
                self.method.close("");
                continue;
            }
            if matches!(action.end, End::Call { .. }) && is_own {
                self.method.open(&format!("if ({ended})"));
                self.call_action(action, &action.end)?;
                self.method.close("");
                continue;
            }
            let code = match &action.end {
                End::Perform { last, .. } if is_own => {
                    let (first, last) = self.span(*last);
                    let is_one = self.units[first..=last].iter().filter(|u| !u.is_empty).count() <= 1;
                    if !is_one && !self.ranges.iter().any(|r| r.1 == (first, last)) && !self.units[first..=last].iter().any(|u| u.jumps) {
                        return self.no("WHENEVER ... DO PERFORM of a section with several paragraphs");
                    }
                    self.call((first, last))
                }
                End::Stop if is_own => None,
                _ => return self.no("WHENEVER ... GO TO a block which is not a paragraph"),
            };
            self.method.open(&format!("if ({ended})"));
            match code {
                Some(c) => self.method.line(c),
                None if matches!(action.end, End::Stop) => {
                    self.end_run();
                }
                None => self.method.line("// It performs nothing."),
            }
            self.method.close("");
        }
        Ok(())
    }

    /// An EXEC SQL statement.
    pub(crate) fn sql(&mut self, s: &'a Sql) -> Result<()> {
        let ir = self.ir;
        let mut places: Vec<Place> = Vec::new();
        let mut add = |p: &Place| {
            places.push(p.clone());
            places.len() as u32 - 1
        };
        let statement = s.map(&mut add);
        for name in elements_which_may_become_null(s) {
            self.note(format!(
                "an element of {name} is an argument of a call which may not run: if its parameter is OUT, the call does not run and the element is empty, \
                 it comes back as NULL at a database, where `cobaltite run` leaves it empty (RAW, and texts at JA16SJIS)"
            ));
        }
        let cursor = s.action.cursor().map(|c| ir.cursors[c].map(&mut add));
        let area = ir.sql_area.map(&mut add);
        let declared = match s.action {
            SqlAction::Open { cursor } => self.declared(cursor),
            _ => None,
        };
        let all = places.iter().map(|p| PlaceOf { name: &p.name, kind: &p.kind }).collect();
        let uses = AreasUse::of(self.world.all.iter().map(|(_, l)| &l.sql_area));
        let json = serde_json::to_string(&Statement { source: self.world.models[self.id], statement, cursor, declared, area, uses, places: all }).expect("it is made of what serde writes");
        let name = format!("SQL_{}", self.sql_statements.len() + 1);
        self.sql_statements.push(format!("    /** EXEC SQL {} */\n    private static final CobolSql.Statement {name} = CobolSql.statement({});", cobaltite_rules::password::in_statement(&s.text).replace("*/", "* /"), quoted(json.as_bytes())));
        let outer = self.sql_indices.take();
        self.sql_indices = Some(Vec::new());
        let cases: Vec<String> = places
            .iter()
            .enumerate()
            .map(|(which, p)| {
                let place = self.sql_place(p);
                place.map(|code| format!("case {which} -> {code};"))
            })
            .collect::<Result<Vec<String>>>()?;
        let captured = self.sql_indices.take().unwrap_or_default();
        self.sql_indices = outer;
        for (local, expr) in &captured {
            self.method.line(format!("final int {local} = {expr};"));
        }
        self.method.open(&format!("CobolSql.execute({name}, (which, occurrence) -> switch (which)"));
        for c in cases {
            self.method.line(c);
        }
        self.method.line("default -> CobolSql.noPlace(which);");
        self.method.close(");");
        Ok(())
    }

    /// The area of a place: as it is written for occurrence 0, else with `occurrence` as its last
    /// subscript, which is checked as the interpreter checks it.
    fn sql_place(&mut self, p: &Place) -> Result<String> {
        let Some(item) = p.item else { return Ok(format!("CobolSql.unavailable({})", quoted(p.name.as_bytes()))) };
        let written = self.area_of(item, p)?;
        let Some(last) = p.subscripts.last() else { return Ok(written) };
        let mut first = p.clone();
        let one = Subscript { value: Expression::Number(Decimal::new(1, 0)), max: last.max, stride: last.stride };
        *first.subscripts.last_mut().expect("it has one") = one;
        let first = self.area_of(item, &first)?;
        let name = quoted(p.name.as_bytes());
        Ok(format!("occurrence == 0 ? {written} : CobolSql.occurrence({first}, occurrence, {}, {}, {name})", last.stride, last.max))
    }

    /// The host variables of the query of a cursor which an OPEN opens, where it is declared,
    /// as `cobaltite_ir::declared_uses` finds them among the programs of the source.
    fn declared(&self, cursor: usize) -> Option<Vec<String>> {
        let world = self.world;
        let model = world.models[self.id];
        let source = world.all.iter().enumerate().filter(move |(i, _)| world.models[*i] == model).map(|(_, (_, l))| *l);
        declared_uses_among(source, self.ir, cursor).map(|all| all.iter().map(|h| h.name.clone()).collect())
    }

    /// WHENEVER: whether the last statement ended so, as the interpreter asks it.
    pub(crate) fn sql_ended(&self, outcome: SqlOutcome) -> String {
        let name = match outcome {
            SqlOutcome::NotFound => "NOT_FOUND",
            SqlOutcome::Error => "ERROR",
            SqlOutcome::Warning => "WARNING",
        };
        format!("CobolSql.ended(CobolSql.Outcome.{name})")
    }
}


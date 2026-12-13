//! EXEC SQL. What a statement does is not looked at, only its text, and which
//! host variables it uses and sets.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::Decimal;
use cobaltite_semantics::flow::{StepId, StepKind};
use cobaltite_semantics::{Definition, ItemId, NotUnderstood, Target};

use crate::lower::Lowerer;
use crate::operands::unquoted;
use crate::statements::{part, Context};
use crate::syntax::{error, nodes, parts, text_of, unsupported, upper, Part, Result};
use crate::*;

#[derive(Clone, Debug)]
pub struct Sql {
    /// As it is written, without EXEC SQL, and with single spaces.
    pub text: String,
    pub action: SqlAction,
    /// What it uses. Not the text of a dynamic statement, nor what is in the
    /// declaration of a cursor.
    pub uses: Vec<Host>,
    /// What it puts a row into.
    pub into: Vec<Host>,
    /// Its step in the flow of the program, see [`cobaltite_semantics::Flow`].
    pub step: StepId,
}

#[derive(Clone, Debug)]
pub enum SqlAction {
    /// What is written.
    Execute,
    /// CALL, which can set the host variables it is given.
    Call,
    Prepare { name: String, from: SqlText },
    ExecutePrepared { name: String },
    ExecuteImmediate { from: SqlText },
    /// An index into [`Program::cursors`]; so in the next ones.
    Open { cursor: usize },
    /// The next row.
    Fetch { cursor: usize },
    Close { cursor: usize },
}

/// Where the text of a dynamic statement is.
#[derive(Clone, Debug)]
pub enum SqlText {
    Literal(String),
    Host(Host),
}

/// A host variable.
#[derive(Clone, Debug)]
pub struct Host {
    /// As it is written, with the colon.
    pub name: String,
    pub value: HostValue,
    /// Is negative for NULL.
    pub indicator: Option<Place>,
}

#[derive(Clone, Debug)]
pub enum HostValue {
    Item(Place),
    /// VARCHAR: a group of two items, for the length and the text.
    Varying { length: Place, text: Place },
}

/// DECLARE CURSOR
#[derive(Clone, Debug)]
pub struct Cursor {
    pub name: String,
    pub query: Query,
    /// WITH HOLD: COMMIT does not close it.
    pub holds: bool,
}

#[derive(Clone, Debug)]
pub enum Query {
    /// What is used by it gets its value when the cursor is opened.
    Text { text: String, uses: Vec<Host> },
    /// The name of a prepared statement.
    Prepared(String),
}

/// The SQL communications area of a program, as far as it has one.
#[derive(Clone, Debug, Default)]
pub struct SqlArea {
    pub code: Option<Place>,
    /// SQLSTATE
    pub state: Option<Place>,
    /// SQLERRD(3), the number of rows.
    pub count: Option<Place>,
    /// SQLERRML and SQLERRMC
    pub message: Option<(Place, Place)>,
    /// SQLWARN
    pub warnings: Option<Place>,
    /// The program has these names in it, so they have to be right. It can be
    /// for the area of another one.
    pub uses_state: bool,
    pub uses_count: bool,
}

/// How a statement ended, for WHENEVER.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqlOutcome {
    NotFound,
    Error,
    Warning,
}

const OUTCOMES: [(&str, SqlOutcome); 3] =
    [("NOT FOUND", SqlOutcome::NotFound), ("SQLERROR", SqlOutcome::Error), ("SQLWARNING", SqlOutcome::Warning)];

/// Where WHENEVER goes to after a statement.
pub(crate) type Whenever = Vec<(SqlOutcome, Rc<Tree>)>;

/// Those for each statement: WHENEVER is for all which are after it in the
/// source, up to the next one for the same outcome.
pub(crate) fn whenever(node: &Rc<Tree>, now: &mut Whenever, out: &mut HashMap<*const Tree, Whenever>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            "sourceUnit" => {}
            "execSQLStatement" => match c.descendant(&["sqlStatement", "wheneverStatement"]) {
                Some(w) => {
                    let text = upper(&w);
                    let condition = text.trim_start_matches("WHENEVER").trim_start();
                    let Some((_, outcome)) = OUTCOMES.iter().find(|(name, _)| condition.starts_with(name)) else { continue };
                    now.retain(|(o, _)| o != outcome);
                    now.extend(w.child_named("hostLabel").map(|label| (*outcome, label)));
                }
                None => {
                    out.insert(Rc::as_ptr(&c), now.clone());
                }
            },
            _ => whenever(&c, now, out),
        }
    }
}

/// Whether SQL which the grammar does not know can stay as it is. It cannot if
/// it may have a host variable, or be the kind of the statement.
pub(crate) fn is_only_text(n: &NotUnderstood) -> bool {
    let is_in = |name: &str| n.within.is_node_named(name) || n.within.ancestor(name).is_some();
    let has_targets = ["into", "fetchInto", "executeInto", "valuesInto", "hostAssignment"];
    let is_kind = ["execSQLStatement", "sqlStatement"].iter().any(|k| n.within.is_node_named(k));
    is_in("sqlStatement") && !is_kind && !has_targets.iter().any(|t| n.within.is_node_named(t)) && !n.tokens.iter().any(|t| t.text().starts_with(':'))
}

/// The statement in EXEC SQL, with its kind.
fn statement(exec: &Rc<Tree>) -> Result<Rc<Tree>> {
    exec.child_named("sqlStatement").and_then(|s| nodes(&s).into_iter().next()).map_or_else(|| unsupported(exec), Ok)
}

fn has_below(node: &Rc<Tree>, name: &str) -> bool {
    node.children().iter().any(|c| c.is_node_named(name) || has_below(c, name))
}

impl Lowerer<'_> {
    pub fn sql(&mut self, exec: &Rc<Tree>, context: Context) -> Result<()> {
        let s = statement(exec)?;
        // These only tell something to the precompiler.
        let is_declaration = ["wheneverStatement", "declareCursorStatement", "declareTableStatement", "declareSectionStatement"];
        if is_declaration.iter().any(|n| s.is_node_named(n)) {
            return Ok(());
        }
        if ["descriptorName", "insertRows"].iter().any(|n| has_below(&s, n)) {
            return unsupported(&s);
        }
        let action = match s.name().unwrap_or_default() {
            "describeStatement" | "associateLocatorsStatement" | "allocateCursorStatement" | "includeStatement" => return unsupported(&s),
            "callStatement" => SqlAction::Call,
            "prepareStatement" => SqlAction::Prepare { name: upper(&*part(&s, "identifier")?), from: self.dynamic(&s, "FROM")? },
            "executeStatement" => SqlAction::ExecutePrepared { name: upper(&*part(&s, "identifier")?) },
            "executeImmediateStatement" => SqlAction::ExecuteImmediate { from: self.dynamic(&s, "IMMEDIATE")? },
            "openStatement" => SqlAction::Open { cursor: self.cursor(&s)? },
            "closeStatement" => SqlAction::Close { cursor: self.cursor(&s)? },
            "fetchStatement" => {
                let orientation = s.child_named("fetchOrientation").is_some_and(|o| upper(&o) != "NEXT");
                if orientation || s.has_child("rowsetClause") || s.has_child("fetchFor") {
                    return unsupported(&s);
                }
                SqlAction::Fetch { cursor: self.cursor(&s)? }
            }
            _ => SqlAction::Execute,
        };
        let (mut uses, mut into) = (Vec::new(), Vec::new());
        self.hosts(&s, false, &mut uses, &mut into)?;
        if let SqlAction::Prepare { from: SqlText::Host(h), .. } | SqlAction::ExecuteImmediate { from: SqlText::Host(h) } = &action {
            uses.retain(|u| u.name != h.name);
        }
        let is_this = |k: &StepKind| matches!(k, StepKind::Statement(s) if s.child_named("execSQLStatement").is_some_and(|e| Rc::ptr_eq(&e, exec)));
        let Some(step) = self.program.flow.steps.iter().position(|s| is_this(&s.kind)) else {
            return error(exec, "the flow of the program does not have this statement");
        };
        self.add(Operation::Sql(Box::new(Sql { text: text_of(&s), action, uses, into, step })), exec);
        for (outcome, label) in self.whenever.get(&Rc::as_ptr(exec)).cloned().unwrap_or_default() {
            let Some(Definition::Procedure(to)) = self.definition(&label)? else { return unsupported(&label) };
            if self.declarative_of(Some(to)) != self.declarative_of(context.procedure) {
                return error(exec, "not supported: WHENEVER which goes into a section of the DECLARATIVES, or out of it");
            }
            let next = self.block();
            self.end(End::Branch { condition: Condition::Sql(outcome), yes: self.starts[to], no: next }, exec, next);
        }
        Ok(())
    }

    /// The text after a word in PREPARE or EXECUTE IMMEDIATE.
    fn dynamic(&self, s: &Rc<Tree>, after: &str) -> Result<SqlText> {
        let all = parts(s);
        let from = all.iter().skip_while(|p| !matches!(p, Part::Word(w) if w == after)).skip(1).collect::<Vec<_>>();
        let [Part::Node(n)] = from.as_slice() else { return unsupported(s) };
        match n.name().unwrap_or_default() {
            "hostParameterSpecification" => {
                let (name, item) = self.host_item(&part(n, "hostParameterName")?)?;
                let value = match self.varchar(&name, item)? {
                    Some(v) => v,
                    None => {
                        let place = self.place_in(Some(item), &name, Vec::new())?;
                        if !matches!(&*place.kind, Kind::Text | Kind::RightText) {
                            return error(n, format!("{} cannot have the text of a statement", place.name));
                        }
                        HostValue::Item(place)
                    }
                };
                Ok(SqlText::Host(Host { name: host_name(n), value, indicator: None }))
            }
            "stringLiteral" => unquoted(&text_of(n)).flatten().map_or_else(|| unsupported(n), |t| Ok(SqlText::Literal(t))),
            _ => unsupported(n),
        }
    }

    fn cursor(&self, s: &Rc<Tree>) -> Result<usize> {
        let name = part(s, "cursorName")?;
        let found = self.cursors.iter().position(|c| c.name == upper(&name));
        found.map_or_else(|| error(&name, format!("there is no DECLARE for the cursor {} in this program", upper(&name))), Ok)
    }

    /// The declarations can be anywhere in the program.
    pub fn declared_cursors(&mut self, node: &Rc<Tree>) {
        for c in node.children() {
            match c.name().unwrap_or_default() {
                "sourceUnit" => {}
                "execSQLStatement" => {
                    if let Some(d) = c.descendant(&["sqlStatement", "declareCursorStatement"]) {
                        match self.declared_cursor(&d) {
                            Ok(cursor) => self.cursors.push(cursor),
                            Err(e) => self.fail(e),
                        }
                    }
                }
                _ => self.declared_cursors(&c),
            }
        }
    }

    fn declared_cursor(&self, d: &Rc<Tree>) -> Result<Cursor> {
        let name = upper(&*part(d, "cursorName")?);
        if self.cursors.iter().any(|c| c.name == name) {
            return error(d, format!("the cursor {name} is declared twice"));
        }
        let query = part(d, "queryExpression")?;
        let holds = d.child_named("holdability").is_some_and(|h| upper(&h) == "WITH HOLD");
        let query = match query.child_named("statementName") {
            Some(s) => Query::Prepared(upper(&s)),
            None => {
                let (mut uses, mut into) = (Vec::new(), Vec::new());
                self.hosts(&query, false, &mut uses, &mut into)?;
                Query::Text { text: text_of(&query), uses }
            }
        };
        Ok(Cursor { name, query, holds })
    }

    // -- host variables ------------------------------------------------------

    /// `is_target`: those in the node get a value.
    fn hosts(&self, node: &Rc<Tree>, is_target: bool, uses: &mut Vec<Host>, into: &mut Vec<Host>) -> Result<()> {
        for c in node.children().into_iter().filter(|c| c.is_node()) {
            match c.name().unwrap_or_default() {
                "hostParameterSpecification" | "hostParameterName" => {
                    let all = self.host(&c)?;
                    // In `SET :A = :B` only the first one is set.
                    let is_first = || std::ptr::eq(&*nodes(node)[0], &*c);
                    let is_assigned = ["hostAssignment", "diagnosticsItem"].iter().any(|n| node.is_node_named(n)) && is_first();
                    if is_target || is_assigned { into.extend(all) } else { uses.extend(all) }
                }
                "into" | "fetchInto" | "valuesInto" | "executeInto" => self.hosts(&c, true, uses, into)?,
                _ => self.hosts(&c, is_target, uses, into)?,
            }
        }
        Ok(())
    }

    /// The item of a `hostParameterName`, and its name without the groups.
    fn host_item(&self, name: &Rc<Tree>) -> Result<(Rc<Tree>, Target)> {
        // `:GROUP.ITEM`
        let Some(node) = name.children_named("identifier").pop() else { return unsupported(name) };
        match self.resolved(&node)? {
            Some(t @ Target { definition: Definition::Item(_), .. }) => Ok((node, t)),
            _ => error(name, format!("{} is not an item", text_of(name))),
        }
    }

    /// If an item is a VARCHAR.
    fn varchar(&self, name: &Rc<Tree>, item: Target) -> Result<Option<HostValue>> {
        let Definition::Item(id) = item.definition else { return Ok(None) };
        let Some((_, l)) = self.around(item.program) else { return Ok(None) };
        let items = &l.program.items;
        let &[length, text] = &items[id].children[..] else { return Ok(None) };
        if items[length].level != 49 || items[text].level != 49 {
            return Ok(None);
        }
        let place = |i: ItemId| self.place_in(Some(Target { definition: Definition::Item(i), ..item }), name, Vec::new());
        let (length, text) = (place(length)?, place(text)?);
        match (&*length.kind, &*text.kind) {
            (Kind::Number(n), Kind::Text) if n.scale == 0 => Ok(Some(HostValue::Varying { length, text })),
            _ => unsupported(name),
        }
    }

    /// The host variables which a `hostParameterSpecification` stands for. There
    /// are several if it is a group: a host structure.
    fn host(&self, spec: &Rc<Tree>) -> Result<Vec<Host>> {
        let name = if spec.is_node_named("hostParameterName") { spec.clone() } else { part(spec, "hostParameterName")? };
        let (node, target) = self.host_item(&name)?;
        let Definition::Item(id) = target.definition else { unreachable!("is an item") };
        let (_, l) = self.around(target.program).expect("it is this one or around it");
        let items = &l.program.items;
        let place = |i: ItemId| self.place_in(Some(Target { definition: Definition::Item(i), ..target }), &node, Vec::new());
        let written = host_name(spec);
        let mut out = Vec::new();
        if let Some(value) = self.varchar(&node, target)? {
            out.push((written, value));
        } else if items[id].is_group() {
            for &c in items[id].children.iter().filter(|&&c| items[c].redefines.is_none()) {
                let value = match self.varchar(&node, Target { definition: Definition::Item(c), ..target })? {
                    Some(v) => v,
                    None if items[c].is_group() || items[c].occurs.is_some() => {
                        return error(spec, format!("not supported: {written}, as it has groups or tables in it"));
                    }
                    None => HostValue::Item(place(c)?),
                };
                out.push((format!("{written}.{}", items[c].name.as_deref().unwrap_or("FILLER")), value));
            }
        } else {
            out.push((written, HostValue::Item(place(id)?)));
        }
        let Some(indicator) = spec.child_named("indicator") else {
            return Ok(out.into_iter().map(|(name, value)| Host { name, value, indicator: None }).collect());
        };
        let (node, target) = self.host_item(&part(&indicator, "hostParameterName")?)?;
        let Definition::Item(id) = target.definition else { unreachable!("is an item") };
        let is_table = self.around(target.program).is_some_and(|(_, l)| l.program.items[id].occurs.is_some());
        let one = |(i, (name, value))| {
            let subscripts = if is_table { vec![Expression::Number(Decimal::new(i as i128 + 1, 0))] } else { Vec::new() };
            let place = self.place_in(Some(target), &node, subscripts)?;
            match &*place.kind {
                // Only the first ones have an indicator if the table is shorter.
                _ if place.subscripts.iter().any(|s| i as u64 >= s.max) => Ok(Host { name, value, indicator: None }),
                _ if !is_table && i > 0 => Ok(Host { name, value, indicator: None }),
                Kind::Number(n) if n.scale == 0 && n.signed => Ok(Host { name, value, indicator: Some(place) }),
                _ => error(&indicator, format!("{} cannot be an indicator", place.name)),
            }
        };
        out.into_iter().enumerate().map(one).collect()
    }

    // -- the communications area ---------------------------------------------

    pub fn sql_area(&self) -> Result<SqlArea> {
        let uses = |name: &str| self.program.references.iter().any(|r| r.name == name);
        let nothing = SqlArea { uses_state: uses("SQLSTATE"), uses_count: uses("SQLERRD"), ..SqlArea::default() };
        if !self.blocks.iter().any(|b| b.operations.iter().any(|(o, _)| matches!(o, Operation::Sql(_)))) {
            return Ok(nothing);
        }
        let Some((l, code)) = self.outwards().find_map(|l| l.status_item(std::ptr::eq(l, self)).map(|c| (l, c))) else {
            return Ok(nothing);
        };
        let items = &l.program.items;
        let record = l.program.record_of(code);
        let place = |id: ItemId, subscripts: Vec<Expression>| {
            let target = Target { program: l.id, definition: Definition::Item(id) };
            let place = self.place_in(Some(target), &items[id].node, subscripts)?;
            Ok(Place { name: items[id].name.clone().unwrap_or_default(), ..place })
        };
        // SQLSTATE can be on its own, as SQLCODE can.
        let alone = |i: ItemId| items[i].parent.is_none() && items[code].parent.is_none();
        let named = |name: &str| (0..items.len()).find(|&i| items[i].name.as_deref() == Some(name) && (l.program.record_of(i) == record || alone(i)));
        let plain = |name: &str| named(name).map(|i| place(i, Vec::new())).transpose();
        let third = named("SQLERRD").filter(|&i| items[i].occurs.is_some());
        Ok(SqlArea {
            code: Some(place(code, Vec::new())?),
            state: plain("SQLSTATE")?,
            count: third.map(|i| place(i, vec![Expression::Number(Decimal::new(3, 0))])).transpose()?,
            message: plain("SQLERRML")?.zip(plain("SQLERRMC")?),
            warnings: plain("SQLWARN")?,
            ..nothing
        })
    }

    /// SQLCODE, if it can be used in this program, or in those in it.
    fn status_item(&self, is_own: bool) -> Option<ItemId> {
        let items = &self.program.items;
        let is_it = |i: &ItemId| items[*i].name.as_deref() == Some("SQLCODE") && !self.program.is_in_type(*i);
        (0..items.len()).filter(is_it).find(|&i| is_own || items[self.program.record_of(i)].global)
    }
}

/// `:GROUP.ITEM`, without the indicator.
fn host_name(spec: &Rc<Tree>) -> String {
    let name = spec.child_named("hostParameterName").unwrap_or_else(|| spec.clone());
    text_of(&name).replace(' ', "")
}

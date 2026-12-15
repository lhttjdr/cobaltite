//! EXEC SQL. What a statement does is not looked at, only its text, and which
//! host variables it uses and sets.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Decimal, Number, Repr};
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
    /// What it puts a row into, or several ones if these are tables.
    pub into: Vec<Host>,
    /// If it is for several rows at once.
    pub rows: Option<SqlRows>,
    /// What gets to know the columns of a prepared statement.
    pub describes: Option<Box<Descriptor>>,
    /// Where OPEN and EXECUTE find their host variables, or where FETCH puts a row, which
    /// is `true` then.
    pub through: Option<(Box<Descriptor>, bool)>,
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
    /// `is_rowset`: as Db2 does it, with ROWSET.
    Fetch { cursor: usize, from: FetchFrom, is_rowset: bool },
    Close { cursor: usize },
    /// DESCRIBE
    Describe { name: String },
}

/// Which row a FETCH gets, or which rowset.
#[derive(Clone, Debug)]
pub enum FetchFrom {
    Next,
    Prior,
    First,
    Last,
    Current,
    /// These two do not get any row.
    Before,
    After,
    Absolute(SqlNumber),
    Relative(SqlNumber),
}

#[derive(Clone, Debug)]
pub enum SqlNumber {
    Constant(i64),
    Host(Host),
}

/// How many rows a statement is for.
#[derive(Clone, Debug)]
pub struct SqlRows {
    /// The occurrences of the shortest of its tables, if it has any.
    pub most: Option<u64>,
    /// What the statement says itself.
    pub wanted: Option<SqlNumber>,
}

/// An SQLDA of Db2. Its variables are given for the first column.
#[derive(Clone, Debug)]
pub struct Descriptor {
    /// SQLDAID, SQLDABC and SQLN
    pub id: Place,
    pub length: Place,
    pub room: Place,
    /// SQLD
    pub count: Place,
    /// SQLTYPE, SQLLEN and SQLNAME
    pub kind: Place,
    pub size: Place,
    pub name: HostValue,
    /// SQLDATA and SQLIND, the addresses of a host variable and of its indicator. Only for
    /// OPEN, EXECUTE and FETCH.
    pub data: Option<(Place, Place)>,
    /// SQLDATA of whatever type, where DESCRIBE puts the CCSID of a string column.
    pub codes: Option<Place>,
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
    /// How many there are, if it is a table. The last subscript of its places tells
    /// which one it is, and is 1 here.
    pub occurs: Option<u64>,
}

impl Host {
    /// One of a table.
    pub fn occurrence(&self, n: u64) -> Host {
        Host {
            name: format!("{}({n})", self.name),
            value: self.value.occurrence(n),
            indicator: self.indicator.as_ref().map(|p| occurrence(p, n)),
            occurs: None,
        }
    }
}

/// The same place in another occurrence of its innermost table.
pub fn occurrence(place: &Place, n: u64) -> Place {
    let mut place = place.clone();
    if let Some(s) = place.subscripts.last_mut() {
        s.value = Expression::Number(Decimal::new(n as i128, 0));
    }
    place
}

#[derive(Clone, Debug)]
pub enum HostValue {
    Item(Place),
    /// VARCHAR: a group of two items, for the length and the text.
    Varying { length: Place, text: Place },
}

impl HostValue {
    pub fn occurrence(&self, n: u64) -> HostValue {
        match self {
            HostValue::Item(p) => HostValue::Item(occurrence(p, n)),
            HostValue::Varying { length, text } => HostValue::Varying { length: occurrence(length, n), text: occurrence(text, n) },
        }
    }
}

/// DECLARE CURSOR
#[derive(Clone, Debug)]
pub struct Cursor {
    pub name: String,
    pub query: Query,
    /// WITH HOLD: COMMIT does not close it.
    pub holds: bool,
    /// SCROLL
    pub scrolls: bool,
    /// Whether a FETCH after the last row tells how many rows there are, in SQLERRD(1) and
    /// SQLERRD(2): for INSENSITIVE and SENSITIVE STATIC. An ASENSITIVE one can be either,
    /// so it is not known. See FETCH and DECLARE CURSOR in the SQL Reference of Db2 for z/OS.
    pub counts_rows: Option<bool>,
    /// WITH ROWSET POSITIONING
    pub has_rowsets: bool,
    /// Another program of the same source declares it.
    pub is_foreign: bool,
}

#[derive(Clone, Debug)]
pub enum Query {
    /// What is used by it gets its value when the cursor is opened. It is only opened in
    /// another program than the one which declares it if it does not use anything.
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
    /// SQLERRD(2), the rows of the result table of a scrollable cursor.
    pub total: Option<Place>,
    /// SQLERRML and SQLERRMC
    pub message: Option<(Place, Place)>,
    /// SQLWARN
    pub warnings: Option<Place>,
    /// The program has these names in it, so they have to be right. It can be
    /// for the area of another one.
    pub uses_state: bool,
    pub uses_count: bool,
    /// SQLERRD(1) or SQLERRD(2), or SQLERRD(1) alone, can be what the program looks at.
    pub reads_total: bool,
    pub reads_first: bool,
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
        let describing = match s.name() {
            Some("describeStatement") => Some("describeInto"),
            Some("prepareStatement") => Some("prepareInto"),
            _ => None,
        };
        let described = describing.and_then(|n| s.child_named(n));
        let through = self.through_descriptor(&s)?;
        if described.is_none() && through.is_none() && has_below(&s, "descriptorName") {
            return error(&s, format!("not supported: {} with a descriptor", text_of(&s)));
        }
        let describes = described.map(|d| self.descriptor(&d).map(Box::new)).transpose()?;
        let (mut uses, mut into) = (Vec::new(), Vec::new());
        self.hosts(&s, false, &mut uses, &mut into)?;
        let rows = self.sql_rows(&s, &uses, &into)?;
        let action = match s.name().unwrap_or_default() {
            "describeStatement" => {
                let is_input = parts(&s).iter().any(|p| matches!(p, Part::Word(w) if w == "INPUT"));
                if is_input || describes.is_none() {
                    return unsupported(&s);
                }
                // The word is not a node.
                let all = upper(&s);
                let name = all.trim_start_matches("DESCRIBE ").trim_start_matches("OUTPUT ").split(" INTO ").next();
                SqlAction::Describe { name: name.unwrap_or_default().replace(' ', "") }
            }
            "associateLocatorsStatement" | "allocateCursorStatement" | "includeStatement" => return unsupported(&s),
            "callStatement" => SqlAction::Call,
            "prepareStatement" => SqlAction::Prepare { name: upper(&*part(&s, "identifier")?), from: self.dynamic(&s, "FROM")? },
            "executeStatement" => SqlAction::ExecutePrepared { name: upper(&*part(&s, "identifier")?) },
            "executeImmediateStatement" => SqlAction::ExecuteImmediate { from: self.dynamic(&s, "IMMEDIATE")? },
            "openStatement" => {
                let cursor = self.cursor(&s)?;
                let c = &self.cursors[cursor];
                // USING gives the values of the host variables of the query, one for one, as in
                // DECLARE CURSOR in the SQL Reference of Db2 for z/OS. Without it, the names in a
                // cursor which another program declares are not told to mean anything here.
                let is_using = !uses.is_empty() || through.is_some();
                if let Query::Text { uses: declared, .. } = &c.query {
                    if c.is_foreign && !declared.is_empty() && !is_using {
                        let why = "as the cursor is declared in another program, and has host variables, but OPEN has no USING";
                        return error(&s, format!("not supported: {}, {why}", text_of(&s)));
                    }
                    if !c.is_foreign && !uses.is_empty() && through.is_none() && uses.len() != declared.len() {
                        let (m, n) = (uses.len(), declared.len());
                        return error(&s, format!("not supported: {}, as USING has {m} host variables, but the query of {} has {n}", text_of(&s), c.name));
                    }
                }
                SqlAction::Open { cursor }
            }
            "closeStatement" => SqlAction::Close { cursor: self.cursor(&s)? },
            "fetchStatement" => self.fetch(&s, &into, rows.as_ref())?,
            _ => SqlAction::Execute,
        };
        // These are used as well, but they are not in a row.
        let wanted = rows.as_ref().and_then(|r| r.wanted.as_ref());
        let start = match &action {
            SqlAction::Fetch { from: FetchFrom::Absolute(n) | FetchFrom::Relative(n), .. } => Some(n),
            _ => None,
        };
        uses.extend(start.into_iter().chain(wanted).filter_map(|n| if let SqlNumber::Host(h) = n { Some(h.clone()) } else { None }));
        if let SqlAction::Prepare { from: SqlText::Host(h), .. } | SqlAction::ExecuteImmediate { from: SqlText::Host(h) } = &action {
            uses.retain(|u| u.name != h.name);
        }
        let is_this = |k: &StepKind| matches!(k, StepKind::Statement(s) if s.child_named("execSQLStatement").is_some_and(|e| Rc::ptr_eq(&e, exec)));
        let Some(step) = self.program.flow.steps.iter().position(|s| is_this(&s.kind)) else {
            return error(exec, "the flow of the program does not have this statement");
        };
        self.add(Operation::Sql(Box::new(Sql { text: text_of(&s), action, uses, into, rows, describes, through, step })), exec);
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

    /// Where a FETCH gets its rows from.
    fn fetch(&self, s: &Rc<Tree>, into: &[Host], rows: Option<&SqlRows>) -> Result<SqlAction> {
        let cursor = self.cursor(s)?;
        let c = &self.cursors[cursor];
        let is_table = into.iter().any(|h| h.occurs.is_some());
        let rowset = s.child_named("rowsetClause");
        let start = rowset.as_ref().filter(|r| upper(r) != "ROWSET");
        let from = match (s.child_named("fetchOrientation"), start) {
            (None, Some(clause)) => {
                let n = self.number_in(clause)?;
                if upper(clause).contains("ABSOLUTE") { FetchFrom::Absolute(n) } else { FetchFrom::Relative(n) }
            }
            (None, None) if rowset.is_none() => FetchFrom::Next,
            (Some(o), None) => match upper(&o).as_str() {
                "NEXT" => FetchFrom::Next,
                "PRIOR" => FetchFrom::Prior,
                "FIRST" => FetchFrom::First,
                "LAST" => FetchFrom::Last,
                "CURRENT" => FetchFrom::Current,
                "BEFORE" => FetchFrom::Before,
                "AFTER" => FetchFrom::After,
                text if text.starts_with("ABSOLUTE") => FetchFrom::Absolute(self.number_in(&o)?),
                text if text.starts_with("RELATIVE") => FetchFrom::Relative(self.number_in(&o)?),
                _ => return unsupported(s),
            },
            // ROWSET without STARTING AT has to have a word before it, and with it none.
            _ => return unsupported(s),
        };
        let no = |why: String| error(s, format!("not supported: {}, as {why}", text_of(s)));
        if !matches!(from, FetchFrom::Next) && !c.scrolls {
            return no(format!("the cursor {} is not declared with SCROLL", c.name));
        }
        let has_row = !matches!(from, FetchFrom::Before | FetchFrom::After);
        match rowset {
            Some(_) if !has_row => return no("there is no rowset there".into()),
            Some(_) if !c.has_rowsets => return no(format!("the cursor {} is not declared WITH ROWSET POSITIONING", c.name)),
            Some(_) if s.has_child("arrayRows") => return no("ROWSET is of Db2, which has FOR n ROWS".into()),
            Some(_) if !into.is_empty() && !is_table => return no("a rowset needs tables".into()),
            None if s.has_child("fetchFor") => return no("FOR n ROWS needs ROWSET".into()),
            None if is_table && !matches!(from, FetchFrom::Next) => return no("without ROWSET only the next rows can be put into tables".into()),
            None if !is_table && rows.is_some() => return no("it has no tables".into()),
            None if !into.is_empty() && !has_row => return no("there is no row there".into()),
            _ => {}
        }
        Ok(SqlAction::Fetch { cursor, from, is_rowset: rowset.is_some() })
    }

    /// For how many rows a statement is, if it has tables or says so.
    fn sql_rows(&self, s: &Rc<Tree>, uses: &[Host], into: &[Host]) -> Result<Option<SqlRows>> {
        let no = |why: &str| error(s, format!("not supported: {}, as {why}", text_of(s)));
        let clauses: Vec<_> = ["arrayRows", "fetchFor", "insertRows", "executeRows"].iter().filter_map(|n| s.child_named(n)).collect();
        let wanted = match clauses.as_slice() {
            [] if has_below(s, "insertRows") => return unsupported(s),
            [] => None,
            [one] => Some(self.number_in(one)?),
            _ => return no("it tells the number of rows twice"),
        };
        let kind = s.name().unwrap_or_default();
        let tables = |all: &[Host]| all.iter().filter(|h| h.occurs.is_some()).count();
        let (used, set) = (tables(uses), tables(into));
        if set > 0 {
            match () {
                _ if set != into.len() => return no("only some of its host variables are tables"),
                _ if used > 0 || !["fetchStatement", "selectStatement", "withSelectStatement"].contains(&kind) => return no("it has tables"),
                _ => {}
            }
        } else if used > 0 {
            match () {
                _ if !["insertStatement", "updateStatement", "deleteStatement", "executeStatement"].contains(&kind) => return no("it has tables"),
                _ if !into.is_empty() => return no("it has tables"),
                // With Db2 each row gets those which are not.
                _ if used != uses.len() && !s.has_child("insertRows") => return no("only some of its host variables are tables"),
                _ if upper(s).contains("WHERE CURRENT OF") => return no("there is only one current row"),
                _ => {}
            }
        } else if wanted.is_none() {
            return Ok(None);
        } else if !s.has_child("insertRows") && kind != "fetchStatement" {
            return no("it has no tables");
        }
        Ok(Some(SqlRows { most: uses.iter().chain(into).filter_map(|h| h.occurs).min(), wanted }))
    }

    /// The number in a clause, which is a constant or in a host variable.
    fn number_in(&self, clause: &Rc<Tree>) -> Result<SqlNumber> {
        let inner = ["absolute", "relative"].iter().find_map(|n| clause.child_named(n));
        let clause = inner.as_ref().unwrap_or(clause);
        if let Some(h) = clause.child_named("hostParameterSpecification") {
            return match self.host(&h)?.as_slice() {
                [host @ Host { value: HostValue::Item(p), indicator: None, occurs: None, .. }]
                    if matches!(&*p.kind, Kind::Number(n) if n.scale == 0) =>
                {
                    Ok(SqlNumber::Host(host.clone()))
                }
                _ => error(&h, format!("{} must be an integer", text_of(&h))),
            };
        }
        let text: String = text_of(clause).chars().filter(|c| c.is_ascii_digit() || matches!(c, '-' | '.')).collect();
        text.parse().map_or_else(|_| unsupported(clause), |n| Ok(SqlNumber::Constant(n)))
    }

    /// USING DESCRIPTOR of OPEN and EXECUTE, and USING or INTO DESCRIPTOR of FETCH for one
    /// row. See their descriptions in the SQL Reference of Db2 for z/OS.
    fn through_descriptor(&self, s: &Rc<Tree>) -> Result<Option<(Box<Descriptor>, bool)>> {
        let in_list = |clause: Option<Rc<Tree>>| clause.and_then(|c| c.child_named("parameterList")).filter(|l| l.has_child("descriptorName"));
        let (clause, is_into) = match s.name().unwrap_or_default() {
            "openStatement" => (in_list(s.child_named("inputUsing")), false),
            "executeStatement" if s.has_child("executeInto") || s.has_child("arrayRows") || s.has_child("insertRows") || s.has_child("executeRows") => (None, false),
            "executeStatement" => (in_list(s.child_named("executeUsing")), false),
            "fetchStatement" if s.has_child("rowsetClause") || s.has_child("fetchFor") || s.has_child("arrayRows") || s.has_child("fetchInto") => (None, true),
            "fetchStatement" => (s.child_named("fetchUsingDescriptor"), true),
            _ => (None, false),
        };
        let Some(clause) = clause else { return Ok(None) };
        let d = self.descriptor(&clause)?;
        if d.data.is_none() {
            return error(&clause, format!("not supported: {}, as the SQLDA has no SQLDATA and SQLIND which are pointers", text_of(&clause)));
        }
        self.needs_pointers(&clause)?;
        Ok(Some((Box::new(d), is_into)))
    }

    /// The SQLDA which is named in a clause.
    fn descriptor(&self, clause: &Rc<Tree>) -> Result<Descriptor> {
        let name = part(clause, "descriptorName")?;
        let all = upper(clause);
        if ["LABELS", "ANY", "BOTH"].iter().any(|w| all.ends_with(&format!("USING {w}"))) {
            return unsupported(clause);
        }
        let wanted = upper(&name).trim_start_matches(':').trim().to_string();
        let visible = |l: &Lowerer, i: ItemId| std::ptr::eq(l, self) || l.program.items[l.program.record_of(i)].global;
        let found = self.outwards().find_map(|l| {
            let is_it = |&i: &ItemId| l.program.items[i].name.as_deref() == Some(wanted.as_str()) && visible(l, i);
            (0..l.program.items.len()).find(is_it).map(|i| (l, i))
        });
        let Some((l, group)) = found else { return error(&name, format!("{wanted} is not defined")) };
        let items = &l.program.items;
        let is_in = |i: ItemId| std::iter::successors(Some(i), |&i| items[i].parent).any(|i| i == group);
        let part = |part: &str| {
            let found = (0..items.len()).find(|&i| items[i].name.as_deref() == Some(part) && is_in(i));
            found.map_or_else(|| error(&name, format!("not supported: {wanted}, as it has no {part}, so it is not an SQLDA of Db2")), Ok)
        };
        let target = |id: ItemId| Target { program: l.id, definition: Definition::Item(id) };
        let place = |named: &str, is_table: bool| {
            let mut place = self.place_in(Some(target(part(named)?)), &name, first(is_table))?;
            place.name = named.to_string();
            Ok(place)
        };
        let number = |named: &str, is_table: bool| {
            let mut p = place(named, is_table)?;
            let Kind::Number(n) = &*p.kind else { return error(&name, format!("{named} is not a number")) };
            // Db2 puts whatever fits its bytes there.
            if let Repr::Binary = n.repr {
                p.kind = Rc::new(Kind::Number(Number { repr: Repr::WholeBinary, ..*n }));
            }
            Ok(p)
        };
        let Some(text) = self.varchar(&name, target(part("SQLNAME")?), true)? else {
            return error(&name, "SQLNAME is not a VARCHAR".to_string());
        };
        let pointer = |named: &str| match part(named) {
            Ok(_) => Some(place(named, true)).transpose().map(|p| p.filter(|p| crate::pointers::pointer_in(p).is_some_and(|p| !p.of_program))),
            Err(_) => Ok(None),
        };
        Ok(Descriptor {
            data: pointer("SQLDATA")?.zip(pointer("SQLIND")?),
            codes: part("SQLDATA").ok().map(|_| place("SQLDATA", true)).transpose()?,
            id: place("SQLDAID", false)?,
            length: number("SQLDABC", false)?,
            room: number("SQLN", false)?,
            count: number("SQLD", false)?,
            kind: number("SQLTYPE", true)?,
            size: number("SQLLEN", true)?,
            name: text,
        })
    }

    /// The text after a word in PREPARE or EXECUTE IMMEDIATE.
    fn dynamic(&self, s: &Rc<Tree>, after: &str) -> Result<SqlText> {
        let all = parts(s);
        let from = all.iter().skip_while(|p| !matches!(p, Part::Word(w) if w == after)).skip(1).collect::<Vec<_>>();
        let [Part::Node(n)] = from.as_slice() else { return unsupported(s) };
        match n.name().unwrap_or_default() {
            "hostParameterSpecification" => {
                let (name, item) = self.host_item(&part(n, "hostParameterName")?)?;
                let value = match self.varchar(&name, item, false)? {
                    Some(v) => v,
                    None => {
                        let place = self.place_in(Some(item), &name, Vec::new())?;
                        if !matches!(&*place.kind, Kind::Text | Kind::RightText) {
                            return error(n, format!("{} cannot have the text of a statement", place.name));
                        }
                        HostValue::Item(place)
                    }
                };
                Ok(SqlText::Host(Host { name: host_name(n), value, indicator: None, occurs: None }))
            }
            "stringLiteral" => unquoted(&text_of(n)).flatten().map_or_else(|| unsupported(n), |t| Ok(SqlText::Literal(t))),
            _ => unsupported(n),
        }
    }

    fn cursor(&self, s: &Rc<Tree>) -> Result<usize> {
        let name = part(s, "cursorName")?;
        let found = self.cursors.iter().position(|c| c.name == upper(&name));
        found.map_or_else(|| error(&name, format!("there is no DECLARE for the cursor {} in this source", upper(&name))), Ok)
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

    /// Those of the other programs. The name of a cursor is known in all of what is
    /// precompiled together: for Db2 by "Scope of a cursor" in the SQL Reference, for
    /// Pro*COBOL by "DECLARE CURSOR" in the Programmer's Guide, and for HiRDB by the
    /// notes of DECLARE CURSOR in the SQL Reference.
    pub fn foreign_cursors(&mut self, model: &cobaltite_semantics::Model) {
        let own: Vec<String> = self.cursors.iter().map(|c| c.name.clone()).collect();
        let this = self.id;
        for (id, p) in model.programs.iter().enumerate().filter(|(id, _)| *id != this) {
            let mut all = Vec::new();
            declarations(&p.node, &mut all);
            for d in all {
                // What is wrong with it is told for its own program.
                let Ok(cursor) = self.foreign_cursor(&d) else { continue };
                if id < this && own.contains(&cursor.name) {
                    let again = own_declaration(&self.program.node, &cursor.name).unwrap_or(d);
                    let text = format!("the cursor {} is declared twice in this source", cursor.name);
                    self.fail(Error { position: crate::syntax::position(&again), text });
                }
                if !self.cursors.iter().any(|c| c.name == cursor.name) {
                    self.cursors.push(cursor);
                }
            }
        }
    }

    /// What its query uses is only there to tell that it uses something.
    fn foreign_cursor(&self, d: &Rc<Tree>) -> Result<Cursor> {
        let query = part(d, "queryExpression")?;
        let mut names = Vec::new();
        host_names(&query, &mut names);
        let one = |name| Host { name, value: HostValue::Item(self.return_code.clone()), indicator: None, occurs: None };
        let query = match query.child_named("statementName") {
            Some(s) => Query::Prepared(upper(&s)),
            None => Query::Text { text: text_of(&query), uses: names.into_iter().map(one).collect() },
        };
        Ok(Cursor { is_foreign: true, ..cursor_of(d, query)? })
    }

    fn declared_cursor(&self, d: &Rc<Tree>) -> Result<Cursor> {
        let name = upper(&*part(d, "cursorName")?);
        if self.cursors.iter().any(|c| c.name == name) {
            return error(d, format!("the cursor {name} is declared twice"));
        }
        let query = part(d, "queryExpression")?;
        let query = match query.child_named("statementName") {
            Some(s) => Query::Prepared(upper(&s)),
            None => {
                let (mut uses, mut into) = (Vec::new(), Vec::new());
                self.hosts(&query, false, &mut uses, &mut into)?;
                if uses.iter().any(|h| h.occurs.is_some()) {
                    return error(d, format!("not supported: the cursor {name}, as it has tables"));
                }
                Query::Text { text: text_of(&query), uses }
            }
        };
        cursor_of(d, query)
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
                // See `number_in` and `descriptor`.
                "parameterList" if c.has_child("descriptorName") => {}
                "fetchUsingDescriptor" | "fetchOrientation" | "rowsetClause" | "fetchFor" | "insertRows" | "arrayRows" | "executeRows" | "describeInto" | "prepareInto" => {}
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

    /// If an item is a VARCHAR. `is_table`: it is in a table, and the first one is meant.
    fn varchar(&self, name: &Rc<Tree>, item: Target, is_table: bool) -> Result<Option<HostValue>> {
        let Definition::Item(id) = item.definition else { return Ok(None) };
        let Some((_, l)) = self.around(item.program) else { return Ok(None) };
        let items = &l.program.items;
        let &[length, text] = &items[id].children[..] else { return Ok(None) };
        if items[length].level != 49 || items[text].level != 49 {
            return Ok(None);
        }
        let place = |i: ItemId| self.place_in(Some(Target { definition: Definition::Item(i), ..item }), name, first(is_table));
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
        let out = self.expanded(spec, &node, target, &host_name(spec))?;
        let Some(indicator) = spec.child_named("indicator") else {
            return Ok(out.into_iter().map(|(name, value, occurs)| Host { name, value, indicator: None, occurs }).collect());
        };
        let (node, target) = self.host_item(&part(&indicator, "hostParameterName")?)?;
        let Definition::Item(id) = target.definition else { unreachable!("is an item") };
        let checked = |place: Place| match &*place.kind {
            Kind::Number(n) if n.scale == 0 && n.signed => Ok(place),
            _ => error(&indicator, format!("{} cannot be an indicator", place.name)),
        };
        // Tables have tables of indicators, in the same order.
        if out.iter().any(|o| o.2.is_some()) {
            let all = self.expanded(&indicator, &node, target, &host_name(&indicator))?;
            if all.len() != out.len() {
                let (text, n, m) = (text_of(spec), out.len(), all.len());
                return error(spec, format!("not supported: {text}, as it has {n} host variables, but {m} indicators"));
            }
            let one = |((name, value, occurs), (indicator, i, n)): (Expanded, Expanded)| match i {
                HostValue::Item(p) if occurs.is_some() == n.is_some() && occurs <= n => {
                    Ok(Host { name, value, indicator: Some(checked(p)?), occurs })
                }
                _ => error(spec, format!("{indicator} must be a table of indicators which is as long as {name}")),
            };
            return out.into_iter().zip(all).map(one).collect();
        }
        let is_table = self.around(target.program).is_some_and(|(_, l)| l.program.items[id].occurs.is_some());
        let one = |(i, (name, value, occurs))| {
            let subscripts = if is_table { vec![Expression::Number(Decimal::new(i as i128 + 1, 0))] } else { Vec::new() };
            let place = self.place_in(Some(target), &node, subscripts)?;
            // Only the first ones have an indicator if the table is shorter.
            let has_one = if is_table { place.subscripts.iter().all(|s| (i as u64) < s.max) } else { i == 0 };
            Ok(Host { name, value, indicator: if has_one { Some(checked(place)?) } else { None }, occurs })
        };
        out.into_iter().enumerate().map(one).collect()
    }

    /// The name and the place of a host variable, or of those in a structure, and how
    /// often there is each of them if it is a table.
    fn expanded(&self, spec: &Rc<Tree>, node: &Rc<Tree>, target: Target, written: &str) -> Result<Vec<Expanded>> {
        let Definition::Item(id) = target.definition else { unreachable!("is an item") };
        let (_, l) = self.around(target.program).expect("it is this one or around it");
        let items = &l.program.items;
        let occurs = |i: ItemId| match items[i].occurs {
            Some(o) if o.variable => error(spec, format!("not supported: {written}, as it is a table of variable length")),
            Some(_) => Ok(l.tables(i)?.last().map(|t| t.2)),
            None => Ok(None),
        };
        let value = |i: ItemId, is_table: bool| {
            let target = Target { definition: Definition::Item(i), ..target };
            match self.varchar(node, target, is_table)? {
                Some(v) => Ok(Some(v)),
                None if items[i].is_group() => Ok(None),
                None => Ok(Some(HostValue::Item(self.place_in(Some(target), node, first(is_table))?))),
            }
        };
        let all = occurs(id)?;
        if let Some(v) = value(id, all.is_some())? {
            return Ok(vec![(written.to_string(), v, all)]);
        }
        let mut out = Vec::new();
        for &c in items[id].children.iter().filter(|&&c| items[c].redefines.is_none()) {
            let own = occurs(c)?;
            let one = if all.is_some() && own.is_some() { None } else { value(c, all.is_some() || own.is_some())? };
            let Some(v) = one else {
                return error(spec, format!("not supported: {written}, as it has groups in it, or a table in a table"));
            };
            out.push((format!("{written}.{}", items[c].name.as_deref().unwrap_or("FILLER")), v, all.or(own)));
        }
        Ok(out)
    }

    // -- the communications area ---------------------------------------------

    pub fn sql_area(&self) -> Result<SqlArea> {
        let uses = |name: &str| self.program.references.iter().any(|r| r.name == name);
        // Which one of SQLERRD the program looks at, if it is a number.
        let subscripts = self.program.references.iter().filter(|r| r.name == "SQLERRD").map(|r| {
            // The smallest node around the name with a subscript.
            let whole = std::iter::successors(Some(r.node.clone()), |n| n.parent())
                .map(|n| upper(&n).replace(' ', ""))
                .take_while(|t| t.starts_with("SQLERRD"))
                .find(|t| t.contains('('))
                .unwrap_or_default();
            whole.split_once('(').and_then(|(_, s)| s.split_once(')')).and_then(|(s, _)| s.parse::<u32>().ok())
        });
        let subscripts = subscripts.collect::<Vec<_>>();
        let nothing = SqlArea {
            uses_state: uses("SQLSTATE"),
            uses_count: uses("SQLERRD"),
            reads_total: subscripts.iter().any(|s| *s != Some(3)),
            reads_first: subscripts.iter().any(|s| !matches!(s, Some(2 | 3))),
            ..SqlArea::default()
        };
        if !self.blocks.iter().any(|b| b.operations.iter().any(|(o, _)| matches!(o, Operation::Sql(_)))) {
            return Ok(nothing);
        }
        let Some((l, code)) = self.outwards().find_map(|l| l.status_item(std::ptr::eq(l, self)).map(|c| (l, c))) else {
            let named = |name: &str| self.sqlca.iter().find(|p| p.name == name).cloned();
            return Ok(SqlArea {
                code: named("SQLCODE"),
                count: named("SQLERRD").map(|p| occurrence(&p, 3)),
                total: named("SQLERRD").map(|p| occurrence(&p, 2)),
                message: named("SQLERRML").zip(named("SQLERRMC")),
                warnings: named("SQLWARN"),
                ..nothing
            });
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
            total: third.map(|i| place(i, vec![Expression::Number(Decimal::new(2, 0))])).transpose()?,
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

/// See [`Host`].
type Expanded = (String, HostValue, Option<u64>);

/// The subscripts of the first one in a table.
fn first(is_table: bool) -> Vec<Expression> {
    if is_table { vec![Expression::Number(Decimal::new(1, 0))] } else { Vec::new() }
}

fn cursor_of(d: &Rc<Tree>, query: Query) -> Result<Cursor> {
    let says = |clause: &str, text: &str| d.child_named(clause).is_some_and(|c| upper(&c) == text);
    let scrolls = says("scrollability", "SCROLL");
    let sensitivity = d.child_named("sensitivity").map(|c| upper(&c).split_whitespace().collect::<Vec<_>>().join(" "));
    // SENSITIVE alone is SENSITIVE DYNAMIC.
    let counts_rows = match sensitivity.as_deref() {
        _ if !scrolls => Some(false),
        Some("INSENSITIVE" | "SENSITIVE STATIC") => Some(true),
        Some("SENSITIVE" | "SENSITIVE DYNAMIC") => Some(false),
        _ => None,
    };
    Ok(Cursor {
        name: upper(&*part(d, "cursorName")?),
        query,
        holds: says("holdability", "WITH HOLD"),
        scrolls,
        counts_rows,
        has_rowsets: d.has_child("positioning"),
        is_foreign: false,
    })
}

/// The declarations of cursors in a program, without those of the programs in it.
fn declarations(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            "sourceUnit" => {}
            "execSQLStatement" => out.extend(c.descendant(&["sqlStatement", "declareCursorStatement"])),
            _ => declarations(&c, out),
        }
    }
}

fn own_declaration(program: &Rc<Tree>, cursor: &str) -> Option<Rc<Tree>> {
    let mut all = Vec::new();
    declarations(program, &mut all);
    all.into_iter().find(|d| d.child_named("cursorName").is_some_and(|n| upper(&n) == cursor))
}

fn host_names(node: &Rc<Tree>, out: &mut Vec<String>) {
    for c in node.children() {
        if c.is_node_named("hostParameterSpecification") { out.push(host_name(&c)) } else { host_names(&c, out) }
    }
}

/// The SQLCA which the preprocessor of HiRDB adds to a program: its size, and its parts.
/// Appendix A.2 of the HiRDB Version 10 UAP Development Guide.
pub(crate) fn hirdb_area(external: usize, repr: Repr) -> (usize, Vec<Place>) {
    let number = |digits| Kind::Number(Number { repr, digits, scale: 0, signed: true });
    let mut all = vec![
        ("SQLCAIDC".to_string(), 5, Kind::Text),
        ("SQLCAIDS".to_string(), 2, Kind::Text),
        ("SQLCAIDE".to_string(), 1, Kind::Text),
        ("SQLCABC".to_string(), 4, number(9)),
        ("SQLCODE".to_string(), 4, number(9)),
        ("SQLERRML".to_string(), 2, number(4)),
        ("SQLERRMC".to_string(), 254, Kind::Text),
        ("SQLERRP".to_string(), 8, Kind::Text),
        ("SQLERRD".to_string(), 4, number(9)),
    ];
    all.extend("0123456789ABCDEF".chars().map(|c| (format!("SQLWARN{c}"), 1, Kind::Text)));
    all.push(("SQLCASYS1".to_string(), 16, Kind::Text));
    let place = |name: &str, address, size, kind| Place {
        name: name.into(),
        area: Area::External(external),
        address,
        size,
        kind: Rc::new(kind),
        subscripts: Vec::new(),
        cut: None,
        slides: None,
        part: None,
        item: None,
    };
    let (mut out, mut address) = (Vec::new(), 0);
    for (name, size, kind) in all {
        let mut p = place(&name, address, size, kind);
        let times = if name == "SQLERRD" { 6 } else { 1 };
        if times > 1 {
            p.subscripts = vec![Subscript { value: Expression::Number(Decimal::new(1, 0)), max: times as u64, stride: size }];
        }
        out.push(p);
        address += size * times;
    }
    let groups = [
        ("SQLCA", "SQLCAIDC", "SQLCASYS1"),
        ("SQLCAID", "SQLCAIDC", "SQLCAIDE"),
        ("SQLERRM", "SQLERRML", "SQLERRMC"),
        ("SQLWARN", "SQLWARN0", "SQLWARN7"),
        ("SQLEXT", "SQLWARN8", "SQLWARNF"),
    ];
    for (group, from, to) in groups {
        let of = |name: &str| out.iter().find(|p| p.name == name).expect("it is one of them");
        let (start, end) = (of(from).address, of(to).address + of(to).size);
        out.push(place(group, start, end - start, Kind::Text));
    }
    (address, out)
}

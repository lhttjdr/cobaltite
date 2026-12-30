//! Embedded SQL (group `lint.sql`).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::Tag;
use cobaltite_core::trees::Tree;
use cobaltite_semantics::dataflow::{own_select, query_of_with};
use cobaltite_semantics::flow::{Flow, Reach, StepId, StepKind};
use cobaltite_semantics::{text_of, Model, Program};

use crate::{DbColumn, Schema, Settings};

/// `SELECT *` or `SELECT t.*` whose columns go into host variables: by `INTO`, or by `FETCH` of a cursor.
/// The host variables take the columns by their order, so they no longer match when the columns of the
/// table change. Style. Not in a subquery, as in `EXISTS (SELECT * ...)`, nor in `INSERT ... SELECT *`.
pub const SELECT_STAR: &str = "lint.sql.select-star";

/// `UPDATE` or `DELETE` without `WHERE`, which changes every row. `WHERE CURRENT OF` is a `WHERE`. Style.
pub const NO_WHERE: &str = "lint.sql.no-where";

/// Embedded SQL with no WHENEVER SQLERROR in effect which goes to a paragraph, performs one or stops, and with
/// no test of SQLCODE or SQLSTATE which control can reach before the next SQL statement. Style: the error
/// is not handled.
pub const UNCHECKED: &str = "lint.sql.unchecked";

/// A character host variable (PIC X, A or alphanumeric-edited) shorter than the column which it gets, in a
/// SELECT ... INTO or a FETCH INTO of a cursor: fewer characters than the CHAR_LENGTH of a VARCHAR2 or CHAR
/// column of the table (docs/using/lint.md). Needs the database.
pub const HOST_LENGTH: &str = "lint.sql.host-length";

/// Text in the identification area, columns 73 to 80 and after, of a line of program text of a block of EXEC ORACLE or
/// `EXEC SQL` in fixed format, which is FORMAT=ANSI of Pro*COBOL: "columns 73 through 80 are ignored"
/// (Pro*COBOL Programmer's Guide 8.0.5, 3-2), and Cobaltite ignores them too, so a statement cut there is
/// read without the rest. Comment lines are left out, as all their text is comment.
pub const IDENTIFICATION_AREA: &str = "lint.sql.identification-area";

fn first_below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    if node.is_node_named(name) {
        return Some(node.clone());
    }
    node.children().into_iter().find_map(|c| first_below(&c, name))
}

/// The statement of `EXEC SQL`, but for its subqueries.
fn sql(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            // Their columns go to no host variable.
            "subquery" | "insertSource" => continue,
            "selectStatement" => {
                let all = c.children_named("selectList").iter().flat_map(|l| l.children()).find(|i| i.is_node_named("allColumns") || i.is_node_named("tableColumns"));
                if let Some(all) = all {
                    found.push((SELECT_STAR, all, "SELECT * into host variables, which no longer match when the columns of the table change".into()));
                }
            }
            "updateStatement" | "deleteStatement" => {
                // Oracle: the table can be an inline view, whose WHERE selects the rows to change.
                let inline_where = c.child_named("targetTable").is_some_and(|t| first_below(&t, "where").is_some());
                if !c.has_child("where") && !c.has_child("plsqlDeleteWhere") && !c.has_child("plsqlUpdateWhere") && !inline_where {
                    let text = if c.is_node_named("updateStatement") {
                        "UPDATE without WHERE changes every row of the table"
                    } else {
                        "DELETE without WHERE deletes every row of the table"
                    };
                    found.push((NO_WHERE, c.clone(), text.into()));
                }
            }
            _ => {}
        }
        sql(&c, found);
    }
}

/// Embedded SQL statements with no WHENEVER SQLERROR in effect, and whose SQLCODE or SQLSTATE is not tested
/// before the next SQL statement which control can reach. A WHENEVER "tests all executable SQL statements that
/// follow it in the source file" (Pro*COBOL Programmer's Guide 10.2, 8-15), so what holds at the end of a program
/// holds in the next one and in those which it contains.
fn unchecked_sql(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    let programs: HashMap<*const Tree, usize> = model.programs.iter().enumerate().map(|(i, p)| (Rc::as_ptr(&p.node), i)).collect();
    let checks: Vec<Checks> = model.programs.iter().enumerate().map(|(id, p)| Checks::new(model, p, id)).collect();
    let mut walk = SqlWalk { programs, checks, sqlerror: String::new(), found };
    for (id, p) in model.programs.iter().enumerate().filter(|(_, p)| p.parent.is_none()) {
        walk.walk(&p.node, id);
    }
}

/// What is needed to know whether a program tests SQLCODE after a statement.
struct Checks<'a> {
    flow: &'a Flow,
    /// None if the flow of control is not known: nothing is reported then.
    reach: Option<Reach>,
    /// Which step each EXEC SQL statement is.
    steps: HashMap<*const Tree, StepId>,
    runs_sql: Vec<bool>,
    tests: Vec<bool>,
}

impl<'a> Checks<'a> {
    fn new(model: &Model, p: &'a Program, id: usize) -> Checks<'a> {
        let flow = &p.flow;
        let reach = (flow.complete && !flow.entries.is_empty()).then(|| flow.reach());
        let mut steps = HashMap::new();
        let mut moves = HashSet::new();
        let (mut runs_sql, mut tests) = (vec![false; flow.steps.len()], vec![false; flow.steps.len()]);
        for (s, step) in flow.steps.iter().enumerate() {
            let StepKind::Statement(statement) = &step.kind else { continue };
            for exec in super::own_nodes(statement, &["execSQLStatement"]) {
                steps.insert(Rc::as_ptr(&exec), s);
                runs_sql[s] |= is_executable(&exec);
            }
            tests[s] = tests_sqlcode(statement);
            if moves_sqlcode(statement) {
                moves.insert(s);
            }
        }
        // By a condition-name too, a level 88 of the item, which can be one of a program around this one.
        let is_code = |name: &str| name.eq_ignore_ascii_case("SQLCODE") || name.eq_ignore_ascii_case("SQLSTATE");
        for owner in &model.programs {
            for u in owner.uses.iter().filter(|u| u.program == id && super::is_test(u) && owner.items[u.item].name.as_deref().is_some_and(is_code)) {
                if let Some(s) = u.step {
                    tests[s] = true;
                }
            }
        }
        // A copy which a condition tests: a common paragraph often gets the code so.
        for s in super::moves_to_tested(p, id, &moves) {
            tests[s] = true;
        }
        Checks { flow, reach, steps, runs_sql, tests }
    }

    fn is_tested(&self, exec: &Rc<Tree>, reach: &Reach) -> bool {
        let step = self.steps.get(&Rc::as_ptr(exec)).filter(|&&s| reach.steps[s]);
        step.is_some_and(|&s| super::tested_after(self.flow, reach, s, &|s| self.tests[s], &|s| self.runs_sql[s]))
    }
}

struct SqlWalk<'a> {
    programs: HashMap<*const Tree, usize>,
    checks: Vec<Checks<'a>>,
    /// The action of the last WHENEVER SQLERROR.
    sqlerror: String,
    found: &'a mut Vec<(&'static str, Rc<Tree>, String)>,
}

impl SqlWalk<'_> {
    fn walk(&mut self, node: &Rc<Tree>, program: usize) {
        for c in node.children() {
            if c.is_node_named("execSQLStatement") {
                self.statement(&c, program);
            } else {
                let program = self.programs.get(&Rc::as_ptr(&c)).copied().unwrap_or(program);
                self.walk(&c, program);
            }
        }
    }

    fn statement(&mut self, exec: &Rc<Tree>, program: usize) {
        if first_below(exec, "wheneverStatement").is_some() {
            let text = text_of(exec).to_uppercase();
            let mut words = text.split(|c: char| c.is_whitespace() || matches!(c, ':' | '.' | '-')).skip_while(|w| *w != "WHENEVER").skip(1);
            if words.find(|w| !w.is_empty()) == Some("SQLERROR") {
                self.sqlerror = words.find(|w| !w.is_empty()).unwrap_or_default().to_string();
            }
            return;
        }
        let checks = &self.checks[program];
        let Some(reach) = &checks.reach else { return };
        if !is_executable(exec) || matches!(self.sqlerror.as_str(), "GO" | "GOTO" | "DO" | "PERFORM" | "STOP") || checks.is_tested(exec, reach) {
            return;
        }
        self.found.push((UNCHECKED, exec.clone(), "EXEC SQL without WHENEVER SQLERROR, and SQLCODE or SQLSTATE is not tested after it".into()));
    }
}

/// Whether the statement runs: declarations and what is only for the precompiler do not. One which the grammar
/// does not know is taken as one which does.
fn is_executable(exec: &Rc<Tree>) -> bool {
    first_below(exec, "sqlStatement").is_none() || cobaltite_semantics::sets_sqlcode(exec)
}

/// Whether the statement itself tests SQLCODE or SQLSTATE: in a condition, or in the subjects and objects of
/// EVALUATE. What the statements in it do is a matter of their own steps.
fn tests_sqlcode(statement: &Rc<Tree>) -> bool {
    super::own_nodes(statement, &["condition", "until", "subject", "object"]).iter().any(|n| {
        let text = text_of(n).to_uppercase();
        without_literals(&text).split(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_'))).any(|w| w == "SQLCODE" || w == "SQLSTATE")
    })
}

/// The text without what is between quotation marks or apostrophes.
fn without_literals(text: &str) -> String {
    let mut quote = None;
    let outside = |c: char| match quote {
        Some(q) => {
            if c == q {
                quote = None;
            }
            ' '
        }
        None if matches!(c, '"' | '\'') => {
            quote = Some(c);
            ' '
        }
        None => c,
    };
    text.chars().map(outside).collect()
}

/// Whether the statement is a MOVE of SQLCODE or SQLSTATE, qualified or not.
fn moves_sqlcode(statement: &Rc<Tree>) -> bool {
    let sending = statement.child_named("moveStatement").and_then(|m| m.child_named("sending"));
    sending.and_then(|s| s.child_named("identifier")).is_some_and(|i| {
        let text = text_of(&i);
        let name = text.split(|c: char| c.is_whitespace() || c == '(').next().unwrap_or_default();
        name.eq_ignore_ascii_case("SQLCODE") || name.eq_ignore_ascii_case("SQLSTATE")
    })
}

/// What the rules of this group find in the tree.
pub(super) fn find(tree: &Rc<Tree>, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    fn walk(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
        if node.is_node_named("sqlStatement") {
            sql(node, found);
            return;
        }
        for c in node.children() {
            walk(&c, found);
        }
    }
    walk(tree, found);
    identification_area(tree, found);
}

/// Text in the identification area (columns 73 to 80 and after) of the lines of blocks of EXEC SQL and EXEC ORACLE in fixed format, one
/// finding a line (`IDENTIFICATION_AREA`). The tree has the identification area as tokens of its own, which
/// no statement node holds: they are matched to a block by their resource and line.
fn identification_area(tree: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    // The blocks of the sentence of 8.0.5, 3-2: EXEC SQL, and EXEC ORACLE as a statement (OPTION and the
    // others, read as text) or as a directive (DEFINE, IFDEF, IFNDEF, ELSE, ENDIF).
    fn blocks(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
        let oracle_text = node.is_node_named("execTextDataStatement")
            && node.child_named("textName").is_some_and(|n| n.all_text().trim().eq_ignore_ascii_case("ORACLE"));
        let oracle_directive = node.is_node_named("directive") && node.has_child("oracle");
        if node.is_node_named("execSQLStatement") || oracle_text || oracle_directive {
            out.push(node.clone());
            return;
        }
        for c in node.children() {
            blocks(&c, out);
        }
    }
    let mut all = Vec::new();
    blocks(tree, &mut all);
    let key = |t: &cobaltite_core::data::TokenRef| (t.start().resource().map(|r| r.to_string()), t.start().linenumber);
    // The lines with text of a block: not comment lines, whose text is all comment.
    let areas = [Tag::COMMENT, Tag::SEQUENCE_NUMBER_AREA, Tag::INDICATOR_AREA, Tag::IDENTIFICATION_AREA, Tag::END_OF_LINE];
    let lines: HashSet<(Option<String>, i32)> =
        all.iter().flat_map(|b| b.tokens()).filter(|t| !t.has_any_tag(&areas) && !t.text().trim().is_empty()).map(|t| key(&t)).collect();
    if lines.is_empty() {
        return;
    }
    let tokens = tree.tokens();
    for (i, t) in tokens.iter().enumerate() {
        if !t.has_tag(Tag::FIXED) || !lines.contains(&key(t)) {
            continue;
        }
        let shown: String = if t.has_tag(Tag::IDENTIFICATION_AREA) {
            t.text().trim_end().to_string()
        } else if t.has_tag(Tag::COMMENT) && t.start().position_in_line > 7 && t.end().position_in_line >= 73 {
            // A directive of one line (EXEC ORACLE IFDEF ... END-EXEC.) takes the rest of its line as one
            // comment, the identification area with it: the part from column 73.
            let skip = usize::try_from(73 - t.start().position_in_line).unwrap_or(0);
            t.text().chars().skip(skip).collect::<String>().trim_end().to_string()
        } else {
            continue;
        };
        if shown.trim().is_empty() {
            continue;
        }
        // A comment has no place of its own (`Place::of_node` skips comments): that of the directive, then.
        let node = match t.has_tag(Tag::IDENTIFICATION_AREA) {
            true => tree.find(t),
            false => all.iter().find(|b| b.is_node_named("directive") && b.tokens().iter().any(|x| !x.has_tag(Tag::COMMENT) && key(x) == key(t))).cloned(),
        };
        let Some(node) = node else { continue };
        // It can be the end of a password (`cobaltite_core::password`).
        let is_block = |b: &&Rc<Tree>| b.tokens().iter().any(|x| !x.has_any_tag(&areas) && key(x) == key(t));
        let is_secret = all.iter().find(is_block).is_some_and(|b| is_in_password(b, &tokens, i) || is_in_secret_comment(b, &tokens, i));
        let shown = if is_secret { "***" } else { shown.trim_start() };
        // The text before it goes up to the area without a space: a word may go on into it.
        let joined = t.has_tag(Tag::IDENTIFICATION_AREA)
            && !t.text().starts_with(char::is_whitespace)
            && i.checked_sub(1).map(|p| &tokens[p]).is_some_and(|p| key(p) == key(t) && !p.has_any_tag(&[Tag::END_OF_LINE, Tag::INDICATOR_AREA, Tag::SEQUENCE_NUMBER_AREA]) && !p.text().is_empty() && !p.text().ends_with(char::is_whitespace));
        let run_on = if joined { "; the text before it goes up to the identification area, so a word may be cut there" } else { "" };
        // The area is counted in columns of the line as read (tabs, bytes), and holds what follows column 80 too.
        let text = format!(
            "`{}` in the identification area of a line of EXEC SQL or EXEC ORACLE, which Pro*COBOL ignores with FORMAT=ANSI (\"columns 73 through 80 are ignored\", Programmer's Guide 8.0.5, 3-2), and so does Cobaltite: the statement is read without it{run_on}",
            shown
        );
        found.push((IDENTIFICATION_AREA, node, text));
    }
}

/// Whether the token `area` of `tokens` follows a comment on its line, which can have the begin of a password: the statement `block`, or it
/// with that comment, has to do with one.
fn is_in_secret_comment(block: &Rc<Tree>, tokens: &[cobaltite_core::data::TokenRef], area: usize) -> bool {
    let line = tokens[area].start().linenumber;
    let own = tokens[..area].iter().rev().take_while(|t| t.start().linenumber == line).filter(|t| t.has_tag(Tag::COMMENT));
    let mut comment: Vec<&str> = own.map(|t| t.text()).collect();
    comment.reverse();
    let (text, comment) = (text_of(block), comment.concat());
    !comment.is_empty() && [&text, &format!("{text}\n{comment}")].into_iter().any(|t| cobaltite_core::password::has_password(t))
}

/// Whether the token `area` of `tokens`, those of the tree, is within a password of the statement `block` if it is read with it.
fn is_in_password(block: &Rc<Tree>, tokens: &[cobaltite_core::data::TokenRef], area: usize) -> bool {
    let own = block.tokens();
    let place = |t: Option<&cobaltite_core::data::TokenRef>| t.and_then(|t| tokens.iter().position(|x| Rc::ptr_eq(x, t)));
    let (Some(first), Some(last)) = (place(own.first()), place(own.last())) else { return false };
    let mut text = String::new();
    let mut range = 0..0;
    for (i, t) in tokens.iter().enumerate().take(last.max(area) + 1).skip(first) {
        let start = text.len();
        if i == area || !t.has_any_tag(&[Tag::COMMENT, Tag::SEQUENCE_NUMBER_AREA, Tag::INDICATOR_AREA, Tag::IDENTIFICATION_AREA, Tag::END_OF_LINE]) {
            text += t.text();
        } else if t.has_tag(Tag::END_OF_LINE) {
            text.push('\n');
        }
        if i == area {
            range = start..text.trim_end().len();
        }
    }
    cobaltite_core::password::is_in_password(&text, &range)
}

/// What the rules of this group find in the model. `schema` is the database, if there is one.
pub(super) fn model_rules(model: &Model, settings: &Settings, schema: Option<&mut dyn Schema>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) -> Result<(), String> {
    unchecked_sql(model, found);
    if let Some(schema) = schema {
        if settings.severity(HOST_LENGTH) != crate::Severity::Off {
            host_length(model, schema, found)?;
        }
    }
    Ok(())
}

/// Host variables shorter than the columns which they get (docs/using/lint.md, lint.sql.host-length).
fn host_length(model: &Model, schema: &mut dyn Schema, found: &mut Vec<(&'static str, Rc<Tree>, String)>) -> Result<(), String> {
    let programs: HashSet<*const Tree> = model.programs.iter().map(|p| Rc::as_ptr(&p.node)).collect();
    for p in &model.programs {
        // The SELECT of each cursor declared in the program, by its name: after a WITH, not one of the queries in it.
        let mut cursors: HashMap<String, Rc<Tree>> = HashMap::new();
        fn declares(node: &Rc<Tree>, root: &Rc<Tree>, programs: &HashSet<*const Tree>, out: &mut HashMap<String, Rc<Tree>>) {
            if !Rc::ptr_eq(node, root) && programs.contains(&Rc::as_ptr(node)) {
                return;
            }
            if node.is_node_named("declareCursorStatement") {
                if let (Some(name), Some(select)) = (node.child_named("cursorName").and_then(|c| name_of(&c)), node.child_named("queryExpression").and_then(|q| own_select(&q))) {
                    out.insert(name, select);
                }
            }
            for c in node.children() {
                declares(&c, root, programs, out);
            }
        }
        declares(&p.node, &p.node, &programs, &mut cursors);
        fn walk(node: &Rc<Tree>, p: &cobaltite_semantics::Program, programs: &HashSet<*const Tree>, cursors: &HashMap<String, Rc<Tree>>, schema: &mut dyn Schema, found: &mut Vec<(&'static str, Rc<Tree>, String)>) -> Result<(), String> {
            if !Rc::ptr_eq(node, &p.node) && programs.contains(&Rc::as_ptr(node)) {
                return Ok(());
            }
            if node.is_node_named("selectStatement") {
                if let Some(into) = node.child_named("into") {
                    check_select(p, node, &host_specs(&into), schema, found)?;
                }
            } else if node.is_node_named("fetchStatement") {
                if let (Some(name), Some(into)) = (node.child_named("cursorName").and_then(|c| name_of(&c)), node.child_named("fetchInto")) {
                    if let Some(select) = cursors.get(&name) {
                        check_select(p, select, &host_specs(&into), schema, found)?;
                    }
                }
            }
            for c in node.children() {
                walk(&c, p, programs, cursors, schema, found)?;
            }
            Ok(())
        }
        walk(&p.node, p, &programs, &cursors, schema, found)?;
    }
    Ok(())
}

fn find_node(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    if node.is_node_named(name) {
        return Some(node.clone());
    }
    node.children().into_iter().find_map(|c| find_node(&c, name))
}

/// The text of `node` without spaces, in upper case.
fn compact(node: &Rc<Tree>) -> String {
    text_of(node).chars().filter(|c| !c.is_whitespace()).collect()
}

/// The name which a node has: its first `regularIdentifier`, in upper case.
fn name_of(node: &Rc<Tree>) -> Option<String> {
    let n = find_node(node, "regularIdentifier")?;
    let text = compact(&n).to_uppercase();
    (!text.is_empty()).then_some(text)
}

/// The host variables of INTO: its `hostParameterSpecification`s, in order.
fn host_specs(into: &Rc<Tree>) -> Vec<Rc<Tree>> {
    into.children().into_iter().filter(|c| c.is_node_named("hostParameterSpecification")).collect()
}

struct Table {
    owner: Option<String>,
    name: String,
    alias: Option<String>,
}

/// What stands after a table in FROM and gives columns of its own, so those of the table are not what the query gets.
const OWN_COLUMNS: &[&str] = &["hierarchiesClause", "pivotOrUnpivot", "rowPatternClause", "correlationColumns"];

/// The table which `tableReference` names, if the database can have it: not the name of a query of WITH, which is no table
/// also where the schema has one of that name, nor a table of a database link (`@`).
fn table_of(reference: &Rc<Tree>) -> Option<Table> {
    if OWN_COLUMNS.iter().any(|n| reference.has_child(n)) {
        return None;
    }
    let table = reference.child_named("tableName").filter(|t| query_of_with(t).is_none() && !t.has_child("catalogName") && !compact(t).contains('@'))?;
    let owner = match table.child_named("schemaName") {
        Some(schema) => Some(name_of(&schema)?),
        None => table.child_named("module").map(|m| compact(&m).to_uppercase()),
    };
    Some(Table { owner, name: name_of(&table.child_named("identifier")?)?, alias: reference.child_named("correlationName").and_then(|c| name_of(&c)) })
}

/// The tables of FROM which the database can have, without those of a subquery in it.
fn tables_of(select: &Rc<Tree>) -> Vec<Table> {
    let mut out = Vec::new();
    let Some(from) = select.child_named("from") else { return out };
    fn walk(node: &Rc<Tree>, out: &mut Vec<Table>) {
        if node.is_node_named("tableReference") {
            out.extend(table_of(node));
            if let Some(joined) = node.child_named("parenthesizedTableReference") {
                walk(&joined, out);
            }
            return;
        }
        if node.is_node_named("selectStatement") {
            return;
        }
        for c in node.children() {
            walk(&c, out);
        }
    }
    walk(&from, &mut out);
    out
}

/// A column of the select list: the schema and the table or alias before it, if any, and its name.
struct Column {
    schema: Option<String>,
    qualifier: Option<String>,
    name: String,
}

impl Column {
    /// Whether it can be of the table: an alias hides the name of the table, and only that name can have a schema.
    fn can_be_of(&self, table: &Table) -> bool {
        match (&self.schema, &self.qualifier) {
            (_, None) => true,
            (None, Some(q)) => table.alias.as_ref().unwrap_or(&table.name) == q,
            (Some(s), Some(q)) => table.alias.is_none() && table.name == *q && table.owner.as_ref().is_none_or(|o| o == s),
        }
    }
}

/// The columns of the select list, if all are plain column references.
fn select_columns(select: &Rc<Tree>) -> Option<Vec<Column>> {
    let list = select.child_named("selectList")?;
    let mut out = Vec::new();
    for c in list.children() {
        if !c.is_node() || c.is_node_named("unknown") {
            continue;
        }
        // The tables of another database are not asked for, and an attribute of an object is no column.
        if !c.is_node_named("columnReference") || c.has_child("catalogQualifier") {
            return None;
        }
        let part = |name: &str| c.child_named(name).and_then(|p| name_of(&p));
        out.push(Column { schema: part("schemaQualifier"), qualifier: part("tableQualifier"), name: part("identifier")? });
    }
    (!out.is_empty()).then_some(out)
}

/// The character host variable of a hostParameterSpecification: its name, and its characters.
fn host_variable(p: &cobaltite_semantics::Program, spec: &Rc<Tree>) -> Option<(String, u64)> {
    let name = spec.child_named("hostParameterName").and_then(|h| name_of(&h))?;
    let mut own = p.items.iter().filter(|i| i.name.as_deref() == Some(name.as_str()));
    let item = own.next()?;
    if own.next().is_some() || item.occurs.is_some() {
        return None;
    }
    let mut up = item.parent;
    while let Some(i) = up {
        if p.items[i].occurs.is_some() {
            return None;
        }
        up = p.items[i].parent;
    }
    let picture = item.picture.as_ref()?;
    use cobaltite_semantics::Category;
    if !matches!(picture.category, Category::Alphanumeric | Category::AlphanumericEdited | Category::Alphabetic) {
        return None;
    }
    Some((name, u64::from(picture.positions)))
}

/// Checks the select list of `select` against the host variables of `specs`.
fn check_select(p: &cobaltite_semantics::Program, select: &Rc<Tree>, specs: &[Rc<Tree>], schema: &mut dyn Schema, found: &mut Vec<(&'static str, Rc<Tree>, String)>) -> Result<(), String> {
    let Some(columns) = select_columns(select) else { return Ok(()) };
    let tables = tables_of(select);
    if tables.is_empty() || columns.len() != specs.len() {
        return Ok(());
    }
    for (column, spec) in columns.iter().zip(specs) {
        let Some((host, host_characters)) = host_variable(p, spec) else { continue };
        // E.A.B with E a name of FROM: the attribute B of an object in the column A.
        if column.schema.as_ref().is_some_and(|s| tables.iter().any(|t| t.alias.as_ref().unwrap_or(&t.name) == s)) {
            continue;
        }
        let mut matches: Vec<(String, DbColumn)> = Vec::new();
        for t in tables.iter().filter(|t| column.can_be_of(t)) {
            if let Some(col) = schema.columns(t.owner.as_deref(), &t.name)?.into_iter().find(|c| c.name.eq_ignore_ascii_case(&column.name)) {
                let owner = t.owner.as_ref().map(|o| format!("{o}.")).unwrap_or_default();
                matches.push((format!("{owner}{}", t.name), col));
            }
        }
        if matches.len() != 1 {
            continue;
        }
        let (table, col) = matches.remove(0);
        let kind = col.data_type.to_uppercase();
        if !matches!(kind.as_str(), "VARCHAR2" | "CHAR") {
            continue;
        }
        if host_characters < col.char_length {
            let text = format!(
                "host variable {host} has {host_characters} characters, shorter than column {table}.{}: {} of {} characters (data length {} bytes)",
                col.name, col.data_type, col.char_length, col.data_length
            );
            found.push((HOST_LENGTH, spec.clone(), text));
        }
    }
    Ok(())
}

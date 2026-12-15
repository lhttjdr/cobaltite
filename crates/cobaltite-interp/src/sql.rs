//! EXEC SQL. There is no database: a [`Description`] of the input has the
//! answers. Nothing here knows what a statement does, only its text.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_ir::{
    occurrence, Address, Descriptor, FetchFrom, Host, HostValue, Place, Position, Query, Sql, SqlAction, SqlArea, SqlNumber, SqlOutcome, SqlText,
};

use cobaltite_runtime::{display_as, Decimal, Kind, Number, Repr, SignPlace, Style};

use crate::description::{words, Answer, Cell, Column, Description, Ending, Value};
use crate::{Machine, Problem, Result1};

/// An SQL statement which was executed.
#[derive(Clone, Debug)]
pub struct Statement {
    /// The index of the program.
    pub program: usize,
    pub position: Position,
    /// Its step in the flow of the program.
    pub step: usize,
    /// As it is in the program.
    pub text: String,
    /// If it is a PREPARE or EXECUTE IMMEDIATE: the statement which the program
    /// has put together.
    pub dynamic: Option<String>,
    /// If it is an EXECUTE, EXECUTE IMMEDIATE or FETCH: the dynamic statement
    /// which is executed, or the one which the row comes from.
    pub executes: Option<String>,
    /// The host variables which it uses, and what was in them. `None` for NULL.
    pub values: Vec<(String, Option<String>)>,
    /// `None` if the description does not have what it needs, so that the
    /// program did not get any further.
    pub code: Option<i32>,
}

/// What the statements of all programs have left behind.
#[derive(Default)]
pub(crate) struct Session {
    /// The text of each prepared statement, by its source and name. All programs of a
    /// source can use it, as the documents of the precompilers tell: for Db2 "Scope of a
    /// statement name" at PREPARE, for Pro*COBOL DECLARE STATEMENT, for HiRDB the notes of
    /// PREPARE.
    prepared: HashMap<(usize, String), String>,
    /// The cursors which are open, in the same way.
    open: HashMap<(usize, String), Open>,
    /// How the last statement ended.
    pub outcome: Option<SqlOutcome>,
}

struct Open {
    /// Of the prepared statement, if it is for one.
    text: Option<String>,
    rows: Rc<[Vec<Cell>]>,
    /// Where it can be. There is more than one if the documents do not agree.
    at: Vec<At>,
    /// The rows of the last rowset.
    size: i64,
    /// All which were fetched.
    fetched: usize,
    /// COMMIT does not close it.
    holds: bool,
    /// It can have been closed by this.
    ended_by: Option<&'static str>,
}

/// The rows which a cursor is on, from 1 on. Both are 0 before the first row, and one
/// more than there are rows after the last one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct At {
    first: i64,
    last: i64,
}

impl At {
    fn row(n: i64) -> At {
        At { first: n, last: n }
    }
}

/// [`FetchFrom`] with the numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    Next,
    Prior,
    First,
    Last,
    Current,
    Before,
    After,
    Absolute(i64),
    Relative(i64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
    All,
    /// There are no more rows.
    NotAll,
    /// Not as many as a rowset before this one needs.
    NotAllBefore,
}

/// What a FETCH gets: the first and the last row, which is less if there are none, and
/// where the cursor is then. `size` is that of a rowset.
///
/// As in the description of FETCH in the SQL Reference of Db2 for z/OS. The other
/// precompilers do not tell as much. A FETCH after the end leaves the cursor where it is
/// by the tables there, and puts it after the last row by "Cursor positioning".
fn fetched(at: At, start: Start, size: Option<i64>, total: i64) -> Result<(At, Found, Vec<At>), &'static str> {
    let (before, after) = (At::row(0), At::row(total + 1));
    let none = |to: Vec<At>| Ok((At { first: 1, last: 0 }, Found::NotAll, to));
    let is_off = at.first < 1 || at.first > total;
    let n = size.unwrap_or(1);
    let from = match start {
        Start::Before => return Ok((At { first: 1, last: 0 }, Found::All, vec![before])),
        Start::After => return Ok((At { first: 1, last: 0 }, Found::All, vec![after])),
        Start::Next => {
            // A single row is relative to the first one of a rowset.
            let last = if size.is_some() { at.last } else { at.first };
            if last >= total {
                return none(vec![at, after]);
            }
            last + 1
        }
        Start::Prior => {
            if at.first <= 1 {
                return none(vec![at, before]);
            }
            let first = at.first - n;
            let rows = At { first: first.max(1), last: at.first - 1 };
            return Ok((rows, if first < 1 { Found::NotAllBefore } else { Found::All }, vec![rows]));
        }
        Start::First | Start::Last if total == 0 => return none(vec![at, before, after]),
        Start::First => 1,
        Start::Last => {
            let first = total + 1 - n;
            let rows = At { first: first.max(1), last: total };
            return Ok((rows, if first < 1 { Found::NotAll } else { Found::All }, vec![rows]));
        }
        Start::Current | Start::Relative(0) if is_off => return none(vec![at]),
        Start::Current => at.first,
        Start::Absolute(0) if size.is_some() => return Err("a rowset cannot start at row 0"),
        Start::Absolute(n) if n >= 0 => n,
        Start::Absolute(n) if size.is_some() && total + 1 + n < 1 => return Err("a rowset cannot start before the first row"),
        Start::Absolute(n) => total + 1 + n,
        // The cursor can be before the first or after the last row, and stays there.
        Start::Relative(n) if is_off && (at.first < 1) == (n < 0) => return none(vec![at]),
        Start::Relative(n) => at.first + n,
    };
    match from {
        from if from < 1 => none(vec![before]),
        from if from > total => none(vec![after]),
        from => {
            let last = from + n - 1;
            let rows = At { first: from, last: last.min(total) };
            Ok((rows, if last > total { Found::NotAll } else { Found::All }, vec![rows]))
        }
    }
}

/// The rows which are put into host variables, and how the statement ended.
#[derive(Default)]
struct Result2 {
    rows: Vec<Vec<Cell>>,
    ending: Ending,
    /// For SQLERRD(3), if it tells how many rows there are.
    count: Option<usize>,
    /// For SQLERRD(2), the rows of the result table of a scrollable cursor, or why it is
    /// not known whether Db2 tells them.
    total: Option<Result<i64, String>>,
    /// What DESCRIBE tells.
    columns: Option<Vec<Column>>,
    /// It is what there is for any other statement.
    is_other: bool,
}

/// What comes after `FOR :N`.
fn without_count(words: &[String]) -> &[String] {
    const STARTS: [&str; 5] = ["INSERT", "UPDATE", "DELETE", "FETCH", "EXECUTE"];
    if !words.first().is_some_and(|w| w == "FOR") {
        return words;
    }
    // The name of the host variable can have such a word in it.
    let joins = |i: usize| words.get(i).is_some_and(|w| w == "-" || w == ":");
    let start = (2..words.len()).find(|&i| STARTS.contains(&words[i].as_str()) && !joins(i - 1) && !joins(i + 1));
    start.map_or(words, |i| &words[i..])
}

/// Whether this is what an answer is for.
fn is_value(wanted: &Cell, value: &Option<String>) -> bool {
    match (wanted, value) {
        (Cell::Null, value) => value.is_none(),
        (Cell::Value(_), None) => false,
        (Cell::Value(Value::Number(n)), Some(v)) => Decimal::parse(v.trim()).is_some_and(|v| v.compare(*n).is_eq()),
        (Cell::Value(Value::Text(t)), Some(v)) => t.trim_end_matches(' ') == v.trim_end_matches(' '),
        (Cell::Value(Value::Bytes(_)), _) => unreachable!("there are none in a description"),
    }
}

fn wrong<T>(text: String) -> Result1<T> {
    Err(Problem::Text(text))
}

/// The start of a text, for messages.
fn short(text: &str) -> String {
    let start: String = text.chars().take(100).collect();
    if start.len() < text.len() { format!("{start}...") } else { start }
}

impl Machine<'_> {
    pub(crate) fn sql(&mut self, s: &Sql, position: &Position) -> Result1<()> {
        let through;
        let s = match &s.through {
            None => s,
            Some((d, is_into)) => {
                let hosts = self.in_sqlda(d)?;
                let (uses, into) = if *is_into { (s.uses.clone(), hosts) } else { ([s.uses.clone(), hosts].concat(), s.into.clone()) };
                through = Sql { uses, into, through: None, ..s.clone() };
                &through
            }
        };
        let Some(d) = &self.described else { return wrong("EXEC SQL needs a description of the input".into()) };
        let description = d.description.clone();
        let id = self.current.program;
        let dynamic = match &s.action {
            SqlAction::Prepare { from, .. } | SqlAction::ExecuteImmediate { from } => Some(self.dynamic_text(from)?),
            _ => None,
        };
        // For how many rows it uses tables.
        let used = match (&s.rows, &s.action) {
            (None, _) | (_, SqlAction::Fetch { .. }) => None,
            (Some(_), _) if !s.into.is_empty() => None,
            (Some(_), _) => Some(self.row_count(s, None)?),
        };
        let mut values = self.host_values(&s.uses, used)?;
        // What else it can be found by: the statement which it executes.
        let mut other = None;
        match &s.action {
            SqlAction::ExecuteImmediate { .. } => other = dynamic.clone(),
            SqlAction::Prepare { .. } if s.describes.is_some() => other = dynamic.clone(),
            SqlAction::ExecutePrepared { name } | SqlAction::Describe { name } => other = Some(self.prepared(name)?),
            SqlAction::Open { cursor } => match &self.programs[id].cursors[*cursor].query {
                Query::Prepared(name) => other = Some(self.prepared(name)?),
                Query::Text { text, uses } if s.uses.is_empty() => {
                    values.extend(self.host_values(uses, None)?);
                    other = Some(text.clone());
                }
                // USING gives the values of the host variables of the query, one for one.
                Query::Text { text, uses } => {
                    let cursor = &self.programs[id].cursors[*cursor];
                    let source = self.programs[id].source;
                    let declared = match cursor.is_foreign {
                        false => Some(uses),
                        true => self.programs.iter().filter(|p| p.source == source).flat_map(|p| &p.cursors).find_map(|c| match &c.query {
                            Query::Text { uses, .. } if c.name == cursor.name && !c.is_foreign => Some(uses),
                            _ => None,
                        }),
                    };
                    let Some(declared) = declared else { return wrong(format!("the declaration of the cursor {} is not found", cursor.name)) };
                    if declared.len() != values.len() {
                        let (m, n) = (values.len(), declared.len());
                        return wrong(format!("not supported: OPEN {} with {m} host variables in USING, but its query has {n}", cursor.name));
                    }
                    values = declared.iter().map(|h| h.name.clone()).zip(values.into_iter().map(|(_, v)| v)).collect();
                    other = Some(text.clone());
                }
            },
            _ => {}
        }
        let executes = match &s.action {
            SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. } => other.clone(),
            SqlAction::Fetch { cursor, .. } => self.sql.open.get(&self.cursor_key(*cursor)).and_then(|o| o.text.clone()),
            _ => None,
        };
        if let Some(all) = self.described.as_mut().and_then(|d| d.statements.as_mut()) {
            let (position, text, dynamic, values) = (position.clone(), s.text.clone(), dynamic.clone(), values.clone());
            all.push(Statement { program: id, position, step: s.step, text, dynamic, executes, values, code: None });
        }
        let mut result = self.answered(s, other.as_deref(), &values, &description)?;
        let code = result.ending.code;
        if !s.into.is_empty() {
            let is_table = s.into.iter().any(|h| h.occurs.is_some());
            for (i, row) in result.rows.iter().enumerate() {
                self.put_row(s, is_table.then_some(i as u64 + 1), row)?;
            }
        }
        let what = match &s.action {
            SqlAction::Prepare { .. } | SqlAction::Describe { .. } => words(&s.text),
            _ => words(other.as_deref().unwrap_or(&s.text)),
        };
        let what = without_count(&what);
        let is = |words: &[String], word: &str| words.first().is_some_and(|w| w == word);
        let has = |word: &str| what.iter().any(|w| w == word);
        // Each of them is a row, whatever there is for other statements.
        if let Some(n) = used.filter(|_| code == 0 && is(what, "INSERT") && has("VALUES") && !has("SELECT")) {
            if result.is_other || result.ending.rows.is_none() {
                result.ending.rows = Some(n as i32);
            }
        }
        if let (Some(d), true) = (&s.describes, code >= 0) {
            let Some(columns) = &result.columns else {
                return wrong(format!("the description of the input needs an answer with `columns` for {}", short(&s.text)));
            };
            self.describe(d, columns)?;
        }
        self.tell(&result, what, s, &description)?;
        self.sql.outcome = match code {
            0 => None,
            c if c == description.not_found => Some(SqlOutcome::NotFound),
            c if c < 0 => Some(SqlOutcome::Error),
            _ => Some(SqlOutcome::Warning),
        };
        if let SqlAction::Prepare { name, .. } = &s.action {
            let key = (self.programs[id].source, name.clone());
            match dynamic {
                Some(text) if code >= 0 => self.sql.prepared.insert(key, text),
                _ => self.sql.prepared.remove(&key),
            };
        }
        // Whether cursors are still open after this depends on the database.
        let ended_by = match () {
            _ if code < 0 => None,
            _ if is(what, "COMMIT") => Some("COMMIT"),
            _ if is(what, "ROLLBACK") && !what.iter().any(|w| w == "SAVEPOINT") => Some("ROLLBACK"),
            _ => None,
        };
        if let Some(by) = ended_by {
            self.closes_cursors(by, by == "ROLLBACK");
        }
        if let Some(last) = self.described.as_mut().and_then(|d| d.statements.as_mut()).and_then(|all| all.last_mut()) {
            last.code = Some(code);
        }
        Ok(())
    }

    /// After a unit of work, which ended by this.
    fn closes_cursors(&mut self, by: &'static str, all: bool) {
        for open in self.sql.open.values_mut() {
            if all || !open.holds {
                open.ended_by.get_or_insert(by);
            }
        }
    }

    /// EXEC CICS SYNCPOINT is for the database as well.
    pub(crate) fn ends_unit(&mut self, rolls_back: bool) {
        self.closes_cursors(if rolls_back { "SYNCPOINT ROLLBACK" } else { "SYNCPOINT" }, rolls_back);
    }

    /// The text of a prepared statement.
    fn prepared(&self, name: &str) -> Result1<String> {
        match self.sql.prepared.get(&(self.programs[self.current.program].source, name.to_string())) {
            Some(text) => Ok(text.clone()),
            None => wrong(format!("the statement {name} is not prepared")),
        }
    }

    /// Which of the open cursors one of this program is.
    fn cursor_key(&self, cursor: usize) -> (usize, String) {
        let p = &self.programs[self.current.program];
        (p.source, p.cursors[cursor].name.clone())
    }

    /// An integer in an SQL statement.
    fn sql_number(&self, n: &SqlNumber) -> Result1<i64> {
        match n {
            SqlNumber::Constant(n) => Ok(*n),
            SqlNumber::Host(h) => {
                let HostValue::Item(p) = &h.value else { unreachable!("is a number") };
                let n = self.number(p)?.to_integer().and_then(|n| i64::try_from(n).ok());
                n.map_or_else(|| wrong(format!("{} is too large", h.name)), Ok)
            }
        }
    }

    /// For how many rows a statement is. `otherwise`: if it has a rowset, but does not
    /// tell that.
    fn row_count(&self, s: &Sql, otherwise: Option<i64>) -> Result1<u64> {
        let Some(rows) = &s.rows else { return Ok(otherwise.unwrap_or(1) as u64) };
        let n = match (&rows.wanted, otherwise, rows.most) {
            (Some(n), ..) => self.sql_number(n)?,
            (None, Some(n), _) => n,
            (None, None, most) => most.expect("it has tables or tells the number") as i64,
        };
        let text = short(&s.text);
        match u64::try_from(n).ok().filter(|n| (1..=32767).contains(n)) {
            None => wrong(format!("the number of rows is {n}, and has to be from 1 to 32767: {text}")),
            Some(n) if rows.most.is_some_and(|most| n > most) => {
                wrong(format!("there are {n} rows, but a table only has {}: {text}", rows.most.unwrap_or_default()))
            }
            Some(n) => Ok(n),
        }
    }

    // -- answers -------------------------------------------------------------

    fn answered(&mut self, s: &Sql, other: Option<&str>, values: &[(String, Option<String>)], description: &Description) -> Result1<Result2> {
        let id = self.current.program;
        let answer = self.answer(s, other, values, description);
        let only = |ending: &Ending| Ok(Result2 { ending: ending.clone(), ..Result2::default() });
        let for_others = || Result2 { ending: description.other_sql.clone().unwrap_or_default(), is_other: true, ..Result2::default() };
        if let Ok(a) = &answer {
            if !a.sets.is_empty() && !matches!(s.action, SqlAction::Call) {
                let text = short(&s.text);
                return wrong(format!("the answer in line {} of the description of the input has `sets`, which is only for CALL: {text}", a.line));
            }
        }
        match s.action {
            _ if s.describes.is_some() => match answer {
                Ok(a) => Ok(Result2 { ending: a.ending.clone(), columns: a.columns.clone(), ..Result2::default() }),
                Err(e) => Err(e),
            },
            SqlAction::Open { cursor } => {
                let key = self.cursor_key(cursor);
                if let Some(Open { ended_by: None, .. }) = self.sql.open.get(&key) {
                    // Some databases open it again.
                    let name = &self.programs[id].cursors[cursor].name;
                    return wrong(format!("the cursor {name} is open already, and what happens then is not supported"));
                }
                let a = answer?;
                if a.ending.code < 0 {
                    return only(&a.ending);
                }
                let Some(rows) = &a.rows else { return self.lacks(a, "rows", "a cursor is opened") };
                let c = &self.programs[id].cursors[cursor];
                let text = other.filter(|_| matches!(c.query, Query::Prepared(_))).map(str::to_string);
                let open = Open { text, rows: rows.clone(), at: vec![At::row(0)], size: 1, fetched: 0, holds: c.holds, ended_by: None };
                self.sql.open.insert(key, open);
                only(&a.ending)
            }
            SqlAction::Fetch { cursor, ref from, is_rowset } => {
                let key = self.cursor_key(cursor);
                let name = &key.1;
                let is_table = s.into.iter().any(|h| h.occurs.is_some());
                let size = match self.sql.open.get(&key) {
                    _ if !is_rowset => None,
                    open => Some(open.map_or(1, |o| o.size)),
                };
                let n = (is_rowset || is_table).then(|| self.row_count(s, size)).transpose()?.map(|n| n as i64);
                let start = match from {
                    FetchFrom::Next => Start::Next,
                    FetchFrom::Prior => Start::Prior,
                    FetchFrom::First => Start::First,
                    FetchFrom::Last => Start::Last,
                    FetchFrom::Current => Start::Current,
                    FetchFrom::Before => Start::Before,
                    FetchFrom::After => Start::After,
                    FetchFrom::Absolute(n) => Start::Absolute(self.sql_number(n)?),
                    FetchFrom::Relative(n) => Start::Relative(self.sql_number(n)?),
                };
                let c = &self.programs[id].cursors[cursor];
                let may_count = c.scrolls && c.counts_rows != Some(false);
                if let Ok(a) = answer {
                    let mut result = match n {
                        _ if s.into.is_empty() => match a.rows {
                            Some(_) => return wrong(format!("the answer in line {} of the description of the input has rows, but this statement does not get any: {}", a.line, short(&s.text))),
                            None => Result2 { ending: a.ending.clone(), ..Result2::default() },
                        },
                        None => self.single_row(s, a, description)?,
                        Some(n) => self.several_rows(s, a, n as usize, description)?,
                    };
                    if n.is_some() && !s.into.is_empty() && !is_rowset && result.ending.code >= 0 {
                        // That of Oracle and HiRDB is for all which were fetched so far.
                        let open = self.sql.open.get_mut(&key);
                        let all = open.map_or(result.rows.len(), |o| {
                            o.fetched += result.rows.len();
                            o.fetched
                        });
                        result.count = Some(all);
                    }
                    if may_count {
                        let why = format!("whether Db2 tells the rows of the cursor {name} in SQLERRD(1) and SQLERRD(2) after this FETCH is not known, as it has its own answer in the description of the input: {}", short(&s.text));
                        result.total = Some(Err(why));
                    }
                    return Ok(result);
                }
                let counts_rows = c.counts_rows;
                match self.sql.open.get_mut(&key) {
                    None => wrong(format!("the cursor {name} is not open, and the description of the input has no answer for {}", s.text)),
                    Some(Open { ended_by: Some(by), .. }) => wrong(format!(
                        "whether the cursor {name} is still open after {by} depends on the database: the description of the input needs an answer for {}",
                        s.text
                    )),
                    Some(open) => {
                        let total = open.rows.len() as i64;
                        let all = open.at.iter().map(|&at| fetched(at, start, n, total)).collect::<Result<Vec<_>, _>>();
                        let all = match all {
                            Ok(all) => all,
                            Err(why) => return wrong(format!("not supported: {why}: {}", short(&s.text))),
                        };
                        let (rows, found, _) = all[0];
                        if all.iter().any(|x| (x.0, x.1) != (rows, found)) {
                            return wrong(format!(
                                "where the cursor {name} is after a FETCH beyond its rows is not certain: the description of the input needs an answer for {}",
                                short(&s.text)
                            ));
                        }
                        open.at.clear();
                        for at in all.into_iter().flat_map(|x| x.2) {
                            // Without ROWSET it is on the last one of several rows.
                            let at = if is_rowset { at } else { At::row(at.last) };
                            if !open.at.contains(&at) {
                                open.at.push(at);
                            }
                        }
                        if !matches!(start, Start::Before | Start::After) {
                            open.size = n.filter(|_| is_rowset).unwrap_or(1);
                        }
                        let rows = open.rows[rows.first as usize - 1..rows.last as usize].to_vec();
                        open.fetched += rows.len();
                        let ending = match found {
                            Found::All => Ending::default(),
                            Found::NotAll => Ending { code: description.not_found, ..Ending::default() },
                            Found::NotAllBefore => Ending { code: 20237, state: Some("02504".into()), ..Ending::default() },
                        };
                        let count = n.map(|_| if is_rowset { rows.len() } else { open.fetched });
                        // After the last row, and after FETCH LAST, the description of FETCH in the
                        // SQL Reference of Db2 for z/OS has the rows of the result table in
                        // SQLERRD1 and SQLERRD2. On the last row by another FETCH it is not clear.
                        let after = open.at == [At::row(total + 1)];
                        let is_last = start == Start::Last && found == Found::All;
                        let on_last = open.at.iter().any(|at| at.last >= total);
                        let total = match counts_rows {
                            Some(true) if after || is_last => Some(Ok(total)),
                            Some(true) if on_last => Some(Err(format!("whether Db2 tells the rows of the cursor {name} in SQLERRD(1) and SQLERRD(2) when a FETCH other than LAST ends on the last row is not clear: {}", short(&s.text)))),
                            None if after || is_last || on_last => Some(Err(format!("whether Db2 tells the rows of the cursor {name} in SQLERRD(1) and SQLERRD(2) is not known, as it is neither INSENSITIVE nor SENSITIVE STATIC: {}", short(&s.text)))),
                            _ => None,
                        };
                        Ok(Result2 { rows, ending, count, total, ..Result2::default() })
                    }
                }
            }
            SqlAction::Close { cursor } => {
                let key = self.cursor_key(cursor);
                let open = self.sql.open.remove(&key);
                match (answer, open) {
                    (Ok(a), _) => only(&a.ending),
                    (_, Some(Open { ended_by: None, .. })) => Ok(Result2::default()),
                    (Err(e), _) => if description.other_sql.is_some() { Ok(for_others()) } else { Err(e) },
                }
            }
            // It can set something, which has to be told.
            SqlAction::Call if !s.uses.is_empty() => {
                let a = answer?;
                self.set_by_call(s, a)?;
                only(&a.ending)
            }
            _ if s.into.iter().any(|h| h.occurs.is_some()) => {
                let (a, n) = (answer?, self.row_count(s, None)? as usize);
                let given = a.rows.as_ref().map_or(n, |r| r.len());
                if (1..n).contains(&given) && !a.tells_code {
                    // The documents do not have it.
                    return self.lacks(a, "sqlcode", "there are less rows than in the tables");
                }
                self.several_rows(s, a, n, description)
            }
            _ if !s.into.is_empty() => self.single_row(s, answer?, description),
            _ => match answer {
                Ok(Answer { rows: Some(_), line, .. }) => {
                    wrong(format!("the answer in line {line} of the description of the input has rows, but this statement does not get any: {}", short(&s.text)))
                }
                Ok(a) => only(&a.ending),
                Err(e) => if description.other_sql.is_some() { Ok(for_others()) } else { Err(e) },
            },
        }
    }

    fn lacks<T>(&self, a: &Answer, what: &str, when: &str) -> Result1<T> {
        wrong(format!("the answer in line {} of the description of the input needs `{what}`, as {when}", a.line))
    }

    /// For a statement which has INTO with tables, for `n` rows.
    fn several_rows(&self, s: &Sql, a: &Answer, n: usize, description: &Description) -> Result1<Result2> {
        let mut ending = a.ending.clone();
        let rows = match a.rows.as_deref() {
            None if ending.code < 0 || ending.code == description.not_found => &[],
            None => return self.lacks(a, "rows", "this statement gets rows"),
            Some(all) if all.len() > n => {
                let text = short(&s.text);
                return wrong(format!("the answer in line {} of the description of the input has {} rows, but this statement gets {n}: {text}", a.line, all.len()));
            }
            Some(all) => all,
        };
        if rows.len() < n && !a.tells_code {
            ending.code = description.not_found;
        }
        let count = (ending.code >= 0).then_some(rows.len());
        Ok(Result2 { rows: rows.to_vec(), ending, count, ..Result2::default() })
    }

    /// For a statement which has INTO.
    fn single_row(&self, s: &Sql, a: &Answer, description: &Description) -> Result1<Result2> {
        let ending = a.ending.clone();
        match a.rows.as_deref() {
            Some([]) if ending.code == 0 => {
                Ok(Result2 { ending: Ending { code: description.not_found, ..ending }, ..Result2::default() })
            }
            None if ending.code < 0 || ending.code == description.not_found => Ok(Result2 { ending, ..Result2::default() }),
            None => self.lacks(a, "rows", "this statement gets a row"),
            Some([one]) => Ok(Result2 { rows: vec![one.clone()], ending, ..Result2::default() }),
            Some(all) => wrong(format!(
                "the answer in line {} of the description of the input has {} rows, but this statement gets one: {}",
                a.line,
                all.len(),
                short(&s.text)
            )),
        }
    }

    /// Finds the next answer for a statement, by its text or by the one which
    /// it executes, and by what is in its host variables.
    fn answer<'d>(
        &mut self,
        s: &Sql,
        other: Option<&str>,
        values: &[(String, Option<String>)],
        description: &'d Description,
    ) -> Result1<&'d Answer> {
        let d = self.described.as_mut().expect("the description is from there");
        let own = words(&s.text);
        let other_words = other.map(words);
        let fits = |a: &Answer| {
            let is_own = a.fits(&own) || a.fits(without_count(&own));
            let is_other = other_words.as_ref().is_some_and(|t| a.fits(t));
            // The rows of a query are not for DESCRIBE, nor are its columns for OPEN.
            match (s.describes.is_some(), a.columns.is_some()) {
                (true, true) | (false, false) => is_own || is_other,
                (true, false) => is_own && a.rows.is_none(),
                (false, true) => false,
            }
        };
        let mut other_values = 0;
        let mut found = Vec::new();
        for (i, a) in description.sql.iter().enumerate().filter(|(_, a)| fits(a)) {
            let mut is_it = true;
            for (name, wanted) in &a.with {
                let is_name = |n: &str| n.trim_start_matches(':').eq_ignore_ascii_case(name);
                let Some((_, value)) = values.iter().find(|(n, _)| is_name(n)) else {
                    let text = short(&s.text);
                    return wrong(format!("the answer in line {} of the description of the input has {name} in `with`, which this does not use: {text}", a.line));
                };
                is_it &= is_value(wanted, value);
            }
            if is_it { found.push((i, a)) } else { other_values += 1 }
        }
        let all = || found.iter().copied();
        if let Some((i, a)) = all().find(|(i, a)| a.repeats || d.answers[*i] == 0) {
            d.answers[i] += 1;
            return Ok(a);
        }
        let mut text = match all().count() {
            0 if other_values > 0 => {
                let shown: Vec<_> = values.iter().map(|(name, v)| format!("{name} = {}", v.as_deref().unwrap_or("NULL"))).collect();
                format!("the description of the input has no answer with {} for {}", shown.join(", "), short(&s.text))
            }
            0 => format!("the description of the input has no answer for {}", short(&s.text)),
            n => format!("the description of the input has an answer for this {n} times, but not once more: {}", short(&s.text)),
        };
        if let Some(other) = other {
            text += &format!(", which is {}", short(other));
        }
        wrong(text)
    }

    // -- host variables ------------------------------------------------------

    /// What is in a host variable, as a text.
    fn host_value(&self, h: &Host) -> Result1<Option<String>> {
        if let Some(i) = &h.indicator {
            if self.number(i)?.is_negative() {
                return Ok(None);
            }
        }
        match &h.value {
            HostValue::Varying { .. } => self.host_text(&h.value).map(Some),
            HostValue::Item(p) => match &*p.kind {
                Kind::Number(_) => Ok(Some(crate::functions::written(self.number(p)?))),
                Kind::Floating(f) if f.is_hexadecimal() => {
                    Ok(Some(crate::functions::written(self.evaluate(&cobaltite_ir::Expression::Item(p.clone()))?)))
                }
                Kind::Floating(_) => {
                    let shown = display_as(Style::Readable, &p.kind, &self.memory[self.range(p)?])?;
                    Ok(Some(String::from_utf8_lossy(&shown).trim().to_string()))
                }
                _ => self.host_text(&h.value).map(Some),
            },
        }
    }

    /// `rows`: how many of the tables are used.
    fn host_values(&self, all: &[Host], rows: Option<u64>) -> Result1<Vec<(String, Option<String>)>> {
        let mut out = Vec::new();
        for h in all {
            match rows.filter(|_| h.occurs.is_some()) {
                None => out.push((h.name.clone(), self.host_value(h)?)),
                Some(n) => {
                    for h in (1..=n).map(|i| h.occurrence(i)) {
                        out.push((h.name.clone(), self.host_value(&h)?));
                    }
                }
            }
        }
        Ok(out)
    }

    /// The characters. Spaces at the end of an item of fixed length do not count.
    fn host_text(&self, value: &HostValue) -> Result1<String> {
        match value {
            HostValue::Item(p) => {
                let bytes = &self.memory[self.range(p)?];
                Ok(String::from_utf8_lossy(bytes).trim_end_matches(' ').to_string())
            }
            HostValue::Varying { length, text } => {
                let bytes = &self.memory[self.range(text)?];
                let n = self.number(length)?.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|&n| n <= bytes.len());
                match n {
                    Some(n) => Ok(String::from_utf8_lossy(&bytes[..n]).into_owned()),
                    None => wrong(format!("the length of {} is not from 0 to {}", text.name, bytes.len())),
                }
            }
        }
    }

    fn dynamic_text(&self, from: &SqlText) -> Result1<String> {
        match from {
            SqlText::Literal(t) => Ok(t.clone()),
            SqlText::Host(h) => Ok(self.host_text(&h.value)?.trim_end().to_string()),
        }
    }

    /// What DESCRIBE puts into an SQLDA. See "SQLDA contents returned for DESCRIBE OUTPUT"
    /// in the SQL Reference of Db2 for z/OS.
    fn describe(&mut self, d: &Descriptor, columns: &[Column]) -> Result1<()> {
        let number = |n: i128| Value::Number(Decimal::new(n, 0));
        let room = self.number(&d.room)?.to_integer().unwrap_or(-1);
        if room < 0 {
            return wrong(format!("SQLN is {room}, but it has to tell how many SQLVAR there are"));
        }
        self.set_place(&d.id, &Value::Text("SQLDA".into()))?;
        self.set_place(&d.length, &number(room * 44 + 16))?;
        self.set_place(&d.count, &number(columns.len() as i128))?;
        if columns.len() as i128 > room {
            return Ok(());
        }
        for (i, c) in columns.iter().enumerate() {
            let n = i as u64 + 1;
            self.set_place(&occurrence(&d.kind, n), &number(c.kind as i128))?;
            self.set_place(&occurrence(&d.size, n), &number(c.length as i128))?;
            let HostValue::Varying { length, text } = d.name.occurrence(n) else { unreachable!("is a VARCHAR") };
            // Longer ones are cut.
            let name: String = c.name.chars().scan(0, |size, c| {
                *size += c.len_utf8();
                (*size <= text.size).then_some(c)
            }).collect();
            self.set_place(&length, &number(name.len() as i128))?;
            self.set_place(&text, &Value::Text(name))?;
            // Bytes 1 and 2 are X'0000', bytes 3 and 4 the CCSID; for others it is not set.
            if let Some(ccsid) = c.ccsid {
                let Some(codes) = &d.codes else { return wrong(format!("the SQLDA has no SQLDATA, where DESCRIBE puts the CCSID of {}", c.name)) };
                let codes = occurrence(codes, n);
                if codes.size != 4 {
                    return wrong(format!("SQLDATA has {} bytes, but DESCRIBE puts 4 there", codes.size));
                }
                let range = self.range(&codes)?;
                let [high, low] = ccsid.to_be_bytes();
                self.memory[range].copy_from_slice(&[0, 0, high, low]);
            }
        }
        Ok(())
    }

    /// The host variables which an SQLDA describes for OPEN, EXECUTE or FETCH. See "Field
    /// descriptions of an occurrence of a base SQLVAR" and "SQLTYPE and SQLLEN fields of the
    /// SQLDA" in the SQL Reference of Db2 for z/OS.
    fn in_sqlda(&self, d: &Descriptor) -> Result1<Vec<Host>> {
        let (room, count) = (self.number(&d.room)?.to_integer().unwrap_or(-1), self.number(&d.count)?.to_integer().unwrap_or(-1));
        if count < 0 || count > room {
            return wrong(format!("SQLD is {count}, but it has to be from 0 to SQLN, which is {room}"));
        }
        let (data, indicator) = d.data.as_ref().expect("only an SQLDA with them is used so");
        let mut out = Vec::new();
        for n in 1..=count as u64 {
            let name = format!("SQLVAR({n})");
            let number = |p: &Place| Ok::<_, Problem>(self.number(&occurrence(p, n))?.to_integer().unwrap_or(-1));
            let (sqltype, length) = (number(&d.kind)?, number(&d.size)?);
            let binary = |digits| Kind::Number(Number { repr: Repr::WholeBinary, digits, scale: 0, signed: true });
            let (precision, scale) = ((length >> 8) as u32, (length & 0xFF) as i32);
            let decimal = |repr| match precision {
                1..=31 if scale as u32 <= precision => Ok(Kind::Number(Number { repr, digits: precision, scale, signed: true })),
                _ => wrong(format!("SQLLEN of {name} has the precision {precision} and the scale {scale}")),
            };
            let (kind, size, varying) = match sqltype & !1 {
                452 if length > 0 => (Kind::Text, length as usize, false),
                448 if length > 0 => (Kind::Text, length as usize, true),
                500 => (binary(4), 2, false),
                496 => (binary(9), 4, false),
                492 => (binary(18), 8, false),
                484 => (decimal(Repr::Packed)?, precision as usize / 2 + 1, false),
                504 => (decimal(Repr::Zoned(SignPlace::Leading))?, precision as usize + 1, false),
                452 | 448 => return wrong(format!("SQLLEN of {name} is {length}")),
                other => return wrong(format!("not supported: SQLTYPE {other} in {name}")),
            };
            let address = self.address(&Address::In(occurrence(data, n)))?;
            let value = match varying {
                false => HostValue::Item(self.place_at(address, size, kind, &name)?),
                true => {
                    let all = self.place_at(address, size + 2, Kind::Text, &name)?;
                    let length = Place { size: 2, kind: Rc::new(binary(4)), ..all.clone() };
                    HostValue::Varying { length, text: Place { address: 2, size, ..all } }
                }
            };
            let indicator = match sqltype % 2 {
                0 => None,
                _ => Some(self.place_at(self.address(&Address::In(occurrence(indicator, n)))?, 2, binary(4), &format!("the indicator of {name}"))?),
            };
            out.push(Host { name, value, indicator, occurs: None });
        }
        Ok(out)
    }

    /// `occurrence`: which one of the tables, if they are.
    fn put_row(&mut self, s: &Sql, occurrence: Option<u64>, row: &[Cell]) -> Result1<()> {
        if row.len() != s.into.len() {
            let text = format!("a row in the description of the input has {} values, but there are {} host variables: {}", row.len(), s.into.len(), short(&s.text));
            return wrong(text);
        }
        for (h, cell) in s.into.iter().zip(row) {
            let one = occurrence.map(|n| h.occurrence(n));
            let h = one.as_ref().unwrap_or(h);
            let indicated = match cell {
                Cell::Null if h.indicator.is_none() => {
                    return wrong(format!("the description of the input has NULL for {}, which has no indicator", h.name));
                }
                Cell::Null => -1,
                Cell::Value(v) => {
                    self.set_host(h, v)?;
                    0
                }
            };
            if let Some(i) = &h.indicator {
                self.set_place(i, &Value::Number(Decimal::new(indicated, 0)))?;
            }
        }
        Ok(())
    }

    fn set_place(&mut self, p: &Place, value: &Value) -> Result1<()> {
        let range = self.range(p)?;
        self.give(&p.name, &p.kind, range, value)
    }

    fn set_host(&mut self, h: &Host, value: &Value) -> Result1<()> {
        match &h.value {
            HostValue::Item(p) => {
                let range = self.range(p)?;
                self.give(&h.name, &p.kind, range, value)
            }
            HostValue::Varying { length, text } => {
                let Value::Text(t) = value else {
                    return wrong(format!("in the description of the input, {} needs a text", h.name));
                };
                let range = self.range(text)?;
                self.give(&h.name, &text.kind, range, value)?;
                self.set_place(length, &Value::Number(Decimal::new(t.len() as i128, 0)))
            }
        }
    }

    /// What a stored procedure sets.
    fn set_by_call(&mut self, s: &Sql, a: &Answer) -> Result1<()> {
        if a.rows.is_some() {
            return wrong(format!("the answer in line {} of the description of the input has rows, but CALL needs `sets`", a.line));
        }
        for (item, value) in &a.sets {
            let is_it = |h: &&Host| h.name.trim_start_matches(':').eq_ignore_ascii_case(item.text.trim_start_matches(':'));
            let Some(h) = s.uses.iter().find(is_it) else {
                return wrong(format!("this cannot set {}, as it is not one of its host variables: {}", item.text, short(&s.text)));
            };
            self.set_host(h, value)?;
            if let Some(i) = &h.indicator {
                self.set_place(i, &Value::Number(Decimal::new(0, 0)))?;
            }
        }
        Ok(())
    }

    // -- the communications area ---------------------------------------------

    /// Tells the program how a statement ended. `what` is its text.
    fn tell(&mut self, result: &Result2, what: &[String], s: &Sql, description: &Description) -> Result1<()> {
        let ending = &result.ending;
        let programs = self.programs;
        let area: &SqlArea = &programs[self.current.program].sql_area;
        // Another program can look at it as well, as it is GLOBAL or passed on.
        let uses = |is_used: fn(&SqlArea) -> bool| programs.iter().any(|p| is_used(&p.sql_area));
        let is_not_found = ending.code == description.not_found;
        if let Some(p) = &area.code {
            self.set_place(p, &Value::Number(Decimal::new(ending.code as i128, 0)))?;
        }
        if let Some(p) = &area.state {
            let state = match &ending.state {
                Some(s) => Some(s.as_str()),
                None if ending.code == 0 => Some("00000"),
                None if is_not_found => Some("02000"),
                None => None,
            };
            match state {
                Some(state) => self.set_place(p, &Value::Text(state.to_string()))?,
                None if uses(|a| a.uses_state) => {
                    let text = format!("the program uses SQLSTATE, so the description of the input needs `sqlstate` with the SQLCODE {} for {}", ending.code, short(&s.text));
                    return wrong(text);
                }
                None => {}
            }
        }
        let changes_rows = what.first().is_some_and(|w| ["INSERT", "UPDATE", "DELETE", "MERGE"].contains(&w.as_str()));
        if let (Some(p), Some(n)) = (&area.count, result.count) {
            let n = ending.rows.map_or(n as i128, |n| n as i128);
            self.set_place(p, &Value::Number(Decimal::new(n, 0)))?;
        } else if let Some(p) = area.count.as_ref().filter(|_| changes_rows && !matches!(s.action, SqlAction::Open { .. })) {
            let count = ending.rows.or((ending.code < 0 || is_not_found).then_some(0));
            match count {
                Some(n) => self.set_place(p, &Value::Number(Decimal::new(n as i128, 0)))?,
                None if uses(|a| a.uses_count) => {
                    let text = format!("the program uses SQLERRD, so the description of the input needs `row-count` for {}", short(&s.text));
                    return wrong(text);
                }
                None => {}
            }
        }
        match &result.total {
            // The SQLCA of the SQL Reference of Db2 for z/OS says that each of SQLERRD(1) and
            // SQLERRD(2) contains the number, other documents that they are one doubleword.
            Some(Ok(_)) if uses(|a| a.reads_first) => {
                let text = "the program looks at SQLERRD(1), and whether it has the rows of the result table or the high-order part of their number is not clear";
                return wrong(format!("{text}: {}", short(&s.text)));
            }
            Some(Ok(n)) => {
                if let Some(p) = &area.total {
                    self.set_place(p, &Value::Number(Decimal::new(*n as i128, 0)))?;
                }
            }
            Some(Err(why)) if uses(|a| a.reads_total) => return wrong(format!("the program looks at SQLERRD(1) or SQLERRD(2), and {why}")),
            _ => {}
        }
        if let Some((length, text)) = &area.message {
            let message = ending.message.as_deref().unwrap_or_default();
            self.set_place(text, &Value::Text(message.to_string()))?;
            self.set_place(length, &Value::Number(Decimal::new(message.len() as i128, 0)))?;
        }
        if let Some(p) = &area.warnings {
            self.set_place(p, &Value::Text(String::new()))?;
        }
        Ok(())
    }
}

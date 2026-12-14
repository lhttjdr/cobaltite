//! EXEC SQL. There is no database: a [`Description`] of the input has the
//! answers. Nothing here knows what a statement does, only its text.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_ir::{Host, HostValue, Place, Position, Query, Sql, SqlAction, SqlArea, SqlOutcome, SqlText};
use cobaltite_runtime::{display_as, Decimal, Kind, Style};

use crate::description::{words, Answer, Cell, Description, Ending, Value};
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
    /// The text of each prepared statement, by its program and name.
    prepared: HashMap<(usize, String), String>,
    /// The cursors which are open, by their programs.
    open: HashMap<(usize, usize), Open>,
    /// How the last statement ended.
    pub outcome: Option<SqlOutcome>,
}

struct Open {
    /// Of the prepared statement, if it is for one.
    text: Option<String>,
    rows: Rc<[Vec<Cell>]>,
    next: usize,
    /// It can have been closed by this.
    ended_by: Option<&'static str>,
}

/// A row which is put into host variables, and how the statement ended.
struct Result2 {
    row: Option<Vec<Cell>>,
    ending: Ending,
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
        let Some(d) = &self.described else { return wrong("EXEC SQL needs a description of the input".into()) };
        let description = d.description.clone();
        let id = self.current.program;
        let dynamic = match &s.action {
            SqlAction::Prepare { from, .. } | SqlAction::ExecuteImmediate { from } => Some(self.dynamic_text(from)?),
            _ => None,
        };
        let mut values = self.host_values(&s.uses)?;
        // What else it can be found by: the statement which it executes.
        let mut other = None;
        match &s.action {
            SqlAction::ExecuteImmediate { .. } => other = dynamic.clone(),
            SqlAction::ExecutePrepared { name } => other = Some(self.prepared(name)?),
            SqlAction::Open { cursor } => match &self.programs[id].cursors[*cursor].query {
                Query::Prepared(name) => other = Some(self.prepared(name)?),
                Query::Text { text, uses } => {
                    values.extend(self.host_values(uses)?);
                    other = Some(text.clone());
                }
            },
            _ => {}
        }
        let executes = match &s.action {
            SqlAction::ExecuteImmediate { .. } | SqlAction::ExecutePrepared { .. } => other.clone(),
            SqlAction::Fetch { cursor } => self.sql.open.get(&(id, *cursor)).and_then(|o| o.text.clone()),
            _ => None,
        };
        if let Some(all) = self.described.as_mut().and_then(|d| d.statements.as_mut()) {
            let (position, text, dynamic) = (position.clone(), s.text.clone(), dynamic.clone());
            all.push(Statement { program: id, position, step: s.step, text, dynamic, executes, values, code: None });
        }
        let result = self.answered(s, other.as_deref(), &description)?;
        let code = result.ending.code;
        if let Some(row) = &result.row {
            self.put_row(s, row)?;
        }
        let what = words(other.as_deref().unwrap_or(&s.text));
        self.tell(&result.ending, &what, s, &description)?;
        self.sql.outcome = match code {
            0 => None,
            c if c == description.not_found => Some(SqlOutcome::NotFound),
            c if c < 0 => Some(SqlOutcome::Error),
            _ => Some(SqlOutcome::Warning),
        };
        if let SqlAction::Prepare { name, .. } = &s.action {
            let key = (id, name.clone());
            match dynamic {
                Some(text) if code >= 0 => self.sql.prepared.insert(key, text),
                _ => self.sql.prepared.remove(&key),
            };
        }
        // Whether cursors are still open after this depends on the database.
        let is = |words: &[String], word: &str| words.first().is_some_and(|w| w == word);
        let ended_by = match () {
            _ if code < 0 => None,
            _ if is(&what, "COMMIT") => Some("COMMIT"),
            _ if is(&what, "ROLLBACK") && !what.iter().any(|w| w == "SAVEPOINT") => Some("ROLLBACK"),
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
        for (&(program, cursor), open) in &mut self.sql.open {
            if all || !self.programs[program].cursors[cursor].holds {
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
        match self.sql.prepared.get(&(self.current.program, name.to_string())) {
            Some(text) => Ok(text.clone()),
            None => wrong(format!("the statement {name} is not prepared")),
        }
    }

    // -- answers -------------------------------------------------------------

    fn answered(&mut self, s: &Sql, other: Option<&str>, description: &Description) -> Result1<Result2> {
        let id = self.current.program;
        let answer = self.answer(s, other, description);
        let not_found = || Ending { code: description.not_found, ..Ending::default() };
        let only = |ending: &Ending| Ok(Result2 { row: None, ending: ending.clone() });
        if let Ok(a) = &answer {
            if !a.sets.is_empty() && !matches!(s.action, SqlAction::Call) {
                let text = short(&s.text);
                return wrong(format!("the answer in line {} of the description of the input has `sets`, which is only for CALL: {text}", a.line));
            }
        }
        match s.action {
            SqlAction::Open { cursor } => {
                if let Some(Open { ended_by: None, .. }) = self.sql.open.get(&(id, cursor)) {
                    // Some databases open it again.
                    let name = &self.programs[id].cursors[cursor].name;
                    return wrong(format!("the cursor {name} is open already, and what happens then is not supported"));
                }
                let a = answer?;
                if a.ending.code < 0 {
                    return only(&a.ending);
                }
                let Some(rows) = &a.rows else { return self.lacks(a, "rows", "a cursor is opened") };
                let is_prepared = matches!(self.programs[id].cursors[cursor].query, Query::Prepared(_));
                let text = other.filter(|_| is_prepared).map(str::to_string);
                self.sql.open.insert((id, cursor), Open { text, rows: rows.clone(), next: 0, ended_by: None });
                only(&a.ending)
            }
            SqlAction::Fetch { cursor } => {
                if let Ok(a) = answer {
                    return self.single_row(s, a, description);
                }
                let name = &self.programs[id].cursors[cursor].name;
                match self.sql.open.get_mut(&(id, cursor)) {
                    None => wrong(format!("the cursor {name} is not open, and the description of the input has no answer for {}", s.text)),
                    Some(Open { ended_by: Some(by), .. }) => wrong(format!(
                        "whether the cursor {name} is still open after {by} depends on the database: the description of the input needs an answer for {}",
                        s.text
                    )),
                    Some(open) => match open.rows.get(open.next) {
                        Some(row) => {
                            open.next += 1;
                            Ok(Result2 { row: Some(row.clone()), ending: Ending::default() })
                        }
                        None => Ok(Result2 { row: None, ending: not_found() }),
                    },
                }
            }
            SqlAction::Close { cursor } => {
                let open = self.sql.open.remove(&(id, cursor));
                match (answer, open) {
                    (Ok(a), _) => only(&a.ending),
                    (_, Some(Open { ended_by: None, .. })) => Ok(Result2 { row: None, ending: Ending::default() }),
                    (Err(e), _) => description.other_sql.as_ref().map_or(Err(e), only),
                }
            }
            // It can set something, which has to be told.
            SqlAction::Call if !s.uses.is_empty() => {
                let a = answer?;
                self.set_by_call(s, a)?;
                only(&a.ending)
            }
            _ if !s.into.is_empty() => self.single_row(s, answer?, description),
            _ => match answer {
                Ok(Answer { rows: Some(_), line, .. }) => {
                    wrong(format!("the answer in line {line} of the description of the input has rows, but this statement does not get any: {}", short(&s.text)))
                }
                Ok(a) => only(&a.ending),
                Err(e) => description.other_sql.as_ref().map_or(Err(e), only),
            },
        }
    }

    fn lacks<T>(&self, a: &Answer, what: &str, when: &str) -> Result1<T> {
        wrong(format!("the answer in line {} of the description of the input needs `{what}`, as {when}", a.line))
    }

    /// For a statement which has INTO.
    fn single_row(&self, s: &Sql, a: &Answer, description: &Description) -> Result1<Result2> {
        let ending = a.ending.clone();
        match a.rows.as_deref() {
            Some([]) if ending.code == 0 => Ok(Result2 { row: None, ending: Ending { code: description.not_found, ..ending } }),
            None if ending.code < 0 || ending.code == description.not_found => Ok(Result2 { row: None, ending }),
            None => self.lacks(a, "rows", "this statement gets a row"),
            Some([one]) => Ok(Result2 { row: Some(one.clone()), ending }),
            Some(all) => wrong(format!(
                "the answer in line {} of the description of the input has {} rows, but this statement gets one: {}",
                a.line,
                all.len(),
                short(&s.text)
            )),
        }
    }

    /// Finds the next answer for a statement, by its text or by the one which
    /// it executes.
    fn answer<'d>(&mut self, s: &Sql, other: Option<&str>, description: &'d Description) -> Result1<&'d Answer> {
        let d = self.described.as_mut().expect("the description is from there");
        let texts: Vec<Vec<String>> = std::iter::once(s.text.as_str()).chain(other).map(words).collect();
        let all = || description.sql.iter().enumerate().filter(|(_, a)| texts.iter().any(|t| a.fits(t)));
        if let Some((i, a)) = all().find(|(i, a)| a.repeats || d.answers[*i] == 0) {
            d.answers[i] += 1;
            return Ok(a);
        }
        let mut text = match all().count() {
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

    fn host_values(&self, all: &[Host]) -> Result1<Vec<(String, Option<String>)>> {
        all.iter().map(|h| Ok((h.name.clone(), self.host_value(h)?))).collect()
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

    fn put_row(&mut self, s: &Sql, row: &[Cell]) -> Result1<()> {
        if row.len() != s.into.len() {
            let text = format!("a row in the description of the input has {} values, but there are {} host variables: {}", row.len(), s.into.len(), short(&s.text));
            return wrong(text);
        }
        for (h, cell) in s.into.iter().zip(row) {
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
    fn tell(&mut self, ending: &Ending, what: &[String], s: &Sql, description: &Description) -> Result1<()> {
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
        if let Some(p) = area.count.as_ref().filter(|_| changes_rows && !matches!(s.action, SqlAction::Open { .. })) {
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

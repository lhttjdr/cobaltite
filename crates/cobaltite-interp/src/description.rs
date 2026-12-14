//! A description of the input of a program, as it is in a `.toml` file: what
//! ACCEPT gets, where files are, what the first program is called with, the
//! date and time, what programs do which are not there, and what a database
//! answers.
//!
//! What a description does not tell is an error as soon as a program needs it.
//! Whatever else should happen has to be chosen in the file.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_rules::{check_format, line_at, Problem};
use cobaltite_runtime::functions::Now;
use cobaltite_runtime::Decimal;
use toml_edit::{Document, Item, TableLike, Value as Toml};

/// The version of the format of descriptions. It goes up when files would mean
/// something else than before.
pub const FORMAT: i64 = 1;

#[derive(Clone, Debug)]
pub struct Description {
    /// What it calls itself, or else its path.
    pub name: String,
    pub(crate) accept: Option<Accept>,
    pub(crate) now: Option<Clock>,
    /// What switches are at first; those after them are off.
    pub(crate) switches: Option<Vec<bool>>,
    /// The switch for USE FOR DEBUGGING.
    pub(crate) debugging: Option<bool>,
    /// The paths of files, by what is after ASSIGN.
    pub(crate) files: BTreeMap<String, PathBuf>,
    /// Others are found as without a description.
    pub(crate) has_other_files: bool,
    /// PARM of the job control.
    pub(crate) parm: Option<String>,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) calls: Vec<Call>,
    pub(crate) sql: Vec<Answer>,
    /// For SQL statements without an answer, if they do not get anything.
    pub(crate) other_sql: Option<Ending>,
    /// The SQLCODE if there are no more rows.
    pub(crate) not_found: i32,
}

#[derive(Clone, Debug)]
pub(crate) enum Accept {
    /// Reads the standard input.
    Standard,
    Lines(Vec<String>),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Clock {
    Computer,
    /// It stays the same while the program is executed.
    Stopped(Now),
}

/// What is put into an item.
#[derive(Clone, Debug)]
pub(crate) enum Value {
    Text(String),
    Number(Decimal),
    /// As they are, for any kind of item.
    Bytes(Vec<u8>),
}

/// `NAME OF GROUP (1, 2)`
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ItemName {
    /// As it is written.
    pub text: String,
    /// The rest is in upper case.
    pub name: String,
    pub groups: Vec<String>,
    pub subscripts: Vec<u64>,
}

/// What the first program is called with.
#[derive(Clone, Debug)]
pub(crate) struct Parameter {
    pub name: String,
    /// For all of it.
    pub value: Option<Value>,
    /// For items in it.
    pub values: Vec<(ItemName, Value)>,
    /// What is in the rest of it.
    pub rest: Option<Rest>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rest {
    Spaces,
    LowValues,
    /// Zeros in numbers, and spaces in others.
    Initialized,
}

/// What a program does which is not there.
#[derive(Clone, Debug)]
pub(crate) struct Call {
    pub program: String,
    /// The line in the file.
    pub line: u32,
    /// It does so every time from here on, not only once.
    pub repeats: bool,
    pub does: Does,
}

#[derive(Clone, Debug)]
pub(crate) enum Does {
    /// It sets these items of the program which calls it.
    Returns { sets: Vec<(ItemName, Value)>, return_code: Decimal },
    /// It cannot be called, as for ON EXCEPTION.
    IsMissing,
}

/// What an SQL statement gives.
#[derive(Clone, Debug)]
pub(crate) struct Answer {
    /// See [`words`].
    statement: Vec<String>,
    /// The line in the file.
    pub line: u32,
    pub repeats: bool,
    pub rows: Option<Rc<[Vec<Cell>]>>,
    /// The host variables which a CALL sets.
    pub sets: Vec<(ItemName, Value)>,
    pub ending: Ending,
}

/// How an SQL statement ends.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ending {
    /// SQLCODE
    pub code: i32,
    /// SQLSTATE
    pub state: Option<String>,
    /// SQLERRMC
    pub message: Option<String>,
    /// SQLERRD(3)
    pub rows: Option<i32>,
}

/// A value in a row.
#[derive(Clone, Debug)]
pub(crate) enum Cell {
    Null,
    Value(Value),
}

/// `"101"`: the first one and the third one are on.
pub fn switches(text: &str) -> Result<Vec<bool>, String> {
    let most = cobaltite_ir::LAST_SWITCH as usize + 1;
    if text.len() > most {
        return Err(format!("there are only {most}"));
    }
    let one = |c| match c {
        '0' => Ok(false),
        '1' => Ok(true),
        _ => Err("each must be 0 or 1".to_string()),
    };
    text.chars().map(one).collect()
}

/// Stands for any words in the statement of an answer.
const ANYTHING: &str = "...";

/// The words and signs of an SQL statement. Those outside of quotes are in
/// upper case, so that statements are the same if these are.
pub(crate) fn words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '#' | '$' | '@');
        let length = match c {
            '"' | '\'' => rest[1..].find(c).map_or(rest.len(), |i| i + 2),
            _ if rest.starts_with(ANYTHING) => ANYTHING.len(),
            _ if is_word(c) => rest.find(|c| !is_word(c)).unwrap_or(rest.len()),
            _ => c.len_utf8(),
        };
        let (word, after) = rest.split_at(length);
        match c {
            _ if c.is_whitespace() => {}
            '"' | '\'' => out.push(word.to_string()),
            _ => out.push(word.to_uppercase()),
        }
        rest = after;
    }
    // Only programs which are not COBOL need it.
    if out.last().is_some_and(|w| w == ";") {
        out.pop();
    }
    out
}

impl Answer {
    /// Whether it is for a statement with these words.
    pub fn fits(&self, words: &[String]) -> bool {
        let pattern = &self.statement;
        let (mut i, mut j) = (0, 0);
        // Where to go on if what comes after the last `...` is not there yet.
        let mut again = None;
        while j < words.len() {
            if pattern.get(i).is_some_and(|w| w == ANYTHING) {
                again = Some((i, j));
                i += 1;
            } else if pattern.get(i) == Some(&words[j]) {
                (i, j) = (i + 1, j + 1);
            } else if let Some((at, from)) = again {
                again = Some((at, from + 1));
                (i, j) = (at + 1, from + 1);
            } else {
                return false;
            }
        }
        pattern[i..].iter().all(|w| w == ANYTHING)
    }
}

/// Why a description cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptionError {
    pub file: String,
    pub line: Option<u32>,
    pub message: String,
}

impl fmt::Display for DescriptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}, line {line}: {}", self.file, self.message),
            None => write!(f, "{}: {}", self.file, self.message),
        }
    }
}

impl std::error::Error for DescriptionError {}

type Read<T> = Result<T, Problem>;

impl Description {
    /// Reads a file. The paths in it start from its folder.
    pub fn read(path: &Path) -> Result<Description, DescriptionError> {
        let file = path.display().to_string();
        let text = std::fs::read_to_string(path)
            .map_err(|e| DescriptionError { file: file.clone(), line: None, message: e.to_string() })?;
        Description::parse(&text, &file, path.parent().unwrap_or(Path::new("")))
    }

    /// `file` is what it is called in messages.
    pub fn parse(text: &str, file: &str, folder: &Path) -> Result<Description, DescriptionError> {
        let failed = |(message, span): Problem| {
            DescriptionError { file: file.to_string(), line: span.map(|s| line_at(text, &s)), message }
        };
        let document = Document::parse(text).map_err(|e| failed((e.message().trim().to_string(), e.span())))?;
        check_format(document.get("format"), "a description of the input", FORMAT).map_err(failed)?;
        let mut out = Description {
            name: file.to_string(),
            accept: None,
            now: None,
            switches: None,
            debugging: None,
            files: BTreeMap::new(),
            has_other_files: false,
            parm: None,
            parameters: Vec::new(),
            calls: Vec::new(),
            sql: Vec::new(),
            other_sql: None,
            not_found: 100,
        };
        for (key, item) in document.iter().filter(|(k, _)| *k != "format") {
            out.entry(key, item, text, folder).map_err(failed)?;
        }
        if out.parm.is_some() && !out.parameters.is_empty() {
            let place = document.get("parm").and_then(Item::span);
            return Err(failed(("parm and parameters cannot both be there: parm is what the program is called with".into(), place)));
        }
        Ok(out)
    }

    fn entry(&mut self, key: &str, item: &Item, source: &str, folder: &Path) -> Read<()> {
        match key {
            "name" => self.name = text(key, item)?,
            "accept" => {
                self.accept = Some(match item.as_array() {
                    Some(all) => Accept::Lines(all.iter().map(|v| text_in(key, v)).collect::<Read<_>>()?),
                    None => choice(key, item, &[("standard-input", Accept::Standard)], "a list of texts, or ")?,
                });
            }
            "now" => {
                self.now = Some(match item.as_datetime() {
                    Some(t) => Clock::Stopped(time(t).ok_or_else(|| {
                        let example = "now = 2024-12-31T08:30:00+01:00";
                        (format!("now must have a date, a time, and the difference to Greenwich: {example}"), item.span())
                    })?),
                    None => choice(key, item, &[("computer", Clock::Computer)], "a date and time, or ")?,
                });
            }
            "switches" => {
                let switches = switches(&text(key, item)?).map_err(|e| (format!("switches: {e}"), item.span()))?;
                self.switches = Some(switches);
            }
            "debugging" => self.debugging = Some(yes_or_no(key, item)?),
            "files" => {
                for (name, path) in table(key, item)?.iter() {
                    self.files.insert(name.to_string(), folder.join(text(&format!("files.{name}"), path)?));
                }
            }
            "other-files" => self.has_other_files = choice(key, item, &[("environment", true)], "")?,
            "parm" => {
                let parm = text(key, item)?;
                // Its length has to fit into a halfword.
                if parm.len() > i16::MAX as usize {
                    return Err(("parm is too long".into(), item.span()));
                }
                self.parm = Some(parm);
            }
            "parameters" => self.parameters = tables(key, item)?.into_iter().map(parameter).collect::<Read<_>>()?,
            "calls" => self.calls = tables(key, item)?.into_iter().map(|t| call(t, source)).collect::<Read<_>>()?,
            "sql" => self.sql = tables(key, item)?.into_iter().map(|t| answer(t, source)).collect::<Read<_>>()?,
            "other-sql" => {
                let (mut ending, mut has_code) = (Ending::default(), false);
                for (key, item) in table(key, item)?.iter() {
                    has_code |= key == "sqlcode";
                    if !ending.set(key, item)? {
                        return Err(unknown(key, "other-sql", item));
                    }
                }
                if !has_code {
                    return Err(("other-sql needs sqlcode".into(), item.span()));
                }
                self.other_sql = Some(ending);
            }
            "not-found" => {
                self.not_found = integer(key, item)?;
                if self.not_found <= 0 {
                    return Err(("not-found must be more than zero".into(), item.span()));
                }
            }
            _ => return Err((format!("{key} is not something which a description of the input has"), item.span())),
        }
        Ok(())
    }
}

/// A table in a list, and where it is.
type Entry<'a> = (&'a dyn TableLike, Option<Range<usize>>);

fn parameter((table, span): Entry) -> Read<Parameter> {
    let (mut name, mut value, mut values, mut rest) = (None, None, Vec::new(), None);
    for (key, item) in table.iter() {
        match key {
            "name" => name = Some(text("the name of a parameter", item)?.to_uppercase()),
            "value" => value = Some(value_of(key, item)?),
            "values" => values = items(key, item)?,
            "rest" => {
                let all = [("spaces", Rest::Spaces), ("low-values", Rest::LowValues), ("initialized", Rest::Initialized)];
                rest = Some(choice(key, item, &all, "")?);
            }
            _ => return Err(unknown(key, "a parameter", item)),
        }
    }
    let Some(name) = name else { return Err(("a parameter must have a name".into(), span)) };
    if value.is_some() && (!values.is_empty() || rest.is_some()) {
        return Err((format!("{name} has a value for all of it, so it cannot have values or rest"), span));
    }
    Ok(Parameter { name, value, values, rest })
}

fn call((table, span): Entry, source: &str) -> Read<Call> {
    let (mut program, mut sets, mut return_code, mut repeats, mut is_missing) = (None, Vec::new(), None, false, false);
    for (key, item) in table.iter() {
        match key {
            "program" => program = Some(text(key, item)?),
            "sets" => sets = items(key, item)?,
            "return-code" => return_code = Some(integer(key, item)?),
            "repeat" => repeats = yes_or_no(key, item)?,
            "missing" => is_missing = yes_or_no(key, item)?,
            _ => return Err(unknown(key, "a call", item)),
        }
    }
    let Some(program) = program else { return Err(("a call must have a program".into(), span)) };
    if is_missing && (!sets.is_empty() || return_code.is_some()) {
        return Err((format!("{program} is missing, so it cannot set anything"), span));
    }
    let does = match is_missing {
        true => Does::IsMissing,
        false => Does::Returns { sets, return_code: Decimal::new(return_code.unwrap_or(0) as i128, 0) },
    };
    Ok(Call { program, line: span.map_or(0, |s| line_at(source, &s)), repeats, does })
}

impl Ending {
    /// Gives whether it has such a key.
    fn set(&mut self, key: &str, item: &Item) -> Read<bool> {
        match key {
            "sqlcode" => self.code = integer(key, item)?,
            "sqlstate" => {
                let state = text(key, item)?;
                if state.len() != 5 {
                    return Err(("sqlstate must have 5 characters".into(), item.span()));
                }
                self.state = Some(state);
            }
            "message" => self.message = Some(text(key, item)?),
            "row-count" => self.rows = Some(integer(key, item)?),
            _ => return Ok(false),
        }
        Ok(true)
    }
}

fn answer((table, span): Entry, source: &str) -> Read<Answer> {
    let (mut statement, mut rows, mut sets, mut repeats, mut has_code) = (None, None, Vec::new(), false, false);
    let mut ending = Ending::default();
    for (key, item) in table.iter() {
        has_code |= key == "sqlcode";
        match key {
            "statement" => statement = Some(words(&text(key, item)?)),
            "rows" => rows = Some(rows_of(item)?),
            "sets" => sets = items(key, item)?,
            "repeat" => repeats = yes_or_no(key, item)?,
            _ if ending.set(key, item)? => {}
            _ => return Err(unknown(key, "an answer of SQL", item)),
        }
    }
    let Some(statement) = statement.filter(|s| !s.is_empty()) else {
        return Err(("an answer of SQL must have a statement".into(), span));
    };
    if rows.is_none() && !has_code {
        return Err(("an answer of SQL must have rows or sqlcode".into(), span));
    }
    if rows.is_some() && ending.code < 0 {
        return Err(("there are no rows after an error, but sqlcode is negative".into(), span));
    }
    Ok(Answer { statement, line: span.map_or(0, |s| line_at(source, &s)), repeats, rows, sets, ending })
}

/// `[["A", 1], ["B", { null = true }]]`
fn rows_of(item: &Item) -> Read<Rc<[Vec<Cell>]>> {
    let wrong = |span| ("rows must be a list of rows, which are lists of values: [[\"A\", 1], [\"B\", { null = true }]]".to_string(), span);
    let cell = |v: &Toml| {
        if let Some(t) = v.as_inline_table().filter(|t| t.len() == 1 && t.contains_key("null")) {
            return if t.get("null").and_then(Toml::as_bool) == Some(true) { Ok(Cell::Null) } else { Err(wrong(v.span())) };
        }
        let problem = || ("a value must be a text, a number, { hex = \"00FF\" } or { null = true }".to_string(), v.span());
        value_in(v).map(Cell::Value).ok_or_else(problem)
    };
    let row = |v: &Toml| v.as_array().ok_or_else(|| wrong(v.span()))?.iter().map(cell).collect::<Read<Vec<_>>>();
    item.as_array().ok_or_else(|| wrong(item.span()))?.iter().map(row).collect()
}

/// A table with the names of items, and what they get.
fn items(key: &str, item: &Item) -> Read<Vec<(ItemName, Value)>> {
    let one = |(name, value): (&str, &Item)| {
        let wrong = || (format!("{name} is not the name of an item, such as A, \"A OF B\" or \"A(1, 2)\""), value.span());
        Ok((item_name(name).ok_or_else(wrong)?, value_of(name, value)?))
    };
    table(key, item)?.iter().map(one).collect()
}

fn item_name(text: &str) -> Option<ItemName> {
    let upper = text.to_uppercase();
    let (names, subscripts) = match upper.split_once('(') {
        Some((names, rest)) => (names, rest.trim_end().strip_suffix(')')?),
        None => (upper.as_str(), ""),
    };
    let subscripts = subscripts.split([',', ' ']).filter(|s| !s.is_empty()).map(|s| s.parse().ok()).collect::<Option<_>>()?;
    let mut words = names.split_whitespace();
    let name = words.next()?.to_string();
    let mut groups = Vec::new();
    while let Some(of) = words.next() {
        if !matches!(of, "OF" | "IN") {
            return None;
        }
        groups.push(words.next()?.to_string());
    }
    Some(ItemName { text: text.to_string(), name, groups, subscripts })
}

fn unknown(key: &str, what: &str, item: &Item) -> Problem {
    (format!("{key} is not something which {what} has"), item.span())
}

fn text(key: &str, item: &Item) -> Read<String> {
    item.as_str().map(str::to_string).ok_or_else(|| (format!("{key} must be a text"), item.span()))
}

fn text_in(key: &str, value: &Toml) -> Read<String> {
    value.as_str().map(str::to_string).ok_or_else(|| (format!("{key} can only have texts in it"), value.span()))
}

fn yes_or_no(key: &str, item: &Item) -> Read<bool> {
    item.as_bool().ok_or_else(|| (format!("{key} must be true or false"), item.span()))
}

fn integer(key: &str, item: &Item) -> Read<i32> {
    let n = item.as_integer().and_then(|n| i32::try_from(n).ok());
    n.ok_or_else(|| (format!("{key} must be an integer, and not too large"), item.span()))
}

/// One of some words. `or` is what it can be instead.
fn choice<T: Clone>(key: &str, item: &Item, all: &[(&str, T)], or: &str) -> Read<T> {
    let found = item.as_str().and_then(|s| all.iter().find(|(name, _)| *name == s));
    found.map(|(_, x)| x.clone()).ok_or_else(|| {
        let names: Vec<String> = all.iter().map(|(name, _)| format!("{name:?}")).collect();
        (format!("{key} must be {or}{}", names.join(" or ")), item.span())
    })
}

fn table<'a>(key: &str, item: &'a Item) -> Read<&'a dyn TableLike> {
    item.as_table_like().ok_or_else(|| (format!("{key} must be a table"), item.span()))
}

/// `[[key]]`, or a list of tables in braces.
fn tables<'a>(key: &str, item: &'a Item) -> Read<Vec<Entry<'a>>> {
    let wrong = |span| (format!("{key} must be a list of tables: [[{key}]]"), span);
    match item {
        Item::ArrayOfTables(all) => Ok(all.iter().map(|t| (t as &dyn TableLike, t.span())).collect()),
        Item::Value(Toml::Array(all)) => {
            let one = |v: &'a Toml| match v.as_inline_table() {
                Some(t) => Ok((t as &dyn TableLike, v.span())),
                None => Err(wrong(v.span())),
            };
            all.iter().map(one).collect()
        }
        _ => Err(wrong(item.span())),
    }
}

fn value_of(key: &str, item: &Item) -> Read<Value> {
    let wrong = || (format!("{key} must be a text, a number, or bytes as {{ hex = \"00FF\" }}"), item.span());
    item.as_value().and_then(value_in).ok_or_else(wrong)
}

fn value_in(value: &Toml) -> Option<Value> {
    Some(match value {
        Toml::String(s) => Value::Text(s.value().clone()),
        Toml::Integer(n) => Value::Number(Decimal::new(*n.value() as i128, 0)),
        // As it is written, as it would lose digits otherwise.
        Toml::Float(f) => Value::Number(Decimal::parse(&f.display_repr().replace('_', ""))?),
        Toml::InlineTable(t) if t.len() == 1 => {
            let digits = t.get("hex")?.as_str()?.chars().map(|c| c.to_digit(16).map(|d| d as u8));
            let digits: Vec<u8> = digits.collect::<Option<_>>()?;
            if digits.is_empty() || digits.len() % 2 != 0 {
                return None;
            }
            Value::Bytes(digits.chunks(2).map(|x| x[0] << 4 | x[1]).collect())
        }
        _ => return None,
    })
}

fn time(t: &toml_edit::Datetime) -> Option<Now> {
    let (date, time) = (t.date?, t.time?);
    let offset_minutes = match t.offset? {
        toml_edit::Offset::Z => 0,
        toml_edit::Offset::Custom { minutes } => minutes as i32,
    };
    Some(Now {
        year: date.year as i32,
        month: date.month as u32,
        day: date.day as u32,
        hour: time.hour as u32,
        minute: time.minute as u32,
        // TOML also has leap seconds.
        second: time.second.unwrap_or(0).min(59) as u32,
        hundredths: time.nanosecond.unwrap_or(0) / 10_000_000,
        offset_minutes,
    })
}

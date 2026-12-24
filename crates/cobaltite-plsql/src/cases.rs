//! The cases of PL/SQL: blocks with the values of their bind variables, and what each gives back,
//! in `.toml` files which do not depend on the language of an implementation. The interpreter runs
//! them (tests/cases.rs), Oracle Database runs them as well (cobaltite-description, the feature
//! `oracle`), which keeps them true, and a second implementation can run them too. The format is
//! in docs/using/input/interpreters.md, "Cases of PL/SQL".
//!
//! ```toml
//! [[case]]
//! name = "a quoted identifier is case-sensitive"
//! manual = "LR 23, 3-8, Example 3-2"
//! block = """
//! DECLARE "HELLO" VARCHAR2(10) := 'hello'; BEGIN :1 := "Hello"; END;"""
//! binds = [{ type = "text" }]
//! error = 6550
//! message = ["ORA-06550: line 1, column 55:", "PLS-00201: identifier 'Hello' must be declared", "..."]
//! ```
//!
//! - `binds`: one for each bind variable, in the order of their first places: `type` is `number`
//!   or `text`, and `value` is left out for NULL.
//! - `gives`: what the bind variables are after the block, `{ value = "..." }` or `{}` for NULL.
//! - `error`: the ORA code, and `message` its lines; a line which ends with `...` is the beginning
//!   of the line, and a last line `...` stands for any lines after the others.
//! - `refused`: what the interpreter refuses, which a part of its message is; Oracle Database does
//!   not run these cases.
//! - `oracle = false`: a case which the manual tells, and which Oracle Database Free 23.26.4 does
//!   otherwise (docs/evidence/plsql.md); Oracle Database does not run it.
//! - `database = true`: a case whose SQL needs a database, with the tables which the statements
//!   `setup` of the file make and `cleanup` drops; the interpreter runs it with Oracle Database.

use toml_edit::{DocumentMut, Item, Table, Value};

use crate::{Answered, Bind, BindKind, Failed};

#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    /// The page of the manual, with the release, which tells what the case does.
    pub manual: String,
    pub block: String,
    pub binds: Vec<Bind>,
    pub expect: Expect,
    /// `oracle = false`: the case is by the manual, which Oracle Database Free 23.26.4 does
    /// not do (docs/evidence/plsql.md); Oracle does not run it.
    pub oracle: bool,
    /// `database = true`: its SQL needs the tables of `setup`, which only a database has; the
    /// interpreter runs it with Oracle Database, as Oracle Database itself does.
    pub database: bool,
}

#[derive(Clone, Debug)]
pub enum Expect {
    Gives(Vec<Option<String>>),
    Error { code: i32, message: Vec<String> },
    Refused(String),
}

fn text(t: &Table, key: &str, case: &str) -> Result<String, String> {
    t.get(key).and_then(Item::as_str).map(String::from).ok_or_else(|| format!("the case {case} has no text {key}"))
}

/// The cases of a file.
pub fn read(source: &str) -> Result<Vec<Case>, String> {
    let doc: DocumentMut = source.parse().map_err(|e| format!("{e}"))?;
    let Some(cases) = doc.get("case").and_then(Item::as_array_of_tables) else { return Err("no [[case]]".into()) };
    let mut out = Vec::new();
    for t in cases {
        for key in t.iter().map(|(k, _)| k) {
            if !["name", "manual", "block", "binds", "gives", "error", "message", "refused", "oracle", "database"].contains(&key) {
                return Err(format!("the key {key} of a case is not known"));
            }
        }
        let name = t.get("name").and_then(Item::as_str).ok_or("a case without a name")?.to_string();
        let manual = text(t, "manual", &name)?;
        let block = text(t, "block", &name)?;
        let oracle = t.get("oracle").and_then(Item::as_bool).unwrap_or(true);
        let database = t.get("database").and_then(Item::as_bool).unwrap_or(false);
        let mut binds = Vec::new();
        if let Some(list) = t.get("binds") {
            let list = list.as_array().ok_or_else(|| format!("the binds of {name} are no list"))?;
            for b in list {
                let b = b.as_inline_table().ok_or_else(|| format!("a bind of {name} is no table"))?;
                let kind = match b.get("type").and_then(Value::as_str) {
                    Some("number") => BindKind::Number,
                    Some("text") => BindKind::Text,
                    Some("date") => BindKind::Date,
                    Some("boolean") => BindKind::Boolean,
                    Some("raw") => BindKind::Raw,
                    _ => return Err(format!("a bind of {name} has no type number, text, date, boolean or raw")),
                };
                let value = match b.get("value") {
                    None => None,
                    Some(v) => Some(v.as_str().ok_or_else(|| format!("a value of a bind of {name} is no text"))?.to_string()),
                };
                binds.push(Bind { value, kind });
            }
        }
        let expect = match (t.get("gives"), t.get("error"), t.get("refused")) {
            (Some(g), None, None) => {
                let list = g.as_array().ok_or_else(|| format!("gives of {name} is no list"))?;
                let mut gives = Vec::new();
                for v in list {
                    let v = v.as_inline_table().ok_or_else(|| format!("gives of {name} has no table"))?;
                    gives.push(match v.get("value") {
                        None => None,
                        Some(v) => Some(v.as_str().ok_or_else(|| format!("a value which {name} gives is no text"))?.to_string()),
                    });
                }
                Expect::Gives(gives)
            }
            (None, Some(e), None) => {
                let code = e.as_integer().ok_or_else(|| format!("the error of {name} is no number"))? as i32;
                let message = match t.get("message") {
                    None => Vec::new(),
                    Some(m) => m
                        .as_array()
                        .ok_or_else(|| format!("the message of {name} is no list"))?
                        .iter()
                        .map(|l| l.as_str().map(String::from).ok_or_else(|| format!("a line of the message of {name} is no text")))
                        .collect::<Result<_, _>>()?,
                };
                Expect::Error { code, message }
            }
            (None, None, Some(r)) => Expect::Refused(r.as_str().ok_or_else(|| format!("refused of {name} is no text"))?.to_string()),
            _ => return Err(format!("the case {name} needs one of gives, error and refused")),
        };
        out.push(Case { name, manual, block, binds, expect, oracle, database });
    }
    Ok(out)
}

/// The statements of SQL which a file has before its cases, `setup`, and after them, `cleanup`:
/// the tables of the cases with `database = true`.
pub fn setup(source: &str) -> Result<(Vec<String>, Vec<String>), String> {
    let doc: DocumentMut = source.parse().map_err(|e| format!("{e}"))?;
    let list = |key: &str| -> Result<Vec<String>, String> {
        match doc.get(key) {
            None => Ok(Vec::new()),
            Some(l) => l
                .as_array()
                .ok_or_else(|| format!("{key} is no list"))?
                .iter()
                .map(|s| s.as_str().map(String::from).ok_or_else(|| format!("a statement of {key} is no text")))
                .collect(),
        }
    };
    Ok((list("setup")?, list("cleanup")?))
}

/// Whether what a block did is what the case expects; if not, what differs.
pub fn check(case: &Case, result: &Answered<u64>, binds: &[Bind]) -> Result<(), String> {
    let lines_match = |want: &[String], got: &str| {
        let got: Vec<&str> = got.lines().collect();
        let (want, more) = match want.split_last() {
            Some((last, rest)) if last == "..." => (rest, true),
            _ => (want, false),
        };
        (want.len() == got.len() || more && want.len() <= got.len())
            && want.iter().zip(&got).all(|(w, g)| match w.strip_suffix("...") {
                Some(start) => g.starts_with(start),
                None => w == g,
            })
    };
    match (&case.expect, result) {
        (Expect::Gives(gives), Ok(_)) => {
            let got: Vec<Option<String>> = binds.iter().map(|b| b.value.clone()).collect();
            if *gives == got {
                Ok(())
            } else {
                Err(format!("gives {got:?}, not {gives:?}"))
            }
        }
        (Expect::Error { code, message }, Err(Failed::Database { code: c, message: m })) => {
            if code != c {
                Err(format!("fails with ORA-{c:05}, not ORA-{code:05}: {m}"))
            } else if !message.is_empty() && !lines_match(message, m) {
                Err(format!("fails with the message\n{m}\nnot\n{}", message.join("\n")))
            } else {
                Ok(())
            }
        }
        (Expect::Refused(part), Err(Failed::Refused(why))) if why.contains(part.as_str()) => Ok(()),
        (_, got) => Err(format!("{got:?}")),
    }
}

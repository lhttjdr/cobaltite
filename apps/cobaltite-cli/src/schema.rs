//! The database for the rules of the linter which need one (docs/using/lint.md, lint.sql.host-length):
//! the `[database]` of the description of the input (`--input`), whose CONNECT is with the
//! environment variables COBALTITE_DATABASE_USER and COBALTITE_DATABASE_PASSWORD.

use std::collections::HashMap;

use cobaltite_copybooks::Precompiler;
use cobaltite_interp::description::sql::database::{self, Bind, BindKind, Database, Failed as DbFailed, Texts};
use cobaltite_interp::description::{Cell, Description, Value};
use cobaltite_lint::{DbColumn, Schema};

use crate::reading::Failed;
use crate::Options;

pub struct Oracle {
    db: Box<dyn Database>,
    /// The texts for the database, in the character set of NLS_LANG of the description.
    texts: Texts,
    /// By the owner, if the program names one, and the table.
    cache: HashMap<(Option<String>, String), Vec<DbColumn>>,
    next: u64,
}

fn why(texts: Texts, e: DbFailed) -> String {
    match e {
        DbFailed::Database { message, .. } => texts.message(&message),
        DbFailed::Refused(s) => s,
    }
}

/// Opens the database of the description of `--input`, if lint has one: `--sql oracle`, a description
/// with `[database] connect`, and the credentials in the environment.
pub fn open(o: &Options) -> Result<Option<Box<dyn Schema>>, Failed> {
    if o.sql != Some(Precompiler::Oracle) || o.inputs.is_empty() {
        return Ok(None);
    }
    if o.inputs.len() > 1 {
        return Err(Failed("lint takes only one --input.".into(), 2));
    }
    let path = &o.inputs[0];
    let desc = Description::read(path).map_err(|e| Failed(e.to_string(), 2))?;
    if !desc.database.as_ref().is_some_and(|d| d.connect.is_some()) {
        return Ok(None);
    }
    let user = std::env::var("COBALTITE_DATABASE_USER").ok().filter(|s| !s.is_empty());
    let password = std::env::var("COBALTITE_DATABASE_PASSWORD").ok().filter(|s| !s.is_empty());
    let (user, password) = match (user, password) {
        (Some(u), Some(p)) => (u, p),
        _ => {
            return Err(Failed(
                "the description of --input has [database] connect: lint connects with the environment variables COBALTITE_DATABASE_USER and COBALTITE_DATABASE_PASSWORD, which are not both set".into(),
                2,
            ))
        }
    };
    let mut db = database::open(&desc).map_err(|e| Failed(format!("{}: the database: {e}", path.display()), 3))?;
    let texts = Texts::of(&desc);
    db.connect(&user, &password, None).map_err(|e| Failed(format!("{}: the database of [database]: {}", path.display(), why(texts, e)), 3))?;
    Ok(Some(Box::new(Oracle { db, texts, cache: HashMap::new(), next: 0 })))
}

impl Schema for Oracle {
    fn columns(&mut self, owner: Option<&str>, table: &str) -> Result<Vec<DbColumn>, String> {
        let key = (owner.map(str::to_uppercase), table.to_uppercase());
        if let Some(cols) = self.cache.get(&key) {
            return Ok(cols.clone());
        }
        let of = if key.0.is_some() { ":2" } else { "USER" };
        let query = format!("SELECT COLUMN_NAME, DATA_TYPE, TO_CHAR(CHAR_LENGTH), TO_CHAR(DATA_LENGTH) FROM ALL_TAB_COLUMNS WHERE TABLE_NAME = :1 AND OWNER = {of} ORDER BY COLUMN_ID");
        let mut binds = Vec::new();
        for name in [Some(&key.1), key.0.as_ref()].into_iter().flatten() {
            binds.push(Bind { value: Some(self.texts.put(name)?), kind: BindKind::Text, declared: 0 });
        }
        let texts = self.texts;
        let why = |e| why(texts, e);
        self.next += 1;
        let cursor = format!("cobaltite-lint-columns-{}", self.next);
        let locators = [false, false, false, false];
        self.db.open(&cursor, &query.as_str().into(), &binds, 0, false, &locators, &[], &[]).map_err(why)?;
        let mut rows = Vec::new();
        loop {
            let (fetched, ended) = self.db.fetch(&cursor, 1000, &[]);
            ended.map_err(why)?;
            if fetched.is_empty() {
                break;
            }
            rows.extend(fetched);
        }
        let _ = self.db.close(&cursor);
        let texts = self.texts;
        let text = |c: &Cell| -> String {
            match c {
                Cell::Value(Value::Text(t)) => t.clone(),
                // CHAR data in the bytes of the character set of the connection.
                Cell::Value(Value::Chars(chars)) => texts.shown(chars),
                _ => String::new(),
            }
        };
        let mut cols = Vec::new();
        for row in rows {
            if row.len() < 4 {
                continue;
            }
            let (name, ty) = (text(&row[0]), text(&row[1]));
            let chars: u64 = text(&row[2]).trim().parse().unwrap_or(0);
            let bytes: u64 = text(&row[3]).trim().parse().unwrap_or(0);
            cols.push(DbColumn { name: name.to_uppercase(), data_type: ty.to_uppercase(), char_length: chars, data_length: bytes });
        }
        self.cache.insert(key, cols.clone());
        Ok(cols)
    }
}

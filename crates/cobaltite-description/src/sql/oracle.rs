//! [`Database`] by Oracle Database, through ODPI-C (the `oracle` crate). It needs the Oracle
//! client libraries, such as Instant Client, when it connects.

use std::collections::HashMap;

use oracle::sql_type::{OracleType, ToSql};
use oracle::{Connection, ResultSet, Row};

use super::database::{Answered, Bind, Database, Failed};
use crate::{Cell, Value};

pub struct Oracle {
    default: Option<String>,
    connection: Option<Connection>,
    cursors: HashMap<String, ResultSet<'static, Row>>,
}

impl Oracle {
    pub fn new(default: Option<String>) -> Oracle {
        Oracle { default, connection: None, cursors: HashMap::new() }
    }

    fn connection(&self) -> Answered<&Connection> {
        // As the database says when a statement is executed without a connection.
        self.connection.as_ref().ok_or_else(|| Failed::Database { code: 1012, message: "ORA-01012: not logged on".into() })
    }
}

fn failed(e: oracle::Error) -> Failed {
    match e.db_error() {
        Some(d) => Failed::Database { code: d.code(), message: d.message().trim_end().to_string() },
        None => Failed::Refused(format!("the Oracle client failed: {e}")),
    }
}

/// The value of a bind variable: a text, or a NUMBER made from it, of the type which a block of
/// PL/SQL can also give back.
fn bound(b: &Bind) -> (Option<&str>, OracleType) {
    let t = if b.number { OracleType::Number(0, 0) } else { OracleType::Varchar2(32767) };
    (b.value.as_deref(), t)
}

fn cell(row: &Row, i: usize) -> Answered<Cell> {
    let v = &row.sql_values()[i];
    if v.is_null().map_err(failed)? {
        return Ok(Cell::Null);
    }
    let t = v.oracle_type().map_err(failed)?.clone();
    match t {
        OracleType::Number(..) | OracleType::Float(_) | OracleType::Int64 | OracleType::BinaryFloat | OracleType::BinaryDouble => {
            let text: String = v.get().map_err(failed)?;
            match super::database::oracle_number(&text) {
                Some(d) => Ok(Cell::Value(Value::Number(d))),
                None => Err(Failed::Refused(format!("the number {text} of the column {} of a row is no NUMBER of Oracle (SQL Language Reference 23, 2-12)", i + 1))),
            }
        }
        OracleType::Varchar2(_) | OracleType::NVarchar2(_) | OracleType::Char(_) | OracleType::NChar(_) | OracleType::Long | OracleType::Rowid => {
            Ok(Cell::Value(Value::Text(v.get().map_err(failed)?)))
        }
        OracleType::Raw(_) | OracleType::LongRaw => Ok(Cell::Value(Value::Bytes(v.get().map_err(failed)?))),
        // A DATE and the others become a text by the formats of NLS of the session, which are not
        // done here yet.
        other => Err(Failed::Refused(format!("not supported with a database yet: the column {} of the type {other}; TO_CHAR makes it a text", i + 1))),
    }
}

impl Database for Oracle {
    fn connect(&mut self, user: &str, password: &str, using: Option<&str>) -> Answered<()> {
        let at = using.or(self.default.as_deref()).unwrap_or_default();
        self.cursors.clear();
        self.connection = Some(Connection::connect(user, password, at).map_err(failed)?);
        Ok(())
    }

    fn execute(&mut self, text: &str, binds: &mut [Bind]) -> Answered<u64> {
        let c = self.connection()?;
        let mut statement = c.statement(text).build().map_err(failed)?;
        for (i, b) in binds.iter().enumerate() {
            let (v, t) = bound(b);
            statement.bind(i + 1, &(&v, &t)).map_err(failed)?;
        }
        statement.execute(&[]).map_err(failed)?;
        if statement.is_plsql() {
            for (i, b) in binds.iter_mut().enumerate() {
                b.value = statement.bind_value(i + 1).map_err(failed)?;
            }
        }
        statement.row_count().map_err(failed)
    }

    fn returning(&mut self, text: &str, binds: &[Bind], into: &[bool]) -> Answered<(u64, Vec<Vec<Option<String>>>)> {
        let c = self.connection()?;
        let mut statement = c.statement(text).build().map_err(failed)?;
        for (i, b) in binds.iter().enumerate() {
            let (v, t) = bound(b);
            statement.bind(i + 1, &(&v, &t)).map_err(failed)?;
        }
        for (j, &number) in into.iter().enumerate() {
            let t = if number { OracleType::Number(0, 0) } else { OracleType::Varchar2(32767) };
            statement.bind(binds.len() + j + 1, &t).map_err(failed)?;
        }
        statement.execute(&[]).map_err(failed)?;
        // What each bind variable of INTO got, a value for each row.
        let columns = (0..into.len()).map(|j| statement.returned_values::<_, Option<String>>(binds.len() + j + 1)).collect::<Result<Vec<_>, _>>().map_err(failed)?;
        let n = columns.first().map_or(0, Vec::len);
        let rows = (0..n).map(|r| columns.iter().map(|c| c[r].clone()).collect()).collect();
        Ok((statement.row_count().map_err(failed)?, rows))
    }

    fn open(&mut self, cursor: &str, text: &str, binds: &[Bind]) -> Answered<()> {
        let c = self.connection()?;
        // Each row is fetched when it is wanted: none before, and one at a time.
        let statement = c.statement(text).prefetch_rows(0).fetch_array_size(1).build().map_err(failed)?;
        let values: Vec<_> = binds.iter().map(bound).collect();
        let pairs: Vec<(&Option<&str>, &OracleType)> = values.iter().map(|(v, t)| (v, t)).collect();
        let params: Vec<&dyn ToSql> = pairs.iter().map(|p| p as &dyn ToSql).collect();
        let rows = statement.into_result_set(&params).map_err(failed)?;
        self.cursors.insert(cursor.to_string(), rows);
        Ok(())
    }

    fn fetch(&mut self, cursor: &str, n: usize) -> Answered<Vec<Vec<Cell>>> {
        let Some(rows) = self.cursors.get_mut(cursor) else {
            return Err(Failed::Database { code: 1001, message: "ORA-01001: invalid cursor".into() });
        };
        let mut out = Vec::new();
        while out.len() < n {
            match rows.next() {
                None => break,
                Some(row) => {
                    let row = row.map_err(failed)?;
                    let cells = (0..row.sql_values().len()).map(|i| cell(&row, i)).collect::<Answered<Vec<_>>>()?;
                    out.push(cells);
                }
            }
        }
        Ok(out)
    }

    fn close(&mut self, cursor: &str) -> Answered<()> {
        self.cursors.remove(cursor);
        Ok(())
    }

    fn commit(&mut self) -> Answered<()> {
        self.connection()?.commit().map_err(failed)
    }

    fn rollback(&mut self) -> Answered<()> {
        self.connection()?.rollback().map_err(failed)
    }

    fn disconnect(&mut self) -> Answered<()> {
        self.cursors.clear();
        match self.connection.take() {
            Some(c) => c.close().map_err(failed),
            None => Ok(()),
        }
    }
}

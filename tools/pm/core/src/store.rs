//! The writing side: one connection, one change after another.

use crate::requests::{self, Done};
use crate::rows::{Fields, Tx, fields};
use crate::{Reader, Result, bad, internal, schema};
use pm_api::{Actor, Answer, Code, Refusal, Request};
use rusqlite::Connection;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long a request with the same key gets the first answer again.
const KEY_KEPT: i64 = 24 * 3600;

type Clock = Box<dyn Fn() -> i64 + Send>;

pub struct Store {
    connection: Connection,
    path: PathBuf,
    clock: Clock,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        let now = || {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as i64)
        };
        Store::open_with_clock(path, Box::new(now))
    }

    /// `clock` gives UTC seconds.
    pub fn open_with_clock(path: &Path, clock: Clock) -> Result<Store> {
        let mut connection = Connection::open(path).map_err(internal)?;
        connection
            .busy_timeout(Duration::from_secs(10))
            .map_err(internal)?;
        connection
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(internal)?;
        connection
            .pragma_update(None, "foreign_keys", true)
            .map_err(internal)?;
        schema::migrate(&mut connection, Some(path))?;
        let mut store = Store {
            connection,
            path: path.to_owned(),
            clock,
        };
        store.set_up()?;
        Ok(store)
    }

    /// A connection which only reads, also while a change is under way.
    pub fn reader(&self) -> Result<Reader> {
        Reader::open(&self.path)
    }

    /// The one function for changes. All of it is done, with its row of history, or nothing.
    ///
    /// `key` is the `Idempotency-Key`: the same request with the same key gets the first answer again for 24 hours.
    pub fn change(&mut self, who: &Actor, key: Option<&str>, request: &Request) -> Result<Answer> {
        let fingerprint = fingerprint(who, request)?;
        let now = (self.clock)();
        let mut tx = Tx::begin(&mut self.connection, now)?;
        known(&tx, who)?;
        if let Some(key) = key
            && let Some(first) = tx
                .query(
                    "SELECT * FROM change WHERE request = ?1 AND at > ?2 ORDER BY seq DESC LIMIT 1",
                    &[&key, &(now - KEY_KEPT)],
                )?
                .pop()
        {
            if first["fingerprint"] != json!(fingerprint) {
                return Err(bad(format!(
                    "The Idempotency-Key {key} was used for another request ({}): take a new one.",
                    first["verb"].as_str().unwrap_or("")
                )));
            }
            return serde_json::from_str(first["answer"].as_str().unwrap_or_default())
                .map_err(internal);
        }
        let Done {
            id,
            version,
            number,
            item,
            reason,
        } = requests::apply(&mut tx, who, request)?;
        let answer = Answer {
            id,
            version,
            number,
            change: tx.changed().then_some(tx.seq),
        };
        let row = json!({
            "user": who.user, "run": who.run, "request": key, "fingerprint": fingerprint, "item": item, "verb": request.verb(),
            "reason": reason, "answer": serde_json::to_string(&answer).map_err(internal)?,
        });
        tx.commit(fields(row))?;
        Ok(answer)
    }

    /// The users which are there before anybody can ask: the human, and two for what no person does.
    fn set_up(&mut self) -> Result<()> {
        let now = (self.clock)();
        let mut tx = Tx::begin(&mut self.connection, now)?;
        if !tx.query("SELECT id FROM user LIMIT 1", &[])?.is_empty() {
            return Ok(());
        }
        for (id, kind, name) in [
            ("human", "human", "用户"),
            ("server", "system", "服务"),
            ("pool", "system", "测试机池"),
        ] {
            tx.insert(
                "user",
                json!({ "id": id, "kind": kind, "name": name, "created": now }),
            )?;
        }
        tx.commit(fields(
            json!({ "user": "server", "verb": "set_up", "fingerprint": "", "answer": "{}" }),
        ))
    }

    #[cfg(test)]
    pub(crate) fn connection(&mut self) -> &mut Connection {
        &mut self.connection
    }
}

fn fingerprint(who: &Actor, request: &Request) -> Result<String> {
    let text = serde_json::to_string(&(&who.user, request)).map_err(internal)?;
    Ok(Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn known(tx: &Tx<'_>, who: &Actor) -> Result<()> {
    let refuse = |why: String| Err(Refusal::new(Code::NoUser, why));
    let user: Option<Fields> = tx.row("user", json!({ "id": who.user }))?;
    match user {
        None => return refuse(format!("No user {}.", who.user)),
        Some(user) if user["active"] != json!(1) => {
            return refuse(format!("{} is retired.", who.user));
        }
        Some(_) => {}
    }
    if let Some(run) = &who.run {
        let open = tx
            .row("run", json!({ "id": run }))?
            .is_some_and(|r| r["user"] == json!(who.user) && r["ended"].is_null());
        if !open {
            return refuse(format!(
                "The run {run} of {} is not open; ask the PM.",
                who.user
            ));
        }
    }
    Ok(())
}

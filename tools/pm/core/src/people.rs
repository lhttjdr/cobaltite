//! The members: `people.toml` and what the page 成员 changes (DESIGN.md, 2.1). Nothing else makes one.

use crate::permissions::Roles;
use crate::requests::{Done, reason};
use crate::rows::{Fields, Tx, fields, query};
use crate::work::{end_run, open_of_user, refuse, text};
use crate::workflow::Faults;
use crate::{Result, bad};
use pm_api::{Code, NewPerson, Refusal, SetPerson};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use toml::Spanned;

pub(crate) const SETTING: &str = "people";
/// Names which mean something else at `@` and in commands.
const TAKEN: [&str; 4] = ["user", "human", "server", "pool"];

type Word = Spanned<String>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPerson {
    id: Word,
    name: Word,
    role: Word,
    #[serde(default)]
    good_at: Option<Spanned<Vec<Word>>>,
    active: Option<Spanned<bool>>,
}

impl RawPerson {
    fn good(&self) -> &[Word] {
        self.good_at.as_ref().map_or(&[], |g| g.get_ref())
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    #[serde(default)]
    person: Vec<RawPerson>,
}

/// An entry, in the words of the columns of `user`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    name: String,
    role: String,
    good_at: String,
    active: bool,
}

impl Entry {
    fn of(raw: &RawPerson) -> Entry {
        let good: Vec<_> = raw.good().iter().map(|g| g.get_ref().as_str()).collect();
        Entry {
            name: raw.name.get_ref().trim().to_owned(),
            role: raw.role.get_ref().clone(),
            good_at: json!(good).to_string(),
            active: raw.active.as_ref().is_none_or(|a| *a.get_ref()),
        }
    }

    fn columns(&self) -> Fields {
        fields(
            json!({ "name": self.name, "role": self.role, "good_at": self.good_at, "active": i64::from(self.active) }),
        )
    }
}

/// Why this cannot be the id of a member, by its form alone.
fn wrong_id(id: &str, roles: &Roles) -> Option<String> {
    let small = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    if !id.starts_with(|c: char| c.is_ascii_lowercase())
        || !id.bytes().all(small)
        || id.ends_with('-')
    {
        return Some(format!(
            "{id} is no id: small letters, digits and dashes, a letter first"
        ));
    }
    let of_role = |(name, role): (&String, &crate::permissions::Role)| {
        (name == id || role.short == id).then(|| name.clone())
    };
    if let Some(role) = roles.role.iter().find_map(of_role) {
        return Some(format!("{id} means the role {role}"));
    }
    TAKEN
        .contains(&id)
        .then(|| format!("{id} means something else"))
}

fn raw(text: &str) -> Result<Raw> {
    toml::from_str(text).map_err(|e| bad(format!("people.toml: {}", e.to_string().trim_end())))
}

/// The entries of the file which was loaded last, in the columns of `user`; `good_at` as a list.
pub(crate) fn in_file(connection: &Connection) -> Result<BTreeMap<String, Fields>> {
    let one = |(id, entry): (String, Entry)| {
        let mut columns = entry.columns();
        let good: Value = serde_json::from_str(&entry.good_at).unwrap_or_default();
        columns.insert("good_at".into(), good);
        (id, columns)
    };
    Ok(before(connection)?.into_iter().map(one).collect())
}

/// The file which was loaded last.
fn before(connection: &Connection) -> Result<BTreeMap<String, Entry>> {
    let sql = "SELECT text FROM setting WHERE name = ?1 ORDER BY version DESC LIMIT 1";
    let Some(row) = query(connection, sql, &[&SETTING])?.pop() else {
        return Ok(BTreeMap::new());
    };
    let entries = raw(text(&row, "text"))?.person;
    Ok(entries
        .iter()
        .map(|p| (p.id.get_ref().clone(), Entry::of(p)))
        .collect())
}

/// All faults at once, each with its line.
fn look_through(
    tx: &Tx<'_>,
    roles: &Roles,
    words: &str,
    before: &BTreeMap<String, Entry>,
) -> Result<Vec<(String, Entry)>> {
    let raw = raw(words)?;
    let mut faults = Faults::of(words);
    let epics = crate::board::Epics::loaded(tx.connection())?;
    let mut names: BTreeSet<&str> = BTreeSet::new();
    let (mut found, mut ids) = (Vec::new(), BTreeSet::new());
    let mut single: BTreeMap<&str, &str> = BTreeMap::new();
    for person in &raw.person {
        let (id, entry) = (person.id.get_ref(), Entry::of(person));
        if let Some(why) = wrong_id(id, roles) {
            faults.word(&person.id, why);
        }
        if entry.name.is_empty() {
            faults.word(&person.name, format!("{id} has no name"));
        } else if !names.insert(person.name.get_ref().trim()) {
            faults.word(&person.name, format!("two are called {}", entry.name));
        }
        match roles.role.get(&entry.role) {
            None => faults.word(&person.role, format!("there is no role {}", entry.role)),
            Some(role) if role.single && entry.active => {
                if let Some(other) = single.insert(person.role.get_ref(), id) {
                    let what = format!("{} has one member, and {other} is it", entry.role);
                    faults.word(&person.id, what);
                }
            }
            Some(_) => {}
        }
        for good in person.good() {
            if !epics.is_one(good.get_ref()) {
                faults.word(good, format!("there is no 大目标 {}", good.get_ref()));
            }
        }
        let now = tx.row("user", json!({ "id": id }))?;
        let leaves = now
            .as_ref()
            .is_some_and(|n| text(n, "role") != entry.role || !entry.active);
        let is_new = before.get(id) != Some(&entry);
        if leaves
            && is_new
            && let Some(work) = open_of_user(tx, id)?.first()
        {
            let task = text(work, "task");
            faults.word(&person.id, format!("{id} has {task}: withdraw it first"));
        }
        let same_name = "SELECT id FROM user WHERE name = ?1 AND id <> ?2 AND kind = 'agent'";
        // Before the first file all others stop being members, and keep no name.
        let others = if before.is_empty() {
            Vec::new()
        } else {
            tx.query(same_name, &[&entry.name, id])?
        };
        for other in others {
            // One which the same file gives another name.
            let other = text(&other, "id");
            if !raw.person.iter().any(|p| p.id.get_ref() == other) {
                faults.word(&person.name, format!("{other} is called so"));
            }
        }
        found.push((id.clone(), entry));
        if !ids.insert(id.as_str()) {
            faults.word(&person.id, format!("two have the id {id}"));
        }
    }
    for id in before.keys().filter(|id| !ids.contains(id.as_str())) {
        let what = format!("{id} was there and is missing: an entry stays, with active = false");
        faults.add(0..0, what);
    }
    if roles.role.contains_key("pm") && !single.contains_key("pm") {
        faults.add(0..0, "nobody has the role pm".into());
    }
    faults.end("people.toml")?;
    Ok(found)
}

/// Loads a version of the file. Only what differs from the version before is written, so nothing of the page is taken back.
pub(crate) fn load(
    tx: &mut Tx<'_>,
    who: &pm_api::Actor,
    roles: &Roles,
    words: &str,
    why: &str,
) -> Result<Done> {
    let is_first = setting(tx.connection(), SETTING)?.is_none();
    let before = before(tx.connection())?;
    let now = look_through(tx, roles, words, &before)?;
    if is_first {
        only_members(tx, &now)?;
    }
    let mut done = crate::requests::keep_version(tx, who, "setting", SETTING, words)?;
    let (mut added, mut changed, mut left) = (Vec::new(), Vec::new(), Vec::new());
    let mut changes = Vec::new();
    let mut new_ones = Vec::new();
    for (id, entry) in &now {
        let Some(row) = tx.row("user", json!({ "id": id }))? else {
            new_ones.push((id, entry));
            continue;
        };
        if row["kind"] == json!("old") {
            // One whom the program of before made by itself, and who is a member now.
            let mut new = entry.columns();
            new.insert("kind".into(), json!("agent"));
            changes.push((id.clone(), row, new));
            added.push(id.clone());
            continue;
        }
        let (wanted, old) = (entry.columns(), before.get(id).map(Entry::columns));
        let mut new = Fields::new();
        for (name, value) in wanted {
            if old.as_ref().is_some_and(|o| o[&name] == value) || row[&name] == value {
                continue;
            }
            if old.as_ref().is_none_or(|o| o[&name] != row[&name]) {
                left.push(format!(
                    "{id}: {name} is {} here and {value} in the file",
                    row[&name]
                ));
                continue;
            }
            new.insert(name, value);
        }
        if !new.is_empty() {
            changes.push((id.clone(), row, new));
            changed.push(id.clone());
        }
    }
    // Names can be exchanged and passed on: first everybody lets go of the own one.
    for (id, _, _) in changes.iter().filter(|c| c.2.contains_key("name")) {
        let nobody = json!({ "name": format!("({id})") });
        tx.update("user", json!({ "id": id }), nobody)?;
    }
    for (id, row, new) in changes {
        let name = new.get("name").and_then(Value::as_str).unwrap_or_default();
        name_is_free(tx, words, &id, name)?;
        write(tx, &row, new, why)?;
    }
    for (id, entry) in new_ones {
        name_is_free(tx, words, id, &entry.name)?;
        add(tx, id, entry, why)?;
        added.push(id.clone());
    }
    added.sort_by_key(|id| now.iter().position(|n| n.0 == *id));
    made_users(tx, roles)?;
    for (name, ids) in [("added", added), ("changed", changed), ("left", left)] {
        if !ids.is_empty() {
            done.more.insert(name.into(), json!(ids));
        }
    }
    done.reason = Some(why.to_owned());
    Ok(done)
}

/// Whoever else is called so keeps the name: one whom the page named, or a row which is no member.
fn name_is_free(tx: &Tx<'_>, words: &str, id: &str, name: &str) -> Result<()> {
    let sql = "SELECT id FROM user WHERE name = ?1 AND id <> ?2";
    let Some(other) = tx.query(sql, &[&name, &id])?.pop() else {
        return Ok(());
    };
    let mut faults = Faults::of(words);
    let raw = raw(words)?;
    let own = raw.person.iter().find(|p| p.id.get_ref() == id);
    let at = own.map_or(0..0, |p| p.name.span());
    faults.add(at, format!("{} is called {name} here", text(&other, "id")));
    faults.end("people.toml")
}

/// Before the first file the program made users by itself. Who is not in the file is no member.
fn only_members(tx: &mut Tx<'_>, now: &[(String, Entry)]) -> Result<()> {
    for row in tx.query(
        "SELECT * FROM user WHERE kind = 'agent' ORDER BY rowid",
        &[],
    )? {
        let id = text(&row, "id");
        if now.iter().any(|n| n.0 == id) {
            continue;
        }
        end_run(tx, id, "no member")?;
        for work in open_of_user(tx, id)? {
            let until = json!({ "until": tx.now, "end_reason": "no member" });
            tx.update("assignment", json!({ "number": work["number"] }), until)?;
        }
        let mut new = fields(json!({ "kind": "old", "name": id, "active": 0 }));
        if row["active"] == json!(1) {
            new.insert("retired".into(), json!(tx.now));
            new.insert("retire_reason".into(), json!("not in people.toml"));
        }
        tx.update("user", json!({ "id": id }), new.into())?;
    }
    Ok(())
}

fn add(tx: &mut Tx<'_>, id: &str, entry: &Entry, why: &str) -> Result<()> {
    let mut row = entry.columns();
    row.insert("id".into(), json!(id));
    row.insert("kind".into(), json!("agent"));
    row.insert("created".into(), json!(tx.now));
    if !entry.active {
        row.insert("retired".into(), json!(tx.now));
        row.insert("retire_reason".into(), json!(why));
    }
    tx.insert("user", row.into())
}

/// Writes fields of a member, with what follows from them.
fn write(tx: &mut Tx<'_>, row: &Fields, mut new: Fields, why: &str) -> Result<()> {
    let id = text(row, "id");
    match new.get("active").and_then(Value::as_i64) {
        Some(0) => {
            end_run(tx, id, "retired")?;
            new.insert("retired".into(), json!(tx.now));
            new.insert("retire_reason".into(), json!(why));
        }
        Some(_) => {
            new.insert("retired".into(), Value::Null);
            new.insert("retire_reason".into(), Value::Null);
        }
        None => {}
    }
    let version = row["version"].as_i64().unwrap_or(1) + 1;
    new.insert("version".into(), json!(version));
    tx.update("user", json!({ "id": id }), new.into())?;
    Ok(())
}

/// What stands for the PM, the WBS planner and the coach from before there were members is theirs, as soon as they are there.
fn made_users(tx: &mut Tx<'_>, roles: &Roles) -> Result<()> {
    for (name, role) in roles.role.iter().filter(|(_, r)| r.single) {
        let made = tx.row("user", json!({ "id": role.short }))?;
        if made.is_none() {
            continue;
        }
        let Some(member) = of_single(tx, name)? else {
            continue;
        };
        for table in &crate::schema::TABLES {
            for column in crate::schema::naming_users(tx.connection(), table.name)? {
                let sql = format!("SELECT * FROM {} WHERE \"{column}\" = ?1", table.name);
                for row in tx.query(&sql, &[&role.short])? {
                    let new = json!({ (&*column): member });
                    if table.name == "task" {
                        tx.set_item(text(&row, "item"), new)?;
                    } else {
                        tx.update(table.name, table.key_of(&row), new)?;
                    }
                }
            }
        }
        // The history names it, so the row stays.
        tx.update(
            "user",
            json!({ "id": role.short }),
            json!({ "kind": "old", "active": 0, "retire_reason": format!("is {member}") }),
        )?;
    }
    Ok(())
}

/// The member of a role which has only one.
pub(crate) fn of_single(tx: &Tx<'_>, role: &str) -> Result<Option<String>> {
    let sql = "SELECT id FROM user WHERE role = ?1 AND kind = 'agent' AND active = 1 LIMIT 1";
    let row = tx.query(sql, &[&role])?.pop();
    Ok(row.map(|r| text(&r, "id").to_owned()))
}

/// The id behind a word of a command: `pm`, `wbs` and `coach` mean the one member of their role.
pub(crate) fn member(connection: &Connection, word: &str) -> Result<String> {
    let sql = "SELECT u.id FROM user u JOIN role r ON r.name = u.role
        WHERE r.single = 1 AND (r.short = ?1 OR r.name = ?1) AND u.kind = 'agent' AND u.active = 1 LIMIT 1";
    let row = query(connection, sql, &[&word])?.pop();
    Ok(row.map_or(word.to_owned(), |r| text(&r, "id").to_owned()))
}

/// The setting with the text which this service wrote last into the file.
const WRITTEN: &str = "people-written";

fn setting(connection: &Connection, name: &str) -> Result<Option<String>> {
    let sql = "SELECT text FROM setting WHERE name = ?1 ORDER BY version DESC LIMIT 1";
    let row = query(connection, sql, &[&name])?.pop();
    Ok(row.map(|r| text(&r, "text").to_owned()))
}

/// The file with what the page changed since it was loaded: only these values are written anew, the order and the comments stay.
fn as_it_should_be(connection: &Connection, loaded: &str) -> Result<String> {
    let mut edits: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    let mut new = String::new();
    let raw = raw(loaded)?;
    let sql = "SELECT * FROM user WHERE kind = 'agent' ORDER BY rowid";
    for row in query(connection, sql, &[])? {
        let id = text(&row, "id");
        let word = |w: &str| json!(w).to_string();
        let good: Vec<String> = serde_json::from_str(text(&row, "good_at")).unwrap_or_default();
        let good: Vec<_> = good.iter().map(|g| word(g)).collect();
        let good = format!("[{}]", good.join(", "));
        let is_active = row["active"] == json!(1);
        let Some(person) = raw.person.iter().find(|p| p.id.get_ref() == id) else {
            new += &format!(
                "[[person]]\nid = {}\nname = {}\nrole = {}\n",
                word(id),
                word(text(&row, "name")),
                word(text(&row, "role"))
            );
            if good != "[]" {
                new += &format!("good_at = {good}\n");
            }
            if !is_active {
                new += "active = false\n";
            }
            continue;
        };
        let was = Entry::of(person);
        for (field, now, before) in [
            (&person.name, text(&row, "name"), &was.name),
            (&person.role, text(&row, "role"), &was.role),
        ] {
            if now != before {
                edits.push((field.span(), word(now)));
            }
        }
        // One which has no line yet gets it below the role.
        let below = loaded[person.role.span().end..]
            .find('\n')
            .map_or(loaded.len(), |n| person.role.span().end + n);
        let changed = [
            (
                was.good_at != text(&row, "good_at"),
                person.good_at.as_ref().map(Spanned::span),
                "good_at",
                good,
            ),
            (
                was.active != is_active,
                person.active.as_ref().map(Spanned::span),
                "active",
                is_active.to_string(),
            ),
        ];
        for (_, at, name, value) in changed.into_iter().filter(|c| c.0) {
            edits.push(match at {
                Some(at) => (at, value),
                None => (below..below, format!("\n{name} = {value}")),
            });
        }
    }
    let mut file = loaded.to_owned();
    // From the end, so that the places before stay where they are; of two at one place the first one stands first.
    edits.sort_by_key(|e| e.0.start);
    for (at, value) in edits.into_iter().rev() {
        file.replace_range(at, &value);
    }
    if !new.is_empty() && !file.ends_with('\n') {
        file.push('\n');
    }
    Ok(file + &new)
}

/// The text which the file should have, read again as a load would read it: a file can have a form in which it cannot be changed value
/// by value (`person = [ { … } ]`), and one that is wrong would stop every later load. None: no file was loaded yet.
fn new_text(connection: &Connection) -> Result<Option<(String, String)>> {
    let Some(loaded) = setting(connection, SETTING)? else {
        return Ok(None);
    };
    let wanted = as_it_should_be(connection, &loaded)?;
    let cannot = |why: String| {
        Refusal::new(
            Code::PersonInvalid,
            format!(
                "people.toml cannot take this change: {why} Write it into the file by hand, or give it the form with [[person]]."
            ),
        )
    };
    let read = raw(&wanted).map_err(|r| cannot(format!("{}.", r.message.trim_end_matches('.'))))?;
    let read: BTreeMap<_, _> = read
        .person
        .iter()
        .map(|p| (p.id.get_ref().clone(), Entry::of(p).columns()))
        .collect();
    let mut have = BTreeMap::new();
    for row in query(connection, "SELECT * FROM user WHERE kind = 'agent'", &[])? {
        let columns = ["name", "role", "good_at", "active"];
        let own = columns.map(|c| (c.to_owned(), row[c].clone()));
        have.insert(text(&row, "id").to_owned(), Fields::from_iter(own));
    }
    if let Some(other) = have
        .keys()
        .chain(read.keys())
        .find(|id| have.get(*id) != read.get(*id))
    {
        return Err(cannot(format!(
            "the entry of {other} would be another one."
        )));
    }
    Ok(Some((loaded, wanted)))
}

/// What is to be done with `people.toml` of the main checkout.
pub(crate) enum File {
    Good,
    /// To be written, when what is kept of it is committed.
    Write(String),
    /// Somebody else has changed it, and it is left alone.
    Foreign,
}

/// Compares the file with the members. Each text is kept here before it is written, so that one which stands there after a crash is
/// known as our own.
pub(crate) fn look_at_file(tx: &mut Tx<'_>, path: &std::path::Path) -> Result<File> {
    let Some((loaded, wanted)) = new_text(tx.connection())? else {
        return Ok(File::Good);
    };
    let there = std::fs::read_to_string(path).unwrap_or_default();
    let sql = "SELECT 1 AS x FROM setting WHERE name = ?1 AND text = ?2 LIMIT 1";
    let ours =
        there == wanted || there == loaded || !tx.query(sql, &[&WRITTEN, &there])?.is_empty();
    if !ours {
        // Nothing to write: then it is only not on `main` yet.
        return Ok(if wanted == loaded {
            File::Good
        } else {
            File::Foreign
        });
    }
    if wanted != loaded || there != wanted {
        let server = pm_api::Actor {
            user: "server".into(),
            run: None,
        };
        crate::requests::keep_version(tx, &server, "setting", WRITTEN, &wanted)?;
    }
    Ok(if there == wanted {
        File::Good
    } else {
        File::Write(wanted)
    })
}

/// In one step: nobody reads half of it.
pub(crate) fn write_file(path: &std::path::Path, words: &str) -> Result<()> {
    let failed = |e: std::io::Error| crate::internal(format!("{}: {e}", path.display()));
    let beside = path.with_extension("toml.new");
    std::fs::write(&beside, words).map_err(failed)?;
    std::fs::rename(&beside, path).map_err(failed)
}

/// Is the file in the checkout the one which this service wrote? Then it goes with the next commit.
pub(crate) fn is_written_here(connection: &Connection, path: &std::path::Path) -> Result<bool> {
    let there = std::fs::read_to_string(path).unwrap_or_default();
    Ok(setting(connection, WRITTEN)?.as_ref() == Some(&there))
}

// On the page

fn invalid<T>(words: String) -> Result<T> {
    refuse(Code::PersonInvalid, words)
}

/// What must hold for a member with this name and role, whoever writes it.
fn fits(tx: &Tx<'_>, roles: &Roles, id: &str, entry: &Entry, good_at: &[String]) -> Result<()> {
    if entry.name.is_empty() {
        return invalid(format!("{id} needs a name."));
    }
    let same = "SELECT id FROM user WHERE name = ?1 AND id <> ?2";
    if let Some(other) = tx.query(same, &[&entry.name, &id])?.first() {
        return invalid(format!(
            "{} is the name of {}.",
            entry.name,
            text(other, "id")
        ));
    }
    let Some(role) = roles.role.get(&entry.role) else {
        return invalid(format!("There is no role {}.", entry.role));
    };
    if role.single
        && entry.active
        && let Some(other) = of_single(tx, &entry.role)?.filter(|o| o != id)
    {
        return invalid(format!("{} has one member, {other}.", entry.role));
    }
    let epics = crate::board::Epics::loaded(tx.connection())?;
    if let Some(unknown) = good_at.iter().find(|g| !epics.is_one(g)) {
        return invalid(format!("There is no 大目标 {unknown}."));
    }
    Ok(())
}

pub(crate) fn add_person(
    tx: &mut Tx<'_>,
    roles: &Roles,
    person: &NewPerson,
    why: &str,
) -> Result<Done> {
    reason(why)?;
    let id = person.id.trim();
    if let Some(wrong) = wrong_id(id, roles) {
        return invalid(format!("{wrong}."));
    }
    if let Some(there) = tx.row("user", json!({ "id": id }))? {
        let left = match there["retired"].as_i64() {
            Some(at) => format!(", left {}", crate::sprint::date_of(tx, at)?),
            None => String::new(),
        };
        return invalid(format!(
            "{id} is taken ({}{left}): an id is never given again.",
            text(&there, "name")
        ));
    }
    let entry = Entry {
        name: person.name.trim().to_owned(),
        role: person.role.clone(),
        good_at: json!(person.good_at).to_string(),
        active: true,
    };
    fits(tx, roles, id, &entry, &person.good_at)?;
    add(tx, id, &entry, why)?;
    new_text(tx.connection())?;
    Ok(told(id, why, Some(1)))
}

fn told(id: &str, why: &str, version: Option<i64>) -> Done {
    Done {
        id: id.into(),
        reason: Some(why.trim().into()),
        version,
        ..Done::default()
    }
}

/// A member, as it was read.
fn the_member(tx: &Tx<'_>, id: &str, version: Option<i64>) -> Result<Fields> {
    let id = member(tx.connection(), id)?;
    let Some(row) = tx
        .row("user", json!({ "id": id }))?
        .filter(|r| r["kind"] == json!("agent"))
    else {
        return refuse(Code::NotFound, format!("There is no member {id}."));
    };
    if version.is_some_and(|v| row["version"] != json!(v)) {
        return Err(Refusal {
            current: Some(Value::Object(row.clone())),
            ..Refusal::new(
                Code::VersionConflict,
                format!(
                    "{id} was changed since it was read (version {} now).",
                    row["version"]
                ),
            )
        });
    }
    Ok(row)
}

fn is_free(tx: &Tx<'_>, id: &str) -> Result<()> {
    match open_of_user(tx, id)?.first() {
        None => Ok(()),
        Some(work) => refuse(
            Code::UserRetired,
            format!("{id} has {}: withdraw it first.", text(work, "task")),
        ),
    }
}

pub(crate) fn set_person(
    tx: &mut Tx<'_>,
    roles: &Roles,
    id: &str,
    set: &SetPerson,
    why: &str,
) -> Result<Done> {
    reason(why)?;
    let row = the_member(tx, id, set.version)?;
    let id = text(&row, "id").to_owned();
    let good: Vec<String> = match &set.good_at {
        Some(good) => good.clone(),
        None => serde_json::from_str(text(&row, "good_at")).unwrap_or_default(),
    };
    let entry = Entry {
        name: set
            .name
            .as_deref()
            .unwrap_or(text(&row, "name"))
            .trim()
            .to_owned(),
        role: set.role.as_deref().unwrap_or(text(&row, "role")).to_owned(),
        good_at: json!(good).to_string(),
        active: row["active"] == json!(1),
    };
    if entry.role != text(&row, "role") {
        is_free(tx, &id)?;
    }
    fits(tx, roles, &id, &entry, &good)?;
    let new: Fields = entry
        .columns()
        .into_iter()
        .filter(|(n, v)| row[n] != *v)
        .collect();
    if !new.is_empty() {
        write(tx, &row, new, why)?;
        new_text(tx.connection())?;
    }
    let now = tx.row("user", json!({ "id": id }))?.unwrap_or_default();
    Ok(told(&id, why, now["version"].as_i64()))
}

/// Leaves, or comes back.
pub(crate) fn set_active(
    tx: &mut Tx<'_>,
    roles: &Roles,
    id: &str,
    active: bool,
    version: Option<i64>,
    why: &str,
) -> Result<Done> {
    let row = the_member(tx, id, version)?;
    let id = text(&row, "id").to_owned();
    reason(why)?;
    if (row["active"] == json!(1)) == active {
        let state = if active { "active" } else { "retired" };
        return refuse(Code::UserRetired, format!("{id} is {state}."));
    }
    if active {
        let entry = Entry {
            name: text(&row, "name").into(),
            role: text(&row, "role").into(),
            good_at: String::new(),
            active,
        };
        fits(tx, roles, &id, &entry, &[])?;
    } else {
        is_free(tx, &id)?;
    }
    write(
        tx,
        &row,
        fields(json!({ "active": i64::from(active) })),
        why,
    )?;
    if !active {
        for d in tx.query(
            "SELECT number FROM chat_delivery WHERE to_user = ?1 AND state IN ('pending', 'claimed')",
            &[&id],
        )? {
            tx.update(
                "chat_delivery",
                json!({ "number": d["number"] }),
                json!({ "state": "failed", "why": format!("{id} has left") }),
            )?;
        }
    }
    new_text(tx.connection())?;
    let now = row["version"].as_i64().map(|v| v + 1);
    Ok(told(&id, why, now))
}

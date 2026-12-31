//! One search over the tasks and the texts beside them, and what names what (DESIGN.md, 15.4 to 15.6). It only reads its
//! sources. What it knows of them lies in a file of its own, which can be deleted at any time.

mod find;
mod names;
mod page;
mod sources;
mod states;
mod texts;
mod tree;
mod words;

pub use find::Question;
pub use page::{Page, Wanted};
pub(crate) use sources::{id_of_today, title_of_issue};
pub use states::as_on_the_board;

use crate::names::owner_of;
use crate::rows::query;
use crate::{Hidden, Places, Result, internal};
use rusqlite::{Connection, OpenFlags, Transaction, params};
use sources::{Disk, Git, Issue, LEDGER};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::Duration;
use texts::Text;
use tree::Tree;

/// The form of the file. Another one is built anew.
const FORM: i64 = 2;
/// So many texts are taken in at once; others can search in between.
const AT_ONCE: usize = 200;

pub struct Search {
    file: PathBuf,
    database: PathBuf,
    places: Places,
    revision: String,
    writer: Mutex<Writer>,
    /// Held while a new file is made.
    making: Mutex<()>,
    settings: RwLock<Arc<Settings>>,
    /// All sources were read once.
    whole: AtomicBool,
    /// Of the database, and of the disk and git: how the last pass over them went.
    passes: Mutex<[Pass; 2]>,
}

/// The connection which writes, and the file it has open: another one can lie under its name since.
struct Writer {
    connection: Connection,
    file: Option<u64>,
}

#[derive(Clone, Debug, Default)]
struct Pass {
    /// When it went well the last time.
    good: Option<i64>,
    /// Since when it fails, and why now.
    failed: Option<(i64, String)>,
}

/// What decides how a text is shown. When it changes, everything is read again.
#[derive(Default)]
struct Settings {
    hidden: Hidden,
    tree: Tree,
    /// Which commit of `main` the tree is from.
    commit: String,
    /// The files as they were read.
    files: [String; 2],
}

/// How many texts a pass took in, and how many it took away.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Renewed {
    pub taken: usize,
    pub gone: usize,
}

impl std::ops::AddAssign for Renewed {
    fn add_assign(&mut self, other: Renewed) {
        self.taken += other.taken;
        self.gone += other.gone;
    }
}

impl Search {
    /// `file`: where the index lies. One which is broken or of another form is made anew.
    pub fn open(file: &Path, database: &Path, places: Places, revision: &str) -> Result<Search> {
        let writer = Writer::open(file)?;
        let whole = state(&writer.connection, "whole")?.is_some();
        let search = Search {
            file: file.to_owned(),
            database: database.to_owned(),
            places,
            revision: revision.to_owned(),
            writer: Mutex::new(writer),
            making: Mutex::default(),
            settings: RwLock::default(),
            whole: AtomicBool::new(whole),
            passes: Mutex::default(),
        };
        search.set_up()?;
        Ok(search)
    }

    /// Takes up the private words of the database, and `pages.toml` and `epics.toml` of `main`; until they are there, those of
    /// this program. Says whether anything is another than before.
    fn set_up(&self) -> Result<bool> {
        let had = self.settings();
        // With git away the tree of before goes on; `renew` says that it fails.
        let commit = self.git().commit().unwrap_or_else(|_| had.commit.clone());
        let hidden = Hidden::of(&self.database()?)?;
        if had.commit == commit && had.hidden == hidden && !had.files[0].is_empty() {
            return Ok(false);
        }
        let file = |name: &str, own: &str| {
            self.git()
                .tool(&commit, name)
                .unwrap_or_else(|| own.to_owned())
        };
        let own = [
            include_str!("../../../pages.toml"),
            include_str!("../../../epics.toml"),
        ];
        let mut files = [file("pages.toml", own[0]), file("epics.toml", own[1])];
        // With a fault in a file on `main` the one before goes on, at the beginning that of this program.
        let mut tree = Tree::parse(&files[0], &files[1]);
        if let Err(fault) = &tree {
            eprintln!("pm-server: search: {}", fault.message);
            files = if had.files[0].is_empty() {
                own.map(str::to_owned)
            } else {
                had.files.clone()
            };
            tree = Tree::parse(&files[0], &files[1]);
        }
        if commit == had.commit && !had.files[0].is_empty() {
            files = had.files.clone();
            tree = Tree::parse(&files[0], &files[1]);
        }
        let changed = had.hidden != hidden || had.files != files;
        let new = Settings {
            hidden,
            tree: tree?,
            commit,
            files,
        };
        *self
            .settings
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Arc::new(new);
        Ok(changed)
    }

    fn settings(&self) -> Arc<Settings> {
        self.settings
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn issues(&self) -> Result<HashMap<String, Issue>> {
        sources::issues(&self.database()?, &self.settings().hidden)
    }

    /// Forgets everything; the next pass reads all sources.
    pub fn forget(&self) -> Result<()> {
        self.forget_all(&mut self.lock()?.connection)
    }

    fn forget_all(&self, writer: &mut Connection) -> Result<()> {
        let tx = writer.transaction().map_err(internal)?;
        tx.execute_batch(
            "DELETE FROM named; DELETE FROM part; DELETE FROM doc; DELETE FROM state; INSERT INTO words (words) VALUES ('delete-all')",
        )
        .map_err(internal)?;
        tx.commit().map_err(internal)?;
        self.whole.store(false, Ordering::Relaxed);
        Ok(())
    }

    /// Takes in what changed in the database, and with `files` on the disk and on `main` too. A new index takes all of it.
    pub fn renew(&self, files: bool) -> Result<Renewed> {
        let mut writer = self.lock()?;
        let writer = &mut writer.connection;
        let files = files || !self.whole.load(Ordering::Relaxed);
        // One source which is away keeps nothing back from the others.
        let items = self.passed(
            0,
            self.renew_basis(writer)
                .and_then(|()| self.renew_items(writer)),
        );
        if !files {
            return items;
        }
        let disk = self.renew_disk(writer);
        let git = self.renew_git(writer);
        let of_files = self.passed(
            1,
            disk.and_then(|mut d| {
                git.map(|g| {
                    d += g;
                    d
                })
            }),
        );
        let mut done = items?;
        done += of_files?;
        if !self.whole.load(Ordering::Relaxed) {
            writer
                .execute("INSERT INTO words (words) VALUES ('optimize')", [])
                .map_err(internal)?;
            keep(writer, "whole", "yes")?;
            self.whole.store(true, Ordering::Relaxed);
        }
        Ok(done)
    }

    /// Another list of private words or another tree: everything is read anew.
    fn renew_basis(&self, writer: &mut Connection) -> Result<()> {
        self.set_up()?;
        let settings = self.settings();
        let [words, tree] = basis(&settings);
        // Begun with git away: that of this program is no reason to forget what was read with that of `main`.
        let is_other_tree =
            !settings.commit.is_empty() && state(writer, "tree")?.as_ref() != Some(&tree);
        if state(writer, "private")?.as_ref() != Some(&words) || is_other_tree {
            self.forget_all(writer)?;
            keep(writer, "private", &words)?;
            if !settings.commit.is_empty() {
                keep(writer, "tree", &tree)?;
            }
        }
        Ok(())
    }

    fn passed(&self, which: usize, done: Result<Renewed>) -> Result<Renewed> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let mut passes = self.passes.lock().unwrap_or_else(PoisonError::into_inner);
        let pass = &mut passes[which];
        match &done {
            Ok(_) => {
                *pass = Pass {
                    good: Some(now),
                    failed: None,
                }
            }
            Err(refusal) => {
                let since = pass
                    .failed
                    .as_ref()
                    .map_or(pass.good.unwrap_or(now), |f| f.0);
                pass.failed = Some((since, refusal.message.clone()));
            }
        }
        done
    }

    /// Since when the index does not follow its sources, and why. None: it does.
    pub fn behind(&self) -> Option<(i64, String)> {
        let passes = self.passes.lock().unwrap_or_else(PoisonError::into_inner);
        passes.iter().filter_map(|p| p.failed.clone()).min()
    }

    /// The same as a line for `wake`.
    pub fn line_for_wake(&self) -> Option<String> {
        let (since, why) = self.behind()?;
        let sql = "SELECT strftime('%m-%d %H:%M', ?1, 'unixepoch', 'localtime')";
        let time = self.database().and_then(|d| {
            d.query_row(sql, [since], |r| r.get::<_, String>(0))
                .map_err(internal)
        });
        Some(format!(
            "pm find and the pages know nothing newer than {}: {}",
            time.unwrap_or_default(),
            why.trim()
        ))
    }

    /// The writing side. When its file was deleted, it goes on with a new one.
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Writer>> {
        // A panic gave its transaction back.
        let mut writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        if writer.file != inode(&self.file) {
            self.make_anew()?;
            *writer = Writer::open(&self.file)?;
            let whole = state(&writer.connection, "whole")?.is_some();
            self.whole.store(whole, Ordering::Relaxed);
        }
        Ok(writer)
    }

    /// An empty one, when there is none: everything waits in it to be read.
    fn make_anew(&self) -> Result<()> {
        let _one_at_a_time = self.making.lock().unwrap_or_else(PoisonError::into_inner);
        if inode(&self.file).is_none() {
            self.whole.store(false, Ordering::Relaxed);
            remove(&self.file)?;
            open(&self.file)?;
        }
        Ok(())
    }

    fn reader(&self) -> Result<Connection> {
        self.make_anew()?;
        read_only(&self.file)
    }

    fn database(&self) -> Result<Connection> {
        read_only(&self.database)
    }

    fn disk(&self) -> Disk<'_> {
        Disk(&self.places)
    }

    fn git(&self) -> Git<'_> {
        Git {
            repository: &self.places.repository,
            revision: &self.revision,
        }
    }

    fn renew_items(&self, writer: &mut Connection) -> Result<Renewed> {
        let database = self.database()?;
        let sql =
            "SELECT seq, at || ' ' || fingerprint AS sign FROM change ORDER BY seq DESC LIMIT 1";
        let Some(last) = query(&database, sql, &[])?.pop() else {
            return Ok(Renewed::default());
        };
        let sign = |row: &crate::rows::Fields| format!("{} {}", row["seq"], row["sign"]);
        let (seen, now) = (state(writer, "change")?, sign(&last));
        if seen.as_ref() == Some(&now) {
            return Ok(Renewed::default());
        }
        // After a restore the history can be another one.
        let number: i64 = seen
            .as_ref()
            .and_then(|s| s.split(' ').next()?.parse().ok())
            .unwrap_or(0);
        let sql = "SELECT seq, at || ' ' || fingerprint AS sign FROM change WHERE seq = ?1";
        let goes_on = query(&database, sql, &[&number])?
            .pop()
            .is_some_and(|row| Some(sign(&row)) == seen);
        let ids: BTreeSet<String> = if goes_on {
            query(
                &database,
                "SELECT items FROM change WHERE seq > ?1",
                &[&number],
            )?
            .iter()
            .flat_map(|row| row["items"].as_str().unwrap_or_default().split_whitespace())
            .map(|id| owner_of(id).to_owned())
            .collect()
        } else {
            let had = known(writer, "database")?.into_keys();
            let mut ids: BTreeSet<String> =
                had.filter(|k| sources::kind_of_item(k) != "task").collect();
            let rows = query(&database, "SELECT id FROM item WHERE kind <> 'task'", &[])?;
            ids.extend(
                rows.iter()
                    .filter_map(|r| r["id"].as_str().map(str::to_owned)),
            );
            ids
        };
        let mut done = Renewed::default();
        let settings = self.settings();
        let ids: Vec<_> = ids.into_iter().collect();
        for some in ids.chunks(AT_ONCE) {
            let tx = writer.transaction().map_err(internal)?;
            for id in some {
                let texts = sources::item(&database, id, &settings.hidden, &self.places.files)?;
                // Its tasks too: one can be gone.
                let had = texts_of_issue(&tx, id)?;
                for key in had.iter().filter(|k| !texts.iter().any(|t| t.key == **k)) {
                    done.gone += usize::from(take_away(&tx, key)?);
                }
                if let Some(issue) = texts.first() {
                    // A study is called as its issue: under another title it is taken in again with the next look at the disk.
                    tx.execute("UPDATE doc SET stamp = '' WHERE source = 'disk' AND key GLOB ?1 AND label NOT LIKE '%' || ?2 || '%'", [format!("{LEDGER}studies/{id}*"), issue.title.clone()])
                        .map_err(internal)?;
                }
                for text in &texts {
                    put(&tx, "database", "", text, &text.title, false)?;
                    done.taken += 1;
                }
            }
            tx.commit().map_err(internal)?;
        }
        keep(writer, "change", &now)?;
        Ok(done)
    }

    fn renew_disk(&self, writer: &mut Connection) -> Result<Renewed> {
        let (disk, now) = (self.disk(), self.disk().stamps());
        let had = known(writer, "disk")?;
        let mut done = gone(writer, &had, &now)?;
        let (settings, issues) = (self.settings(), self.issues()?);
        for (path, stamp) in changed(&had, &now) {
            // One which is gone meanwhile is missed in the next pass.
            if let Some(text) = disk.text(path, &settings.hidden) {
                let tx = writer.transaction().map_err(internal)?;
                let label = settings.tree.label(path, path, &text.title, &issues);
                put(
                    &tx,
                    "disk",
                    stamp,
                    &text,
                    &label,
                    settings.tree.is_closed(path),
                )?;
                tx.commit().map_err(internal)?;
                done.taken += 1;
            }
        }
        Ok(done)
    }

    fn renew_git(&self, writer: &mut Connection) -> Result<Renewed> {
        let (git, commit) = (self.git(), self.git().commit()?);
        let seen = state(writer, "commit")?;
        if seen.as_ref() == Some(&commit) {
            return Ok(Renewed::default());
        }
        let had = known(writer, "git")?;
        let now = git.searched(&commit, &self.disk())?;
        let mut done = gone(writer, &had, &now)?;
        let changed = changed(&had, &now);
        let (settings, issues) = (self.settings(), self.issues()?);
        // The commit seen last can be gone after a change of the history.
        let times = match &seen {
            Some(seen) => git
                .times(Some(seen), &commit)
                .or_else(|_| git.times(None, &commit))?,
            None => git.times(None, &commit)?,
        };
        for some in changed.chunks(AT_ONCE) {
            let blobs: Vec<_> = some.iter().map(|(_, blob)| blob.as_str()).collect();
            let contents = git.contents(&blobs, &settings.hidden)?;
            let tx = writer.transaction().map_err(internal)?;
            for ((path, blob), content) in some.iter().zip(contents) {
                let mut text = Text::of_file(path, content, sources::division(path));
                text.at = times.get(*path).copied();
                let label =
                    settings
                        .tree
                        .label(path, &sources::about(path).together, &text.title, &issues);
                put(&tx, "git", blob, &text, &label, false)?;
                done.taken += 1;
            }
            tx.commit().map_err(internal)?;
        }
        keep(writer, "commit", &commit)?;
        Ok(done)
    }
}

/// Counts the changes of how `secrets` looks for private words and keys.
const MASKED: &str = "2";

/// By what the texts were taken in: the private words, and the tree.
fn basis(settings: &Settings) -> [String; 2] {
    use sha2::{Digest, Sha256};
    let sum = |parts: &[String]| {
        let mut sum = Sha256::new();
        for part in parts {
            sum.update(part);
            sum.update([0]);
        }
        sum.finalize().iter().map(|b| format!("{b:02x}")).collect()
    };
    // The way in which words are looked for, too: an index of before can have one which is found now.
    let hidden = [&[MASKED.to_owned()], settings.hidden.0.as_slice()].concat();
    [sum(&hidden), sum(&settings.files)]
}

/// Which file lies there now.
fn inode(file: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(file).ok().map(|m| m.ino())
}

impl Writer {
    /// A file which is broken or of another form is made anew. What a deleted one left beside it goes too.
    fn open(file: &Path) -> Result<Writer> {
        if inode(file).is_none() {
            remove(file)?;
        }
        let connection = match open(file) {
            Ok(connection) => connection,
            Err(_) => {
                remove(file)?;
                open(file)?
            }
        };
        Ok(Writer {
            connection,
            file: inode(file),
        })
    }
}

/// The keys of an issue and its tasks in the index.
fn texts_of_issue(connection: &Connection, id: &str) -> Result<Vec<String>> {
    let sql = "SELECT key FROM doc WHERE source = 'database' AND (key = ?1 OR key GLOB ?1 || '[-.][0-9]*')";
    let rows = query(connection, sql, &[&id])?;
    Ok(rows
        .iter()
        .filter_map(|r| r["key"].as_str().map(str::to_owned))
        .collect())
}

fn open(file: &Path) -> Result<Connection> {
    let connection = Connection::open(file).map_err(internal)?;
    connection
        .busy_timeout(Duration::from_secs(10))
        .map_err(internal)?;
    connection
        .pragma_update(None, "journal_mode", "WAL")
        .map_err(internal)?;
    // It can be built anew: a crash of the machine may cost its end.
    connection
        .pragma_update(None, "synchronous", "NORMAL")
        .map_err(internal)?;
    let form: i64 = connection
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(internal)?;
    if form == 0 {
        let sql = format!(
            "BEGIN; {} PRAGMA user_version = {FORM}; COMMIT",
            include_str!("schema.sql")
        );
        connection.execute_batch(&sql).map_err(internal)?;
    } else if form != FORM {
        return Err(internal(format!("the index has the form {form}")));
    }
    // A broken file shows here, not at the first question.
    connection
        .query_row("SELECT count(*) FROM doc", [], |r| r.get::<_, i64>(0))
        .map_err(internal)?;
    Ok(connection)
}

fn remove(file: &Path) -> Result<()> {
    for end in ["", "-wal", "-shm"] {
        let mut name = file.as_os_str().to_owned();
        name.push(end);
        match std::fs::remove_file(&name) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(internal(e)),
            _ => {}
        }
    }
    Ok(())
}

fn read_only(file: &Path) -> Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let connection = Connection::open_with_flags(file, flags).map_err(internal)?;
    connection
        .busy_timeout(Duration::from_secs(10))
        .map_err(internal)?;
    Ok(connection)
}

fn state(connection: &Connection, name: &str) -> Result<Option<String>> {
    let rows = query(
        connection,
        "SELECT value FROM state WHERE name = ?1",
        &[&name],
    )?;
    Ok(rows
        .first()
        .and_then(|r| r["value"].as_str().map(str::to_owned)))
}

fn keep(connection: &Connection, name: &str, value: &str) -> Result<()> {
    connection
        .execute(
            "INSERT INTO state VALUES (?1, ?2) ON CONFLICT DO UPDATE SET value = excluded.value",
            [name, value],
        )
        .map(drop)
        .map_err(internal)
}

/// Key -> stamp of the texts of a source.
fn known(connection: &Connection, source: &str) -> Result<HashMap<String, String>> {
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    let rows = query(
        connection,
        "SELECT key, stamp FROM doc WHERE source = ?1",
        &[&source],
    )?;
    Ok(rows
        .iter()
        .map(|r| (text(&r["key"]), text(&r["stamp"])))
        .collect())
}

type Stamps = HashMap<String, String>;

fn changed<'n>(had: &Stamps, now: &'n Stamps) -> Vec<(&'n String, &'n String)> {
    let mut new: Vec<_> = now
        .iter()
        .filter(|(path, stamp)| had.get(*path) != Some(*stamp))
        .collect();
    new.sort();
    new
}

fn gone(writer: &mut Connection, had: &Stamps, now: &Stamps) -> Result<Renewed> {
    let tx = writer.transaction().map_err(internal)?;
    let mut done = Renewed::default();
    for path in had.keys().filter(|p| !now.contains_key(*p)) {
        done.gone += usize::from(take_away(&tx, path)?);
    }
    tx.commit().map_err(internal)?;
    Ok(done)
}

fn take_away(tx: &Transaction<'_>, key: &str) -> Result<bool> {
    for sql in [
        "DELETE FROM words WHERE rowid IN (SELECT p.number FROM part p JOIN doc d ON d.number = p.doc WHERE d.key = ?1)",
        "DELETE FROM named WHERE doc = (SELECT number FROM doc WHERE key = ?1)",
        "DELETE FROM part WHERE doc = (SELECT number FROM doc WHERE key = ?1)",
    ] {
        tx.execute(sql, [key]).map_err(internal)?;
    }
    let count = tx
        .execute("DELETE FROM doc WHERE key = ?1", [key])
        .map_err(internal)?;
    Ok(count > 0)
}

/// Takes a text in, in the place of what was known of it.
fn put(
    tx: &Transaction<'_>,
    source: &str,
    stamp: &str,
    text: &Text,
    label: &str,
    past: bool,
) -> Result<()> {
    take_away(tx, &text.key)?;
    let mut about = sources::about(&text.key);
    if source == "database" {
        about.kind = sources::kind_of_item(&text.key);
    }
    let of_tree = source != "database" || about.kind == "sprint";
    let (state, category) = text.state.unzip();
    let closed = past || matches!(category, Some("done" | "out"));
    tx.prepare_cached("INSERT INTO doc (key, source, stamp, kind, space, lang, together, title, label, state, category, closed, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)")
        .and_then(|mut s| s.execute(params![text.key, source, stamp, about.kind, of_tree.then_some(about.space), about.lang, about.together, text.title, label, state, category, closed, text.at]))
        .map_err(internal)?;
    let doc = tx.last_insert_rowid();
    // A task is found by its number and its texts: the words of the title belong to its issue.
    let title = match about.kind {
        "task" => words::one_form(&text.key),
        _ => words::one_form(&format!(
            "{} {label} {} {}",
            name_in_title(&text.key),
            text.title,
            text.other_title
        )),
    };
    let mut new_part = tx
        .prepare_cached("INSERT INTO part (doc, kind, heading, \"from\", \"to\", at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
        .map_err(internal)?;
    let mut new_words = tx
        .prepare_cached("INSERT INTO words (rowid, title, heading, text) VALUES (?1, ?2, ?3, ?4)")
        .map_err(internal)?;
    let lines: Vec<&str> = text.body.lines().collect();
    for part in &text.parts {
        new_part
            .execute(params![
                doc,
                part.kind,
                part.heading,
                part.from as i64,
                part.to as i64,
                part.at
            ])
            .map_err(internal)?;
        let number = tx.last_insert_rowid();
        let head = about.kind == "task" && part.from == 1;
        let body = if head {
            String::new()
        } else {
            words::one_form(&lines[part.from - 1..part.to].join("\n"))
        };
        new_words
            .execute(params![
                number,
                title,
                if head {
                    String::new()
                } else {
                    words::one_form(&part.heading)
                },
                body
            ])
            .map_err(internal)?;
    }
    let mut new_name = tx
        .prepare_cached("INSERT OR IGNORE INTO named VALUES (?1, ?2, ?3)")
        .map_err(internal)?;
    for (name, line) in &text.names {
        new_name
            .execute(params![name, doc, *line as i64])
            .map_err(internal)?;
    }
    Ok(())
}

/// A task is found by its id, a file by its name: `T1213.md`, `B308.md`, `files.tsv`.
fn name_in_title(key: &str) -> &str {
    let name = key.rsplit('/').next().unwrap_or(key);
    name.rsplit_once('.').map_or(name, |(name, _)| name)
}

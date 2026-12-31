//! Files at issues, tasks and deliveries, and the reports of agents (DESIGN.md, 4.9).

use crate::names::owner_of;
use crate::requests::{Done, entry, of_item, the_item};
use crate::rows::{Fields, Tx, query};
use crate::work::{hash_of, text};
use crate::{Reader, Result, bad, internal, secrets, words};
use pm_api::{Actor, Code, FileKind, Heard, NewFile, Refusal};
use rusqlite::ToSql;
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// All files together, in bytes.
const MOST: i64 = 2 << 30;
/// From this share of it on `wake` says so, in hundredths.
const FULL_FROM: i64 = 80;
/// These count at every hand-over; others when the self-check names them.
const LOGS: [&str; 4] = ["tests.log", "suites.log", "unit.log", "precheck.log"];
/// A line of a report in its comment.
const LINE: usize = 200;

/// The folder with the contents, beside the database.
#[derive(Clone, Debug, Default)]
pub struct Contents {
    pub folder: PathBuf,
    /// Another limit than 2 GB, for a trial.
    pub most: Option<i64>,
}

fn failed(path: &Path, error: std::io::Error) -> Refusal {
    internal(format!("{}: {error}", path.display()))
}

pub(crate) fn private_folder(path: &Path) -> Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .map_err(|e| failed(path, e))
}

impl Contents {
    pub fn most(&self) -> i64 {
        self.most.unwrap_or(MOST)
    }

    /// Where the content with this sum is, or would be.
    pub fn path(&self, sum: &str) -> PathBuf {
        self.folder.join(sum.get(..2).unwrap_or("00")).join(sum)
    }

    pub fn read(&self, sum: &str) -> Result<Vec<u8>> {
        fs::read(self.path(sum)).map_err(|_| {
            Refusal::new(
                Code::NotFound,
                "The content is not here: this database came from the export or a backup, and the folder of the files has it not.",
            )
        })
    }

    /// On the disk before anything names it: killed after this, a content without a row stays, which does no harm.
    fn keep(&self, sum: &str, content: &[u8]) -> Result<()> {
        let path = self.path(sum);
        if path.is_file() {
            return Ok(());
        }
        let folder = path.parent().unwrap_or(&self.folder);
        private_folder(folder)?;
        let mut new = tempfile::Builder::new()
            .prefix(".new-")
            .permissions(fs::Permissions::from_mode(0o600))
            .tempfile_in(folder)
            .map_err(|e| failed(folder, e))?;
        new.write_all(content)
            .and_then(|()| new.as_file().sync_all())
            .map_err(|e| failed(&path, e))?;
        new.persist(&path).map_err(|e| failed(&path, e.error))?;
        fs::File::open(folder)
            .and_then(|f| f.sync_all())
            .map_err(|e| failed(folder, e))
    }
}

/// `image/png`, by the first bytes.
fn picture(content: &[u8]) -> Option<&'static str> {
    if content.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if content.starts_with(b"\xff\xd8\xff") {
        Some("image/jpeg")
    } else if content.starts_with(b"RIFF") && content.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

fn is_name(name: &str) -> bool {
    (1..=100).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// Refuses what no rule about issues has to be asked for: name, size, form, and what must not be told.
fn look(kind: FileKind, name: &str, content: &[u8], words: &[String]) -> Result<()> {
    if !is_name(name) {
        return Err(bad(
            "The name of a file has letters, digits, . _ and -, at most 100.",
        ));
    }
    if content.is_empty() {
        return Err(bad(format!("{name} is empty.")));
    }
    if content.len() > kind.most() {
        return Err(too_large(kind, name));
    }
    if kind == FileKind::Picture {
        return match picture(content) {
            Some(_) => Ok(()),
            None => Err(Refusal::new(
                Code::WrongKind,
                format!("{name} is no picture: PNG, JPEG or WebP, by its first bytes."),
            )),
        };
    }
    // Nobody can look through it.
    let packed = [&b"\x1f\x8b"[..], b"BZh", b"\x28\xb5\x2f\xfd", b"\xfd7zXZ"];
    if packed.iter().any(|p| content.starts_with(p)) {
        return Err(Refusal::new(
            Code::WrongKind,
            format!("{name} is compressed: give it as a text."),
        ));
    }
    let text = match secrets::of_two_bytes(content) {
        Some(text) => text.into(),
        None => String::from_utf8_lossy(content),
    };
    match secrets::find(&text, words).first() {
        None => Ok(()),
        Some(found) => Err(Refusal::new(
            Code::PrivateText,
            format!(
                "{name}, line {}: {}. Take it out, then give the file again.",
                found.line(&text),
                found.kind
            ),
        )),
    }
}

pub fn too_large(kind: FileKind, name: &str) -> Refusal {
    Refusal::new(
        Code::TooLarge,
        format!(
            "{name} is too large: a {} has at most {} MB. Give the part which shows it.",
            kind.name(),
            kind.most() >> 20
        ),
    )
}

/// What a row says of a content.
fn described(kind: FileKind, name: &str, content: &[u8], made: i64) -> NewFile {
    let media = if kind == FileKind::Picture {
        picture(content).unwrap_or_default()
    } else {
        "text/plain"
    };
    NewFile {
        kind,
        name: name.into(),
        size: content.len() as i64,
        sha256: hash_of(content),
        media: media.into(),
        utf8: kind != FileKind::Picture
            && secrets::of_two_bytes(content).is_none()
            && std::str::from_utf8(content).is_ok(),
        made,
        commit: None,
        masked: 0,
    }
}

/// Lays down the content of a file which somebody gives.
pub fn lay(
    contents: &Contents,
    kind: FileKind,
    name: &str,
    content: &[u8],
    made: i64,
    words: &[String],
) -> Result<NewFile> {
    if kind == FileKind::Report {
        return Err(bad(
            "A report is written by the hook alone, from the last message of the agent.",
        ));
    }
    look(kind, name, content, words)?;
    let file = described(kind, name, content, made);
    contents.keep(&file.sha256, content)?;
    Ok(file)
}

/// Lays down the last message of an agent. Nobody is there to correct it, so what must not be told is taken out.
pub(crate) fn lay_report(
    contents: &Contents,
    message: &str,
    made: i64,
    words: &[String],
) -> Result<NewFile> {
    let (clean, masked) = secrets::mask(message, words);
    let mut file = described(FileKind::Report, "report.md", clean.as_bytes(), made);
    file.masked = masked as i64;
    contents.keep(&file.sha256, clean.as_bytes())?;
    Ok(file)
}

/// The commit of the worktree of a issue. The old names stand beside the main checkout: `../koopa-rs-x`, `koopa-rs-x`.
pub fn commit_of(repository: &Path, worktree: &str) -> Option<String> {
    if worktree.is_empty() {
        return None;
    }
    let beside = repository.parent().unwrap_or(repository);
    let mut git = std::process::Command::new("git");
    git.arg("--no-optional-locks")
        .arg("-C")
        .arg(beside.join(worktree.trim_start_matches("../")))
        .args(["rev-parse", "--short=10", "HEAD"]);
    let out = crate::programs::output(&mut git, b"", std::time::Duration::from_secs(10)).ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// The logs of a hand-over: those which always count, and those which the self-check names.
pub(crate) fn logs(
    contents: &Contents,
    ledger: &Path,
    issue: &str,
    commit: Option<&str>,
    words: &[String],
) -> Result<Vec<NewFile>> {
    let checks = ledger.join("selfcheck");
    let folder = checks.join(format!("{issue}-logs"));
    let mut said = String::new();
    for file in fs::read_dir(&checks).into_iter().flatten().flatten() {
        let name = file.file_name().to_string_lossy().into_owned();
        if name.starts_with(&format!("{issue}-")) && name.ends_with(".tsv") {
            said.push_str(&String::from_utf8_lossy(
                &fs::read(file.path()).unwrap_or_default(),
            ));
            said.push('\n');
        }
    }
    let named = |name: &str| {
        said.match_indices(name).any(|(at, _)| {
            said[..at].ends_with('/')
                && !said[at + name.len()..].starts_with(|c: char| c.is_ascii_alphanumeric())
        })
    };
    let mut found = Vec::new();
    for file in fs::read_dir(&folder).into_iter().flatten().flatten() {
        let name = file.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".log") || !(LOGS.contains(&name.as_str()) || named(&name)) {
            continue;
        }
        let path = file.path();
        if file
            .metadata()
            .is_ok_and(|m| m.len() > FileKind::Log.most() as u64)
        {
            return Err(too_large(FileKind::Log, &format!("{issue}-logs/{name}")));
        }
        let content = fs::read(&path).map_err(|e| failed(&path, e))?;
        if content.is_empty() {
            continue; // proves nothing, and the check of the template says what is missing
        }
        let made = file
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs() as i64);
        let mut log =
            lay(contents, FileKind::Log, &name, &content, made, words).map_err(|r| Refusal {
                message: format!("{issue}-logs/{}", r.message),
                ..r
            })?;
        log.commit = commit.map(str::to_owned);
        found.push(log);
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(found)
}

/// `D0412`
pub(crate) fn id(number: i64) -> String {
    format!("D{number:04}")
}

fn the_file(tx: &Tx<'_>, number: i64) -> Result<Fields> {
    tx.row("file", json!({ "number": number }))?
        .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no {}.", id(number))))
}

/// The bytes which all contents have together; one which two files have counts once.
fn used(connection: &rusqlite::Connection) -> Result<i64> {
    let sql = "SELECT coalesce(sum(size), 0) AS n FROM (SELECT max(size) AS size FROM file GROUP BY sha256)";
    Ok(query(connection, sql, &[])?[0]["n"].as_i64().unwrap_or(0))
}

/// A line for `wake` when it gets full.
pub(crate) fn nearly_full(connection: &rusqlite::Connection, most: i64) -> Result<Option<String>> {
    let used = used(connection)?;
    let hundredths = used * 100 / most.max(1);
    Ok((hundredths >= FULL_FROM).then(|| {
        format!(
            "the files have {hundredths} % of {} MB; at 100 % uploads are refused: decide what goes away",
            most >> 20
        )
    }))
}

fn may_have_files(tx: &Tx<'_>, id: &str) -> Result<()> {
    let item = the_item(tx, id)?;
    if matches!(text(&item, "kind"), "issue" | "task" | "delivery") {
        return Ok(());
    }
    Err(bad(format!(
        "{id} is a {}: a file belongs to a issue, a task or a delivery.",
        text(&item, "kind")
    )))
}

fn insert(
    tx: &mut Tx<'_>,
    item: Option<&str>,
    file: &NewFile,
    user: Option<&str>,
    run: Option<&str>,
    heard: Option<&Heard>,
) -> Result<i64> {
    let number = crate::backup::next_id(tx, 'D', "SELECT max(number) AS n FROM file")?;
    tx.insert(
        "file",
        json!({
            "number": number, "item": item, "kind": file.kind.name(), "name": file.name, "size": file.size, "sha256": file.sha256,
            "type": file.media, "utf8": file.utf8, "user": user, "run": run, "at": tx.now, "made": file.made, "commit": file.commit,
            "masked": file.masked, "by_hook": heard.map(|h| h.by.name()), "agent": heard.map(|h| &h.agent),
            "agent_type": heard.map(|h| &h.agent_type), "told_at": heard.map(|h| h.at),
        }),
    )?;
    Ok(number)
}

fn is_place_for(tx: &Tx<'_>, file: &NewFile) -> Result<()> {
    let known = tx.query(
        "SELECT 1 AS x FROM file WHERE sha256 = ?1 LIMIT 1",
        &[&file.sha256],
    )?;
    let most = tx.contents().most();
    if known.is_empty() && used(tx.connection())? + file.size > most {
        return Err(Refusal::new(
            Code::FilesFull,
            format!(
                "The files have their {} MB: the PM decides what goes away. Reports are still taken.",
                most >> 20
            ),
        ));
    }
    Ok(())
}

pub(crate) fn add(tx: &mut Tx<'_>, who: &Actor, item: &str, file: &NewFile) -> Result<Done> {
    may_have_files(tx, item)?;
    is_place_for(tx, file)?;
    let number = insert(
        tx,
        Some(item),
        file,
        Some(&who.user),
        who.run.as_deref(),
        None,
    )?;
    Ok(told(number, item, file.kind == FileKind::Picture))
}

fn told(number: i64, item: &str, picture: bool) -> Done {
    let mut done = of_item(item, None);
    done.number = Some(number);
    done.more.insert("file".into(), json!(id(number)));
    if picture {
        done.more.insert(
            "warnings".into(),
            json!(["A picture is not looked through: see to it that nothing private is on it."]),
        );
    }
    done
}

pub(crate) fn withdraw(tx: &mut Tx<'_>, who: &Actor, number: i64, of_others: bool) -> Result<Done> {
    let file = the_file(tx, number)?;
    if !of_others && file["user"] != json!(who.user) {
        return Err(Refusal::new(
            Code::NotAllowed,
            format!(
                "{} is of {}: its author withdraws it, or the PM.",
                id(number),
                file["user"].as_str().unwrap_or("nobody known")
            ),
        ));
    }
    if file["withdrawn"].is_null() {
        tx.update(
            "file",
            json!({ "number": number }),
            json!({ "withdrawn": tx.now }),
        )?;
        for comment in comments_of(tx, number)? {
            tx.update("entry", comment, json!({ "withdrawn": tx.now }))?;
        }
    }
    Ok(Done {
        id: id(number),
        number: Some(number),
        item: file["item"].as_str().map(str::to_owned),
        ..Done::default()
    })
}

fn comments_of(tx: &Tx<'_>, number: i64) -> Result<Vec<Value>> {
    let rows = tx.query("SELECT number FROM entry WHERE file = ?1", &[&number])?;
    Ok(rows
        .iter()
        .map(|r| json!({ "number": r["number"] }))
        .collect())
}

/// Who stands behind what an agent brought: never the PM or the user, whatever type the agent has and whatever duties the PM had,
/// since a word of these counts for more.
fn word_of(tx: &Tx<'_>, user: String) -> Result<Option<String>> {
    let row = tx.row("user", json!({ "id": user }))?.unwrap_or_default();
    let is_agent = row["kind"] == json!("agent") && row["role"] != json!("pm");
    Ok(is_agent.then_some(user))
}

/// Lays a report which has no place, or a file which was laid at a wrong one, where it belongs.
pub(crate) fn place(tx: &mut Tx<'_>, number: i64, item: &str) -> Result<Done> {
    may_have_files(tx, item)?;
    let file = the_file(tx, number)?;
    if !file["withdrawn"].is_null() {
        return Err(bad(format!("{} was withdrawn.", id(number))));
    }
    // Whose it is: known by its run or its upload, or the last one of the role of this agent who had the task.
    let sql = "SELECT a.user FROM assignment a JOIN user u ON u.id = a.user WHERE a.task = ?1 AND u.role = ?2 ORDER BY a.number DESC LIMIT 1";
    let role = match file["agent_type"].as_str() {
        Some("general-purpose") => Some("helper"),
        role => role,
    };
    let known = file["by_hook"].is_null() || !file["run"].is_null();
    let user = match file["user"].as_str().filter(|_| known) {
        Some(user) => Some(user.to_owned()),
        None => tx
            .query(sql, &[&item, &role])?
            .first()
            .map(|r| text(r, "user").to_owned()),
    };
    let user = match user {
        Some(user) if !file["by_hook"].is_null() => word_of(tx, user)?,
        user => user,
    };
    tx.update(
        "file",
        json!({ "number": number }),
        json!({ "item": item, "user": user }),
    )?;
    let comments = comments_of(tx, number)?;
    // It stays the word of an agent, whoever lays it: of one whom nobody knows the server tells it, and its head has the role.
    let author = Actor {
        user: user.unwrap_or_else(|| "server".into()),
        run: file["run"].as_str().map(str::to_owned),
    };
    if comments.is_empty() {
        comment(tx, &author, number)?;
    }
    for one in comments {
        let words = words_of(tx, &author, number)?;
        let new = json!({ "item": owner_of(item), "user": author.user, "text": words });
        tx.update("entry", one, new)?;
    }
    Ok(told(number, item, false))
}

/// The task which a run was given for: that of the assignment under which it began.
pub(crate) fn task_of(tx: &Tx<'_>, run: &Fields) -> Result<Option<String>> {
    let sql = "SELECT task FROM assignment WHERE user = ?1 AND since <= ?2 AND (until IS NULL OR until >= ?2) ORDER BY number DESC LIMIT 1";
    let found = tx.query(sql, &[&run["user"].as_str(), &run["started"].as_i64()])?;
    Ok(found.first().map(|r| text(r, "task").to_owned()))
}

pub(crate) fn add_report(
    tx: &mut Tx<'_>,
    file: &NewFile,
    heard: &Heard,
    run: Option<&str>,
) -> Result<Done> {
    let run = run
        .map(|r| tx.row("run", json!({ "id": r })))
        .transpose()?
        .flatten();
    let task = run.as_ref().map(|r| task_of(tx, r)).transpose()?.flatten();
    let word = match &run {
        Some(run) => word_of(tx, text(run, "user").to_owned())?,
        None => None,
    };
    let (user, run) = match (&run, &task) {
        (Some(run), Some(_)) => (word.as_deref(), Some(text(run, "id"))),
        _ => (None, None),
    };
    let number = insert(tx, task.as_deref(), file, user, run, Some(heard))?;
    let (Some(user), Some(task)) = (user, task) else {
        return Ok(Done {
            id: id(number),
            number: Some(number),
            ..Done::default()
        });
    };
    let author = Actor {
        user: user.to_owned(),
        run: run.map(str::to_owned),
    };
    comment(tx, &author, number)?;
    Ok(told(number, &task, false))
}

/// Those reports of an agent which nobody could place, once somebody says which run it is.
pub(crate) fn place_those_of(tx: &mut Tx<'_>, run: &Fields, agent: &str) -> Result<()> {
    let Some(task) = task_of(tx, run)? else {
        return Ok(());
    };
    let since = run["started"].as_i64().unwrap_or(0) * 1000;
    let sql = "SELECT number FROM file WHERE item IS NULL AND withdrawn IS NULL AND agent = ?1 AND told_at >= ?2 ORDER BY number";
    let author = Actor {
        user: text(run, "user").to_owned(),
        run: Some(text(run, "id").to_owned()),
    };
    for row in tx.query(sql, &[&agent, &since])? {
        let number = row["number"].as_i64().unwrap_or(0);
        tx.update(
            "file",
            json!({ "number": number }),
            json!({ "item": task, "user": author.user, "run": author.run }),
        )?;
        comment(tx, &author, number)?;
    }
    Ok(())
}

/// The short comment to a report, in the name of the one whose it is.
fn comment(tx: &mut Tx<'_>, author: &Actor, number: i64) -> Result<()> {
    let file = the_file(tx, number)?;
    if file["kind"] != json!("report") {
        return Ok(());
    }
    let words = words_of(tx, author, number)?;
    // At the issue, where everybody reads; its head names the task.
    entry(tx, author, owner_of(text(&file, "item")), "comment", &words)?;
    let entry = tx.next_number("entry")? - 1;
    tx.update(
        "entry",
        json!({ "number": entry }),
        json!({ "file": number }),
    )?;
    Ok(())
}

fn words_of(tx: &Tx<'_>, author: &Actor, number: i64) -> Result<String> {
    let file = the_file(tx, number)?;
    let item = text(&file, "item").to_owned();
    let content = tx.contents().read(text(&file, "sha256"))?;
    let said = Said::of(&String::from_utf8_lossy(&content));
    let mut head = format!("Report {} · {item}", id(number));
    if let Some(task) = tx.row("task", json!({ "item": item }))? {
        // A return has begun the next round already.
        let since = match &author.run {
            Some(run) => tx
                .row("run", json!({ "id": run }))?
                .and_then(|r| r["started"].as_i64()),
            None => None,
        };
        let judged = tx.query(
            "SELECT round FROM review WHERE item = ?1 AND user = ?2 AND at >= ?3 AND kind = 'task' ORDER BY number DESC LIMIT 1",
            &[&item, &author.user, &since],
        )?;
        let round = judged
            .first()
            .map_or(&task["round"], |r| &r["round"])
            .clone();
        head = format!("{head} {}, round {round}", text(&task, "key"));
    }
    if author.user == "server" {
        head = format!("{head} · {}", text(&file, "agent_type"));
    }
    let mut lines = vec![match said.state {
        Some(state) => format!("{head} · {state}"),
        None => head,
    }];
    lines.extend(said.summary);
    lines.extend(said.lines);
    let masked = file["masked"].as_i64().unwrap_or(0);
    if masked > 0 {
        lines.push(format!(
            "Taken out in {masked} place{}: a key, a token or a private word",
            if masked == 1 { "" } else { "s" }
        ));
    }
    Ok(lines.join("\n"))
}

/// What the comment takes from a report.
#[derive(Debug, PartialEq, Eq)]
struct Said {
    state: Option<String>,
    /// Its own lines after `要点:` (4.10), whole.
    summary: Vec<String>,
    lines: Vec<String>,
}

fn cut(words: &str, most: usize) -> String {
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= most {
        return words;
    }
    format!("{}…", words.chars().take(most).collect::<String>())
}

impl Said {
    fn of(report: &str) -> Said {
        let lines: Vec<_> = report.lines().map(str::trim).collect();
        // Without the signs of Markdown before and around the word.
        let plain = |line: &str| {
            line.trim_start_matches(['*', '#', '-', ' '])
                .replace("**", "")
        };
        let begins = |line: &str, name: &str| -> Option<String> {
            Some(
                plain(line)
                    .strip_prefix(name)?
                    .strip_prefix(':')?
                    .trim()
                    .to_owned(),
            )
        };
        let is_head = |line: &str| {
            let line = plain(line);
            let name = line.split(':').next().unwrap_or_default();
            line.contains(':')
                && name.starts_with(|c: char| c.is_ascii_uppercase())
                && name.bytes().all(|b| b.is_ascii_alphabetic())
        };
        let mut found = Vec::new();
        for name in ["Commits", "Tests", "Affected", "Needs"] {
            let Some((at, words)) = lines
                .iter()
                .enumerate()
                .find_map(|(n, l)| Some((n, begins(l, name)?)))
            else {
                continue;
            };
            // A list below it belongs to it.
            let words = if words.is_empty() {
                let below = lines[at + 1..]
                    .iter()
                    .take_while(|l| !l.is_empty() && !is_head(l));
                below.map(|l| plain(l)).collect::<Vec<_>>().join("; ")
            } else {
                words
            };
            if !words.is_empty() {
                found.push(cut(&format!("{name}: {words}"), LINE));
            }
        }
        // `T0007 review` or `T0007-3 review`, the first line of a report; or `State: review`.
        let first = lines.iter().find(|l| !l.is_empty()).copied().unwrap_or("");
        let of_first = plain(first)
            .split_once([' ', ':'])
            .filter(|(id, _)| crate::ledger::is_issue(owner_of(id)))
            .map(|(_, rest)| rest.trim().to_owned());
        let state = lines
            .iter()
            .find_map(|l| begins(l, "State"))
            .or(of_first)
            .filter(|s| !s.is_empty())
            .map(|s| cut(&s, LINE));
        let summary = lines.iter().enumerate().find_map(|(n, l)| {
            let line = plain(l);
            let first = line.strip_prefix("要点")?.strip_prefix([':', '：'])?.trim();
            let below = lines[n + 1..]
                .iter()
                .take_while(|l| !l.is_empty() && !is_head(l) && !l.starts_with('#'));
            let all = std::iter::once(first.to_owned()).chain(below.map(|l| plain(l)));
            Some(all.filter(|l| !l.is_empty()).take(3).collect::<Vec<_>>())
        });
        let summary = summary.unwrap_or_default();
        if found.is_empty() && state.is_none() && summary.is_empty() {
            found.push(cut(report, 300));
        }
        Said {
            state,
            summary,
            lines: found,
        }
    }
}

/// Which logs count at a hand-over: those of the disk, which are taken in unless they are here already, and of those given
/// to the task before the newest of each name.
pub(crate) fn count(
    tx: &mut Tx<'_>,
    author: &Actor,
    task: &str,
    round: &Value,
    logs: &[NewFile],
) -> Result<Vec<String>> {
    let issue = owner_of(task).to_owned();
    let mut counted: Vec<Fields> = Vec::new();
    for log in logs {
        let same = "SELECT * FROM file WHERE kind = 'log' AND withdrawn IS NULL AND name = ?1 AND sha256 = ?2
            AND (item = ?3 OR item IN (SELECT id FROM item WHERE parent = ?3)) ORDER BY number DESC LIMIT 1";
        let there = tx.query(same, &[&log.name, &log.sha256, &issue])?;
        let row = match there.into_iter().next() {
            Some(row) => row,
            None => {
                is_place_for(tx, log)?;
                let number = insert(
                    tx,
                    Some(task),
                    log,
                    Some(&author.user),
                    author.run.as_deref(),
                    None,
                )?;
                the_file(tx, number)?
            }
        };
        counted.push(row);
    }
    let given = "SELECT * FROM file WHERE kind = 'log' AND withdrawn IS NULL AND item = ?1 ORDER BY made, number";
    for row in tx.query(given, &[&task])? {
        match counted.iter_mut().find(|c| c["name"] == row["name"]) {
            Some(old) if old["made"].as_i64() < row["made"].as_i64() => *old = row,
            Some(_) => {}
            None => counted.push(row),
        }
    }
    let mut numbers: Vec<_> = counted
        .iter()
        .filter_map(|r| r["number"].as_i64())
        .collect();
    numbers.sort_unstable();
    for number in &numbers {
        let key = json!({ "file": number, "task": task, "round": round });
        if tx.row("file_counted", key.clone())?.is_none() {
            tx.insert("file_counted", key)?;
        }
    }
    Ok(numbers.into_iter().map(id).collect())
}

/// What a check of a template reads: the logs of the issue, with those which this hand-over takes in.
pub(crate) fn for_checks(tx: &Tx<'_>, issue: &str, logs: &[NewFile]) -> Result<Value> {
    let sql = "SELECT number, name, made, sha256 FROM file WHERE kind = 'log' AND withdrawn IS NULL
        AND (item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')) ORDER BY made, number";
    let mut found: Vec<Value> = tx
        .query(sql, &[&issue])?
        .iter()
        .map(|r| {
            let number = r["number"].as_i64().unwrap_or(0);
            json!({ "number": id(number), "name": r["name"], "made": r["made"], "path": tx.contents().path(text(r, "sha256")) })
        })
        .collect();
    found.extend(logs.iter().map(
        |l| json!({ "number": null, "name": l.name, "made": l.made, "path": tx.contents().path(&l.sha256) }),
    ));
    Ok(json!(found))
}

/// Which files are asked for.
#[derive(Clone, Debug, Default)]
pub struct FileFilter {
    pub kind: Option<String>,
    /// Only the newest of each kind and name at each item.
    pub newest: bool,
}

const LISTED: &str = "SELECT f.*, NOT EXISTS (SELECT 1 FROM file n WHERE n.item = f.item AND n.kind = f.kind AND n.name = f.name AND n.withdrawn IS NULL
        AND (n.made, n.number) > (f.made, f.number)) AS newest,
    (SELECT group_concat(task || ' round ' || round, ', ') FROM file_counted WHERE file = f.number) AS counted
    FROM file f WHERE f.withdrawn IS NULL";

/// The row as it is shown: with `id`, and yes and no as such.
fn shown(row: &mut Fields) {
    let number = row["number"].as_i64().unwrap_or(0);
    row.insert("id".into(), json!(id(number)));
    for name in ["utf8", "newest"] {
        if let Some(value) = row.get_mut(name) {
            *value = json!(*value == json!(1));
        }
    }
}

impl Reader {
    fn files(&self, more: &str, parameters: &[&dyn ToSql]) -> Result<Vec<Fields>> {
        let mut rows = query(self.connection(), &format!("{LISTED} {more}"), parameters)?;
        rows.iter_mut().for_each(shown);
        Ok(rows)
    }

    /// Of an item and its tasks; at an open delivery those of its issues too.
    pub fn files_of(&self, item: &str, filter: &FileFilter) -> Result<Value> {
        let of = query(
            self.connection(),
            "SELECT kind, state FROM item WHERE id = ?1",
            &[&item],
        )?;
        let Some(of) = of.first() else {
            return Err(Refusal::new(Code::NotFound, format!("There is no {item}.")));
        };
        let open = of["kind"] == json!("delivery") && of["state"] == json!("open");
        let more = "AND (?2 IS NULL OR f.kind = ?2) AND f.item IN (SELECT id FROM item WHERE id = ?1 OR parent = ?1 AND kind = 'task'
            OR ?3 AND (id IN (SELECT \"to\" FROM issue_link WHERE \"from\" = ?1 AND kind = 'contains' AND until IS NULL)
                OR kind = 'task' AND parent IN (SELECT \"to\" FROM issue_link WHERE \"from\" = ?1 AND kind = 'contains' AND until IS NULL)))
            ORDER BY f.number";
        let mut rows = self.files(more, &[&item, &filter.kind, &open])?;
        if filter.newest {
            rows.retain(|r| r["newest"] == json!(true));
        }
        Ok(json!({ "files": rows }))
    }

    /// Also one which was withdrawn: its number still tells what it was.
    pub fn file(&self, number: i64) -> Result<Value> {
        let sql = LISTED.replace("f.withdrawn IS NULL", "f.number = ?1");
        let mut row = query(self.connection(), &sql, &[&number])?
            .pop()
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no {}.", id(number))))?;
        shown(&mut row);
        Ok(Value::Object(row))
    }

    /// The newest report of each task of a issue.
    pub(crate) fn newest_reports(&self, issue: &str) -> Result<Value> {
        let more = "AND f.kind = 'report' AND f.number IN (SELECT max(number) FROM file WHERE kind = 'report' AND withdrawn IS NULL
            AND (item = ?1 OR item IN (SELECT id FROM item WHERE parent = ?1 AND kind = 'task')) GROUP BY item) ORDER BY f.item";
        Ok(json!(self.files(more, &[&issue])?))
    }

    /// What counted at the last hand-over of a issue.
    pub(crate) fn last_counted(&self, issue: &str) -> Result<Value> {
        let last = "SELECT c.task, c.round FROM file_counted c JOIN item i ON i.id = c.task JOIN file f ON f.number = c.file WHERE i.parent = ?1
            ORDER BY i.position DESC, c.round DESC LIMIT 1";
        let last = query(self.connection(), last, &[&issue])?;
        let Some(last) = last.first() else {
            return Ok(json!([]));
        };
        let more = "AND f.number IN (SELECT file FROM file_counted WHERE task = ?1 AND round = ?2) ORDER BY f.name";
        Ok(json!(self.files(
            more,
            &[&last["task"].as_str(), &last["round"].as_i64()]
        )?))
    }

    /// The newest report of each task of an issue, and of those which it contains.
    pub fn reports_of(&self, id: &str) -> Result<Value> {
        let owners = "SELECT id FROM item WHERE id = ?1 AND kind IN ('issue', 'delivery') UNION ALL SELECT \"to\" FROM issue_link WHERE \"from\" = ?1 AND kind = 'contains' AND until IS NULL";
        let owners = query(self.connection(), owners, &[&id])?;
        if owners.is_empty() {
            return Err(Refusal::new(
                Code::NotFound,
                format!("There is no issue {id}."),
            ));
        }
        let mut all = Vec::new();
        for owner in &owners {
            if let Value::Array(rows) = self.newest_reports(text(owner, "id"))? {
                all.extend(rows);
            }
        }
        Ok(json!({ "files": all }))
    }

    /// The private words, in the form in which they are compared.
    pub fn private_words(&self) -> Result<Vec<String>> {
        words::listed_in(self.connection())
    }

    /// Whose worktree the commit is of, at an upload.
    pub fn worktree_of(&self, item: &str) -> Result<String> {
        let sql = "SELECT worktree FROM issue WHERE item = ?1 OR item = (SELECT parent FROM item WHERE id = ?1)";
        let rows = query(self.connection(), sql, &[&item])?;
        Ok(rows
            .first()
            .map(|r| text(r, "worktree").to_owned())
            .unwrap_or_default())
    }
}

/// The part of a text which is asked for: `1-2000`, or `-2000` for the last ones.
pub fn lines_of(content: &[u8], lines: &str) -> Result<Vec<u8>> {
    let wrong = || {
        bad(format!(
            "lines={lines} is not known: 1-2000, or -2000 for the last ones."
        ))
    };
    let (from, to) = lines.split_once('-').ok_or_else(wrong)?;
    let to: usize = to.parse().map_err(|_| wrong())?;
    let all: Vec<_> = content.split_inclusive(|b| *b == b'\n').collect();
    let (from, to) = if from.is_empty() {
        (all.len().saturating_sub(to), all.len())
    } else {
        let from: usize = from.parse().map_err(|_| wrong())?;
        if from == 0 || from > to {
            return Err(wrong());
        }
        (from - 1, to)
    };
    Ok(all
        .get(from.min(all.len())..to.min(all.len()))
        .unwrap_or_default()
        .concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_comment_takes_from_a_report() {
        let said = |state: Option<&str>, lines: &[&str]| Said {
            state: state.map(str::to_owned),
            summary: vec![],
            lines: lines.iter().map(|l| (*l).to_owned()).collect(),
        };
        let all = "T1213 review\nDone: a\nCommits: 1a2b3c4d5e in t1213\nTests: files → 41/41\nAffected: none, a\nTime: 3\nNeeds: none\n";
        assert_eq!(
            Said::of(all),
            said(
                Some("review"),
                &[
                    "Commits: 1a2b3c4d5e in t1213",
                    "Tests: files → 41/41",
                    "Affected: none, a",
                    "Needs: none"
                ]
            )
        );
        // A list below the word, and the signs of Markdown.
        let list = "**T1213** blocked (a page)\n\n**Commits**:\n- a1 one\n- b2 two\nTests: x\n\n## Needs: the user";
        assert_eq!(
            Said::of(list),
            said(
                Some("blocked (a page)"),
                &["Commits: a1 one; b2 two", "Tests: x", "Needs: the user"]
            )
        );
        for (first, state) in [
            ("T0007-3 review", Some("review")),
            ("T0007: done", Some("done")),
            ("Threads review", None),
        ] {
            assert_eq!(Said::of(first).state.as_deref(), state, "{first}");
        }
        let long = format!("Tests: {}", "表".repeat(5000));
        assert_eq!(
            Said::of(&long),
            said(None, &[&format!("Tests: {}…", "表".repeat(193))])
        );
        assert_eq!(
            Said::of("It is done.\nAll of it."),
            said(None, &["It is done. All of it."])
        );
        assert_eq!(
            Said::of(&"a".repeat(301)),
            said(None, &[&format!("{}…", "a".repeat(300))])
        );
    }

    #[test]
    fn parts_of_a_text() {
        let part = |lines: &str| lines_of(b"a\nb\nc", lines).map(|b| String::from_utf8(b).unwrap());
        for (lines, wanted) in [
            ("1-1", "a\n"),
            ("2-9", "b\nc"),
            ("-2", "b\nc"),
            ("-9", "a\nb\nc"),
            ("7-9", ""),
        ] {
            assert_eq!(part(lines).unwrap(), wanted, "{lines}");
        }
        for wrong in ["0-1", "3-2", "a", "1", "", "-", "1-x"] {
            assert!(part(wrong).is_err(), "{wrong}");
        }
    }
}

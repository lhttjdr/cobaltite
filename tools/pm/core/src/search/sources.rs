//! Where each text is read (DESIGN.md, 15.5). Each has one place, so it is found once.

use super::names;
use super::texts::{Division, Text};
use crate::files::Contents;
use crate::rows::{Fields, query};
use crate::{Hidden, Places, Result, bad, internal, programs};
use rusqlite::Connection;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, UNIX_EPOCH};

pub const LEDGER: &str = ".claude/ledger/";
const CASES: &str = ".claude/skills/task-work/cases.md";
/// What git has, as it is committed on `main`.
const OF_GIT: [&str; 8] = [
    "README.md",
    "README.zh.md",
    "docs",
    "design",
    ".claude/rules",
    ".claude/skills",
    ".claude/ledger/README.md",
    ".claude/ledger/priority.md",
];

/// What the path of a text says of it.
#[derive(Debug, PartialEq)]
pub struct About {
    pub kind: &'static str,
    pub space: &'static str,
    pub lang: Option<&'static str>,
    /// The path of the English doc.
    pub together: String,
}

pub fn about(path: &str) -> About {
    let (kind, space) = match path {
        CASES => ("cases", "project"),
        _ if path.starts_with(".claude/ledger/studies/") => ("study", "research"),
        _ if path.starts_with(".claude/ledger/it/") => ("integration", "project"),
        ".claude/ledger/found.md" => ("finding", "project"),
        ".claude/ledger/estimates.md" => ("estimates", "project"),
        _ if is_record(path) => ("record", "project"),
        _ if path.starts_with("design/") => ("design", "design"),
        _ if path.starts_with("docs/") => {
            let evidence = path.split('/').skip(1).take(2).any(|p| p == "evidence");
            if evidence {
                ("evidence", "research")
            } else {
                ("doc", "manual")
            }
        }
        _ => ("rule", "project"),
    };
    let (mut lang, mut together) = (None, path.to_owned());
    if names::is_readme(path) {
        lang = Some(if path == "README.md" { "en" } else { "zh" });
        together = "README.md".to_owned();
        return About {
            kind: "doc",
            space: "manual",
            lang,
            together,
        };
    }
    if let Some(below) = path.strip_prefix("docs/") {
        lang = Some("en");
        for other in ["zh", "ja"] {
            if let Some(rest) = below.strip_prefix(other).and_then(|r| r.strip_prefix('/')) {
                (lang, together) = (Some(other), format!("docs/{rest}"));
            }
        }
    }
    About {
        kind,
        space,
        lang,
        together,
    }
}

/// Records which nobody writes any more: `ec2.md`, `pool-2026-12-31.md`, `resume-2026-12-30.md`.
pub fn is_record(path: &str) -> bool {
    path.strip_prefix(LEDGER).is_some_and(|name| {
        !name.contains('/')
            && name.ends_with(".md")
            && (name == "ec2.md" || ["pool-", "resume-"].iter().any(|s| name.starts_with(s)))
    })
}

pub fn division(path: &str) -> Division {
    match path {
        CASES | ".claude/ledger/found.md" => Division::Lines,
        _ if path.ends_with(".tsv") => Division::Rows,
        _ => Division::Headings,
    }
}

fn is_searched(path: &str) -> bool {
    path.ends_with(".md") || path.ends_with(".tsv")
}

/// Texts are read as they are but for what is hidden; a broken byte is no reason to lose one.
fn words(bytes: &[u8], hidden: &Hidden) -> String {
    let text = String::from_utf8_lossy(bytes);
    hidden.mask(
        text.strip_prefix('\u{FEFF}')
            .unwrap_or(&text)
            .replace("\r\n", "\n"),
    )
}

/// The disk of the main checkout: it is ahead of `main` for hours.
pub struct Disk<'p>(pub &'p Places);

impl Disk<'_> {
    /// The file behind a path, when it is one of those which are read here.
    fn file(&self, path: &str) -> Option<PathBuf> {
        if path == CASES {
            return Some(self.0.repository.join(path));
        }
        let below = path.strip_prefix(LEDGER)?;
        let name = below
            .strip_prefix("studies/")
            .or_else(|| below.strip_prefix("it/"))
            .filter(|n| n.ends_with(".md") && !n.starts_with('.') && !n.contains('/'));
        (name.is_some() || matches!(below, "found.md" | "estimates.md") || is_record(path))
            .then(|| self.0.ledger.join(below))
    }

    /// Path -> size and time of each file. A link is none: it can lead anywhere.
    pub fn stamps(&self) -> HashMap<String, String> {
        let mut paths = vec![CASES.to_owned()];
        for folder in ["studies/", "it/", ""] {
            let entries = std::fs::read_dir(self.0.ledger.join(folder));
            paths.extend(
                entries
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| format!("{LEDGER}{folder}{}", e.file_name().to_string_lossy())),
            );
        }
        paths.sort();
        paths.dedup();
        paths
            .into_iter()
            .filter_map(|path| {
                let meta = self.file(&path)?.symlink_metadata().ok()?;
                let at = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
                meta.is_file()
                    .then(|| (path, format!("{}:{}", meta.len(), at.as_nanos())))
            })
            .collect()
    }

    /// None: it is not there, or not read here.
    pub fn text(&self, path: &str, hidden: &Hidden) -> Option<Text> {
        let file = self.file(path)?;
        let meta = file.symlink_metadata().ok().filter(|m| m.is_file())?;
        let mut text = Text::of_file(
            path,
            words(&std::fs::read(&file).ok()?, hidden),
            division(path),
        );
        let at = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        text.at = Some(at.as_secs() as i64);
        Some(text)
    }

    pub fn has(&self, path: &str) -> bool {
        self.file(path).is_some()
    }

    /// The name which git gives the content of a file.
    pub fn blob(&self, path: &str, git: &Git<'_>) -> Option<String> {
        let file = self.file(path)?;
        let out = git
            .run(&["hash-object", "--no-filters", "--", file.to_str()?], b"")
            .ok()?;
        Some(String::from_utf8_lossy(&out).trim().to_owned())
    }
}

pub struct Git<'p> {
    pub repository: &'p Path,
    pub revision: &'p str,
}

impl Git<'_> {
    fn run(&self, words: &[&str], input: &[u8]) -> Result<Vec<u8>> {
        let out = programs::output(
            Command::new("git")
                .arg("--no-optional-locks")
                .arg("-C")
                .arg(self.repository)
                .args(words),
            input,
            Duration::from_secs(120),
        )
        .map_err(internal)?;
        if out.status.success() {
            return Ok(out.stdout);
        }
        Err(bad(format!(
            "git {}: {}",
            words.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }

    pub fn commit(&self) -> Result<String> {
        let name = format!("{}^{{commit}}", self.revision);
        let out = self.run(&["rev-parse", "--verify", "-q", &name], b"")?;
        Ok(String::from_utf8_lossy(&out).trim().to_owned())
    }

    /// Path -> blob of each file below these paths; links and other repositories are left out.
    fn tree(&self, commit: &str, paths: &[&str]) -> Result<HashMap<String, String>> {
        let mut words = vec![
            "--literal-pathspecs",
            "ls-tree",
            "-r",
            "-z",
            "--full-tree",
            commit,
            "--",
        ];
        words.extend(paths);
        let out = self.run(&words, b"")?;
        Ok(String::from_utf8_lossy(&out)
            .split('\0')
            .filter(|l| l.starts_with("100"))
            .filter_map(|l| {
                let (head, path) = l.split_once('\t')?;
                Some((path.to_owned(), head.rsplit(' ').next()?.to_owned()))
            })
            .collect())
    }

    /// The files which are searched. Those which are read from the disk are none of them.
    pub fn searched(&self, commit: &str, disk: &Disk<'_>) -> Result<HashMap<String, String>> {
        let mut found = self.tree(commit, &OF_GIT)?;
        found.retain(|path, _| is_searched(path) && !disk.has(path));
        Ok(found)
    }

    /// One file below the paths which are shown; its blob.
    pub fn file(&self, commit: &str, path: &str) -> Result<Option<String>> {
        let shown = OF_GIT
            .iter()
            .any(|p| path == *p || path.strip_prefix(p).is_some_and(|r| r.starts_with('/')));
        if !shown || path.split('/').any(|p| matches!(p, "" | "." | "..")) {
            return Ok(None);
        }
        Ok(self.tree(commit, &[path])?.remove(path))
    }

    /// The blob of a path wherever it lies: for a text which is read from the disk.
    pub fn file_anywhere(&self, commit: &str, path: &str) -> Result<Option<String>> {
        Ok(self.tree(commit, &[path])?.remove(path))
    }

    /// The contents of blobs, in their order.
    pub fn contents(&self, blobs: &[&str], hidden: &Hidden) -> Result<Vec<String>> {
        if blobs.is_empty() {
            return Ok(Vec::new());
        }
        let out = self.run(
            &["cat-file", "--batch"],
            (blobs.join("\n") + "\n").as_bytes(),
        )?;
        let mut rest = &out[..];
        let mut one = || {
            let end = rest.iter().position(|b| *b == b'\n')?;
            let length: usize = std::str::from_utf8(&rest[..end])
                .ok()?
                .rsplit(' ')
                .next()?
                .parse()
                .ok()?;
            let content = words(rest.get(end + 1..end + 1 + length)?, hidden);
            rest = &rest[end + 2 + length..];
            Some(content)
        };
        blobs
            .iter()
            .map(|b| one().ok_or_else(|| internal(format!("git does not give the blob {b}"))))
            .collect()
    }

    /// The last commit which changed a file: its short name, time and first line.
    pub fn last_change(&self, commit: &str, path: &str) -> Result<Option<(String, i64, String)>> {
        let words = [
            "--literal-pathspecs",
            "log",
            "-1",
            "--format=%h%x1f%ct%x1f%s",
            commit,
            "--",
            path,
        ];
        let out = String::from_utf8_lossy(&self.run(&words, b"")?)
            .trim()
            .to_owned();
        let mut parts = out.splitn(3, '\u{1f}');
        Ok(parts
            .next()
            .zip(parts.next())
            .zip(parts.next())
            .and_then(|((name, at), what)| {
                Some((name.to_owned(), at.parse().ok()?, what.to_owned()))
            }))
    }

    /// A file of the tools as it is on `main`; None when it is not there.
    pub fn tool(&self, commit: &str, name: &str) -> Option<String> {
        let out = self
            .run(&["show", &format!("{commit}:tools/pm/{name}")], b"")
            .ok()?;
        String::from_utf8(out).ok()
    }

    /// When each file was changed last. `since`: only what came after that commit.
    pub fn times(&self, since: Option<&str>, commit: &str) -> Result<HashMap<String, i64>> {
        let range = since.map_or(commit.to_owned(), |s| format!("{s}..{commit}"));
        let mut words = vec![
            "-c",
            "core.quotePath=false",
            "log",
            "--format=C %ct",
            "--name-only",
            "--no-renames",
            &range,
            "--",
        ];
        words.extend(OF_GIT);
        let out = self.run(&words, b"")?;
        let (mut at, mut found) = (0, HashMap::new());
        for line in String::from_utf8_lossy(&out).lines() {
            if let Some(time) = line.strip_prefix("C ").and_then(|t| t.parse().ok()) {
                at = time;
            } else if !line.is_empty() {
                found.entry(line.to_owned()).or_insert(at); // the newest comes first
            }
        }
        Ok(found)
    }
}

fn text<'f>(row: &'f Fields, name: &str) -> &'f str {
    row[name].as_str().unwrap_or_default()
}

/// An issue as the lists name it.
#[derive(Clone, Debug)]
pub struct Issue {
    pub title: String,
    /// State and category of the screens (`workflow.toml`).
    pub state: &'static str,
    pub category: &'static str,
}

/// The words of the screens for the states which the tables have. While an issue is open its tasks say how far it is: done,
/// also before the push, when all of them are.
fn state_of_issue(state: &str, tasks: &[&str]) -> (&'static str, &'static str) {
    let left_out = |s: &&&str| **s != "skipped";
    let over = |s: &&str| matches!(*s, "done" | "unrecorded");
    match state {
        "done" | "pushed" | "closed" => ("done", "done"),
        "dropped" | "given_up" | "cancelled" => ("dropped", "out"),
        "merge-queue" if tasks.is_empty() => ("done", "done"),
        _ if tasks.iter().filter(left_out).count() > 0
            && tasks.iter().filter(left_out).all(over) =>
        {
            ("done", "done")
        }
        _ if state == "active" || tasks.iter().filter(left_out).any(|s| *s != "todo") => {
            ("doing", "doing")
        }
        _ => ("todo", "todo"),
    }
}

/// In Chinese where it has such a title; a delivery always.
pub fn title_of_issue(id: &str, title: &str, short: &str) -> String {
    match id.strip_prefix('B') {
        Some(number) if short.is_empty() => format!("交付 {number}"),
        _ if short.is_empty() => title.to_owned(),
        _ => short.to_owned(),
    }
}

fn state_of_task(state: &str) -> (&'static str, &'static str) {
    match state {
        "doing" | "returned" => ("doing", "doing"),
        "review" => ("review", "review"),
        "done" | "unrecorded" => ("done", "done"),
        "skipped" => ("out", "out"),
        _ => ("todo", "todo"),
    }
}

/// All issues: id -> what is said of it.
pub fn issues(database: &Connection, hidden: &Hidden) -> Result<HashMap<String, Issue>> {
    let sql = "SELECT parent, state FROM item WHERE kind = 'task'";
    let steps = query(database, sql, &[])?;
    let mut tasks = HashMap::<&str, Vec<&str>>::new();
    for step in &steps {
        tasks
            .entry(text(step, "parent"))
            .or_default()
            .push(text(step, "state"));
    }
    let sql = "SELECT id, title, short, state FROM item WHERE kind IN ('issue', 'delivery')";
    let rows = query(database, sql, &[])?;
    Ok(rows
        .iter()
        .map(|r| {
            let id = text(r, "id");
            let tasks = tasks.get(id).map(Vec::as_slice).unwrap_or_default();
            let (state, category) = state_of_issue(text(r, "state"), tasks);
            let title = hidden.mask(title_of_issue(id, text(r, "title"), text(r, "short")));
            (
                id.to_owned(),
                Issue {
                    title,
                    state,
                    category,
                },
            )
        })
        .collect())
}

/// `T1213.2` is the older way to write `T1213-2`.
pub fn id_of_today(id: &str) -> String {
    match id.split_once('.') {
        Some((issue, number)) if is_issue(issue) => format!("{issue}-{number}"),
        _ => id.to_owned(),
    }
}

pub fn is_issue(id: &str) -> bool {
    let digits = id.strip_prefix(['T', 'B']).unwrap_or_default();
    digits.len() >= 3 && digits.bytes().all(|b| b.is_ascii_digit())
}

/// An issue with its texts, and each of its tasks with what was handed over and said of it. Or a sprint. Nothing: it is not there.
pub fn item(
    database: &Connection,
    id: &str,
    hidden: &Hidden,
    files: &Contents,
) -> Result<Vec<Text>> {
    let sql = "SELECT * FROM item WHERE id = ?1 AND kind <> 'task'";
    let Some(row) = query(database, sql, &[&id])?.pop() else {
        return Ok(Vec::new());
    };
    let clean = |s: &str| hidden.mask(s.to_owned());
    let sql = "SELECT i.id, i.title, i.state FROM item i WHERE i.parent = ?1 AND i.kind = 'task' ORDER BY i.position";
    let steps = query(database, sql, &[&id])?;
    let tasks: Vec<_> = steps.iter().map(|s| text(s, "state")).collect();
    let (state, category) = state_of_issue(text(&row, "state"), &tasks);
    let (long, short) = (clean(text(&row, "title")), clean(text(&row, "short")));
    let name = clean(&title_of_issue(id, &long, &short));
    let mut whole = Text {
        key: id.to_owned(),
        title: name.clone(),
        other_title: long.clone(),
        state: Some((state, category)),
        ..Text::default()
    };
    whole.add_text(&format!("# {id} {long}\n{short}"));
    if let Some(sprint) = query(database, "SELECT goal FROM sprint WHERE item = ?1", &[&id])?.pop()
        && !text(&sprint, "goal").is_empty()
    {
        whole.add_text(&format!("## Goal\n{}", clean(text(&sprint, "goal"))));
    }
    texts_of(database, id, &mut whole, &clean, files)?;
    let mut found = vec![whole];
    for step in &steps {
        let of = text(step, "id");
        let (state, category) = state_of_task(text(step, "state"));
        let mut task = Text {
            key: of.to_owned(),
            title: format!("{}：{name}", clean(text(step, "title"))),
            state: Some((state, category)),
            ..Text::default()
        };
        task.add_text(&format!("# {} {}", task.key, task.title));
        task.names.clear(); // what the title names, its issue names
        texts_of(database, of, &mut task, &clean, files)?;
        found.push(task);
    }
    Ok(found)
}

/// Sections, points of the reviews, comments and log of one item.
fn texts_of(
    database: &Connection,
    id: &str,
    to: &mut Text,
    clean: &impl Fn(&str) -> String,
    files: &Contents,
) -> Result<()> {
    let time = "strftime('%Y-%m-%d %H:%M', at, 'unixepoch', 'localtime') AS time";
    let sql = "SELECT name, text FROM section WHERE item = ?1 ORDER BY position";
    for section in query(database, sql, &[&id])? {
        to.add_text(&clean(&format!(
            "## {}\n{}",
            text(&section, "name"),
            text(&section, "text")
        )));
    }
    let sql = format!("SELECT *, {time} FROM review WHERE item = ?1 ORDER BY number");
    let reviews = query(database, &sql, &[&id])?;
    if !reviews.is_empty() {
        to.add("## Points of the reviews");
    }
    for review in &reviews {
        let round = review["round"]
            .as_i64()
            .map_or("first".into(), |r| format!("round {r}"));
        let heading = format!("Review, {round}: {}", text(review, "verdict"));
        let words = [text(review, "text"), text(review, "cause")].join("\n");
        let piece = clean(&format!("- {heading}, {}: {words}", text(review, "time")));
        to.add_part("review", &heading, review["at"].as_i64(), &piece);
    }
    let sql = format!(
        "SELECT number, at, sha256, agent_type, {time} FROM file WHERE item = ?1 AND kind = 'report' AND withdrawn IS NULL ORDER BY number"
    );
    for report in query(database, &sql, &[&id])? {
        // After a restore a content can be missing: its row and its comment are there.
        let Ok(content) = files.read(text(&report, "sha256")) else {
            continue;
        };
        let heading = format!("Report D{:04}", report["number"].as_i64().unwrap_or(0));
        let head = format!(
            "## {heading}, {} {}",
            text(&report, "agent_type"),
            text(&report, "time")
        );
        to.add(&head);
        to.add_part(
            "report",
            &heading,
            report["at"].as_i64(),
            &clean(&String::from_utf8_lossy(&content)),
        );
    }
    for (kind, heading) in [("comment", "Comments"), ("log", "Log")] {
        let sql = format!(
            "SELECT at, user, text, {time} FROM entry WHERE item = ?1 AND kind = ?2 AND withdrawn IS NULL AND file IS NULL ORDER BY number"
        );
        let entries = query(database, &sql, &[&id, &kind])?;
        if !entries.is_empty() {
            to.add(&format!("## {heading}"));
        }
        for entry in &entries {
            let words: Vec<_> = ["time", "user", "text"]
                .into_iter()
                .map(|w| text(entry, w))
                .filter(|w| !w.is_empty())
                .collect();
            to.add_part(
                kind,
                heading,
                entry["at"].as_i64(),
                &clean(&format!("- {}", words.join(" "))),
            );
        }
    }
    Ok(())
}

/// The kind of what the tables have: `T1213`, `T1213-2`, `B308`, `2027-01-01`.
pub fn kind_of_item(id: &str) -> &'static str {
    match id.split_once('-') {
        None => "issue",
        Some((issue, _)) if is_issue(issue) => "task",
        Some(_) => "sprint",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_of_an_issue_is_that_of_its_tasks() {
        for (state, tasks, shown) in [
            ("todo", &["todo", "todo"][..], "todo"),
            ("todo", &["skipped", "todo"], "todo"),
            ("blocked", &["done", "todo"], "doing"),
            ("doing", &["skipped", "done", "unrecorded"], "done"),
            ("merge-queue", &["done", "todo"], "doing"),
            ("merge-queue", &[], "done"),
            ("done", &["todo"], "done"),
            ("dropped", &["done"], "dropped"),
            ("open", &["todo"], "todo"),
            ("pushed", &[], "done"),
        ] {
            assert_eq!(state_of_issue(state, tasks).0, shown, "{state} {tasks:?}");
        }
        assert_eq!(title_of_issue("B308", "Delivery 308", ""), "交付 308");
        assert_eq!(title_of_issue("T0001", "Files", ""), "Files");
    }

    #[test]
    fn what_a_path_says() {
        for (path, kind, space, lang, together) in [
            (
                "docs/using/a.md",
                "doc",
                "manual",
                Some("en"),
                "docs/using/a.md",
            ),
            (
                "docs/zh/using/a.md",
                "doc",
                "manual",
                Some("zh"),
                "docs/using/a.md",
            ),
            (
                "docs/ja/evidence/a.md",
                "evidence",
                "research",
                Some("ja"),
                "docs/evidence/a.md",
            ),
            (
                "design/cases/a.tsv",
                "design",
                "design",
                None,
                "design/cases/a.tsv",
            ),
            (
                ".claude/ledger/studies/T0001.md",
                "study",
                "research",
                None,
                ".claude/ledger/studies/T0001.md",
            ),
            ("README.zh.md", "doc", "manual", Some("zh"), "README.md"),
            (
                ".claude/ledger/pool-queue.md",
                "record",
                "project",
                None,
                ".claude/ledger/pool-queue.md",
            ),
            (
                ".claude/skills/ec2/SKILL.md",
                "rule",
                "project",
                None,
                ".claude/skills/ec2/SKILL.md",
            ),
        ] {
            let expected = About {
                kind,
                space,
                lang,
                together: together.into(),
            };
            assert_eq!(about(path), expected, "{path}");
        }
        assert_eq!(
            ["T1213", "T1213-2", "B308", "B308-1", "2027-01-01"].map(kind_of_item),
            ["issue", "task", "issue", "task", "sprint"]
        );
        assert_eq!(
            ["T1213.2", "2027-01-01.1", "T1213"].map(id_of_today),
            ["T1213-2", "2027-01-01.1", "T1213"]
        );
    }
}

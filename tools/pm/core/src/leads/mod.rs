//! What a word in a text of ours leads to: an issue, a task, a page, a row, a commit, a file; and the files and commits
//! themselves (DESIGN.md, 7.8).
//!
//! A path is never opened as it was asked for. It is looked up in lists: what git tracks on `main` or in the branch of an issue,
//! what lies in the ledger or in a worktree and is not ignored, and those logs of the pool which one of our texts names.

mod code;
mod graph;
mod show;
mod tree;

pub use code::{PlaceKind, PlaceRoot};
pub use graph::{GraphAsked, GraphTool};

use crate::names::{owner_of, parts_of};
use crate::rows::query;
use crate::search::{Page, Search};
use crate::work::text;
use crate::{Hidden, Places, Reader, Result, bad, programs};
use pm_api::{Code, Refusal};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tree::{Tree, is_secret};

const LEDGER: &str = ".claude/ledger/";
/// Words in one question, and files which one of them is given.
const WORDS: usize = 200;
const FITS: usize = 100;
/// What lies on the disk is looked at again after so long.
const FRESH: Duration = Duration::from_secs(5);
/// Trees of so many commits are kept.
const TREES: usize = 12;

pub struct Leads {
    repository: PathBuf,
    revision: String,
    /// `~/.cobaltite/logs`
    logs: PathBuf,
    search: Arc<Search>,
    trees: Mutex<Vec<(String, Arc<Tree>)>>,
    /// Folder, and whether of the ledger -> when it was looked at, and what was there.
    disks: Mutex<HashMap<(PathBuf, bool), Looked>>,
}

type Looked = (Instant, Arc<Tree>);

/// Which file is asked for.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub path: String,
    /// A commit.
    pub rev: Option<String>,
    /// The issue or task in whose text it was named.
    pub of: Option<String>,
    /// The folder of a worktree beside the main checkout.
    pub tree: Option<String>,
    pub from: usize,
}

/// Where a file is.
#[derive(Clone, Debug)]
struct Place {
    path: String,
    at: &'static str,
    commit: Option<String>,
    tree: Option<String>,
}

/// An issue as its row has it.
#[derive(Default)]
struct Own {
    /// The commit of its branch.
    commit: Option<String>,
    worktree: Option<PathBuf>,
}

fn none(words: impl Into<String>) -> Refusal {
    Refusal::new(Code::NotFound, words)
}

fn is_hex(word: &str, least: usize) -> bool {
    (least..=40).contains(&word.len())
        && word
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `emit.rs:120-135`: the path, the line and the last one. Of `uses.rs:2419,2450` the first.
fn lines_of(word: &str) -> (&str, Option<usize>, Option<usize>) {
    let is_rest = |rest: &str| {
        rest.starts_with(|c: char| c.is_ascii_digit())
            && rest
                .chars()
                .all(|c| c.is_ascii_digit() || ",–-: ".contains(c))
    };
    let Some((path, rest)) = word
        .match_indices(':')
        .map(|(at, _)| (&word[..at], &word[at + 1..]))
        .find(|(_, rest)| is_rest(rest))
    else {
        return (word, None, None);
    };
    let mut numbers = rest
        .split(|c: char| !c.is_ascii_digit())
        .filter(|n| !n.is_empty())
        .map(|n| n.parse::<usize>().ok());
    let first = numbers.next().flatten().filter(|n| *n > 0);
    let last = numbers.next().flatten().filter(|l| Some(*l) > first);
    (path, first, last)
}

/// `CHK-143a`
fn is_row(word: &str) -> bool {
    let Some((letters, rest)) = word.split_once('-') else {
        return false;
    };
    let digits = rest
        .strip_suffix(|c: char| c.is_ascii_lowercase())
        .unwrap_or(rest);
    (2..=12).contains(&letters.len())
        && letters.bytes().all(|b| b.is_ascii_uppercase())
        && (2..=5).contains(&digits.len())
        && digits.bytes().all(|b| b.is_ascii_digit())
}

/// Does it look like the name of a file at all?
fn is_path(word: &str) -> bool {
    let name = word.rsplit('/').next().unwrap_or(word);
    let ending = name.rsplit_once('.').is_some_and(|(before, end)| {
        !before.is_empty() && (1..=8).contains(&end.len()) && end.chars().all(char::is_alphanumeric)
    });
    let whole = matches!(name, "Makefile" | "Dockerfile" | "LICENSE" | "pm");
    (ending || whole || word.contains('…'))
        && !word.contains("://")
        && !word.starts_with("//")
        && !word.contains(char::is_whitespace)
}

/// A part of an address.
fn quoted(words: &str) -> String {
    let one = |b: u8| {
        if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) {
            char::from(b).to_string()
        } else {
            format!("%{b:02X}")
        }
    };
    words.bytes().map(one).collect()
}

/// Without what stands around a word in a sentence.
fn plain(word: &str) -> &str {
    word.trim()
        .trim_start_matches(['(', '（', '[', '{', '<', '\'', '"', '`', '*'])
        .trim_end_matches([
            '.', ',', ';', ':', '。', '，', '；', '：', '、', ')', '）', ']', '}', '>', '\'', '"',
            '`', '*',
        ])
}

impl Leads {
    pub fn new(places: &Places, revision: &str, logs: PathBuf, search: Arc<Search>) -> Leads {
        Leads {
            repository: places.repository.clone(),
            revision: revision.to_owned(),
            logs,
            search,
            trees: Mutex::default(),
            disks: Mutex::default(),
        }
    }

    /// Nothing that somebody gave is an option here: each comes behind `--` or was looked at.
    fn git(&self, at: Option<&Path>, words: &[&str], input: &[u8]) -> Result<String> {
        let out = programs::output(
            Command::new("git")
                .arg("--no-optional-locks")
                .arg("-C")
                .arg(at.unwrap_or(&self.repository))
                .args(words),
            input,
            Duration::from_secs(60),
        )
        .map_err(crate::internal)?;
        if !out.status.success() {
            return Err(none("There is no such commit or file."));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn commit_of(&self, name: &str) -> Result<String> {
        let name = format!("{name}^{{commit}}");
        let words = ["rev-parse", "--verify", "-q", "--end-of-options", &name];
        Ok(self.git(None, &words, b"")?.trim().to_owned())
    }

    /// The files of a commit; no links, which can lead anywhere.
    fn tree(&self, commit: &str) -> Result<Arc<Tree>> {
        let find = |all: &[(String, Arc<Tree>)]| {
            all.iter()
                .find(|(c, _)| c == commit)
                .map(|(_, t)| t.clone())
        };
        if let Some(tree) = find(&self.trees.lock().unwrap_or_else(PoisonError::into_inner)) {
            return Ok(tree);
        }
        let out = self.git(None, &["ls-tree", "-r", "-z", "--full-tree", commit], b"")?;
        let files = out.split('\0').filter(|l| l.starts_with("100"));
        // `100644 blob <id>` and the path.
        let tree = Arc::new(Tree::of_commit(files.filter_map(|l| {
            let (head, path) = l.split_once('\t')?;
            Some((path.to_owned(), head.rsplit(' ').next()?.to_owned()))
        })));
        let mut all = self.trees.lock().unwrap_or_else(PoisonError::into_inner);
        if all.len() >= TREES {
            all.remove(0);
        }
        all.push((commit.to_owned(), tree.clone()));
        Ok(tree)
    }

    /// What is there and not ignored: of the ledger everything, of a worktree only what is not committed.
    fn disk(&self, root: &Path, of_ledger: bool) -> Result<Arc<Tree>> {
        let key = (root.to_owned(), of_ledger);
        let all = || self.disks.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, tree)) = all().get(&key)
            && at.elapsed() < FRESH
        {
            return Ok(tree.clone());
        }
        let mut words = vec!["ls-files", "-z", "-o", if of_ledger { "-c" } else { "-m" }];
        words.extend([
            "--exclude-standard",
            "--full-name",
            "--",
            if of_ledger { LEDGER } else { "." },
        ]);
        let out = self.git(Some(root), &words, b"")?;
        let there = |path: &&str| {
            let file = root.join(path);
            // Nor one behind a link.
            !path.is_empty() && file.is_file() && file.canonicalize().is_ok_and(|real| real == file)
        };
        let tree = Arc::new(Tree::of(out.split('\0').filter(there).map(str::to_owned)));
        all().insert(key, (Instant::now(), tree.clone()));
        Ok(tree)
    }

    fn ledger(&self) -> Result<Arc<Tree>> {
        self.disk(&self.repository, true)
    }

    /// Name of the folder -> the folder.
    fn worktrees(&self) -> Result<BTreeMap<String, PathBuf>> {
        let out = self.git(None, &["worktree", "list", "--porcelain"], b"")?;
        let folders = out.lines().filter_map(|l| l.strip_prefix("worktree "));
        Ok(folders
            .filter_map(|f| Path::new(f).canonicalize().ok())
            .filter_map(|f| Some((f.file_name()?.to_str()?.to_owned(), f)))
            .collect())
    }

    fn own(&self, reader: &Reader, of: Option<&str>) -> Result<Own> {
        let Some(issue) = of.map(owner_of) else {
            return Ok(Own::default());
        };
        let (branch, worktree) = match issue.strip_prefix('B') {
            Some(number) => (format!("batch{number}"), format!("koopa-rs-b{number}")),
            None => {
                let sql = "SELECT branch, worktree FROM issue WHERE item = ?1";
                let Some(row) = query(reader.connection(), sql, &[&issue])?.pop() else {
                    return Ok(Own::default());
                };
                (
                    text(&row, "branch").to_owned(),
                    text(&row, "worktree").to_owned(),
                )
            }
        };
        let name = worktree
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default();
        let worktree = self
            .worktrees()?
            .remove(name)
            .filter(|w| *w != self.repository);
        let mut commit = None;
        if !branch.is_empty() {
            commit = self.commit_of(&format!("refs/heads/{branch}")).ok();
        }
        if commit.is_none()
            && let Some(root) = &worktree
        {
            commit = self.head_of(root);
        }
        Ok(Own { commit, worktree })
    }

    fn head_of(&self, root: &Path) -> Option<String> {
        let head = self.git(Some(root), &["rev-parse", "HEAD"], b"").ok()?;
        Some(head.trim().to_owned())
    }

    /// In the branch, else among what is not committed.
    fn in_branch(&self, own: &Own, word: &str) -> Result<Vec<Place>> {
        if let Some(commit) = &own.commit {
            let tree = self.tree(commit)?;
            let found = tree.fit(word);
            if !found.is_empty() {
                let place = |p: &&str| Place {
                    path: (*p).to_owned(),
                    at: "branch",
                    commit: Some(commit.clone()),
                    tree: None,
                };
                return Ok(found.iter().map(place).collect());
            }
        }
        let Some(root) = &own.worktree else {
            return Ok(Vec::new());
        };
        let name = root.file_name().map(|n| n.to_string_lossy().into_owned());
        let place = |p: &str| Place {
            path: p.to_owned(),
            at: "worktree",
            commit: None,
            tree: name.clone(),
        };
        Ok(self
            .disk(root, false)?
            .fit(word)
            .into_iter()
            .map(place)
            .collect())
    }

    /// The files which a path means, in the first of the places which has any; and before those of `main` what the branch of the issue
    /// has instead: which of the two is meant, nobody knows. `with_line`: a line of a changed file is another one there.
    fn places(
        &self,
        reader: &Reader,
        (word, with_line): (&str, bool),
        own: &mut Option<Own>,
        of: Option<&str>,
    ) -> Result<Vec<Place>> {
        let main = self
            .repository
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        let beside = self
            .repository
            .parent()
            .unwrap_or(&self.repository)
            .display()
            .to_string();
        let (mut word, mut other) = (word.trim_start_matches("./"), None);
        let from_beside = word.strip_prefix(&format!("{beside}/")).or_else(|| {
            word.starts_with("../")
                .then(|| word.trim_start_matches("../"))
        });
        if let Some((folder, rest)) = from_beside.and_then(|r| r.split_once('/')) {
            if folder == main {
                word = rest;
            } else if folder.starts_with(&format!("{main}-")) {
                (word, other) = (rest, Some(folder));
            }
        }
        let of_logs = self.name_of_log(word);
        if of_logs.is_none() && word.starts_with(['/', '~']) || word.starts_with("../") {
            return Ok(Vec::new());
        }
        if let Some(root) = other.and_then(|o| self.worktrees().ok()?.remove(o)) {
            let there = Own {
                commit: self.head_of(&root),
                worktree: Some(root),
            };
            let found = self.in_branch(&there, word)?;
            if !found.is_empty() {
                return Ok(found);
            }
        }
        let place = |at: &'static str| {
            move |p: &&str| Place {
                path: (*p).to_owned(),
                at,
                commit: None,
                tree: None,
            }
        };
        let (ledger, main) = (self.ledger()?, self.tree(&self.commit_of(&self.revision)?)?);
        let (of_ledger, others): (Vec<&str>, Vec<&str>) = main
            .fit(word)
            .into_iter()
            .partition(|p| p.starts_with(LEDGER));
        // The ledger on the disk is ahead of `main`.
        let mut found: Vec<Place> = ledger.fit(word).iter().map(place("disk")).collect();
        found.extend(others.iter().map(place("main")));
        if found.iter().any(|f| f.path == word) {
            found.retain(|f| f.path == word);
        }
        if own.is_none() {
            *own = Some(self.own(reader, of)?);
        }
        if !found.is_empty() {
            let mut first = match own {
                Some(own) => self.in_branch(own, word)?,
                None => Vec::new(),
            };
            let trees = own
                .iter()
                .filter_map(|o| self.tree(o.commit.as_ref()?).ok());
            let branch = trees.last();
            first.retain(|place| {
                let same = found.iter().any(|f| f.path == place.path);
                let changed = || {
                    // One of the worktree is not committed, so it is another.
                    place.at == "worktree"
                        || branch
                            .as_ref()
                            .is_some_and(|b| b.differs(&main, &place.path))
                };
                // A branch has the ledger as it was when it was begun.
                !place.path.starts_with(LEDGER) && (!same || with_line && changed())
            });
            first.extend(found);
            return Ok(first);
        }
        if let Some(own) = own {
            found = self.in_branch(own, word)?;
        }
        if found.is_empty() {
            // One which is not on the disk any more.
            found = of_ledger.iter().map(place("main")).collect();
        }
        if found.is_empty() && self.is_manual(word) {
            found.push(place("reference")(&word));
        }
        if found.is_empty()
            && let Some(name) = of_logs.or_else(|| word.ends_with(".log").then_some(word))
            && self.is_shown_log(reader, name)?
        {
            found.push(place("log")(&name));
        }
        Ok(found)
    }

    /// Below `~/.cobaltite/logs`, as it is written with the whole path.
    fn name_of_log<'w>(&self, word: &'w str) -> Option<&'w str> {
        word.strip_prefix("~/.cobaltite/logs/")
            .or_else(|| word.strip_prefix(&format!("{}/", self.logs.display())))
    }

    /// A manual of a vendor: it is not in the public repository, and only its name is told.
    fn is_manual(&self, path: &str) -> bool {
        path.starts_with("reference/") && is_clean(path) && self.repository.join(path).is_file()
    }

    /// A log of the pool which one of our texts names, by its name or its path.
    fn is_shown_log(&self, reader: &Reader, name: &str) -> Result<bool> {
        let file = self.logs.join(name);
        let real = self.logs.canonicalize().map(|l| l.join(name));
        if !name.ends_with(".log")
            || !is_clean(name)
            || is_secret(name)
            || !file.is_file()
            || file.canonicalize().ok() != real.ok()
        {
            return Ok(false);
        }
        let last = name.rsplit('/').next().unwrap_or(name);
        for name in BTreeSet::from([name, last]) {
            if name.len() > 5 && (is_named(reader, name)? || self.search.is_named(name)?) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `{words: {word: [what it leads to]}}`. The states are those of the tables: `search::as_on_the_board` puts in those of now.
    pub fn resolve(&self, reader: &Reader, words: &[String], of: Option<&str>) -> Result<Value> {
        if words.len() > WORDS {
            return Err(bad(format!("At most {WORDS} words in one question.")));
        }
        let hidden = reader.hidden()?;
        let plains: BTreeSet<&str> = words.iter().map(|w| plain(w)).collect();
        let commits = self.commits(plains.iter().copied().filter(|w| is_hex(w, 7)), &hidden)?;
        let pages = self.search.pages()?;
        let mut own = None;
        let mut found = Map::new();
        for word in words {
            let plain = plain(word);
            let leads = if plain.is_empty() || plain.len() > 400 || plain.contains('\0') {
                Vec::new()
            } else if let Some(commit) = commits.get(plain) {
                vec![commit.clone()]
            } else if let Some(item) = self.item(reader, plain, &hidden)? {
                item.into_iter().collect()
            } else if is_row(plain) {
                self.search
                    .row(plain)?
                    .map(|table| row(plain, &table))
                    .into_iter()
                    .collect()
            } else {
                let (path, line, last) = lines_of(plain);
                let places = if is_path(path) {
                    self.places(reader, (path, line.is_some()), &mut own, of)?
                } else {
                    Vec::new()
                };
                let targets = places
                    .iter()
                    .take(FITS)
                    .map(|p| self.target(reader, p, (line, last), of, &pages, &hidden));
                targets.collect::<Result<_>>()?
            };
            found.insert(word.clone(), json!(leads));
        }
        self.rows_of_the_branch(reader, &mut found, &mut own, of)?;
        Ok(json!({ "words": found }))
    }

    /// An issue or a task: None, when the word is no id; nothing, when there is none.
    fn item(&self, reader: &Reader, word: &str, hidden: &Hidden) -> Result<Option<Option<Value>>> {
        let id = crate::search::id_of_today(word);
        let (issue, number) = parts_of(&id).map_or((id.as_str(), None), |(i, n)| (i, Some(n)));
        let digits = issue.strip_prefix(['T', 'B']).unwrap_or_default();
        if !(3..=6).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(None);
        }
        let of = |id: &str| {
            query(
                reader.connection(),
                "SELECT id, title, short, state FROM item WHERE id = ?1",
                &[&id],
            )
            .map(|mut r| r.pop())
        };
        let Some(row) = of(issue)? else {
            return Ok(Some(None));
        };
        let title = crate::search::title_of_issue(issue, text(&row, "title"), text(&row, "short"));
        let (kind, title, row) = match number {
            None => ("issue", title, row),
            Some(_) => match of(&id)? {
                Some(task) => ("task", format!("{}：{title}", text(&task, "title")), task),
                None => return Ok(Some(None)),
            },
        };
        let title = hidden.mask(title);
        Ok(Some(Some(json!({
            "kind": kind, "to": format!("/{kind}/{id}"), "label": format!("{id} {title}"), "id": id, "title": title,
            "state": row["state"], "category": null,
        }))))
    }

    /// Those which are commits in the repository. A short one which fits several is none.
    fn commits<'w>(
        &self,
        words: impl Iterator<Item = &'w str>,
        hidden: &Hidden,
    ) -> Result<HashMap<&'w str, Value>> {
        let words: Vec<_> = words.collect();
        if words.is_empty() {
            return Ok(HashMap::new());
        }
        let asked = words.join("\n") + "\n";
        let form = "--batch-check=%(objectname) %(objecttype)";
        let out = self.git(None, &["cat-file", form], asked.as_bytes())?;
        let ids: HashMap<&str, &str> = words
            .iter()
            .zip(out.lines())
            .filter_map(|(w, l)| Some((*w, l.strip_suffix(" commit")?)))
            .collect();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut asked = vec![
            "log",
            "--no-walk=unsorted",
            "--format=%H%x1f%h%x1f%ct%x1f%s",
        ];
        asked.extend(ids.values().collect::<BTreeSet<_>>().into_iter().copied());
        let out = self.git(None, &asked, b"")?;
        let mut told = HashMap::new();
        for line in out.lines() {
            let parts: Vec<_> = line.splitn(4, '\u{1f}').collect();
            let [id, short, at, subject] = parts[..] else {
                continue;
            };
            let subject = hidden.mask(subject.to_owned());
            told.insert(id, json!({
                "kind": "commit", "to": format!("/commit/{id}"), "label": format!("{short} {subject}"), "id": id,
                "subject": subject, "at": at.parse::<i64>().unwrap_or(0),
            }));
        }
        Ok(ids
            .into_iter()
            .filter_map(|(w, id)| Some((w, told.get(id)?.clone())))
            .collect())
    }

    fn target(
        &self,
        reader: &Reader,
        place: &Place,
        (line, last): (Option<usize>, Option<usize>),
        of: Option<&str>,
        pages: &HashMap<String, String>,
        hidden: &Hidden,
    ) -> Result<Value> {
        let path = place.path.as_str();
        // The file of an issue is the issue.
        if let Some(below) = path
            .strip_prefix(LEDGER)
            .and_then(|p| p.strip_prefix("tasks/"))
        {
            let name = below.trim_start_matches("done/");
            let issue = name
                .split_once('-')
                .filter(|(_, rest)| rest.ends_with(".md") && !rest.contains('/'));
            if let Some((id, _)) = issue
                && let Some(Some(issue)) = self.item(reader, id, hidden)?
            {
                return Ok(issue);
            }
        }
        if let Some(label) = pages
            .get(path)
            .filter(|_| matches!(place.at, "main" | "disk"))
        {
            let at = line
                .map(|l| self.search.place_of_line(path, l))
                .transpose()?
                .flatten();
            let Page { heading, anchor } = at.unwrap_or_default();
            let anchor = anchor
                .map(|a| format!("#{}", quoted(&a)))
                .unwrap_or_default();
            return Ok(
                json!({ "kind": "page", "to": format!("/pages/{}{anchor}", quoted(path)), "label": label, "path": path, "heading": heading, "line": line }),
            );
        }
        let path = if place.at == "log" {
            format!("logs/{path}")
        } else {
            path.to_owned()
        };
        let rev = place.commit.as_deref().map(|c| &c[..c.len().min(10)]);
        let mut to = format!("/file?path={}", quoted(&path));
        let of = of.filter(|_| matches!(place.at, "branch" | "worktree"));
        for (name, value) in [
            ("rev", rev),
            ("tree", place.tree.as_deref()),
            ("of", of),
            ("line", line.map(|l| l.to_string()).as_deref()),
        ] {
            if let Some(value) = value {
                to.push_str(&format!("&{name}={}", quoted(value)));
            }
        }
        let at_line = line.map(|l| format!(":{l}")).unwrap_or_default();
        Ok(
            json!({ "kind": "file", "to": to, "label": format!("{}{at_line}", place.path), "path": path, "line": line, "last_line": last, "rev": rev, "where": place.at }),
        )
    }

    /// Rows which only the branch of the issue has: its file, at the line.
    fn rows_of_the_branch(
        &self,
        reader: &Reader,
        found: &mut Map<String, Value>,
        own: &mut Option<Own>,
        of: Option<&str>,
    ) -> Result<()> {
        let new: Vec<(String, String)> = found
            .iter()
            .filter(|(w, leads)| is_row(plain(w)) && leads.as_array().is_some_and(Vec::is_empty))
            .map(|(w, _)| (w.clone(), plain(w).to_owned()))
            .collect();
        if new.is_empty() || of.is_none() {
            return Ok(());
        }
        if own.is_none() {
            *own = Some(self.own(reader, of)?);
        }
        let Some(commit) = own.as_ref().and_then(|o| o.commit.clone()) else {
            return Ok(());
        };
        let patterns: Vec<String> = new.iter().map(|(_, row)| format!("^{row}\t")).collect();
        let mut words = vec!["grep", "-n", "-z", "-E"];
        patterns.iter().for_each(|p| words.extend(["-e", p]));
        words.extend([commit.as_str(), "--", "design/cases"]);
        // It ends with 1 when it finds nothing.
        let out = self.git(None, &words, b"").unwrap_or_default();
        for line in out.lines() {
            let mut parts = line.splitn(3, '\0');
            let (Some(file), Some(number), Some(text)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let path = file.split_once(':').map_or(file, |(_, p)| p);
            for (word, row) in &new {
                if text
                    .strip_prefix(row.as_str())
                    .is_some_and(|r| r.starts_with('\t'))
                {
                    let to = format!(
                        "/file?path={}&rev={}&line={number}",
                        quoted(path),
                        &commit[..10]
                    );
                    found[word] =
                        json!([{ "kind": "row", "to": to, "label": row, "id": row, "path": path }]);
                }
            }
        }
        Ok(())
    }
}

fn row(id: &str, table: &str) -> Value {
    json!({ "kind": "row", "to": format!("/pages/{}#{id}", quoted(table)), "label": id, "id": id, "path": table })
}

/// Only plain names, one below the other: no `..`, nothing hidden.
fn is_clean(path: &str) -> bool {
    path.split('/')
        .all(|p| !p.is_empty() && !p.starts_with('.') && !p.contains('\0'))
}

/// Does an issue, a comment, a log or a review have this name, as a whole word?
fn is_named(reader: &Reader, name: &str) -> Result<bool> {
    let sql = "SELECT text FROM section WHERE instr(text, ?1) UNION ALL SELECT text FROM entry WHERE instr(text, ?1) UNION ALL SELECT text FROM review WHERE instr(text, ?1)";
    let rows = query(reader.connection(), sql, &[&name])?;
    Ok(rows.iter().any(|r| has_word(text(r, "text"), name)))
}

pub(crate) fn has_word(text: &str, name: &str) -> bool {
    let inside =
        |c: Option<char>, more: &str| c.is_some_and(|c| c.is_alphanumeric() || more.contains(c));
    text.match_indices(name).any(|(at, _)| {
        !inside(text[..at].chars().next_back(), "_.-")
            && !inside(text[at + name.len()..].chars().next(), "_-")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_their_lines() {
        for (word, parts) in [
            ("a.rs", ("a.rs", None, None)),
            ("a.rs:120", ("a.rs", Some(120), None)),
            ("a.rs:120-135", ("a.rs", Some(120), Some(135))),
            ("a.rs:5–7", ("a.rs", Some(5), Some(7))),
            ("a.rs:24,25", ("a.rs", Some(24), Some(25))),
            ("a.rs:30-20", ("a.rs", Some(30), None)),
            ("a.rs:0", ("a.rs", None, None)),
            ("a.rs:x", ("a.rs:x", None, None)),
        ] {
            assert_eq!(lines_of(word), parts, "{word}");
        }
        assert_eq!(plain("（`docs/a.md`），"), "docs/a.md");
        for (word, yes) in [
            ("CHK-143a", true),
            ("FILES-1278", true),
            ("UTF-8", false),
            ("T0001", false),
            ("chk-143", false),
            ("A-12", false),
        ] {
            assert_eq!(is_row(word), yes, "{word}");
        }
        for (word, yes) in [
            ("a.rs", true),
            ("a/Makefile", true),
            ("tasks/T1-…md", true),
            ("e.g", true),
            ("https://a.b/c.md", false),
            ("a b.rs", false),
            (".rs", false),
            ("a", false),
        ] {
            assert_eq!(is_path(word), yes, "{word}");
        }
        assert!(
            has_word("see b1.log, x", "b1.log")
                && !has_word("see ab1.log", "b1.log")
                && !has_word("b1.log-2", "b1.log")
        );
    }
}

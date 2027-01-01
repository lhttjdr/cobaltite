//! The text of a file, and a commit with its difference.

use super::{Asked, LEDGER, Leads, PlaceKind, is_hex, is_secret, none};
use crate::{Hidden, Reader, Result, bad, internal};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Lines and bytes of one answer.
const LINES: usize = 2000;
pub const BYTES: usize = 512 * 1024;
/// Of a larger file only its beginning is read.
const READ: u64 = 64 << 20;
const MANUAL: &str = "厂商手册不在公开仓库里，这里只写名字，不显示内容。";

enum From {
    Commit(String),
    Disk(PathBuf),
}

impl Leads {
    /// A file with its last change, from a line on. Never one that no list has.
    pub fn file(&self, reader: &Reader, asked: &Asked) -> Result<Value> {
        let path = asked.path.trim_start_matches("./");
        let parts_are_fine = path.split('/').all(|p| !matches!(p, "" | "." | ".."));
        if !parts_are_fine || path.contains('\0') || is_secret(path) {
            return Err(none("没有这个文件。"));
        }
        if let Some(rev) = &asked.rev
            && !is_hex(rev, 4)
        {
            return Err(bad("rev is the number of a commit."));
        }
        let on_disk = |root: &std::path::Path| From::Disk(root.join(path));
        let mut main: Option<String> = None;
        let (at, from) = if let Some(rev) = &asked.rev {
            let commit = self.commit_of(rev)?;
            if !self.tree(&commit)?.has(path) {
                return Err(none(format!("提交 {} 里没有这个文件。", &commit[..10])));
            }
            ("branch", From::Commit(commit))
        } else if let Some(tree) = &asked.tree {
            let place = self
                .place_root(tree)?
                .ok_or_else(|| none(format!("没有这个位置：{tree}。")))?;
            if !self.working_tree(&place.root)?.has(path) {
                return Err(none("没有这个文件。"));
            }
            let at = match place.kind {
                PlaceKind::Main => "working",
                PlaceKind::Worktree => "worktree",
            };
            (at, on_disk(&place.root))
        } else {
            let at_main = self.commit_of(&self.revision)?;
            let found = if let Some(name) = path.strip_prefix("logs/")
                && self.is_shown_log(reader, name)?
            {
                Some(("log", From::Disk(self.logs.join(name))))
            } else if path.starts_with(LEDGER) && self.ledger()?.has(path) {
                Some(("disk", on_disk(&self.repository)))
            } else if self.tree(&at_main)?.has(path) {
                Some(("main", From::Commit(at_main.clone())))
            } else {
                None
            };
            main = Some(at_main);
            if let Some((at, from)) = found {
                (at, from)
            } else if self.is_manual(path) {
                let size = std::fs::metadata(self.repository.join(path)).map_or(0, |m| m.len());
                return Ok(json!({
                    "path": path, "where": "reference", "rev": null, "commit": null, "size": size, "lines": null, "from": null, "to": null,
                    "text": null, "more": false, "binary": false, "masked": false, "page": null, "change": null, "note": MANUAL,
                }));
            } else {
                let own = self.own(reader, asked.of.as_deref())?;
                let found = self.in_branch(&own, path)?;
                let place = found
                    .into_iter()
                    .find(|p| p.path == path)
                    .ok_or_else(|| none("没有这个文件。"))?;
                match (place.commit, own.worktree) {
                    (Some(commit), _) => (place.at, From::Commit(commit)),
                    (None, Some(root)) => (place.at, on_disk(&root)),
                    (None, None) => return Err(none("没有这个文件。")),
                }
            }
        };
        let hidden = reader.hidden()?;
        let content = self.content(&from, path)?;
        let commit = match &from {
            From::Commit(commit) => Some(commit.as_str()),
            From::Disk(_) => None,
        };
        let at_main = match main {
            Some(main) => main,
            None => self.commit_of(&self.revision)?,
        };
        let change = if at == "log" {
            None
        } else {
            self.last_change(commit.unwrap_or(&at_main), path, &hidden)?
        };
        let is_page = matches!(at, "main" | "disk" | "working") && self.search.pages()?.contains_key(path);
        let mut file = json!({
            "path": path, "where": at, "rev": commit.filter(|_| at != "main" && at != "working").map(|c| &c[..10]), "commit": commit, "size": content.len(),
            "lines": null, "from": null, "to": null, "text": null, "more": false, "binary": false, "masked": false,
            "page": is_page.then(|| format!("/pages/{}", super::quoted(path))), "change": change, "note": null,
        });
        if content[..content.len().min(8000)].contains(&0) {
            file["binary"] = json!(true);
            file["note"] = json!("不是文本文件。");
            return Ok(file);
        }
        let raw = match String::from_utf8(content) {
            Ok(text) => text,
            Err(error) => {
                file["note"] = json!("不是 UTF-8，按 Shift_JIS 显示。");
                encoding_rs::SHIFT_JIS
                    .decode(error.as_bytes())
                    .0
                    .into_owned()
            }
        };
        let raw = raw.replace("\r\n", "\n");
        let text = hidden.mask(raw.clone());
        file["masked"] = json!(text != raw);
        let (from, count) = (asked.from.max(1), text.lines().count());
        let mut shown: Vec<&str> = Vec::new();
        let mut size = 0usize;
        let mut cut = false;
        for line in text.lines().skip(from - 1).take(LINES) {
            let add = line.len() + 1;
            if size + add > BYTES {
                if shown.is_empty() && line.len() >= BYTES {
                    let end = line.floor_char_boundary(BYTES);
                    shown.push(&line[..end]);
                    cut = end < line.len();
                } else if !shown.is_empty() {
                    cut = true;
                }
                break;
            }
            size += add;
            shown.push(line);
        }
        let to = from - 1 + shown.len();
        file["lines"] = json!(count);
        file["from"] = json!(from);
        file["to"] = json!(to);
        file["text"] = json!(shown.join("\n"));
        file["more"] = json!(to < count || cut);
        Ok(file)
    }

    fn content(&self, from: &From, path: &str) -> Result<Vec<u8>> {
        match from {
            From::Commit(commit) => {
                let blob = format!("{commit}:{path}");
                self.beginning(&["cat-file", "blob", &blob], READ)
            }
            From::Disk(file) => {
                let mut content = Vec::new();
                std::fs::File::open(file)
                    .and_then(|f| f.take(READ).read_to_end(&mut content))
                    .map_err(|_| none("没有这个文件。"))?;
                Ok(content)
            }
        }
    }

    /// The first bytes of what git says. It is ended then: a difference can have hundreds of megabytes.
    pub(super) fn beginning(&self, words: &[&str], most: u64) -> Result<Vec<u8>> {
        let mut child = Command::new("git")
            .arg("--no-optional-locks")
            .arg("-C")
            .arg(&self.repository)
            .args(words)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(internal)?;
        let mut out = Vec::new();
        let read = child
            .stdout
            .take()
            .map(|o| o.take(most).read_to_end(&mut out));
        let whole = (out.len() as u64) < most;
        if !whole {
            let _ = child.kill();
        }
        let ended = child.wait().map_err(internal)?;
        read.transpose().map_err(internal)?;
        if whole && !ended.success() {
            return Err(none("There is no such commit or file."));
        }
        Ok(out)
    }

    fn last_change(&self, commit: &str, path: &str, hidden: &Hidden) -> Result<Option<Value>> {
        let words = [
            "--literal-pathspecs",
            "log",
            "-1",
            "--format=%h%x1f%ct%x1f%s",
            commit,
            "--",
            path,
        ];
        let out = self.git(None, &words, b"")?;
        let parts: Vec<_> = out.trim().splitn(3, '\u{1f}').collect();
        let [commit, at, subject] = parts[..] else {
            return Ok(None);
        };
        let at: i64 = at.parse().unwrap_or(0);
        Ok(Some(
            json!({ "commit": commit, "at": at, "subject": hidden.mask(subject.to_owned()) }),
        ))
    }

    /// Message, files and difference. `path`: only that of this file.
    pub fn commit(&self, reader: &Reader, id: &str, path: Option<&str>) -> Result<Value> {
        if !is_hex(id, 4) {
            return Err(none("没有这个提交。"));
        }
        let hidden = reader.hidden()?;
        let id = self.commit_of(id).map_err(|_| none("没有这个提交。"))?;
        let head = self.git(
            None,
            &["show", "-s", "--format=%h%x1f%ct%x1f%P%x1f%B", &id],
            b"",
        )?;
        let parts: Vec<_> = head.splitn(4, '\u{1f}').collect();
        let [short, at, parents, message] = parts[..] else {
            return Err(internal("git show has another form"));
        };
        // A merge against its first parent; the first commit against nothing.
        let base = match parents.split(' ').next().filter(|p| !p.is_empty()) {
            Some(parent) => [parent, &id],
            None => ["--root", &id],
        };
        let asked = |form: &[&'static str]| -> Vec<&str> {
            [&["diff-tree", "-r", "-M", "--no-commit-id"], form, &base].concat()
        };
        let files = self.files_of(
            &asked(&["-z", "--numstat"]),
            &asked(&["-z", "--name-status"]),
        )?;
        let is_it = |f: &&Changed| path.is_none_or(|p| f.path == p || f.was.as_deref() == Some(p));
        if !files.iter().any(|f| is_it(&f)) && path.is_some() {
            return Err(none("这个提交没有改这个文件。"));
        }
        let is_shown =
            |f: &&Changed| !is_secret(&f.path) && !f.was.as_deref().is_some_and(is_secret);
        let shown: Vec<_> = files.iter().filter(is_it).filter(is_shown).collect();
        let mut diff = Vec::new();
        if !shown.is_empty() {
            let mut words = asked(&["-p", "--no-ext-diff", "--no-textconv"]);
            words.insert(0, "--literal-pathspecs");
            words.push("--");
            if shown.len() < files.len() {
                words.extend(
                    shown
                        .iter()
                        .flat_map(|f| std::iter::once(f.path.as_str()).chain(f.was.as_deref())),
                );
            }
            diff = self.beginning(&words, BYTES as u64 + 1)?;
        }
        let more = diff.len() > BYTES;
        if more {
            let end = diff[..BYTES]
                .iter()
                .rposition(|b| *b == b'\n')
                .unwrap_or(BYTES);
            diff.truncate(end);
        }
        let ancestor = [
            "merge-base",
            "--is-ancestor",
            &id,
            &self.commit_of(&self.revision)?,
        ];
        let message = hidden.mask(message.trim().to_owned());
        let told: Vec<_> = files.iter().map(|f| json!({ "path": f.path, "was": f.was, "change": f.change, "added": f.lines.0, "deleted": f.lines.1 })).collect();
        Ok(json!({
            "id": id, "short": short, "at": at.parse::<i64>().unwrap_or(0), "subject": message.lines().next().unwrap_or_default(), "message": message,
            "on_main": self.git(None, &ancestor, b"").is_ok(), "parents": parents.split_whitespace().collect::<Vec<_>>(), "files": told,
            "diff": hidden.mask_diff(&String::from_utf8_lossy(&diff)), "more": more,
        }))
    }

    pub(super) fn files_of(&self, numbers: &[&str], names: &[&str]) -> Result<Vec<Changed>> {
        let out = self.git(None, numbers, b"")?;
        let mut parts = out.split('\0');
        let mut lines = HashMap::new();
        while let Some(head) = parts.next().filter(|h| !h.is_empty()) {
            let mut of = head.splitn(3, '\t');
            let mut number = || of.next().and_then(|n| n.parse::<i64>().ok());
            let count = (number(), number());
            let name = match of.next().filter(|n| !n.is_empty()) {
                Some(name) => name,
                // A renamed one: the old name, then the new one.
                None => parts.nth(1).unwrap_or_default(),
            };
            lines.insert(name.to_owned(), count);
        }
        let out = self.git(None, names, b"")?;
        let mut parts = out.split('\0');
        let mut files = Vec::new();
        while let Some(what) = parts.next().filter(|h| !h.is_empty()) {
            let letter = what.chars().next().unwrap_or_default();
            let was =
                matches!(letter, 'R' | 'C').then(|| parts.next().unwrap_or_default().to_owned());
            let path = parts.next().unwrap_or_default().to_owned();
            files.push(Changed {
                lines: lines.get(&path).copied().unwrap_or_default(),
                change: match letter {
                    'A' | 'C' => "added",
                    'D' => "deleted",
                    'R' => "renamed",
                    _ => "changed",
                },
                path,
                was,
            });
        }
        Ok(files)
    }
}

pub(super) struct Changed {
    pub(super) path: String,
    pub(super) was: Option<String>,
    pub(super) change: &'static str,
    /// Added and deleted; none of a file without lines.
    pub(super) lines: (Option<i64>, Option<i64>),
}

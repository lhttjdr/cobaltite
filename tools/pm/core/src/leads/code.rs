//! The code screen's reading of places, trees, branches and differences (DESIGN.md 7.9).

use super::show::BYTES;
use super::tree::{Tree, is_secret};
use super::{Leads, is_hex, none};
use crate::rows::query;
use crate::work::text;
use crate::{Hidden, Reader, Result, bad};
use pm_api::{Code, Refusal};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const LISTED: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceKind {
    Main,
    Worktree,
}

#[derive(Clone, Debug)]
pub struct PlaceRoot {
    pub root: PathBuf,
    pub kind: PlaceKind,
}

fn failed(words: impl Into<String>) -> Refusal {
    Refusal::new(Code::Internal, words)
}

/// No `..`, no `.`, no empty segment, no NUL, no secret name.
pub(super) fn is_openable(path: &str) -> bool {
    !path.is_empty()
        && path.split('/').all(|p| !matches!(p, "" | "." | ".."))
        && !path.contains('\0')
        && !is_secret(path)
}

fn is_bad_dir(dir: &str) -> bool {
    !dir.is_empty()
        && (dir.starts_with('/')
            || dir.contains('\0')
            || dir.split('/').any(|p| matches!(p, "" | "." | "..")))
}

impl Leads {
    /// `main` or the folder name of the main checkout -> the repository root; a worktree's folder name -> its root.
    pub fn place_root(&self, id: &str) -> Result<Option<PlaceRoot>> {
        let repo = self
            .repository
            .canonicalize()
            .unwrap_or_else(|_| self.repository.clone());
        let main_name = repo.file_name().and_then(|n| n.to_str());
        if id == "main" || main_name == Some(id) {
            return Ok(Some(PlaceRoot {
                root: repo,
                kind: PlaceKind::Main,
            }));
        }
        let trees = self.worktrees()?;
        Ok(trees
            .get(id)
            .filter(|root| **root != repo)
            .map(|root| PlaceRoot {
                root: root.clone(),
                kind: PlaceKind::Worktree,
            }))
    }

    /// The files of a place's working tree: tracked in the index or untracked and not ignored, real files only.
    pub fn working_tree(&self, root: &Path) -> Result<Arc<Tree>> {
        let words = [
            "ls-files",
            "-z",
            "-c",
            "-o",
            "--exclude-standard",
            "--full-name",
            "--",
            ".",
        ];
        let out = self.git(Some(root), &words, b"")?;
        let there = |path: &&str| {
            let file = root.join(path);
            !path.is_empty() && file.is_file() && file.canonicalize().is_ok_and(|real| real == file)
        };
        Ok(Arc::new(
            Tree::of(out.split('\0').filter(there).map(str::to_owned)),
        ))
    }

    fn branch_and_commit(&self, root: &Path) -> (Option<String>, Option<String>) {
        let branch = self
            .git(Some(root), &["symbolic-ref", "--short", "-q", "HEAD"], b"")
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());
        let commit = branch
            .as_ref()
            .and_then(|b| self.commit_of(&format!("refs/heads/{b}")).ok())
            .or_else(|| self.head_of(root));
        (branch, commit)
    }

    /// `{places: [...]}`: the main checkout first, then worktrees by label.
    pub fn code_places(&self, reader: &Reader) -> Result<Value> {
        let repo = self
            .repository
            .canonicalize()
            .unwrap_or_else(|_| self.repository.clone());
        let rows = query(
            reader.connection(),
            "SELECT item, branch, worktree FROM issue ORDER BY item",
            &[],
        )?;
        let issues: Vec<(String, String, String)> = rows
            .iter()
            .map(|r| {
                (
                    text(r, "item").to_owned(),
                    text(r, "branch").to_owned(),
                    text(r, "worktree").to_owned(),
                )
            })
            .collect();
        let issue_of = |label: &str, branch: Option<&str>| -> Option<String> {
            issues
                .iter()
                .find(|(_, br, wt)| {
                    let wt_name = wt
                        .trim_end_matches('/')
                        .rsplit('/')
                        .next()
                        .unwrap_or_default();
                    (!wt.is_empty() && wt_name == label)
                        || (!br.is_empty() && branch == Some(br.as_str()))
                })
                .map(|(item, _, _)| item.clone())
        };
        let (branch, commit) = self.branch_and_commit(&repo);
        let mut places = vec![json!({
            "id": "main", "kind": "main", "label": "main", "root": repo.display().to_string(),
            "branch": branch, "commit": commit, "issue": null,
        })];
        let mut trees: Vec<(String, PathBuf)> = self
            .worktrees()?
            .into_iter()
            .filter(|(_, root)| *root != repo)
            .collect();
        trees.sort_by(|a, b| a.0.cmp(&b.0));
        for (label, root) in trees {
            let (branch, commit) = self.branch_and_commit(&root);
            let issue = issue_of(&label, branch.as_deref());
            places.push(json!({
                "id": label, "kind": "worktree", "label": label, "root": root.display().to_string(),
                "branch": branch, "commit": commit, "issue": issue,
            }));
        }
        Ok(json!({ "places": places }))
    }

    /// One segment of the listing of a place.
    pub fn code_tree(&self, place: &str, dir: Option<&str>) -> Result<Value> {
        let place_root = self
            .place_root(place)?
            .ok_or_else(|| none(format!("没有这个位置：{place}。")))?;
        let dir = dir.unwrap_or("");
        if is_bad_dir(dir) {
            return Err(bad("dir 只能是位置里的路径。"));
        }
        if !dir.is_empty() && is_secret(dir) {
            return Err(none("没有这个目录。"));
        }
        let listing = self.working_tree(&place_root.root)?;
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{dir}/")
        };
        let mut dirs: BTreeMap<String, ()> = BTreeMap::new();
        let mut files: BTreeMap<String, ()> = BTreeMap::new();
        for path in listing.paths() {
            let rest = if prefix.is_empty() {
                path
            } else if let Some(rest) = path.strip_prefix(&prefix) {
                rest
            } else {
                continue;
            };
            if rest.is_empty() {
                continue;
            }
            if let Some((name, _)) = rest.split_once('/') {
                dirs.insert(format!("{prefix}{name}"), ());
            } else {
                files.insert(format!("{prefix}{rest}"), ());
            }
        }
        if !dir.is_empty() && dirs.is_empty() && files.is_empty() {
            return Err(none("没有这个目录。"));
        }
        let mut entries = Vec::new();
        for path in dirs.keys() {
            let name = path.rsplit('/').next().unwrap_or(path);
            entries.push(json!({ "name": name, "path": path, "kind": "dir" }));
        }
        for path in files.keys() {
            let name = path.rsplit('/').next().unwrap_or(path);
            entries.push(json!({ "name": name, "path": path, "kind": "file" }));
        }
        Ok(json!({ "place": place, "dir": dir, "entries": entries }))
    }

    /// Branches of `refs/heads`, newest committer date first, then by name.
    pub fn refs(&self, reader: &Reader) -> Result<Value> {
        let hidden = reader.hidden()?;
        let out = self.git(
            None,
            &[
                "for-each-ref",
                "--format=%(refname:lstrip=2)%1f%(objectname)%1f%(committerdate:unix)%1f%(subject)",
                "refs/heads",
            ],
            b"",
        )?;
        let mut refs: Vec<(i64, String, Value)> = Vec::new();
        for line in out.lines().filter(|l| !l.is_empty()) {
            let parts: Vec<_> = line.splitn(4, '\u{1f}').collect();
            let [name, commit, at, subject] = parts[..] else {
                continue;
            };
            let commit = commit.trim().to_ascii_lowercase();
            if commit.len() < 40 {
                continue;
            }
            let at: i64 = at.parse().unwrap_or(0);
            let short: String = commit.chars().take(10).collect();
            let subject = hidden.mask(subject.to_owned());
            refs.push((
                at,
                name.to_owned(),
                json!({
                    "name": name, "commit": commit, "short": short, "at": at, "subject": subject,
                }),
            ));
        }
        refs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        Ok(json!({ "refs": refs.into_iter().map(|r| r.2).collect::<Vec<_>>() }))
    }

    fn commit_of_asked(&self, word: &str, which: &str) -> Result<String> {
        if !is_hex(word, 4) {
            return Err(bad(format!("{which} is the number of a commit.")));
        }
        self.commit_of(word).map_err(|_| none("没有这个提交。"))
    }

    fn side(&self, id: &str, hidden: &Hidden) -> Result<Value> {
        let out = self.git(None, &["show", "-s", "--format=%ct%x1f%s", id], b"")?;
        let trimmed = out.trim_end_matches('\n');
        let (at, subject) = trimmed.split_once('\u{1f}').unwrap_or((trimmed, ""));
        Ok(json!({
            "id": id,
            "short": id.chars().take(10).collect::<String>(),
            "at": at.parse::<i64>().unwrap_or(0),
            "subject": hidden.mask(subject.to_owned()),
        }))
    }

    /// Two commits: their files and, for one path, the unified difference of that file.
    pub fn diff(
        &self,
        reader: &Reader,
        from: &str,
        to: &str,
        path: Option<&str>,
    ) -> Result<Value> {
        let from = self.commit_of_asked(from, "from")?;
        let to = self.commit_of_asked(to, "to")?;
        let asked = match path {
            Some(path) => {
                let path = path.trim_start_matches("./");
                if !is_openable(path) {
                    return Err(none("没有这个文件。"));
                }
                Some(path.to_owned())
            }
            None => None,
        };
        let hidden = reader.hidden()?;
        let numbers = [
            "diff-tree",
            "-r",
            "-M",
            "-z",
            "--no-commit-id",
            "--numstat",
            &from,
            &to,
        ];
        let names = [
            "diff-tree",
            "-r",
            "-M",
            "-z",
            "--no-commit-id",
            "--name-status",
            &from,
            &to,
        ];
        let files = self.files_of(&numbers, &names)?;
        let shown: Vec<&super::show::Changed> = files
            .iter()
            .filter(|f| !is_secret(&f.path) && !f.was.as_deref().is_some_and(is_secret))
            .collect();
        let matched = match &asked {
            Some(wanted) => Some(
                *shown
                    .iter()
                    .find(|f| f.path == *wanted || f.was.as_deref() == Some(wanted.as_str()))
                    .ok_or_else(|| none("这两个提交之间没有改这个文件。"))?,
            ),
            None => None,
        };
        let list_more = shown.len() > LISTED;
        let list: Vec<Value> = shown
            .iter()
            .take(LISTED)
            .map(|f| {
                json!({
                    "path": f.path, "was": f.was, "change": f.change,
                    "added": f.lines.0, "deleted": f.lines.1,
                })
            })
            .collect();
        let mut diff_more = false;
        let mut text = String::new();
        let mut answer_path = None;
        if let Some(entry) = matched {
            let mut words: Vec<&str> = vec![
                "--literal-pathspecs",
                "diff-tree",
                "-r",
                "-M",
                "-p",
                "--no-commit-id",
                "--no-ext-diff",
                "--no-textconv",
                &from,
                &to,
                "--",
                &entry.path,
            ];
            if let Some(was) = &entry.was
                && *was != entry.path
            {
                words.push(was);
            }
            let mut diff = self
                .beginning(&words, BYTES as u64 + 1)
                .map_err(|r| failed(r.message))?;
            diff_more = diff.len() > BYTES;
            if diff_more {
                let end = diff[..BYTES]
                    .iter()
                    .rposition(|b| *b == b'\n')
                    .unwrap_or(BYTES);
                diff.truncate(end);
            }
            text = hidden.mask_diff(&String::from_utf8_lossy(&diff));
            answer_path = Some(entry.path.clone());
        }
        let from_side = self.side(&from, &hidden)?;
        let to_side = self.side(&to, &hidden)?;
        let mut answer = json!({
            "from": from_side, "to": to_side, "files": list, "more": list_more || diff_more,
        });
        if let Some(path) = answer_path {
            answer["path"] = json!(path);
            answer["diff"] = json!(text);
        }
        Ok(answer)
    }
}

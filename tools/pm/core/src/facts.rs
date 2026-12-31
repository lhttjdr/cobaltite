//! What the files of the ledger say and the present rows have no place for (DESIGN.md, 11.1): the word of a file for its state, the
//! delivery for which it is planned, why it waits, and the lines of the PM about a delivery.
//! Read from the copies which the mirror keeps, and `it/B###.md` from the disk. After the switch none of it is asked for.

use crate::board::number;
use crate::ledger::{IssueFile, gates};
use crate::rows::{Tx, query};
use crate::work::text;
use crate::{Reader, Result};
use pm_api::board::{Notice, NoticeCode};
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// The head of a task file which is not over.
#[derive(Clone, Debug, Default)]
pub(crate) struct Head {
    /// `todo`, `running`, `ready-to-merge`: as it stands there.
    pub state: String,
    /// `B309`
    pub delivery: Option<String>,
    /// Why it is blocked.
    pub waits: Option<String>,
}

/// `- 2026-12-31 23:14 merge done merge-tester e7adb9f6de`
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Told {
    pub at: i64,
    pub kind: String,
    /// begun, done, back
    pub word: String,
    pub role: Option<String>,
    pub commit: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Facts {
    pub heads: BTreeMap<String, Head>,
    /// What of the files could not be read.
    pub notices: Vec<Notice>,
}

fn delivery_id(value: &str) -> Option<String> {
    let digits = value.trim().trim_start_matches('B');
    let number: i64 = digits.parse().ok()?;
    (digits.len() < 6).then(|| format!("B{number:03}"))
}

/// The newest line of the PM which says that it waits: a line about something else is no reason.
fn waits_by_the_log(file: &str) -> Option<String> {
    let says = |line: &str| {
        let small = line.to_lowercase();
        let words: Vec<_> = small.split(|c: char| !c.is_alphanumeric()).collect();
        words
            .iter()
            .any(|w| matches!(*w, "blocked" | "wait" | "waits" | "paused" | "needs"))
    };
    let mut found: Vec<(&str, &str)> = Vec::new();
    for line in file.lines().filter_map(|l| l.strip_prefix("- 20")) {
        let Some((at, words)) = line.split_once(" pm: ").or(line.split_once(" PM: ")) else {
            continue;
        };
        if at.len() <= 14 && says(words) {
            found.push((at, words));
        }
    }
    let (_, mut words) = found.into_iter().max_by(|a, b| a.0.cmp(b.0))?;
    for begin in ["wake.py: ", "entered from docs/todo.md; ", "blocked: "] {
        words = words.strip_prefix(begin).unwrap_or(words);
    }
    Some(words.trim().to_owned())
}

/// The lines under the heading `## Tasks`, and those of another form.
pub(crate) fn told(file: &str, clock: &dyn Fn(&str) -> i64) -> (Vec<Told>, Vec<String>) {
    let (mut found, mut other) = (Vec::new(), Vec::new());
    let own = file
        .lines()
        .skip_while(|l| l.trim_end() != "## Tasks")
        .skip(1)
        .take_while(|l| !l.starts_with("## "));
    for line in own.filter(|l| !l.trim().is_empty()) {
        let words: Vec<_> = line.split_whitespace().collect();
        let good = matches!(words.as_slice(), ["-", day, time, kind, word, ..]
            if day.len() == 10 && time.len() == 5
                && matches!(*kind, "itdesign" | "merge" | "it" | "docscheck")
                && matches!(*word, "begun" | "done" | "back"));
        let at = if good {
            clock(&format!("{} {}", words[1], words[2]))
        } else {
            0
        };
        // A day which does not exist has no time.
        if at == 0 {
            other.push(line.trim().to_owned());
            continue;
        }
        let word = |n: usize| words.get(n).map(|w| (*w).to_owned());
        found.push(Told {
            at,
            kind: words[3].into(),
            word: words[4].into(),
            role: word(5),
            commit: word(6),
        });
    }
    (found, other)
}

/// Minutes of the lines under `## Time` which name the kind of work behind the role: `… → 09:40 designer (design, 30 min)`.
pub(crate) fn worked(
    file: &str,
    kinds: &[&str],
    clock: &dyn Fn(&str) -> i64,
) -> BTreeMap<String, i64> {
    let mut found = BTreeMap::new();
    let own = file
        .lines()
        .skip_while(|l| l.trim_end() != "## Time")
        .skip(1)
        .take_while(|l| !l.starts_with("## "));
    for line in own {
        let Some((from, rest)) = line.strip_prefix("- ").and_then(|l| l.split_once(" → ")) else {
            continue;
        };
        let words: Vec<_> = rest.split(' ').collect();
        let is_time = |w: &str| w.len() == 5 && w.as_bytes()[2] == b':';
        let (to, more) = match words.as_slice() {
            [time, more @ ..] if is_time(time) => (
                format!("{} {time}", from.get(..10).unwrap_or_default()),
                more,
            ),
            [day, time, more @ ..] if day.len() == 10 && is_time(time) => {
                (format!("{day} {time}"), more)
            }
            _ => continue,
        };
        let minutes = (clock(&to) - clock(from)) / 60;
        let more = more.join(" ");
        let kind = more
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
            .find_map(|w| kinds.iter().find(|k| **k == w));
        if let Some(kind) = kind.filter(|_| minutes >= 0) {
            *found.entry((*kind).to_owned()).or_insert(0) += minutes;
        }
    }
    found
}

/// The branch of the delivery is there, and `main` has not all of it.
pub(crate) fn is_being_joined(repository: &Path, delivery: &str) -> bool {
    let branch = format!("batch{}", delivery.trim_start_matches('B'));
    let git = |words: &[&str]| {
        let mut git = Command::new("git");
        git.arg("-C").arg(repository).args(words);
        crate::programs::output(&mut git, b"", Duration::from_secs(10))
            .is_ok_and(|o| o.status.success())
    };
    git(&[
        "rev-parse",
        "--verify",
        "-q",
        &format!("refs/heads/{branch}"),
    ]) && !git(&["merge-base", "--is-ancestor", &branch, "main"])
}

/// What the PM says of a task of a delivery: the state of its row, and the line. `since`: a line of `gates.tsv` has it from then.
/// What was tested was merged before.
pub(crate) fn of_the_pm<'t>(
    told: &'t [Told],
    key: &str,
    since: Option<i64>,
    tested: bool,
    is_joined: impl Fn() -> bool,
) -> Option<(&'static str, Option<&'t Told>)> {
    let mut own = told.iter().rev().filter(|t| t.kind == key);
    if let Some(line) = own.find(|t| since.is_none_or(|at| t.at >= at)) {
        let state = match line.word.as_str() {
            "done" => "done",
            "back" => "returned",
            _ => "doing",
        };
        return Some((state, Some(line)));
    }
    match key {
        "merge" if tested => Some(("done", None)),
        "merge" if is_joined() => Some(("doing", None)),
        _ => None,
    }
}

/// The tasks of the deliveries under way whose state only the PM tells, with that state: for the switch.
pub(crate) fn only_told(tx: &Tx<'_>, ledger: &Path) -> Result<Vec<(String, &'static str)>> {
    let mut taken = Vec::new();
    for row in tx.query(
        "SELECT id FROM item WHERE kind = 'delivery' AND state = 'open' ORDER BY id",
        &[],
    )? {
        let id = text(&row, "id");
        let file = std::fs::read_to_string(ledger.join(format!("it/{id}.md"))).unwrap_or_default();
        let (told, _) = told(&file, &|at| utc(tx.connection(), at));
        let sql = "SELECT i.id, i.state, t.key, (SELECT max(at) FROM (SELECT at FROM review WHERE item = i.id UNION ALL SELECT at FROM entry WHERE item = i.id)) AS last
            FROM item i JOIN task t ON t.item = i.id WHERE i.parent = ?1 ORDER BY i.position";
        let tasks = tx.query(sql, &[&id])?;
        let tested = tasks
            .iter()
            .any(|t| text(t, "key") == "it" && !t["last"].is_null());
        let repository = tx.repository();
        for task in &tasks {
            let of = of_the_pm(
                &told,
                text(task, "key"),
                number(task, "last"),
                tested,
                || is_being_joined(repository, id),
            );
            if let Some((state, _)) = of.filter(|o| o.0 != text(task, "state")) {
                taken.push((text(task, "id").to_owned(), state));
            }
        }
    }
    Ok(taken)
}

/// The open tasks of issues which wait for the merge by the word of the PM alone, without any pass in the files (11.1): when this
/// service begins to rule they are done, so that such an issue is joined, delivered and opened again like any other.
pub(crate) fn done_by_the_word(tx: &Tx<'_>) -> Result<Vec<String>> {
    let sql = "SELECT t.id FROM item t JOIN item i ON i.id = t.parent
        WHERE i.kind = 'issue' AND i.state = 'merge-queue' AND t.kind = 'task' AND t.state NOT IN ('done', 'skipped')
            AND NOT EXISTS (SELECT 1 FROM review r JOIN item o ON o.id = r.item WHERE o.parent = i.id AND r.kind = 'task' AND r.verdict = 'pass')
        ORDER BY t.id";
    let rows = tx.query(sql, &[])?;
    Ok(rows.iter().map(|r| text(r, "id").to_owned()).collect())
}

/// A local time of the files as UTC seconds.
fn utc(connection: &Connection, local: &str) -> i64 {
    let sql = "SELECT unixepoch(?1, 'utc') AS at";
    let rows = query(connection, sql, &[&local]).unwrap_or_default();
    rows.first().and_then(|r| number(r, "at")).unwrap_or(0)
}

impl Reader {
    pub(crate) fn utc(&self, local: &str) -> i64 {
        utc(self.connection(), local)
    }

    /// The file of an issue as the mirror saw it last.
    pub(crate) fn file_of(&self, issue: &str) -> Result<String> {
        let sql = "SELECT CAST(content AS TEXT) AS text FROM import_file WHERE path GLOB 'tasks/' || ?1 || '-*.md' OR path GLOB 'tasks/done/' || ?1 || '-*.md'";
        let row = query(self.connection(), sql, &[&issue])?.pop();
        Ok(row.map(|r| text(&r, "text").to_owned()).unwrap_or_default())
    }

    pub(crate) fn facts(&self) -> Result<Facts> {
        let mut facts = Facts::default();
        let sql = "SELECT path, CAST(content AS TEXT) AS text FROM import_file WHERE path GLOB 'tasks/T*.md'";
        for row in query(self.connection(), sql, &[])? {
            let words = text(&row, "text");
            let path = text(&row, "path");
            let mut say = |item: &str, code, text: String| {
                let item = item.to_owned();
                facts.notices.push(Notice { item, code, text });
            };
            let Some(file) = IssueFile::parse(words) else {
                let name = path.rsplit('/').next().unwrap_or(path);
                let id = name.split('-').next().unwrap_or(name);
                say(
                    id,
                    NoticeCode::Unreadable,
                    format!("{path} 读不出来：没有 id 或 state"),
                );
                continue;
            };
            let state = file.get("state").unwrap_or_default();
            if crate::ledger::known_state(state).is_none() {
                let words = format!("文件里的状态 {state} 没有人认识，先按待办算");
                say(&file.id, NoticeCode::UnknownState, words);
            }
            let waits = file.get("wait_reason").map(crate::ledger::unquoted);
            let head = Head {
                state: state
                    .split([' ', '#', '('])
                    .next()
                    .unwrap_or_default()
                    .into(),
                delivery: file.get("batch").and_then(delivery_id),
                waits: waits.or_else(|| waits_by_the_log(words)),
            };
            facts.heads.insert(file.id.clone(), head);
        }
        let gates =
            "SELECT CAST(content AS TEXT) AS text FROM import_file WHERE path = 'gates.tsv'";
        let gates = query(self.connection(), gates, &[])?.pop();
        let words = gates.as_ref().map(|r| text(r, "text")).unwrap_or_default();
        let (lines, notices) = gates::read(words);
        for (what, _, line) in notices {
            if what == "gate line of another form" {
                facts.notices.push(Notice {
                    item: line.split('\t').nth(1).unwrap_or_default().into(),
                    code: NoticeCode::Unreadable,
                    text: format!("gates.tsv 里有一行看不懂：{}", line.replace('\t', " ")),
                });
            }
        }
        let issues: BTreeSet<String> = query(self.connection(), "SELECT item FROM issue", &[])?
            .iter()
            .map(|r| text(r, "item").to_owned())
            .collect();
        for id in lines.keys() {
            if crate::ledger::is_issue(id) && !issues.contains(id) {
                facts.notices.push(Notice {
                    item: id.clone(),
                    code: NoticeCode::Unreadable,
                    text: format!("gates.tsv 写到 {id}，没有这个事项"),
                });
            }
        }
        Ok(facts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_of_the_pm_about_a_delivery() {
        let file = "# B309\n\n## Task by task\n\n- 2026-12-31 23:14 merge done x\n\n## Tasks\n\n- 2026-12-31 23:14 merge done merge-tester e7adb9f6de\n- 2027-01-01 01:37 it begun\n- docs are done\n- 2027-01-01 01:38 push done pm\n\n## Later\n\n- 2027-01-01 02:20 docscheck done docs-writer\n";
        let clock = |at: &str| at.len() as i64;
        let one = |kind: &str, word: &str, role: Option<&str>, commit: Option<&str>| Told {
            at: 16,
            kind: kind.into(),
            word: word.into(),
            role: role.map(str::to_owned),
            commit: commit.map(str::to_owned),
        };
        let (found, other) = told(file, &clock);
        assert_eq!(
            found,
            [
                one("merge", "done", Some("merge-tester"), Some("e7adb9f6de")),
                one("it", "begun", None, None)
            ]
        );
        assert_eq!(
            other,
            ["- docs are done", "- 2027-01-01 01:38 push done pm"]
        );
        assert_eq!(told("## Task by task\n- a\n", &clock), (vec![], vec![]));
    }

    #[test]
    fn hours_which_name_their_kind() {
        let file = "## Time\n\n- 2026-12-31 09:10 → 09:40 task-investigator (study, 30 min)\n- 2026-12-31 23:50 → 2027-01-01 00:10 internal-designer (design)\n- 2026-12-31 10:00 → 10:05 internal-designer: design again\n- 2026-12-31 10:00 → 10:30 design-reviewer\n- 2026-12-31 11:00 → (open) runtime-engineer (code)\n\n## Result\n- 2026-12-31 09:10 → 09:40 x (code)\n";
        let clock = |at: &str| {
            let n = |r: std::ops::Range<usize>| at[r].parse::<i64>().unwrap();
            (i64::from(at.starts_with("2027")) * 1440 + n(11..13) * 60 + n(14..16)) * 60
        };
        let wanted = BTreeMap::from([("design".to_owned(), 25), ("study".to_owned(), 30)]);
        assert_eq!(worked(file, &["study", "design", "code"], &clock), wanted);
    }

    #[test]
    fn why_a_file_waits() {
        let of = |lines: &str| waits_by_the_log(lines);
        assert_eq!(
            of(
                "- 2026-12-20 pm: entered from docs/todo.md; blocked: needs a person\n- 2026-12-22 10:00 pm: moved to T0001\n- 2026-12-21 runtime-engineer: blocked: no\n"
            ),
            Some("needs a person".into())
        );
        assert_eq!(
            of(
                "- 2026-12-20 08:00 PM: waits for T0002\n- 2026-12-21 09:00 pm: paused until B306\n"
            ),
            Some("paused until B306".into())
        );
        assert_eq!(of("- 2026-12-20 pm: the waiter is done\n"), None);
    }

    #[test]
    fn the_number_of_a_delivery() {
        assert_eq!(
            ["309", "B309", " 7", "new", ""].map(delivery_id),
            [
                Some("B309".into()),
                Some("B309".into()),
                Some("B007".into()),
                None,
                None
            ]
        );
    }
}

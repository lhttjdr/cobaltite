//! The page 成本, and what it has in common with 测试机: to what a run or an agent belongs (DESIGN.md, 6.4, 9.10).
//!
//! The money of a day is laid on the runs by their minutes, as `.claude/ledger/cost.py` does it. The rule of 6.4, by the minutes of
//! each machine and with idle time apart, comes with the cost of a report.

use crate::agents::seconds;
use crate::machines::Machines;
use crate::rows::query;
use crate::work::text;
use crate::{Reader, Result};
use pm_api::board::Head;
use pm_api::reports::{Cost, CostDay, CostItem, CostRole, Of};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

/// Role and item of the PM's own session.
const PM: &str = "pm";

pub(crate) fn rounded(value: f64, digits: i32) -> f64 {
    let by = 10_f64.powi(digits);
    (value * by).round() / by
}

/// Titles of the issues; a delivery has none.
#[derive(Clone, Debug, Default)]
pub struct Names(HashMap<String, Option<String>>);

impl Names {
    pub(crate) fn titled(&self, id: &str) -> Of {
        let known = self.0.get(id);
        Of {
            id: id.into(),
            issue: known.map(|_| id.into()),
            title: known.cloned().flatten(),
        }
    }
}

/// To what a run belongs: an issue, a delivery (its worktree is `koopa-rs-b309`), else the name of its worktree.
pub(crate) fn owner(task: Option<&str>, name: &str, worktree: &str) -> String {
    if let Some(task) = task.filter(|t| !t.is_empty()) {
        return task.into();
    }
    if worktree.is_empty() {
        return name.into();
    }
    let last = crate::machines::name_of(worktree);
    match last.strip_prefix('b') {
        Some(number) if !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) => {
            format!("B{number}")
        }
        _ => last.into(),
    }
}

/// The words of a command which follow this one, each once: `--test files` and `--test=files`.
fn after<'c>(command: &'c str, option: &str) -> Vec<&'c str> {
    let mut found = Vec::new();
    for (at, _) in command.match_indices(option) {
        let Some(rest) = command[at + option.len()..].strip_prefix([' ', '=']) else {
            continue;
        };
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-')));
        let word = &rest[..end.unwrap_or(rest.len())];
        if !word.is_empty() && !found.contains(&word) {
            found.push(word);
        }
    }
    found
}

/// What a run does, by its command, in words which are safe to show.
pub(crate) fn what(command: &str, of_delivery: bool) -> String {
    let full = command.contains("COBALTITE_GOLDEN=full");
    if command.contains("pool-merge") || of_delivery && full {
        return "整批测试".into();
    }
    if command.contains("precheck.sh") {
        return "提交前检查".into();
    }
    let tests = after(command, "--test");
    if !tests.is_empty() {
        let more = if tests.len() > 2 {
            format!(" 等 {} 组", tests.len())
        } else {
            String::new()
        };
        return format!("测试 {}{more}", tests[..tests.len().min(2)].join("、"));
    }
    let mut crates: Vec<&str> = Vec::new();
    for part in command.split([';', '&', '|', '\n']) {
        let own = part.split_once("cargo test").map_or("", |p| p.1);
        let first = after(own, " -p").first().copied();
        crates.extend(first.filter(|c| !crates.contains(c)));
    }
    if !crates.is_empty() {
        return format!("测试 {}", crates[..crates.len().min(2)].join("、"));
    }
    for (word, name) in [
        ("cargo test", "测试"),
        ("cargo check", "检查编译"),
        ("cargo build", "编译并试跑"),
    ] {
        if command.contains(word) {
            return name.into();
        }
    }
    "脚本".into()
}

/// Input, output, cache read, cache write, tool uses, and how many counts are unknown.
type Counts = [i64; 6];

/// A file of `recorders/usage.py`: one agent.
#[derive(Debug, Default)]
struct Kept {
    role: String,
    tasks: Vec<String>,
    /// By the number of the day since 1970.
    days: HashMap<i64, Counts>,
}

impl Kept {
    fn read(text: &str, zone: i64) -> Option<Kept> {
        let mut lines = text.lines();
        let head: Value = serde_json::from_str(lines.next()?).ok()?;
        let tasks = head["tasks"].as_array().into_iter().flatten();
        let mut kept = Kept {
            role: head["role"].as_str().unwrap_or("unknown").into(),
            tasks: tasks
                .filter_map(|t| t.as_str().map(str::to_owned))
                .collect(),
            days: HashMap::new(),
        };
        for line in lines {
            let answer: Value = serde_json::from_str(line).ok()?;
            let Some(at) = answer["at"].as_str().and_then(seconds) else {
                continue;
            };
            let counts = kept
                .days
                .entry((at + zone).div_euclid(crate::board::DAY))
                .or_default();
            for (n, name) in ["input", "output", "cache_read", "cache_write", "tool_uses"]
                .into_iter()
                .enumerate()
            {
                match answer[name].as_i64() {
                    Some(count) => counts[n] += count,
                    None => counts[5] += 1,
                }
            }
        }
        Some(kept)
    }
}

/// The token counts which `recorders/usage.py` keeps, `~/.cobaltite/pm/usage`. A file is read again only when it changed.
#[derive(Debug)]
pub struct Usage {
    folder: PathBuf,
    files: Mutex<HashMap<PathBuf, (SystemTime, Arc<Kept>)>>,
}

impl Usage {
    pub fn new(folder: PathBuf) -> Usage {
        Usage {
            folder,
            files: Mutex::default(),
        }
    }

    fn read(&self, zone: i64) -> Vec<Arc<Kept>> {
        let mut files = self.files.lock().unwrap_or_else(PoisonError::into_inner);
        let entries = std::fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten();
        let mut there = HashSet::new();
        for path in entries
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "jsonl"))
        {
            let Ok(at) = path.metadata().and_then(|m| m.modified()) else {
                continue;
            };
            there.insert(path.clone());
            if files.get(&path).is_some_and(|f| f.0 == at) {
                continue;
            }
            let read = std::fs::read_to_string(&path).ok();
            if let Some(kept) = read.and_then(|t| Kept::read(&t, zone)) {
                files.insert(path, (at, Arc::new(kept)));
            }
        }
        files.retain(|path, _| there.contains(path));
        files.values().map(|f| f.1.clone()).collect()
    }
}

/// What was spent on an issue, or by a role.
#[derive(Clone, Copy, Debug, Default)]
struct Share {
    output: f64,
    cache_read: f64,
    tool_uses: f64,
}

impl Share {
    fn add(&mut self, counts: &Counts, parts: usize) {
        let part = |n: usize| counts[n] as f64 / parts as f64;
        self.output += part(1);
        self.cache_read += part(2);
        self.tool_uses += part(4);
    }
}

/// What the machines give to the cost of a day.
#[derive(Clone, Debug, Default)]
pub struct MachineCost {
    today: String,
    limit: f64,
    money: BTreeMap<String, f64>,
    /// Of the day which was asked for and of today: hours of runs by what they belong to.
    hours: BTreeMap<String, BTreeMap<String, f64>>,
}

impl MachineCost {
    pub fn of(machines: &Machines, asked: Option<&str>, now: i64) -> Result<MachineCost> {
        let today = machines.day(now)?;
        let mut hours = BTreeMap::new();
        for day in asked.into_iter().chain([today.as_str()]) {
            let (from, to) = machines.bounds(day)?;
            hours.insert(day.to_owned(), machines.run_hours(from, to, now)?);
        }
        Ok(MachineCost {
            today,
            limit: machines.limit_of_the_day(),
            money: machines.money()?,
            hours,
        })
    }
}

impl Reader {
    /// All issues and deliveries, also those of which only the files know.
    pub fn names(&self) -> Result<Names> {
        let sql = "SELECT id, kind, coalesce(nullif(short, ''), title) AS title FROM item WHERE kind IN ('task', 'delivery')";
        let mut names = HashMap::new();
        for row in query(self.connection(), sql, &[])? {
            let title = (row["kind"] == "task").then(|| text(&row, "title").to_owned());
            names.insert(text(&row, "id").to_owned(), title);
        }
        if self.mirrors()? {
            let unknown = self.facts(None)?.unknown;
            names.extend(unknown.into_keys().map(|id| (id, None)));
        }
        Ok(Names(names))
    }

    fn mirrors(&self) -> Result<bool> {
        let mode = "SELECT text FROM setting WHERE name = 'mode' ORDER BY version DESC LIMIT 1";
        Ok(query(self.connection(), mode, &[])?
            .first()
            .is_some_and(|r| r["text"] == "mirror"))
    }

    /// The head of an answer which is not of the board.
    pub fn head(&self, now: i64) -> Result<Head> {
        let version = "SELECT coalesce(max(version), 0) AS v FROM setting WHERE name = 'workflow'";
        let version = query(self.connection(), version, &[])?;
        Ok(Head {
            change: self.last_change()?,
            mode: if self.mirrors()? { "mirror" } else { "service" }.into(),
            read_at: now,
            workflow: version.first().and_then(|r| r["v"].as_i64()).unwrap_or(0),
            ..Head::default()
        })
    }

    fn day_of(&self, number: i64) -> Result<String> {
        let sql = "SELECT date(?1 * 86400, 'unixepoch') AS day";
        let row = query(self.connection(), sql, &[&number])?.pop();
        Ok(row.map(|r| text(&r, "day").to_owned()).unwrap_or_default())
    }

    /// Machines and agents of a day. `machines` is asked before, so that it is free while the files are read.
    pub fn cost(
        &self,
        asked: Option<&str>,
        usage: &Usage,
        of: &MachineCost,
        now: i64,
    ) -> Result<Cost> {
        let kept = usage.read(self.zone()?);
        let mut output: BTreeMap<i64, i64> = BTreeMap::new();
        for (day, counts) in kept.iter().flat_map(|k| &k.days) {
            *output.entry(*day).or_default() += counts[1];
        }
        let mut days: BTreeMap<String, CostDay> = BTreeMap::new();
        let mut numbers = HashMap::new();
        for (number, output) in output {
            let day = self.day_of(number)?;
            numbers.insert(day.clone(), number);
            days.entry(day).or_default().output = Some(output);
        }
        for (day, usd) in &of.money {
            days.entry(day.clone()).or_default().usd = Some(*usd);
        }
        days.entry(of.today.clone()).or_default();
        days.iter_mut().for_each(|(day, d)| d.day.clone_from(day));
        let day = asked
            .filter(|d| days.contains_key(*d))
            .unwrap_or(&of.today)
            .to_owned();
        let hours = of.hours.get(&day).cloned().unwrap_or_default();

        let mut total = Counts::default();
        let (mut agents, mut pm) = (0, false);
        let mut items: BTreeMap<String, Share> = BTreeMap::new();
        let mut roles: BTreeMap<String, (i64, Share)> = BTreeMap::new();
        let number = numbers.get(&day);
        for one in &kept {
            let Some(counts) = number
                .and_then(|n| one.days.get(n))
                .filter(|c| c.iter().any(|n| *n != 0))
            else {
                continue;
            };
            let role = roles.entry(one.role.clone()).or_default();
            role.0 += 1;
            role.1.add(counts, 1);
            total.iter_mut().zip(counts).for_each(|(t, n)| *t += n);
            if one.role == PM {
                pm = true;
                items.entry(PM.into()).or_default().add(counts, 1);
                continue;
            }
            agents += 1;
            if one.tasks.is_empty() {
                items.entry(String::new()).or_default().add(counts, 1);
            }
            for task in &one.tasks {
                let share = items.entry(task.clone()).or_default();
                share.add(counts, one.tasks.len());
            }
        }

        let all: f64 = hours.values().sum();
        let usd = of.money.get(&day).copied();
        let ids: std::collections::BTreeSet<&String> = items.keys().chain(hours.keys()).collect();
        let names = self.names()?;
        let mut found: Vec<CostItem> = ids
            .into_iter()
            .map(|id| {
                let (share, own) = (items.get(id), hours.get(id).copied());
                let whole = |of: fn(&Share) -> f64| share.map(|s| of(s).round() as i64);
                CostItem {
                    of: names.titled(id),
                    hours: own.map(|h| rounded(h, 2)),
                    usd: usd.zip(own).map(|(usd, h)| rounded(usd * h / all, 3)),
                    output: whole(|s| s.output),
                    cache_read: whole(|s| s.cache_read),
                    tool_uses: whole(|s| s.tool_uses),
                }
            })
            .collect();
        // First what took most of both together.
        let part =
            |value: Option<f64>, all: f64| value.unwrap_or(0.0) / if all > 0.0 { all } else { 1.0 };
        let weight =
            |i: &CostItem| part(i.hours, all) + part(i.output.map(|n| n as f64), total[1] as f64);
        found.sort_by(|a, b| weight(b).total_cmp(&weight(a)));

        let labels = query(self.connection(), "SELECT name, label FROM role", &[])?;
        let label = |id: &str| {
            let row = labels.iter().find(|r| text(r, "name") == id);
            row.map(|r| text(r, "label").to_owned())
        };
        let mut roles: Vec<CostRole> = roles
            .into_iter()
            .map(|(id, (agents, share))| CostRole {
                label: label(&id),
                agents,
                output: share.output as i64,
                cache_read: share.cache_read as i64,
                tool_uses: share.tool_uses as i64,
                id,
            })
            .collect();
        roles.sort_by_key(|r| std::cmp::Reverse(r.output));
        Ok(Cost {
            head: self.head(now)?,
            today: day == of.today,
            day,
            days: days.into_values().collect(),
            limit: of.limit,
            usd,
            hours: (!hours.is_empty()).then(|| rounded(all, 1)),
            agents,
            input: total[0],
            output: total[1],
            cache_read: total[2],
            cache_write: total[3],
            tool_uses: total[4],
            unknown: total[5],
            pm,
            items: found,
            roles,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_run_does() {
        for (command, of_delivery, words) in [
            ("tools/dev/pool-merge.sh b308", false, "整批测试"),
            (
                "COBALTITE_GOLDEN=full cargo test --locked",
                true,
                "整批测试",
            ),
            ("COBALTITE_GOLDEN=full cargo test --locked", false, "测试"),
            (
                "COBALTITE_GOLDEN=full tools/dev/precheck.sh main",
                false,
                "提交前检查",
            ),
            (
                "cargo test -p a --test one --tests --test=two --test one",
                false,
                "测试 one、two",
            ),
            (
                "cargo test --test a --test b --test c",
                false,
                "测试 a、b 等 3 组",
            ),
            (
                "cargo build -p x; cargo test --locked -p cobaltite-java 2>&1 | tail",
                false,
                "测试 cobaltite-java",
            ),
            ("cargo check -p x", false, "检查编译"),
            ("cargo build -p x && ./x", false, "编译并试跑"),
            ("TOKEN=secret bash go.sh", false, "脚本"),
        ] {
            assert_eq!(what(command, of_delivery), words, "{command}");
        }
    }

    #[test]
    fn whose_run_it_is() {
        for (task, name, worktree, id) in [
            (Some("T0001"), "b308", "/w/koopa-rs-b308", "T0001"),
            (None, "b308", "/w/koopa-rs-b308", "B308"),
            (None, "b309trial", "/w/koopa-rs-b309trial/", "b309trial"),
            (None, "koopa-rs", "/w/koopa-rs", "koopa-rs"),
            (None, "seed", "", "seed"),
        ] {
            assert_eq!(owner(task, name, worktree), id);
        }
    }

    #[test]
    fn a_file_which_is_not_whole_gives_nothing() {
        assert!(Kept::read("", 0).is_none());
        assert!(Kept::read("{\"role\":\"x\"}\n{\"at\":", 0).is_none());
    }
}

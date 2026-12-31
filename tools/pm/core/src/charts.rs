//! The charts of the PM, from the task files as each hour of the history of the ledger has them, and as they stand now
//! (DESIGN.md, 7.8). After the switch the service writes and commits these files, so the history goes on.

use crate::board::{Around, DAY, Desk, Line, Whole};
use crate::reports::rounded;
use crate::rows::query;
use crate::work::text;
use crate::{Reader, Result, internal};
use pm_api::board::Category;
use pm_api::charts::*;
use regex::Regex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

/// Before it the ledger has no history.
const SINCE: &str = "2026-12-22 00:00";
/// Before it there were no sprints of a day.
const FIRST_SPRINT: &str = "2027-01-01";
const FIELDS: &str = "^(id|state|estimate_h|progress|priority|sprint):";
/// Seconds for which an answer holds.
const HOLDS: i64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Todo,
    Blocked,
    Doing,
    Review,
    Ready,
    Done,
    Dropped,
}

impl State {
    /// All words which the files had in the course of time.
    fn of(word: &str) -> State {
        match word {
            "merged" | "done" => State::Done,
            "dropped" => State::Dropped,
            "running" | "doing" | "fix" | "returned" => State::Doing,
            "review" => State::Review,
            "blocked" | "waiting" => State::Blocked,
            "ready-to-merge" | "merge-queue" => State::Ready,
            _ => State::Todo, // planned, todo, open
        }
    }

    pub(crate) fn is_over(self) -> bool {
        matches!(self, State::Done | State::Dropped)
    }
}

/// An issue as its file has it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct One {
    pub state: State,
    pub estimate: Option<f64>,
    /// The share of the estimate which is left.
    left: f64,
    pub high: bool,
    /// `2027-01-01`; before there were sprints of a day, a number of a delivery.
    sprint: String,
}

pub(crate) type Issues = HashMap<String, One>;

#[derive(Default)]
struct Kept {
    /// A commit never changes, so each is read once.
    commits: HashMap<String, Arc<Issues>>,
    burn: Option<(i64, Vec<BurnPoint>, WithoutEstimate, Arc<Points>)>,
}

pub(crate) type Points = Vec<(i64, Arc<Issues>)>;

/// The history of the ledger.
pub struct History {
    ledger: PathBuf,
    kept: Mutex<Kept>,
}

fn number(words: &str) -> Option<f64> {
    words.split_whitespace().next()?.parse().ok()
}

fn issues_of(lines: &str, skip: usize) -> Issues {
    let mut heads: BTreeMap<&str, HashMap<&str, &str>> = BTreeMap::new();
    for line in lines.lines() {
        let mut parts = line.splitn(skip + 3, ':').skip(skip);
        let (Some(file), Some(key), Some(value)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let value = value.split('#').next().unwrap_or_default().trim();
        // The first one is of the head, the others are of the text.
        heads.entry(file).or_default().entry(key).or_insert(value);
    }
    let mut found = Issues::new();
    for head in heads.values() {
        let get = |key: &str| head.get(key).copied().unwrap_or_default();
        if !get("id").starts_with('T') {
            continue;
        }
        let state = State::of(get("state").split_whitespace().next().unwrap_or_default());
        let progress = number(get("progress")).unwrap_or(0.0).clamp(0.0, 100.0);
        let one = One {
            state,
            estimate: number(get("estimate_h")),
            left: if state.is_over() {
                0.0
            } else {
                1.0 - progress / 100.0
            },
            high: get("priority") == "high",
            sprint: get("sprint").trim_matches(['"', '\'']).to_owned(),
        };
        found.insert(get("id").to_owned(), one);
    }
    found
}

impl History {
    pub fn new(ledger: PathBuf) -> History {
        History {
            ledger,
            kept: Mutex::default(),
        }
    }

    /// `may_be_empty`: a search which finds nothing ends with 1.
    fn git(&self, words: &[&str], may_be_empty: bool) -> Result<String> {
        let mut git = Command::new("git");
        git.arg("--no-optional-locks").arg("-C").arg(&self.ledger);
        let out = crate::programs::output(git.args(words), b"", Duration::from_secs(60))
            .map_err(internal)?;
        if out.status.success() || may_be_empty && out.status.code() == Some(1) {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
        Err(internal(format!(
            "the history of the ledger: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }

    /// The last commit of each hour, and the files as they are now.
    fn points(&self, kept: &mut Kept, now: i64) -> Result<Points> {
        let since = format!("--since={SINCE}");
        let log = ["log", "main", &since, "--format=%H %ct", "--", "tasks"];
        let mut hours: BTreeMap<i64, (i64, String)> = BTreeMap::new();
        for line in self.git(&log, false)?.lines() {
            if let Some((commit, at)) = line.split_once(' ') {
                let at: i64 = at.parse().map_err(internal)?;
                // The newest stands first.
                hours
                    .entry(at.div_euclid(3600))
                    .or_insert((at, commit.to_owned()));
            }
        }
        let mut points = Points::new();
        for (at, commit) in hours.into_values() {
            let issues = match kept.commits.get(&commit) {
                Some(issues) => issues.clone(),
                None => {
                    let words = ["grep", "-E", "-e", FIELDS, &commit, "--", "tasks"];
                    let issues = Arc::new(issues_of(&self.git(&words, true)?, 1));
                    kept.commits.insert(commit, issues.clone());
                    issues
                }
            };
            points.push((at, issues));
        }
        let words = ["grep", "--untracked", "-E", "-e", FIELDS, "--", "tasks"];
        let present = issues_of(&self.git(&words, true)?, 0);
        points.push((now, Arc::new(present)));
        Ok(points)
    }

    /// Reads what is not read yet: the first time it takes long.
    pub fn warm(&self, now: i64) -> Result<()> {
        self.burn(now).map(drop)
    }

    fn seen(&self, now: i64) -> Result<Arc<Points>> {
        Ok(self.burn(now)?.2)
    }

    #[allow(clippy::type_complexity)]
    fn burn(&self, now: i64) -> Result<(Vec<BurnPoint>, WithoutEstimate, Arc<Points>)> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, burn, without, points)) = &kept.burn
            && (0..HOLDS).contains(&(now - at))
        {
            return Ok((burn.clone(), without.clone(), points.clone()));
        }
        let points = self.points(&mut kept, now)?;
        let (all, high) = (counts(&points, |_| true), counts(&points, |i| i.high));
        let times = points.iter().map(|p| p.0);
        let burn: Vec<BurnPoint> = times
            .zip(all.into_iter().zip(high))
            .map(|(at, (all, high))| BurnPoint { at, all, high })
            .collect();
        let unknown = |high: bool| {
            let last = points.last().into_iter().flat_map(|p| p.1.values());
            last.filter(|i| !i.state.is_over() && i.estimate.is_none() && (i.high || !high))
                .count() as i64
        };
        let without = WithoutEstimate {
            all: unknown(false),
            high: unknown(true),
        };
        let points = Arc::new(points);
        kept.burn = Some((now, burn.clone(), without.clone(), points.clone()));
        Ok((burn, without, points))
    }
}

impl State {
    /// As the answers name it.
    fn name(self) -> &'static str {
        match self {
            State::Todo => "todo",
            State::Blocked => "blocked",
            State::Doing => "doing",
            State::Review => "review",
            State::Ready => "ready",
            State::Done => "done",
            State::Dropped => "dropped",
        }
    }
}

/// What a return speaks of, by words which stand in it: id, label, words. One can speak of several; what none of them finds is told.
const CAUSES: [(&str, &str, &str); 7] = [
    (
        "case",
        "漏了情形",
        r"cases? missed|\bmissed\b|rows? (is |are )?(missing|lacks?)|(missing|lacks?|without) (a |its |the )?rows?|no rows?\b|other places?|not looked at|not named|do(es)? not name|only (looks at|covers|names)",
    ),
    (
        "test",
        "没有测试或没跑",
        r"no tests?\b|without (a |its |own )?tests?|tests? (is |are )?(missing|not run)|not run\b|not reached by|untested|not compiled|needs (the|its|a) .{0,20}\brun|\breds?\b",
    ),
    (
        "claim",
        "说法没有依据",
        r"untrue|not true|false (words?|sentence|statement)|contradict|no page|not (on|in) (the|any) pages?|pages? (says?|tells?|gives?) otherwise|without (a )?(search|page|proof|measurement)|\bclaims?\b|does not (say|hold)|unproven",
    ),
    (
        "wrong",
        "结果错了",
        r"wrong (result|answer|value|output|expectation|data|program)|regress|crash|panic|internal error|\bcorrupt|never ends|endless|loses|(gives|printed|prints) .{0,40}\b(instead|now)\b",
    ),
    (
        "refused",
        "误拒合法程序",
        r"valid .{0,60}(refused|stops?\b)|refus\w+ .{0,40}\bvalid|refus\w+ (is |are )?too wide|certain results? refused",
    ),
    (
        "silent",
        "没有告诉用户",
        r"\bsilent(ly)?\b|not told|untold|nothing (says|tells|is told)|without a word|says nothing|message (is |are )?(untrue|wrong|missing)",
    ),
    (
        "docs",
        "文档没有同步",
        r"\bguide\b|\bzh\b|\bja\b|\bdocs?\b|Affected|compatib|README|inventory",
    ),
];

static PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    let compile = |c: &(&str, &str, &str)| {
        Regex::new(&format!("(?i){}", c.2)).expect("a pattern of this file")
    };
    CAUSES.iter().map(compile).collect()
});

/// So much of an opinion is shown.
const OPINION: usize = 400;
/// With fewer finished issues nothing is said about how long one takes.
const ENOUGH: usize = 5;

impl Reader {
    /// How long each open issue stands in its state, and how long the finished ones of a week took from the begin of the work.
    pub fn ages(&self, history: &History, around: &Around<'_>) -> Result<Ages> {
        let points = history.seen(around.now)?;
        let begin = points.first().map_or(around.now, |p| p.0);
        let end = points.last().map_or(around.now, |p| p.0);
        let mut since: HashMap<&str, (State, i64)> = HashMap::new();
        let mut begun: HashMap<&str, i64> = HashMap::new();
        let mut over: HashMap<&str, i64> = HashMap::new();
        for (at, issues) in points.iter() {
            for (id, issue) in issues.iter() {
                let state = since.entry(id).or_insert((issue.state, *at));
                if state.0 != issue.state {
                    *state = (issue.state, *at);
                }
                match issue.state {
                    State::Doing | State::Review => {
                        begun.entry(id).or_insert(*at);
                        over.remove(id.as_str());
                    }
                    State::Done => {
                        over.entry(id).or_insert(*at);
                    }
                    _ => {}
                }
            }
        }
        let mut took: Vec<f64> = over
            .iter()
            .filter(|(_, at)| end - **at < 7 * DAY)
            .filter_map(|(id, at)| Some(*at - begun.get(id)?).filter(|t| *t > 0))
            .map(|t| t as f64 / 3600.0)
            .collect();
        took.sort_by(f64::total_cmp);
        let half = took.len() / 2;
        let took = (took.len() >= ENOUGH).then(|| Took {
            count: took.len() as i64,
            median: rounded(
                if took.len() % 2 == 1 {
                    took[half]
                } else {
                    (took[half - 1] + took[half]) / 2.0
                },
                1,
            ),
            most: rounded(took[(took.len() * 85 / 100).min(took.len() - 1)], 1),
        });

        let desk = Desk::new(self, around)?;
        let open = desk.issues("i.state NOT IN ('done', 'dropped')", &[])?;
        let lines = desk.lines()?;
        let present = points.last().map(|p| p.1.clone()).unwrap_or_default();
        let mut items = Vec::new();
        for whole in &open {
            let id = whole.id.as_str();
            let Some(issue) = present.get(id).filter(|i| !i.state.is_over()) else {
                continue;
            };
            // The reviews know of work which the file does not say yet.
            let events = || lines.get(id).into_iter().flatten().map(|l| l.at);
            let start = begun
                .get(id)
                .copied()
                .into_iter()
                .chain(events().min())
                .min();
            // The board says in which state an issue is; the history only since when.
            let state = match whole.category {
                _ if whole.flag.is_some() => State::Blocked,
                Category::Todo => State::Todo,
                Category::Doing => State::Doing,
                Category::Review => State::Review,
                _ => State::Ready,
            };
            let at = match (state, since.get(id)) {
                (State::Doing, _) => start,
                (_, Some((before, at))) if *before == state => Some(*at),
                (State::Ready, _) => events().max(),
                (_, seen) => seen.map(|s| s.1),
            };
            let at = at.unwrap_or(end);
            let task = whole
                .tasks
                .iter()
                .find(|t| matches!(t.category, Category::Doing | Category::Review));
            let flag = whole.flag.as_ref().filter(|_| state == State::Blocked);
            items.push(Waiting {
                id: id.to_owned(),
                title: whole.title.clone(),
                high: issue.high,
                state: state.name().into(),
                since: at,
                begun: start,
                at_least: at == begin,
                task: task.map(|t| WaitingTask {
                    id: t.id.clone(),
                    kind: t.kind.label.clone(),
                    state: if t.category == Category::Review {
                        "review"
                    } else {
                        "doing"
                    }
                    .into(),
                    since: t.since,
                    held: t.holder.as_ref().is_some_and(|h| h.alive),
                }),
                reason: flag.and_then(|f| f.reason.clone()),
                waits: flag
                    .map(|f| f.r#for.iter().filter_map(|w| w.item.clone()).collect())
                    .unwrap_or_default(),
            });
        }
        Ok(Ages {
            head: desk.head(&open)?,
            begin,
            items,
            took,
        })
    }

    /// The verdicts of all reviews, and what the returns speak of.
    pub fn returns(&self, around: &Around<'_>) -> Result<Returns> {
        let (head, names) = self.frame(around)?;
        let desk = Desk::new(self, around)?;
        let mut lines: Vec<(String, Line)> = Vec::new();
        for (issue, own) in desk.lines()? {
            lines.extend(own.iter().map(|l| (issue.clone(), l.clone())));
        }
        lines.sort_by(|a, b| (a.1.at, &a.1.step).cmp(&(b.1.at, &b.1.step)));
        let keys: HashMap<String, String> = desk
            .rows("SELECT item, key FROM task", &[])?
            .iter()
            .map(|r| (text(r, "item").to_owned(), text(r, "key").to_owned()))
            .collect();
        // The order of the work, and what it is called.
        let mut order: Vec<(String, String)> = Vec::new();
        for name in [
            "software", "delivery", "audit", "docs", "ops", "tool", "sprint",
        ] {
            for kind in desk.newest(name).into_iter().flat_map(|t| &t.task) {
                if !order.iter().any(|k| k.0 == kind.key) {
                    order.push((kind.key.clone(), kind.label.clone()));
                }
            }
        }
        let place = |key: &str| order.iter().position(|k| k.0 == key).unwrap_or(usize::MAX);
        let mut kinds: BTreeMap<(usize, String), KindVerdicts> = BTreeMap::new();
        let mut days: BTreeMap<String, DayVerdicts> = BTreeMap::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut items: Vec<ReturnItem> = Vec::new();
        let zone = self.zone()?;
        for (issue, line) in &lines {
            if line.verb == "submit" {
                continue;
            }
            let Some(kind) = keys.get(&line.step).cloned() else {
                continue;
            };
            let (passed, returned) = (line.verb == "pass", i64::from(line.verb == "return"));
            let is_first = seen.insert(line.step.clone());
            let (first, reviewed) = (i64::from(is_first && passed), i64::from(is_first));
            let own = kinds
                .entry((place(&kind), kind.clone()))
                .or_insert_with(|| KindVerdicts {
                    label: order
                        .iter()
                        .find(|k| k.0 == kind)
                        .map_or(&kind, |k| &k.1)
                        .clone(),
                    id: kind.clone(),
                    ..KindVerdicts::default()
                });
            own.reviewed += reviewed;
            own.first += first;
            own.returned += returned;
            let day = self.day_of((line.at + zone).div_euclid(DAY))?;
            let own = days.entry(day.clone()).or_insert_with(|| DayVerdicts {
                day,
                ..DayVerdicts::default()
            });
            own.reviewed += reviewed;
            own.first += first;
            own.returned += returned;
            if returned == 0 {
                continue;
            }
            let found = CAUSES.iter().zip(PATTERNS.iter());
            let of = names.titled(issue);
            items.push(ReturnItem {
                at: line.at,
                issue: issue.clone(),
                task: of.issue.as_ref().map(|_| line.step.clone()),
                title: of.title.or(of
                    .issue
                    .map(|id| format!("交付 {}", id.trim_start_matches('B')))),
                kind,
                causes: found
                    .filter(|(_, p)| p.is_match(&line.text))
                    .map(|(c, _)| c.0.to_owned())
                    .collect(),
                text: line.text.chars().take(OPINION).collect(),
            });
        }
        items.reverse();
        let count = |id: &str| {
            items
                .iter()
                .filter(|i| i.causes.iter().any(|c| c == id))
                .count()
        };
        Ok(Returns {
            head,
            begin: lines.first().map(|l| l.1.at),
            kinds: kinds.into_values().collect(),
            days: days.into_values().collect(),
            causes: CAUSES
                .iter()
                .map(|(id, label, _)| Cause {
                    id: (*id).into(),
                    label: (*label).into(),
                    count: count(id) as i64,
                })
                .collect(),
            unnamed: items.iter().filter(|i| i.causes.is_empty()).count() as i64,
            items,
        })
    }
}

/// The words with which the PM says that an issue waits for the user.
const FOR_THE_USER: &str = "等您";

impl Reader {
    /// Estimate and hours worked of the finished issues.
    pub fn estimates(&self, history: &History, around: &Around<'_>) -> Result<Estimates> {
        let points = history.seen(around.now)?;
        let mut over: HashMap<&str, i64> = HashMap::new();
        for (at, issues) in points.iter() {
            for (id, issue) in issues.iter() {
                if issue.state == State::Done {
                    over.entry(id).or_insert(*at);
                } else {
                    over.remove(id.as_str());
                }
            }
        }
        let desk = Desk::new(self, around)?;
        // Minutes from before the service, and what it measured itself.
        let sql = "SELECT i.id, coalesce(nullif(i.short, ''), i.title) AS title, t.role_wanted AS role, t.size, t.estimate_h,
                coalesce(t.imported_min, 0) + coalesce((SELECT sum(s.minutes) FROM session s WHERE s.source <> 'ledger'
                    AND (s.task = i.id OR s.task IN (SELECT id FROM item WHERE parent = i.id AND kind = 'task'))), 0) AS worked
            FROM item i JOIN issue t ON t.item = i.id WHERE i.state = 'done'";
        let mut answer = Estimates {
            head: desk.head(&desk.issues("i.state NOT IN ('done', 'dropped')", &[])?)?,
            begin: points.first().map_or(around.now, |p| p.0),
            ..Estimates::default()
        };
        for row in desk.rows(sql, &[])? {
            let id = text(&row, "id");
            // Only the files know when it was done; one of this minute is not in them yet.
            let Some(over) = over.get(id) else { continue };
            answer.finished += 1;
            let worked = row["worked"].as_f64().unwrap_or(0.0) / 60.0;
            if worked <= 0.0 {
                answer.without_hours += 1;
                continue;
            }
            let Some(estimate) = row["estimate_h"].as_f64().filter(|h| *h > 0.0) else {
                answer.without_estimate += 1;
                continue;
            };
            let word = |name: &str| {
                row[name]
                    .as_str()
                    .filter(|w| !w.is_empty())
                    .map(str::to_owned)
            };
            answer.items.push(Estimated {
                id: id.to_owned(),
                title: word("title"),
                role: word("role")
                    .filter(|r| desk.roles.contains_key(r))
                    .map(|r| desk.role(&r)),
                size: word("size"),
                estimate,
                worked: rounded(worked, 2),
                over: *over,
            });
        }
        answer
            .items
            .sort_by(|a, b| (b.over, &a.id).cmp(&(a.over, &b.id)));
        Ok(answer)
    }

    /// Who is at what, what waits for whom, and where the issues waited longest within a day. `waits`: when test runs were asked for,
    /// and when they began.
    pub fn load(
        &self,
        history: &History,
        waits: &[(i64, Option<i64>)],
        around: &Around<'_>,
    ) -> Result<Load> {
        let now = around.now;
        let since = now - DAY;
        let inside = |from: i64, to: i64| (to.min(now) - from.max(since)).max(0) as f64 / 3600.0;
        let desk = Desk::new(self, around)?;
        let mut stations: BTreeMap<String, (f64, i64)> = ["push", "machine", "user"]
            .map(|s| (s.to_owned(), (0.0, 0)))
            .into();
        let mut add = |station: &str, hours: f64, there: bool| {
            let own = stations.entry(station.to_owned()).or_default();
            own.0 += hours;
            own.1 += i64::from(there);
        };

        // Reviews of every issue, also of one which is over.
        let kinds: HashMap<String, (String, String)> = desk
            .rows(
                "SELECT s.item, s.key, coalesce(t.template, 'delivery') AS template FROM task s JOIN item i ON i.id = s.item LEFT JOIN issue t ON t.item = i.parent",
                &[],
            )?
            .iter()
            .map(|r| {
                let of = (text(r, "template").to_owned(), text(r, "key").to_owned());
                (text(r, "item").to_owned(), of)
            })
            .collect();
        let reviewer = |task: &str| -> Option<String> {
            let (template, key) = kinds.get(task)?;
            desk.newest(template)?.task(key)?.reviewer.first().cloned()
        };
        let mut handed: HashMap<String, i64> = HashMap::new();
        for line in desk.lines()?.values().flatten() {
            if line.verb == "submit" {
                handed.entry(line.step.clone()).or_insert(line.at);
            } else if let Some(from) = handed.remove(&line.step)
                && let Some(role) = reviewer(&line.step)
            {
                add(&format!("review:{role}"), inside(from, line.at), false);
            }
        }

        let mut open = desk.issues("i.state NOT IN ('done', 'dropped')", &[])?;
        let head = desk.head(&open)?;
        open.extend(desk.deliveries(None, now)?);
        let owners: HashMap<String, String> = desk
            .rows(
                "SELECT item, role_wanted FROM issue WHERE role_wanted IS NOT NULL",
                &[],
            )?
            .iter()
            .map(|r| {
                (
                    text(r, "item").to_owned(),
                    text(r, "role_wanted").to_owned(),
                )
            })
            .collect();
        let mut roles: BTreeMap<String, RoleLoad> = BTreeMap::new();
        for whole in &open {
            let Some(template) = desk.newest(&whole.kind) else {
                continue;
            };
            for task in &whole.tasks {
                let refer = || TaskRef {
                    id: task.id.clone(),
                    title: whole.title.clone(),
                    kind: task.kind.label.clone(),
                    since: task.since,
                };
                let of_review = (task.category == Category::Review)
                    .then(|| template.task(&task.kind.id)?.reviewer.first().cloned())
                    .flatten();
                if let Some(role) = &of_review
                    && let Some(from) = handed.get(&task.id)
                {
                    add(&format!("review:{role}"), inside(*from, now), true);
                }
                if let Some(holder) = task.holder.as_ref().filter(|h| h.alive) {
                    let own = roles.entry(holder.role.clone()).or_default();
                    own.at_work.push(refer());
                } else if let Some(role) = of_review {
                    roles.entry(role).or_default().review.push(refer());
                }
            }
            if let Some(flag) = &whole.flag {
                let reason = flag.reason.as_deref().unwrap_or_default();
                if let (true, Some(from)) = (reason.starts_with(FOR_THE_USER), flag.since) {
                    add("user", inside(from, now), true);
                }
                continue;
            }
            let turn = whole
                .tasks
                .iter()
                .find(|t| !matches!(t.category, Category::Done | Category::Out));
            let Some(turn) = turn.filter(|t| {
                t.category != Category::Review
                    && t.holder.as_ref().is_none_or(|h| !h.alive)
                    && whole.kind != "delivery"
            }) else {
                continue;
            };
            let authors = template.task(&turn.kind.id).map(|k| k.author.as_slice());
            let authors = authors.unwrap_or_default();
            // Of several engineers it is the one whom the issue names.
            let single = authors.len() == 1 || matches!(turn.kind.id.as_str(), "study" | "design");
            let owner = owners.get(&whole.id).filter(|o| authors.contains(o));
            let role = if single { authors.first() } else { owner };
            let own = roles.entry(role.cloned().unwrap_or_default()).or_default();
            own.write += 1;
            own.write_high += i64::from(whole.priority.as_deref() == Some("high"));
        }

        let points = history.seen(now)?;
        let mut ready: HashMap<&str, i64> = HashMap::new();
        for (at, issues) in points.iter() {
            for (id, issue) in issues.iter() {
                if issue.state == State::Ready {
                    ready.entry(id).or_insert(*at);
                } else if let Some(from) = ready.remove(id.as_str()) {
                    add("push", inside(from, *at), false);
                }
            }
        }
        ready
            .into_values()
            .for_each(|from| add("push", inside(from, now), true));
        for (asked, began) in waits {
            add(
                "machine",
                inside(*asked, began.unwrap_or(now)),
                began.is_none(),
            );
        }

        let label = |id: &str| match id {
            "push" => "推送".to_owned(),
            "machine" => "测试机".into(),
            "user" => "您的回答".into(),
            _ => desk.role(id.trim_start_matches("review:")).label,
        };
        let mut stations: Vec<Station> = stations
            .into_iter()
            .map(|(id, (hours, now))| Station {
                label: label(&id),
                hours: rounded(hours, 1),
                now,
                id,
            })
            .collect();
        stations.sort_by(|a, b| b.hours.total_cmp(&a.hours).then_with(|| a.id.cmp(&b.id)));
        let mut roles: Vec<RoleLoad> = roles
            .into_iter()
            .map(|(id, mut own)| {
                own.label = if id.is_empty() {
                    "没有定角色".into()
                } else {
                    desk.role(&id).label
                };
                own.id = id;
                own.at_work.sort_by_key(|t| t.since);
                own.review.sort_by_key(|t| t.since);
                own
            })
            .collect();
        // In the order of the work: who studies, designs, writes, tests.
        let order: Vec<String> = ["software", "delivery"]
            .iter()
            .filter_map(|n| desk.newest(n))
            .flat_map(|t| &t.task)
            .flat_map(|k| k.author.iter().chain(&k.reviewer).cloned())
            .collect();
        roles.sort_by_key(|r| {
            let place = order.iter().position(|o| *o == r.id).unwrap_or(usize::MAX);
            (r.id.is_empty(), place)
        });
        Ok(Load {
            head,
            since,
            roles,
            stations,
        })
    }
}

/// The state of an open issue as the screens name it: `ready` has passed everything and waits for the push.
fn state_of(whole: &Whole) -> &'static str {
    match whole.category {
        Category::Todo => "todo",
        Category::Doing => "doing",
        Category::Review => "review",
        Category::Done | Category::Out => "ready",
    }
}

/// The nodes in an order in which each stands behind those before it; else those which wait for one another.
fn in_order(nodes: &BTreeMap<String, Step>) -> std::result::Result<Vec<String>, Vec<String>> {
    fn visit(
        id: &str,
        nodes: &BTreeMap<String, Step>,
        way: &mut Vec<String>,
        done: &mut HashSet<String>,
        order: &mut Vec<String>,
    ) -> std::result::Result<(), Vec<String>> {
        if done.contains(id) {
            return Ok(());
        }
        if let Some(at) = way.iter().position(|w| w == id) {
            return Err(way[at..].to_vec());
        }
        way.push(id.to_owned());
        if let Some(node) = nodes.get(id) {
            for before in node.waits.iter().chain(&node.after) {
                visit(before, nodes, way, done, order)?;
            }
        }
        way.pop();
        done.insert(id.to_owned());
        order.push(id.to_owned());
        Ok(())
    }
    let (mut done, mut order) = (HashSet::new(), Vec::new());
    for id in nodes.keys() {
        visit(id, nodes, &mut Vec::new(), &mut done, &mut order)?;
    }
    Ok(order)
}

/// Less than half a minute is no slack.
const NO_SLACK: f64 = 0.005;

impl Reader {
    /// The critical path: an issue begins when all before it have ended, those for which it waits and those which change the same
    /// files alike.
    pub fn path(&self, history: &History, around: &Around<'_>) -> Result<pm_api::charts::Path> {
        let desk = Desk::new(self, around)?;
        let open = desk.issues("i.state NOT IN ('done', 'dropped')", &[])?;
        let head = desk.head(&open)?;
        let points = history.seen(around.now)?;
        let present = points.last().map(|p| p.1.clone()).unwrap_or_default();
        let known = |id: &str| present.get(id).filter(|i| !i.state.is_over());
        let open: HashMap<&str, (&Whole, &One)> = open
            .iter()
            .filter_map(|w| Some((w.id.as_str(), (w, known(&w.id)?))))
            .collect();
        let mut links: HashMap<String, Vec<(String, bool)>> = HashMap::new();
        for row in desk.rows(
            "SELECT \"from\" AS a, \"to\" AS b, kind FROM issue_link WHERE kind IN ('waits_for', 'after') AND until IS NULL ORDER BY kind DESC, rowid",
            &[],
        )? {
            let own = links.entry(text(&row, "a").to_owned()).or_default();
            let to = text(&row, "b").to_owned();
            // Where both are said, it has to be done before.
            if open.contains_key(to.as_str()) && !own.iter().any(|l| l.0 == to) {
                own.push((to, row["kind"] == "after"));
            }
        }
        let mut nodes: BTreeMap<String, Step> = BTreeMap::new();
        let high = open.iter().filter(|(_, (_, one))| one.high);
        let mut wanted: Vec<String> = high.map(|(id, _)| (*id).to_owned()).collect();
        while let Some(id) = wanted.pop() {
            let Some((whole, one)) = open.get(id.as_str()).filter(|_| !nodes.contains_key(&id))
            else {
                continue;
            };
            let own = links.get(&id).map(Vec::as_slice).unwrap_or_default();
            let of = |soft: bool| -> Vec<String> {
                let mine = own.iter().filter(|l| l.1 == soft);
                mine.map(|l| l.0.clone()).collect()
            };
            wanted.extend(own.iter().map(|l| l.0.clone()));
            let step = Step {
                id: id.clone(),
                title: whole.title.clone(),
                high: one.high,
                state: state_of(whole).into(),
                blocked: whole.flag.is_some(),
                left: one.estimate.unwrap_or(0.0) * one.left,
                without_estimate: one.estimate.is_none(),
                waits: of(false),
                after: of(true),
                ..Step::default()
            };
            nodes.insert(id, step);
        }
        let order = match in_order(&nodes) {
            Ok(order) => order,
            Err(circle) => {
                return Ok(pm_api::charts::Path {
                    head,
                    circle,
                    ..Default::default()
                });
            }
        };
        for id in &order {
            let node = &nodes[id];
            let before = || node.waits.iter().chain(&node.after).map(|d| &nodes[d]);
            let begin = before().map(|d| d.end).fold(0.0, f64::max);
            let level = before().map(|d| d.level + 1).max().unwrap_or(0);
            if let Some(node) = nodes.get_mut(id) {
                (node.begin, node.end, node.level) = (begin, begin + node.left, level);
            }
        }
        let end = nodes.values().map(|n| n.end).fold(0.0, f64::max);
        let mut latest: HashMap<&str, f64> = HashMap::new();
        for id in order.iter().rev() {
            let node = &nodes[id];
            let own = latest.get(id.as_str()).copied().unwrap_or(end);
            for before in node.waits.iter().chain(&node.after) {
                let late = latest.entry(before).or_insert(end);
                *late = late.min(own - node.left);
            }
        }
        let latest: HashMap<String, f64> = latest
            .into_iter()
            .map(|(id, l)| (id.to_owned(), l))
            .collect();
        let left = nodes.values().map(|n| n.left).sum();
        let round = |v: f64| rounded(v, 2) + 0.0;
        let mut items: Vec<Step> = nodes
            .into_values()
            .map(|n| {
                let slack = latest.get(&n.id).copied().unwrap_or(end) - n.end;
                Step {
                    critical: slack < NO_SLACK,
                    slack: round(slack),
                    left: round(n.left),
                    begin: round(n.begin),
                    end: round(n.end),
                    ..n
                }
            })
            .collect();
        items.sort_by(|a, b| {
            let first = a
                .slack
                .total_cmp(&b.slack)
                .then(a.begin.total_cmp(&b.begin));
            first.then_with(|| a.id.cmp(&b.id))
        });
        Ok(pm_api::charts::Path {
            head,
            items,
            hours: Some(round(end)),
            left: round(left),
            circle: Vec::new(),
        })
    }

    /// The tree of `wbs.md`, section 3: subsystem, area, issue, and what was cut from an issue.
    pub fn wbs(&self, history: &History, around: &Around<'_>) -> Result<Wbs> {
        let file = std::fs::read_to_string(around.ledger.join("wbs.md")).unwrap_or_default();
        let (mut groups, of) = tree_of(&file);
        let desk = Desk::new(self, around)?;
        let open = desk.issues("i.state NOT IN ('done', 'dropped')", &[])?;
        let points = history.seen(around.now)?;
        let present = points.last().map(|p| p.1.clone()).unwrap_or_default();
        for (id, group) in &of {
            if let Some(group) = groups.iter_mut().find(|g| g.id == *group) {
                let over = present.get(id).is_some_and(|i| i.state.is_over());
                group.listed += 1;
                group.finished += i64::from(over);
            }
        }
        let parents: HashMap<String, String> = desk
            .rows(
                "SELECT id, parent FROM item WHERE kind = 'issue' AND parent IS NOT NULL",
                &[],
            )?
            .iter()
            .map(|r| {
                // It can be cut from a task of the issue.
                let of = crate::names::owner_of(text(r, "parent"));
                (text(r, "id").to_owned(), of.to_owned())
            })
            .collect();
        let ids: HashSet<&str> = open.iter().map(|w| w.id.as_str()).collect();
        let items = open.iter().filter_map(|whole| {
            let one = present.get(&whole.id)?;
            let tasks = whole.tasks.iter().filter(|t| t.category != Category::Out);
            Some(WbsItem {
                id: whole.id.clone(),
                title: whole.title.clone(),
                group: of.get(&whole.id).cloned(),
                parent: parents
                    .get(&whole.id)
                    .filter(|p| ids.contains(p.as_str()))
                    .cloned(),
                state: state_of(whole).into(),
                blocked: whole.flag.is_some(),
                high: one.high,
                estimate: one.estimate,
                left: one.estimate.map(|h| rounded(h * one.left, 2)),
                tasks: tasks
                    .map(|t| WbsTask {
                        id: t.id.clone(),
                        kind: t.kind.label.clone(),
                        state: t.state.clone(),
                    })
                    .collect(),
            })
        });
        Ok(Wbs {
            head: desk.head(&open)?,
            made: made_at(&file).map(|at| self.utc(at)),
            groups,
            items: items.collect(),
        })
    }
}

/// `2026-12-31 14:06` in the first line.
fn made_at(file: &str) -> Option<&str> {
    static TIME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\d{4}-\d\d-\d\d \d\d:\d\d").expect("a pattern of this file"));
    Some(TIME.find(file.lines().next()?)?.as_str())
}

/// The headings `### D. Execution` and `#### D.3 Files & record I/O` of section 3, and to which of them each issue in a table belongs.
fn tree_of(file: &str) -> (Vec<WbsGroup>, BTreeMap<String, String>) {
    let (mut groups, mut of): (Vec<WbsGroup>, _) = (Vec::new(), BTreeMap::new());
    let part = file
        .lines()
        .skip_while(|l| !l.starts_with("## 3."))
        .skip(1)
        .take_while(|l| !l.starts_with("## "));
    for line in part {
        if let Some(heading) = line.strip_prefix("###") {
            let heading = heading.trim_start_matches('#').trim_start();
            let Some((id, title)) = heading.split_once(' ') else {
                continue;
            };
            let id = id.trim_end_matches('.');
            let mut parts = id.split('.');
            let letter = parts.next().unwrap_or_default();
            let is_letter = letter.len() == 1 && letter.bytes().all(|b| b.is_ascii_uppercase());
            if is_letter && parts.all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
                groups.push(WbsGroup {
                    id: id.to_owned(),
                    title: title.trim().to_owned(),
                    parent: id.rsplit_once('.').map(|p| p.0.to_owned()),
                    ..WbsGroup::default()
                });
            }
        } else if let Some(group) = groups.last()
            && let Some(cell) = line.strip_prefix("| ").and_then(|l| l.split(" |").next())
            && crate::ledger::is_issue(cell)
        {
            of.entry(cell.to_owned())
                .or_insert_with(|| group.id.clone());
        }
    }
    (groups, of)
}

fn counts(points: &Points, take: impl Fn(&One) -> bool) -> Vec<Counts> {
    let count = steps(
        points,
        |i| if take(i) { 1.0 } else { 0.0 },
        |i| if i.state.is_over() { 0.0 } else { 1.0 },
    );
    let size = |i: &One| {
        if take(i) {
            i.estimate.unwrap_or(0.0)
        } else {
            0.0
        }
    };
    let hours = steps(points, size, |i| i.left);
    let states = points.iter().map(|(_, issues)| {
        let mut n = StateCounts::default();
        for issue in issues.values().filter(|i| take(i)) {
            *match issue.state {
                State::Todo | State::Blocked => &mut n.todo,
                State::Doing => &mut n.doing,
                State::Review => &mut n.review,
                State::Ready => &mut n.ready,
                State::Done => &mut n.done,
                State::Dropped => &mut n.dropped,
            } += 1;
        }
        n
    });
    let sums = count.into_iter().zip(hours).zip(states);
    sums.map(|((count, hours), states)| Counts {
        count,
        hours,
        states,
    })
    .collect()
}

/// What was left at each point, and what since the first one was added, done and left out. `size`: what an issue counts, `left`: the
/// share of it which is left. One which gets another size, or comes to count, is added then, with less than nothing when it goes;
/// only its state makes it done or left out.
fn steps(points: &Points, size: impl Fn(&One) -> f64, left: impl Fn(&One) -> f64) -> Vec<Sums> {
    let rest = |i: Option<&One>| i.map_or(0.0, |i| size(i) * left(i));
    let mut found: Vec<Sums> = Vec::new();
    let mut before: Option<&Issues> = None;
    let mut sums = Sums::default();
    for (_, now) in points {
        if let Some(before) = before {
            let ids: HashSet<&String> = now.keys().chain(before.keys()).collect();
            for id in ids {
                let (a, b) = (before.get(id), now.get(id));
                if a == b {
                    continue;
                }
                let (size_a, size_b) = (a.map_or(0.0, &size), b.map_or(0.0, &size));
                let mut grown = if size_a == 0.0 {
                    size_b
                } else if size_b == 0.0 {
                    -rest(a)
                } else {
                    (size_b - size_a) * a.map_or(0.0, &left)
                };
                let mut over = rest(a) + grown - rest(b);
                // Work which was over and is open again is new.
                if over < 0.0 {
                    grown -= over;
                    over = 0.0;
                }
                sums.added += grown;
                if b.is_some_and(|b| b.state == State::Dropped) {
                    sums.dropped += over;
                } else {
                    sums.done += over;
                }
            }
        }
        sums.left = now.values().map(|i| rest(Some(i))).sum();
        let round = |v: f64| rounded(v, 2) + 0.0;
        found.push(Sums {
            left: round(sums.left),
            added: round(sums.added),
            done: round(sums.done),
            dropped: round(sums.dropped),
        });
        before = Some(now);
    }
    found
}

/// `goal:` of the head of `sprints/<day>.md`, or the text below its heading of the goal.
fn goal_of_the_file(ledger: &std::path::Path, id: &str) -> Option<String> {
    let text = std::fs::read_to_string(ledger.join(format!("sprints/{id}.md"))).ok()?;
    let head = text.lines().find_map(|l| l.strip_prefix("goal:"));
    let head = head.map(str::trim).filter(|g| !g.is_empty());
    let below = || {
        let mut lines = text.lines().skip_while(|l| {
            let title = l.trim_start_matches('#').trim_start();
            !l.starts_with('#') || !(title.starts_with("Goal") || title.starts_with("目标"))
        });
        lines.next()?;
        let first = lines.map(str::trim).find(|l| !l.is_empty())?;
        (!first.starts_with('#')).then_some(first)
    };
    Some(head.or_else(below)?.trim_matches('"').to_owned())
}

impl Reader {
    pub fn burn(&self, history: &History, around: &Around<'_>) -> Result<Burn> {
        let (head, _) = self.frame(around)?;
        let (points, without_estimate, seen) = history.burn(around.now)?;
        Ok(Burn {
            head,
            points,
            without_estimate,
            sprint: self.sprint_burn(&seen, around)?,
        })
    }

    /// The sprint of today from 09:00 on, before that hour the one which goes on or comes first. Its issues are those of the
    /// service when it has them, else those whose file names the day.
    fn sprint_burn(&self, points: &Points, around: &Around<'_>) -> Result<SprintBurn> {
        let now = around.now;
        let sql = "WITH t AS (SELECT date(?1, 'unixepoch', 'localtime') AS day, strftime('%H', ?1, 'unixepoch', 'localtime') AS hour),
                d AS (SELECT CASE WHEN hour >= '09' OR day <= ?2 THEN day ELSE date(day, '-1 day') END AS id FROM t)
            SELECT id, unixepoch(id || ' 09:00', 'utc') AS a, unixepoch(date(id, '+1 day') || ' 09:00', 'utc') AS b FROM d";
        let row = query(self.connection(), sql, &[&now, &FIRST_SPRINT])?;
        let row = row.first().ok_or_else(|| internal("no day"))?;
        let id = text(row, "id").to_owned();
        let (begin, end) = (
            row["a"].as_i64().unwrap_or(0),
            row["b"].as_i64().unwrap_or(0),
        );
        let own = query(
            self.connection(),
            "SELECT issue FROM sprint_issue WHERE sprint = ?1 AND chosen <> 'not'",
            &[&id],
        )?;
        let own: HashSet<String> = own.iter().map(|r| text(r, "issue").to_owned()).collect();
        let named = |issues: &Issues| -> HashSet<String> {
            let mine = issues.iter().filter(|i| i.1.sprint == id);
            mine.map(|i| i.0.clone()).collect()
        };
        // It is written a little after the begin.
        let first = points.iter().map(|p| named(&p.1)).find(|m| !m.is_empty());
        let first = first.unwrap_or_default();
        let members = |issues: &Issues| -> HashSet<String> {
            if !own.is_empty() {
                return own.clone();
            }
            let named = named(issues);
            if named.is_empty() {
                first.clone()
            } else {
                named
            }
        };
        let mut found = Vec::new();
        for (n, (at, issues)) in points.iter().enumerate() {
            let next = points.get(n + 1);
            if next.is_some_and(|p| p.0 <= begin) || now < begin {
                continue;
            }
            let ids = members(issues);
            let mine = || ids.iter().filter_map(|id| issues.get(id));
            let hours = mine().map(|i| i.estimate.unwrap_or(0.0) * i.left).sum();
            found.push(SprintPoint {
                at: (*at).max(begin),
                count: mine().filter(|i| !i.state.is_over()).count() as i64,
                hours: rounded(hours, 2),
            });
        }
        let last = points.last().map(|p| p.1.clone()).unwrap_or_default();
        let chosen = if own.is_empty() { named(&last) } else { own };
        let goal = "SELECT goal FROM sprint WHERE item = ?1 AND goal IS NOT NULL";
        let goal = query(self.connection(), goal, &[&id])?
            .first()
            .map(|r| text(r, "goal").to_owned());
        Ok(SprintBurn {
            goal: goal.or_else(|| goal_of_the_file(around.ledger, &id)),
            issues: chosen.len() as i64,
            without_estimate: chosen
                .iter()
                .filter(|id| last.get(*id).is_none_or(|i| i.estimate.is_none()))
                .count() as i64,
            points: found,
            id,
            begin,
            end,
        })
    }
}

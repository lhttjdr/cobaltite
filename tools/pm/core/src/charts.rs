//! The charts of the PM, from the task files as each hour of the history of the ledger has them, and as they stand now
//! (DESIGN.md, 7.8). After the switch the service writes and commits these files, so the history goes on.

use crate::board::{Around, DAY, Desk, Line};
use crate::reports::rounded;
use crate::rows::query;
use crate::work::text;
use crate::{Reader, Result, internal};
use pm_api::board::Category;
use pm_api::charts::*;
use regex::Regex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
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
            let (mut state, mut at) = since.get(id).copied().unwrap_or((issue.state, end));
            if matches!(state, State::Todo | State::Doing | State::Review) {
                if whole.category == Category::Doing {
                    (state, at) = (State::Doing, start.unwrap_or(at));
                } else if whole.not_pushed {
                    (state, at) = (State::Ready, events().max().unwrap_or(at));
                }
            }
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
            lines.extend(own.into_iter().map(|l| (issue.clone(), l)));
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
fn goal_of_the_file(ledger: &Path, id: &str) -> Option<String> {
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

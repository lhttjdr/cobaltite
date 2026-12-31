//! The charts of the PM, from the task files as each hour of the history of the ledger has them, and as they stand now
//! (DESIGN.md, 7.8). After the switch the service writes and commits these files, so the history goes on.

use crate::board::Around;
use crate::rows::query;
use crate::work::text;
use crate::{Reader, Result, internal};
use pm_api::charts::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};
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
        let round = |v: f64| crate::reports::rounded(v, 2) + 0.0;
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
                hours: crate::reports::rounded(hours, 2),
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

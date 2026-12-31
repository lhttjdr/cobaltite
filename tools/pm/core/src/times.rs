//! The page 时间线: what is recorded of the issues in work, and the forecast (DESIGN.md, 9.5).

use crate::board::{Around, Desk, Line, Whole, number};
use crate::names::owner_of;
use crate::templates::Kind;
use crate::work::text;
use crate::{Reader, Result, internal};
use pm_api::board::{Category, TaskRow};
use pm_api::reports::{Bar, Coming, Forecast, Past, PastTask, Times, What};
use std::collections::{BTreeMap, HashMap};

const NETWORK: &str = "network.md";

impl Reader {
    pub fn times(&self, around: &Around<'_>) -> Result<Times> {
        let _moment = self
            .connection()
            .unchecked_transaction()
            .map_err(internal)?;
        let desk = Desk::new(self, around)?;
        let mut open = desk.issues("i.state NOT IN ('done', 'dropped')", &[])?;
        open.extend(desk.deliveries(None, around.now)?);
        let mut lines = desk.lines()?;
        for (id, known) in &desk.facts.unknown {
            lines.insert(id.clone(), known.lines.clone());
        }
        let mut worked: HashMap<String, Vec<Stretch>> = HashMap::new();
        if desk.mirror {
            // The rows of the hours have no place for the kind of work which a line of the files can name.
            for whole in &open {
                let file = self.file_of(&whole.id)?;
                let found = stretches(&file, &desk.roles, &|local| self.utc(local));
                worked.insert(whole.id.clone(), found);
            }
        } else {
            let sql = "SELECT s.task, s.\"from\", s.\"to\", u.role FROM session s JOIN user u ON u.id = s.user WHERE s.\"to\" > s.\"from\" ORDER BY s.\"from\", s.number";
            for row in desk.rows(sql, &[])? {
                let at = text(&row, "task");
                let stretch = Stretch {
                    from: number(&row, "from").unwrap_or(0),
                    to: number(&row, "to").unwrap_or(0),
                    role: text(&row, "role").to_owned(),
                    at: at.to_owned(),
                };
                worked
                    .entry(owner_of(at).to_owned())
                    .or_default()
                    .push(stretch);
            }
        }
        let nothing = (Vec::new(), Vec::new());
        let mut issues: Vec<Past> = open
            .iter()
            .filter_map(|whole| {
                past(
                    &desk,
                    whole,
                    lines.get(&whole.id).unwrap_or(&nothing.0),
                    worked.get(&whole.id).unwrap_or(&nothing.1),
                )
            })
            .collect();
        issues.sort_by(|a, b| {
            (a.over, !a.at_work, a.begin, &a.id).cmp(&(b.over, !b.at_work, b.begin, &b.id))
        });
        let network = std::fs::read_to_string(around.ledger.join(NETWORK)).unwrap_or_default();
        let titles = open.iter().map(|w| (w.id.as_str(), w.title.as_str()));
        let forecast = forecast(&network, &titles.collect(), &|local| self.utc(local));
        Ok(Times {
            head: desk.head(&open)?,
            issues,
            forecast,
        })
    }
}

/// Hours which somebody worked at an issue.
struct Stretch {
    from: i64,
    to: i64,
    role: String,
    /// The task (`T1268-3`), or words of the line which can name its kind.
    at: String,
}

/// The lines under `## Time`: `- 2026-12-31 08:17 → 08:40 java-engineer (code, 23 min)`; the second time can have its day too;
/// without one, a time before the first is of the next day.
fn stretches(
    file: &str,
    roles: &HashMap<String, String>,
    clock: &dyn Fn(&str) -> i64,
) -> Vec<Stretch> {
    let own = file
        .lines()
        .skip_while(|l| l.trim_end() != "## Time")
        .skip(1)
        .take_while(|l| !l.starts_with("## "));
    let line = |line: &str| {
        let (from, rest) = line.strip_prefix("- ")?.split_once(" → ")?;
        let day = from.get(..10)?;
        let (first, rest) = rest.split_once(' ').unwrap_or((rest, ""));
        let has_day = first.len() == 10;
        let (to, words) = if has_day {
            let (time, words) = rest.split_once(' ').unwrap_or((rest, ""));
            (format!("{first} {time}"), words)
        } else {
            (format!("{day} {first}"), rest)
        };
        // `java engineer` stands there too.
        let words = words.replace(" engineer", "-engineer");
        let role = words
            .split(|c: char| !(c.is_ascii_lowercase() || c == '-'))
            .find(|w| w.contains('-') && roles.contains_key(*w))?
            .to_owned();
        let (from, mut to) = (clock(from), clock(&to));
        if !has_day && to > 0 && to < from {
            to += crate::board::DAY;
        }
        (from > 0 && to > from).then_some(Stretch {
            from,
            to,
            role,
            at: words,
        })
    };
    own.filter_map(line).collect()
}

/// Reviews are the time between a hand-over and its verdict. Of the work the ledger tells who worked at the issue, and when: it
/// goes to the task which the line names, else to the first which this role writes and which had not passed before. The time of a
/// reviewer is in the reviews.
fn past(desk: &Desk<'_>, whole: &Whole, lines: &[Line], worked: &[Stretch]) -> Option<Past> {
    let template = desk.newest(&whole.kind)?;
    let definition = |task: &TaskRow| -> Option<&Kind> { template.task(&task.kind.id) };
    let tasks: Vec<&TaskRow> = whole
        .tasks
        .iter()
        .filter(|t| t.category != Category::Out)
        .collect();
    let own =
        |task: &TaskRow| -> Vec<&Line> { lines.iter().filter(|l| l.step == task.id).collect() };
    let last_pass = |task: &TaskRow| {
        let passes = own(task).into_iter().filter(|l| l.verb == "pass");
        passes.map(|l| l.at).max()
    };
    let mut bars: BTreeMap<&str, Vec<Bar>> = BTreeMap::new();
    for one in worked {
        let role = &one.role;
        if template.task.iter().any(|s| s.reviewer.contains(role)) {
            continue;
        }
        let writes = |t: &&&TaskRow| definition(t).is_some_and(|s| s.author.contains(role));
        let mine: Vec<&&TaskRow> = tasks.iter().filter(writes).collect();
        let named = |t: &TaskRow| {
            let mut words = one.at.split(|c: char| !c.is_ascii_alphanumeric());
            words.any(|w| w == t.kind.id)
        };
        let open = |t: &TaskRow| last_pass(t).is_none_or(|at| at >= one.from);
        let task = tasks
            .iter()
            .find(|t| t.id == one.at)
            .or_else(|| mine.iter().find(|t| named(t)).copied())
            .or_else(|| mine.iter().find(|t| open(t)).copied())
            .or_else(|| mine.first().copied());
        if let Some(task) = task {
            bars.entry(&task.id).or_default().push(Bar {
                what: What::Work,
                from: one.from,
                to: Some(one.to),
            });
        }
    }
    let mut found = Vec::new();
    for task in tasks {
        let mut bars = bars.remove(task.id.as_str()).unwrap_or_default();
        let own = own(task);
        let mut handed = None;
        for line in &own {
            if line.verb == "submit" {
                handed = handed.or(Some(line.at));
            } else if let Some(from) = handed.take() {
                bars.push(Bar {
                    what: What::Review,
                    from,
                    to: Some(line.at),
                });
            }
        }
        match (task.category, handed, task.since) {
            (Category::Review, Some(from), _) => bars.push(Bar {
                what: What::Review,
                from,
                to: None,
            }),
            // Of a delivery the machines work, and no agent has to be there.
            (Category::Doing, _, Some(from))
                if whole.kind == "delivery" || task.holder.as_ref().is_some_and(|h| h.alive) =>
            {
                bars.push(Bar {
                    what: What::Work,
                    from,
                    to: None,
                });
            }
            _ => {}
        }
        bars.sort_by_key(|b| b.from);
        let done = task.category == Category::Done;
        found.push(PastTask {
            id: task.id.clone(),
            kind: task.kind.label.clone(),
            state: task.state.clone(),
            bars,
            returns: own
                .iter()
                .filter(|l| l.verb == "return")
                .map(|l| l.at)
                .collect(),
            passed: last_pass(task).or(task.since).filter(|_| done),
        });
    }
    let bars = || found.iter().flat_map(|t| &t.bars);
    let points = || {
        let single = found
            .iter()
            .flat_map(|t| t.returns.iter().copied().chain(t.passed));
        single.chain(bars().map(|b| b.from))
    };
    Some(Past {
        id: whole.id.clone(),
        title: whole.title.clone(),
        state: whole.state.clone(),
        blocked: whole.flag.is_some(),
        at_work: bars().any(|b| b.to.is_none()),
        begin: points().min()?,
        last: points().chain(bars().filter_map(|b| b.to)).max()?,
        over: whole.category == Category::Done,
        tasks: found,
    })
}

/// The tables of `network.md`: hours from the time in its first line on. None: there is no such file, or it has no time.
fn forecast(
    file: &str,
    titles: &HashMap<&str, &str>,
    clock: &dyn Fn(&str) -> i64,
) -> Option<Forecast> {
    let first = file.lines().next()?;
    let at = first.char_indices().find_map(|(n, _)| {
        let time = first.get(n..n + 16)?;
        let form = time.bytes().enumerate().all(|(n, b)| match n {
            4 | 7 => b == b'-',
            10 => b == b' ',
            13 => b == b':',
            _ => b.is_ascii_digit(),
        });
        form.then(|| clock(time))
    })?;
    let mut names: Vec<&str> = Vec::new();
    let mut items: BTreeMap<String, Coming> = BTreeMap::new();
    for line in file.lines() {
        let Some(row) = line.strip_prefix('|') else {
            names.clear();
            continue;
        };
        let cells: Vec<&str> = row
            .trim_end()
            .trim_end_matches('|')
            .split('|')
            .map(|c| c.trim().trim_matches('*'))
            .collect();
        if cells.contains(&"最早开始") {
            names = cells;
            continue;
        }
        let cell = |name: &str| Some(*cells.get(names.iter().position(|n| *n == name)?)?);
        let hours = |name: &str| cell(name)?.split(' ').next()?.parse::<f64>().ok();
        let item = || {
            let id = cells[0].strip_prefix('[')?.split_once(']')?.0;
            Some(Coming {
                id: id.into(),
                title: titles.get(id).copied().or_else(|| cell("名称"))?.into(),
                state: cell("状态")?.into(),
                hours: hours("剩余")?,
                begin: hours("最早开始")?,
                end: hours("最早完成")?,
                slack: hours("余量")?,
                waits: cell("等待")
                    .unwrap_or_default()
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .filter(|w| crate::ledger::is_issue(w))
                    .map(str::to_owned)
                    .collect(),
            })
        };
        if let Some(item) = item() {
            items.insert(item.id.clone(), item);
        }
    }
    let mut items: Vec<Coming> = items.into_values().collect();
    items.sort_by(|a, b| {
        let critical = |i: &Coming| i.slack > 0.0;
        critical(a)
            .cmp(&critical(b))
            .then(a.begin.total_cmp(&b.begin))
            .then(a.end.total_cmp(&b.end))
            .then_with(|| a.id.cmp(&b.id))
    });
    Some(Forecast { at, items })
}

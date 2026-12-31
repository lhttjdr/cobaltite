//! What the page 测试机 shows, and what the machines give to the page 成本.

use super::Machines;
use crate::reports::{Names, owner, rounded, what};
use crate::rows::Fields;
use crate::work::text;
use crate::{Result, bad, internal};
use pm_api::reports::{Machine, MachineDay, Pool, Run, Trouble};
use rusqlite::ToSql;
use std::collections::{BTreeMap, HashMap};

const HOUR: i64 = 3600;
/// So many of the runs which ended are shown.
const RECENT: usize = 30;

fn number(row: &Fields, name: &str) -> Option<i64> {
    row[name].as_i64()
}

fn owner_of(row: &Fields) -> String {
    owner(
        row["task"].as_str(),
        text(row, "name"),
        text(row, "worktree"),
    )
}

fn run_of(row: &Fields, names: &Names) -> Run {
    let id = owner_of(row);
    let of_delivery = id.starts_with('B');
    Run {
        of: names.titled(&id),
        request: text(row, "request").into(),
        what: what(text(row, "command"), of_delivery),
        machine: row["machine"].as_str().map(str::to_owned),
        asked: number(row, "asked").unwrap_or(0),
        began: number(row, "began"),
        ended: number(row, "ended"),
        exit_code: number(row, "exit_code"),
        lost: number(row, "gone").is_some(),
    }
}

impl Machines {
    fn moment(&self, sql: &str, parameters: &[&dyn ToSql]) -> Result<i64> {
        self.db
            .query_row(sql, parameters, |r| r.get(0))
            .map_err(internal)
    }

    /// The day of this moment, `2027-01-01`, by the clock of this machine.
    pub fn day(&self, now: i64) -> Result<String> {
        let sql = "SELECT date(?1, 'unixepoch', 'localtime')";
        self.db
            .query_row(sql, [now], |r| r.get(0))
            .map_err(internal)
    }

    /// When a day begins and ends.
    pub fn bounds(&self, day: &str) -> Result<(i64, i64)> {
        let is_day = "SELECT date(?1) IS ?1 AND length(?1) = 10";
        if self.moment(is_day, &[&day])? == 0 {
            return Err(bad(format!("{day} is no day: 2027-01-01.")));
        }
        Ok((
            self.moment("SELECT unixepoch(?1, 'utc')", &[&day])?,
            self.moment("SELECT unixepoch(date(?1, '+1 day'), 'utc')", &[&day])?,
        ))
    }

    /// USD of the machines on each day of which something was reported.
    pub fn money(&self) -> Result<BTreeMap<String, f64>> {
        let rows = self.rows("SELECT day, usd FROM money", &[])?;
        Ok(rows
            .iter()
            .filter_map(|r| Some((text(r, "day").to_owned(), r["usd"].as_f64()?)))
            .collect())
    }

    /// Hours of the runs between two moments, by what they belong to. One whose end is not known is left out; one which goes on
    /// for more than 4 hours has lost its end.
    pub fn run_hours(&self, from: i64, to: i64, now: i64) -> Result<BTreeMap<String, f64>> {
        let sql = "SELECT task, name, worktree, began, ended, gone FROM test_run WHERE began < ?2 AND (ended > ?1 OR ended IS NULL)";
        let mut found = BTreeMap::new();
        for row in self.rows(sql, &[&from, &to])? {
            let began = number(&row, "began").unwrap_or(to);
            let goes_on = number(&row, "gone").is_none() && now - began < 4 * HOUR;
            let Some(end) = number(&row, "ended").or(goes_on.then_some(now)) else {
                continue;
            };
            let (begin, end) = (began.max(from), end.min(to));
            if end > begin {
                *found.entry(owner_of(&row)).or_insert(0.0) += (end - begin) as f64 / HOUR as f64;
            }
        }
        Ok(found)
    }

    /// When the full tests of each delivery (`B309`) of the last two days began: runs in its own worktree, `koopa-rs-b309`.
    pub fn begun_tests(&self, now: i64) -> Result<BTreeMap<String, Vec<i64>>> {
        let sql = "SELECT name, began FROM test_run WHERE began > ?1 AND name GLOB 'b[0-9]*'
            AND (kind = 'delivery' OR command LIKE '%pool-merge%' OR command LIKE '%COBALTITE_GOLDEN=full%') ORDER BY began";
        let mut found: BTreeMap<String, Vec<i64>> = BTreeMap::new();
        for row in self.rows(sql, &[&(now - 48 * HOUR)])? {
            let (name, began) = (text(&row, "name"), number(&row, "began"));
            if name[1..].bytes().all(|b| b.is_ascii_digit()) {
                found.entry(name.to_uppercase()).or_default().extend(began);
            }
        }
        Ok(found)
    }

    /// When the test runs since a moment were asked for, and when they began; None: it waits.
    pub fn waits(&self, since: i64) -> Result<Vec<(i64, Option<i64>)>> {
        let sql = "SELECT asked, began FROM test_run WHERE began > ?1 OR (began IS NULL AND ended IS NULL AND gone IS NULL)";
        let rows = self.rows(sql, &[&since])?;
        let wait = |r: &Fields| Some((number(r, "asked")?, number(r, "began")));
        Ok(rows.iter().filter_map(wait).collect())
    }

    pub fn limit_of_the_day(&self) -> f64 {
        self.limits.day
    }

    /// The machines of the last report with their runs, what waits, what ended. The head is still empty.
    pub fn pool(&mut self, names: &Names, now: i64) -> Result<Pool> {
        self.look_again(now)?;
        let from = now - 2 * HOUR;
        let (today, _) = self.bounds(&self.day(now)?)?;
        let last = self.last_report();
        let held: HashMap<String, String> = self.reserved().into_iter().collect();
        let mut history: HashMap<String, Vec<(i64, f64)>> = HashMap::new();
        for report in self.reports(from) {
            for sample in report.machines {
                if let Some(load) = sample.load {
                    history
                        .entry(sample.id)
                        .or_default()
                        .push((report.at, load));
                }
            }
        }
        // A run of a machine lasts no longer than the machine; a while before midnight it can have begun.
        let since = today.min(now - HOUR) - 6 * HOUR;
        let sql = "SELECT * FROM test_run WHERE asked > ?1 OR (ended IS NULL AND gone IS NULL) ORDER BY asked";
        let rows = self.rows(sql, &[&since])?;
        let runs: Vec<Run> = rows.iter().map(|r| run_of(r, names)).collect();
        let is_open = |r: &&Run| r.ended.is_none() && !r.lost;

        let samples = last
            .as_ref()
            .map(|r| r.machines.as_slice())
            .unwrap_or_default();
        let machines = samples.iter().map(|m| Machine {
            id: m.id.clone(),
            cores: m.size,
            state: m.state.clone(),
            since: m.since,
            until: m.since + self.limits.life * super::MINUTE,
            answers: m.answers,
            processor: m.processor,
            load: m.load,
            most: 3 * m.size,
            places: self.limits.size(m.size).places,
            memory_free_gb: m.memory_free_gb,
            disk_percent: m.disk_percent,
            held: held.get(&m.id).cloned(),
            runs: runs
                .iter()
                .filter(is_open)
                .filter(|r| r.began.is_some() && r.machine.as_ref() == Some(&m.id))
                .cloned()
                .collect(),
            history: history.remove(&m.id).unwrap_or_default(),
        });
        let machines = machines.collect();

        let mut days: Vec<MachineDay> = Vec::new();
        for run in &runs {
            let end = run.ended.or((!run.lost).then_some(now));
            let (Some(machine), Some(began), Some(end)) = (&run.machine, run.began, end) else {
                continue;
            };
            if end <= today {
                continue;
            }
            let hours = (end - began.max(today)) as f64 / HOUR as f64;
            match days.iter_mut().find(|d| d.machine == *machine) {
                Some(day) => {
                    day.runs += 1;
                    day.hours += hours;
                }
                None => days.push(MachineDay {
                    machine: machine.clone(),
                    runs: 1,
                    hours,
                }),
            }
        }
        days.sort_by(|a, b| b.hours.total_cmp(&a.hours));
        days.iter_mut().for_each(|d| d.hours = rounded(d.hours, 2));

        let mut recent: Vec<Run> = runs
            .iter()
            .filter(|r| r.began.is_some() && r.ended.is_some_and(|at| at > now - HOUR))
            .cloned()
            .collect();
        recent.sort_by_key(|r| std::cmp::Reverse(r.ended));
        let ended = recent.len() as i64;
        recent.truncate(RECENT);
        let problems =
            "SELECT number, kind, of, since FROM problem WHERE over IS NULL ORDER BY since, number";
        Ok(Pool {
            reported: last.as_ref().map(|r| r.at),
            from,
            spent: last
                .as_ref()
                .filter(|r| r.at >= today)
                .and_then(|r| r.spent),
            limit: self.limits.day,
            most: self.limits.most as i64,
            hours: self.limits.life as f64 / 60.0,
            machines,
            queue: runs
                .iter()
                .filter(is_open)
                .filter(|r| r.began.is_none())
                .cloned()
                .collect(),
            problems: self
                .rows(problems, &[])?
                .iter()
                .map(|r| Trouble {
                    number: number(r, "number").unwrap_or(0),
                    kind: text(r, "kind").into(),
                    of: text(r, "of").into(),
                    since: number(r, "since").unwrap_or(0),
                })
                .collect(),
            recent,
            ended,
            today: days,
            ..Pool::default()
        })
    }
}

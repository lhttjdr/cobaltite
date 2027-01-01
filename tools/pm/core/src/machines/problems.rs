//! What is wrong with the machines: each problem with one action and one owner.

use super::choice::{Look, machines};
use super::{DRAIN, MINUTE, Machines, Report, Sample, delivery_of, name_of};
use crate::Result;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};

/// What the other database says.
#[derive(Clone, Debug, Default)]
pub struct Outside {
    /// Deliveries which were pushed or given up: `b307`.
    pub over: Vec<String>,
    /// Task -> who works at it: `T1213`.
    pub users: HashMap<String, String>,
    /// The files rule: no agent works here, and the PM has every problem.
    pub mirror: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub kind: &'static str,
    /// The machine, or what else it is about.
    pub of: String,
    pub owner: String,
    pub words: String,
    /// A command, where there is one.
    pub action: String,
}

const DISPATCHER: &str = "dispatcher";
const PM: &str = "pm";
const PROPOSE: &str = "pm machine propose up 32";

fn problem(
    kind: &'static str,
    of: &str,
    owner: &str,
    words: String,
    action: impl Into<String>,
) -> Problem {
    Problem {
        kind,
        of: of.into(),
        owner: owner.into(),
        words,
        action: action.into(),
    }
}

fn minutes(seconds: i64) -> i64 {
    seconds / MINUTE
}

/// Since when something is so of a machine, in each report from then on; None when it is not so now.
fn since(reports: &[Report], id: &str, so: impl Fn(&Sample) -> bool) -> Option<i64> {
    let mut found = None;
    for report in reports.iter().rev() {
        match report.machines.iter().find(|m| m.id == id) {
            Some(m) if so(m) => found = Some(report.at),
            _ => break,
        }
    }
    found
}

impl Machines {
    pub(super) fn conditions(&self, outside: &Outside, now: i64) -> Result<Vec<Problem>> {
        let l = &self.limits;
        let last = self.last_report();
        // While the service was away nothing could be reported.
        let age = now - last.as_ref().map_or(0, |r| r.at).max(self.started);
        let Some(last) = last.filter(|_| age <= l.report_gone * MINUTE) else {
            let gone = age > l.report_gone * MINUTE;
            let words = format!(
                "no report of the machines for {} minutes: nobody knows how full they are",
                minutes(age)
            );
            let restart = "systemctl --user restart pm-pool-report";
            return Ok(gone
                .then(|| problem("reporter", "", DISPATCHER, words, restart))
                .into_iter()
                .collect());
        };
        let reports = self.reports(now - (l.idle + 5) * MINUTE);
        let look = self.look(last, now)?;
        let mut found = self.of_machines(&look, &reports, outside);
        let starting = look.report.machines.iter().any(|m| self.starting(m, now));
        if !starting {
            found.extend(self.of_requests(&look, outside)?);
        }
        found.extend(self.of_holds(&look)?);
        if let Some(spent) = look.report.spent {
            let still = self.still_to_come(&look.report, now);
            if spent + still >= l.day {
                let words = format!(
                    "{spent:.1} USD spent, and {still:.1} more until the hours of all machines are over: the limit of the day is {:.0}",
                    l.day
                );
                found.push(problem(
                    "money",
                    "",
                    PM,
                    words,
                    "end the machine which is used least",
                ));
            }
        }
        Ok(found)
    }

    /// USD which the machines up now will cost until their hours are over.
    fn still_to_come(&self, report: &Report, now: i64) -> f64 {
        let cost =
            |m: &Sample| self.left(m, now).max(0) as f64 / 3600.0 * self.limits.size(m.size).usd;
        report.machines.iter().map(cost).sum()
    }

    fn of_machines(&self, look: &Look, reports: &[Report], outside: &Outside) -> Vec<Problem> {
        let (l, now) = (&self.limits, look.now);
        let mut found = Vec::new();
        let up: Vec<_> = look
            .report
            .machines
            .iter()
            .filter(|m| !self.starting(m, now))
            .collect();
        let silent: Vec<_> = up.iter().filter(|m| !m.answers).collect();
        if silent.len() >= 2 || silent.len() == 1 && up.len() == 1 {
            let words = format!(
                "{} of {} silent in the same report: the machines are not known to be ill",
                machines(silent.len()),
                up.len()
            );
            found.push(problem(
                "network",
                "",
                DISPATCHER,
                words,
                "look at the connection from here",
            ));
        } else if let Some(m) = silent.first() {
            let quiet = since(reports, &m.id, |m| !m.answers).unwrap_or(now);
            if now - quiet >= l.report_gone * MINUTE && m.banner == Some(false) {
                let words = format!(
                    "{} has not answered for {} minutes, and its ssh port says nothing; the others answer",
                    m.id,
                    minutes(now - quiet)
                );
                found.push(problem(
                    "silent",
                    &m.id,
                    PM,
                    words,
                    format!("pm machine drain {}", m.id),
                ));
            }
        }
        for m in &up {
            let id = m.id.as_str();
            let low = |m: &Sample| {
                m.disk_percent.is_some_and(|p| p >= l.disk_full)
                    || m.disk_free_gb.is_some_and(|f| f < l.disk_low_gb)
            };
            let tidied = |m: &Sample| m.disk_percent.is_some_and(|p| p >= l.disk_tidy) || low(m);
            if low(m)
                && !look.drained(id)
                && since(reports, id, tidied).is_some_and(|t| now - t >= 3 * MINUTE)
            {
                let words = format!(
                    "{id} has {:.0} GB of disk free ({:.0} % full), also after it was tidied",
                    m.disk_free_gb.unwrap_or(0.0),
                    m.disk_percent.unwrap_or(0.0)
                );
                found.push(problem(
                    "disk",
                    id,
                    DISPATCHER,
                    words,
                    format!("pm machine drain {id}"),
                ));
            }
            if let Some(free) = m
                .memory_free_gb
                .filter(|f| *f < l.memory_low_gb && !look.drained(id))
            {
                let words = format!("{id} has only {free:.1} GB of memory free");
                found.push(problem(
                    "memory",
                    id,
                    DISPATCHER,
                    words,
                    format!("pm machine drain {id}"),
                ));
            }
            for stuck in &m.stuck {
                let (worktree, program) = stuck.split_once(' ').unwrap_or(("", stuck));
                let task: String = worktree
                    .chars()
                    .skip(1)
                    .take_while(char::is_ascii_digit)
                    .collect();
                let owner = outside
                    .users
                    .get(&format!("T{task}"))
                    .map_or(PM, String::as_str);
                let words = format!(
                    "{id}: {program} of {worktree} is busy for more than 12 minutes without a pause: an endless loop?"
                );
                found.push(problem(
                    "stuck",
                    &format!("{id} {stuck}"),
                    owner,
                    words,
                    "look at it, and end the run if it is one",
                ));
            }
            let quiet = |m: &Sample| m.processor.is_some_and(|p| p < l.idle_processor);
            let used = look.on.contains_key(id)
                || look.tests.contains(id)
                || look.held_for(id).is_some()
                || !self.waiting.is_empty();
            if !used && since(reports, id, quiet).is_some_and(|t| now - t >= l.idle * MINUTE) {
                let words = format!(
                    "{id} does nothing for {} minutes, and nothing waits",
                    l.idle
                );
                found.push(problem(
                    "idle",
                    id,
                    PM,
                    words,
                    format!("~/.cobaltite/ec2/pool.sh down {id}"),
                ));
            }
        }
        found
    }

    /// What asks for one more machine. Not while one is starting.
    fn of_requests(&self, look: &Look, outside: &Outside) -> Result<Vec<Problem>> {
        let (l, now) = (&self.limits, look.now);
        let mut found = Vec::new();
        let waiting: Vec<_> = self
            .waiting
            .values()
            .filter(|w| w.given.is_none())
            .collect();
        let long = waiting.iter().filter(|w| {
            let most = if delivery_of(name_of(&w.ask.worktree)).is_some() {
                l.long_wait_delivery
            } else {
                l.long_wait
            };
            now - w.since >= most * MINUTE
        });
        let long: Vec<_> = long.collect();
        if let Some(first) = long.iter().min_by_key(|w| w.since)
            && let Err(why) = self.pick(look, first)
        {
            let words = format!(
                "{} waits for {} minutes, {} in all: {why}",
                name_of(&first.ask.worktree),
                minutes(now - first.since),
                waiting.len()
            );
            found.push(problem("long_wait", "", DISPATCHER, words, PROPOSE));
        }
        for m in &look.report.machines {
            let left = self.left(m, now);
            if (0..=l.near_end * MINUTE).contains(&left)
                && (look.held_for(&m.id).is_some() || !waiting.is_empty())
            {
                let what = look
                    .held_for(&m.id)
                    .map_or("requests wait".into(), |h| format!("it is held for {h}"));
                let words = format!("{} ends in {} minutes, and {what}", m.id, minutes(left));
                found.push(problem("near_end", &m.id, DISPATCHER, words, PROPOSE));
            }
        }
        // Each delivery which asked for a run a short while ago has a machine of its own.
        for name in self.asking(l.held_free * MINUTE, now)? {
            let held = look
                .reserved
                .iter()
                .any(|(_, n)| n != DRAIN && delivery_of(n) == Some(&name));
            let asked = self.asked_last(&name)?;
            let freed = self.freed.get(&name).is_some_and(|t| *t >= asked);
            if held || freed || !look.tests.is_empty() || outside.over.contains(&name) {
                continue;
            }
            // It is held for hours: the one with the most time left. Not one which ends soon, and not a full one: the delivery
            // would wait there.
            let full = |m: &Sample| self.full(m, look.on.get(&m.id).copied().unwrap_or(0));
            let free = look.report.machines.iter().filter(|m| {
                m.answers
                    && !look.drained(&m.id)
                    && look.held_for(&m.id).is_none()
                    && self.left(m, now) > l.near_end * MINUTE
                    && full(m) < 1.0
            });
            let best = free.min_by(|a, b| {
                let time = self.left(b, now).cmp(&self.left(a, now));
                time.then(full(a).total_cmp(&full(b)))
            });
            let action = best.map_or(PROPOSE.into(), |m| {
                format!("pm machine hold {} {name}", m.id)
            });
            found.push(problem(
                "delivery",
                &name,
                DISPATCHER,
                format!("{name} asks for runs and has no machine of its own"),
                action,
            ));
        }
        Ok(found)
    }

    fn of_holds(&self, look: &Look) -> Result<Vec<Problem>> {
        let mut found = Vec::new();
        for (machine, name) in look.reserved.iter().filter(|r| r.1 != DRAIN) {
            let idle = self.held_idle(look, machine, name)?;
            if idle >= self.limits.held_idle * MINUTE {
                let words = format!(
                    "{machine} is held for {name}, which asked for nothing for {} minutes: it is freed after {}",
                    minutes(idle),
                    self.limits.held_free
                );
                found.push(problem(
                    "held_idle",
                    machine,
                    DISPATCHER,
                    words,
                    format!("pm machine free {machine}"),
                ));
            }
        }
        Ok(found)
    }

    /// Deliveries which waited or asked in the last while.
    fn asking(&self, seconds: i64, now: i64) -> Result<BTreeSet<String>> {
        let rows = self.rows(
            "SELECT DISTINCT name FROM test_run WHERE asked > ?1",
            &[&(now - seconds)],
        )?;
        let asked = rows.iter().filter_map(|r| r["name"].as_str());
        let waiting = self.waiting.values().map(|w| name_of(&w.ask.worktree));
        Ok(asked
            .chain(waiting)
            .filter_map(delivery_of)
            .map(str::to_owned)
            .collect())
    }

    fn asked_last(&self, name: &str) -> Result<i64> {
        let sql = "SELECT max(asked) AS at FROM test_run WHERE name LIKE ?1 || '%'";
        let asked = self
            .rows(sql, &[&name])?
            .pop()
            .and_then(|r| r["at"].as_i64())
            .unwrap_or(0);
        let waiting = self
            .waiting
            .values()
            .filter(|w| name_of(&w.ask.worktree).starts_with(name));
        Ok(waiting.map(|w| w.since).max().unwrap_or(0).max(asked))
    }

    /// Seconds in which a delivery asked for nothing and nothing of it ran on the machine which is held for it.
    fn held_idle(&self, look: &Look, machine: &str, name: &str) -> Result<i64> {
        let of_it = |n: &str| n.starts_with(name);
        let runs = look.runs.iter().any(|r| {
            of_it(&r.name) && (r.began.is_none() || r.machine.as_deref() == Some(machine))
        });
        if runs
            || look.tests.contains(machine)
            || self
                .waiting
                .values()
                .any(|w| of_it(name_of(&w.ask.worktree)))
        {
            return Ok(0);
        }
        let sql = "SELECT max(coalesce(ended, gone)) AS at FROM test_run WHERE name LIKE ?1 || '%' AND machine = ?2";
        let ended = self
            .rows(sql, &[&name, &machine])?
            .pop()
            .and_then(|r| r["at"].as_i64())
            .unwrap_or(0);
        let held = self
            .held_since
            .get(&(machine.to_owned(), name.to_owned()))
            .copied()
            .unwrap_or(look.now);
        Ok(look.now - held.max(self.asked_last(name)?).max(ended))
    }

    /// Machines to be freed now, with the reason: the delivery is over, or does not use it.
    pub fn to_free(&self, outside: &Outside, now: i64) -> Result<Vec<(String, String)>> {
        let mut found = Vec::new();
        let report = self.last_report().unwrap_or(Report {
            at: now,
            spent: None,
            spent_day: None,
            machines: Vec::new(),
        });
        let look = self.look(report, now)?;
        for (machine, name) in look.reserved.iter().filter(|r| r.1 != DRAIN) {
            if delivery_of(name).is_some_and(|d| outside.over.iter().any(|o| o == d)) {
                found.push((machine.clone(), format!("{name} is pushed or given up")));
            } else if self.held_idle(&look, machine, name)? >= self.limits.held_free * MINUTE {
                found.push((
                    machine.clone(),
                    format!(
                        "{name} asked for nothing for {} minutes",
                        self.limits.held_free
                    ),
                ));
            }
        }
        Ok(found)
    }

    /// Looks what is wrong now, and keeps when each problem began and ended.
    pub fn look_for_problems(&mut self, outside: &Outside, now: i64) -> Result<()> {
        self.look_again(now)?;
        let mut found = self.conditions(outside, now)?;
        for p in found.iter_mut().filter(|_| outside.mirror) {
            p.owner = PM.into();
        }
        for row in self.standing()? {
            let same = |p: &Problem| row["kind"] == p.kind && row["of"] == json!(p.of);
            if !found.iter().any(same) {
                self.write(
                    "UPDATE problem SET over = ?2 WHERE number = ?1",
                    &[&row["number"].as_i64(), &now],
                )?;
                self.number += 1;
            }
        }
        for p in &found {
            // One which comes back soon is the same.
            let sql = "SELECT * FROM problem WHERE kind = ?1 AND of = ?2 AND (over IS NULL OR over > ?3) ORDER BY number DESC LIMIT 1";
            let old = self
                .rows(sql, &[&p.kind, &p.of, &(now - 10 * MINUTE)])?
                .pop();
            let Some(old) = old else {
                let sql = "INSERT INTO problem (kind, of, owner, since, words, action) VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
                self.write(sql, &[&p.kind, &p.of, &p.owner, &now, &p.words, &p.action])?;
                self.number += 1;
                continue;
            };
            let tried = old["taken_at"]
                .as_i64()
                .is_some_and(|t| now - t >= self.limits.to_the_pm * MINUTE);
            let owner = if tried { PM } else { &p.owner };
            let sql = "UPDATE problem SET over = NULL, owner = ?2, words = ?3, action = ?4 WHERE number = ?1";
            self.write(sql, &[&old["number"].as_i64(), &owner, &p.words, &p.action])?;
            self.number += i64::from(!old["over"].is_null() || old["owner"] != json!(owner));
        }
        Ok(())
    }

    pub(super) fn standing(&self) -> Result<Vec<Value>> {
        let rows = self.rows(
            "SELECT * FROM problem WHERE over IS NULL ORDER BY number",
            &[],
        )?;
        Ok(rows.into_iter().map(Value::Object).collect())
    }

    /// Those which wait for somebody: not taken up, or taken up and still there after a while.
    pub fn problems(&mut self, owner: Option<&str>, now: i64) -> Result<Vec<Value>> {
        if owner == Some(DISPATCHER) {
            self.watched = Some(now);
        }
        let mut found = self.standing()?;
        let late = |p: &Value| {
            p["taken_at"]
                .as_i64()
                .is_some_and(|t| now - t >= self.limits.to_the_pm * MINUTE)
        };
        found.retain(|p| {
            owner.is_none_or(|o| p["owner"] == json!(o)) && (p["taken_at"].is_null() || late(p))
        });
        Ok(found)
    }

    /// Somebody does something about it: nobody else is woken.
    pub fn take(&mut self, number: i64, user: &str, now: i64) -> Result<()> {
        self.write(
            "UPDATE problem SET taken_by = ?2, taken_at = ?3 WHERE number = ?1",
            &[&number, &user, &now],
        )?;
        self.number += 1;
        Ok(())
    }

    /// Does this problem stand?
    pub fn stands(&self, number: i64) -> Result<bool> {
        Ok(self.standing()?.iter().any(|p| p["number"] == number))
    }

    /// Seconds since the dispatcher asked for its problems.
    pub fn unwatched(&self, now: i64) -> i64 {
        now - self.watched.unwrap_or(self.started)
    }

    /// Is one more machine of this size within the limits? In words, for the PM.
    pub fn one_more(&self, cores: i64, now: i64) -> String {
        let Some(report) = self.last_report() else {
            return "the machines are not known".into();
        };
        let (l, up) = (&self.limits, report.machines.len());
        let price = l.size(cores).usd * l.life as f64 / 60.0;
        let still = self.still_to_come(&report, now);
        let mut words = vec![format!("{} of {} up", machines(up), l.most)];
        let Some(spent) = report.spent else {
            words.push("what the day has cost is not known".into());
            return words.join("; ");
        };
        let sum = spent + still + price;
        words.push(format!("{spent:.1} spent + {still:.1} still to come + {price:.1} for this one = {sum:.1} of {:.0} USD", l.day));
        let over = up >= l.most || sum > l.day;
        words.push(
            if over {
                "BEYOND THE LIMITS: ask the user"
            } else {
                "within the limits"
            }
            .into(),
        );
        words.join("; ")
    }
}

//! The pages 测试机, 成本 and 时间线 (DESIGN.md, 6.4, 9.5, 9.9, 9.10). It is 15:00 of 2026-12-31 here, by the clock of the machine.

mod support;

use pm_api::reports::{Bar, Cost, Pool, Run, Times, What};
use pm_api::{Mode, Request};
use pm_core::board::{Around, Epics};
use pm_core::machines::{Folders, Limits, Machines, Report, Sample};
use pm_core::reports::{MachineCost, Usage};
use pm_core::{Agents, Config, Places, Store};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use support::*;

const MIN: i64 = 60;
const HEAD: &str = "| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n";

/// A ledger of files which a service follows, with a database of the machines and the counts of the agents.
struct World {
    test: Test,
    agents: Agents,
    epics: Epics,
    repository: PathBuf,
    machines: Machines,
    usage: Usage,
    now: i64,
    files: i64,
}

fn file(id: &str, head: &str, time: &str) -> (String, String) {
    let text = format!(
        "---\nid: {id}\ntitle: Title of {id}\nshort: 标题 {id}\n{head}depends: []\nclaims: []\n---\n\n## Brief\n\nDo it.\n\n## Time\n\n{time}"
    );
    (format!("tasks/{id}-a.md"), text)
}

impl World {
    fn new(files: &[(String, String)], gates: &[&str]) -> World {
        let mut test = Test::new();
        let folder = test.folder.path().to_owned();
        let repository = folder.join("repository");
        let ledger = repository.join(".claude/ledger");
        for name in ["tasks/done", "selfcheck", "it"] {
            std::fs::create_dir_all(ledger.join(name)).unwrap();
        }
        for name in ["spool", "usage"] {
            std::fs::create_dir_all(folder.join(name)).unwrap();
        }
        for (path, text) in files {
            std::fs::write(ledger.join(path), text).unwrap();
        }
        let line = |l: &&str| format!("2026-12-31 {}\n", l.replace(' ', "\t"));
        let lines: String = gates.iter().map(line).collect();
        let head = "time\ttask\tverb\tgate\twho\twhat\tback to\n";
        for (name, text) in [
            ("gates.tsv", format!("{head}{lines}")),
            ("returns.tsv", "batch\ttask\tfirst review\tcause\n".into()),
            ("scores.tsv", "task\tC\tM\tR\tG\tU\tground\n".into()),
            ("batches.tsv", "task\tbatch\tground\n".into()),
        ] {
            std::fs::write(ledger.join(name), text).unwrap();
        }
        for words in [&["init", "-q"][..], &["add", "-A"], &["commit", "-qm", "a"]] {
            let who = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
            let mut git = std::process::Command::new("git");
            git.arg("-C").arg(&repository).args(who).args(words);
            assert!(git.status().unwrap().success(), "{words:?}");
        }
        let now = local(&test, "2026-12-31 15:00");
        test.now.store(now, Ordering::SeqCst);
        let (clock, agents) = (test.now.clone(), Agents(folder.join("projects")));
        let config = Config {
            places: Places {
                files: Default::default(),
                ledger,
                repository: repository.clone(),
                programs: folder.join("checks"),
            },
            agents: agents.clone(),
        };
        let clock = Box::new(move || clock.load(Ordering::SeqCst));
        test.store = Store::open_with_clock(&test.path, clock)
            .unwrap()
            .with(config);
        test.store.mirror().unwrap().unwrap();
        let folders = Folders {
            database: folder.join("machines.db"),
            spool: folder.join("spool"),
            reserved: folder.join("reserved"),
            logs: folder.join("logs"),
        };
        let limits = Limits::parse(include_str!("../../machines.toml")).unwrap();
        // The process 7 is not there any more.
        let machines = Machines::open(folders, limits, now, Box::new(|p| p != 7)).unwrap();
        World {
            usage: Usage::new(folder.join("usage")),
            test,
            agents,
            epics: Epics::default(),
            repository,
            machines,
            now,
            files: 0,
        }
    }

    /// Of so many minutes ago.
    fn report(&mut self, ago: i64, spent: Option<f64>, machines: Vec<Sample>) {
        let at = self.now - ago * MIN;
        let report = Report {
            at,
            spent,
            spent_day: None,
            machines,
        };
        self.machines.report(&report, at).unwrap();
    }

    /// A run of the worktree `koopa-rs-<name>`; what is given stands over the usual. Minutes count from now.
    fn run(
        &mut self,
        name: &str,
        command: &str,
        began: Option<i64>,
        ended: Option<i64>,
        more: Value,
    ) {
        self.files += 1;
        let at = |minute: i64| self.now + minute * MIN;
        let mut run = json!({
            "request": self.files.to_string(), "pid": 1, "kind": "run", "task": null, "worktree": format!("/w/koopa-rs-{name}"), "command": command,
            "machine": began.map(|_| "i-1"), "asked": at(began.unwrap_or(-2)), "began": began.map(at), "ended": ended.map(at), "exit_code": ended.map(|_| 0),
        });
        let more = more.as_object().unwrap().clone();
        run.as_object_mut().unwrap().extend(more);
        let path = self
            .test
            .folder
            .path()
            .join(format!("spool/{}-x.json", self.files));
        std::fs::write(path, run.to_string()).unwrap();
    }

    /// Counts of an agent as `usage.py` keeps them: moment, input, output.
    fn counts(&self, agent: &str, role: &str, tasks: &[&str], answers: &[(&str, Value, i64)]) {
        let mut text = json!({ "agent": agent, "role": role, "tasks": tasks }).to_string();
        for (at, input, output) in answers {
            let sql = "SELECT strftime('%Y-%m-%dT%H:%M:%S.000Z', ?1, 'utc')";
            let reader = self.test.store.reader().unwrap();
            let at: String = reader
                .connection()
                .query_row(sql, [at], |r| r.get(0))
                .unwrap();
            let answer = json!({ "at": at, "id": "x", "model": "m", "input": input, "output": output, "cache_read": 100, "cache_write": 10, "tool_uses": 1 });
            text.push_str(&format!("\n{answer}"));
        }
        let path = self.test.folder.path().join(format!("usage/{agent}.jsonl"));
        std::fs::write(path, text).unwrap();
    }

    fn pool(&mut self) -> Pool {
        // Whether a script is gone is asked of the runs which are known already.
        self.machines.look_again(self.now).unwrap();
        let ledger = self.repository.join(".claude/ledger");
        let reader = self.test.store.reader().unwrap();
        let (head, names) = reader.frame(&self.around(&ledger)).unwrap();
        assert_eq!((head.mode.as_str(), head.read_at), ("mirror", self.now));
        self.machines.pool(&names, self.now).unwrap()
    }

    fn cost(&mut self, day: Option<&str>) -> Cost {
        self.machines.look_again(self.now).unwrap();
        self.machines.look_again(self.now).unwrap();
        let machines = MachineCost::of(&self.machines, day, self.now).unwrap();
        let reader = self.test.store.reader().unwrap();
        let ledger = self.repository.join(".claude/ledger");
        reader
            .cost(day, &self.usage, &machines, &self.around(&ledger))
            .unwrap()
    }

    fn around<'a>(&'a self, ledger: &'a std::path::Path) -> Around<'a> {
        Around {
            agents: &self.agents,
            epics: &self.epics,
            workflow_fault: None,
            roles_fault: None,
            ledger,
            repository: &self.repository,
            tests: Default::default(),
            now: self.now,
        }
    }

    fn times(&self) -> Times {
        let ledger = self.repository.join(".claude/ledger");
        let reader = self.test.store.reader().unwrap();
        reader.times(&self.around(&ledger)).unwrap()
    }
}

fn local(test: &Test, at: &str) -> i64 {
    let reader = test.store.reader().unwrap();
    let sql = "SELECT unixepoch(?1, 'utc')";
    reader
        .connection()
        .query_row(sql, [at], |r| r.get(0))
        .unwrap()
}

fn machine(id: &str, since: i64, load: Option<f64>) -> Sample {
    Sample {
        id: id.into(),
        size: 32,
        state: "running".into(),
        since,
        answers: load.is_some(),
        load,
        processor: load,
        ..Sample::default()
    }
}

fn ids(runs: &[Run]) -> Vec<&str> {
    runs.iter().map(|r| r.of.id.as_str()).collect()
}

/// C20: cost by role reads the role of the loaded roles for an old `general-purpose` record, never 没有指定角色.
#[test]
fn cost_by_role_reads_the_role_of_the_loaded_roles() {
    let mut w = World::new(&[], &[]);
    w.report(1, Some(0.0), vec![]);
    w.counts(
        "a1",
        "general-purpose",
        &[],
        &[("2026-12-31 10:00", json!(1), 20)],
    );
    let cost = w.cost(None);
    let role = cost.roles.iter().find(|r| r.id == "helper").unwrap();
    assert_eq!(role.label.as_deref(), Some("助手"));
    assert!(cost.roles.iter().all(|r| r.id != "general-purpose"));
}

#[test]
fn the_machines_with_their_runs() {
    let mut w = World::new(&[file("T0001", "state: doing\nbatch: 309\n", "")], &[]);
    let since = w.now - 60 * MIN;
    w.report(121, Some(1.0), vec![machine("i-1", since, Some(5.0))]);
    w.report(2, Some(2.0), vec![machine("i-1", since, Some(7.5))]);
    w.report(
        1,
        Some(9.2),
        vec![
            machine("i-1", since, Some(8.0)),
            machine("i-2", since, None),
        ],
    );
    std::fs::write(
        w.test.folder.path().join("reserved"),
        "i-1 b309\ni-2 drain\n",
    )
    .unwrap();
    let secret = "PASSWORD=hunter2 tools/dev/precheck.sh";
    w.run("t0001", secret, Some(-9), None, json!({ "task": "T0001" }));
    w.run(
        "b309",
        "x; COBALTITE_GOLDEN=full cargo test",
        None,
        None,
        json!({}),
    );
    w.run(
        "try",
        "true",
        Some(-30),
        Some(-20),
        json!({ "exit_code": 1 }),
    );
    w.run("try", "true", Some(-90), Some(-61), json!({}));
    w.run("lost", "true", Some(-40), None, json!({ "pid": 7 }));

    let pool = w.pool();
    assert_eq!((pool.reported, pool.spent), (Some(w.now - MIN), Some(9.2)));
    assert_eq!((pool.limit, pool.most, pool.hours), (45.0, 7, 3.0));
    let [one, two] = pool.machines.as_slice() else {
        panic!("{:?}", pool.machines)
    };
    assert_eq!(
        (one.most, one.places, one.until),
        (96, 5, since + 180 * MIN)
    );
    assert_eq!(one.held.as_deref(), Some("b309"));
    // Of the last two hours; one report is older.
    assert_eq!(one.history, [(w.now - 2 * MIN, 7.5), (w.now - MIN, 8.0)]);
    let run = &one.runs[0];
    assert_eq!(
        (ids(&one.runs), run.what.as_str()),
        (vec!["T0001"], "提交前检查")
    );
    assert_eq!(run.of.title.as_deref(), Some("标题 T0001"));
    // What a machine does not answer is not known, and no 0.
    assert_eq!((two.answers, two.load, two.processor), (false, None, None));
    assert_eq!((two.held.as_deref(), two.history.len()), (Some("drain"), 0));

    let waits = &pool.queue[0];
    assert_eq!(
        (ids(&pool.queue), waits.what.as_str()),
        (vec!["B309"], "整批测试")
    );
    // Only the files name this delivery.
    assert_eq!(
        (waits.of.issue.as_deref(), &waits.of.title),
        (Some("B309"), &None)
    );
    assert_eq!((ids(&pool.recent), pool.ended), (vec!["try"], 1));
    assert_eq!(
        (pool.recent[0].exit_code, &pool.recent[0].of.issue),
        (Some(1), &None)
    );
    // 9, 10 and 29 minutes; of the one that is lost nobody knows how long it ran.
    let day = &pool.today[0];
    assert_eq!((day.machine.as_str(), day.runs, day.hours), ("i-1", 3, 0.8));
    assert!(!json!(pool).to_string().contains("hunter2"));
}

#[test]
fn no_report_is_told() {
    let mut w = World::new(&[], &[]);
    let pool = w.pool();
    assert_eq!(
        (pool.reported, pool.spent, pool.machines.len()),
        (None, None, 0)
    );
}

#[test]
fn a_day_is_shared_out() {
    let mut w = World::new(
        &[
            file("T0001", "state: doing\n", ""),
            file("T0002", "state: doing\n", ""),
        ],
        &[],
    );
    w.report(1, Some(8.0), vec![]);
    // Three hours for one, one for a delivery; what began yesterday counts from midnight.
    w.run(
        "t0001",
        "cargo test",
        Some(-16 * 60),
        Some(-12 * 60),
        json!({ "task": "T0001" }),
    );
    w.run("b308", "cargo test", Some(-60), None, json!({}));
    w.run(
        "t0002",
        "cargo test",
        Some(-40),
        None,
        json!({ "task": "T0002", "pid": 7 }),
    );
    w.counts(
        "a1",
        "java-engineer",
        &["T0001", "T0002"],
        &[
            ("2026-12-31 10:00", json!(3), 100),
            ("2026-12-30 23:59", json!(1), 40),
        ],
    );
    w.counts(
        "a2",
        "rules-reviewer",
        &[],
        &[("2026-12-31 00:00", json!("unknown"), 50)],
    );
    let cost = w.cost(None);
    assert_eq!((cost.day.as_str(), cost.today), ("2026-12-31", true));
    assert_eq!(
        (cost.usd, cost.hours, cost.limit),
        (Some(8.0), Some(4.0), 45.0)
    );
    assert_eq!(
        (cost.agents, cost.input, cost.output, cost.unknown),
        (2, 3, 150, 1)
    );
    assert!(!cost.pm, "nothing is recorded of the PM");
    let rows: Vec<_> = cost
        .items
        .iter()
        .map(|i| (i.of.id.as_str(), i.hours, i.usd, i.output))
        .collect();
    assert_eq!(
        rows,
        [
            ("T0001", Some(3.0), Some(6.0), Some(50)),
            // Its run is lost: no hours, and not 0 either.
            ("", None, None, Some(50)),
            ("T0002", None, None, Some(50)),
            ("B308", Some(1.0), Some(2.0), None),
        ]
    );
    let role = &cost.roles[0];
    assert_eq!(
        (role.id.as_str(), role.label.as_deref(), role.output),
        ("java-engineer", Some("Java 工程师"), 100)
    );
    let days: Vec<_> = cost
        .days
        .iter()
        .map(|d| (d.day.as_str(), d.usd, d.output))
        .collect();
    assert_eq!(
        days,
        [
            ("2026-12-30", None, Some(40)),
            ("2026-12-31", Some(8.0), Some(150))
        ]
    );

    // The day before: an hour of the run, and no money on record.
    let before = w.cost(Some("2026-12-30"));
    assert_eq!(
        (before.day.as_str(), before.today, before.usd),
        ("2026-12-30", false, None)
    );
    assert_eq!(
        (before.hours, before.items[0].usd, before.output),
        (Some(1.0), None, 40)
    );
    // One without a record is told by the day of the answer; what is no day is refused.
    assert_eq!(w.cost(Some("2026-11-01")).day, "2026-12-31");
    for wrong in ["yesterday", "2026-13-01", "2026-12-31 10:00", ""] {
        assert!(
            MachineCost::of(&w.machines, Some(wrong), w.now).is_err(),
            "{wrong}"
        );
    }
}

#[test]
fn the_session_of_the_pm_stands_by_itself() {
    let mut w = World::new(&[], &[]);
    w.counts(
        "session-0",
        "session",
        &[],
        &[("2026-12-31 08:00", json!(1), 20)],
    );
    w.counts(
        "session-1",
        "pm",
        &[],
        &[("2026-12-31 10:00", json!(1), 70)],
    );
    w.counts(
        "a2",
        "rules-reviewer",
        &[],
        &[("2026-12-31 10:00", json!(1), 50)],
    );
    let cost = w.cost(None);
    assert_eq!((cost.pm, cost.agents, cost.output), (true, 1, 140));
    let rows: Vec<_> = cost
        .items
        .iter()
        .map(|i| (i.of.id.as_str(), i.output))
        .collect();
    assert_eq!(
        rows,
        [("pm", Some(70)), ("", Some(50)), ("session", Some(20))]
    );
    // A file which grew is read again, one which is gone counts no more.
    w.counts(
        "session-1",
        "pm",
        &[],
        &[
            ("2026-12-31 10:00", json!(1), 70),
            ("2026-12-31 11:00", json!(1), 5),
        ],
    );
    std::fs::remove_file(w.test.folder.path().join("usage/a2.jsonl")).unwrap();
    assert_eq!(w.cost(None).output, 95);
    std::fs::remove_file(w.test.folder.path().join("usage/session-1.jsonl")).unwrap();
    assert!(!w.cost(None).pm, "whose the other session was is not known");
}

#[test]
fn what_is_recorded_of_an_issue() {
    let time = "- 2026-12-31 09:00 → 09:50 task-investigator (20 min)\n- 2026-12-31 10:00 → 10:09 feasibility-checker\n- 2026-12-31 10:15 → 11:00 internal-designer\n- 2026-12-31 11:30 → 12:00 runtime engineer\n- 2026-12-31 13:00 → 2026-12-31 13:30 runtime-engineer (unit, 30 min)\n- 2026-12-31 14:00 → (open) runtime-engineer\n- 2026-12-31 14:00 → 14:10 somebody\n";
    let gates = [
        "09:50 T0001 submit study task-investigator s",
        "10:10 T0001 pass study feasibility-checker s",
        "11:00 T0001 submit design internal-designer s",
        "11:05 T0001 return design design-reviewer s",
        "11:10 T0001 submit design internal-designer s",
        "11:20 T0001 pass design design-reviewer s",
        "12:00 T0001 submit code runtime-engineer s",
    ];
    let w = World::new(
        &[
            file("T0001", "state: doing\n", time),
            file("T0002", "state: todo\n", ""),
            file(
                "T0003",
                "state: blocked\n",
                "- 2026-12-30 23:21 → 01:03 task-investigator\n- 2026-12-30 23:00 → 2026-12-30 22:00 task-investigator\n",
            ),
        ],
        &gates,
    );
    let at = |t: &str| local(&w.test, &format!("2026-12-31 {t}"));
    let times = w.times();
    // Nothing is known of T0002. What goes on stands first.
    let ids: Vec<_> = times
        .issues
        .iter()
        .map(|i| (i.id.as_str(), i.at_work, i.blocked))
        .collect();
    assert_eq!(ids, [("T0001", true, false), ("T0003", false, true)]);
    // Over midnight; a second time with a day which lies before the first is no stretch.
    let night = &times.issues[1].tasks[0].bars;
    let expected = Bar {
        what: What::Work,
        from: local(&w.test, "2026-12-30 23:21"),
        to: Some(at("01:03")),
    };
    assert_eq!(night, &vec![expected]);
    let one = &times.issues[0];
    assert_eq!(
        (one.begin, one.last, one.over),
        (at("09:00"), at("13:30"), false)
    );
    let bars = |n: usize| -> Vec<_> {
        let bars = &one.tasks[n].bars;
        bars.iter().map(|b| (b.what, b.from, b.to)).collect()
    };
    let (work, review) = (What::Work, What::Review);
    // The time of the reviewer is no work of an author.
    assert_eq!(
        bars(0),
        [
            (work, at("09:00"), Some(at("09:50"))),
            (review, at("09:50"), Some(at("10:10")))
        ]
    );
    assert_eq!(
        bars(1),
        [
            (work, at("10:15"), Some(at("11:00"))),
            (review, at("11:00"), Some(at("11:05"))),
            (review, at("11:10"), Some(at("11:20"))),
        ]
    );
    assert_eq!(
        (&one.tasks[1].returns, one.tasks[1].passed),
        (&vec![at("11:05")], Some(at("11:20")))
    );
    assert_eq!(
        bars(2),
        [
            (work, at("11:30"), Some(at("12:00"))),
            (review, at("12:00"), None)
        ]
    );
    // The line names its kind of work.
    assert_eq!(bars(3), [(work, at("13:00"), Some(at("13:30")))]);
    assert_eq!(one.tasks[2].passed, None);
    assert_eq!(times.forecast, None, "there is no network.md");
}

/// After the switch the hours stand in their table, by issue or by task.
#[test]
fn hours_of_the_service() {
    let time = "- 2026-12-31 09:00 → 09:50 task-investigator\n";
    let mut w = World::new(&[file("T0001", "state: doing\n", time)], &[]);
    let mode = Request::SetMode {
        mode: Mode::Service,
    };
    w.test.done("human", mode);
    let times = w.times();
    let bars = &times.issues[0].tasks[0].bars;
    let from = local(&w.test, "2026-12-31 09:00");
    let expected = Bar {
        what: What::Work,
        from,
        to: Some(from + 50 * MIN),
    };
    assert_eq!(
        (times.head.mode.as_str(), bars),
        ("service", &vec![expected])
    );
}

#[test]
fn the_forecast_of_the_network() {
    let w = World::new(&[file("T0001", "state: todo\n", "")], &[]);
    let row = |id: &str, begin: &str, end: &str, slack: &str, waits: &str| {
        format!(
            "| [{id}](tasks/{id}-a.md) | Name {id} | todo | 2.5 h | {begin} h | {end} h | 0 h | 0 h | {slack} | {waits} |\n"
        )
    };
    let text = format!(
        "# AOV 和 AOE（2026-12-31 14:30）\n\n| [T0009](x) | no table of it |\n\n{HEAD}{}{}\n## 独立的任务\n\n{HEAD}{}| broken |\n",
        row("T0002", "2.5", "5", "**0** ", "T0001、T0007（排队）"),
        row("T0001", "0", "2.5", "**0** ", ""),
        row("T0003", "0", "1", "4 h", "")
    );
    std::fs::write(w.repository.join(".claude/ledger/network.md"), text).unwrap();
    let forecast = w.times().forecast.unwrap();
    assert_eq!(forecast.at, local(&w.test, "2026-12-31 14:30"));
    let rows: Vec<_> = forecast
        .items
        .iter()
        .map(|i| (i.id.as_str(), i.title.as_str(), i.begin, i.end, i.slack))
        .collect();
    assert_eq!(
        rows,
        [
            ("T0001", "标题 T0001", 0.0, 2.5, 0.0),
            ("T0002", "Name T0002", 2.5, 5.0, 0.0),
            ("T0003", "Name T0003", 0.0, 1.0, 4.0),
        ]
    );
    assert_eq!(forecast.items[1].waits, ["T0001", "T0007"]);
}

/// Just after midnight `pool.sh spend` still names the day before.
#[test]
fn the_money_belongs_to_the_day_it_names() {
    let mut w = World::new(&[], &[]);
    let midnight = local(&w.test, "2027-01-01 00:00");
    let mut report = |at: i64, spent: f64, day: Option<&str>| {
        let report = Report {
            at,
            spent: Some(spent),
            spent_day: day.map(str::to_owned),
            machines: vec![],
        };
        w.machines.report(&report, at).unwrap();
        let names = Default::default();
        w.machines.pool(&names, at).unwrap().spent
    };
    let (before, after) = (Some("2026-12-31"), Some("2027-01-01"));
    assert_eq!(report(midnight - 60, 44.7, before), Some(44.7));
    assert_eq!(
        report(midnight + 80, 44.782, before),
        None,
        "of today nothing is known"
    );
    assert_eq!(report(midnight + 140, 0.142, after), Some(0.142));
    // A reporter of before names no day: the last word of a day counts, not the highest.
    assert_eq!(report(midnight + 200, 44.782, None), Some(44.782));
    assert_eq!(report(midnight + 260, 0.417, None), Some(0.417));
    let money: Vec<_> = w.machines.money().unwrap().into_iter().collect();
    assert_eq!(
        money,
        [("2026-12-31".into(), 44.782), ("2027-01-01".into(), 0.417)]
    );
    // The last report is of the day before: it says nothing about today.
    let names = Default::default();
    assert_eq!(
        w.machines
            .pool(&names, midnight + 26 * 60 * MIN)
            .unwrap()
            .spent,
        None
    );
}

#[test]
fn a_database_without_the_money_gets_it_from_its_reports() {
    let folder = tempfile::tempdir().unwrap();
    let open = || {
        let at = |name: &str| folder.path().join(name);
        let folders = Folders {
            database: at("machines.db"),
            spool: at("spool"),
            reserved: at("reserved"),
            logs: at("logs"),
        };
        let limits = Limits::parse(include_str!("../../machines.toml")).unwrap();
        Machines::open(folders, limits, START, Box::new(|_| true)).unwrap()
    };
    let day = open().day(START).unwrap();
    let old = rusqlite::Connection::open(folder.path().join("machines.db")).unwrap();
    old.execute_batch("DROP TABLE money").unwrap();
    for (at, spent) in [
        (START, json!(9)),
        (START + 60, json!(9.5)),
        (START + 120, json!(null)),
    ] {
        let body = json!({ "at": at, "spent": spent, "machines": [] }).to_string();
        old.execute(
            "INSERT INTO report VALUES (?1, ?2)",
            rusqlite::params![at, body],
        )
        .unwrap();
    }
    for _ in 0..2 {
        let money: Vec<_> = open().money().unwrap().into_iter().collect();
        assert_eq!(money, [(day.clone(), 9.5)]);
    }
}

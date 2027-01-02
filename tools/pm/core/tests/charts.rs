//! 燃尽图, 新增与完成 and 累积流量图 (DESIGN.md, 7.8): a small ledger whose history is in the database `change`.

mod support;

use pm_api::charts::{Ages, Estimates, Load, Path, Returns, Wbs};
use pm_api::charts::{Burn, Sums};
use pm_core::board::{Around, Epics};
use pm_core::charts::History;
use pm_core::{Agents, Config, Places, Store};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::Ordering;
use support::*;

struct World {
    test: Test,
    ledger: PathBuf,
    history: History,
}

impl World {
    fn new() -> World {
        let test = Test::new();
        let ledger = test.folder.path().join("ledger");
        std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
        for (name, text) in [
            ("gates.tsv", "time\ttask\tverb\tgate\twho\twhat\tback to\n"),
            ("returns.tsv", "batch\ttask\tfirst review\tcause\n"),
            ("scores.tsv", "task\tC\tM\tR\tG\tU\tground\n"),
            ("batches.tsv", "task\tbatch\tground\n"),
        ] {
            std::fs::write(ledger.join(name), text).unwrap();
        }
        git(
            &ledger,
            &["init", "-q", "-b", "main"],
            "2026-12-23T00:00:00Z",
        );
        git(
            &ledger,
            &["commit", "--allow-empty", "-qm", "init"],
            "2026-12-23T00:00:00Z",
        );
        let history = History::new(test.path.clone(), ledger.clone());
        let mut test = test;
        let clock = test.now.clone();
        let config = Config {
            places: Places {
                files: Default::default(),
                ledger: ledger.clone(),
                repository: ledger.clone(),
                programs: test.folder.path().join("checks"),
            },
            agents: Agents(test.folder.path().join("projects")),
        };
        test.store =
            Store::open_with_clock(&test.path, Box::new(move || clock.load(Ordering::SeqCst)))
                .unwrap()
                .with(config);
        World {
            test,
            ledger,
            history,
        }
    }

    /// `T0001 todo 4 50`, the last ones may be left out; `-`: no estimate. Then more lines of the head.
    fn file(&self, words: &str, more: &str) {
        let w: Vec<&str> = words.split(' ').collect();
        let get = |n: usize, or: &'static str| w.get(n).copied().unwrap_or(or).replace('-', "");
        let depends = if more.contains("depends:") {
            ""
        } else {
            "depends: []\n"
        };
        let text = format!(
            "---\nid: {}\ntitle: Title\n{depends}claims: []\nstate: {}   # x\npriority: {}\nestimate_h: {}\nprogress: {}\n{more}---\nstate: of the text\n",
            w[0],
            w[1].replace('_', "-"),
            get(4, "high"),
            get(2, "-"),
            get(3, "0")
        );
        std::fs::write(self.ledger.join(format!("tasks/{}-a.md", w[0])), text).unwrap();
    }

    /// Imports the files as they are now into the database, at this time.
    fn commit(&mut self, at: i64) {
        self.mirror(at, &[]);
    }

    fn local(&self, at: &str) -> i64 {
        let reader = self.test.store.reader().unwrap();
        let sql = "SELECT unixepoch(?1, 'utc')";
        reader
            .connection()
            .query_row(sql, [at], |r| r.get(0))
            .unwrap()
    }

    /// The service follows these files. `gates`: `10:20 T0001 submit design internal-designer words_of_it`, all of 2026-12-31.
    fn mirror(&mut self, now: i64, gates: &[&str]) {
        let line = |l: &&str| {
            let words: Vec<_> = l.splitn(6, ' ').collect();
            format!("2026-12-31 {}\t\n", words.join("\t").replace('_', " "))
        };
        let lines: String = gates.iter().map(line).collect();
        for (name, text) in [
            (
                "gates.tsv",
                format!("time\ttask\tverb\tgate\twho\twhat\tback to\n{lines}"),
            ),
            ("returns.tsv", "batch\ttask\tfirst review\tcause\n".into()),
            ("scores.tsv", "task\tC\tM\tR\tG\tU\tground\n".into()),
            ("batches.tsv", "task\tbatch\tground\n".into()),
        ] {
            std::fs::write(self.ledger.join(name), text).unwrap();
        }
        self.test.now.store(now, Ordering::SeqCst);
        self.test.store.mirror().unwrap();
    }

    fn ask<T>(
        &self,
        now: i64,
        what: impl FnOnce(&pm_core::Reader, &Around<'_>) -> pm_core::Result<T>,
    ) -> T {
        let agents = Agents(self.test.folder.path().join("projects"));
        let epics = Epics::default();
        let around = Around {
            agents: &agents,
            epics: &epics,
            workflow_fault: None,
            roles_fault: None,
            ledger: &self.ledger,
            repository: &self.ledger,
            tests: Default::default(),
            now,
        };
        what(&self.test.store.reader().unwrap(), &around).unwrap()
    }

    fn burn(&self, now: i64) -> Burn {
        self.ask(now, |r, around| r.burn(&self.history, around))
    }

    fn ages(&self, now: i64) -> Ages {
        self.ask(now, |r, around| r.ages(&self.history, around))
    }

    fn path(&self, now: i64) -> Path {
        self.ask(now, |r, around| r.path(&self.history, around))
    }

    fn wbs(&self, now: i64) -> Wbs {
        self.ask(now, |r, around| r.wbs(&self.history, around))
    }

    fn estimates(&self, now: i64) -> Estimates {
        self.ask(now, |r, around| r.estimates(&self.history, around))
    }

    fn load(&self, now: i64, waits: &[(i64, Option<i64>)]) -> Load {
        self.ask(now, |r, around| r.load(&self.history, waits, around))
    }

    /// An agent which was started for an issue and wrote something just now.
    fn agent(&self, role: &str, issue: &str, begun: &str, now: i64) {
        let folder = "projects/-home-demo-Workspaces-koopa-rs/s1/subagents";
        let folder = self.test.folder.path().join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        let brief = serde_json::json!({ "type": "user", "timestamp": begun });
        let path = folder.join(format!("agent-{issue}.jsonl"));
        std::fs::write(&path, format!("{brief}\n")).unwrap();
        let meta = serde_json::json!({ "agentType": role, "description": issue });
        std::fs::write(
            folder.join(format!("agent-{issue}.meta.json")),
            meta.to_string(),
        )
        .unwrap();
        let seen = std::time::UNIX_EPOCH + std::time::Duration::from_secs(now as u64);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(seen).unwrap();
    }

    fn returns(&self, now: i64) -> Returns {
        self.ask(now, |r, around| r.returns(around))
    }
}

fn row(s: &Sums) -> [f64; 4] {
    [s.left, s.added, s.done, s.dropped]
}

#[test]
fn left_is_what_was_added_less_what_is_over() {
    let mut w = World::new();
    let at = w.local("2026-12-23 10:05");
    w.file("T0001 todo 4", "");
    w.file("T0002 running 2 50", "");
    w.file("T0003 planned - 0 low", "");
    w.commit(at);
    // Not the last one of its hour.
    w.file("T0003 planned 50 0 low", "");
    w.commit(at + 3600);
    w.file("T0001 todo 6 50", "");
    w.file("T0002 merged 2 100", "");
    w.file("T0003 planned - 0 low", "");
    w.file("T0004 todo 3", "");
    w.commit(at + 3600 + 1800);
    // The files of the hour of now: they are the point of now.
    w.file("T0001 dropped 6 50", "");
    w.file("T0003 blocked 5 0 low", "");
    w.file("T0005 merge_queue 1 90 low", "");
    w.commit(at + 7200);
    let burn = w.burn(at + 7200);
    let times: Vec<_> = burn.points.iter().map(|p| p.at).collect();
    assert_eq!(times, [at, at + 5400, at + 7200]);
    let count: Vec<_> = burn.points.iter().map(|p| row(&p.all.count)).collect();
    assert_eq!(
        count,
        [
            [3.0, 0.0, 0.0, 0.0],
            [3.0, 1.0, 1.0, 0.0],
            [3.0, 2.0, 1.0, 1.0]
        ]
    );
    // The progress is that of the tasks: none is done, so the file's 50 and 90 count for nothing.
    let hours: Vec<_> = burn.points.iter().map(|p| row(&p.all.hours)).collect();
    assert_eq!(
        hours,
        [
            [6.0, 0.0, 0.0, 0.0],
            [9.0, 5.0, 2.0, 0.0],
            [9.0, 11.0, 2.0, 6.0]
        ]
    );
    let high: Vec<_> = burn.points.iter().map(|p| p.high.count.left).collect();
    assert_eq!(high, [2.0, 2.0, 1.0]);
    let s = &burn.points[2].all.states;
    assert_eq!(
        [s.todo, s.doing, s.review, s.ready, s.done, s.dropped],
        [2, 0, 0, 1, 1, 1]
    );
    assert_eq!(
        (burn.without_estimate.all, burn.without_estimate.high),
        (0, 0)
    );

    // The answer holds for a minute; then the database is looked at again.
    w.file("T0006 todo -", "");
    w.commit(at + 7200);
    assert_eq!(w.burn(at + 7230).points[2].all.count.left, 3.0);
    let later = w.burn(at + 7260);
    assert_eq!(
        (later.points[2].all.count.left, later.without_estimate.high),
        (4.0, 1)
    );
}

#[test]
fn another_priority_is_added_or_goes_and_what_is_opened_again_is_new() {
    let mut w = World::new();
    let at = w.local("2026-12-23 10:05");
    w.file("T0001 todo 4 0 low", "");
    w.file("T0002 done 2 100", "");
    w.commit(at);
    w.file("T0001 todo 4", "");
    w.file("T0002 todo 2", "");
    w.commit(at + 3600);
    w.file("T0001 todo 4 0 low", "");
    w.commit(at + 7200);
    let high: Vec<_> = w
        .burn(at + 7200)
        .points
        .iter()
        .map(|p| row(&p.high.count))
        .collect();
    assert_eq!(high, [[0.0; 4], [2.0, 2.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0]]);
}

#[test]
fn a_sprint_begins_at_nine_with_what_was_chosen_for_it() {
    let mut w = World::new();
    let at = |w: &World, hour: &str| w.local(&format!("2027-01-04 {hour}"));
    let day = "sprint: 2027-01-04\n";
    w.file("T0001 todo 4", "");
    w.file("T0002 todo 2", "sprint: 306\n");
    w.file("T0003 todo 9", "");
    w.commit(at(&w, "08:00"));
    w.file("T0001 todo 4", day);
    w.file("T0002 todo 2", day);
    w.commit(at(&w, "10:00"));
    w.file("T0001 done 4 100", day);
    w.file("T0002 doing 2 50", day);
    w.file("T0003 todo -", day);
    w.commit(at(&w, "12:00"));
    let sprint = w.burn(at(&w, "12:00")).sprint;
    assert_eq!(
        (sprint.id.as_str(), sprint.begin, sprint.end),
        ("2027-01-04", at(&w, "09:00"), at(&w, "09:00") + 86400)
    );
    assert_eq!(
        (sprint.issues, sprint.without_estimate, sprint.goal),
        (3, 1, None)
    );
    let points: Vec<_> = sprint
        .points
        .iter()
        .map(|p| (p.at, p.count, p.hours))
        .collect();
    assert_eq!(
        points,
        [
            (at(&w, "09:00"), 3, 15.0),
            (at(&w, "10:00"), 3, 15.0),
            (at(&w, "12:00"), 2, 2.0)
        ]
    );

    std::fs::create_dir(w.ledger.join("sprints")).unwrap();
    for text in [
        "---\ngoal: \"推送 309\"\n---\n",
        "# Sprint\n\n## 目标\n\n推送 309\n",
    ] {
        std::fs::write(w.ledger.join("sprints/2027-01-04.md"), text).unwrap();
        assert_eq!(
            w.burn(at(&w, "12:00")).sprint.goal.as_deref(),
            Some("推送 309")
        );
    }
    // It goes on until nine; the first of all had none before it.
    assert_eq!(w.burn(at(&w, "08:30") + 86400).sprint.id, "2027-01-04");
    let first = w.burn(w.local("2027-01-01 05:00")).sprint;
    assert_eq!((first.id.as_str(), first.points.len()), ("2027-01-01", 0));
}

#[test]
fn the_issues_of_a_sprint_of_the_service_go_before_those_of_the_files() {
    let mut w = World::new();
    let at = |w: &World, hour: &str| w.local(&format!("2027-01-04 {hour}"));
    w.file("T0001 todo 4", "");
    w.file("T0002 todo 2", "sprint: 2027-01-04\n");
    w.commit(at(&w, "08:00"));
    let own = rusqlite::Connection::open(&w.test.path).unwrap();
    own.execute_batch("PRAGMA foreign_keys = OFF; UPDATE sprint SET goal = '推送 310' WHERE item = '2027-01-04'; UPDATE sprint_issue SET chosen = 'not' WHERE issue = 'T0002'; INSERT INTO sprint_issue (sprint, issue, chosen) VALUES ('2027-01-04', 'T0001', 'start');").unwrap();
    drop(own);
    let sprint = w.burn(at(&w, "12:00")).sprint;
    assert_eq!(
        (sprint.issues, sprint.goal.as_deref()),
        (1, Some("推送 310"))
    );
    assert_eq!(
        sprint.points.iter().map(|p| p.hours).collect::<Vec<_>>(),
        [4.0, 4.0]
    );
}

#[test]
fn a_history_which_cannot_be_read_is_told() {
    let ledger = tempfile::tempdir().unwrap();
    let history = History::new(
        PathBuf::from("/nonexistent/folder/no-pm.db"),
        ledger.path().to_owned(),
    );
    let refused = history.warm(0).unwrap_err();
    assert!(
        refused.message.contains("the history of the ledger"),
        "{refused}"
    );
}

#[test]
fn how_long_an_issue_stands_and_what_the_finished_ones_took() {
    let mut w = World::new();
    let at = |w: &World, hour: i64| w.local("2026-12-31 08:00") + hour * 3600;
    w.file("T0001 blocked 1", "wait_reason: 等手册\n");
    w.file("T0002 todo 1", "");
    w.file("T0003 todo 1", "");
    let all: Vec<String> = (11..=16).map(|n| format!("T00{n}")).collect();
    for id in &all {
        w.file(&format!("{id} todo 1"), "");
    }
    w.commit(at(&w, 0));
    w.file("T0002 doing 1", "");
    for id in &all {
        w.file(&format!("{id} doing 1"), "");
    }
    w.commit(at(&w, 1));
    for (n, id) in (1..).zip(&all) {
        w.file(&format!("{id} done 1"), "");
        if n == 3 {
            w.file("T0002 blocked 1", "");
        }
        w.commit(at(&w, 1 + n));
    }
    let now = at(&w, 9);
    // The file of T0003 still says todo.
    w.mirror(now, &["12:00 T0003 submit study task-investigator s"]);
    let ages = w.ages(now);
    let took = ages.took.unwrap();
    assert_eq!((took.count, took.median, took.most), (6, 3.5, 6.0));
    assert_eq!(ages.begin, at(&w, 0));
    let found: Vec<_> = ages
        .items
        .iter()
        .map(|i| {
            (
                i.id.as_str(),
                i.state.as_str(),
                i.since,
                i.at_least,
                i.reason.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        found[0],
        ("T0001", "blocked", at(&w, 0), true, Some("等手册"))
    );
    assert_eq!(
        (found[1].0, found[1].1, found[1].2, found[1].3),
        ("T0002", "blocked", at(&w, 4), false)
    );
    assert_eq!(found[2], ("T0003", "doing", at(&w, 4), false, None));
    let task = ages.items[2].task.as_ref().unwrap();
    assert_eq!(
        (
            task.id.as_str(),
            task.kind.as_str(),
            task.state.as_str(),
            task.held
        ),
        ("T0003-1", "Study", "review", false)
    );
    assert_eq!(
        (ages.items[1].begun, ages.items.len()),
        (Some(at(&w, 1)), 3)
    );
}

#[test]
fn too_few_finished_issues_say_nothing() {
    let mut w = World::new();
    let at = w.local("2026-12-31 08:00");
    w.file("T0001 doing 1", "");
    w.commit(at);
    w.file("T0001 done 1", "");
    w.commit(at + 3600);
    w.mirror(at + 7200, &[]);
    let ages = w.ages(at + 7200);
    assert_eq!((ages.took, ages.items.len()), (None, 0));
}

#[test]
fn verdicts_and_what_the_returns_speak_of() {
    let mut w = World::new();
    let at = |w: &World, hour: &str| w.local(&format!("2026-12-31 {hour}"));
    w.file("T0001 doing 1", "short: 文件名\n");
    w.file("T0002 doing 1", "");
    w.commit(at(&w, "09:00"));
    let now = at(&w, "15:00");
    w.mirror(
        now,
        &[
            "10:00 T0001 submit design internal-designer s",
            "10:05 T0001 return design design-reviewer 1)_Row_missing;_the_guide",
            "10:08 T0001 submit design internal-designer s",
            "10:10 T0001 pass design design-reviewer ok",
            "11:00 T0002 submit design internal-designer s",
            "11:05 T0002 pass design design-reviewer ok",
            "12:00 T0002 submit code runtime-engineer s",
            "12:05 T0002 return code rules-reviewer strange",
        ],
    );
    let r = w.returns(now);
    assert_eq!(r.begin, Some(at(&w, "10:00")));
    let kinds: Vec<_> = r
        .kinds
        .iter()
        .map(|k| (k.label.as_str(), k.reviewed, k.first, k.returned))
        .collect();
    assert_eq!(kinds, [("Design", 2, 1, 1), ("Code", 1, 0, 1)]);
    let days: Vec<_> = r
        .days
        .iter()
        .map(|d| (d.day.as_str(), d.reviewed, d.first, d.returned))
        .collect();
    assert_eq!(days, [("2026-12-31", 3, 1, 2)]);
    let items: Vec<_> = r
        .items
        .iter()
        .map(|i| (i.task.as_deref(), i.title.as_deref(), i.causes.clone()))
        .collect();
    assert_eq!(
        items,
        [
            (Some("T0002-3"), Some("Title"), vec![]),
            (
                Some("T0001-2"),
                Some("文件名"),
                vec!["case".to_owned(), "docs".to_owned()]
            ),
        ]
    );
    let found: Vec<_> = r
        .causes
        .iter()
        .filter(|c| c.count > 0)
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!((r.unnamed, found), (1, vec!["case", "docs"]));
}

#[test]
fn estimates_need_both_figures() {
    let mut w = World::new();
    let at = w.local("2026-12-31 08:00");
    w.file(
        "T0001 merged 2 100",
        "owner: java-engineer\nsize: S\nactual_min: 90\nshort: 文件名\n",
    );
    w.file("T0002 merged 2 100", "actual_min: 0\n");
    w.file("T0003 merged - 100", "actual_min: 30\n");
    w.file("T0004 dropped 1", "actual_min: 60\n");
    w.file("T0005 todo 1", "actual_min: 60\n");
    w.commit(at);
    w.mirror(at + 3600, &[]);
    let e = w.estimates(at + 3600);
    assert_eq!(
        (e.finished, e.without_estimate, e.without_hours, e.begin),
        (3, 1, 1, at)
    );
    let one = &e.items[0];
    assert_eq!(
        (e.items.len(), one.id.as_str(), one.title.as_deref()),
        (1, "T0001", Some("文件名"))
    );
    let role = one.role.as_ref().map(|r| r.id.as_str());
    assert_eq!(
        (role, one.size.as_deref()),
        (Some("java-engineer"), Some("S"))
    );
    assert_eq!((one.estimate, one.worked, one.over), (2.0, 1.5, at));
}

#[test]
fn where_the_issues_wait_and_for_whom() {
    let mut w = World::new();
    let at = |w: &World, hour: &str| w.local(&format!("2026-12-31 {hour}"));
    w.file("T0001 doing 1", "");
    w.file("T0002 doing 1", "owner: java-engineer\n");
    w.file("T0003 blocked 1", "wait_reason: 等您回答\n");
    w.file("T0004 merge_queue 1", "");
    w.file("T0005 merge_queue 1", "");
    w.file("T0006 todo 1 0 low", "");
    w.commit(at(&w, "09:00"));
    w.file("T0005 merged 1", "");
    w.commit(at(&w, "11:00"));
    let now = at(&w, "15:00");
    w.mirror(
        now,
        &[
            "10:00 T0001 submit study task-investigator s",
            "11:00 T0001 return study feasibility-checker x",
            "13:00 T0001 submit study task-investigator s",
            "10:00 T0002 submit study task-investigator s",
            "10:30 T0002 pass study feasibility-checker s",
            "11:00 T0002 submit design internal-designer s",
            "11:30 T0002 pass design design-reviewer s",
        ],
    );
    let load = w.load(now, &[(now - 7200, Some(now - 3600)), (now - 1800, None)]);
    let station = |id: &str| {
        let s = load.stations.iter().find(|s| s.id == id).unwrap();
        (s.hours, s.now)
    };
    // T0004 waits since 09:00, T0005 did until 11:00.
    assert_eq!(station("push"), (8.0, 1));
    assert_eq!(load.stations[0].id, "push");
    assert_eq!(station("review:feasibility-checker"), (3.5, 1));
    assert_eq!(station("review:design-reviewer"), (0.5, 0));
    assert_eq!(station("machine"), (1.5, 1));
    let row = |load: &Load, id: &str| {
        let r = load.roles.iter().find(|r| r.id == id);
        r.map(|r| {
            let ids =
                |t: &[pm_api::charts::TaskRef]| t.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
            (ids(&r.at_work), r.write, r.write_high, ids(&r.review))
        })
    };
    assert_eq!(
        row(&load, "feasibility-checker"),
        Some((vec![], 0, 0, vec!["T0001-1".into()]))
    );
    // T0006 is not begun, and T0003 is blocked. The code of T0002 is for the engineer whom the issue names.
    assert_eq!(
        row(&load, "task-investigator"),
        Some((vec![], 1, 0, vec![]))
    );
    assert_eq!(row(&load, "java-engineer"), Some((vec![], 1, 1, vec![])));

    w.agent("java-engineer", "T0002", "2026-12-31T03:00:00.000Z", now);
    let load = w.load(now, &[]);
    assert_eq!(
        row(&load, "java-engineer"),
        Some((vec!["T0002-3".into()], 0, 0, vec![]))
    );
}

#[test]
fn the_critical_path() {
    let mut w = World::new();
    let now = w.local("2026-12-31 15:00");
    w.file("T0001 todo 2", "depends: [T0003]\n");
    w.file("T0002 todo 8 50", "after: [T0001]\n");
    w.file("T0003 todo 1 0 low", "");
    w.file("T0004 todo 9 0 low", "");
    w.file("T0005 todo -", "depends: [T0003]\n");
    w.commit(now - 3600);
    w.mirror(now, &[]);
    let path = w.path(now);
    // T0004 is neither high nor waited for; the file's progress 50 counts for nothing without a done task.
    let rows: Vec<_> = path
        .items
        .iter()
        .map(|i| (i.id.as_str(), i.begin, i.end, i.slack, i.critical, i.level))
        .collect();
    assert_eq!(
        rows,
        [
            ("T0003", 0.0, 1.0, 0.0, true, 0),
            ("T0001", 1.0, 3.0, 0.0, true, 1),
            ("T0002", 3.0, 11.0, 0.0, true, 2),
            ("T0005", 1.0, 1.0, 10.0, false, 1),
        ]
    );
    assert_eq!((path.hours, path.left), (Some(11.0), 11.0));
    assert_eq!(
        (&path.items[1].waits, &path.items[2].after),
        (&vec!["T0003".to_owned()], &vec!["T0001".to_owned()])
    );
    assert!(path.items[3].without_estimate);

    // One which waits for itself by others.
    let mut w = World::new();
    w.file("T0001 todo 2", "after: [T0002]\n");
    w.file("T0002 todo 2", "after: [T0001]\n");
    w.commit(now - 3600);
    w.mirror(now, &[]);
    let path = w.path(now);
    assert_eq!(
        (path.hours, path.items.len(), path.circle),
        (None, 0, vec!["T0001".into(), "T0002".into()])
    );
}

#[test]
fn an_issue_which_has_passed_waits_for_the_push_on_the_path() {
    let mut w = World::new();
    let now = w.local("2026-12-31 15:00");
    w.file("T0001 merge_queue 2 100", "");
    w.commit(now - 3600);
    let mut gates = Vec::new();
    for (gate, who, judge) in [
        ("study", "task-investigator", "feasibility-checker"),
        ("design", "internal-designer", "design-reviewer"),
        ("code", "java-engineer", "rules-reviewer"),
        ("unit", "java-engineer", "test-reviewer"),
    ] {
        gates.push(format!("10:00 T0001 submit {gate} {who} s"));
        gates.push(format!("10:00 T0001 pass {gate} {judge} s"));
    }
    w.mirror(now, &gates.iter().map(String::as_str).collect::<Vec<_>>());
    let one = &w.path(now).items[0];
    // The tasks are all done: the template gives 95 % for a unit task, and the push closes the rest.
    assert_eq!((one.state.as_str(), one.left), ("ready", 0.1));
}

#[test]
fn the_tree_of_the_work() {
    let mut w = World::new();
    let now = w.local("2026-12-31 15:00");
    w.file("T0001 todo 4 50", "");
    w.file("T0002 done 1", "");
    w.file("T0003 todo -", "parent: T0001\n");
    w.commit(now - 3600);
    w.mirror(now, &[]);
    let none = w.wbs(now);
    assert_eq!(
        (none.made, none.groups.len(), none.items.len()),
        (None, 0, 2)
    );

    let text = "# WBS (PL, 2026-12-31 14:06)\n\n## 2. x\n\n| T0003 | x |\n\n## 3. The tree\n\n### Notes\n\n### D. Execution\n\n#### D.3 Files & record I/O\n\n| WP | x |\n| T0001 | a |\n| T0002 | b |\n\n## 4. y\n\n| T0003 | c |\n";
    std::fs::write(w.ledger.join("wbs.md"), text).unwrap();
    let wbs = w.wbs(now);
    assert_eq!(wbs.made, Some(w.local("2026-12-31 14:06")));
    let groups: Vec<_> = wbs
        .groups
        .iter()
        .map(|g| {
            (
                g.id.as_str(),
                g.title.as_str(),
                g.parent.as_deref(),
                g.listed,
                g.finished,
            )
        })
        .collect();
    assert_eq!(
        groups,
        [
            ("D", "Execution", None, 0, 0),
            ("D.3", "Files & record I/O", Some("D"), 2, 1)
        ]
    );
    let items: Vec<_> = wbs
        .items
        .iter()
        .map(|i| {
            (
                i.id.as_str(),
                i.group.as_deref(),
                i.parent.as_deref(),
                i.left,
            )
        })
        .collect();
    assert_eq!(
        items,
        [
            ("T0001", Some("D.3"), None, Some(4.0)),
            ("T0003", None, Some("T0001"), None)
        ]
    );
    assert_eq!(
        (wbs.items[0].tasks.len(), wbs.items[0].tasks[0].id.as_str()),
        (4, "T0001-1")
    );
}

fn unix(test: &Test, s: &str) -> i64 {
    let reader = test.store.reader().unwrap();
    reader
        .connection()
        .query_row("SELECT unixepoch(?1, 'utc')", [s], |r| r.get::<_, i64>(0))
        .unwrap()
}

fn git(at: &std::path::Path, words: &[&str], when: &str) {
    let done = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(words)
        .env("GIT_COMMITTER_DATE", when)
        .env("GIT_AUTHOR_DATE", when)
        .status()
        .unwrap();
    assert!(done.success(), "{words:?}");
}

fn file_of(id: &str, state: &str, estimate: &str, progress: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: Title\nstate: {state}\npriority: high\nestimate_h: {estimate}\ndepends: []\nclaims: []\nprogress: {progress}\n---\n"
    )
}

/// The history of the old task files is kept once in the database; after that the database alone answers, also when the
/// files and git are gone, and changes after the backfill reach new points.
#[test]
fn the_history_of_the_old_files_is_kept_once() {
    let mut test = Test::new();
    let ledger = test.folder.path().join("ledger");
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    for (name, text) in [
        ("gates.tsv", "time\ttask\tverb\tgate\twho\twhat\tback to\n"),
        ("returns.tsv", "batch\ttask\tfirst review\tcause\n"),
        ("scores.tsv", "task\tC\tM\tR\tG\tU\tground\n"),
        ("batches.tsv", "task\tbatch\tground\n"),
    ] {
        std::fs::write(ledger.join(name), text).unwrap();
    }
    std::fs::write(
        ledger.join("tasks/T0001-a.md"),
        file_of("T0001", "todo", "4", "50"),
    )
    .unwrap();
    git(
        &ledger,
        &["init", "-q", "-b", "main"],
        "2026-12-23T00:00:00Z",
    );
    git(&ledger, &["add", "-A"], "2026-12-23T00:00:00Z");
    git(&ledger, &["commit", "-qm", "a"], "2026-12-23T01:05:00Z");
    std::fs::write(
        ledger.join("tasks/T0002-a.md"),
        file_of("T0002", "todo", "2", "0"),
    )
    .unwrap();
    git(&ledger, &["add", "-A"], "2026-12-23T00:00:00Z");
    git(&ledger, &["commit", "-qm", "b"], "2026-12-23T02:05:00Z");
    // Not committed: it stands in the present state of the files.
    std::fs::write(
        ledger.join("tasks/T0003-a.md"),
        file_of("T0003", "todo", "3", "0"),
    )
    .unwrap();
    let now = unix(&test, "2026-12-23 12:00");
    {
        let clock = test.now.clone();
        let config = Config {
            places: Places {
                files: Default::default(),
                ledger: ledger.clone(),
                repository: ledger.clone(),
                programs: test.folder.path().join("checks"),
            },
            agents: Agents(test.folder.path().join("projects")),
        };
        test.store =
            Store::open_with_clock(&test.path, Box::new(move || clock.load(Ordering::SeqCst)))
                .unwrap()
                .with(config);
    }
    test.now.store(now, Ordering::SeqCst);
    test.store.mirror().unwrap();
    let history = History::new(test.path.clone(), ledger.clone());
    let burn = {
        let agents = Agents(test.folder.path().join("projects"));
        let epics = Epics::default();
        let around = Around {
            agents: &agents,
            epics: &epics,
            workflow_fault: None,
            roles_fault: None,
            ledger: &ledger,
            repository: &ledger,
            tests: Default::default(),
            now,
        };
        test.store
            .reader()
            .unwrap()
            .burn(&history, &around)
            .unwrap()
    };
    // Two points of git, and the files as they were.
    assert_eq!(burn.points.len(), 3);
    assert_eq!(burn.points[0].at, unix(&test, "2026-12-23 10:05"));
    assert_eq!(burn.points[0].all.hours.left, 2.0, "T0001 has 4 h and 50 %");
    assert_eq!(burn.points[1].at, unix(&test, "2026-12-23 11:05"));
    assert_eq!(burn.points[1].all.count.left, 2.0);
    assert_eq!(burn.points[2].all.count.left, 3.0, "the uncommitted T0003");
    // The backfill stands in a setting, as one change of the history.
    let reader = test.store.reader().unwrap();
    let rows: Vec<_> = reader
        .connection()
        .prepare("SELECT text FROM setting WHERE name = 'chart-history'")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), 1);
    let verbs: Vec<String> = reader
        .connection()
        .prepare("SELECT verb FROM change WHERE verb = 'chart_history'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(verbs.len(), 1);
    drop(reader);

    // The files and git are gone: the database alone gives the same points.
    std::fs::rename(&ledger, test.folder.path().join("ledger-gone")).unwrap();
    let history = History::new(test.path.clone(), ledger.clone());
    let burn = {
        let agents = Agents(test.folder.path().join("projects"));
        let epics = Epics::default();
        let around = Around {
            agents: &agents,
            epics: &epics,
            workflow_fault: None,
            roles_fault: None,
            ledger: &ledger,
            repository: &ledger,
            tests: Default::default(),
            now,
        };
        test.store
            .reader()
            .unwrap()
            .burn(&history, &around)
            .unwrap()
    };
    assert_eq!(burn.points.len(), 3);
    assert_eq!(burn.points[0].all.hours.left, 2.0);
    assert_eq!(burn.points[1].all.count.left, 2.0);
    assert_eq!(burn.points[2].all.count.left, 3.0);

    // A change after the backfill: the estimate 6 keeps the progress of the file (50 %), so 3 h are left.
    let later = unix(&test, "2026-12-23 13:00");
    test.now.store(later, Ordering::SeqCst);
    test.done(
        "human",
        pm_api::Request::SetMode {
            mode: pm_api::Mode::Service,
        },
    );
    let version = test.item("T0001", &[])["version"].clone();
    test.done(
        "pm",
        set(
            "T0001",
            serde_json::json!({ "version": version, "estimate_h": 6.0 }),
        ),
    );
    let ask = unix(&test, "2026-12-23 14:00");
    let burn = {
        let agents = Agents(test.folder.path().join("projects"));
        let epics = Epics::default();
        let around = Around {
            agents: &agents,
            epics: &epics,
            workflow_fault: None,
            roles_fault: None,
            ledger: &ledger,
            repository: &ledger,
            tests: Default::default(),
            now: ask,
        };
        test.store
            .reader()
            .unwrap()
            .burn(&history, &around)
            .unwrap()
    };
    let last = burn.points.last().unwrap();
    assert_eq!(last.at, ask);
    assert_eq!(last.all.hours.left, 3.0 + 2.0 + 3.0);
    // The new hour is a point of the history too.
    assert_eq!(burn.points.len(), 4);
    assert_eq!(burn.points[2].at, later);
    assert_eq!(burn.points[2].all.hours.left, 8.0);

    // A task passed after the backfill is worked out again from its template (study is 10 % of the estimate),
    // not left at the progress of the file.
    let passed = unix(&test, "2026-12-23 14:30");
    test.now.store(passed, Ordering::SeqCst);
    let author = test
        .done("pm", dispatch_as("T0001-1", "task-investigator"))
        .more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&author, start("T0001-1"));
    test.done(&author, submit("T0001-1"));
    let reviewer = test.done("pm", dispatch("T0001-1")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, pass("T0001-1"));
    let asked = unix(&test, "2026-12-23 15:00");
    let burn = {
        let agents = Agents(test.folder.path().join("projects"));
        let epics = Epics::default();
        let around = Around {
            agents: &agents,
            epics: &epics,
            workflow_fault: None,
            roles_fault: None,
            ledger: &ledger,
            repository: &ledger,
            tests: Default::default(),
            now: asked,
        };
        test.store
            .reader()
            .unwrap()
            .burn(&history, &around)
            .unwrap()
    };
    assert_eq!(burn.points.len(), 5);
    assert_eq!(burn.points[3].at, passed);
    assert!(
        (burn.points[3].all.hours.left - 10.4).abs() < 1e-9,
        "{:?}",
        burn.points[3]
    );
    assert!((burn.points[4].all.hours.left - 10.4).abs() < 1e-9);
}

/// The whole point at the takeover, all and high alike, is the same from the git history and from the database state the
/// files reflect: the old files say `priority: high (Japanese)` or `1`, which the database took as high although the old
/// scripts counted neither. The high series therefore follows the database's priority at every point and may differ from
/// what the old scripts printed.
#[test]
fn the_frozen_takeover_point_is_the_same_for_all_and_high() {
    let mut test = Test::new();
    let ledger = test.folder.path().join("ledger");
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    for (name, text) in [
        ("gates.tsv", "time\ttask\tverb\tgate\twho\twhat\tback to\n"),
        ("returns.tsv", "batch\ttask\tfirst review\tcause\n"),
        ("scores.tsv", "task\tC\tM\tR\tG\tU\tground\n"),
        ("batches.tsv", "task\tbatch\tground\n"),
    ] {
        std::fs::write(ledger.join(name), text).unwrap();
    }
    let write = |id: &str, state: &str, estimate: &str, progress: &str, priority: &str| {
        std::fs::write(
            ledger.join(format!("tasks/{id}-a.md")),
            file_of(id, state, estimate, progress).replace("priority: high", priority),
        )
        .unwrap();
    };
    write("T0001", "todo", "4", "50", "priority: high (Japanese)");
    write("T0002", "todo", "2", "0", "priority: 1");
    write("T0003", "todo", "6", "0", "priority: medium");
    write("T0004", "todo", "3", "0", "priority: high");
    git(&ledger, &["init", "-q", "-b", "main"], "2026-12-23T00:00:00Z");
    git(&ledger, &["add", "-A"], "2026-12-23T00:00:00Z");
    git(&ledger, &["commit", "-qm", "a"], "2026-12-23T01:05:00Z");
    write("T0001", "done", "4", "100", "priority: high (Japanese)");
    write("T0004", "doing", "3", "25", "priority: high");
    git(&ledger, &["add", "-A"], "2026-12-23T00:00:00Z");
    git(&ledger, &["commit", "-qm", "b"], "2026-12-23T02:05:00Z");
    let now = unix(&test, "2026-12-23 12:00");
    let clock = test.now.clone();
    let config = Config {
        places: Places {
                files: Default::default(),
            ledger: ledger.clone(),
            repository: ledger.clone(),
            programs: test.folder.path().join("checks"),
        },
        agents: Agents(test.folder.path().join("projects")),
    };
    test.store =
        Store::open_with_clock(&test.path, Box::new(move || clock.load(Ordering::SeqCst)))
            .unwrap()
            .with(config);
    test.now.store(now, Ordering::SeqCst);
    test.store.mirror().unwrap();
    let history = History::new(test.path.clone(), ledger.clone());
    let burn = {
        let agents = Agents(test.folder.path().join("projects"));
        let epics = Epics::default();
        let around = Around {
            agents: &agents,
            epics: &epics,
            workflow_fault: None,
            roles_fault: None,
            ledger: &ledger,
            repository: &ledger,
            tests: Default::default(),
            now,
        };
        test.store
            .reader()
            .unwrap()
            .burn(&history, &around)
            .unwrap()
    };
    // Two git points and the state now, which is the database state the files reflect.
    assert_eq!(burn.points.len(), 3);
    let taken = &burn.points[1];
    let current = &burn.points[2];
    assert_eq!(taken.at, unix(&test, "2026-12-23 11:05"));
    assert_eq!(current.at, now);
    // The whole point, all and high alike, is the same from the git history and from the database.
    assert_eq!(taken.all, current.all);
    assert_eq!(taken.high, current.high);
    // The git point counts `high (Japanese)` and `1` as high, as the database did.
    let first = &burn.points[0];
    assert_eq!(
        (first.high.states.todo, first.high.count.left, first.high.hours.left),
        (3, 3.0, 7.0)
    );
    assert_eq!(
        (first.all.states.todo, first.all.count.left, first.all.hours.left),
        (4, 4.0, 13.0)
    );
    // At the takeover point T0001 is done and still high; T0002 is high and open; T0003 is not high.
    assert_eq!(
        (taken.high.states.done, taken.high.states.doing, taken.high.states.todo),
        (1, 1, 1)
    );
    assert_eq!((taken.high.count.left, taken.high.hours.left), (2.0, 4.25));
    assert_eq!((taken.high.count.added, taken.high.count.done), (0.0, 1.0));
    assert_eq!((taken.high.hours.added, taken.high.hours.done), (0.0, 2.75));
    assert_eq!(
        (taken.all.states.done, taken.all.states.doing, taken.all.states.todo),
        (1, 1, 2)
    );
    assert_eq!((taken.all.count.left, taken.all.hours.left), (3.0, 10.25));
    assert_eq!((taken.all.count.added, taken.all.count.done), (0.0, 1.0));
    assert_eq!((taken.all.hours.added, taken.all.hours.done), (0.0, 2.75));
}

/// No git history of the old task files at all: the database history alone is used and `chart-history` records why.
#[test]
fn no_git_history_of_old_task_files_records_without_git() {
    let mut test = Test::new();
    let ledger = test.folder.path().join("ledger");
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    for (name, text) in [
        ("gates.tsv", "time\ttask\tverb\tgate\twho\twhat\tback to\n"),
        ("returns.tsv", "batch\ttask\tfirst review\tcause\n"),
        ("scores.tsv", "task\tC\tM\tR\tG\tU\tground\n"),
        ("batches.tsv", "task\tbatch\tground\n"),
    ] {
        std::fs::write(ledger.join(name), text).unwrap();
    }
    std::fs::write(
        ledger.join("tasks/T0001-a.md"),
        file_of("T0001", "todo", "4", "50"),
    )
    .unwrap();
    git(&ledger, &["init", "-q", "-b", "main"], "2026-12-23T00:00:00Z");
    // No commit touches tasks.
    git(&ledger, &["commit", "--allow-empty", "-qm", "init"], "2026-12-23T00:00:00Z");
    let now = unix(&test, "2026-12-23 12:00");
    let clock = test.now.clone();
    let config = Config {
        places: Places {
                files: Default::default(),
            ledger: ledger.clone(),
            repository: ledger.clone(),
            programs: test.folder.path().join("checks"),
        },
        agents: Agents(test.folder.path().join("projects")),
    };
    test.store =
        Store::open_with_clock(&test.path, Box::new(move || clock.load(Ordering::SeqCst)))
            .unwrap()
            .with(config);
    test.now.store(now, Ordering::SeqCst);
    test.store.mirror().unwrap();
    let history = History::new(test.path.clone(), ledger.clone());
    let around_burn = |history: &History, now: i64| {
        let agents = Agents(test.folder.path().join("projects"));
        let epics = Epics::default();
        let around = Around {
            agents: &agents,
            epics: &epics,
            workflow_fault: None,
            roles_fault: None,
            ledger: &ledger,
            repository: &ledger,
            tests: Default::default(),
            now,
        };
        test.store
            .reader()
            .unwrap()
            .burn(&history, &around)
            .unwrap()
    };
    let burn = around_burn(&history, now);
    assert_eq!(burn.points.len(), 1, "the database history alone");
    let reader = test.store.reader().unwrap();
    let rows: Vec<String> = reader
        .connection()
        .prepare("SELECT text FROM setting WHERE name = 'chart-history'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].contains("\"without_git\""), "{}", rows[0]);
    drop(reader);
    // Recorded once: a second read uses the database alone, also when git is gone.
    std::fs::rename(ledger.join(".git"), ledger.join("git-gone")).unwrap();
    let history = History::new(test.path.clone(), ledger.clone());
    assert_eq!(around_burn(&history, now).points.len(), 1);
    let reader = test.store.reader().unwrap();
    let count: i64 = reader
        .connection()
        .query_row(
            "SELECT count(*) FROM setting WHERE name = 'chart-history'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
}

/// Unlike the old file, the database at the last exported change is the base: every change after it, also one made
/// before the backfill and absent from the files, is replayed once on top.
#[test]
fn changes_after_the_last_export_are_replayed_by_the_backfill() {
    let mut test = Test::new();
    let ledger = test.folder.path().join("ledger");
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    for (name, text) in [
        ("gates.tsv", "time\ttask\tverb\tgate\twho\twhat\tback to\n"),
        ("returns.tsv", "batch\ttask\tfirst review\tcause\n"),
        ("scores.tsv", "task\tC\tM\tR\tG\tU\tground\n"),
        ("batches.tsv", "task\tbatch\tground\n"),
    ] {
        std::fs::write(ledger.join(name), text).unwrap();
    }
    let file =
        file_of("T0001", "todo", "4", "50").replace("priority: high", "priority: high (note)");
    std::fs::write(ledger.join("tasks/T0001-a.md"), file).unwrap();
    git(
        &ledger,
        &["init", "-q", "-b", "main"],
        "2026-12-23T00:00:00Z",
    );
    git(&ledger, &["add", "-A"], "2026-12-23T00:00:00Z");
    git(&ledger, &["commit", "-qm", "a"], "2026-12-23T01:05:00Z");
    let imported = unix(&test, "2026-12-23 12:00");
    let changed = unix(&test, "2026-12-23 12:10");
    let ask = unix(&test, "2026-12-23 14:00");
    let clock = test.now.clone();
    let config = Config {
        places: Places {
                files: Default::default(),
            ledger: ledger.clone(),
            repository: ledger.clone(),
            programs: test.folder.path().join("checks"),
        },
        agents: Agents(test.folder.path().join("projects")),
    };
    test.store = Store::open_with_clock(&test.path, Box::new(move || clock.load(Ordering::SeqCst)))
        .unwrap()
        .with(config);
    test.now.store(imported, Ordering::SeqCst);
    test.store.mirror().unwrap();
    test.done(
        "human",
        pm_api::Request::SetMode {
            mode: pm_api::Mode::Service,
        },
    );
    test.store.export().unwrap();
    // After the last export: the estimate changes and a new issue comes, neither written to the files.
    test.now.store(changed, Ordering::SeqCst);
    let version = test.item("T0001", &[])["version"].clone();
    test.done(
        "pm",
        set(
            "T0001",
            serde_json::json!({ "version": version, "estimate_h": 8.0 }),
        ),
    );
    let id = test
        .done(
            "human",
            issue(serde_json::json!({ "title": "After the export", "template": "software", "brief": "b" })),
        )
        .id;
    let version = test.item(&id, &[])["version"].clone();
    test.done(
        "pm",
        set(
            &id,
            serde_json::json!({ "version": version, "estimate_h": 5.0, "priority": "high" }),
        ),
    );

    let history = History::new(test.path.clone(), ledger.clone());
    let agents = Agents(test.folder.path().join("projects"));
    let epics = Epics::default();
    let around = Around {
        agents: &agents,
        epics: &epics,
        workflow_fault: None,
        ledger: &ledger,
        repository: &ledger,
        tests: Default::default(),
        now: ask,
        roles_fault: None,
    };
    let burn = test
        .store
        .reader()
        .unwrap()
        .burn(&history, &around)
        .unwrap();
    let last = burn.points.last().unwrap();
    assert_eq!(last.at, ask);
    // T0001: 8 h at 50 % from the file = 4 h; T0002: 5 h with no task done = 5 h. Both are high in the database.
    assert!((last.all.hours.left - 9.0).abs() < 1e-9, "{:?}", last);
    assert!((last.high.hours.left - 9.0).abs() < 1e-9, "{:?}", last);
    assert_eq!(last.all.count.left, 2.0);
    let path = test
        .store
        .reader()
        .unwrap()
        .path(&history, &around)
        .unwrap();
    assert!(
        path.items.iter().any(|i| i.id == id),
        "the new issue is in the path: {:?}",
        path.items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>()
    );
    // The point of the hour of the changes after the export is kept too.
    assert_eq!(burn.points.len(), 3);
    assert_eq!(burn.points[1].at, changed);
}

/// A taken-over database whose old task files or their git history cannot be read is not backfilled from the database
/// alone, since the figures before the switch would differ: the charts refuse and the database says it was not backfilled.
#[test]
fn missing_old_files_or_git_refuse_rather_than_change_the_figures() {
    let mut test = Test::new();
    let ledger = test.folder.path().join("ledger");
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    for (name, text) in [
        ("gates.tsv", "time\ttask\tverb\tgate\twho\twhat\tback to\n"),
        ("returns.tsv", "batch\ttask\tfirst review\tcause\n"),
        ("scores.tsv", "task\tC\tM\tR\tG\tU\tground\n"),
        ("batches.tsv", "task\tbatch\tground\n"),
    ] {
        std::fs::write(ledger.join(name), text).unwrap();
    }
    std::fs::write(
        ledger.join("tasks/T0001-a.md"),
        file_of("T0001", "todo", "4", "50"),
    )
    .unwrap();
    git(
        &ledger,
        &["init", "-q", "-b", "main"],
        "2026-12-23T00:00:00Z",
    );
    git(&ledger, &["add", "-A"], "2026-12-23T00:00:00Z");
    git(&ledger, &["commit", "-qm", "a"], "2026-12-23T01:05:00Z");
    let now = unix(&test, "2026-12-23 12:00");
    let clock = test.now.clone();
    let config = Config {
        places: Places {
                files: Default::default(),
            ledger: ledger.clone(),
            repository: ledger.clone(),
            programs: test.folder.path().join("checks"),
        },
        agents: Agents(test.folder.path().join("projects")),
    };
    test.store = Store::open_with_clock(&test.path, Box::new(move || clock.load(Ordering::SeqCst)))
        .unwrap()
        .with(config);
    test.now.store(now, Ordering::SeqCst);
    test.store.mirror().unwrap();
    std::fs::remove_dir_all(ledger.join("tasks")).unwrap();
    let history = History::new(test.path.clone(), ledger.clone());
    let refused = history.warm(now).unwrap_err();
    assert!(
        refused.message.contains("not backfilled") && refused.message.contains("task files"),
        "{refused}"
    );
    let reader = test.store.reader().unwrap();
    let stored: String = reader
        .connection()
        .query_row(
            "SELECT text FROM setting WHERE name = 'chart-history' ORDER BY version DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(stored.contains("unavailable"), "{stored}");
    // Marked: a second read does not try the files again, even when they are put back.
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    std::fs::write(
        ledger.join("tasks/T0001-a.md"),
        file_of("T0001", "todo", "4", "50"),
    )
    .unwrap();
    let again = history.warm(now).unwrap_err();
    assert_eq!(again.message, refused.message);

    // A git history which cannot be read refuses the same way.
    let mut test = Test::new();
    let ledger = test.folder.path().join("ledger");
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    for (name, text) in [
        ("gates.tsv", "time\ttask\tverb\tgate\twho\twhat\tback to\n"),
        ("returns.tsv", "batch\ttask\tfirst review\tcause\n"),
        ("scores.tsv", "task\tC\tM\tR\tG\tU\tground\n"),
        ("batches.tsv", "task\tbatch\tground\n"),
    ] {
        std::fs::write(ledger.join(name), text).unwrap();
    }
    std::fs::write(
        ledger.join("tasks/T0002-a.md"),
        file_of("T0002", "todo", "4", "50"),
    )
    .unwrap();
    git(
        &ledger,
        &["init", "-q", "-b", "main"],
        "2026-12-23T00:00:00Z",
    );
    git(&ledger, &["add", "-A"], "2026-12-23T00:00:00Z");
    git(&ledger, &["commit", "-qm", "a"], "2026-12-23T01:05:00Z");
    let now = unix(&test, "2026-12-23 12:00");
    let clock = test.now.clone();
    let config = Config {
        places: Places {
                files: Default::default(),
            ledger: ledger.clone(),
            repository: ledger.clone(),
            programs: test.folder.path().join("checks"),
        },
        agents: Agents(test.folder.path().join("projects")),
    };
    test.store = Store::open_with_clock(&test.path, Box::new(move || clock.load(Ordering::SeqCst)))
        .unwrap()
        .with(config);
    test.now.store(now, Ordering::SeqCst);
    test.store.mirror().unwrap();
    std::fs::rename(ledger.join(".git"), ledger.join("git-gone")).unwrap();
    let history = History::new(test.path.clone(), ledger.clone());
    let refused = history.warm(now).unwrap_err();
    assert!(
        refused.message.contains("not backfilled")
            && refused.message.contains("history of the ledger"),
        "{refused}"
    );
    let reader = test.store.reader().unwrap();
    let stored: String = reader
        .connection()
        .query_row(
            "SELECT text FROM setting WHERE name = 'chart-history' ORDER BY version DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(stored.contains("unavailable"), "{stored}");
}

/// The path and the tree need only the database state of now, not the history of the old files.
#[test]
fn without_a_history_the_path_and_the_tree_are_there() {
    let mut w = World::new();
    let now = w.local("2026-12-31 15:00");
    w.file("T0001 todo 2", "");
    w.commit(now - 3600);
    git(
        &w.ledger,
        &["branch", "-m", "main", "gone"],
        "2026-12-31T14:00:00Z",
    );
    assert!(w.history.warm(now).is_err());
    assert_eq!(w.path(now).hours, Some(2.0));
    assert_eq!(w.wbs(now).items.len(), 1);
    // A change through a request is seen at once.
    w.test.now.store(now, Ordering::SeqCst);
    w.test.done(
        "human",
        pm_api::Request::SetMode {
            mode: pm_api::Mode::Service,
        },
    );
    let version = w.test.item("T0001", &[])["version"].clone();
    w.test.done(
        "pm",
        set(
            "T0001",
            serde_json::json!({ "version": version, "estimate_h": 3.0 }),
        ),
    );
    assert_eq!(w.path(now).hours, Some(3.0));
}

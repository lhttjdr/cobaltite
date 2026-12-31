//! 燃尽图, 新增与完成 and 累积流量图 (DESIGN.md, 7.8): a small ledger with a history.

mod support;

use pm_api::charts::{Burn, Sums};
use pm_core::Agents;
use pm_core::board::{Around, Epics};
use pm_core::charts::History;
use std::path::PathBuf;
use std::process::Command;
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
        let world = World {
            history: History::new(ledger.clone()),
            test,
            ledger,
        };
        world.git(&["init", "-q", "-b", "main"], None);
        world
    }

    fn git(&self, words: &[&str], at: Option<&str>) {
        let mut git = Command::new("git");
        git.arg("-C")
            .arg(&self.ledger)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(words);
        if let Some(at) = at {
            git.env("GIT_COMMITTER_DATE", at).env("GIT_AUTHOR_DATE", at);
        }
        assert!(git.status().unwrap().success(), "{words:?}");
    }

    /// `T0001 todo 4 50 high`, the last ones may be left out; `-`: no estimate. Then more lines of the head.
    fn file(&self, words: &str, more: &str) {
        let w: Vec<&str> = words.split(' ').collect();
        let get = |n: usize, or: &'static str| w.get(n).copied().unwrap_or(or).replace('-', "");
        let text = format!(
            "---\nid: {}\nstate: {}   # x\npriority: {}\nestimate_h: {}\nprogress: {}\n{more}---\nstate: of the text\n",
            w[0],
            w[1].replace('_', "-"),
            get(4, "high"),
            get(2, "-"),
            get(3, "0")
        );
        std::fs::write(self.ledger.join(format!("tasks/{}-a.md", w[0])), text).unwrap();
    }

    fn commit(&self, at: i64) {
        self.git(&["add", "-A"], None);
        self.git(&["commit", "-qm", "a"], Some(&format!("{at} +0000")));
    }

    fn local(&self, at: &str) -> i64 {
        let reader = self.test.store.reader().unwrap();
        let sql = "SELECT unixepoch(?1, 'utc')";
        reader
            .connection()
            .query_row(sql, [at], |r| r.get(0))
            .unwrap()
    }

    fn burn(&self, now: i64) -> Burn {
        let (agents, epics) = (Agents::default(), Epics::default());
        let around = Around {
            agents: &agents,
            epics: &epics,
            workflow_fault: None,
            ledger: &self.ledger,
            repository: &self.ledger,
            now,
        };
        self.test
            .store
            .reader()
            .unwrap()
            .burn(&self.history, &around)
            .unwrap()
    }
}

fn row(s: &Sums) -> [f64; 4] {
    [s.left, s.added, s.done, s.dropped]
}

#[test]
fn left_is_what_was_added_less_what_is_over() {
    let w = World::new();
    let at = w.local("2026-12-23 10:05");
    w.file("T0001 todo 4", "");
    w.file("T0002 running 2 50", "");
    w.file("T0003 planned - 0 low", "");
    w.commit(at);
    // Not the last one of its hour.
    w.file("T0009 todo 99", "");
    w.commit(at + 3600);
    std::fs::remove_file(w.ledger.join("tasks/T0009-a.md")).unwrap();
    w.file("T0001 todo 6 50", "");
    w.file("T0002 merged 2 100", "");
    w.file("T0004 todo 3", "");
    w.commit(at + 3600 + 1800);
    // Not committed.
    w.file("T0001 dropped 6 50", "");
    w.file("T0003 blocked 5 0 low", "");
    w.file("T0005 merge_queue 1 90 low", "");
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
    // 4 to 6 is 2 more, and half of 6 is done; the hour which was left of T0002; 3 new. Then 3 are left out, 5 were not known, 1 is new.
    let hours: Vec<_> = burn.points.iter().map(|p| row(&p.all.hours)).collect();
    assert_eq!(
        hours,
        [
            [5.0, 0.0, 0.0, 0.0],
            [6.0, 5.0, 4.0, 0.0],
            [8.1, 11.0, 4.9, 3.0]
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

    // The answer holds for a minute; then the files are looked at again.
    w.file("T0006 todo -", "");
    assert_eq!(w.burn(at + 7230).points[2].all.count.left, 3.0);
    let later = w.burn(at + 7260);
    assert_eq!(
        (later.points[2].all.count.left, later.without_estimate.high),
        (4.0, 1)
    );
}

#[test]
fn another_priority_is_added_or_goes_and_what_is_opened_again_is_new() {
    let w = World::new();
    let at = w.local("2026-12-23 10:05");
    w.file("T0001 todo 4 0 low", "");
    w.file("T0002 done 2 100", "");
    w.commit(at);
    w.file("T0001 todo 4", "");
    w.file("T0002 todo 2", "");
    w.commit(at + 3600);
    w.file("T0001 todo 4 0 low", "");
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
    let w = World::new();
    let at = |hour: &str| w.local(&format!("2027-01-04 {hour}"));
    let day = "sprint: 2027-01-04\n";
    w.file("T0001 todo 4", "");
    w.file("T0002 todo 2", "sprint: 306\n");
    w.file("T0003 todo 9", "");
    w.commit(at("08:00"));
    w.file("T0001 todo 4", day);
    w.file("T0002 todo 2", day);
    w.commit(at("10:00"));
    w.file("T0001 done 4 100", day);
    w.file("T0002 doing 2 50", day);
    w.file("T0003 todo -", day);
    let sprint = w.burn(at("12:00")).sprint;
    assert_eq!(
        (sprint.id.as_str(), sprint.begin, sprint.end),
        ("2027-01-04", at("09:00"), at("09:00") + 86400)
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
            (at("09:00"), 2, 6.0),
            (at("10:00"), 2, 6.0),
            (at("12:00"), 2, 1.0)
        ]
    );

    std::fs::create_dir(w.ledger.join("sprints")).unwrap();
    for text in [
        "---\ngoal: \"推送 309\"\n---\n",
        "# Sprint\n\n## 目标\n\n推送 309\n",
    ] {
        std::fs::write(w.ledger.join("sprints/2027-01-04.md"), text).unwrap();
        assert_eq!(w.burn(at("12:00")).sprint.goal.as_deref(), Some("推送 309"));
    }
    // It goes on until nine; the first of all had none before it.
    assert_eq!(w.burn(at("08:30") + 86400).sprint.id, "2027-01-04");
    let first = w.burn(w.local("2027-01-01 05:00")).sprint;
    assert_eq!((first.id.as_str(), first.points.len()), ("2027-01-01", 0));
}

#[test]
fn the_issues_of_a_sprint_of_the_service_go_before_those_of_the_files() {
    let w = World::new();
    let at = |hour: &str| w.local(&format!("2027-01-04 {hour}"));
    w.file("T0001 todo 4", "");
    w.file("T0002 todo 2", "sprint: 2027-01-04\n");
    w.commit(at("08:00"));
    let own = rusqlite::Connection::open(&w.test.path).unwrap();
    own.execute_batch("PRAGMA foreign_keys = OFF; INSERT INTO sprint (item, goal, \"from\", \"to\") VALUES ('2027-01-04', '推送 310', 0, 1); INSERT INTO sprint_issue (sprint, issue, chosen) VALUES ('2027-01-04', 'T0001', 'start'), ('2027-01-04', 'T0003', 'not');").unwrap();
    let sprint = w.burn(at("12:00")).sprint;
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
fn a_ledger_which_cannot_be_read_is_told() {
    let w = World::new(); // no commit, so there is no main
    let refused = w.history.warm(0).unwrap_err();
    assert!(
        refused.message.contains("the history of the ledger"),
        "{refused}"
    );
}

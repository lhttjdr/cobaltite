//! The test machines (DESIGN.md, 6.3): which one a run takes, what is wrong, when a held one is freed. The clock is a number
//! which each test sets; no machine, script or file outside of a temporary folder is touched.

use pm_core::machines::{Ask, Folders, Limits, Machines, Outside, Report, Sample, Turn};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

const NOW: i64 = 1_798_800_000;
const MIN: i64 = 60;
const LIMITS: &str = include_str!("../../machines.toml");

struct Pool {
    folder: tempfile::TempDir,
    machines: Machines,
    now: i64,
    /// Processes which are not there any more.
    dead: Arc<Mutex<BTreeSet<i64>>>,
    files: i64,
    outside: Outside,
}

/// A machine of 32 cores with nothing on it, up for an hour.
fn machine(id: &str) -> Sample {
    Sample {
        id: id.into(),
        size: 32,
        state: "running".into(),
        since: NOW - 60 * MIN,
        answers: true,
        processor: Some(50.0),
        load: Some(0.0),
        memory_free_gb: Some(50.0),
        disk_free_gb: Some(100.0),
        disk_percent: Some(40.0),
        ready: true,
        ..Sample::default()
    }
}

fn loaded(id: &str, load: f64) -> Sample {
    Sample {
        load: Some(load),
        ..machine(id)
    }
}

impl Pool {
    fn new() -> Pool {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(folder.path().join("spool")).unwrap();
        let dead: Arc<Mutex<BTreeSet<i64>>> = Arc::default();
        let machines = Pool::open(&folder, &dead, NOW);
        Pool {
            folder,
            machines,
            now: NOW,
            dead,
            files: 0,
            outside: Outside::default(),
        }
    }

    fn open(folder: &tempfile::TempDir, dead: &Arc<Mutex<BTreeSet<i64>>>, now: i64) -> Machines {
        let at = |name: &str| folder.path().join(name);
        let folders = Folders {
            database: at("machines.db"),
            spool: at("spool"),
            reserved: at("reserved"),
            logs: at("logs"),
        };
        let dead = dead.clone();
        Machines::open(
            folders,
            Limits::parse(LIMITS).unwrap(),
            now,
            Box::new(move |p| !dead.lock().unwrap().contains(&p)),
        )
        .unwrap()
    }

    fn with(machines: Vec<Sample>) -> Pool {
        let mut pool = Pool::new();
        pool.report(machines);
        pool
    }

    fn report(&mut self, machines: Vec<Sample>) {
        self.machines
            .report(
                &Report {
                    at: self.now,
                    spent: Some(1.0),
                    spent_day: None,
                    machines,
                },
                self.now,
            )
            .unwrap();
    }

    /// The same machines each minute for so long, with the last report now.
    fn reports(&mut self, minutes: i64, machines: &[Sample]) {
        for n in 0..=minutes {
            self.report(machines.to_vec());
            self.look();
            self.now += if n < minutes { MIN } else { 0 };
        }
    }

    fn reserve(&self, words: &str) {
        std::fs::write(self.folder.path().join("reserved"), words).unwrap();
    }

    /// A report file, as the scripts write them: what is given stands over the usual.
    fn file(&mut self, name: &str, event: &str, more: Value) -> String {
        self.files += 1;
        let request = more["request"].as_str().map_or(
            format!("{}-{}", self.now * 1_000_000 + self.files, self.files),
            str::to_owned,
        );
        let mut run = json!({ "event": event, "request": request, "pid": self.files, "kind": "run", "task": null, "worktree": format!("/w/koopa-rs-{name}"), "command": "cargo test", "wanted": "any", "asked": self.now, "began": null, "ended": null, "exit_code": null });
        run.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        std::fs::write(
            self.folder
                .path()
                .join(format!("spool/{request}-{event}.json")),
            run.to_string(),
        )
        .unwrap();
        request
    }

    /// A run which is under way.
    fn runs(&mut self, name: &str, on: &str) -> String {
        self.file(name, "began", json!({ "machine": on, "began": self.now }))
    }

    fn ran(&mut self, name: &str, command: &str, minutes: i64, exit_code: i64) {
        let began = self.now - minutes * MIN;
        self.file(name, "ended", json!({ "machine": "i-gone", "command": command, "asked": began, "began": began, "ended": self.now, "exit_code": exit_code }));
    }

    fn ask_with(&mut self, name: &str, command: &str, wish: Option<&str>) -> (String, Turn) {
        self.files += 1;
        let request = format!("ask-{name}-{}", self.files);
        let ask = Ask {
            request: request.clone(),
            worktree: format!("/w/koopa-rs-{name}"),
            command: command.into(),
            wish: wish.map(str::to_owned),
        };
        let turn = self.machines.ask(ask, self.now).unwrap();
        (request, turn)
    }

    fn ask(&mut self, name: &str) -> Turn {
        self.ask_with(name, "cargo test", None).1
    }

    fn turn(&mut self, request: &str) -> Turn {
        self.machines.turn(request, None, self.now).unwrap()
    }

    fn look(&mut self) {
        self.machines
            .look_for_problems(&self.outside, self.now)
            .unwrap();
    }

    /// `kind of → owner: action`
    fn problems(&mut self) -> Vec<String> {
        self.look();
        let found = self.machines.problems(None, self.now).unwrap();
        let word = |p: &Value, n: &str| p[n].as_str().unwrap().to_owned();
        found
            .iter()
            .map(|p| {
                format!(
                    "{} {} → {}: {}",
                    word(p, "kind"),
                    word(p, "of"),
                    word(p, "owner"),
                    word(p, "action")
                )
            })
            .collect()
    }

    fn kinds(&mut self) -> Vec<String> {
        self.problems()
            .iter()
            .map(|p| p.split(' ').next().unwrap().to_owned())
            .collect()
    }
}

fn takes(turn: &Turn) -> &str {
    match turn {
        Turn::Machine { machine, .. } => machine,
        other => panic!("{other:?}"),
    }
}

fn waits(turn: &Turn) -> (usize, &str) {
    match turn {
        Turn::Place { place, reason } => (*place, reason),
        other => panic!("{other:?}"),
    }
}

/// Which of the machines a run of t1 takes, or why none.
#[test]
fn the_machine_which_a_run_takes() {
    let life = 180 * MIN;
    let ends_in = |id: &str, minutes: i64| Sample {
        since: NOW + minutes * MIN - life,
        ..machine(id)
    };
    let silent = |id: &str| Sample {
        answers: false,
        load: None,
        ..machine(id)
    };
    let starting = |id: &str, minutes: i64| Sample {
        ready: false,
        since: NOW - minutes * MIN,
        ..machine(id)
    };
    let disk = |id: &str, free: f64| Sample {
        disk_free_gb: Some(free),
        ..machine(id)
    };
    let small = |id: &str| Sample {
        size: 8,
        ..machine(id)
    };
    // Machines, runs on them, the file `reserved`, what comes out.
    type Row<'r> = (
        &'r str,
        Vec<Sample>,
        &'r [&'r str],
        &'r str,
        Result<&'r str, &'r str>,
    );
    let rows: Vec<Row> = vec![
        (
            "the emptiest by load",
            vec![loaded("a", 50.0), loaded("b", 20.0)],
            &[],
            "",
            Ok("b"),
        ),
        (
            "the emptiest by runs",
            vec![machine("a"), machine("b")],
            &["a"],
            "",
            Ok("b"),
        ),
        (
            "the larger of both counts",
            vec![loaded("a", 40.0), machine("b")],
            &["b", "b"],
            "",
            Ok("b"),
        ),
        (
            "a load of just less than 3 x cores",
            vec![loaded("a", 95.9)],
            &[],
            "",
            Ok("a"),
        ),
        (
            "a load of 3 x cores is full",
            vec![loaded("a", 96.0)],
            &[],
            "",
            Err("1 machine full"),
        ),
        (
            "four of five places",
            vec![machine("a")],
            &["a"; 4],
            "",
            Ok("a"),
        ),
        (
            "five of five places",
            vec![machine("a")],
            &["a"; 5],
            "",
            Err("1 machine full"),
        ),
        (
            "two of two places",
            vec![small("a")],
            &["a"; 2],
            "",
            Err("1 machine full"),
        ),
        (
            "of equal ones the larger",
            vec![small("a"), machine("b")],
            &[],
            "",
            Ok("b"),
        ),
        (
            "without its tools for 9 minutes",
            vec![starting("a", 9)],
            &[],
            "",
            Err("1 machine starting"),
        ),
        (
            "without its tools for 10 minutes",
            vec![starting("a", 10)],
            &[],
            "",
            Ok("a"),
        ),
        (
            "no answer",
            vec![silent("a"), loaded("b", 90.0)],
            &[],
            "",
            Ok("b"),
        ),
        (
            "drained",
            vec![machine("a"), loaded("b", 90.0)],
            &[],
            "a drain\n",
            Ok("b"),
        ),
        (
            "held for a delivery",
            vec![machine("a"), loaded("b", 90.0)],
            &[],
            "a b307\n",
            Ok("b"),
        ),
        (
            "held for this one",
            vec![loaded("a", 90.0), machine("b")],
            &[],
            "a t1\n",
            Ok("a"),
        ),
        ("8 GB free", vec![disk("a", 8.0)], &[], "", Ok("a")),
        (
            "less than 8 GB free",
            vec![disk("a", 7.9)],
            &[],
            "",
            Err("1 machine with a full disk"),
        ),
        (
            "never seen: 20 minutes and 5",
            vec![ends_in("a", 25)],
            &[],
            "",
            Ok("a"),
        ),
        (
            "one minute less",
            vec![ends_in("a", 24)],
            &[],
            "",
            Err("1 machine ending too soon for a run of 20 minutes"),
        ),
        (
            "all reasons",
            vec![
                ends_in("a", 3),
                loaded("b", 99.0),
                loaded("c", 120.0),
                silent("d"),
            ],
            &[],
            "",
            Err(
                "1 machine ending too soon for a run of 20 minutes, 2 machines full, 1 machine without an answer",
            ),
        ),
    ];
    for (what, machines, runs, reserved, expected) in rows {
        let mut pool = Pool::with(machines);
        pool.reserve(reserved);
        runs.iter().for_each(|m| drop(pool.runs("other", m)));
        let turn = pool.ask("t1");
        match expected {
            Ok(id) => assert_eq!(takes(&turn), id, "{what}: {turn:?}"),
            Err(why) => assert_eq!(waits(&turn), (1, why), "{what}"),
        }
    }
}

/// A machine which came up a minute ago and answers with its tools gets runs at once, as the reporter of now sends it and as
/// one of before did.
#[test]
fn a_new_machine_with_its_tools_is_ready() {
    for (name, there, taken) in [
        ("ready", true, true),
        ("seeded", true, true),
        ("ready", false, false),
    ] {
        let mut report = json!({
            "at": NOW, "spent": 20.0, "machines": [{
                "id": "new", "size": 32, "state": "running", "since": NOW - MIN, "answers": true, "processor": null, "load": 0.1,
                "memory_free_gb": 58.0, "disk_free_gb": 60.0, "disk_percent": 37.0, "stuck": [],
            }],
        });
        report["machines"][0][name] = json!(there);
        let report: Report = serde_json::from_value(report).unwrap();
        let mut pool = Pool::new();
        pool.machines.report(&report, NOW).unwrap();
        let turn = pool.ask("t1");
        if taken {
            assert_eq!(takes(&turn), "new", "{name}");
        } else {
            assert_eq!(waits(&turn), (1, "1 machine starting"));
        }
    }
}

#[test]
fn a_command_seen_before_gives_its_minutes() {
    let mut pool = Pool::new();
    pool.ran("t9", "long", 40, 0);
    pool.ran("t9", "quick", 2, 0);
    // One that failed at once says nothing of how long it takes.
    pool.now += 1;
    pool.ran("t9", "long", 1, 101);
    let left = |m: i64| Sample {
        since: pool.now + m * MIN - 180 * MIN,
        ..machine("a")
    };
    let (seven, six, forty_five, forty_four) = (left(7), left(6), left(45), left(44));
    for (command, sample, fits) in [
        ("quick", seven, true),
        ("quick", six, false),
        ("long", forty_five, true),
        ("long", forty_four, false),
    ] {
        pool.report(vec![sample]);
        let turn = pool.ask_with("t1", command, None).1;
        assert_eq!(
            matches!(turn, Turn::Machine { .. }),
            fits,
            "{command}: {turn:?}"
        );
        // Nobody waits in a new one, and nothing was given.
        pool.machines = Pool::open(&pool.folder, &pool.dead, pool.now);
    }
}

#[test]
fn a_wish_and_the_last_machine_are_taken_when_half_full() {
    for (load, taken) in [(48.0, "b"), (49.0, "a")] {
        let mut pool = Pool::with(vec![machine("a"), loaded("b", load)]);
        assert_eq!(
            takes(&pool.ask_with("t1", "x", Some("b")).1),
            taken,
            "asked for, load {load}"
        );
        let mut pool = Pool::with(vec![machine("a"), loaded("b", load)]);
        pool.file(
            "t1",
            "ended",
            json!({ "machine": "b", "began": NOW - 60, "ended": NOW - 30, "exit_code": 0 }),
        );
        assert_eq!(takes(&pool.ask("t1")), taken, "ran there last, load {load}");
    }
    // `any` is no wish.
    let mut pool = Pool::with(vec![machine("a")]);
    assert_eq!(takes(&pool.ask_with("t1", "x", Some("any")).1), "a");
}

#[test]
fn an_old_report_is_not_known_while_the_service_answers() {
    let not_known = |pool: &mut Pool| match pool.ask("t1") {
        Turn::NotKnown { not_known } => not_known,
        other => panic!("{other:?}"),
    };
    let mut pool = Pool::new();
    assert_eq!(not_known(&mut pool), "there is no report of the machines");
    pool.report(vec![machine("a")]);
    pool.now += 2 * MIN;
    assert_eq!(takes(&pool.ask("t1")), "a");
    pool.now += 1;
    assert_eq!(not_known(&mut pool), "the last report is 2 minutes old");
    pool.report(vec![Sample {
        answers: false,
        ..machine("a")
    }]);
    assert_eq!(
        not_known(&mut pool),
        "no machine answered in the last report"
    );
    // A report of another time is refused: a wrong clock must not make an old one new.
    let report = Report {
        at: pool.now + 6 * MIN,
        spent: None,
        spent_day: None,
        machines: vec![machine("a")],
    };
    assert!(pool.machines.report(&report, pool.now).is_err());
}

#[test]
fn what_was_given_counts_at_once_and_for_a_minute() {
    let mut pool = Pool::with(vec![machine("a"), machine("b")]);
    let (first, second) = (
        pool.ask_with("t1", "x", None),
        pool.ask_with("t2", "x", None),
    );
    assert_eq!(
        (takes(&first.1), takes(&second.1)),
        ("a", "b"),
        "in the same second"
    );
    // The answer was lost: the same machine, and it does not count twice.
    assert_eq!(takes(&pool.turn(&first.0)), "a");
    let mut pool = Pool::with(vec![Sample {
        size: 8,
        ..machine("a")
    }]);
    pool.runs("other", "a");
    let given = pool.ask_with("t1", "x", None);
    assert_eq!(takes(&given.1), "a");
    let (waiting, turn) = pool.ask_with("t2", "x", None);
    assert_eq!(waits(&turn), (1, "1 machine full"));
    pool.now += MIN;
    assert_eq!(waits(&pool.turn(&waiting)).0, 1);
    pool.now += 1;
    assert_eq!(takes(&pool.turn(&waiting)), "a", "t1 never began");
}

#[test]
fn a_delivery_is_first_and_nobody_waits_behind_one_who_cannot_go() {
    let full = || Sample {
        size: 8,
        ..machine("a")
    };
    let mut pool = Pool::with(vec![full()]);
    let runs = [pool.runs("x", "a"), pool.runs("y", "a")];
    let (first, _) = pool.ask_with("t1", "x", None);
    pool.now += 1;
    let (delivery, turn) = pool.ask_with("b307-x", "x", None);
    assert_eq!(waits(&turn), (1, "1 machine full"));
    assert_eq!(
        waits(&pool.turn(&first)),
        (2, "1 machine full; before it: b307-x")
    );
    // One place gets free: it is for the delivery, also when the other one asks first.
    pool.file("x", "ended", json!({ "request": runs[0], "machine": "a", "began": NOW, "ended": pool.now, "exit_code": 0 }));
    assert_eq!(waits(&pool.turn(&first)).0, 2);
    assert_eq!(takes(&pool.turn(&delivery)), "a");
    // A long one which fits nowhere holds nobody up.
    let mut pool = Pool::new();
    pool.ran("t9", "long", 100, 0);
    pool.report(vec![Sample {
        since: NOW - 120 * MIN,
        ..machine("a")
    }]);
    assert_eq!(waits(&pool.ask_with("t1", "long", None).1).0, 1);
    assert_eq!(takes(&pool.ask("t2")), "a");
}

#[test]
fn a_script_whose_machine_has_no_place_or_which_is_gone() {
    let mut pool = Pool::with(vec![machine("a"), loaded("b", 60.0)]);
    let (request, turn) = pool.ask_with("t1", "x", None);
    assert_eq!(takes(&turn), "a");
    let again =
        |pool: &mut Pool, full: &str| pool.machines.turn(&request, Some(full), pool.now).unwrap();
    assert_eq!(takes(&again(&mut pool, "a")), "b");
    assert_eq!(
        waits(&again(&mut pool, "b")),
        (1, "2 machines without a free place")
    );
    pool.now += MIN;
    assert_eq!(
        takes(&pool.turn(&request)),
        "a",
        "after a minute it is tried again"
    );
    // One which asked last 90 seconds ago has given up.
    let (gone, _) = pool.ask_with("t2", "x", None);
    pool.now += 91;
    let refused = pool.machines.turn(&gone, None, pool.now).unwrap_err();
    assert_eq!(refused.error, pm_api::Code::NotFound);
}

#[test]
fn a_killed_script_frees_its_place() {
    let mut pool = Pool::with(vec![Sample {
        size: 8,
        ..machine("a")
    }]);
    pool.runs("x", "a");
    pool.runs("y", "a");
    let (waiting, turn) = pool.ask_with("t1", "x", None);
    assert_eq!(waits(&turn).0, 1);
    pool.dead.lock().unwrap().insert(1);
    assert_eq!(takes(&pool.turn(&waiting)), "a");
    let tests = pool.machines.tests(Some("over"), pool.now).unwrap();
    assert_eq!(
        (
            &tests["tests"][0]["name"],
            &tests["tests"][0]["exit_code"],
            tests["tests"][0]["gone"].is_i64()
        ),
        (&json!("x"), &Value::Null, true)
    );
}

#[test]
fn a_full_test_keeps_its_machines() {
    // Reported by pool-merge.sh.
    let mut pool = Pool::with(vec![machine("a"), loaded("b", 90.0)]);
    pool.file(
        "b307",
        "began",
        json!({ "kind": "delivery", "machine": "a", "began": NOW, "command": "pool-merge.sh" }),
    );
    assert_eq!(takes(&pool.ask("t1")), "b");
    // By the folder of one which reports nothing, until its verdict.
    let mut pool = Pool::with(vec![machine("a"), loaded("b", 90.0)]);
    let folder = pool.folder.path().join("logs/pm-20261231-190000");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("id1"), "a\n").unwrap();
    std::fs::write(folder.join("summary.txt"), "[3] gate: green\n").unwrap();
    pool.now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let fresh = |id: &str, load: f64, now: i64| Sample {
        since: now - 60 * MIN,
        ..loaded(id, load)
    };
    pool.report(vec![fresh("a", 0.0, pool.now), fresh("b", 90.0, pool.now)]);
    assert_eq!(takes(&pool.ask("t1")), "b");
    std::fs::write(folder.join("summary.txt"), "pm_green=yes\n").unwrap();
    assert_eq!(takes(&pool.ask("t2")), "a");
}

/// Each problem just before and at its limit, with its one owner and its one action.
#[test]
fn each_problem_at_its_limit() {
    let bad = |m: Sample, f: fn(&mut Sample)| {
        let mut m = m;
        f(&mut m);
        m
    };
    // The reporter: the minutes since its last report.
    let mut pool = Pool::with(vec![machine("a")]);
    pool.now += 3 * MIN;
    assert_eq!(pool.kinds(), Vec::<String>::new());
    pool.now += 1;
    assert_eq!(
        pool.problems(),
        ["reporter  → dispatcher: systemctl --user restart pm-pool-report"]
    );
    // The service was away meanwhile: nothing could be reported.
    pool.now += 60 * MIN;
    pool.machines = Pool::open(&pool.folder, &pool.dead, pool.now);
    assert_eq!(pool.kinds(), Vec::<String>::new());

    // One machine without an answer, by minutes and by the second sign.
    let silent = |banner: bool| Sample {
        answers: false,
        banner: Some(banner),
        ..machine("a")
    };
    for (minutes, banner, expected) in [
        (2, false, vec![]),
        (3, false, vec!["silent a → pm: pm machine drain a"]),
        (30, true, vec![]),
    ] {
        let mut pool = Pool::new();
        pool.reports(minutes, &[silent(banner), machine("b"), machine("c")]);
        assert_eq!(pool.problems(), expected, "{minutes} {banner}");
    }
    // Several at once, or the only one: the fault can be here.
    let network = "network  → dispatcher: look at the connection from here";
    let mut pool = Pool::new();
    pool.reports(
        20,
        &[
            silent(false),
            Sample {
                answers: false,
                banner: Some(false),
                ..machine("b")
            },
            machine("c"),
        ],
    );
    assert_eq!(pool.problems(), [network]);
    let mut pool = Pool::with(vec![silent(false)]);
    assert_eq!(pool.problems(), [network]);

    // The disk, 3 minutes after it was tidied.
    let disk = "disk a → dispatcher: pm machine drain a";
    let rows: [(&str, i64, Sample, Vec<&str>); 5] = [
        (
            "87.9 %",
            3,
            bad(machine("a"), |m| m.disk_percent = Some(87.9)),
            vec![],
        ),
        (
            "88 %",
            3,
            bad(machine("a"), |m| m.disk_percent = Some(88.0)),
            vec![disk],
        ),
        (
            "not tidied yet",
            2,
            bad(machine("a"), |m| m.disk_percent = Some(88.0)),
            vec![],
        ),
        (
            "12 GB",
            3,
            bad(machine("a"), |m| m.disk_free_gb = Some(12.0)),
            vec![],
        ),
        (
            "less",
            3,
            bad(machine("a"), |m| m.disk_free_gb = Some(11.9)),
            vec![disk],
        ),
    ];
    for (what, minutes, sample, expected) in rows {
        let mut pool = Pool::new();
        pool.reports(minutes, &[sample]);
        assert_eq!(pool.problems(), expected, "{what}");
    }

    // The memory, as it is now.
    for (free, expected) in [
        (4.0, vec![]),
        (3.9, vec!["memory a → dispatcher: pm machine drain a"]),
    ] {
        let sample = Sample {
            memory_free_gb: Some(free),
            ..machine("a")
        };
        assert_eq!(Pool::with(vec![sample]).problems(), expected, "{free}");
    }

    // Idle, 10 minutes below 30 %.
    let idle = |p: f64| Sample {
        processor: Some(p),
        ..machine("a")
    };
    for (minutes, processor, expected) in [
        (9, 29.0, vec![]),
        (10, 30.0, vec![]),
        (
            10,
            29.0,
            vec!["idle a → pm: ~/.cobaltite/ec2/pool.sh down a"],
        ),
    ] {
        let mut pool = Pool::new();
        pool.reports(minutes, &[idle(processor)]);
        assert_eq!(pool.problems(), expected, "{minutes} {processor}");
    }

    // The money of the day with what is still to come: 2 hours of 0.80 USD.
    for (spent, expected) in [(43.3, vec![]), (43.4, vec!["money"])] {
        let mut pool = Pool::new();
        pool.machines
            .report(
                &Report {
                    at: NOW,
                    spent: Some(spent),
                    spent_day: None,
                    machines: vec![machine("a")],
                },
                NOW,
            )
            .unwrap();
        assert_eq!(pool.kinds(), expected, "{spent}");
    }

    // A program which does not end: of the user of its task, else of the PM.
    let mut pool = Pool::with(vec![bad(machine("a"), |m| {
        m.stuck = vec!["t1213-x three_ways".into(), "board java".into()]
    })]);
    pool.outside.users.insert("T1213".into(), "java-b".into());
    let owners: Vec<_> = pool
        .problems()
        .iter()
        .map(|p| {
            p.split(" → ")
                .nth(1)
                .unwrap()
                .split(':')
                .next()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(owners, ["java-b", "pm"]);
}

#[test]
fn what_asks_for_one_more_machine() {
    let full = || loaded("a", 120.0);
    let up = "dispatcher: pm machine propose up 32";
    for (name, minutes) in [("t1", 15), ("b307", 5)] {
        let mut pool = Pool::with(vec![full()]);
        pool.reserve(&format!("a {name}\n")); // so that the delivery has one, which is no matter here
        let (request, _) = pool.ask_with(name, "x", None);
        for n in 1..=minutes {
            pool.now += MIN;
            pool.report(vec![full()]);
            assert_eq!(waits(&pool.turn(&request)).0, 1);
            let expected = if n < minutes {
                vec![]
            } else {
                vec![format!("long_wait  → {up}")]
            };
            assert_eq!(pool.problems(), expected, "{name} after {n} minutes");
        }
        // Not while one is starting.
        pool.report(vec![
            full(),
            Sample {
                state: "pending".into(),
                since: pool.now,
                answers: false,
                ..machine("b")
            },
        ]);
        assert_eq!(pool.kinds(), Vec::<String>::new());
    }
    // Near its end: only when it is missed.
    let ends = |m: i64| Sample {
        since: NOW + m * MIN - 180 * MIN,
        ..machine("a")
    };
    for (minutes, reserved, expected) in [
        (20, "", vec![]),
        (21, "a b307\n", vec![]),
        (20, "a b307\n", vec![format!("near_end a → {up}")]),
    ] {
        let mut pool = Pool::with(vec![ends(minutes)]);
        pool.reserve(reserved);
        assert_eq!(pool.problems(), expected, "{minutes} {reserved}");
    }
    // A delivery which asks for runs has a machine of its own: the emptiest, or one more.
    let mut pool = Pool::with(vec![loaded("a", 30.0), loaded("b", 10.0)]);
    pool.runs("b307-x", "a");
    assert_eq!(
        pool.problems(),
        ["delivery b307 → dispatcher: pm machine hold b b307"]
    );
    pool.outside.over = vec!["b307".into()];
    assert_eq!(pool.kinds(), Vec::<String>::new());
    pool.outside.over.clear();
    pool.reserve("a drain\nb b306\n");
    assert_eq!(pool.problems(), [format!("delivery b307 → {up}")]);
    pool.reserve("b b307\n");
    assert_eq!(pool.kinds(), Vec::<String>::new());
    // It is held for hours: the most time left counts, before a machine which is full, and none which ends within 20 minutes.
    let busy = |minutes: i64, load: f64| Sample {
        id: "b".into(),
        load: Some(load),
        ..ends(minutes)
    };
    for (first, second, action) in [
        (ends(20), busy(21, 60.0), "pm machine hold b b307"),
        (ends(21), busy(20, 60.0), "pm machine hold a b307"),
        (ends(90), busy(91, 95.0), "pm machine hold b b307"),
        (ends(90), busy(91, 96.0), "pm machine hold a b307"),
        (ends(90), busy(90, 1.0), "pm machine hold a b307"),
        (ends(20), busy(20, 1.0), "pm machine propose up 32"),
        (ends(20), busy(90, 96.0), "pm machine propose up 32"),
    ] {
        let mut pool = Pool::with(vec![first, second]);
        pool.runs("b307-x", "elsewhere");
        let expected = [format!("delivery b307 → dispatcher: {action}")];
        assert_eq!(pool.problems(), expected);
    }
    // All are full: one more is needed.
    let mut pool = Pool::with(vec![loaded("a", 96.0), loaded("b", 200.0)]);
    pool.runs("b307-x", "elsewhere");
    assert_eq!(pool.problems(), [format!("delivery b307 → {up}")]);
}

/// What is no problem, though it looks like one.
#[test]
fn what_is_no_problem() {
    let quiet = || Sample {
        processor: Some(1.0),
        ..machine("a")
    };
    let mut held = Pool::new();
    held.reserve("a b307\n");
    held.runs("b307", "elsewhere");
    held.reports(14, &[quiet()]);
    assert_eq!(held.kinds(), Vec::<String>::new(), "held, without work");
    let mut test = Pool::new();
    test.file(
        "b307",
        "began",
        json!({ "kind": "delivery", "machine": "a", "began": NOW }),
    );
    test.reports(30, &[quiet()]);
    assert_eq!(
        test.kinds(),
        Vec::<String>::new(),
        "under a full test, without a run of pool-run.sh"
    );
    let mut starting = Pool::new();
    starting.reports(
        9,
        &[Sample {
            ready: false,
            since: NOW,
            ..quiet()
        }],
    );
    assert_eq!(starting.kinds(), Vec::<String>::new(), "starting");
    let mut overloaded = Pool::new();
    overloaded.reports(30, &[loaded("a", 225.0), machine("b")]);
    assert_eq!(
        overloaded.kinds(),
        Vec::<String>::new(),
        "overloaded: it gets nothing new"
    );
}

#[test]
fn a_held_machine_is_given_back() {
    let freed = |pool: &Pool| pool.machines.to_free(&pool.outside, pool.now).unwrap();
    let mut pool = Pool::new();
    pool.reserve("a b307\n");
    pool.look();
    pool.reports(14, &[machine("a")]);
    assert_eq!((pool.kinds(), freed(&pool)), (vec![], vec![]));
    pool.now += MIN;
    pool.report(vec![machine("a")]);
    assert_eq!(
        pool.problems(),
        ["held_idle a → dispatcher: pm machine free a"]
    );
    pool.now += 5 * MIN - 1;
    assert_eq!(freed(&pool), vec![]);
    pool.now += 1;
    assert_eq!(
        freed(&pool),
        [(
            "a".to_owned(),
            "b307 asked for nothing for 20 minutes".to_owned()
        )]
    );
    // Something of it waits or runs: the time begins again with its end.
    let request = pool.runs("b307-x", "a");
    pool.look();
    assert_eq!(freed(&pool), vec![]);
    pool.now += 60 * MIN;
    assert_eq!(freed(&pool), vec![]);
    let (began, ended) = (pool.now - 60 * MIN, pool.now);
    pool.file("b307-x", "ended", json!({ "request": request, "machine": "a", "asked": began, "began": began, "ended": ended, "exit_code": 0 }));
    pool.look();
    pool.now += 20 * MIN - 1;
    assert_eq!(freed(&pool), vec![]);
    // Pushed or given up: at once.
    pool.outside.over = vec!["b307".into()];
    assert_eq!(
        freed(&pool),
        [("a".to_owned(), "b307 is pushed or given up".to_owned())]
    );
    pool.outside.over.clear();
    // Freed, it is not asked for again until the delivery asks for a run.
    pool.now -= 15 * MIN;
    pool.runs("b307-y", "b");
    pool.now += 1;
    pool.report(vec![machine("a")]);
    pool.machines.reserve("a", "", false, pool.now).unwrap();
    assert!(!pool.kinds().contains(&"delivery".to_owned()));
    pool.now += 1;
    pool.runs("b307-y", "b");
    assert!(pool.kinds().contains(&"delivery".to_owned()));
}

#[test]
fn a_problem_which_was_taken_up_wakes_nobody_until_it_stays() {
    let mut pool = Pool::with(vec![machine("a")]);
    pool.runs("b307", "a");
    pool.look();
    let of =
        |pool: &mut Pool, owner: &str| pool.machines.problems(Some(owner), pool.now).unwrap().len();
    assert_eq!((of(&mut pool, "dispatcher"), of(&mut pool, "pm")), (1, 0));
    let number = pool.machines.problems(None, pool.now).unwrap()[0]["number"]
        .as_i64()
        .unwrap();
    pool.machines.take(number, "dispatcher", pool.now).unwrap();
    assert_eq!((of(&mut pool, "dispatcher"), of(&mut pool, "pm")), (0, 0));
    pool.reports(9, &[machine("a")]);
    assert_eq!((of(&mut pool, "dispatcher"), of(&mut pool, "pm")), (0, 0));
    pool.now += MIN;
    pool.report(vec![machine("a")]);
    pool.look();
    assert_eq!(
        (of(&mut pool, "dispatcher"), of(&mut pool, "pm")),
        (0, 1),
        "it goes to the PM"
    );
    // Over; back within 10 minutes it is the same one, later a new one.
    pool.reserve("a b307\n");
    assert_eq!(pool.kinds(), Vec::<String>::new());
    assert!(!pool.machines.stands(number).unwrap());
    pool.reserve("");
    pool.look();
    assert!(pool.machines.stands(number).unwrap());
    // While the files rule the PM has every one.
    let mut pool = Pool::with(vec![machine("a")]);
    pool.outside.mirror = true;
    pool.runs("b307", "a");
    pool.look();
    assert_eq!((of(&mut pool, "dispatcher"), of(&mut pool, "pm")), (0, 1));
}

#[test]
fn one_more_machine_within_the_limits() {
    let mut pool = Pool::with(vec![machine("a")]);
    assert_eq!(
        pool.machines.one_more(32, NOW),
        "1 machine of 7 up; 1.0 spent + 1.6 still to come + 2.4 for this one = 5.0 of 45 USD; within the limits"
    );
    let report = |spent: f64, n: usize| Report {
        at: NOW,
        spent: Some(spent),
        spent_day: None,
        machines: (0..n).map(|i| machine(&format!("m{i}"))).collect(),
    };
    for (spent, n, beyond) in [
        (41.0, 1, false),
        (41.1, 1, true),
        (1.0, 6, false),
        (1.0, 7, true),
    ] {
        pool.machines.report(&report(spent, n), NOW).unwrap();
        assert_eq!(
            pool.machines
                .one_more(32, NOW)
                .contains("BEYOND THE LIMITS"),
            beyond,
            "{spent} {n}"
        );
    }
}

#[test]
fn the_state_and_the_files_of_the_pool() {
    let mut pool = Pool::with(vec![machine("a")]);
    pool.runs("t1", "a");
    pool.machines.look_again(pool.now).unwrap();
    let state = pool.machines.state(None, pool.now).unwrap();
    assert_eq!(
        (
            &state["machines"][0]["full"],
            &state["machines"][0]["runs"][0]["name"],
            &state["machines"][0]["left"]
        ),
        (&json!(20.0), &json!("t1"), &json!(120))
    );
    let number = state["number"].as_i64();
    assert_eq!(
        pool.machines.state(number, pool.now).unwrap(),
        json!({ "number": number }),
        "nothing is new"
    );
    pool.report(vec![machine("a")]);
    assert!(pool.machines.state(number, pool.now).unwrap()["machines"].is_array());
    // Lines by hand stay, and one machine has one name and one sign of draining.
    pool.reserve("# by hand\nx b306\n");
    for (machine, name, on) in [
        ("a", "b307", true),
        ("a", "drain", true),
        ("a", "b308", true),
        ("x", "drain", false),
    ] {
        pool.machines.reserve(machine, name, on, pool.now).unwrap();
    }
    assert_eq!(
        pool.machines.reserved(),
        [("x", "b306"), ("a", "drain"), ("a", "b308")].map(|(m, n)| (m.to_owned(), n.to_owned()))
    );
    pool.machines.reserve("a", "", false, pool.now).unwrap();
    assert_eq!(
        pool.machines.reserved().len(),
        2,
        "free leaves the draining"
    );
    // What is old goes, the rest stays; a restart takes the files up once more and changes nothing.
    let before = pool.machines.tests(None, pool.now).unwrap();
    pool.machines = Pool::open(&pool.folder, &pool.dead, pool.now);
    assert_eq!(pool.machines.tests(None, pool.now).unwrap(), before);
    pool.machines.tidy_up(pool.now + 3 * 24 * 60 * MIN).unwrap();
    let left = std::fs::read_dir(pool.folder.path().join("spool"))
        .unwrap()
        .count();
    assert_eq!(left, 1, "only the folder `taken`");
}

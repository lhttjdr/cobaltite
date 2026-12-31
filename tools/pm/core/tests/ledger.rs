//! Taking over the ledger of files, following it, and writing it back (DESIGN.md, section 11).

mod support;

use pm_api::*;
use pm_core::{Agents, Config, Places, Snapshot, Store, backup, dump, replay};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use support::*;

/// A repository with a ledger, in which each line of 11.3 stands once.
struct Ledger {
    folder: tempfile::TempDir,
}

const TASKS: [(&str, &str); 8] = [
    // In work: study and design by the rules of today, a return, a session, claims with words and braces.
    (
        "tasks/T0101-in-work.md",
        "---\nid: T0101\ntitle: \"In \\\"work\\\"\"\nshort: \"做\"\nstate: doing\npriority: high (raised by the user)\nsize: M\nestimate_h: 4\nowner: runtime-engineer\nactual_min: 30\nbatch:\nsprint: 306\nfrom_sprint: 303\ndepends: [T0102 (same files), batch 212]\nafter: [T0103]\nclaims:\n  - crates/x/**\n  - docs/{,zh/}a.md (rows 1, 2)\ncommits: [9e041c978]\nprogress: 90\nkind: code\nphases: [study, design, code, unit]\n---\n\n## Brief\n\nDo it.\n\n```\n## no heading\n```\n\n## Log\n\n- 2026-12-30 09:00 pm: created.\n- 2026-12-30 10:00 task-investigator: studied\n  in two lines\n- entered without a date\n\n## Time\n\n- 2026-12-30 09:10 → 09:40 task-investigator (30 min)\n- round 2: counted in T0102\n\n## Result\n",
    ),
    (
        "tasks/T0102-blocked.md",
        "---\nid: T0102\ntitle: Blocked\nstate: blocked\npriority: 2\nsize: S\nestimate_h:\nowner: general-purpose (design)\ndepends: []\nclaims: []\nprogress: 0\nkind: docs\nphases: [research, write, review]\n---\n\n## Brief\n\nx\n\n## Log\n\n- 2026-12-30 09:00 pm: blocked: which page holds?\n",
    ),
    (
        "tasks/T0103-through.md",
        "---\nid: T0103\ntitle: Through\nstate: merge-queue\npriority: medium\nsize: S\nestimate_h: 1.5\nbatch: 306\ndepends: []\nclaims: []\nprogress: 100\nkind: code\nphases: [study, design, code, unit]\n---\n\n## Brief\n\nx\n",
    ),
    (
        "tasks/T0104-small.md",
        "---\nid: T0104\ntitle: Small\nstate: doing\npriority: low\nsize: S\nestimate_h: 1\ndepends: []\nclaims: []\nprogress: 40\nparent: T0101\n---\n\n## Brief\n\nx\n",
    ),
    // Closed, old: no line in gates.tsv, the old word, a field twice, a line without a field, a heading twice, a session left open.
    (
        "tasks/done/T0001-old.md",
        "---\nid: T0001\ntitle: Old\nstate: merged\npriority: 1\nsize: L\nestimate_h: 2\nactual_min: 99\nbranch: a\nbranch: b\n07ec10f57 5798c5512\ndepends: []\n---\n\n## Brief\n\nx\n\n## Notes for others\n\none\n\n## Notes for others\n\ntwo\n\n## Log\n\n- 2026-12-22 10:00 runtime-engineer: done\n\n## Time\n\n- 2026-12-22 09:00 → (open) runtime-engineer\n",
    ),
    // Closed, with lines of which one has no pass.
    (
        "tasks/done/T0002-lines.md",
        "---\nid: T0002\ntitle: Lines\nstate: merged\npriority: high\nsize: M\nestimate_h: 2\nbatch: 300\ndepends: []\n---\n\n## Brief\n\nx\n",
    ),
    (
        "tasks/done/T0003-dropped.md",
        "---\nid: T0003\ntitle: Dropped\nstate: dropped\npriority: low\nsize: M\nestimate_h: 2\ndepends: []\n---\n\n## Brief\n\nx\n",
    ),
    ("tasks/done/T0003-afc.out", "not a text"),
];

const GATES: &str = "time\ttask\tverb\tgate\twho\twhat\tback to
2026-12-30 09:40\tT0101\tsubmit\tstudy\ttask-investigator\tstudies/T0101.md\t
2026-12-30 09:50\tT0101\tpass\tstudy\tfeasibility-checker\tall\t
2026-12-30 10:00\tT0101\tsubmit\tdesign\tinternal-designer\trows\t
2026-12-30 10:10\tT0101\treturn\tdesign\tdesign-reviewer\trow 3\t
2026-12-30 10:20\tT0101\tsubmit\tdesign\tinternal-designer\trows again\t
2026-12-30 10:30\tT0101\tpass\tdesign\tdesign-reviewer\tall\t
2026-12-30 10:25\tT0104\tsubmit\tdesign\truntime-engineer\tsmall: one row\t
2026-12-30 09:00\tT0103\tsubmit\tstudy\ta5cee3df765e500a6\ts\t
2026-12-30 09:01\tT0103\tpass\tstudy\tfeasibility-checker\ts\t
2026-12-30 09:02\tT0103\tsubmit\tdesign\tinternal-designer\ts\t
2026-12-30 09:03\tT0103\tpass\tdesign\tdesign-reviewer\ts\t
2026-12-30 09:04\tT0103\tsubmit\tcode\truntime-engineer\ts\t
2026-12-30 09:05\tT0103\tpass\tcode\trules-reviewer\ts\t
2026-12-30 09:06\tT0103\tsubmit\tunit\truntime-engineer\ts\t
2026-12-30 09:07\tT0103\treturn\tunit\ttest-reviewer\tred\tcode
2026-12-30 09:08\tT0103\tsubmit\tcode\truntime-engineer\ts\t
2026-12-30 09:09\tT0103\tpass\tcode\trules-reviewer\ts\t
2026-12-30 09:10\tT0103\tsubmit\tunit\truntime-engineer\ts\t
2026-12-30 09:11\tT0103\tpass\tunit\ttest-reviewer\ts\t
2026-12-29 20:00\tT0002\tsubmit\tdesign\tinternal-designer\ts\t
2026-12-29 20:10\tT0002\tpass\tdesign\tdesign-reviewer\ts\t
2026-12-31 09:00\tB306\tsubmit\titdesign\tintegration-designer\tit/B306.md\t
2026-12-31 09:10\tB306\tpass\titdesign\tdesign-reviewer\tall\t
";

fn git(at: &Path, words: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(words)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{words:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

impl Ledger {
    fn new() -> Ledger {
        let ledger = Ledger {
            folder: tempfile::tempdir().unwrap(),
        };
        for folder in ["tasks/done", "selfcheck", "it"] {
            std::fs::create_dir_all(ledger.path().join(folder)).unwrap();
        }
        for (path, text) in TASKS {
            ledger.write(path, text);
        }
        std::fs::write(
            ledger.path().join("tasks/done/T0003-afc.out"),
            [0xff, 0xfe, 0x00, 0x41],
        )
        .unwrap();
        ledger.write("gates.tsv", GATES);
        ledger.write("returns.tsv", "batch\ttask\tfirst review\tcause of each return\n300\tT0002\treturn\tcase missed\n300\tT0001 (2nd)\tpass\t\n300\tjoin\treturn\tthe merge\n");
        ledger.write("scores.tsv", "task\tC\tM\tR\tG\tU\tground\nT0101\t6\t2\t6\t0\t6\tp. 31\nT0104\t4\t4\t4\t4\t4\tp. 32\n");
        ledger.write("batches.tsv", "task\tbatch\tground\nT0001\t187\ttext\n");
        ledger.write("README.md", "The rules.\n");
        git(ledger.folder.path(), &["init", "-q", "-b", "main"]);
        // The state of T0101 has a history in git: todo, then doing.
        let now = ledger.read("tasks/T0101-in-work.md");
        ledger.write(
            "tasks/T0101-in-work.md",
            &now.replace("state: doing", "state: planned"),
        );
        ledger.commit("2026-12-30T08:00:00Z");
        ledger.write("tasks/T0101-in-work.md", &now);
        ledger.commit("2026-12-30T08:30:00Z");
        ledger
    }

    fn path(&self) -> PathBuf {
        self.folder.path().join(".claude/ledger")
    }

    fn write(&self, path: &str, text: &str) {
        std::fs::write(self.path().join(path), text).unwrap();
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.path().join(path)).unwrap()
    }

    fn change(&self, path: &str, from: &str, to: &str) {
        let text = self.read(path);
        assert!(text.contains(from), "{path} has no {from}");
        self.write(path, &text.replacen(from, to, 1));
    }

    fn commit(&self, at: &str) {
        git(self.folder.path(), &["add", "-A"]);
        let done = Command::new("git")
            .arg("-C")
            .arg(self.folder.path())
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-qm",
                "x",
            ])
            .env("GIT_COMMITTER_DATE", at)
            .env("GIT_AUTHOR_DATE", at)
            .status()
            .unwrap();
        assert!(done.success());
    }

    /// A service with a database of its own, for these files.
    fn service(&self) -> Test {
        let mut test = Test::new();
        self.attach(&mut test);
        test
    }

    fn attach(&self, test: &mut Test) {
        let places = Places {
            ledger: self.path(),
            repository: self.folder.path().to_owned(),
            programs: test.folder.path().join("checks"),
        };
        let clock = test.now.clone();
        let store = Store::open_with_clock(
            &test.path,
            Box::new(move || clock.load(std::sync::atomic::Ordering::SeqCst)),
        )
        .unwrap();
        test.store = store.with(Config {
            places,
            agents: Agents(test.folder.path().join("projects")),
        });
    }

    fn taken_over(&self) -> Test {
        let mut test = self.service();
        assert!(test.store.mirror().unwrap().unwrap().first);
        test
    }

    /// The service has taken over from the files.
    fn switched(&self) -> Test {
        let mut test = self.taken_over();
        test.later(60);
        test.done(
            "human",
            Request::SetMode {
                mode: Mode::Service,
            },
        );
        test
    }
}

fn rows(test: &Test, sql: &str) -> Vec<Vec<String>> {
    let reader = test.store.reader().unwrap();
    let mut statement = reader.connection().prepare(sql).unwrap();
    let count = statement.column_count();
    let cell = |v: rusqlite::types::Value| match v {
        rusqlite::types::Value::Null => "-".to_owned(),
        rusqlite::types::Value::Integer(i) => i.to_string(),
        rusqlite::types::Value::Real(f) => f.to_string(),
        rusqlite::types::Value::Text(t) => t,
        rusqlite::types::Value::Blob(b) => format!("{} bytes", b.len()),
    };
    statement
        .query_map([], |r| (0..count).map(|n| r.get(n).map(cell)).collect())
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn table(test: &Test, sql: &str) -> Vec<String> {
    rows(test, sql).into_iter().map(|r| r.join(" | ")).collect()
}

#[test]
fn everything_is_taken_over() {
    let ledger = Ledger::new();
    let mut test = ledger.service();
    test.done(
        "server",
        Request::LoadWords {
            text: "round 2\nstudied".into(),
        },
    );
    let pass = test.store.mirror().unwrap().unwrap();
    test.tables(); // the history gives them again

    assert_eq!(
        table(
            &test,
            "SELECT id, state, title FROM item WHERE kind = 'task' ORDER BY id"
        ),
        [
            "T0001 | done | Old",
            "T0002 | done | Lines",
            "T0003 | dropped | Dropped",
            "T0101 | doing | In \"work\"",
            "T0102 | blocked | Blocked",
            "T0103 | merge-queue | Through",
            "T0104 | doing | Small",
        ]
    );
    assert_eq!(
        table(
            &test,
            "SELECT item, priority, priority_told, size, estimate_h, imported_min, template, small, role_wanted, branch FROM task WHERE item > 'T0' ORDER BY item"
        ),
        [
            "T0001 | high | - | L | 2 | 99 | - | 0 | - | b",
            "T0002 | high | - | M | 2 | - | software | 0 | - | -",
            "T0003 | low | - | M | 2 | - | - | 0 | - | -",
            "T0101 | high | raised by the user | M | 4 | 30 | software | 0 | runtime-engineer | -",
            "T0102 | medium | - | S | - | - | docs | 0 | - | -",
            "T0103 | medium | - | S | 1.5 | - | software | 0 | - | -",
            "T0104 | low | - | S | 1 | - | software | 1 | - | -",
        ]
    );
    // Steps by the rules of gate.py; one that has no pass in a closed task is not made up.
    let steps = |id: &str| test.states(id);
    assert_eq!(
        (steps("T0101"), steps("T0102")),
        ("done done todo todo".into(), "todo todo todo".into())
    );
    assert_eq!(
        (steps("T0103"), steps("T0104")),
        (
            "done done done done".into(),
            "skipped review todo todo".into()
        )
    );
    assert_eq!(
        (steps("T0001"), steps("T0002")),
        (String::new(), "skipped done unrecorded unrecorded".into())
    );
    assert_eq!(
        table(
            &test,
            "SELECT item, round, submitted_by FROM step WHERE item IN ('T0101.2', 'T0103.3', 'T0103.4') ORDER BY item"
        ),
        [
            "T0101.2 | 2 | internal-designer@T0101",
            "T0103.3 | 2 | runtime-engineer@T0103",
            "T0103.4 | 2 | runtime-engineer@T0103",
        ]
    );
    // Reviews: those of the gates, and the lines of returns.tsv, which have neither round nor time.
    assert_eq!(
        table(
            &test,
            "SELECT item, delivery, round, verdict, text, fault_step FROM review WHERE verdict = 'return' OR kind = 'first' ORDER BY item"
        ),
        [
            "B300 | B300 | - | return | join: the merge | -",
            "T0001 | B300 | - | pass | (2nd) | -",
            "T0002 | B300 | - | return | case missed | -",
            "T0101.2 | - | 1 | return | row 3 | -",
            "T0103.4 | - | 1 | return | red | T0103.3",
        ]
    );
    // Deliveries: pushed, and the one under way, for which `sprint: 306` was meant.
    assert_eq!(
        table(
            &test,
            "SELECT i.id, i.state, t.task, t.outcome FROM item i LEFT JOIN delivery_task t ON t.delivery = i.id WHERE i.kind = 'delivery' ORDER BY i.id, t.task"
        ),
        [
            "B187 | pushed | T0001 | delivered",
            "B300 | pushed | T0002 | delivered",
            "B306 | open | T0101 | planned",
            "B306 | open | T0103 | -",
        ]
    );
    assert_eq!(
        (
            test.states("B306"),
            table(&test, "SELECT count(*) FROM sprint")
        ),
        ("done todo".into(), vec!["0".to_owned()])
    );

    // Texts, log and times.
    let sections = test.item("T0001", &["sections"])["sections"].clone();
    let texts: Vec<_> = sections
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["name"].as_str().unwrap(), s["text"].as_str().unwrap()))
        .collect();
    assert_eq!(
        texts,
        [
            ("Brief", "x"),
            ("Notes for others", "one"),
            ("Notes for others", "two")
        ]
    );
    let first = test.item(
        "T0101",
        &[
            "sections", "log", "comments", "links", "claims", "depends", "sessions", "changes",
        ],
    );
    assert_eq!(
        first["sections"][0]["text"],
        "Do it.\n\n```\n## no heading\n```"
    );
    let log: Vec<_> = first["log"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| (l["user"].as_str(), l["text"].as_str().unwrap()))
        .collect();
    assert_eq!(
        log,
        [
            (Some("pm"), "created."),
            (Some("task-investigator@T0101"), "studied\n  in two lines"),
            (None, "entered without a date")
        ]
    );
    assert_eq!(
        first["log"][1]["at"], first["log"][2]["at"],
        "that of the line before"
    );
    let comments: Vec<_> = first["comments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["text"].as_str().unwrap())
        .collect();
    assert_eq!(
        comments,
        [
            "priority: high (raised by the user)",
            "time: round 2: counted in T0102",
            "depends: [T0102 (same files), batch 212]"
        ]
    );
    assert_eq!(
        first["claims"],
        json!([{ "pattern": "crates/x/**" }, { "pattern": "docs/a.md" }, { "pattern": "docs/zh/a.md" }])
    );
    assert_eq!(
        first["depends"],
        json!([{ "on_item": "T0102", "kind": "finish" }, { "on_item": "T0103", "kind": "order" }])
    );
    assert_eq!(
        (
            &first["links"][0]["target"],
            &first["sessions"][0]["minutes"]
        ),
        (&json!("9e041c978"), &json!(30))
    );
    assert_eq!(
        table(
            &test,
            "SELECT s.\"to\" - s.\"from\", minutes FROM session s WHERE step = 'T0001'"
        ),
        ["3600 | 60"],
        "over with the last line of the log"
    );
    assert_eq!(
        (
            &test.item("T0104", &[])["parent"],
            table(&test, "SELECT item, c, u, ground FROM mark ORDER BY item")
        ),
        (
            &json!("T0101"),
            vec![
                "T0101 | 6 | 6 | p. 31".to_owned(),
                "T0104 | 4 | 4 | p. 32".to_owned()
            ]
        )
    );
    assert_eq!(
        table(&test, "SELECT target FROM link WHERE item = 'T0003'"),
        ["tasks/done/T0003-afc.out"]
    );
    assert_eq!(
        table(
            &test,
            "SELECT content FROM import_file WHERE path = 'tasks/done/T0003-afc.out'"
        ),
        ["4 bytes"]
    );

    let handed = test.item("T0101.2", &["log"])["log"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["text"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(handed, ["Submitted: rows", "Submitted: rows again"]);

    // The history of the states is that of git, and that of the steps the one of gates.tsv, each at its time.
    let changes = first["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["at"].as_i64().unwrap(),
                c["verb"].as_str().unwrap(),
                c["item"].as_str().unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let verbs: Vec<_> = changes.iter().map(|c| c.1).collect();
    assert_eq!(
        verbs[..9],
        [
            "import",
            "submit",
            "pass",
            "submit",
            "return",
            "submit",
            "pass",
            "set_state",
            "mirror"
        ],
        "{changes:?}"
    );
    assert!(
        changes[..8].windows(2).all(|w| w[0].0 <= w[1].0),
        "in the order of time: {changes:?}"
    );

    let private: Vec<_> = pass
        .notices
        .iter()
        .filter(|n| n.0 == "private word in an old text")
        .map(|n| (n.1.as_str(), n.2.as_str()))
        .collect();
    assert_eq!(private, [("T0101", "round 2")], "told, and not refused");
    let summary = pass.summary();
    let count = |kind: &str| summary.get(kind).map_or(0, |s| s.0);
    let kinds = [
        "priority of another form",
        "no estimate",
        "old word for the state",
        "heading twice",
        "field twice",
        "line without a field",
        "log line without date and time",
        "time line of another form",
        "actual_min is not the sum of the sessions",
        "session left open in a closed task",
        "gate line out of its order in time",
        "dependency with words",
    ];
    assert_eq!(
        kinds.map(count),
        [3, 1, 2, 1, 1, 1, 1, 1, 1, 1, 3, 1],
        "{summary:?}"
    );
}

#[test]
fn a_pass_writes_only_what_differs() {
    let ledger = Ledger::new();
    let mut test = ledger.taken_over();
    assert!(
        test.store.mirror().unwrap().is_none(),
        "nothing was changed"
    );
    let users = table(&test, "SELECT id FROM user ORDER BY id");
    let (tables, last) = (test.tables(), test.last_change());

    // One line more in a log.
    test.later(120);
    ledger.change(
        "tasks/T0101-in-work.md",
        "- entered without a date\n",
        "- entered without a date\n- 2026-12-31 11:00 pm: go on\n",
    );
    let pass = test.store.mirror().unwrap().unwrap();
    assert_eq!(
        (pass.first, pass.changed, pass.changes),
        (false, vec!["T0101".to_owned()], 2)
    );
    let changes = test
        .store
        .reader()
        .unwrap()
        .changes(Some("T0101"), None, last)
        .unwrap()["changes"]
        .clone();
    let fields = changes[0]["fields"].as_array().unwrap();
    assert_eq!(
        (
            fields.len(),
            &fields[0]["table"],
            &fields[0]["after"]["text"]
        ),
        (1, &json!("entry"), &json!("go on")),
        "one row, and no text twice"
    );

    // A gate, a state, a text; a task which is moved to done/, one which is new.
    let add = |line: &str| ledger.write("gates.tsv", &(ledger.read("gates.tsv") + line));
    add("2026-12-31 11:10\tT0101\tsubmit\tcode\truntime-engineer\t9e041c978\t\n");
    ledger.change("tasks/T0102-blocked.md", "state: blocked", "state: todo");
    ledger.change("tasks/T0101-in-work.md", "Do it.", "Do it well.");
    let moved = ledger
        .read("tasks/T0103-through.md")
        .replace("merge-queue", "merged");
    std::fs::remove_file(ledger.path().join("tasks/T0103-through.md")).unwrap();
    ledger.write("tasks/T0105-new.md", "---\nid: T0105\ntitle: New\nstate: todo\npriority: low\nsize: S\nestimate_h: 1\ndepends: []\n---\n\n## Brief\n\nx\n");
    let pass = test.store.mirror().unwrap().unwrap();
    // Between the two steps of a move the task is nowhere: it stays as it was, and that is told.
    assert!(
        pass.notices
            .iter()
            .any(|n| (n.0, n.1.as_str()) == ("task whose file is gone", "T0103")),
        "{:?}",
        pass.notices
    );
    assert_eq!(test.item("T0103", &[])["state"], "merge-queue");
    ledger.write("tasks/done/T0103-through.md", &moved);
    test.store.mirror().unwrap().unwrap();
    assert_eq!(
        (
            &test.item("T0103", &[])["state"],
            &test.item("B306", &[])["state"]
        ),
        (&json!("done"), &json!("pushed"))
    );
    assert_eq!(
        (
            test.states("T0101"),
            &test.item("T0102", &[])["state"],
            &test.item("T0105", &[])["title"]
        ),
        (
            "done done review todo".into(),
            &json!("todo"),
            &json!("New")
        )
    );
    let brief = test.item("T0101", &["sections"])["sections"][0].clone();
    assert_eq!(
        (
            brief["version"].as_i64(),
            brief["text"].as_str().unwrap().starts_with("Do it well.")
        ),
        (Some(2), true)
    );
    test.tables();

    // Back to the files as they were: the tables are the same again, but for the counters.
    let mut fresh = ledger.taken_over();
    let (now, new) = (test.tables(), fresh.tables());
    let of_tasks = "SELECT item, template, priority, priority_told, size, estimate_h, small, delivery, branch, finished IS NULL FROM task ORDER BY item";
    assert_eq!(table(&test, of_tasks), table(&fresh, of_tasks));
    for name in ["depends", "claim", "link", "delivery_task", "step"] {
        assert_eq!(now[name], new[name], "{name}: a new import gives the same");
    }
    assert_eq!(tables["item"].len() + 5, now["item"].len());
    assert!(
        users
            .iter()
            .all(|u| table(&test, "SELECT id FROM user").contains(u))
    );
    fresh.done(
        "human",
        Request::SetMode {
            mode: Mode::Service,
        },
    );
}

#[test]
fn a_file_which_is_just_being_written_is_left_for_the_next_pass() {
    let ledger = Ledger::new();
    let mut test = ledger.taken_over();
    let whole = ledger.read("tasks/T0101-in-work.md");
    for half in ["", "---\nid: T0101\n", &whole[..60]] {
        ledger.write("tasks/T0101-in-work.md", half);
        ledger.write("tasks/.T0101-in-work.md.swp", "x");
        test.store.mirror().unwrap().unwrap();
        assert_eq!(
            (
                test.item("T0101", &[])["title"].as_str(),
                test.states("T0101")
            ),
            (Some("In \"work\""), "done done todo todo".into()),
            "{half:?}"
        );
    }
    // The last line of a table without its end.
    ledger.write("tasks/T0101-in-work.md", &whole);
    ledger.write(
        "gates.tsv",
        &(ledger.read("gates.tsv") + "2026-12-31 11:10\tT0101\tsubmit\tcode\truntime-eng"),
    );
    test.store.mirror().unwrap();
    assert_eq!(test.states("T0101"), "done done todo todo");
    ledger.write("gates.tsv", &(ledger.read("gates.tsv") + "ineer\tx\t\n"));
    test.store.mirror().unwrap().unwrap();
    assert_eq!(test.states("T0101"), "done done review todo");
}

/// Others go on writing while the files are read, in all the ways in which they do it.
#[test]
fn files_which_change_all_the_time() {
    let ledger = Ledger::new();
    let mut test = ledger.taken_over();
    let stop = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        let (ledger, stop) = (&ledger, &stop);
        scope.spawn(move || {
            let mut n = 0;
            while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                n += 1;
                let path = ledger.path().join("tasks/T0104-small.md");
                let text = ledger.read("tasks/T0104-small.md");
                std::fs::write(
                    ledger.path().join("tasks/T0104-small.md.new"),
                    format!("{text}\n{n}"),
                )
                .unwrap();
                std::fs::rename(ledger.path().join("tasks/T0104-small.md.new"), path).unwrap();
                let mut gates = std::fs::File::options()
                    .append(true)
                    .open(ledger.path().join("gates.tsv"))
                    .unwrap();
                let verb = if n % 2 == 1 { "return" } else { "submit" };
                std::io::Write::write_all(
                    &mut gates,
                    format!(
                        "2026-12-31 12:00\tT0104\t{verb}\tdesign\tx{}\tround {n}\t\n",
                        n % 2
                    )
                    .as_bytes(),
                )
                .unwrap();
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
        });
        let mut passes = 0;
        for _ in 0..200 {
            passes += i32::from(test.store.mirror().unwrap().is_some());
            // Whatever moment it was: the state is what the lines say.
            let returns = table(
                &test,
                "SELECT count(*) FROM review WHERE item = 'T0104.2' AND verdict = 'return'",
            )[0]
            .parse::<i64>()
            .unwrap();
            assert_eq!(test.item("T0104.2", &[])["round"], returns + 1);
            if passes > 4 {
                break;
            }
        }
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(passes > 4, "only {passes} passes found a quiet moment");
    });
    test.store.mirror().unwrap();
    let snapshot = Snapshot::read(&ledger.path()).unwrap().unwrap();
    assert!(
        test.store.mirror_of(snapshot).unwrap().is_none(),
        "it has all of it in the end"
    );
    test.tables();
}

#[test]
fn while_the_files_rule_only_the_team_and_the_goals_are_changed_here() {
    let ledger = Ledger::new();
    let mut test = ledger.taken_over();
    test.now
        .store(1_798_765_200, std::sync::atomic::Ordering::SeqCst); // 2027-01-01 10:00 in Tokyo
    let refused = test.refused("human", set("T0101", json!({ "version": 1, "title": "x" })));
    assert_eq!((refused.error, refused.error.status()), (Code::Mirror, 423));
    for request in [
        state("T0101", TaskState::Dropped, Some("a")),
        dispatch("T0101.3"),
        log("T0101", "a"),
        task(json!({})),
        claim("T0101", "x"),
        Request::Comment {
            item: "T0101".into(),
            text: "a".into(),
        },
    ] {
        assert_eq!(test.refused("human", request).error, Code::Mirror);
    }
    let java = test
        .done(
            "human",
            Request::NewUser {
                role: "java-engineer".into(),
            },
        )
        .id;
    test.done(
        "human",
        Request::SetGoal {
            sprint: "2027-01-02".into(),
            goal: "All ways the same".into(),
            told: None,
        },
    );

    // A task of that sprint is added in the files, and taken away.
    for (from, to) in [
        ("sprint: 306", "sprint: 2027-01-02"),
        ("sprint: 2027-01-02", "sprint: 2027-01-03"),
        ("sprint: 2027-01-03", "sprint:"),
    ] {
        ledger.change("tasks/T0101-in-work.md", from, to);
        test.store.mirror().unwrap().unwrap();
        let day = to.strip_prefix("sprint: ");
        assert_eq!(
            table(
                &test,
                "SELECT sprint, chosen, outcome FROM sprint_task WHERE task = 'T0101'"
            ),
            day.map(|d| format!("{d} | start | -"))
                .into_iter()
                .collect::<Vec<_>>()
        );
        assert_eq!(
            table(&test, "SELECT goal FROM sprint WHERE item = '2027-01-02'"),
            ["All ways the same"]
        );
    }
    assert_eq!(
        table(
            &test,
            "SELECT count(*) FROM delivery_task WHERE task = 'T0101'"
        ),
        ["0"]
    );
    // Back to the backlog, with the sprint it comes from.
    ledger.change(
        "tasks/T0101-in-work.md",
        "from_sprint: 303",
        "from_sprint: 2027-01-02",
    );
    test.store.mirror().unwrap().unwrap();
    assert_eq!(
        table(
            &test,
            "SELECT sprint, outcome FROM sprint_task WHERE task = 'T0101'"
        ),
        ["2027-01-02 | back"]
    );
    assert_eq!(test.team(&java)["state"], "free");
    // The day comes: the sprint runs, by the clock alone.
    test.later(24 * 3600);
    test.store.mirror().unwrap().unwrap();
    assert_eq!(test.item("2027-01-02", &[])["state"], "active");
    test.tables();

    // When the service has taken over, no pass undoes what is done here.
    test.done(
        "human",
        Request::SetMode {
            mode: Mode::Service,
        },
    );
    test.done("human", log("T0101", "a"));
    assert!(
        test.store
            .mirror()
            .unwrap_err()
            .message
            .starts_with("This service rules, not the files")
    );
}

#[test]
fn a_ledger_is_taken_over_only_into_an_empty_database() {
    let ledger = Ledger::new();
    let mut test = Test::with_task();
    ledger.attach(&mut test);
    assert!(
        test.store
            .mirror()
            .unwrap_err()
            .message
            .starts_with("This database has tasks of its own")
    );
}

/// All files below a folder.
fn files(folder: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let mut found = std::collections::BTreeMap::new();
    for sub in ["", "tasks", "tasks/done"] {
        for entry in std::fs::read_dir(folder.join(sub))
            .unwrap()
            .flatten()
            .filter(|e| e.path().is_file())
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            found.insert(
                if sub.is_empty() {
                    name
                } else {
                    format!("{sub}/{name}")
                },
                std::fs::read(entry.path()).unwrap(),
            );
        }
    }
    found
}

#[test]
fn what_was_not_changed_is_written_back_byte_for_byte() {
    let ledger = Ledger::new();
    for mut test in [ledger.taken_over(), ledger.switched()] {
        let to = tempfile::tempdir().unwrap();
        test.store.export_to(to.path()).unwrap();
        assert_eq!(files(to.path()), files(&ledger.path()));
    }
}

/// Runs a script of the ledger, as it is in this repository, on a folder with its files.
fn script(folder: &Path, name: &str, words: &[&str]) -> String {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../.claude/ledger")
        .join(name);
    std::fs::copy(source, folder.join(name)).unwrap();
    let out = Command::new("python3")
        .args(["-I", "-B"])
        .arg(folder.join(name))
        .args(words)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A day of work here; then the files say it, the old scripts read them, and a new import gives the same tasks.
#[test]
fn what_was_done_here_stands_in_the_files() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    std::fs::write(ledger.path().join("selfcheck/T0101-code.tsv"), "").unwrap();
    // The code of T0101: dispatched, written, returned, corrected, passed; then the design is opened again by the PM.
    test.done(
        "pm",
        Request::AddDepend {
            item: "T0101".into(),
            on: "T0102".into(),
            kind: DependKind::Order,
        },
    );
    let author = test
        .done("pm", dispatch_as("T0101.3", "runtime-engineer"))
        .more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&author, start("T0101.3"));
    test.later(25 * 60);
    test.done(&author, log("T0101", "two\nlines"));
    test.done(
        &author,
        Request::AppendSection {
            item: "T0101".into(),
            name: "Result".into(),
            text: "Done: all.".into(),
        },
    );
    test.done(&author, submit("T0101.3"));
    let reviewer = test.done("pm", dispatch("T0101.3")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, give_back("T0101.3", None));
    test.later(60);
    test.done(&author, start("T0101.3"));
    test.done(&author, submit("T0101.3"));
    test.review("T0101.3");
    test.done(
        "pm",
        Request::Reopen {
            step: "T0101.2".into(),
            why: "a page says otherwise".into(),
        },
    );
    // Other fields; a state; a new task, which is small; marks; one that ends.
    test.done("pm", set("T0101", json!({ "version": test.item("T0101", &[])["version"], "title": "New \"title\"", "estimate_h": 6.5, "priority": "medium" })));
    test.done("pm", claim("T0101", "tools/a"));
    test.done("pm", state("T0102", TaskState::Todo, None));
    let new = test.done("pm", task(json!({ "title": "A new one, small", "short": "新", "brief": "Do.", "small": true }))).id;
    test.done(
        "pm",
        set(&new, json!({ "version": 1, "estimate_h": 1, "size": "S" })),
    );
    test.done("pm", dispatch_as(&format!("{new}.2"), "internal-designer"));
    let designer = test.item(&new, &["users"])["users"][0]["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&designer, start(&format!("{new}.2")));
    test.done(&designer, submit(&format!("{new}.2")));
    test.done(
        "pm",
        Request::SetMark {
            item: new.clone(),
            mark: Mark {
                c: 6,
                m: 1,
                r: 2,
                g: 3,
                u: 4,
                ground: "p. 9".into(),
            },
        },
    );
    test.done(
        "pm",
        Request::SetMark {
            item: "T0104".into(),
            mark: Mark {
                c: 1,
                m: 1,
                r: 1,
                g: 1,
                u: 1,
                ground: "other".into(),
            },
        },
    );
    test.done("pm", state("T0104", TaskState::Dropped, Some("not needed")));

    let done = test.store.export().unwrap();
    assert_eq!(done.foreign, Vec::<String>::new());
    assert!(
        !done
            .written
            .iter()
            .any(|p| p.contains("T0001") || p.contains("README")),
        "only what differs: {:?}",
        done.written
    );
    assert_eq!(
        test.store.export().unwrap(),
        pm_core::Export::default(),
        "all of it is written"
    );

    // Lines were added, and the others stayed.
    let file = ledger.read("tasks/T0101-in-work.md");
    let before = TASKS[0].1;
    for line in before.lines().filter(|l| {
        ![
            "title:",
            "estimate_h:",
            "priority:",
            "actual_min:",
            "progress:",
            "depends:",
            "after:",
            "claims:",
            "commits:",
            "  - ",
        ]
        .iter()
        .any(|n| l.starts_with(n))
    }) {
        assert!(file.contains(line), "{line:?} is lost");
    }
    for line in [
        "title: \"New \\\"title\\\"\"",
        "estimate_h: 6.5",
        "priority: medium",
        "after: [T0102, T0103]",
        "claims: [crates/x/**, docs/a.md, docs/zh/a.md, tools/a]",
        "actual_min: 55",
        "progress: 10",
    ] {
        assert!(file.lines().any(|l| l == line), "no {line:?} in\n{file}");
    }
    assert!(
        file.contains(&format!(" {author}: two\n  lines\n"))
            && file.contains("## Result\n\nDone: all.\n"),
        "{file}"
    );
    assert!(
        ledger.path().join("tasks/done/T0104-small.md").exists()
            && !ledger.path().join("tasks/T0104-small.md").exists()
    );

    // gate.py sees the same states as this service.
    let gates: Value = serde_json::from_str(&script(&ledger.path(), "gate.py", &["json"])).unwrap();
    for id in ["T0101", "T0103", new.as_str()] {
        let words = |s: &Value| {
            ["study", "design", "code", "unit"]
                .map(|g| s[g].as_str().unwrap().to_owned())
                .join(" ")
        };
        let here = test
            .states(id)
            .replace("skipped", "passed")
            .replace("done", "passed")
            .replace("todo", "open")
            .replace("review", "submitted");
        assert_eq!(
            words(&gates["tasks"][id]["gates"]),
            here,
            "{id}\n{}",
            ledger.read("gates.tsv")
        );
    }
    let scores = script(&ledger.path(), "score.py", &["50"]);
    assert!(
        scores.lines().any(|l| l.contains(&new))
            && ledger
                .read("scores.tsv")
                .contains("T0104\t1\t1\t1\t1\t1\tother\n"),
        "{scores}"
    );
    script(&ledger.path(), "wake.py", &[]);

    // A new import of these files gives the same tasks, steps and texts.
    let fresh = ledger.taken_over();
    for sql in [
        "SELECT i.id, i.state, i.title, i.short, i.parent, t.priority, t.size, t.estimate_h, t.small, t.delivery FROM item i JOIN task t ON t.item = i.id ORDER BY i.id",
        "SELECT i.id, CASE i.state WHEN 'skipped' THEN 'done' ELSE i.state END, s.key FROM item i JOIN step s ON s.item = i.id WHERE i.parent <> 'T0104' ORDER BY i.id",
        "SELECT item, name, text FROM section ORDER BY item, position",
        "SELECT * FROM depends ORDER BY item, on_item",
        "SELECT * FROM claim ORDER BY task, pattern",
        "SELECT item, c, m, r, g, u, ground FROM mark ORDER BY item",
        "SELECT CASE WHEN instr(step, '.') THEN substr(step, 1, instr(step, '.') - 1) ELSE step END, sum(minutes) FROM session GROUP BY 1 ORDER BY 1",
        "SELECT i.parent, s.key, r.verdict, count(*) FROM review r JOIN step s ON s.item = r.item JOIN item i ON i.id = r.item WHERE r.verdict = 'pass' GROUP BY 1, 2 ORDER BY 1, 2",
    ] {
        assert_eq!(table(&test, sql), table(&fresh, sql), "{sql}");
    }
    let names: Vec<_> = std::fs::read_dir(ledger.path().join("pm"))
        .unwrap()
        .flatten()
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .collect();
    assert!(
        names.iter().any(|t| t.contains(&author)) && !names.iter().any(|t| t.contains("token")),
        "users and runs stand beside, no token"
    );
}

/// What a text or a log line has in it does not break the form of the file.
#[test]
fn headings_and_lists_within_a_text_stay_within_it() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    let text = "One.\n\n## Not a section\n\n- a\n\n```\n## code\n```";
    test.done(
        "pm",
        Request::AppendSection {
            item: "T0104".into(),
            name: "Decisions".into(),
            text: text.into(),
        },
    );
    test.done("pm", log("T0104", "first\n- second\n## third"));
    test.done(
        "pm",
        Request::Reopen {
            step: "T0103.3".into(),
            why: "a".into(),
        },
    );
    test.store.export().unwrap();
    let fresh = ledger.taken_over();
    let sections = fresh.item("T0104", &["sections", "log"]);
    let names: Vec<_> = sections["sections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Brief", "Decisions"]);
    assert_eq!(
        sections["sections"][1]["text"],
        text.replace("## Not", "### Not")
    );
    assert_eq!(
        (
            sections["log"].as_array().unwrap().len(),
            &sections["log"][0]["text"]
        ),
        (1, &json!("first\n  - second\n  ## third"))
    );
    assert!(
        !ledger.read("returns.tsv").contains("opened again"),
        "it was no return"
    );
}

#[test]
fn a_file_which_somebody_else_changed_is_not_written_over() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    test.done("pm", state("T0102", TaskState::Todo, None));
    test.store.export().unwrap();
    assert_eq!(test.store.foreign().unwrap(), Vec::<String>::new());
    ledger.change("tasks/T0102-blocked.md", "title: Blocked", "title: By hand");
    assert_eq!(test.store.foreign().unwrap(), ["tasks/T0102-blocked.md"]);
    test.done("pm", state("T0102", TaskState::Dropped, Some("a")));
    test.done("pm", log("T0101", "here"));
    let done = test.store.export().unwrap();
    assert_eq!(done.foreign, ["tasks/T0102-blocked.md"]);
    assert!(
        ledger.read("tasks/T0102-blocked.md").contains("By hand"),
        "it stays until the PM decides"
    );
    assert!(ledger.read("tasks/T0101-in-work.md").contains("pm: here"));
    // Folders and files which nobody may write are written by the service, and stay closed.
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &Path, mode: u32| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap()
    };
    let (folder, file) = (
        ledger.path().join("tasks"),
        ledger.path().join("tasks/T0101-in-work.md"),
    );
    mode(&file, 0o444);
    mode(&folder, 0o555);
    test.done("pm", log("T0101", "closed"));
    test.store.export().unwrap();
    assert!(ledger.read("tasks/T0101-in-work.md").contains("pm: closed"));
    let of = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!((of(&folder), of(&file)), (0o555, 0o444));
    mode(&folder, 0o755);
}

#[test]
fn the_export_is_committed_on_main_and_not_during_a_delivery() {
    let ledger = Ledger::new();
    let repository = ledger.folder.path().to_owned();
    git(&repository, &["config", "user.name", "t"]);
    git(&repository, &["config", "user.email", "t@example.com"]);
    let mut test = ledger.switched();
    let tested = git(&repository, &["rev-parse", "HEAD"]);
    test.done("pm", log("T0101", "a"));
    test.store.export().unwrap();
    // B306 is under way: it is written, and main does not move away from the tree which is tested.
    assert_eq!(
        test.store.commit_export().unwrap(),
        Err("B306 is open".into())
    );
    assert_eq!(git(&repository, &["rev-parse", "HEAD"]), tested);
    git(&repository, &["checkout", "-q", "--detach"]);
    git(
        &repository,
        &["commit", "-q", "--allow-empty", "-m", "tested tree"],
    );
    git(&repository, &["branch", "-f", "next"]);
    git(&repository, &["checkout", "-q", "main"]);
    git(&repository, &["merge", "-q", "--ff-only", "next"]);
    test.done(
        "human",
        Request::GiveUpDelivery {
            delivery: "B306".into(),
            why: "a".into(),
        },
    );
    test.store.export().unwrap();
    // Somebody else's work stays out of it.
    std::fs::write(repository.join("other.txt"), "x").unwrap();
    git(&repository, &["add", "other.txt"]);
    assert!(test.store.commit_export().unwrap().is_ok());
    let changed = git(&repository, &["show", "--name-only", "--format=", "HEAD"]);
    assert!(
        changed.contains("T0101-in-work.md") && !changed.contains("other.txt"),
        "{changed}"
    );
    assert_eq!(
        test.store.commit_export().unwrap(),
        Err("nothing was changed".into())
    );
    git(&repository, &["checkout", "-qb", "work"]);
    test.done("pm", log("T0101", "b"));
    test.store.export().unwrap();
    assert_eq!(
        test.store.commit_export().unwrap(),
        Err("the checkout is not on main".into())
    );
}

#[test]
fn a_backup_and_the_way_back_to_it() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    let folder = test.folder.path().join("backup");
    let first = test.store.backup(&folder).unwrap().unwrap();
    assert_eq!(backup::check(&first).unwrap(), test.last_change());
    assert_eq!(
        test.store.backup(&folder).unwrap(),
        None,
        "nothing was changed"
    );
    let (then, before) = (test.last_change(), test.tables());

    // After it: a task, a delivery and a run, which stand in the export, and one more task which does not.
    test.later(3600);
    let given = test.done("pm", task(json!({ "title": "After it" }))).id;
    assert_eq!(
        test.done("pm", Request::NewRun { user: "wbs".into() }).more["run"],
        "R0002"
    );
    test.store.export().unwrap();
    assert_eq!(given, "T0105");
    let last = test
        .done("pm", task(json!({ "title": "Only in the database" })))
        .id;
    assert_eq!(last, "T0106");
    std::fs::write(ledger.path().join("it/B311.md"), "").unwrap();

    let (path, repository) = (test.path.clone(), ledger.folder.path().to_owned());
    let guard = backup::lock(&path).unwrap();
    assert!(
        backup::restore(&first, &path, &repository, "x")
            .unwrap_err()
            .message
            .contains("stop it first")
    );
    drop(guard);
    drop(test.store);
    let restored = backup::restore(&first, &path, &repository, "2026-12-31-1700").unwrap();
    assert_eq!(
        (
            restored.last_change,
            restored.aside.unwrap().file_name().unwrap().to_str()
        ),
        (then, Some("pm.db.replaced-2026-12-31-1700"))
    );
    assert!(
        restored.newer.contains(&"T0105".to_owned())
            && restored.newer.contains(&"T0101".to_owned()),
        "{:?}",
        restored.newer
    );

    test.store = Store::open(&path).unwrap();
    ledger.attach(&mut test);
    let after = test.tables();
    for (name, rows) in before.iter().filter(|(n, _)| **n != "setting") {
        assert_eq!(rows, &after[name], "{name}");
    }
    // No number is given twice, not even those which only the other database had.
    let next = test.done("human", task(json!({}))).id;
    assert_eq!(next, "T0107");
    test.done("human", state("T0103", TaskState::Dropped, Some("a")));
    test.done(
        "human",
        Request::GiveUpDelivery {
            delivery: "B306".into(),
            why: "a".into(),
        },
    );
    test.ready_for_delivery(&next);
    assert_eq!(
        test.done(
            "human",
            Request::OpenDelivery {
                open: OpenDelivery {
                    tasks: vec![next],
                    hours: None
                }
            }
        )
        .id,
        "B312"
    );
    let run = test
        .done("human", Request::NewRun { user: "wbs".into() })
        .more["run"]
        .clone();
    assert_eq!(run, "R0003", "R0002 was given after the backup");
}

#[test]
fn a_damaged_copy_is_no_backup() {
    let mut test = Test::with_task();
    let folder = test.folder.path().join("backup");
    let file = test.store.backup(&folder).unwrap().unwrap();
    let mut bytes = std::fs::read(&file).unwrap();
    let end = bytes.len();
    bytes[4096..end.min(4096 * 6)].fill(0xaa);
    std::fs::write(&file, bytes).unwrap();
    assert!(backup::check(&file).is_err());
    let database = test.folder.path().join("other.db");
    assert!(backup::restore(&file, &database, test.folder.path(), "x").is_err());
    assert!(!database.exists());
    let ok = |command: &[&str]| {
        backup::copy_away(
            &command.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>(),
            std::slice::from_ref(&file),
        )
    };
    assert_eq!(
        (
            ok(&["true"]),
            ok(&[]).is_err(),
            ok(&["false"]).is_err(),
            ok(&["no-such-program"]).is_err()
        ),
        (Ok(()), true, true, true)
    );
    let reader = test.store.reader().unwrap();
    assert_eq!(
        dump(reader.connection()).unwrap(),
        dump(&replay(reader.connection()).unwrap()).unwrap()
    );
}

impl Test {
    /// Through without its steps, for a test which is about something else.
    fn ready_for_delivery(&mut self, task: &str) {
        for n in 1..=4 {
            self.done(
                "human",
                Request::Skip {
                    step: format!("{task}.{n}"),
                    why: "a".into(),
                },
            );
        }
        for to in [TaskState::Doing, TaskState::MergeQueue] {
            self.done("human", state(task, to, None));
        }
        self.done(
            "human",
            Request::Join {
                task: task.into(),
                commit: "abc".into(),
            },
        );
    }
}

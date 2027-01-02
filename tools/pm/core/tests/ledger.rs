//! Taking over the ledger of files, following it, and writing it back (DESIGN.md, section 11).

mod support;

use pm_api::*;
use pm_core::{Agents, Config, Places, Snapshot, Store, backup, dump, replay};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;
use support::*;

/// A repository with a ledger, in which each line of 11.3 stands once.
struct Ledger {
    folder: tempfile::TempDir,
}

const ISSUES: [(&str, &str); 8] = [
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
        for (path, text) in ISSUES {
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
            files: pm_core::files::Contents {
                folder: test.folder.path().join("files"),
                most: None,
            },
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
        test.ledger = Some(self.path());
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
            "SELECT id, state, title FROM item WHERE kind = 'issue' ORDER BY id"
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
            "SELECT item, priority, priority_told, size, estimate_h, imported_min, template, small, role_wanted, branch FROM issue WHERE item > 'T0' ORDER BY item"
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
    // Tasks by the rules of gate.py; one that has no pass in a closed issue is not made up.
    let tasks = |id: &str| test.states(id);
    assert_eq!(
        (tasks("T0101"), tasks("T0102")),
        ("done done todo todo".into(), "todo todo todo".into())
    );
    assert_eq!(
        (tasks("T0103"), tasks("T0104")),
        (
            "done done done done".into(),
            "skipped review todo todo".into()
        )
    );
    assert_eq!(
        (tasks("T0001"), tasks("T0002")),
        (String::new(), "skipped done unrecorded unrecorded".into())
    );
    assert_eq!(
        table(
            &test,
            "SELECT item, round, submitted_by FROM task WHERE item IN ('T0101-2', 'T0103-3', 'T0103-4') ORDER BY item"
        ),
        [
            "T0101-2 | 2 | internal-designer@T0101",
            "T0103-3 | 2 | runtime-engineer@T0103",
            "T0103-4 | 2 | runtime-engineer@T0103",
        ]
    );
    // Reviews: those of the gates, and the lines of returns.tsv, which have neither round nor time.
    assert_eq!(
        table(
            &test,
            "SELECT item, delivery, round, verdict, text, fault_task FROM review WHERE verdict = 'return' OR kind = 'first' ORDER BY item"
        ),
        [
            "B300 | B300 | - | return | join: the merge | -",
            "T0001 | B300 | - | pass | (2nd) | -",
            "T0002 | B300 | - | return | case missed | -",
            "T0101-2 | - | 1 | return | row 3 | -",
            "T0103-4 | - | 1 | return | red | T0103-3",
        ]
    );
    // Deliveries: pushed, and the one under way, for which `sprint: 306` was meant.
    assert_eq!(
        table(
            &test,
            "SELECT i.id, i.state, t.\"to\", t.planned, t.until FROM item i LEFT JOIN issue_link t ON t.\"from\" = i.id WHERE i.kind = 'delivery' ORDER BY i.id, t.\"to\""
        ),
        [
            "B187 | pushed | T0001 | 0 | -",
            "B300 | pushed | T0002 | 0 | -",
            "B306 | open | T0101 | 1 | -",
            "B306 | open | T0103 | 0 | -",
        ]
    );
    assert_eq!(
        (
            test.states("B306"),
            table(&test, "SELECT count(*) FROM sprint")
        ),
        ("done todo todo todo todo".into(), vec!["0".to_owned()])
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
            (Some("chief"), "created."),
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
            "SELECT s.\"to\" - s.\"from\", minutes FROM session s WHERE task = 'T0001'"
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

    let handed = test.item("T0101-2", &["log"])["log"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["text"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(handed, ["Submitted: rows", "Submitted: rows again"]);

    // The history of the states is that of git, and that of the tasks the one of gates.tsv, each at its time.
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
        "session left open in a closed issue",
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

    // A gate, a state, a text; an issue which is moved to done/, one which is new.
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
    // Between the two tasks of a move the issue is nowhere: it stays as it was, and that is told.
    assert!(
        pass.notices
            .iter()
            .any(|n| (n.0, n.1.as_str()) == ("issue whose file is gone", "T0103")),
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
    let of_issues = "SELECT item, template, priority, priority_told, size, estimate_h, small, delivery, branch, finished IS NULL FROM issue ORDER BY item";
    assert_eq!(table(&test, of_issues), table(&fresh, of_issues));
    for name in ["claim", "link", "issue_link", "task"] {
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
                "SELECT count(*) FROM review WHERE item = 'T0104-2' AND verdict = 'return'",
            )[0]
            .parse::<i64>()
            .unwrap();
            assert_eq!(test.item("T0104-2", &[])["round"], returns + 1);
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
    // What others have not committed yet stays so.
    ledger.change("tasks/T0101-in-work.md", "estimate_h: 4", "estimate_h: 5");
    assert_eq!(
        test.store.commit_export().unwrap(),
        Err("the files rule".to_owned())
    );
    let staged = git(ledger.folder.path(), &["diff", "--cached", "--name-only"]);
    assert_eq!(staged, "");
    // About the test machines something can be done.
    test.done(
        "human",
        Request::Machine {
            act: MachineAct::Drain,
            machine: Some("i-1".into()),
            delivery: None,
            size: None,
            problem: None,
            why: Some("it hangs".into()),
        },
    );
    test.now
        .store(1_798_765_200, std::sync::atomic::Ordering::SeqCst); // 2027-01-01 10:00 in Tokyo
    let refused = test.refused("human", set("T0101", json!({ "version": 1, "title": "x" })));
    assert_eq!((refused.error, refused.error.status()), (Code::Mirror, 423));
    for request in [
        state("T0101", IssueState::Dropped, Some("a")),
        dispatch("T0101-3"),
        log("T0101", "a"),
        issue(json!({})),
        claim("T0101", "x"),
        Request::Comment {
            item: "T0101".into(),
            text: "a".into(),
        },
    ] {
        let who = Actor {
            user: "human".into(),
            run: None,
        };
        let would = test.store.would(&who, &request).unwrap_err();
        assert_eq!(would.error, Code::Mirror, "asking first says the same");
        assert_eq!(test.refused("human", request).error, Code::Mirror);
    }
    let java = test.member("java-engineer");
    test.done(
        "pm",
        Request::SetGoal {
            sprint: "2027-01-02".into(),
            goal: "All ways the same".into(),
            told: None,
            told_from: None,
            version: None,
        },
    );

    // An issue of that sprint is added in the files, and taken away.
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
                "SELECT sprint, chosen, outcome FROM sprint_issue WHERE issue = 'T0101'"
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
            "SELECT count(*) FROM issue_link WHERE kind = 'contains' AND \"to\" = 'T0101'"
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
            "SELECT sprint, outcome FROM sprint_issue WHERE issue = 'T0101'"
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
    let mut test = Test::with_issue();
    ledger.attach(&mut test);
    assert!(
        test.store
            .mirror()
            .unwrap_err()
            .message
            .starts_with("This database has issues of its own")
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

/// A day of work here; then the files say it, and a new import gives the same issues.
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
        .done("pm", dispatch_as("T0101-3", "runtime-engineer"))
        .more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&author, start("T0101-3"));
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
    test.done(&author, submit("T0101-3"));
    let reviewer = test.done("pm", dispatch("T0101-3")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, give_back("T0101-3", None));
    test.later(60);
    test.done(&author, start("T0101-3"));
    test.done(&author, submit("T0101-3"));
    test.review("T0101-3");
    test.done(
        "pm",
        Request::Reopen {
            task: "T0101-2".into(),
            why: "a page says otherwise".into(),
        },
    );
    // Other fields; a state; a new issue, which is small; marks; one that ends.
    test.done("pm", set("T0101", json!({ "version": test.item("T0101", &[])["version"], "title": "New \"title\"", "estimate_h": 6.5, "priority": "medium" })));
    test.done("pm", claim("T0101", "tools/a"));
    test.done("pm", state("T0102", IssueState::Todo, None));
    let new = test.done("pm", issue(json!({ "title": "A new one, small", "short": "新", "brief": "Do.", "small": true }))).id;
    test.done(
        "pm",
        set(&new, json!({ "version": 1, "estimate_h": 1, "size": "S" })),
    );
    test.done("pm", dispatch_as(&format!("{new}-2"), "internal-designer"));
    let designer = test.item(&new, &["users"])["users"][0]["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&designer, start(&format!("{new}-2")));
    test.done(&designer, submit(&format!("{new}-2")));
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
    test.done(
        "pm",
        state("T0104", IssueState::Dropped, Some("not needed")),
    );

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
    let before = ISSUES[0].1;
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

    // The gates and the points of the old words stand in the files which the service wrote.
    let gates = ledger.read("gates.tsv");
    for line in [
        "\tT0101\tsubmit\tcode\t",
        "\tT0101\tpass\tcode\t",
        "\tT0101\treturn\tcode\t",
        "\tT0101\tsubmit\tdesign\t",
        "\tT0101\treturn\tdesign\t",
        "\tT0101\treturn\tunit\tpm\topened again: a page says otherwise",
        &format!("\t{new}\tsubmit\tdesign\t"),
    ] {
        assert!(gates.lines().any(|l| l.contains(line)), "no {line:?} in\n{gates}");
    }
    assert!(
        ledger
            .read("scores.tsv")
            .contains("T0104\t1\t1\t1\t1\t1\tother\n")
    );
    assert!(ledger.read("tasks/T0101-in-work.md").contains("state: doing\n"));
    assert!(ledger.path().join("tasks/done/T0104-small.md").exists());

    // A new import of these files gives the same issues, tasks and texts.
    let fresh = ledger.taken_over();
    for sql in [
        "SELECT i.id, i.state, i.title, i.short, i.parent, t.priority, t.size, t.estimate_h, t.small, t.delivery FROM item i JOIN issue t ON t.item = i.id ORDER BY i.id",
        "SELECT i.id, CASE i.state WHEN 'skipped' THEN 'done' ELSE i.state END, s.key FROM item i JOIN task s ON s.item = i.id WHERE i.parent <> 'T0104' ORDER BY i.id",
        "SELECT item, name, text FROM section ORDER BY item, position",
        "SELECT * FROM issue_link ORDER BY kind, \"from\", \"to\"",
        "SELECT * FROM claim ORDER BY issue, pattern",
        "SELECT item, c, m, r, g, u, ground FROM mark ORDER BY item",
        "SELECT CASE WHEN instr(task, '.') THEN substr(task, 1, instr(task, '.') - 1) ELSE task END, sum(minutes) FROM session GROUP BY 1 ORDER BY 1",
        "SELECT i.parent, s.key, r.verdict, count(*) FROM review r JOIN task s ON s.item = r.item JOIN item i ON i.id = r.item WHERE r.verdict = 'pass' GROUP BY 1, 2 ORDER BY 1, 2",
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
            task: "T0103-3".into(),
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
        (1, &json!("first\n- second\n## third"))
    );
    assert!(
        !ledger.read("returns.tsv").contains("opened again"),
        "it was no return"
    );
}

/// A brief in its six fixed sections gives its `### ` headings back through export and import unchanged (DESIGN.md
/// 5.1; T1468 BR-032); a `## ` line in a body is escaped to `### ` on export and so changes, which is why the
/// headings are level 3 (BR-033).
#[test]
fn fixed_brief_headings_stay_inside_the_brief_body() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    let fixed = "### 背景\nwhy\n### 作业内容\nwork\n### 参考资料·输入\nrefs\n### 完成·交付条件\ndone\n### 成果物·输出\nout\n### 边界\nedge";
    let brief = "## 背景\nwhy";
    let one = test
        .done("pm", issue(json!({ "title": "Fixed", "brief": fixed })))
        .id;
    let two = test
        .done("pm", issue(json!({ "title": "Escaped", "brief": brief })))
        .id;
    test.store.export().unwrap();
    let fresh = ledger.taken_over();
    let text = |id: &str| {
        fresh.item(id, &["sections"])["sections"][0]["text"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(text(&one), fixed);
    assert_eq!(text(&two), "### 背景\nwhy");
}

/// Columns whose value does not come back, each with its reason. A new column is compared until it stands here.
const NOT_BACK: [(&str, &str); 12] = [
    ("item.version", "counts the changes of this database"),
    ("item.field_versions", "names changes of this database"),
    ("section.version", "counts the changes of this database"),
    ("section.changed", "names a change of this database"),
    (
        "run.token_hash",
        "a token is void after it, and its hash is written nowhere",
    ),
    ("session.number", "given anew"),
    ("review.number", "given anew"),
    ("assignment.number", "given anew"),
    ("waiver.number", "given anew"),
    ("flag.number", "given anew"),
    ("mark.number", "given anew"),
    ("mark.finding", "comes with slice 3"),
];
/// Tables which do not come back, each with its reason.
const NO_WORK: [(&str, &str); 15] = [
    (
        "machine_action",
        "about the test machines, of which no file of the ledger tells",
    ),
    ("role", "loaded from `main`"),
    (
        "setting",
        "loaded from `main`, or about this database: its mode",
    ),
    ("import_file", "about the files themselves"),
    ("import_key", "about the files themselves"),
    (
        "change",
        "the history stays in the database and its backups; the files have the last state, and git what they were",
    ),
    ("surface_submit", "surface notices live in the service only"),
    ("surface_notice", "surface notices live in the service only"),
    ("chat_channel", "the chat lives in the database only"),
    ("chat_message", "the chat lives in the database only"),
    ("chat_mention", "the chat lives in the database only"),
    ("chat_read", "the chat lives in the database only"),
    ("chat_thread_read", "the chat lives in the database only"),
    ("chat_delivery", "the chat lives in the database only"),
    ("chat_edit", "the chat lives in the database only"),
];

/// The template as it is on `main` later.
fn docs_later() -> String {
    let later = DOCS.replace("撰写", "写作");
    assert_ne!(later, DOCS);
    later
}

/// Work which leaves a value in every column.
fn work_of_every_kind(test: &mut Test) {
    let words = |t: &str| t.to_owned();
    test.at("2027-01-01 08:00");
    let first = test.done("pm", issue(json!({ "title": "Of every kind", "short": "全", "brief": "Do.", "parent": "T0101-2" }))).id;
    test.done("pm", set(&first, json!({
        "version": 1, "size": "L", "estimate_h": 6.5, "estimate_raw_h": 4, "estimate_low_h": 3, "estimate_high_h": 9, "worktree": "../koopa-rs-x", "branch": "x", "role_wanted": "java-engineer",
        "priority": "high", "told": "this is high",
    })));
    test.done(
        "human",
        Request::SetFirst {
            item: first.clone(),
            words: Some(words("before all others")),
            told: None,
            told_from: None,
        },
    );
    test.done("pm", claim(&first, "crates/y/{a,b}.rs"));
    test.done(
        "pm",
        Request::SetMark {
            item: first.clone(),
            mark: Mark {
                c: 6,
                m: 1,
                r: 2,
                g: 3,
                u: 4,
                ground: words("p. 9"),
            },
        },
    );
    let small = test
        .done("pm", issue(json!({ "title": "Small", "small": true })))
        .id;
    let docs = test
        .done(
            "pm",
            issue(json!({ "title": "Of docs", "template": "docs" })),
        )
        .id;
    // Another one, begun with a later version of the same template.
    test.done("server", Request::LoadTemplate { text: docs_later() });
    let later = test
        .done(
            "pm",
            issue(json!({ "title": "Of later docs", "template": "docs" })),
        )
        .id;
    for id in [&small, &docs, &later] {
        test.done("pm", set(id, json!({ "version": 1, "estimate_h": 1 })));
    }
    test.done(
        "pm",
        Request::AddDepend {
            item: first.clone(),
            on: docs.clone(),
            kind: DependKind::Order,
        },
    );
    test.done(
        "pm",
        Request::AddDepend {
            item: format!("{first}-4"),
            on: docs.clone(),
            kind: DependKind::Finish,
        },
    );
    test.done(
        "pm",
        Request::Waive {
            item: words("T0103"),
            rule: Code::ClaimMissing,
            why: words("a trial"),
        },
    );
    // A sprint in which one is chosen later, one goes back.
    test.done(
        "pm",
        Request::SetGoal {
            sprint: words("2027-01-01"),
            goal: words("All ways the same"),
            told: None,
            told_from: None,
            version: None,
        },
    );
    test.done(
        "pm",
        Request::ChooseIssue {
            sprint: words("2027-01-01"),
            issue: first.clone(),
            why: None,
            version: None,
        },
    );
    test.at("2027-01-01 09:00");
    test.done(
        "pm",
        Request::ChooseIssue {
            sprint: words("2027-01-01"),
            issue: words("T0103"),
            why: Some(words("it is through")),
            version: None,
        },
    );
    // The study of docs is written and done without a review; the first one is written, returned twice with a cause, passed.
    let writer = test.write(&format!("{docs}-1"), "helper");
    let task = format!("{first}-1");
    let author = test.done("pm", dispatch(&task)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let run = test.team(&author)["run"].as_str().unwrap().to_owned();
    test.done(
        "server",
        Request::LinkRun {
            run,
            agent: words("a5cee3df765e500a6"),
        },
    );
    for round in 1..=3 {
        test.done(&author, start(&task));
        test.later(125);
        // A log of the self-check, as the server takes it in on the way.
        let mut handed = submit(&task);
        if let Request::Submit { logs, .. } = &mut handed {
            logs.push(a_file("tests.log"));
        }
        test.done(&author, handed);
        let reviewer = test.done("pm", dispatch(&task)).more["user"]
            .as_str()
            .unwrap()
            .to_owned();
        test.later(65);
        if round == 3 {
            test.done(&reviewer, pass(&task));
        } else {
            test.done(&reviewer, give_back(&task, None));
        }
        if round == 2 {
            test.done(
                "pm",
                Request::Cause {
                    task: task.clone(),
                    text: words("not read to the end"),
                },
            );
        }
    }
    // The design finds the study wrong.
    let designer = test.write(&format!("{first}-2"), "internal-designer");
    let reviewer = test.done("pm", dispatch(&format!("{first}-2"))).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, give_back(&format!("{first}-2"), Some("study")));
    test.done(
        "pm",
        Request::Cause {
            task: task.clone(),
            text: words("the study was not asked"),
        },
    );
    test.done(
        "human",
        Request::Skip {
            task: format!("{first}-4"),
            why: words("no test"),
        },
    );
    test.done(
        "human",
        Request::Waive {
            item: first.clone(),
            rule: Code::ClaimOverlap,
            why: words("a small place"),
        },
    );
    test.done(
        "human",
        Request::Comment {
            item: first.clone(),
            text: words("First the ISAM part.\nThen the rest."),
        },
    );
    test.done(
        "pm",
        Request::Comment {
            item: task.clone(),
            text: words("seen"),
        },
    );
    // 受阻 of each kind; only the last one stands.
    let asked = test
        .done(
            "human",
            Request::Comment {
                item: small.clone(),
                text: words("Which one?"),
            },
        )
        .number;
    let comment = format!("#{}", asked.unwrap());
    for on in ["T0103", comment.as_str(), "pm", "a right"] {
        test.later(60);
        test.done(
            "human",
            Request::SetFlag {
                item: small.clone(),
                set: from(json!({ "why": "it waits", "for": on })),
            },
        );
    }
    for (kind, target) in [
        ("file", "studies/a.md"),
        ("branch", "x"),
        ("url", "https://example.com"),
        ("commit", "abcdef012"),
    ] {
        test.done(
            "pm",
            Request::AddLink {
                item: first.clone(),
                link: from(json!({ "kind": kind, "target": target, "label": "a label" })),
            },
        );
    }
    test.done("pm", log(&first, "one\n  more"));
    test.done("pm", state(&small, IssueState::Doing, None));
    test.done(
        "pm",
        state(&small, IssueState::Blocked, Some("waits: for the user")),
    );
    test.done("pm", state(&docs, IssueState::Dropped, Some("not wanted")));
    // A delivery which was given up, and one which is pushed; an issue taken out of it red.
    test.done(
        "pm",
        Request::Join {
            issue: words("T0103"),
            commit: words("abc"),
        },
    );
    test.done(
        "human",
        Request::GiveUpDelivery {
            delivery: words("B306"),
            why: words("the machine is gone"),
        },
    );
    test.done(
        "pm",
        Request::OpenDelivery {
            open: OpenDelivery::default(),
        },
    );
    std::fs::write(test.ledger_of().join("it/B307.md"), "").unwrap();
    test.write("B307-1", "integration-designer");
    let reviewer = test.done("pm", dispatch("B307-1")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, pass("B307-1"));
    test.write("B307-2", "merge-tester");
    let tester = test.done("pm", dispatch("B307-3")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let handed = || Request::Submit {
        logs: vec![],
        task: words("B307-3"),
        submit: Submit {
            what: words("green"),
            commits: vec![],
            for_user: None,
            confirm: [
                "compile-check-rust",
                "compile-check-java",
                "full-test-green",
                "output-read",
            ]
            .map(words)
            .to_vec(),
        },
    };
    test.done(&tester, start("B307-3"));
    let request = Request::AddFile {
        item: words("B307-3"),
        file: a_file("tests.log"),
    };
    test.done(&tester, request);
    test.done(&tester, handed());
    let reviewer = test.done("pm", dispatch("B307-3")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, give_back("B307-3", Some("join")));
    test.done(&tester, start("B307-3"));
    test.done(&tester, handed());
    test.review("B307-3");
    test.write("B307-4", "docs-writer");
    let (one, other) = (words("T0002"), words("T0103"));
    test.done(
        "pm",
        Request::Reopen {
            task: format!("{one}-2"),
            why: words("again"),
        },
    );
    test.done(
        "pm",
        Request::PushDelivery {
            delivery: words("B307"),
            commit: words("def"),
            confirm: ["docs-read", "precheck-clean"].map(words).to_vec(),
        },
    );
    test.done(
        "pm",
        Request::Reopen {
            task: format!("{other}-3"),
            why: words("it came back"),
        },
    );
    std::fs::write(test.ledger_of().join("selfcheck/T0103-code.tsv"), "").unwrap();
    for n in [3, 4] {
        test.write(&format!("{other}-{n}"), "runtime-engineer");
        test.review(&format!("{other}-{n}"));
    }
    test.done("pm", state(&other, IssueState::MergeQueue, None));
    test.done(
        "pm",
        Request::Join {
            issue: other.clone(),
            commit: words("fed"),
        },
    );
    test.done(
        "pm",
        Request::OpenDelivery {
            open: OpenDelivery {
                issues: vec![other.clone()],
                hours: Some(4),
            },
        },
    );
    test.done(
        "pm",
        Request::TakeOutOfDelivery {
            delivery: words("B308"),
            issue: other.clone(),
            taken: TakenOut {
                red: words("x_test"),
                cause: words("a fraction"),
                repeat: words("cargo test x"),
            },
        },
    );
    test.done(
        "pm",
        Request::Join {
            issue: other,
            commit: words("fee"),
        },
    );
    test.at("2027-01-02 09:00");
    test.done(
        "pm",
        Request::SetReached {
            sprint: words("2027-01-01"),
            reached: false,
            why: None,
        },
    );
    // The report is a task of the issue which was made at the end.
    let closing =
        "SELECT \"from\" FROM issue_link WHERE \"to\" = '2027-01-01' AND kind = 'relates'";
    let closing = table(test, closing).remove(0);
    test.done("pm", start(&format!("{closing}-1")));
    test.done(
        "pm",
        Request::AppendSection {
            item: words("2027-01-01"),
            name: words("Report"),
            text: words("Not reached."),
        },
    );
    test.done(
        "pm",
        Request::CancelSprint {
            sprint: words("2027-01-02"),
            why: words("a holiday"),
            told: Some(words("no work")),
            told_from: None,
        },
    );
    test.done(
        "pm",
        Request::RetirePerson {
            person: writer,
            version: None,
            why: words("enough"),
        },
    );
    // The day after: a delivery is pushed while a sprint runs, in which the first issue is.
    test.at("2027-01-03 09:00");
    test.done(
        "pm",
        Request::ChooseIssue {
            sprint: words("2027-01-03"),
            issue: first.clone(),
            why: None,
            version: None,
        },
    );
    test.done(
        "pm",
        Request::AddToDelivery {
            delivery: words("B308"),
            issue: words("T0103"),
        },
    );
    for n in 1..5 {
        test.done(
            "human",
            Request::Skip {
                task: format!("B308-{n}"),
                why: words("a trial"),
            },
        );
    }
    test.done(
        "pm",
        Request::PushDelivery {
            delivery: words("B308"),
            commit: words("fff"),
            confirm: ["docs-read", "precheck-clean"].map(words).to_vec(),
        },
    );
    // Files: one that counted, one withdrawn, a report with its place and its comment, and one without.
    test.done(
        "pm",
        Request::AddFile {
            item: first.clone(),
            file: a_file("trial.log"),
        },
    );
    test.done(
        "pm",
        Request::AddFile {
            item: words("B308-2"),
            file: a_file("it.log"),
        },
    );
    let last = rows(test, "SELECT max(number) FROM file")[0][0]
        .parse()
        .unwrap();
    test.done("pm", Request::WithdrawFile { file: last });
    let contents = pm_core::files::Contents {
        folder: test.folder.path().join("files"),
        most: None,
    };
    let laid = pm_core::files::lay(
        &contents,
        FileKind::Log,
        "report.md",
        b"T0101 review\nNeeds: none",
        START,
        &[],
    )
    .unwrap();
    let report = |masked| NewFile {
        kind: FileKind::Report,
        masked,
        ..laid.clone()
    };
    let runs = "SELECT r.id FROM run r JOIN assignment a ON a.user = r.user AND a.since <= r.started AND (a.until IS NULL OR a.until >= r.started) ORDER BY r.id LIMIT 1";
    let run = rows(test, runs)[0][0].clone();
    test.done(
        "server",
        Request::AddReport {
            file: report(1),
            heard: heard("a1", 7),
            run: Some(run),
        },
    );
    test.done(
        "server",
        Request::AddReport {
            file: report(0),
            heard: heard("a2", 8),
            run: None,
        },
    );
    // Still at work, with a session which is open.
    test.done(
        "pm",
        Request::Cause {
            task: task.clone(),
            text: words("another page"),
        },
    );
    let coder = test.done("pm", dispatch(&task)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&coder, start(&task));
    // In a state which only the workflow knows.
    test.all_types();
    let text = with_to_test();
    test.done("server", Request::LoadWorkflow { text });
    let by = from(json!({ "transition": "built" }));
    test.done(&coder, Request::Move { task, by });
    assert!([designer, author].iter().all(|u| !u.is_empty()));
}

/// A new column cannot be forgotten: each is written into the files and comes back from them, or stands in `NOT_BACK`.
#[test]
fn every_column_comes_back_from_the_files() {
    // The chat lives in the database only: NO_WORK names all seven chat tables (16.3, PC1); the surface tables too (18.2).
    assert_eq!(NO_WORK.len(), 15);
    for name in ["chat_channel", "chat_message", "chat_mention", "chat_read", "chat_thread_read", "chat_delivery", "chat_edit"] {
        assert!(
            NO_WORK.iter().any(|(table, why)| *table == name && *why == "the chat lives in the database only"),
            "NO_WORK lacks {name}"
        );
    }
    for name in ["surface_submit", "surface_notice"] {
        assert!(
            NO_WORK.iter().any(|(table, why)| *table == name && *why == "surface notices live in the service only"),
            "NO_WORK lacks {name}"
        );
    }
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    test.done("pm", state("T0002", IssueState::Todo, Some("it came back")));
    test.done("pm", state("T0002", IssueState::Doing, None));
    test.done("server", Request::LoadRoles { text: ROLES.into(), agents: Some(agent_files_with_model()) });
    work_of_every_kind(&mut test);
    test.store.export().unwrap();
    let mut back = Test::empty();
    back.done("server", Request::LoadRoles { text: ROLES.into(), agents: Some(agent_files_with_model()) });
    back.done("server", load_people());
    for text in [TEMPLATE, PLAIN, &docs_later(), DELIVERY, SPRINT] {
        back.done("server", Request::LoadTemplate { text: text.into() });
    }
    ledger.attach(&mut back);
    back.now.store(
        test.now.load(std::sync::atomic::Ordering::SeqCst),
        std::sync::atomic::Ordering::SeqCst,
    );

    let pass = back.store.mirror().unwrap().unwrap();
    assert!(pass.first);
    let columns = rows(
        &test,
        "SELECT t.name, c.name FROM sqlite_schema t JOIN pragma_table_info(t.name) c WHERE t.type = 'table' ORDER BY t.name, c.cid",
    );
    let (mut wrong, mut empty) = (Vec::new(), Vec::new());
    for table_name in columns
        .iter()
        .map(|c| c[0].clone())
        .collect::<std::collections::BTreeSet<_>>()
    {
        if NO_WORK.iter().any(|n| n.0 == table_name) {
            continue;
        }
        let kept: Vec<_> = columns
            .iter()
            .filter(|c| c[0] == table_name)
            .map(|c| c[1].clone())
            .filter(|c| !NOT_BACK.iter().any(|n| n.0 == format!("{table_name}.{c}")))
            .filter(|c| table_name != "entry" || c != "number") // compared below
            .collect();
        let all = kept
            .iter()
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let of = |t: &Test| {
            let mut found = rows(t, &format!("SELECT {all} FROM {table_name}"));

            found.sort();
            found
        };
        let (here, there) = (of(&test), of(&back));
        for (n, column) in kept.iter().enumerate() {
            if here.iter().all(|r| r[n] == "-") {
                empty.push(format!("{table_name}.{column}"));
            }
        }
        for row in here.iter().filter(|r| !there.contains(r)) {
            wrong.push(format!("{table_name} lost  {}", row.join(" | ")));
        }
        for row in there.iter().filter(|r| !here.contains(r)) {
            wrong.push(format!("{table_name} other {}", row.join(" | ")));
        }
        if here.len() != there.len() {
            wrong.push(format!(
                "{table_name} has {} rows, and {} came back",
                here.len(),
                there.len()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // An entry of an item which was touched here has its number again: an answer names it. No other one gets such a number.
    let numbers = |t: &Test| {
        let mut all = rows(
            t,
            "SELECT number, item, kind, text FROM entry ORDER BY number",
        );
        all.retain(|r| {
            let owner = r[1].split('.').next().unwrap();
            ledger.path().join(format!("pm/{owner}.json")).exists()
        });
        all
    };
    assert!(numbers(&test).len() > 10);
    assert_eq!(numbers(&test), numbers(&back));
    // No request sets these yet: slice 2a does.
    empty.retain(|c| !["entry.edited", "entry.withdrawn", "entry.answers"].contains(&c.as_str()));
    assert_eq!(
        empty,
        Vec::<String>::new(),
        "a column without a value is not tried here: work_of_every_kind has to set it"
    );
    // And the same again from there: nothing is lost on the second way either.
    let files = |ledger: &Ledger| {
        std::fs::read_dir(ledger.path().join("pm"))
            .unwrap()
            .flatten()
            .map(|e| (e.file_name(), std::fs::read(e.path()).unwrap()))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let before = files(&ledger);
    back.done(
        "human",
        Request::SetMode {
            mode: Mode::Service,
        },
    );
    back.done("human", log("T0104", "a"));
    back.store.export().unwrap();
    let after = files(&ledger);
    for (name, words) in before.iter().filter(|(n, _)| {
        !["runs.jsonl", "users.jsonl", "T0104.json"].contains(&n.to_str().unwrap())
    }) {
        let (words, again) = (
            String::from_utf8_lossy(words),
            String::from_utf8_lossy(&after[name]),
        );
        let other: Vec<_> = words
            .lines()
            .zip(again.lines())
            .filter(|(a, b)| a != b)
            .collect();
        assert!(words == again, "{name:?}: {other:#?}");
    }
}

/// An issue goes on with the version of the template it began with, also in a database which was empty, and which has only the
/// text that is on `main` now.
#[test]
fn the_versions_of_the_templates_come_back() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    test.done("server", Request::LoadTemplate { text: docs_later() });
    let docs = test
        .done(
            "pm",
            issue(json!({ "title": "Of docs", "template": "docs" })),
        )
        .id;
    test.done("pm", set(&docs, json!({ "version": 1, "estimate_h": 1 })));
    test.write(&format!("{docs}-1"), "helper");
    test.store.export().unwrap();

    let versions = "SELECT version, text FROM template WHERE name = 'docs' ORDER BY version";
    let newest = DOCS.replace("审校", "复查");
    for (on_main, more) in [(DOCS, true), (&docs_later(), false), (&newest, true)] {
        let mut back = Test::empty();
        back.done("server", Request::LoadRoles { text: ROLES.into(), agents: None });
        back.done("server", load_people());
        for text in [TEMPLATE, PLAIN, on_main, DELIVERY, SPRINT] {
            back.done("server", Request::LoadTemplate { text: text.into() });
        }
        ledger.attach(&mut back);
        assert!(back.store.mirror().unwrap().unwrap().first);
        let of_issue =
            format!("SELECT template, template_version FROM issue WHERE item = '{docs}'");
        assert_eq!(table(&back, &of_issue), ["docs | 2"]);
        assert_eq!(back.states(&docs), test.states(&docs));
        let mut expected = rows(&test, versions);
        if more {
            expected.push(vec!["3".into(), on_main.into()]); // what is on `main` rules for new issues
        }
        assert_eq!(rows(&back, versions), expected);
        assert!(back.store.mirror().unwrap().is_none(), "nothing is new");
        // The work goes on with it.
        back.done(
            "human",
            Request::SetMode {
                mode: Mode::Service,
            },
        );
        back.done("human", log(&docs, "a"));
    }
}

/// A trial database follows the files which the real one writes: a number can be given there already. Then the entry gets
/// another one, and the next pass finds nothing to do.
#[test]
fn a_number_which_is_taken_is_given_anew() {
    let ledger = Ledger::new();
    let mut real = ledger.switched();
    let mut trial = ledger.taken_over();
    let comment = |test: &mut Test, item: &str, text: &str| {
        test.done(
            "human",
            Request::Comment {
                item: item.into(),
                text: text.into(),
            },
        )
    };
    comment(&mut real, "T0101", "a");
    real.store.export().unwrap();
    trial.store.mirror().unwrap().unwrap();
    // By hand a line of the log of another issue; the trial gives it the next number, and so does the real one to a comment.
    ledger.change(
        "tasks/T0104-small.md",
        "## Brief\n\nx\n",
        "## Brief\n\nx\n\n## Log\n\n- 2027-01-01 10:00 pm: by hand\n",
    );
    trial.store.mirror().unwrap().unwrap();
    comment(&mut real, "T0101", "b");
    real.store.export().unwrap();
    trial.store.mirror().unwrap().unwrap();
    let of = |test: &Test| {
        let sql = "SELECT text FROM entry WHERE item = 'T0101' AND user = 'human' ORDER BY number";
        table(test, sql)
    };
    assert_eq!(
        (of(&trial), of(&real)),
        (vec!["a".into(), "b".into()], vec!["a".into(), "b".into()])
    );
    let number = |test: &Test| table(test, "SELECT number FROM entry WHERE text = 'b'");
    assert_ne!(number(&trial), number(&real));
    assert!(trial.store.mirror().unwrap().is_none());
    ledger.change("scores.tsv", "p. 32", "p. 33");
    trial.store.mirror().unwrap();
    assert_eq!(
        of(&trial),
        ["a", "b"],
        "nothing is doubled by a pass for another file"
    );
}

/// After the way back somebody goes on in the files: they rule, and what they cannot say is kept.
#[test]
fn files_which_were_changed_after_the_way_back_rule() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    test.done(
        "human",
        Request::SetFirst {
            item: "T0101".into(),
            words: Some("before all others".into()),
            told: None,
            told_from: None,
        },
    );
    test.done("pm", set("T0101", json!({ "version": test.item("T0101", &[])["version"], "estimate_low_h": 3, "priority": "high", "told": "high" })));
    test.done(
        "human",
        Request::Comment {
            item: "T0101".into(),
            text: "First the ISAM part.".into(),
        },
    );
    test.done(
        "human",
        Request::Comment {
            item: "T0101-3".into(),
            text: "Row 5 too.".into(),
        },
    );
    test.done(
        "human",
        Request::Waive {
            item: "T0101".into(),
            rule: Code::ClaimOverlap,
            why: "a small place".into(),
        },
    );
    let docs = test
        .done(
            "pm",
            issue(json!({ "title": "Of docs", "template": "docs" })),
        )
        .id;
    test.done("pm", set(&docs, json!({ "version": 1, "estimate_h": 1 })));
    test.write(&format!("{docs}-1"), "helper");
    test.store.export().unwrap();
    ledger.change("tasks/T0101-in-work.md", "estimate_h: 4", "estimate_h: 5");
    ledger.change(
        "tasks/T0101-in-work.md",
        "- entered without a date\n",
        "- entered without a date\n- 2027-01-01 10:00 pm: by hand\n",
    );
    ledger.write(
        "gates.tsv",
        &(ledger.read("gates.tsv")
            + "2027-01-01 10:10\tT0101\tsubmit\tcode\truntime-engineer\tx\t\n"),
    );
    let path = format!("tasks/{docs}-of-docs.md");
    ledger.change(&path, "estimate_h: 1", "estimate_h: 2");
    let back = ledger.taken_over();
    assert_eq!(
        table(
            &back,
            "SELECT estimate_h, estimate_low_h, first, priority_told FROM issue WHERE item = 'T0101'"
        ),
        ["5 | 3 | before all others | high"]
    );
    assert_eq!(back.states("T0101"), "done done review todo");
    let item = back.item("T0101", &["log", "comments", "waivers"]);
    assert_eq!(
        item["log"].as_array().unwrap().last().unwrap()["text"],
        "by hand"
    );
    assert_eq!(
        (
            &item["comments"].as_array().unwrap().last().unwrap()["text"],
            &item["waivers"][0]["rule"]
        ),
        (&json!("First the ISAM part."), &json!("claim_overlap"))
    );
    let comments = "SELECT number, item, text FROM entry WHERE kind = 'comment' AND user = 'human' ORDER BY number";
    assert_eq!(
        (rows(&back, comments).len(), rows(&back, comments)),
        (2, rows(&test, comments))
    );
    assert_eq!(
        (
            back.states(&docs),
            table(
                &back,
                &format!("SELECT template, estimate_h FROM issue WHERE item = '{docs}'")
            )
        ),
        ("done todo todo".into(), vec!["docs | 2".to_owned()])
    );
}

/// The names of the tables in a file are no names of texts, and nothing breaks the form of its head.
#[test]
fn what_would_break_the_form_of_a_file_is_refused() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    for name in [
        "Log",
        "Time",
        " Log ",
        "a\nb",
        "# a",
        "(before the first heading)",
    ] {
        let write = Request::WriteSection {
            item: "T0101".into(),
            name: name.into(),
            write: WriteSection {
                version: None,
                text: "x".into(),
            },
        };
        assert_eq!(
            test.refused("human", write).error,
            Code::BadRequest,
            "{name:?}"
        );
        assert_eq!(
            test.refused(
                "human",
                Request::AppendSection {
                    item: "T0101".into(),
                    name: name.into(),
                    text: "x".into()
                }
            )
            .error,
            Code::BadRequest,
            "{name:?}"
        );
    }
    let version = test.item("T0101", &[])["version"].clone();
    for name in ["title", "short", "branch", "worktree", "role_wanted"] {
        assert_eq!(
            test.refused(
                "pm",
                set(
                    "T0101",
                    json!({ "version": version, name: "a\nstate: dropped" })
                )
            )
            .message,
            format!("{name} is one line.")
        );
    }
    assert_eq!(
        test.refused("pm", issue(json!({ "title": "a\nstate: dropped" })))
            .message,
        "title is one line."
    );
    for pattern in ["a, b", "crates/[a]", "a\nb"] {
        assert_eq!(
            test.refused("pm", claim("T0101", pattern)).error,
            Code::BadRequest,
            "{pattern:?}"
        );
    }
    let before = ledger.read("tasks/T0101-in-work.md");
    test.done("pm", log("T0101", "a"));
    test.store.export().unwrap();
    assert!(
        before
            .lines()
            .filter(|l| l.starts_with("- 2026"))
            .all(|l| ledger.read("tasks/T0101-in-work.md").contains(l))
    );
}

#[test]
fn an_export_into_the_ledger_itself_is_refused() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    let before = files(&ledger.path());
    let link = ledger.folder.path().join("a-link");
    std::os::unix::fs::symlink(ledger.path(), &link).unwrap();
    let round = ledger.path().join("../ledger/tasks/..");
    let new = link.join("new/one");
    for to in [
        ledger.path(),
        link,
        round,
        ledger.path().join("pm"),
        new,
        ledger.folder.path().to_owned(),
    ] {
        let refused = test.store.export_to(&to).unwrap_err();
        assert!(
            refused.message.contains("is the ledger, or holds it"),
            "{}: {refused}",
            to.display()
        );
    }
    let by_a_way_which_is_not_there = ledger.folder.path().join("none/../.claude/ledger/pm");
    let refused = test
        .store
        .export_to(&by_a_way_which_is_not_there)
        .unwrap_err();
    assert!(
        refused.message.contains("name it without `..`"),
        "{refused}"
    );
    assert_eq!(files(&ledger.path()), before);
    let made = |p: &Path| p.exists();
    assert!(
        !made(&ledger.path().join("pm"))
            && !made(&ledger.path().join("new"))
            && !made(&ledger.folder.path().join("none"))
    );
}

#[test]
fn a_file_which_somebody_else_changed_is_not_written_over() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    test.done("pm", state("T0102", IssueState::Todo, None));
    test.store.export().unwrap();
    assert_eq!(test.store.foreign().unwrap(), Vec::<String>::new());
    ledger.change("tasks/T0102-blocked.md", "title: Blocked", "title: By hand");
    assert_eq!(test.store.foreign().unwrap(), ["tasks/T0102-blocked.md"]);
    test.done("pm", state("T0102", IssueState::Dropped, Some("a")));
    test.done("pm", log("T0101", "here"));
    let done = test.store.export().unwrap();
    assert_eq!(done.foreign, ["tasks/T0102-blocked.md"]);
    assert!(
        ledger.read("tasks/T0102-blocked.md").contains("By hand"),
        "it stays until the PM decides"
    );
    assert!(ledger.read("tasks/T0101-in-work.md").contains("pm: here"));
    // Nothing is changed here meanwhile, and it is still waiting. When it is put back, it is written with all of it.
    assert_eq!(
        test.store.export().unwrap().foreign,
        ["tasks/T0102-blocked.md"]
    );
    let by_hand = ledger.read("tasks/T0102-blocked.md");
    ledger.write(
        "tasks/T0102-blocked.md",
        &by_hand.replace("title: By hand", "title: Blocked"),
    );
    let done = test.store.export().unwrap();
    assert_eq!(
        (done.foreign, done.written.len()),
        (Vec::<String>::new(), 1),
        "the old place is left"
    );
    assert!(
        ledger
            .read("tasks/done/T0102-blocked.md")
            .contains("state: dropped")
            && !ledger.path().join("tasks/T0102-blocked.md").exists()
    );
    assert_eq!(test.store.foreign().unwrap(), Vec::<String>::new());
    assert_eq!(test.store.export().unwrap(), pm_core::Export::default());
    // The same with a table, which stays in its place.
    let gates = ledger.read("gates.tsv");
    ledger.write("gates.tsv", &format!("{gates}x\n"));
    test.done(
        "pm",
        Request::Reopen {
            task: "T0101-2".into(),
            why: "a".into(),
        },
    );
    assert_eq!(test.store.export().unwrap().foreign, ["gates.tsv"]);
    ledger.write("gates.tsv", &gates);
    assert_eq!(test.store.export().unwrap().written, ["gates.tsv"]);
    assert!(
        ledger.read("gates.tsv").contains("opened again: a")
            && test.store.foreign().unwrap().is_empty()
    );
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
    // A member who was changed on the page goes with it.
    let people = repository.join("tools/pm/people.toml");
    std::fs::create_dir_all(people.parent().unwrap()).unwrap();
    std::fs::write(&people, PEOPLE).unwrap();
    test.member("helper");
    assert!(test.store.write_people().unwrap());
    assert!(test.store.commit_export().unwrap().is_ok());
    let on_main = git(&repository, &["show", "main:tools/pm/people.toml"]);
    assert!(on_main.contains("id = \"helper-d\""), "{on_main}");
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

/// Also when a pass changes nothing but the state of a task: score.py reads the figure.
#[test]
fn the_progress_follows_each_pass() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    let id = test.add_issue(json!({ "title": "New" }));
    let progress = |test: &mut Test| {
        test.later(60);
        test.store.export().unwrap();
        let file = ledger.read(&format!("tasks/{id}-new.md"));
        let line = file.lines().find(|l| l.starts_with("progress:"));
        line.unwrap().to_owned()
    };
    assert_eq!(progress(&mut test), "progress: 0");
    for (n, role, wanted) in [
        (1, "task-investigator", "progress: 10"),
        (2, "internal-designer", "progress: 40"),
    ] {
        let before = progress(&mut test);
        test.write(&format!("{id}-{n}"), role);
        assert_eq!(progress(&mut test), before, "handed over is not passed");
        test.review(&format!("{id}-{n}"));
        assert_eq!(progress(&mut test), wanted);
    }
}

/// One which this program cannot open is refused before the good one is moved.
#[test]
fn a_backup_of_another_form() {
    let folder = tempfile::tempdir().unwrap();
    let (path, old) = (folder.path().join("pm.db"), folder.path().join("old.db"));
    drop(Store::open(&path).unwrap());
    for (form, words) in [
        (2, "Its issues have no tasks yet"),
        (99, "Use the newer program"),
    ] {
        let c = rusqlite::Connection::open(&old).unwrap();
        c.execute_batch("CREATE TABLE IF NOT EXISTS change (seq INTEGER)")
            .unwrap();
        c.pragma_update(None, "user_version", form).unwrap();
        drop(c);
        let before = std::fs::read(&path).unwrap();
        let refused = backup::restore(&old, &path, folder.path(), "1").unwrap_err();
        assert!(refused.message.contains(words), "{refused}");
        assert_eq!(std::fs::read(&path).unwrap(), before);
        Store::open(&path).unwrap();
    }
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

    // After it: an issue, a delivery and a run, which stand in the export, and one more issue which does not.
    test.later(3600);
    let given = test.done("pm", issue(json!({ "title": "After it" }))).id;
    assert_eq!(
        test.done("pm", Request::NewRun { user: "wbs".into() }).more["run"],
        "R0002"
    );
    test.store.export().unwrap();
    assert_eq!(given, "T0105");
    let last = test
        .done("pm", issue(json!({ "title": "Only in the database" })))
        .id;
    assert_eq!(last, "T0106");
    std::fs::write(ledger.path().join("it/B311.md"), "").unwrap();
    // The old export files are gone: the floor and the newer issues come from the database and the git history.
    std::fs::remove_dir_all(ledger.path().join("tasks")).unwrap();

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
            && restored.newer.contains(&"T0106".to_owned()),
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
    let next = test.done("human", issue(json!({}))).id;
    assert_eq!(next, "T0107");
    test.done("human", state("T0103", IssueState::Dropped, Some("a")));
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
                    issues: vec![next],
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

/// The floor of a restore counts the task files which git history has, also those deleted before the backup.
#[test]
fn a_restore_finds_ids_of_deleted_task_files_in_git_history() {
    let ledger = Ledger::new();
    ledger.write("tasks/T0999-gone.md", "x");
    ledger.commit("2026-12-31T09:00:00Z");
    std::fs::remove_file(ledger.path().join("tasks/T0999-gone.md")).unwrap();
    ledger.commit("2026-12-31T09:10:00Z");
    let mut test = ledger.switched();
    let folder = test.folder.path().join("backup");
    let first = test.store.backup(&folder).unwrap().unwrap();
    let (path, repository) = (test.path.clone(), ledger.folder.path().to_owned());
    let last = test.last_change();
    drop(test.store);
    std::fs::remove_dir_all(ledger.path().join("tasks")).unwrap();
    let restored = backup::restore(&first, &path, &repository, "2026-12-31-1700").unwrap();
    assert_eq!(restored.last_change, last);
    test.store = Store::open(&path).unwrap();
    ledger.attach(&mut test);
    let next = test.done("human", issue(json!({}))).id;
    assert_eq!(next, "T1000");
}

#[test]
fn a_damaged_copy_is_no_backup() {
    let mut test = Test::with_issue();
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
    fn ledger_of(&self) -> PathBuf {
        self.ledger.clone().unwrap()
    }

    /// The clock at a time of a day, and what it brings.
    fn at(&mut self, time: &str) {
        let at: i64 = rows(self, &format!("SELECT unixepoch('{time}', 'utc')"))[0][0]
            .parse()
            .unwrap();
        self.now.store(at, std::sync::atomic::Ordering::SeqCst);
        self.done("server", Request::Clock {});
    }

    /// Through without its tasks, for a test which is about something else.
    fn ready_for_delivery(&mut self, issue: &str) {
        for n in 1..=4 {
            self.done(
                "human",
                Request::Skip {
                    task: format!("{issue}-{n}"),
                    why: "a".into(),
                },
            );
        }
        for to in [IssueState::Doing, IssueState::MergeQueue] {
            self.done("human", state(issue, to, None));
        }
        self.done(
            "human",
            Request::Join {
                issue: issue.into(),
                commit: "abc".into(),
            },
        );
    }
}

/// What the user does on the board stands in `gates.tsv` as what an agent does with its verbs.
#[test]
fn a_move_on_the_board_stands_in_the_files() {
    let ledger = Ledger::new();
    let mut test = ledger.switched();
    std::fs::write(ledger.path().join("selfcheck/T0101-code.tsv"), "").unwrap();
    // It waited for this one.
    test.done(
        "human",
        state("T0102", IssueState::Dropped, Some("not needed")),
    );
    let user = test.member("runtime-engineer");
    let step = |task: &str, by: serde_json::Value| Request::Move {
        task: task.into(),
        by: from(by),
    };
    for by in [
        json!({ "transition": "start", "user": user }),
        json!({ "transition": "submit", "what": "all rows" }),
        json!({ "transition": "return", "why": "row 3" }),
        json!({ "transition": "submit", "what": "row 3 too" }),
        json!({ "transition": "pass" }),
        json!({ "transition": "reopen", "why": "a page" }),
    ] {
        test.done("human", step("T0101-3", by));
    }
    let left_out = json!({ "transition": "leave_out", "why": "by hand" });
    test.done("human", step("T0101-4", left_out));
    test.store.export().unwrap();
    let file = ledger.read("gates.tsv");
    let new: Vec<_> = file.strip_prefix(GATES).unwrap().lines().collect();
    let words: Vec<_> = new
        .iter()
        .map(|l| l.split_once("\tT0101\t").unwrap().1.replace(&user, "x"))
        .collect();
    assert_eq!(
        words,
        [
            "submit\tcode\tx\tall rows\t",
            "return\tcode\thuman\trow 3\t",
            "submit\tcode\tx\trow 3 too\t",
            "pass\tcode\thuman\t\t",
            // Only a return of the last gate opens a passed one, by gate.py.
            "return\tunit\thuman\topened again: a page\tcode",
            "pass\tunit\thuman\tleft out: by hand\t",
        ]
    );
}

/// Names of the old ledger are no members; the role of an agent stands in the file which `usage.py` keeps of it. What the PM did is of
/// its member, also when that one comes later.
#[test]
fn who_stands_in_the_old_files() {
    let ledger = Ledger::new();
    let mut test = Test::empty();
    test.done("server", Request::LoadRoles { text: ROLES.into(), agents: None });
    for text in [TEMPLATE, PLAIN, DOCS, DELIVERY, SPRINT] {
        test.done("server", Request::LoadTemplate { text: text.into() });
    }
    ledger.attach(&mut test);
    let usage = test.folder.path().join("usage");
    std::fs::create_dir_all(&usage).unwrap();
    let head = "{\"role\":\"general-purpose\",\"tasks\":[]}\n";
    let agent = "a5cee3df765e500a6";
    test.store.mirror().unwrap().unwrap();
    let of = |test: &Test, id: &str| {
        table(
            test,
            &format!("SELECT kind, role, active FROM user WHERE id = '{id}'"),
        )
    };
    let id = format!("{agent}@T0103");
    assert_eq!(of(&test, &id), ["old | - | 0"]);
    assert_eq!(of(&test, "pm"), ["old | pm | 0"]);
    assert_eq!(
        of(&test, "design-reviewer@T0103"),
        ["old | design-reviewer | 0"]
    );
    let members = "SELECT count(*) FROM user WHERE kind = 'agent'";
    assert_eq!(table(&test, members), ["0"], "an import makes no member");
    let by_pm = "SELECT DISTINCT user FROM entry WHERE user IN ('pm', 'chief')";
    assert_eq!(table(&test, by_pm), ["pm"]);

    std::fs::write(usage.join(format!("{agent}.jsonl")), head).unwrap();
    test.done("server", load_people());
    assert_eq!(table(&test, by_pm), ["chief"]);
    // The next pass finds the role, and undoes nothing.
    ledger.write("tasks/T0109-new.md", "---\nid: T0109\ntitle: New\nstate: todo\npriority: low\nsize: S\nestimate_h: 1\ndepends: []\n---\n\n## Brief\n\nx\n");
    test.store.mirror().unwrap().unwrap();
    assert_eq!(of(&test, &id), ["old | helper | 0"]);
    assert_eq!(table(&test, by_pm), ["chief"]);
    assert!(test.team(&id).is_null() && test.team("chief")["active"] == 1);
    test.tables();
}

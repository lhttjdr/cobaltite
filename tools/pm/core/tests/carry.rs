//! A database from before issues had tasks: filled anew, with what only the service has (DESIGN.md, 11.4).

mod support;

use pm_api::{Code, Refusal, Request};
use pm_core::{Store, renew};
use rusqlite::Connection;
use serde_json::json;
use std::path::{Path, PathBuf};
use support::*;

/// As the program of before left it, with a team, a run and two sprints.
fn old(folder: &Path, mode: &str) -> PathBuf {
    let path = folder.join("pm.db");
    let c = Connection::open(&path).unwrap();
    c.pragma_update(None, "journal_mode", "WAL").unwrap();
    c.execute_batch(include_str!("old/0001.sql")).unwrap();
    c.execute_batch(include_str!("old/0002.sql")).unwrap();
    c.pragma_update(None, "user_version", 2).unwrap();
    c.execute_batch(&format!(
        "INSERT INTO role VALUES ('java-engineer', 'Java 工程师', 'java', 0, 'author'), ('pm', '项目经理', 'pm', 1, 'pm'), ('former', '旧成员', 'former', 0, 'helper');
        INSERT INTO user (id, kind, name, role, active, created, retired, retire_reason) VALUES
            ('human', 'human', '用户', NULL, 1, 5, NULL, NULL), ('server', 'system', '服务', NULL, 1, 5, NULL, NULL), ('pool', 'system', '测试机池', NULL, 1, 5, NULL, NULL),
            ('pm', 'agent', '项目经理', 'pm', 1, 5, NULL, NULL), ('java-a', 'agent', 'Java 工程师甲', 'java-engineer', 0, 6, 9, 'enough'),
            ('java-b', 'agent', 'Java 工程师乙', 'java-engineer', 1, 7, NULL, NULL), ('x@T0001', 'agent', 'x@T0001', 'former', 0, 6, 6, 'of the files');
        INSERT INTO run (id, user, started, ended) VALUES ('R0012', 'pm', 8, NULL);
        INSERT INTO setting (name, version, text, at) VALUES ('mode', 1, '{mode}', 5), ('private-words', 1, 'secret plan', 5), ('private-words', 2, 'other plan', 6);
        INSERT INTO template (name, version, text, at) VALUES ('software', 1, '[[step]]', 5);
        INSERT INTO item (id, kind, position, title, state) VALUES ('T0001', 'task', 1, 'A', 'todo'), ('2026-12-31', 'sprint', 1, 'Sprint 2026-12-31', 'closed'), ('2027-01-01', 'sprint', 2, 'Sprint 2027-01-01', 'planned');
        INSERT INTO sprint (item, goal, \"from\", \"to\", reached, reason) VALUES ('2026-12-31', 'The first', 10, 20, 0, 'two were red'), ('2027-01-01', 'The second', 20, 30, NULL, NULL);"
    ))
    .unwrap();
    path
}

fn all(path: &Path, sql: &str) -> Vec<String> {
    let c = Connection::open(path).unwrap();
    let mut s = c.prepare(sql).unwrap();
    let n = s.column_count();
    let row = |r: &rusqlite::Row| -> rusqlite::Result<String> {
        let cell = |i| r.get::<_, rusqlite::types::Value>(i);
        let cells: rusqlite::Result<Vec<_>> = (0..n).map(cell).collect();
        let word = |v: &rusqlite::types::Value| match v {
            rusqlite::types::Value::Null => "-".to_owned(),
            rusqlite::types::Value::Integer(i) => i.to_string(),
            rusqlite::types::Value::Text(t) => t.clone(),
            other => format!("{other:?}"),
        };
        Ok(cells?.iter().map(word).collect::<Vec<_>>().join(" | "))
    };
    s.query_map([], row).unwrap().map(Result::unwrap).collect()
}

fn is_carried(path: &Path) {
    assert_eq!(
        all(
            path,
            "SELECT id, kind, active, retire_reason FROM user WHERE kind IN ('agent', 'old') ORDER BY rowid"
        ),
        [
            "pm | old | 0 | not in people.toml",
            "java-a | old | 0 | not in people.toml",
            "java-b | old | 0 | not in people.toml"
        ]
    );
    assert_eq!(
        all(
            path,
            "SELECT s.item, i.state, s.goal, s.reached, s.reason FROM sprint s JOIN item i ON i.id = s.item"
        ),
        [
            "2026-12-31 | closed | The first | 0 | two were red",
            "2027-01-01 | planned | The second | - | -"
        ]
    );
    assert_eq!(
        all(
            path,
            "SELECT name, version, text FROM setting ORDER BY name, version"
        ),
        [
            "mode | 1 | mirror",
            "numbers-above | 1 | {\"R\":12}",
            "private-words | 1 | secret plan",
            "private-words | 2 | other plan"
        ]
    );
    assert_eq!(all(path, "SELECT count(*) FROM run"), ["0"]);
    assert_eq!(
        all(
            path,
            "SELECT verb, reason FROM change WHERE verb NOT IN ('set_up', 'conductor_user')"
        ),
        ["carry_over | carried over from pm-steps.db"]
    );
}

#[test]
fn what_only_the_service_has_goes_with_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = old(folder.path(), "mirror");
    // Nothing to fill it with: it is as it was.
    let before = std::fs::read(&path).unwrap();
    let refused = renew(&path, &|| Err(Refusal::new(Code::BadRequest, "no types")));
    assert_eq!(refused.unwrap_err().message, "no types");
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!folder.path().join("pm-steps.db").exists());
    let done = renew(&path, &|| Ok(())).unwrap().unwrap();
    assert_eq!((done.users, done.sprints), (3, 2));
    is_carried(&path);
    assert_eq!(
        all(&done.aside, "SELECT id FROM item WHERE kind = 'task'"),
        ["T0001"],
        "the old one can be read"
    );
    assert_eq!(renew(&path, &|| Ok(())).unwrap(), None, "once");

    // It is filled from the files, and the goals stay.
    let mut test = Test::empty();
    std::fs::remove_file(&test.path).unwrap();
    for end in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{end}", test.path.display()));
    }
    std::fs::rename(&path, &test.path).unwrap();
    let ledger = test.folder.path().join("ledger");
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    let head = "---\nid: T0001\ntitle: A\nstate: todo\nsprint: 2027-01-01\n---\n";
    std::fs::write(ledger.join("tasks/T0001-a.md"), head).unwrap();
    let repository = test.folder.path().join("repository");
    std::fs::create_dir_all(&repository).unwrap();
    for words in [
        vec!["init", "-q", "-b", "main"],
        vec!["commit", "-qm", "a", "--allow-empty"],
    ] {
        let who = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
        let mut git = std::process::Command::new("git");
        git.arg("-C").arg(&repository).args(who).args(words);
        assert!(git.status().unwrap().success());
    }
    test.store = Store::open(&test.path).unwrap().with(pm_core::Config {
        places: pm_core::Places {
            files: Default::default(),
            ledger,
            repository,
            programs: test.folder.path().join("checks"),
        },
        agents: pm_core::Agents::default(),
    });
    test.done("server", Request::LoadRoles { text: ROLES.into(), agents: None });
    test.done("server", load_people());
    for text in [TEMPLATE, PLAIN, DOCS, DELIVERY, SPRINT] {
        test.done("server", Request::LoadTemplate { text: text.into() });
    }
    assert!(test.store.mirror().unwrap().unwrap().first);
    let sprint = test.item("2027-01-01", &[]);
    assert_eq!(sprint["goal"], json!("The second"));
    let chosen = "SELECT sprint, issue FROM sprint_issue";
    assert_eq!(all(&test.path, chosen), ["2027-01-01 | T0001"]);
    let hello = test.done("pm", Request::Hello { take_over: false, session: None });
    assert_eq!(hello.more["run"], "R0013", "no number is given twice");
    test.tables();
}

/// Killed after the old one was moved aside, or while the new one was written: the next start makes it whole.
#[test]
fn killed_on_the_way() {
    let folder = tempfile::tempdir().unwrap();
    let path = old(folder.path(), "mirror");
    let aside = folder.path().join("pm-steps.db");
    Connection::open(&path)
        .unwrap()
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .unwrap();
    std::fs::rename(&path, &aside).unwrap();
    std::fs::write(folder.path().join("pm-new.db"), "half").unwrap();
    renew(&path, &|| Ok(())).unwrap().unwrap();
    is_carried(&path);
    assert!(!folder.path().join("pm-new.db").exists());
}

#[test]
fn what_is_not_renewed() {
    let folder = tempfile::tempdir().unwrap();
    assert_eq!(
        renew(&folder.path().join("pm.db"), &|| Ok(())).unwrap(),
        None,
        "none is there"
    );
    let path = old(folder.path(), "service");
    let refused = renew(&path, &|| Ok(())).unwrap_err().message;
    assert!(
        refused.starts_with("This database rules the ledger"),
        "{refused}"
    );
    assert_eq!(
        all(&path, "SELECT count(*) FROM item"),
        ["3"],
        "it is as it was"
    );

    let folder = tempfile::tempdir().unwrap();
    let path = old(folder.path(), "mirror");
    std::fs::write(folder.path().join("pm-steps.db"), "another").unwrap();
    let refused = renew(&path, &|| Ok(())).unwrap_err().message;
    assert!(refused.contains("is there already"), "{refused}");
    // One of now is left alone, also beside an old one.
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("pm.db");
    drop(Store::open(&path).unwrap());
    std::fs::write(folder.path().join("pm-steps.db"), "another").unwrap();
    assert_eq!(renew(&path, &|| Ok(())).unwrap(), None);
}

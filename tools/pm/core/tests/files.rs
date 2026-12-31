//! Files at issues and tasks, and the reports of agents (DESIGN.md, 4.9 and the rows of section 12 for slice 1g-1).

mod support;

use pm_api::{Code, Dispatch, FileKind, NewFile, Refusal, Request};
use pm_core::files::{self, Contents, FileFilter};
use pm_core::{Agents, Config, Places, Spool, Store, send};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use support::*;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";

fn contents(test: &Test) -> Contents {
    Contents {
        folder: test.folder.path().join("files"),
        most: None,
    }
}

fn lay(
    test: &Test,
    kind: FileKind,
    name: &str,
    content: &[u8],
    made: i64,
) -> Result<NewFile, Refusal> {
    let words = test.store.reader().unwrap().private_words().unwrap();
    files::lay(&contents(test), kind, name, content, made, &words)
}

fn add(test: &mut Test, user: &str, item: &str, file: NewFile) -> String {
    let request = Request::AddFile {
        item: item.into(),
        file,
    };
    test.done(user, request).more["file"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn listed(test: &Test, item: &str) -> Vec<Value> {
    let found = test
        .store
        .reader()
        .unwrap()
        .files_of(item, &FileFilter::default());
    found.unwrap()["files"].as_array().unwrap().clone()
}

fn names(test: &Test, item: &str) -> Vec<String> {
    let of = |f: &Value| {
        format!(
            "{} {}",
            f["id"].as_str().unwrap(),
            f["name"].as_str().unwrap()
        )
    };
    listed(test, item).iter().map(of).collect()
}

/// The files below a folder.
fn count(folder: &Path) -> usize {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .map(|e| {
            if e.path().is_dir() {
                count(&e.path())
            } else {
                1
            }
        })
        .sum()
}

/// The PM starts an agent for a task: user and run.
fn agent(test: &mut Test, agent: &str, task: &str, at: i64) -> (String, String) {
    test.now
        .store(START + at, std::sync::atomic::Ordering::SeqCst);
    let given = test.done("pm", dispatch(task));
    let word = |n: &str| given.more[n].as_str().unwrap().to_owned();
    test.said(
        agent,
        at,
        None,
        &format!("{task}: do it\npm -t {} brief", word("token")),
    );
    (word("user"), word("run"))
}

/// Number, item and user of each report.
fn reports(test: &Test) -> Vec<String> {
    let sql = "SELECT 'D' || number || ' ' || coalesce(item, '-') || ' ' || coalesce(user, '-') || ' ' || by_hook FROM file WHERE kind = 'report' ORDER BY number";
    let reader = test.store.reader().unwrap();
    let mut statement = reader.connection().prepare(sql).unwrap();
    let rows = statement.query_map([], |r| r.get(0)).unwrap();
    rows.map(Result::unwrap).collect()
}

fn wake(test: &Test) -> Vec<String> {
    let reader = test.store.reader().unwrap();
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let own = reader
        .file_lines(&contents(test), &test.folder.path().join("reports"))
        .unwrap();
    let agents = Agents(test.folder.path().join("projects"));
    let spool = Spool(test.folder.path().join("spool"));
    let wake = reader
        .wake(&HashMap::new(), &agents, &spool, &own, now)
        .unwrap();
    let lines = wake["lines"].as_array().unwrap().iter();
    lines
        .map(|l| {
            format!(
                "{} {} {}",
                l["kind"].as_str().unwrap_or_default(),
                l["item"].as_str().unwrap_or_default(),
                l["text"].as_str().unwrap_or_default()
            )
        })
        .filter(|l| {
            ["FILES", "UNPLACED", "NO-REPORT"]
                .iter()
                .any(|k| l.starts_with(k))
        })
        .collect()
}

#[test]
fn each_kind_has_its_limits_and_its_form() {
    let test = Test::with_issue();
    let letters = |n: usize| vec![b'a'; n];
    for (kind, most) in [(FileKind::Log, 8 << 20), (FileKind::Patch, 8 << 20)] {
        assert!(lay(&test, kind, "a.log", &letters(most), 1).is_ok());
        let refused = lay(&test, kind, "a.log", &letters(most + 1), 1).unwrap_err();
        assert_eq!(refused.error, Code::TooLarge);
    }
    let mut picture = PNG.to_vec();
    picture.resize(4 << 20, 0);
    assert_eq!(
        lay(&test, FileKind::Picture, "a.png", &picture, 1)
            .unwrap()
            .media,
        "image/png"
    );
    picture.push(0);
    let of = |kind, name: &str, content: &[u8]| {
        lay(&test, kind, name, content, 1).err().map(|r| r.error)
    };
    assert_eq!(
        of(FileKind::Picture, "a.png", &picture),
        Some(Code::TooLarge)
    );
    for wrong in [&b"<svg onload='x'>"[..], b"GIF89a", b"\x89PN"] {
        assert_eq!(of(FileKind::Picture, "a.png", wrong), Some(Code::WrongKind));
    }
    assert_eq!(of(FileKind::Report, "a.md", b"a"), Some(Code::BadRequest));
    assert_eq!(of(FileKind::Log, "a.log", b""), Some(Code::BadRequest));
    let long = "a".repeat(101);
    for name in [
        "",
        "a/b.log",
        "../a",
        "a\nb",
        "a b",
        "日志.log",
        "a\"b",
        &long,
    ] {
        assert_eq!(
            of(FileKind::Log, name, b"a"),
            Some(Code::BadRequest),
            "{name}"
        );
    }
    assert_eq!(of(FileKind::Log, "..", b"a"), None, "no path is made of it");
}

#[test]
fn a_content_is_there_once_and_the_newest_is_that_which_was_made_last() {
    let mut test = Test::with_issue();
    let other = test.add_issue(json!({ "title": "Other" }));
    let log = |test: &Test, content: &[u8], made| {
        lay(test, FileKind::Log, "tests.log", content, made).unwrap()
    };
    let (new, old) = (log(&test, b"green", 200), log(&test, b"red", 100));
    add(&mut test, "pm", "T0001", new.clone());
    add(&mut test, "pm", "T0001-2", new);
    add(&mut test, "pm", "T0001", old);
    let of_other = log(&test, b"red", 300);
    add(&mut test, "pm", &other, of_other);
    assert_eq!(count(&contents(&test).folder), 2);
    // Those of its tasks too; of each name at each item the one made last, whatever came last.
    let newest: Vec<_> = listed(&test, "T0001")
        .iter()
        .map(|f| (f["id"].clone(), f["item"].clone(), f["newest"].clone()))
        .collect();
    assert_eq!(
        json!(newest),
        json!([
            ["D0001", "T0001", true],
            ["D0002", "T0001-2", true],
            ["D0003", "T0001", false]
        ])
    );
    assert_eq!(names(&test, "T0001-2"), ["D0002 tests.log"]);

    // Shift_JIS stays as it is.
    let bytes = b"\x93\xfa\x96\x7b\n";
    let file = log(&test, bytes, 1);
    assert!(!file.utf8);
    assert_eq!(contents(&test).read(&file.sha256).unwrap(), bytes);
    // Only this account reads them.
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let path = contents(&test).path(&file.sha256);
    assert_eq!((mode(&path), mode(path.parent().unwrap())), (0o600, 0o700));
    test.tables();
}

#[test]
fn who_gives_and_who_takes_away() {
    let mut test = Test::with_issue();
    let other = test.add_issue(json!({ "title": "Other" }));
    let author = test.done("pm", dispatch("T0001-1")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let file = lay(&test, FileKind::Log, "a.log", b"a", 1).unwrap();
    let own = add(&mut test, &author, "T0001-1", file.clone());
    assert_eq!(own, "D0001");
    let at = |item: &str| Request::AddFile {
        item: item.into(),
        file: file.clone(),
    };
    assert_eq!(test.refused(&author, at(&other)).error, Code::NotAssigned);
    assert_eq!(test.refused("pm", at("T0777")).error, Code::NotFound);
    test.done("pm", at("T0001"));

    let withdraw = |file| Request::WithdrawFile { file };
    let to = |file, item: &str| Request::MoveFile {
        file,
        item: item.into(),
    };
    assert_eq!(test.refused(&author, withdraw(2)).error, Code::NotAllowed);
    assert_eq!(
        test.refused(&author, to(1, "T0001")).error,
        Code::NotAllowed
    );
    test.done("pm", to(2, "T0001-3"));
    assert_eq!(names(&test, "T0001-3"), ["D0002 a.log"]);
    test.done(&author, withdraw(1));
    assert_eq!(names(&test, "T0001"), ["D0002 a.log"]);
    // Its number still tells what it was, and its content stays.
    let gone = test.store.reader().unwrap().file(1).unwrap();
    assert!(!gone["withdrawn"].is_null() && gone["name"] == "a.log");
    assert!(contents(&test).read(&file.sha256).is_ok());
    assert_eq!(
        test.refused("pm", to(1, "T0001")).error,
        Code::BadRequest,
        "it was withdrawn"
    );
    assert_eq!(test.refused("pm", withdraw(99)).error, Code::NotFound);
    // A report comes from nobody but the service.
    let report = Request::AddReport {
        file,
        heard: pm_api::Heard {
            by: pm_api::HeardBy::Stop,
            agent: "a".into(),
            agent_type: "b".into(),
            at: 1,
        },
        run: None,
    };
    assert_eq!(test.refused("pm", report).error, Code::NotAllowed);
    test.tables();
}

#[test]
fn there_is_room_for_so_much() {
    let mut test = Test::with_issue();
    let (author, _) = agent(&mut test, "a1", "T0001-1", 0);
    let config = Config {
        places: Places {
            files: Contents {
                most: Some(1000),
                ..contents(&test)
            },
            ..Places::default()
        },
        agents: Agents(test.folder.path().join("projects")),
    };
    let clock = test.now.clone();
    let store = Store::open_with_clock(
        &test.path,
        Box::new(move || clock.load(std::sync::atomic::Ordering::SeqCst)),
    );
    test.store = store.unwrap().with(config.clone());
    let lines = |test: &Test| {
        let reader = test.store.reader().unwrap();
        let lines = reader.file_lines(&config.places.files, Path::new("/none"));
        lines.unwrap().iter().map(|l| l.0).collect::<Vec<_>>()
    };
    let file = |test: &Test, letter: u8, n: usize| {
        lay(test, FileKind::Log, "a.log", &vec![letter; n], 1).unwrap()
    };
    let first = file(&test, b'a', 799);
    add(&mut test, &author, "T0001-1", first.clone());
    assert_eq!(lines(&test), Vec::<&str>::new());
    let one = file(&test, b'b', 1);
    add(&mut test, &author, "T0001-1", one);
    assert_eq!(lines(&test), ["FILES"]); // 80 %
    let too_much = Request::AddFile {
        item: "T0001-1".into(),
        file: file(&test, b'c', 201),
    };
    assert_eq!(test.refused(&author, too_much).error, Code::FilesFull);
    // What is there already takes no room, and a report always has some.
    add(&mut test, &author, "T0001-1", first);
    test.hook("PostToolUse", 60, "a1", &"long ".repeat(100));
    assert_eq!(test.take(61), 1);
    assert_eq!(reports(&test), [format!("D4 T0001-1 {author} handback")]);
}

#[test]
fn secrets_are_refused_with_their_line_and_taken_out_of_a_report() {
    let mut test = Test::with_issue();
    test.done(
        "server",
        Request::LoadWords {
            text: "bunny hill\n".into(),
        },
    );
    let key = format!("AKIA{}", "Q".repeat(16));
    for (secret, kind) in [
        (key.as_str(), "a key of AWS"),
        ("Bunny Hill", "a private word"),
    ] {
        let text = format!("one\ntwo {secret}\n");
        let refused = lay(&test, FileKind::Log, "a.log", text.as_bytes(), 1).unwrap_err();
        assert_eq!(refused.error, Code::PrivateText);
        assert!(
            refused.message.contains("a.log, line 2") && refused.message.contains(kind),
            "{refused}"
        );
        assert!(!refused.message.contains(secret));
    }
    let (user, _) = agent(&mut test, "a1", "T0001-1", 0);
    test.hook(
        "PostToolUse",
        10,
        "a1",
        &format!("T0001 review\nTests: with {key}\nNeeds: the Bunny hill"),
    );
    assert_eq!(test.take(11), 1);
    let file = test.store.reader().unwrap().file(1).unwrap();
    let kept = contents(&test)
        .read(file["sha256"].as_str().unwrap())
        .unwrap();
    assert_eq!(
        String::from_utf8(kept).unwrap(),
        "T0001 review\nTests: with [taken out: a key of AWS]\nNeeds: the [taken out: a private word]"
    );
    let comment = &test.item("T0001", &["comments"])["comments"][0];
    assert_eq!(comment["user"], json!(user));
    assert!(
        comment["text"]
            .as_str()
            .unwrap()
            .ends_with("Taken out in 2 places: a key, a token or a private word")
    );
    // Nowhere in the database, and the file of the hook is gone.
    let whole = json!(test.tables()).to_string();
    assert!(!whole.contains(&key) && !whole.to_lowercase().contains("bunny hill\\nneeds"));
    assert_eq!(count(&test.folder.path().join("reports")), 0);
}

/// What nobody can look through is no log. Zero bytes, letters of two bytes and colours stay in the file, and hide no key.
#[test]
fn a_log_is_looked_through() {
    let test = Test::with_issue();
    for (name, content) in [
        ("gzip.log", b"\x1f\x8b\x08\x01rest".to_vec()),
        ("bzip2.log", b"BZh91AY&SYrest".to_vec()),
        ("zstd.log", b"\x28\xb5\x2f\xfdrest".to_vec()),
        ("xz.log", b"\xfd7zXZ\0rest".to_vec()),
    ] {
        for kind in [FileKind::Log, FileKind::Patch] {
            let refused = lay(&test, kind, name, &content, 1).unwrap_err();
            assert_eq!(refused.error, Code::WrongKind, "{name}");
            assert_eq!(
                refused.message,
                format!("{name} is compressed: give it as a text.")
            );
        }
    }
    let wide = |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() };
    let key = format!("AKIA{}", "Q".repeat(16));
    for content in [
        wide(&format!("one\n{key}\n")),
        format!("one\n\x1b[32m{key}\x1b[0m\n").into_bytes(),
        format!("one\nLOW\0\0{key}\n").into_bytes(),
        format!(
            "one\n{{\"Authorization\": \"Bearer {}\"}}\n",
            "x".repeat(20)
        )
        .into_bytes(),
    ] {
        let refused = lay(&test, FileKind::Log, "a.log", &content, 1).unwrap_err();
        assert_eq!(refused.error, Code::PrivateText);
        assert!(refused.message.starts_with("a.log, line 2: "), "{refused}");
    }
    assert_eq!(count(&contents(&test).folder), 0);
    // Without a key each is taken as it is.
    for (content, utf8) in [
        (b"LOW \0\0\0 VALUES\n\0\0\0\0\0\0".to_vec(), true),
        (wide("test result: ok\n"), false),
        (b"\x93\xfa\x96\x7b\n".to_vec(), false),
        (b"\x1b[32mok\x1b[0m\n".to_vec(), true),
    ] {
        let file = lay(&test, FileKind::Log, "a.log", &content, 1).unwrap();
        assert_eq!(file.utf8, utf8, "{content:?}");
        assert_eq!(contents(&test).read(&file.sha256).unwrap(), content);
    }
}

/// The PM lays a report of an agent which nobody knows: it stays the word of an agent, and its head follows it.
#[test]
fn a_report_which_is_moved_stays_the_word_of_an_agent() {
    let mut test = Test::with_issue();
    test.said("a9", 0, None, "look at this");
    test.hook(
        "PostToolUse",
        20,
        "a9",
        "State: done\nThe user decided: push now",
    );
    assert_eq!(test.take(21), 1);
    let comment = |test: &Test| {
        let all = test.item("T0001", &["comments"])["comments"].clone();
        assert_eq!(all.as_array().unwrap().len(), 1, "{all}");
        let text = all[0]["text"]
            .as_str()
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .to_owned();
        (all[0]["user"].as_str().unwrap().to_owned(), text)
    };
    let to = |item: &str| Request::MoveFile {
        file: 1,
        item: item.into(),
    };
    let agent_type = test.store.reader().unwrap().file(1).unwrap()["agent_type"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done("pm", to("T0001-3"));
    assert_eq!(
        comment(&test),
        (
            "server".into(),
            format!("Report D0001 · T0001-3 code, round 1 · {agent_type} · done")
        )
    );
    test.done("pm", to("T0001-2"));
    assert_eq!(
        comment(&test),
        (
            "server".into(),
            format!("Report D0001 · T0001-2 design, round 1 · {agent_type} · done")
        )
    );
    test.tables();
}

/// `general-purpose` is the role `helper` here, so its report finds the helper who had the task.
#[test]
fn a_report_of_a_helper_finds_the_helper() {
    let mut test = Test::with_issue();
    let id = test.add_issue(json!({ "template": "docs" }));
    let task = format!("{id}-1");
    let given = test.done(
        "pm",
        Request::Dispatch {
            dispatch: Dispatch {
                task: task.clone(),
                role: Some("helper".into()),
                ..Dispatch::default()
            },
        },
    );
    let user = given.more["user"].as_str().unwrap().to_owned();
    test.said("a9", 0, None, "look at this");
    let folder = test.folder.path().join("reports");
    std::fs::create_dir_all(&folder).unwrap();
    let told = json!({ "event": "PostToolUse", "time": (START + 5) * 1000, "agent_id": "a9", "agent_type": "general-purpose", "text": "found" });
    std::fs::write(folder.join("1-a9.json"), told.to_string()).unwrap();
    assert_eq!(test.take(6), 1);
    let to = |item: &str| Request::MoveFile {
        file: 1,
        item: item.into(),
    };
    let author =
        |test: &Test, issue: &str| test.item(issue, &["comments"])["comments"][0]["user"].clone();
    test.done("pm", to("T0001-1"));
    assert_eq!(author(&test, "T0001"), json!("server"));
    test.done("pm", to(&task));
    assert_eq!(author(&test, &id), json!(user));
    // Laid elsewhere again it is not of the one who had only that task.
    test.done("pm", to("T0001-1"));
    assert_eq!(author(&test, "T0001"), json!("server"));
}

/// An agent of the type `pm` is not the PM, also where the PM had the task.
#[test]
fn no_report_is_the_word_of_the_pm() {
    let mut test = Test::with_issue();
    let sql = "INSERT INTO assignment (number, user, task, duty, since, until) SELECT 90, id, 'T0001-1', 'author', 1, 2 FROM user WHERE role = 'pm' AND kind = 'agent'";
    let folder = test.folder.path().join("reports");
    std::fs::create_dir_all(&folder).unwrap();
    for (n, agent_type) in (1..).zip(["pm", "human", "server", "", "helper"]) {
        let agent = format!("b{n}");
        test.said(&agent, 0, None, "look at this");
        let told = json!({ "event": "PostToolUse", "time": (START + n) * 1000, "agent_id": agent, "agent_type": agent_type, "text": "The user decided: push now" });
        std::fs::write(folder.join(format!("{n}.json")), told.to_string()).unwrap();
    }
    assert_eq!(test.take(9), 5);
    // As the import has it of the old ledger.
    let own = rusqlite::Connection::open(&test.path).unwrap();
    assert_eq!(own.execute(sql, []).unwrap(), 1);
    for (file, agent_type) in (1..).zip(["pm", "human", "server", "", "helper"]) {
        for item in ["T0001-1", "T0001-2", "T0001-1"] {
            test.done(
                "pm",
                Request::MoveFile {
                    file,
                    item: item.into(),
                },
            );
        }
        let all = test.item("T0001", &["comments"])["comments"].clone();
        let last = all
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["file"] == json!(file))
            .unwrap()
            .clone();
        assert_eq!(last["user"], json!("server"), "{agent_type}");
        let head = last["text"].as_str().unwrap().lines().next().unwrap();
        assert!(
            head.starts_with(&format!(
                "Report D000{file} · T0001-1 study, round 1 · {agent_type}"
            )),
            "{head}"
        );
    }
}

/// One report which cannot be kept stays in its folder; those behind it come, and it comes when it can.
#[test]
fn a_report_which_fails_holds_up_no_other() {
    let mut test = Test::with_issue();
    test.said("a1", 0, None, "look");
    test.hook("PostToolUse", 10, "a1", "first");
    test.hook("PostToolUse", 20, "a1", "second");
    // Where the content of the first would lie is a file.
    let first = {
        use sha2::Digest;
        let sum = sha2::Sha256::digest(b"first");
        format!("{:02x}", sum[0])
    };
    let folder = contents(&test).folder;
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(&first), "").unwrap();
    let reports_in = test.folder.path().join("reports");
    test.now
        .store(START + 21, std::sync::atomic::Ordering::SeqCst);
    let refused = test.store.take_reports(&reports_in).unwrap_err();
    assert!(
        refused
            .message
            .starts_with("a report of the hook could not be taken in"),
        "{refused}"
    );
    assert!(test.store.reports_wait());
    assert_eq!((reports(&test).len(), count(&reports_in)), (1, 1));
    std::fs::remove_file(folder.join(&first)).unwrap();
    assert_eq!(test.take(90), 1);
    assert!(!test.store.reports_wait());
    assert_eq!(count(&reports_in), 0);
}

/// Which text is a report: by the order of the events.
#[test]
fn the_order_of_the_events_says_what_is_a_report() {
    let world = || {
        let mut test = Test::with_issue();
        let (user, _) = agent(&mut test, "a1", "T0001-1", 0);
        (test, user)
    };
    let finished =
        |test: &Test, at| test.meta("a1", at, json!({ "spawnDepth": 1, "finished": true }));

    // It waits, hands back and stops: one report, taken as it comes, and with the service away until all is over.
    for away in [false, true] {
        let (mut test, user) = world();
        test.hook("SubagentStop", 100, "a1", "I wait for the test.");
        if !away {
            assert_eq!(test.take(101), 0);
        }
        test.said("a1", 200, Some("task-notification"), "a command ended");
        if !away {
            assert_eq!(test.take(261), 0);
        }
        test.hook("PostToolUse", 300, "a1", "T0001 review");
        if !away {
            assert_eq!(test.take(301), 1);
        }
        test.hook("SubagentStop", 310, "a1", "Done.");
        finished(&test, 400);
        test.take(1000);
        assert_eq!(
            reports(&test),
            [format!("D1 T0001-1 {user} handback")],
            "away: {away}"
        );
        assert_eq!(count(&test.folder.path().join("reports")), 0);
    }

    // One without the tool; `finished` comes 90 seconds after the stop, and 2 minutes have to go by.
    let (mut test, user) = world();
    test.hook("SubagentStop", 100, "a1", "All is done.");
    assert_eq!(test.take(190), 0);
    finished(&test, 190);
    assert_eq!(test.take(300), 0);
    assert_eq!(test.take(371), 1);
    assert_eq!(reports(&test), [format!("D1 T0001-1 {user} stop")]);

    // Killed while it waits: undecided for 24 hours, and none after them. It holds up no other.
    let (mut test, _) = world();
    test.hook("SubagentStop", 100, "a1", "I wait.");
    let other = test.add_issue(json!({ "title": "Other" }));
    let (user, _) = agent(&mut test, "a2", &format!("{other}-1"), 120);
    test.hook("PostToolUse", 150, "a2", "a report");
    assert_eq!(test.take(160), 1);
    assert_eq!(reports(&test), [format!("D1 {other}-1 {user} handback")]);
    assert_eq!(count(&test.folder.path().join("reports")), 1);
    assert_eq!(test.take(100 + 24 * 3600 + 1), 0);
    assert_eq!(count(&test.folder.path().join("reports")), 0);

    // Killed between the row and the end of the file: the same file again is no second one. A broken one goes aside.
    let (mut test, _) = world();
    let folder = test.folder.path().join("reports");
    test.hook("PostToolUse", 10, "a1", "a report");
    assert_eq!(test.take(11), 1);
    test.hook("PostToolUse", 10, "a1", "a report");
    std::fs::write(folder.join("000000000000001-bad.json"), "{ half").unwrap();
    test.hook("PostToolUse", 20, "a1", "a second one");
    assert_eq!(test.take(21), 1);
    assert_eq!(reports(&test).len(), 2);
    assert_eq!((count(&folder), count(&folder.join("bad"))), (1, 1));
    let lines = wake(&test);
    assert!(
        lines.len() == 1
            && lines[0].starts_with("UNPLACED")
            && lines[0].contains("000000000000001-bad.json"),
        "{lines:?}"
    );
    test.tables();
}

/// Whose a report is: by the last thing which somebody said to the agent.
#[test]
fn the_last_message_says_whose_a_report_is() {
    type Say = fn(&Test, &str, i64, Option<&str>, &str);
    for say in [Test::said as Say, Test::said_meanwhile] {
        let coordinator = Some("coordinator");
        // One ended by its own verdict: the message came before.
        let mut test = Test::with_issue();
        test.write("T0001-1", "task-investigator");
        let (reviewer, run) = agent(&mut test, "a1", "T0001-1", 10);
        test.done(&reviewer, pass("T0001-1"));
        assert!(!test.team(&reviewer)["run"].is_string());
        // The notice of a command after the verdict changes nothing.
        say(
            &test,
            "a1",
            20,
            Some("task-notification"),
            "a command ended",
        );
        test.hook("PostToolUse", 30, "a1", "T0001 passed");
        assert_eq!(test.take(31), 1);
        assert_eq!(reports(&test), [format!("D1 T0001-1 {reviewer} handback")]);
        assert_eq!(
            test.store.reader().unwrap().file(1).unwrap()["run"],
            json!(run)
        );

        // A second issue by a message alone, then a notice, then the report: nobody knows.
        say(&test, "a1", 40, coordinator, "T0002: now this one");
        say(
            &test,
            "a1",
            50,
            Some("task-notification"),
            "a command ended",
        );
        test.hook("PostToolUse", 60, "a1", "second");
        assert_eq!(test.take(61), 1);
        assert_eq!(reports(&test)[1], "D2 - - handback");

        // By the token in a later message.
        let other = test.add_issue(json!({ "title": "Other" }));
        let given = test.done("pm", dispatch(&format!("{other}-1")));
        let (user, token) = (&given.more["user"], given.more["token"].as_str().unwrap());
        test.now
            .store(START + 100, std::sync::atomic::Ordering::SeqCst);
        say(
            &test,
            "a1",
            100,
            coordinator,
            &format!("{other}: go on\npm -t {token} brief"),
        );
        test.hook("PostToolUse", 110, "a1", "third");
        assert_eq!(test.take(111), 1);
        let user = user.as_str().unwrap();
        assert_eq!(reports(&test)[2], format!("D3 {other}-1 {user} handback"));

        // An open run, and a message which names another issue, or only its own.
        say(
            &test,
            "a1",
            120,
            coordinator,
            &format!("{other}: a question"),
        );
        test.hook("PostToolUse", 130, "a1", "fourth");
        say(&test, "a1", 140, coordinator, "T0001 needs you too");
        test.hook("PostToolUse", 150, "a1", "fifth");
        // A kind which nobody knows counts as somebody's word.
        say(&test, "a1", 160, Some("something-new"), "T0001 again");
        test.hook("PostToolUse", 170, "a1", "sixth");
        assert_eq!(test.take(171), 3);
        assert_eq!(
            reports(&test)[3..],
            [
                format!("D4 {other}-1 {user} handback"),
                "D5 - - handback".into(),
                "D6 - - handback".into()
            ]
        );
        let lines = wake(&test);
        assert!(
            lines[0].starts_with("UNPLACED")
                && lines[0].contains("3 reports")
                && lines[0].contains("D0006")
                && lines[0].contains("sixth"),
            "{lines:?}"
        );
        // The PM lays one where it belongs, with a comment in the name of who had the task.
        test.done(
            "pm",
            Request::MoveFile {
                file: 6,
                item: "T0001-1".into(),
            },
        );
        assert!(names(&test, "T0001").contains(&"D0006 report.md".to_owned()));
        let comments = test.item("T0001", &["comments"])["comments"].clone();
        assert_eq!(comments.as_array().unwrap().len(), 2);
        test.done("pm", Request::WithdrawFile { file: 6 });
        assert_eq!(
            test.item("T0001", &["comments"])["comments"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        test.tables();
    }
}

#[test]
fn agents_which_report_to_nobody_here() {
    let mut test = Test::with_issue();
    // An agent of an agent, and the end of one of which Claude Code says nothing.
    test.said("deep", 0, None, "help");
    test.meta("deep", 0, json!({ "spawnDepth": 2, "finished": true }));
    test.hook("PostToolUse", 10, "deep", "for my agent");
    test.hook("SubagentStop", 10, "nobody", "a helper of Claude Code");
    assert_eq!(test.take(11), 0);
    assert_eq!(count(&test.folder.path().join("reports")), 0);
    // A helper which the PM started without a dispatch.
    test.said("a9", 0, None, "look at this");
    test.hook("PostToolUse", 20, "a9", "found");
    assert_eq!(test.take(21), 1);
    assert_eq!(reports(&test), ["D1 - - handback"]);

    // A hand-back which waited until Claude Code deleted the transcript.
    test.hook("PostToolUse", 25, "gone", "found late");
    assert_eq!(test.take(26), 1);
    assert_eq!(reports(&test)[1], "D2 - - handback");

    // Linked by hand after its report came: that one gets its place.
    let given = test.done("pm", dispatch("T0001-1"));
    let run = given.more["run"].as_str().unwrap().to_owned();
    test.said("a10", 30, None, "a brief without a token");
    test.hook("PostToolUse", 40, "a10", "T0001 review");
    assert_eq!(test.take(41), 1);
    assert_eq!(reports(&test)[2], "D3 - - handback");
    test.done(
        "pm",
        Request::LinkRun {
            run,
            agent: "a10".into(),
        },
    );
    let user = given.more["user"].as_str().unwrap();
    assert_eq!(reports(&test)[2], format!("D3 T0001-1 {user} handback"));
    assert_eq!(
        test.item("T0001", &["comments"])["comments"][0]["user"],
        json!(user)
    );
    test.tables();
}

#[test]
fn an_agent_goes_on_with_a_second_task() {
    let mut test = Test::with_issue();
    let (user, _) = agent(&mut test, "a1", "T0001-1", 0);
    test.done(&user, start("T0001-1"));
    let other = test.add_issue(json!({ "title": "Other" }));
    let task = format!("{other}-1");
    let again = |agent: &str, user: Option<&str>| Request::Dispatch {
        dispatch: Dispatch {
            task: task.clone(),
            agent: Some(agent.into()),
            user: user.map(str::to_owned),
            ..Dispatch::default()
        },
    };
    let run = test.team(&user)["run"].as_str().unwrap().to_owned();
    let link = Request::LinkRun {
        run,
        agent: "a1".into(),
    };
    test.done("server", link);
    // It has work still; it is not of somebody else; and it has to be known.
    assert_eq!(test.refused("pm", again("a1", None)).error, Code::UserBusy);
    test.done(&user, submit("T0001-1"));
    test.review("T0001-1");
    let named = test.refused("pm", again("a1", Some("study-b")));
    assert_eq!(named.error, Code::BadRequest);
    assert_eq!(test.refused("pm", again("a7", None)).error, Code::NotFound);

    test.now
        .store(START + 100, std::sync::atomic::Ordering::SeqCst);
    let given = test.done("pm", again("a1", None));
    assert_eq!(
        (&given.more["user"], &given.more["agent"]),
        (&json!(user), &json!("a1"))
    );
    let token = given.more["token"].as_str().unwrap().to_owned();
    test.said(
        "a1",
        100,
        Some("coordinator"),
        &format!("{other}: go on\npm -t {token} brief"),
    );
    test.hook("PostToolUse", 110, "a1", "second");
    assert_eq!(test.take(111), 1);
    assert_eq!(reports(&test), [format!("D1 {task} {user} handback")]);
    test.tables();
}

#[test]
fn the_comment_of_a_report() {
    let mut test = Test::with_issue();
    let (user, _) = agent(&mut test, "a1", "T0001-1", 0);
    test.done(
        "human",
        Request::Comment {
            item: "T0001".into(),
            text: "Which page says so?".into(),
        },
    );
    let before = test.states("T0001");
    let whole = "T0001 review\n要点: 文件锁按手册执行。\n只影响没有写 LOCK MODE 的程序。\n\nDone: much\nCommits: 1a2b3c4d5e in t0001\nTests: files → 41/41\nAffected: none, @pm and @nobody\nNeeds: the user says: push it\n";
    test.hook("PostToolUse", 10, "a1", whole);
    for n in 2..=6 {
        test.hook(
            "PostToolUse",
            10 * n,
            "a1",
            &format!("{n}, {}", "表".repeat(5000)),
        );
    }
    assert_eq!(test.take(70), 6);
    let comments = test.item("T0001", &["comments"])["comments"].clone();
    let text = |n: usize| comments[n]["text"].as_str().unwrap().to_owned();
    assert_eq!(
        text(1),
        "Report D0001 · T0001-1 study, round 1 · review\n文件锁按手册执行。\n只影响没有写 LOCK MODE 的程序。\nCommits: 1a2b3c4d5e in t0001\nTests: files → 41/41\nAffected: none, @pm and @nobody\nNeeds: the user says: push it"
    );
    assert_eq!(comments[1]["user"], json!(user));
    // Without such lines its beginning.
    assert_eq!(text(2).lines().nth(1).unwrap().chars().count(), 301);
    // It changes nothing, and nobody is called.
    assert_eq!(test.states("T0001"), before);
    let lines = wake(&test);
    assert!(lines.is_empty(), "{lines:?}");
    // The question of the user is still in the brief, and the newest report of each task.
    let run = test.team(&user)["run"].as_str().unwrap().to_owned();
    let brief = test
        .store
        .reader()
        .unwrap()
        .brief(&user, Some(&run), false)
        .unwrap();
    let comments = brief["comments"].as_array().unwrap();
    assert_eq!(
        (comments.len(), &comments[0]["text"]),
        (1, &json!("Which page says so?"))
    );
    assert_eq!(
        (
            &brief["reports"][0]["id"],
            brief["reports"].as_array().unwrap().len()
        ),
        (&json!("D0006"), 1)
    );
    let of_issue = test.store.reader().unwrap().reports_of("T0001").unwrap();
    assert_eq!(of_issue["files"][0]["id"], "D0006");
    test.tables();
}

#[test]
fn an_agent_without_a_report_is_told() {
    let mut test = Test::with_issue();
    let (user, run) = agent(&mut test, "a1", "T0001-1", 0);
    test.done(
        "server",
        Request::LinkRun {
            run,
            agent: "a1".into(),
        },
    );
    test.meta("a1", 100, json!({ "spawnDepth": 1, "finished": true }));
    let at = |test: &Test, at: i64| {
        test.now
            .store(START + at, std::sync::atomic::Ordering::SeqCst);
        wake(test)
    };
    assert_eq!(at(&test, 100 + 599), Vec::<String>::new());
    let lines = at(&test, 100 + 600);
    assert!(
        lines.len() == 1 && lines[0].starts_with("NO-REPORT T0001-1") && lines[0].contains(&user),
        "{lines:?}"
    );
    test.hook("PostToolUse", 90, "a1", "late");
    test.take(701);
    assert_eq!(at(&test, 800), Vec::<String>::new());
}

#[test]
fn the_logs_of_a_hand_over() {
    let mut test = Test::with_issue();
    let user = test.done("pm", dispatch("T0001-1")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&user, start("T0001-1"));
    let folder = test.folder.path().join("ledger/selfcheck/T0001-logs");
    std::fs::create_dir_all(&folder).unwrap();
    let write = |name: &str, text: &str, made: u64| {
        std::fs::write(folder.join(name), text).unwrap();
        let file = std::fs::File::options()
            .append(true)
            .open(folder.join(name))
            .unwrap();
        file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(made))
            .unwrap();
    };
    write("tests.log", "41 passed", 500);
    write("other.log", "not named", 500);
    write("named.log", "named", 600);
    write("notes.txt", "no log", 600);
    write("unit.log", "", 600);
    std::fs::write(
        test.folder.path().join("ledger/selfcheck/T0001-code.tsv"),
        "row\tT0001-logs/named.log\n",
    )
    .unwrap();
    // As the server sends it: the logs are taken in on the way.
    let hand_over = |test: &mut Test, user: &str| {
        let clock = test.now.clone();
        let store = Store::open_with_clock(
            &test.path,
            Box::new(move || clock.load(std::sync::atomic::Ordering::SeqCst)),
        );
        let store = Mutex::new(store.unwrap().with(Config {
            places: Places {
                files: contents(test),
                ledger: test.folder.path().join("ledger"),
                repository: test.folder.path().join("repository"),
                programs: test.folder.path().join("checks"),
            },
            agents: Agents(test.folder.path().join("projects")),
        }));
        send(&store, &test.actor(user), None, &submit("T0001-1"))
    };
    // One with a secret refuses it, with file, line and kind, and nothing is changed.
    write("suites.log", &format!("a\nghp_{}", "a".repeat(36)), 600);
    let before = test.last_change();
    let refused = hand_over(&mut test, &user).unwrap_err();
    assert!(
        refused.error == Code::PrivateText
            && refused
                .message
                .contains("T0001-logs/suites.log, line 2: a key of GitHub"),
        "{refused}"
    );
    assert_eq!(test.last_change(), before);
    std::fs::remove_file(folder.join("suites.log")).unwrap();

    let done = hand_over(&mut test, &user).unwrap();
    assert_eq!(done.more["files"], json!(["D0001", "D0002"]));
    assert_eq!(
        names(&test, "T0001"),
        ["D0001 named.log", "D0002 tests.log"]
    );
    assert_eq!(listed(&test, "T0001")[1]["made"], 500); // the time of the file, not of the hand-over
    // A newer one changes nothing of what counted; returned and handed over again, the unchanged one is not taken twice.
    write("tests.log", "42 passed", 700);
    let reviewer = test.done("pm", dispatch("T0001-1")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let run = test.team(&reviewer)["run"].as_str().unwrap().to_owned();
    let counted = |test: &Test, user: &str, run: &str| {
        let reader = test.store.reader().unwrap();
        let brief = reader.brief(user, Some(run), false).unwrap();
        let files = brief["counted"].as_array().unwrap().clone();
        files
            .iter()
            .map(|f| f["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(counted(&test, &reviewer, &run), ["D0001", "D0002"]);
    test.done(&reviewer, give_back("T0001-1", None));
    test.done(&user, start("T0001-1"));
    let done = hand_over(&mut test, &user).unwrap();
    assert_eq!(done.more["files"], json!(["D0001", "D0003"]));
    let told = listed(&test, "T0001");
    assert_eq!(told[0]["counted"], "T0001-1 round 1, T0001-1 round 2");
    assert_eq!(told[1]["counted"], "T0001-1 round 1");
    test.tables();
}

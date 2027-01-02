//! The search and the names (DESIGN.md, 15.4 to 15.6 and the rows of 15.9 for slice 7a).

mod support;

use pm_api::{Code, Request};
use pm_core::Places;
use pm_core::search::{Question, Renewed, Search, Wanted};
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;
use support::*;

/// A store, a repository with docs on `main`, and the files of the ledger which are not committed.
struct World {
    test: Test,
    search: Search,
}

fn git(at: &Path, words: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(words)
        .output()
        .unwrap();
    assert!(done.status.success(), "{words:?}: {done:?}");
}

fn write(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn open(test: &Test) -> Search {
    let places = Places {
        files: pm_core::files::Contents {
            folder: test.folder.path().join("files"),
            most: None,
        },
        ledger: test.folder.path().join("repository/.claude/ledger"),
        repository: test.folder.path().join("repository"),
        programs: test.folder.path().join("checks"),
    };
    Search::open(
        &test.folder.path().join("search.db"),
        &test.path,
        places,
        "main",
    )
    .unwrap()
}

impl World {
    /// With T0001.
    fn new(files: &[(&str, &str)]) -> World {
        let test = Test::with_issue();
        let repository = test.folder.path().join("repository");
        std::fs::create_dir_all(&repository).unwrap();
        git(&repository, &["init", "-q", "-b", "main"]);
        write(&repository.join("docs/README.md"), "# Contents\n");
        for (path, text) in files {
            write(&repository.join(path), text);
        }
        git(&repository, &["add", "."]);
        git(&repository, &["commit", "-qm", "a"]);
        let search = open(&test);
        let world = World { test, search };
        world.renew();
        world
    }

    fn renew(&self) -> Renewed {
        self.search.renew(true).unwrap()
    }

    fn file(&self, path: &str, text: &str) {
        write(&self.test.folder.path().join("repository").join(path), text);
    }

    fn commit(&self) {
        let repository = self.test.folder.path().join("repository");
        git(&repository, &["add", "-A", "docs", "design"]);
        git(&repository, &["commit", "-qm", "b"]);
    }

    fn remove(&self, path: &str) {
        std::fs::remove_file(self.test.folder.path().join("repository").join(path)).unwrap();
    }

    /// `hits`: those of all groups in the order of the command line.
    fn ask(&self, question: Question) -> Value {
        let mut found = self
            .search
            .find(&Question {
                most: 200,
                ..question
            })
            .unwrap();
        let groups = found["groups"].as_array().unwrap();
        let mut hits: Vec<_> = groups
            .iter()
            .flat_map(|g| g["hits"].as_array().unwrap().clone())
            .collect();
        hits.sort_by_key(|h| h["order"].as_i64());
        assert!(
            groups
                .iter()
                .all(|g| g["count"] == g["hits"].as_array().unwrap().len())
        );
        found["hits"] = json!(hits);
        found
    }

    /// Path and line of each hit, in their order.
    fn find(&self, q: &str) -> Vec<String> {
        self.places(Question {
            q: q.into(),
            ..Question::default()
        })
    }

    fn places(&self, question: Question) -> Vec<String> {
        let found = self.ask(question);
        let hits = found["hits"].as_array().unwrap();
        hits.iter()
            .map(|h| format!("{}:{}", h["id"].as_str().unwrap(), h["line"]))
            .collect()
    }

    fn sorted(&self, q: &str) -> Vec<String> {
        let mut found = self.find(q);
        found.sort();
        found
    }

    fn named(&self, of: &str) -> Vec<String> {
        let found = self.search.named(of, 200).unwrap();
        let named = found["named"].as_array().unwrap().iter();
        let mut named: Vec<_> = named
            .map(|n| format!("{}:{}", n["id"].as_str().unwrap(), n["line"]))
            .collect();
        named.sort();
        named
    }
}

#[test]
fn the_table_of_the_design() {
    let world = World::new(&[
        (
            "docs/a.md",
            "# One\n增量编译的缓存\n## Two\nLOCK MODE IS MANUAL\n",
        ),
        (
            "docs/b.md",
            "# Files\nファイルの画面を嵌入\nSELECT f ASSIGN\n",
        ),
        (
            "docs/c.md",
            "# Words\nIT WAS SELECTED\nlock of a mode\nFORMAT RM\n",
        ),
        ("docs/d.md", "# Width\nＬＯＣＫ　ＭＯＤＥ ﾌｧｲﾙ\nCOBOL程序\n"),
        ("docs/e.md", "# None\n编 and 译, confirm, フアイル\n"),
    ]);
    for (question, found) in [
        ("编译", vec!["docs/a.md:2"]),
        ("嵌入", vec!["docs/b.md:2"]),
        ("画面", vec!["docs/b.md:2"]),
        ("译", vec!["docs/a.md:2", "docs/e.md:2"]),
        ("ファイル", vec!["docs/b.md:2", "docs/d.md:2"]),
        ("ﾌｧｲﾙ", vec!["docs/b.md:2", "docs/d.md:2"]),
        (
            "LOCK MODE",
            vec!["docs/a.md:4", "docs/c.md:3", "docs/d.md:2"],
        ),
        ("lock-mode", vec!["docs/a.md:4", "docs/d.md:2"]),
        // Also at the beginning of a longer word, and not inside of one.
        ("SELECT", vec!["docs/b.md:3", "docs/c.md:2"]),
        ("ELECT", vec![]),
        ("SELEC*", vec!["docs/b.md:3", "docs/c.md:2"]),
        ("RM", vec!["docs/c.md:4"]),
        ("cobol 程序", vec!["docs/d.md:3"]),
        ("缓存 nowhere", vec![]),
    ] {
        assert_eq!(world.sorted(question), found, "{question}");
    }
    // Under two headings of one text: either of them is shown.
    let found = world.find("缓存 manual");
    assert!(
        found.len() == 1 && found[0].starts_with("docs/a.md:"),
        "{found:?}"
    );
    // Those which stand together come first.
    assert_eq!(world.find("mode lock").len(), 3);
    assert_eq!(world.find("LOCK MODE").last().unwrap(), "docs/c.md:3");
    // The word itself before a longer one.
    assert_eq!(world.find("SELECT")[0], "docs/b.md:3");
}

#[test]
fn a_question_is_never_an_order() {
    let world = World::new(&[("docs/a.md", "# A\nnear title OR b \"quoted\" x\n")]);
    for (question, hits) in [
        ("\"quoted", 1),
        ("NEAR(b x)", 0),
        ("near*", 1),
        ("ear", 0),
        ("OR", 1),
        ("title:A", 0),
        ("-b", 1),
        ("^b", 1),
        ("b AND x", 0),
        ("x + b", 1),
        ("'x'", 1),
        ("quoted\" OR \"nothing", 0),
    ] {
        assert_eq!(world.find(question).len(), hits, "{question}");
    }
    for question in ["", "\"", "* - ( )", "。"] {
        assert_eq!(world.find(question), Vec::<String>::new(), "{question}");
    }
    // When nothing has all words, it is told which have none.
    let found = world.ask(Question {
        q: "quoted nowhere".into(),
        ..Question::default()
    });
    assert_eq!(
        found["alone"],
        json!([{ "word": "quoted", "texts": 1 }, { "word": "nowhere", "texts": 0 }])
    );
}

#[test]
fn three_languages_are_one_hit() {
    let world = World::new(&[
        ("docs/a.md", "# Screens\nscreen 画面 LOCK\n"),
        ("docs/zh/a.md", "# 屏幕\n画面 LOCK 编译\n"),
        ("docs/ja/a.md", "# 画面の章\n画面とファイル LOCK\n"),
        ("docs/ja/b.md", "# x\n画面\n"),
    ]);
    assert_eq!(world.find("LOCK"), ["docs/a.md:2"]);
    assert_eq!(
        world.places(Question {
            q: "LOCK".into(),
            first: Some("zh".into()),
            ..Question::default()
        }),
        ["docs/zh/a.md:2"]
    );
    assert_eq!(world.find("LOCK 编译"), ["docs/zh/a.md:2"]);
    // Its title has the word only in Japanese.
    assert_eq!(world.sorted("画面"), ["docs/ja/a.md:2", "docs/ja/b.md:2"]);
    assert_eq!(world.find("ファイル"), ["docs/ja/a.md:2"]);
    let of = |lang: &str| {
        world.places(Question {
            q: "LOCK".into(),
            lang: Some(lang.into()),
            ..Question::default()
        })
    };
    assert_eq!(
        (of("ja"), of("en")),
        (vec!["docs/ja/a.md:2".into()], vec!["docs/a.md:2".into()])
    );
}

#[test]
fn docs_follow_main() {
    let world = World::new(&[
        ("docs/a.md", "# A\nalpha\n"),
        ("docs/b.md", "# B\nbeta\n"),
        ("docs/c.md", "# C\ngamma\n"),
        ("docs/run.log", "alpha\n"),
        ("docs/x.patch", "alpha\n"),
        ("crates/a.md", "alpha\n"),
        ("reference/a.md", "alpha\n"),
        (
            "design/cases/files.tsv",
            "id\tsituation\nFILES-001\talpha\n",
        ),
    ]);
    assert_eq!(
        world.sorted("alpha"),
        ["design/cases/files.tsv:2", "docs/a.md:2"]
    );
    assert_eq!(world.renew(), Renewed::default());

    // What is not committed is not there.
    world.file("docs/a.md", "# A\n\nalpha delta\n");
    world.remove("docs/b.md");
    world.file("docs/b2.md", "# B\nbeta\n");
    world.remove("docs/c.md");
    assert_eq!(world.renew(), Renewed::default());
    assert_eq!(world.find("delta"), Vec::<String>::new());
    world.commit();
    assert_eq!(world.renew(), Renewed { taken: 2, gone: 2 });
    let ask = |w: &World| ["alpha", "beta", "gamma", "delta"].map(|q| w.sorted(q));
    let found = ask(&world);
    assert_eq!(
        found,
        [
            vec!["design/cases/files.tsv:2", "docs/a.md:3"],
            vec!["docs/b2.md:2"],
            vec![],
            vec!["docs/a.md:3"]
        ]
    );

    // Built anew it gives the same, forgotten or deleted, and a broken one is made anew.
    world.search.forget().unwrap();
    assert_eq!(world.find("alpha"), Vec::<String>::new());
    assert_eq!(
        world.ask(Question {
            q: "alpha".into(),
            ..Question::default()
        })["whole"],
        false
    );
    world.renew();
    assert_eq!(ask(&world), found);
    let World { test, search } = world;
    drop(search);
    let file = test.folder.path().join("search.db");
    std::fs::write(&file, vec![7; 10_000]).unwrap();
    let search = open(&test);
    let world = World { test, search };
    world.renew();
    assert_eq!(ask(&world), found);
}

#[test]
fn each_text_has_one_source() {
    let cases = ".claude/skills/task-work/cases.md";
    let study = ".claude/ledger/studies/T0001.md";
    let mut world = World::new(&[
        (cases, "# Cases\n## Common\n- old\n"),
        (study, "# T0001 study\nolder threads\n"),
        (".claude/skills/ec2/SKILL.md", "# Skill\nmachines\n"),
        (".claude/ledger/README.md", "# Ledger\nmachines\n"),
        (".claude/ledger/board.md", "# Board\nmachines\n"),
        (".claude/ledger/it/B001.md", "# B001\nmeeting\n"),
    ]);
    assert_eq!(
        world.sorted("machines"),
        [
            ".claude/ledger/README.md:2",
            ".claude/skills/ec2/SKILL.md:2"
        ]
    );
    // The disk is ahead of `main`: changed, new, and taken away.
    world.file(
        cases,
        "# Cases\n## Common\n- old\n- a receiver without a row\n- another\n",
    );
    world.file(study, "# T0001 study\n\nnewer threads\n");
    world.file(
        ".claude/ledger/studies/T0002.md",
        "# T0002\nnot committed\n",
    );
    world.file(
        ".claude/ledger/found.md",
        "# Findings\n\n| later | a lock |\n| next | a row |\n",
    );
    world.file(".claude/ledger/studies/logs/x.md", "not committed\n");
    world.remove(".claude/ledger/it/B001.md");
    assert_eq!(world.renew(), Renewed { taken: 4, gone: 1 });
    assert_eq!(world.find("receiver"), [format!("{cases}:4")]);
    assert_eq!(world.find("newer"), [format!("{study}:3")]);
    assert_eq!(world.find("older"), Vec::<String>::new());
    assert_eq!(
        world.find("not committed"),
        [".claude/ledger/studies/T0002.md:2"]
    );
    assert_eq!(world.find("a lock"), [".claude/ledger/found.md:3"]);
    assert_eq!(world.find("meeting"), Vec::<String>::new());
    // `cases.md` is one hit; asked for alone, each of its places is one.
    let within = |q: &str| {
        world.places(Question {
            q: q.into(),
            within: Some(cases.into()),
            ..Question::default()
        })
    };
    assert_eq!(within("common").len(), 4);
    assert_eq!(world.find("common").len(), 1);

    // The point of a return, in what the task has.
    world.test.write("T0001-1", "task-investigator");
    let reviewer = world.test.done("pm", dispatch("T0001-1")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let points = Request::Return {
        task: "T0001-1".into(),
        points: "the sharing of unlocked files has no row".into(),
        fault: None,
    };
    world.test.done(&reviewer, points);
    world.search.renew(false).unwrap();
    let found = world.ask(Question {
        q: "sharing unlocked".into(),
        what: Some("review".into()),
        ..Question::default()
    });
    assert_eq!(
        (
            &found["groups"][1]["count"],
            &found["hits"][0]["id"],
            &found["hits"][0]["what"]
        ),
        (&json!(1), &json!("T0001-1"), &json!("review"))
    );
    assert_eq!(found["hits"][0]["heading"], "Review, round 1: return");
}

#[test]
fn the_database_is_followed() {
    let mut world = World::new(&[]);
    let task = world.test.add_issue(json!({ "title": "Locks of files" }));
    world.test.done("pm", log(&task, "tried the retry"));
    world.test.done(
        "pm",
        Request::Comment {
            item: "T0001".into(),
            text: "看看编译缓存".into(),
        },
    );
    assert_eq!(
        world.search.renew(false).unwrap(),
        Renewed { taken: 10, gone: 0 }
    ); // each with its four tasks
    assert_eq!(world.search.renew(false).unwrap(), Renewed::default());
    assert_eq!(
        world.ask(Question {
            q: "缓存".into(),
            ..Question::default()
        })["hits"][0]["what"],
        "comment"
    );
    // By the title, by the id, by the log.
    for question in ["locks", &task, "retry"] {
        assert_eq!(
            world.ask(Question {
                q: question.into(),
                ..Question::default()
            })["hits"][0]["id"],
            json!(task),
            "{question}"
        );
    }
    // The open one before the closed one, which fits alike.
    let other = world.test.add_issue(json!({ "title": "Locks of files" }));
    let first = |w: &World| {
        w.ask(Question {
            q: "locks".into(),
            ..Question::default()
        })["hits"][0]["id"]
            .clone()
    };
    world.test.done(
        "pm",
        state(&task, pm_api::IssueState::Dropped, Some("double")),
    );
    world.search.renew(false).unwrap();
    assert_eq!(first(&world), json!(other));

    // Another database in the same place, as after a restore: everything is read again.
    let mut new = Test::with_issue();
    new.done("pm", log("T0001", "restored"));
    let World { test, search } = world;
    drop(search);
    for end in ["-wal", "-shm"] {
        let mut name = test.path.clone().into_os_string();
        name.push(end);
        let _ = std::fs::remove_file(name);
    }
    std::fs::remove_file(&test.path).unwrap();
    new.store
        .reader()
        .unwrap()
        .connection()
        .execute("VACUUM INTO ?1", [test.path.to_str().unwrap()])
        .unwrap();
    let search = open(&test);
    let world = World { test, search };
    world.search.renew(false).unwrap();
    assert_eq!(world.find("locks"), Vec::<String>::new());
    assert_eq!(world.find("restored").len(), 1);
}

#[test]
fn what_is_named_where() {
    let mut world = World::new(&[
        (
            "docs/a.md",
            "# A\nsee T0001的设计, FILES-001\n```\nT0001\n```\n[b](using/b.md)\n",
        ),
        ("docs/zh/a.md", "# A\nT0001\n"),
        ("docs/using/b.md", "# B\nT0001.2 and T0001\nB001\n"),
        (
            "design/cases/files.tsv",
            "id\tsituation\nFILES-001\tx\nFILES-002\tas FILES-001\n",
        ),
    ]);
    world.file(".claude/ledger/studies/T0001.md", "# T0001\ndocs/a.md\n");
    let other = world
        .test
        .add_issue(json!({ "title": "After T0001", "brief": "As in docs/a.md and T9999." }));
    world.renew();
    assert_eq!(
        world.named("T0001"),
        [
            ".claude/ledger/studies/T0001.md:1",
            &format!("{other}:1"),
            "docs/a.md:2",
            "docs/using/b.md:2"
        ]
    );
    assert_eq!(world.named("T0001.2"), ["docs/using/b.md:2"]);
    assert_eq!(
        world.named("FILES-001"),
        ["design/cases/files.tsv:2", "docs/a.md:2"]
    );
    assert_eq!(world.named("docs/a.md").len(), 2);
    assert_eq!(world.named("docs/using/b.md"), ["docs/a.md:6"]);
    assert_eq!(world.named("studies/T0001.md"), Vec::<String>::new());
    for unknown in ["T9999", "FILES-009", "docs/none.md", "B001", ""] {
        assert_eq!(
            world.search.named(unknown, 9).unwrap_err().error,
            Code::NotFound,
            "{unknown}"
        );
    }
    let texts = ["T0001 and T9999.", "B001, FILES-009, T0001.1, T0001.99"];
    assert_eq!(
        world.search.unknown(texts.into_iter()).unwrap(),
        ["B001", "T0001-99", "T9999"]
    );

    // After a change of the text, and when the row goes away.
    world.file("docs/a.md", "# A\nnothing\n");
    world.file("docs/zh/a.md", "# A\n");
    world.file(
        "design/cases/files.tsv",
        "id\tsituation\nFILES-002\tas FILES-001\n",
    );
    world.commit();
    world.renew();
    assert_eq!(
        world.named("T0001"),
        [
            ".claude/ledger/studies/T0001.md:1",
            &format!("{other}:1"),
            "docs/using/b.md:2"
        ]
    );
    assert_eq!(
        world.search.named("FILES-001", 9).unwrap_err().error,
        Code::NotFound
    );
}

#[test]
fn a_page_gives_what_is_asked_for() {
    let world = World::new(&[
        (
            "docs/a.md",
            "# A\nintro\n## Result\nfirst\n### Deeper\nbelow\n## Result\nsecond\n## `run` and more\nend\n",
        ),
        (
            "design/cases/files.tsv",
            "id\tsituation\nFILES-001\tx\nFILES-002\ty\n",
        ),
        ("docs/.env", "SECRET=1\n"),
        ("crates/a.md", "# no\n"),
        ("secret.md", "# no\n"),
    ]);
    let repository = world.test.folder.path().join("repository");
    std::os::unix::fs::symlink("../secret.md", repository.join("docs/link.md")).unwrap();
    std::fs::create_dir_all(repository.join(".claude/ledger/studies")).unwrap();
    std::os::unix::fs::symlink(
        "../../../secret.md",
        repository.join(".claude/ledger/studies/T0009.md"),
    )
    .unwrap();
    world.file(".claude/ledger/studies/T0001.md", "# T0001\nthe study\n");
    world.commit();
    world.renew();
    let page = |of: &str, wanted: Wanted| world.search.page(of, &wanted);
    let part = |of: &str, heading: &str| page(of, Wanted::Part(heading.into()));

    let head = page("docs/a.md", Wanted::Headings).unwrap();
    assert!(head.get("text").is_none());
    let names: Vec<_> = head["headings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["A", "Result (1)", "Deeper", "Result (2)", "`run` and more"]
    );
    assert!(head["source"].as_str().unwrap().starts_with("main "));

    assert_eq!(part("docs/a.md", "A").unwrap()["text"], "# A\nintro");
    assert_eq!(
        part("docs/a.md", "Result (1)").unwrap()["text"],
        "## Result\nfirst\n### Deeper\nbelow"
    );
    assert_eq!(
        part("docs/a.md", "Result (2)").unwrap()["text"],
        "## Result\nsecond"
    );
    assert_eq!(part("docs/a.md", "run and").unwrap()["from"], 9);
    let both = part("docs/a.md", "result").unwrap_err();
    assert_eq!(both.details, ["line 3: Result (1)", "line 7: Result (2)"]);
    assert_eq!(part("docs/a.md", "none").unwrap_err().error, Code::NotFound);
    assert_eq!(
        page("docs/a.md", Wanted::Lines(2, 3)).unwrap()["text"],
        "intro\n## Result"
    );
    assert_eq!(page("docs/a.md", Wanted::Lines(9, 99)).unwrap()["to"], 10);
    for (from, to) in [(0, 3), (5, 3), (50, 60)] {
        assert_eq!(
            page("docs/a.md", Wanted::Lines(from, to))
                .unwrap_err()
                .error,
            Code::BadRequest
        );
    }
    assert_eq!(page("docs/a.md", Wanted::All).unwrap()["to"], 10);

    assert_eq!(
        part("design/cases/files.tsv", "FILES-002").unwrap()["text"],
        "id\tsituation\nFILES-002\ty"
    );
    assert_eq!(
        page("design/cases/files.tsv", Wanted::Headings).unwrap()["rows"],
        json!({ "count": 2, "first": "FILES-001", "last": "FILES-002" })
    );
    // A study by its short path, a task by its id.
    assert_eq!(
        page("studies/T0001.md", Wanted::All).unwrap()["source"],
        "disk"
    );
    let task = page("T0001", Wanted::Headings).unwrap();
    assert_eq!(
        (&task["title"], &task["kind"]),
        (&json!("Threads"), &json!("issue"))
    );

    for path in [
        "crates/a.md",
        "secret.md",
        "docs/../secret.md",
        "../repository/docs/a.md",
        "/etc/passwd",
        "docs/link.md",
        "studies/T0009.md",
        "studies/../../../secret.md",
        "docs",
        "docs/",
        "docs/*.md",
        "reference/a.md",
        ".env",
        "T0777",
        "",
    ] {
        assert_eq!(
            page(path, Wanted::All).unwrap_err().error,
            Code::NotFound,
            "{path}"
        );
    }
}

#[test]
fn it_is_asked_within_a_place() {
    let mut world = World::new(&[
        ("docs/a.md", "# A\nlock\n"),
        ("docs/using/b.md", "# B\nlock\n"),
        ("docs/evidence/c.md", "# C\nlock\n"),
        ("design/files.md", "# Files\nlock\n"),
    ]);
    world.file(".claude/ledger/studies/T0001.md", "# T0001\nlock\n");
    world.test.done("pm", log("T0001", "a lock"));
    world.renew();
    let ask = |what: Option<&str>, within: Option<&str>, since: Option<&str>| {
        let words = |w: Option<&str>| w.map(str::to_owned);
        let mut found = world.places(Question {
            q: "lock".into(),
            what: words(what),
            within: words(within),
            since: words(since),
            ..Question::default()
        });
        found
            .iter_mut()
            .for_each(|f| f.truncate(f.rfind(':').unwrap()));
        found.sort();
        found
    };
    let study = ".claude/ledger/studies/T0001.md";
    assert_eq!(ask(None, None, None).len(), 6);
    assert_eq!(
        ask(Some("doc"), None, None),
        ["docs/a.md", "docs/using/b.md"]
    );
    assert_eq!(ask(Some("log"), None, None), ["T0001"]);
    assert_eq!(
        ask(None, Some("research"), None),
        [study, "docs/evidence/c.md"]
    );
    assert_eq!(ask(None, Some("设计"), None), ["design/files.md"]);
    assert_eq!(ask(None, Some("docs/using/"), None), ["docs/using/b.md"]);
    assert_eq!(ask(None, Some("T0001"), None), [study, "T0001"]);
    assert_eq!(ask(None, None, Some("2999-01-01")), Vec::<String>::new());
    for (kind, within, lang, since) in [
        (Some("nothing"), None, None, None),
        (None, Some("nowhere"), None, None),
        (None, None, Some("fr"), None),
        (None, None, None, Some("yesterday")),
    ] {
        let words = |w: Option<&str>| w.map(str::to_owned);
        let question = Question {
            q: "lock".into(),
            kind: words(kind),
            within: words(within),
            lang: words(lang),
            since: words(since),
            most: 1,
            ..Question::default()
        };
        assert_eq!(
            world.search.find(&question).unwrap_err().error,
            Code::BadRequest
        );
    }
}

#[test]
fn the_page_and_the_tree_of_the_screens() {
    let mut world = World::new(&[
        ("README.md", "# Cobaltite\n"),
        ("docs/a.md", "# A\nsee design/cases/f.tsv\n"),
        (
            "docs/zh/a.md",
            "# Pro\\*甲\n[乙](using/b.md) FILES-001 T0001-2 T9999\n",
        ),
        ("docs/using/b.md", "# B\n"),
        ("docs/using/input/c.md", "# C\n"),
        (
            "design/x.md",
            "# X\n[a](../docs/a.md)\n\n[a](../docs/a.md)\n",
        ),
        ("design/cases/f.tsv", "id\tsituation\nFILES-001\tx\n"),
        (
            ".claude/skills/ec2/SKILL.md",
            "---\nname: ec2\ndescription: How to build\n---\n# Pool\ntext\n",
        ),
        (".claude/ledger/studies/T0001.md", "# Study\nold\n"),
        (".claude/ledger/pool-1.md", "# Pool of a day\nmachines\n"),
        (
            "tools/pm/epics.toml",
            "[[epic]]\nid = \"java\"\nlabel = \"Java\"\n[issues]\nT0001 = \"java\"\n",
        ),
    ]);
    let page = |w: &World, of: &str| w.search.whole_page(of).unwrap();
    let zh = page(&world, "docs/zh/a.md");
    assert_eq!(
        (&zh["title"], &zh["lang"], &zh["source"], &zh["dirty"]),
        (&json!("Pro*甲"), &json!("zh"), &json!("git"), &json!(false))
    );
    assert_eq!(
        zh["languages"],
        json!([{ "lang": "en", "path": "docs/a.md" }])
    );
    assert_eq!(
        (&zh["issues"], &zh["pages"]),
        (
            &json!([{ "id": "T0001", "title": "Threads", "state": "todo", "category": "todo" }]),
            &json!([])
        )
    ); // docs/zh/using/b.md is not there
    assert_eq!(
        (&zh["rows"], &zh["place"]),
        (
            &json!({ "FILES-001": "design/cases/f.tsv" }),
            &json!(["手册"])
        )
    );
    assert_eq!(
        (&zh["change"]["subject"], &zh["named_count"]),
        (&json!("a"), &json!(1))
    );
    assert_eq!(
        (&zh["named"][0]["path"], &zh["named"][0]["line"]),
        (&json!("design/x.md"), &json!(2))
    ); // by the English path
    assert_eq!(page(&world, "docs/a.md")["place"], json!(["手册"]));
    let skill = page(&world, ".claude/skills/ec2/SKILL.md");
    assert_eq!(
        (&skill["about"], &skill["text"]),
        (&json!("How to build"), &json!("# Pool\ntext\n"))
    );
    for path in [
        "T0001",
        "docs/none.md",
        "tools/pm/epics.toml",
        "docs/../README.md",
    ] {
        assert_eq!(
            world.search.whole_page(path).unwrap_err().error,
            Code::NotFound,
            "{path}"
        );
    }

    // A study: called as its issue, also after that got another title; ahead of `main`.
    let study = |w: &World| page(w, "studies/T0001.md");
    assert_eq!(
        (&study(&world)["title"], &study(&world)["dirty"]),
        (&json!("T0001 Threads"), &json!(false))
    );
    world.file(".claude/ledger/studies/T0001.md", "# Study\nnewer\n");
    world.test.done(
        "pm",
        set("T0001", json!({ "version": 2, "title": "Locks" })),
    );
    world.renew();
    assert_eq!(
        (
            &study(&world)["title"],
            &study(&world)["dirty"],
            &study(&world)["place"]
        ),
        (
            &json!("T0001 Locks"),
            &json!(true),
            &json!(["研究", "调查", "Java"])
        )
    );
    assert!(
        world
            .find("locks")
            .iter()
            .any(|h| h.contains("studies/T0001.md"))
    );

    let tree = world.search.spaces().unwrap();
    let manual = tree["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "manual")
        .unwrap();
    assert_eq!(
        manual["children"],
        json!([
            { "label": "README", "path": "README.md" },
            { "label": "Contents", "path": "docs/README.md" },
            { "label": "Pro*甲", "path": "docs/zh/a.md" },
            { "label": "使用", "children": [{ "label": "B", "path": "docs/using/b.md" }, { "label": "输入和 SQL", "children": [{ "label": "C", "path": "docs/using/input/c.md" }] }] },
        ])
    );
    let recent = tree["recent"].as_array().unwrap();
    assert!(
        recent.iter().any(|r| r["path"] == "docs/zh/a.md")
            && !recent.iter().any(|r| r["path"] == "docs/a.md")
    );
    // A past record comes last.
    assert_eq!(world.find("machines"), [".claude/ledger/pool-1.md:2"]);

    // A fault in the file of `main`: the one before goes on.
    world.file("tools/pm/pages.toml", "[[space]\n");
    let repository = world.test.folder.path().join("repository");
    git(&repository, &["add", "tools"]);
    git(&repository, &["commit", "-qm", "c"]);
    world.renew();
    assert_eq!(world.search.spaces().unwrap()["spaces"], tree["spaces"]);
}

#[test]
fn private_words_and_keys_are_hidden() {
    let key = format!("AKIA{}", "Q".repeat(16));
    let text = format!("# A\nin the Bunny\n Hill, {key} here\nbunnies\n");
    // Also over two lines with the sign of a quotation between.
    let quoted = "# B\n> of the bunny\n> hill\n";
    let mut world = World::new(&[("docs/a.md", &text), ("docs/b.md", quoted)]);
    world.test.done("pm", log("T0001", "at the bunny hill"));
    world.file(".claude/ledger/studies/T0001.md", "# S\nBunny Hill\n");
    world.renew();
    assert_eq!(world.find("bunny hill").len(), 4);
    // Once the word is in the list, no answer has it, and none says that it is there.
    world.test.done(
        "server",
        Request::LoadWords {
            text: "# words\nbunny hill\n".into(),
        },
    );
    world.renew();
    for question in ["bunny hill", "bunny", &key, "AKIA"] {
        assert_eq!(world.find(question), Vec::<String>::new(), "{question}");
    }
    let page = world.search.whole_page("docs/b.md").unwrap();
    assert_eq!(page["text"], "# B\n> of the ▇▇▇\n> ▇▇▇\n");
    let page = world.search.whole_page("docs/a.md").unwrap();
    assert_eq!(page["text"], "# A\nin the ▇▇▇\n ▇▇▇, ▇▇▇ here\nbunnies\n");
    assert_eq!(
        world.search.page("T0001", &Wanted::All).unwrap()["text"]
            .as_str()
            .unwrap()
            .matches("▇▇▇")
            .count(),
        1
    );
    assert_eq!(
        world.search.page("studies/T0001.md", &Wanted::All).unwrap()["text"],
        "# S\n▇▇▇"
    );
    // What was read so is not written back: the word would be lost.
    let refused = world.test.refused("pm", log("T0001", "at ▇▇▇"));
    assert_eq!(refused.error, Code::PrivateText);
}

#[test]
fn an_answer_has_groups() {
    let mut world = World::new(&[
        ("docs/a.md", "# A\n## The `LOCK` kind\nlock\n"),
        ("docs/b.md", "# Lock\nLock\n"),
    ]);
    world.test.done("pm", log("T0001", "a lock"));
    for n in 0..5 {
        world
            .test
            .add_issue(json!({ "title": format!("Lock {n}") }));
    }
    world.renew();
    let found = world
        .search
        .find(&Question {
            q: "Lock*".into(),
            most: 2,
            ..Question::default()
        })
        .unwrap();
    let groups = found["groups"].as_array().unwrap();
    let told: Vec<_> = groups
        .iter()
        .map(|g| {
            (
                g["kind"].as_str().unwrap(),
                g["count"].as_u64().unwrap(),
                g["hits"].as_array().unwrap().len(),
            )
        })
        .collect();
    assert_eq!(
        (told, &found["words"]),
        (
            vec![("issue", 6, 2), ("task", 0, 0), ("page", 2, 2)],
            &json!(["lock"])
        )
    );
    let pages = &groups[2]["hits"];
    // The title has the word already: nothing is said twice, and it is no place in the page.
    assert_eq!(
        (&pages[0]["id"], &pages[0]["heading"], &pages[0]["text"]),
        (&json!("docs/b.md"), &json!(null), &json!(""))
    );
    assert_eq!(
        (&pages[1]["heading"], &pages[1]["place"]),
        (&json!("The LOCK kind"), &json!(["手册"]))
    );
    let only = world
        .search
        .find(&Question {
            q: "t0003".into(),
            kind: Some("task".into()),
            most: 9,
            ..Question::default()
        })
        .unwrap();
    let ids: Vec<_> = only["groups"][0]["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        (only["groups"].as_array().unwrap().len(), ids),
        (1, vec!["T0003-1", "T0003-2", "T0003-3", "T0003-4"])
    );
}

#[test]
fn an_index_which_is_deleted_is_built_anew() {
    let mut world = World::new(&[("docs/a.md", "# A\nalpha\n")]);
    world.test.done("pm", log("T0001", "zebra"));
    world.renew();
    let file = world.test.folder.path().join("search.db");
    let gone = |all: bool| {
        std::fs::remove_file(&file).unwrap();
        for end in ["-wal", "-shm"].iter().filter(|_| all) {
            let mut name = file.clone().into_os_string();
            name.push(end);
            let _ = std::fs::remove_file(name);
        }
    };
    // With what lies beside it, and without; asked before the next pass, and not asked.
    for (all, asked) in [(false, true), (true, true), (false, false), (true, false)] {
        gone(all);
        if asked {
            let found = world.ask(Question {
                q: "alpha".into(),
                ..Question::default()
            });
            assert_eq!(
                (&found["whole"], found["hits"].as_array().unwrap().len()),
                (&json!(false), 0)
            );
            assert_eq!(world.search.spaces().unwrap()["whole"], false);
            assert_eq!(
                world.search.whole_page("docs/a.md").unwrap()["text"],
                "# A\nalpha\n"
            );
        }
        // The next look at the database alone reads everything.
        world.search.renew(false).unwrap();
        let found = world.ask(Question {
            q: "alpha".into(),
            ..Question::default()
        });
        assert_eq!(
            (&found["whole"], &found["behind"]),
            (&json!(true), &json!(null))
        );
        assert_eq!(
            (world.find("alpha"), world.find("zebra").len()),
            (vec!["docs/a.md:2".to_owned()], 1),
            "{all} {asked}"
        );
        assert_eq!(world.renew(), Renewed::default());
    }
}

#[test]
fn an_index_which_does_not_follow_says_so() {
    let mut world = World::new(&[("docs/a.md", "# A\nalpha\n")]);
    assert_eq!(
        (world.search.behind(), world.search.line_for_wake()),
        (None, None)
    );
    let git = world.test.folder.path().join("repository/.git");
    let away = git.with_file_name("away");
    std::fs::rename(&git, &away).unwrap();
    // The other sources are followed, and nothing is forgotten.
    world.file(".claude/ledger/studies/T0001.md", "# S\nzebra\n");
    world.test.done("pm", log("T0001", "giraffe"));
    assert!(world.search.renew(true).is_err());
    let first = world.search.behind().unwrap();
    assert!(first.0 > START && first.1.contains("git"), "{first:?}");
    world.search.renew(false).unwrap();
    assert!(world.search.renew(true).is_err());
    assert_eq!(
        world.search.behind().unwrap().0,
        first.0,
        "since the last pass which went well"
    );
    for question in ["alpha", "zebra", "giraffe"] {
        assert_eq!(world.find(question).len(), 1, "{question}");
    }
    let found = world.ask(Question {
        q: "alpha".into(),
        ..Question::default()
    });
    assert_eq!(
        (&found["whole"], &found["behind"]["since"]),
        (&json!(true), &json!(first.0))
    );
    let line = world.search.line_for_wake().unwrap();
    assert!(
        line.starts_with("pm find and the pages know nothing newer than ") && line.contains("git"),
        "{line}"
    );
    // Also after a start with git away.
    let World { test, search } = world;
    drop(search);
    let search = open(&test);
    let world = World { test, search };
    assert!(world.search.renew(true).is_err());
    assert_eq!(world.find("alpha").len(), 1);
    std::fs::rename(&away, &git).unwrap();
    assert_eq!(world.renew(), Renewed::default());
    assert_eq!(world.search.behind(), None);
}


#[test]
fn chat_is_not_searched_or_named() {
    let world = World::new(&[("docs/a.md", "# A\nT0001\n")]);
    let named_before = world.named("T0001");
    let mut world = world;
    world
        .test
        .done(
            "human",
            Request::ChatMessage {
                post: pm_api::chat::PostMessage {
                    channel: Some("issue:T0001".into()),
                    to: None,
                    thread: None,
                    text: "wobbleword about @T0001 and @T0001-1".into(),
                    ask: None,
                },
            },
        );
    world.renew();
    // A word only of a chat message is not found and does not name an item.
    assert_eq!(world.find("wobbleword"), Vec::<String>::new());
    assert_eq!(world.named("T0001"), named_before);
    // An item word in a chat message is not in "Named in" and writes no mention row.
    let r = world.test.store.reader().unwrap();
    let mentions: i64 = r.connection().query_row("SELECT count(*) FROM chat_mention WHERE word LIKE 'T0001%'", [], |x| x.get(0)).unwrap();
    assert_eq!(mentions, 0);
}

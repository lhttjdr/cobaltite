//! What the words of a text lead to, and what is never shown (DESIGN.md, 7.8), on a small repository with worktrees.

mod support;

use pm_api::{Code, Request};
use pm_core::Places;
use pm_core::leads::{Asked, Leads};
use pm_core::search::Search;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use support::*;

const SIGN: &str = "▇▇▇";

struct World {
    test: Test,
    leads: Leads,
    /// The folder in which the checkout, the worktrees and the logs lie.
    root: PathBuf,
}

fn git(at: &Path, words: &[&str]) -> String {
    let done = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(words)
        .output()
        .unwrap();
    assert!(done.status.success(), "{words:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

fn write(at: &Path, content: impl AsRef<[u8]>) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, content).unwrap();
}

fn key() -> String {
    format!("AKIA{}", "Q".repeat(16))
}

impl World {
    fn new() -> World {
        let mut test = Test::with_issue();
        test.add_issue(json!({ "title": "Other" }));
        test.done(
            "server",
            Request::LoadWords {
                text: "bunny hill\n".into(),
            },
        );
        let fields = json!({ "version": 2, "branch": "t0001", "worktree": "../koopa-rs-t0001" });
        test.done("pm", set("T0001", fields));
        test.done("pm", log("T0001", "see b1-full.log and pm-1/m4/raw/a.log"));
        let root = test.folder.path().canonicalize().unwrap();
        let repository = root.join("koopa-rs");
        std::fs::create_dir_all(&repository).unwrap();
        git(&repository, &["init", "-q", "-b", "main"]);
        let long: Vec<_> = (1..=5000).map(|n| format!("line {n}")).collect();
        let secret = format!("the Bunny Hill\n{}\n", key());
        for (path, content) in [
            ("crates/cobaltite-ir/src/lib.rs", "one\ntwo\n"),
            ("crates/cobaltite-llvm/src/lib.rs", "x\n"),
            ("crates/cobaltite-llvm/src/emit.rs", &long.join("\n")),
            (
                "docs/a.md",
                "# A\n\n## The `lock` rule\ntext\n```\n## no\n```\n## The lock rule\nmore\n",
            ),
            ("design/cases/f.tsv", "id\tx\nCHK-143\ta\nCHK-143a\tb\n"),
            ("tools/pm/private-words.txt", "bunny hill\n"),
            ("tools/secret.txt", &secret),
            (".env", "A=1\n"),
            ("certs/a.pem", "x"),
            ("a.bin", "a\0b"),
            (".gitignore", "reference/*\n!reference/README.md\n*.hid\n"),
            ("reference/README.md", "# ours\n"),
            (".claude/ledger/tasks/T0001-locks-of-files.md", "x\n"),
            (
                ".claude/ledger/studies/T0001.md",
                "# S\nnames b3-study.log\n",
            ),
            (".claude/ledger/gone.md", "old\n"),
        ] {
            write(&repository.join(path), content);
        }
        write(&repository.join("sjis.cbl"), b"\x93\xfa\x96\x7b\n");
        std::os::unix::fs::symlink("tools/secret.txt", repository.join("link.txt")).unwrap();
        git(&repository, &["add", "-A"]);
        git(&repository, &["commit", "-qm", "words of the Bunny Hill"]);
        write(
            &repository.join("reference/mf/manual.pdf"),
            "the text of a vendor",
        );
        write(
            &repository.join(".claude/ledger/selfcheck/T0001-logs/tests.log"),
            "41 passed\n",
        );
        write(&repository.join(".claude/ledger/x.hid"), "no");
        std::fs::remove_file(repository.join(".claude/ledger/gone.md")).unwrap();
        std::os::unix::fs::symlink(
            "/etc/passwd",
            repository.join(".claude/ledger/studies/T0009.md"),
        )
        .unwrap();

        let other = root.join("koopa-rs-t0001");
        git(
            &repository,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "t0001",
                other.to_str().unwrap(),
            ],
        );
        write(&other.join("crates/new/src/fresh.rs"), "in the branch\n");
        write(&other.join("design/cases/g.tsv"), "id\tx\nNEW-001\ta\n");
        git(&other, &["add", "-A"]);
        git(&other, &["commit", "-qm", "b"]);
        write(&other.join("crates/new/src/later.rs"), "not committed\n");
        write(&other.join("a.hid"), "no");

        let logs = root.join("logs");
        for name in [
            "b1-full.log",
            "other.log",
            "pm-1/m4/raw/a.log",
            "b3-study.log",
        ] {
            write(&logs.join(name), format!("log {}\n", key()));
        }
        write(&root.join("secret.log"), "x");
        std::os::unix::fs::symlink("../secret.log", logs.join("b2-link.log")).unwrap();

        let places = Places {
            files: Default::default(),
            ledger: repository.join(".claude/ledger"),
            repository,
            programs: root.join("checks"),
        };
        let search =
            Search::open(&root.join("search.db"), &test.path, places.clone(), "main").unwrap();
        search.renew(true).unwrap();
        let leads = Leads::new(&places, "main", logs, Arc::new(search));
        World { test, leads, root }
    }

    fn main(&self) -> PathBuf {
        self.root.join("koopa-rs")
    }

    fn leads(&self, word: &str, of: Option<&str>) -> Vec<Value> {
        let reader = self.test.store.reader().unwrap();
        let found = self.leads.resolve(&reader, &[word.to_owned()], of).unwrap();
        found["words"][word].as_array().unwrap().clone()
    }

    fn to(&self, word: &str, of: Option<&str>) -> Vec<String> {
        let leads = self.leads(word, of);
        leads
            .iter()
            .map(|l| l["to"].as_str().unwrap().to_owned())
            .collect()
    }

    fn file(&self, asked: Asked) -> Result<Value, Code> {
        let reader = self.test.store.reader().unwrap();
        self.leads.file(&reader, &asked).map_err(|r| r.error)
    }

    fn at(&self, path: &str) -> Result<Value, Code> {
        self.file(Asked {
            path: path.into(),
            ..Asked::default()
        })
    }

    fn commit(&self, id: &str, path: Option<&str>) -> Result<Value, Code> {
        let reader = self.test.store.reader().unwrap();
        self.leads.commit(&reader, id, path).map_err(|r| r.error)
    }
}

#[test]
fn each_form_of_a_word() {
    let world = World::new();
    let (head, tip) = (
        git(&world.main(), &["rev-parse", "HEAD"]),
        git(&world.main(), &["rev-parse", "t0001"]),
    );
    let blob = git(&world.main(), &["rev-parse", "HEAD:docs/a.md"]);
    let whole = format!("{}/crates/cobaltite-ir/src/lib.rs", world.main().display());
    let emit = "/file?path=crates/cobaltite-llvm/src/emit.rs";
    let (ir, llvm) = (
        "/file?path=crates/cobaltite-ir/src/lib.rs",
        "/file?path=crates/cobaltite-llvm/src/lib.rs",
    );
    let s = str::to_owned;
    for (word, to) in [
        ("emit.rs:120", vec![format!("{emit}&line=120")]),
        ("emit.rs:120-135", vec![format!("{emit}&line=120")]),
        ("emit.rs:24,25", vec![format!("{emit}&line=24")]),
        ("lib.rs", vec![s(ir), s(llvm)]),
        (
            "crates/…/lib.rs:2",
            vec![format!("{ir}&line=2"), format!("{llvm}&line=2")],
        ),
        ("ir/lib.rs", vec![s(ir)]),
        ("cobaltite-ir/src/lib.rs", vec![s(ir)]),
        ("java/lib.rs", vec![]),
        (&whole, vec![s(ir)]),
        ("docs/a.md", vec![s("/pages/docs/a.md")]),
        ("docs/a.md:4", vec![s("/pages/docs/a.md#the-lock-rule")]),
        ("docs/a.md:9", vec![s("/pages/docs/a.md#the-lock-rule-1")]),
        ("(`docs/a.md`),", vec![s("/pages/docs/a.md")]),
        (
            "design/cases/f.tsv:3",
            vec![s("/pages/design/cases/f.tsv#CHK-143a")],
        ),
        ("CHK-143", vec![s("/pages/design/cases/f.tsv#CHK-143")]),
        ("CHK-143a", vec![s("/pages/design/cases/f.tsv#CHK-143a")]),
        ("CHK-999", vec![]),
        ("NEW-001", vec![]),
        (
            "studies/T0001.md",
            vec![s("/pages/.claude/ledger/studies/T0001.md")],
        ),
        ("tasks/T0001-…md", vec![s("/issue/T0001")]),
        ("tasks/T0001-locks-of-files.md", vec![s("/issue/T0001")]),
        (
            "selfcheck/T0001-logs/tests.log",
            vec![s(
                "/file?path=.claude/ledger/selfcheck/T0001-logs/tests.log",
            )],
        ),
        ("gone.md", vec![s("/file?path=.claude/ledger/gone.md")]),
        ("T0001", vec![s("/issue/T0001")]),
        ("T0001-2", vec![s("/task/T0001-2")]),
        ("T0001.2", vec![s("/task/T0001-2")]),
        ("T0001-9", vec![]),
        ("T9999", vec![]),
        ("B999", vec![]),
        (&head, vec![format!("/commit/{head}")]),
        (&head[..9], vec![format!("/commit/{head}")]),
        (&tip[..10], vec![format!("/commit/{tip}")]),
        ("0000000", vec![]),
        (&blob, vec![]),
        ("fresh.rs", vec![]),
        (
            "reference/mf/manual.pdf",
            vec![s("/file?path=reference/mf/manual.pdf")],
        ),
        ("reference/none.pdf", vec![]),
        ("b1-full.log", vec![s("/file?path=logs/b1-full.log")]),
        ("b3-study.log", vec![s("/file?path=logs/b3-study.log")]),
        (
            "~/.cobaltite/logs/pm-1/m4/raw/a.log:5",
            vec![s("/file?path=logs/pm-1/m4/raw/a.log&line=5")],
        ),
        ("other.log", vec![]),
        ("b2-link.log", vec![]),
        (".env", vec![]),
        ("certs/a.pem", vec![]),
        ("link.txt", vec![]),
        ("x.hid", vec![]),
        ("T0009.md", vec![]),
        ("/etc/passwd", vec![]),
        ("../../etc/passwd.md", vec![]),
        ("~/.ssh/id_rsa", vec![]),
        ("https://a.b/docs/a.md", vec![]),
        ("private-words.txt", vec![]),
        ("", vec![]),
        ("a b", vec![]),
        ("…md", vec![]),
        ("e.g.", vec![]),
    ] {
        assert_eq!(world.to(word, None), to, "{word}");
    }
    assert_eq!(
        world.leads("emit.rs:120-135", None)[0],
        json!({ "kind": "file", "to": format!("{emit}&line=120"), "label": "crates/cobaltite-llvm/src/emit.rs:120", "path": "crates/cobaltite-llvm/src/emit.rs", "line": 120, "last_line": 135, "rev": null, "where": "main" })
    );
    let commit = &world.leads(&head[..9], None)[0];
    assert_eq!(
        (&commit["kind"], &commit["subject"]),
        (&json!("commit"), &json!(format!("words of the {SIGN}")))
    );
    assert_eq!(world.leads("T0001-2", None)[0]["title"], "Design：Threads");
    let reader = world.test.store.reader().unwrap();
    let many = vec!["T0001".to_owned(); 201];
    assert_eq!(
        world.leads.resolve(&reader, &many, None).unwrap_err().error,
        Code::BadRequest
    );
}

#[test]
fn what_only_the_branch_of_the_issue_has() {
    let world = World::new();
    let tip = git(&world.main(), &["rev-parse", "t0001"])[..10].to_owned();
    for of in ["T0001", "T0001-2"] {
        assert_eq!(
            world.to("fresh.rs:1", Some(of)),
            [format!(
                "/file?path=crates/new/src/fresh.rs&rev={tip}&of={of}&line=1"
            )]
        );
        assert_eq!(
            world.to("new/later.rs", Some(of)),
            [format!(
                "/file?path=crates/new/src/later.rs&tree=koopa-rs-t0001&of={of}"
            )]
        );
    }
    assert_eq!(
        world.to("NEW-001", Some("T0001")),
        [format!("/file?path=design/cases/g.tsv&rev={tip}&line=2")]
    );
    for (word, of) in [
        ("fresh.rs", "T0002"),
        ("a.hid", "T0001"),
        ("fresh.rs", "T0777"),
    ] {
        assert_eq!(world.to(word, Some(of)), Vec::<String>::new(), "{word}");
    }
    let whole = format!(
        "{}/koopa-rs-t0001/crates/new/src/fresh.rs",
        world.root.display()
    );
    for word in [whole.as_str(), "../koopa-rs-t0001/crates/new/src/fresh.rs"] {
        assert_eq!(
            world.to(word, None),
            [format!("/file?path=crates/new/src/fresh.rs&rev={tip}")],
            "{word}"
        );
    }
    // A worktree which is gone: what main has.
    let gone = format!("{}/koopa-rs-gone/docs/a.md", world.root.display());
    assert_eq!(world.to(&gone, None), ["/pages/docs/a.md"]);

    let of = |path: &str, rev: Option<&str>, of: Option<&str>, tree: Option<&str>| {
        let own = |w: Option<&str>| w.map(str::to_owned);
        world.file(Asked {
            path: path.into(),
            rev: own(rev),
            of: own(of),
            tree: own(tree),
            from: 1,
        })
    };
    let (fresh, later) = ("crates/new/src/fresh.rs", "crates/new/src/later.rs");
    assert_eq!(
        of(fresh, None, Some("T0001"), None).unwrap()["where"],
        "branch"
    );
    assert_eq!(
        of(fresh, Some(&tip), None, None).unwrap()["text"],
        "in the branch"
    );
    assert_eq!(
        of(later, None, None, Some("koopa-rs-t0001")).unwrap()["text"],
        "not committed"
    );
    assert_eq!(
        of(later, None, Some("T0001"), None).unwrap()["where"],
        "worktree"
    );
    // Tracked file of the worktree (not only what is uncommitted) is served by its place.
    let tracked = of("docs/a.md", None, None, Some("koopa-rs-t0001")).unwrap();
    assert_eq!(tracked["where"], "worktree");
    let unknown = of("docs/a.md", None, None, Some("nope")).unwrap_err();
    assert_eq!(unknown, Code::NotFound);
    for (path, rev, tree) in [
        (later, None, None),
        ("a.hid", None, Some("koopa-rs-t0001")),
        ("docs/a.md", None, Some("../koopa-rs")),
        (".env", Some("t"), None),
        ("docs/a.md", Some("0000000"), None),
    ] {
        assert_eq!(
            of(path, rev, None, tree).unwrap_err(),
            Code::NotFound,
            "{path} {rev:?} {tree:?}"
        );
    }
    for rev in ["main", "--all", ""] {
        assert_eq!(
            of("docs/a.md", Some(rev), None, None).unwrap_err(),
            Code::BadRequest,
            "{rev}"
        );
    }
}

#[test]
fn files_are_shown_and_never_those_which_no_list_has() {
    let world = World::new();
    let emit = world.at("crates/cobaltite-llvm/src/emit.rs").unwrap();
    let of = |f: &Value, names: &[&str]| names.iter().map(|n| f[*n].clone()).collect::<Vec<_>>();
    assert_eq!(
        json!(of(
            &emit,
            &["lines", "from", "to", "more", "where", "rev", "page"]
        )),
        json!([5000, 1, 2000, true, "main", null, null])
    );
    assert_eq!(emit["change"]["subject"], format!("words of the {SIGN}"));
    let rest = world
        .file(Asked {
            path: "crates/cobaltite-llvm/src/emit.rs".into(),
            from: 4001,
            ..Asked::default()
        })
        .unwrap();
    assert_eq!(
        json!(of(&rest, &["from", "to", "more"])),
        json!([4001, 5000, false])
    );
    assert!(rest["text"].as_str().unwrap().starts_with("line 4001\n"));

    let big = format!("{}\n{}\n", "a".repeat(300_000), "表".repeat(300_000));
    write(
        &world
            .main()
            .join(".claude/ledger/selfcheck/T0001-logs/big.log"),
        big,
    );
    std::thread::sleep(std::time::Duration::from_millis(5100)); // the disk is looked at again
    let big = world
        .at(".claude/ledger/selfcheck/T0001-logs/big.log")
        .unwrap();
    assert_eq!(
        json!(of(&big, &["lines", "to", "more", "where", "change"])),
        json!([2, 1, true, "disk", null])
    );

    assert_eq!(world.at("docs/a.md").unwrap()["page"], "/pages/docs/a.md");
    assert_eq!(
        world.at("tools/secret.txt").unwrap()["text"],
        format!("the {SIGN}\n{SIGN}")
    );
    assert_eq!(
        world.at("logs/b1-full.log").unwrap()["text"],
        format!("log {SIGN}")
    );
    assert_eq!(world.at(".claude/ledger/gone.md").unwrap()["where"], "main");
    let binary = world.at("a.bin").unwrap();
    assert_eq!(json!(of(&binary, &["text", "binary"])), json!([null, true]));
    let sjis = world.at("sjis.cbl").unwrap();
    assert!(sjis["text"] == "日本" && sjis["note"].as_str().unwrap().contains("Shift_JIS"));
    let manual = world.at("reference/mf/manual.pdf").unwrap();
    assert!(
        manual["text"].is_null()
            && manual["where"] == "reference"
            && manual["masked"] == false
            && !manual.to_string().contains("vendor")
    );
    assert_eq!(world.at("reference/README.md").unwrap()["text"], "# ours");
    for path in [
        ".env",
        "certs/a.pem",
        "tools/pm/private-words.txt",
        "link.txt",
        "../secret.log",
        "docs/../.env",
        "./.env",
        "/etc/passwd",
        "docs",
        "docs/",
        "",
        "none.rs",
        "logs/other.log",
        "logs/b2-link.log",
        "logs/../secret.log",
        ".claude/ledger/x.hid",
        ".claude/ledger/studies/T0009.md",
        "reference/../.env",
        "reference/.hidden",
        ".git/config",
        "docs/a.md\0",
        "docs/*.md",
        ":(top)docs/a.md",
    ] {
        assert_eq!(world.at(path).unwrap_err(), Code::NotFound, "{path}");
    }
}

#[test]
fn a_commit_with_its_files_and_its_difference() {
    let world = World::new();
    let main = world.main();
    let first = git(&main, &["rev-parse", "HEAD"]);
    git(&main, &["mv", "docs/a.md", "docs/b.md"]);
    write(&main.join("tools/secret.txt"), "now the Bunny Hill\n");
    write(&main.join(".env"), "A=2\n");
    write(&main.join("a.bin"), "a\0c");
    git(&main, &["add", "-u"]);
    git(&main, &["commit", "-qm", "Moved\n\nfor the bunny hill"]);
    let id = git(&main, &["rev-parse", "HEAD"]);
    let commit = world.commit(&id[..8], None).unwrap();
    assert_eq!(
        (&commit["id"], &commit["subject"], &commit["message"]),
        (
            &json!(id),
            &json!("Moved"),
            &json!(format!("Moved\n\nfor the {SIGN}"))
        )
    );
    assert_eq!(
        (&commit["on_main"], &commit["parents"], &commit["more"]),
        (&json!(true), &json!([first]), &json!(false))
    );
    assert_eq!(
        commit["files"],
        json!([
            { "path": ".claude/ledger/gone.md", "was": null, "change": "deleted", "added": 0, "deleted": 1 },
            { "path": ".env", "was": null, "change": "changed", "added": 1, "deleted": 1 },
            { "path": "a.bin", "was": null, "change": "changed", "added": null, "deleted": null },
            { "path": "docs/b.md", "was": "docs/a.md", "change": "renamed", "added": 0, "deleted": 0 },
            { "path": "tools/secret.txt", "was": null, "change": "changed", "added": 1, "deleted": 2 },
        ])
    );
    let diff = commit["diff"].as_str().unwrap();
    assert!(
        diff.contains(&format!("+now the {SIGN}"))
            && !diff.contains("A=2")
            && !diff.contains(&key()),
        "{diff}"
    );
    let one = world.commit(&id, Some("docs/b.md")).unwrap()["diff"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        one.contains("rename to docs/b.md") && !one.contains("secret.txt"),
        "{one}"
    );
    assert_eq!(world.commit(&id, Some(".env")).unwrap()["diff"], "");
    assert_eq!(world.commit(&id, Some("none")).unwrap_err(), Code::NotFound);
    let begin = world.commit(&first, None).unwrap();
    assert!(begin["parents"] == json!([]) && begin["files"].as_array().unwrap().len() > 10);
    assert_eq!(
        world
            .commit(&git(&main, &["rev-parse", "t0001"]), None)
            .unwrap()["on_main"],
        false
    );

    write(&main.join("big.txt"), "line\n".repeat(200_000));
    git(&main, &["add", "big.txt"]);
    git(&main, &["commit", "-qm", "big"]);
    let big = world
        .commit(&git(&main, &["rev-parse", "HEAD"]), None)
        .unwrap();
    assert!(big["more"] == true && big["diff"].as_str().unwrap().len() <= 512 * 1024);
    let blob = git(&main, &["rev-parse", "HEAD:big.txt"]);
    for id in ["0000000", "main", "--all", "zz", &blob, ""] {
        assert_eq!(world.commit(id, None).unwrap_err(), Code::NotFound, "{id}");
    }
}

/// A word names a file which `main` has: the branch of the issue can mean another one.
#[test]
fn what_the_branch_has_instead_stands_first() {
    let world = World::new();
    let other = world.root.join("koopa-rs-t0001");
    let emit = "crates/cobaltite-llvm/src/emit.rs";
    write(&other.join(emit), "new first line\nline 1\n");
    write(&other.join("crates/new/src/lib.rs"), "of the branch\n");
    write(&other.join("docs/a.md"), "# A\nother\n");
    write(&other.join(".claude/ledger/studies/T0001.md"), "old\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "c"]);
    let tip = git(&other, &["rev-parse", "HEAD"])[..10].to_owned();
    let of = Some("T0001-3");
    let branch = |path: &str, line: &str| format!("/file?path={path}&rev={tip}&of=T0001-3{line}");
    let main = |path: &str, line: &str| format!("/file?path={path}{line}");
    let (ir, llvm) = (
        "crates/cobaltite-ir/src/lib.rs",
        "crates/cobaltite-llvm/src/lib.rs",
    );
    for (word, to) in [
        // With a line of a file which was changed: which line is meant?
        (
            "emit.rs:2",
            vec![branch(emit, "&line=2"), main(emit, "&line=2")],
        ),
        (emit, vec![main(emit, "")]),
        (
            "docs/a.md:2",
            vec![branch("docs/a.md", "&line=2"), "/pages/docs/a.md#a".into()],
        ),
        // Another file of the name; those which are the same stand there once.
        (
            "lib.rs",
            vec![
                branch("crates/new/src/lib.rs", ""),
                main(ir, ""),
                main(llvm, ""),
            ],
        ),
        (
            "lib.rs:1",
            vec![
                branch("crates/new/src/lib.rs", "&line=1"),
                main(ir, "&line=1"),
                main(llvm, "&line=1"),
            ],
        ),
        ("ir/lib.rs:1", vec![main(ir, "&line=1")]),
        // The ledger of a branch is an old one.
        (
            "studies/T0001.md:1",
            vec!["/pages/.claude/ledger/studies/T0001.md#s".into()],
        ),
    ] {
        assert_eq!(world.to(word, of), to, "{word}");
    }
    let leads = world.leads("emit.rs:2", of);
    assert_eq!(
        (&leads[0]["where"], &leads[1]["where"]),
        (&json!("branch"), &json!("main"))
    );
    let first = world.file(Asked {
        path: emit.into(),
        rev: Some(tip.clone()),
        ..Asked::default()
    });
    assert_eq!(first.unwrap()["text"], "new first line\nline 1");
    // Of another issue, or of none, only what `main` has.
    for of in [None, Some("T0002")] {
        assert_eq!(world.to("emit.rs:2", of), [main(emit, "&line=2")]);
    }
    // What is not committed counts when the branch has no such file.
    write(&other.join("crates/new/src/last.rs"), "not committed\n");
    std::thread::sleep(std::time::Duration::from_millis(5100)); // the disk is looked at again
    let last = "/file?path=crates/new/src/last.rs&tree=koopa-rs-t0001&of=T0001-3";
    assert_eq!(world.to("last.rs", of), [last]);
}

#[test]
fn a_private_word_on_two_lines_is_hidden_everywhere() {
    let world = World::new();
    let main = world.main();
    write(
        &main.join("src/a.rs"),
        "fn a() {}\n// line one Bunny\n// Hill end\n",
    );
    write(
        &main.join("docs/c.md"),
        "# C\n\n> of the bunny\n> hill, seen\n",
    );
    write(&main.join("src/b.rs"), "// the bunny\n// of old\n");
    git(&main, &["add", "-A", "src", "docs"]);
    git(&main, &["commit", "-qm", "x"]);
    let one = git(&main, &["rev-parse", "HEAD"]);
    // The second half comes with a later commit, and another line stands between.
    write(&main.join("src/b.rs"), "// the bunny\n// hill of new\n");
    git(&main, &["commit", "-qam", "y"]);
    let two = git(&main, &["rev-parse", "HEAD"]);
    let diff = |id: &str| {
        world.commit(id, None).unwrap()["diff"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let (one, two) = (diff(&one), diff(&two));
    assert!(
        one.contains(&format!("+// line one {SIGN}\n+{SIGN} end\n")),
        "{one}"
    );
    assert!(
        one.contains(&format!("+> of the {SIGN}\n+{SIGN}, seen\n")),
        "{one}"
    );
    assert!(
        two.contains(&format!(" // the {SIGN}\n-// of old\n+{SIGN} of new\n")),
        "{two}"
    );
    let text = |path: &str| world.at(path).unwrap()["text"].as_str().unwrap().to_owned();
    assert_eq!(
        text("src/a.rs"),
        format!("fn a() {{}}\n// line one {SIGN}\n// {SIGN} end")
    );
    assert_eq!(
        text("docs/c.md"),
        format!("# C\n\n> of the {SIGN}\n> {SIGN}, seen")
    );
}

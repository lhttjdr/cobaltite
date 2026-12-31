//! The switch from the files to the service and the way back (DESIGN.md, 11.5, 11.8, 12), on a repository of its own, while
//! others go on writing.

use pm_api::{Actor, IssueState, Request};
use pm_core::Reader;
use pm_server::{Paths, Service, server};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct World {
    folder: tempfile::TempDir,
    service: Service,
}

const ISSUE: &str = "---\nid: {id}\ntitle: An issue\nstate: {state}\npriority: high\nsize: S\nestimate_h: 2\ndepends: []\nclaims: [crates/{id}/**]\nkind: code\nphases: [study, design, code, unit]\n---\n\n## Brief\n\nDo it.\n\n## Log\n\n- 2026-12-30 09:00 pm: begun\n";

fn gate(issue: &str, minute: i64, verb: &str, gate: &str, who: &str) -> String {
    format!("2026-12-30 10:{minute:02}\t{issue}\t{verb}\t{gate}\t{who}\twords\t\n")
}

fn git(at: &Path, words: &[&str]) -> String {
    let done = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(words)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{words:?}: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

impl World {
    /// T0001: its study passed, the design is to be written. T0002: its code is in review. T0003: through. T0004: blocked. T0005: not begun.
    fn new() -> World {
        let folder = tempfile::tempdir().unwrap();
        let (own, repository) = (
            Path::new(env!("CARGO_MANIFEST_DIR")).join(".."),
            folder.path().join("repository"),
        );
        for sub in ["templates", "checks", "."] {
            let to = repository.join("tools/pm").join(sub);
            fs::create_dir_all(&to).unwrap();
            for file in fs::read_dir(own.join(sub))
                .unwrap()
                .flatten()
                .filter(|f| f.path().is_file())
            {
                fs::copy(file.path(), to.join(file.file_name())).unwrap();
            }
        }
        let people = include_str!("../../core/tests/support/people.toml");
        fs::write(repository.join("tools/pm/people.toml"), people).unwrap();
        let ledger = repository.join(".claude/ledger");
        fs::create_dir_all(ledger.join("tasks/done")).unwrap();
        for (id, state) in [
            ("T0001", "doing"),
            ("T0002", "doing"),
            ("T0003", "merge-queue"),
            ("T0004", "blocked"),
            ("T0005", "todo"),
        ] {
            fs::write(
                ledger.join(format!("tasks/{id}-a.md")),
                ISSUE.replace("{id}", id).replace("{state}", state),
            )
            .unwrap();
        }
        let mut gates = "time\ttask\tverb\tgate\twho\twhat\tback to\n".to_owned();
        for (issue, last) in [("T0001", 1), ("T0002", 3), ("T0003", 4)] {
            for (n, key) in ["study", "design", "code", "unit"]
                .iter()
                .enumerate()
                .take(last)
            {
                gates += &gate(issue, n as i64 * 2, "submit", key, "runtime-engineer");
                if issue != "T0002" || n < 2 {
                    gates += &gate(issue, n as i64 * 2 + 1, "pass", key, "rules-reviewer");
                }
            }
        }
        fs::write(ledger.join("gates.tsv"), gates).unwrap();
        fs::write(
            ledger.join("returns.tsv"),
            "batch\ttask\tfirst review\tcause of each return\n",
        )
        .unwrap();
        fs::write(ledger.join("scores.tsv"), "task\tC\tM\tR\tG\tU\tground\n").unwrap();
        fs::write(ledger.join("README.md"), "The rules.\n").unwrap();
        // The mark is ignored as it is in this repository.
        let ignored = include_str!("../../../../.gitignore")
            .lines()
            .find(|l| l.ends_with("pm/switched"))
            .unwrap();
        fs::write(repository.join(".gitignore"), format!("{ignored}\n")).unwrap();
        git(folder.path(), &["init", "-q", "-b", "main", "repository"]);
        git(&repository, &["add", "."]);
        git(&repository, &["commit", "-qm", "a"]);
        git(&repository, &["branch", "next"]);
        let service = Service::start(Paths {
            database: folder.path().join("pm.db"),
            transcripts: folder.path().join("projects"),
            spool: folder.path().join("spool"),
            revision: "main".into(),
            pool: folder.path().join("pool"),
            repository,
        })
        .unwrap();
        service.load(&server()).unwrap();
        service.copies_go_away(); // else a line of `wake` depends on the hour
        service.follow_the_files(true).unwrap().unwrap();
        World { folder, service }
    }

    fn repository(&self) -> PathBuf {
        self.folder.path().join("repository")
    }

    fn ledger(&self) -> PathBuf {
        self.repository().join(".claude/ledger")
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.ledger().join(path)).unwrap()
    }

    fn reader(&self) -> Reader {
        Reader::open(&self.folder.path().join("pm.db")).unwrap()
    }

    fn human(&self, request: &Request) {
        let who = Actor {
            user: "human".into(),
            run: None,
        };
        self.service.request(&who, request).unwrap();
    }

    /// The table as the PM fills it: `(what a line begins with, user, commit)`.
    fn table(&self, filled: &[(&str, &str, &str)]) -> String {
        let table = self.service.switch_table().unwrap();
        let line = |line: &str| match filled
            .iter()
            .find(|(begin, ..)| line.starts_with(&begin.replace(' ', "\t")))
        {
            Some((_, user, commit)) => {
                let cells: Vec<_> = line.split('\t').collect();
                format!("{}\t{user}\t{commit}\n", cells[..5].join("\t"))
            }
            None => format!("{line}\n"),
        };
        table.lines().map(line).collect()
    }

    /// Files, folders and permissions of what is exported.
    fn state(&self) -> Vec<(PathBuf, u32, Option<Vec<u8>>)> {
        let mut found = Vec::new();
        for folder in ["", "tasks", "tasks/done"] {
            let path = self.ledger().join(folder);
            for entry in fs::read_dir(&path)
                .unwrap()
                .flatten()
                .map(|e| e.path())
                .chain([path.clone()])
            {
                let mode = fs::metadata(&entry).unwrap().permissions().mode() & 0o777;
                if entry.file_name().is_none_or(|n| n != "pm") {
                    found.push((entry.clone(), mode, fs::read(&entry).ok()));
                }
            }
        }
        found.sort();
        found.dedup();
        found
    }

    fn own_lines(&self) -> String {
        self.service.figures().unwrap()["wake"]["lines"].to_string()
    }
}

/// Everything filled in: java-a writes the design, a reviewer reads the code of runtime-a, T0003 is joined.
fn filled(world: &World) -> String {
    let commit = git(&world.repository(), &["rev-parse", "next"]);
    world.table(&[
        ("T0001 study author runtime-engineer@T0001", "study-a", ""),
        ("T0001 design author  todo", "designer-a", ""),
        ("T0002 code author runtime-engineer@T0002", "runtime-a", ""),
        ("T0002 code author  review", "runtime-a", ""),
        ("T0002 code reviewer  review", "nobody", ""),
        ("T0003 ", "", &commit),
    ])
}

#[test]
fn the_table_has_a_line_for_each_duty() {
    let world = World::new();
    let table = world.service.switch_table().unwrap();
    let lines: Vec<_> = table.lines().map(|l| l.replace('\t', "|")).collect();
    assert_eq!(
        lines,
        [
            "issue|task|duty|old name|state|user|commit|if nobody, a dispatch says",
            "T0001|study|author|runtime-engineer@T0001|over|old||",
            "T0001|study|reviewer|rules-reviewer@T0001|over|old||",
            "T0001|design|author||todo|||",
            "T0002|study|author|runtime-engineer@T0002|over|old||",
            "T0002|study|reviewer|rules-reviewer@T0002|over|old||",
            "T0002|design|author|runtime-engineer@T0002|over|old||",
            "T0002|design|reviewer|rules-reviewer@T0002|over|old||",
            "T0002|code|author|runtime-engineer@T0002|over|old||",
            "T0002|code|author||review|||",
            "T0002|code|reviewer||review|||",
            "T0003|study|author|runtime-engineer@T0003|over|old||",
            "T0003|study|reviewer|rules-reviewer@T0003|over|old||",
            "T0003|design|author|runtime-engineer@T0003|over|old||",
            "T0003|design|reviewer|rules-reviewer@T0003|over|old||",
            "T0003|code|author|runtime-engineer@T0003|over|old||",
            "T0003|code|reviewer|rules-reviewer@T0003|over|old||",
            "T0003|unit|author|runtime-engineer@T0003|over|old||",
            "T0003|unit|reviewer|rules-reviewer@T0003|over|old||",
            "T0003||||through|||",
            "T0004|study|author||todo|nobody||",
        ]
    );
}

/// What does not fit is told whole, and nothing is changed: not in the database, not in the files, no permission.
#[test]
fn a_table_which_does_not_fit_changes_nothing() {
    let world = World::new();
    let (good, before, last) = (
        filled(&world),
        world.state(),
        world.reader().last_change().unwrap(),
    );
    let change = |from: &str, to: &str| {
        assert!(good.contains(from), "{from:?}: {good}");
        good.replacen(from, to, 1)
    };
    let rows = [
        (
            change("\ttodo\tdesigner-a\t", "\ttodo\t\t"),
            "T0001 design author (todo): who goes on? A member, nobody or old",
        ),
        (
            change("\ttodo\tdesigner-a\t", "\tdoing\tdesigner-a\t"),
            "T0001 design author is todo now: the table has no such line",
        ),
        (
            change("\ttodo\tdesigner-a\t", "\ttodo\tdesigner-z\t"),
            "T0001-2 design author: There is no user designer-z.",
        ),
        (
            change("\ttodo\tdesigner-a\t", "\ttodo\tjava-a\t"),
            "T0001-2 design author: java-engineer is no author of T0001-2 design",
        ),
        // One user at two issues.
        (
            change("\treview\tnobody\t", "\treview\truntime-a\t"),
            "T0002-3 code reviewer: rules-reviewer",
        ),
        (
            change("\tover\tstudy-a\t", "\tover\tstudy-z\t"),
            "T0001-1 study author: there is no user study-z",
        ),
        (
            change("\tthrough\t\t", "\tthrough\t\tdeadbeef"),
            "T0003: deadbeef",
        ),
        // The same line twice: no user wins without a word.
        (
            good.clone() + "T0001\tdesign\tauthor\t\ttodo\tnobody\t\n",
            "T0001 design author stands there twice, with \"designer-a\" and \"nobody\"",
        ),
        ("issue\ttask\n".to_owned(), "line 1 has less than 6 columns"),
    ];
    for (table, words) in rows {
        let refused = world.service.switch(&table, "next").unwrap_err();
        let all = refused.details.join("\n");
        let found = all.contains(words)
            || words.starts_with("T0002-3") && all.contains("T0002-3 code reviewer: ")
            || words.starts_with("T0003") && all.contains("is not in next");
        assert!(found, "{words}: {} {all}", refused.message);
        assert_eq!(
            (world.state(), world.reader().last_change().unwrap()),
            (before.clone(), last),
            "{words}"
        );
        assert!(!world.ledger().join("pm/switched").exists());
    }
}

#[test]
fn there_and_back() {
    let world = World::new();
    let before = world.state();
    let given = world.service.switch(&filled(&world), "next").unwrap();
    let who: Vec<_> = given
        .iter()
        .map(|g| (g.user.as_str(), g.task.as_str(), g.duty.as_str()))
        .collect();
    assert_eq!(
        who,
        [
            ("designer-a", "T0001-2", "author"),
            ("runtime-a", "T0002-3", "author")
        ]
    );
    // The files are the same, but for two fields of the issues which got a user, and nobody else writes them.
    for ((path, _, old), (_, _, new)) in before.iter().zip(world.state()) {
        let words = |b: &Option<Vec<u8>>| {
            let text = String::from_utf8_lossy(b.as_deref().unwrap_or_default()).into_owned();
            let own = |l: &&str| !l.starts_with("progress: ") && !l.starts_with("updated: ");
            text.lines().filter(own).collect::<Vec<_>>().join("\n")
        };
        assert_eq!(words(old), words(&new), "{}", path.display());
    }
    for (path, mode, content) in world.state() {
        let name = path
            .strip_prefix(world.ledger())
            .unwrap()
            .display()
            .to_string();
        let exported = name.starts_with("tasks")
            || ["gates.tsv", "returns.tsv", "scores.tsv"].contains(&name.as_str());
        assert_eq!(
            mode & 0o222 == 0,
            exported,
            "{name} {mode:o} {}",
            content.is_some()
        );
    }
    assert!(world.ledger().join("pm/switched").exists());
    // The duties under the old names count for the new ones, and T0003 is joined.
    let reader = world.reader();
    let users = |task: &str| {
        let item = reader
            .item(task.split('.').next().unwrap(), &["users"])
            .unwrap();
        item["users"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|u| u["task"] == task)
            .map(|u| {
                format!(
                    "{} {}",
                    u["user"].as_str().unwrap(),
                    if u["until"].is_null() { "now" } else { "over" }
                )
            })
            .collect::<Vec<_>>()
    };
    assert!(
        users("T0001-1").contains(&"study-a over".to_owned()),
        "{:?}",
        users("T0001-1")
    );
    assert!(users("T0002-3").contains(&"runtime-a now".to_owned()));
    assert!(reader.item("T0003", &[]).unwrap()["joined_commit"].is_string());
    // An agent goes on with its token, and what it does stands in the files, which stay closed.
    let author = world.service.identify(&given[0].token).unwrap();
    world
        .service
        .request(
            &author,
            &Request::Start {
                task: "T0001-2".into(),
            },
        )
        .unwrap();
    world
        .service
        .request(
            &author,
            &Request::Log {
                item: "T0001".into(),
                text: "by the service".into(),
            },
        )
        .unwrap();
    world.human(&Request::NewIssue {
        issue: serde_json::from_value(
            serde_json::json!({ "title": "A new one", "template": "software", "brief": "b" }),
        )
        .unwrap(),
    });
    world.service.write_the_files().unwrap();
    assert!(
        world
            .read("tasks/T0001-a.md")
            .contains(": by the service\n")
    );
    let new = world.ledger().join("tasks/T0006-a-new-one.md");
    assert_eq!(fs::metadata(&new).unwrap().permissions().mode() & 0o222, 0);
    // Again it is refused, and so is the mirror while something waits.
    assert!(world.service.switch(&filled_again(&world), "next").is_err());
    world.human(&Request::Log {
        item: "T0001".into(),
        text: "not written yet".into(),
    });
    let mirror = Request::SetMode {
        mode: pm_api::Mode::Mirror,
    };
    let refused = world
        .service
        .request(
            &Actor {
                user: "human".into(),
                run: None,
            },
            &mirror,
        )
        .unwrap_err();
    assert!(
        refused
            .message
            .starts_with("The files do not have all changes yet"),
        "{refused}"
    );

    // Back: a file changed by hand stops it.
    fs::set_permissions(&new, fs::Permissions::from_mode(0o644)).unwrap();
    let text = fs::read_to_string(&new).unwrap();
    fs::write(&new, "by hand").unwrap();
    let refused = world.service.switch_back().unwrap_err();
    assert_eq!(refused.details, ["tasks/T0006-a-new-one.md"]);
    fs::write(&new, text).unwrap();
    world.service.switch_back().unwrap();
    assert!(!world.ledger().join("pm/switched").exists());
    assert!(world.state().iter().all(|(_, mode, _)| mode & 0o200 != 0));
    assert!(
        world
            .read("tasks/T0001-a.md")
            .contains(": not written yet\n")
    );
    // The files rule: what is written there is taken, and nothing of before is lost.
    let path = world.ledger().join("tasks/T0001-a.md");
    fs::write(
        &path,
        world.read("tasks/T0001-a.md") + "- 2027-01-01 10:00 pm: in the file again\n",
    )
    .unwrap();
    world.service.follow_the_files(false).unwrap().unwrap();
    let log = world.reader().item("T0001", &["log"]).unwrap()["log"].to_string();
    for words in [
        "begun",
        "by the service",
        "not written yet",
        "in the file again",
    ] {
        assert_eq!(log.matches(words).count(), 1, "{words}: {log}");
    }
    let refused = world.service.request(
        &Actor {
            user: "human".into(),
            run: None,
        },
        &Request::Log {
            item: "T0001".into(),
            text: "a".into(),
        },
    );
    assert_eq!(refused.unwrap_err().error, pm_api::Code::Mirror);
    // And there once more.
    let table = world.service.switch_table().unwrap();
    let table: String = table
        .lines()
        .map(|l| {
            if l.contains("\t\t") && !l.contains("through") && !l.ends_with("commit") {
                l.trim_end_matches('\t').to_owned() + "\tnobody\t\n"
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let _ = world
        .service
        .switch(&table, "next")
        .map_err(|r| panic!("{} {:?}", r.message, r.details));
}

fn filled_again(world: &World) -> String {
    world.service.switch_table().unwrap()
}

/// Three programs write while it is switched. Each of their lines is in the database, was refused, or is told as `FOREIGN`.
#[test]
fn others_go_on_writing() {
    let world = World::new();
    let table = filled(&world);
    let written: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let refused: Arc<Mutex<usize>> = Arc::default();
    let over = Arc::new(AtomicBool::new(false));
    let append = |path: &Path, line: &str| {
        fs::OpenOptions::new()
            .append(true)
            .open(path)
            .and_then(|mut f| std::io::Write::write_all(&mut f, format!("{line}\n").as_bytes()))
    };
    // As `sed -i` and `os.replace`: a new file in the place of the old one.
    let replace = |path: &Path, line: &str| {
        let new = path.with_extension("tmp");
        fs::write(&new, fs::read_to_string(path)? + line + "\n")
            .and_then(|()| fs::rename(&new, path))
    };
    let by_force = move |path: &Path, line: &str| {
        for (what, mode) in [(path.parent().unwrap(), 0o755), (path, 0o644)] {
            fs::set_permissions(what, fs::Permissions::from_mode(mode))?;
        }
        append(path, line)
    };
    type Writes = Box<dyn Fn(&Path, &str) -> std::io::Result<()> + Send>;
    let programs: [(&str, u64, Writes); 4] = [
        ("tasks/T0001-a.md", 40, Box::new(append)),
        ("tasks/T0002-a.md", 40, Box::new(replace)),
        ("tasks/T0004-a.md", 4000, Box::new(by_force)), // seldom: one who never stops makes the switch refuse
        ("tasks/T0005-a.md", 40, Box::new(append)),
    ];
    let threads: Vec<_> = programs
        .into_iter()
        .map(|(file, every, write)| {
            let (path, written, refused, over) = (
                world.ledger().join(file),
                written.clone(),
                refused.clone(),
                over.clone(),
            );
            std::thread::spawn(move || {
                let mut n = 0;
                while !over.load(Ordering::SeqCst) {
                    n += 1;
                    let words = format!("line {n} of {file}");
                    match write(&path, &format!("- 2026-12-31 10:00 pm: {words}")) {
                        Ok(()) => written.lock().unwrap().push((file.to_owned(), words)),
                        Err(_) => *refused.lock().unwrap() += 1,
                    }
                    let until = Instant::now() + Duration::from_millis(every);
                    while Instant::now() < until && !over.load(Ordering::SeqCst) {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
            })
        })
        .collect();
    std::thread::sleep(Duration::from_millis(300));
    // The table names states, and these do not change.
    let switched = world.service.switch(&table, "next");
    assert!(switched.is_ok(), "{switched:?}");
    std::thread::sleep(Duration::from_millis(4500)); // the one by force writes once more
    world.service.write_the_files().unwrap();
    over.store(true, Ordering::SeqCst);
    threads.into_iter().for_each(|t| t.join().unwrap());
    world.service.write_the_files().unwrap();
    let (told, reader, written) = (world.own_lines(), world.reader(), written.lock().unwrap());
    assert!(*refused.lock().unwrap() > 20 && written.len() > 10);
    let mut foreign = 0;
    for (file, words) in written.iter() {
        let id = &file[6..11];
        let log = reader.item(id, &["log"]).unwrap()["log"].to_string();
        let there = log.contains(&format!("{words}\""));
        foreign += usize::from(!there);
        assert!(
            there || told.contains(file.as_str()),
            "{words} is lost: {told}"
        );
    }
    assert!(foreign > 0, "the one by force was told");
}

/// One who never stops: nothing is switched, and everything is as before.
#[test]
fn a_writer_which_never_stops_is_told() {
    let world = World::new();
    let table = filled(&world);
    let over = Arc::new(AtomicBool::new(false));
    let (path, stop) = (world.ledger().join("README.md"), over.clone());
    let writer = std::thread::spawn(move || {
        let mut n = 0;
        while !stop.load(Ordering::SeqCst) {
            n += 1;
            fs::write(&path, format!("{n}")).unwrap();
            std::thread::sleep(Duration::from_millis(100));
        }
    });
    let refused = world.service.switch(&table, "next").unwrap_err();
    over.store(true, Ordering::SeqCst);
    writer.join().unwrap();
    assert!(refused.message.contains("still change"), "{refused}");
    assert!(world.state().iter().all(|(_, mode, _)| mode & 0o200 != 0));
    assert!(!world.ledger().join("pm/switched").exists());
    let log = Request::Log {
        item: "T0001".into(),
        text: "a".into(),
    };
    assert_eq!(
        world
            .service
            .request(
                &Actor {
                    user: "human".into(),
                    run: None
                },
                &log
            )
            .unwrap_err()
            .error,
        pm_api::Code::Mirror
    );
}

/// After the switch: a merge which changes the README of the ledger, and a fast-forward to a tested tree, leave a clean tree.
#[test]
fn merges_go_through_after_the_switch() {
    let world = World::new();
    let repository = world.repository();
    git(&repository, &["checkout", "-q", "-b", "side"]);
    fs::write(world.ledger().join("README.md"), "New rules.\n").unwrap();
    git(&repository, &["commit", "-qam", "b"]);
    git(&repository, &["checkout", "-q", "main"]);
    // T0003 is not joined: a joined one holds up the commits.
    let commit = git(&repository, &["rev-parse", "next"]);
    world
        .service
        .switch(&filled(&world).replace(&commit, ""), "next")
        .unwrap();
    git(&repository, &["merge", "-q", "--no-edit", "side"]);
    world.human(&Request::Log {
        item: "T0001".into(),
        text: "one".into(),
    });
    world.service.write_the_files().unwrap();
    let made = world.service.commit_the_files().unwrap();
    assert!(made.is_ok(), "{made:?}");
    assert_eq!(git(&repository, &["status", "--porcelain"]), "");
    // The tested tree begins at main with this commit, and has one more.
    let tested = world.folder.path().join("tested");
    git(
        &repository,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "tested",
            tested.to_str().unwrap(),
        ],
    );
    fs::write(tested.join("code.rs"), "x").unwrap();
    git(&tested, &["add", "code.rs"]);
    git(&tested, &["commit", "-qm", "c"]);
    // From the first join until the push nothing is committed: main could not be moved on to the tested tree.
    world.human(&Request::Join {
        issue: "T0003".into(),
        commit,
    });
    world.service.write_the_files().unwrap();
    assert_eq!(
        world.service.commit_the_files().unwrap(),
        Err("T0003 is joined into next and not pushed".to_owned())
    );
    git(&repository, &["merge", "-q", "--ff-only", "tested"]);
    world.human(&Request::SetState {
        item: "T0003".into(),
        to: IssueState::Dropped,
        why: Some("a".into()),
        until: None,
    });
    world.service.write_the_files().unwrap();
    assert!(world.service.commit_the_files().unwrap().is_ok());
    assert_eq!(git(&repository, &["status", "--porcelain"]), "");
    // The mark is in no commit, also where nothing ignores it.
    fs::write(repository.join(".gitignore"), "").unwrap();
    world.human(&Request::Log {
        item: "T0001".into(),
        text: "two".into(),
    });
    world.service.write_the_files().unwrap();
    assert!(world.service.commit_the_files().unwrap().is_ok());
    assert!(world.ledger().join("pm/switched").exists());
    let marks = git(
        &repository,
        &[
            "log",
            "--all",
            "--format=%h",
            "--",
            ".claude/ledger/pm/switched",
        ],
    );
    assert_eq!(marks, "");
}

/// The program itself tells each line which does not fit in a line of its own.
#[test]
fn the_program_says_what_does_not_fit() {
    let World { folder, service } = World::new();
    let table = folder.path().join("table.tsv");
    fs::write(&table, service.switch_table().unwrap()).unwrap();
    drop(service); // it holds the lock
    let done = Command::new(env!("CARGO_BIN_EXE_pm-server"))
        .args(["switch", "--revision", "main"])
        .args(["--from", table.to_str().unwrap()])
        .args(["--db", folder.path().join("pm.db").to_str().unwrap()])
        .args([
            "--repository",
            folder.path().join("repository").to_str().unwrap(),
        ])
        .args(["--pool", folder.path().join("pool").to_str().unwrap()])
        .args(["--spool", folder.path().join("spool").to_str().unwrap()])
        .output()
        .unwrap();
    let said = String::from_utf8(done.stderr).unwrap();
    assert_eq!(done.status.code(), Some(1), "{said}");
    let lines: Vec<_> = said
        .lines()
        .skip_while(|l| !l.contains("does not fit"))
        .collect();
    assert_eq!(
        lines,
        [
            "pm-server: The table does not fit; nothing was changed:",
            "  T0001 design author (todo): who goes on? A member, nobody or old",
            "  T0002 code author (review): who goes on? A member, nobody or old",
            "  T0002 code reviewer (review): who goes on? A member, nobody or old",
        ],
        "{said}"
    );
}

/// Killed at any place of the switch or of the way back: `switch_back` opens the files and lets them rule, and after it
/// everything goes as if nothing had been.
#[test]
fn killed_on_the_way() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    // Whatever stands behind the place is not done, nothing is tidied: as when the program is killed.
    type Task<'s> = &'s dyn Fn(&'static str);
    let killed = |at: &'static str, what: &dyn Fn(Task)| {
        let done = catch_unwind(AssertUnwindSafe(|| {
            what(&|place: &'static str| assert_ne!(place, at, "killed here"))
        }));
        assert!(done.is_err(), "it never came to {at:?}");
    };
    let there = [
        "the mark",
        "some files",
        "all files",
        "the service rules",
        "the first export",
    ];
    let back = ["the files rule", "some files", "all files"];
    for (n, at) in there.into_iter().chain(back).enumerate() {
        let world = World::new();
        let table = filled(&world);
        if n < there.len() {
            killed(at, &|task| {
                drop(world.service.switch_by_tasks(&table, "next", task))
            });
        } else {
            world.service.switch(&table, "next").unwrap();
            killed(at, &|task| drop(world.service.switch_back_by_tasks(task)));
        }
        let mirror = n < 3 || n >= there.len();
        assert!(
            world.ledger().join("pm/switched").exists(),
            "{n} {at}: the mark stands as long as anything is closed"
        );
        assert_eq!(
            world
                .own_lines()
                .contains("a switch was stopped on its way"),
            mirror,
            "{n} {at}"
        );
        assert_eq!(world.service.switch_back().unwrap(), !mirror, "{n} {at}");
        assert!(
            world.state().iter().all(|(_, mode, _)| mode & 0o200 != 0),
            "{n} {at}"
        );
        assert!(!world.ledger().join("pm/switched").exists(), "{n} {at}");
        assert!(!world.own_lines().contains("a switch was stopped"));
        // The files rule, and what is written there is taken; then it can be switched as before.
        let path = world.ledger().join("tasks/T0001-a.md");
        fs::write(
            &path,
            world.read("tasks/T0001-a.md") + "- 2027-01-01 10:00 pm: after it\n",
        )
        .unwrap();
        world.service.follow_the_files(false).unwrap().unwrap();
        assert!(
            world.reader().item("T0001", &["log"]).unwrap()["log"]
                .to_string()
                .contains("after it")
        );
        assert_eq!(
            world.service.switch_back().unwrap_err().message,
            "The files rule already."
        );
        if n < 3 {
            assert_eq!(
                world.service.switch(&table, "next").unwrap().len(),
                2,
                "{n} {at}"
            );
        }
    }
}

/// One user as the author of the design and of the code of an issue is refused, whichever of the two is of the past: the lines of
/// the past count also when they stand below.
#[test]
fn the_past_counts_whatever_line_it_is_in() {
    for (issue, past, now, user) in [
        (
            "T0002",
            "design author ",
            "code author  review",
            "runtime-a",
        ),
        (
            "T0006",
            "code author ",
            "design author  returned",
            "designer-a",
        ),
    ] {
        let world = World::new();
        // The code of T0006 was handed over, and its review sent it back to the design.
        fs::write(
            world.ledger().join("tasks/T0006-a.md"),
            ISSUE.replace("{id}", "T0006").replace("{state}", "doing"),
        )
        .unwrap();
        let mut gates = world.read("gates.tsv");
        for (n, (verb, key, who)) in [
            ("submit", "study", "x"),
            ("pass", "study", "y"),
            ("submit", "design", "x"),
            ("pass", "design", "y"),
            ("submit", "code", "z"),
        ]
        .iter()
        .enumerate()
        {
            gates += &gate("T0006", 10 + n as i64, verb, key, who);
        }
        gates += "2026-12-30 10:20	T0006	return	code	y	words	design
";
        fs::write(world.ledger().join("gates.tsv"), gates).unwrap();
        let all = [
            ("T0001 design author  todo".to_owned(), "nobody"),
            (format!("{issue} {past}"), user),
            (format!("{issue} {now}"), user),
            ("T0002 code author  review".to_owned(), "nobody"),
            ("T0002 code reviewer  review".to_owned(), "nobody"),
            ("T0006 design author  returned".to_owned(), "nobody"),
        ];
        let all: Vec<_> = all
            .iter()
            .map(|(line, user)| (line.as_str(), *user, ""))
            .collect();
        let refused = world
            .service
            .switch(&world.table(&all), "next")
            .unwrap_err();
        assert_eq!(refused.details.len(), 1, "{refused:?}");
        assert!(
            refused.details[0].starts_with(&format!("{issue}-"))
                && refused.details[0].contains("needs another author"),
            "{:?}",
            refused.details
        );
    }
}

/// What only the lines of the PM say of a delivery under way stands in the rows after the switch, so that it goes on there.
#[test]
fn a_delivery_goes_on_where_the_pm_said_it_is() {
    let world = World::new();
    let ledger = world.ledger();
    let mut gates = world.read("gates.tsv");
    gates += &gate("B309", 20, "submit", "itdesign", "integration-designer");
    gates += &gate("B309", 21, "pass", "itdesign", "design-reviewer");
    gates += &gate("B310", 22, "submit", "itdesign", "integration-designer");
    fs::write(ledger.join("gates.tsv"), gates).unwrap();
    fs::create_dir_all(ledger.join("it")).unwrap();
    let lines = [
        "10:05 itdesign back integration-designer",
        "10:30 merge done merge-tester 1a2b3c4",
        "10:40 docscheck begun docs-writer",
        "10:50 it begun merge-tester",
    ];
    let lines = lines.map(|l| format!("- 2026-12-30 {l}\n")).concat();
    fs::write(ledger.join("it/B309.md"), format!("## Tasks\n\n{lines}")).unwrap();
    world.service.switch(&filled(&world), "next").unwrap();
    let states = |id: &str| -> Vec<String> {
        let item = world.reader().item(id, &["tasks"]).unwrap();
        let tasks = item["tasks"].as_array().unwrap();
        let state = |t: &serde_json::Value| t["state"].as_str().unwrap().to_owned();
        tasks.iter().map(state).collect()
    };
    assert_eq!(states("B309"), ["done", "done", "doing", "doing", "todo"]);
    assert_eq!(states("B310"), ["review", "todo", "todo", "todo", "todo"]);
}

/// Else one agent could review its own work under two names.
#[test]
fn one_agent_is_one_member_in_the_table() {
    let world = World::new();
    let agent = "a5cee3df765e500a6";
    let gates = world.read("gates.tsv").replace("runtime-engineer", agent);
    fs::write(world.ledger().join("gates.tsv"), gates).unwrap();
    let commit = git(&world.repository(), &["rev-parse", "main"]);
    let table = |code: &str| {
        let (study, unit) = (
            "study author a5cee3df765e500a6@",
            "code author a5cee3df765e500a6@",
        );
        world.table(&[
            (&format!("T0001 {study}"), "study-a", ""),
            (&format!("T0003 {unit}"), code, ""),
            ("T0001 design author  todo", "nobody", ""),
            ("T0002 code author  review", "nobody", ""),
            ("T0002 code reviewer  review", "nobody", ""),
            ("T0003 ", "", &commit),
        ])
    };
    let refused = world
        .service
        .switch(&table("runtime-a"), "next")
        .unwrap_err();
    let words = format!(
        "T0001-1 author and T0003-3 author: the agent {agent} is one member, not study-a and runtime-a"
    );
    assert_eq!(refused.details, [words]);
}

//! The board, the backlog and an issue from the files of the ledger (DESIGN.md, 7.6 and 11.1).

mod support;

use pm_api::Request;
use pm_api::board::{Backlog, Board, Category, Issue, IssueRow, Need, Source};
use pm_core::board::{Around, Epics};
use pm_core::{Agents, BacklogQuestion, BoardQuestion, Config, Places, Store};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::Ordering;
use support::*;

const EPICS: &str = "[[epic]]\nid = \"mf\"\nlabel = \"Micro Focus\"\n\n[issues]\nT0001 = \"mf\"\n";
const STUDY: [&str; 2] = [
    "10:00 T0001 submit study task-investigator s",
    "10:10 T0001 pass study feasibility-checker s",
];
const DESIGN: [&str; 2] = [
    "10:20 T0001 submit design internal-designer s",
    "10:30 T0001 pass design design-reviewer s",
];
const CODE: &str = "11:00 T0001 submit code runtime-engineer s";

/// A ledger of these files, followed by a service. It is 15:00.
struct World {
    test: Test,
    agents: Agents,
    epics: Epics,
    ledger: PathBuf,
    repository: PathBuf,
}

fn file(id: &str, head: &str) -> (String, String) {
    let text = format!(
        "---\nid: {id}\ntitle: Title of {id}\nshort: 标题 {id}\n{head}depends: []\nclaims: []\n---\n\n## Brief\n\nDo it.\n"
    );
    (format!("tasks/{id}-a.md"), text)
}

fn git(repository: &Path, words: &[&str]) {
    let who = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
    let mut git = Command::new("git");
    git.arg("-C").arg(repository).args(who).args(words);
    assert!(git.status().unwrap().success(), "{words:?}");
}

/// `10:20` of the day as UTC seconds, and as a transcript writes it.
fn at(test: &Test, local: &str) -> (i64, String) {
    let reader = test.store.reader().unwrap();
    let sql = "SELECT unixepoch('2026-12-31 ' || ?1, 'utc'), strftime('%Y-%m-%dT%H:%M:%S.000Z', '2026-12-31 ' || ?1, 'utc')";
    let row = |r: &rusqlite::Row| Ok((r.get(0)?, r.get(1)?));
    reader.connection().query_row(sql, [local], row).unwrap()
}

impl World {
    fn new(files: &[(String, String)], gates: &[&str]) -> World {
        let mut test = Test::new();
        let repository = test.folder.path().join("repository");
        let ledger = repository.join(".claude/ledger");
        for folder in ["tasks/done", "selfcheck", "it"] {
            std::fs::create_dir_all(ledger.join(folder)).unwrap();
        }
        for (path, text) in files {
            std::fs::write(ledger.join(path), text).unwrap();
        }
        let line = |l: &&str| format!("2026-12-31 {}\n", l.replace(' ', "\t").replace('_', " "));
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
            std::fs::write(ledger.join(name), text).unwrap();
        }
        git(&repository, &["init", "-q", "-b", "main"]);
        git(&repository, &["add", "-A"]);
        git(&repository, &["commit", "-qm", "a"]);
        let agents = Agents(test.folder.path().join("projects"));
        test.now.store(at(&test, "15:00").0, Ordering::SeqCst);
        let clock = test.now.clone();
        let config = Config {
            places: Places {
                files: Default::default(),
                ledger: ledger.clone(),
                repository: repository.clone(),
                programs: test.folder.path().join("checks"),
            },
            agents: agents.clone(),
        };
        let clock = Box::new(move || clock.load(Ordering::SeqCst));
        test.store = Store::open_with_clock(&test.path, clock)
            .unwrap()
            .with(config);
        test.store.mirror().unwrap().unwrap();
        World {
            test,
            agents,
            epics: Epics::parse(EPICS).unwrap(),
            ledger,
            repository,
        }
    }

    fn around(&self) -> Around<'_> {
        Around {
            agents: &self.agents,
            epics: &self.epics,
            workflow_fault: None,
            roles_fault: None,
            ledger: &self.ledger,
            repository: &self.repository,
            tests: Default::default(),
            now: self.test.now.load(Ordering::SeqCst),
        }
    }

    /// `role description begun last-write`, `_` for a space in the description; `!` before the role: it has ended.
    fn agent(&self, words: &str) {
        let words: Vec<_> = words.split(' ').collect();
        let [role, description, begun, seen] = words.as_slice() else {
            panic!("{words:?}");
        };
        let folder = "-home-demo-Workspaces-koopa-rs/s1/subagents";
        let folder = self.agents.0.join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        let name = format!("agent-{}", description.replace('_', "-"));
        // What was handed to it from before has older times.
        let before = json!({ "type": "attachment", "timestamp": "2026-12-01T00:00:00.000Z" });
        let brief = json!({ "type": "user", "timestamp": at(&self.test, begun).1 });
        let path = folder.join(format!("{name}.jsonl"));
        std::fs::write(&path, format!("{before}\n{brief}\n")).unwrap();
        let mut meta = json!({ "agentType": role.trim_start_matches('!'), "description": description.replace('_', " ") });
        if role.starts_with('!') {
            meta["finished"] = json!(true);
        }
        std::fs::write(folder.join(format!("{name}.meta.json")), meta.to_string()).unwrap();
        let seen = std::time::Duration::from_secs(at(&self.test, seen).0 as u64);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(std::time::UNIX_EPOCH + seen).unwrap();
    }

    fn board(&self, asked: Value) -> Board {
        let asked: BoardQuestion = from(asked);
        let reader = self.test.store.reader().unwrap();
        reader.board(&asked, &self.around()).unwrap()
    }

    fn backlog(&self, asked: Value) -> Backlog {
        let asked: BacklogQuestion = from(asked);
        let reader = self.test.store.reader().unwrap();
        reader.backlog(&asked, &self.around()).unwrap()
    }

    fn issue(&self, id: &str) -> Issue {
        let reader = self.test.store.reader().unwrap();
        reader.issue(id, &self.around()).unwrap()
    }

    /// `doing: done doing* todo todo | file_behind`, `*`: somebody is at it.
    fn states(&self, id: &str) -> String {
        let issue = self.issue(id);
        let mut words = format!("{}:", issue.state);
        for task in &issue.tasks {
            let held = if task.row.holder.is_some() { "*" } else { "" };
            words.push_str(&format!(" {}{held}", task.row.state));
        }
        for notice in &issue.notices {
            let code = json!(notice.code);
            let code = code.as_str().unwrap();
            if !["no_epic", "not_recorded"].contains(&code) {
                words.push_str(&format!(" | {code}"));
            }
        }
        words
    }
}

struct Case {
    name: &'static str,
    /// The state in the file of T0001; that of T0002 is `doing`.
    file: &'static str,
    gates: Vec<&'static str>,
    agents: &'static [&'static str],
    wanted: &'static str,
}

fn cases() -> Vec<Case> {
    let both = || [STUDY, DESIGN].concat();
    let and = |more: &[&'static str]| [both().as_slice(), more].concat();
    let case = |name, file, gates, agents, wanted| Case {
        name,
        file,
        gates,
        agents,
        wanted,
    };
    vec![
        case("nothing", "todo", vec![], &[], "todo: todo todo todo todo"),
        case("passed", "doing", both(), &[], "doing: done done todo todo"),
        case(
            "handed over",
            "doing",
            and(&[CODE]),
            &[],
            "doing: done done review todo",
        ),
        case(
            "returned",
            "doing",
            and(&[CODE, "11:10 T0001 return code rules-reviewer s"]),
            &[],
            "doing: done done doing todo",
        ),
        case(
            "returned to the design",
            "doing",
            and(&[CODE, "11:10 T0001 return code rules-reviewer s design"]),
            &[],
            "doing: done doing todo todo",
        ),
        case(
            "a small one has no study",
            "doing",
            vec!["10:00 T0001 submit design internal-designer small:_a"],
            &[],
            "doing: dropped review todo todo",
        ),
        case(
            "the file is behind",
            "todo",
            both(),
            &[],
            "doing: done done todo todo | file_behind",
        ),
        case(
            "the file is ahead",
            "merge-queue",
            both(),
            &[],
            "doing: done done todo todo | file_ahead",
        ),
        case(
            "in work, and nobody knows at what",
            "running",
            vec![],
            &[],
            "todo: todo todo todo todo | no_task_begun",
        ),
        // What agents begin.
        case(
            "one at work",
            "todo",
            both(),
            &["runtime-engineer Code_T0001 11:00 14:50"],
            "doing: done done doing* todo | file_behind",
        ),
        case(
            "quiet for an hour and a half",
            "doing",
            both(),
            &["runtime-engineer Code_T0001 11:00 13:30"],
            "doing: done done doing* todo",
        ),
        case(
            "silent for two hours, and the file says todo",
            "todo",
            both(),
            &["runtime-engineer Code_T0001 11:00 13:00"],
            "doing: done done todo todo | file_behind",
        ),
        case(
            "ended, and the file says todo",
            "todo",
            vec![],
            &["!task-investigator Study_T0001 11:00 14:50"],
            "todo: todo todo todo todo",
        ),
        case(
            "ended, and the file says that it is in work",
            "doing",
            both(),
            &["!runtime-engineer Code_T0001 11:00 14:50"],
            "doing: done done doing todo",
        ),
        case(
            "ended before the last line",
            "doing",
            both(),
            &["!runtime-engineer Code_T0001 09:00 10:15"],
            "doing: done done todo todo",
        ),
        case(
            "begun by one which ended, and paused by the PM",
            "blocked",
            both(),
            &["!runtime-engineer Code_T0001 11:00 14:50"],
            "doing: done done doing todo",
        ),
        case(
            "it waits for the merge, and there is no line of it",
            "ready-to-merge",
            vec![],
            &[],
            "done: done done done done | no_pass",
        ),
        case(
            "it waits for the merge, and nothing of it was passed",
            "merge-queue",
            vec![STUDY[0], "10:05 T0001 return study feasibility-checker s"],
            &[],
            "done: done done done done | no_pass",
        ),
        case(
            "the file waits for the merge",
            "ready-to-merge",
            both(),
            &["runtime-engineer Code_T0001 11:00 14:50"],
            "doing: done done todo todo | file_ahead",
        ),
        case(
            "who judged the study writes designs too",
            "doing",
            STUDY.to_vec(),
            &["feasibility-checker Check_T0001 10:05 14:50"],
            "doing: done todo todo todo",
        ),
        case(
            "and writes this one",
            "doing",
            STUDY.to_vec(),
            &["feasibility-checker Design_T0001 10:40 14:50"],
            "doing: done doing* todo todo",
        ),
        case(
            "a role which writes nothing here",
            "doing",
            STUDY.to_vec(),
            &["rules-reviewer Read_T0001 10:40 14:50"],
            "doing: done todo todo todo",
        ),
        case(
            "code before the study",
            "todo",
            vec![],
            &["runtime-engineer Code_T0001 11:00 14:50"],
            "doing: todo todo doing* todo | out_of_order | file_behind",
        ),
        case(
            "the second of two",
            "todo",
            both(),
            &["runtime-engineer Code_T0002_then_T0001 11:00 14:50"],
            "doing: done done todo todo | file_behind",
        ),
        case(
            "the second of two, and the file says that it is in work",
            "doing",
            both(),
            &["runtime-engineer Code_T0002_then_T0001 11:00 14:50"],
            "doing: done done doing* todo",
        ),
        case(
            "the second of two, and the first is handed over",
            "todo",
            and(&["12:00 T0002 submit code runtime-engineer s"]),
            &["runtime-engineer Code_T0002_then_T0001 11:00 14:50"],
            "doing: done done doing* todo | file_behind",
        ),
        case(
            "what another role handed over of the first does not count",
            "todo",
            and(&["11:00 T0002 submit design internal-designer s"]),
            &["runtime-engineer Code_T0002_then_T0001 11:00 14:50"],
            "doing: done done todo todo | file_behind",
        ),
        case(
            "the first came back, and the second goes on with its test",
            "todo",
            and(&[
                "12:00 T0002 submit code runtime-engineer s",
                "12:01 T0001 submit code runtime-engineer s",
                "12:10 T0002 return code rules-reviewer s",
                "12:11 T0001 pass code rules-reviewer s",
            ]),
            &["runtime-engineer Code_T0002_then_T0001 11:00 14:50"],
            "doing: done done done doing* | file_behind",
        ),
        case(
            "in review the reviewer holds it",
            "doing",
            and(&[CODE]),
            &[
                "runtime-engineer Code_T0001 10:40 14:50",
                "rules-reviewer Review_T0001 11:10 14:55",
            ],
            "doing: done done review* todo",
        ),
    ]
}

/// The tables of DESIGN.md, 11.1: gate lines, agents and the word of the file, and what the tasks are then.
#[test]
fn the_state_of_each_task() {
    for case in cases() {
        let files = [
            file("T0001", &format!("state: {}\n", case.file)),
            file("T0002", "state: doing\n"),
        ];
        let world = World::new(&files, &case.gates);
        case.agents.iter().for_each(|a| world.agent(a));
        assert_eq!(world.states("T0001"), case.wanted, "{}", case.name);
    }
}

/// Not only issues of the type software: whose work a task is stands in the type of its issue.
#[test]
fn issues_of_other_types() {
    for (kind, phases, agent, wanted) in [
        (
            "docs",
            "[research, write, review]",
            "docs-writer Write_T0001 11:00 14:50",
            "doing: todo doing* todo | out_of_order | file_behind",
        ),
        (
            "docs",
            "[research, write, review]",
            "manual-researcher Look_up_T0001 11:00 14:50",
            "doing: doing* todo todo | file_behind",
        ),
        (
            "ops",
            "[plan, do, verify]",
            "ec2-runner Plan_T0001 11:00 14:50",
            "doing: doing* todo todo | file_behind",
        ),
        (
            "tool",
            "[design, code, test]",
            "general-purpose Write_T0001 11:00 14:50",
            "doing: doing* todo todo | file_behind",
        ),
    ] {
        let head = format!("state: todo\nkind: {kind}\nphases: {phases}\n");
        let mut world = World::new(&[file("T0009", "state: todo\n")], &[]);
        for text in [OPS, include_str!("../../templates/tool.toml")] {
            let load = Request::LoadTemplate { text: text.into() };
            world.test.done("server", load);
        }
        let (path, text) = file("T0001", &head);
        std::fs::write(world.ledger.join(path), text).unwrap();
        world.test.store.mirror().unwrap();
        world.agent(agent);
        assert_eq!(world.states("T0001"), wanted, "{kind} {agent}");
        assert_eq!(world.issue("T0001").r#type, kind);
    }
}

/// What the files have and nobody can read stands at the head of each answer, and takes nothing away.
#[test]
fn what_cannot_be_read_is_told() {
    let files = [
        file("T0001", "state: paused\n"),
        ("tasks/T0002-a.md".into(), "no head\n".into()),
    ];
    let more = [
        "11:00 T0001 submit reveiw runtime-engineer s",
        "11:05 T0007 submit study task-investigator s",
    ];
    let world = World::new(&files, &[STUDY.as_slice(), &more].concat());
    let board = world.board(json!({}));
    let told: Vec<_> = board
        .head
        .notices
        .iter()
        .map(|n| (n.item.as_str(), n.text.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            ("T0001", "文件里的状态 paused 没有人认识，先按待办算"),
            ("T0002", "tasks/T0002-a.md 读不出来：没有 id 或 state"),
            (
                "T0001",
                "gates.tsv 里有一行看不懂：2026-12-31 11:00 T0001 submit reveiw runtime-engineer s"
            ),
            ("T0007", "gates.tsv 写到 T0007，没有这个事项"),
            ("T0001", "文件写着待办，Study已经开始"),
        ]
    );
    let cards: Vec<_> = board.cards.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(cards, ["T0001-2", "T0001-1"]);
    assert_eq!(world.issue("T0001").file_state, "paused");
}

/// 未推送: it stays to be seen until the push, however long that takes.
#[test]
fn what_waits_for_its_push_stays() {
    let more = [
        CODE,
        "11:10 T0001 pass code rules-reviewer s",
        "11:20 T0001 submit unit runtime-engineer s",
        "11:30 T0001 pass unit test-reviewer s",
    ];
    let gates = [STUDY.as_slice(), &DESIGN, &more].concat();
    for (state, code) in [("ready-to-merge", ""), ("blocked", " | file_behind")] {
        let world = World::new(&[file("T0001", &format!("state: {state}\n"))], &gates);
        assert_eq!(
            world.states("T0001"),
            format!("done: done done done done{code}")
        );
        world.test.later(3 * 24 * 3600);
        let board = world.board(json!({}));
        assert_eq!(board.head.not_pushed, 1);
        let cards: Vec<_> = board.cards.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(cards, ["T0001-4"], "the last one stands for all");
        assert_eq!(board.cards[0].flag.is_some(), state == "blocked");
        let lanes = world.board(json!({ "show": "issues" })).cards;
        assert_eq!((lanes.len(), lanes[0].not_pushed), (1, true));
        let backlog = world.backlog(json!({}));
        assert_eq!((backlog.head.not_pushed, backlog.backlog.count), (1, 0));
        assert_eq!(ids(&backlog.backlog.not_pushed), ["T0001"]);
    }
}

#[test]
fn who_is_at_it_and_since_when() {
    let files = [file("T0001", "state: doing\n")];
    let world = World::new(&files, &[STUDY, DESIGN].concat());
    world.agent("general-purpose Look_at_T0001 10:45 14:55");
    world.agent("runtime-engineer Code_T0001 11:00 14:20");
    let board = world.board(json!({}));
    let card = board.cards.iter().find(|c| c.id == "T0001-3").unwrap();
    let holder = card.holder.as_ref().unwrap();
    assert_eq!(
        (holder.role_label.as_str(), holder.agent.as_deref()),
        ("运行时工程师", Some("Code-T0001"))
    );
    // Quiet for more than half an hour; begun with its brief, not with what was handed to it.
    assert!(!holder.alive);
    assert_eq!(holder.seen, Some(at(&world.test, "14:20").0));
    assert_eq!(card.since, Some(at(&world.test, "11:00").0));
    assert_eq!(card.source, Source::Agent);
}

#[test]
fn an_issue_which_is_done_and_not_pushed() {
    let more = [
        CODE,
        "11:10 T0001 pass code rules-reviewer s",
        "11:20 T0001 submit unit runtime-engineer s",
        "11:30 T0001 pass unit test-reviewer s",
    ];
    let gates = [STUDY.as_slice(), &DESIGN, &more].concat();
    let files = [file("T0001", "state: ready-to-merge\nbatch: 309\n")];
    let mut world = World::new(&files, &gates);
    let of = |world: &World| {
        let issue = world.issue("T0001");
        (issue.state, issue.not_pushed, issue.file_state)
    };
    let word = "ready-to-merge".to_owned();
    assert_eq!(of(&world), ("done".into(), true, word.clone()));
    assert_eq!(world.issue("T0001").delivery.as_deref(), Some("B309"));
    assert_eq!(world.states("T0001"), "done: done done done done");
    // One line of the workflow decides what it is until the push.
    let later = WORKFLOW.replace("done_before_push = true", "done_before_push = false");
    world
        .test
        .done("server", Request::LoadTemplate { text: OPS.into() });
    let load = Request::LoadWorkflow { text: later };
    world.test.done("server", load);
    assert_eq!(of(&world), ("doing".into(), true, word));
    assert_eq!(world.board(json!({})).head.workflow, 1);
}

#[test]
fn a_blocked_issue_shows_it_on_its_open_tasks() {
    let log = "- 2026-12-30 09:00 pm: blocked: which page holds?\n- 2026-12-30 09:10 pm: moved to another worktree\n";
    for (more, log, reason) in [
        ("wait_reason: \"等一台打印机\"\n", log, Some("等一台打印机")),
        ("", log, Some("which page holds?")),
        ("", "- 2026-12-30 09:10 pm: moved\n", None),
    ] {
        let (path, text) = file("T0001", &format!("state: blocked\n{more}"));
        let text = text.replace("depends: []", "depends: [T0002]");
        let files = [
            (path, format!("{text}\n## Log\n\n{log}")),
            file("T0002", "state: todo\n"),
        ];
        let world = World::new(&files, &STUDY);
        let issue = world.issue("T0001");
        let flag = issue.flag.unwrap();
        assert_eq!(flag.reason.as_deref(), reason);
        let waits: Vec<_> = flag.r#for.iter().map(|w| w.item.as_deref()).collect();
        assert_eq!(waits, [Some("T0002")]);
        let of: Vec<_> = issue.tasks.iter().map(|t| t.row.flag.is_some()).collect();
        assert_eq!(of, [false, true, true, true], "not on what is done");
        assert!(issue.tasks[1].row.flag.as_ref().unwrap().of_issue);
        let board = world.board(json!({}));
        let card = board.cards.iter().find(|c| c.id == "T0001-2").unwrap();
        let shown = card.flag.as_ref().unwrap().reason.as_deref();
        assert_eq!(shown, reason);
    }
}

/// Which cards stand on the board, and what is only counted.
#[test]
fn what_stands_on_the_board() {
    let over = file("T0003", "state: merged\n").1;
    let files = [
        file("T0001", "state: doing\npriority: high\nestimate_h: 3\n"),
        file("T0002", "state: todo\npriority: low\n"),
        ("tasks/done/T0003-a.md".into(), over),
    ];
    let world = World::new(&files, &STUDY);
    let cards = |asked: Value| -> Vec<String> {
        let board = world.board(asked);
        board.cards.into_iter().map(|c| c.id).collect()
    };
    // Of an issue which was begun the first which can be begun; nothing of one which was not.
    let board = world.board(json!({}));
    assert_eq!(cards(json!({})), ["T0001-2", "T0001-1"]);
    let columns: Vec<_> = board
        .columns
        .iter()
        .map(|c| (c.label.as_str(), c.count, c.waiting_behind))
        .collect();
    assert_eq!(
        columns,
        [
            ("待办", 1, 2),
            ("进行中", 0, 0),
            ("评审中", 0, 0),
            ("完成", 1, 0)
        ]
    );
    assert_eq!(board.scope.waiting, 1);
    let codes = |b: &Board| {
        b.head
            .notices
            .iter()
            .map(|n| n.item.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(codes(&board), ["T0002"], "it has no epic");
    assert_eq!(cards(json!({ "all_tasks": 1 })).len(), 8);

    let board = world.board(json!({ "show": "issues" }));
    let lanes: Vec<_> = board
        .cards
        .iter()
        .map(|c| (c.id.as_str(), c.column, c.tasks.len()))
        .collect();
    assert_eq!(
        (lanes, board.scope.waiting),
        (vec![("T0001", 2, 4), ("T0003", 4, 0)], 1)
    );
    assert_eq!(board.cards[0].epic.as_ref().unwrap().label, "Micro Focus");
    let why = "没有进行中的 Sprint：显示已开始的事项，另有 1 个还没有开始";
    assert_eq!(board.scope.why.as_deref(), Some(why));
    // What is asked for.
    assert_eq!(cards(json!({ "kind": "study" })), ["T0001-1"]);
    assert_eq!(cards(json!({ "priority": "low", "all_tasks": 1 })).len(), 4);
    for nothing in [
        json!({ "type": "docs" }),
        json!({ "holder": "java-engineer" }),
    ] {
        assert_eq!(cards(nothing), Vec::<String>::new());
    }
    // One column, and what comes after a card of it.
    let all = world.board(json!({ "all_tasks": 1, "column": 1 }));
    assert_eq!((all.cards.len(), all.columns[3].more), (7, 1));
    let after = json!({ "all_tasks": 1, "column": 1, "after": all.cards[4].id });
    assert_eq!(world.board(after).cards, all.cards[5..]);
    let reader = world.test.store.reader().unwrap();
    let gone: BoardQuestion = from(json!({ "column": 1, "after": "T0001-9" }));
    let refused = reader.board(&gone, &world.around()).unwrap_err();
    assert_eq!(
        refused.message,
        "T0001-9 is not in this list any more: ask for it from the beginning."
    );
    let wrong: BoardQuestion = from(json!({ "show": "lanes" }));
    let refused = reader.board(&wrong, &world.around()).unwrap_err();
    assert_eq!(refused.message, "show=lanes is not known: tasks or issues.");
}

#[test]
fn a_delivery_is_an_issue() {
    let files = [
        file("T0001", "state: merge-queue\nbatch: 309\n"),
        file("T0002", "state: todo\nbatch: 309\n"),
        file("T0003", "state: todo\nbatch: 310\n"),
    ];
    let gates = [
        "10:00 B310 submit itdesign integration-designer s",
        "10:10 B310 pass itdesign design-reviewer s",
    ];
    let world = World::new(&files, &gates);
    let nothing = "doing: todo todo todo todo todo".replace("doing", "todo");
    assert_eq!(world.states("B309"), nothing);
    // Also the second one which is under way, of which the import has no row.
    assert_eq!(world.states("B310"), "doing: done todo todo todo todo");
    assert_eq!(world.issue("B310").tasks[0].events.len(), 2);
    let lines = [
        "11:00 merge done merge-tester 1a2b3c4",
        "11:10 it begun merge-tester",
        "11:20 docscheck back docs-writer",
        "09:00 itdesign begun integration-designer",
        "25:00 it done merge-tester",
    ];
    let lines: String = lines
        .iter()
        .map(|l| format!("- 2026-12-31 {l}\n"))
        .collect();
    let path = world.ledger.join("it/B310.md");
    std::fs::write(path, format!("## Tasks\n{lines}- so far\n")).unwrap();
    assert_eq!(
        world.states("B310"),
        "doing: done done doing doing todo | unknown_kind | unknown_kind"
    );
    let issue = world.issue("B310");
    assert_eq!(
        (issue.title.as_str(), issue.r#type.as_str()),
        ("交付 310", "delivery")
    );
    let kinds: Vec<_> = issue
        .tasks
        .iter()
        .map(|t| t.row.kind.label.as_str())
        .collect();
    assert_eq!(kinds, ["集成用例", "合并", "集成测试", "文档检查", "推送"]);
    // The branch is there, and main has not all of it.
    git(&world.repository, &["branch", "batch309"]);
    assert_eq!(world.states("B309"), nothing, "main has it");
    git(&world.repository, &["checkout", "-q", "batch309"]);
    git(&world.repository, &["commit", "-qm", "b", "--allow-empty"]);
    git(&world.repository, &["checkout", "-q", "main"]);
    assert_eq!(world.states("B309"), "doing: todo doing todo todo todo");

    let links = |id: &str| -> Vec<String> {
        let one = |l: &pm_api::board::IssueLink| {
            let planned = if l.planned { " planned" } else { "" };
            format!("{} {}{planned}", l.label, l.issue)
        };
        world.issue(id).links.iter().map(one).collect()
    };
    assert_eq!(links("B309"), ["包含 T0001", "包含 T0002 planned"]);
    assert_eq!(links("T0002"), ["包含于 B309 planned"]);
    let board = world.board(json!({}));
    assert!(board.cards.iter().any(|c| c.id == "B310-3"));
    // In the backlog as any issue.
    let backlog = world.backlog(json!({}));
    let all = ids(&backlog.backlog.issues);
    assert!(all.contains(&"B309") && all.contains(&"B310"), "{all:?}");
}

fn ids(rows: &[IssueRow]) -> Vec<&str> {
    rows.iter().map(|i| i.id.as_str()).collect()
}

#[test]
fn the_backlog() {
    let files = [
        file("T0001", "state: todo\nestimate_h: 2\n"),
        file("T0002", "state: doing\n"),
        file("T0003", "state: todo\nestimate_h: 4\n"),
    ];
    let gates = ["10:00 T0002 submit study task-investigator s"];
    let mut world = World::new(&files, &gates);
    let found = world.backlog(json!({}));
    // What was begun stands first.
    assert_eq!(ids(&found.backlog.issues), ["T0002", "T0001", "T0003"]);
    assert_eq!((found.backlog.count, found.backlog.after), (3, None));
    // Before the first sprint nothing is running.
    let days = |b: &Backlog| -> Vec<String> {
        let one = |s: &pm_api::board::Sprint| format!("{} {} {}", s.id, s.state, s.exists);
        b.sprints.iter().map(one).collect()
    };
    assert_eq!(
        days(&world.backlog(json!({}))),
        ["2027-01-01 next false", "2027-01-02 planned false"]
    );
    let found = world.backlog(json!({ "q": "标题 t0003" }));
    assert_eq!(ids(&found.backlog.issues), ["T0003"]);
    let found = world.backlog(json!({ "after": "T0002" }));
    assert_eq!(ids(&found.backlog.issues), ["T0001", "T0003"]);

    // In a sprint an issue stands there and not in the backlog.
    let path = world.ledger.join("tasks/T0003-a.md");
    let text = std::fs::read_to_string(&path).unwrap();
    let text = text.replace("depends", "sprint: 2027-01-01\ndepends");
    std::fs::write(&path, text).unwrap();
    world.test.store.mirror().unwrap();
    let found = world.backlog(json!({}));
    assert_eq!(ids(&found.backlog.issues), ["T0002", "T0001"]);
    let next = &found.sprints[0];
    assert_eq!((next.id.as_str(), next.exists), ("2027-01-01", true));
    assert_eq!(ids(&next.issues), ["T0003"]);
    assert_eq!((next.hours, next.done), (4.0, 0));
    // The day of the first sprint has come, and then the next one.
    world.test.later(24 * 3600);
    assert_eq!(
        days(&world.backlog(json!({}))),
        ["2027-01-01 running true", "2027-01-02 next false"]
    );
}

#[test]
fn one_issue_with_its_events_and_what_can_be_done() {
    let gates = [
        "10:00 T0001 submit study task-investigator a_study",
        "10:05 T0001 return study feasibility-checker row_3",
        "10:10 T0001 submit study task-investigator again",
        "10:20 T0001 pass study feasibility-checker all",
    ];
    let (path, text) = file("T0001", "state: doing\nbranch: t0001\n");
    let time = "\n## Time\n\n- 2026-12-31 09:30 → 10:00 task-investigator (study, 30 min)\n- 2026-12-31 11:00 → 11:15 pm\n";
    let world = World::new(&[(path, text + time)], &gates);
    let issue = world.issue("T0001");
    assert_eq!(issue.title, "标题 T0001");
    assert_eq!(issue.long_title.as_deref(), Some("Title of T0001"));
    assert_eq!(issue.branch.as_deref(), Some("t0001"));
    assert_eq!(issue.sections[0].name, "Brief");
    assert_eq!(issue.worked_h, Some(0.75));
    let study = &issue.tasks[0];
    assert_eq!((study.row.returned, study.row.source), (1, Source::Gates));
    assert_eq!(study.row.category, Category::Done);
    assert_eq!(study.worked_h, Some(0.5));
    assert_eq!(issue.tasks[1].worked_h, None);
    let by = study.row.handed_over_by.as_ref().unwrap();
    assert_eq!(by.label, "调查员");
    let events: Vec<_> = study
        .events
        .iter()
        .map(|e| (e.verb.as_str(), e.round, e.text.as_str()))
        .collect();
    assert_eq!(
        events,
        [
            ("submit", Some(1), "a study"),
            ("return", Some(1), "row 3"),
            ("submit", Some(2), "again"),
            ("pass", Some(2), "all"),
        ]
    );
    assert_eq!(study.events[1].by.as_deref(), Some("feasibility-checker"));
    // Nothing is changed while the files rule.
    let design = &issue.tasks[1].transitions;
    let of: Vec<_> = design.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(of, ["start", "leave_out"]);
    assert!(design.iter().all(|t| t.refused == Some(Need::Mirror)));
    let reader = world.test.store.reader().unwrap();
    let refused = reader.issue("T0009", &world.around()).unwrap_err();
    assert_eq!(refused.message, "There is no issue T0009.");
}

#[test]
fn the_labels_and_the_file_in_force() {
    let world = World::new(&[file("T0001", "state: todo\n")], &[]);
    let reader = world.test.store.reader().unwrap();
    let answer = reader.workflow(&world.around()).unwrap();
    assert_eq!(answer.head.workflow, 0, "that of the program");
    let columns: Vec<_> = answer.columns.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(columns, ["待办", "进行中", "评审中", "完成"]);
    assert_eq!(answer.text, WORKFLOW);
    let of = |id: &str| answer.kinds.iter().find(|k| k.id == id).unwrap();
    assert_eq!(of("push").label, "推送");
    let left_out = answer.states.iter().find(|s| s.id == "dropped").unwrap();
    assert_eq!((left_out.column, left_out.category), (None, Category::Out));
    assert!(answer.roles.iter().any(|r| r.label == "用户"));
    assert_eq!(answer.workflows.len(), 4);
}

#[test]
fn an_epic_which_is_none() {
    let wrong = EPICS.replace("T0001 = \"mf\"", "T0001 = \"mx\"");
    assert_eq!(
        Epics::parse(&wrong).unwrap_err().message,
        "epics.toml: T0001 names mx, which is no epic."
    );
}

/// The word of the PM in a file without a pass counts after the switch as before it: at the end of a sprint, and for a push.
#[test]
fn the_word_of_the_pm_holds_when_this_service_rules() {
    let mut world = World::new(&[file("T0001", "state: merge-queue\n")], &[]);
    let test = &mut world.test;
    let mode = pm_api::Mode::Service;
    test.done("human", Request::SetMode { mode });
    let sprint = "2027-01-01".to_owned();
    let issue = "T0001".to_owned();
    let choose = Request::ChooseIssue {
        sprint: sprint.clone(),
        issue,
        why: None,
        version: None,
    };
    test.done("human", choose);
    let start = Request::StartSprint {
        sprint: sprint.clone(),
        version: None,
    };
    test.done("human", start);
    let end = Request::EndSprint {
        sprint: sprint.clone(),
        reached: true,
        why: None,
        version: None,
    };
    test.done("human", end);
    let reader = world.test.store.reader().unwrap();
    let page = reader.issue("T0001", &world.around()).unwrap();
    assert_eq!(
        (page.state.as_str(), page.not_pushed, page.sprint),
        ("done", true, Some(sprint))
    );
    // It is joined, delivered and opened again like any other.
    let test = &mut world.test;
    test.done(
        "human",
        Request::Join {
            issue: "T0001".into(),
            commit: "abc".into(),
        },
    );
    let open = pm_api::OpenDelivery::default();
    let delivery = test.done("human", Request::OpenDelivery { open });
    assert_eq!(delivery.more["issues"], json!(["T0001"]));
    let by = from(json!({ "transition": "reopen", "why": "一页读错了" }));
    let task = "T0001-3".into();
    test.done("human", Request::Move { task, by });
    assert_eq!(test.item("T0001", &[])["state"], "doing");
}

//! A store with the roles of `roles.toml`, templates of its own and a clock which only the test moves.
#![allow(dead_code)]

use pm_api::*;
use pm_core::{Agents, Config, Places, Store, Tables, dump, replay};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

mod zone;
pub use zone::pin_zone;

pub const START: i64 = 1_798_700_000;

/// As `software`, with a check which is a file.
pub const TEMPLATE: &str = r#"
name = "software"
label = "x"
finish = "push"
change_files = ["code"]
task = [
  { key = "study", label = "Study", progress = 10, author = ["task-investigator"], reviewer = ["feasibility-checker"], skip_if_small = true },
  { key = "design", label = "Design", progress = 40, author = ["internal-designer", "feasibility-checker"], reviewer = ["design-reviewer"], fault = ["study", "design"], reopen = true },
  { key = "code", label = "Code", progress = 75, author = ["runtime-engineer", "java-engineer"], reviewer = ["rules-reviewer"], check = [{ at = "submit", file = "selfcheck/{issue}-code.tsv", message = "Write it." }] },
  { key = "unit", label = "Test", progress = 95, author = ["runtime-engineer", "java-engineer"], reviewer = ["test-reviewer"], fault = ["design", "code"], fault_required = true },
]
apart = [
  { duties = ["design:author", "code:author"], unless_small = true },
  { duties = ["study:reviewer", "design:reviewer"], unless_small = true },
  { duties = ["design:author", "unit:reviewer"] },
]
"#;
/// Two tasks by one role, nothing to be read, done without a push.
pub const PLAIN: &str = r#"
name = "plain"
label = "x"
finish = "direct"
task = [
  { key = "do", label = "Do", progress = 50, author = ["helper", "java-engineer"] },
  { key = "verify", label = "Verify", progress = 95, reviewer = ["test-reviewer"], fault = ["do"], fault_required = true },
]
"#;
pub const DOCS: &str = include_str!("../../../templates/docs.toml");
pub const OPS: &str = include_str!("../../../templates/ops.toml");
pub const DELIVERY: &str = include_str!("../../../templates/delivery.toml");
pub const SPRINT: &str = include_str!("../../../templates/sprint.toml");
pub const WORKFLOW: &str = include_str!("../../../workflow.toml");
pub const ROLES: &str = include_str!("../../../roles.toml");

/// `workflow.toml` with 待测 between 进行中 and 评审中, which only the workflow knows: for a row it is `doing`.
pub fn with_to_test() -> String {
    let state =
        "[[state]]\nid = \"totest\"\nlabel = \"待测\"\ncategory = \"doing\"\ncolumn = \"待测\"\n\n";
    let at = WORKFLOW.find("[[state]]\nid = \"review\"").unwrap();
    let mut text = format!("{}{state}{}", &WORKFLOW[..at], &WORKFLOW[at..]);
    let flow = text.find("name = \"default\"").unwrap();
    let states = flow + text[flow..].find("states = [").unwrap() + "states = [".len();
    text.insert_str(states, "\"totest\", ");
    let way = |id: &str, label: &str, from: &str, to: &str, needs: &str| {
        format!(
            "[[workflow.transition]]\nid = \"{id}\"\nlabel = \"{label}\"\nfrom = [\"{from}\"]\nto = \"{to}\"\nroles = [\"human\", \"authors\"]\nneeds = [{needs}]\n\n"
        )
    };
    let ways = way("built", "可以测了", "doing", "totest", "\"own\"")
        + &way(
            "tested",
            "测完送审",
            "totest",
            "review",
            "\"own\", \"summary\"",
        )
        + &way("back", "接着做", "totest", "doing", "\"own\"");
    let first = flow + text[flow..].find("[[workflow.transition]]").unwrap();
    text.insert_str(first, &ways);
    text
}

/// `java-a` to `java-c` and so on; the PM is `chief`, the coach `mentor`, the WBS planner `planner`, the dispatcher `router`.
pub const PEOPLE: &str = include_str!("people.toml");

fn roles_of_many() -> Vec<(String, String, String)> {
    let line = |l: &str| {
        let (role, rest) = l.split_once(" = { label = \"")?;
        let (label, rest) = rest.split_once("\", short = \"")?;
        let short = rest.split('"').next()?;
        let many = !l.contains("single = true");
        many.then(|| (role.to_owned(), short.to_owned(), label.to_owned()))
    };
    ROLES.lines().filter_map(line).collect()
}

pub fn add_person(id: &str, role: &str) -> Request {
    let person = NewPerson {
        id: id.into(),
        name: format!("name of {id}"),
        role: role.into(),
        good_at: Vec::new(),
    };
    let why = "more work".into();
    Request::AddPerson { person, why }
}

/// The `.claude/agents/*.md` files of the repository, as `main` gives them (DESIGN.md, 2.7).
pub fn agent_files() -> Vec<AgentFile> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.claude/agents");
    let mut files: Vec<AgentFile> = std::fs::read_dir(folder)
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_file() && e.path().extension().is_some_and(|x| x == "md"))
        .map(|e| AgentFile {
            path: format!(".claude/agents/{}", e.file_name().to_string_lossy()),
            text: std::fs::read_to_string(e.path()).unwrap(),
        })
        .collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files
}

/// The same agent files with a model in the first: so that the column `agent.model` has a value (test of the export).
pub fn agent_files_with_model() -> Vec<AgentFile> {
    let mut files = agent_files();
    if let Some(first) = files.first_mut() {
        first.text = first.text.replacen("---\n", "---\nmodel: sonnet\n", 1);
    }
    files
}

pub fn load_roles() -> Request {
    Request::LoadRoles {
        text: ROLES.into(),
        agents: Some(agent_files()),
    }
}

pub fn load_people() -> Request {
    Request::LoadPeople {
        text: PEOPLE.into(),
        why: "abc1234 the team".into(),
    }
}

pub struct Test {
    pub store: Store,
    pub path: PathBuf,
    pub now: Arc<AtomicI64>,
    pub folder: tempfile::TempDir,
    /// The ledger of files which it follows, when it does.
    pub ledger: Option<PathBuf>,
}

pub fn from<T: serde::de::DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap()
}

pub fn dispatch(task: &str) -> Request {
    Request::Dispatch {
        dispatch: Dispatch {
            task: task.into(),
            ..Dispatch::default()
        },
    }
}

pub fn dispatch_as(task: &str, role: &str) -> Request {
    Request::Dispatch {
        dispatch: Dispatch {
            task: task.into(),
            role: Some(role.into()),
            ..Dispatch::default()
        },
    }
}

pub fn dispatch_to(task: &str, user: &str) -> Request {
    Request::Dispatch {
        dispatch: Dispatch {
            task: task.into(),
            user: Some(user.into()),
            ..Dispatch::default()
        },
    }
}

pub fn start(task: &str) -> Request {
    Request::Start { task: task.into() }
}

pub fn submit(task: &str) -> Request {
    Request::Submit {
        task: task.into(),
        logs: vec![],
        submit: Submit {
            what: "9e041c978, 4 rows".into(),
            commits: vec!["9e041c978".into()],
            for_user: None,
            confirm: vec![],
        },
    }
}

pub fn pass(task: &str) -> Request {
    Request::Pass {
        task: task.into(),
        what: "read all".into(),
    }
}

pub fn give_back(task: &str, fault: Option<&str>) -> Request {
    Request::Return {
        task: task.into(),
        points: "row 3 is wrong".into(),
        fault: fault.map(Into::into),
    }
}

pub fn state(item: &str, to: IssueState, why: Option<&str>) -> Request {
    Request::SetState {
        item: item.into(),
        to,
        why: why.map(Into::into),
        until: None,
    }
}

pub fn set(item: &str, fields: Value) -> Request {
    Request::SetFields {
        item: item.into(),
        set: from(fields),
    }
}

pub fn issue(fields: Value) -> Request {
    let mut all = json!({ "title": "Threads", "template": "software" });
    all.as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    Request::NewIssue { issue: from(all) }
}

pub fn log(item: &str, text: &str) -> Request {
    Request::Log {
        item: item.into(),
        text: text.into(),
    }
}

pub fn claim(item: &str, pattern: &str) -> Request {
    Request::AddClaim {
        item: item.into(),
        pattern: pattern.into(),
    }
}

/// A row for a log, whose content nobody laid down.
pub fn a_file(name: &str) -> NewFile {
    NewFile {
        kind: FileKind::Log,
        name: name.into(),
        size: 5,
        sha256: format!(
            "{:0>64}",
            name.bytes().map(|b| format!("{b:02x}")).collect::<String>()
        ),
        media: "text/plain".into(),
        utf8: true,
        made: START,
        commit: Some("1a2b3c4d5e".into()),
        masked: 0,
    }
}

pub fn heard(agent: &str, at: i64) -> Heard {
    Heard {
        by: HeardBy::Handback,
        agent: agent.into(),
        agent_type: "java-engineer".into(),
        at,
    }
}

impl Test {
    /// No roles, no templates: as the service finds a new database.
    pub fn empty() -> Test {
        pin_zone();
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("pm.db");
        let now = Arc::new(AtomicI64::new(START));
        let clock = now.clone();
        let config = Config {
            places: Places {
                files: pm_core::files::Contents {
                    folder: folder.path().join("files"),
                    most: None,
                },
                ledger: folder.path().join("ledger"),
                repository: folder.path().join("repository"),
                programs: folder.path().join("checks"),
            },
            agents: Agents(folder.path().join("projects")),
        };
        std::fs::create_dir_all(folder.path().join("ledger/selfcheck")).unwrap();
        std::fs::create_dir_all(folder.path().join("ledger/it")).unwrap();
        let store = Store::open_with_clock(&path, Box::new(move || clock.load(Ordering::SeqCst)))
            .unwrap()
            .with(config);
        Test {
            store,
            path,
            now,
            folder,
            ledger: None,
        }
    }

    pub fn new() -> Test {
        let mut test = Test::empty();
        test.done("server", load_roles());
        test.done("server", load_people());
        for text in [TEMPLATE, PLAIN, DOCS, DELIVERY, SPRINT] {
            test.done("server", Request::LoadTemplate { text: text.into() });
        }
        test.done("pm", Request::Hello { take_over: false, session: None });
        test
    }

    /// With T0001, which has an estimate and a claim, and the proof for its code.
    pub fn with_issue() -> Test {
        let mut test = Test::new();
        test.add_issue(json!({}));
        test
    }

    /// An issue which can be dispatched.
    pub fn add_issue(&mut self, fields: Value) -> String {
        let id = self.done("pm", issue(fields)).id;
        self.done("pm", set(&id, json!({ "version": 1, "estimate_h": 4 })));
        self.done("pm", claim(&id, &format!("crates/{id}/**")));
        std::fs::write(
            self.folder
                .path()
                .join(format!("ledger/selfcheck/{id}-code.tsv")),
            "",
        )
        .unwrap();
        id
    }

    pub fn later(&self, seconds: i64) {
        self.now.fetch_add(seconds, Ordering::SeqCst);
    }

    /// The user as it stands behind its open token.
    pub fn actor(&self, user: &str) -> Actor {
        let run = self.team(user)["run"].as_str().map(str::to_owned);
        Actor {
            user: user.into(),
            run,
        }
    }

    pub fn send(
        &mut self,
        who: &Actor,
        key: Option<&str>,
        request: &Request,
    ) -> Result<Answer, Refusal> {
        let proof = if key.is_none() {
            self.store.checks(who, request)?
        } else {
            self.store.checks(who, request).ok().flatten()
        };
        let proof = proof.map(|c| c.run());
        self.store.change(who, key, request, proof.as_ref())
    }

    pub fn change(&mut self, user: &str, request: &Request) -> Result<Answer, Refusal> {
        let who = self.actor(user);
        self.send(&who, None, request)
    }

    pub fn done(&mut self, user: &str, request: Request) -> Answer {
        self.change(user, &request)
            .unwrap_or_else(|r| panic!("{user} {request:?}: {r} {:?}", r.details))
    }

    pub fn refused(&mut self, user: &str, request: Request) -> Refusal {
        let before = (self.tables(), self.last_change());
        let refused = self
            .change(user, &request)
            .expect_err(&format!("{user} {request:?}"));
        assert_eq!(
            (self.tables(), self.last_change()),
            before,
            "{user} {request:?} was refused and changed something"
        );
        refused
    }

    /// Dispatches a task, writes it and hands it over; gives its author.
    pub fn write(&mut self, task: &str, role: &str) -> String {
        let user = self.done("pm", dispatch_as(task, role)).more["user"]
            .as_str()
            .unwrap()
            .to_owned();
        self.done(&user, start(task));
        self.done(&user, submit(task));
        user
    }

    /// Those which the workflow names kinds of.
    pub fn all_types(&mut self) {
        for text in [
            OPS,
            include_str!("../../../templates/audit.toml"),
            include_str!("../../../templates/tool.toml"),
        ] {
            self.done("server", Request::LoadTemplate { text: text.into() });
        }
    }

    /// One more member of a role; gives the id.
    pub fn member(&mut self, role: &str) -> String {
        let (_, short, label) = roles_of_many().into_iter().find(|r| r.0 == role).unwrap();
        let there = |id: &str| !self.team(id).is_null();
        let letter = ('a'..='z')
            .find(|l| !there(&format!("{short}-{l}")))
            .unwrap();
        let person = NewPerson {
            id: format!("{short}-{letter}"),
            name: format!("{label} {letter}"),
            role: role.into(),
            good_at: Vec::new(),
        };
        let why = "more work".into();
        self.done("human", Request::AddPerson { person, why }).id
    }

    /// Dispatches the review of a task and passes it; gives the reviewer.
    pub fn review(&mut self, task: &str) -> String {
        let user = self.done("pm", dispatch(task)).more["user"]
            .as_str()
            .unwrap()
            .to_owned();
        self.done(&user, pass(task));
        user
    }

    /// Brings T0001 through its first tasks; gives author and reviewer of each.
    pub fn through(&mut self, issue: &str, tasks: usize) -> Vec<(String, String)> {
        let roles = [
            "task-investigator",
            "internal-designer",
            "runtime-engineer",
            "runtime-engineer",
        ];
        (1..=tasks)
            .map(|n| {
                (
                    self.write(&format!("{issue}-{n}"), roles[n - 1]),
                    self.review(&format!("{issue}-{n}")),
                )
            })
            .collect()
    }

    /// Brings an issue through all tasks, to where a delivery takes it.
    pub fn ready(&mut self, issue: &str) {
        self.through(issue, 4);
        self.done("pm", state(issue, IssueState::MergeQueue, None));
        self.done(
            "pm",
            Request::Join {
                issue: issue.into(),
                commit: "abc".into(),
            },
        );
    }

    /// The tables as they are, after a check that the history gives the same.
    pub fn tables(&self) -> Tables {
        let reader = self.store.reader().unwrap();
        let tables = dump(reader.connection()).unwrap();
        let again = dump(&replay(reader.connection()).unwrap()).unwrap();
        for (name, rows) in &tables {
            assert_eq!(
                rows, &again[name],
                "the history does not give the table {name}"
            );
        }
        tables
    }

    pub fn item(&self, id: &str, with: &[&str]) -> Value {
        self.store.reader().unwrap().item(id, with).unwrap()
    }

    /// `todo doing …` of the tasks of an issue.
    pub fn states(&self, issue: &str) -> String {
        let tasks = self.item(issue, &["tasks"])["tasks"].clone();
        tasks
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["state"].as_str().unwrap())
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn team(&self, user: &str) -> Value {
        let agents = Agents(self.folder.path().join("projects"));
        let team = self
            .store
            .reader()
            .unwrap()
            .team(
                None,
                &self.store.seen(),
                &agents,
                self.now.load(Ordering::SeqCst),
            )
            .unwrap();
        team["users"]
            .as_array()
            .unwrap()
            .iter()
            .find(|u| u["id"] == user || u["called"] == user)
            .cloned()
            .unwrap_or(Value::Null)
    }

    pub fn last_change(&self) -> i64 {
        self.store.reader().unwrap().last_change().unwrap()
    }

    /// Claude Code says that the agent of a user has ended.
    pub fn agent_ends(&mut self, user: &str) {
        let run = self.team(user)["run"].as_str().unwrap().to_owned();
        let folder = self
            .folder
            .path()
            .join("projects/-home-demo-Workspaces-koopa-rs/s1/subagents");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(format!("agent-{run}.jsonl")), "").unwrap();
        std::fs::write(
            folder.join(format!("agent-{run}.meta.json")),
            r#"{"finished":true}"#,
        )
        .unwrap();
        self.done(
            "server",
            Request::LinkRun {
                run: run.clone(),
                agent: run,
            },
        );
    }

    fn transcripts(&self) -> PathBuf {
        let folder = self
            .folder
            .path()
            .join("projects/-home-demo-Workspaces-koopa-rs/s1/subagents");
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// Adds a line to the transcript of an agent: `kind` is that of its origin, none for the brief. `at` counts from START.
    pub fn said(&self, agent: &str, at: i64, kind: Option<&str>, words: &str) {
        self.line(agent, at, kind, words, false);
    }

    /// The same, as it stands when it came while the agent worked.
    pub fn said_meanwhile(&self, agent: &str, at: i64, kind: Option<&str>, words: &str) {
        self.line(agent, at, kind, words, true);
    }

    fn line(&self, agent: &str, at: i64, kind: Option<&str>, words: &str, meanwhile: bool) {
        use std::io::Write;
        let sql = "SELECT strftime('%Y-%m-%dT%H:%M:%S.000Z', ?1, 'unixepoch')";
        let reader = self.store.reader().unwrap();
        let time: String = reader
            .connection()
            .query_row(sql, [START + at], |r| r.get(0))
            .unwrap();
        let mut line = if meanwhile {
            json!({ "type": "attachment", "timestamp": time, "attachment": { "type": "queued_command", "prompt": words } })
        } else {
            json!({ "type": "user", "timestamp": time, "message": { "content": words } })
        };
        if let Some(kind) = kind {
            let of = if meanwhile {
                &mut line["attachment"]
            } else {
                &mut line
            };
            of["origin"] = json!({ "kind": kind });
        }
        let path = self.transcripts().join(format!("agent-{agent}.jsonl"));
        let mut file = std::fs::File::options()
            .create(true)
            .append(true)
            .open(&path)
            .unwrap();
        writeln!(file, "{line}").unwrap();
        self.written(&path, at);
        if !path.with_extension("meta.json").exists() {
            self.meta(agent, at, json!({ "spawnDepth": 1 }));
        }
    }

    pub fn meta(&self, agent: &str, at: i64, meta: Value) {
        let path = self.transcripts().join(format!("agent-{agent}.meta.json"));
        std::fs::write(&path, meta.to_string()).unwrap();
        self.written(&path, at);
    }

    fn written(&self, path: &std::path::Path, at: i64) {
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs((START + at) as u64);
        let file = std::fs::File::options().append(true).open(path).unwrap();
        file.set_modified(at).unwrap();
    }

    /// What the hook writes.
    pub fn hook(&self, event: &str, at: i64, agent: &str, text: &str) {
        let folder = self.folder.path().join("reports");
        std::fs::create_dir_all(&folder).unwrap();
        let time = (START + at) * 1000 + 500;
        let told = json!({ "event": event, "time": time, "agent_id": agent, "agent_type": "task-investigator", "tool_use_id": null, "text": text });
        let name = format!("{time:015}-{agent}-{event}.json");
        std::fs::write(folder.join(name), told.to_string()).unwrap();
    }

    /// The service looks at the folder of the hook, so many seconds after START.
    pub fn take(&mut self, at: i64) -> usize {
        self.now.store(START + at, Ordering::SeqCst);
        let folder = self.folder.path().join("reports");
        self.store.take_reports(&folder).unwrap()
    }
}

//! Members: `people.toml`, the page 成员, the choice at a dispatch (DESIGN.md, 2.1, 2.2, 2.4 and 11.2).

mod support;

use pm_api::people::MemberPage;
use pm_api::*;
use pm_core::Agents;
use pm_core::board::{Around, Epics};
use serde_json::{Value, json};
use std::sync::atomic::Ordering;
use support::*;

const EPICS: &str = "[[epic]]\nid = \"mf\"\nlabel = \"Micro Focus\"\n[issues]\nT0001 = \"mf\"\n";

fn load(text: impl Into<String>) -> Request {
    Request::LoadPeople {
        text: text.into(),
        why: "abc1234 the team".into(),
    }
}

fn entry(id: &str, name: &str, role: &str, more: &str) -> String {
    let more = if more.is_empty() {
        String::new()
    } else {
        format!("{more}\n")
    };
    format!("[[person]]\nid = \"{id}\"\nname = \"{name}\"\nrole = \"{role}\"\n{more}")
}

fn change(person: &str, set: Value) -> Request {
    Request::SetPerson {
        person: person.into(),
        set: from(set),
        why: "it is so".into(),
    }
}

fn retire(person: &str) -> Request {
    Request::RetirePerson {
        person: person.into(),
        version: None,
        why: "enough".into(),
    }
}

fn activate(person: &str) -> Request {
    Request::ActivatePerson {
        person: person.into(),
        version: None,
        why: "back".into(),
    }
}

impl Test {
    /// Roles and one 大目标, and no member.
    fn nobody() -> Test {
        let mut test = Test::empty();
        test.done("server", Request::LoadRoles { text: ROLES.into(), agents: None });
        test.done("server", Request::LoadEpics { text: EPICS.into() });
        test
    }

    fn members(&self) -> Vec<String> {
        let sql = "SELECT id || ' ' || name || ' ' || role || ' ' || active || ' ' || version FROM user WHERE kind = 'agent' ORDER BY id";
        let reader = self.store.reader().unwrap();
        let mut found = reader.connection().prepare(sql).unwrap();
        let rows = found.query_map([], |r| r.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    }

    fn page_of(&self, id: &str) -> MemberPage {
        let around = Around {
            agents: &Agents(self.folder.path().join("projects")),
            epics: &Epics::parse(EPICS).unwrap(),
            workflow_fault: None,
            roles_fault: None,
            ledger: self.folder.path(),
            repository: self.folder.path(),
            tests: Default::default(),
            now: self.now.load(Ordering::SeqCst),
        };
        let reader = self.store.reader().unwrap();
        reader.person(id, &around, &self.store.seen()).unwrap()
    }
}

#[test]
fn each_fault_of_the_file_with_its_line() {
    let chief = entry("chief", "沈砚", "pm", "");
    let mut test = Test::nobody();
    let all = [
        (
            entry("Lin", "林舟", "helper", ""),
            "line 6: Lin is no id: small letters, digits and dashes, a letter first",
        ),
        (
            entry("java", "林舟", "helper", ""),
            "line 6: java means the role java-engineer",
        ),
        (
            entry("helper", "林舟", "helper", ""),
            "line 6: helper means the role helper",
        ),
        (
            entry("user", "林舟", "helper", ""),
            "line 6: user means something else",
        ),
        (entry("lin", " ", "helper", ""), "line 7: lin has no name"),
        (
            entry("lin", "沈砚", "helper", ""),
            "line 7: two are called 沈砚",
        ),
        (
            entry("lin", "林舟", "cook", ""),
            "line 8: there is no role cook",
        ),
        (
            entry("lin", "林舟", "pm", ""),
            "line 6: pm has one member, and chief is it",
        ),
        (
            entry("chief", "林舟", "helper", ""),
            "line 6: two have the id chief",
        ),
        (
            entry("lin", "林舟", "helper", "good_at = [\"java\"]"),
            "line 9: there is no 大目标 java",
        ),
    ];
    for (more, fault) in &all {
        let refused = test.refused("server", load(format!("{chief}{more}")));
        assert_eq!(refused.details, [*fault], "{more}");
        assert_eq!(refused.message, format!("people.toml, {fault}."));
    }
    // All of them at once.
    let more = entry("Lin", "", "cook", "");
    let refused = test.refused("server", load(format!("{chief}{more}")));
    assert_eq!(refused.details.len(), 3, "{:?}", refused.details);
    let refused = test.refused("server", load(entry("lin", "林舟", "helper", "")));
    assert_eq!(refused.details, ["line 1: nobody has the role pm"]);
    let refused = test.refused("server", load(entry("lin", "林舟", "helper", "age = 3")));
    assert!(
        refused.message.contains("unknown field `age`"),
        "{}",
        refused.message
    );
    assert_eq!(test.members(), Vec::<String>::new());

    // One with a fault after a good one changes nothing.
    let lin = entry("lin", "林舟", "helper", "");
    test.done("server", load(format!("{chief}{lin}")));
    let refused = test.refused("server", load(chief.clone()));
    assert_eq!(
        refused.details,
        ["line 1: lin was there and is missing: an entry stays, with active = false"]
    );
    assert_eq!(test.members(), ["chief 沈砚 pm 1 1", "lin 林舟 helper 1 1"]);
    test.tables();
}

#[test]
fn a_load_changes_only_what_the_file_changed() {
    let chief = entry("chief", "沈砚", "pm", "");
    let file = |lin: &str, zhou: &str| format!("{chief}{lin}{zhou}");
    let (lin, zhou) = (
        entry("lin", "林舟", "helper", ""),
        entry("zhou", "周牧", "helper", ""),
    );
    let mut test = Test::nobody();
    let first = test.done("server", load(file(&lin, &zhou)));
    assert_eq!(first.more["added"], json!(["chief", "lin", "zhou"]));
    let again = test.done("server", load(file(&lin, &zhou)));
    assert_eq!(again.change, None, "the same file changes nothing");

    // Changed on the page: a file which changed something else takes nothing of it back.
    test.done("human", change("lin", json!({ "role": "java-engineer" })));
    test.done("human", change("zhou", json!({ "name": "周目" })));
    let good = entry("zhou", "周牧", "helper", "good_at = [\"mf\"]");
    let second = test.done("server", load(file(&lin, &good)));
    assert_eq!(second.more["changed"], json!(["zhou"]));
    assert_eq!(
        test.members(),
        [
            "chief 沈砚 pm 1 1",
            "lin 林舟 java-engineer 1 2",
            "zhou 周目 helper 1 3"
        ]
    );
    // The same field in both, to another value: it is left as it is here, and told.
    let other = entry("lin", "林舟", "web-engineer", "");
    let third = test.done("server", load(file(&other, &good)));
    assert_eq!(
        third.more["left"],
        json!(["lin: role is \"java-engineer\" here and \"web-engineer\" in the file"])
    );
    // To the same value: nothing is left to do.
    let same = entry("lin", "林舟", "java-engineer", "");
    let fourth = test.done("server", load(file(&same, &good)));
    assert!(!fourth.more.contains_key("left") && !fourth.more.contains_key("changed"));
    // Somebody leaves, and comes back.
    let gone = entry("zhou", "周牧", "helper", "active = false");
    test.done("server", load(file(&same, &gone)));
    assert_eq!(test.team("zhou")["retire_reason"], "abc1234 the team");
    test.done("server", load(file(&same, &zhou)));
    assert_eq!(test.team("zhou")["active"], 1);

    let wake = test
        .store
        .reader()
        .unwrap()
        .wake(
            &test.store.seen(),
            &Agents::default(),
            &pm_core::Spool(test.folder.path().join("spool")),
            &[],
            START,
        )
        .unwrap();
    let told = wake["lines"].as_array().unwrap().iter();
    let told: Vec<_> = told.filter(|l| l["kind"] == "PEOPLE").collect();
    assert_eq!(
        (&told[0]["text"], told.len()),
        (&json!("added: chief, lin, zhou (abc1234 the team)"), 5)
    );
    test.tables();
}

#[test]
fn a_member_is_changed_on_the_page_with_a_reason() {
    let mut test = Test::with_issue();
    test.done("server", Request::LoadEpics { text: EPICS.into() });
    test.done("pm", dispatch("T0001-1"));
    let person = |id: &str, name: &str, role: &str| NewPerson {
        id: id.into(),
        name: name.into(),
        role: role.into(),
        good_at: vec![],
    };
    let add = |p: NewPerson| Request::AddPerson {
        person: p,
        why: "more work".into(),
    };
    let mut late = change("java-a", json!({ "version": 1, "name": "叶青" }));
    test.done("pm", late.clone());
    let cases = [
        (
            add(person("java-a", "a", "helper")),
            Code::PersonInvalid,
            "java-a is taken (叶青): an id is never given again.",
        ),
        (
            add(person("wei-lan", "叶青", "helper")),
            Code::PersonInvalid,
            "叶青 is the name of java-a.",
        ),
        (
            add(person("coach", "a", "helper")),
            Code::PersonInvalid,
            "coach means the role process-coach.",
        ),
        (
            add(person("wei-lan", "a", "cook")),
            Code::PersonInvalid,
            "There is no role cook.",
        ),
        (
            add(person("wei-lan", "a", "pm")),
            Code::PersonInvalid,
            "pm has one member, chief.",
        ),
        (
            change("java-a", json!({ "good_at": ["x"] })),
            Code::PersonInvalid,
            "There is no 大目标 x.",
        ),
        (
            change("study-a", json!({ "role": "helper" })),
            Code::UserRetired,
            "study-a has T0001-1: withdraw it first.",
        ),
        (
            retire("study-a"),
            Code::UserRetired,
            "study-a has T0001-1: withdraw it first.",
        ),
        (activate("java-a"), Code::UserRetired, "java-a is active."),
        (
            retire("nobody"),
            Code::NotFound,
            "There is no member nobody.",
        ),
        (
            late.clone(),
            Code::VersionConflict,
            "java-a was changed since it was read (version 2 now).",
        ),
    ];
    for (request, code, words) in cases {
        let refused = test.refused("human", request);
        assert_eq!((refused.error, refused.message.as_str()), (code, words));
    }
    let Request::SetPerson { why, set, .. } = &mut late else {
        unreachable!()
    };
    (*why, set.version) = (" ".into(), None);
    assert_eq!(test.refused("human", late).error, Code::ReasonMissing);
    // Only the human and the PM.
    let refused = test.refused("study-a", retire("java-b"));
    assert_eq!(refused.error, Code::NotAllowed);

    test.done("pm", add(person("wei-lan", "魏澜", "java-engineer")));
    test.done(
        "pm",
        change("wei-lan", json!({ "good_at": ["mf"], "role": "helper" })),
    );
    test.done("pm", retire("wei-lan"));
    test.done("pm", activate("wei-lan"));
    let page = test.page_of("wei-lan");
    assert_eq!(
        (
            page.member.version,
            page.member.in_file,
            page.member.state.as_deref()
        ),
        (Some(4), false, Some("free"))
    );
    let said: Vec<_> = page.changes.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(
        said,
        [
            "在队：否 → 是",
            "在队：是 → 否",
            "角色：Java 工程师 → 助手；擅长：无 → Micro Focus",
            "成为成员"
        ]
    );
    let page = test.page_of("study-a");
    let tasks = page.tasks.unwrap();
    assert_eq!((tasks.len(), tasks[0].task.as_str()), (1, "T0001-1"));
    assert_eq!(page.runs.unwrap()[0].task.as_deref(), Some("T0001-1"));
    assert_eq!(page.changes[0].commit.as_deref(), Some("abc1234"));
    assert_eq!(test.page_of("pm").member.id, "chief");
    test.tables();
}

#[test]
fn a_dispatch_makes_nobody() {
    let mut test = Test::with_issue();
    test.done("server", Request::LoadEpics { text: EPICS.into() });
    (0..4).for_each(|_| drop(test.add_issue(json!({}))));
    let before = test.members();
    let who = |a: &Answer| {
        let word = |n: &str| a.more[n].as_str().unwrap().to_owned();
        (word("user"), word("why_this_user"))
    };
    // T0001 belongs to a 大目标 which one of them is good at.
    test.done("pm", change("study-c", json!({ "good_at": ["mf"] })));
    assert_eq!(
        who(&test.done("pm", dispatch("T0001-1"))),
        ("study-c".into(), "is good at its 大目标".into())
    );
    test.done("pm", dispatch("T0002-1"));
    test.later(20 * 60);
    test.done("pm", dispatch("T0003-1"));
    let refused = test.refused("pm", dispatch("T0004-1"));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::NobodyFree,
            "No task-investigator is free: study-a T0002-1 (todo, 20 min), study-c T0001-1 (todo, 20 min), study-b T0003-1 (todo, 0 min). Wait, or add one: pm person add <id> --name <name> --role task-investigator --why \"…\"."
        )
    );
    assert_eq!(test.members().len(), before.len());
    // The PM sees for whom it waits.
    let next = test.store.reader().unwrap().next(None).unwrap();
    let waits = next["refused"].as_array().unwrap().iter();
    let waits: Vec<_> = waits
        .map(|r| (&r["id"], &r["error"], &r["action"]))
        .collect();
    let words = json!("waits for a free 调查员");
    let error = json!("nobody_free");
    assert_eq!(
        waits,
        [
            (&json!("T0004"), &error, &words),
            (&json!("T0005"), &error, &words)
        ]
    );
    // One more, by hand; then it goes on.
    test.done("pm", add_person("song-yuan", "task-investigator"));
    let given = test.done("pm", dispatch("T0004-1"));
    assert_eq!(given.more["user"], "song-yuan");
    // A role without a member.
    for id in ["runtime-a", "runtime-b", "runtime-c"] {
        test.done("pm", retire(id));
    }
    test.done(
        "human",
        Request::Skip {
            task: "T0005-1".into(),
            why: "a".into(),
        },
    );
    test.done(
        "human",
        Request::Skip {
            task: "T0005-2".into(),
            why: "a".into(),
        },
    );
    let refused = test.refused("pm", dispatch_as("T0005-3", "runtime-engineer"));
    assert_eq!(refused.error, Code::NobodyFree);
    assert!(
        refused
            .message
            .starts_with("No runtime-engineer is free. Wait"),
        "{}",
        refused.message
    );
}

/// Else it could review its own work under another name.
#[test]
fn one_agent_is_one_member() {
    let mut test = Test::with_issue();
    test.add_issue(json!({}));
    let run = |a: &Answer| a.more["run"].as_str().unwrap().to_owned();
    let link = |run: String| Request::LinkRun {
        run,
        agent: "a5cee3df765e500a6".into(),
    };
    let first = run(&test.done("pm", dispatch("T0001-1")));
    let second = run(&test.done("pm", dispatch("T0002-1")));
    test.done("server", link(first));
    let refused = test.refused("server", link(second));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::AgentTaken,
            "a5cee3df765e500a6 worked as study-a (T0001-1): send the token of study-b to a new agent."
        )
    );
    // A new run of the same member is an attendance of the same agent.
    let again = test.done(
        "pm",
        Request::NewRun {
            user: "study-a".into(),
        },
    );
    test.done("server", link(run(&again)));
}

/// Not even one for the PM.
#[test]
fn no_load_of_the_roles_makes_a_member() {
    let mut test = Test::nobody();
    assert_eq!(test.members(), Vec::<String>::new());
    let refused = test.change("pm", &Request::Hello { take_over: false, session: None });
    assert_eq!(refused.unwrap_err().error, Code::NoUser);
}

/// Only what the page changed is written into the file; order and comments stay, and what somebody else wrote is left alone.
#[test]
fn what_the_page_changed_comes_into_the_file() {
    let mut test = Test::nobody();
    let first = "# The team.\n[[person]]\nid = \"chief\"  # the PM\nname = \"沈砚\"\nrole = \"pm\"\n\n[[person]]\nid = \"lin\"\nname = \"林舟\"\nrole = \"helper\" # for now\ngood_at = [\n  \"mf\", # since long\n]\n\n[[person]]\nid = \"zhou\"\nname = \"周牧\"\nrole = \"helper\"\nactive = true";
    let path = test.folder.path().join("repository/tools/pm/people.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, first).unwrap();
    let read = || std::fs::read_to_string(&path).unwrap();
    test.done("server", load(first));
    assert!(test.store.write_people().unwrap());
    assert_eq!(read(), first, "nothing was changed");

    test.done("human", change("chief", json!({ "good_at": ["mf"] })));
    test.done(
        "human",
        change(
            "lin",
            json!({ "name": "林\"舟", "role": "java-engineer", "good_at": [] }),
        ),
    );
    test.done("human", retire("zhou"));
    test.done("human", add_person("wei-lan", "helper"));
    assert!(test.store.write_people().unwrap());
    let second = "# The team.\n[[person]]\nid = \"chief\"  # the PM\nname = \"沈砚\"\nrole = \"pm\"\ngood_at = [\"mf\"]\n\n[[person]]\nid = \"lin\"\nname = \"林\\\"舟\"\nrole = \"java-engineer\" # for now\ngood_at = []\n\n[[person]]\nid = \"zhou\"\nname = \"周牧\"\nrole = \"helper\"\nactive = false\n[[person]]\nid = \"wei-lan\"\nname = \"name of wei-lan\"\nrole = \"helper\"\n";
    assert_eq!(read(), second);
    // Until it is committed the page says that it is not in the file; changed again meanwhile, it is written again.
    assert!(!test.page_of("wei-lan").member.in_file);
    test.done("human", retire("wei-lan"));
    assert!(test.store.write_people().unwrap());
    let third = format!("{second}active = false\n");
    assert_eq!(read(), third);

    // Loaded from `main` it changes nobody.
    let before = test.members();
    let done = test.done("server", load(third.clone()));
    assert_eq!(done.more, serde_json::Map::new());
    assert_eq!(test.members(), before);
    assert!(test.page_of("wei-lan").member.in_file);
    assert!(test.store.write_people().unwrap());
    assert_eq!(read(), third);

    // Changed by hand, and not on `main` yet.
    std::fs::write(&path, format!("{third}# mine\n")).unwrap();
    assert!(
        test.store.write_people().unwrap(),
        "nothing is to be written"
    );
    test.done("human", activate("zhou"));
    assert!(!test.store.write_people().unwrap());
    assert!(read().ends_with("# mine\n"));
    test.tables();
}

/// A form which a load takes, and in which nothing can be added or written below: the change is refused at once, with the reason, and
/// the file never becomes one which no load takes.
#[test]
fn a_file_which_cannot_be_written_takes_no_change() {
    let mut test = Test::nobody();
    let one = "person = [ { id = \"chief\", name = \"沈砚\", role = \"pm\" }, { id = \"lin\", name = \"林舟\", role = \"helper\" } ]\n";
    test.done("server", load(one));
    for request in [add_person("wei-lan", "helper"), retire("lin")] {
        let refused = test.refused("human", request);
        assert_eq!(refused.error, Code::PersonInvalid);
        let words = &refused.message;
        assert!(
            words.starts_with("people.toml cannot take this change: "),
            "{words}"
        );
        assert!(
            words.ends_with("Write it into the file by hand, or give it the form with [[person]]."),
            "{words}"
        );
    }
    // A value which stands there can be changed in this form too.
    test.done("human", change("lin", json!({ "name": "林周" })));
}

/// Killed at any place, the next look puts it right, and a change which is taken back takes the text back.
#[test]
fn killed_while_the_file_is_written() {
    let mut test = Test::nobody();
    let path = test.folder.path().join("repository/tools/pm/people.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let first = entry("chief", "沈砚", "pm", "");
    let read = || std::fs::read_to_string(&path).unwrap();
    let put = |words: &str| std::fs::write(&path, words).unwrap();
    put(&first);
    test.done("server", load(first.clone()));
    let name = |n: &str| change("chief", json!({ "name": n }));
    let second = entry("chief", "沈岩", "pm", "");
    test.done("human", name("沈岩"));
    assert!(test.store.write_people().unwrap());
    // It was kept, and the file is still the old one.
    put(&first);
    assert!(test.store.write_people().unwrap());
    assert_eq!(read(), second);
    // The text of two changes ago is ours as well.
    test.done("human", name("沈言"));
    assert!(test.store.write_people().unwrap());
    put(&second);
    assert!(test.store.write_people().unwrap());
    assert_eq!(read(), entry("chief", "沈言", "pm", ""));
    // Taken back: the file is the one of `main` again.
    test.done("human", name("沈砚"));
    assert!(test.store.write_people().unwrap());
    assert_eq!(read(), first);
    assert!(test.page_of("chief").member.in_file);
    test.tables();
}

/// Exchanged and passed on, in one file.
#[test]
fn names_change_hands() {
    let chief = entry("chief", "沈砚", "pm", "");
    let of = |names: [&str; 2], more: &str| {
        let [a, b] = names.map(str::to_owned);
        let (a, b) = (entry("a", &a, "helper", ""), entry("b", &b, "helper", ""));
        format!("{chief}{a}{b}{more}")
    };
    let mut test = Test::nobody();
    test.done("server", load(of(["甲", "乙"], "")));
    let names = |test: &Test| -> Vec<String> {
        let all = test.members();
        all.iter()
            .map(|m| m.split(' ').take(2).collect::<Vec<_>>().join(" "))
            .collect()
    };
    let done = test.done("server", load(of(["乙", "甲"], "")));
    assert_eq!(done.more["changed"], json!(["a", "b"]));
    assert_eq!(names(&test), ["a 乙", "b 甲", "chief 沈砚"]);
    // Passed on to the next one, and to a new member.
    test.done(
        "server",
        load(of(["甲", "丙"], &entry("c", "乙", "helper", ""))),
    );
    assert_eq!(names(&test), ["a 甲", "b 丙", "c 乙", "chief 沈砚"]);
    // The page gave the name to somebody else: told with its line, and nothing is changed.
    test.done("human", change("b", json!({ "name": "丁" })));
    let more = entry("c", "丁", "helper", "");
    let refused = test.refused("server", load(of(["甲", "戊"], &more)));
    assert_eq!(refused.details, ["line 15: b is called 丁 here"]);
    test.tables();
}

/// A database of the form before members, with the users whom that program made by itself: it is taken along, and the confirmed file
/// makes the team.
#[test]
fn a_database_of_form_4() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("pm.db");
    let old = rusqlite::Connection::open(&path).unwrap();
    for form in [
        include_str!("../migrations/0003.sql"),
        include_str!("../migrations/0004.sql"),
    ] {
        old.execute_batch(form).unwrap();
    }
    old.pragma_update(None, "user_version", 4).unwrap();
    old.execute_batch(
        "INSERT INTO role VALUES ('pm', '项目经理', 'pm', 1, 'pm'), ('java-engineer', 'Java 工程师', 'java', 0, 'author'), ('former', '旧成员', 'former', 0, 'helper');
        INSERT INTO user (id, kind, name, role, active, created, retired, retire_reason) VALUES
            ('human', 'human', '用户', NULL, 1, 5, NULL, NULL), ('server', 'system', '服务', NULL, 1, 5, NULL, NULL), ('pool', 'system', '测试机池', NULL, 1, 5, NULL, NULL),
            ('pm', 'agent', '项目经理', 'pm', 1, 5, NULL, NULL), ('java-b', 'agent', 'Java 工程师乙', 'java-engineer', 1, 7, NULL, NULL),
            ('x@T0001', 'agent', 'x@T0001', 'former', 0, 6, 6, 'from the old ledger');
        INSERT INTO run (id, user, started) VALUES ('R0001', 'pm', 8), ('R0002', 'java-b', 8);
        INSERT INTO item (id, kind, position, title, state) VALUES ('T0001', 'issue', 1, 'A', 'todo');
        INSERT INTO entry (number, item, at, user, kind, text) VALUES (1, 'T0001', 9, 'pm', 'log', 'a'), (2, 'T0001', 9, 'x@T0001', 'log', 'b');",
    )
    .unwrap();
    drop(old);
    let mut store = pm_core::Store::open(&path).unwrap();
    let server = Actor {
        user: "server".into(),
        run: None,
    };
    let own = |name: &str| {
        let own = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        std::fs::read_to_string(own.join(name)).unwrap()
    };
    for request in [
        Request::LoadRoles { text: ROLES.into(), agents: None },
        Request::LoadEpics {
            text: own("epics.toml"),
        },
        load(own("people.toml")),
    ] {
        store.change(&server, None, &request, None).unwrap();
    }
    let reader = store.reader().unwrap();
    let all = |sql: &str| -> Vec<String> {
        let mut found = reader.connection().prepare(sql).unwrap();
        let rows = found.query_map([], |r| r.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    };
    let members = all("SELECT id FROM user WHERE kind = 'agent'");
    assert_eq!((members.len(), members[0].as_str()), (43, "shen-yan"));
    let old = "SELECT id || ' ' || name || ' ' || coalesce(role, '-') || ' ' || active FROM user WHERE kind = 'old' ORDER BY id";
    assert_eq!(
        all(old),
        [
            "java-b java-b java-engineer 0",
            "pm pm pm 0",
            "x@T0001 x@T0001 - 0"
        ]
    );
    assert_eq!(
        all("SELECT user FROM entry ORDER BY number"),
        ["shen-yan", "x@T0001"]
    );
    assert_eq!(
        all("SELECT id FROM run WHERE ended IS NULL"),
        Vec::<String>::new()
    );
    assert_eq!(
        all("SELECT name FROM role WHERE name = 'former'"),
        Vec::<String>::new()
    );
    let copy = folder.path().join("pm.db.before-5");
    assert!(copy.exists(), "it was copied before");
    // Opened again it is as it is.
    drop(reader);
    drop(store);
    pm_core::Store::open(&path).unwrap();
}

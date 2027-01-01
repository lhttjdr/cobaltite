//! Roles and the agents of `.claude/agents` (DESIGN.md, 2.7): the repository's set, every fault with its line, the
//! frontmatter forms, the loaded map, and old data.

mod support;

use pm_api::{AgentFile, Code, Request};
use pm_core::Roles;
use serde_json::{Value, json};
use support::*;

fn files() -> Vec<AgentFile> {
    agent_files()
}

fn with_file(list: &[AgentFile], name: &str, text: &str) -> Vec<AgentFile> {
    let path = format!(".claude/agents/{name}.md");
    let mut out: Vec<AgentFile> = list.iter().filter(|f| f.path != path).cloned().collect();
    out.push(AgentFile {
        path,
        text: text.into(),
    });
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

fn without(list: &[AgentFile], name: &str) -> Vec<AgentFile> {
    let path = format!(".claude/agents/{name}.md");
    list.iter().filter(|f| f.path != path).cloned().collect()
}


fn load(text: &str, list: Vec<AgentFile>) -> Request {
    Request::LoadRoles {
        text: text.into(),
        agents: Some(list),
    }
}

fn row(test: &Test, table: &'static str, name: &str) -> Value {
    test.tables()[table]
        .iter()
        .find(|r| r["name"] == json!(name))
        .unwrap_or_else(|| panic!("no {name} in {table}"))
        .clone()
        .into()
}

fn agent_json(test: &Test, name: &str) -> (Value, Value, Value, Value) {
    let row = row(test, "agent", name);
    let parse = |v: &Value| match v.as_str() {
        Some(s) => serde_json::from_str::<Value>(s).unwrap(),
        None => Value::Null,
    };
    (
        row["description"].clone(),
        parse(&row["tools"]),
        row["model"].clone(),
        parse(&row["skills"]),
    )
}

/// C1 and C18: the repository's own set loads; a removed file, an extra one and an omitted role fail the same check.
#[test]
fn the_repositorys_own_roles_and_agents_fit() {
    let mut test = Test::new();
    assert_eq!(test.tables()["role"].len(), 21);
    assert_eq!(test.tables()["agent"].len(), 20);
    let helper = row(&test, "role", "helper");
    assert_eq!(helper["label"], json!("助手"));
    assert_eq!(helper["agent"], json!("general-purpose"));
    assert_eq!(helper["builtin"], json!(1));
    let runtime = row(&test, "role", "runtime-engineer");
    assert!(runtime["agent"].is_null());
    assert_eq!(runtime["builtin"], json!(0));
    let (description, tools, model, skills) = agent_json(&test, "pm");
    assert!(description.as_str().unwrap().starts_with("Project manager"));
    assert!(tools.is_null(), "pm has no tools: all tools");
    assert!(model.is_null());
    assert_eq!(skills, json!([]));
    let (_, tools, _, skills) = agent_json(&test, "runtime-engineer");
    assert_eq!(tools.as_array().unwrap()[0], json!("Read"));
    assert_eq!(skills, json!(["pm-service", "task-work", "ec2"]));
    let roles = Roles::parse(ROLES).unwrap();
    assert_eq!(roles.role_of_agent("general-purpose"), Some("helper"));
    assert_eq!(roles.role_of_agent("runtime-engineer"), Some("runtime-engineer"));
    assert_eq!(roles.role_of_agent("none-such"), None);

    // Same check, a made drift: one file removed, one added, one role left out.
    let removed = without(&files(), "runtime-engineer");
    let refused = test.refused("server", load(ROLES, removed));
    assert_eq!(
        refused.details,
        ["tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there"]
    );
    let extra = with_file(
        &files(),
        "foo",
        "---\nname: foo\ndescription: x\n---\n",
    );
    let refused = test.refused("server", load(ROLES, extra));
    assert_eq!(
        refused.details,
        [".claude/agents/foo.md: this agent belongs to no role in roles.toml"]
    );
    let omitted = ROLES
        .lines()
        .filter(|l| !l.starts_with("runtime-engineer ="))
        .collect::<Vec<_>>()
        .join("\n");
    let refused = test.refused("server", load(&omitted, files()));
    assert_eq!(
        refused.details,
        ["roles.toml: the role runtime-engineer is missing. It has users or a history: leave it in, and retire them."]
    );
}

/// C2-C4: a role without its file, an agent without a role, and the required keys.
#[test]
fn each_agent_file_fault_has_its_exact_line() {
    let mut test = Test::new();
    let refused = test.refused("server", load(ROLES, without(&files(), "runtime-engineer")));
    assert_eq!(refused.error, Code::BadRequest);
    assert_eq!(
        refused.message,
        "tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there"
    );
    assert_eq!(refused.details, [refused.message.clone()]);

    let refused = test.refused(
        "server",
        load(ROLES, with_file(&files(), "foo", "---\nname: foo\ndescription: x\n---\n")),
    );
    assert_eq!(
        refused.details,
        [".claude/agents/foo.md: this agent belongs to no role in roles.toml"]
    );

    let cases: [(&str, &str); 7] = [
        (
            "---\nname: other\ndescription: x\n---\n",
            ".claude/agents/runtime-engineer.md line 2: name is other, the file is runtime-engineer.md",
        ),
        (
            "---\nname: \"\"\ndescription: x\n---\n",
            ".claude/agents/runtime-engineer.md line 2: name is empty",
        ),
        (
            "---\nname: \"  \"\ndescription: x\n---\n",
            ".claude/agents/runtime-engineer.md line 2: name is empty",
        ),
        (
            "---\ndescription: x\n---\n",
            ".claude/agents/runtime-engineer.md: name is missing",
        ),
        (
            "---\nname: runtime-engineer\ndescription: \"\"\n---\n",
            ".claude/agents/runtime-engineer.md line 3: description is empty",
        ),
        (
            "---\nname: runtime-engineer\ndescription: \"   \"\n---\n",
            ".claude/agents/runtime-engineer.md line 3: description is empty",
        ),
        (
            "---\nname: runtime-engineer\n---\n",
            ".claude/agents/runtime-engineer.md: description is missing",
        ),
    ];
    for (text, line) in cases {
        let refused = test.refused(
            "server",
            load(ROLES, with_file(&files(), "runtime-engineer", text)),
        );
        assert_eq!(refused.details, [line], "{text}");
    }
    for text in [
        "name: runtime-engineer\ndescription: x\n",
        "---\nname: runtime-engineer\ndescription: x\n",
    ] {
        let refused = test.refused(
            "server",
            load(ROLES, with_file(&files(), "runtime-engineer", text)),
        );
        assert_eq!(
            refused.details,
            [".claude/agents/runtime-engineer.md: no frontmatter"]
        );
    }
}

/// C5: the built-in rules and a bad `agent`, each alone on the repository's set.
#[test]
fn the_builtin_rules_and_a_bad_agent() {
    let mut test = Test::new();
    let good = "---\nname: general-purpose\ndescription: x\n---\n";

    // helper without builtin = true: one line, no missing-file line.
    let no_builtin = ROLES.replace(
        "agent = \"general-purpose\", builtin = true",
        "agent = \"general-purpose\"",
    );
    let refused = test.refused("server", load(&no_builtin, files()));
    assert_eq!(
        refused.details,
        ["tools/pm/roles.toml line 69: general-purpose is a built-in agent type of Claude Code: write builtin = true"]
    );

    // builtin = true with a type which is no built-in.
    let unknown = ROLES.replace(
        "agent = \"general-purpose\", builtin = true",
        "agent = \"general-purpose-x\", builtin = true",
    );
    let refused = test.refused("server", load(&unknown, files()));
    assert_eq!(
        refused.details,
        ["tools/pm/roles.toml line 69: general-purpose-x is not a built-in agent type of Claude Code (only general-purpose)"]
    );
    // Its file still belongs to it and its frontmatter is checked.
    let bad = with_file(&files(), "general-purpose-x", "---\nname: other\ndescription: x\n---\n");
    let refused = test.refused("server", load(&unknown, bad));
    assert_eq!(
        refused.details,
        [
            ".claude/agents/general-purpose-x.md line 2: name is other, the file is general-purpose-x.md",
            "tools/pm/roles.toml line 69: general-purpose-x is not a built-in agent type of Claude Code (only general-purpose)",
        ]
    );

    // A file of a built-in type is always a fault, also when a role says builtin = true.
    let refused = test.refused(
        "server",
        load(ROLES, with_file(&files(), "general-purpose", good)),
    );
    assert_eq!(
        refused.details,
        [".claude/agents/general-purpose.md: shadows the built-in general-purpose"]
    );
    // And also when no role has that type.
    let no_helper = ROLES
        .lines()
        .filter(|l| !l.starts_with("helper ="))
        .collect::<Vec<_>>()
        .join("\n");
    let mut empty = Test::empty();
    let refused = empty.refused(
        "server",
        load(&no_helper, with_file(&files(), "general-purpose", good)),
    );
    assert_eq!(
        refused.details,
        [".claude/agents/general-purpose.md: shadows the built-in general-purpose"]
    );

    // A bad `agent`: only its line, and its file belongs to no role.
    for (agent, role_line) in [
        ("", "tools/pm/roles.toml line 57: agent is empty"),
        ("   ", "tools/pm/roles.toml line 57: agent is empty"),
        (
            "runtime_engineer",
            "tools/pm/roles.toml line 57: agent runtime_engineer has a character other than small letters, digits and dashes",
        ),
    ] {
        let line = ROLES
            .lines()
            .find(|l| l.starts_with("runtime-engineer ="))
            .unwrap();
        let changed = line.trim_end().trim_end_matches('}') .to_owned();
        let changed = format!("{changed}, agent = \"{agent}\" }}");
        let text = ROLES.replace(line, &changed);
        let refused = test.refused("server", load(&text, files()));
        assert_eq!(
            refused.details,
            [
                ".claude/agents/runtime-engineer.md: this agent belongs to no role in roles.toml",
                role_line
            ]
        );
        assert_eq!(refused.message, refused.details[0]);
        let refused = test.refused(
            "server",
            load(&text, without(&files(), "runtime-engineer")),
        );
        assert_eq!(refused.details, [role_line]);
    }
}

/// C6: two or more roles with one agent type, each later naming the first.
#[test]
fn two_roles_with_one_agent_type() {
    let mut test = Test::new();
    let added = format!(
        "{ROLES}a = {{ label = \"甲\", short = \"aa\", set = \"author\", agent = \"x\" }}\nb = {{ label = \"乙\", short = \"bb\", set = \"author\", agent = \"x\" }}\nc = {{ label = \"丙\", short = \"cc\", set = \"author\", agent = \"x\" }}\n"
    );
    let good = with_file(&files(), "x", "---\nname: x\ndescription: x\n---\n");
    let refused = test.refused("server", load(&added, good.clone()));
    assert_eq!(
        refused.details,
        [
            "tools/pm/roles.toml line 71: b runs as x, which a already runs as at line 70",
            "tools/pm/roles.toml line 72: c runs as x, which a already runs as at line 70",
        ]
    );
    // Without x.md: one missing-file line for the first, and a runs-as line for each later.
    let refused = test.refused("server", load(&added, files()));
    assert_eq!(
        refused.details,
        [
            "tools/pm/roles.toml line 70: a runs as x, but .claude/agents/x.md is not there",
            "tools/pm/roles.toml line 71: b runs as x, which a already runs as at line 70",
            "tools/pm/roles.toml line 72: c runs as x, which a already runs as at line 70",
        ]
    );
    // The first is by entry line, not by name.
    let reversed = format!(
        "{ROLES}zeta = {{ label = \"甲\", short = \"aa\", set = \"author\", agent = \"x\" }}\nalpha = {{ label = \"乙\", short = \"bb\", set = \"author\", agent = \"x\" }}\n"
    );
    let refused = test.refused("server", load(&reversed, good));
    assert_eq!(
        refused.details,
        ["tools/pm/roles.toml line 71: alpha runs as x, which zeta already runs as at line 70"]
    );
    // Two roles both a built-in type: the second gets the runs-as line and no missing-file line.
    let two_builtin = format!(
        "{ROLES}h2 = {{ label = \"助手二\", short = \"h2\", set = \"helper\", agent = \"general-purpose\", builtin = true }}\n"
    );
    let refused = test.refused("server", load(&two_builtin, files()));
    assert_eq!(
        refused.details,
        ["tools/pm/roles.toml line 70: h2 runs as general-purpose, which helper already runs as at line 69"]
    );
}

/// C7: a role of the table left out of `roles.toml`, and `former`.
#[test]
fn a_role_left_out_and_former() {
    let mut test = Test::new();
    let omitted = ROLES
        .lines()
        .filter(|l| !l.starts_with("runtime-engineer ="))
        .collect::<Vec<_>>()
        .join("\n");
    let missing = "roles.toml: the role runtime-engineer is missing. It has users or a history: leave it in, and retire them.";
    let refused = test.refused("server", load(&omitted, files()));
    assert_eq!(refused.details, [missing]);
    let refused = test.refused("server", load(&omitted, without(&files(), "runtime-engineer")));
    assert_eq!(refused.details, [missing]);

    // A file of the missing role gets no belongs-to-no-role line, its frontmatter faults still stand.
    let bad = with_file(&files(), "runtime-engineer", "---\nname: other\ndescription: x\n---\n");
    let refused = test.refused("server", load(&omitted, bad));
    assert_eq!(
        refused.details,
        [
            ".claude/agents/runtime-engineer.md line 2: name is other, the file is runtime-engineer.md",
            missing
        ]
    );

    // `former` in the table is removed without a fault; a file former.md belongs to no role.
    let former_file = "---\nname: former\ndescription: x\n---\n";
    let with_former_role = format!(
        "{ROLES}former = {{ label = \"旧\", short = \"former\", set = \"helper\" }}\n"
    );
    let former_agents = with_file(&files(), "former", former_file);
    test.done("server", load(&with_former_role, former_agents.clone()));
    assert!(test.tables()["role"].iter().any(|r| r["name"] == json!("former")));
    // Still there: the load takes the roles of roles.toml, which has no former, and removes it; the file belongs to no role.
    let refused = test.refused("server", load(ROLES, former_agents));
    assert_eq!(
        refused.details,
        [".claude/agents/former.md: this agent belongs to no role in roles.toml"]
    );
    test.done("server", load(ROLES, files()));
    assert!(test.tables()["role"].iter().all(|r| r["name"] != json!("former")));
}

/// 2.7: a good load removes the agent rows of the types no longer among the files.
#[test]
fn agent_rows_of_types_no_longer_there_are_removed() {
    let mut test = Test::new();
    let text = |agent: &str| {
        format!("{ROLES}a = {{ label = \"甲\", short = \"aa\", set = \"author\", agent = \"{agent}\" }}\n")
    };
    let file = |name: &str| format!("---\nname: {name}\ndescription: x\n---\n");
    let names = |test: &Test| -> Vec<String> {
        test.tables()["agent"]
            .iter()
            .filter_map(|r| r["name"].as_str().map(str::to_owned))
            .collect()
    };
    test.done("server", load(&text("x"), with_file(&files(), "x", &file("x"))));
    assert!(names(&test).contains(&"x".to_owned()), "{:?}", names(&test));
    // The role now runs as y and x.md is gone: the row x is removed with it.
    let swapped = with_file(&without(&files(), "x"), "y", &file("y"));
    test.done("server", load(&text("y"), swapped));
    let after = names(&test);
    assert!(after.contains(&"y".to_owned()), "{after:?}");
    assert!(!after.contains(&"x".to_owned()), "{after:?}");
    assert_eq!(after.len(), 21);
}

/// C8: all faults at once, sorted by their whole line without repeats; a TOML fault is that one line alone.
#[test]
fn all_faults_at_once_and_roles_parse_first() {
    let mut test = Test::new();
    let text = format!(
        "{ROLES}a = {{ label = \"甲\", short = \"aa\", set = \"author\", agent = \"x\" }}\nb = {{ label = \"乙\", short = \"bb\", set = \"author\", agent = \"x\" }}\n"
    );
    let mut list = with_file(&files(), "foo", "---\nname: foo\ndescription: x\n---\n");
    list = with_file(&list, "runtime-engineer", "---\nname: other\n---\n");
    list = without(&list, "grammar-engineer");
    let refused = test.refused("server", load(&text, list));
    let expected = vec![
        ".claude/agents/foo.md: this agent belongs to no role in roles.toml".to_owned(),
        ".claude/agents/runtime-engineer.md line 2: name is other, the file is runtime-engineer.md".to_owned(),
        ".claude/agents/runtime-engineer.md: description is missing".to_owned(),
        "tools/pm/roles.toml line 58: grammar-engineer runs as grammar-engineer, but .claude/agents/grammar-engineer.md is not there".to_owned(),
        "tools/pm/roles.toml line 70: a runs as x, but .claude/agents/x.md is not there".to_owned(),
        "tools/pm/roles.toml line 71: b runs as x, which a already runs as at line 70".to_owned(),
    ];
    assert_eq!(refused.details, expected);
    assert_eq!(refused.message, expected[0]);

    // Roles::parse first: bad TOML, a set not declared and a bad short are one line and no agent-file check runs.
    let extra = with_file(&files(), "foo", "---\nname: foo\ndescription: x\n---\n");
    let bad_toml = ROLES.replace(
        "helper = { label = \"助手\", short = \"helper\", set = \"helper\", agent = \"general-purpose\", builtin = true }",
        "helper = { label = \"助手\", short = \"helper\", set = \"helper\", agent = 3 }",
    );
    let refused = test.refused("server", load(&bad_toml, extra.clone()));
    assert!(refused.message.starts_with("roles.toml: "), "{refused}");
    assert!(refused.details.is_empty());
    let bad_builtin = ROLES.replace("builtin = true", "builtin = \"yes\"");
    let refused = test.refused("server", load(&bad_builtin, extra.clone()));
    assert!(refused.message.starts_with("roles.toml: "), "{refused}");
    assert!(refused.details.is_empty());
    let unknown_key = ROLES.replace("set = \"helper\"", "set = \"helper\", cook = true");
    let refused = test.refused("server", load(&unknown_key, extra.clone()));
    assert!(refused.message.starts_with("roles.toml: "), "{refused}");
    assert!(refused.details.is_empty());
    let bad_set = ROLES.replace("set = \"helper\"", "set = \"cook\"");
    let refused = test.refused("server", load(&bad_set, extra.clone()));
    assert_eq!(refused.message, "roles.toml: the set cook of helper is not there.");
    assert!(refused.details.is_empty());
    let bad_short = ROLES.replace("short = \"java\"", "short = \"J-1\"");
    let refused = test.refused("server", load(&bad_short, extra));
    assert_eq!(
        refused.message,
        "roles.toml: short of java-engineer has only small letters and digits: it begins the ids of users."
    );
    assert!(refused.details.is_empty());
}

/// C9: a good set after a refused one loads and clears the fault.
#[test]
fn a_good_set_after_a_refused_one() {
    let mut test = Test::new();
    let before = test.tables();
    let refused = test.refused("server", load(ROLES, without(&files(), "runtime-engineer")));
    assert!(!refused.details.is_empty());
    assert_eq!(test.tables(), before);
    test.done("server", load(ROLES, files()));
    assert_eq!(test.tables()["role"].len(), 21);
    assert_eq!(test.tables()["agent"].len(), 20);
}

/// C13: the frontmatter forms and edge values.
#[test]
fn frontmatter_forms_and_edge_values() {
    let mut test = Test::new();
    let keep = "name: runtime-engineer\n";
    let variants: Vec<(&str, String, (Value, Value, Value, Value))> = vec![
        (
            "comma list and block list",
            format!("---\n{keep}description: \"quoted, plain\"\ntools: Read, Grep, Glob\nskills:\n  - a\n  - b\nmodel: sonnet\n---\n"),
            (
                json!("quoted, plain"),
                json!(["Read", "Grep", "Glob"]),
                json!("sonnet"),
                json!(["a", "b"]),
            ),
        ),
        (
            "inline list and [ ]",
            format!("---\n{keep}description: x\ntools: [Read, Grep]\nskills: [ ]\n---\n"),
            (json!("x"), json!(["Read", "Grep"]), Value::Null, json!([])),
        ),
        (
            "tools: [] and skills absent",
            format!("---\n{keep}description: x\ntools: []\n---\n"),
            (json!("x"), json!([]), Value::Null, json!([])),
        ),
        (
            "tools absent",
            format!("---\n{keep}description: x\n---\n"),
            (json!("x"), Value::Null, Value::Null, json!([])),
        ),
        (
            "CRLF and escapes",
            format!("---\r\n{keep}description: \"a \\\\ b \\\" c\"\r\ntools: 'it''s'\r\nmodel: \"\"\r\n---\r\n"),
            (json!("a \\ b \" c"), json!(["it's"]), Value::Null, json!([])),
        ),
        (
            "single-quoted",
            format!("---\n{keep}description: 'it''s'\n---\n"),
            (json!("it's"), Value::Null, Value::Null, json!([])),
        ),
        (
            "unknown key and its block end at the next column-0 line",
            format!("---\n{keep}note:\n  - one\n  - two\ndescription: x\n---\nbody\n"),
            (json!("x"), Value::Null, Value::Null, json!([])),
        ),
    ];
    for (why, text, expected) in variants {
        test.done(
            "server",
            load(ROLES, with_file(&files(), "runtime-engineer", &text)),
        );
        assert_eq!(agent_json(&test, "runtime-engineer"), expected, "{why}");
    }

    let faults: Vec<(&str, String, &str)> = vec![
        (
            "tools: alone",
            format!("---\n{keep}description: x\ntools:\n---\n"),
            ".claude/agents/runtime-engineer.md line 4: tools has no value",
        ),
        (
            "tools: Read, (empty item)",
            format!("---\n{keep}description: x\ntools: Read, \n---\n"),
            ".claude/agents/runtime-engineer.md line 4: tools has an empty item",
        ),
        (
            "block item - alone",
            format!("---\n{keep}description: x\ntools:\n  - Read\n  -\n---\n"),
            ".claude/agents/runtime-engineer.md line 4: tools has an empty item",
        ),
        (
            "inline list with no closing bracket",
            format!("---\n{keep}description: x\ntools: [Read, Grep\n---\n"),
            ".claude/agents/runtime-engineer.md line 4: tools has no closing bracket",
        ),
        (
            "description with no closing quote",
            format!("---\n{keep}description: \"abc\n---\n"),
            ".claude/agents/runtime-engineer.md line 3: description has no closing quote",
        ),
        (
            "model is a list",
            format!("---\n{keep}description: x\nmodel: [a]\n---\n"),
            ".claude/agents/runtime-engineer.md line 4: model is not a single value",
        ),
        (
            "nested block under tools",
            format!("---\n{keep}description: x\ntools:\n  Read: yes\n---\n"),
            ".claude/agents/runtime-engineer.md line 4: tools is not a list",
        ),
        (
            "column-0 bare word",
            format!("---\n{keep}oops\ndescription: x\n---\n"),
            ".claude/agents/runtime-engineer.md line 3: not key: value",
        ),
        (
            "column-0 - item",
            format!("---\n{keep}- item\ndescription: x\n---\n"),
            ".claude/agents/runtime-engineer.md line 3: not key: value",
        ),
        (
            "indented line before any key",
            format!("---\n  stray: x\n{keep}description: x\n---\n"),
            ".claude/agents/runtime-engineer.md line 2: not key: value",
        ),
        (
            "key given twice",
            format!("---\n{keep}description: x\ntools: Read\ntools: Grep\n---\n"),
            ".claude/agents/runtime-engineer.md line 5: tools is given twice",
        ),
    ];
    for (why, text, line) in faults {
        let refused = test.refused(
            "server",
            load(ROLES, with_file(&files(), "runtime-engineer", &text)),
        );
        assert_eq!(refused.details, [line], "{why}");
    }
}

/// C21: `agents: None` skips the roles' agent types and the agent files, and still tells a role of the table left out.
#[test]
fn load_roles_without_agents() {
    let mut test = Test::new();
    let before_agents = test.tables()["agent"].clone();
    let none = Request::LoadRoles {
        text: ROLES.into(),
        agents: None,
    };
    test.done("server", none.clone());
    assert_eq!(test.tables()["agent"], before_agents);
    assert_eq!(test.tables()["role"].len(), 21);

    // Bad agent type and built-in rules are not looked for.
    let odd = ROLES
        .replace(
            "agent = \"general-purpose\", builtin = true",
            "agent = \"bad_type\", builtin = true",
        )
        .replace(
            "runtime-engineer = { label = \"运行时工程师\", short = \"runtime\", set = \"author\" }",
            "runtime-engineer = { label = \"运行时工程师\", short = \"runtime\", set = \"author\", agent = \"\" }",
        );
    test.done(
        "server",
        Request::LoadRoles {
            text: odd,
            agents: None,
        },
    );
    // Roles::parse and the role-table removal check still refuse, with one line and empty details.
    let refused = test.refused(
        "server",
        Request::LoadRoles {
            text: ROLES.replace("set = \"helper\"", "set = \"cook\""),
            agents: None,
        },
    );
    assert_eq!(refused.message, "roles.toml: the set cook of helper is not there.");
    assert!(refused.details.is_empty());
    let omitted = ROLES
        .lines()
        .filter(|l| !l.starts_with("runtime-engineer ="))
        .collect::<Vec<_>>()
        .join("\n");
    let refused = test.refused(
        "server",
        Request::LoadRoles {
            text: omitted,
            agents: None,
        },
    );
    assert_eq!(
        refused.details,
        ["roles.toml: the role runtime-engineer is missing. It has users or a history: leave it in, and retire them."]
    );
}

/// C21: `Some([])` refuses every non-builtin role, with its missing-file line.
#[test]
fn load_roles_with_no_agent_files() {
    let mut test = Test::new();
    let refused = test.refused("server", load(ROLES, Vec::new()));
    assert!(!refused.details.iter().any(|l| l.contains("helper")));
    assert!(refused.details.iter().any(|l| l
        == "tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there"));
    assert_eq!(refused.details.len(), 20);
}

/// C19: a database of the form before the agent table is migrated with `agent` null, `builtin` 0 and no `agent` rows.
#[test]
fn a_database_before_the_agent_table() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("pm.db");
    let old = rusqlite::Connection::open(&path).unwrap();
    for form in [
        include_str!("../migrations/0003.sql"),
        include_str!("../migrations/0004.sql"),
        include_str!("../migrations/0005.sql"),
    ] {
        old.execute_batch(form).unwrap();
    }
    old.pragma_update(None, "user_version", 5).unwrap();
    old.execute_batch(
        "INSERT INTO role (name, label, short, single, permission_set) VALUES ('runtime-engineer', '运行时工程师', 'runtime', 0, 'author'), ('helper', '助手', 'helper', 0, 'helper');
         INSERT INTO user (id, kind, name, role, active, created) VALUES ('human', 'human', '用户', NULL, 1, 1), ('server', 'system', '服务', NULL, 1, 1), ('pool', 'system', '测试机池', NULL, 1, 1), ('runtime-a', 'agent', '运行时甲', 'runtime-engineer', 1, 2);",
    )
    .unwrap();
    drop(old);
    let mut store = pm_core::Store::open(&path).unwrap();
    // The database was migrated to the newest form, with the old roles unchanged.
    let reader = store.reader().unwrap();
    let connection = reader.connection();
    let roles: Vec<(String, Option<String>, i64)> = connection
        .prepare("SELECT name, agent, builtin FROM role ORDER BY name")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        roles,
        [
            ("helper".to_owned(), None, 0),
            ("runtime-engineer".to_owned(), None, 0),
        ]
    );
    let agents: i64 = connection
        .query_row("SELECT count(*) FROM agent", [], |r| r.get(0))
        .unwrap();
    assert_eq!(agents, 0);
    drop(reader);
    // A good load from the repository fills the agent rows.
    let server = pm_api::Actor {
        user: "server".into(),
        run: None,
    };
    let done = store
        .change(&server, None, &load(ROLES, files()), None)
        .unwrap();
    assert_eq!(done.id, "roles");
    let reader = store.reader().unwrap();
    let agents: i64 = reader
        .connection()
        .query_row("SELECT count(*) FROM agent", [], |r| r.get(0))
        .unwrap();
    assert_eq!(agents, 20);
}

/// C20: a made role with `agent = "x"` maps `x` to it, and a type of no role keeps its word.
#[test]
fn role_of_agent_reads_the_loaded_roles() {
    let text = format!(
        "{ROLES}made = {{ label = \"造\", short = \"made\", set = \"author\", agent = \"x\" }}\n"
    );
    let mut test = Test::empty();
    test.done(
        "server",
        load(
            &text,
            with_file(&files(), "x", "---\nname: x\ndescription: x\n---\n"),
        ),
    );
    let roles = Roles::parse(&text).unwrap();
    assert_eq!(roles.role_of_agent("x"), Some("made"));
    assert_eq!(roles.role_of_agent("general-purpose"), Some("helper"));
    assert_eq!(roles.role_of_agent("else"), None);
}

/// C14: a role without an `agent` row (a migrated database, or a load without files) carries `type` and `builtin` from its
/// role row; path, description, tools, model are null and skills empty.
#[test]
fn a_role_without_an_agent_row_is_shown_from_its_role() {
    use pm_core::Agents;
    use pm_core::board::{Around, Epics};
    use std::collections::HashMap;
    let mut test = Test::empty();
    test.done(
        "server",
        Request::LoadRoles {
            text: ROLES.into(),
            agents: None,
        },
    );
    let reader = test.store.reader().unwrap();
    let around = Around {
        agents: &Agents(test.folder.path().join("projects")),
        epics: &Epics::default(),
        workflow_fault: None,
        roles_fault: None,
        ledger: &test.folder.path().join("ledger"),
        repository: &test.folder.path().join("ledger"),
        tests: Default::default(),
        now: 0,
    };
    let people = reader.people(&around, &HashMap::new()).unwrap();
    let runtime = people
        .roles
        .iter()
        .find(|r| r.role.id == "runtime-engineer")
        .unwrap();
    assert_eq!(
        runtime.agent,
        pm_api::people::AgentInfo {
            kind: "runtime-engineer".into(),
            builtin: false,
            path: None,
            description: None,
            tools: None,
            model: None,
            skills: Vec::new(),
        }
    );
    let helper = people.roles.iter().find(|r| r.role.id == "helper").unwrap();
    assert_eq!(
        (helper.agent.kind.as_str(), helper.agent.builtin),
        ("general-purpose", true)
    );
    assert_eq!(helper.agent.path, None);
    // The role page takes the same metadata from the role row.
    let page = reader.role_page("helper", &around, &HashMap::new()).unwrap();
    assert_eq!(page.agent.kind, "general-purpose");
    assert_eq!(page.agent.builtin, true);
    assert_eq!(reader.role_page("none-such", &around, &HashMap::new()).unwrap_err().message, "There is no role none-such.");
}

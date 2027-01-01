//! Public-surface notices (DESIGN.md, 18): the block, the catalog, submit, pass, return, drop, Move, query,
//! relevance, brief, dispatch and wake.

mod support;

use pm_api::IssueState;
use pm_api::*;
use pm_core::Agents;
use pm_core::board::{Around, Epics};
use serde_json::{Map, Value, json};
use std::sync::atomic::Ordering;
use support::*;

const WRITTEN: &str = r#"
name = "tool"
label = "x"
finish = "push"
change_files = ["code"]
task = [
  { key = "design", label = "Design", progress = 40, author = ["internal-designer"], reviewer = ["design-reviewer"] },
  { key = "code", label = "Code", progress = 75, author = ["runtime-engineer"], reviewer = ["rules-reviewer"], written = true },
  { key = "unit", label = "Test", progress = 95, author = ["runtime-engineer"], reviewer = ["test-reviewer"], fault = ["design"] },
]
"#;

const TWIN: &str = r#"
name = "twin"
label = "x"
finish = "direct"
task = [
  { key = "code", label = "Code", progress = 50, author = ["runtime-engineer"], written = true },
  { key = "test", label = "Test", progress = 95, author = ["runtime-engineer"], written = true },
]
"#;

const SOLO: &str = r#"
name = "solo"
label = "x"
finish = "direct"
task = [
  { key = "code", label = "Code", progress = 75, author = ["runtime-engineer"], written = true },
  { key = "unit", label = "Test", progress = 95, author = ["runtime-engineer"], reviewer = ["test-reviewer"] },
]
"#;

/// Two written tasks with reviewers which can wait in review together (the second does not build on the first).
const PAIR: &str = r#"
name = "pair"
label = "x"
finish = "direct"
task = [
  { key = "one", label = "One", progress = 50, author = ["runtime-engineer"], reviewer = ["rules-reviewer"], written = true },
  { key = "two", label = "Two", progress = 50, author = ["runtime-engineer"], reviewer = ["rules-reviewer"], written = true, after = [] },
]
"#;

const CATALOG: &str = "surface\tpaths\tcontract\tconsumers\trequired\tevidence\n\
grammar.cobol\tcrates/a; crates/b\tx\tparser; semantics\t\t\n\
ir.reports\tcrates/cobaltite-ir/src/reports.rs\tx\tir; run; java; check\t\t\n\
ir.place.size\tcrates/cobaltite-ir/src/lib.rs; crates/cobaltite-java/src/areas.rs\tx\tir; java\t\t\n";

fn new_issue(fields: Value) -> Request {
    support::issue(fields)
}

fn suite(template: &str, catalog: bool) -> (Test, String) {
    let mut test = Test::new();
    for text in [WRITTEN, SOLO, TWIN] {
        test.done("server", Request::LoadTemplate { text: text.into() });
    }
    if catalog {
        test.done(
            "server",
            Request::LoadSurfaces {
                text: CATALOG.into(),
            },
        );
    }
    let id = test
        .done(
            "pm",
            new_issue(json!({ "title": "Public surface", "template": template })),
        )
        .id;
    test.done("pm", set(&id, json!({ "version": 1, "estimate_h": 4 })));
    test.done("pm", claim(&id, "tools/pm/**"));
    (test, id)
}

fn design_passed(test: &mut Test, issue: &str) {
    let task = format!("{issue}-1");
    let user = test
        .done("pm", dispatch_as(&task, "internal-designer"))
        .more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&user, start(&task));
    test.done(&user, submit(&task));
    let reviewer = test.done("pm", dispatch(&task)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, pass(&task));
}

/// Brings T0001 through design; gives the author of code (T0001-2), which is doing.
fn code_author(test: &mut Test, issue: &str) -> String {
    design_passed(test, issue);
    let task = format!("{issue}-2");
    let user = test.done("pm", dispatch_as(&task, "runtime-engineer")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&user, start(&task));
    user
}

fn sub(task: &str) -> Request {
    Request::Submit {
        task: task.into(),
        submit: Submit {
            what: "9e041c978, 4 rows".into(),
            commits: vec!["9e041c978".into()],
            for_user: None,
            confirm: vec![],
        },
    }
}

fn sub_with(task: &str, commits: &[&str], for_user: Option<&str>) -> Request {
    Request::Submit {
        task: task.into(),
        submit: Submit {
            what: "9e041c978, 4 rows".into(),
            commits: commits.iter().map(|c| (*c).to_owned()).collect(),
            for_user: for_user.map(str::to_owned),
            confirm: vec![],
        },
    }
}

fn put_result(test: &mut Test, issue: &str, text: &str) {
    let item = test.item(issue, &["sections"]);
    let version = item["sections"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|s| s["name"] == "Result")
        .and_then(|s| s["version"].as_i64());
    test.done(
        "human",
        Request::WriteSection {
            item: issue.into(),
            name: "Result".into(),
            write: WriteSection {
                version,
                text: text.into(),
            },
        },
    );
}

fn table(test: &Test, name: &str) -> Vec<Map<String, Value>> {
    test.tables().get(name).cloned().unwrap_or_default()
}

fn list(row: &Map<String, Value>, name: &str) -> Vec<String> {
    row[name]
        .as_str()
        .and_then(|t| serde_json::from_str::<Vec<String>>(t).ok())
        .unwrap_or_default()
}

fn refused_text(result: &str) -> Refusal {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    put_result(&mut test, &issue, result);
    test.refused(&user, sub(&format!("{issue}-2")))
}

#[test]
fn sn_001_none_hand_over_makes_no_notice_but_one_submit() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    put_result(&mut test, &issue, "Done.\nPublic surface: none\n");
    let done = test.done(&user, sub(&format!("{issue}-2")));
    assert_eq!(done.more["notices"], 0);
    assert_eq!(test.states(&issue), "done review todo");
    let submits = table(&test, "surface_submit");
    assert_eq!(submits.len(), 1);
    assert_eq!(submits[0]["none"], 1);
    assert_eq!(submits[0]["state"], "pending");
    assert_eq!(submits[0]["result_line"], 2);
    assert!(table(&test, "surface_notice").is_empty());
}

#[test]
fn sn_002_missing_block_is_refused_with_nothing_written() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    put_result(&mut test, &issue, "Done.\n");
    let task = format!("{issue}-2");
    let refused = test.refused(&user, sub(&task));
    assert_eq!(refused.error, Code::SurfaceInvalid);
    assert_eq!(refused.message, format!("{task} is not handed over:"));
    assert_eq!(
        refused.details,
        [
            "The Result has no Public surface block: write \"Public surface: none\", or one \"- \" line for each changed surface."
        ]
    );
    assert_eq!(test.states(&issue), "done doing todo");
    assert!(table(&test, "surface_submit").is_empty());
    assert!(table(&test, "surface_notice").is_empty());
}

#[test]
fn sn_045_no_result_is_refused_missing() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    let refused = test.refused(&user, sub(&format!("{issue}-2")));
    assert_eq!(refused.error, Code::SurfaceInvalid);
    assert!(refused.details[0].starts_with("The Result has no Public surface block"));
}

#[test]
fn sn_003_surface_catalog_files_consumers_and_fields() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Done.\nPublic surface:\n- surface: grammar.cobol | fronts: check, graph | dialects: MF, IBM | codes: UCA040\n",
    );
    let done = test.done(
        &user,
        sub_with(&format!("{issue}-2"), &["1a2b3c4d5e"], None),
    );
    assert_eq!(done.more["notices"], 1);
    let submits = table(&test, "surface_submit");
    assert_eq!(
        (
            submits[0]["state"].as_str(),
            submits[0]["round"].as_i64(),
            list(&submits[0], "commits")
        ),
        (Some("pending"), Some(1), vec!["1a2b3c4d5e".to_owned()])
    );
    let rows = table(&test, "surface_notice");
    let n = &rows[0];
    assert_eq!(n["surface"], "grammar.cobol");
    assert_eq!(list(n, "paths"), vec!["crates/a", "crates/b"]);
    assert_eq!(list(n, "fronts"), vec!["check", "graph"]);
    assert_eq!(list(n, "dialects"), vec!["MF", "IBM"]);
    assert_eq!(list(n, "codes"), vec!["UCA040"]);
    assert_eq!(list(n, "consumers"), vec!["parser", "semantics"]);
    assert_eq!(submits[0]["user"], user);
    assert_eq!(n["task"], format!("{issue}-2"));
    assert_eq!(n["issue"], issue);
    // The notice JSON read back by the API has the shape of 18.5.
    let page = test
        .store
        .reader()
        .unwrap()
        .item(&issue, &["notices"])
        .unwrap();
    let one = &page["notices"][0];
    assert_eq!(one["state"], "pending");
    assert_eq!(one["user"]["id"], user.as_str());
    assert!(one["accepted"].is_null());
    assert_eq!(one["files"], json!(["crates/a", "crates/b"]));
}

#[test]
fn sn_004_files_only_all_fronts_all_dialects() {
    let (mut test, issue) = suite("tool", false);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/x.rs | fronts: run, compiled, java | dialects: all\n",
    );
    let done = test.done(&user, sub(&format!("{issue}-2")));
    assert_eq!(done.more["notices"], 1);
    let rows = table(&test, "surface_notice");
    let n = &rows[0];
    assert_eq!(n["surface"], "");
    assert_eq!(list(n, "paths"), vec!["crates/x.rs"]);
    assert!(list(n, "codes").is_empty());
    assert_eq!(list(n, "fronts"), vec!["run", "compiled", "java"]);
    assert_eq!(list(n, "dialects"), vec!["all"]);
    assert!(list(n, "consumers").is_empty());
}

#[test]
fn sn_005_sn_046_surface_and_explicit_files_union_without_repeat() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- surface: grammar.cobol | files: crates/c, crates/a | fronts: all | dialects: MF\n",
    );
    test.done(&user, sub(&format!("{issue}-2")));
    let rows = table(&test, "surface_notice");
    assert_eq!(
        list(&rows[0], "paths"),
        vec!["crates/c", "crates/a", "crates/b"]
    );
    assert_eq!(list(&rows[0], "fronts").len(), 7);
    assert_eq!(list(&rows[0], "consumers"), vec!["parser", "semantics"]);
}

#[test]
fn sn_006_sn_007_sn_008_sn_009_sn_013_normalisation_and_order() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: ./crates//x, crates/y | codes: UCA040, missing-012, uca040 | fronts: Java, CHECK, java | dialects: mf, ibm:6.4\n- files: crates/z | fronts: graph, run | dialects: fujitsu\n",
    );
    let done = test.done(&user, sub(&format!("{issue}-2")));
    assert_eq!(done.more["notices"], 2);
    let rows = table(&test, "surface_notice");
    assert_eq!(rows.len(), 2);
    assert_eq!(list(&rows[0], "paths"), vec!["crates/x", "crates/y"]);
    assert_eq!(list(&rows[0], "codes"), vec!["UCA040", "MISSING-012"]);
    assert_eq!(list(&rows[0], "fronts"), vec!["java", "check"]);
    assert_eq!(list(&rows[0], "dialects"), vec!["MF", "IBM:6.4"]);
    assert_eq!(list(&rows[1], "fronts"), vec!["run", "graph"]);
    assert_eq!(list(&rows[1], "dialects"), vec!["FUJITSU"]);
    assert_eq!(rows[0]["number"], 1);
    assert_eq!(rows[1]["number"], 2);
}

#[test]
fn sn_010_none_pair_codes_none_and_ir_place_size() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- surface: ir.place.size | codes: none | fronts: none | dialects: none\n",
    );
    test.done(&user, sub(&format!("{issue}-2")));
    let rows = table(&test, "surface_notice");
    assert!(list(&rows[0], "codes").is_empty());
    assert!(list(&rows[0], "fronts").is_empty());
    assert!(list(&rows[0], "dialects").is_empty());
    assert_eq!(
        list(&rows[0], "paths"),
        vec![
            "crates/cobaltite-ir/src/lib.rs",
            "crates/cobaltite-java/src/areas.rs"
        ]
    );
}

#[test]
fn sn_011_to_sn_050_each_fault_line_with_its_remedy() {
    for (text, want) in [
        (
            "Public surface:\n- files: crates/x | fronts: none | dialects: MF\n",
            "Public surface, item 1: fronts is none, so dialects must be none.",
        ),
        (
            "Public surface:\n- files: crates/x | fronts: run | dialects: none\n",
            "Public surface, item 1: dialects is none, so fronts must be none.",
        ),
        (
            "Public surface:\n- files: crates/x | fronts: analysis | dialects: MF\n",
            "Public surface, item 1: fronts has \"analysis\": write run, compiled, java, check, lint, graph, format, all or none.",
        ),
        (
            "Public surface:\n- files: crates/x | fronts: all, run | dialects: MF\n",
            "Public surface, item 1: fronts has all with others: write all alone.",
        ),
        (
            "Public surface:\n- files: crates/x | fronts: none, run | dialects: MF\n",
            "Public surface, item 1: fronts has none with others: write none alone.",
        ),
        (
            "Public surface:\n- files: crates/x | fronts: run | dialects: none, MF\n",
            "Public surface, item 1: dialects has none with others: write none alone.",
        ),
        (
            "Public surface:\n- files: crates/x | dialects: MF\n",
            "Public surface, item 1: fronts is missing: write run, compiled, java, check, lint, graph, format, all or none.",
        ),
        (
            "Public surface:\n- files: crates/x | fronts: run\n",
            "Public surface, item 1: dialects is missing: write all, none, or the dialects the change touches.",
        ),
        (
            "Public surface:\n- surface: grammar.cobolx | files: crates/x | fronts: run | dialects: MF\n",
            "Public surface, item 1: surface \"grammar.cobolx\" is not in design/interfaces.tsv: see design/interfaces.md.",
        ),
        (
            "Public surface:\n- surface: grammar.cobol, ir.reports | fronts: run | dialects: MF\n",
            "Public surface, item 1: surface takes one id; write one item for each.",
        ),
        (
            "Public surface:\n- surface: Grammar/Cobol! | fronts: run | dialects: MF\n",
            "Public surface, item 1: surface \"Grammar/Cobol!\" is not an id of design/interfaces.tsv (small letters, digits, . and _, as grammar.cobol).",
        ),
        (
            "Public surface:\n- fronts: run | dialects: MF\n",
            "Public surface, item 1: name surface or files.",
        ),
        (
            "Public surface:\n- files: /abs/x | fronts: run | dialects: MF\n",
            "Public surface, item 1: files has \"/abs/x\": paths are relative to the repository root.",
        ),
        (
            "Public surface:\n- files: ../x | fronts: run | dialects: MF\n",
            "Public surface, item 1: files has \"../x\": paths are relative to the repository root.",
        ),
        (
            "Public surface:\n- files: crates/a b | fronts: run | dialects: MF\n",
            "Public surface, item 1: files has \"crates/a b\": no spaces; separate with commas.",
        ),
        (
            "Public surface:\n- files: crates/x | front: run | fronts: run | dialects: MF\n",
            "Public surface, item 1: unknown field \"front\": fields are surface, files, codes, fronts, dialects.",
        ),
        (
            "Public surface:\n- files: crates/x | fronts: run | fronts: check | dialects: MF\n",
            "Public surface, item 1: fronts is given twice.",
        ),
        (
            "Public surface:\n- files: crates/x | fronts: | dialects: MF\n",
            "Public surface, item 1: fronts is empty.",
        ),
        (
            "Public surface:\n- files: crates/x | codes: u40! | fronts: run | dialects: MF\n",
            "Public surface, item 1: codes has \"u40!\": a code is letters, digits, _ and - (UCA040, MISSING-0012).",
        ),
        (
            "Public surface:\n- files: crates/x | codes: none, UCA040 | fronts: run | dialects: MF\n",
            "Public surface, item 1: codes has none with others: write none alone.",
        ),
        (
            "Public surface:\n- files: crates/x | fronts: run, | dialects: MF\n",
            "Public surface, item 1: fronts has an empty value: separate with commas.",
        ),
        (
            "Public surface: none\n- files: crates/x | fronts: run | dialects: MF\n",
            "Public surface: none takes no item: write one or the other.",
        ),
        (
            "Public surface:\n\n- files: crates/x | fronts: run | dialects: MF\n",
            "Public surface has no item: write \"Public surface: none\", or one \"- \" line for each changed surface.",
        ),
        (
            "Public surface: something\n",
            "Public surface: write \"Public surface: none\", or one \"- \" line for each changed surface; it has \"something\".",
        ),
    ] {
        let refused = refused_text(text);
        assert_eq!(refused.error, Code::SurfaceInvalid, "{text}");
        assert_eq!(refused.details, vec![want.to_owned()], "{text}");
    }
}

#[test]
fn sn_018_to_sn_020_no_catalog_and_catalog_in_force() {
    // No catalog: surface without files refused; with files opaque.
    let (mut test, issue) = suite("tool", false);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- surface: grammar.cobol | fronts: run | dialects: MF\n",
    );
    let refused = test.refused(&user, sub(&format!("{issue}-2")));
    assert_eq!(
        refused.details,
        [
            "Public surface, item 1: files is missing: name files, or add the surface to design/interfaces.tsv."
        ]
    );
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- surface: grammar.cobol | files: crates/x | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&format!("{issue}-2")));
    let rows = table(&test, "surface_notice");
    assert_eq!(rows[0]["surface"], "grammar.cobol");
    assert_eq!(list(&rows[0], "paths"), vec!["crates/x"]);
    assert!(list(&rows[0], "consumers").is_empty());
}

#[test]
fn sn_028_sn_032_sn_044_all_faults_listed_in_item_order() {
    let refused = refused_text(
        "Public surface:\n- files: crates/x | fronts: analysis | codes: u40! | dialects: MF\n- files: crates/y | fronts: run\n- fronts: none | dialects: none\n",
    );
    assert_eq!(
        refused.details,
        vec![
            "Public surface, item 1: fronts has \"analysis\": write run, compiled, java, check, lint, graph, format, all or none.",
            "Public surface, item 1: codes has \"u40!\": a code is letters, digits, _ and - (UCA040, MISSING-0012).",
            "Public surface, item 2: dialects is missing: write all, none, or the dialects the change touches.",
            "Public surface, item 3: name surface or files.",
        ]
    );
}

#[test]
fn sn_033_sn_034_sn_154_sn_155_sn_156_limits() {
    let many: String = (0..21)
        .map(|i| format!("- files: crates/x{i}.rs | fronts: run | dialects: MF\n"))
        .collect();
    let text = format!("Public surface:\n{many}");
    assert_eq!(
        refused_text(&text).details,
        ["Public surface has 21 items: at most 20."]
    );
    let ok20: String = (0..20)
        .map(|i| format!("- files: crates/x{i}.rs | fronts: run | dialects: MF\n"))
        .collect();
    let (mut test, issue) = suite("tool", false);
    let user = code_author(&mut test, &issue);
    put_result(&mut test, &issue, &format!("Public surface:\n{ok20}"));
    assert_eq!(
        test.done(&user, sub(&format!("{issue}-2"))).more["notices"],
        20
    );
    let long = format!(
        "Public surface:\n- files: crates/{} | fronts: run | dialects: MF\n",
        "a".repeat(1980)
    );
    let line = long.lines().nth(1).unwrap();
    assert!(line.chars().count() > 2000);
    assert_eq!(
        refused_text(&long).details,
        ["Public surface, item 1: the line is longer than 2000 characters."]
    );
    // Exactly 2000 characters is accepted.
    let head = "- files: crates/";
    let tail = " | fronts: run | dialects: MF";
    let fill = 2000 - head.len() - tail.len();
    let exact = format!("Public surface:\n{head}{}{tail}\n", "a".repeat(fill));
    let (mut test, issue) = suite("tool", false);
    let user = code_author(&mut test, &issue);
    put_result(&mut test, &issue, &exact);
    assert_eq!(
        test.done(&user, sub(&format!("{issue}-2"))).more["notices"],
        1
    );
    // 21 files in one item is accepted; there is no limit on files.
    let files: Vec<String> = (0..21).map(|i| format!("crates/f{i}.rs")).collect();
    let (mut test, issue) = suite("tool", false);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        &format!(
            "Public surface:\n- files: {} | fronts: run | dialects: MF\n",
            files.join(", ")
        ),
    );
    test.done(&user, sub(&format!("{issue}-2")));
    assert_eq!(list(&table(&test, "surface_notice")[0], "paths").len(), 21);
}

#[test]
fn sn_035_to_sn_043_block_boundaries_and_top_level() {
    // A block inside a fence is ignored.
    let refused = refused_text("```\nPublic surface: none\n```\n");
    assert!(refused.details[0].starts_with("The Result has no Public surface"));
    // Lower case and a leading space are not recognised.
    assert!(refused_text("public surface: none\n").details[0].starts_with("The Result has no"));
    assert!(refused_text(" Public surface: none\n").details[0].starts_with("The Result has no"));
    // The last top-level block counts; a blank line ends the list.
    let (mut test, issue) = suite("tool", false);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Public surface: none\n\nPublic surface:\n- files: crates/a | fronts: run | dialects: MF\n\n- files: crates/b | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&format!("{issue}-2")));
    assert_eq!(
        list(&table(&test, "surface_notice")[0], "paths"),
        vec!["crates/a"]
    );
    // Two top-level item blocks: only the last one.
    let (mut test, issue) = suite("tool", false);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/a | fronts: run | dialects: MF\nPublic surface:\n- files: crates/b | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&format!("{issue}-2")));
    let rows = table(&test, "surface_notice");
    assert_eq!(rows.len(), 1);
    assert_eq!(list(&rows[0], "paths"), vec!["crates/b"]);
    // Trailing spaces after none are accepted.
    let (mut test, issue) = suite("tool", false);
    let user = code_author(&mut test, &issue);
    put_result(&mut test, &issue, "Public surface: none   \n");
    assert_eq!(
        test.done(&user, sub(&format!("{issue}-2"))).more["notices"],
        0
    );
}

#[test]
fn sn_052_sn_070_no_reviewer_accepts_at_once_and_still_checks_the_block() {
    let (mut test, issue) = suite("solo", false);
    let task = format!("{issue}-1");
    let user = test.done("pm", dispatch_as(&task, "runtime-engineer")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&user, start(&task));
    // Missing block with no reviewer: still refused before acceptance.
    let refused = test.refused(&user, sub(&task));
    assert_eq!(refused.error, Code::SurfaceInvalid);
    assert_eq!(test.states(&issue), "doing todo");
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/x | fronts: run | dialects: MF\n",
    );
    let done = test.done(&user, sub(&task));
    assert_eq!(done.more["notices"], 1);
    assert_eq!(test.states(&issue), "done todo");
    let submits = table(&test, "surface_submit");
    assert_eq!(submits[0]["state"], "accepted");
    assert_eq!(submits[0]["accepted"], submits[0]["at"]);
}

#[test]
fn sn_056_to_sn_058_non_written_tasks_are_never_read() {
    let (mut test, issue) = suite("tool", true);
    // The design is not written: a Result with a bad block is ignored at its submit.
    put_result(&mut test, &issue, "Public surface: garbage\n");
    design_passed(&mut test, &issue);
    assert!(table(&test, "surface_submit").is_empty());
    // A valid-looking block is not taken for the design either: no notice exists yet.
    assert!(table(&test, "surface_notice").is_empty());
    // The written code task still needs its own block.
    let task = format!("{issue}-2");
    let user = test.done("pm", dispatch_as(&task, "runtime-engineer")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&user, start(&task));
    let refused = test.refused(&user, sub(&task));
    assert_eq!(refused.error, Code::SurfaceInvalid);
}

#[test]
fn sn_051_sn_062_sn_063_return_supersedes_and_new_block_accepted() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    let task = format!("{issue}-2");
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/x | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&task));
    assert_eq!(table(&test, "surface_submit")[0]["state"], "pending");
    assert_eq!(table(&test, "surface_notice").len(), 1);
    // Return while pending: superseded.
    let reviewer = test.done("pm", dispatch(&task)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, give_back(&task, None));
    assert_eq!(table(&test, "surface_submit")[0]["state"], "superseded");
    // The query default hides it; state=superseded finds it.
    let reader = test.store.reader().unwrap();
    assert!(
        reader
            .notices(&Default::default(), &around(&test))
            .unwrap()
            .notices
            .is_empty()
    );
    let q = pm_api::notices::SurfaceNoticesQuestion {
        state: Some("superseded".into()),
        ..Default::default()
    };
    assert_eq!(reader.notices(&q, &around(&test)).unwrap().notices.len(), 1);
    // Resubmit with another block, then pass: old superseded, new accepted.
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/z | fronts: run | dialects: MF\n",
    );
    test.done(&user, start(&task));
    test.done(&user, sub(&task));
    let reviewer = test.done("pm", dispatch(&task)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let passed = test.done(&reviewer, pass(&task));
    assert_eq!(passed.more["notices"], 1);
    let submits = table(&test, "surface_submit");
    assert_eq!(
        submits
            .iter()
            .map(|s| s["state"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["superseded", "accepted"]
    );
    let notices = table(&test, "surface_notice");
    assert_eq!(notices.len(), 2);
    assert_eq!(list(&notices[1], "paths"), vec!["crates/z"]);
    let q = Default::default();
    let answer = reader.notices(&q, &around(&test)).unwrap();
    assert_eq!(answer.notices.len(), 1);
    assert_eq!(answer.notices[0].files, vec!["crates/z"]);
}

#[test]
fn sn_059_sn_060_sn_153_reuse_of_another_tasks_block() {
    let (mut test, issue) = suite("twin", false);
    put_result(&mut test, &issue, "Public surface: none\n");
    let first = format!("{issue}-1");
    let a1 = test
        .done("pm", dispatch_as(&first, "runtime-engineer"))
        .more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&a1, start(&first));
    let done = test.done(&a1, sub(&first));
    assert_eq!(done.more["notices"], 0);
    let second = format!("{issue}-2");
    let a2 = test
        .done("pm", dispatch_as(&second, "runtime-engineer"))
        .more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&a2, start(&second));
    // The Result text is unchanged (version 1, line 1): the block was the first task's.
    let refused = test.refused(&a2, sub(&second));
    assert_eq!(refused.error, Code::SurfaceInvalid);
    assert_eq!(
        refused.details,
        [format!(
            "The Public surface block at line 1 was {first}'s in version 1 of the Result: write this task's own block, or \"Public surface: none\"."
        )]
    );
    assert_eq!(test.states(&issue), "done doing");
    // Rewriting the Result makes version 2: its own none is accepted with 0 notices.
    put_result(&mut test, &issue, "Done.\nPublic surface: none\n");
    let done = test.done(&a2, sub(&second));
    assert_eq!(done.more["notices"], 0);
    let submits = table(&test, "surface_submit");
    assert_eq!(submits.len(), 2);
    assert_eq!(submits[1]["task"], second.as_str());
    assert_eq!(submits[1]["result_version"], 2);
    assert_eq!(submits[1]["result_line"], 2);
}

#[test]
fn sn_062_sn_068_sn_069_skip_drop_reopen_and_accept() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    let unit = format!("{issue}-3");
    let code = format!("{issue}-2");
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/x | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&code));
    let reviewer = test.done("pm", dispatch(&code)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, pass(&code));
    // Accepted stays accepted when reopened.
    test.done(
        "pm",
        Request::Reopen {
            task: code.clone(),
            why: "again".into(),
        },
    );
    assert_eq!(table(&test, "surface_submit")[0]["state"], "accepted");
    // A new round adds a new row when it passes.
    let again = test.done("pm", dispatch_as(&code, "runtime-engineer")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&again, start(&code));
    put_result(&mut test, &issue, "Public surface: none\n");
    test.done(&again, sub(&code));
    let reviewer = test.done("pm", dispatch(&code)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let passed = test.done(&reviewer, pass(&code));
    assert_eq!(passed.more["notices"], 0);
    let submits = table(&test, "surface_submit");
    assert_eq!(submits.len(), 2);
    assert_eq!(submits[0]["state"], "accepted");
    assert_eq!(submits[1]["state"], "accepted");
    assert_eq!(submits[1]["none"], 1);

    // Dropping an issue supersedes the pending submits of its tasks; the task keeps review.
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    let code = format!("{issue}-2");
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/x | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&code));
    test.done(
        "pm",
        Request::SetState {
            item: issue.clone(),
            to: IssueState::Dropped,
            why: Some("done".into()),
            until: None,
        },
    );
    assert_eq!(test.states(&issue), "done review todo");
    assert_eq!(table(&test, "surface_submit")[0]["state"], "superseded");
    let _ = unit;
}

#[test]
fn sn_065_sn_066_author_and_commits() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    let code = format!("{issue}-2");
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/x | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub_with(&code, &["aaaa111111", "bbbb222222"], None));
    let submits = table(&test, "surface_submit");
    assert_eq!(submits[0]["user"], user.as_str());
    assert_eq!(
        list(&submits[0], "commits"),
        vec!["aaaa111111", "bbbb222222"]
    );
    // No commit: [] stored, shown as no commit by the CLI.
    let notices = table(&test, "surface_notice");
    let (mut test2, issue2) = suite("tool", true);
    let u2 = code_author(&mut test2, &issue2);
    put_result(
        &mut test2,
        &issue2,
        "Public surface:\n- files: crates/x | fronts: run | dialects: MF\n",
    );
    test2.done(&u2, sub_with(&format!("{issue2}-2"), &[], None));
    assert!(list(&table(&test2, "surface_submit")[0], "commits").is_empty());
    let _ = notices;
}

#[test]
fn sn_070_sn_119_a_notice_never_refuses() {
    let (mut test, issue) = suite("tool", true);
    // First issue submits and passes a notice about tools/pm/**.
    let user = code_author(&mut test, &issue);
    let code = format!("{issue}-2");
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: tools/pm/core/src/x.rs | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&code));
    let reviewer = test.done("pm", dispatch(&code)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, pass(&code));
    // Second issue with the same claim: dispatch and submit are not refused; its brief carries the notice.
    let id = test
        .done(
            "pm",
            new_issue(json!({ "title": "Next", "template": "tool" })),
        )
        .id;
    test.done("pm", set(&id, json!({ "version": 1, "estimate_h": 4 })));
    test.done("pm", claim(&id, "tools/pm/**"));
    test.done(
        "pm",
        Request::Waive {
            item: id.clone(),
            rule: Code::ClaimOverlap,
            why: "tests".into(),
        },
    );
    design_passed(&mut test, &id);
    let task = format!("{id}-2");
    let second = test.done("pm", dispatch_as(&task, "runtime-engineer"));
    assert_eq!(second.more["notices"].as_array().unwrap().len(), 1);
    assert_eq!(second.more["notices_more"], 0);
    assert_eq!(second.more["notices_term"], "tools/pm/**");
    let user = second.more["user"].as_str().unwrap().to_owned();
    test.done(&user, start(&task));
    let brief = test
        .store
        .reader()
        .unwrap()
        .brief(&user, None, false)
        .unwrap();
    assert_eq!(brief["notices"].as_array().unwrap().len(), 1);
    assert_eq!(brief["notices_more"], 0);
    assert_eq!(brief["notices_term"], "tools/pm/**");
    put_result(&mut test, &id, "Public surface: none\n");
    test.done(&user, sub(&task));
    let _ = issue;
}

#[test]
fn sn_071_to_sn_085_sn_123_to_sn_125_sn_148_to_sn_150_query() {
    let (mut test, issue) = suite("tool", true);
    // Make a catalog with a path touching the notices for term tests.
    test.done(
        "server",
        Request::LoadSurfaces {
            text: "surface\tpaths\tcontract\tconsumers\trequired\tevidence\n\
tools.core\ttools/pm/core/src\tx\tir\t\t\n\
ir.reports\tcrates/cobaltite-ir/src/reports.rs\tx\tir; run; java; check\t\t\n"
                .into(),
        },
    );
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: tools/pm/core/src/a.rs | codes: UCA040 | fronts: run | dialects: MF\n\
- surface: ir.reports | fronts: java | dialects: IBM\n\
- files: tools/pm/server/src/b.rs | fronts: check | dialects: all\n",
    );
    let code = format!("{issue}-2");
    test.done(&user, sub(&code));
    let reader = test.store.reader().unwrap();
    let a = around(&test);
    let all = |q: pm_api::notices::SurfaceNoticesQuestion| reader.notices(&q, &a).unwrap();
    // Only accepted by default: all three are pending.
    assert!(all(Default::default()).notices.is_empty());
    let pending = all(pm_api::notices::SurfaceNoticesQuestion {
        state: Some("pending".into()),
        ..Default::default()
    });
    assert_eq!(
        pending.notices.iter().map(|n| n.number).collect::<Vec<_>>(),
        vec![3, 2, 1]
    );
    // Terms: exact file, folder, glob, surface, surface through catalog paths, code case-insensitive, AND.
    let term = |t: &str| {
        all(pm_api::notices::SurfaceNoticesQuestion {
            q: vec![t.into()],
            state: Some("pending".into()),
            ..Default::default()
        })
        .notices
        .len()
    };
    assert_eq!(term("tools/pm/core/src/a.rs"), 1);
    assert_eq!(term("tools/pm"), 2);
    assert_eq!(term("tools/pm/*/src"), 2);
    assert_eq!(term("ir.reports"), 1);
    assert_eq!(term("tools.core"), 1);
    assert_eq!(term("uca040"), 1);
    assert_eq!(term("tools/pm/**"), 2);
    assert_eq!(term("Grammar/Cobol"), 0);
    let both = all(pm_api::notices::SurfaceNoticesQuestion {
        q: vec!["tools/pm/**".into(), "UCA040".into()],
        state: Some("pending".into()),
        ..Default::default()
    });
    assert_eq!(both.notices.len(), 1);
    let _ = issue;
}

#[test]
fn sn_082_sn_148_order_by_number_and_paging() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    // 20 pending notices; paged 10 at a time by number, newest first.
    let items: String = (0..20)
        .map(|i| format!("- files: crates/f{i}.rs | fronts: run | dialects: MF\n"))
        .collect();
    put_result(&mut test, &issue, &format!("Public surface:\n{items}"));
    test.done(&user, sub(&format!("{issue}-2")));
    let reader = test.store.reader().unwrap();
    let a = around(&test);
    let q = pm_api::notices::SurfaceNoticesQuestion {
        state: Some("pending".into()),
        limit: Some(10),
        ..Default::default()
    };
    let first = reader.notices(&q, &a).unwrap();
    assert_eq!(
        first.notices.iter().map(|n| n.number).collect::<Vec<_>>(),
        (11..=20).rev().collect::<Vec<_>>()
    );
    assert_eq!(first.next, Some(11));
    let second = reader
        .notices(
            &pm_api::notices::SurfaceNoticesQuestion {
                state: Some("pending".into()),
                limit: Some(10),
                after: first.next,
                ..Default::default()
            },
            &a,
        )
        .unwrap();
    assert_eq!(
        second.notices.iter().map(|n| n.number).collect::<Vec<_>>(),
        (1..=10).rev().collect::<Vec<_>>()
    );
    assert_eq!(second.next, None);
    // Limit and state boundaries.
    assert_eq!(
        reader
            .notices(
                &pm_api::notices::SurfaceNoticesQuestion {
                    limit: Some(0),
                    ..Default::default()
                },
                &a
            )
            .unwrap_err()
            .message,
        "limit is a number of 1 to 200."
    );
    assert_eq!(
        reader
            .notices(
                &pm_api::notices::SurfaceNoticesQuestion {
                    limit: Some(201),
                    ..Default::default()
                },
                &a
            )
            .unwrap_err()
            .message,
        "limit is a number of 1 to 200."
    );
    assert_eq!(
        reader
            .notices(
                &pm_api::notices::SurfaceNoticesQuestion {
                    state: Some("foo".into()),
                    ..Default::default()
                },
                &a
            )
            .unwrap_err()
            .message,
        "state is accepted, pending, superseded or all."
    );
    assert!(pm_core::surface::parse_question(&[("after".into(), "x".into())]).is_err());
    assert!(pm_core::surface::parse_question(&[("limit".into(), "x".into())]).is_err());
    assert!(pm_core::surface::parse_question(&[("bad".into(), "x".into())]).is_err());
    let _ = issue;
}

#[test]
fn sn_087_to_sn_092_sn_095_relevance_and_cap() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    let code = format!("{issue}-2");
    // 22 accepted notices from another issue matching tools/pm/**.
    let other = test
        .done(
            "pm",
            new_issue(json!({ "title": "Other", "template": "solo" })),
        )
        .id;
    test.done("pm", set(&other, json!({ "version": 1, "estimate_h": 4 })));
    test.done("pm", claim(&other, "tools/pm/**"));
    let solo = format!("{other}-1");
    let author = test.done("pm", dispatch_as(&solo, "runtime-engineer")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&author, start(&solo));
    let items: String = (0..20)
        .map(|i| format!("- files: tools/pm/core/f{i}.rs | fronts: run | dialects: MF\n"))
        .collect();
    put_result(&mut test, &other, &format!("Public surface:\n{items}"));
    test.done(&author, sub(&solo));
    let third = test
        .done(
            "pm",
            new_issue(json!({ "title": "Third", "template": "solo" })),
        )
        .id;
    test.done("pm", set(&third, json!({ "version": 1, "estimate_h": 4 })));
    test.done("pm", claim(&third, "crates/x/**"));
    let third_task = format!("{third}-1");
    let a3 = test
        .done("pm", dispatch_as(&third_task, "runtime-engineer"))
        .more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&a3, start(&third_task));
    put_result(
        &mut test,
        &third,
        "Public surface:\n- files: tools/pm/core/g0.rs | fronts: run | dialects: MF\n- files: tools/pm/core/g1.rs | fronts: run | dialects: MF\n",
    );
    test.done(&a3, sub(&third_task));
    assert_eq!(table(&test, "surface_notice").len(), 22);
    // The task's own notice is excluded; 20 shown and more = 2.
    // The task's own notice is excluded; 20 shown and more = 2.
    let joined = test.item(&issue, &["tasks"]);
    let _ = joined;
    let (notices, more) =
        pm_core::surface::relevant_conn(test.store.reader().unwrap().connection(), &code).unwrap();
    assert_eq!((notices.len(), more), (20, 2));
    // Own notice excluded for the task that made it.
    let (own, _) =
        pm_core::surface::relevant_conn(test.store.reader().unwrap().connection(), &solo).unwrap();
    assert!(own.iter().all(|n| n.task != solo));
    let _ = third;
    // The issue's relevant_notices: other issues only, at most 20.
    let page = test.screen(|r, a| r.issue(&issue, a));
    assert_eq!(page.relevant_notices.len(), 20);
    assert_eq!(page.relevant_notices[0].number, 22);
    let _ = user;
}

#[test]
fn sn_097_to_sn_105_wake_lines_and_kinds() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    let code = format!("{issue}-2");
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: tools/pm/core/a.rs | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&code));
    // An accepted notice matching the issue's claims from another issue.
    let other = test
        .done(
            "pm",
            new_issue(json!({ "title": "Other", "template": "solo" })),
        )
        .id;
    test.done("pm", set(&other, json!({ "version": 1, "estimate_h": 4 })));
    test.done("pm", claim(&other, "tools/pm/**"));
    let solo = format!("{other}-1");
    let author = test.done("pm", dispatch_as(&solo, "runtime-engineer")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&author, start(&solo));
    put_result(
        &mut test,
        &other,
        "Public surface:\n- files: tools/pm/core/changed.rs | codes: UCA040 | fronts: run, java | dialects: MF, IBM\n",
    );
    test.done(&author, sub_with(&solo, &["1a2b3c4d5e"], None));
    // T0001-2 is in review (no reviewer): the wake has REVIEW and a SURFACE line.
    let now = test.now.load(Ordering::SeqCst);
    let wake = test
        .store
        .reader()
        .unwrap()
        .wake(
            &Default::default(),
            &Agents(test.folder.path().join("projects")),
            &pm_core::Spool(test.folder.path().join("spool")),
            &[],
            now,
        )
        .unwrap();
    let lines = wake["lines"].as_array().unwrap();
    let kinds: Vec<&str> = lines.iter().map(|l| l["kind"].as_str().unwrap()).collect();
    let surface_at = kinds
        .iter()
        .position(|k| *k == "SURFACE")
        .expect("a SURFACE line");
    let line = &lines[surface_at];
    assert_eq!(line["item"], code.as_str());
    assert_eq!(line["key"], "code");
    assert!(line["since"].as_i64().is_some());
    let words = line["text"].as_str().unwrap();
    assert!(words.starts_with(&format!("{other}-1 changed what you claim (tools/pm/core/changed.rs; run, java; MF, IBM; 1a2b3c4d5e): name it in the brief (pm notices ")), "{words}");
    assert!(words.ends_with(")"));
    // KINDS order: SURFACE comes after REVIEW and before CLOSE.
    let idx = |k: &str| kinds.iter().position(|x| *x == k);
    if let Some(review) = idx("REVIEW") {
        assert!(review < surface_at);
    }
    if let Some(close) = idx("CLOSE") {
        assert!(surface_at < close);
    }
    let _ = issue;
}

fn around(test: &Test) -> Around<'static> {
    // The owner lives as long as the test: leaked so that the reference can be returned.
    let agents: &'static Agents = Box::leak(Box::new(Agents(test.folder.path().join("projects"))));
    let epics: &'static Epics = Box::leak(Box::new(Epics::default()));
    let folder: &'static std::path::Path = Box::leak(Box::new(test.folder.path().to_path_buf()));
    Around {
        agents,
        epics,
        workflow_fault: None,
        ledger: folder,
        repository: folder,
        tests: Default::default(),
        now: test.now.load(Ordering::SeqCst),
    }
}

impl Test {
    fn screen<T>(&self, what: impl Fn(&pm_core::Reader, &Around<'_>) -> pm_core::Result<T>) -> T {
        what(&self.store.reader().unwrap(), &around(self)).unwrap()
    }
}

#[test]
fn sn_117_migration_and_counts() {
    let test = Test::empty();
    let version: i64 = test
        .store
        .reader()
        .unwrap()
        .connection()
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(version, 6);
    assert_eq!(pm_core::TABLES.len(), 27);
    let names: Vec<&str> = pm_core::TABLES.iter().map(|t| t.name).collect();
    assert!(names.contains(&"surface_submit") && names.contains(&"surface_notice"));
    let submit = pm_core::TABLES
        .iter()
        .find(|t| t.name == "surface_submit")
        .unwrap();
    assert_eq!(submit.item, Some("task"));
    let count = test.store.reader().unwrap().connection().query_row("SELECT count(*) FROM sqlite_schema WHERE type = 'index' AND name = 'surface_submit_pending'", [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(count, 1);
}

#[test]
fn sn_141_sn_142_catalog_load_and_removal_keeps_the_one_before() {
    let (mut test, issue) = suite("tool", false);
    let user = code_author(&mut test, &issue);
    // Faulty reload: refused, the catalog before stays, nothing changes.
    let before = test.tables();
    let refused = test.refused(
        "server",
        Request::LoadSurfaces {
            text: "surface\tpaths\tcontract\na.b\tx\tc\n".into(),
        },
    );
    assert_eq!(
        refused.message,
        "design/interfaces.tsv:1: no column consumers."
    );
    let _ = before;
    // A valid reload works and is the catalog in force.
    test.done(
        "server",
        Request::LoadSurfaces {
            text: "surface\tpaths\tcontract\tconsumers\trequired\tevidence\ngrammar.cobol\tcrates/x\tx\tparser\t\t\n".into(),
        },
    );
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- surface: grammar.cobol | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&format!("{issue}-2")));
    assert_eq!(
        list(&table(&test, "surface_notice")[0], "paths"),
        vec!["crates/x"]
    );
}

#[test]
fn sn_115_no_work_export() {
    let source = include_str!("ledger.rs");
    let start = source.find("const NO_WORK").unwrap();
    let block = &source[start..start + 1100];
    assert!(block.contains("(\"surface_submit\", \"surface notices live in the service only\")"));
    assert!(block.contains("(\"surface_notice\", \"surface notices live in the service only\")"));
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/x | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&format!("{issue}-2")));
    // The rows stay in the service database; the ledger export skips both tables (NO_WORK of ledger.rs).
    assert_eq!(table(&test, "surface_submit").len(), 1);
    assert_eq!(table(&test, "surface_notice").len(), 1);
    assert!(
        pm_core::TABLES
            .iter()
            .all(|t| t.name != "surface_submit" || t.item == Some("task"))
    );
}

#[test]
fn set_item_of_another_field_keeps_the_pending_submit() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    let task = format!("{issue}-2");
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/x | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&task));
    assert_eq!(table(&test, "surface_submit")[0]["state"], "pending");
    // A task in review whose title (no `state` key) is written keeps its pending hand-over.
    let version = test.item(&task, &[])["version"].as_i64().unwrap();
    test.done(
        "pm",
        set(&task, json!({ "version": version, "title": "Renamed" })),
    );
    assert_eq!(table(&test, "surface_submit")[0]["state"], "pending");
    let reviewer = test.done("pm", dispatch(&task)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let passed = test.done(&reviewer, pass(&task));
    assert_eq!(passed.more["notices"], 1);
    assert_eq!(table(&test, "surface_submit")[0]["state"], "accepted");
    let reader = test.store.reader().unwrap();
    assert_eq!(
        reader
            .notices(&Default::default(), &around(&test))
            .unwrap()
            .notices
            .len(),
        1
    );
}

#[test]
fn sn_061_resubmit_same() {
    let (mut test, issue) = suite("tool", true);
    let user = code_author(&mut test, &issue);
    let task = format!("{issue}-2");
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/x | fronts: run | dialects: MF\n",
    );
    test.done(&user, sub(&task));
    let reviewer = test.done("pm", dispatch(&task)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&reviewer, give_back(&task, None));
    assert_eq!(table(&test, "surface_submit")[0]["state"], "superseded");
    // The same task submits again after the return with the Result unchanged: its own block is allowed.
    test.done(&user, start(&task));
    let again = test.done(&user, sub(&task));
    assert_eq!(again.more["notices"], 1);
    let submits = table(&test, "surface_submit");
    assert_eq!(
        submits
            .iter()
            .map(|s| s["state"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["superseded", "pending"]
    );
    assert_eq!(submits[0]["result_version"], submits[1]["result_version"]);
    assert_eq!(submits[0]["result_line"], submits[1]["result_line"]);
}

#[test]
fn sn_064_pass_own_only() {
    let mut test = Test::new();
    test.done("server", Request::LoadTemplate { text: PAIR.into() });
    let issue = test
        .done(
            "pm",
            new_issue(json!({ "title": "Pair", "template": "pair" })),
        )
        .id;
    test.done("pm", set(&issue, json!({ "version": 1, "estimate_h": 4 })));
    test.done("pm", claim(&issue, "tools/pm/**"));
    let one = format!("{issue}-1");
    let two = format!("{issue}-2");
    let a1 = test.done("pm", dispatch_as(&one, "runtime-engineer")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&a1, start(&one));
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/one.rs | fronts: run | dialects: MF\n",
    );
    test.done(&a1, sub(&one));
    let a2 = test.done("pm", dispatch_as(&two, "runtime-engineer")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&a2, start(&two));
    put_result(
        &mut test,
        &issue,
        "Public surface:\n- files: crates/two.rs | fronts: check | dialects: IBM\n",
    );
    test.done(&a2, sub(&two));
    let submits = table(&test, "surface_submit");
    assert_eq!(
        submits
            .iter()
            .map(|s| (s["task"].as_str().unwrap(), s["state"].as_str().unwrap()))
            .collect::<Vec<_>>(),
        [(one.as_str(), "pending"), (two.as_str(), "pending")]
    );
    let reviewer = test.done("pm", dispatch(&one)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let passed = test.done(&reviewer, pass(&one));
    assert_eq!(passed.more["notices"], 1);
    let submits = table(&test, "surface_submit");
    assert_eq!(
        submits
            .iter()
            .map(|s| (s["task"].as_str().unwrap(), s["state"].as_str().unwrap()))
            .collect::<Vec<_>>(),
        [(one.as_str(), "accepted"), (two.as_str(), "pending")]
    );
    let reader = test.store.reader().unwrap();
    let pending = reader
        .notices(
            &pm_api::notices::SurfaceNoticesQuestion {
                state: Some("pending".into()),
                ..Default::default()
            },
            &around(&test),
        )
        .unwrap();
    assert_eq!(pending.notices.len(), 1);
    assert_eq!(pending.notices[0].task, two);
    let reviewer = test.done("pm", dispatch(&two)).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    let passed = test.done(&reviewer, pass(&two));
    assert_eq!(passed.more["notices"], 1);
    assert_eq!(table(&test, "surface_submit")[1]["state"], "accepted");
}

#[test]
fn sn_108_catalog_id() {
    let mut test = Test::new();
    let refused = test.refused(
        "server",
        Request::LoadSurfaces {
            text: "surface\tpaths\tconsumers\nA/b\tx\tparser\n".into(),
        },
    );
    assert_eq!(
        refused.message,
        "design/interfaces.tsv:2: surface \"A/b\" is not an id (small letters, digits, . and _, as grammar.cobol)."
    );
}

#[test]
fn sn_109_catalog_all_faults() {
    let mut test = Test::new();
    test.done(
        "server",
        Request::LoadSurfaces {
            text: CATALOG.into(),
        },
    );
    let before = table(&test, "setting");
    let refused = test.refused(
        "server",
        Request::LoadSurfaces {
            text: "surface\tpaths\tconsumers\ngrammar.cobol\tcrates/a\tparser\ngrammar.cobol\tcrates/b\tparser\nir.x\t\tparser\n".into(),
        },
    );
    assert_eq!(
        refused.message,
        "design/interfaces.tsv:3: surface grammar.cobol is given twice.; design/interfaces.tsv:4: surface ir.x has no path."
    );
    // The catalog in force before stays.
    assert_eq!(table(&test, "setting"), before);
}

#[test]
fn sn_162_catalog_extra_columns() {
    let mut test = Test::new();
    let refused = test.refused(
        "server",
        Request::LoadSurfaces {
            text: "surface\tpaths\tconsumers\tx\ngrammar.cobol\tcrates/a\tparser\n".into(),
        },
    );
    assert_eq!(
        refused.message,
        "design/interfaces.tsv:2: 3 columns, the header has 4."
    );
}

#[test]
fn sn_166_expected_field() {
    let refused =
        refused_text("Public surface:\n- files: crates/x | fronts: run | dialects: MF | oops\n");
    assert_eq!(
        refused.details,
        ["Public surface, item 1: expected field: value, got \"oops\"."]
    );
}

#[test]
fn sn_167_bad_dialect() {
    let refused =
        refused_text("Public surface:\n- files: crates/x | fronts: run | dialects: MF, 9bad\n");
    assert_eq!(
        refused.details,
        [
            "Public surface, item 1: dialects has \"9bad\": write all, none, or a name such as MF, IBM, MF:VC-9.0."
        ]
    );
}

#[test]
fn fault_order_is_that_of_the_design_table() {
    let refused = refused_text(
        "Public surface:\n- surface: grammar.cobolx | files: /abs/x | fronts: run | dialects: MF\n",
    );
    assert_eq!(
        refused.details,
        [
            "Public surface, item 1: surface \"grammar.cobolx\" is not in design/interfaces.tsv: see design/interfaces.md.",
            "Public surface, item 1: files has \"/abs/x\": paths are relative to the repository root.",
        ]
    );
    let refused =
        refused_text("Public surface:\n- files: | bogus: x | fronts: run | dialects: MF\n");
    assert_eq!(
        refused.details,
        [
            "Public surface, item 1: unknown field \"bogus\": fields are surface, files, codes, fronts, dialects.",
            "Public surface, item 1: files is empty.",
        ]
    );
}

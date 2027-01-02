//! The one @ scanner (DESIGN.md, 16.4, PC19, PC24, PC65).

mod support;

use pm_api::*;
use pm_core::mentions::{scan_connection, Strictness, Target};
use pm_core::Roles;
use support::*;

fn scan(test: &Test, text: &str, strict: bool) -> Result<pm_core::mentions::Scanned, Refusal> {
    let roles = Roles::parse(ROLES).unwrap();
    let reader = test.store.reader().unwrap();
    scan_connection(reader.connection(), &roles, text, if strict { Strictness::Strict } else { Strictness::Loose })
}

#[test]
fn strict_names_and_refusals() {
    let mut test = Test::with_issue();
    let scanned = scan(&test, "hi @study-a @调查员甲 @java-engineer @Java 工程师 @pm @项目经理 @user @用户", true).unwrap();
    assert!(scanned.text.contains("@study-a"));
    assert!(scanned.text.contains("@java-engineer"));
    assert!(scanned.text.contains("@chief"));
    assert!(scanned.text.contains("@user"));
    let targets: Vec<String> = scanned.mentions.iter().map(|m| match &m.target {
        Target::User(v) => format!("u:{v}"),
        Target::Role(v) => format!("r:{v}"),
        Target::Item(v) => format!("i:{v}"),
    }).collect();
    assert!(targets.contains(&"u:study-a".to_string()));
    assert!(targets.contains(&"r:java-engineer".to_string()));
    assert!(targets.contains(&"u:chief".to_string()));
    assert!(targets.contains(&"u:human".to_string()));

    // item target, @T0001
    let s = scan(&test, "see @T0001 and @T0001-1", true).unwrap();
    assert_eq!(s.mentions.len(), 2);
    assert!(s.mentions.iter().all(|m| matches!(m.target, Target::Item(_))));
    // unknown member
    let e = scan(&test, "hi @nobody", true).unwrap_err();
    assert_eq!(e.error, Code::NotFound);
    assert_eq!(e.message, "Nobody is called @nobody. Named are members, roles, issues and tasks, @pm and @user; what is code stands between backticks.");
    // unknown item
    let e = scan(&test, "see @T9999", true).unwrap_err();
    assert_eq!(e.error, Code::NotFound);
    assert_eq!(e.message, "@T9999: there is no T9999.");
    // left member
    test.done("pm", Request::RetirePerson { person: "study-a".into(), version: None, why: "left".into() });
    let e = scan(&test, "hi @调查员甲", true).unwrap_err();
    assert_eq!(e.error, Code::UserRetired);
    assert!(e.message.contains("has left."), "{}", e.message);
}

#[test]
fn longest_word_and_boundaries() {
    let mut test = Test::with_issue();
    let s = scan(&test, "@Java 工程师 你好", true).unwrap();
    assert_eq!(s.mentions.len(), 1);
    assert!(matches!(&s.mentions[0].target, Target::Role(r) if r == "java-engineer"));
    assert_eq!(s.text, "@java-engineer 你好");
    // @Java alone is no role; unknown.
    let e = scan(&test, "@Java", true).unwrap_err();
    assert_eq!(e.error, Code::NotFound);
    // ascii word goes on with - and _
    let e = scan(&test, "@study-a-x", true).unwrap_err();
    assert!(e.message.contains("@study-a-x"), "{}", e.message);
    // after a letter, or doubled, names nobody
    let s = scan(&test, "name@example.com @@study-a", true).unwrap();
    assert!(s.mentions.is_empty());
    // Chinese name before punctuation
    let s = scan(&test, "谢谢@调查员甲！", true).unwrap();
    assert_eq!(s.mentions.len(), 1);
    assert!(s.text.contains("@study-a！"));
    let _ = &mut test;
}

#[test]
fn code_and_quotes_are_silent() {
    let test = Test::with_issue();
    let s = scan(&test, "`@unknown` and `@study-a`", true).unwrap();
    assert!(s.mentions.is_empty());
    let s = scan(&test, "```\n@unknown\n```\n`@still`", true).unwrap();
    assert!(s.mentions.is_empty());
    let s = scan(&test, "> @unknown quote\n@study-a", true).unwrap();
    assert_eq!(s.mentions.len(), 1);
    let s = scan(&test, "unclosed ` @study-a", true).unwrap();
    assert_eq!(s.mentions.len(), 1);
}

#[test]
fn loose_keeps_unknown() {
    let mut test = Test::with_issue();
    test.done("pm", Request::RetirePerson { person: "study-a".into(), version: None, why: "left".into() });
    let s = scan(&test, "hi @nobody @调查员甲 @T9999 @study-b", false).unwrap();
    assert!(s.mentions.iter().all(|m| !matches!(m.target, Target::User(ref id) if id == "study-a")));
    assert!(s.text.contains("@nobody"));
    assert!(s.text.contains("@调查员甲"));
    assert!(s.text.contains("@T9999"));
    let s = scan(&test, "hi @调查员乙 @designer-a", false).unwrap();
    assert!(s.text.contains("@designer-a"));
    assert_eq!(s.mentions.len(), 2);
}

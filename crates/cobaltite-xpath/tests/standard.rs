//! Tests of `Mode::Standard` (XPath 1.0 as specified).
//!
//! On the golden sample, standard mode must give the same result as Java
//! wherever Java has no quirk. The expressions where it differs are pinned
//! in `tests/data/sample.standard.golden` (same format as `sample.golden`;
//! every entry was reviewed by hand against the XPath 1.0 recommendation).

mod common;

use std::collections::HashSet;
use std::rc::Rc;

use common::*;
use cobaltite_core::trees::Tree;
use cobaltite_xpath::{
    compile, compile_with, evaluate, evaluate_to_string, evaluate_with, get_all_text, get_match, get_matches, Mode,
    Value,
};

/// Java iterates a token's tags in `HashSet` order, so "the first @tag"
/// varies between runs.
const NONDETERMINISTIC: &[&str] = &["string(//text()[1]/@tag)"];

#[test]
fn golden_agrees_with_java_except_for_its_quirks() {
    let loaded = load_tree_dump(&read("sample.tree"));
    let golden = parse_golden(&read("sample.golden"));
    let differing = parse_golden(&read("sample.standard.golden"));
    let expected_diffs: HashSet<&str> = differing.iter().map(|(e, _)| e.as_str()).collect();

    let mut failures = Vec::new();
    let mut agreeing = 0;
    let mut differ: HashSet<&str> = HashSet::new();
    for (expr, java) in &golden {
        if NONDETERMINISTIC.contains(&expr.as_str()) {
            continue;
        }
        let actual = print_result(&compile(expr).and_then(|x| x.evaluate(&loaded.tree)));
        let same = normalise(&actual) == normalise(java);
        if same {
            agreeing += 1;
        } else {
            differ.insert(expr.as_str());
        }
        if same == expected_diffs.contains(expr.as_str()) {
            failures.push(format!(
                "=== {} ({})\n--- java:\n{}\n--- standard:\n{}",
                expr,
                if same { "listed as differing, but agrees" } else { "differs from Java" },
                java.join("\n"),
                actual.join("\n")
            ));
        }
    }
    assert!(failures.is_empty(), "{} expressions:\n{}", failures.len(), failures.join("\n\n"));
    assert_eq!(differ, expected_diffs, "sample.standard.golden lists expressions not in sample.golden");
    assert!(agreeing > 300, "only {} expressions agree", agreeing);
}

#[test]
fn golden_differences_match_reviewed_results() {
    let loaded = load_tree_dump(&read("sample.tree"));
    let mut failures = Vec::new();
    for (expr, expected) in parse_golden(&read("sample.standard.golden")) {
        let actual = print_result(&compile(&expr).and_then(|x| x.evaluate(&loaded.tree)));
        if normalise(&actual) != normalise(&expected) {
            failures.push(format!(
                "=== {}\n--- expected:\n{}\n--- standard:\n{}",
                expr,
                expected.join("\n"),
                actual.join("\n")
            ));
        }
    }
    assert!(failures.is_empty(), "{} expressions differ:\n{}", failures.len(), failures.join("\n\n"));
}

fn nodes(tree: &Rc<Tree>, expr: &str) -> Vec<String> {
    get_matches(tree, expr).unwrap_or_else(|e| panic!("{}: {}", expr, e)).iter().map(print_node).collect()
}

fn string(tree: &Rc<Tree>, expr: &str) -> String {
    evaluate_to_string(tree, expr).unwrap_or_else(|e| panic!("{}: {}", expr, e)).expect("never null")
}

fn boolean(tree: &Rc<Tree>, expr: &str) -> bool {
    match evaluate(tree, expr).unwrap_or_else(|e| panic!("{}: {}", expr, e)) {
        Value::Boolean(b) => b,
        v => panic!("{} gave {:?}", expr, v),
    }
}

fn java_fails(tree: &Rc<Tree>, expr: &str) {
    assert!(evaluate_with(tree, expr, Mode::Java).is_err(), "{} should fail in Java mode", expr);
}

// Quirk 1: the following axis.
#[test]
fn following_axis_works() {
    let t = sample();
    assert_eq!(nodes(&t, "//water/following::*"), ["E /2/2 stmt", "E /2/3 empty"]);
    assert_eq!(nodes(&t, "//water/following::node()"), ["E /2/2 stmt", "T /2/2/0 STOP", "E /2/3 empty", "T /3 ."]);
    assert_eq!(nodes(&t, "//water/following::node()[1]"), ["E /2/2 stmt"]);
    assert_eq!(
        nodes(&t, "//name/following::text()"),
        ["T /2/0/0 MOVE", "T /2/0/1  ", "T /2/0/2 X", "T /2/1/0 junk", "T /2/2/0 STOP", "T /3 ."]
    );
    // Descendants are not following nodes; the root has none.
    assert_eq!(nodes(&t, "//body/following::node()"), ["T /3 ."]);
    assert_eq!(nodes(&t, "/following::node()"), Vec::<String>::new());
    assert_eq!(nodes(&t, "following-sibling::node()"), Vec::<String>::new());
    // Following nodes of an attribute start with its owner's children.
    assert_eq!(nodes(&t, "//stmt[1]/@line/following::node()[1]"), ["T /2/0/0 MOVE"]);
    // following and preceding partition the document with ancestors,
    // descendants and self.
    assert_eq!(
        evaluate(&t, "count(//water/following::node() | //water/preceding::node() | //water/ancestor-or-self::node() | //water/descendant::node())").unwrap().to_number(),
        evaluate(&t, "count(/descendant-or-self::node())").unwrap().to_number()
    );
    java_fails(&t, "//water/following::*");
    java_fails(&t, "following-sibling::node()");
}

// Quirk 2: string() of a node-set is the string-value of its first node.
#[test]
fn string_values_are_standard() {
    let t = sample();
    assert_eq!(string(&t, "string(//name)"), "PROG");
    assert_eq!(string(&t, "string(//stmt)"), "MOVE X");
    assert_eq!(string(&t, "//stmt"), "MOVE X");
    // Comments are not text nodes, so they do not count for elements ...
    assert_eq!(string(&t, "string(/)"), "PROGMOVE XjunkSTOP.");
    assert_eq!(string(&t, "string(//body)"), "MOVE XjunkSTOP");
    // ... but they have a string-value of their own.
    assert_eq!(string(&t, "string(//comment())"), "comment");
    assert_eq!(string(&t, "string(//empty)"), "");
    assert_eq!(string(&t, "string(//nothing)"), "");
    assert_eq!(string(&t, "concat('<', //name, '>')"), "<PROG>");
    assert_eq!(string(&t, "string-length(//body)"), "14");
    assert_eq!(string(&t, "normalize-space(//stmt)"), "MOVE X");
    assert_eq!(string(&t, "name(//name)"), "name");
    assert_eq!(string(&t, "name(//body/@ns)"), "ns");
    let stmt = &get_matches(&t, "//stmt").unwrap()[0];
    assert_eq!(stmt.string_value().as_deref(), Some("MOVE X"));
    assert_eq!(stmt.string_value_with(Mode::Java), None);
    assert!(matches!(evaluate_with(&t, "string(//name)", Mode::Java).unwrap(), Value::Null));
}

// Quirk 3: `//` is plain descendant-or-self.
#[test]
fn descendant_or_self_does_not_leak() {
    let t = sample();
    assert_eq!(nodes(&t, "//empty/descendant-or-self::node()"), ["E /2/3 empty"]);
    assert_eq!(nodes(&t, "//water/text()/descendant-or-self::*"), Vec::<String>::new());
    assert_eq!(nodes(&t, "//water//node()"), ["T /2/1/0 junk"]);
    assert_eq!(nodes(&t, "//text()//node()"), Vec::<String>::new());
    assert_eq!(nodes(&t, "//stmt[2]/descendant-or-self::node()"), ["E /2/2 stmt", "T /2/2/0 STOP"]);
    assert_eq!(nodes(&t, "//stmt//text()"), ["T /2/0/0 MOVE", "T /2/0/1  ", "T /2/0/2 X", "T /2/2/0 STOP"]);
    let java: Vec<String> =
        cobaltite_xpath::get_matches_with(&t, "//empty/descendant-or-self::node()", Mode::Java).unwrap().iter().map(print_node).collect();
    assert_eq!(java, ["E /2/3 empty", "T /3 ."]);
}

// Quirk 4: node-sets compare with strings through their string-values.
#[test]
fn node_sets_compare_with_strings() {
    let t = sample();
    assert!(boolean(&t, "//name = 'PROG'"));
    assert!(boolean(&t, "'PROG' = //name"));
    assert!(boolean(&t, "//stmt = 'STOP'"));
    assert!(boolean(&t, "//stmt = 'MOVE X'"));
    assert!(boolean(&t, "//stmt != 'STOP'"));
    assert!(!boolean(&t, "//name != 'PROG'"));
    assert!(!boolean(&t, "//nothing = ''"));
    assert!(!boolean(&t, "//nothing != ''"));
    assert!(boolean(&t, "//name = //name"));
    assert!(boolean(&t, "//stmt = //text()"));
    assert!(!boolean(&t, "//body = //stmt"));
    assert_eq!(nodes(&t, "//*[. = 'STOP']"), ["E /2/2 stmt"]);
    assert_eq!(nodes(&t, "//body/*[. = '']"), ["E /2/3 empty"]);
    assert_eq!(evaluate_with(&t, "//name = 'PROG'", Mode::Java).unwrap_err().java_exception(), "NullPointerException");
}

#[test]
fn comparisons_follow_section_3_4() {
    let t = sample();
    // Node-sets and numbers: the number of each string-value.
    assert!(boolean(&t, "//stmt/@line = 3"));
    assert!(boolean(&t, "//stmt/@line > 4"));
    assert!(boolean(&t, "3 < //stmt/@line"));
    assert!(!boolean(&t, "//stmt/@line > 5"));
    assert!(!boolean(&t, "//name = 0"));
    assert!(boolean(&t, "//name != 0"));
    // Node-sets and booleans: the boolean of the node-set.
    assert!(boolean(&t, "//nothing = false()"));
    assert!(boolean(&t, "//stmt = true()"));
    assert!(!boolean(&t, "//stmt < true()"));
    assert!(boolean(&t, "//stmt <= true()"));
    assert!(boolean(&t, "//nothing < true()"));
    // Two node-sets: some pair compares as numbers.
    assert!(boolean(&t, "//stmt/@line < //water/@line"));
    // Scalars.
    assert!(boolean(&t, "0 = -0"));
    assert!(boolean(&t, "'1' = 1.0"));
    assert!(boolean(&t, "true() = 'x'"));
    assert!(!boolean(&t, "number('x') = number('x')"));
    assert!(boolean(&t, "number('x') != number('x')"));
    assert!(boolean(&t, "'10' > '9'"));
}

#[test]
fn other_standard_behaviour() {
    let t = sample();
    // Predicates are applied per context node, before the union.
    assert_eq!(nodes(&t, "//text()/ancestor::*[2]"), ["E / unit", "E /2 body"]);
    assert_eq!(nodes(&t, "//stmt/ancestor::*[1]"), ["E /2 body"]);
    // Numeric predicates must equal the position.
    assert_eq!(nodes(&t, "//body/*[1.5]"), Vec::<String>::new());
    assert_eq!(nodes(&t, "//body/*[2.0]"), ["E /2/1 water"]);
    // Attributes: parent is the owner, no children or siblings, one node
    // per attribute.
    assert_eq!(nodes(&t, "//body/@line/.."), ["E /2 body"]);
    assert_eq!(nodes(&t, "//body/@line/node()"), Vec::<String>::new());
    assert_eq!(nodes(&t, "//body/@line/preceding-sibling::node()"), Vec::<String>::new());
    assert_eq!(nodes(&t, "//body/@line/descendant-or-self::node()"), ["A /2 line=3"]);
    assert_eq!(nodes(&t, "//body/@line/preceding::node()"), ["E /0 name", "T /0/0 PROG", "T /1 comment"]);
    assert_eq!(evaluate(&t, "count(//@line | //@line)").unwrap().to_number(), 15.0);
    let attr = get_matches(&t, "//stmt[2]/@line").unwrap().remove(0);
    let root = compile("/").unwrap().evaluate_node(&attr).unwrap().into_node_set().unwrap();
    assert_eq!(root.iter().map(print_node).collect::<Vec<_>>(), ["E / unit"]);
    // Numbers.
    assert_eq!(string(&t, "position()"), "1");
    assert!(evaluate(&t, "number('1e5')").unwrap().to_number().is_nan());
    assert_eq!(string(&t, "1 div round(-0.4)"), "-Infinity");
    assert_eq!(string(&t, "sum(//stmt/@line)"), "8");
    // The examples of the recommendation.
    assert_eq!(string(&t, "substring('12345', 1.5, 2.6)"), "234");
    assert_eq!(string(&t, "substring('12345', 0, 3)"), "12");
    assert_eq!(string(&t, "substring('12345', 0 div 0, 3)"), "");
    assert_eq!(string(&t, "substring('12345', 1, 0 div 0)"), "");
    assert_eq!(string(&t, "substring('12345', -42, 1 div 0)"), "12345");
    assert_eq!(string(&t, "substring('12345', -1 div 0, 1 div 0)"), "");
    // Predicates need a node-set.
    assert!(evaluate(&t, "'abc'[1]").is_err());
}

/// Expressions without quirks give the same result in both modes.
#[test]
fn ordinary_expressions_agree_with_java() {
    let t = sample();
    for expr in [
        "/",
        "/*",
        "count(//node())",
        "count(//*)",
        "//comment()",
        "//stmt[1]",
        "//stmt[last()]",
        "(//text())[2]",
        "//water/following-sibling::*",
        "//water/preceding-sibling::node()",
        "//water/ancestor::*",
        "//water/preceding::text()",
        "//water/preceding::node()[1]",
        "//text()[. = 'X']/../..",
        "//body/@*",
        "//comment()/@*",
        "//stmt[@line = 5]",
        "//text()[@tag = 'WHITESPACE']",
        "//*[text() = 'PROG']",
        "string(//name/text())",
        "local-name(//body/*[2])",
        "1 + 2 * 3",
        "string(10 div 4)",
        "substring('koopa', 2, 3)",
        "translate('koopa', 'o', 'O')",
        "concat('a', 'b', 'c')",
        "not(//nothing)",
        "count(//stmt) = 2",
        "boolean(//water)",
        "//body/*[position() > 1 and position() < last()]",
        "//empty/descendant::node()",
    ] {
        let standard = print_result(&evaluate(&t, expr));
        let java = print_result(&evaluate_with(&t, expr, Mode::Java));
        assert_eq!(normalise(&standard), normalise(&java), "{}", expr);
    }
}

#[test]
fn api_defaults_to_standard() {
    let t = sample();
    assert_eq!(Mode::default(), Mode::Standard);
    let x = compile("string(//name)").unwrap();
    assert_eq!(x.mode(), Mode::Standard);
    assert_eq!(x.evaluate(&t).unwrap().to_xpath_string().as_deref(), Some("PROG"));
    let j = x.with_mode(Mode::Java);
    assert_eq!(j.mode(), Mode::Java);
    assert!(matches!(j.evaluate(&t).unwrap(), Value::Null));
    assert_eq!(compile_with("1", Mode::Java).unwrap().mode(), Mode::Java);
    // Element values convert in standard mode only.
    let names = evaluate(&t, "//name").unwrap();
    assert_eq!(names.to_xpath_string().as_deref(), Some("PROG"));
    assert_eq!(names.to_xpath_string_with(Mode::Java), None);
    // get_all_text keeps Tree::all_text (comments included) in both modes.
    assert_eq!(get_all_text(&t, "/").unwrap().as_deref(), Some("PROGcommentMOVE XjunkSTOP."));
    assert_eq!(get_all_text(&t, "//stmt[1]").unwrap().as_deref(), Some("MOVE X"));
    assert!(get_match(&t, "//water/following::empty").unwrap().is_some());
    assert!(cobaltite_xpath::get_match_with(&t, "//water/following::empty", Mode::Java).is_err());
    assert_eq!(evaluate_to_string(&t, "//stmt[2]").unwrap().as_deref(), Some("STOP"));
    assert_eq!(cobaltite_xpath::evaluate_to_string_with(&t, "//stmt[2]", Mode::Java).unwrap(), None);
}

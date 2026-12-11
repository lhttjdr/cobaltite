//! Tests on hand-built trees, including water nodes (which the Java COBOL
//! parser in the golden sample does not produce).

mod common;

use std::rc::Rc;

use common::*;
use koopa_core::trees::Tree;
use koopa_core::{Data, Tag};
use koopa_xpath::{compile, evaluate, evaluate_to_string, get_all_text, get_match, get_matches, Error, Node, NodeKind, Value};

/// ```text
/// unit
///   name            "PROG" (line 1)
///   * comment       (line 2)
///   body
///     stmt          "MOVE" " " "X" (line 3)
///     water         "junk" (line 4, WATER)
///     stmt          "STOP" (line 5)
///     empty
///   "." (line 6)
/// ```
fn sample() -> Rc<Tree> {
    let unit = node("unit");
    let name = node("name");
    name.add_child(token("PROG", 1, &[Tag::WORD, Tag::PROGRAM_TEXT_AREA]));
    unit.add_child(name);
    unit.add_child(token("comment", 2, &[Tag::COMMENT]));
    let body = node("body");
    let s1 = node("stmt");
    s1.add_child(token("MOVE", 3, &[Tag::WORD]));
    s1.add_child(token(" ", 3, &[Tag::WHITESPACE]));
    s1.add_child(token("X", 3, &[Tag::WORD]));
    body.add_child(s1);
    let water = Tree::new(Data::InWater);
    water.add_child(token("junk", 4, &[Tag::WATER]));
    body.add_child(water);
    let s2 = node("stmt");
    s2.add_child(token("STOP", 5, &[Tag::WORD]));
    body.add_child(s2);
    body.add_child(node("empty"));
    unit.add_child(body);
    unit.add_child(token(".", 6, &[Tag::SEPARATOR]));
    unit
}

fn nodes(tree: &Rc<Tree>, expr: &str) -> Vec<String> {
    get_matches(tree, expr).unwrap().iter().map(print_node).collect()
}

fn number(tree: &Rc<Tree>, expr: &str) -> f64 {
    match evaluate(tree, expr).unwrap() {
        Value::Number(n) => n,
        v => panic!("{} gave {:?}", expr, v),
    }
}

#[test]
fn root_is_the_document_node() {
    let t = sample();
    assert_eq!(nodes(&t, "/"), ["E / unit"]);
    assert_eq!(nodes(&t, "/unit"), Vec::<String>::new());
    assert_eq!(nodes(&t, "/*"), ["E /0 name", "E /2 body"]);
    assert_eq!(number(&t, "count(/)"), 1.0);
    // Absolute paths start at the root even from a nested context.
    let stmt = get_matches(&t, "//stmt").unwrap()[0].tree().unwrap().clone();
    assert_eq!(nodes(&stmt, "/*[1]"), ["E /0 name"]);
    assert_eq!(nodes(&stmt, "../.."), ["E / unit"]);
}

#[test]
fn node_kinds() {
    let t = sample();
    assert_eq!(number(&t, "count(//node())"), 14.0);
    assert_eq!(number(&t, "count(//*)"), 6.0);
    assert_eq!(number(&t, "count(//text())"), 7.0);
    assert_eq!(nodes(&t, "//comment()"), ["T /1 comment"]);
    let kinds: Vec<NodeKind> = get_matches(&t, "/node()").unwrap().iter().map(Node::kind).collect();
    assert_eq!(kinds, [NodeKind::Element, NodeKind::Comment, NodeKind::Element, NodeKind::Text]);
}

#[test]
fn water_is_an_element_named_water() {
    let t = sample();
    assert_eq!(nodes(&t, "//water"), ["E /2/1 water"]);
    assert_eq!(nodes(&t, "//water/text()"), ["T /2/1/0 junk"]);
    assert_eq!(evaluate_to_string(&t, "local-name(//body/*[2])").unwrap().as_deref(), Some("water"));
    // Water has only a line attribute: no ns, it is not a Start marker.
    assert_eq!(nodes(&t, "//water/@*"), ["A /2/1 line=4"]);
    assert_eq!(nodes(&t, "//water/text()/@tag"), ["A /2/1/0 tag=WATER"]);
}

#[test]
fn attributes() {
    let t = sample();
    assert_eq!(nodes(&t, "//body/@*"), ["A /2 line=3", "A /2 ns=cobol"]);
    // Comments are skipped for the line; tokens list their tags.
    assert_eq!(nodes(&t, "/@line"), ["A / line=1"]);
    assert_eq!(nodes(&t, "//comment()/@*"), ["A /1 line=0", "A /1 tag=COMMENT"]);
    assert_eq!(nodes(&t, "//empty/@line"), ["A /2/3 line=0"]);
    assert_eq!(nodes(&t, "//stmt[@line = 5]"), ["E /2/2 stmt"]);
    assert_eq!(nodes(&t, "//text()[@tag = 'WHITESPACE']"), ["T /2/0/1  "]);
}

#[test]
fn string_values_follow_koopa_navigator() {
    let t = sample();
    // Elements have no string-value (Java null) ...
    assert!(matches!(evaluate(&t, "string(//name)").unwrap(), Value::Null));
    assert!(matches!(evaluate(&t, "name(//name)").unwrap(), Value::Null));
    assert_eq!(evaluate_to_string(&t, "concat('<', //name, '>')").unwrap().as_deref(), Some("<null>"));
    assert_eq!(evaluate_to_string(&t, "concat('<', name(//name), '>')").unwrap().as_deref(), Some("<>"));
    assert_eq!(evaluate(&t, "//name = 'PROG'").unwrap_err().java_exception(), "NullPointerException");
    assert_eq!(evaluate(&t, "string-length(//name)").unwrap_err().java_exception(), "NullPointerException");
    assert!(evaluate(&t, "number(//name)").unwrap().to_number().is_nan());
    // ... but text nodes do, and comparisons go through them.
    assert_eq!(nodes(&t, "//*[text() = 'PROG']"), ["E /0 name"]);
    assert_eq!(evaluate_to_string(&t, "string(//name/text())").unwrap().as_deref(), Some("PROG"));
    // The comment has no string-value either.
    assert!(matches!(evaluate(&t, "string(//comment())").unwrap(), Value::Null));
}

#[test]
fn descendant_or_self_quirk() {
    let t = sample();
    // From a childless node which is not the root, Koopa's iterator carries
    // on with the rest of the document.
    assert_eq!(nodes(&t, "//empty/descendant-or-self::node()"), ["E /2/3 empty", "T /3 ."]);
    assert_eq!(nodes(&t, "//empty//text()"), Vec::<String>::new());
    assert_eq!(nodes(&t, "//water/text()/descendant-or-self::*"), ["E /2/2 stmt", "E /2/3 empty"]);
    // The descendant axis is Jaxen's own and has no such quirk.
    assert_eq!(nodes(&t, "//empty/descendant::node()"), Vec::<String>::new());
    // From nodes with children it is correct.
    assert_eq!(nodes(&t, "//stmt[2]/descendant-or-self::node()"), ["E /2/2 stmt", "T /2/2/0 STOP"]);
}

#[test]
fn axes() {
    let t = sample();
    assert_eq!(nodes(&t, "//water/following-sibling::*"), ["E /2/2 stmt", "E /2/3 empty"]);
    assert_eq!(nodes(&t, "//water/preceding-sibling::node()"), ["E /2/0 stmt"]);
    assert_eq!(nodes(&t, "//water/ancestor::*"), ["E / unit", "E /2 body"]);
    assert_eq!(nodes(&t, "//water/preceding::text()"), ["T /0/0 PROG", "T /2/0/0 MOVE", "T /2/0/1  ", "T /2/0/2 X"]);
    assert_eq!(nodes(&t, "//water/preceding::node()[1]"), ["T /2/0/2 X"]);
    assert_eq!(nodes(&t, "//water/ancestor::*[1]"), ["E /2 body"]);
    assert_eq!(nodes(&t, "//text()[. = 'X']/../.."), ["E /2 body"]);
    // Errors where Java throws.
    assert_eq!(evaluate(&t, "//water/following::*").unwrap_err().java_exception(), "NullPointerException");
    assert_eq!(evaluate(&t, "following-sibling::*").unwrap_err().java_exception(), "NullPointerException");
    assert_eq!(evaluate(&t, "//body/@line/..").unwrap_err().java_exception(), "ClassCastException");
    assert!(matches!(evaluate(&t, "//body/namespace::*"), Err(Error::UnsupportedAxis(_))));
    // An empty context set never reaches the failing axis.
    assert_eq!(nodes(&t, "//nothing/following::*"), Vec::<String>::new());
}

#[test]
fn positional_predicates_and_dedup() {
    let t = sample();
    assert_eq!(nodes(&t, "//stmt[1]"), ["E /2/0 stmt"]);
    assert_eq!(nodes(&t, "//stmt[last()]"), ["E /2/2 stmt"]);
    assert_eq!(nodes(&t, "(//text())[2]"), ["T /2/0/0 MOVE"]);
    // Jaxen truncates numeric predicates.
    assert_eq!(nodes(&t, "//body/*[1.9]"), ["E /2/0 stmt"]);
    // Nodes found for an earlier context node are dropped before the
    // predicate is applied for later ones (Jaxen's DefaultStep).
    assert_eq!(nodes(&t, "//stmt/ancestor::*[1]"), ["E /2 body"]);
    // Standard XPath gives unit and body; here "." (a child of unit, so the
    // first context node) claims unit, which is then unavailable to PROG.
    assert_eq!(nodes(&t, "//text()/ancestor::*[2]"), ["E /2 body"]);
}

#[test]
fn numbers_and_strings() {
    let t = sample();
    assert_eq!(number(&t, "1 + 2 * 3"), 7.0);
    assert_eq!(evaluate_to_string(&t, "string(10 div 4)").unwrap().as_deref(), Some("2.5"));
    assert_eq!(evaluate_to_string(&t, "substring('koopa', 2, 3)").unwrap().as_deref(), Some("oop"));
    assert_eq!(evaluate_to_string(&t, "translate('koopa', 'o', 'O')").unwrap().as_deref(), Some("kOOpa"));
    assert!(matches!(evaluate(&t, "0 = -0").unwrap(), Value::Boolean(false)));
    // Text nodes convert to NaN when compared with numbers (Jaxen 1.1.1).
    assert!(matches!(evaluate(&t, "//stmt/@line = 3").unwrap(), Value::Boolean(true)));
}

#[test]
fn helpers_mirror_jaxen_java() {
    let t = sample();
    assert_eq!(get_all_text(&t, "//stmt[1]").unwrap().as_deref(), Some("MOVE X"));
    assert_eq!(get_all_text(&t, ".//name").unwrap().as_deref(), Some("PROG"));
    assert_eq!(get_all_text(&t, "//stmt").unwrap(), None);
    assert_eq!(get_all_text(&t, "//nothing").unwrap(), None);
    // getAllText of the whole tree includes comments.
    assert_eq!(get_all_text(&t, "/").unwrap().as_deref(), Some("PROGcommentMOVE XjunkSTOP."));
    assert!(get_match(&t, "//stmt[2]").unwrap().is_some());
    assert!(get_match(&t, "//body/@line").is_err());
    assert!(get_matches(&t, "count(//stmt)").is_err());
    assert_eq!(evaluate_to_string(&t, "count(//stmt)").unwrap().as_deref(), Some("2"));
}

#[test]
fn compile_errors_and_late_errors() {
    assert!(matches!(compile("//stmt["), Err(Error::Syntax { .. })));
    assert!(matches!(compile("'a' | //b"), Err(Error::Syntax { .. })));
    // Unknown functions, variables and prefixes fail when evaluated.
    let t = sample();
    for e in ["foo()", "$x", "//cobol:stmt"] {
        let x = compile(e).unwrap();
        assert!(matches!(x.evaluate(&t), Err(Error::Unresolvable(_))), "{}", e);
    }
    assert!(matches!(evaluate(&t, "count(1)"), Err(Error::FunctionCall(_))));
    assert!(matches!(evaluate(&t, "concat('a')"), Err(Error::FunctionCall(_))));
}

#[test]
fn attribute_context_node() {
    let t = sample();
    let attr = get_matches(&t, "//stmt[2]/@line").unwrap().remove(0);
    let x = compile("ancestor::*").unwrap();
    let r = x.evaluate_node(&attr).unwrap().into_node_set().unwrap();
    assert_eq!(r.iter().map(print_node).collect::<Vec<_>>(), ["E / unit", "E /2 body", "E /2/2 stmt"]);
    assert_eq!(compile("string(.)").unwrap().evaluate_node(&attr).unwrap().to_xpath_string().as_deref(), Some("5"));
    assert!(compile("/").unwrap().evaluate_node(&attr).is_err());
    assert_eq!(attr.to_string(), "line = 5");
}

#[test]
fn grammar_generator_style_queries() {
    // `.//nested_rule`, `identifier[1]`, `begin/number` style relative paths.
    let rule = node("rule");
    let begin = node("begin");
    let num = node("number");
    num.add_child(token("42", 1, &[]));
    begin.add_child(num);
    rule.add_child(begin);
    for i in 0..3 {
        let id = node("identifier");
        id.add_child(token(&format!("id{}", i), 1, &[]));
        rule.add_child(id);
    }
    let nested = node("nested_rule");
    nested.add_child(token("n", 2, &[]));
    let inner = node("inner");
    inner.add_child(nested);
    rule.add_child(inner);
    assert_eq!(get_all_text(&rule, "begin/number").unwrap().as_deref(), Some("42"));
    assert_eq!(get_all_text(&rule, "identifier[1]").unwrap().as_deref(), Some("id0"));
    assert_eq!(get_matches(&rule, ".//nested_rule").unwrap().len(), 1);
    assert_eq!(get_matches(&rule, "identifier").unwrap().len(), 3);
}

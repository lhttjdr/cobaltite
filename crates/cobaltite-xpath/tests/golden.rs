//! Compares `Mode::Java` against results produced by the Java implementation (koopa.jar,
//! Jaxen 1.1.1 + KoopaNavigator) with `tools/golden-xpath`.
//!
//! `tests/data/sample.tree` is a lossless dump of the Java tree for
//! `tools/golden-xpath/sample.cbl` (names, namespaces, token texts, tags and
//! line numbers); `sample.xml` is the `XMLSerializer` output for the same
//! tree; `sample.golden` holds the Java results for every expression in
//! `tools/golden-xpath/expressions.txt`.

mod common;

use std::rc::Rc;

use common::*;
use cobaltite_core::trees::Tree;
use cobaltite_xpath::Mode;

/// Expressions whose Java result is not deterministic: Java iterates a
/// token's tags in `HashSet` order, so "the first @tag" varies between runs.
const NONDETERMINISTIC: &[&str] = &["string(//text()[1]/@tag)"];

fn run_golden(tree: &Rc<Tree>, filter: impl Fn(&str) -> bool) -> (usize, Vec<String>) {
    let golden = parse_golden(&read("sample.golden"));
    assert!(golden.len() > 300, "golden file looks truncated");
    let mut failures = Vec::new();
    let mut checked = 0;
    for (expr, expected) in &golden {
        if NONDETERMINISTIC.contains(&expr.as_str()) || !filter(expr) {
            continue;
        }
        checked += 1;
        let result = cobaltite_xpath::compile_with(expr, Mode::Java).and_then(|x| x.evaluate(tree));
        let actual = print_result(&result);
        if normalise(&actual) != normalise(expected) {
            failures.push(format!(
                "=== {}\n--- java:\n{}\n--- rust:\n{}",
                expr,
                expected.join("\n"),
                actual.join("\n")
            ));
        }
    }
    (checked, failures)
}

#[test]
fn tree_dump_lines_match_java() {
    let loaded = load_tree_dump(&read("sample.tree"));
    for (t, line) in &loaded.expected_lines {
        assert_eq!(t.line(), *line, "line of {} at {}", t, path(t));
    }
}

#[test]
fn golden_results_match_java() {
    let loaded = load_tree_dump(&read("sample.tree"));
    let (checked, failures) = run_golden(&loaded.tree, |_| true);
    assert!(failures.is_empty(), "{} of {} expressions differ:\n{}", failures.len(), checked, failures.join("\n\n"));
}

#[test]
fn xml_dump_has_the_same_structure() {
    let loaded = load_tree_dump(&read("sample.tree"));
    let xml = load_xml(&read("sample.xml"));
    fn same(a: &Rc<Tree>, b: &Rc<Tree>) {
        assert_eq!(a.name(), b.name(), "at {}", path(a));
        assert_eq!(a.text(), b.text(), "at {}", path(a));
        assert_eq!(
            a.token().map(|t| t.has_tag(cobaltite_core::Tag::COMMENT)),
            b.token().map(|t| t.has_tag(cobaltite_core::Tag::COMMENT)),
            "at {}",
            path(a)
        );
        assert_eq!(a.child_count(), b.child_count(), "at {}", path(a));
        for (x, y) in a.children().iter().zip(b.children().iter()) {
            same(x, y);
        }
    }
    same(&loaded.tree, &xml);
}

/// The XML lacks tags, line numbers and namespaces, so only expressions not
/// looking at attributes can be checked against a tree loaded from it.
#[test]
fn golden_results_match_java_on_xml_tree() {
    let xml = load_xml(&read("sample.xml"));
    let (checked, failures) = run_golden(&xml, |e| !e.contains('@') && !e.contains("attribute::"));
    assert!(checked > 250);
    assert!(failures.is_empty(), "{} of {} expressions differ:\n{}", failures.len(), checked, failures.join("\n\n"));
}

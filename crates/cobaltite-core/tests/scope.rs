//! Keywords in scope (T0548, from T0530): what each rule of a scope can begin with counts as a
//! keyword there, rule by rule. Rules of the same name in different places, as the many
//! `where private def body` of the COBOL grammar, are different rules: each one counts. Keyed by
//! the name, as Java Koopa's Scoped.addAllKeywordsInScopeTo does, all but the first were left out,
//! so that a word which starts the second one was taken as a name.

use cobaltite_core::els;
use cobaltite_core::fluent::*;
use cobaltite_core::grammar::{BasicBehavior, Gid, GrammarsBuilder, Visibility};

#[test]
fn rules_of_the_same_name_each_add_their_keywords() {
    let mut b = GrammarsBuilder::new();
    let g: Gid = b.grammar("test", Box::new(BasicBehavior { namespace: "test".into(), case_sensitive: true }));
    b.simple_rule(g, "file", all(els!["a", "b", "w"]));
    // `a` and `b`, each with a nested rule `body` of its own, which begins with A and B.
    b.simple_rule(g, "a", all(els!["a$body"]));
    b.rule(g, "a$body", "body", Visibility::Private, true, all(els!["++A++"]));
    b.simple_rule(g, "b", all(els!["b$body"]));
    b.rule(g, "b$body", "body", Visibility::Private, true, all(els!["++B++"]));
    b.rule(g, "w", "w", Visibility::Public, true, any());
    b.keyword_rule(g, "w");
    let grammars = b.finish().unwrap();
    let file = grammars.rule("test", "file").unwrap();
    assert!(grammars.is_keyword_in_scope(file, "A"));
    assert!(grammars.is_keyword_in_scope(file, "B"));
    assert!(!grammars.is_keyword_in_scope(file, "C"));
}

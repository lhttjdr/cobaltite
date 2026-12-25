//! How far a parse got, which the message of a failed parse names (T0530, found by T0485
//! in the COBOL grammar): what a `%not` lookahead matches does not count. A small grammar,
//! as real programs hit it only in larger ones. That a word read again counts as when it
//! was read first is in `kept.rs` (`the_first_word_of_the_unit_goes_on`).

use cobaltite_core::data::{Data, Position, Tag, Token};
use cobaltite_core::els;
use cobaltite_core::fluent::*;
use cobaltite_core::grammar::{BasicBehavior, Expr, Gid, Grammars, GrammarsBuilder, Visibility};
use cobaltite_core::parse::Parse;
use cobaltite_core::sources::ListSource;
use cobaltite_core::targets::ListTarget;

use Tag::PROGRAM_TEXT_AREA as TEXT;

/// The words of a line, one column each.
fn words(text: &[&str]) -> Vec<Data> {
    let at = |(i, w): (usize, &&str)| {
        let (start, end) = (i as i32 + 1, i as i32 + w.len() as i32);
        Data::Token(Token::new(*w, Position::new(None, start, 1, start), Position::new(None, end, 1, end), &[TEXT]))
    };
    text.iter().enumerate().map(at).collect()
}

/// Rules `(name, body)`; keywords are read by the rule `word`.
fn grammar(rules: Vec<(&str, Expr)>) -> Grammars {
    grammar_with(rules, Visibility::Public)
}

/// The same, where the rule `word` is visible or not: if not, a word is only tokens.
fn grammar_with(rules: Vec<(&str, Expr)>, word: Visibility) -> Grammars {
    let mut b = GrammarsBuilder::new();
    let g: Gid = b.grammar("test", Box::new(BasicBehavior { namespace: "test".into(), case_sensitive: true }));
    for (name, body) in rules {
        b.simple_rule(g, name, body);
    }
    b.rule(g, "word", "word", word, true, any());
    b.keyword_rule(g, "word");
    b.finish().unwrap()
}

/// Whether `file` accepts the words, how far it got, and in which rules.
fn parse(grammars: &Grammars, text: &[&str], units: &[&str]) -> String {
    let file = grammars.rule("test", "file").unwrap();
    let units: Vec<_> = units.iter().map(|u| grammars.rule("test", u).unwrap()).collect();
    let mut parse = Parse::new(grammars, Box::new(ListSource::new(words(text)))).to(Box::new(ListTarget::default())).with_units(&units);
    let accepted = parse.accepts(file);
    parse.done();
    format!("{accepted}, up to {} in {:?}", parse.final_position().position_in_file, parse.final_rule_stack())
}

/// `file` must not go on with `ab D`. Its lookahead matches `ab` in `A B C`, but the parse
/// itself gets only as far as `A`, in rule `a`: that is where the message points.
#[test]
fn what_a_not_lookahead_matches_is_not_how_far_the_parse_got() {
    let g = grammar(vec![
        ("file", all(els![not(els!["ab", "==D=="]), "a", "==X==", eof()])),
        ("ab", all(els!["==A==", "==B=="])),
        ("a", all(els!["==A=="])),
    ]);
    let expected = "false, up to 1 in [\"file\"]";
    assert_eq!(parse(&g, &["A", "B", "C"], &[]), expected);
    // Also where the lookahead is a unit, whose outcome is kept.
    assert_eq!(parse(&g, &["A", "B", "C"], &["ab"]), expected);
    // A positive lookahead is not changed: here the parse itself matches what it does.
    let g = grammar(vec![
        ("file", all(els![at(els!["ab"]), "ab", "==X==", eof()])),
        ("ab", all(els!["==A==", "==B=="])),
    ]);
    assert_eq!(parse(&g, &["A", "B", "C"], &[]), "false, up to 2 in [\"file\"]");
}

/// The same with keywords, where the parse reads again what the lookahead read: `A`, and `Q`,
/// which is not `X`. The words are known by then, and the rule which reads words need not run
/// again; the parse still got as far as `Q`, as without the lookahead (in Koopa, too, a message
/// points at the word which is not the keyword).
#[test]
fn words_which_a_not_lookahead_read_count_where_the_parse_reads_them() {
    let g = grammar(vec![("file", all(els![not(els!["++A++", "++B++"]), "++A++", "++X++", eof()]))]);
    assert_eq!(parse(&g, &["A", "Q"], &[]), "false, up to 2 in [\"file\"]");
    // Without the lookahead: the same.
    let g = grammar(vec![("file", all(els!["++A++", "++X++", eof()]))]);
    assert_eq!(parse(&g, &["A", "Q"], &[]), "false, up to 2 in [\"file\"]");
    // Where the words are only tokens, and what is known of them tells how far they go.
    for file in [all(els![not(els!["++A++", "++B++"]), "++A++", "++X++", eof()]), all(els!["++A++", "++X++", eof()])] {
        let g = grammar_with(vec![("file", file)], Visibility::Private);
        assert_eq!(parse(&g, &["A", "Q"], &[]), "false, up to 2 in [\"file\"]");
    }
}

/// A rule which failed is not tried again at the same place: what came of it is kept. What
/// its rules reached the first time, here `ab` in the lookahead, counts where the parse
/// takes it again, as without the lookahead (review of T0530).
#[test]
fn what_a_failed_rule_reached_counts_where_its_outcome_is_used_again() {
    let rules = |file: Expr| vec![("file", file), ("x", all(els!["ab", "==D=="])), ("ab", all(els!["==A==", "==B=="]))];
    let with_not = || all(els![not(els!["x", "==Z=="]), "x", eof()]);
    let without = || all(els!["x", eof()]);
    let expected = "false, up to 2 in [\"x\", \"file\"]";
    for units in [&[][..], &["x"][..]] {
        assert_eq!(parse(&grammar(rules(without())), &["A", "B", "C"], units), expected);
        assert_eq!(parse(&grammar(rules(with_not())), &["A", "B", "C"], units), expected);
    }
}

/// A limiter runs with the stack where the limit was set, here in `file`, outside of `r`. Its
/// keyword, which the rule `word` reads, is how far the parse got, while `r` takes what comes
/// before it. The rules of that place are those of the limiter's stack, once each, also where
/// what came of `r` is kept (review of T0530).
#[test]
fn a_limiter_reached_in_a_rule_tells_its_own_rules() {
    let g = grammar(vec![
        ("file", all(els![Expr::UpTo(Box::new(el("r")), Box::new(el("++THEN++"))), "++THEN++", "==Z==", eof()])),
        ("r", all(els!["++A++", many(els![any()])])),
    ]);
    assert_eq!(parse(&g, &["A", "THEN", "X"], &[]), "false, up to 2 in [\"file\"]");
}

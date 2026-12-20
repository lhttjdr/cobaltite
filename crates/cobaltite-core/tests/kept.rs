//! What is kept of a parse must not be used again where it would be wrong. Here
//! are small grammars for the cases which hardly occur in real programs: in each
//! of them, what was kept for a unit does not fit any more after the change,
//! though its text is the same.

use cobaltite_core::data::{Data, Position, Tag, Token};
use cobaltite_core::els;
use cobaltite_core::fluent::*;
use cobaltite_core::grammar::{BasicBehavior, Expr, Gid, Grammars, GrammarsBuilder};
use cobaltite_core::parse::Parse;
use cobaltite_core::sources::ListSource;
use cobaltite_core::targets::ListTarget;

use Tag::{NUMBER, PROGRAM_TEXT_AREA as TEXT, WHITESPACE, WORD};

/// A token on line 1, at a column.
fn at(column: i32, text: &str, tags: &[Tag]) -> Data {
    in_file(column, column, text, tags)
}

fn in_file(position: i32, column: i32, text: &str, tags: &[Tag]) -> Data {
    let end = text.len() as i32 - 1;
    let (start, end) = (Position::new(None, position, 1, column), Position::new(None, position + end, 1, column + end));
    Data::Token(Token::new(text, start, end, tags))
}

/// A grammar with the rule `file`, and the rule `unit` which gets kept.
fn grammar(rules: Vec<(&str, Vec<Expr>)>) -> Grammars {
    let mut b = GrammarsBuilder::new();
    let g: Gid = b.grammar("test", Box::new(BasicBehavior { namespace: "test".into(), case_sensitive: true }));
    for (name, es) in rules {
        b.simple_rule(g, name, all(es));
    }
    // A word goes on after a hyphen.
    b.simple_rule(g, "word", all(els![any(), many(els!["==-==", any()])]));
    b.keyword_rule(g, "word");
    b.finish().unwrap()
}

/// Everything which comes out of a parse.
fn dump(parse: &mut Parse, accepted: bool) -> String {
    parse.done();
    let data = &parse.target::<ListTarget>().unwrap().data;
    let line = |d: &Data| match d {
        Data::Token(t) => format!("{} at {} skipped {}\n", t.text(), t.start().position_in_file, t.is_skipped()),
        d => format!("{d:?}\n"),
    };
    let data: String = data.iter().map(line).collect();
    format!("{accepted}, up to {} in {:?}\n{data}", parse.final_position().position_in_file, parse.final_rule_stack())
}

/// Compares a parse which starts from nothing with one which uses what was kept
/// before the change, and with one which knows nothing of units. Tells how many
/// units were used again. The tokens are made anew for each parse, for it changes
/// them.
fn change(grammars: &Grammars, before: impl Fn() -> Vec<Data>, after: impl Fn() -> Vec<Data>) -> usize {
    let file = grammars.rule("test", "file").unwrap();
    let units = [grammars.rule("test", "unit").unwrap()];
    let plain = |data| Parse::new(grammars, Box::new(ListSource::new(data))).to(Box::new(ListTarget::default()));
    let start = |data| plain(data).with_units(&units);

    let mut first = start(before()).keeping(None);
    first.accepts(file);
    let kept = first.take_kept();

    let mut whole = start(after());
    let accepted = whole.accepts(file);
    let whole = dump(&mut whole, accepted);
    let mut without = plain(after());
    let accepted = without.accepts(file);
    assert_eq!(dump(&mut without, accepted), whole);
    let mut again = start(after()).keeping(kept);
    let accepted = again.accepts(file);
    assert_eq!(whole, dump(&mut again, accepted));
    again.take_kept().unwrap().counts().0
}

#[test]
fn what_is_the_same_is_used_again() {
    let g = grammar(vec![("file", els!["==A==", "unit", any(), eof()]), ("unit", els![any()])]);
    let file = |last: &'static str| move || vec![at(1, "A", &[TEXT]), at(2, "x", &[TEXT]), at(3, last, &[TEXT])];
    assert_eq!(1, change(&g, file("y"), file("z")));
}

#[test]
fn the_unit_is_at_another_column() {
    let left = all(els![Expr::Ranged(1, 5), any()]);
    let g = grammar(vec![("file", els!["==A==", "unit", eof()]), ("unit", els![one_of(els![with("left", els![left]), any()])])]);
    let file = |column| move || vec![at(1, "A", &[TEXT]), at(column, "x", &[TEXT])];
    assert_eq!(0, change(&g, file(3), file(9)));
}

#[test]
fn the_unit_has_other_tags() {
    let number = all(els![tagged(NUMBER), any()]);
    let g = grammar(vec![("file", els!["==A==", "unit", eof()]), ("unit", els![one_of(els![with("number", els![number]), any()])])]);
    let file = |tag| move || vec![at(1, "A", &[TEXT]), at(2, "1", &[TEXT, tag])];
    assert_eq!(0, change(&g, file(NUMBER), file(WORD)));
}

#[test]
fn the_unit_is_in_another_rule() {
    let in_a = Expr::Native("in_a".into(), std::sync::Arc::new(|parse: &mut Parse, _| parse.is_matching(&["a"]) && parse.forward().is_some()));
    let g = grammar(vec![
        ("file", els![one_of(els!["a", "b"]), eof()]),
        ("a", els!["==A==", "unit"]),
        ("b", els!["==B==", "unit"]),
        ("unit", els![one_of(els![with("inA", els![in_a]), any()])]),
    ]);
    let file = |first: &'static str| move || vec![at(1, first, &[TEXT]), at(2, "x", &[TEXT])];
    assert_eq!(0, change(&g, file("A"), file("B")));
}

/// As if the first token comes from a copybook, and the second one from the file.
#[test]
fn the_tokens_of_the_unit_change_places() {
    let g = grammar(vec![
        ("file", els![any(), "unit", eof()]),
        ("unit", els!["first", "second"]),
        ("first", els![any()]),
        ("second", els![any()]),
    ]);
    let file = |second: i32| move || vec![in_file(0, 1, "A", &[TEXT]), in_file(10, 2, "x", &[TEXT]), in_file(second, 3, "y", &[TEXT])];
    assert_eq!(0, change(&g, file(20), file(5)));
    assert_eq!(0, change(&g, file(5), file(20)));
}

/// REPLACING can put a token in two places. Here the first unit tells whether it
/// is skipped, also for the second one.
#[test]
fn a_token_is_in_two_units() {
    let g = grammar(vec![
        ("file", els![one_or_more(els!["unit"]), eof()]),
        ("unit", els![one_of(els![all(els!["==SKIP==", "==END=="]), all(els!["==TAKE==", noskip(els![any()]), "==END=="])])]),
    ]);
    let file = |first: &'static str| {
        move || {
            let space = at(5, " ", &[TEXT, WHITESPACE]);
            let end = |column| at(column, "END", &[TEXT]);
            vec![at(1, first, &[TEXT]), space.clone(), end(6), at(10, "TAKE", &[TEXT]), space, end(15)]
        }
    };
    assert_eq!(0, change(&g, file("SKIP"), file("TAKE")));
}

/// The word before the unit is not its own, and the rule around the unit does not
/// match. So what it has there is as far as the parse gets.
#[test]
fn a_rule_in_the_unit_matches_nothing() {
    let g = grammar(vec![
        ("file", els![any(), optional(els!["unit"]), "==END==", eof()]),
        ("unit", els!["nothing", "==Q=="]),
        ("nothing", els![optional(els!["==P=="])]),
    ]);
    let file = |last: &'static str| move || vec![at(1, "A", &[TEXT]), at(2, "x", &[TEXT]), at(3, last, &[TEXT])];
    assert_eq!(1, change(&g, file("y"), file("z")));
}

/// The words at the start of the unit were already read before it. It still has
/// to count how far one has to look for these.
#[test]
fn the_first_word_of_the_unit_goes_on() {
    let dispatched = |word: &str| Expr::Dispatched(vec![(word.into(), any())]);
    let g = grammar(vec![
        ("file", els![not(els![dispatched("X"), "==Q=="]), "unit", many(els![any()]), eof()]),
        ("unit", els![dispatched("X")]),
    ]);
    let file = |second: &'static str| move || vec![at(1, "X", &[TEXT]), at(2, second, &[TEXT]), at(3, "B", &[TEXT])];
    assert_eq!(0, change(&g, file("A"), file("-")));
}

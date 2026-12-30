//! Where a quoted word of a grammar ends (design/grammar-files.md): it is a whole word of the source, though the separation of the tokens
//! parts `C0` into `C` and `0`. Rows KGFILE-019 to KGFILE-022 and KGFILE-024.

use cobaltite_core::data::{Data, Position, Tag, Token};
use cobaltite_core::els;
use cobaltite_core::fluent::*;
use cobaltite_core::grammar::dsl::literal as quoted;
use cobaltite_core::grammar::{BasicBehavior, Expr, Gid, GrammarsBuilder};
use cobaltite_core::parse::Parse;
use cobaltite_core::sources::{ListSource, TokenSeparationLogic};
use cobaltite_core::targets::ListTarget;

/// The tokens of a line of program text, as the parser gets them.
fn tokens(text: &str) -> Vec<Data> {
    let end = text.len() as i32;
    let line = Token::new(text, Position::new(None, 1, 1, 1), Position::new(None, end, 1, end), &[Tag::PROGRAM_TEXT_AREA]);
    TokenSeparationLogic::apply(&line).into_iter().map(Data::Token).collect()
}

/// A token which is no program text: of a continuation, or the end of a line.
fn beside(text: &str, tag: Tag) -> Data {
    Data::Token(Token::new(text, Position::new(None, 1, 1, 1), Position::new(None, 1, 1, 1), &[tag]))
}

/// Whether the rule takes all of the tokens.
fn takes_tokens(rule: Expr, tokens: Vec<Data>) -> bool {
    let mut b = GrammarsBuilder::new();
    let g: Gid = b.grammar("test", Box::new(BasicBehavior { namespace: "test".into(), case_sensitive: false }));
    b.simple_rule(g, "file", all(els![rule, eof()]));
    b.simple_rule(g, "word", any());
    b.keyword_rule(g, "word");
    let grammars = b.finish().unwrap();
    let file = grammars.rule("test", "file").unwrap();
    let mut parse = Parse::new(&grammars, Box::new(ListSource::new(tokens))).to(Box::new(ListTarget::default()));
    parse.accepts(file)
}

fn takes(rule: Expr, text: &str) -> bool {
    takes_tokens(rule, tokens(text))
}

fn number() -> Expr {
    all(els![tagged(Tag::NUMBER), any()])
}

/// KGFILE-019: 'C' is the word C, with a space, a comma or the end of the line behind it, and not the beginning of a name.
#[test]
fn a_quoted_word_is_a_whole_word() {
    let c = || quoted("C");
    assert!(takes(c(), "C") && takes(c(), "c"));
    assert!(takes(all(els![c(), number()]), "C 0"));
    assert!(takes(all(els![c(), "==,=="]), "C,"));
    for name in ["C0", "C1X", "C_X", "C_", "C-X", "CX"] {
        assert!(!takes(all(els![c(), many(els![any()])]), name), "{name}");
    }
    // Another word on the next line, without a continuation.
    let lines = |second: &str| [tokens("C"), vec![beside("\n", Tag::END_OF_LINE)], tokens(second)].concat();
    assert!(takes_tokens(all(els![c(), number()]), lines("0")));
    assert!(takes_tokens(all(els![c(), any()]), lines("X")));
}

/// A quoted word which ends in no letter is the word alone, and no look for a longer word behind it: the `-` of `A - 1` is
/// followed by a number (KGFILE-019).
#[test]
fn a_quoted_word_which_ends_in_no_letter() {
    assert!(takes(all(els![quoted("A"), quoted("-"), number()]), "A - 1"));
}

/// KGFILE-020: with `++` behind it something is to stand right behind the word, as in the exponent and in BINARY_FLOAT of SQL.kg.
#[test]
fn a_glued_word_goes_on() {
    let exponent = || all(els![quoted("E"), optional(els![noskip(els!["==+=="])]), noskip(els![number()])]);
    let float = || all(els![number(), noskip(els!["==.=="]), noskip(els![number()]), noskip(els![exponent()])]);
    assert!(takes(float(), "1.5E3") && takes(float(), "1.5E+3") && !takes(float(), "1.5E 3"));
    let binary = || all(els![quoted("BINARY"), noskip(els!["==_==", quoted("FLOAT")])]);
    assert!(takes(binary(), "BINARY_FLOAT") && !takes(binary(), "BINARY _FLOAT"));
    let hexadecimal = all(els![quoted("X"), noskip(els![tagged(Tag::STRING), any()])]);
    assert!(takes(hexadecimal, "X\"41\""));
    assert!(takes(all(els![quoted("POINT-"), noskip(els![number()])]), "POINT-12"));
}

/// KGFILE-024: the same in the middle of a sequence of `++`, and for each word of a group before one.
#[test]
fn a_glued_word_in_a_sequence_and_in_a_group() {
    assert!(takes(all(els![number(), noskip(els![quoted("E"), number()])]), "1E3"));
    let group = || all(els![one_of(els![quoted("E"), quoted("D")]), noskip(els![number()])]);
    assert!(takes(group(), "E3") && takes(group(), "D3") && !takes(group(), "D 3"));
    let nested = || all(els![number(), noskip(els![all(els![quoted("E"), optional(els![noskip(els!["==+=="])])])]), noskip(els![number()])]);
    assert!(takes(nested(), "1E5") && takes(nested(), "1E+5"));
    // The last word of the sequence has nothing glued to it.
    assert!(!takes(all(els![number(), noskip(els![quoted("E")]), number()]), "1E3"));
}

/// KGFILE-021: words with digits, and those which begin like them.
#[test]
fn quoted_words_with_digits() {
    let is = |word: &str, text: &str| takes(quoted(word), text);
    for (word, longer) in [("LOG", "LOG10"), ("EXP", "EXP10"), ("FLOAT", "FLOAT32")] {
        assert!(is(word, word) && is(longer, longer) && !is(word, longer) && !is(longer, word), "{word}");
    }
    assert!(is("POINTER-32", "POINTER-32") && !is("POINTER-32", "POINTER-321") && !is("LOG10", "LOG10X"));
}

/// KGFILE-022: a name which goes on over a continuation, with a digit, with letters and behind a digit.
#[test]
fn a_name_over_a_continuation() {
    let continued = |first: &str, second: &str| [tokens(first), vec![beside("   ", Tag::SKIPPED), beside("\n", Tag::SKIPPED), beside("      -    ", Tag::SKIPPED)], tokens(second)].concat();
    for rest in ["0", "ONV", "_X"] {
        assert!(!takes_tokens(all(els![quoted("C"), many(els![any()])]), continued("C", rest)), "{rest}");
    }
    assert!(!takes_tokens(all(els![quoted("LOG10"), many(els![any()])]), continued("LOG10", "0")));
    assert!(takes_tokens(all(els![quoted("C"), "==,=="]), continued("C", ",")));
}

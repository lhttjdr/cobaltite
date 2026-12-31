//! How a directive gets its place between the program areas: a line with a
//! directive becomes area tokens around a single tree. Ported from upstream's
//! `CompilerDirectivesTest`.

use std::rc::Rc;
use std::sync::Arc;

use cobaltite_cobol::sources::{CompilerDirectives, ProgramArea};
use cobaltite_cobol::{SourceFormat, TabStops};
use cobaltite_core::data::{Data, Tag, TokenRef};
use cobaltite_core::sources::{LineSplitter, Source};
use cobaltite_core::trees::Tree;
use cobaltite_grammars::tokens::directive_parser;

fn drained(mut source: impl Source) -> Vec<Data> {
    std::iter::from_fn(|| source.next()).collect()
}

fn directives_only(text: &str) -> Vec<Data> {
    let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
    let lines = LineSplitter::new(None, text);
    drained(CompilerDirectives::new(Box::new(lines), SourceFormat::FIXED, directive_parser(grammars)))
}

fn through(text: &str) -> Vec<Data> {
    let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
    let lines = LineSplitter::new(None, text);
    let directives = CompilerDirectives::new(Box::new(lines), SourceFormat::FIXED, directive_parser(grammars));
    drained(ProgramArea::new(Box::new(directives), 1, TabStops::new()))
}

/// The one directive, and its position.
fn directive(stream: &[Data]) -> (usize, Rc<Tree>) {
    let found: Vec<_> = stream
        .iter()
        .enumerate()
        .filter_map(|(i, d)| if let Data::Tree(t) = d { Some((i, t.clone())) } else { None })
        .collect();
    assert_eq!(found.len(), 1, "{stream:?}");
    found.into_iter().next().unwrap()
}

fn token(stream: &[Data], i: usize) -> &TokenRef {
    stream[i].as_token().unwrap()
}

fn eject_line() -> String {
    format!("{:<72}00101700\n", "       EJECT")
}

#[test]
fn sequence_number_becomes_an_area_token() {
    let stream = through("000010 CBL LIST,MAP\n");
    assert_eq!(token(&stream, 0).text(), "000010");
    assert!(token(&stream, 0).has_tag(Tag::SEQUENCE_NUMBER_AREA));
    assert!(!token(&stream, 0).has_tag(Tag::COMPILER_DIRECTIVE));
    assert!(token(&stream, 1).has_tag(Tag::INDICATOR_AREA));
    assert!(!token(&stream, 1).has_tag(Tag::COMPILER_DIRECTIVE));
    let (_, tree) = directive(&stream);
    assert_eq!(tree.all_text(), "CBL LIST,MAP");
    assert!(tree.descendant(&["ibm", "process", "sequenceNumber"]).is_none());
    for t in tree.tokens() {
        assert!(t.has_tag(Tag::COMPILER_DIRECTIVE) && !t.has_tag(Tag::PROGRAM_TEXT_AREA), "{t:?}");
    }
}

#[test]
fn column_one_card_stands_alone() {
    let stream = through("PROCESS OPTIMIZE(0)\n");
    let (at, tree) = directive(&stream);
    assert_eq!(at, 0);
    assert_eq!(tree.all_text(), "PROCESS OPTIMIZE(0)");
    assert_eq!(tree.descendant(&["ibm", "process", "optionsList", "option"]).unwrap().all_text(), "OPTIMIZE(0)");
}

#[test]
fn identification_area_leaves_the_directive() {
    let stream = through(&eject_line());
    assert_eq!(directive(&stream).1.all_text(), "EJECT");
    let id = stream.iter().filter_map(|d| d.as_token()).find(|t| t.has_tag(Tag::IDENTIFICATION_AREA)).unwrap();
    assert_eq!(id.text(), "00101700");
    assert!(!id.has_tag(Tag::PROGRAM_TEXT_AREA));
    // Nothing gets lost.
    let text: String = stream
        .iter()
        .map(|d| match d {
            Data::Tree(t) => t.all_text(),
            d => d.as_token().unwrap().text().to_string(),
        })
        .collect();
    assert_eq!(text, eject_line());
}

#[test]
fn format_switch_tags_the_tail() {
    let stream = through("       >> source format is free    *> witty remark\n");
    let (at, tree) = directive(&stream);
    assert_eq!(tree.all_text(), ">> source format is free");
    let tail = token(&stream, at + 1);
    assert_eq!(tail.text(), "    *> witty remark");
    assert!(tail.has_tag(Tag::PROGRAM_TEXT_AREA) && tail.has_tag(SourceFormat::FREE.tag()));
    assert!(token(&stream, at + 2).has_tag(SourceFormat::FREE.tag()));
}

#[test]
fn indicator_becomes_an_area_token() {
    let stream = through("      $SET SOURCEFORMAT\"FREE\"\n");
    assert_eq!(token(&stream, 1).text(), "$");
    assert!(token(&stream, 1).has_tag(Tag::INDICATOR_AREA));
    let (_, tree) = directive(&stream);
    assert_eq!(tree.all_text(), "SET SOURCEFORMAT\"FREE\"");
    assert!(tree.descendant(&["mf", "set", "indicator"]).is_none());
    assert!(tree.tokens().iter().all(|t| t.has_tag(Tag::SOURCE_FORMAT_DIRECTIVE)));
}

#[test]
fn before_the_program_areas() {
    let (_, tree) = directive(&directives_only("000010 CBL LIST\n"));
    assert_eq!(tree.descendant(&["ibm", "process", "sequenceNumber"]).unwrap().all_text(), "000010");

    let stream = directives_only(&eject_line());
    let (at, _) = directive(&stream);
    let rest = token(&stream, at + 1);
    assert!(rest.text().ends_with("00101700"));
    assert!(!rest.has_any_tag(&[Tag::PROGRAM_TEXT_AREA, Tag::IDENTIFICATION_AREA]));
}

#[test]
fn trailing_text_makes_it_no_directive() {
    let stream = directives_only("       EJECT        CBL LIST\n");
    assert!(stream.iter().all(|d| d.as_token().is_some()));
}

#[test]
fn a_set_setting_is_no_directive_node() {
    let (_, tree) = directive(&directives_only("      $SET LINKCOUNT(64)\n"));
    assert_eq!(tree.descendant(&["mf", "set", "setting"]).unwrap().all_text(), "LINKCOUNT(64)");
    assert!(tree.descendant(&["mf", "set", "directive"]).is_none());
}

#[test]
fn values_in_conditional_compilation() {
    let part = |line: &str, path: &[&str]| {
        let (_, tree) = directive(&through(&format!("      {line}\n")));
        assert!(!tree.all_text().is_empty() && tree.descendant(&["iso", "instruction"]).is_some(), "{line}");
        tree.descendant(path).map(|t| t.all_text())
    };
    let value = ["iso", "instruction", "define", "value"];
    for (text, v) in [("AS 5", "5"), ("5 OVERRIDE", "5"), ("AS -1.5", "-1.5"), ("AS 2 + 3", "2 + 3"), ("'a'", "'a'")] {
        assert_eq!(part(&format!(">>DEFINE N {text}"), &value).as_deref(), Some(v), "{text}");
        assert_eq!(part(&format!(">>DEFINE CONSTANT N {text}"), &value).as_deref(), Some(v), "{text}");
    }
    let condition = ["iso", "instruction", "if", "condition"];
    assert_eq!(part(">>IF N > 5 AND M = -1", &condition).as_deref(), Some("N > 5 AND M = -1"));
}

/// As `>>SOURCE FORMAT IS` does.
#[test]
fn source_format_by_set() {
    let of = |value: &str| {
        let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
        let text = format!("       >>SET SOURCEFORMAT {value}\nMOVE A TO B\n");
        let lines = LineSplitter::new(None, &text);
        let stream = drained(CompilerDirectives::new(Box::new(lines), SourceFormat::FIXED, directive_parser(grammars)));
        let move_ = stream.iter().filter_map(|d| d.as_token()).find(|t| t.text().contains("MOVE")).unwrap().clone();
        move_.has_tag(Tag::FREE)
    };
    assert!(of("\"FREE\"") && of("'free'"));
    assert!(!of("\"FIXED\""));
}

/// A `$SET` first in a comment line, with DIRECTIVES-IN-COMMENTS (HRCDRHCDIR2S of Visual COBOL 11.0: "processed even if
/// the line is a comment line (asterisk in column 7)"): a directive whose tree holds `SET` and what follows, the `*` an
/// indicator area token before it; without the directive no tree, the comment line it is. After it the format which it
/// sets holds, as after any `$SET`.
#[test]
fn set_in_a_comment_line_hrcdrhcdir2s() {
    let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
    let run = |on: bool, text: &str| {
        let lines = LineSplitter::new(None, text);
        let directives = CompilerDirectives::new(Box::new(lines), SourceFormat::FIXED, directive_parser(grammars.clone()))
            .with_directives_in_comments(on, |_, before| before);
        drained(ProgramArea::new(Box::new(directives), 1, TabStops::new()))
    };
    for text in ["      *$SET SOURCEFORMAT\"FREE\"\nMOVE A TO B\n", "      *   $SET SOURCEFORMAT\"FREE\"\nMOVE A TO B\n"] {
        let stream = run(true, text);
        let (at, tree) = directive(&stream);
        assert_eq!(tree.all_text(), "SET SOURCEFORMAT\"FREE\"", "{text}");
        assert!(tree.descendant(&["mf", "set", "inComment"]).is_none(), "{text}");
        let star = stream[..at].iter().filter_map(|d| d.as_token()).find(|t| t.text() == "*").expect("the asterisk");
        assert!(star.has_tag(Tag::INDICATOR_AREA) && star.start().column() == 7, "{text}");
        let move_ = stream.iter().filter_map(|d| d.as_token()).find(|t| t.text().contains("MOVE")).unwrap();
        assert!(move_.has_tag(Tag::FREE), "{text}");
        let stream = run(false, text);
        assert!(stream.iter().all(|d| d.as_token().is_some()), "{text}");
        assert!(stream.iter().filter_map(|d| d.as_token()).all(|t| !t.has_tag(Tag::FREE)), "{text}");
    }
}

/// With DIRECTIVES-IN-COMMENTS a comment line with `*` in column 7 and `$SET` first is a `$SET` line (HRCDRHCDIR2S of
/// Visual COBOL 11.0): one which the grammar does not read as a directive is refused, as such a `$SET` line is, and not
/// left a comment; without the directive nothing is said. Here a parser which reads no line stands for such a line.
#[test]
fn unread_set_in_a_comment_line_is_refused_hrcdrhcdir2s() {
    let refusals = |on: bool| {
        let lines = LineSplitter::new(None, "      *$SET NOTRUNC\n      * a comment\n");
        let none: cobaltite_cobol::sources::DirectiveParser = Box::new(|_: &[Data], _: SourceFormat| None);
        let mut directives = CompilerDirectives::new(Box::new(lines), SourceFormat::FIXED, none).with_directives_in_comments(on, |_, before| before);
        while directives.next().is_some() {}
        directives.indented_directives().iter().map(|r| r.text.clone()).collect::<Vec<_>>()
    };
    let found = refusals(true);
    assert!(found.len() == 1 && found[0].contains("not read as a $SET") && found[0].contains("HRCDRHCDIR2S"), "{found:?}");
    assert_eq!(refusals(false), Vec::<String>::new());
}

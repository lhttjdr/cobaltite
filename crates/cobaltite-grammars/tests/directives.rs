//! How a directive gets its place between the program areas: a line with a
//! directive becomes area tokens around a single tree. Ported from upstream's
//! `CompilerDirectivesTest`.

use std::rc::Rc;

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
    let grammars = Rc::new(cobaltite_grammars::build_grammars().0);
    let lines = LineSplitter::new(None, text);
    drained(CompilerDirectives::new(Box::new(lines), SourceFormat::FIXED, directive_parser(grammars)))
}

fn through(text: &str) -> Vec<Data> {
    let grammars = Rc::new(cobaltite_grammars::build_grammars().0);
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

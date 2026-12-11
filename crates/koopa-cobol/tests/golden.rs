//! Golden tests: the COBOL source pipeline compared against the output of
//! the Java implementation (see tools/golden-cobol/).
//!
//! The pipeline is the non-preprocessing chain of `CobolTokens`:
//! LineSplitter -> CompilerDirectives -> ProgramArea -> TokenSeparator ->
//! InlineComments -> ContinuationOfLines (-> Replacing -> LOCCount).
//! TokenSeparator comes from koopa-core; LineSplitter is a minimal stand-in
//! defined here. The DirectivesGrammar parse is
//! replaced by a small hand-written recognizer for the directives used in
//! the test data.

use std::any::Any;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;

use koopa_cobol::sources::{
    CompilerDirectives, ContinuationOfLines, DirectiveParser, InlineComments, LOCCount, ProgramArea, Replacing,
};
use koopa_cobol::{SourceFormat, TabStops};
use koopa_core::sources::{Source, TokenSeparator, Unseen};
use koopa_core::trees::Tree;
use koopa_core::{Data, NodeName, Position, Tag, Token, TokenRef};

// ---------------------------------------------------------------------------
// Stand-in LineSplitter: line tokens plus separate END_OF_LINE tokens, with
// sticky line endings (\r\n, \r, \n) as in the Java defaults.
// ---------------------------------------------------------------------------

struct TestLineSplitter {
    tokens: VecDeque<TokenRef>,
    unseen: Unseen,
}

impl TestLineSplitter {
    fn new(text: &str) -> TestLineSplitter {
        let chars: Vec<char> = text.chars().collect();
        let endings: [&[char]; 3] = [&['\r', '\n'], &['\r'], &['\n']];
        let mut sticky: Option<&[char]> = None;
        let at_ending = |i: usize, sticky: &mut Option<&'static [char]>| -> usize {
            let candidates: Vec<&'static [char]> = match sticky {
                Some(s) => vec![*s],
                None => endings.to_vec(),
            };
            for e in candidates {
                if chars[i..].starts_with(e) {
                    *sticky = Some(e);
                    return e.len();
                }
            }
            0
        };
        let (mut file_pos, mut line, mut col) = (1i32, 1i32, 1i32);
        let mut tokens = VecDeque::new();
        let mut i = 0;
        while i < chars.len() {
            let len = at_ending(i, &mut sticky);
            let start = Position::new(None, file_pos, line, col);
            if len > 0 {
                let text: String = chars[i..i + len].iter().collect();
                i += len;
                file_pos += len as i32;
                col += len as i32;
                let end = Position::new(None, file_pos - 1, line, col - 1);
                tokens.push_back(Token::new(text, start, end, &[Tag::END_OF_LINE]));
                line += 1;
                col = 1;
            } else {
                let begin = i;
                while i < chars.len() && at_ending(i, &mut sticky) == 0 {
                    i += 1;
                    file_pos += 1;
                    col += 1;
                }
                let text: String = chars[begin..i].iter().collect();
                let end = Position::new(None, file_pos - 1, line, col - 1);
                tokens.push_back(Token::new(text, start, end, &[]));
            }
        }
        TestLineSplitter { tokens, unseen: Unseen::default() }
    }
}

impl Source for TestLineSplitter {
    fn next(&mut self) -> Option<Data> {
        self.unseen.pop().or_else(|| self.tokens.pop_front().map(Data::Token))
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

// ---------------------------------------------------------------------------
// Stand-in directive recognizer, building trees shaped like the ones from
// DirectivesGrammar.
// ---------------------------------------------------------------------------

fn node(name: &str, children: Vec<Rc<Tree>>) -> Rc<Tree> {
    let t = Tree::new(Data::Start(NodeName::new("directives", name)));
    for c in children {
        t.add_child(c);
    }
    t
}

fn leaf(text: &str) -> Rc<Tree> {
    Tree::new(Data::Token(Token::new(text, Position::zero(), Position::zero(), &[])))
}

fn fake_directives() -> DirectiveParser {
    Box::new(|line: &[Data], _format: SourceFormat| {
        let text: String = line
            .iter()
            .filter_map(|d| d.as_token())
            .filter(|t| !t.has_tag(Tag::END_OF_LINE))
            .map(|t| t.text())
            .collect();
        let text = text.trim();
        let lower = text.to_lowercase();
        if let Some(rest) = lower.strip_prefix(">>") {
            let words: Vec<&str> = rest.split_whitespace().collect();
            if words.first() == Some(&"source") {
                let value = words[1..].iter().find(|w| **w != "format" && **w != "is").copied().unwrap_or("");
                let format = node("format", vec![leaf(value)]);
                let instruction = node("instruction", vec![node("source", vec![format])]);
                return Some(node("directive", vec![node("iso", vec![instruction])]));
            }
            return Some(node("directive", vec![node("iso", vec![])]));
        }
        if let Some(rest) = lower.strip_prefix("$set") {
            let mut set = vec![];
            if let Some(i) = rest.find("sourceformat") {
                let param = &text[4 + i + "sourceformat".len()..];
                let param = param.split_whitespace().next().unwrap_or("");
                set.push(node("sourceformat", vec![node("parameter", vec![leaf(param)])]));
            }
            return Some(node("directive", vec![node("mf", vec![node("set", set)])]));
        }
        None
    })
}

// ---------------------------------------------------------------------------
// Pipeline & formatting.
// ---------------------------------------------------------------------------

fn build(text: &str, format: SourceFormat, stage: &str, tab_length: i32, tab_stops: TabStops) -> Box<dyn Source> {
    let mut s: Box<dyn Source> = Box::new(TestLineSplitter::new(text));
    s = Box::new(CompilerDirectives::new(s, format, fake_directives()));
    if stage == "directives" {
        return s;
    }
    s = Box::new(ProgramArea::new(s, tab_length, tab_stops));
    if stage == "area" {
        return s;
    }
    s = Box::new(TokenSeparator::new(s));
    if stage == "separator" {
        return s;
    }
    s = Box::new(InlineComments::new(s));
    if stage == "inline" {
        return s;
    }
    s = Box::new(ContinuationOfLines::new(s));
    if stage == "all" {
        s = Box::new(Replacing::new(s));
        s = Box::new(LOCCount::new(s));
    }
    s
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\r', "\\r").replace('\n', "\\n").replace('\t', "\\t")
}

fn format_data(d: &Data) -> String {
    match d {
        Data::Token(t) => {
            let (open, close) = if t.is_replacement() { ('{', '}') } else { ('[', ']') };
            let mut tags: Vec<&str> = t.tags().iter().map(|t| t.name()).collect();
            tags.sort();
            let mut s = format!("{}{}|{}|{}{}", open, t.start(), escape(t.text()), t.end(), close);
            for tag in tags {
                s.push_str(" @");
                s.push_str(tag);
            }
            s
        }
        other => other.to_string(),
    }
}

fn run(file: &str, format: SourceFormat, stage: &str, tab_length: i32, tab_stops: TabStops) -> String {
    let bytes = std::fs::read(data_dir().join(file)).unwrap();
    // Read as ISO-8859-1, like the Java helper.
    let text: String = bytes.iter().map(|b| *b as char).collect();
    let mut source = build(&text, format, stage, tab_length, tab_stops);
    let mut out = String::new();
    while let Some(d) = source.next() {
        out.push_str(&format_data(&d));
        out.push('\n');
    }
    if stage == "all" {
        let loc = source.find_source::<LOCCount>().expect("LOCCount in chain");
        out.push_str(&loc.to_string());
        out.push('\n');
    }
    out
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn data_dir() -> PathBuf {
    manifest_dir().join("tests").join("data")
}

#[test]
fn golden_outputs_match_java() {
    let cases = std::fs::read_to_string(manifest_dir().join("../../tools/golden-cobol/cases.txt")).unwrap();
    let mut failures = Vec::new();
    let mut count = 0;
    for line in cases.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let (name, file, format, stage) = (parts[0], parts[1], parts[2], parts[3]);
        let format = SourceFormat::from_name(format).unwrap();
        let tab_length = parts.get(4).map(|s| s.parse().unwrap()).unwrap_or(1);
        let tab_stops = parts.get(5).map(|s| TabStops::from_csv(s).unwrap()).unwrap_or_default();

        let expected = std::fs::read_to_string(manifest_dir().join("tests/golden").join(format!("{}.txt", name)))
            .unwrap()
            .replace("\r\n", "\n");
        let actual = run(file, format, stage, tab_length, tab_stops);
        count += 1;
        if expected != actual {
            let (e, a): (Vec<&str>, Vec<&str>) = (expected.lines().collect(), actual.lines().collect());
            let i = e.iter().zip(a.iter()).position(|(x, y)| x != y).unwrap_or(e.len().min(a.len()));
            failures.push(format!(
                "{}: first difference at output line {}\n  expected: {:?}\n  actual:   {:?}\n  ({} vs {} lines)",
                name,
                i + 1,
                e.get(i),
                a.get(i),
                e.len(),
                a.len()
            ));
        }
    }
    assert!(count > 0, "no golden cases found");
    assert!(failures.is_empty(), "{} of {} golden cases differ:\n{}", failures.len(), count, failures.join("\n"));
}

#[test]
fn find_source_through_chain() {
    let mut s = build("       DISPLAY X.\n", SourceFormat::FIXED, "all", 1, TabStops::new());
    while s.next().is_some() {}
    assert!(s.find_source::<ContinuationOfLines>().is_some());
    assert!(s.find_source::<ProgramArea>().is_some());
    let cd = s.find_source::<CompilerDirectives>().unwrap();
    assert_eq!(cd.format(), SourceFormat::FIXED);
    assert!(cd.handled_directives().is_empty());
}

/// Java loops forever on a floating continuation literal (`'ABC '-`) whose
/// continuation line does not start with a string literal. The port gives up
/// on the continuation: the literal is emitted as-is (still INCOMPLETE) and
/// the next line is processed normally.
#[test]
fn floating_continuation_without_string_terminates() {
    let text = "       DISPLAY 'ABC '-\n           X.\n       STOP RUN.\n";
    let mut s = build(text, SourceFormat::FREE, "continuation", 1, TabStops::new());
    let mut tokens = Vec::new();
    while let Some(d) = s.next() {
        assert!(tokens.len() < 1000, "ContinuationOfLines does not terminate");
        if let Data::Token(t) = d {
            tokens.push(t);
        }
    }
    let texts: Vec<&str> =
        tokens.iter().filter(|t| !t.has_any_tag(&[Tag::WHITESPACE, Tag::END_OF_LINE])).map(|t| t.text()).collect();
    assert_eq!(texts, vec!["DISPLAY", "'ABC '-", "X", ".", "STOP", "RUN", "."]);
    let literal = tokens.iter().find(|t| t.text() == "'ABC '-").unwrap();
    assert!(literal.has_tags(&[Tag::STRING, Tag::INCOMPLETE, Tag::PROGRAM_TEXT_AREA]));

    // A string literal on the next line still continues it.
    let text = "       DISPLAY 'ABC '-\n           'DEF'.\n";
    let mut s = build(text, SourceFormat::FREE, "continuation", 1, TabStops::new());
    let mut program_text = String::new();
    while let Some(d) = s.next() {
        if let Data::Token(t) = d {
            if t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::END_OF_LINE) {
                program_text.push_str(t.text());
            }
        }
    }
    assert_eq!(program_text.trim(), "DISPLAY 'ABC DEF'.");
}

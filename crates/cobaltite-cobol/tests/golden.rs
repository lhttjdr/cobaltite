//! Golden tests: the COBOL source pipeline compared against the output of
//! the Java implementation (see tools/golden-cobol/).
//!
//! The pipeline is the non-preprocessing chain of `CobolTokens`:
//! LineSplitter -> CompilerDirectives -> ProgramArea -> TokenSeparator ->
//! InlineComments -> ContinuationOfLines (-> Replacing -> LOCCount).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_cobol::sources::{
    CompilerDirectives, ContinuationOfLines, InlineComments, LOCCount, ProgramArea, Replacing,
};
use cobaltite_cobol::{SourceFormat, TabStops};
use cobaltite_core::sources::{LineSplitter, Source, TokenSeparator};
use cobaltite_core::{Data, Tag};
use cobaltite_grammars::tokens::directive_parser;

// ---------------------------------------------------------------------------
// Pipeline & formatting.
// ---------------------------------------------------------------------------

fn build(text: &str, format: SourceFormat, stage: &str, tab_length: i32, tab_stops: TabStops) -> Box<dyn Source> {
    let mut s: Box<dyn Source> = Box::new(LineSplitter::new(None, text));
    let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
    s = Box::new(CompilerDirectives::new(s, format, directive_parser(grammars)));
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
        // Directives come as trees: "name(", the children, and ")".
        Data::Tree(tree) if tree.is_token() => format_data(tree.data()),
        Data::Tree(tree) => {
            let mut s = format!("{}(", tree.name().unwrap_or("water"));
            for child in tree.children() {
                s.push('\n');
                s.push_str(&format_data(&Data::Tree(child)));
            }
            s + "\n)"
        }
        other => other.to_string(),
    }
}

fn run(file: &str, format: SourceFormat, stage: &str, tab_length: i32, tab_stops: TabStops) -> String {
    run_path(&data_dir().join(file), format, stage, tab_length, tab_stops)
}

fn run_path(file: &Path, format: SourceFormat, stage: &str, tab_length: i32, tab_stops: TabStops) -> String {
    let bytes = std::fs::read(file).unwrap();
    // Read as ISO-8859-1, like the Java helper.
    let text: String = bytes.iter().map(|b| *b as char).collect();
    run_text(&text, format, stage, tab_length, tab_stops)
}

fn run_text(text: &str, format: SourceFormat, stage: &str, tab_length: i32, tab_stops: TabStops) -> String {
    let mut source = build(text, format, stage, tab_length, tab_stops);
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

/// Three deliberate differences: in `areas_tabs_all` a tab goes to the next tab
/// stop, where Java always counted a fixed number of columns for it. And in
/// `missing_all` the end of a blank line within a literal is skipped, where for
/// Java it ended the literal. And in the `continuation_*_all` cases the hyphen which ends
/// `ABC-` at the end of a line is a token of its own, as a word does not end with one (ISO/IEC
/// FCD 1989:2001 8.3.1.1, p. 68; T0480); the parser joins `ABC`, `-` and `DEFGHIJ` of the
/// continuation line into one word.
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

/// The folder of the COBOL 85 test suite of NIST (CCVS85), as `apps/cobaltite-cli/tests/nist.rs`
/// finds it: in the Java Koopa project named by `KOOPA_JAVA`, or in a `koopa` folder next to one
/// of this crate's ancestors. `None` when it is not there.
fn suite_folder() -> Option<PathBuf> {
    let bases = match std::env::var("KOOPA_JAVA") {
        Ok(base) => vec![PathBuf::from(base)],
        Err(_) => manifest_dir().ancestors().map(|d| d.join("koopa")).collect(),
    };
    bases.into_iter().map(|b| b.join("testsuite/cobol85")).find(|d| d.is_dir())
}

/// FNV-1a, 64 bits.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// Two programs of the NIST suite, through the whole chain, against the output of the Java
/// implementation (tools/golden-cobol, stage `all`, FIXED). The suite has no licence and its
/// programs say "NOT FOR DISTRIBUTION" (docs/evidence/README.md#nist-suite-and-copybooks-licence), so
/// neither the programs nor the outputs, which hold their text, are in the repository: the
/// programs are read from the suite, and the outputs are kept as their hash and length.
#[test]
fn nist_programs_match_java() {
    let Some(suite) = suite_folder() else {
        eprintln!("Skipped: the NIST suite (testsuite/cobol85 of the Java koopa project) is not there; set KOOPA_JAVA");
        return;
    };
    // (name, program, FNV-1a of the Java output with LF line ends, its length in bytes)
    let cases = [
        ("nc215a_all", "NC215A.CBL", 0x9308_a364_a391_3b73_u64, 399_974),
        ("sq101m_all", "SQ101M.CBL", 0x5c5a_ace0_0e07_8e19_u64, 1_368_010),
    ];
    for (name, program, hash, length) in cases {
        // As ISO-8859-1, with CR LF as the files the Java outputs were made from had it, whatever
        // the checkout of the suite has.
        let bytes = std::fs::read(suite.join(program)).unwrap();
        let text: String = bytes.iter().map(|b| *b as char).collect();
        let text = text.replace("\r\n", "\n").replace('\n', "\r\n");
        let actual = run_text(&text, SourceFormat::FIXED, "all", 1, TabStops::new());
        assert_eq!((actual.len(), fnv1a(&actual)), (length, hash), "{name}: the output differs from that of Java");
    }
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

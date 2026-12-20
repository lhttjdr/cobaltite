//! For which compiler sources were written.

use std::sync::Arc;

use cobaltite_core::grammar::Grammars;
use cobaltite_parser::detect::{Detector, Report, Verdict};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Arc<Grammars> = Arc::new(cobaltite_grammars::build_grammars().0);
}

/// The sources are the files of one folder.
fn detect(format: SourceFormat, sources: &[&str]) -> Report {
    let config = ParserConfig { format, keep_tokens: true, ..Default::default() };
    let parser = CobolParser::with_grammars(config, GRAMMARS.with(Arc::clone)).unwrap();
    let mut detector = Detector::default();
    for (i, source) in sources.iter().enumerate() {
        let r = parser.parse_string(source);
        assert!(r.valid, "{:?} in {source}", r.errors);
        detector.add(&format!("{i}"), &r);
    }
    detector.report()
}

fn program(before: &str, data: &str, statements: &str) -> String {
    let lines = format!(
        "{before}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\nMAIN-PARA.\n{statements}\nSTOP RUN.\n"
    );
    lines.lines().filter(|l| !l.is_empty()).map(|l| if l.starts_with('#') { format!("      {}\n", &l[1..]) } else { format!("       {l}\n") }).collect()
}

fn fixed(before: &str, data: &str, statements: &str) -> Report {
    detect(SourceFormat::FIXED, &[&program(before, data, statements)])
}

fn names(r: &Report) -> Vec<&str> {
    r.candidates.iter().map(|(d, _)| d.name).collect()
}

#[test]
fn common_programs() {
    let r = fixed("", "01 A PIC X.", "MOVE 'A' TO A.");
    assert_eq!((r.verdict, r.standard.unwrap().full_name().as_str()), (Verdict::Common, "ISO:1985"));
    assert_eq!(Detector::default().report().verdict, Verdict::Unknown);
}

#[test]
fn what_only_one_has() {
    let r = fixed("CBL TRUNC(BIN)", "01 A PIC X.", "MOVE 'A' TO A.");
    assert_eq!((r.verdict, r.exclusive[0].line), (Verdict::Certain("IBM"), 1));
    let r = fixed("", "01 A BINARY-INT.", "MOVE 1 TO A.");
    assert_eq!((r.verdict, names(&r), r.standard), (Verdict::Certain("GC"), vec!["GC"], None));
}

#[test]
fn hints_only_tell_what_is_probable() {
    let set = "#$SET ANS85";
    let r = fixed(set, "01 A PIC X.", "MOVE 'A' TO A.");
    assert_eq!(r.verdict, Verdict::Probable("MF"));
    assert!(names(&r).contains(&"GC"), "cobc accepts $SET as well");
    assert_eq!(fixed("#* Tectonics: cobc", "01 A PIC X.", "MOVE 'A' TO A.").verdict, Verdict::Probable("GC"));
    // Both have routines with such names.
    let call = "CALL 'CBL_DELETE_FILE' USING A.";
    let r = fixed("", "01 A PIC X.", call);
    assert_eq!((r.verdict, names(&r)), (Verdict::Open, vec!["MF", "GC"]));
    assert_eq!(fixed(set, "01 A PIC X.", call).verdict, Verdict::Probable("MF"));
    // They do not agree.
    let r = fixed("#* for GnuCOBOL", "01 A PIC X.", "EXEC CICS RETURN END-EXEC.");
    assert_eq!(r.verdict, Verdict::Open);
    // A comment does not bring back who is excluded.
    let r = fixed("#* like Enterprise COBOL", "01 A BINARY-INT.", "MOVE 1 TO A.");
    assert_eq!(r.verdict, Verdict::Certain("GC"));
}

#[test]
fn versions() {
    let r = fixed("CBL TRUNC(BIN)", "01 A PIC X. 01 B PIC X.", "JSON PARSE A INTO B.");
    let (d, versions) = &r.candidates[0];
    assert_eq!((d.name, versions[0], versions.len()), ("IBM", "6.2", 3));
    assert_eq!(r.verdict, Verdict::Certain("IBM"));
}

#[test]
fn names_are_not_syntax() {
    // Not an item without a name with the usage DECIMAL or HANDLE.
    let r = fixed("", "01 G. 05 DECIMAL PIC 99. 05 HANDLE PIC X.", "MOVE 1 TO DECIMAL.");
    assert!(r.exclusive.is_empty() && r.excluding.iter().all(|e| e.what.ends_with("(as a name)")), "{:?}", r.excluding);
}

#[test]
fn reserved_words_count_less_than_hints() {
    // GnuCOBOL 3.2 reserves this, but that can be changed.
    let data = "01 MENU PIC X.";
    let r = fixed("", data, "MOVE 'A' TO MENU.");
    assert!(!names(&r).contains(&"GC") && r.verdict == Verdict::Open);
    assert_eq!(fixed("#* for GnuCOBOL", data, "MOVE 'A' TO MENU.").verdict, Verdict::Probable("GC"));
}

#[test]
fn folders() {
    let common = program("", "01 A PIC X.", "MOVE 'A' TO A.");
    let gnu = program("", "01 A BINARY-INT.", "MOVE 1 TO A.");
    assert_eq!(detect(SourceFormat::FIXED, &[&common, &gnu]).verdict, Verdict::Certain("GC"));
    // Not for one compiler: most of them are for IBM.
    let ibm = program("CBL TRUNC(BIN)", "01 A PIC N(4).", "EXEC CICS RETURN END-EXEC.");
    let r = detect(SourceFormat::FIXED, &[&ibm, &ibm, &ibm, &gnu]);
    assert_eq!(r.files, 4);
    assert!(!matches!(r.verdict, Verdict::Certain(_)), "{:?}", r.verdict);
}

#[test]
fn free_format() {
    let r = detect(SourceFormat::FREE, &["IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\nSTOP RUN.\n"]);
    assert!(!names(&r).contains(&"IBM") && r.standard.unwrap().full_name() == "ISO:2002");
}

#[test]
fn what_only_rm_and_acucobol_have() {
    let r = fixed("", "01 A PIC X(9).", "IF A LIKE TRIMMED 'a.*' DISPLAY A END-IF.");
    assert_eq!(r.verdict, Verdict::Certain("RM"));
    // Micro Focus has it, too (ACCEPT format 2, HRLHLHPDF801 of Visual COBOL 8.0).
    let r = fixed("", "01 A PIC 9(20).", "ACCEPT A FROM DATE-AND-TIME.");
    assert_eq!(names(&r), ["MF", "RM"]);
    // This ends the calling program, and both have it.
    let r = fixed("", "01 A PIC X.", "CALL PROGRAM 'B' USING A.");
    assert_eq!(names(&r), ["ACU", "RM"]);
    // RM/COBOL has no functions.
    let r = fixed("", "01 A PIC X.", "MOVE FUNCTION UPPER-CASE(A) TO A.");
    assert!(!names(&r).contains(&"RM"));
}

#[test]
fn routines() {
    let call = |name: &str| fixed("", "01 A PIC X.", &format!("CALL {name} USING A A.")).hints.remove(0);
    let who = |name: &str| call(name).dialects.iter().map(|d| d.split(':').next().unwrap().to_string()).collect::<std::collections::BTreeSet<_>>();
    let is = |name: &str, dialects: &[&str]| assert!(who(name).iter().eq(dialects), "{name}: {:?}", who(name));
    is("'CBL_DELETE_FILE'", &["GC", "MF"]);
    is("'CBL_GET_PROGRAM_INFO'", &["MF"]);
    is("X'91'", &["GC", "MF"]);
    is("X\"AF\"", &["MF"]);
    is("'C$SLEEP'", &["ACU", "GC", "RM"]);
    is("'W$BITMAP'", &["ACU"]);
}

#[test]
fn files_besides_the_sources() {
    let config = ParserConfig { format: SourceFormat::FIXED, keep_tokens: true, ..Default::default() };
    let parser = CobolParser::with_grammars(config, GRAMMARS.with(Arc::clone)).unwrap();
    let report = |name: &str, text: &str| {
        let mut detector = Detector::default();
        detector.add("a.cbl", &parser.parse_string(&program("", "01 A PIC X.", "MOVE 'A' TO A.")));
        detector.add_other(name, text);
        detector.report().verdict
    };
    let project = "<Project>\n<Import Project=\"$(MSBuildExtensionsPath)\\Micro Focus\\Visual COBOL\\v1.0\\MicroFocus.COBOL.targets\" />";
    assert_eq!(report("x\\a.cblproj", project), Verdict::Certain("MF"));
    assert_eq!(report("Makefile", "a: a.cbl\n\tcobc -x a.cbl"), Verdict::Probable("GC"));
    assert_eq!(report("a.jcl", "//S1 EXEC IGYWCL"), Verdict::Probable("IBM"));
    assert_eq!(report("a.sh", "./mycobc a.cbl"), Verdict::Common);
}

#[test]
fn programs_of_visual_cobol() {
    let source = "       program-id. Program1 as \"Demo.Program1\".\n       procedure division.\n           goback.\n       end program Program1.\n";
    let r = detect(SourceFormat::FIXED, &[source]);
    assert_eq!(r.verdict, Verdict::Probable("MF"));
}

#[test]
fn files_which_are_read_apart() {
    let config = ParserConfig { format: SourceFormat::FIXED, keep_tokens: true, ..Default::default() };
    let parser = CobolParser::with_grammars(config, GRAMMARS.with(Arc::clone)).unwrap();
    let sources = [
        program("#* for GnuCOBOL", "01 A BINARY-INT.", "MOVE 1 TO A."),
        program("#* for GnuCOBOL", "01 A PIC N(4).", "EXEC CICS RETURN END-EXEC."),
        program("", "01 A BINARY-INT. 01 B BINARY-INT.", "MOVE 1 TO A."),
    ];
    let mut together = Detector::default();
    let mut merged = Detector::default();
    for (i, source) in sources.iter().enumerate() {
        let r = parser.parse_string(source);
        together.add(&format!("{i}"), &r);
        let mut apart = Detector::default();
        apart.add(&format!("{i}"), &r);
        merged.merge(apart);
    }
    assert_eq!(format!("{:?}", merged.report()), format!("{:?}", together.report()));
}

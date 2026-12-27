//! A size error of ADD, SUBTRACT, MULTIPLY, DIVIDE and COMPUTE without ON SIZE ERROR, and with NOT ON SIZE ERROR
//! alone, by the rules of each dialect (`run.size-error-decimal`, `-binary`, `-bytes`, `run.not-on-size-error-alone`).

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options};

const UNDEFINED: &str = "not supported: a size error without ON SIZE ERROR, ";

/// What the program shows, by the rules of `dialect`, with those of `syntax` if given (`MF:NE-4.0`), and the error which
/// ended it after that.
fn shown(dialect: Dialect, syntax: Option<&str>, data: &str, procedure: &str) -> String {
    shown_with(dialect, syntax, "", data, procedure)
}

/// The same with `$SET directives` before the program, in fixed format then.
fn shown_with(dialect: Dialect, syntax: Option<&str>, directives: &str, data: &str, procedure: &str) -> String {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n"
    );
    let (source, format) = match directives {
        "" => (source, SourceFormat::FREE),
        set => (format!("      $SET {set}\n") + &source.lines().map(|l| format!("       {l}\n")).collect::<String>(), SourceFormat::FIXED),
    };
    let parser = CobolParser::new(ParserConfig { format, ..Default::default() }).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let options = Options::of(dialect);
    let rules = match syntax {
        Some(syntax) => options.rules.with_syntax(syntax),
        None => options.rules.clone(),
    };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..options });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap_or_else(|e| panic!("{e:?}"));
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

const DATA: &str = "01 D PIC 99 VALUE 13.\n01 P PIC 99 COMP-3 VALUE 13.";

/// [IBM] "If the ON SIZE ERROR phrase is not specified and a size error condition occurs, truncation rules apply"
/// (SIZE ERROR phrases, Enterprise COBOL 6.4 Language Reference, p. 296), for statements with no SIZE ERROR phrase.
#[test]
fn ibm_truncation_rules_apply_p296() {
    let ibm = |procedure: &str| shown(Dialect::Ibm, None, DATA, procedure);
    assert_eq!(ibm("ADD 150 TO D DISPLAY D."), "63\n");
    assert_eq!(ibm("COMPUTE P = P + 150 DISPLAY P."), "63\n");
}

/// [IBM] NOT ON SIZE ERROR alone keeps the target at a size error and skips the phrase: IBM COBOL/370 V1R1 was
/// certified with no nonconformities (NISTIR 5510 2.7.1 COBOL/370 NIST-94/1081, p. 2-8) against CCVS85 4.2, whose
/// NC170A MPY-TEST-F2-23 expects the targets unchanged.
#[test]
fn ibm_not_on_size_error_alone_keeps_nistir_5510() {
    let ibm = |procedure: &str| shown(Dialect::Ibm, None, DATA, procedure);
    assert_eq!(ibm("ADD 150 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD DISPLAY D."), "13\n");
    assert_eq!(ibm("MULTIPLY 999999 BY 999999 GIVING D NOT ON SIZE ERROR DISPLAY 'NOT' END-MULTIPLY DISPLAY D."), "13\n");
    assert_eq!(ibm("ADD 1 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD DISPLAY D."), "NOT\n14\n");
}

/// [GC] Measured with cobc 3.2 on 2026-12-22: PIC 99 VALUE 13 plus 150 gives 63 in DISPLAY and COMP-3 (-std=default,
/// mf, ibm); with NOT ON SIZE ERROR alone the target stays as it was and the phrase is skipped, with -std=default,
/// cobol85, cobol2002, cobol2014, ibm, mf and rm alike (MULTIPLY 999999 BY 999999 GIVING PIC 99 and ADD 999999).
#[test]
fn gnucobol_measured_with_cobc() {
    let gc = |procedure: &str| shown(Dialect::GnuCobol, None, DATA, procedure);
    assert_eq!(gc("ADD 150 TO D ADD 150 TO P DISPLAY D ' ' P."), "63 63\n");
    assert_eq!(gc("ADD 150 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD DISPLAY D."), "13\n");
}

/// [ISO] "If the ON SIZE ERROR phrase is not specified and a size error condition exists ... the values of the
/// affected resultant identifiers are undefined" (ANSI X3.23-1985, VI-68): the program ends there. With NOT ON SIZE
/// ERROR alone the target is unchanged, as NIST NC170A MPY-TEST-F2-23 expects and ISO/IEC FCD 1989:2001 Annex D.1
/// item 17 (p. 824) explains.
#[test]
fn cobol_85_undefined_vi_68() {
    let iso = |procedure: &str| shown(Dialect::Iso1985, None, DATA, procedure);
    let ended = iso("DISPLAY 'A' ADD 150 TO D DISPLAY D.");
    assert!(ended.starts_with(&format!("A\n{UNDEFINED}")) && ended.contains("COBOL 85: VI-68"), "{ended}");
    assert_eq!(iso("ADD 150 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD DISPLAY D."), "13\n");
    assert_eq!(iso("ADD 1 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD DISPLAY D."), "NOT\n14\n");
}

/// [MF] The page is "ON SIZE ERROR Phrase Not Specified" (yaGIFm~isanvDJYFRzN45g), and "If a size error condition
/// occurs, any NOT ON SIZE ERROR phrase is ignored whether or not an ON SIZE ERROR phrase is specified"
/// (X~izEPBZ_fizqEGvwTzZCw, Visual COBOL 11.0): with NOT ON SIZE ERROR alone the
/// value is undefined too, and the program ends; with HOSTARITHMETIC the target loses its high-order digits
/// (HRCDRHCDIR8C) and the phrase is skipped.
#[test]
fn micro_focus_not_on_size_error_alone_yagifm() {
    let mf = |procedure: &str| shown(Dialect::MicroFocus, None, DATA, procedure);
    assert!(mf("ADD 150 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD.").starts_with(UNDEFINED));
    assert_eq!(mf("ADD 1 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD DISPLAY D."), "NOT\n14\n");
    let host = |procedure: &str| shown_with(Dialect::MicroFocus, None, "HOSTARITHMETIC", DATA, procedure);
    assert_eq!(host("ADD 150 TO D\n NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD\n DISPLAY D."), "63\n");
    assert_eq!(host("COMPUTE P = P + 150\n NOT ON SIZE ERROR DISPLAY 'NOT' END-COMPUTE\n DISPLAY P."), "63\n");
}

/// [MF] Net Express 3.0 to 4.0 give 7 for NOTRUNC "ADD 250" to PIC 99 COMP 13 (e_tGrNvvqQi1SuyfwFUsHw, HRLHLHCLANU940 of
/// those versions), the byte which fits; later versions end the program. The page names NOTRUNC COMP only, and no page
/// of those versions says what COMP-5 beyond its bytes gives (T0209), so that ends the program there too.
#[test]
fn net_express_keeps_bytes_e_tgrnvvqqi1suyfwfushw() {
    let data = "01 B PIC 99 COMP VALUE 13.\n01 N PIC 9(3).\n01 F PIC 99 COMP-5 VALUE 13.";
    let notrunc = |syntax: &str| shown_with(Dialect::MicroFocus, Some(syntax), "NOTRUNC", data, "ADD 250 TO B MOVE B TO N DISPLAY N.");
    assert_eq!(notrunc("MF:NE-4.0"), "007\n");
    assert_eq!(notrunc("MF:NE-3.0"), "007\n");
    assert!(notrunc("MF:NE-5.0").starts_with(UNDEFINED));
    assert!(shown(Dialect::MicroFocus, Some("MF:NE-4.0"), data, "ADD 250 TO F DISPLAY F.").starts_with(UNDEFINED));
}

/// [MF] COMP-5 and COMP-X: "When either clause is present [ON SIZE ERROR or NOT ON SIZE ERROR], only arithmetic results
/// falling within this range [of the 9s], that is, not causing a size error, are stored" (gor1gbCfj_mv7KpGDb7mTQ of
/// Visual COBOL 11.0; lhclan s043 of Server Express 4.0 SP2): with NOT ON SIZE ERROR alone the target keeps its value
/// at a size error, which the 9s decide, also beyond its bytes; the phrase is skipped (X~izEPBZ_fizqEGvwTzZCw).
#[test]
fn micro_focus_comp_5_comp_x_not_alone_gor1gbcfj() {
    let data = "01 F PIC 99 COMP-5 VALUE 13.\n01 X PIC 99 COMP-X VALUE 13.\n01 N PIC 999.";
    let mf = |procedure: &str| shown(Dialect::MicroFocus, None, data, procedure);
    assert_eq!(mf("ADD 150 TO F NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD MOVE F TO N DISPLAY N."), "013\n");
    assert_eq!(mf("ADD 250 TO F NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD MOVE F TO N DISPLAY N."), "013\n");
    assert_eq!(mf("ADD 150 TO X NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD MOVE X TO N DISPLAY N."), "013\n");
    assert_eq!(mf("COMPUTE X = X * 7 NOT ON SIZE ERROR DISPLAY 'NOT' END-COMPUTE MOVE X TO N DISPLAY N."), "NOT\n091\n");
    // Without the phrase the result which fits the byte is kept (gor1gbCfj_mv7KpGDb7mTQ).
    assert_eq!(mf("ADD 150 TO F MOVE F TO N DISPLAY N."), "163\n");
}

//! Executes small programs. What they display is what they also do when
//! compiled by GnuCOBOL 3.2, unless it says otherwise.

mod unix_names;

use cobaltite_interp::{run, run_in, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

fn lowered(data: &str, procedure: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    );
    lowered_source(&source)
}

/// These rules, but DISPLAY shows numbers so that they can be read.
fn readable(rules: std::sync::Arc<cobaltite_semantics::Rules>) -> std::sync::Arc<cobaltite_semantics::Rules> {
    let mut rules = (*rules).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    rules.into()
}

fn lowered_source(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_by(source, Default::default())
}

fn lowered_by(source: &str, dialect: cobaltite_semantics::Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with(source, readable(cobaltite_semantics::Rules::of(dialect)))
}

fn lowered_with(source: &str, rules: std::sync::Arc<cobaltite_semantics::Rules>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.clone(), ..Default::default() });
    let options = cobaltite_ir::Options { utf8: true, coverage: false };
    cobaltite_ir::lower(&model, options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

#[track_caller]
fn check(data: &str, procedure: &str, expected: &str) {
    let mut out = Vec::new();
    run(&lowered(data, procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), expected, "{procedure}");
}

/// The same by the rules of GnuCOBOL, for functions which IBM does not have.
#[track_caller]
fn check_gnucobol(data: &str, procedure: &str, expected: &str) {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    );
    let mut out = Vec::new();
    run(&lowered_by(&source, cobaltite_semantics::Dialect::GnuCobol).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), expected, "{procedure}");
}

#[track_caller]
fn fails(data: &str, procedure: &str, expected: &str) {
    match run(&lowered(data, procedure).unwrap(), &mut Vec::new(), &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => assert_eq!(text, expected),
        other => panic!("{other:?}"),
    }
}

/// The same where a number of occurrences below the first of OCCURS is the point URR060; one which is none has the bare text.
#[track_caller]
fn fails_at_first_count(data: &str, procedure: &str, expected: &str) {
    match run(&lowered(data, procedure).unwrap(), &mut Vec::new(), &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => assert!(text.starts_with(&format!("{expected} (URR060 unspecified.run.occurs-count-below-first, undefined:")), "{text}"),
        other => panic!("{other:?}"),
    }
}

#[track_caller]
fn refused(data: &str, procedure: &str, expected: &str) {
    let errors = lowered(data, procedure).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

const N: &str = "01 N PIC 9(3).\n01 M PIC S9(3)V99.\n01 I PIC 99.\n01 J PIC 99.";

/// GnuCOBOL: H"07" after GIVING is a literal as any other (cobc 3.2, measured), and is refused before the run as each operand is there.
#[test]
fn giving_of_goback_refused_for_gnucobol() {
    for statement in ["GOBACK GIVING", "STOP RUN GIVING", "EXIT PROGRAM GIVING"] {
        for operand in ["H\"07\"", "7"] {
            let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    {statement} {operand}.\n");
            let errors = lowered_by(&source, cobaltite_semantics::Dialect::GnuCobol).unwrap_err();
            assert!(errors.iter().any(|e| e.ends_with(&format!("not supported: {statement} {operand}"))), "{errors:?}");
        }
    }
}

/// GnuCOBOL: "invalid RETURNING field" for a part of an item after RETURNING (cobc 3.2, measured with -std=default, mf, ibm and rm).
#[test]
fn part_after_returning_refused_for_gnucobol() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T PIC X(8).\n\
                  PROCEDURE DIVISION.\n    CALL 'S' RETURNING T(2:4).\n    STOP RUN.\n";
    let errors = lowered_by(source, cobaltite_semantics::Dialect::GnuCobol).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("a part of T cannot be after RETURNING: cobc 3.2 does not take it")), "{errors:?}");
}

#[test]
fn arithmetic() {
    check(N, "COMPUTE N = 1500 ON SIZE ERROR DISPLAY 'SE' END-COMPUTE DISPLAY N.", "SE\n\0\0\0\n");
    check(N, "COMPUTE N = 1500 DISPLAY N.", "500\n");
    check(N, "COMPUTE M ROUNDED = 2 / 3 DISPLAY M.", "+000.67\n");
    check(N, "COMPUTE M = - (2 + 1) * 2 ** 3 DISPLAY M.", "-024.00\n");
    check(N, "DIVIDE -7 BY 2 GIVING M REMAINDER N DISPLAY M ' ' N.", "-003.50 000\n");
    check(N, "DIVIDE 7 BY 2 GIVING N ROUNDED REMAINDER M DISPLAY N M.", "004+001.00\n");
    // A negative quotient for an item without a sign: the page does not tell the remainder (p. 347 of 6.5), so run.remainder is open; the quotient
    // keeps its sign here (HRCDRHCDIR96 on the compilers of IBM).
    check(N, "DIVIDE -7 BY 2 GIVING N REMAINDER M DISPLAY N M.", "003-001.00\n");
    // The addends are added up once.
    check(N, "MOVE 5 TO N MOVE 1 TO M ADD 1 N TO N M DISPLAY N M.", "011+007.00\n");
    check(N, "DIVIDE 1 BY 0 GIVING N ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-DIVIDE.", "SE\n");
}

/// IBM cuts quotients off after as many decimals as the statement needs;
/// GnuCOBOL gives 10.
#[test]
fn precision_of_quotients() {
    check(N, "COMPUTE N = 10 / 4 * 4 DISPLAY N.", "008\n");
    check(N, "COMPUTE N = 10 * 4 / 4 DISPLAY N.", "010\n");
}

#[test]
fn abbreviated_conditions() {
    let test = |condition: &str, n: u32, expected: bool| {
        let text = format!("MOVE {n} TO N MOVE 9 TO I IF {condition} DISPLAY 'Y' ELSE DISPLAY 'N' END-IF.");
        check(N, &text, if expected { "Y\n" } else { "N\n" });
    };
    test("N = 1 OR 2", 2, true);
    test("N NOT = 1 AND 2", 2, false);
    test("N NOT = 1 OR 2", 2, true);
    // NOT is for the first one only, and AND goes before OR.
    test("NOT N = 1 OR 2", 1, false);
    test("NOT N = 2 OR 2", 2, true);
    test("I = 8 AND N = 1 OR 2", 2, true);
    test("N > 1 AND < 5", 3, true);
    test("N = (4 OR 5)", 5, true);
    test("N IS POSITIVE AND NOT I IS ZERO", 5, true);
}

/// NOT before `>=` in an abbreviated condition, by dialect (run.abbreviated-not): a logical operator, which the next object does
/// not take over, for Micro Focus (HRLHLHPDF60Q) and IBM (Language Reference of 6.4, pp. 287, 288); part of the operator for
/// RM/COBOL (message 0066) and GnuCOBOL (measured, PROBE65). NOT before `>` is part of it for all.
#[test]
fn not_in_abbreviated_conditions_by_dialect_hrlhlhpdf60q() {
    use cobaltite_semantics::Dialect;
    for (dialect, expected) in [(Dialect::MicroFocus, "YN"), (Dialect::Ibm, "YN"), (Dialect::Rm, "NN"), (Dialect::GnuCobol, "NN")] {
        let shows = |condition: &str| {
            let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 5.\nPROCEDURE DIVISION.\nMAIN-P.\n    IF {condition} DISPLAY 'Y' ELSE DISPLAY 'N' END-IF.\n    STOP RUN.\n");
            let mut out = Vec::new();
            run(&lowered_by(&source, dialect).unwrap(), &mut out, &mut Vec::new()).unwrap();
            String::from_utf8(out).unwrap().trim_end().to_string()
        };
        assert_eq!(shows("N = 9 OR NOT >= 5 OR 3") + &shows("N = 9 OR NOT > 4 OR 3"), expected, "{dialect:?}");
    }
}

/// SET condition-name TO TRUE of a JUSTIFIED item, by dialect (run.set-condition): by the rules of VALUE for Micro Focus
/// (HRLHLHPDFC03, HRLHLHPDF40R), IBM (Language Reference of 6.4, pp. 198, 443) and RM/COBOL (Format 4 of SET), and a MOVE for
/// GnuCOBOL (measured, PROBE66).
#[test]
fn set_to_true_of_a_justified_item_by_dialect_hrlhlhpdfc03() {
    use cobaltite_semantics::Dialect;
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3) JUSTIFIED RIGHT.\n 88 XA VALUE 'A'.\nPROCEDURE DIVISION.\nMAIN-P.\n    SET XA TO TRUE\n    DISPLAY '[' X ']'.\n    STOP RUN.\n";
    for (dialect, expected) in [(Dialect::MicroFocus, "[A  ]\n"), (Dialect::Ibm, "[A  ]\n"), (Dialect::Rm, "[A  ]\n"), (Dialect::GnuCobol, "[  A]\n")] {
        let mut out = Vec::new();
        run(&lowered_by(source, dialect).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{dialect:?}");
    }
}

/// SET condition-name TO FALSE places the literal after FALSE, by dialect as TO TRUE does: by the rules of VALUE for Micro Focus (HRLHLHPDFC03,
/// HRLHLHPDF40R) and IBM (Language Reference of 6.4, pp. 198, 443) and RM/COBOL ("according to the rules for the VALUE clause", Language Reference 12, pp. 147, 408),
/// and a MOVE for GnuCOBOL (cobc 3.2). Without the FALSE phrase it is refused.
#[test]
fn set_to_false_by_dialect_hrlhlhpdfc03() {
    use cobaltite_semantics::Dialect;
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3) JUSTIFIED RIGHT.\n 88 XA VALUE 'A' FALSE 'B'.\n01 E PIC ZZ9.\n 88 E5 VALUE 5 WHEN SET TO FALSE IS ZERO.\nPROCEDURE DIVISION.\nMAIN-P.\n    SET XA E5 TO FALSE\n    DISPLAY '[' X '][' E ']'.\n    STOP RUN.\n";
    for (dialect, expected) in [(Dialect::MicroFocus, "[B  ][000]\n"), (Dialect::Ibm, "[B  ][000]\n"), (Dialect::Rm, "[B  ][000]\n"), (Dialect::GnuCobol, "[  B][  0]\n")] {
        let mut out = Vec::new();
        run(&lowered_by(source, dialect).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{dialect:?}");
        let errors = lowered_by(&source.replace(" FALSE 'B'", ""), dialect).map(|_| ()).unwrap_err();
        assert!(format!("{errors:?}").contains("XA has no FALSE phrase in its VALUE clause, and cannot be set to FALSE"), "{dialect:?}: {errors:?}");
    }
}

/// Words of the statement itself, which go on on the next line.
#[test]
fn continued_words() {
    let lines = [
        " IDENTIFICATION DIVISION.", " PROGRAM-ID. T.", " DATA DIVISION.", " WORKING-STORAGE SECTION.", " 01 N PIC 9 VALUE 0.",
        "  88 N-IS-TWO VALUE 2.", " PROCEDURE DIVISION.", "     COMPUTE N ROUN", "-            DE", "-        D = 3 / 2.",
        "     IF N > 1 AN", "-    D N-IS-TWO AND NO", "-    T N = 5 O", "-        R N = 7 DISPLAY N.",
    ];
    let source: String = lines.iter().map(|l| format!("      {l}\n")).collect();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}", results.errors);
    let rules: std::sync::Arc<cobaltite_semantics::Rules> = cobaltite_semantics::Rules::of(Default::default());
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.clone(), ..Default::default() });
    let options = cobaltite_ir::Options { utf8: true, coverage: false };
    let mut out = Vec::new();
    run(&cobaltite_ir::lower(&model, options).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(out, b"2\n");
}

#[test]
fn scaled_edited_items() {
    let data = "01 A PIC ZZZPP VALUE ZERO.\n01 B PIC -ZZPP.\n01 C PIC ++++PP.\n01 D PIC PP99B9.";
    check(data, "MOVE 1299 TO A MOVE -12345 TO B C MOVE 12.00345 TO D DISPLAY A '|' B '|' C '|' D '|'.", " 12|-23|-123|34 5|\n");
    check(data, "MOVE 50 TO A B C DISPLAY A '|' B '|' C '|'. COMPUTE A ROUNDED = 50 DISPLAY A '|'.", "   |   |    |\n  1|\n");
    refused("01 A PIC ZZPP.99.", "DISPLAY A.", "P in the edited picture ZZPP.99");
    refused("01 A PIC VPP99-.", "DISPLAY A.", "P in the edited picture VPP99-");
}

#[test]
fn condition_names() {
    let data = "01 T.\n 05 E PIC 9 OCCURS 3.\n  88 OK VALUE 1 THRU 3 7.\n01 X PIC X(3).\n 88 NONE VALUE SPACES.";
    check(
        data,
        "SET OK(2) TO TRUE SET NONE TO TRUE MOVE 4 TO E(1) MOVE 7 TO E(3)
         IF OK(2) AND OK(3) AND NOT OK(1) AND NONE DISPLAY T '|' X '|' END-IF.",
        "417|   |\n",
    );
}

#[test]
fn evaluate() {
    let text = "PERFORM VARYING N FROM 0 BY 1 UNTIL N > 7
        EVALUATE N ALSO TRUE
          WHEN ZERO ALSO ANY DISPLAY 'ZERO'
          WHEN 1 ALSO N > 5 DISPLAY 'NEVER'
          WHEN 2 ALSO TRUE
          WHEN 3 THRU 4 ALSO N < 4 DISPLAY '2-3'
          WHEN NOT 5 ALSO NOT N = 6 DISPLAY 'NOT 5'
          WHEN OTHER DISPLAY 'OTHER'
        END-EVALUATE END-PERFORM.";
    check(N, text, "ZERO\nNOT 5\n2-3\n2-3\nNOT 5\nOTHER\nOTHER\nNOT 5\n");
}

#[test]
fn performing() {
    let text = "PERFORM B VARYING I FROM 1 BY 1 UNTIL I > 2 AFTER J FROM I BY 1 UNTIL J > 3.
        DISPLAY '|' I J. PERFORM C THRU D 2 TIMES. DISPLAY '.'. STOP RUN.
        B. DISPLAY I J ' ' WITH NO ADVANCING.
        C. DISPLAY 'C' NO ADVANCING.
        D. DISPLAY 'D' NO ADVANCING.";
    check(N, text, "0101 0102 0103 0202 0203 |0303\nCDCD.\n");
    let text = "MOVE 1 TO I PERFORM WITH TEST AFTER UNTIL I > 1 DISPLAY I ADD 5 TO I END-PERFORM
        PERFORM UNTIL EXIT ADD 1 TO I IF I = 8 EXIT PERFORM CYCLE END-IF DISPLAY I IF I > 8 EXIT PERFORM END-IF END-PERFORM.";
    check(N, text, "01\n07\n09\n");
    check(
        N,
        "PERFORM WITH TEST AFTER VARYING I FROM 1 BY 1 UNTIL I = 2 AFTER J FROM 1 BY 1 UNTIL J = 2 DISPLAY I J END-PERFORM
         DISPLAY I J.",
        "0101\n0102\n0201\n0202\n0202\n",
    );
}

#[test]
fn jumps() {
    let text = "A. MOVE 2 TO I. GO TO B C D DEPENDING ON I.
        B. DISPLAY 'B'.
        C. DISPLAY 'C'. IF I = 2 NEXT SENTENCE ELSE DISPLAY 'NO'. DISPLAY 'D' WITH NO ADVANCING. EXIT PARAGRAPH. DISPLAY 'NO'.
        D. DISPLAY 'D'.";
    check(N, text, "C\nDD\n");
    // Out of a performed paragraph, again and again. What GnuCOBOL makes of
    // this displays nothing.
    let text = "MOVE 0 TO N. A. ADD 1 TO N PERFORM B. DISPLAY 'NO'.
        B. IF N < 900 GO TO A. DISPLAY N. STOP RUN.";
    check(N, text, "900\n");
}

#[test]
fn tables_and_parts() {
    let data = "01 T VALUE 'ABCDEF'.\n 05 R OCCURS 2 INDEXED BY X.\n  10 C PIC X OCCURS 3.\n01 I PIC 9 VALUE 2.";
    check(data, "SET X TO 1 SET X UP BY 1 DISPLAY C(X, I) C(X - 1 I + 1) R(1) T(I:2) T(5:).", "ECABCBCEF\n");
    // The source is taken once, and the second target after the first is set.
    check(data, "MOVE 3 TO I C(1 I) DISPLAY I T.", "3AB3DEF\n");
    fails(data, "MOVE 4 TO I DISPLAY C(1 I).", "a subscript of C is 4, and has to be from 1 to 3");
    fails(data, "DISPLAY T(I:6).", "T(2:6) is not within its 6 characters");
}

#[test]
fn what_is_wrong_is_not_hidden() {
    fails("01 N PIC 9(3) COMP-3.", "ADD 1 TO N.", "N does not have a valid number in it, but X\"0000\"");
    fails(N, "MOVE 0 TO N DIVIDE 1 BY N GIVING M.", "division by zero");
    refused(N, "DISPLAY 'A' ACCEPT N FROM YEAR DISPLAY Q.", "not supported: ACCEPT N FROM YEAR");
    refused(N, "DISPLAY 'A' ACCEPT N FROM YEAR DISPLAY Q.", "Q is not defined");
    refused("01 N PIC 9 VALUE 12.", "DISPLAY N.", "the VALUE does not fit the PICTURE");
    refused(N, "MOVE M TO N MOVE SPACES TO N.", "N is a number");
    refused("01 X PIC X(5).\n01 M PIC 9V9.", "MOVE M TO X.", "X cannot receive a number with decimals");
    refused(N, "COMPUTE N = 2 ** (N / 2).", "an exponent with a division");
}

#[test]
fn return_code() {
    let p = lowered(N, "MOVE 12 TO RETURN-CODE STOP RUN.").unwrap();
    assert_eq!(run(&p, &mut Vec::new(), &mut Vec::new()).unwrap(), 12);
}

const T: &str = "01 T PIC X(10).\n01 P PIC 99.\n01 K PIC 99 VALUE 0.\n01 L PIC 99 VALUE 0.\n01 N PIC S9(3) VALUE -12.\n\
                 01 A PIC X(3).\n01 B PIC X(3).\n01 D PIC X.\n01 C PIC 9.";

#[test]
fn string() {
    let over = "ON OVERFLOW DISPLAY 'OVER' NOT ON OVERFLOW DISPLAY 'FINE' END-STRING DISPLAY T P";
    let test = |statement: &str, expected: &str| {
        check(T, &format!("MOVE ALL '-' TO T MOVE 2 TO P STRING {statement} {over}."), expected);
    };
    test("'A:B' 'C' DELIMITED BY ':' SPACE DELIMITED BY SIZE 'D' DELIMITED BY SIZE INTO T", "FINE\nAC D------02\n");
    test("'AB' DELIMITED BY SIZE INTO T POINTER P", "FINE\n-AB-------04\n");
    test("'ABCDEFGHIJ' DELIMITED BY SIZE INTO T POINTER P", "OVER\n-ABCDEFGHI11\n");
    // The characters of a number are those it is stored as.
    test("N DELIMITED BY SIZE INTO T", "FINE\n01r-------02\n");
    check(T, "MOVE 11 TO P MOVE 'X' TO T STRING 'A' DELIMITED BY SIZE INTO T POINTER P DISPLAY T P.", "X         11\n");
    refused("01 N PIC 9V9.\n01 T PIC X.", "STRING N DELIMITED BY SIZE INTO T.", "N has to be an integer");
}

/// The receiver of STRING by the rules of each dialect (`string_receiver` of cobaltite-ir). ISO 1985 asks only for
/// USAGE DISPLAY, neither edited nor JUSTIFIED (ANSI X3.23-1985 6.25.3, VI-131, syntax rules 2 and 4), ISO 2002 the
/// same with NATIONAL (ISO/IEC FCD 1989:2001 14.10.39.2), and IBM the same (Enterprise COBOL 4.2 Language Reference,
/// STRING statement, p. 462), so a number of USAGE DISPLAY gets the characters as they are, as from alphanumeric to
/// alphanumeric without space filling (general rule 4a): what is not written keeps its bytes, its sign too. cobc 3.2
/// gives the same with every -std: 1234000000, and -1201 for "12" into PIC S9(4) VALUE -1 (measured 2026-12-25).
/// Micro Focus requires an elementary alphanumeric item (HRLHLHPDFC07); edited, JUSTIFIED and binary receivers are
/// refused, each with its page, and dialects whose manuals were not looked up say so. cobc 3.2 takes edited and JUSTIFIED
/// ones and puts the characters there as they are (docs/evidence/README.md#string-rules-of-other-dialects).
#[test]
fn string_into_a_number_by_dialect_vi_131_hrlhlhpdfc07() {
    use cobaltite_semantics::Dialect;
    let at = |dialect: Dialect, syntax: Option<&str>, data: &str, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
             PROCEDURE DIVISION.\n{procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(dialect))).clone();
        if let Some(syntax) = syntax {
            rules.syntax = Some(syntax.to_string());
        }
        lowered_with(&source, rules.into())
    };
    let data = "01 K PIC 9(010) VALUE 0.\n01 S PIC S9(4) VALUE -1.";
    let procedure = "STRING '12' '34' DELIMITED BY SIZE INTO K DISPLAY K STRING '12' DELIMITED BY SIZE INTO S DISPLAY S.";
    for (dialect, syntax) in [(Dialect::Iso1985, None), (Dialect::Iso1985, Some("ISO:2002")), (Dialect::Ibm, None), (Dialect::GnuCobol, None)] {
        let mut out = Vec::new();
        run(&at(dialect, syntax, data, procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "1234000000\n-1201\n", "{dialect:?} {syntax:?}");
    }
    let iso2002 = "(ISO/IEC FCD 1989:2001 14.10.39.2, syntax rules 1 and 4)";
    let pages = [
        (Dialect::Iso1985, None, "(ANSI X3.23-1985 6.25.3, VI-131, syntax rules 2 and 4)"),
        (Dialect::Iso1985, Some("ISO:2002"), iso2002),
        (Dialect::Ibm, None, "(Enterprise COBOL 4.2 Language Reference, STRING statement, p. 462)"),
        (Dialect::MicroFocus, None, "elementary alphanumeric data item without editing symbols or the JUSTIFIED clause (HRLHLHPDFC07)"),
        // The rules of IBM, for the run, with the syntax of Fujitsu, whose manuals were not looked up for this.
        (Dialect::Ibm, Some("FUJITSU"), "looked up only in the manuals of Micro Focus, ISO, IBM, RM/COBOL and GnuCOBOL"),
    ];
    for (receiver, expected) in [("01 E PIC Z(5)9 VALUE '     7'.", "12   7\n"), ("01 E PIC X(6) JUSTIFIED RIGHT VALUE '------'.", "12----\n")] {
        let mut out = Vec::new();
        run(&at(Dialect::GnuCobol, None, receiver, "STRING '12' DELIMITED BY SIZE INTO E DISPLAY E.").unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{receiver}");
    }
    let errors = at(Dialect::GnuCobol, None, "01 E PIC 9(4) COMP.", "STRING '12' DELIMITED BY SIZE INTO E.").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("E cannot be the target of STRING: not supported: a binary, packed,")), "{errors:?}");
    for (dialect, syntax, page) in pages {
        for receiver in ["01 E PIC Z(5)9.", "01 E PIC X(6) JUSTIFIED RIGHT.", "01 E PIC 9(4) COMP."] {
            let errors = at(dialect, syntax, receiver, "STRING '12' DELIMITED BY SIZE INTO E.").map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains("E cannot be the target of STRING: ") && e.contains(page)), "{dialect:?} {syntax:?} {receiver}: {errors:?}");
        }
    }
    let errors = at(Dialect::MicroFocus, None, data, procedure).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("K cannot be the target of STRING: ") && e.contains("(HRLHLHPDFC07)")), "{errors:?}");
    // IBM takes a number of usage NATIONAL there too (p. 462); COBOL 85 has no national items.
    run(&at(Dialect::Ibm, None, "01 K PIC 9(4) USAGE NATIONAL VALUE 0.", "STRING N'12' DELIMITED BY SIZE INTO K DISPLAY K.").unwrap(), &mut Vec::new(), &mut Vec::new()).unwrap();
}

/// An identifier in parentheses as an operand of a relation is an arithmetic expression, whose identifiers must be
/// numeric (ANSI X3.23-1985 6.2.1, VI-51, and 6.3.1.1, VI-54; ISO/IEC FCD 1989:2001 8.8.1 and 8.8.4.1.1.1; Enterprise
/// COBOL 4.2 Language Reference, "Arithmetic expressions", p. 270): an alphanumeric one is refused with the page of the
/// dialect, and dialects whose manuals were not looked up say so. cobc 3.2 takes it with every -std and compares as
/// without the parentheses (measured 2026-12-25 with -std=default, mf, ibm and cobol85): for GnuCOBOL the measurement
/// is the evidence, so the GC dialect does the same. A numeric one in parentheses is compared in every dialect.
#[test]
fn alphanumeric_item_in_parentheses_by_dialect_vi_51() {
    use cobaltite_semantics::Dialect;
    let at = |dialect: Dialect, syntax: Option<&str>, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n 05 A PIC X VALUE 'A'.\n 05 B PIC X VALUE 'B'.\n\
             01 N PIC 99 VALUE 12.\n01 X PIC X(4) VALUE 'AB'.\n01 Y PIC X(2) VALUE 'AB'.\n01 Z PIC X(2) VALUE '12'.\nPROCEDURE DIVISION.\n{procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(dialect))).clone();
        if let Some(syntax) = syntax {
            rules.syntax = Some(syntax.to_string());
        }
        lowered_with(&source, rules.into())
    };
    let runs = |dialect: Dialect, syntax: Option<&str>, procedure: &str, expected: &str| {
        let mut out = Vec::new();
        run(&at(dialect, syntax, procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{dialect:?} {syntax:?}");
    };
    let pages = [
        (Dialect::Iso1985, None, "(ANSI X3.23-1985 6.2.1, VI-51; the operands of a relation condition, 6.3.1.1, VI-54)"),
        (Dialect::Iso1985, Some("ISO:2002"), "(ISO/IEC FCD 1989:2001 8.8.1; the operands of a relation condition, 8.8.4.1.1.1)"),
        (Dialect::Ibm, None, "(Enterprise COBOL 4.2 Language Reference, \"Arithmetic expressions\", p. 270)"),
        (Dialect::Ibm, Some("FUJITSU"), "looked up only in the manuals of Micro Focus, ISO, IBM and GnuCOBOL"),
    ];
    for (dialect, syntax, page) in pages {
        let errors = at(dialect, syntax, "DISPLAY 'STARTED' IF (A OF R) NOT = (B OF R) DISPLAY 'NE' END-IF.").map(|_| ()).unwrap_err();
        let expected = "(A OF R) is an arithmetic expression, as an operand in parentheses is one, and A OF R is not numeric: ";
        assert!(errors.iter().any(|e| e.contains(expected) && e.contains(page)), "{dialect:?} {syntax:?}: {errors:?}");
        runs(dialect, syntax, "IF (N) = 12 DISPLAY 'EQ' END-IF.", "EQ\n");
    }
    let measured = "IF (A OF R) NOT = (B OF R) DISPLAY 'NE' END-IF IF (A OF R) < (B OF R) DISPLAY 'LT' END-IF \
                    IF (X) = (Y) DISPLAY 'EQ-PAD' ELSE DISPLAY 'NE-PAD' END-IF IF (X) = 'AB' DISPLAY 'EQ-LIT' END-IF \
                    IF (Z) = N DISPLAY 'EQ-NUM' ELSE DISPLAY 'NE-NUM' END-IF IF (Z) = 12 DISPLAY 'EQ-12' ELSE DISPLAY 'NE-12' END-IF.";
    runs(Dialect::GnuCobol, None, measured, "NE\nLT\nEQ-PAD\nEQ-LIT\nEQ-NUM\nEQ-12\n");
}

/// In EVALUATE a selection subject or object in parentheses is an arithmetic expression too (ANSI X3.23-1985 6.13.3
/// syntax rule 6a and 6.13.4 general rule 1c, VI-85, with 6.2.1, VI-51; ISO/IEC FCD 1989:2001 14.10.12 syntax rule 7a
/// with 8.8.1; Enterprise COBOL 4.2 Language Reference, EVALUATE statement, p. 356, with "Arithmetic expressions", p.
/// 270): an alphanumeric item there is refused with the same pages as in a relation condition, as a subject, an object,
/// after NOT and in a range, and a numeric one is compared in every dialect. cobc 3.2
/// takes all of these with -std=default, mf, ibm and cobol85 and compares as without the parentheses (measured
/// 2026-12-25: EVALUATE (X) WHEN 'AB', EVALUATE X WHEN (Y), EVALUATE (A OF R) WHEN NOT (B OF R), EVALUATE (Z) WHEN 12,
/// EVALUATE A WHEN (A OF R) THRU (B OF R)), so the GC dialect does the same.
#[test]
fn alphanumeric_item_in_parentheses_in_evaluate_by_dialect_vi_85() {
    use cobaltite_semantics::Dialect;
    let at = |dialect: Dialect, syntax: Option<&str>, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n 05 A PIC X VALUE 'A'.\n 05 B PIC X VALUE 'B'.\n\
             01 N PIC 99 VALUE 12.\n01 X PIC X(4) VALUE 'AB'.\n01 Y PIC X(2) VALUE 'AB'.\n01 Z PIC X(2) VALUE '12'.\nPROCEDURE DIVISION.\n{procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(dialect))).clone();
        if let Some(syntax) = syntax {
            rules.syntax = Some(syntax.to_string());
        }
        lowered_with(&source, rules.into())
    };
    let pages = [
        (Dialect::Iso1985, None, "(ANSI X3.23-1985 6.2.1, VI-51; the operands of a relation condition, 6.3.1.1, VI-54)"),
        (Dialect::Iso1985, Some("ISO:2002"), "(ISO/IEC FCD 1989:2001 8.8.1; the operands of a relation condition, 8.8.4.1.1.1)"),
        (Dialect::Ibm, None, "(Enterprise COBOL 4.2 Language Reference, \"Arithmetic expressions\", p. 270)"),
        (Dialect::Ibm, Some("FUJITSU"), "looked up only in the manuals of Micro Focus, ISO, IBM and GnuCOBOL"),
    ];
    let cases = [
        ("EVALUATE (X) WHEN 'AB' DISPLAY 'S' END-EVALUATE.", "X"),
        ("EVALUATE X WHEN (Y) DISPLAY 'O' END-EVALUATE.", "Y"),
        ("EVALUATE A OF R WHEN NOT (B OF R) DISPLAY 'O' END-EVALUATE.", "B OF R"),
        ("EVALUATE A WHEN (A OF R) THRU (B OF R) DISPLAY 'O' END-EVALUATE.", "A OF R"),
    ];
    for (dialect, syntax, page) in pages {
        for (procedure, name) in cases {
            let errors = at(dialect, syntax, &format!("DISPLAY 'STARTED' {procedure}")).map(|_| ()).unwrap_err();
            let expected = format!("({name}) is an arithmetic expression, as an operand in parentheses is one, and {name} is not numeric: ");
            assert!(errors.iter().any(|e| e.contains(&expected) && e.contains(page)), "{dialect:?} {syntax:?} {procedure}: {errors:?}");
        }
        let mut out = Vec::new();
        run(&at(dialect, syntax, "EVALUATE (N) WHEN 12 DISPLAY 'N-12' END-EVALUATE.").unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "N-12\n", "{dialect:?} {syntax:?}");
    }
    let measured = "EVALUATE (X) WHEN 'AB' DISPLAY 'S-LIT' WHEN OTHER DISPLAY 'S-OTHER' END-EVALUATE \
                    EVALUATE X WHEN (Y) DISPLAY 'O-PAD' WHEN OTHER DISPLAY 'O-OTHER' END-EVALUATE \
                    EVALUATE (A OF R) WHEN (B OF R) DISPLAY 'AB-EQ' WHEN NOT (B OF R) DISPLAY 'AB-NOT' END-EVALUATE \
                    EVALUATE (Z) WHEN 12 DISPLAY 'Z-12' WHEN OTHER DISPLAY 'Z-OTHER' END-EVALUATE \
                    EVALUATE A WHEN (A OF R) THRU (B OF R) DISPLAY 'RANGE' WHEN OTHER DISPLAY 'NORANGE' END-EVALUATE.";
    let mut out = Vec::new();
    run(&at(Dialect::GnuCobol, None, measured).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "S-LIT\nO-PAD\nAB-NOT\nZ-12\nRANGE\n");
}

/// Conditions of one dialect which are refused where they are read, each with its page: XOR, which the grammar takes for
/// GnuCOBOL, but which GnuCOBOL 3.2 does not implement (GnuCOBOL Manual 3.2-dev, Appendix B, p. 64: "XOR ... No"; cobc 3.2
/// says "'XOR' is a reserved word, but isn't supported", measured 2026-12-25); the omitted-argument condition (ISO/IEC FCD
/// 1989:2001 8.8.4.1.7) by the rules of IBM, as it is executed only by those of Micro Focus (HRLHLHPDF60L) and GnuCOBOL
/// (`omitted_argument_condition_hrlhlhpdf60l`); the database conditions of Hitachi (3021-3-605-60, 19.1.2 (12),
/// pp. 372-373). Nothing runs before.
#[test]
fn conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l() {
    use cobaltite_semantics::Dialect;
    let at = |dialect: Dialect, linkage: &str, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 1.\n01 B PIC 9 VALUE 2.\n{linkage}\
             PROCEDURE DIVISION{}.\nDISPLAY 'STARTED' {procedure}\n",
            if linkage.is_empty() { "" } else { " USING L" }
        );
        // The rules of GnuCOBOL for executing programs where the dialect has none, so that the program comes to its
        // condition: otherwise HITACHI is refused as a whole (HITACHI-run.toml).
        let mut rules = (*readable(cobaltite_semantics::Rules::of(dialect))).clone();
        rules.run = rules.run.or(&cobaltite_semantics::Rules::of(Dialect::GnuCobol).run);
        lowered_with(&source, rules.into()).map(|_| ()).unwrap_err()
    };
    let errors = at(Dialect::GnuCobol, "", "IF A = 1 XOR B = 2 DISPLAY 'T' END-IF.");
    let xor = "XOR is a reserved word which GnuCOBOL does not implement (GnuCOBOL Manual 3.2-dev, Appendix B, p. 64; cobc 3.2: \"'XOR' is a reserved word, but isn't supported\")";
    assert!(errors.iter().any(|e| e == xor), "{errors:?}");
    let errors = at(Dialect::Ibm, "LINKAGE SECTION.\n01 L PIC X.\n", "IF L IS OMITTED DISPLAY 'O' END-IF GOBACK.");
    let omitted = "not supported: the omitted-argument condition L IS OMITTED (ISO/IEC FCD 1989:2001 8.8.4.1.7) by the rules of IBM, as Cobaltite \
                   executes it only by those of Micro Focus (HRLHLHPDF60L) and GnuCOBOL";
    assert!(errors.iter().any(|e| e == omitted), "{errors:?}");
    let errors = at(Dialect::Hitachi, "", "IF CURRENT IS NULL DISPLAY 'N' END-IF.");
    let database = "not supported: CURRENT IS NULL, a database condition of the XDM/SD simulation of Hitachi (19.1.2 (12), pp. 372-373 of \
                    3021-3-605-60), as Cobaltite has no such database";
    assert!(errors.iter().any(|e| e == database), "{errors:?}");
}

/// The omitted-argument condition `data-name-1 IS [NOT] OMITTED`: true for OMITTED, for a trailing argument left out, and
/// for a parameter which the calling program passes on while it is omitted itself (HRLHLHPDF60L, general rule 1a to 1c;
/// ISO/IEC FCD 1989:2001 8.8.4.1.7, and 14.10.4, general rule 12). Rule 1c names no way of passing, so with Micro Focus a
/// whole parameter passed on BY REFERENCE, BY CONTENT or BY VALUE while omitted is omitted in the program which is called;
/// the copy is made while it is not omitted. GnuCOBOL: the OpenCOBOL 1.1 Programmers Guide has the condition (6.1.4.2.2,
/// note 6, p. 6-6) and tells of OMITTED; passing on is the point UCA001, refused by default where the CALL passes it
/// (`omitted_argument_condition_of_gnucobol_uca001_uca002`).
#[test]
fn omitted_argument_condition_hrlhlhpdf60l() {
    use cobaltite_semantics::Dialect;
    let source = |relay: &str, called: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE 'A'.\n01 B PIC X VALUE 'B'.\n\
             PROCEDURE DIVISION.\n    CALL 'S' USING A B\n    CALL 'S' USING OMITTED B\n    CALL 'S' USING A OMITTED\n    CALL 'S' USING A\n\
             CALL 'S'\n    CALL 'P' USING A B\n    CALL 'P' USING OMITTED B\n    STOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n\
             DISPLAY 'P'\n    CALL 'S' USING X Y\n{relay}    GOBACK.\nEND PROGRAM P.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n\
             IF X IS OMITTED DISPLAY 'X-O' WITH NO ADVANCING ELSE DISPLAY 'X-P' WITH NO ADVANCING END-IF\n\
             IF Y IS NOT OMITTED DISPLAY ' Y-P' ELSE DISPLAY ' Y-O' END-IF\n    GOBACK.\nEND PROGRAM S.\n{called}"
        )
    };
    let shown = |source: &str, dialect: Dialect| {
        let mut out = Vec::new();
        let result = run(&lowered_with(source, readable(cobaltite_semantics::Rules::of(dialect))).unwrap(), &mut out, &mut Vec::new());
        let mut text = String::from_utf8(out).unwrap();
        match result {
            Err(Failure::Program { text: wrong, .. }) => text += &wrong,
            Err(other) => panic!("{other}"),
            Ok(_) => {}
        }
        text
    };
    let direct = "X-P Y-P\nX-O Y-P\nX-P Y-O\nX-P Y-O\nX-O Y-O\n";
    // Micro Focus: BY REFERENCE, BY CONTENT and BY VALUE; the copies are made while X is not omitted.
    let relay = "    CALL 'S' USING BY CONTENT X Y\n    CALL 'V' USING BY VALUE X\n";
    let called = "IDENTIFICATION DIVISION.\nPROGRAM-ID. V.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION USING BY VALUE X.\n\
                  IF X IS OMITTED DISPLAY 'V-O' ELSE DISPLAY 'V-P ' X END-IF\n    GOBACK.\nEND PROGRAM V.\n";
    assert_eq!(
        shown(&source(relay, called), Dialect::MicroFocus),
        format!("{direct}P\nX-P Y-P\nX-P Y-P\nV-P A\nP\nX-O Y-P\nX-O Y-P\nV-O\n")
    );
    // GnuCOBOL: passing X on while it is omitted is UCA001, refused by default where the CALL passes it.
    let refused = shown(&source("", ""), Dialect::GnuCobol);
    let start = format!("{direct}P\nX-P Y-P\nP\nX is a formal parameter which is omitted, passed on BY REFERENCE in a CALL");
    assert!(refused.starts_with(&start) && refused.contains("(UCA001 unspecified.calls.omitted-parameter-passed-on-gc, unknown:"), "{refused}");
    // A part of a parameter which is omitted uses its storage, which it does not have: the call fails where it happens.
    let part = source("", "").replace("CALL 'S' USING X Y", "CALL 'S' USING X(1:1) Y");
    assert_eq!(shown(&part, Dialect::MicroFocus), format!("{direct}P\nX-P Y-P\nP\nX is used, but the program was called without it"));
    // GnuCOBOL: a copy BY CONTENT of it stops cobc 3.2 with a signal (measured 2026-12-25); here the CALL fails where it happens.
    let copy = source("", "").replace("CALL 'S' USING X Y", "CALL 'S' USING BY CONTENT X Y");
    assert_eq!(shown(&copy, Dialect::GnuCobol), format!("{direct}P\nX-P Y-P\nP\nX is used, but the program was called without it"));
    // The main program was activated by no CALL, and cobc 3.2 refuses it with USING ("executable program requested but
    // PROCEDURE/ENTRY has USING clause"): refused where the condition is evaluated.
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\n\
                DISPLAY 'STARTED'\n    IF L IS OMITTED DISPLAY 'O' END-IF\n    GOBACK.\n";
    let why = "not supported: L IS OMITTED in the main program, which no CALL activated: the omitted-argument condition is told for the \
               arguments of the activating statement (HRLHLHPDF60L; ISO/IEC FCD 1989:2001 8.8.4.1.7)";
    assert_eq!(shown(main, Dialect::MicroFocus), format!("STARTED\n{why}"));
    assert_eq!(shown(main, Dialect::GnuCobol), format!("STARTED\n{why}"));
}

/// [GC] Two ways in which a parameter of GnuCOBOL gets no storage, which no document of GnuCOBOL tells (the GnuCOBOL Manual
/// 3.2 has no omitted-argument condition; the OpenCOBOL 1.1 Programmers Guide, 6.1.4.2.2, note 6, p. 6-6, tells of OMITTED):
/// - UCA001: a formal parameter which is omitted itself, passed on whole BY REFERENCE, refused by default where the CALL
///   passes it; cobc 3.2 passes it on as omitted (measured 2026-12-25, -std=default and mf);
/// - UCA002: a null address as the argument, NULL or a BASED item without an address, refused by default where IS OMITTED is
///   evaluated; cobc 3.2 makes the condition true (measured 2026-12-25, -std=default and mf).
///
/// `measured` follows cobc with a warning; `unguaranteed` refuses, as no choice is recorded.
#[test]
fn omitted_argument_condition_of_gnucobol_uca001_uca002() {
    use cobaltite_semantics::Dialect;
    let source = |calls: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 B PIC X VALUE 'B'.\n01 W PIC X BASED.\n\
             PROCEDURE DIVISION.\n    DISPLAY 'STARTED'\n{calls}    STOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n\
             DISPLAY 'P'\n    CALL 'S' USING X Y\n    GOBACK.\nEND PROGRAM P.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n\
             IF X IS OMITTED DISPLAY 'X-O' WITH NO ADVANCING ELSE DISPLAY 'X-P' WITH NO ADVANCING END-IF\n\
             IF Y IS NOT OMITTED DISPLAY ' Y-P' ELSE DISPLAY ' Y-O' END-IF\n    GOBACK.\nEND PROGRAM S.\n"
        )
    };
    let shown = |calls: &str, levels: &[&str]| {
        let mut rules = (*readable(cobaltite_semantics::Rules::of(Dialect::GnuCobol))).clone();
        for level in levels {
            rules.unspecified.take(level).unwrap();
        }
        let mut out = Vec::new();
        let result = run(&lowered_with(&source(calls), rules.into()).unwrap(), &mut out, &mut Vec::new());
        let mut reached: Vec<String> = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
        reached.sort();
        let mut text = String::from_utf8(out).unwrap();
        match result {
            Err(Failure::Program { text: wrong, .. }) => text += &wrong,
            Err(other) => panic!("{other}"),
            Ok(_) => {}
        }
        (text, reached)
    };
    let passed_on = "    CALL 'P' USING OMITTED B\n";
    let nulls = ["    CALL 'S' USING BY REFERENCE NULL B\n", "    CALL 'S' USING BY CONTENT NULL B\n", "    CALL 'S' USING NULL B\n", "    CALL 'S' USING W B\n"];
    let uca001 = "STARTED\nP\nX is a formal parameter which is omitted, passed on BY REFERENCE in a CALL, which no document of GnuCOBOL tells; cobc 3.2 \
                  passes it on as omitted (measured 2026-12-25) (UCA001 unspecified.calls.omitted-parameter-passed-on-gc, unknown:";
    let uca002 = "STARTED\nX IS OMITTED, where X was given a null address, which no document of GnuCOBOL tells; cobc 3.2 makes the condition \
                  true (measured 2026-12-25) (UCA002 unspecified.calls.null-address-omitted-gc, unknown:";
    let no_choice = "unguaranteed was asked, but no choice is recorded";
    for levels in [&[][..], &["unguaranteed"]] {
        let (text, _) = shown(passed_on, levels);
        assert!(text.starts_with(uca001) && (levels.is_empty() || text.contains(no_choice)), "{levels:?}: {text}");
        for calls in nulls {
            let (text, _) = shown(calls, levels);
            assert!(text.starts_with(uca002) && (levels.is_empty() || text.contains(no_choice)), "{levels:?} {calls}: {text}");
        }
    }
    for levels in [&["UCA001=measured", "UCA002=measured"][..], &["measured"]] {
        let (text, reached) = shown(passed_on, levels);
        assert_eq!((text.as_str(), reached), ("STARTED\nP\nX-O Y-P\n", vec!["UCA001".to_string()]), "{levels:?}");
        for calls in nulls {
            let (text, reached) = shown(calls, levels);
            assert_eq!((text.as_str(), reached), ("STARTED\nX-O Y-P\n", vec!["UCA002".to_string()]), "{levels:?} {calls}");
        }
    }
    // NULL passed on: UCA001 where P passes it, UCA002 where S asks; with only UCA001 accepted, S is refused.
    let (text, _) = shown("    CALL 'P' USING NULL B\n", &["UCA001=measured"]);
    assert!(text.starts_with("STARTED\nP\nX IS OMITTED, where X was given a null address"), "{text}");
    let (text, reached) = shown("    CALL 'P' USING NULL B\n", &["measured"]);
    assert_eq!((text.as_str(), reached), ("STARTED\nP\nX-O Y-P\n", vec!["UCA001".to_string(), "UCA002".to_string()]));
}

/// SET ADDRESS of a formal parameter and the omitted-argument condition:
/// - GnuCOBOL follows the address the parameter has now (cobc 3.2, measured 2026-12-25, -std=default): omitted and then
///   given an address, `IS OMITTED` is false and the CALL passes that storage on; there and given a null address, `IS
///   OMITTED` is true and the CALL passes the null address on. No document tells it: the point UCA002, refused by default
///   where `IS OMITTED` is evaluated, followed with `measured`.
/// - Micro Focus tells the condition of the argument of the activating statement (HRLHLHPDF60L, general rule 1), and
///   not what a CALL passes of an omitted parameter which SET ADDRESS gave an address (general rule 1c): refused there.
#[test]
fn omitted_parameter_and_set_address_hrlhlhpdf60l_uca002() {
    use cobaltite_semantics::Dialect;
    let source = |call: &str, set: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X VALUE 'A'.\n01 B PIC X VALUE 'B'.\n\
             PROCEDURE DIVISION.\n    {call}\n    STOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X VALUE 'W'.\nLINKAGE SECTION.\n01 X PIC X.\n\
             01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n    IF X IS OMITTED DISPLAY 'P: X OMITTED' END-IF\n    {set}\n\
             IF X IS OMITTED DISPLAY 'P: STILL OMITTED' ELSE DISPLAY 'P: NOW ' X END-IF\n    CALL 'S' USING X Y\n    GOBACK.\nEND PROGRAM P.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n\
             IF X IS OMITTED DISPLAY 'S: X OMITTED' ELSE DISPLAY 'S: X=' X END-IF\n    GOBACK.\nEND PROGRAM S.\n"
        )
    };
    let shown = |source: &str, dialect: Dialect, levels: &[&str]| {
        let mut rules = (*readable(cobaltite_semantics::Rules::of(dialect))).clone();
        for level in levels {
            rules.unspecified.take(level).unwrap();
        }
        let mut out = Vec::new();
        let result = run(&lowered_with(source, rules.into()).unwrap(), &mut out, &mut Vec::new());
        let mut text = String::from_utf8(out).unwrap();
        match result {
            Err(Failure::Program { text: wrong, .. }) => text += &wrong,
            Err(other) => panic!("{other}"),
            Ok(_) => {}
        }
        text
    };
    let given = source("CALL 'P' USING OMITTED B", "SET ADDRESS OF X TO ADDRESS OF W");
    let nulled = source("CALL 'P' USING A B", "SET ADDRESS OF X TO NULL");
    let point = "(UCA002 unspecified.calls.null-address-omitted-gc, unknown:";
    let refused = shown(&given, Dialect::GnuCobol, &[]);
    assert!(refused.starts_with("P: X OMITTED\nX IS OMITTED, where X was omitted, and then given an address by SET ADDRESS") && refused.contains(point), "{refused}");
    let refused = shown(&nulled, Dialect::GnuCobol, &[]);
    assert!(refused.starts_with("X IS OMITTED, where SET ADDRESS made the address of X null") && refused.contains(point), "{refused}");
    // As cobc 3.2 does.
    assert_eq!(shown(&given, Dialect::GnuCobol, &["UCA002=measured"]), "P: X OMITTED\nP: NOW W\nS: X=W\n");
    assert_eq!(shown(&nulled, Dialect::GnuCobol, &["UCA002=measured"]), "P: STILL OMITTED\nS: X OMITTED\n");
    assert_eq!(
        shown(&given, Dialect::MicroFocus, &[]),
        "P: X OMITTED\nP: STILL OMITTED\nnot supported: X, a formal parameter which was omitted and then given an address by SET ADDRESS, passed \
         on in a CALL, as HRLHLHPDF60L (general rule 1c) tells only of its omitted-argument condition, not of what the program which is \
         called then gets"
    );
}

/// The rules of other dialects do not pass an omitted parameter on, also not as the record of ADDRESS OF it (IBM: the
/// omitted-argument condition is not executed, see `conditions_refused_where_read_appendix_b_p64_hrlhlhpdf60l`): the CALL
/// fails where it uses the storage which the parameter does not have.
#[test]
fn omitted_parameter_is_not_passed_on_by_ibm_rules_hrlhlhpdf60l() {
    use cobaltite_semantics::Dialect;
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 B PIC X VALUE 'B'.\n\
                  PROCEDURE DIVISION.\n    CALL 'P' USING OMITTED B\n    STOP RUN.\nEND PROGRAM M.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n\
                  IF ADDRESS OF X = NULL DISPLAY 'NULL' END-IF\n    CALL 'S' USING X Y\n    GOBACK.\nEND PROGRAM P.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n\
                  DISPLAY 'S'\n    GOBACK.\nEND PROGRAM S.\n";
    let mut out = Vec::new();
    let result = run(&lowered_with(source, readable(cobaltite_semantics::Rules::of(Dialect::Ibm))).unwrap(), &mut out, &mut Vec::new());
    let text = match result {
        Err(Failure::Program { text, .. }) => text,
        Err(other) => panic!("{other}"),
        Ok(_) => panic!("it ran"),
    };
    assert_eq!((String::from_utf8(out).unwrap(), text.as_str()), ("NULL\n".to_string(), "X is used, but it has no address"));
}

/// What the omitted-argument condition is not executed for, refused before anything runs: a data-name which is not a formal
/// parameter of the program (HRLHLHPDF60L, syntax rule 1; OpenCOBOL 1.1 Programmers Guide, 6.1.4.2.2, note 6, p. 6-6, while
/// cobc 3.2 takes any item); a program for CICS, which CICS gives DFHEIBLK and DFHCOMMAREA; a program with an ENTRY statement,
/// as a CALL of an entry point passes nothing to the parameters of the header here (HRLHLHPDF902); a level of Micro Focus
/// before 12, whose Language Reference has no such condition (lrpdf6 of Net Express 3.1).
#[test]
fn omitted_argument_condition_refused_hrlhlhpdf60l() {
    use cobaltite_semantics::Dialect;
    let errors = |dialect: Dialect, linkage: &str, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X.\nLINKAGE SECTION.\n01 L.\n    05 L1 PIC X.\n\
             01 K PIC X.\n{linkage}PROCEDURE DIVISION USING L.\n    DISPLAY 'STARTED'\n{procedure}\n    GOBACK.\n"
        );
        lowered_with(&source, readable(cobaltite_semantics::Rules::of(dialect))).map(|_| ()).unwrap_err()
    };
    let has = |errors: Vec<String>, expected: &str| assert!(errors.iter().any(|e| e == expected), "{errors:?}");
    has(
        errors(Dialect::MicroFocus, "", "    IF W IS OMITTED DISPLAY 'O' END-IF"),
        "W is not a formal parameter of this program, which the data-name of the omitted-argument condition W IS OMITTED has to be \
         (HRLHLHPDF60L, syntax rule 1)",
    );
    has(
        errors(Dialect::MicroFocus, "", "    IF K IS OMITTED DISPLAY 'O' END-IF"),
        "K is not a formal parameter of this program, which the data-name of the omitted-argument condition K IS OMITTED has to be \
         (HRLHLHPDF60L, syntax rule 1)",
    );
    has(
        errors(Dialect::GnuCobol, "", "    IF L1 IS NOT OMITTED DISPLAY 'O' END-IF"),
        "L1 is not a formal parameter of this program, which the data-name of the omitted-argument condition L1 IS NOT OMITTED has to \
         be (OpenCOBOL 1.1 Programmers Guide, 6.1.4.2.2, note 6, p. 6-6)",
    );
    has(
        errors(Dialect::MicroFocus, "01 DFHCOMMAREA PIC X.\n", "    IF L IS OMITTED DISPLAY 'O' END-IF\n    EXEC CICS RETURN END-EXEC"),
        "not supported: the omitted-argument condition L IS OMITTED in a program for CICS, which CICS gives DFHEIBLK and DFHCOMMAREA, \
         while the condition is told for the arguments of a CALL (HRLHLHPDF60L)",
    );
    // Before level 12 of Micro Focus: the condition came with Net Express 4.0 and Server Express 4.0 (lrpdf6 of NE 4.0 lists it
    // among the simple conditions, that of NE 3.1 and SX 2.2 SP1 does not).
    let at = |syntax: &str| {
        let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION USING L.\n\
                      DISPLAY 'STARTED'\n    IF L IS OMITTED DISPLAY 'O' END-IF\n    GOBACK.\n";
        let mut rules = (*readable(cobaltite_semantics::Rules::of(Dialect::MicroFocus))).clone();
        rules.syntax = Some(syntax.to_string());
        lowered_with(source, rules.into()).map(|_| ())
    };
    for (syntax, level) in [("MF:NE-3.1", 11), ("MF:SX-2.2", 11), ("MF:LEVEL-11", 11), ("MF:COBOL-3.2", 10)] {
        has(
            at(syntax).unwrap_err(),
            &format!(
                "not supported: the omitted-argument condition L IS OMITTED at level {level} of Micro Focus, as it came with Net Express 4.0 \
                 and Server Express 4.0 (level 12): the Language Reference of Net Express 3.1 and Server Express 2.2 SP1 does not have it (lrpdf6)"
            ),
        );
    }
    for syntax in ["MF:NE-4.0", "MF:SX-4.0-SP1", "MF:LEVEL-12", "MF:VC-2.3-U2"] {
        assert_eq!(at(syntax), Ok(()), "{syntax}");
    }
}

/// [ACU] "[=] cond-obj" in EVALUATE: a conditional expression, whose truth value is compared with that of the subject, which
/// must be TRUE, FALSE or a condition (ACUCOBOL-GT 8.1.3 Reference Manual, EVALUATE, pp. 6-221 to 6-223, syntax rules 2 and
/// 9b, general rules 1c and 2b).
#[test]
fn equals_before_a_condition_of_acu_p_6_221() {
    use cobaltite_semantics::Dialect;
    let at = |procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 2.\nPROCEDURE DIVISION.\n{procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(Dialect::Ibm))).clone();
        rules.syntax = Some("ACU".to_string());
        lowered_with(&source, rules.into())
    };
    let procedure = "EVALUATE TRUE WHEN = N > 1 DISPLAY 'GT' WHEN OTHER DISPLAY 'LE' END-EVALUATE \
                     EVALUATE FALSE WHEN = N > 1 DISPLAY 'GT' WHEN OTHER DISPLAY 'NOT FALSE' END-EVALUATE \
                     EVALUATE N > 5 WHEN = N > 3 DISPLAY 'SAME' WHEN OTHER DISPLAY 'OTHER' END-EVALUATE.";
    let mut out = Vec::new();
    run(&at(procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "GT\nNOT FALSE\nSAME\n");
    let errors = at("EVALUATE N WHEN = N > 1 DISPLAY 'GT' END-EVALUATE.").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("a condition cannot be compared with a value")), "{errors:?}");
}

/// A condition-name as the object of a relation condition (`IF A = F-ON`, `A = 3 OR = F-ON`, `EVALUATE A WHEN = F-ON`), or
/// the name of a switch status there (`IF A = S-ON`), is refused before anything runs, with the page of each dialect: the
/// operands of a relation condition are identifiers, literals, arithmetic expressions and index-names (MF HRLHLHPDF60A;
/// ANSI X3.23-1985 6.3.1.1, VI-54; ISO/IEC FCD 1989:2001 8.8.4.1.1.1; Enterprise COBOL 4.2 Language Reference, "General
/// relation conditions", p. 279; ACUCOBOL-GT 8.1.3 Reference Manual, 6.3.1, pp. 6-8 to 6-9). Before T0423 these ran as the
/// condition alone. GnuCOBOL: `operator_before_a_condition_name_of_gnucobol_udt044`. A condition-name after OR or AND
/// without an operator is a condition of its own (HRLHLHPDF60Q), as cobc 3.2 runs it.
#[test]
fn condition_name_as_relation_object_is_refused_hrlhlhpdf60a_vi_54() {
    use cobaltite_semantics::Dialect;
    let at = |dialect: Dialect, syntax: Option<&str>, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 2.\n01 F PIC 9 VALUE 5.\n\
             88 F-ON VALUE 2.\nPROCEDURE DIVISION.\nDISPLAY 'STARTED' {procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(dialect))).clone();
        if let Some(syntax) = syntax {
            rules.syntax = Some(syntax.to_string());
        }
        lowered_with(&source, rules.into())
    };
    let mf = "the operands of a relation condition are identifiers, literals and arithmetic expressions (HRLHLHPDF60A)";
    let pages = [
        (Dialect::MicroFocus, None, mf),
        (
            Dialect::Iso1985,
            None,
            "the operands of a relation condition are identifiers, literals, arithmetic expressions and index-names (ANSI X3.23-1985 6.3.1.1, VI-54)",
        ),
        (
            Dialect::Iso1985,
            Some("ISO:2002"),
            "the operands of a relation condition are identifiers, literals, arithmetic expressions and index-names (ISO/IEC FCD 1989:2001 8.8.4.1.1.1)",
        ),
        (
            Dialect::Ibm,
            None,
            "the operands of a general relation condition are identifiers, literals, arithmetic expressions and index-names (Enterprise COBOL 4.2 \
             Language Reference, \"General relation conditions\", p. 279)",
        ),
        (
            Dialect::Ibm,
            Some("ACU"),
            "the operands of a relation condition are arithmetic expressions, data names and literals (ACUCOBOL-GT 8.1.3 Reference Manual, 6.3.1, \
             pp. 6-8 to 6-9)",
        ),
        (
            Dialect::Ibm,
            Some("FUJITSU"),
            "Cobaltite does not take one there, as the rules were looked up only in the manuals of Micro Focus, ISO, IBM, ACUCOBOL-GT and GnuCOBOL",
        ),
    ];
    let cases = [
        "IF A = F-ON DISPLAY 'EQ' END-IF.",
        "IF NOT A = F-ON DISPLAY 'NE' END-IF.",
        "IF A = 3 OR = F-ON DISPLAY 'EQ' END-IF.",
        "IF A = 3 OR NOT = F-ON DISPLAY 'NE' END-IF.",
        "IF A > 3 OR < F-ON DISPLAY 'LT' END-IF.",
        "EVALUATE A WHEN = F-ON DISPLAY 'EQ' END-EVALUATE.",
    ];
    for (dialect, syntax, page) in pages {
        for procedure in cases {
            let errors = at(dialect, syntax, procedure).map(|_| ()).unwrap_err();
            let text = format!("F-ON is a condition-name, and cannot be the object of a relation condition: {page}");
            assert!(errors.iter().any(|e| *e == text), "{dialect:?} {syntax:?} {procedure}: {errors:?}");
        }
    }
    // The name of a switch status (HRLHLHPDF60J) likewise.
    let switch = |procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES. SWITCH-1 IS SW1 ON STATUS IS S-ON.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 2.\nPROCEDURE DIVISION.\nDISPLAY 'STARTED' {procedure}\n"
        );
        lowered_with(&source, readable(cobaltite_semantics::Rules::of(Dialect::MicroFocus)))
    };
    for procedure in ["IF A = S-ON DISPLAY 'EQ' END-IF.", "IF A = 3 OR = S-ON DISPLAY 'EQ' END-IF.", "EVALUATE A WHEN = S-ON DISPLAY 'EQ' END-EVALUATE."] {
        let errors = switch(procedure).map(|_| ()).unwrap_err();
        let text = format!("S-ON is a condition-name, and cannot be the object of a relation condition: {mf}");
        assert!(errors.iter().any(|e| *e == text), "{procedure}: {errors:?}");
    }
    // Without an operator after OR or AND it is a condition of its own; cobc 3.2 shows the same (measured 2026-12-25).
    let procedure = "IF A = 2 OR F-ON DISPLAY 'T1' ELSE DISPLAY 'F1' END-IF IF A = 3 OR F-ON DISPLAY 'T2' ELSE DISPLAY 'F2' END-IF \
                     IF A = 3 OR NOT F-ON DISPLAY 'T3' ELSE DISPLAY 'F3' END-IF IF NOT A = 2 AND F-ON DISPLAY 'T4' ELSE DISPLAY 'F4' END-IF.";
    for dialect in [Dialect::GnuCobol, Dialect::MicroFocus] {
        let mut out = Vec::new();
        run(&at(dialect, None, procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "STARTED\nT1\nF2\nT3\nF4\n", "{dialect:?}");
    }
}

/// [GC] A condition-name or the name of a switch status as the object of a relation condition, which no manual of GnuCOBOL
/// tells, follows what cobc 3.2 does (measured 2026-12-25, -std=default, mf, ibm, cobol85; the switch off and on):
/// - where it takes the condition alone, dropping the operator and its NOT (`A = 3 OR = F-ON`, `A = 3 OR NOT = F-ON`,
///   `A > 3 OR < F-ON`; `A = S-ON`, `NOT A = S-ON`, `(A = S-ON)`, `A NOT = S-ON`, `A = 3 OR NOT = S-ON`, `WHEN = S-ON`), it
///   is the point UDT044: refused by default, run as cobc does with `measured`, with a warning naming cobc 3.2; refused with
///   `unguaranteed`, as no choice is recorded;
/// - where cobc refuses it or stops (`A = F-ON`, `NOT A = F-ON`, `(A = F-ON)`, `WHEN = F-ON`, `A = 3 OR (= F-ON)`), it is
///   refused at every level, with what cobc did; so are `WHEN = 3 OR = C` ("syntax error") and `WHEN (= C)` (cobc stops,
///   also on `WHEN (= 2)`).
#[test]
fn operator_before_a_condition_name_of_gnucobol_udt044() {
    use cobaltite_semantics::Dialect;
    let at = |levels: &[&str], procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES. SWITCH-1 IS SW1 ON STATUS IS S-ON.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 2.\n01 F PIC 9 VALUE 5.\n88 F-ON VALUE 2.\n01 G PIC 9 VALUE 2.\n88 G-ON VALUE 2.\n\
             PROCEDURE DIVISION.\nDISPLAY 'STARTED' {procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(Dialect::GnuCobol))).clone();
        for level in levels {
            rules.unspecified.take(level).unwrap();
        }
        lowered_with(&source, rules.into())
    };
    let shown = |programs: &[cobaltite_ir::Program], switches: Vec<bool>| {
        let mut out = Vec::new();
        let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches, arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
        run_in(programs, world).unwrap();
        String::from_utf8(out).unwrap().replace('\n', " ")
    };
    let point = "(UDT044 unspecified.data.operator-before-condition-name-gc, unknown:";
    let place = |name: &str| {
        format!("{name} is a condition-name as the object of a relation condition, which no manual of GnuCOBOL tells; cobc 3.2 takes the condition alone, dropping the operator and its NOT (measured 2026-12-25) {point}")
    };
    // F-ON is false, G-ON true: with the operator dropped `A = 3 OR = G-ON` is true, though A is 2, not G.
    let accepted = [
        ("IF A = 3 OR = F-ON DISPLAY 'T1' ELSE DISPLAY 'F1' END-IF", "F-ON"),
        ("IF A = 3 OR = G-ON DISPLAY 'T2' ELSE DISPLAY 'F2' END-IF", "G-ON"),
        ("IF A = 3 OR NOT = G-ON DISPLAY 'T3' ELSE DISPLAY 'F3' END-IF", "G-ON"),
        ("IF A > 3 OR < G-ON DISPLAY 'T4' ELSE DISPLAY 'F4' END-IF", "G-ON"),
        ("IF A = S-ON DISPLAY 'T5' ELSE DISPLAY 'F5' END-IF", "S-ON"),
        ("IF NOT A = S-ON DISPLAY 'T6' ELSE DISPLAY 'F6' END-IF", "S-ON"),
        ("IF (A = S-ON) DISPLAY 'T7' ELSE DISPLAY 'F7' END-IF", "S-ON"),
        ("IF A NOT = S-ON DISPLAY 'T8' ELSE DISPLAY 'F8' END-IF", "S-ON"),
        ("IF A = 3 OR NOT = S-ON DISPLAY 'T9' ELSE DISPLAY 'F9' END-IF", "S-ON"),
        ("EVALUATE A WHEN = S-ON DISPLAY 'TA' WHEN OTHER DISPLAY 'FA' END-EVALUATE", "S-ON"),
    ];
    for (procedure, name) in accepted {
        let errors = at(&[], &format!("{procedure}.")).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with(&place(name))), "{procedure}: {errors:?}");
        let errors = at(&["unguaranteed"], &format!("{procedure}.")).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(point) && e.contains("unguaranteed was asked, but no choice is recorded")), "{procedure}: {errors:?}");
    }
    let all: Vec<&str> = accepted.iter().map(|(p, _)| *p).collect();
    let procedure = all.join(" ") + ".";
    for levels in [&["UDT044=measured"][..], &["measured"]] {
        let programs = at(levels, &procedure).unwrap();
        let notices: Vec<&str> = programs.iter().flat_map(|p| &p.unspecified_notices).map(|n| n.code.as_str()).filter(|c| c.starts_with("UDT")).collect();
        assert_eq!(notices, ["UDT044"], "{levels:?}");
        let notice = programs.iter().flat_map(|p| &p.unspecified_notices).find(|n| n.code == "UDT044").unwrap();
        assert!(notice.text.ends_with("the value condition-alone measured on GnuCOBOL cobc 3.2 is used"), "{}", notice.text);
        assert_eq!(shown(&programs, vec![]), "STARTED F1 T2 T3 T4 F5 T6 F7 F8 F9 FA ", "{levels:?}");
        assert_eq!(shown(&programs, vec![false, true]), "STARTED F1 T2 T3 T4 T5 F6 T7 T8 T9 TA ", "{levels:?}");
    }
    let unfinished = "cobc 3.2 says \"invalid expression: unfinished expression\"";
    let with_subject = format!(
        "{unfinished} when the relation has its subject, and stops with \"unknown (signal)\" when the condition begins with NOT or a parenthesis before it"
    );
    let syntax = "cobc 3.2 gives \"syntax error\" for an abbreviation in a WHEN, as WHEN = 3 OR = C".to_string();
    let signal = "cobc 3.2 stops with \"unknown (signal)\" on an object of a WHEN in parentheses, as WHEN (= C), and on WHEN (= 2) too".to_string();
    let refused = [
        ("IF A = F-ON DISPLAY 'EQ' END-IF.", with_subject.clone()),
        ("IF NOT A = F-ON DISPLAY 'NE' END-IF.", with_subject.clone()),
        ("IF (A = F-ON) DISPLAY 'EQ' END-IF.", with_subject.clone()),
        ("IF A = 3 OR A = F-ON DISPLAY 'EQ' END-IF.", with_subject.clone()),
        ("EVALUATE A WHEN = F-ON DISPLAY 'EQ' END-EVALUATE.", format!("{unfinished} after the operator of a WHEN")),
        ("EVALUATE A WHEN NOT = F-ON DISPLAY 'NE' END-EVALUATE.", format!("{unfinished} after the operator of a WHEN")),
        ("IF A = 3 OR (= F-ON) DISPLAY 'EQ' END-IF.", format!("{unfinished} when it is the first in parentheses without its subject")),
        ("IF A = 3 OR (= S-ON) DISPLAY 'EQ' END-IF.", format!("{unfinished} when it is the first in parentheses without its subject")),
        ("EVALUATE A WHEN = 3 OR = F-ON DISPLAY 'EQ' END-EVALUATE.", syntax.clone()),
        ("EVALUATE A WHEN = 3 OR = S-ON DISPLAY 'EQ' END-EVALUATE.", syntax.clone()),
        ("EVALUATE A WHEN (= F-ON) DISPLAY 'EQ' END-EVALUATE.", signal.clone()),
        ("EVALUATE A WHEN (= S-ON) DISPLAY 'EQ' END-EVALUATE.", signal.clone()),
    ];
    for (procedure, what) in &refused {
        let name = if procedure.contains("S-ON") { "S-ON" } else { "F-ON" };
        let text = format!("{name} is a condition-name as the object of a relation condition, which no manual of GnuCOBOL tells; {what} (measured 2026-12-25)");
        for levels in [&[][..], &["measured"], &["unguaranteed"]] {
            let errors = at(levels, procedure).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| *e == text), "{procedure} {levels:?}: {errors:?}");
        }
    }
}

/// An abbreviated relation after a condition-name in the same sequence, as `3` in `A = 1 OR F-ON AND = 3`, has no subject:
/// the insertion of an omitted subject and relational operator ends once a complete simple condition is encountered (MF
/// HRLHLHPDF60Q; ANSI X3.23-1985 6.3.3, VI-61; ISO/IEC FCD 1989:2001 8.8.4.2.4.3, general rule 1; Enterprise COBOL 4.2
/// Language Reference, rule 10b, p. 297, which names the condition-name; ACUCOBOL-GT 8.1.3 Reference Manual, 6.3.8, p. 6-16).
/// It is refused before anything runs; before T0427 A was compared with 3. A subject written again starts a new
/// sequence. GnuCOBOL: `abbreviation_after_a_condition_name_of_gnucobol_udt045`.
#[test]
fn abbreviation_after_a_condition_name_is_refused_hrlhlhpdf60q_vi_61() {
    use cobaltite_semantics::Dialect;
    let at = |dialect: Dialect, syntax: Option<&str>, procedure: &str| {
        // The name of a switch status (HRLHLHPDF60J) only for Micro Focus.
        let special = match dialect {
            Dialect::MicroFocus => "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES. SWITCH-1 IS SW1 ON STATUS IS S-ON.\n",
            _ => "",
        };
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n{special}\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 3.\n01 F PIC 9 VALUE 2.\n88 F-ON VALUE 2.\nPROCEDURE DIVISION.\n\
             DISPLAY 'STARTED' {procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(dialect))).clone();
        if let Some(syntax) = syntax {
            rules.syntax = Some(syntax.to_string());
        }
        lowered_with(&source, rules.into())
    };
    let pages = [
        (Dialect::MicroFocus, None, "HRLHLHPDF60Q"),
        (Dialect::Iso1985, None, "ANSI X3.23-1985 6.3.3, VI-61"),
        (Dialect::Iso1985, Some("ISO:2002"), "ISO/IEC FCD 1989:2001 8.8.4.2.4.3, general rule 1"),
        (Dialect::Ibm, None, "Enterprise COBOL 4.2 Language Reference, \"Abbreviated combined relation conditions\", rule 10b, p. 297"),
        (Dialect::Ibm, Some("ACU"), "ACUCOBOL-GT 8.1.3 Reference Manual, 6.3.8, p. 6-16"),
    ];
    let cases = [
        ("IF A = 1 OR F-ON AND = 3 DISPLAY 'T' END-IF.", "3", "F-ON"),
        ("IF A > 5 OR F-ON AND 2 DISPLAY 'T' END-IF.", "2", "F-ON"),
        ("IF A = 1 OR NOT F-ON AND = 3 DISPLAY 'T' END-IF.", "3", "F-ON"),
        ("IF A = 1 OR F-ON AND NOT = 3 DISPLAY 'T' END-IF.", "3", "F-ON"),
        ("IF A = 1 OR F-ON AND NOT 3 DISPLAY 'T' END-IF.", "3", "F-ON"),
        ("IF A = 1 OR F-ON OR > 3 DISPLAY 'T' END-IF.", "3", "F-ON"),
        ("IF A = 1 OR (F-ON AND = 3) DISPLAY 'T' END-IF.", "3", "F-ON"),
        ("EVALUATE A WHEN = 1 OR F-ON AND = 3 DISPLAY 'T' END-EVALUATE.", "3", "F-ON"),
    ];
    for (dialect, syntax, page) in pages {
        for (procedure, object, name) in cases {
            let errors = at(dialect, syntax, procedure).map(|_| ()).unwrap_err();
            let text = format!(
                "the relation of {object} after the condition-name {name} has no subject: the insertion of an omitted subject and relational operator \
                 ends at a complete simple condition ({page})"
            );
            assert!(errors.iter().any(|e| *e == text), "{dialect:?} {syntax:?} {procedure}: {errors:?}");
        }
    }
    let errors = at(Dialect::MicroFocus, None, "IF A = 1 OR S-ON AND = 3 DISPLAY 'T' END-IF.").map(|_| ()).unwrap_err();
    let text = "the relation of 3 after the condition-name S-ON has no subject: the insertion of an omitted subject and relational operator ends at a \
                complete simple condition (HRLHLHPDF60Q)";
    assert!(errors.iter().any(|e| e == text), "{errors:?}");
    let errors = at(Dialect::Ibm, Some("FUJITSU"), cases[0].0).map(|_| ()).unwrap_err();
    let text = "the relation of 3 after the condition-name F-ON leaves out its subject, and Cobaltite does not insert one past a condition-name, as \
                the rules were looked up only in the manuals of Micro Focus, ISO, IBM, ACUCOBOL-GT and GnuCOBOL";
    assert!(errors.iter().any(|e| e == text), "{errors:?}");
    // A subject written again after the condition-name starts a new sequence.
    let procedure = "IF A = 1 OR F-ON AND A = 4 OR 3 DISPLAY 'T1' ELSE DISPLAY 'F1' END-IF \
                     IF A = 1 OR F-ON AND F < 1 OR 3 DISPLAY 'T2' ELSE DISPLAY 'F2' END-IF.";
    for (dialect, syntax, _) in pages {
        let mut out = Vec::new();
        run(&at(dialect, syntax, procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "STARTED\nT1\nT2\n", "{dialect:?} {syntax:?}");
    }
}

/// [GC] An abbreviated relation after a condition-name or switch status, which no manual of GnuCOBOL tells: cobc 3.2 inserts
/// the subject and operator stated before the condition-name, in IF and WHEN, after NOT and in parentheses (measured
/// 2026-12-25, -std=default, mf, ibm, cobol85; the switch off and on). That is the point UDT045: refused by default, run as
/// cobc does with `measured`, with a warning naming cobc 3.2; refused with `unguaranteed`, as no choice is recorded.
#[test]
fn abbreviation_after_a_condition_name_of_gnucobol_udt045() {
    use cobaltite_semantics::Dialect;
    let at = |levels: &[&str], procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES. SWITCH-1 IS SW1 ON STATUS IS S-ON.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9 VALUE 3.\n01 F PIC 9 VALUE 2.\n88 F-ON VALUE 2.\nPROCEDURE DIVISION.\n\
             DISPLAY 'STARTED' {procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(Dialect::GnuCobol))).clone();
        for level in levels {
            rules.unspecified.take(level).unwrap();
        }
        lowered_with(&source, rules.into())
    };
    let shown = |programs: &[cobaltite_ir::Program], switches: Vec<bool>| {
        let mut out = Vec::new();
        let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches, arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
        run_in(programs, world).unwrap();
        String::from_utf8(out).unwrap().replace('\n', " ")
    };
    let point = "(UDT045 unspecified.data.abbreviation-past-condition-name-gc, unknown:";
    let place = |object: &str, name: &str| {
        format!(
            "the relation of {object} after the condition-name {name} leaves out its subject, which no manual of GnuCOBOL tells how to insert; cobc 3.2 \
             inserts the subject and operator stated before {name} (measured 2026-12-25) {point}"
        )
    };
    // Each is run with A = 3, then with A = 4; F-ON is true.
    let forms = [
        ("IF A = 1 OR F-ON AND = 3 DISPLAY 'T1' ELSE DISPLAY 'F1' END-IF", "3", "F-ON"),
        ("IF A > 5 OR F-ON AND 2 DISPLAY 'T2' ELSE DISPLAY 'F2' END-IF", "2", "F-ON"),
        ("IF A = 1 OR NOT F-ON AND = 3 DISPLAY 'T3' ELSE DISPLAY 'F3' END-IF", "3", "F-ON"),
        ("EVALUATE A WHEN = 1 OR F-ON AND = 3 DISPLAY 'T4' WHEN OTHER DISPLAY 'F4' END-EVALUATE", "3", "F-ON"),
        ("IF A = 1 OR F-ON AND NOT = 3 DISPLAY 'T5' ELSE DISPLAY 'F5' END-IF", "3", "F-ON"),
        ("IF A = 1 OR (F-ON AND = 3) DISPLAY 'T6' ELSE DISPLAY 'F6' END-IF", "3", "F-ON"),
        ("IF A = 1 OR F-ON AND NOT 3 DISPLAY 'T7' ELSE DISPLAY 'F7' END-IF", "3", "F-ON"),
        ("IF A = 1 OR F-ON OR > 3 DISPLAY 'T8' ELSE DISPLAY 'F8' END-IF", "3", "F-ON"),
        ("IF A = 1 OR S-ON AND = 3 DISPLAY 'T9' ELSE DISPLAY 'F9' END-IF", "3", "S-ON"),
        ("IF A = 1 OR S-ON OR 3 DISPLAY 'TA' ELSE DISPLAY 'FA' END-IF", "3", "S-ON"),
    ];
    for (procedure, object, name) in forms {
        let errors = at(&[], &format!("{procedure}.")).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with(&place(object, name))), "{procedure}: {errors:?}");
        let errors = at(&["unguaranteed"], &format!("{procedure}.")).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(point) && e.contains("unguaranteed was asked, but no choice is recorded")), "{procedure}: {errors:?}");
    }
    let all: Vec<&str> = forms.iter().map(|(p, ..)| *p).collect();
    let procedure = format!("{} MOVE 4 TO A {}.", all.join(" "), all.join(" "));
    for levels in [&["UDT045=measured"][..], &["measured"]] {
        let programs = at(levels, &procedure).unwrap();
        let notices: Vec<&str> = programs.iter().flat_map(|p| &p.unspecified_notices).map(|n| n.code.as_str()).filter(|c| c.starts_with("UDT")).collect();
        assert_eq!(notices, ["UDT045"], "{levels:?}");
        let notice = programs.iter().flat_map(|p| &p.unspecified_notices).find(|n| n.code == "UDT045").unwrap();
        assert!(notice.text.ends_with("the value carried measured on GnuCOBOL cobc 3.2 is used"), "{}", notice.text);
        // As cobc 3.2 printed (A = 3, then A = 4).
        assert_eq!(
            shown(&programs, vec![]),
            "STARTED T1 T2 F3 T4 F5 T6 F7 T8 F9 TA F1 T2 F3 F4 T5 F6 T7 T8 F9 FA ",
            "{levels:?}"
        );
        assert_eq!(
            shown(&programs, vec![false, true]),
            "STARTED T1 T2 F3 T4 F5 T6 F7 T8 T9 TA F1 T2 F3 F4 T5 F6 T7 T8 F9 TA ",
            "{levels:?}"
        );
    }
    // After a condition-name which UDT044 takes alone (`A = 1 OR = F-ON`) the insertion ends too: the relation after it asks
    // UDT045, and only measured, which takes both, runs it as cobc 3.2 printed (carried; measured 2026-12-25).
    let both = "IF A = 1 OR = F-ON AND = 4 DISPLAY 'TB' ELSE DISPLAY 'FB' END-IF IF A = 1 OR = S-ON AND = 4 DISPLAY 'TC' ELSE DISPLAY 'FC' END-IF";
    let errors = at(&["UDT044=measured"], &format!("{both}.")).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.starts_with(&place("4", "F-ON"))), "{errors:?}");
    assert!(errors.iter().any(|e| e.starts_with(&place("4", "S-ON"))), "{errors:?}");
    for levels in [&["UDT044=measured", "UDT045=measured"][..], &["measured"]] {
        let programs = at(levels, &format!("{both} MOVE 4 TO A {both}.")).unwrap();
        let notices: Vec<&str> = programs.iter().flat_map(|p| &p.unspecified_notices).map(|n| n.code.as_str()).filter(|c| c.starts_with("UDT")).collect();
        assert_eq!(notices.len(), 2, "{notices:?}");
        assert!(notices.contains(&"UDT044") && notices.contains(&"UDT045"), "{notices:?}");
        assert_eq!(shown(&programs, vec![]), "STARTED FB FC TB FC ", "{levels:?}");
        assert_eq!(shown(&programs, vec![false, true]), "STARTED FB FC TB TC ", "{levels:?}");
    }
}

#[test]
fn unstring() {
    let over = "ON OVERFLOW DISPLAY 'OVER' NOT ON OVERFLOW DISPLAY 'FINE' END-UNSTRING DISPLAY A '|' B '|' D C P K";
    let test = |text: &str, rest: &str, expected: &str| {
        let data = format!("MOVE ALL '-' TO A B D MOVE 0 TO C MOVE 1 TO P MOVE '{text}' TO T UNSTRING T {rest} {over}.");
        check(T, &data, expected);
    };
    test("A,,B  C", "DELIMITED BY ',' OR ALL SPACE INTO A B TALLYING K", "OVER\nA  |   |-00102\n");
    test("A,,B  C", "DELIMITED BY ALL ',' OR ALL SPACE INTO A DELIMITER D COUNT C B POINTER P", "OVER\nA  |B  |,10700\n");
    test("ABCDEF", "INTO A B D", "OVER\nABC|DEF| 00100\n");
    test("ABCDEF    ", "DELIMITED BY SPACES INTO A", "OVER\nABC|---|-00100\n");
    test("ABCDEFGHI,", "DELIMITED BY ',' INTO A DELIMITER D B", "FINE\nABC|---|,00100\n");
}

#[test]
fn inspect() {
    let test = |statement: &str, expected: &str| {
        check(T, &format!("MOVE 'AABBAACB' TO T INSPECT T {statement} DISPLAY T K L."), &format!("{expected}\n"));
    };
    test("TALLYING K FOR ALL 'AA' L FOR LEADING 'B' AFTER 'AA'", "AABBAACB  0202");
    test("TALLYING K FOR ALL 'A' 'B' BEFORE 'C' L FOR CHARACTERS", "AABBAACB  0604");
    // GnuCOBOL 3.2 has 09 here.
    test("TALLYING K FOR LEADING 'A' L FOR CHARACTERS", "AABBAACB  0208");
    test("REPLACING LEADING 'A' BY 'x' ALL 'B' BY 'y' AFTER 'AAC' FIRST 'B' BY 'z'", "xxzBAACy  0000");
    test("REPLACING CHARACTERS BY ZERO BEFORE INITIAL 'C'", "000000CB  0000");
    test("CONVERTING 'ABC ' TO 'abc.' AFTER INITIAL 'BB'", "AABBaacb..0000");
    test("TALLYING K FOR ALL 'A' REPLACING ALL 'AA' BY SPACES", "  BB  CB  0400");
    refused(T, "INSPECT T REPLACING ALL 'AB' BY 'C'.", "2 characters cannot be replaced by 1");
}

#[test]
fn initialize() {
    let data = "01 G.\n 02 A PIC X(2).\n 02 N PIC 9(3) COMP-3.\n 02 FILLER PIC X.\n 02 T OCCURS 2.\n  03 E PIC Z9.\n  \
                03 B PIC X.\n 02 R REDEFINES T PIC X(6).\n 02 L PIC A.";
    check(data, "MOVE ALL '7' TO G INITIALIZE G DISPLAY A N G(5:).", "  0007 0  0  \n");
    check(data, "MOVE ALL '7' TO G INITIALIZE T(2) DISPLAY G(5:).", "7777 0 7\n");
    let replacing = "INITIALIZE G REPLACING NUMERIC DATA BY 5 ALPHANUMERIC BY 'ab'";
    check(data, &format!("MOVE ALL '7' TO G {replacing} DISPLAY A N G(5:)."), "ab005777a77a7\n");
    refused(data, "INITIALIZE G REPLACING NUMERIC DATA BY SPACE.", "N is a number");
}

/// A program with files. `@` is the folder in it.
fn check_files(name: &str, text: &str, expected: &str, files: &[(&str, &[u8])]) {
    let folder = std::env::temp_dir().join(format!("cobaltite-interp-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let source = text.replace('@', folder.to_str().unwrap());
    let mut out = Vec::new();
    let result = run(&lowered_source(&source).unwrap(), &mut out, &mut Vec::new());
    if let Err(e) = result {
        out.extend(e.to_string().split(" (").next().unwrap().bytes());
    }
    let found: Vec<_> = files.iter().map(|(n, _)| std::fs::read(folder.join(n)).unwrap()).collect();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), expected);
    for ((n, expected), found) in files.iter().zip(found) {
        assert_eq!(String::from_utf8_lossy(&found), String::from_utf8_lossy(expected), "{n}");
    }
}

const FILES: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
    SELECT L ASSIGN TO '@/l' ORGANIZATION IS LINE SEQUENTIAL STATUS S.\n\
    SELECT Q ASSIGN TO '@/q' FILE STATUS IS S.\nSELECT R ASSIGN TO '@/r'.\n\
    DATA DIVISION.\nFILE SECTION.\nFD L.\n01 LR. 02 LA PIC X(3). 02 LN PIC 99.\n\
    FD Q RECORD CONTAINS 3 CHARACTERS.\n01 QR.\n 02 QA PIC X. 02 QN PIC 9(3) COMP-3.\nFD R.\n01 RR PIC X(4).\n\
    WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 I PIC 99.\n01 W PIC X(6).\nPROCEDURE DIVISION.\nMAIN.\n";

#[test]
fn lines_of_a_file() {
    let text = format!(
        "{FILES} OPEN INPUT L DISPLAY S OPEN OUTPUT L\n\
         PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2 MOVE 'a' TO LA MOVE I TO LN WRITE LR END-PERFORM\n\
         MOVE SPACES TO LR WRITE LR WRITE LR FROM 'xy' DISPLAY S CLOSE L OPEN INPUT L\n\
         PERFORM UNTIL S = '10' READ L INTO W AT END DISPLAY 'END' NOT AT END DISPLAY '[' W ']' END-READ END-PERFORM\n\
         READ L AT END DISPLAY 'NO' NOT AT END DISPLAY 'NO' END-READ DISPLAY S."
    );
    let expected = "35\n00\n[a  01 ]\n[a  02 ]\n[      ]\n[xy    ]\nEND\n46\n";
    check_files("lines", &text, expected, &[("l", b"a  01\na  02\n\nxy\n")]);
}

#[test]
fn records_of_a_file() {
    let text = format!(
        "{FILES} OPEN OUTPUT Q PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 MOVE I TO QN MOVE 'a' TO QA WRITE QR END-PERFORM\n\
         CLOSE Q OPEN I-O Q READ Q READ Q MOVE 'b' TO QA REWRITE QR DISPLAY S REWRITE QR DISPLAY S CLOSE Q\n\
         OPEN EXTEND Q MOVE 'c' TO QA WRITE QR. P. CLOSE Q DISPLAY S."
    );
    check_files("records", &text, "00\n43\n00\n", &[("q", b"a\x00\x1Fa\x00\x3Fb\x00\x2Fc\x00\x2F")].map(|(n, _)| {
        (n, &b"a\x00\x1Fb\x00\x2Fa\x00\x3Fc\x00\x2F"[..])
    }));
}

#[test]
fn pages_and_what_goes_wrong() {
    // What was written is there, also without a CLOSE.
    let text = format!(
        "{FILES} OPEN OUTPUT R WRITE RR FROM 'A' AFTER PAGE WRITE RR FROM 'B' AFTER ADVANCING 2 LINES\n\
         WRITE RR FROM 'C' MOVE 'D' TO RR WRITE RR BEFORE 1 LINE DISPLAY 'X' OPEN INPUT Q DISPLAY S OPEN OUTPUT R."
    );
    let expected = "X\n35\n25:92: opening R";
    check_files("pages", &text, expected, &[("r", b"\x0CA   \n\nB   \nC   D   \n")]);
    // The end of a file is an error if nothing is there for it.
    let text = format!("{FILES} OPEN OUTPUT R CLOSE R OPEN INPUT R READ R AT END DISPLAY 'E' END-READ\nCLOSE R OPEN INPUT R READ R.");
    check_files("end", &text, "E\n25:22: reading R", &[]);
}

#[test]
fn what_files_cannot_do() {
    let refused = |text: String, expected: &str| {
        let errors = lowered_source(&text).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused(format!("{FILES} OPEN INPUT R WRITE RR AFTER PAGE."), "reading a file which is written with ADVANCING");
    refused(format!("{FILES} OPEN I-O L."), "I-O for a file which is LINE SEQUENTIAL");
    // Only Micro Focus has format 1 of WRITE for these files too (HRLHLHPDFC0E).
    refused(format!("{FILES} OPEN OUTPUT L WRITE LR BEFORE 2 LINES."), "not supported: ADVANCING for a file which is LINE SEQUENTIAL");
    refused(FILES.replace("STATUS S.", "STATUS S ACCESS RANDOM.") + " STOP RUN.", "L has no key for this ACCESS MODE");
    refused(FILES.replace("LINE SEQUENTIAL", "INDEXED") + " STOP RUN.", "the keys of L do not fit its ORGANIZATION");
    refused(FILES.replace("LINE SEQUENTIAL", "INDEXED RECORD KEY S") + " STOP RUN.", "S is not in the records of L");
    refused(format!("{KEYED} READ X AT END STOP RUN."), "AT END is only for reading the next record");
    refused(format!("{KEYED} READ X NEXT INVALID KEY STOP RUN."), "INVALID KEY is only for reading by a key");
    refused(format!("{KEYED} READ X KEY IS XV."), "XV is not a key of X");
    refused(format!("{KEYED} START X KEY = XV."), "XV is not a key of X");
    refused(format!("{KEYED} WRITE XR AFTER PAGE."), "ADVANCING is not possible for X");
    refused(format!("{KEYED} DELETE Q."), "Q is not an indexed or relative file");
    refused(format!("{KEYED} OPEN EXTEND X."), "EXTEND if the ACCESS MODE is not SEQUENTIAL");
    refused(format!("{KEYED} OPEN INPUT W."), "W is only for SORT and MERGE");
    refused(format!("{KEYED} WRITE WR."), "W is only for SORT and MERGE");
    refused(format!("{KEYED} RELEASE XR."), "X is not for SORT");
    refused(format!("{KEYED} SORT W ASCENDING WK USING X GIVING Q."), "the records of X are longer than those of W");
    refused(format!("{KEYED} SORT W ASCENDING XK USING Q GIVING Q."), "XK is not in all records of W");
}

const KEYED: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. K.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
    SELECT X ASSIGN TO '@/x' ORGANIZATION IS INDEXED ACCESS MODE IS DYNAMIC RECORD KEY IS XK\n\
     ALTERNATE RECORD KEY IS XA WITH DUPLICATES FILE STATUS IS S.\n\
    SELECT R ASSIGN TO '@/r' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N STATUS S.\n\
    SELECT Q ASSIGN TO '@/q'.\nSELECT W ASSIGN TO '@/w'.\n\
    DATA DIVISION.\nFILE SECTION.\nFD X.\n01 XR. 02 XK. 03 XK1 PIC X. 03 XK2 PIC X. 02 XA PIC X. 02 XV PIC X(2).\n\
    FD R.\n01 RR PIC X(2).\nFD Q.\n01 QR PIC X(4).\nSD W.\n01 WR. 02 WK PIC S9. 02 WV PIC X(3).\n\
    WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 N PIC 99 VALUE 0.\n01 E PIC X.\n01 C PIC X(4).\nPROCEDURE DIVISION.\nMAIN SECTION.\n";

/// The status codes for duplicates, and for REWRITE without such a record, are
/// those of IBM.
#[test]
fn indexed_files() {
    let text = format!(
        "{KEYED} OPEN INPUT X DISPLAY S OPEN OUTPUT X WRITE XR FROM 'b1x00' WRITE XR FROM 'a1y11' DISPLAY S\n\
         WRITE XR FROM 'a2x22' DISPLAY S WRITE XR FROM 'a1z33' INVALID KEY DISPLAY 'INV ' S END-WRITE CLOSE X\n\
         OPEN I-O X PERFORM SHOW. MOVE 'x' TO XA START X KEY = XA PERFORM SHOW.\n\
         MOVE 'a' TO XK1 START X KEY > XK1 NOT INVALID KEY PERFORM SHOW END-START\n\
         MOVE 'zz' TO XK READ X INTO C INVALID KEY DISPLAY 'INV ' S NOT INVALID KEY DISPLAY 'NO' END-READ\n\
         MOVE 'a1' TO XK READ X INTO C NOT INVALID KEY DISPLAY C END-READ MOVE '99' TO XV REWRITE XR DISPLAY S\n\
         MOVE 'zz' TO XK REWRITE XR DISPLAY S DELETE X INVALID KEY DISPLAY 'INV' END-DELETE\n\
         MOVE 'a2' TO XK DELETE X INVALID KEY DISPLAY 'NO' NOT INVALID KEY DISPLAY S END-DELETE CLOSE X STOP RUN.\n\
         SHOW SECTION. MOVE 'N' TO E PERFORM UNTIL E = 'Y' READ X NEXT AT END MOVE 'Y' TO E DISPLAY S\n\
         NOT AT END DISPLAY XR END-READ END-PERFORM."
    );
    let expected = "35\n00\n02\nINV 22\na1y11\na2x22\nb1x00\n10\nb1x00\na2x22\na1y11\n10\nb1x00\n10\nINV 23\na1y1\n00\n23\nINV\n00\n";
    check_files("indexed", &text, expected, &[("x", b"a1y99b1x00")]);
    // Without a FILE STATUS it is an error if no phrase is there.
    let text = text.replace(" FILE STATUS IS S", "").replace("OPEN INPUT X DISPLAY S", "");
    let text = text.split("CLOSE X").next().unwrap().replace("INVALID KEY DISPLAY 'INV ' S END-WRITE", ".");
    check_files("indexed-error", &text, "\0\0\n\0\0\n29:33: writing X", &[]);
}

#[test]
fn relative_files() {
    let text = format!(
        "{KEYED} OPEN OUTPUT R MOVE 3 TO N WRITE RR FROM 'cc' MOVE 1 TO N WRITE RR FROM 'aa' DISPLAY S\n\
         WRITE RR FROM 'bb' INVALID KEY DISPLAY 'INV ' S END-WRITE CLOSE R OPEN I-O R\n\
         READ R NEXT DISPLAY RR N READ R NEXT DISPLAY RR N READ R NEXT AT END DISPLAY 'END' END-READ\n\
         MOVE 2 TO N READ R INVALID KEY DISPLAY S END-READ START R KEY > N READ R NEXT DISPLAY RR N\n\
         MOVE 1 TO N DELETE R DISPLAY S CLOSE R."
    );
    let file = b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x02\0\0\0\0\0\0\0cc";
    check_files("relative", &text, "00\nINV 22\naa01\ncc03\nEND\n23\ncc03\n00\n", &[("r", file)]);
}

#[test]
fn sorting() {
    let procedures = "MOVE 5 TO N. GO TO DONE.\nINP SECTION.\n\
         MOVE 1 TO WK MOVE 'a' TO WV RELEASE WR MOVE -2 TO WK MOVE 'b' TO WV RELEASE WR MOVE 1 TO WK MOVE 'c' TO WV RELEASE WR\n\
         RELEASE WR FROM '0d'.\nOUTP SECTION.\nMOVE 'N' TO E PERFORM UNTIL E = 'Y' RETURN W INTO C AT END MOVE 'Y' TO E\n\
         NOT AT END DISPLAY WV C(2:1) END-RETURN END-PERFORM.\n";
    // P is the file of Q under another name, as MERGE cannot name one twice, and O another one.
    let keyed = KEYED
        .replace("SELECT Q ASSIGN TO '@/q'.", "SELECT Q ASSIGN TO '@/q'. SELECT P ASSIGN TO '@/q'. SELECT O ASSIGN TO '@/o'.")
        .replace("01 QR PIC X(4).", "01 QR PIC X(4). FD P. 01 PR PIC X(4). FD O. 01 PO PIC X(4).");
    let text = format!(
        "{keyed} SORT W ON ASCENDING KEY WK INPUT PROCEDURE INP OUTPUT PROCEDURE IS OUTP\n\
         SORT W DESCENDING WK WV INPUT PROCEDURE IS INP GIVING Q\n\
         SORT W ASCENDING WV USING Q OUTPUT PROCEDURE OUTP\n\
         MERGE W DESCENDING WK USING Q P OUTPUT PROCEDURE OUTP {procedures} DONE SECTION. STOP RUN."
    );
    let expected = "b  b\nd  d\na  a\nc  c\na  a\nb  b\nc  c\nd  d\nc  c\na  a\nc  c\na  a\nd  d\nd  d\nb  b\nb  b\n";
    check_files("sort", &text, expected, &[("q", b"1c  1a  0d  rb  ")]);
    let fails = |name: &str, statements: &str, expected: &str| {
        check_files(name, &format!("{keyed} {statements} {procedures} DONE SECTION. STOP RUN."), expected, &[]);
    };
    fails("sort-order", "SORT W DESCENDING WK INPUT PROCEDURE INP GIVING Q MERGE W ASCENDING WK USING Q P GIVING O.",
        "28:79: the records of Q are not in the order of the keys of MERGE");
    fails("sort-none", "SORT W ASCENDING WK USING Q GIVING Q.", "28:28: opening Q");
    fails("sort-return", "RETURN W AT END STOP RUN.",
        "28:2: RETURN for W is not in the OUTPUT PROCEDURE of its SORT, or after the end");
    fails("sort-number", "SORT W ASCENDING WK INPUT PROCEDURE WRONG GIVING Q. WRONG SECTION. MOVE ALL '?' TO WR RELEASE WR. AFTER-IT SECTION.",
        "28:2: WK does not have a valid number in it, but X\"3F\"");
}

/// [`KEYED`] with sections in the DECLARATIVES.
fn declaring(sections: &str, statements: &str) -> String {
    let declaratives = format!("PROCEDURE DIVISION.\nDECLARATIVES.\n{sections}\nEND DECLARATIVES.");
    format!("{} {statements}", KEYED.replace("PROCEDURE DIVISION.", &declaratives))
}

#[test]
fn declaratives() {
    let sections = "DX SECTION. USE AFTER STANDARD ERROR PROCEDURE ON X.\nDX1. DISPLAY 'X' S PERFORM DX3. GO TO DX4.\n\
         DX3. ADD 1 TO N.\nDX4. EXIT.\n\
         DI SECTION. USE AFTER EXCEPTION PROCEDURE INPUT. DISPLAY 'IN'.\n\
         DO1 SECTION. USE AFTER ERROR PROCEDURE ON OUTPUT. DISPLAY 'OUT'.";
    // One for the file goes before one for the mode. It is not for what has a
    // phrase, and after it no phrase is executed.
    let text = declaring(
        sections,
        "MOVE 0 TO N OPEN INPUT X DISPLAY S N OPEN OUTPUT X MOVE 'a1y11' TO XR WRITE XR WRITE XR DISPLAY S N\n\
         WRITE XR INVALID KEY DISPLAY 'INV' END-WRITE WRITE XR NOT INVALID KEY DISPLAY 'NO' END-WRITE\n\
         CLOSE X OPEN INPUT X MOVE SPACES TO C READ X NEXT INTO C AT END DISPLAY 'NO' NOT AT END DISPLAY C END-READ\n\
         READ X NEXT AT END DISPLAY 'END' END-READ READ X NEXT INTO C NOT AT END DISPLAY 'NO' END-READ DISPLAY S C N\n\
         PERFORM DX3 DISPLAY N OPEN INPUT Q DISPLAY 'ON' OPEN OUTPUT Q WRITE QR FROM 'q' READ Q DISPLAY 'ON'.",
    );
    let expected = "X35\n3501\nX22\n2202\nINV\nX22\na1y1\nEND\nX46\n46a1y104\n05\nIN\nON\nOUT\nON\n";
    check_files("declaratives", &text, expected, &[("q", b"q   ")]);
    // There is none for Q when it is closed, and neither a FILE STATUS.
    check_files("declaratives-closed", &declaring(sections, "OPEN INPUT Q CLOSE Q."), "IN\n36:15: closing Q", &[]);
    let again = "DX SECTION. USE AFTER ERROR PROCEDURE ON X. DISPLAY S. CLOSE X.";
    let expected = "35\n28:56: the declarative DX is needed again before it has come to its end";
    check_files("declaratives-again", &declaring(again, "OPEN INPUT X."), expected, &[]);
}

#[test]
fn what_declaratives_cannot_do() {
    let refused = |sections: &str, statements: &str, expected: &str| {
        let errors = lowered_source(&declaring(sections, statements)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    let one = "DX SECTION. USE AFTER ERROR PROCEDURE ON X.\nDX1. EXIT.";
    refused(one, "GO TO DX1.", "GO TO into a section of the DECLARATIVES, or out of it");
    refused(&format!("{one} GO TO MAIN."), "EXIT.", "GO TO into a section of the DECLARATIVES, or out of it");
    refused(one, "PERFORM DX THRU MAIN.", "PERFORM has to be either for DECLARATIVES");
    refused(one, "SORT W ASCENDING WK INPUT PROCEDURE DX GIVING Q.", "a section of the DECLARATIVES here");
    refused(&format!("{one}\nDY SECTION. USE AFTER ERROR PROCEDURE Q X. EXIT."), "EXIT.", "there are several declaratives for X");
}

#[test]
fn sorting_tables() {
    let data = "01 T.\n 02 E OCCURS 5 ASCENDING KEY K.\n  03 K PIC S9. 03 V PIC X.\n01 U. 02 F PIC X OCCURS 5.\n\
                01 C PIC 9 VALUE 3.\n01 D. 02 G PIC X OCCURS 1 TO 5 DEPENDING ON C.\n01 M. 02 R OCCURS 2. 03 S PIC X OCCURS 3. 03 S0 PIC X.\n\
                01 J PIC 9 VALUE 2.";
    let sorted = |statement: &str, expected: &str| {
        check(data, &format!("MOVE '3c1a2b1d3e' TO T MOVE -1 TO K(5) {statement} DISPLAY T."), expected);
    };
    sorted("SORT E ASCENDING KEY K.", "qe1a1d2b3c\n");
    sorted("SORT E ON DESCENDING KEY K ASCENDING KEY V DUPLICATES.", "3c2b1a1dqe\n");
    sorted("SORT E DESCENDING V OF E.", "qe1d3c2b1a\n");
    // By the key in its description.
    sorted("SORT E.", "qe1a1d2b3c\n");
    check(data, "MOVE 'CEABD' TO U SORT F DESCENDING DISPLAY U SORT F ASCENDING F DISPLAY U.", "EDCBA\nABCDE\n");
    check(data, "MOVE 5 TO C MOVE 'edcba' TO D MOVE 3 TO C SORT G ASCENDING KEY G MOVE 5 TO C DISPLAY D.", "cdeba\n");
    check(data, "MOVE 'zyx1cba0' TO M SORT S(J) ASCENDING DISPLAY M SORT R ASCENDING S0 DISPLAY M.", "zyx1abc0\nabc0zyx1\n");
    fails(data, "MOVE 'zzzzzzzzzz' TO T SORT E.", "K does not have a valid number in it, but X\"7A\"");
    refused(data, "SORT F.", "there are no keys for F");
    refused(data, "SORT U ASCENDING U.", "U is not a table");
    refused(data, "SORT S ASCENDING.", "S needs 1 subscripts here, not 0");
    refused(data, "SORT R ASCENDING S.", "S is not an item of the table, or is in another table in it");
    refused(data, "SORT F ASCENDING K.", "K is not an item of the table, or is in another table in it");
}

#[test]
fn searching() {
    let data = "01 T VALUE 'abcde'.\n 02 E PIC X OCCURS 5 INDEXED BY I J.\n01 N PIC 99 VALUE 5.\n\
                01 D VALUE 'abcdefgh'.\n 02 G PIC X OCCURS 0 TO 8 DEPENDING ON N INDEXED BY L.\n01 C PIC 99.\n01 F. 02 H PIC X OCCURS 3.";
    let search = |statements: &str, expected: &str| {
        check(data, &format!("SET I J L TO 1 {statements} SET C TO I DISPLAY C."), expected);
    };
    search("SEARCH E AT END DISPLAY 'END' WHEN E(I) = 'c' DISPLAY 'c' END-SEARCH", "c\n03\n");
    search("SEARCH E AT END DISPLAY 'END' WHEN E(I) = 'x' DISPLAY 'x' END-SEARCH", "END\n06\n");
    search("SEARCH E WHEN E(I) = 'x' DISPLAY 'x' END-SEARCH", "06\n");
    // Beyond the table at the start: the index stays.
    search("SET I TO 9 SEARCH E AT END DISPLAY 'END' WHEN N = 5 DISPLAY 'x' END-SEARCH", "END\n09\n");
    // The first WHEN which is true.
    search("SEARCH E WHEN E(I) = 'd' DISPLAY 'd' WHEN E(I) = 'b' DISPLAY 'b' WHEN E(I) < 'c' AND I > 1 DISPLAY '-' END-SEARCH", "b\n02\n");
    // Another index of the table is the one for it.
    search("SET I TO 2 SEARCH E VARYING J WHEN E(J) = 'c' SET C TO J DISPLAY C END-SEARCH", "03\n02\n");
    search("SEARCH E WHEN E(I) = 'c' NEXT SENTENCE WHEN E(I) = 'z' DISPLAY 'z' END-SEARCH DISPLAY 'not here'. DISPLAY 'next'", "next\n03\n");
    search("SEARCH E AT END NEXT SENTENCE WHEN E(I) = 'z' DISPLAY 'z' END-SEARCH DISPLAY 'not here'. DISPLAY 'next'", "next\n06\n");
    // As many as there are.
    search("SEARCH G AT END DISPLAY 'END' WHEN G(L) = 'f' DISPLAY 'f' END-SEARCH", "END\n01\n");
    search("SEARCH G AT END DISPLAY 'END' WHEN G(L) = 'e' DISPLAY 'e' END-SEARCH", "e\n01\n");
    search("MOVE 0 TO N SEARCH G AT END DISPLAY 'END' WHEN G(L) = 'a' DISPLAY 'a' END-SEARCH", "END\n01\n");
    // The number of occurrences has to be from integer-1 to integer-2 (Enterprise COBOL 6.4 Language Reference, p. 205).
    let from_two = data.replace("OCCURS 0 TO 8", "OCCURS 2 TO 8");
    let statements = |n: u8| format!("MOVE {n} TO N SET L TO 1 SEARCH G WHEN G(L) = 'a' DISPLAY 'a'.");
    fails_at_first_count(&from_two, &statements(1), "the number of occurrences in G is 1, and has to be from 2 to 8");
    fails(&from_two, &statements(9), "the number of occurrences in G is 9, and has to be from 2 to 8");
    // cobc looks at what is before the table.
    fails(data, "SET I TO 1 SET I DOWN BY 1 SEARCH E WHEN E(I) = 'b' DISPLAY 'b'.", "a subscript of E is 0, and has to be from 1 to 5");
    refused(data, "SEARCH H WHEN H(1) = 'b' DISPLAY 'b'.", "H has no index, which SEARCH needs");
    refused(data, "SEARCH T WHEN H(1) = 'b' DISPLAY 'b'.", "T is not a table");
    refused(data, "SEARCH E(1) WHEN H(1) = 'b' DISPLAY 'b'.", "without subscripts");
    refused(data, "SEARCH G VARYING N WHEN G(L) = 'b' DISPLAY 'b'.", "VARYING N, which has the number of occurrences");
    refused(data, "SEARCH ALL E WHEN E(I) = 'b' DISPLAY 'b'.", "there are no keys for E");
}

#[test]
fn searching_by_keys() {
    let data = "01 A.\n 02 O OCCURS 2 INDEXED BY X.\n  03 E OCCURS 6 ASCENDING KEY K1 DESCENDING K2 ASCENDING K3 INDEXED BY I J.\n\
                   04 K1 PIC X. 88 IS-B VALUE 'b'. 88 IS-BC VALUE 'b' 'c'.\n   04 K2 PIC S9(3) COMP-3. 88 IS-2 VALUE 2.\n   04 K3 PIC X. 04 Z PIC 9.\n\
                01 V PIC X(3) VALUE 'b'. 01 N PIC 9(4) VALUE 2. 01 C PIC 99.\n01 D. 02 G PIC 99 OCCURS 0 TO 9 DEPENDING ON N ASCENDING KEY G INDEXED BY L.";
    let fill = "MOVE ZEROS TO A PERFORM VARYING X FROM 1 BY 1 UNTIL X > 2 MOVE 'a' TO K1(X 1) K1(X 2) MOVE 'b' TO K1(X 3) K1(X 4) K1(X 5) MOVE 'c' TO K1(X 6)\
                MOVE 1 TO K2(X 1) K2(X 2) MOVE 3 TO K2(X 3) MOVE 2 TO K2(X 4) K2(X 5) MOVE 9 TO K2(X 6)\
                MOVE 'x' TO K3(X 1) K3(X 3) K3(X 4) K3(X 6) MOVE 'y' TO K3(X 2) K3(X 5) END-PERFORM SET X TO 2";
    let statement = |when: &str| format!("{fill} SEARCH ALL E AT END DISPLAY 'END' WHEN {when} SET C TO I DISPLAY C.");
    for (when, expected) in [
        ("K1(X I) = 'b' AND K2(X I) = 2 AND K3(X I) = 'y'", "05\n"),
        // The order of the keys is what counts.
        ("K2(X I) = 9 AND K1(X I) = 'c'", "06\n"),
        ("K1(X I) = V AND K2(X I) = N + 1", "03\n"),
        ("('b' = K1(X I) AND (2 = K2(X I))) AND K3(X I) = 'x'", "04\n"),
        ("IS-B(X I) AND IS-2(X I) AND 'y' = K3(X I)", "05\n"),
        ("K1(1 I) = 'c'", "06\n"),
        ("K1(X I) = 'b' AND K2(X I) = 4", "END\n"),
        ("K1(X I) = 'b' AND K2(X I) = 1", "END\n"),
    ] {
        check(data, &statement(when), expected);
    }
    let only = "WHEN of SEARCH ALL can only tell which values the keys of E have, with I as the subscript";
    for when in [
        "K1(X I) > 'b'", "NOT K1(X I) = 'b'", "IS-BC(X I)", "K1(X I) = 'a' OR 'b'", "Z(X I) = 1", "N = 2",
        // cobc takes these, and does not find what they are true for.
        "K1(X J) = 'b'", "K1(X 1) = 'a'", "K1(X I + 1) = 'c'",
    ] {
        refused(data, &statement(when), only);
    }
    refused(data, &statement("K1(X I) = 'b' AND K3(X I) = 'y'"), "SEARCH ALL needs a value for K2 as well, which is a key before others");
    refused(data, &statement("K1(X I) = 'b' AND K1(X I) = 'b'"), "there are two values for the key K1");
    refused(data, "SEARCH ALL E WHEN K1(X I) = 'b' DISPLAY 'b' WHEN K1(X I) = 'c' DISPLAY 'c'.", "SEARCH ALL can have only one WHEN");

    // Which of several is found, and where the index is if none is. The manual
    // of IBM defines neither.
    let all = |value: u32| format!(
        "MOVE 9 TO N PERFORM VARYING L FROM 1 BY 1 UNTIL L > 9 MOVE 1 TO G(L) END-PERFORM\n\
         PERFORM VARYING N FROM 0 BY 1 UNTIL N > 9 SET L TO 7 SEARCH ALL G WHEN G(L) = {value} CONTINUE END-SEARCH\n\
         SET C TO L DISPLAY C ' ' NO ADVANCING END-PERFORM."
    );
    check(data, &all(1), "07 01 01 02 02 03 03 04 04 05 ");
    check(data, &all(1).replace(" CONTINUE", ""), "07 01 01 02 02 03 03 04 04 05 ");
    check(data, &all(0), "07 01 01 01 01 01 01 01 01 01 ");
    check(data, &all(2), "07 01 02 03 04 05 06 07 08 09 ");
}

/// The table, its index and the number of its occurrences can be those of a
/// program around this one, or in a TYPEDEF.
#[test]
fn searching_elsewhere() {
    let text = "IDENTIFICATION DIVISION. PROGRAM-ID. M.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 N PIC 9 GLOBAL VALUE 3.\n\
        01 T GLOBAL. 02 E PIC X OCCURS 1 TO 5 DEPENDING ON N ASCENDING KEY E INDEXED BY I.\n\
        PROCEDURE DIVISION. MOVE 5 TO N MOVE 'abcde' TO T MOVE 3 TO N. CALL 'A' STOP RUN.\nIDENTIFICATION DIVISION. PROGRAM-ID. A.\n\
        PROCEDURE DIVISION. SET I TO 1 SEARCH E WHEN E(I) = 'b' DISPLAY 'b'. SEARCH ALL E AT END DISPLAY 'no d' WHEN E(I) = 'd' DISPLAY 'd'.\n\
        SEARCH ALL E WHEN E(I) = 'c' DISPLAY 'c'.\nEND PROGRAM A.\nEND PROGRAM M.\n";
    let mut out = Vec::new();
    assert!(run(&lowered_source(text).unwrap(), &mut out, &mut Vec::new()).is_ok());
    assert_eq!(String::from_utf8(out).unwrap(), "b\nno d\nc\n");
    let data = "01 TY TYPEDEF. 02 E OCCURS 5 DESCENDING KEY K INDEXED BY I. 03 K PIC X.\n01 A TYPE TY.";
    check(data, "MOVE 'edcba' TO A SEARCH ALL E WHEN K(I) = 'b' DISPLAY K(I).", "b\n");
}

/// How a program can end a SORT by the rules of IBM.
#[test]
fn stopping_a_sort() {
    let text = format!(
        "{KEYED} SORT W ASCENDING WK INPUT PROCEDURE INP OUTPUT PROCEDURE OUTP DISPLAY SORT-RETURN\n\
         MOVE 1 TO N SORT W ASCENDING WK INPUT PROCEDURE INP OUTPUT PROCEDURE OUTP DISPLAY SORT-RETURN\n\
         MOVE 0 TO SORT-RETURN MOVE 2 TO N SORT W ASCENDING WK INPUT PROCEDURE INP OUTPUT PROCEDURE OUTP DISPLAY SORT-RETURN\n\
         MOVE 5 TO SORT-RETURN MOVE 0 TO N SORT W ASCENDING WK INPUT PROCEDURE INP GIVING Q DISPLAY SORT-RETURN STOP RUN.\n\
         INP SECTION. PERFORM INP1 2 TIMES GO TO INP2.\nINP1. MOVE N TO WK RELEASE WR DISPLAY 'REL'\n\
         IF N = 1 MOVE 16 TO SORT-RETURN.\nINP2. EXIT.\n\
         OUTP SECTION. RETURN W AT END DISPLAY 'NO' END-RETURN DISPLAY WK IF N = 2 MOVE 16 TO SORT-RETURN END-IF\n\
         RETURN W AT END DISPLAY 'NO' END-RETURN DISPLAY WK\n"
    );
    check_files("sort-stop", &text.replace("DISPLAY WK", "DISPLAY WK(1:)"),
        "REL\nREL\n0\n0\n+0000\nREL\n+0016\nREL\nREL\n2\n+0016\nREL\nREL\n+0000\n", &[("q", b"0\0\0\0".as_slice())].map(|f| (f.0, b"0\0\0\x000\0\0\0".as_slice())));
    let unclear = format!("{KEYED} MOVE 16 TO SORT-RETURN SORT W ASCENDING WK USING Q GIVING Q.");
    check_files("sort-stopped", &unclear, "28:25: it is not known what SORT or MERGE does with 16 in SORT-RETURN from before", &[]);
}

/// Several programs, each with its name, its data and its procedure division
/// from after these words.
fn programs(all: &[(&str, &str, &str)]) -> Vec<cobaltite_ir::Program> {
    let source = |(name, data, code): &(&str, &str, &str)| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION{code}\n\
             END PROGRAM {}.\n",
            name.split(' ').next().unwrap()
        )
    };
    cobaltite_ir::join(all.iter().map(|p| lowered_source(&source(p)).unwrap()).collect())
}

fn outcome(all: &[(&str, &str, &str)]) -> (String, Result<i32, String>) {
    let mut out = Vec::new();
    let result = run(&programs(all), &mut out, &mut Vec::new()).map_err(|e| match e {
        Failure::Program { program, text, .. } => format!("{program}: {text}"),
        e => e.to_string(),
    });
    (String::from_utf8(out).unwrap(), result)
}

const X: &str = "LINKAGE SECTION. 01 X PIC 9(4).";
const MAIN: &str = "WORKING-STORAGE SECTION. 01 N PIC 9(4) VALUE 10. 01 NAME PIC X(8) VALUE 'sub'. 01 C PIC X.";

#[test]
fn calls() {
    let adds = ("SUB", X, " USING X. ADD 1 TO X MOVE 4 TO RETURN-CODE.");
    let code = ". CALL 'SUB' USING N CALL 'sub' USING BY CONTENT N DISPLAY N RETURN-CODE STOP RUN.";
    assert_eq!(outcome(&[("M", MAIN, code), adds]), ("0011+0004\n".into(), Ok(4)));
    let code = ". CALL NAME USING N CALL NAME USING BY CONTENT N DISPLAY N RETURN-CODE STOP RUN.";
    assert_eq!(outcome(&[("M", MAIN, code), adds]), ("0011+0004\n".into(), Ok(4)));
    // With NODYNAM, the default, CALL with a literal makes SUB a part of M, and CALL with an
    // item loads another copy of it.
    let code = ". CALL 'SUB' USING N CALL NAME USING BY CONTENT N DISPLAY N RETURN-CODE STOP RUN.";
    let twice = "not supported: SUB is called with a literal, which with NODYNAM makes it a part of the program which calls it, and dynamically as well: then it is there twice";
    assert_eq!(outcome(&[("M", MAIN, code), adds]), (String::new(), Err(format!("0: {twice}"))));
    // EXIT PROGRAM does nothing in the main program. For GnuCOBOL the NOT
    // belongs to the first DISPLAY, which IBM does not have it for.
    let code = ". CALL 'NONE' ON EXCEPTION DISPLAY 'E' NOT ON EXCEPTION DISPLAY 'C' END-CALL EXIT PROGRAM DISPLAY 'M'\n\
                CALL 'SUB' USING N ON EXCEPTION DISPLAY 'E' NOT ON EXCEPTION DISPLAY 'C' END-CALL.";
    assert_eq!(outcome(&[("M", MAIN, code), adds]), ("E\nM\nC\n".into(), Ok(4)));
    let stops = ("SUB", X, " USING X. MOVE 3 TO RETURN-CODE STOP RUN.");
    assert_eq!(outcome(&[("M", MAIN, ". CALL 'SUB' USING N DISPLAY 'NO'."), stops]), (String::new(), Ok(3)));
}

#[test]
fn data_between_calls() {
    let data = format!("WORKING-STORAGE SECTION. 01 W PIC 9 VALUE 0. LOCAL-STORAGE SECTION. 01 L PIC 9 VALUE 0. {X}");
    let code = " USING X. ADD 1 TO W L DISPLAY W L NO ADVANCING.";
    let main = ". CALL NAME USING N CALL NAME USING N CANCEL 'SUB' 'NONE' CALL NAME USING N.";
    assert_eq!(outcome(&[("M", MAIN, main), ("SUB", &data, code)]).0, "112111");
    assert_eq!(outcome(&[("M", MAIN, main), ("SUB INITIAL", &data, code)]).0, "111111");
    // CANCEL does nothing to a program which a CALL with a literal and NODYNAM made a part of
    // the one which calls it: see the CANCEL statement in the Language Reference of IBM.
    let main = ". CALL 'SUB' USING N CALL 'SUB' USING N CANCEL 'SUB' 'NONE' CALL 'SUB' USING N.";
    assert_eq!(outcome(&[("M", MAIN, main), ("SUB", &data, code)]).0, "112131");
}

#[test]
fn nested_programs() {
    let inner = |name: &str, body: &str| format!("IDENTIFICATION DIVISION. PROGRAM-ID. {name}.\nPROCEDURE DIVISION. {body}");
    let main = format!(
        ". CALL 'A'. CALL 'B'.\n{} DISPLAY 'A'. CALL 'C'. CALL 'B'.\n{} DISPLAY 'C'. CALL 'B'.\nEND PROGRAM C.\nEND PROGRAM A.\n\
         {} DISPLAY 'B'. CALL 'A' ON EXCEPTION DISPLAY '-' END-CALL.\nEND PROGRAM B.",
        inner("A", ""),
        inner("C", ""),
        inner("B COMMON", "")
    );
    // B cannot call A, which is not COMMON.
    assert_eq!(outcome(&[("M", MAIN, &main)]).0, "A\nC\nB\n-\nB\n-\nB\n-\n");
}

/// GLOBAL data of two levels, one of it a parameter.
const GLOBAL: &str = r#"IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G GLOBAL. 02 T PIC 9 OCCURS 3 INDEXED BY I VALUE 7. 88 ONE VALUE 1.
01 R REDEFINES G GLOBAL PIC X(3).
01 C PIC 9 GLOBAL VALUE 2.
01 V GLOBAL. 02 W PIC X OCCURS 1 TO 4 DEPENDING ON C VALUE 'w'.
01 H PIC X VALUE 'h'.
01 P PIC 99 VALUE 5.
01 N PIC 99 GLOBAL VALUE 10.
PROCEDURE DIVISION.
SET I TO 2 MOVE 3 TO T(I).
CALL 'A' USING P.
DISPLAY G ' ' T(I) ' ' V ' ' H P N.
STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. A.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 H PIC 9 VALUE 0.
01 L PIC 9 GLOBAL VALUE 1.
LINKAGE SECTION.
01 X PIC 99 GLOBAL.
PROCEDURE DIVISION USING X.
DISPLAY G ' ' T(I) T OF G(3) ' ' V '.'.
SET ONE(1) TO TRUE. IF ONE(1) AND NOT ONE(I) DISPLAY 'one'.
MOVE 4 TO C. MOVE 'vwxy' TO V. SET I UP BY 1.
CALL 'B'. DISPLAY L X N.
CALL 'B'. DISPLAY L X N.
GOBACK.
IDENTIFICATION DIVISION.
PROGRAM-ID. B.
PROCEDURE DIVISION.
DISPLAY R ' ' L X '-' V.
ADD L TO X L. SORT T DESCENDING. SORT W DESCENDING.
MOVE 3 TO C. STRING 'a' DELIMITED SIZE INTO V.
CALL 'D' USING N L.
SET I TO 1.
END PROGRAM B.
END PROGRAM A.
IDENTIFICATION DIVISION.
PROGRAM-ID. D COMMON.
DATA DIVISION.
LINKAGE SECTION.
01 Y PIC 99. 01 Z PIC 9.
PROCEDURE DIVISION USING Y Z.
ADD Z TO Y. MOVE ALL 'i' TO V.
END PROGRAM D.
END PROGRAM M.
"#;

#[test]
fn global_data() {
    let run_global = |text: &str| {
        let mut out = Vec::new();
        let result = run(&lowered_source(text).unwrap(), &mut out, &mut Vec::new());
        let wrong = result.err().map(|e| match e {
            Failure::Program { program, text, .. } => format!("{program}: {text}"),
            e => e.to_string(),
        });
        String::from_utf8(out).unwrap() + &wrong.unwrap_or_default()
    };
    let expected = "737 37 ww.\none\n137 105-vwxy\n20612\n731 206-iii\n40816\n731 7 iii h0816\n";
    assert_eq!(run_global(GLOBAL), expected);
    let text = GLOBAL.replace("CALL 'A' USING P", "CALL 'A'");
    assert!(run_global(&text).ends_with("2: X is used, but the program was called without it"));
    let refused = |text: &str, expected: &str| {
        let errors = lowered_source(text).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused(&GLOBAL.replace("01 C PIC 9 GLOBAL", "01 C PIC 9"), "C");
}

#[test]
fn calls_which_go_wrong() {
    let fails = |main: &str, sub: &str, expected: &str| {
        let (_, result) = outcome(&[("M", MAIN, main), ("SUB", X, sub)]);
        assert_eq!(result.unwrap_err(), expected);
    };
    fails(". CALL 'NONE'.", " USING X. EXIT.", "0: there is no program \"NONE\"");
    fails(". CALL 'SUB'.", " USING X. ADD 1 TO X.", "1: X is used, but the program was called without it");
    let short = "1: X goes up to byte 4, but the program was called with something of 1 bytes";
    fails(". CALL 'SUB' USING C.", " USING X. ADD 1 TO X.", short);
    fails(". CALL 'SUB' USING N.", " USING X. CALL 'M'.", "1: M is called again before it came back, but it is not RECURSIVE");
    // The rest of the record can be used as well.
    let data = "WORKING-STORAGE SECTION. 01 G. 02 A PIC X(2) VALUE '12'. 02 B PIC X(2) VALUE '34'.";
    let (out, _) = outcome(&[("M", data, ". CALL 'SUB' USING A."), ("SUB", X, " USING X. DISPLAY X.")]);
    assert_eq!(out, "1234\n");
}

/// With this input, at 2024-02-29 13:05:09.07.
fn run_with(data: &str, procedure: &str, mut input: &[u8]) -> Result<String, String> {
    let now = || cobaltite_runtime::functions::Now {
        year: 2024, month: 2, day: 29, hour: 13, minute: 5, second: 9, hundredths: 7, offset_minutes: 60,
    };
    let mut out = Vec::new();
    let world = World { input: &mut input, out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    match run_in(&lowered(data, procedure).unwrap(), world) {
        Ok(_) => Ok(String::from_utf8(out).unwrap()),
        Err(Failure::Program { text, .. }) => Err(text),
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn functions_of_characters() {
    let data = "01 X PIC X(8) VALUE ' abC x'.\n01 S PIC X(2) VALUE SPACES.\n01 N PIC 9(4).\n01 I PIC 9 VALUE 2.";
    check(data, "DISPLAY '[' FUNCTION TRIM(X) '][' FUNCTION TRIM(X LEADING) '][' FUNCTION TRIM(X TRAILING) ']'.",
        "[abC x][abC x  ][ abC x]\n");
    check(data, "DISPLAY FUNCTION UPPER-CASE(X) FUNCTION LOWER-CASE('AB') FUNCTION REVERSE(X)(I:3).", " ABC X  ab x \n");
    // Nothing is left.
    check(data, "DISPLAY '[' FUNCTION TRIM(S) ']' COMPUTE N = FUNCTION LENGTH(FUNCTION TRIM(S)) DISPLAY N.", "[]\n0000\n");
    check(data, "EVALUATE FUNCTION TRIM(X) WHEN 'abC x' DISPLAY 'Y' WHEN OTHER DISPLAY 'N' END-EVALUATE.", "Y\n");
    check(data, "IF FUNCTION UPPER-CASE(X) = ' ABC X' DISPLAY 'Y' END-IF DISPLAY LENGTH OF X.", "Y\n000000008\n");
    fails(data, "DISPLAY FUNCTION UPPER-CASE(S)(I:2).", "the result of the function(2:2) is not within its 2 characters");
    refused(data, "MOVE FUNCTION LENGTH(X) TO X.", "moving the number from a function to X");
    refused(data, "MOVE FUNCTION EXCEPTION-STATUS TO X.", "FUNCTION EXCEPTION-STATUS");
    check(data, "DISPLAY FUNCTION HEX-OF(X(2:2)) FUNCTION HEX-TO-CHAR('4142') FUNCTION BIT-OF('A') FUNCTION BIT-TO-CHAR('01000010').",
        "6162AB01000001B\n");
    let dates = "DISPLAY FUNCTION FORMATTED-DATE('YYYY-MM-DD' 143951) ' ' FUNCTION FORMATTED-TIME('hh:mm:ss' 45296).";
    check(data, dates, "1995-02-15 12:34:56\n");
    fails(data, "DISPLAY FUNCTION HEX-TO-CHAR('4g').", "there are no bytes in \"4g\"");
    fails(data, "DISPLAY FUNCTION FORMATTED-DATE('YYYYMMDD' 0).", "there is no such date or time");
    let float = "01 F COMP-2.\n01 N PIC 9(5)V99.\n01 M PIC 9(9) COMP.";
    check(float, "COMPUTE N = FUNCTION NUMVAL-F(' 1.25 E+03') DISPLAY N COMPUTE F = FUNCTION NUMVAL-F('5E40') / 1.0E38 COMPUTE N = F DISPLAY N.", "01250.00\n00500.00\n");
    check(float, "COMPUTE M = FUNCTION TEST-NUMVAL-F('1.5E3') DISPLAY M COMPUTE M = FUNCTION TEST-NUMVAL-F('1.5EX') DISPLAY M.", "000000000\n000000005\n");
    fails(float, "COMPUTE F = FUNCTION NUMVAL-F('1E99').", "NUMVAL-F cannot get a number from \"1E99\"");
    // The sign of NUMVAL-F only before the number (p. 609 of SC27-8713-03): run.numval-f-sign = "before".
    check(float, "COMPUTE M = FUNCTION TEST-NUMVAL-F('1.5-') DISPLAY M COMPUTE M = FUNCTION TEST-NUMVAL-F('12CR') DISPLAY M.", "000000004\n000000003\n");
    fails(float, "COMPUTE N = FUNCTION NUMVAL-F('1.5-').", "NUMVAL-F cannot get a number from \"1.5-\"");
    check_gnucobol(data, "DISPLAY FUNCTION CHAR(I + 64) FUNCTION CONCATENATE(X 'q' X(2:2)) '|'.", "A abC x  qab|\n");
    check_gnucobol(data, "DISPLAY FUNCTION SUBSTITUTE('baab' 'ab' 'x' 'a' 'c') FUNCTION SUBSTITUTE('aaaa' 'aa' 'b' 'a' 'c').", "bcxbb\n");
    check(data, "DISPLAY FUNCTION MAX(X 'b' ' ') FUNCTION MIN('b ' 'a' X) COMPUTE N = FUNCTION ORD-MAX('a' 'b' 'b ') DISPLAY N.", "b abC x  \n0002\n");
    fails(data, "DISPLAY FUNCTION CHAR(I - 2).", "0 is not a valid argument of the function");
    check(data, "COMPUTE N = FUNCTION TEST-NUMVAL(' 1 2') * 10 + FUNCTION TEST-NUMVAL-C('$1,2') DISPLAY N.", "0040\n");
}

/// As the Language Reference of IBM has it: the same as all elements written out.
#[test]
fn subscript_all() {
    let data = "01 N PIC 99 VALUE 3.\n01 I PIC 9 VALUE 2.\n01 R PIC S9(5)V99.\n\
        01 G1. 02 T PIC S9(3)V9 OCCURS 4.\n\
        01 G2. 02 A OCCURS 2. 03 B OCCURS 3. 04 C PIC 99. 04 X PIC XX.\n\
        01 G3. 02 V PIC 99 OCCURS 1 TO 5 DEPENDING ON N.\n\
        01 G4. 02 P PIC S9(5)V99 COMP-3 OCCURS 1000 VALUE 99999.99.\n01 L PIC S9(9)V99.\n01 ONE PIC S9(3).";
    let filled = |rest: &str| {
        format!(
            "MOVE 1 TO T(1) MOVE 7.5 TO T(2) MOVE -3 TO T(3) MOVE 4 TO T(4) \
             MOVE '01aa02bb03cc40dd05ee06ff' TO G2 \
             MOVE 5 TO N MOVE '1020304050' TO G3 MOVE 3 TO N {rest}"
        )
    };
    let same = |a: &str, b: &str| {
        let both = format!("COMPUTE R = FUNCTION {a} DISPLAY R COMPUTE R = FUNCTION {b} DISPLAY R.");
        let mut out = Vec::new();
        run(&lowered(data, &filled(&both)).unwrap(), &mut out, &mut Vec::new()).unwrap();
        let out = String::from_utf8(out).unwrap();
        let lines: Vec<_> = out.lines().collect();
        assert_eq!(lines[0], lines[1], "{a}");
    };
    let t = "T(1) T(2) T(3) T(4)";
    for f in ["SUM", "MAX", "MIN", "ORD-MAX", "ORD-MIN", "RANGE", "MEAN", "MEDIAN", "MIDRANGE", "VARIANCE", "STANDARD-DEVIATION"] {
        same(&format!("{f}(T(ALL))"), &format!("{f}({t})"));
        same(&format!("{f}(9, T(ALL) V(ALL))"), &format!("{f}(9 {t} V(1) V(2) V(3))"));
    }
    same("PRESENT-VALUE(0.1 T(ALL))", &format!("PRESENT-VALUE(0.1 {t})"));
    let shown = |e: &str, expected: &str| check(data, &filled(&format!("COMPUTE R = FUNCTION {e} DISPLAY R.")), expected);
    shown("SUM(T(ALL))", "+00009.50\n");
    // The last one goes on first.
    shown("ORD-MAX(C(ALL, ALL))", "+00004.00\n");
    shown("SUM(C(I ALL))", "+00051.00\n");
    shown("SUM(C(ALL 3))", "+00009.00\n");
    shown("SUM(C(ALL I + 1)) / 3 + 1", "+00004.00\n");
    // There is room for the sum of all.
    check(data, "COMPUTE L = FUNCTION SUM(P(ALL)) * 1.00 DISPLAY L.", "+099999990.00\n");
    check_gnucobol(data, &filled("DISPLAY FUNCTION CONCATENATE(X(ALL ALL) '|' X(ALL 2)(2:1))."), "aabbccddeeff|be\n");
    fails(data, "MOVE 0 TO N COMPUTE R = FUNCTION SUM(V(ALL) 1).", "V has 0 occurrences for ALL, and has to have 1 to 5");
    fails(data, "MOVE 6 TO N COMPUTE R = FUNCTION SUM(V(ALL)).", "V has 6 occurrences for ALL, and has to have 1 to 5");
    let from_two = data.replace("OCCURS 1 TO 5", "OCCURS 2 TO 5");
    fails_at_first_count(&from_two, "MOVE 1 TO N COMPUTE R = FUNCTION SUM(V(ALL)).", "V has 1 occurrences for ALL, and has to have 2 to 5");
    let no = "the subscript ALL is only for arguments of functions";
    for wrong in ["FUNCTION ABS(T(ALL))", "FUNCTION SUM(T(ALL) + 1)", "FUNCTION PRESENT-VALUE(T(ALL))", "T(ALL)", "FUNCTION LENGTH(X(1 ALL))"] {
        refused(data, &format!("COMPUTE R = {wrong}."), no);
    }
    refused(data, "COMPUTE R = FUNCTION SUM(C(ALL)).", "C needs 2 subscripts, not 1");
    refused(data, "COMPUTE R = FUNCTION SUM(X(ALL ALL)).", "is not a number");
}

/// The table is in another program, or in a TYPEDEF.
#[test]
fn subscript_all_elsewhere() {
    let text = r#"IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 C PIC 9 GLOBAL VALUE 2.
01 G GLOBAL. 02 A OCCURS 2. 03 T PIC 9 OCCURS 3.
01 V GLOBAL. 02 W PIC 9 OCCURS 1 TO 4 DEPENDING ON C.
PROCEDURE DIVISION.
MOVE '123456' TO G. MOVE 4 TO C. MOVE '1234' TO V. MOVE 3 TO C.
CALL 'A'.
STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. A.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 R PIC 99.
01 Q. 02 Q1 PIC X. 02 Q2 PIC X.
01 C PIC 9 VALUE 1.
PROCEDURE DIVISION.
COMPUTE R = FUNCTION SUM(T(ALL ALL)) DISPLAY R.
COMPUTE R = FUNCTION SUM(T(ALL, 2)) DISPLAY R.
COMPUTE R = FUNCTION SUM(W(ALL)) DISPLAY R.
END PROGRAM A.
END PROGRAM M.
"#;
    let mut out = Vec::new();
    run(&lowered_source(text).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "21\n07\n06\n");
    let data = "01 TY TYPEDEF. 02 N PIC 9 VALUE 2. 02 E PIC 9 OCCURS 1 TO 5 DEPENDING ON N VALUE 4.\n01 A TYPE TY.\n01 R PIC 99.";
    check(data, "COMPUTE R = FUNCTION SUM(E(ALL)) DISPLAY R.", "08\n");
}

#[test]
fn functions_of_numbers() {
    let data = "01 N PIC S9(8).\n01 M PIC S9(5)V99.\n01 A PIC S9(3)V9 VALUE -7.5.\n01 I PIC 9 VALUE 3.\n01 V PIC X(9) VALUE ' -12.50 '.";
    let whole = |e: &str, expected: i64| {
        let sign = if expected < 0 { '-' } else { '+' };
        check(data, &format!("COMPUTE N = {e} DISPLAY N."), &format!("{sign}{:08}\n", expected.abs()));
    };
    whole("FUNCTION MOD(-11, 5) * 10 + FUNCTION REM(-11, 5)", 39);
    whole("FUNCTION INTEGER(A) * 10 + FUNCTION INTEGER-PART(A)", -87);
    whole("FUNCTION ORD-MAX(A I 3) * 10 + FUNCTION ORD-MIN(I A 3)", 22);
    whole("FUNCTION FACTORIAL(I) + FUNCTION ORD('A')", 72);
    whole("FUNCTION INTEGER-OF-DATE(20240229)", 154557);
    whole("FUNCTION DATE-OF-INTEGER(154557 + 1)", 20240301);
    whole("FUNCTION DAY-OF-INTEGER(FUNCTION INTEGER-OF-DAY(2023365) + 1)", 2024001);
    check(data, "COMPUTE M = FUNCTION SUM(A I 2.25) DISPLAY M COMPUTE M = FUNCTION RANGE(A I) DISPLAY M.", "-00002.25\n+00010.50\n");
    check(data, "COMPUTE M = FUNCTION ABS(A) + FUNCTION MIN(A I) + FUNCTION MAX(A I) DISPLAY M.", "+00003.00\n");
    // NUMVAL is in floating point for IBM, and a number in floating point which is moved to one in fixed
    // point is rounded ("Conversions and precision" in the Programming Guide of 6.4).
    check(data, "MOVE FUNCTION NUMVAL(V) TO M N DISPLAY M N.", "-00012.50-00000013\n");
    check(data, "COMPUTE M = FUNCTION NUMVAL-C('$1,234.56CR') * 2 DISPLAY M.", "-02469.12\n");
    fails(data, "MOVE FUNCTION NUMVAL('1X') TO M.", "NUMVAL cannot get a number from \"1X\"");
    fails(data, "COMPUTE N = FUNCTION INTEGER-OF-DATE(20230229).", "20230229 is not a valid argument of the function");
    fails(data, "COMPUTE N = FUNCTION MOD(I, 0).", "division by zero");
    refused(data, "COMPUTE N = FUNCTION MOD(A, 2).", "MOD needs integers");
}

/// Enterprise COBOL 6.4 has no FRACTION-PART, CONCATENATE, SUBSTITUTE, SUBSTITUTE-CASE and
/// CONCAT: they are not in the part "Intrinsic functions" of its Language Reference. So they are
/// names of functions of the user there, which are not executed.
#[test]
fn functions_which_ibm_does_not_have() {
    let data = "01 N PIC S9(3)V99 VALUE 17.\n01 X PIC X(4) VALUE 'ab'.";
    for (statement, name) in [
        ("COMPUTE N = FUNCTION FRACTION-PART(N / 3).", "FRACTION-PART"),
        ("MOVE FUNCTION CONCATENATE(X X) TO X.", "CONCATENATE"),
        ("MOVE FUNCTION CONCAT(X X) TO X.", "CONCAT"),
        ("MOVE FUNCTION SUBSTITUTE(X 'a' 'b') TO X.", "SUBSTITUTE"),
        ("MOVE FUNCTION SUBSTITUTE-CASE(X 'a' 'b') TO X.", "SUBSTITUTE-CASE"),
    ] {
        refused(data, statement, &format!("not supported: FUNCTION {name}, which IBM does not have, as a function of the user"));
    }
    // One which IBM has.
    check(data, "COMPUTE N = FUNCTION SIGN(N - 20) DISPLAY N.", "-001.00\n");
    // By the rules of GnuCOBOL.
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\nDISPLAY FUNCTION SUBSTITUTE('a' 'b').\n"
    );
    let errors = lowered_by(&source, cobaltite_semantics::Dialect::GnuCobol).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("SUBSTITUTE needs a text and then pairs of them")), "{errors:?}");
}

/// Older versions of Enterprise COBOL have fewer functions, by their Language References:
/// TRIM is in that of 6.2, not in that of 6.1, COMBINED-DATETIME in that of 6.3, not in that of
/// 6.2. DATEVAL is in that of 4.2, and 5.1 removed it (Migration Guide of 6.4, p. xlviii); it is
/// not executed. Of a version which is not known, the functions are not known either.
#[test]
fn functions_of_versions_of_ibm() {
    let data = "01 N PIC S9(8).";
    let at = |version: &str, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
             PROCEDURE DIVISION.\n{procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::Ibm))).clone();
        rules.syntax = Some(version.to_string());
        lowered_with(&source, rules.into())
    };
    let runs = |version: &str, procedure: &str, expected: &str| {
        let mut out = Vec::new();
        run(&at(version, procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{version}: {procedure}");
    };
    let refused = |version: &str, procedure: &str, expected: &str| {
        let errors = at(version, procedure).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{version}: {errors:?}");
    };
    let trim = "DISPLAY '[' FUNCTION TRIM(' ab ') ']'.";
    refused("IBM:6.1", trim, "not supported: FUNCTION TRIM, which IBM 6.1 does not have, as a function of the user");
    runs("IBM:6.2", trim, "[ab]\n");
    runs("IBM", trim, "[ab]\n");
    let combined = "COMPUTE N = FUNCTION COMBINED-DATETIME(1 1) * 100000 DISPLAY N.";
    refused("IBM:6.2", combined, "not supported: FUNCTION COMBINED-DATETIME, which IBM 6.2 does not have");
    runs("IBM:6.3", combined, "+00100001\n");
    refused("IBM:4.2", "DISPLAY FUNCTION ULENGTH('ab').", "FUNCTION ULENGTH, which IBM 4.2 does not have");
    let dateval = "COMPUTE N = FUNCTION DATEVAL(19991231 'YYYYXXXX').";
    refused("IBM:5.1", dateval, "not supported: FUNCTION DATEVAL, which IBM 5.1 does not have");
    let errors = at("IBM:4.2", dateval).map(|_| ()).unwrap_err();
    assert!(!errors.iter().any(|e| e.contains("does not have")), "{errors:?}");
    refused("IBM:6.5", trim, "not supported: FUNCTION TRIM, as the functions of IBM 6.5 are not known");
}

/// The functions of Micro Focus by the level of MFLEVEL, from its Language References: TRIM came
/// with Visual COBOL 6.0 (level 21), COMBINED-DATETIME with 8.0 (22), ULENGTH and the other U functions with 2.2
/// Update 2 (18; ULENGTH, GUID-B1074B5A, on alphanumeric UTF-8 text), which are known but not executed yet; Net
/// Express 3.0 (11) and Visual COBOL 2.1 (16) to 2.3 (18) (HRLHLHPDF795 of ED21 to ED23) have the
/// functions of Visual COBOL 3.0, and so has Net Express 5.1 (12; the entries "... Function" of
/// lhtocc.htm); Visual COBOL 12.0 (24, "11.0 or later" by its LANGLEVEL) has those of 8.0 (the topics
/// "The ... Function" of "Definitions of Functions"). Levels 13 to 15 have
/// the 56 of levels 12 and 16 and no later one; BOOLEAN-OF-INTEGER and INTEGER-OF-BOOLEAN are known from level 14 on (lhpdf910
/// and lhpdf911 of REUZE Developer 6.0d; HRLHLHPDF910, HRLHLHPDF911), and for level 13 no book tells (docs/evidence/micro-focus.md,
/// mf-functions-13-15). Object
/// COBOL 4.1 (10) has those but
/// YEAR-TO-YYYY, DATE-TO-YYYYMMDD and DAY-TO-YYYYDDD. Microsoft COBOL 4.5 (level 7) and 5.0 (8)
/// have the 42 of the 1989 Addendum (README.DOC of 4.5, "Intrinsic Functions"; the topic
/// "Intrinsic Functions" of cobol1.hlp of 5.0), and FUNCTION is new with MF(7) (CBL-CMPT.DOC of
/// 4.5), so level 6 has none. Level 9 (COBOL 3.1) has the 42 too: the Language Reference which HP
/// reprinted for MPE/iX 5.0, of level 10 (MF(10), p. 81; TYPEDEF, p. 33), has them and no other
/// (pp. 47 to 49 of BB243390047.15064 on 3kranger.com). CONCATENATE is in none of them.
#[test]
fn functions_of_levels_of_micro_focus() {
    let at = |version: &str, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC S9(8).\n\
             PROCEDURE DIVISION.\n{procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus))).clone();
        rules.syntax = Some(version.to_string());
        lowered_with(&source, rules.into())
    };
    let runs = |version: &str, procedure: &str, expected: &str| {
        let mut out = Vec::new();
        run(&at(version, procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{version}: {procedure}");
    };
    let refused = |version: &str, procedure: &str, expected: &str| {
        let errors = at(version, procedure).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{version}: {errors:?}");
    };
    let trim = "DISPLAY '[' FUNCTION TRIM(' ab ') ']'.";
    refused("MF:LEVEL-20", trim, "not supported: FUNCTION TRIM, which Micro Focus level 20 does not have, as a function of the user");
    runs("MF:LEVEL-21", trim, "[ab]\n");
    runs("MF", trim, "[ab]\n");
    let combined = "COMPUTE N = FUNCTION COMBINED-DATETIME(1 1) * 100000 DISPLAY N.";
    refused("MF:LEVEL-21", combined, "FUNCTION COMBINED-DATETIME, which Micro Focus level 21 does not have");
    runs("MF:LEVEL-22", combined, "+00100001\n");
    runs("MF:LEVEL-24", combined, "+00100001\n");
    runs("MF:LEVEL-24", trim, "[ab]\n");
    refused("MF:LEVEL-24", "DISPLAY FUNCTION CONCATENATE('a' 'b').", "FUNCTION CONCATENATE, which Micro Focus level 24 does not have");
    refused("MF:LEVEL-17", "DISPLAY FUNCTION ULENGTH('ab').", "FUNCTION ULENGTH, which Micro Focus level 17 does not have");
    refused("MF:VC-2.2-U1", "DISPLAY FUNCTION UVALID('ab').", "FUNCTION UVALID, which Micro Focus VC-2.2-U1 does not have");
    for level in ["MF:LEVEL-18", "MF:VC-2.2-U2", "MF:LEVEL-19", "MF:LEVEL-20", "MF"] {
        for name in ["ULENGTH", "UPOS", "USUBSTR", "USUPPLEMENTARY", "UVALID", "UWIDTH"] {
            let errors = at(level, &format!("DISPLAY FUNCTION {name}('ab').")).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains("GUID-B1074B5A") && e.contains("not executed yet")), "{level}: {errors:?}");
            assert!(!errors.iter().any(|e| e.contains("does not have")), "{level}: {errors:?}");
        }
    }
    runs("MF:LEVEL-11", "COMPUTE N = FUNCTION FRACTION-PART(2.5) * 10 DISPLAY N.", "+00000005\n");
    refused("MF:LEVEL-10", trim, "not supported: FUNCTION TRIM, which Micro Focus level 10 does not have, as a function of the user");
    runs("MF:LEVEL-10", "COMPUTE N = FUNCTION FRACTION-PART(2.5) * 10 DISPLAY N.", "+00000005\n");
    refused("MF:LEVEL-10", "COMPUTE N = FUNCTION YEAR-TO-YYYY(99).", "FUNCTION YEAR-TO-YYYY, which Micro Focus level 10 does not have");
    runs("MF:LEVEL-11", "COMPUTE N = FUNCTION YEAR-TO-YYYY(99 50 2000) DISPLAY N.", "+00001999\n");
    // Levels 13 to 15: the 56 of levels 12 and 16 run, and no later one is there (STF-370, 373, 374).
    for level in ["MF:LEVEL-13", "MF:LEVEL-14", "MF:LEVEL-15"] {
        runs(level, "COMPUTE N = FUNCTION YEAR-TO-YYYY(99 50 2000) DISPLAY N.", "+00001999\n");
        runs(level, "COMPUTE N = FUNCTION FRACTION-PART(2.5) * 10 DISPLAY N.", "+00000005\n");
        let of = format!("which Micro Focus level {} does not have", level.strip_prefix("MF:LEVEL-").unwrap());
        for (name, procedure) in [
            ("TRIM", trim),
            ("COMBINED-DATETIME", combined),
            ("ULENGTH", "DISPLAY FUNCTION ULENGTH('ab')."),
            ("NUMVAL-F", "COMPUTE N = FUNCTION NUMVAL-F('1')."),
            ("BIT-OF", "DISPLAY FUNCTION BIT-OF('a')."),
            ("UUID4", "DISPLAY FUNCTION UUID4."),
        ] {
            refused(level, procedure, &format!("FUNCTION {name}, {of}"));
        }
    }
    // The two boolean functions: from level 14 on they are there (STF-371, 372), not in level 12 (STF-376), and for level 13 no
    // book tells (STF-375).
    for (short, procedure, expected) in [
        ("BOOLEAN-OF-INTEGER", "DISPLAY FUNCTION BOOLEAN-OF-INTEGER(5 8).", "00000101\n"),
        ("INTEGER-OF-BOOLEAN", "COMPUTE N = FUNCTION INTEGER-OF-BOOLEAN(FUNCTION BOOLEAN-OF-INTEGER(5 8)) DISPLAY N.", "+00000005\n"),
    ] {
        for level in ["MF:LEVEL-14", "MF:LEVEL-15", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:LEVEL-20", "MF:LEVEL-21", "MF"] {
            runs(level, procedure, expected);
        }
        refused("MF:LEVEL-13", procedure, &format!("FUNCTION {short}, as whether Micro Focus level 13 has it is not known"));
        refused("MF:LEVEL-12", procedure, &format!("FUNCTION {short}, which Micro Focus level 12 does not have"));
        refused("MF:NE-5.1", procedure, &format!("FUNCTION {short}, which Micro Focus NE-5.1 does not have"));
    }
    refused("MF:LEVEL-15", "DISPLAY FUNCTION CONCATENATE('a' 'b').", "FUNCTION CONCATENATE, which Micro Focus level 15 does not have");
    runs("MF:NE-5.1", "COMPUTE N = FUNCTION YEAR-TO-YYYY(99 50 2000) DISPLAY N.", "+00001999\n");
    refused("MF:NE-5.1", trim, "FUNCTION TRIM, which Micro Focus NE-5.1 does not have");
    refused("MF:LEVEL-12", "DISPLAY FUNCTION ULENGTH('ab').", "FUNCTION ULENGTH, which Micro Focus level 12 does not have");
    runs("MF:VC-2.1", "COMPUTE N = FUNCTION YEAR-TO-YYYY(99 50 2000) DISPLAY N.", "+00001999\n");
    runs("MF:VC-2.2-U1", "COMPUTE N = FUNCTION FRACTION-PART(2.5) * 10 DISPLAY N.", "+00000005\n");
    refused("MF:VC-2.3", trim, "FUNCTION TRIM, which Micro Focus VC-2.3 does not have");
    refused("MF:LEVEL-9", trim, "not supported: FUNCTION TRIM, which Micro Focus level 9 does not have, as a function of the user");
    runs("MF:LEVEL-9", "DISPLAY FUNCTION UPPER-CASE('ab').", "AB\n");
    runs("MF:LEVEL-9", "COMPUTE N = FUNCTION ORD-MAX(1 5 3) DISPLAY N.", "+00000002\n");
    refused("MF:LEVEL-9", "COMPUTE N = FUNCTION ABS(-1).", "FUNCTION ABS, which Micro Focus level 9 does not have");
    refused("MF:LEVEL-9", "COMPUTE N = FUNCTION PI.", "FUNCTION PI, which Micro Focus level 9 does not have");
    refused("MF:LEVEL-9", "DISPLAY FUNCTION NATIONAL-OF('ab').", "FUNCTION NATIONAL-OF, which Micro Focus level 9 does not have");
    runs("MF:LEVEL-8", "DISPLAY FUNCTION UPPER-CASE('ab').", "AB\n");
    runs("MF:LEVEL-7", "COMPUTE N = FUNCTION MOD(11 4) DISPLAY N.", "+00000003\n");
    refused("MF:LEVEL-8", "COMPUTE N = FUNCTION FRACTION-PART(2.5).", "FUNCTION FRACTION-PART, which Micro Focus level 8 does not have");
    refused("MF:LEVEL-7", "COMPUTE N = FUNCTION PI.", "FUNCTION PI, which Micro Focus level 7 does not have");
    refused("MF:LEVEL-6", "COMPUTE N = FUNCTION MOD(11 4).", "FUNCTION MOD, which Micro Focus level 6 does not have");
    refused("MF", "DISPLAY FUNCTION CONCATENATE('a' 'b').", "FUNCTION CONCATENATE, which Micro Focus does not have");
}

/// The functions of the other dialects, by their manuals (see `functions_of` of cobaltite-ir):
/// COBOL 85 with the amendment of 1989 has 42 (OF_1989), COBOL 2002 adds 34 (Annex D, item 77, of
/// the FCD of 2001) and 2014 eleven, TRIM among them (Annex D.2 of CD 1.2 of 2009); of 2023 only the
/// contents are here, so a name which 2014 does not have is not known; a refusal names the draft it
/// rests on, as the published standards are not here. GnuCOBOL 3.2 has those of
/// Appendix C of its manual (pp. 66 to 68), CONCATENATE among them. ACUCOBOL-GT has ABS, also as
/// ABSOLUTE-VALUE, and TRIM since 10.2 (Appendix F of extend 11.0), also with the character to trim, but not PI. RM/COBOL 12 has none
/// (Appendix A, p. 445, of its Language Reference). ILE COBOL 7.3 has TRIM (p. 515 of SC09-2539-09)
/// but not ABS. NonStop COBOL has the 42 and TEST-NUMVAL (p. 738 of 862332-003), but not TRIM.
/// NetCOBOL V10.2 to V12.2 has the 42 and STORED-CHAR-LENGTH (6.6.44), but not ABS or TRIM. Of
/// COBOL2002 of Hitachi only the functions which 拡張仕様編 and 使用の手引 name are known, as MOD (21.10.2, p.
/// 415 of 3021-3-605-60) and UPPER-CASE (21.8.1 of 3021-3-602-40), not ORD-MAX.
#[test]
fn functions_of_other_dialects() {
    let at = |syntax: &str, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC S9(8).\n\
             PROCEDURE DIVISION.\n{procedure}\n"
        );
        let mut rules = (*readable(cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus))).clone();
        rules.syntax = Some(syntax.to_string());
        lowered_with(&source, rules.into())
    };
    let runs = |syntax: &str, procedure: &str, expected: &str| {
        let mut out = Vec::new();
        run(&at(syntax, procedure).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{syntax}: {procedure}");
    };
    let refused = |syntax: &str, procedure: &str, expected: &str| {
        let errors = at(syntax, procedure).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{syntax}: {errors:?}");
    };
    let modulo = "COMPUTE N = FUNCTION MOD(11 4) DISPLAY N.";
    let abs = "COMPUTE N = FUNCTION ABS(-3) DISPLAY N.";
    let trim = "DISPLAY '[' FUNCTION TRIM(' ab ') ']'.";
    runs("ISO:1985", modulo, "+00000003\n");
    refused("ISO:1985", abs, "FUNCTION ABS, which ISO COBOL 1985 does not have");
    runs("ISO:2002", abs, "+00000003\n");
    refused("ISO:2002", trim, "not supported: FUNCTION TRIM, which ISO COBOL 2002 does not have, as a function of the user");
    runs("ISO:2014", trim, "[ab]\n");
    // A refusal names the text it rests on: the amendment of 1989 as FIPS PUB 21-3 (sections 2.5 to 2.46),
    // and the drafts of 2002 and 2014 (SC22 N4561, clause 15), as those published standards are not here.
    refused("ISO:1985", abs, "ISO COBOL 1985 does not have; by ANSI X3.23a-1989, the intrinsic function module, as FIPS PUB 21-3");
    refused("ISO:2002", trim, "as a function of the user; by its Final Committee Draft (2001), a draft");
    refused("ISO:2014", "DISPLAY FUNCTION CONCATENATE('a' 'b').", "FUNCTION CONCATENATE, which ISO COBOL 2014 does not have, as a function of the user; by its Final Committee Draft 1.0 (2010, SC22 N4561), a draft");
    runs("ISO:2023", trim, "[ab]\n");
    refused("ISO:2023", "DISPLAY FUNCTION CONCATENATE('a' 'b').", "FUNCTION CONCATENATE, which is not among the functions known of ISO COBOL 2023, as only the contents");
    runs("GC", "DISPLAY FUNCTION CONCATENATE('a' 'b').", "ab\n");
    runs("ACU", abs, "+00000003\n");
    runs("ACU", trim, "[ab]\n");
    // Its TRIM takes a second argument, of which only the first character is trimmed, at the start and at the end
    // (the TRIM Function, Appendix F of extend 11.0); the others have none. It has no LEADING or TRAILING.
    runs("ACU", "DISPLAY '[' FUNCTION TRIM('**a*b** ' '*-') ']' '[' FUNCTION TRIM('xxx' 'x') ']'.", "[a*b** ][]\n");
    runs("ACU", "DISPLAY '[' FUNCTION TRIM('*a*' '*') ']' '[' FUNCTION TRIM(' a ' ' ') ']'.", "[a][a]\n");
    refused("ACU", "DISPLAY FUNCTION TRIM(' ab ' LEADING).", "FUNCTION TRIM of ACUCOBOL-GT has no LEADING or TRAILING");
    refused("ISO:2014", "DISPLAY FUNCTION TRIM('*a*' '*').", "TRIM needs 1 arguments");
    refused("GC", "DISPLAY FUNCTION TRIM('*a*' '*').", "TRIM needs 1 arguments");
    refused("ACU", "COMPUTE N = FUNCTION PI.", "FUNCTION PI, which ACUCOBOL-GT does not have");
    refused("RM", modulo, "FUNCTION MOD, which RM/COBOL does not have");
    runs("ILE", trim, "[ab]\n");
    refused("ILE", abs, "FUNCTION ABS, which ILE COBOL does not have");
    runs("TANDEM", modulo, "+00000003\n");
    refused("TANDEM", trim, "FUNCTION TRIM, which NonStop COBOL does not have");
    runs("FUJITSU:12", modulo, "+00000003\n");
    refused("FUJITSU:12", trim, "FUNCTION TRIM, which NetCOBOL 12 does not have");
    refused("FUJITSU", abs, "FUNCTION ABS, which NetCOBOL does not have");
    runs("HITACHI", modulo, "+00000003\n");
    runs("HITACHI", "DISPLAY FUNCTION UPPER-CASE('ab').", "AB\n");
    refused("HITACHI", "COMPUTE N = FUNCTION ORD-MAX(1 5 3).", "FUNCTION ORD-MAX, which is not among the functions known of COBOL2002 of Hitachi");
    // Neither does 3021-3-602-50, nor 3021-3-603-40, 3021-3-601-60 or 3021-3-606-50 on itpfdoc (2026-12-18).
    refused("HITACHI", "COMPUTE N = FUNCTION ORD-MIN(1 5 3).", "FUNCTION ORD-MIN, which is not among the functions known of COBOL2002 of Hitachi");
    refused("HITACHI", abs, "FUNCTION ABS, which is not among the functions known of COBOL2002 of Hitachi, as its standard functions");
}

/// COPY RESOURCE of ACUCOBOL-GT puts a resource such as a bitmap into the object file and no text into
/// the program (format 2 of COPY, p. 2-15 of the Reference Manual of 8.1.3; syntax rule 9, p. 2-17):
/// the program runs as without it.
#[test]
fn copy_resource_of_acucobol() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nCOPY RESOURCE \"PIC1.BMP\".\nDISPLAY 'Y'.\n";
    let mut rules = (*readable(cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus))).clone();
    rules.syntax = Some("ACU".to_string());
    let mut out = Vec::new();
    run(&lowered_with(source, rules.into()).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "Y\n");
}

/// Statements of ACUCOBOL-GT which are parsed but not run, by the page of its Reference Manual 8.1.3:
/// threads, the programs of CANCEL ALL, the sort of CANCEL SORT, the locks of UNLOCK ALL, the
/// runtime settings of SET, and transactions.
#[test]
fn statements_of_acucobol_which_are_not_run() {
    let mut rules = (*readable(cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus))).clone();
    rules.syntax = Some("ACU".to_string());
    let rules: std::sync::Arc<_> = rules.into();
    for (procedure, page) in [
        ("CANCEL ALL.", "6-118, format 2"),
        ("CANCEL SORT.", "6-118, format 3"),
        ("CALL IN THREAD \"SUB1\".", "6-109"),
        ("PERFORM IN THREAD P2.", "6-293"),
        ("LOCK THREAD.", "6-256"),
        ("STOP THREAD.", "6-354, format 3"),
        ("WAIT FOR LAST THREAD.", "6-382"),
        ("UNLOCK ALL.", "6-363, format 2"),
        ("ROLLBACK TRANSACTION.", "6-313"),
        ("SET FILE-PREFIX TO \"/tmp\".", "6-328, format 5"),
        ("SET CONFIGURATION \"A\" TO \"1\".", "6-328, format 6"),
        ("SET EXCEPTION VALUE 1 TO UNDO.", "6-328, format 13"),
    ] {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP1.\n{procedure}\nSTOP RUN.\nP2.\nDISPLAY 'X'.\n");
        let errors = lowered_with(&source, rules.clone()).map(drop).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("not supported")), "`{procedure}` (p. {page}): {errors:?}");
    }
    // The clauses of files, each after SELECT F, and the I-O-CONTROL paragraph.
    for (select, control, page) in [
        ("ASSIGN TO \"F1\" WITH COMPRESSION", "", "4-25, format 3"),
        ("ASSIGN TO \"F1\" COMPRESSION CONTROL VALUE IS 50", "", "4-25, format 3"),
        ("ASSIGN TO \"F1\" ORGANIZATION RELATIVE ACCESS RANDOM KEY IS RK", "", "4-24, format 2"),
        ("ASSIGN TO SORT \"F1\"", "", "4-26, format 4; syntax rule 2 on p. 4-27"),
        ("ASSIGN TO \"F1\"", "I-O-CONTROL. APPLY PRINT-CONTROL ON F.", "4-34"),
        ("ASSIGN TO \"F1\"", "I-O-CONTROL. APPLY LOCK-HOLDING ON F.", "4-34"),
    ] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F {select}.\n{control}\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\n\
             WORKING-STORAGE SECTION.\n01 RK PIC 9(4).\nPROCEDURE DIVISION.\nOPEN INPUT F.\nCLOSE F.\nSTOP RUN.\n"
        );
        let errors = lowered_with(&source, rules.clone()).map(drop).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("not supported")), "`{select} {control}` (p. {page}): {errors:?}");
    }
}

/// COMP-0 with MS by the level of Micro Focus: up to four digits S9(4) COMP and above five DISPLAY at
/// all levels; five digits DISPLAY from level 19 on and without a level (HRLHLHDMSO01U906 of Visual
/// COBOL 3.0 to 11.0), refused below it, as the books of level 12 do not agree.
#[test]
fn comp_0_by_the_level_of_micro_focus() {
    let at = |version: &str| {
        let source = "$SET MS\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                      01 A PIC 9(4) COMP-0.\n01 B PIC 9(5) COMP-0.\n01 C PIC 9(6) COMP-0.\n\
                      PROCEDURE DIVISION.\nDISPLAY LENGTH OF A ' ' LENGTH OF B ' ' LENGTH OF C.\n";
        let mut rules = (*readable(cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus))).clone();
        rules.syntax = Some(version.to_string());
        lowered_with(source, rules.into())
    };
    for version in ["MF", "MF:LEVEL-19", "MF:LEVEL-24"] {
        let mut out = Vec::new();
        run(&at(version).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "000000002 000000005 000000006\n", "{version}");
    }
    for version in ["MF:LEVEL-12", "MF:LEVEL-16", "MF:LEVEL-18"] {
        let errors = at(version).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("COMP-0 of five digits with MS at level") && e.contains("atamso")), "{version}: {errors:?}");
    }
}

#[test]
fn functions_of_dates_and_parts() {
    let data = "01 N PIC S9(8).\n01 M PIC S9(5)V99.\n01 X PIC X(21).";
    let whole = |e: &str, expected: &str| check(data, &format!("COMPUTE N = {e} DISPLAY N."), &format!("{expected}\n"));
    whole("FUNCTION YEAR-TO-YYYY(51, 50, 2000)", "+00001951");
    whole("FUNCTION DATE-TO-YYYYMMDD(851003, 120, 2002)", "+20851003");
    whole("FUNCTION DAY-TO-YYYYDDD(85276, -20, 2002)", "+01885276");
    whole("FUNCTION TEST-DATE-YYYYMMDD(20231301) * 10 + FUNCTION TEST-DAY-YYYYDDD(2023366)", "+00000022");
    check_gnucobol(data, "COMPUTE M = FUNCTION FRACTION-PART(-3.75) + FUNCTION SIGN(-3.75) DISPLAY M.", "-00001.75\n");
    fails(data, "COMPUTE N = FUNCTION YEAR-TO-YYYY(100).", "100 is not a valid argument of the function");
    // This year is 2024, and the program was compiled just before it started.
    let now = "COMPUTE N = FUNCTION YEAR-TO-YYYY(74) DISPLAY N COMPUTE N = FUNCTION YEAR-TO-YYYY(75) DISPLAY N\n\
               MOVE FUNCTION WHEN-COMPILED TO X DISPLAY X.";
    assert_eq!(run_with(data, now, b"").unwrap(), "+00002074\n+00001975\n2024022913050907+0100\n");
}

/// IBM computes the whole expression in floating point if such a function is
/// in it, and rounds the result: see "Fixed-point contrasted with
/// floating-point arithmetic" in the Enterprise COBOL Programming Guide.
/// There was no such compiler to compare with.
#[test]
fn floating_point() {
    let data = "01 N PIC S9(5)V99.\n01 I PIC 9(4) VALUE 10.\n01 A PIC 9(18) VALUE 999999999999999999.\n01 Z PIC 9 VALUE 0.\n\
                01 LOAN PIC 9(9)V99 VALUE 15000.\n01 INTEREST PIC 9(9)V99 VALUE .12.";
    let is = |e: &str, expected: &str| check(data, &format!("COMPUTE N = {e} DISPLAY N."), &format!("{expected}\n"));
    is("FUNCTION SQRT(2) * FUNCTION SQRT(2)", "+00002.00");
    // Rounded, also without ROUNDED. And 1 / 3 has all its digits.
    is("FUNCTION SQRT(3)", "+00001.73");
    is("FUNCTION EXP(1)", "+00002.72");
    is("1 / 3 * FUNCTION SQRT(90000)", "+00100.00");
    is("FUNCTION SQRT(1 / 4)", "+00000.50");
    is("A * A * FUNCTION SQRT(4) / A / A", "+00002.00");
    // An example in the same manual.
    is("LOAN * FUNCTION ANNUITY((INTEREST / 12) 36)", "+00498.21");
    is("FUNCTION PRESENT-VALUE(.1 100 200 300)", "+00481.59");
    is("FUNCTION MEAN(1 2 4) + FUNCTION MEDIAN(1 2 4 7)", "+00005.33");
    // One with an integer as its result is computed on its own.
    is("FUNCTION INTEGER(FUNCTION SQRT(I)) / 2", "+00001.50");
    is("FUNCTION MAX(FUNCTION SQRT(I) 3)", "+00003.16");
    check(data, "MOVE FUNCTION LOG10(I) TO N DISPLAY N ADD FUNCTION PI TO N DISPLAY N.", "+00001.00\n+00004.14\n");
    check(data, "IF FUNCTION SQRT(16) = 4 AND 4 < FUNCTION SQRT(I + 7) DISPLAY 'Y' ELSE DISPLAY 'N'.", "Y\n");
    check(data, "COMPUTE N = FUNCTION SQRT(4) / Z ON SIZE ERROR DISPLAY 'SE' END-COMPUTE.", "SE\n");
    fails(data, "COMPUTE N = FUNCTION SQRT(Z - 1.5).", "-1.5 is not a valid argument of the function");
    fails(data, "COMPUTE N = FUNCTION LOG(Z).", "0 is not a valid argument of the function");
    refused(data, "COMPUTE N = FUNCTION MOD(FUNCTION SQRT(I), 2).", "MOD needs integers");
}

/// COMP-1 and COMP-2 of the mainframe, as its manuals say. The bytes are from
/// the definition of their format.
#[test]
fn hexadecimal_floats() {
    let data = "01 F COMP-1.\n01 D COMP-2.\n01 B REDEFINES D PIC X(8).\n01 E COMP-2 VALUE -1.25E-2.\n01 N PIC S9(5)V9(4).\n\
                01 L PIC V9(12).\n01 I PIC 99.\n01 Z PIC -9.99.\n01 T. 02 TF COMP-1 VALUE ZERO. 02 TD COMP-2.";
    let is = |procedure: &str, expected: &str| check(data, procedure, &format!("{expected}\n"));
    is("MOVE 1 TO D IF B = X'4110000000000000' DISPLAY 'Y'.", "Y");
    is("MOVE 0.1 TO D IF B = X'401999999999999A' DISPLAY 'Y'.", "Y");
    is("MOVE 0.1 TO F D DISPLAY F '/' D '/' E.", " .10000002E 00/ .10000000000000001E 00/-.12500000000000000E-01");
    is("MOVE 1.5E3 TO F MOVE F TO N I Z DISPLAY N I MOVE -1.256E0 TO D MOVE D TO Z DISPLAY Z.", "+01500.000000\n-1.26");
    // 9 digits of a short one, and 18 of a long one.
    is("MOVE 0.1 TO F MOVE F TO L DISPLAY L COMPUTE D = 1 / 3 MOVE D TO L DISPLAY L.", ".100000024000\n.333333333333");
    // It is rounded in any case, also without ROUNDED.
    is("COMPUTE D = 2 / 3 COMPUTE N = D DISPLAY N COMPUTE D ROUNDED = D * 3 DISPLAY D.", "+00000.6667\n .20000000000000000E 01");
    is("MOVE 5 TO F D ADD 0.5 TO F D SUBTRACT 1 FROM D MULTIPLY 2 BY D DIVIDE 4 INTO F DISPLAY F D.", " .13750000E 01 .90000000000000000E 01");
    // Three times .1 is a little more than .3, as .1 is a little too large.
    is("PERFORM VARYING D FROM 0 BY 0.1 UNTIL D > 0.3 MOVE D TO N DISPLAY N END-PERFORM.", "+00000.0000\n+00000.1000\n+00000.2000");
    is("MOVE 0.1 TO F D IF F = D OR F = 0.1 OR D NOT = .1E0 DISPLAY 'Y' ELSE DISPLAY 'N'.", "N");
    is("COMPUTE I = 3.0E0 * 2.5 DISPLAY I IF 1.5E1 = 15 DISPLAY 'Y'.", "08\nY");
    is("COMPUTE D = FUNCTION SQRT(2) DISPLAY D INITIALIZE T DISPLAY TF TD.", " .14142135623730951E 01\n .00000000E 00 .00000000000000000E 00");
    is("MOVE 2.5 TO D COMPUTE N = FUNCTION MAX(D 1) DISPLAY N COMPUTE N = FUNCTION INTEGER(D) + FUNCTION SUM(D -1) DISPLAY N.", "+00002.5000\n+00003.5000");
    is("MOVE 7.0E75 TO D COMPUTE D = D * D ON SIZE ERROR DISPLAY 'SE' END-COMPUTE COMPUTE D = 1 / D / D DISPLAY D.", "SE\n .00000000000000000E 00");
    // Much too small, and much too large.
    let tiny = "MOVE -1.0E20 TO D COMPUTE E = FUNCTION EXP(D) DISPLAY E COMPUTE E = FUNCTION EXP10(D) DISPLAY E COMPUTE E = 1.0E20 ** D DISPLAY E
        COMPUTE D = - D COMPUTE E = FUNCTION EXP(D) ON SIZE ERROR DISPLAY 'SE'.";
    is(tiny, " .00000000000000000E 00\n .00000000000000000E 00\n .00000000000000000E 00\nSE");
}

/// What is too large for floating point is told so, and not as a number with
/// too many digits. It is a size error as well.
#[test]
fn too_large_for_hexadecimal_floats() {
    let data = "01 X COMP-2 VALUE 7.0E75.\n01 S COMP-2 VALUE 1.0E-70.\n01 D COMP-2.\n01 A PIC 9(5).\n01 I PIC 99 VALUE 99.";
    for e in ["X + X", "X * X", "X / S", "X ** 2", "X ** X", "FUNCTION EXP(X)", "FUNCTION EXP(200.0E0)", "FUNCTION EXP10(X)"] {
        for to in ["D", "A"] {
            fails(data, &format!("COMPUTE {to} = {e}."), "a number is too large for COMP-1 or COMP-2");
            check(data, &format!("COMPUTE {to} = {e} ON SIZE ERROR DISPLAY 'SE'."), "SE\n");
        }
    }
    // In fixed point it is the digits.
    fails(data, "COMPUTE A = I ** 30.", "an intermediate result has too many digits");
}

#[test]
fn what_hexadecimal_floats_cannot_do() {
    refused("01 D COMP-2 VALUE 1.", "DISPLAY D.", "COMP-1 and COMP-2 need a floating-point literal");
    refused("01 N PIC 9 VALUE 1.0E0.", "DISPLAY N.", "only COMP-1 and COMP-2 can have a floating-point literal");
    let data = "01 D COMP-2.\n01 N PIC 9.";
    refused(data, "MOVE 1.0E76 TO D.", "has to be from .54E-78 to .72E+76");
    refused(data, "MOVE 1.00000000000000001E0 TO D.", "has 16 digits");
    refused(data, "DISPLAY 1.0E0.", "not supported: DISPLAY of a floating-point literal");
    refused(data, "DIVIDE D BY 3 GIVING N REMAINDER N.", "not supported: REMAINDER in floating point");
    refused(data, "COMPUTE N = FUNCTION MOD(D 2).", "MOD needs integers");
    refused(data, "DISPLAY FUNCTION MAX(1 2).", "not supported: DISPLAY of a function which gives a number, for IBM");
}

#[test]
fn random() {
    let data = "01 A PIC V9(9).\n01 B PIC V9(9).\n01 I PIC 9(3).";
    let same = "COMPUTE A = FUNCTION RANDOM(7) COMPUTE B = FUNCTION RANDOM IF A = B DISPLAY 'SAME' END-IF\n\
                COMPUTE B = FUNCTION RANDOM(7) IF A = B DISPLAY 'AGAIN'.";
    check(data, same, "AGAIN\n");
    check(data, "COMPUTE A = FUNCTION RANDOM COMPUTE B = FUNCTION RANDOM(0) IF A = B DISPLAY 'ZERO'.", "ZERO\n");
    fails(data, "COMPUTE A = FUNCTION RANDOM(-1).", "-1 is not a valid argument of the function");
}

#[test]
fn accept() {
    let data = "01 D PIC X(21).\n01 N PIC 9(8).\n01 A PIC X(4).\n01 B PIC 9(3).";
    let lines = "ACCEPT A ACCEPT B FROM SYSIN DISPLAY '[' A '][' B(1:3) ']'.";
    assert_eq!(run_with(data, lines, b"abcdef\r\n12\n").unwrap(), "[abcd][12 ]\n");
    assert_eq!(run_with(data, lines, b"abc").unwrap_err(), "there is nothing more to ACCEPT");
    let dates = "ACCEPT N FROM DATE DISPLAY N ACCEPT N FROM DATE YYYYMMDD DISPLAY N ACCEPT N FROM DAY DISPLAY N\n\
                 ACCEPT N FROM DAY YYYYDDD DISPLAY N ACCEPT N FROM TIME DISPLAY N ACCEPT A FROM DAY-OF-WEEK DISPLAY A\n\
                 MOVE FUNCTION CURRENT-DATE TO D DISPLAY D DISPLAY FUNCTION CURRENT-DATE(1:4).";
    let expected = "00240229\n20240229\n00024060\n02024060\n13050907\n4   \n2024022913050907+0100\n2024\n";
    assert_eq!(run_with(data, dates, b"").unwrap(), expected);
    refused(data, "ACCEPT A FROM ENVIRONMENT 'X'.", "ACCEPT A FROM ENVIRONMENT");
}

#[test]
fn variable_tables() {
    let data = "01 C PIC 9 VALUE 2.\n01 T.\n 02 E PIC X OCCURS 1 TO 5 DEPENDING ON C.\n01 U.\n 02 N PIC 9.\n 02 F PIC X(2) OCCURS 0 TO 4 DEPENDING ON N.\n\
                01 Z PIC X(9).";
    // Only the occurrences which there are get something.
    let outside = "MOVE 5 TO C MOVE 'abcde' TO T MOVE 2 TO C DISPLAY T MOVE 'XYZW' TO T MOVE 5 TO C DISPLAY T\n\
                   MOVE 3 TO C MOVE SPACES TO T MOVE 4 TO C DISPLAY '[' T '][' T(3:) ']'.";
    check(data, outside, "ab\nXYcde\n[   d][ d]\n");
    // INITIALIZE is not for a "variable-length item", a group with the table in it (Enterprise COBOL 6.4 Language Reference, p. 351,
    // and its glossary, p. 843), wherever the number is; it is for an occurrence.
    for group in ["T", "U"] {
        refused(data, &format!("INITIALIZE {group}."), &format!("INITIALIZE cannot be used for {group}, a group with an OCCURS DEPENDING ON (Enterprise COBOL"));
    }
    check(data, "MOVE 3 TO C MOVE 'abc' TO T INITIALIZE E(2) DISPLAY T.", "a c\n");
    check_gnucobol(data, "MOVE 5 TO C MOVE 'abcde' TO T MOVE 3 TO C INITIALIZE T MOVE 4 TO C DISPLAY '[' T ']'.", "[   d]\n");
    // There are all if the number is in the group. With -std=ibm cobc takes as
    // many as there were, but that is not what the manual of IBM says.
    check(data, "MOVE 1 TO N MOVE '2aabbccdd' TO U DISPLAY U MOVE U TO Z MOVE 4 TO N DISPLAY U Z.", "2aabb\n4aabbccdd2aabb    \n");
    check(data, "MOVE 3 TO N COMPUTE C = FUNCTION LENGTH(U) DISPLAY C MOVE 'xx' TO F(4) DISPLAY F(4).", "7\nxx\n");
    fails(data, "MOVE 9 TO N DISPLAY U.", "the number of occurrences in U is 9, and has to be from 0 to 4");
    fails(data, "MOVE 6 TO C DISPLAY E(C).", "a subscript of E is 6, and has to be from 1 to 5");
    // "The behavior is undefined if the value of the object is outside of the range" (Enterprise COBOL 6.4 Language Reference, p. 205).
    fails_at_first_count(data, "MOVE 0 TO C DISPLAY T.", "the number of occurrences in T is 0, and has to be from 1 to 5");
    check(data, "MOVE 0 TO N DISPLAY U '|'.", "0|\n");
    check_gnucobol(data, "MOVE 0 TO C DISPLAY T '|'.", "|\n");
}

/// By the manual of IBM, items after a table with OCCURS DEPENDING ON follow the last
/// occurrence which there is, and occurrences are as long as what is in them.
#[test]
fn items_after_variable_tables() {
    let data = "01 G.\n 02 N PIC 9.\n 02 M PIC 9.\n 02 T PIC X(2) OCCURS 1 TO 3 DEPENDING ON N.\n 02 E PIC X(3).\n\
                02 R OCCURS 2 INDEXED BY X.\n 03 H PIC X.\n 03 U PIC X OCCURS 1 TO 3 DEPENDING ON M.\n\
                02 Z PIC XX.\n 02 Z2 REDEFINES Z.\n 03 Z3 PIC 9 OCCURS 2.\n 88 FIVE VALUE 5.\n01 C PIC 99.\n01 W PIC X(20).";
    let fill = "MOVE '22aabbEEEhuviwx45' TO G";
    let shown = "DISPLAY G '|' E '|' R(1) '|' R(2) '|' H(2) U(2 M) '|' Z '|' G(3:2) G(15:) '|'";
    check(data, &format!("{fill} {shown} IF FIVE(2) DISPLAY 'FIVE' Z3(1)."), "22aabbEEEhuviwx45|EEE|huv|iwx|ix|45|aax45|\nFIVE4\n");
    check(data, &format!("{fill} MOVE 1 TO M {shown}."), "21aabbEEEhuviwx|EEE|hu|vi|vi|wx|aax|\n");
    check(data, &format!("{fill} MOVE 1 TO N {shown}."), "12aabbEEEhuviwx|bbE|EEh|uvi|ui|wx|aax|\n");
    check(data, &format!("{fill} MOVE 'xyz' TO E MOVE 'q' TO H(2) MOVE 3 TO N DISPLAY T(3) E."), "xyzhu\n");
    check(data, &format!("{fill} MOVE 1 TO M MOVE ALL '-' TO R(2) MOVE G TO W DISPLAY W '|'."), "21aabbEEEhu--wx     |\n");
    let lengths = "COMPUTE C = FUNCTION LENGTH(G) DISPLAY C COMPUTE C = FUNCTION LENGTH(R(1)) DISPLAY C";
    check(data, &format!("MOVE 1 TO N MOVE 3 TO M {lengths}."), "17\n04\n");
    check(data, &format!("{fill} SET X TO 1 SEARCH R WHEN H(X) = 'i' DISPLAY U(X 1)."), "w\n");
    fails(data, "MOVE 4 TO N MOVE 1 TO M DISPLAY E.", "the number of occurrences in E is 4, and has to be from 1 to 3");
    // A VALUE is where the item is with all occurrences.
    let values = "01 G.\n 02 N PIC 9 VALUE 2.\n 02 T PIC X OCCURS 1 TO 3 DEPENDING ON N VALUE 't'.\n 02 E PIC XX VALUE 'ef'.";
    check(values, "DISPLAY G MOVE 3 TO N DISPLAY G.", "2ttte\n3tttef\n");
    let sorted = "01 G.\n 02 N PIC 9.\n 02 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n 02 Q PIC X OCCURS 1 TO 4 DEPENDING ON N.";
    check(sorted, "MOVE '3abc312' TO G SORT Q ON ASCENDING KEY Q DISPLAY G MOVE 2 TO N DISPLAY Q(1) Q(2).", "3abc123\nc1\n");
}

/// A group with the number in it gets all it has room for, but not if something is after it.
#[test]
fn changing_groups_before_other_items() {
    let data = "01 V.\n 02 VG.\n 03 K PIC 9.\n 03 F PIC X OCCURS 1 TO 4 DEPENDING ON K.\n 02 VE PIC X(3).\n\
                01 C PIC 9.\n01 O.\n 02 P PIC X OCCURS 1 TO 4 DEPENDING ON C.\n 02 Q PIC XX.";
    check(data, "MOVE 1 TO K MOVE '4ABCDxyz' TO V DISPLAY V.", "4ABCDxyz\n");
    check(data, "MOVE '4abcdxyz' TO V MOVE 2 TO K MOVE '4ABCDE' TO VG DISPLAY V.", "4ABcdxyz\n");
    check(data, "MOVE 4 TO C MOVE 'abcdEE' TO O MOVE 2 TO C MOVE 'xxyyzz' TO O MOVE 4 TO C DISPLAY O.", "xxyyEE\n");
    let mixed = "01 C PIC 9.\n01 G.\n 02 N PIC 9.\n 02 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n 02 U PIC X OCCURS 1 TO 3 DEPENDING ON C.";
    // All occurrences of the table with its number in the group, and those by the number of the other.
    check(mixed, "MOVE 3 TO C MOVE 3 TO N MOVE '3......' TO G MOVE 2 TO C MOVE 1 TO N MOVE '3abcXYZ' TO G MOVE 3 TO C DISPLAY G.", "3abcXY.\n");
}

#[test]
fn global_items_after_variable_tables() {
    let text = "IDENTIFICATION DIVISION. PROGRAM-ID. M.\nDATA DIVISION. WORKING-STORAGE SECTION.\n\
        01 C PIC 9 GLOBAL VALUE 2.\n01 G GLOBAL. 02 R OCCURS 2. 03 E PIC X OCCURS 1 TO 3 DEPENDING ON C. 02 Z PIC X.\n\
        PROCEDURE DIVISION. MOVE 'abcdz' TO G CALL 'A' STOP RUN.\nIDENTIFICATION DIVISION. PROGRAM-ID. A.\n\
        PROCEDURE DIVISION. DISPLAY R(2) Z MOVE 1 TO C DISPLAY E(2 1) Z G.\nEND PROGRAM A.\nEND PROGRAM M.\n";
    let mut out = Vec::new();
    run(&lowered_source(text).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "cdz\nbcabc\n");
}

/// The object of OCCURS DEPENDING ON "must describe an integer" (HRLHLHPDF40F, Syntax Rules; Enterprise COBOL 6.4 Language Reference,
/// PDF p. 233); cobc 3.2: "'A' is not numeric". A group whose length depends on itself is refused where it is described, whether a
/// statement uses it or not, but in the LINKAGE SECTION, where it has no storage, only by a statement which uses it.
#[test]
fn tables_whose_number_is_a_group_with_such_a_table_hrlhlhpdf40f() {
    use cobaltite_semantics::Dialect;
    let of = |data: &str, procedure: &str| format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n");
    let refused = |what: &str, source: &str, groups: &[&str]| {
        for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol] {
            let errors = lowered_by(source, dialect).map(|_| ()).unwrap_err();
            let expected: Vec<String> = groups.iter().map(|g| format!("{g} is not an integer")).collect();
            assert!(errors.len() == expected.len() && errors.iter().zip(&expected).all(|(e, x)| e.contains(x)), "{what}: {errors:?}");
        }
    };
    refused("its own group", &of("01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.", ""), &["A"]);
    refused("a group around that", &of("01 A. 02 C. 03 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.", ""), &["A"]);
    refused("each the group of the other", &of("01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON G.\n01 G. 02 H PIC 9 OCCURS 1 TO 5 DEPENDING ON A.", ""), &["G", "A"]);
    refused("a group which depends on itself", &of("01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.\n01 G. 02 H PIC 9 OCCURS 1 TO 5 DEPENDING ON A.", ""), &["A", "A"]);
    let nested = of("01 A GLOBAL. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.", "").replace("STOP RUN.\n", "STOP RUN.\n\
        IDENTIFICATION DIVISION. PROGRAM-ID. Q.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 Z. 02 Y PIC 9 OCCURS 1 TO 5 DEPENDING ON A.\n\
        PROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM Q.\nEND PROGRAM P.\n");
    refused("in a program and in one in it", &nested, &["A", "A"]);
    // In the LINKAGE SECTION: its own group, and each the group of the other.
    let one = "LINKAGE SECTION.\n01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.";
    let two = "LINKAGE SECTION.\n01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON G.\n01 G. 02 H PIC 9 OCCURS 1 TO 5 DEPENDING ON A.";
    for data in [one, two] {
        for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol] {
            let mut out = Vec::new();
            run(&lowered_by(&of(data, "DISPLAY 'RUNS'."), dialect).unwrap(), &mut out, &mut Vec::new()).unwrap();
            assert_eq!(String::from_utf8(out).unwrap(), "RUNS\n", "{dialect:?}: {data}");
        }
    }
    let used = |data: &str, parameters: &str| of(data, "DISPLAY A.").replace("PROCEDURE DIVISION.", &format!("PROCEDURE DIVISION USING {parameters}."));
    refused("used in the LINKAGE SECTION", &used(one, "A"), &["A"]);
    refused("used in the LINKAGE SECTION, by the other", &used(two, "A G"), &["G"]);
    // No circle: the statement which uses the table is refused, and a program which does not use it runs.
    let other = "01 K PIC 9 VALUE 1.\n01 A. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON K.\n01 G. 02 H PIC 9 OCCURS 1 TO 5 DEPENDING ON A.";
    refused("a group with another such table", &of(other, "DISPLAY G."), &["A"]);
    check(other, "DISPLAY K.", "1\n");
    // The number is an item of the same group, before the table.
    check("01 A. 02 K PIC 9 VALUE 2. 02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON K VALUE 7.", "DISPLAY A.", "277\n");
}

/// The object of OCCURS DEPENDING ON "cannot be variably located" and cannot be subscripted (Enterprise COBOL 6.4 Language Reference, PDF p. 233), and
/// "must have a fixed location" (HRLHLHPDF40F): one in a table whose occurrences differ in length is refused where it is named, also if that length is by
/// itself. For ODOSLIDE: `a_number_in_the_element_of_its_table_hrlhlhpdf40f` in check_for.rs. With NOODOSLIDE of Micro Focus the occurrences are all of one length, and the name only lacks its subscript.
#[test]
fn numbers_in_a_table_of_varying_occurrences_hrlhlhpdf40f() {
    use cobaltite_semantics::Dialect;
    let of = |data: &str, procedure: &str| format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n");
    let refused = |what: &str, data: &str, procedure: &str, name: &str| {
        let source = of(data, procedure);
        for dialect in [Dialect::Ibm, Dialect::GnuCobol, Dialect::Rm] {
            let errors = lowered_by(&source, dialect).map(|_| ()).err().unwrap_or_default();
            let text = format!("{name} cannot have a number of occurrences, as it is in a table whose occurrences differ in length");
            assert!(errors.iter().any(|e| e.contains(&text)), "{what}, {dialect:?}: {errors:?}");
        }
    };
    let own = "01 G. 05 T OCCURS 3. 10 N PIC 9. 10 C PIC X OCCURS 1 TO 3 DEPENDING ON N.";
    for (what, procedure) in [("an element", "DISPLAY T(1)."), ("the group", "DISPLAY G."), ("the number", "DISPLAY N(1)."), ("the table in it", "MOVE 'A' TO C(1 1).")] {
        refused(what, own, procedure, "N");
    }
    refused("in a group of the element", "01 G. 05 T OCCURS 3. 10 U. 15 N PIC 9. 10 C PIC X OCCURS 1 TO 3 DEPENDING ON N OF T.", "DISPLAY G.", "N OF T");
    refused("the table around it varies too", "01 K PIC 9 VALUE 2.\n01 G. 05 T OCCURS 1 TO 3 DEPENDING ON K. 10 N PIC 9. 10 C PIC X OCCURS 1 TO 3 DEPENDING ON N.", "DISPLAY G.", "N");
    refused("with a subscript", "01 G. 05 T OCCURS 3. 10 N PIC 9. 10 C PIC X OCCURS 1 TO 3 DEPENDING ON N(1).", "DISPLAY T(1).", "N(1)");
    let two = "01 G. 05 T OCCURS 3. 10 N PIC 9. 10 C PIC X OCCURS 1 TO 3 DEPENDING ON M.\n01 H. 05 U OCCURS 3. 10 M PIC 9. 10 D PIC X OCCURS 1 TO 3 DEPENDING ON N.";
    refused("each in the table of the other", two, "DISPLAY T(1).", "M");
    refused("each in the table of the other, with subscripts", &two.replace("ON M", "ON M(1)").replace("ON N", "ON N(1)"), "DISPLAY T(1).", "M(1)");
    refused("in a TYPEDEF", "01 TY TYPEDEF. 02 N PIC 9. 02 C PIC X OCCURS 1 TO 3 DEPENDING ON N.\n01 G. 05 T OCCURS 3 TYPE TY.", "DISPLAY G.", "N");
    // A program which does not use the table runs, wherever it is.
    for data in [own.to_string(), format!("LINKAGE SECTION.\n{own}")] {
        let source = of(&data, "DISPLAY 'RUNS'.");
        for dialect in [Dialect::Ibm, Dialect::GnuCobol, Dialect::MicroFocus] {
            let mut out = Vec::new();
            run(&lowered_by(&source, dialect).unwrap(), &mut out, &mut Vec::new()).unwrap();
            assert_eq!(String::from_utf8(out).unwrap(), "RUNS\n", "{dialect:?}: {data}");
        }
    }
    let errors = lowered_by(&of(own, "DISPLAY G."), Dialect::MicroFocus).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("N needs 1 subscripts, not 0")), "{errors:?}");
    // In another table, whose elements are all of one length or not: no name in the clause can be subscripted, and an element of a table needs that.
    let fixed = "01 W. 05 N PIC 9 OCCURS 2.\n01 G. 05 C PIC X OCCURS 1 TO 3 DEPENDING ON N(2).";
    let varying = "01 K PIC 9 VALUE 2.\n01 W. 05 V OCCURS 2. 10 N PIC 9. 10 E PIC X OCCURS 1 TO 3 DEPENDING ON K.\n01 G. 05 C PIC X OCCURS 1 TO 3 DEPENDING ON N(1).";
    let element = |data: &str, dialect, name: &str| {
        let errors = lowered_by(&of(data, "DISPLAY G."), dialect).map(|_| ()).err().unwrap_or_default();
        assert!(errors.iter().any(|e| e.contains(&format!("{name} cannot have a number of occurrences, as it is an element of a table"))), "{dialect:?}, {data}: {errors:?}");
    };
    for dialect in [Dialect::Ibm, Dialect::GnuCobol, Dialect::Rm] {
        element(fixed, dialect, "N(2)");
        element(varying, dialect, "N(1)");
    }
    for dialect in [Dialect::Ibm, Dialect::Rm] {
        element(&fixed.replace("N(2)", "N"), dialect, "N");
    }
    // Micro Focus only asks for a fixed place, which N(2) has here.
    let mut out = Vec::new();
    run(&lowered_by(&of(fixed, "MOVE 2 TO N(2) MOVE 'abc' TO G DISPLAY G."), Dialect::MicroFocus).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "ab\n");
    // The number before the table, in the same group, has a fixed place.
    let mut out = Vec::new();
    let before = of("01 G. 05 N PIC 9 VALUE 2. 05 T OCCURS 2. 10 C PIC X OCCURS 1 TO 3 DEPENDING ON N.", "MOVE 'ab' TO T(1) MOVE 'cd' TO T(2) DISPLAY G.");
    run(&lowered_by(&before, Dialect::Ibm).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "2abcd\n");
}

#[test]
fn what_variable_tables_cannot_do() {
    let data = "01 C PIC 9.\n01 T.\n 02 N PIC 9.\n 02 R OCCURS 2.\n 03 E PIC X OCCURS 1 TO 5 DEPENDING ON C.\n 02 F PIC X.\n 02 H PIC 9 OCCURS 2.\n\
                66 A RENAMES N THRU F.\n 66 B RENAMES F.";
    refused(data, "INITIALIZE F.", "INITIALIZE cannot be used for F, whose place or length depends on an OCCURS DEPENDING ON");
    refused(data, "INITIALIZE T.", "INITIALIZE cannot be used for T");
    refused(data, "DISPLAY A.", "there is an OCCURS DEPENDING ON before or in what it renames");
    refused(data, "DISPLAY B.", "there is an OCCURS DEPENDING ON before or in what it renames");
    refused(data, "SORT R ON ASCENDING KEY R.", "an OCCURS DEPENDING ON is in another table");
    refused(data, "COMPUTE C = FUNCTION MAX(H(ALL)).", "the subscript ALL for H");
    let after = "01 G.\n 02 C PIC 9.\n 02 T PIC X OCCURS 1 TO 3 DEPENDING ON C.\n 02 N PIC 9.\n 02 U PIC X OCCURS 1 TO 3 DEPENDING ON N.";
    refused(after, "DISPLAY G.", "N cannot have a number of occurrences, as it is after an OCCURS DEPENDING ON itself");
    let own = "01 G.\n 02 T PIC X OCCURS 1 TO 3 DEPENDING ON N.\n 02 N PIC 9.";
    refused(own, "DISPLAY G.", "N cannot have a number of occurrences, as it is after an OCCURS DEPENDING ON itself");
    let aligned = "01 C PIC 9.\n01 G.\n 02 T PIC X OCCURS 1 TO 3 DEPENDING ON C.\n 02 N PIC S9(4) COMP SYNC.";
    refused(aligned, "MOVE 1 TO N.", "there are both SYNCHRONIZED and something after an OCCURS DEPENDING ON in the record");
    let redefined = "01 C PIC 9.\n01 G.\n 02 A.\n 03 T PIC X OCCURS 1 TO 3 DEPENDING ON C.\n 02 B REDEFINES A PIC X(3).\n 02 E PIC X.";
    refused(redefined, "DISPLAY E.", "there are both REDEFINES and OCCURS DEPENDING ON for an item of the record");
}

#[test]
fn files_with_items_after_variable_tables() {
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT C ASSIGN TO '@/c' STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
        FD C RECORDING MODE V.\n01 CR. 02 N PIC 9. 02 E PIC X(2) OCCURS 1 TO 4 DEPENDING ON N. 02 F PIC X(3).\n\
        WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 W. 02 WN PIC 9 VALUE 1. 02 WE PIC X(2) OCCURS 1 TO 4 DEPENDING ON WN. 02 WF PIC X(3).\n\
        PROCEDURE DIVISION.\nOPEN OUTPUT C MOVE 2 TO N MOVE '2aabbfff' TO CR WRITE CR\n\
        MOVE '1ccggg' TO W WRITE CR FROM W DISPLAY S CLOSE C\n\
        OPEN INPUT C READ C INTO W DISPLAY CR F WF READ C INTO W DISPLAY CR F WF.\n";
    check_files("variable", text, "00\n2aabbfffffffff\n1ccggggggggg\n", &[("c", b"\0\x0C\0\02aabbfff\0\x0A\0\01ccggg")]);
}

/// What is in a TYPEDEF names other items in it, and stands for its copies.
#[test]
fn tables_in_types() {
    let data = "01 TY TYPEDEF. 02 CNT PIC 9 VALUE 2. 02 EL OCCURS 1 TO 5 DEPENDING ON CNT ASCENDING KEY K. 03 K PIC X VALUE 'w'.\n\
                01 TZ TYPEDEF. 02 H PIC X. 02 I TYPE TY.\n01 A TYPE TZ.";
    check(data, "MOVE '-3cbaa' TO A DISPLAY A '.' I. SORT EL MOVE 4 TO CNT DISPLAY A.", "-3cba.3cba\n-4abca\n");
    refused(&format!("{data}\n01 B TYPE TY."), "DISPLAY A.", "CNT is ambiguous: it is in a TYPEDEF which is used more than once");
    // The number is in none of them, or the key is in the table itself.
    let data = "01 C PIC 9 VALUE 3.\n01 TY TYPEDEF. 02 EL OCCURS 1 TO 5 DEPENDING ON C ASCENDING KEY K. 03 K PIC X VALUE 'w'.\n\
                01 A TYPE TY.\n01 B TYPE TY.\n01 S SAME AS A.";
    check(data, "MOVE 'zyx' TO A B SORT EL OF B MOVE 2 TO C DISPLAY A B S.", "zyxyww\n");
    // It is in the type, but the table is not.
    let data = "01 TY TYPEDEF. 02 CNT PIC 9 VALUE 3.\n01 A. 02 H TYPE TY. 02 E PIC X OCCURS 1 TO 5 DEPENDING ON CNT VALUE 'q'.";
    check(data, "DISPLAY A MOVE 2 TO CNT DISPLAY A.", "3qqq\n2qq\n");
}

/// The names in a type of a program are found there, also by those in it.
#[test]
fn tables_in_types_of_other_programs() {
    let text = |data: &str| format!(
        "IDENTIFICATION DIVISION. PROGRAM-ID. M.\nDATA DIVISION. WORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION. CALL 'A' MOVE 3 TO C CALL 'A' STOP RUN.\nIDENTIFICATION DIVISION. PROGRAM-ID. A.\n\
         DATA DIVISION. WORKING-STORAGE SECTION. 01 C PIC 9 VALUE 1. 01 B TYPE TY.\n\
         PROCEDURE DIVISION. MOVE 'cba' TO B SORT E DISPLAY B.\nEND PROGRAM A.\nEND PROGRAM M.\n"
    );
    let outside = "01 C PIC 9 GLOBAL VALUE 2.\n01 TY TYPEDEF GLOBAL. 02 E OCCURS 1 TO 5 DEPENDING ON C ASCENDING KEY K. 03 K PIC X.";
    let mut out = Vec::new();
    assert!(run(&lowered_source(&text(outside)).unwrap(), &mut out, &mut Vec::new()).is_ok());
    assert_eq!(String::from_utf8(out).unwrap(), "bc\nabc\n");
    let inside = "01 C PIC 9.\n01 TY TYPEDEF GLOBAL. 02 N PIC 9. 02 E OCCURS 1 TO 5 DEPENDING ON N ASCENDING KEY K. 03 K PIC X.";
    // N names the one copy in A, as if the type were written there.
    let mut out = Vec::new();
    assert!(run(&lowered_source(&text(inside).replace("'cba'", "'3cba'")).unwrap(), &mut out, &mut Vec::new()).is_ok());
    assert_eq!(String::from_utf8(out).unwrap(), "3abc\n3abc\n");
    let twice = text(inside).replace("01 B TYPE TY.", "01 B TYPE TY. 01 D TYPE TY.");
    let errors = lowered_source(&twice).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("N is ambiguous")), "{errors:?}");
}

#[test]
fn records_of_different_lengths() {
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT A ASSIGN TO '@/a' STATUS S.\nSELECT B ASSIGN TO '@/b' STATUS S.\nSELECT C ASSIGN TO '@/c' STATUS S.\n\
        DATA DIVISION.\nFILE SECTION.\nFD A.\n01 A1 PIC X(2).\n01 A2 PIC X(4).\n\
        FD B RECORD IS VARYING IN SIZE FROM 1 TO 6 CHARACTERS DEPENDING ON L.\n01 BR PIC X(6).\n\
        FD C.\n01 CR. 02 N PIC 9. 02 E PIC X OCCURS 1 TO 5 DEPENDING ON N.\n\
        WORKING-STORAGE SECTION.\n01 S PIC XX. 01 L PIC 99.\nPROCEDURE DIVISION.\n\
        OPEN OUTPUT A B C WRITE A1 FROM 'ab' WRITE A2 FROM 'cdef'\n\
        MOVE 3 TO L WRITE BR FROM 'ghijkl' DISPLAY S MOVE 7 TO L WRITE BR DISPLAY S MOVE 6 TO L WRITE BR\n\
        MOVE '2xyzzz' TO CR WRITE CR CLOSE A B C\n\
        OPEN INPUT A B READ A DISPLAY A1 S READ A DISPLAY A2 S READ A DISPLAY S\n\
        READ B DISPLAY BR(1:L) L READ B DISPLAY BR L.\n";
    let files: [(&str, &[u8]); 3] = [
        ("a", b"\0\x06\0\0ab\0\x08\0\0cdef"),
        ("b", b"\0\x07\0\0ghi\0\x0A\0\0ghijkl"),
        ("c", b"\0\x07\0\0\x32xy"),
    ];
    check_files("varying", text, "00\n44\nab00\ncdef00\n10\nghi03\nghijkl06\n", &files);
    // What follows a shorter record is undefined.
    let undefined = text.replace("DISPLAY A1 S", "DISPLAY A2 S");
    check_files("undefined", &undefined, "00\n44\n24:23: A2 is used, but READ left it undefined, as the record of A was shorter", &files);
}

/// COPY and REPLACE are still in the tree after preprocessing.
#[test]
fn copybooks() {
    let folder = std::env::temp_dir().join(format!("cobaltite-copybooks-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let copybooks = [("SHOWS.cpy", "DISPLAY 'copied'.\n"), ("EIGHT.cpy", "8\n"), ("EMPTY.cpy", ""), ("REC.cpy", "RECORD CONTAINS 3.\n")];
    for (name, text) in copybooks {
        std::fs::write(folder.join(name), text).unwrap();
    }
    let lowered = |procedure: &str, preprocessing: bool| {
        let config = ParserConfig {
            format: SourceFormat::FREE,
            preprocessing,
            copybook_paths: vec![folder.clone()],
            ..Default::default()
        };
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO 'f'.\nDATA DIVISION.\nFILE SECTION.\nFD F\n{}\n01 R PIC X(3).\n\
             WORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 8.\nPROCEDURE DIVISION.\n{procedure}\n",
            if preprocessing { "COPY REC." } else { "." }
        );
        let results = CobolParser::new(config).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let rules: std::sync::Arc<cobaltite_semantics::Rules> = readable(cobaltite_semantics::Rules::of(Default::default()));
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.clone(), ..Default::default() });
        let options = cobaltite_ir::Options { utf8: true, coverage: false };
        cobaltite_ir::lower(&model, options).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
    };
    let shown = |procedure: &str| {
        let mut out = Vec::new();
        run(&lowered(procedure, true).unwrap(), &mut out, &mut Vec::new()).unwrap();
        String::from_utf8(out).unwrap()
    };
    assert_eq!(shown("COPY SHOWS.\nSTOP RUN."), "copied\n");
    assert_eq!(shown("P1.\nCOPY SHOWS.\nP2.\nCOPY EMPTY.\nDISPLAY 'x'."), "copied\nx\n");
    assert_eq!(shown("IF N = COPY EIGHT. DISPLAY 'eight' ELSE DISPLAY 'other'."), "eight\n");
    // The statement ends up inside of GOBACK.
    assert_eq!(shown("DISPLAY 'x' GOBACK\nCOPY EMPTY.\n."), "x\n");
    assert_eq!(shown("REPLACE ==SHOW== BY ==DISPLAY==.\nSHOW 'x'.\nREPLACE OFF.\nDISPLAY 'y'."), "x\ny\n");

    // One which is left in the text is something missing (HRLHLHCOMP02, HRLHLHCOMP03); REPLACE OFF alone changes nothing.
    let missing = |text: &str| Err(vec![format!("something is missing here: {text}")]);
    let not_read = "(its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; where they are read, another message tells why this one was not taken)";
    let not_done = "(it was not done: that needs --preprocess, or a project without expand = false)";
    assert_eq!(lowered("COPY MISSING.\nSTOP RUN.", true).map(|_| ()), missing(&format!("COPY MISSING. {not_read}")));
    assert_eq!(lowered("COPY SHOWS.\nSTOP RUN.", false).map(|_| ()), missing(&format!("COPY SHOWS. {not_read}")));
    assert_eq!(lowered("REPLACE ==A== BY ==B==.\nSTOP RUN.", false).map(|_| ()), missing(&format!("REPLACE ==A== BY ==B==. {not_done}")));
    assert_eq!(lowered("REPLACE OFF.\nSTOP RUN.", false).map(|_| ()), Err(vec!["not supported: REPLACE OFF.".to_string()]));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A sign with a space before it and a number right after it starts the next
/// argument or subscript.
#[test]
fn signs_in_lists() {
    let data = "01 A PIC 99 VALUE 10.\n01 B PIC 9 VALUE 3.\n01 C PIC 9 VALUE 2.\n01 R PIC 99V9.\n\
                01 G VALUE '01020304050607080910111213141516171819202122232425'.\n 02 OCCURS 5.\n  03 T PIC 99 OCCURS 5.\n\
                01 REDEFINES G.\n 02 V PIC 99 OCCURS 25.";
    // As cobc 3.2 has it.
    for (arguments, range) in [
        ("10.2 -0.2, 5.6, -15.6", "25.8"),
        ("10 -3", "13.0"),
        ("10\n-3", "13.0"),
        ("A -3 1", "13.0"),
        ("A +.5 1", "09.5"),
        ("A * 2 -3", "23.0"),
        ("(A) -3 1", "13.0"),
        ("T(1 1) -3 1", "04.0"),
        ("A, -B 1", "13.0"),
        // Operators.
        ("10 - 3 1", "06.0"),
        ("A - 3 1", "06.0"),
        ("A -B 1", "06.0"),
        ("A +B 1", "12.0"),
        ("A -(3) 1", "06.0"),
    ] {
        check(data, &format!("COMPUTE R = FUNCTION RANGE({arguments}) DISPLAY R."), &format!("{range}\n"));
    }
    check(data, "DISPLAY T(C +1) T(C, +1) T(1 +1) T(C + 1 1) T(C C + 1).", "0606011108\n");
    check(data, "DISPLAY V(C + 1) V(C - 1) V(C+1).", "030103\n");
    refused(data, "DISPLAY V(C +1).", "V needs 1 subscripts, not 2");
    // Only one can be in these.
    check(data, "COMPUTE R = A -3 DISPLAY R COMPUTE R = FUNCTION MAX((A -3) 1) DISPLAY R.", "07.0\n07.0\n");
    check(data, "DISPLAY G(A -3:2) T(1 1)(C -1:1) FUNCTION TRIM(G(A -3:2)).", "04004\n");
}

/// COMP-5 is binary data of the mainframe, with the highest byte first, as are COMP and
/// indexes; cobc has the lowest byte first.
#[test]
fn bytes_of_comp_5() {
    let data = "01 G. 05 N PIC S9(4) COMP-5 VALUE 258. 01 H REDEFINES G PIC X(2).\n\
                01 I PIC S9(8) COMP-5. 01 J REDEFINES I PIC S9(8) COMP. 01 K PIC X(2) VALUE X'0003'.";
    check(data, "DISPLAY FUNCTION HEX-OF(H) ' ' FUNCTION HEX-OF(N). MOVE -2 TO I. DISPLAY J. MOVE K TO H. DISPLAY N.", "0102 0102\n-00000002\n+00003\n");
}

/// By the Language Reference of IBM, as GnuCOBOL does this in another way.
#[test]
fn by_value_and_returning() {
    let data = "WORKING-STORAGE SECTION. 01 N PIC S9(9) COMP VALUE -7. 01 H PIC 9(4) COMP-5 VALUE 300. 01 F COMP-2 VALUE 1.5E0. 01 C PIC X VALUE 'c'. 01 T PIC X(3) VALUE 'xyz'. 01 D PIC 9 VALUE 5. 01 R PIC S9(5)V99 COMP-3 VALUE 1. 01 G. 02 G1 PIC X(4).";
    let sub = |linkage: &str, header: &str, body: &str| (format!("LINKAGE SECTION. {linkage}"), format!(" {header}. {body}"));
    let both = |call: &str, (linkage, code): &(String, String)| outcome(&[("M", data, &format!(". MOVE 3 TO RETURN-CODE. {call} DISPLAY 'RC' RETURN-CODE. MOVE 0 TO RETURN-CODE.")), ("SUB", linkage, code)]);
    let values = sub("01 X PIC S9(9) COMP. 01 Y PIC 9(4) COMP. 01 Z COMP-2. 01 V PIC X. 01 W PIC X.", "USING BY VALUE X Y Z V W", "DISPLAY X ' ' Y ' ' V W. IF Z = 1.5 DISPLAY 'Z'. MOVE 0 TO X Y Z. MOVE 'q' TO V W.");
    let shown = |out: &str| (out.to_string(), Ok(0));
    assert_eq!(both("CALL 'SUB' USING BY VALUE N H F C T(2:1). DISPLAY N H C T.", &values), shown("-000000007 0300 cy\nZ\n-00000000700300cxyz\nRC+0000\n"));
    assert_eq!(both("CALL 'SUB' USING BY VALUE 12 H 1.5E0 'a' SPACE.", &values), shown("+000000012 0300 a \nZ\nRC+0000\n"));
    assert_eq!(both("CALL 'SUB' USING BY VALUE LENGTH OF T H F D(1:1) QUOTE.", &values), shown("+000000003 0300 5\"\nZ\nRC+0000\n"));
    assert_eq!(both("CALL 'SUB' USING BY CONTENT LENGTH OF T.", &sub("01 X PIC 9(9) COMP.", "USING X", "DISPLAY X.")), shown("000000003\nRC+0000\n"));

    let wrong = |call: &str, s: &(String, String), expected: &str| assert_eq!(both(call, s).1, Err(format!("0: {expected}")), "{call}");
    let one = sub("01 X PIC S9(9) COMP.", "USING BY VALUE X", "DISPLAY X.");
    wrong("CALL 'SUB' USING BY VALUE H.", &one, "H is passed BY VALUE, but is not described as the parameter X");
    wrong("CALL 'SUB' USING BY VALUE 'a'.", &one, "'a' is passed BY VALUE, but is not described as the parameter X");
    wrong("CALL 'SUB' USING N.", &one, "N is passed BY REFERENCE or BY CONTENT, but SUB has the parameter X BY VALUE");
    wrong("CALL 'SUB' USING OMITTED.", &one, "OMITTED is passed as nothing, but SUB has the parameter X BY VALUE");
    let by_reference = sub("01 X PIC S9(9) COMP.", "USING X", "DISPLAY X.");
    wrong("CALL 'SUB' USING BY VALUE N.", &by_reference, "N is passed BY VALUE, but SUB has the parameter X BY REFERENCE");
    assert_eq!(both("CALL 'SUB' USING OMITTED.", &by_reference).1, Err("1: X is used, but the program was called without it".into()));
    wrong("CALL 'SUB' RETURNING N.", &by_reference, "SUB is called with RETURNING, but does not have it");

    // What it returns is as at first in each call, and RETURN-CODE does not change.
    let gives = sub("01 X PIC S9(9) COMP. 01 Y PIC S9(5)V99 COMP-3.", "USING BY VALUE X RETURNING Y", "IF X = 1 MOVE 12.34 TO Y. MOVE 9 TO RETURN-CODE.");
    assert_eq!(both("CALL 'SUB' USING BY VALUE 1 RETURNING R ON EXCEPTION DISPLAY 'E' NOT ON EXCEPTION DISPLAY 'C' END-CALL DISPLAY R. CALL 'NONE' RETURNING R ON EXCEPTION DISPLAY 'E' R END-CALL.", &gives),
        shown("C\n+00012.34\nE+00012.34\nRC+0003\n"));
    assert!(both("CALL 'SUB' USING BY VALUE 1 RETURNING R. CALL 'SUB' USING BY VALUE 2 RETURNING R.", &gives).1.unwrap_err().contains("Y"));
    wrong("CALL 'SUB' USING BY VALUE 1.", &gives, "SUB has RETURNING, but is called without it");
    wrong("CALL 'SUB' USING BY VALUE 1 RETURNING N.", &gives, "SUB gives back Y, which is not described as N");
    let (linkage, code) = &gives;
    assert_eq!(outcome(&[("SUB", linkage, code)]).1, Err("0: SUB gives back Y with RETURNING, so it has to be called by another program".into()));

    let data = data.trim_start_matches("WORKING-STORAGE SECTION.");
    refused(data, "CALL 'SUB' USING BY VALUE G.", "G cannot be passed BY VALUE: it has to be binary, COMP-1, COMP-2 or one character");
    refused(data, "CALL 'SUB' USING BY VALUE D.", "D cannot be passed BY VALUE");
    refused(data, "CALL 'SUB' USING BY VALUE R.", "R cannot be passed BY VALUE");
    refused(data, "CALL 'SUB' USING BY VALUE 1.5.", "1.5 cannot be passed BY VALUE: it has to be an integer with at most 9 digits");
    refused(data, "CALL 'SUB' USING 5.", "not supported");
    refused(data, "CALL 'SUB' RETURNING T(1:2).",
        "a part of T cannot be after RETURNING: \"identifier-5 must not be reference-modified\" (Enterprise COBOL 6.4 Language Reference, p. 323)");
}

/// As cobc and others do it: a period can only be missing if the name of the paragraph is
/// at the start of a line.
#[test]
fn names_after_sentences_without_a_period() {
    let expected = "XYZ is not understood here, or there is no period before it";
    for code in ["CONTINUE XYZ.", "MOVE 1 TO N EXIT PARAGRAPH XYZ.", "PERFORM Q XYZ. STOP RUN.\nQ. CONTINUE.", "COMPUTE N = 1 XYZ SECTION."] {
        refused(N, code, expected);
    }
    check(N, "MOVE 1 TO N. XYZ. DISPLAY N.", "001\n");
    check(N, "MOVE 1 TO N. CONTINUE\nXYZ.\nDISPLAY N.", "001\n");
}

/// IBM: the environment variable with the name of a file has PATH or DSN, which allocate it, and `DD_` and the
/// name a path ("Assignment name for environment variable", pp. 143-145 of SC27-8713-03). A data set of z/OS
/// cannot be allocated here, and options which are not valid are not either: OPEN gives the status 98 (p. 143).
#[test]
fn variables_which_allocate_files_of_ibm() {
    let folder = unix_names::folder(&format!("cobaltite-interp-{}-allocation", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = |n: &str| folder.join(n).to_str().unwrap().replace('\\', "/");
    // Absolute, beginning with a slash (p. 144).
    assert!(path("q1").starts_with('/'));
    std::env::set_var("ALLOCQ1", format!("PATH({})", path("q1")));
    std::env::set_var("ALLOCQ2", "DSN(A.B.C),SHR");
    std::env::set_var("ALLOCQ3", "PATH(relative)");
    std::env::set_var("DD_ALLOCQ4", path("q4"));
    std::env::set_var("ALLOCV1", format!("PATH({})", path("v1")));
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT Q1 ASSIGN TO ALLOCQ1 STATUS S.\nSELECT Q2 ASSIGN TO ALLOCQ2 STATUS S.\nSELECT Q3 ASSIGN TO ALLOCQ3 STATUS S.\n\
        SELECT Q4 ASSIGN TO S-ALLOCQ4 STATUS S.\nSELECT V1 ASSIGN TO ALLOCV1 ORGANIZATION INDEXED RECORD KEY VK STATUS S.\n\
        DATA DIVISION.\nFILE SECTION.\nFD Q1.\n01 R1 PIC X(3).\nFD Q2.\n01 R2 PIC X(3).\nFD Q3.\n01 R3 PIC X(3).\nFD Q4.\n01 R4 PIC X(3).\n\
        FD V1.\n01 VR.\n 02 VK PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\nMAIN.\n\
        OPEN OUTPUT Q1 DISPLAY S WRITE R1 FROM 'abc' CLOSE Q1\n\
        OPEN INPUT Q2 DISPLAY S OPEN OUTPUT Q3 DISPLAY S\n\
        OPEN OUTPUT Q4 DISPLAY S WRITE R4 FROM 'def' CLOSE Q4\n\
        OPEN OUTPUT V1 DISPLAY S\n\
        STOP RUN.\n";
    let mut out = Vec::new();
    let programs = lowered_by(source, cobaltite_semantics::Dialect::Ibm).unwrap();
    run(&programs, &mut out, &mut Vec::new()).unwrap();
    let q1 = std::fs::read(path("q1")).ok();
    let q4 = std::fs::read(path("q4")).ok();
    std::fs::remove_dir_all(&folder).unwrap();
    // A VSAM file has DSN only (p. 145).
    assert_eq!(String::from_utf8(out).unwrap(), "00\n98\n98\n00\n98\n");
    assert_eq!(q1.as_deref(), Some(&b"abc"[..]));
    assert_eq!(q4.as_deref(), Some(&b"def"[..]));
}

/// T0341: with DECIMAL-POINT IS COMMA, `1,2` is the literal 1.2 (ISO/IEC 1989:2002 12.2.6, general
/// rule 14; [IBM] Enterprise COBOL 6.4 Language Reference, DECIMAL-POINT IS COMMA clause, p. 131), so
/// `F(1,2)` has no two subscripts: refused for every dialect but Micro Focus, which reads two with
/// NODPC-IN-SUBSCRIPT, its default (HRCDRHCDIRCG; `decimal_point_in_subscripts` of micro_focus.rs).
/// cobc 3.2 refuses `E(1,2)` there ("positive numeric integer is required here", measured 2026-12-23).
#[test]
fn a_comma_between_digits_in_subscripts_with_decimal_point_is_comma() {
    use cobaltite_semantics::Dialect;
    let source = |subscripts: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
             SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 T.\n   05 E OCCURS 3.\n      10 F PIC X OCCURS 3.\nPROCEDURE DIVISION.\n\
             MOVE \"ABCDEF\" TO T\nDISPLAY F({subscripts})\nSTOP RUN.\n"
        )
    };
    for dialect in [Dialect::Ibm, Dialect::GnuCobol, Dialect::Iso1985] {
        let e = lowered_by(&source("1,2"), dialect).unwrap_err();
        assert!(e.iter().any(|e| e.contains("a comma between digits in subscripts with DECIMAL-POINT IS COMMA")), "{dialect:?}: {e:?}");
        assert!(lowered_by(&source("1, 2"), dialect).is_ok(), "{dialect:?}");
    }
    assert!(lowered_by(&source("1,2"), Dialect::MicroFocus).is_ok());
}

/// T0462: [GnuCOBOL] a minus sign right after the closing quote of a literal concatenates, as `&`
/// does: cobc 3.2 displays `AB` and `ABC` for `DISPLAY 'A'-'B'` and `'A'-'B'-'C'`,
/// and refuses `DISPLAY 'A'-1` ("only literals with the same category can be concatenated"; measured
/// 2026-12-25). The concatenation expression with a number is refused when it is lowered, as with `&`.
#[test]
fn a_minus_sign_after_a_closing_quote_concatenates() {
    check_gnucobol("01 B PIC X(4).", "DISPLAY 'A'-'B'. DISPLAY 'A'-'B'-'C'. MOVE 'A'-'B' TO B. DISPLAY B '|'. STOP RUN.", "AB\nABC\nAB  |\n");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nDISPLAY 'A'-1.\nSTOP RUN.\n";
    let errors = lowered_by(source, cobaltite_semantics::Dialect::GnuCobol).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("1 is a number, which a concatenation expression cannot have")), "{errors:?}");
}

/// T0480: [GnuCOBOL] cobc 3.2 displays `AB` for `DISPLAY 'A'- 'B'`, `ABCD` for `'AB'-'C'- 'D'`, `A `
/// for `'A' & SPACE` and `A"` for `'A' & QUOTE`, takes `'A' & HIGH-VALUE`, subtracts in `C- 2` and in `C-` at the end of a line, and compares in `C=5` (measured
/// 2026-12-25). It refuses `'A' & ZERO`, `'A'&ZERO`, `'A'-ZERO`, `'A'-ZEROS`, `'A' & ZEROES` and `ZERO & 'A'`
/// ("only literals with the same category can be concatenated"), which are refused when they are
/// lowered for GnuCOBOL; Micro Focus takes ZERO there (`DISPLAY ZERO & ZERO` shows 00,
/// tests/micro_focus.rs).
#[test]
fn a_minus_sign_with_a_space_after_it_and_zero_in_a_concatenation_for_gnucobol() {
    check_gnucobol(
        "01 B PIC X(4).\n01 C PIC 9 VALUE 5.\n01 A PIC 9(4).\n01 H PIC XX.",
        "DISPLAY 'A'- 'B'. DISPLAY 'AB'-'C'- 'D'. MOVE 'A'- 'B' TO B. DISPLAY B '|'. DISPLAY 'A' & SPACE '|'.\n\
         DISPLAY 'A' & QUOTE. MOVE 'A' & HIGH-VALUE TO H. DISPLAY H(1:1).\n\
         COMPUTE A = C- 2. DISPLAY A. COMPUTE A = C-\n1. DISPLAY A. IF C=5 DISPLAY 'Y' END-IF. STOP RUN.",
        "AB\nABCD\nAB  |\nA |\nA\"\nA\n0003\n0004\nY\n",
    );
    for joined in ["'A' & ZERO", "'A'&ZERO", "'A'-ZERO", "'A'-ZEROS", "'A' & ZEROES", "ZERO & 'A'"] {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nDISPLAY {joined}.\nSTOP RUN.\n");
        let errors = lowered_by(&source, cobaltite_semantics::Dialect::GnuCobol).map(|_| ()).unwrap_err();
        let zero = joined.split(['&', '-', ' ', '\'']).find(|w| w.starts_with("ZERO")).unwrap();
        let text = format!("{zero} is numeric, and a concatenation expression of GnuCOBOL joins only literals of the same category");
        assert!(errors.iter().any(|e| e.contains(&text)), "{joined}: {errors:?}");
    }
}

/// A word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68), so the hyphen right before a parenthesis is the minus sign: cobc 3.2
/// displays the same with -std=ibm. In a program in fixed format too, with a continuation line, and in a copybook whose placeholders `:TAG:` and
/// `(TAG)` COPY REPLACING fills in (HRLHLHCOMP02 of Visual COBOL 11.0): `(TAG)` in `WS-(TAG)-A` is a part of the word, `(B)` in `WS-A-(B)-B` is not.
#[test]
fn a_hyphen_before_a_parenthesis_is_the_minus_sign_8_3_1_1() {
    let data = "01 X PIC X(9) VALUE 'ABCDEFGHI'.\n01 A PIC 9 VALUE 5.\n01 B PIC 9 VALUE 1.\n01 C PIC -9.";
    let procedure = "DISPLAY X(1:A-(B + 1)). DISPLAY X(A-(B + 1):1). DISPLAY X(1:A-(B)). COMPUTE C = A-(B). DISPLAY C. COMPUTE C = A-(B)-B. DISPLAY C. IF A-(B) = 4 DISPLAY 'Y'. STOP RUN.";
    check(data, procedure, "ABC\nC\nABCD\n 4\n 3\nY\n");

    let folder = std::env::temp_dir().join(format!("cobaltite-differences-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("DIFF.cpy"), DIFFERENCES_COPIED).unwrap();
    let config = ParserConfig { format: SourceFormat::FIXED, preprocessing: true, copybook_paths: vec![folder.clone()], ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(DIFFERENCES);
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(results.valid, "{:?}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Default::default());
    let mut out = Vec::new();
    run(&cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), " 5\n 4\n 5\n");
}

/// In a picture the hyphen before a parenthesis stays the symbol which is repeated, also after another one: cobc 3.2 displays `[  -42]`.
#[test]
fn a_picture_with_a_hyphen_before_a_parenthesis() {
    check("01 P PIC B-(3)9.", "MOVE -42 TO P. DISPLAY '[' P ']'. STOP RUN.", "[  -42]\n");
}

/// `WS-(TAG)-X`, whose placeholder no COPY REPLACING or REPLACE filled in (HRLHLHCOMP02 and HRLHLHCOMP03 of Visual COBOL 11.0): the message says so,
/// where it is declared and where it is used. The message is that of docs/using/input/README.md, "Placeholders".
#[test]
fn a_placeholder_which_nothing_filled_in_hrlhlhcomp02() {
    let advice = "(TAG) looks like a placeholder which COPY REPLACING or REPLACE fills in, and nothing filled it in: check a source which others copy through a program which copies it";
    let data = "01 A PIC 9.\n01 B PIC 9.\n01 C PIC 9.";
    for (data, procedure, before) in [
        ("01 WS-(TAG)-X PIC X.".to_string(), "STOP RUN.", "not understood: "),
        (data.to_string(), "COMPUTE C = WS-(TAG)-X. STOP RUN.", "WS is not defined; "),
    ] {
        let errors = lowered(&data, procedure).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with(before) && e.ends_with(advice)), "{errors:?}");
    }
    // Differences, whose names are wrong.
    for wrong in ["NONE-(B)", "NONE - (B) - C", "A-(NONE)-B", "NONE-(1)-C"] {
        let errors = lowered(data, &format!("COMPUTE C = {wrong}. STOP RUN.")).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == "NONE is not defined") && !errors.iter().any(|e| e.contains("placeholder")), "{wrong}: {errors:?}");
    }
}

/// The program of `a_hyphen_before_a_parenthesis_is_the_minus_sign_8_3_1_1`, and its copybook.
const DIFFERENCES: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. DIFFS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-A PIC 9 VALUE 7.
       01 WS-X-A PIC 9 VALUE 5.
       01 B PIC 9 VALUE 1.
       01 C PIC -9.
       PROCEDURE DIVISION.
           COPY DIFF REPLACING ==:TAG:== BY ==WS== ==(TAG)== BY ==X==.
           COMPUTE C = WS-A-
      -    (B + 1).
           DISPLAY C.
           STOP RUN.
";
const DIFFERENCES_COPIED: &str = "           COMPUTE C = :TAG:-A-(B)-B.
           DISPLAY C.
           COMPUTE C = WS-(TAG)-A-(B).
           DISPLAY C.
";

/// T0462: [GnuCOBOL] a sign with digits right after a name starts a literal, so `E2(C+1)` has the
/// two subscripts `C` and `+1`: cobc 3.2 displays the first element for `DISPLAY E2(C+1)` with C 1 of
/// a table of two dimensions, and refuses `E(C+1)` of one ("'E' requires one subscript"; measured
/// 2026-12-25). The dialect decides it when the program is parsed, as `cobaltite run` does. Not yet
/// in Java (T0480): its cross-check parses without a dialect (cobaltite-java tests/common/mod.rs).
#[test]
fn a_sign_with_digits_after_a_name_is_another_subscript_for_gnucobol() {
    let source = |subscripts: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C PIC 9 VALUE 1.\n\
             01 T VALUE 'ABCDEFGHI'.\n 05 R OCCURS 3.\n  10 E2 PIC X OCCURS 3.\n01 U VALUE 'XYZ'.\n 05 E PIC X OCCURS 3.\n\
             PROCEDURE DIVISION.\nDISPLAY {subscripts}.\nSTOP RUN.\n"
        )
    };
    let lowered = |subscripts: &str| {
        let config = ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name("GC"), ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&source(subscripts));
        assert!(results.valid, "{:?}", results.errors);
        let rules = readable(cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::GnuCobol));
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules, ..Default::default() });
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
    };
    for (subscripts, shown) in [("E2(C+1)", "A\n"), ("E2(C+ 1 C)", "D\n"), ("E(C+ 1)", "Y\n")] {
        let mut out = Vec::new();
        run(&lowered(subscripts).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), shown, "{subscripts}");
    }
    let errors = lowered("E(C+1)").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("needs 1 subscripts, not 2")), "{errors:?}");
}

/// What a run of several programs shows, and the refusal or the message with which it stops.
fn shown_by(dialect: cobaltite_semantics::Dialect, source: &str) -> String {
    let programs = match lowered_by(source, dialect) {
        Ok(programs) => programs,
        Err(errors) => return errors.join("\n"),
    };
    let mut out = Vec::new();
    let end = run(&programs, &mut out, &mut Vec::new());
    let mut out = String::from_utf8(out).unwrap();
    if let Err(Failure::Program { text, .. }) = end {
        out += &text;
    }
    out
}

/// AS in the PROGRAM-ID paragraph: "the name of the program that is externalized to the operating environment"
/// (HRLHLHPDFX02), by which alone a CALL finds the program. For GnuCOBOL (cobc 3.2, -std=default and ibm) the case of the literal
/// counts, and a program in another one can have AS.
#[test]
fn the_external_name_of_a_program_hrlhlhpdfx02() {
    use cobaltite_semantics::Dialect::{GnuCobol, MicroFocus};
    let call = |name: &str| format!("    CALL \"{name}\" ON EXCEPTION DISPLAY \"no {name}\" END-CALL\n");
    let main = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n{}{}    GOBACK.\n", call("EXTY"), call("S2"));
    let other = |name: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S2 AS \"{name}\".\nPROCEDURE DIVISION.\n    DISPLAY \"Y\" GOBACK.\nEND PROGRAM S2.\n");
    let next = |name: &str| format!("{main}END PROGRAM M.\n{}", other(name));
    let within = format!("{main}{}END PROGRAM M.\n", other("EXTY"));
    assert_eq!(shown_by(MicroFocus, &next("EXTY")), "Y\nno S2\n");
    assert_eq!(shown_by(MicroFocus, &next("extY")), "Y\nno S2\n");
    assert_eq!(shown_by(MicroFocus, &within), "AS \"EXTY\" in the PROGRAM-ID of S2, which is in another program and cannot have it");
    // The page is of Micro Focus, so the message does not name it.
    assert_eq!(shown_by(cobaltite_semantics::Dialect::Ibm, &within), "AS \"EXTY\" in the PROGRAM-ID of S2, which is in another program and cannot have it");
    assert_eq!(shown_by(GnuCobol, &next("EXTY")), "Y\nno S2\n");
    assert_eq!(shown_by(GnuCobol, &next("extY")), "no EXTY\nno S2\n");
    assert_eq!(shown_by(GnuCobol, &within), "Y\nno S2\n");
}

/// The scope of the name of a COMMON program: in itself and in the programs in it only if it is recursive (HRLHLHCLANU008).
/// GnuCOBOL finds it there all the same (cobc 3.2, -std=default and ibm).
#[test]
fn a_common_program_is_not_seen_inside_itself_hrlhlhclanu008() {
    use cobaltite_semantics::Dialect::{GnuCobol, MicroFocus};
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CALL \"T\" GOBACK.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. T IS COMMON.\nPROCEDURE DIVISION.\n    DISPLAY \"T\" CALL \"U\" GOBACK.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nPROCEDURE DIVISION.\n    CALL \"T\" ON EXCEPTION DISPLAY \"no T\" END-CALL GOBACK.\n\
                  END PROGRAM U.\nEND PROGRAM T.\nEND PROGRAM M.\n";
    assert_eq!(shown_by(MicroFocus, source), "T\nno T\n");
    assert_eq!(shown_by(GnuCobol, source), format!("T\n{}", cobaltite_runtime::statements::called_again("T")));
}

/// OMITTED after BY VALUE gives a parameter BY VALUE 0 (HRLHLHPDF804), and its omitted-argument condition is true all the same,
/// as that of a parameter for which it is passed on (HRLHLHPDF60L, general rules 1a and 1c).
#[test]
fn omitted_after_by_value_hrlhlhpdf804_hrlhlhpdf60l() {
    let parameters = "DATA DIVISION.\nLINKAGE SECTION.\n01 A PIC S9(9) COMP-5.\n01 B PIC S9(9) COMP-5.\nPROCEDURE DIVISION USING BY VALUE A B.\n";
    let asks = "    IF A IS OMITTED DISPLAY \"A-O \" NO ADVANCING END-IF\n    IF B IS OMITTED DISPLAY \"B-O \" NO ADVANCING END-IF\n    DISPLAY A \" \" B\n";
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC S9(9) COMP-5 VALUE 8.\nPROCEDURE DIVISION.\n\
             CALL \"S\" USING BY VALUE X OMITTED\n    CALL \"S\" USING BY VALUE X X\n    GOBACK.\nEND PROGRAM M.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\n{parameters}{asks}    CALL \"T\" USING BY VALUE B A\n    GOBACK.\nEND PROGRAM S.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n{parameters}{asks}    GOBACK.\nEND PROGRAM T.\n"
    );
    let shown = shown_by(cobaltite_semantics::Dialect::MicroFocus, &source);
    assert_eq!(shown, "B-O +0000000008 +0000000000\nA-O +0000000000 +0000000008\n+0000000008 +0000000008\n+0000000008 +0000000008\n");
}

/// Where a data description is wrong nothing is computed for the items: neither a first value, which `PIC S99 BLANK WHEN ZERO` cannot
/// have (cobc 3.2, measured: design/probes/blank-when-zero/cobc-3.2.txt), nor a statement. What was found before is told, all at once,
/// but not that a literal is no integer, whose result the page has (HRLHLHPDFA02).
#[test]
fn wrong_data_description_ends_the_lowering() {
    use cobaltite_semantics::Dialect::{GnuCobol, MicroFocus};
    const GROUP: &str = "Q cannot have a PICTURE clause, as it has items in it, and the clause is only for elementary items";
    let program = |data: &str, statement: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q PIC X.\n    05 Q1 PIC X.\n{data}\nPROCEDURE DIVISION.\n    {statement}\n    GOBACK.\n")
    };
    let errors = lowered_by(&program("01 X PIC S99 BLANK WHEN ZERO.", "CONTINUE"), GnuCobol).map(|_| ()).unwrap_err();
    let sign = "X cannot have BLANK WHEN ZERO, as its picture S99 has the sign S: write a picture which shows the sign, such as -99 or +99 (cobc 3.2, measured)";
    assert_eq!(errors, [GROUP, sign]);
    let errors = lowered_by(&program("01 X PIC 99.", "MOVE NOWHERE TO X"), MicroFocus).map(|_| ()).unwrap_err();
    assert_eq!(errors.iter().filter(|e| *e == GROUP).count(), 1, "{errors:?}");
    assert!(errors.len() == 2 && errors[1].contains("NOWHERE"), "{errors:?}");
    let errors = lowered_by(&program("01 N PIC 99.", "MOVE \"1.5\" TO N"), MicroFocus).map(|_| ()).unwrap_err();
    assert_eq!(errors, [GROUP]);
}

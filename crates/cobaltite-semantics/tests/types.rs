//! Items of the wrong type for what is done with them, and constants which do
//! not fit. Most are with the rules of Micro Focus, which leave open what not all
//! compilers do: these are remarks, as are those about lost characters.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

const ITEMS: &str = "01 A PIC A(4).\n01 X PIC X(4).\n01 XE PIC XXBXX.\n01 N PIC 9(4).\n01 D PIC 99V99.\n\
    01 B PIC S9(4) COMP.\n01 P PIC S9(3)V99 COMP-3.\n01 F COMP-2.\n01 NE PIC ZZ9.9.\n01 U PIC N(4).\n\
    01 PT POINTER.\n01 G.\n 05 G1 PIC X(4).\n01 TT.\n 05 T PIC X(3) OCCURS 5 INDEXED BY IX.\n\
    01 HH.\n 05 H OCCURS 2.\n  10 I PIC X OCCURS 3.\n01 J PIC X(4) JUST RIGHT.\nLINKAGE SECTION.\n01 LK PIC X.";

/// The problems and the remarks (with `~` before them) about types.
fn found(data: &str, procedure: &str) -> Vec<String> {
    found_with(data, procedure, Options::of(Dialect::MicroFocus))
}

fn found_with(data: &str, procedure: &str, options: Options) -> Vec<String> {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\nP1.\n{procedure}\nP2.\nGOBACK.\n"
    );
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(&source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let m = analyze(&results.tree.unwrap(), options);
    let is_flow = |t: &str| ["never used", "never given", "before it is given", "never executed"].iter().any(|w| t.contains(w));
    let marked = |i: &Issue| match i.certainty {
        Certainty::Sure => i.text.clone(),
        _ => format!("~{}", i.text),
    };
    m.programs[0].issues.iter().filter(|i| !is_flow(&i.text)).map(marked).collect()
}

#[track_caller]
fn check(procedure: &str, expected: &[&str]) {
    assert_eq!(found(ITEMS, procedure), expected, "{procedure}");
}

#[track_caller]
fn check_item(data: &str, expected: &[&str]) {
    assert_eq!(found(data, "CONTINUE."), expected, "{data}");
}

#[test]
fn moves_between_items() {
    check("MOVE X TO N. MOVE N TO X. MOVE X TO NE. MOVE NE TO N. MOVE D TO N. MOVE G TO P. MOVE P TO G. MOVE N TO F.", &[]);
    check("MOVE A TO N.", &["A is alphabetic, so it cannot be moved to N, which is numeric"]);
    check("MOVE XE TO NE.", &["XE is alphanumeric-edited, so it cannot be moved to NE, which is numeric-edited"]);
    check("MOVE N TO X A.", &["N is numeric, so it cannot be moved to A, which is alphabetic"]);
    // For Micro Focus PIC N is DBCS without NSYMBOL"NATIONAL".
    let national = found_with(ITEMS, "MOVE U TO X.", Options::of(Dialect::Ibm));
    assert_eq!(national, ["U is national, so it cannot be moved to X, which is alphanumeric"]);
    check("MOVE D TO X.", &["~D is a number with decimals, which not all compilers can move to X, which is alphanumeric"]);
    check("MOVE F TO X.", &["~F is floating point, which not all compilers can move to X, which is alphanumeric"]);
    check("MOVE PT TO X.", &["PT is a pointer, so it cannot be moved to X, which is alphanumeric"]);
    check("MOVE X TO PT.", &["X is alphanumeric, so it cannot be moved to PT, which is a pointer"]);
    // "An index-name or an index data item may not be specified as an operand of a MOVE statement" (HRLHLHPDFA02).
    check("MOVE IX TO N.", &["IX is an index, so it cannot be moved to N, which is numeric"]);
    check("MOVE N TO IX.", &["N is numeric, so it cannot be moved to IX, which is an index"]);
    // A part is alphanumeric, whatever the item is.
    check("MOVE A(1:2) TO N. MOVE N(1:2) TO X.", &[]);
    check("MOVE CORRESPONDING G TO TT.", &[]);
}

/// They are elementary items, except for what is in them.
#[test]
fn national_groups() {
    let data = "01 G GROUP-USAGE NATIONAL.\n 05 A PIC N(2).\n 05 B PIC 99.\n01 X PIC X(4).\n01 N PIC N(4).";
    assert_eq!(found(data, "MOVE G TO N. MOVE 'abcd' TO G."), [""; 0]);
    assert_eq!(found(data, "MOVE G TO X."), ["G is national, so it cannot be moved to X, which is alphanumeric"]);
}

/// [MF] A bit group is as a boolean item, of which nothing is told here, and no group (HRLHLHPDF40V).
#[test]
fn bit_groups_hrlhlhpdf40v() {
    let data = "01 G GROUP-USAGE BIT.\n 05 A PIC 1(8).\n01 H.\n 05 B PIC 1(8) BIT.\n01 PT POINTER.";
    assert_eq!(found(data, "SET G TO PT."), [""; 0]);
    assert_eq!(found(data, "SET H TO PT."), ["~PT is a pointer, which not all compilers can move to H, which is a group"]);
}

#[test]
fn moves_of_constants() {
    check("MOVE 'AB' TO X. MOVE 12 TO N X. MOVE '12' TO N. MOVE -1.5 TO P. MOVE ZERO TO N X P. MOVE SPACES TO X G.", &[]);
    check("MOVE 1 TO A.", &["1 is numeric, so it cannot be moved to A, which is alphabetic"]);
    check("MOVE -1 TO N.", &["~-1 loses its sign in N"]);
    check("MOVE 1.5 TO N.", &["~1.5 loses decimals in N"]);
    check("MOVE 1.50 TO P. MOVE 007 TO N.", &[]);
    check("MOVE 12345 TO N.", &["~12345 loses leading digits in N"]);
    // Binary items may have more than their picture says.
    check("MOVE 32767 TO B. MOVE -32768 TO B.", &[]);
    check("MOVE 32768 TO B.", &["~32768 loses leading digits in B"]);
    // Micro Focus: "an error is reported, and zero moved to the target" (HRLHLHPDFA02); what no page tells is refused.
    check("MOVE 'AB' TO N.", &["'AB' does not represent an integer, so zero is moved to N (HRLHLHPDFA02)"]);
    check("MOVE '1.5' TO NE. MOVE ALL '1' TO N. MOVE ALL '1.' TO N.", &["'1.5' does not represent an integer, so zero is moved to NE (HRLHLHPDFA02)", "ALL '1.' does not represent an integer, so zero is moved to N (HRLHLHPDFA02)"]);
    let points = [
        ("MOVE '-5' TO N.", "not supported: moving '-5' to N, as no page tells", "(UAR014 "),
        ("MOVE ' 12' TO NE.", "not supported: moving ' 12' to NE, as no page tells", "(UAR014 "),
        ("MOVE ALL '1' TO P.", "not supported: MOVE ALL to P, as no page tells", "(UAR015 "),
        ("MOVE ALL '1' TO B.", "not supported: MOVE ALL to B, as no page tells", "(UAR015 "),
    ];
    for (statement, start, code) in points {
        let found = found(ITEMS, statement);
        assert!(matches!(&found[..], [one] if one.starts_with(start) && one.contains(code)), "{statement} {found:?}");
    }
    check("MOVE ALL '0' TO P B.", &[]);
    check("MOVE ALL 'AB' TO P.", &["ALL 'AB' does not represent an integer, so zero is moved to P (HRLHLHPDFA02)"]);
    // Not to a floating-point item, of which the page does not tell it, and which the lowering refuses.
    check("MOVE '1.5' TO F.", &["~'1.5' is not a number, but it is moved to F, which is floating point"]);
    check("MOVE '1' TO IX.", &["IX is an index, which cannot be an operand of MOVE, only of SET (HRLHLHPDFA02)"]);
    check("MOVE SPACES TO N.", &["~SPACES is not a number, but it is moved to N, which is numeric"]);
    check("MOVE SPACES TO NE.", &["~Not all compilers can move SPACES to NE, which is numeric-edited"]);
    check("MOVE 'ABCDE' TO X.", &["~'ABCDE' does not fit in X, which has 4 characters"]);
    check("MOVE 'ABCD ' TO X. MOVE ' ABCD' TO J.", &[]);
    check("MOVE 'ABCD ' TO J.", &["~'ABCD ' does not fit in J, which has 4 characters"]);
    check("MOVE 'ABCD' TO X(2:3).", &["~'ABCD' does not fit in X(2:3), which has 3 characters"]);
    check("MOVE 'A' TO PT.", &["'A' cannot be moved to PT, which is a pointer"]);
    check("MOVE 'IT''S' TO X.", &[]);
}

/// The same statement with the rules of different compilers.
#[test]
fn what_differs() {
    let of = |dialect, procedure| found_with(ITEMS, procedure, Options::of(dialect));
    let (ibm, gc) = (Dialect::Ibm, Dialect::GnuCobol);
    for (procedure, for_ibm, for_gc) in [
        ("MOVE D TO X.", Some("D is a number with decimals, so it cannot be moved to X, which is alphanumeric"), true),
        ("MOVE 1.5 TO X.", Some("1.5 is a number with decimals, so it cannot be moved to X, which is alphanumeric"), false),
        ("MOVE SPACES TO NE.", Some("SPACES cannot be moved to NE, which is numeric-edited"), true),
        ("MOVE PT TO PT.", Some("PT is a pointer, so it cannot be moved to PT, which is a pointer"), false),
        ("SET PT TO PT.", None, false),
        ("SET PT TO N.", Some("N is numeric, so it cannot be moved to PT, which is a pointer"), true),
        ("IF X = P CONTINUE END-IF.", Some("X is alphanumeric, so it cannot be compared with P, which is packed decimal"), false),
        ("IF X = N CONTINUE END-IF.", None, false),
        ("IF N = PT CONTINUE END-IF.", Some("N is numeric, so it cannot be compared with PT, which is a pointer"), true),
        ("STRING P DELIMITED BY SIZE INTO G.", Some("P is packed decimal, so it cannot be used in STRING"), true),
    ] {
        assert_eq!(of(ibm, procedure), Vec::from_iter(for_ibm), "{procedure}");
        assert_eq!(of(gc, procedure).len(), for_gc as usize, "{procedure}: {:?}", of(gc, procedure));
    }
}

/// What follows from rules which are only assumed is not certain.
#[test]
fn assumed_rules() {
    let file = std::env::temp_dir().join(format!("cobaltite-assumed-{}.toml", std::process::id()));
    let evidence = "'storage.binary.signed' = 'assumed'\n'move.decimal' = 'assumed'";
    std::fs::write(&file, format!("format = 1\nname = 'our'\nextends = ['IBM']\n[evidence]\n{evidence}\n")).unwrap();
    let rules = Rules::load(&[file.display().to_string()], std::path::Path::new("")).unwrap();
    std::fs::remove_file(&file).unwrap();
    let options = Options { rules: rules.into(), ..Options::default() };
    let data = "01 G.\n 05 A PIC X.\n 05 B PIC S9(4) COMP.\n 05 C PIC X.\n01 D PIC 9V9.\n01 U PIC 9(4) COMP.\n 01 X PIC X(3).";
    let found = |procedure| found_with(data, procedure, options.clone());
    assert_eq!(found("DISPLAY X(4:1)."), ["(4:1) is not within X, which has 3 characters"]);
    let text = "(5:1) is not within G, which has 4 characters (if rules hold which are only assumed)";
    assert_eq!(found("DISPLAY G(5:1)."), [format!("~{text}")]);
    let text = "D is a number with decimals, so it cannot be moved to X, which is alphanumeric (if rules hold which are only assumed)";
    assert_eq!(found("MOVE D TO X."), [format!("~{text}")]);

    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n");
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let m = analyze(&parser.parse_string(&source).tree.unwrap(), options);
    let of = |name: &str| m.programs[0].items.iter().find(|i| i.name.as_deref() == Some(name)).unwrap().layout.unwrap().assumed;
    assert_eq!(["G", "A", "B", "C", "U", "X"].map(of), [true, false, true, true, false, false]);
}

/// An item of PICTURE 9 with BLANK WHEN ZERO is numeric-edited (HRLHLHPDF404), so arithmetic can put a result there but
/// not calculate with it; docs/using/control-flow.md has the statement and the remedy.
#[test]
fn arithmetic_with_blank_when_zero_hrlhlhpdf404() {
    let errors = ["A is numeric-edited, so it cannot be used in arithmetic"];
    let data = "01 A PIC 9(3) BLANK WHEN ZERO.\n01 N PIC 9(3).";
    for (procedure, expected) in [("ADD 1 TO A.", &errors[..]), ("COMPUTE N = A + 1.", &errors), ("ADD 1 TO N MOVE N TO A.", &[]), ("ADD 1 N GIVING A.", &[])] {
        assert_eq!(found(data, procedure), expected, "{procedure}");
    }
    for page in ["", "zh/", "ja/"] {
        let text = std::fs::read_to_string(format!("{}/../../docs/{page}using/control-flow.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert!(text.contains("`ADD 1 TO A`") && text.contains(&format!("`{}`", errors[0])) && text.contains("`ADD 1 TO N` `MOVE N TO A`"), "{page}");
    }
}

#[test]
fn arithmetic() {
    check("ADD 1 N TO P. ADD 1 N GIVING NE. COMPUTE NE = N * 2 ** D. SUBTRACT ZERO FROM F. DIVIDE N BY 2 GIVING N REMAINDER D.", &[]);
    check("ADD 1 TO X.", &["X is alphanumeric, so it cannot be used in arithmetic"]);
    check("ADD X TO N.", &["X is alphanumeric, so it cannot be used in arithmetic"]);
    check("ADD 1 TO NE.", &["NE is numeric-edited, so it cannot be used in arithmetic"]);
    check("MULTIPLY N BY 2 GIVING X.", &["X is alphanumeric, so it cannot get the result of arithmetic"]);
    check("COMPUTE N = G + 1.", &["G is a group, so it cannot be used in arithmetic"]);
    check("COMPUTE X = N.", &["X is alphanumeric, so it cannot get the result of arithmetic"]);
    check("ADD 'A' TO N.", &["'A' is not a number, so it cannot be used in arithmetic"]);
    check("ADD 1 TO PT.", &["~PT is a pointer, which not all compilers can calculate with"]);
    check("IF N + X > 1 CONTINUE END-IF.", &["X is alphanumeric, so it cannot be used in arithmetic"]);
    check("COMPUTE N = FUNCTION LENGTH(X) + FUNCTION NUMVAL(X). COMPUTE N = LENGTH OF X.", &[]);
}

#[test]
fn numbers_of_bytes() {
    let options = Options::of(Dialect::MicroFocus);
    let data = "01 A PIC X(2) COMP-X.\n01 B PIC X(8) COMP-5.\n01 TT.\n 05 T PIC X OCCURS 3.";
    let found = |procedure| found_with(data, procedure, options.clone());
    assert_eq!(found("COMPUTE A = B + 1. DISPLAY T(A). MOVE 65535 TO A. MOVE 1 TO B."), [""; 0]);
    assert_eq!(found("MOVE 65536 TO A."), ["~65536 loses leading digits in A"]);
    assert_eq!(found("IF A = -1 OR B = -1 CONTINUE END-IF."), ["~A can never be equal to -1"]);
}

#[test]
fn integers() {
    check("PERFORM N TIMES CONTINUE END-PERFORM. GO TO P1 P2 DEPENDING ON N.", &[]);
    check("PERFORM D TIMES CONTINUE END-PERFORM.", &["D is a number with decimals, but has to be an integer"]);
    check("GO TO P1 P2 DEPENDING ON X.", &["X is alphanumeric, but has to be an integer"]);
    check("DISPLAY T(X).", &["X is alphanumeric, but has to be an integer"]);
    check(
        "PERFORM VARYING X FROM 1 BY 1 UNTIL N = 1 CONTINUE END-PERFORM.",
        &["X is alphanumeric, so it cannot be used in arithmetic"],
    );
    check("PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 5 CONTINUE END-PERFORM.", &[]);
}

#[test]
fn subscripts() {
    check("DISPLAY T(5) T(N) T(IX) T(IX + 1) I(2 3) LENGTH OF T. SEARCH T WHEN T(IX) = 'A' CONTINUE END-SEARCH.", &[]);
    check("DISPLAY X(1).", &["X is not in a table, so it cannot have subscripts"]);
    check("DISPLAY T.", &["~T needs 1 subscript, but has none"]);
    check("DISPLAY I(1,2) I(1, 2).", &[]);
    check("DISPLAY I(1).", &["~I needs 2 subscripts, but has 1"]);
    check("DISPLAY T(1 1).", &["T needs 1 subscript, but has 2"]);
    check("DISPLAY T(0).", &["T has no occurrence 0, only 1 to 5"]);
    check("DISPLAY I(2 4).", &["I has no occurrence 4, only 1 to 3"]);
}

#[test]
fn subscripts_of_a_typedef() {
    let data = "01 S IS TYPEDEF.\n 02 V OCCURS 3 PIC 9.\n01 R.\n 02 N TYPE S OCCURS 5.";
    let found = found(data, "DISPLAY V(5 3).");
    assert!(!found.iter().any(|t| t.contains("subscript") || t.contains("occurrence")), "{found:?}");
}

#[test]
fn parts() {
    check("DISPLAY X(1:4) X(4:) X(N:2) T(1)(3:1) U(4:1).", &[]);
    check("DISPLAY X(5:1).", &["(5:1) is not within X, which has 4 characters"]);
    check("DISPLAY X(2:4).", &["(2:4) is not within X, which has 4 characters"]);
    check("DISPLAY X(0:1).", &["(0:1) is not within X, which has 4 characters"]);
    check("DISPLAY T(1)(4:).", &["(4:) is not within T, which has 3 characters"]);
    check("DISPLAY X(1:0).", &["the length of a part of X cannot be 0"]);
    // As long as another item says.
    let data = "01 N PIC 9.\n01 R.\n 05 E PIC X OCCURS 1 TO 9 DEPENDING ON N.";
    assert_eq!(found(data, "DISPLAY R(5:1)."), [""; 0]);
}

#[test]
fn comparisons() {
    check("IF X = N OR N = 5 OR X = 'ABC' OR X = 'ABCD  ' OR PT = NULL OR IX = N OR N > 12345 CONTINUE END-IF.", &[]);
    check("IF IX = X CONTINUE END-IF.", &["IX is an index, so it cannot be compared with X, which is alphanumeric"]);
    check("IF X = PT CONTINUE END-IF.", &["~X is alphanumeric, which not all compilers can compare with PT, which is a pointer"]);
    check("IF N = 12345 CONTINUE END-IF.", &["~N can never be equal to 12345"]);
    check("IF X = 'A' OR 'ABCDE' CONTINUE END-IF.", &["~X can never be equal to 'ABCDE'"]);
    check("IF N = -1 CONTINUE END-IF.", &["~N can never be equal to -1"]);
    check("IF N = 1.5 CONTINUE END-IF.", &["~N can never be equal to 1.5"]);
}

#[test]
fn characters() {
    check("INSPECT X REPLACING ALL 'A' BY 'B'.", &[]);
    check("INSPECT X REPLACING ALL 'AB' BY 'C'.", &["'AB' and 'C' have to be of the same length, not 2 and 1"]);
    check("INSPECT X CONVERTING 'AB' TO 'C'.", &["'AB' and 'C' have to be of the same length, not 2 and 1"]);
    check("INSPECT X REPLACING ALL 'AB' BY SPACES.", &[]);
    check("INSPECT X TALLYING X FOR ALL '1'.", &["X is alphanumeric, so it cannot be used in arithmetic"]);
    check("STRING N X DELIMITED BY SIZE 'A' DELIMITED BY X INTO G WITH POINTER B.", &[]);
    check("STRING X P DELIMITED BY SIZE INTO G.", &["~P is packed decimal, which not all compilers can use in STRING"]);
    check("STRING X DELIMITED BY SIZE INTO G POINTER X.", &["X is alphanumeric, but has to be an integer"]);
    check("STRING PT DELIMITED BY SIZE INTO G.", &["PT is a pointer, so it cannot be used in STRING"]);
    // Only the first after COUNT is the counter.
    check("UNSTRING X DELIMITED BY ',' INTO G1 DELIMITER IN A COUNT IN N X T(1) POINTER B.", &[]);
    check("UNSTRING X DELIMITED BY ',' INTO G1 COUNT IN X T(1) POINTER B.", &["X is alphanumeric, but has to be an integer"]);
}

#[test]
fn pointers() {
    check("SET PT TO ADDRESS OF X. SET PT TO NULL. SET ADDRESS OF LK TO PT. SET IX TO N. SET IX UP BY N.", &[]);
    check("SET G TO PT.", &["~PT is a pointer, which not all compilers can move to G, which is a group"]);
    check("MOVE ADDRESS OF X TO PT. IF ADDRESS OF LK = PT AND LENGTH OF A = 5 CONTINUE END-IF.", &[]);
    check("SET PT TO X.", &["X is alphanumeric, so it cannot be moved to PT, which is a pointer"]);
    check("SET ADDRESS OF LK TO G.", &["G is a group, so it cannot be moved to ADDRESS OF LK, which is a pointer"]);
    check("SET PT TO N.", &["~N is numeric, which not all compilers can move to PT, which is a pointer"]);
    let hitachi = Options::of(Dialect::Hitachi);
    let data = "01 X PIC X.\n01 PT USAGE ADDRESS.";
    assert_eq!(found_with(data, "COMPUTE PT = FUNCTION ADDR(X). COMPUTE PT = PT + 4.", hitachi.clone()), [""; 0]);
    let text = "~PT is a pointer, which not all compilers can calculate with";
    assert_eq!(found_with(data, "ADD 4 TO PT.", hitachi.clone()), [text]);
    check("COMPUTE PT = PT + 4.", &[text, text]);
    check("SET IX UP BY X.", &["X is alphanumeric, so it cannot be used in arithmetic"]);
}

#[test]
fn values() {
    check_item("01 A PIC X(3) VALUE 'ABC'.\n01 B PIC S9V9 VALUE -1.5.\n01 C PIC 9 VALUE ZERO.\n01 D PIC ZZ9 VALUE '  1'.", &[]);
    check_item("01 A PIC X(3) VALUE 'ABCD'.", &["~'ABCD' does not fit in A, which has 3 characters"]);
    check_item("01 A PIC 9 VALUE -5.", &["A is not signed, so its VALUE cannot be -5"]);
    check_item("01 A PIC 9 VALUE 12.", &["~12 loses leading digits in A"]);
    check_item("01 A PIC 9 VALUE SPACES.", &["A is numeric, but its VALUE SPACES is not a number"]);
    check_item("01 A PIC 9 VALUE '1'.", &["~A is numeric, but its VALUE '1' is not a number"]);
    // Micro Focus has it (HRLHLHPDF40R), and IBM not.
    check_item("01 A PIC ZZ9 VALUE 1.", &[]);
    let signed = "a numeric-edited item cannot have a numeric VALUE with a sign, only a signed numeric item can (HRLHLHPDF40R)";
    check_item("01 A PIC ZZ9- VALUE -1.\n01 B PIC ZZ9- VALUE +1.", &[signed, signed]);
    check_item("78 C VALUE -1.\n01 A PIC ZZ9- VALUE C.", &[signed]);
    check_item("01 A PIC ZZ9-.\n 88 C VALUE -1 1.", &[signed]);
    check_item("01 A PIC ZZ9-.\n 88 C VALUE 1 THRU 2 -1.", &[signed]);
    check_item("01 A PIC A VALUE ZERO.", &["A is alphabetic, so its VALUE cannot be ZERO"]);
}

#[test]
fn values_of_conditions() {
    check_item("01 A PIC 9.\n 88 C VALUE 1 2 THRU 5.\n01 B PIC XX.\n 88 D VALUE 'A' 'AB' SPACES.", &[]);
    check_item("01 A PIC 9.\n 88 C VALUE 'X'.", &["A is numeric, but 'X', a value of C, is not a number"]);
    // With BLANK WHEN ZERO it is numeric-edited (HRLHLHPDF404).
    check_item("01 A PIC 9(3) BLANK WHEN ZERO.\n 88 C VALUE '000' SPACES.", &[]);
    check_item("01 A PIC X.\n 88 C VALUE 'XY'.", &["~A cannot have the value 'XY' of C"]);
    check_item("01 A PIC 9.\n 88 C VALUE 10.", &["~A cannot have the value 10 of C"]);
    check_item("01 A PIC 9.\n 88 C VALUE 5 THRU 99.", &[]);
    // Three values, as the comma is not a decimal point. Without a space after the comma, as in
    // 1,2,3, the parser refuses them (HRLHLHCLANU904; a_comma_between_digits_is_no_separator in
    // cobaltite-parser, T0341).
    check_item("01 A PIC 9.\n 88 C VALUE 1, 2, 3.", &[]);
    check_item("01 A PIC 9.\n 88 C VALUE 1, 12.", &["~A cannot have the value 12 of C"]);
}

/// The picture of an external floating-point item has the form of HRLHLHPDF401IMG (rule 12 of HRLHLHPDF40G of
/// Micro Focus; the same on p. 214 of the Language Reference of Enterprise COBOL 6.4): a sign before the
/// significand and before the exponent. GnuCOBOL takes other forms too.
#[test]
fn external_floating_point_pictures() {
    let data = "01 F1 PIC +9.99E+99.\n01 F2 PIC 9.99E+99.\n01 F3 PIC +9.99E99.";
    let wrong = [
        "~picture 9.99E+99 is not one of an external floating-point item: a sign must be right before the significand (HRLHLHPDF401IMG, rule 12 of HRLHLHPDF40G)",
        "~picture +9.99E99 is not one of an external floating-point item: a sign must be right before the exponent (HRLHLHPDF401IMG, rule 12 of HRLHLHPDF40G)",
    ];
    for dialect in [Dialect::MicroFocus, Dialect::Ibm] {
        assert_eq!(found_with(data, "DISPLAY F1.", Options::of(dialect)), wrong, "{dialect:?}");
    }
    assert_eq!(found_with(data, "DISPLAY F1.", Options::of(Dialect::GnuCobol)), Vec::<String>::new());
}

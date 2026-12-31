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
    // One without a character is one space (COBCH1178, son1742953227627), and so no integer.
    for literal in ["''", "c''"] {
        let found = found(ITEMS, &format!("MOVE {literal} TO N."));
        assert!(found.iter().any(|f| f == &format!("{literal} does not represent an integer, so zero is moved to N (HRLHLHPDFA02)")), "{found:?}");
    }
    // INITIALIZE REPLACING is a MOVE to each item of the category (HRLHLHPDF90B).
    check("INITIALIZE N NE REPLACING NUMERIC DATA BY 'AB'.", &["'AB' does not represent an integer, so zero is moved to N (HRLHLHPDFA02)"]);
    check("INITIALIZE X G N REPLACING NUMERIC DATA BY '12' ALPHANUMERIC DATA BY 'AB'.", &[]);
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
    // [MF] What stands behind an item of LINKAGE is storage which the program was given: a warning, as COBCH1111, but not for a
    // start or a length of 0 (HRLHLHCLANU045F005).
    check("DISPLAY LK(1:1) LK(1:N) LK(N:3).", &[]);
    check(
        "DISPLAY LK(1:10).",
        &["~(1:10) goes beyond LK, which has 1 character: it is what stands behind it in the storage which the program is given (COBCH1111)"],
    );
    check("DISPLAY LK(0:9).", &["(0:9) is not within LK, which has 1 character"]);
    check("DISPLAY LK(1:0).", &["the length of a part of LK cannot be 0"]);
    check("DISPLAY LK(2:).", &["(2:) is not within LK, which has 1 character"]);
    assert_eq!(found_with(ITEMS, "DISPLAY LK(1:10).", Options::of(Dialect::Ibm)), ["(1:10) is not within LK, which has 1 character"]);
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

/// [MF] An integer of any usage is compared with characters (HRLHLHPDF60C): `check` tells nothing of it, but of a number with
/// decimals.
#[test]
fn integers_with_characters_for_micro_focus_hrlhlhpdf60c() {
    let data = format!("{ITEMS}\n01 Q PIC S9(3) COMP-3.\n01 W PIC 9(4) COMP-5.").replace("LINKAGE SECTION.\n01 LK PIC X.", "");
    let found = |procedure| found_with(&data, procedure, Options::of(Dialect::MicroFocus));
    assert_eq!(found("IF X = B OR Q = X OR W = XE OR G = B CONTINUE END-IF."), [""; 0]);
    assert_eq!(found("IF X = P CONTINUE END-IF."), ["~X is alphanumeric, which not all compilers can compare with P, which is packed decimal"]);
}

#[test]
fn characters() {
    check("INSPECT X REPLACING ALL 'A' BY 'B'.", &[]);
    check("INSPECT X REPLACING ALL 'AB' BY 'C'.", &["'AB' and 'C' have to be of the same length, not 2 and 1"]);
    check("INSPECT X CONVERTING 'AB' TO 'C'.", &["'AB' and 'C' have to be of the same length, not 2 and 1"]);
    check("INSPECT X REPLACING ALL 'AB' BY SPACES.", &[]);
    let shared = "~INSPECT with X and X, which share storage: the manual calls the result undefined, and the run stops here by default (URR061)";
    check("INSPECT X TALLYING X FOR ALL '1'.", &[shared, "X is alphanumeric, so it cannot be used in arithmetic"]);
    check("STRING N X DELIMITED BY SIZE 'A' DELIMITED BY X INTO G1 WITH POINTER B.", &[]);
    check("STRING X P DELIMITED BY SIZE INTO G1.", &["~P is packed decimal, which not all compilers can use in STRING"]);
    check("STRING X DELIMITED BY SIZE INTO G1 POINTER X.", &["X is alphanumeric, but has to be an integer"]);
    check("STRING PT DELIMITED BY SIZE INTO G1.", &["PT is a pointer, so it cannot be used in STRING"]);
    // Only the first after COUNT is the counter.
    check("UNSTRING X DELIMITED BY ',' INTO G1 DELIMITER IN A COUNT IN N X T(1) POINTER B.", &[&shared.replace("INSPECT", "UNSTRING")]);
    check("UNSTRING X DELIMITED BY ',' INTO G1 COUNT IN X T(1) POINTER B.", &[&shared.replace("INSPECT", "UNSTRING"), "X is alphanumeric, but has to be an integer"]);
}

/// [MF] The target of STRING is an elementary item (HRLHLHPDFC07), so not a group, but a part of one is; other dialects take a
/// group.
#[test]
fn string_into_a_group_hrlhlhpdfc07() {
    let group = "G is a group, but the target of STRING has to be an elementary alphanumeric item (HRLHLHPDFC07)";
    check("STRING X DELIMITED BY SIZE INTO G.", &[group]);
    check("STRING X DELIMITED BY SIZE INTO G(1:3).", &[]);
    check("STRING X DELIMITED BY SIZE INTO T(2).", &[]);
    for dialect in [Dialect::Ibm, Dialect::GnuCobol] {
        assert_eq!(found_with(ITEMS, "STRING X DELIMITED BY SIZE INTO G.", Options::of(dialect)), [""; 0], "{dialect:?}");
    }
}

/// [MF] The POINTER holds 1 more than the size of the target of STRING (HRLHLHPDFC07), or of what UNSTRING takes apart
/// (HRLHLHPDFC0B). A binary item which is not cut to its picture has what its bytes hold.
#[test]
fn pointers_which_are_too_small_hrlhlhpdfc07_hrlhlhpdfc0b() {
    let data = |size: u32, pointer: &str| format!("01 R PIC X({size}).\n01 A PIC XX.\n01 K PIC {pointer}.\n01 G.\n 05 V PIC X OCCURS 1 TO 200 DEPENDING ON K.");
    let string = "STRING A DELIMITED BY SIZE INTO R POINTER K.";
    let unstring = "UNSTRING R DELIMITED BY ',' INTO A POINTER K.";
    for (size, pointer, fits) in [
        (8, "9", true), (9, "9", false), (98, "99", true), (99, "99", false), (99, "S99 COMP-3", false), (99, "9 COMP", false), (254, "9 COMP-5", true),
        (255, "9 COMP-5", false), (126, "S9 COMP-5", true), (127, "S9 COMP-5", false), (254, "X COMP-X", true), (255, "X COMP-X", false),
    ] {
        let one = |statement: &str, page: &str| {
            let text = format!("K cannot hold {}, 1 more than the size of R, as the POINTER of {statement} has to ({page})", size + 1);
            if fits { Vec::new() } else { vec![text] }
        };
        assert_eq!(found(&data(size, pointer), string), one("STRING", "HRLHLHPDFC07"), "{size} {pointer}");
        assert_eq!(found(&data(size, pointer), unstring), one("UNSTRING", "HRLHLHPDFC0B"), "{size} {pointer}");
    }
    // Of a part only its own size counts, if it is written; that of a group with OCCURS DEPENDING ON is not always the same.
    assert_eq!(found(&data(20, "9"), "UNSTRING R(3:8) DELIMITED BY ',' INTO A POINTER K."), [""; 0]);
    assert_eq!(found(&data(20, "9"), "UNSTRING R(3:9) DELIMITED BY ',' INTO A POINTER K.").len(), 1);
    assert_eq!(found(&data(20, "9"), "UNSTRING R(K:) DELIMITED BY ',' INTO A POINTER K."), [""; 0]);
    assert_eq!(found(&data(20, "9"), "UNSTRING G DELIMITED BY ',' INTO A POINTER K."), [""; 0]);
    // SC27-8713-03; X3.23-1985; Language Reference 12 of RM/COBOL, whose page of UNSTRING tells no size.
    let too_small = |statement: &str, page: &str| format!("K cannot hold 21, 1 more than the size of R, as the POINTER of {statement} has to ({page})");
    for (dialect, expected) in [
        (Dialect::Ibm, vec![too_small("STRING", "SC27-8713-03, p. 458"), too_small("UNSTRING", "SC27-8713-03, p. 466")]),
        (Dialect::Iso1985, vec![too_small("STRING", "X3.23-1985, VI-131, syntax rule 5"), too_small("UNSTRING", "X3.23-1985, VI-136, syntax rule 5")]),
        (Dialect::Rm, vec![too_small("STRING", "RM/COBOL Language Reference 12, PDF p. 441")]),
        (Dialect::GnuCobol, vec![]),
    ] {
        assert_eq!(found_with(&data(20, "9"), &format!("{string} {unstring}"), Options::of(dialect)), expected, "{dialect:?}");
    }
}

/// [MF] "The DELIMITER IN phrase and the COUNT IN phrase can be specified only if the DELIMITED BY phrase is specified"
/// (HRLHLHPDFC0B).
#[test]
fn unstring_without_delimited_by_hrlhlhpdfc0b() {
    let needs = |word: &str, item: &str| format!("{word} IN {item} is in an UNSTRING without DELIMITED BY, which it needs (HRLHLHPDFC0B)");
    assert_eq!(found(ITEMS, "UNSTRING X INTO G1 COUNT IN N."), [needs("COUNT", "N")]);
    assert_eq!(found(ITEMS, "UNSTRING X INTO G1 DELIMITER IN A COUNT N T(1)."), [needs("DELIMITER", "A"), needs("COUNT", "N")]);
    check("UNSTRING X INTO G1 T(1) POINTER B TALLYING IN N.", &[]);
    let count = |page: &str| vec![needs("COUNT", "N").replace("HRLHLHPDFC0B", page)];
    for (dialect, expected) in [
        (Dialect::Ibm, count("SC27-8713-03, p. 467")), (Dialect::Iso1985, count("X3.23-1985, VI-136, syntax rule 6")),
        (Dialect::Rm, count("RM/COBOL Language Reference 12, PDF p. 448")), (Dialect::GnuCobol, vec![]),
    ] {
        assert_eq!(found_with("01 X PIC X(4).\n01 G1 PIC X(4).\n01 N PIC 9(4).", "UNSTRING X INTO G1 COUNT IN N.", Options::of(dialect)), expected, "{dialect:?}");
    }
}

/// [MF] The argument of REVERSE, UPPER-CASE, LOWER-CASE and TRIM is of letters or other characters, not a number.
#[test]
fn functions_of_characters_with_numbers_hrlhlhpdf71a_hrlhlhpdf71h_hrlhlhpdf70s_guid_9de0bf67() {
    for (name, page, ibm) in [("REVERSE", "HRLHLHPDF71A", 627), ("UPPER-CASE", "HRLHLHPDF71H", 663), ("LOWER-CASE", "HRLHLHPDF70S", 589), ("TRIM", "GUID-9DE0BF67", 657)] {
        for argument in ["N", "B", "P", "F", "123", "N + 1", "FUNCTION LENGTH(X)", "FUNCTION MAX(N 5)"] {
            let text = format!("{argument} is a number, but the argument of {name} has to be of letters or other characters ({page})");
            assert_eq!(found(ITEMS, &format!("DISPLAY FUNCTION {name}({argument}).")), [text]);
        }
        for argument in ["X", "A", "G", "NE", "N(1:2)", "T(2)", "'12'", "FUNCTION TRIM(X)", "FUNCTION MAX(X A)"] {
            assert_eq!(found(ITEMS, &format!("DISPLAY FUNCTION {name}({argument}).")), [""; 0], "{name} {argument}");
        }
        let number = format!("DISPLAY FUNCTION {name}(N).");
        let text = format!("N is a number, but the argument of {name} has to be of letters or other characters (SC27-8713-03, p. {ibm})");
        assert_eq!(found_with(ITEMS, &number, Options::of(Dialect::Ibm)), [text]);
        assert_eq!(found_with(ITEMS, &number, Options::of(Dialect::GnuCobol)), [""; 0], "{name}");
    }
}

/// [MF] A function of the user which has the name of one of these takes a number: the rule is that of the intrinsic function
/// (HRLHLHPDF71A, GUID-9DE0BF67). It is one where REPOSITORY names it, and else the intrinsic one, also with the definition in front
/// (HRLHLHCLANU013, MUF-015 of design/cases/mf-user-functions.tsv).
#[test]
fn functions_of_the_user_named_as_intrinsic_ones_hrlhlhpdf71a_guid_9de0bf67() {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let numbers = |source: &str| {
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        m.programs.iter().flat_map(|p| &p.issues).filter(|i| i.id == ids::STRING_ARGUMENT).count()
    };
    for name in ["TRIM", "REVERSE"] {
        let program = |repository: &str| format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n{repository}DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9(3).\n\
             PROCEDURE DIVISION.\nDISPLAY FUNCTION {name}(N).\nGOBACK.\nEND PROGRAM T.\n"
        );
        let function = format!(
            "IDENTIFICATION DIVISION.\nFUNCTION-ID. {name}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC 9(3).\n01 R PIC 9(3).\n\
             PROCEDURE DIVISION USING A RETURNING R.\nMOVE A TO R.\nGOBACK.\nEND FUNCTION {name}.\n"
        );
        assert_eq!(numbers(&program("")), 1, "{name}");
        assert_eq!(numbers(&program(&format!("REPOSITORY.\nFUNCTION {name} INTRINSIC.\n"))), 1, "{name}");
        assert_eq!(numbers(&program(&format!("REPOSITORY.\nFUNCTION {name}.\n"))), 0, "{name}");
        assert_eq!(numbers(&(function.clone() + &program(&format!("REPOSITORY.\nFUNCTION {name}.\n")))), 0, "{name}");
        assert_eq!(numbers(&(function.clone() + &program(""))), 1, "{name}");
        // With ENTCOBOL the word FUNCTION is enough (qve1742953075164 of Visual COBOL 12.0).
        let entcobol = "$SET DIALECT\"ENTCOBOL\" SOURCEFORMAT\"FREE\"\n".to_string();
        assert_eq!(numbers(&(entcobol.clone() + &function + &program(""))), 0, "{name}");
        assert_eq!(numbers(&(entcobol + &program(""))), 1, "{name}");
    }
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

/// [MF] A constant-name has the effect of its literal (HRLHLHCLANU014F005), so the rules of VALUE hold for it (HRLHLHPDF40R).
#[test]
fn constants_as_values_of_a_condition_name_hrlhlhclanu014f005() {
    let signed = "a numeric-edited item cannot have a numeric VALUE with a sign, only a signed numeric item can (HRLHLHPDF40R)";
    check_item("78 K VALUE -1.\n01 A PIC ZZ9-.\n 88 C VALUE K 1.", &[signed]);
    check_item("78 K VALUE 'X'.\n01 A PIC 9.\n 88 C VALUE K.", &["A is numeric, but 'X', a value of C, is not a number"]);
    check_item("78 K VALUE 5.\n78 L VALUE K + 5.\n01 A PIC 9.\n 88 C VALUE K L.", &["~A cannot have the value 10 of C"]);
    // A data item is none, in every dialect.
    let item = "N is no literal nor constant, which a VALUE clause needs";
    for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol, Dialect::Iso1985] {
        for values in ["N", "N THRU 'Z'", "'A' THRU N", "'A' FALSE N"] {
            let data = format!("01 N PIC X.\n01 A PIC X.\n 88 C VALUE {values}.");
            assert_eq!(found_with(&data, "CONTINUE.", Options::of(dialect)), [item], "{values}");
        }
    }
    check_item("78 K VALUE 2.\n78 T VALUE 'A'.\n01 A PIC 9.\n 88 C VALUE 1 K THRU 5.\n01 B PIC XX.\n 88 D VALUE T FALSE SPACES.", &[]);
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

/// FML-053, 126, 127: a name after NAME, TYPE and SUPPRESS of JSON and XML is of all occurrences: it "cannot be reference modified or
/// subscripted" (Enterprise COBOL 6.4 Language Reference SC27-8713-03, pp. 376, 377, 388, 389, 484, 485). So are the items of
/// CONVERTING, INDICATING and IGNORING: those of INDICATING have "the same dimension" (p. 387). The items which the statement
/// itself reads and writes need their subscripts, and so do items of another group and an indicator in other tables: `run` refuses them.
#[test]
fn names_of_json_and_xml_without_subscripts() {
    let data = "01 J PIC X(99).\n01 I PIC 9.\n01 G.\n 02 T OCCURS 2.\n  03 A PIC X.\n   88 A1 VALUE 'a' FALSE 'b'.\n   88 A2 VALUE 'c'.\n  03 B PIC X.\n 02 C PIC X.\n 02 S OCCURS 3.\n  03 D PIC X.\n\
                01 V.\n 02 VT OCCURS 2.\n  03 K PIC X.\n   88 K1 VALUE 'k'.\n 02 VS OCCURS 1.\n  03 K0 PIC X.";
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        let of = |statement: &str| found_with(data, statement, Options::of(dialect));
        for statement in [
            "JSON GENERATE J FROM G NAME OF T IS 'tt' A OF T IS 'aa'.",
            "JSON GENERATE J FROM G SUPPRESS A T WHEN SPACE.",
            "JSON GENERATE J FROM G CONVERTING A TO JSON BOOLEAN USING 'a'.",
            "JSON GENERATE J FROM G INDICATING B IS JSON NULL USING 'a' IN A.",
            "JSON PARSE J INTO G NAME OF T IS 'tt'.",
            "JSON PARSE J INTO G NAME OF G IS OMITTED A IS 'aa' SUPPRESS B T.",
            "JSON PARSE J INTO G CONVERTING A FROM JSON BOOLEAN USING 'a' AND 'b'.",
            "JSON PARSE J INTO G IGNORING JSON NULL FOR B.",
            // The condition-names are of A, and the indicator has as many tables with as many occurrences.
            "JSON GENERATE J FROM G CONVERTING A TO JSON BOOLEAN USING A1.",
            "JSON GENERATE J FROM G INDICATING B IS JSON NULL USING A1.",
            "JSON PARSE J INTO G CONVERTING A FROM JSON BOOLEAN USING A1 AND A2.",
            "JSON PARSE J INTO G INDICATING B IS JSON NULL USING 'Y' AND 'N' IN K.",
            "JSON PARSE J INTO G INDICATING B IS JSON NULL USING 'Y' AND 'N' IN D.",
            "XML GENERATE J FROM G NAME OF T IS 'tt' TYPE OF A IS ATTRIBUTE SUPPRESS B WHEN SPACE.",
        ] {
            assert!(!of(statement).iter().any(|t| t.contains("subscript")), "{dialect:?} {statement}: {:?}", of(statement));
        }
        for (statement, name) in [("JSON GENERATE J FROM T.", "T"), ("JSON GENERATE A FROM G.", "A"), ("JSON PARSE A INTO G.", "A"), ("JSON PARSE J INTO T SUPPRESS A.", "T"), ("XML GENERATE J FROM T.", "T"),
            ("JSON PARSE J INTO G INDICATING C IS JSON NULL USING 'Y' AND 'N' IN K.", "K"),
            ("JSON PARSE J INTO G INDICATING D IS JSON NULL USING 'Y' AND 'N' IN K.", "K"),
            ("JSON PARSE J INTO G INDICATING B IS JSON NULL USING 'Y' AND 'N' IN K0.", "K0"),
            ("JSON PARSE J INTO G INDICATING C IS JSON NULL USING K1.", "K1"),
            ("JSON GENERATE J FROM G INDICATING B IS JSON NULL USING 'a' IN K.", "K"),
            ("JSON GENERATE J FROM G CONVERTING A TO JSON NULL USING K.", "K"),
            ("JSON GENERATE J FROM G CONVERTING A TO JSON BOOLEAN USING K1.", "K1"),
            ("JSON GENERATE J FROM G CONVERTING K TO JSON BOOLEAN USING 'a'.", "K"),
            ("JSON GENERATE J FROM G NAME OF K IS 'kk'.", "K"),
            ("JSON GENERATE J FROM G SUPPRESS K.", "K"),
            ("JSON PARSE J INTO G SUPPRESS K.", "K"),
            ("JSON PARSE J INTO G IGNORING JSON NULL FOR K.", "K"),
            ("XML GENERATE J FROM G TYPE OF K IS ELEMENT.", "K"),
        ] {
            assert!(of(statement).contains(&format!("~{name} needs 1 subscript, but has none")), "{dialect:?} {statement}: {:?}", of(statement));
        }
    }
}

/// FML-054, 128: COUNT, COUNT-MAX and COUNT-MIN are of a table, whose "subscripting is prohibited in this context" (RM/COBOL Language
/// Reference Manual, second edition, pp. 14, 516), also of a table in a table. HIGHEST-VALUE and the others are of an item.
#[test]
fn counts_of_a_table_in_rm_pp_14_516() {
    let data = "01 N PIC 9(4).\n01 G.\n 02 T OCCURS 2.\n  03 I PIC 9 OCCURS 3.";
    let of = |statement: &str| found_with(data, statement, Options::of(Dialect::Rm));
    for register in ["COUNT", "COUNT-MAX", "COUNT-MIN"] {
        for name in ["OF T", "IN T", "OF T OF G", "OF I", "OF I IN T"] {
            assert_eq!(of(&format!("MOVE {register} {name} TO N.")), [""; 0], "{register} {name}");
        }
    }
    assert_eq!(of("MOVE HIGHEST-VALUE OF I TO N."), ["~I needs 2 subscripts, but has none"]);
    assert_eq!(of("MOVE I TO N."), ["~I needs 2 subscripts, but has none"]);
}

/// OWP-060 to 091 (HRLHLHCLANU045F005): each statement with each kind of item, for Micro Focus, IBM and GnuCOBOL. The findings on an element
/// whose subscript has a reference modification are those of the plain form, with the same certainty, so the status of `check` is the same
/// too. The rows of `own_part_pairs.tsv` are those which differed before; all other pairs are compared as well.
#[test]
fn a_part_in_a_subscript_changes_no_finding_hrlhlhclanu045f005() {
    const PLAIN: &str = "FUNCTION NUMVAL (Q)";
    const INNER: &str = "FUNCTION NUMVAL (P (1:1))";
    let table = include_str!("own_part_pairs.tsv").replace('\r', "");
    let of = |mark: &str| table.lines().filter_map(|l| l.split_once('\t')).filter(|(m, _)| *m == mark).map(|(_, l)| l.split('\t').collect::<Vec<_>>()).collect::<Vec<_>>();
    let (statements, kinds, rows) = (of("S"), of("K"), of("P"));
    assert_eq!((statements.len(), kinds.len()), (101, 13));
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let parser = CobolParser::new(config).unwrap();
    // The findings of each statement: whether it is a problem, and its text.
    let told = |kind: &str, dialect: Dialect, subscript: &str| {
        let head = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL. SELECT F ASSIGN TO \"NOFILE.DAT\".\n\
             DATA DIVISION.\nFILE SECTION.\nFD F.\n01 FR PIC X(5).\nWORKING-STORAGE SECTION.\n01 P PIC X(3) VALUE \"231\".\n01 Q PIC X VALUE \"2\".\n\
             01 N PIC 9(4) VALUE 1.\n01 V PIC 9V9 VALUE 1.5.\n01 ED PIC ZZ9 VALUE \"  1\".\n01 AA PIC A(3) VALUE \"abc\".\n01 TX PIC X(9) VALUE \"aXbXc\".\n\
             01 BIG PIC X(30) VALUE \"aXbXc\".\n01 PTR POINTER.\n01 GS VALUE \"abc\". 05 SX PIC X OCCURS 3.\n01 GI. 05 IX PIC X OCCURS 3 INDEXED BY J.\n\
             01 GT. 05 E {kind}\nLINKAGE SECTION.\n01 LK PIC X.\nPROCEDURE DIVISION.\n"
        );
        let first = head.lines().count() + 1;
        // One line for each, with a paragraph of its own where it has one.
        let lines = statements.iter().enumerate().map(|(i, s)| s[1].replace("A1", &format!("A{i}")).replace('@', &format!(" ({subscript})")));
        let source = format!("{head}{}\nSTOP RUN.\nEND PROGRAM M.\n", lines.collect::<Vec<_>>().join("\n"));
        let results = parser.parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(dialect));
        let mut found = vec![Vec::new(); statements.len()];
        let mut add = |line: usize, certainty: Certainty, text: &str| {
            if let Some(at) = line.checked_sub(first).filter(|&at| at < statements.len()) {
                found[at].push((certainty == Certainty::Sure, text.replace(subscript, "@")));
            }
        };
        m.programs[0].issues.iter().for_each(|i| add(i.node.line() as usize, i.certainty, &i.text));
        let units: Vec<calls::Unit<usize>> = calls::summarize(&m).iter().map(|u| u.at(&|n| n.line() as usize)).collect();
        calls::link(&[units])[0].iter().for_each(|f| add(f.place, f.certainty, &f.text));
        found.iter_mut().for_each(|f| f.sort());
        found
    };
    let mut count = std::collections::BTreeMap::new();
    let mut wrong = Vec::new();
    for (name, dialect) in [("MF", Dialect::MicroFocus), ("IBM", Dialect::Ibm), ("GC", Dialect::GnuCobol)] {
        for kind in &kinds {
            let (plain, inner) = (told(kind[1], dialect, PLAIN), told(kind[1], dialect, INNER));
            let place = |statement: &str| statements.iter().position(|s| s[0] == statement);
            wrong.extend((0..statements.len()).filter(|&i| plain[i] != inner[i]).map(|i| format!("{name} {} {}: {:?} instead of {:?}", kind[0], statements[i][0], inner[i], plain[i])));
            for row in rows.iter().filter(|r| r[2] == name && r[3].split("; ").any(|k| k == kind[0])) {
                let at = place(row[1]).unwrap_or_else(|| panic!("no statement {}", row[1]));
                *count.entry(row[0]).or_insert(0) += 1;
                // Valid ones have no problem, and those which stop or are told as a problem have one.
                let is_problem = plain[at].iter().any(|(is_sure, _)| *is_sure);
                let is_right = match row[0] {
                    "OWP-060" | "OWP-061" | "OWP-062" | "OWP-063" | "OWP-064" | "OWP-065" | "OWP-066" | "OWP-067" | "OWP-068" => !is_problem,
                    "OWP-090" | "OWP-091" => true,
                    _ => is_problem,
                };
                if !is_right {
                    wrong.push(format!("{} {name} {} {}: {:?}", row[0], kind[0], row[1], plain[at]));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // A pair with a statement, a dialect or a kind which is not there would not be counted.
    let expected = [
        ("OWP-060", 38), ("OWP-061", 45), ("OWP-062", 15), ("OWP-063", 30), ("OWP-064", 19), ("OWP-065", 67), ("OWP-066", 7), ("OWP-067", 16), ("OWP-068", 121),
        ("OWP-070", 33), ("OWP-071", 21), ("OWP-072", 10), ("OWP-073", 6), ("OWP-074", 1), ("OWP-080", 64), ("OWP-081", 14), ("OWP-082", 24), ("OWP-083", 28),
        ("OWP-084", 39), ("OWP-085", 21), ("OWP-086", 30), ("OWP-087", 6), ("OWP-088", 2), ("OWP-090", 127), ("OWP-091", 546),
    ];
    assert_eq!(count.into_iter().collect::<Vec<_>>(), expected);
}

/// INTO of READ and RETURN is a MOVE of the record, if the file has one description of it (Enterprise COBOL 6.5 Language Reference, pp. 417, 418,
/// 438 and 444; HRLHLHPDFB02 and HRLHLHPDFA02, rules 3a to 3c; X3.23-1985 VI-104 and VII-45): what cannot be moved is told as of MOVE. Not where it
/// is a move of groups, by RECORD VARYING (HRLHLHPDFB04) or NOIOCONV (HRCDRHCDIR3U), nor for GnuCOBOL, which moves characters.
#[test]
fn into_as_move() {
    let with = |select: &str, clauses: &str, records: &str, to: &str, options: Options| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'f'{select}.\n\
             SELECT S ASSIGN TO 's'.\nDATA DIVISION.\nFILE SECTION.\nFD F{clauses}.\n{records}\nSD S.\n01 SR PIC A(4).\nWORKING-STORAGE SECTION.\n01 T {to}.\n\
             PROCEDURE DIVISION.\nP1.\nOPEN INPUT F. READ F INTO T. CLOSE F.\nSORT S ON ASCENDING KEY SR USING F OUTPUT PROCEDURE P2. STOP RUN.\n\
             P2.\nRETURN S INTO T AT END CONTINUE.\n"
        );
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let results = parser.parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), options);
        let issues = m.programs[0].issues.iter().filter(|i| i.text.contains(" INTO moves "));
        issues.map(|i| format!("{}{}", if i.certainty == Certainty::Sure { "" } else { "~" }, i.text)).collect::<Vec<_>>()
    };
    let (ibm, mf, iso) = (|| Options::of(Dialect::Ibm), || Options::of(Dialect::MicroFocus), || Options::of(Dialect::Iso1985));
    let x = "a record with PICTURE X is moved as an integer";
    let group = "a record which is a group is moved as its characters";
    let read = |what: &str, to: &str, remedy: &str| format!("R is {what}, so it cannot be moved to T, which is {to}: READ INTO moves the record as MOVE does; {remedy}");
    let returned = format!("SR is alphabetic, so it cannot be moved to T, which is numeric: RETURN INTO moves the record as MOVE does; {x}");
    for options in [ibm, mf] {
        assert_eq!(with("", "", "01 R PIC A(4).", "PIC 9(4)", options()), [read("alphabetic", "numeric", x), returned.clone()]);
        assert_eq!(with("", "", "01 R PIC 9(4).", "PIC A(4)", options()), [read("numeric", "alphabetic", group)]);
        assert_eq!(with("", "", "01 R PIC XBXX.", "PIC ZZ9.9", options())[0], read("alphanumeric-edited", "numeric-edited", x));
        // Characters, a group, several descriptions, and RECORD VARYING: nothing. RECORD CONTAINS is not VARYING.
        for (clauses, records) in [("", "01 R PIC X(4)."), ("", "01 R.\n 05 RA PIC A(4)."), ("", "01 R PIC A(4).\n01 R2 PIC A(4)."), (" RECORD VARYING FROM 1 TO 4", "01 R PIC A(4).")] {
            assert_eq!(with("", clauses, records, "PIC 9(4)", options()), [returned.clone()], "{clauses} {records}");
        }
        assert_eq!(with("", " RECORD CONTAINS 4 CHARACTERS", "01 R PIC A(4).", "PIC 9(4)", options()).len(), 2);
    }
    // Decimals and floating point into characters: the table of Micro Focus leaves them to the lowering.
    assert_eq!(with("", "", "01 R PIC 9(3)V9.", "PIC X(4)", ibm()), [read("a number with decimals", "alphanumeric", group)]);
    assert_eq!(with("", "", "01 R COMP-1.", "PIC X(4)", ibm()), [read("floating point", "alphanumeric", group)]);
    // Lines: the RECORD clause does not count for Micro Focus (HRLHLHPDF40I).
    let lines = " ORGANIZATION LINE SEQUENTIAL";
    assert_eq!(with(lines, " RECORD VARYING FROM 1 TO 4", "01 R PIC A(4).", "PIC 9(4)", mf()), [read("alphabetic", "numeric", x), returned.clone()]);
    assert_eq!(with(lines, " RECORD VARYING FROM 1 TO 4", "01 R PIC A(4).", "PIC 9(4)", ibm()), [returned.clone()]);
    // NOIOCONV is for READ, not for RETURN.
    let directives = std::sync::Arc::new(Directives { outside: vec!["NOIOCONV".into()], ..Default::default() });
    let no_conversion = Options { directives, ..mf() };
    assert_eq!(with("", "", "01 R PIC A(4).", "PIC 9(4)", no_conversion), [returned.clone()]);
    // The table of ISO:1985 is only assumed. GnuCOBOL moves characters.
    assert!(with("", "", "01 R PIC A(4).", "PIC 9(4)", iso()).iter().all(|t| t.starts_with('~')));
    assert_eq!(with("", "", "01 R PIC A(4).", "PIC 9(4)", Options::of(Dialect::GnuCobol)), [""; 0]);
    // Their manuals were not read for INTO: nothing is told, though MOVE is a problem there.
    for dialect in [Dialect::Rm, Dialect::Fujitsu, Dialect::Hitachi] {
        assert_eq!(with("", "", "01 R PIC A(4).", "PIC 9(4)", Options::of(dialect)), [""; 0]);
        assert_eq!(found_with(ITEMS, "MOVE A TO N.", Options::of(dialect)), ["A is alphabetic, so it cannot be moved to N, which is numeric"]);
    }
    // A numeric-edited record, and an index data item, which no MOVE has (HRLHLHPDFA02; p. 417).
    for options in [ibm, mf] {
        assert_eq!(with("", "", "01 R PIC ZZ9.", "PIC A(4)", options()), [read("numeric-edited", "alphabetic", group)]);
        assert_eq!(with("", "", "01 R INDEX.", "PIC X(4)", options()).len(), 1);
    }
}

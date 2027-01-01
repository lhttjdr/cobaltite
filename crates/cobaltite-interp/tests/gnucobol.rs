//! Where programs do something else by the rules of GnuCOBOL than by those of
//! IBM. All of it is what cobc 3.2 makes of them with its default
//! configuration.

use cobaltite_interp::{run, run_in, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::Dialect;

/// These rules, but DISPLAY shows numbers so that they can be read.
fn readable(rules: std::sync::Arc<cobaltite_semantics::Rules>) -> std::sync::Arc<cobaltite_semantics::Rules> {
    let mut rules = (*rules).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    rules.into()
}

fn lowered(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with(source, readable(cobaltite_semantics::Rules::of(dialect)))
}

fn lowered_with(source: &str, rules: std::sync::Arc<cobaltite_semantics::Rules>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.clone(), ..cobaltite_semantics::Options::of(Dialect::GnuCobol) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What it displays, and then what is wrong, if anything.
fn outcome(source: &str, dialect: Dialect, mut input: &[u8]) -> String {
    let mut out = Vec::new();
    let world = World { input: &mut input, out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let programs = lowered(source, dialect).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let result = run_in(&programs, world);
    let mut text = String::from_utf8(out).unwrap();
    if let Err(e) = result {
        match e {
            Failure::Program { text: wrong, .. } => text += &wrong,
            other => panic!("{other}"),
        }
    }
    text
}

/// A path in the temporary folder which no other call gives. The tests of
/// this file run as threads of one process, so the process id alone does not
/// keep two tests from writing one file: `rewritten_lines` once read a record
/// with X'FF' which another test was writing.
fn temporary(name: &str) -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::env::temp_dir().join(format!("cobaltite-gnucobol-{}-{n}-{name}", std::process::id()))
}

fn source(data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    )
}

#[track_caller]
fn check(data: &str, procedure: &str, gnucobol: &str, ibm: &str) {
    let text = source(data, procedure);
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), gnucobol, "{procedure}");
    assert_eq!(outcome(&text, Dialect::Ibm, b""), ibm, "{procedure}");
}

/// The digits for GnuCOBOL are those of cobc 3.2.
#[test]
fn exponents() {
    let data = "01 X PIC S9(5)V9(6).\n01 L PIC S9(5)V9(30).\n01 A PIC S9 VALUE -3.\n01 TWO PIC 9 VALUE 2.\n01 H PIC 9V9 VALUE .5.\n\
                01 N PIC S9 VALUE -2.\n01 Z PIC 9 VALUE 0.\n01 P PIC 99 VALUE 40.\n01 D PIC 9V9 VALUE 1.1.\n01 E PIC 9V99 VALUE 2.";
    let same = |expression: &str, expected: &str| {
        check(data, &format!("COMPUTE X = {expression} DISPLAY X."), &format!("{expected}\n"), &format!("{expected}\n"));
    };
    same("A ** TWO", "+00009.000000");
    same("A ** 3", "-00027.000000");
    same("A ** N", "+00000.111111");
    same("A ** -3", "-00000.037037");
    same("A ** 0", "+00001.000000");
    same("A ** E", "+00009.000000");
    same("D ** -2", "+00000.826446");
    same("Z ** Z", "+00001.000000");
    same("4 ** H + 1", "+00003.000000");
    // That of IBM is rounded, as it is in floating point.
    check(data, "COMPUTE X = TWO ** H DISPLAY X.", "+00001.414213\n", "+00001.414214\n");
    let digits = |expression: &str, expected: &str| {
        let text = source(data, &format!("COMPUTE L = {expression} DISPLAY L."));
        assert_eq!(outcome(&text, Dialect::GnuCobol, b""), format!("{expected}\n"), "{expression}");
    };
    digits("TWO ** H", "+00001.414213562373095048801688724209");
    digits("12 ** -1.5", "+00000.024056261216234406854547865854");
    digits("D ** (P + 60)", "+13780.612339822270184118337172089636");
    digits("10 ** 0.3 * 1000 / 1000", "+00001.995262314968879601352455396739");
    // IBM has all digits before those after the sixth decimal, which X has, are cut off.
    let ibm = |expression: &str, expected: &str| {
        let text = source(data, &format!("COMPUTE X = {expression} DISPLAY X."));
        assert_eq!(outcome(&text, Dialect::Ibm, b""), format!("{expected}\n"), "{expression}");
    };
    ibm("D ** TWO", "+00001.210000");
    ibm("D ** P", "+00045.259255");
    ibm("D ** 40", "+00045.259255");
    ibm("1.01 ** 101 * 100000", "+73186.100000");
    ibm("D ** N", "+00000.826446");
    ibm("1 ** 12345", "+00001.000000");
    ibm(".5 ** 12345", "+00000.000000");
    // GnuCOBOL goes from right to left, and IBM from left to right.
    check(data, "COMPUTE X = 2 ** 3 ** 2 DISPLAY X.", "+00512.000000\n", "+00064.000000\n");
    // What has no value.
    let checked = |expression: &str, gnucobol: &str, ibm: &str| {
        let text = format!("MOVE 7 TO X COMPUTE X = {expression} ON SIZE ERROR DISPLAY 'SE' END-COMPUTE DISPLAY X.");
        check(data, &text, &format!("{gnucobol}\n"), &format!("{ibm}\n"));
    };
    checked("Z ** Z", "SE\n+00001.000000", "SE\n+00007.000000");
    checked("Z ** N", "+00000.000000", "SE\n+00007.000000");
    checked("A ** H", "SE\n+00007.000000", "SE\n+00007.000000");
    checked("TWO ** P", "SE\n+00007.000000", "SE\n+00007.000000");
    check(data, "MOVE 7 TO X COMPUTE X = A ** H DISPLAY X.", "+00007.000000\n", "+00001.732051\n");
    check(data, "COMPUTE X = Z ** N DISPLAY X.", "+00000.000000\n", "division by zero");
    check(data, "IF A ** H > 1 DISPLAY 'Y'.", "this power has no value", "Y\n");
    let refused = |expression: &str, dialect, expected: &str| {
        let errors = lowered(&source(data, &format!("COMPUTE X = {expression}.")), dialect).unwrap_err();
        assert!(errors[0].contains(expected), "{expression}: {errors:?}");
    };
    refused("TWO ** (1 / 2)", Dialect::Ibm, "an exponent with a division or ** in it");
    refused("TWO ** 1234567890", Dialect::Ibm, "an exponent with more than nine digits");
    refused("FUNCTION MOD(TWO ** H 2)", Dialect::GnuCobol, "in an argument of a function");
}

#[test]
fn numbers_from_edited_items() {
    let data = "01 N PIC S9(5)V99.\n01 X PIC X(9).\n";
    let test = |picture: &str, number: &str, expected: &str| {
        let data = format!("{data}01 E PIC {picture}.\n01 F PIC -(5)9.99.");
        let text = format!("MOVE {number} TO E MOVE E TO N F DISPLAY N F.");
        let expected = format!("{expected}\n");
        check(&data, &text, &expected, &expected);
    };
    test("$(4)9.99CR", "-123.45", "-00123.45  -123.45");
    test("$(4)9.99CR", "1.5", "+00001.50     1.50");
    test("--9B.99B99/99", "-42.9876", "-00042.98   -42.98");
    test("ZZZPP", "1234", "+01200.00  1200.00");
    test("**,**9.99-", "-1234.5", "-01234.50 -1234.50");
    test("**.**", "0", "+00000.00     0.00");
    test("ZZZ", "0", "+00000.00     0.00");
    test("+++9", "-12", "-00012.00   -12.00");
    // It has to be a number which was edited. cobc takes the digits it finds.
    let wrong = "E does not have a valid number in it, but X\"412031\"";
    check(&format!("{data}01 E PIC ZZ9."), "MOVE 'A 1' TO E(1:3) MOVE E TO N.", wrong, wrong);
    let text = source(&format!("{data}01 E PIC X/X."), "MOVE E TO N.");
    let errors = lowered(&text, Dialect::Ibm).unwrap_err();
    assert!(errors.iter().any(|e| e == "not supported: moving the alphanumeric-edited E to a number"), "{errors:?}");
}

#[test]
fn initialize_by_items() {
    let data = "01 G.\n05 A PIC 9(4).\n05 B PIC $$$9.99.\n05 C PIC X(4).\n05 D PIC XX/XX.\n05 E PIC A(4).\n05 T OCCURS 2.\n\
                10 F PIC S9(3) COMP-3.\n10 H PIC X(3).\n10 FILLER PIC X VALUE 'f'.\n05 R PIC 99 VALUE 11.\n05 Q REDEFINES R PIC XX.\n\
                01 N PIC S9(3)V9 VALUE -12.5.\n01 X PIC X(6) VALUE 'abcdef'.\n01 Y PIC ZZ9.9 VALUE ' 17.5'.\n01 Z PIC X(3) VALUE 'ABC'.";
    let test = |replacing: &str, expected: &str| {
        let text = format!("MOVE SPACES TO G INITIALIZE G REPLACING {replacing} DISPLAY A '|' B '|' C '|' D '|' E '|' H(2) '|' G(36:1) '|' R.");
        check(data, &text, &format!("{expected}\n"), &format!("{expected}\n"));
    };
    test("NUMERIC DATA BY N", "0012|       |    |     |    |   | |12");
    test("NUMERIC BY Y NUMERIC-EDITED BY N ALPHANUMERIC BY X ALPHANUMERIC-EDITED BY 'wxyz' ALPHABETIC BY Z",
        "0017| $12.50|abcd|wx/yz|ABC |abc| |17");
    check(data, "MOVE SPACES TO G INITIALIZE T(2) REPLACING NUMERIC BY N DISPLAY F(2) H(2) H(1) '|'.", "-012      |\n", "-012      |\n");
    let table = "01 K PIC 9.\n01 N PIC 9.\n01 G.\n05 T PIC 9 OCCURS 1 TO 3 DEPENDING ON K.";
    let errors = lowered(&source(table, "INITIALIZE G REPLACING NUMERIC BY N."), Dialect::GnuCobol).unwrap_err();
    assert_eq!(errors, ["not supported: INITIALIZE with an item after BY for G, which is of variable length"]);
}

/// INSPECT does not see the sign, and leaves it as it is.
#[test]
fn inspect_with_signs() {
    for sign in ["", " SIGN LEADING", " SIGN TRAILING SEPARATE", " SIGN LEADING SEPARATE"] {
        let data = format!("01 A PIC S9(5) VALUE -12345{sign}.\n01 N PIC 99 VALUE 0.\n01 M PIC 99 VALUE 0.\n01 F PIC S9 VALUE -3.");
        let test = |statement: &str, digits: &str| {
            let shown = if sign == " SIGN TRAILING SEPARATE" { format!("{digits}-") } else { format!("-{digits}") };
            let text = format!("INSPECT A {statement} DISPLAY A N M.");
            let expected = |counts: &str| format!("{shown}{counts}\n");
            let counts = if statement.starts_with("TALLYING N") { "0104" } else { "0000" };
            check(&data, &text, &expected(counts), &expected(counts));
        };
        test("TALLYING N FOR ALL '5' M FOR CHARACTERS", "12345");
        test("TALLYING M FOR ALL '-' 'u' 'q'", "12345");
        test("REPLACING ALL '5' BY '7' '1' BY '0'", "02347");
        test("REPLACING CHARACTERS BY '7' AFTER '2'", "12777");
        test("CONVERTING '12345' TO '67890'", "67890");
        let wrong = "A has a sign, and can only get digits from INSPECT";
        check(&data, "INSPECT A REPLACING ALL '5' BY 'X'.", wrong, wrong);
        // An item in a phrase: IBM does not see its sign, and GnuCOBOL finds its bytes.
        let text = source(&data, "INSPECT A REPLACING ALL F BY '9'.");
        assert_eq!(lowered(&text, Dialect::GnuCobol).unwrap_err(), ["not supported: F in a phrase of INSPECT, as it has a sign"]);
        let text = source(&data, "INSPECT A REPLACING ALL F BY '9' INSPECT A TALLYING N FOR ALL '9' DISPLAY N.");
        assert_eq!(outcome(&text, Dialect::Ibm, b""), "01\n");
    }
}

#[test]
fn stop_with_a_literal() {
    let text = source("01 X PIC X(3).", "DISPLAY 'a' NO ADVANCING STOP 'HELLO' STOP 7 STOP -1.5 STOP ZERO STOP QUOTE ACCEPT X DISPLAY X STOP 'END' DISPLAY 'z'.");
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        // A line for each, and after the last one the program goes on at once.
        assert_eq!(outcome(&text, dialect, b"1\n\n3\n4\n5\n6\n"), "aHELLO\n7\n-1.5\n0\n\"\n6  \nEND\nz\n");
    }
    let all = source("01 X PIC X(3).", "STOP ALL 'A'.");
    assert!(lowered(&all, Dialect::Ibm).is_err());
}

#[test]
fn intermediate_results() {
    let data = "01 N PIC 9(3)V99 VALUE 0.\n01 A PIC 9(18) VALUE 999999999999999999.\n01 Z PIC 9 VALUE 0.\n01 R PIC 9 VALUE 3.";
    check(data, "COMPUTE N = 10 / 4 * 4 DISPLAY N.", "010.00\n", "010.00\n");
    check(data, "COMPUTE N = 1 / 3 * 3 DISPLAY N COMPUTE N ROUNDED = 1 / 3 * 3 DISPLAY N.", "000.99\n001.00\n", "000.99\n001.00\n");
    check(data, "COMPUTE N = 1 / 3 * 1000 DISPLAY N.", "333.33\n", "330.00\n");
    check(data, "COMPUTE N = A * A / A / A ON SIZE ERROR DISPLAY 'SE' END-COMPUTE DISPLAY N.", "001.00\n", "000.00\n");
    check(data, "IF 1 / 3 * 3 = 1 DISPLAY 'Y' ELSE DISPLAY 'N'.", "N\n", "N\n");
    // Without ON SIZE ERROR.
    check(data, "COMPUTE N = 1 / Z DISPLAY N.", "000.00\n", "division by zero");
    // The quotient is too large.
    check(data, "DIVIDE 23 BY 2 GIVING Z REMAINDER R ON SIZE ERROR DISPLAY 'SE' END-DIVIDE DISPLAY Z R.", "SE\n01\n", "SE\n03\n");
}

#[test]
fn approximations() {
    let data = "01 N PIC S9(2)V9(5).\n01 L PIC 9V9(35).";
    let both = |e: &str, gnucobol: &str, ibm: &str| {
        check("01 N PIC S9(2)V9(5).", &format!("COMPUTE N = {e} DISPLAY N."), &format!("{gnucobol}\n"), &format!("{ibm}\n"));
    };
    both("FUNCTION SQRT(2) * FUNCTION SQRT(2)", "+01.99999", "+02.00000");
    both("FUNCTION MEAN(1 2 4) * 3", "+06.99999", "+07.00000");
    both("FUNCTION VARIANCE(1 2 4) * 9", "+14.00000", "+14.00000");
    both("FUNCTION EXP(1)", "+02.71828", "+02.71828");
    both("FUNCTION LOG(2)", "+00.69314", "+00.69315");
    let text = source(data, "COMPUTE L = FUNCTION PI DISPLAY L COMPUTE L = FUNCTION STANDARD-DEVIATION(1 2 4) DISPLAY L.");
    let expected = "3.14159265358979323846264338327950288\n1.24721912892464712852791624410551643\n";
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), expected);
}

#[test]
fn data_without_values() {
    let data = "01 G.\n 02 A PIC X(2).\n 02 T OCCURS 2.\n  03 B PIC S9(2) COMP-3.\n  03 C PIC 9.\n 02 FILLER PIC ZZ9.\n 02 D PIC X/X.\n\
                 02 V PIC X(2) VALUE 'v'.\n01 H VALUE 'h'.\n 02 H1 PIC 9(2).\n01 X PIC X(2).\n01 Y REDEFINES X PIC 9(2).";
    let zeros = "\0\0\0\0\0\0\0\0\0\0\0\0\0\0v ";
    check(data, "DISPLAY G DISPLAY H '[' X ']'.", "  \0\x0C0\0\x0C0  0 / v \nh [  ]\n", &format!("{zeros}\nh [\0\0]\n"));
}

/// With -std=mf all is spaces, whatever it is. Only items with SIGN SEPARATE are
/// zero, and what is EXTERNAL or in a file is LOW-VALUES.
#[test]
fn data_without_values_as_spaces() {
    let data = "01 A. 02 A1 PIC X. 02 A2 PIC S9(3) COMP-3. 02 A3 PIC S9(4) COMP. 02 A4 COMP-2. 02 A5 PIC 9 VALUE 5. 02 A6 INDEX.\n\
                01 B. 02 B1 OCCURS 2. 03 B2 PIC X. 03 B3 PIC S9 SIGN LEADING SEPARATE. 03 B4 PIC 9 VALUE 7.\n\
                01 C PIC X(3). 01 C1 REDEFINES C PIC X(5). 01 D PIC X(3). 01 D1 REDEFINES D. 02 D2 PIC S99 SIGN TRAILING SEPARATE.\n\
                01 V VALUE 'v'. 02 V1 PIC S9 SIGN LEADING SEPARATE. 02 V2 PIC 9.\n\
                01 E EXTERNAL. 02 E1 PIC 99 VALUE 12. 02 E2 PIC S9 SIGN LEADING SEPARATE.\n\
                01 T. 02 T1 PIC 9 OCCURS 1 TO 4 DEPENDING ON N INDEXED BY I. 01 N PIC 9 VALUE 4.\n\
                LOCAL-STORAGE SECTION. 01 L PIC 9(2). 01 M PIC S99 SIGN TRAILING SEPARATE.";
    let text = source(data, "DISPLAY A '.' B '.' C1 '.' D '.' V '.' E '.' T '.' L '.' M '.' I ' ' RETURN-CODE.");
    let names = ["GC".to_string(), "GC+MF".to_string()];
    let rules = std::sync::Arc::new(cobaltite_semantics::Rules::load(&names, std::path::Path::new("")).unwrap());
    let mut out = Vec::new();
    run(&lowered_with(&text, rules).unwrap(), &mut out, &mut Vec::new()).unwrap();
    let expected = format!("{}5    . +07 +07.   \0\0.   .v  .\0\0\0\0.    .  .00+.+538976288 +000000000\n", " ".repeat(13));
    assert_eq!(String::from_utf8(out).unwrap(), expected);
}

/// With -std=acu cobc has `console-is-crt: yes` (its acu-strict.conf; rules/GC+ACU.toml), so DISPLAY
/// without UPON or UPON CONSOLE is on the screen, and ACCEPT from the console as well (run.accept): this
/// was not measured, so they are refused. DISPLAY UPON SYSOUT runs; with -std=rm (`console-is-crt: no`)
/// DISPLAY runs and ACCEPT, on the screen by accept-auto, is refused.
#[test]
fn console_is_crt_of_gc_acu() {
    let lowered_by = |std: &str, procedure: &str| {
        let names = ["GC".to_string(), std.to_string()];
        let rules = std::sync::Arc::new(cobaltite_semantics::Rules::load(&names, std::path::Path::new("")).unwrap());
        lowered_with(&source("01 A PIC X(3) VALUE 'ABC'.", procedure), rules)
    };
    for procedure in ["DISPLAY A.", "DISPLAY A UPON CONSOLE."] {
        let errors = lowered_by("GC+ACU", procedure).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("which is on the screen with console-is-crt")), "{procedure}: {errors:?}");
    }
    let mut out = Vec::new();
    run(&lowered_by("GC+ACU", "DISPLAY A UPON SYSOUT.").unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(out, b"ABC\n");
    let mut out = Vec::new();
    run(&lowered_by("GC+RM", "DISPLAY A.").unwrap(), &mut out, &mut Vec::new()).unwrap();
    assert_eq!(out, b"ABC\n");
    for std in ["GC+ACU", "GC+RM"] {
        let errors = lowered_by(std, "ACCEPT A.").unwrap_err();
        assert!(errors.iter().any(|e| e.contains("there is no rule for run.accept")), "{std}: {errors:?}");
    }
}

#[test]
fn integers() {
    let data = "01 X PIC X(12).\n01 N PIC 9(2).\n01 A PIC S9(2)V9 COMP-5 VALUE -1.5.\n01 I INDEX.\n01 L PIC 9(38) VALUE 1.";
    let text = source(data, "DISPLAY RETURN-CODE ' ' I ' ' A ' ' L DISPLAY LENGTH OF X FUNCTION LENGTH(X) MOVE LENGTH OF X TO X DISPLAY X.");
    let one = format!("{}1", "0".repeat(37));
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), format!("+000000000 +000000000 -00015 {one}\n1212\n12          \n"));
    let data = "01 X PIC X(12).\n01 N PIC 9(2).";
    check(data, "DISPLAY LENGTH OF X COMPUTE N = LENGTH OF X + 1 DISPLAY N.", "12\n13\n", "000000012\n13\n");
}

/// The whole of a group is changed by MOVE and INITIALIZE only.
/// What is moved to and from a group is not converted.
/// [GC] Several literals count as their sum (run.literals-of-add = together): only GnuCOBOL uses the rule.
#[test]
fn literals_of_add() {
    let data = "01 N PIC 9(4) COMP-5.";
    check(data, "MOVE 5 TO N SUBTRACT 4 3 FROM N DISPLAY N.", "65534\n", "00002\n");
}

#[test]
fn moving_groups() {
    let data = "01 G4.\n 05 GA PIC X(4) VALUE '1234'.\n01 G8.\n 05 GB PIC X(8) VALUE 'ABCDEFGH'.\n\
        01 V.\n 05 N5 PIC 9(5).\n 05 S5 PIC S9(3)V99.\n 05 C3 PIC S9(5) COMP-3.\n 05 B4 PIC 9(4) COMP.\n\
        01 E PIC ZZ9.99.\n01 J PIC X(6) JUSTIFIED RIGHT.\n01 X PIC X/XX.\n01 T.\n 05 TA PIC X(8).\n01 N PIC 9(5).";
    let procedure = "MOVE G4 TO E J X. DISPLAY '[' E '][' J '][' X ']'.
        MOVE G8 TO J. DISPLAY '[' J ']'.
        MOVE G4 TO N5 S5. DISPLAY '[' V(1:10) ']'.
        MOVE G8 TO C3 B4. DISPLAY '[' V(11:5) ']'.
        MOVE 1 TO N5. MOVE -1.25 TO S5.
        MOVE N5 TO T. DISPLAY '[' T ']'. MOVE S5 TO T. DISPLAY '[' T ']'.
        MOVE C3 TO T. DISPLAY '[' T ']'. MOVE S5 TO T E. DISPLAY '[' T '][' E ']'.
        MOVE G4(1:2) TO N. DISPLAY N.";
    let out = "[1234  ][  1234][1234]\n[CDEFGH]\n[1234 1234 ]\n[ABCAB]\n[00001   ]\n[0012u   ]\n[ABC     ]\n[0012u   ][  1.25]\n00012\n";
    check(data, procedure, out, out);
}

/// Also if it is in floating point.
#[test]
fn moving_groups_and_floating_point() {
    let data = "01 D COMP-2 VALUE 1.5.\n01 D2 COMP-2 VALUE 7.\n01 G.\n 05 GA PIC X(10).\n\
        01 H.\n 05 HA PIC X(4) VALUE 'ABCD'.\n01 R REDEFINES H.\n 05 F COMP-1.\n01 F2 COMP-1.";
    let procedure = "MOVE D TO G MOVE G TO D2 IF D = D2 AND GA(9:2) = SPACES DISPLAY 'SAME' ELSE DISPLAY 'OTHER'.
        MOVE H TO F2 IF F2 = F DISPLAY 'SAME' ELSE DISPLAY 'OTHER'.";
    let program = source(data, procedure);
    assert_eq!(outcome(&program, Dialect::GnuCobol, b""), "SAME\nSAME\n");
}

#[test]
fn groups_with_their_own_count() {
    let data = "01 U.\n 02 N PIC 9.\n 02 F PIC X(2) OCCURS 1 TO 4 DEPENDING ON N.";
    let fill = |statement: &str| format!("MOVE '4xxyyzzww' TO U MOVE 1 TO N {statement} MOVE 4 TO N DISPLAY U.");
    check(data, &fill("MOVE '2ab' TO U"), "4ab      \n", "4ab      \n");
    check(data, &fill("STRING '3abcdefgh' DELIMITED BY SIZE INTO U"), "4abyyzzww\n", "4abcdefgh\n");
}

#[test]
fn inspecting_one_phrase_after_the_other() {
    let data = "01 X PIC X(8) VALUE 'AABABBAA'.\n01 A PIC 9 VALUE 0.\n01 B PIC 9 VALUE 0.";
    check(data, "INSPECT X TALLYING A FOR ALL 'BA' B FOR ALL 'AB' DISPLAY A B.", "20\n", "12\n");
    check(data, "INSPECT X REPLACING ALL 'BB' BY 'xy' ALL 'AB' BY 'pq' DISPLAY X.", "ApqAxyAA\n", "ApqpqBAA\n");
    check(data, "INSPECT X REPLACING FIRST 'BB' BY 'xy' LEADING 'A' BY 'p' CHARACTERS BY '.'  DISPLAY X.", "pp..xy..\n", "pp..xy..\n");
}

/// What SEARCH has after VARYING becomes the same as the index.
#[test]
fn searching_with_another_item() {
    let data = "01 T VALUE 'abcde'. 02 E PIC X OCCURS 5 INDEXED BY I. 01 V PIC 99 VALUE 7. 01 X INDEX. 01 C PIC 99.\n\
                01 U. 02 F PIC X(3) OCCURS 20 INDEXED BY K.";
    let search = |before: &str, when: &str| {
        format!("SET I TO 2 SET K TO 4 SET X TO 5 {before} SEARCH E VARYING {when} END-SEARCH SET C TO I DISPLAY C V NO ADVANCING SET C TO K DISPLAY C.")
    };
    check(data, &search("", "V AT END DISPLAY 'END' WHEN E(I) = 'd' CONTINUE"), "040404\n", "040904\n");
    check(data, &search("", "K AT END DISPLAY 'END' WHEN E(I) = 'x' CONTINUE"), "END\n060706\n", "END\n060708\n");
    check(data, &search("", "V WHEN E(I) = 'b' CONTINUE"), "020704\n", "020704\n");
    check(data, &search("SET I TO 6", "V WHEN E(I) = 'b' CONTINUE"), "060704\n", "060704\n");
    check(data, &search("", "X WHEN E(I) = 'd' SET V TO X"), "040404\n", "040704\n");
    check(data, &search("", "V WHEN V = 9 CONTINUE WHEN V = 4 CONTINUE"), "040404\n", "040904\n");
}

#[test]
fn accepting_numbers() {
    let data = "01 N PIC 9(3).\n01 S PIC S9(3)V9.\n01 P PIC S9(5) COMP-3.\n01 E PIC ZZ9.9.\n01 X PIC X(3).";
    let text = source(data, "ACCEPT N DISPLAY N ACCEPT S DISPLAY S ACCEPT P DISPLAY P ACCEPT E DISPLAY E ACCEPT X DISPLAY '[' X ']' ACCEPT N DISPLAY N.");
    let lines = b"1234\n-12.34\n 1,234.5 \n-7\n";
    assert_eq!(outcome(&text, Dialect::GnuCobol, lines), "123\n-012.0\n+01234\n  7.0\n[   ]\n000\n");
    let wrong = "N cannot get \"1x\", which is not a number";
    assert_eq!(outcome(&source(data, "ACCEPT N."), Dialect::GnuCobol, b"1x\n"), wrong);
}

#[test]
fn calls() {
    let two = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n\
        CALL 'sub' ON EXCEPTION DISPLAY 'none' NOT ON EXCEPTION DISPLAY 'fine' END-CALL\n\
        CALL 'Sub' ON EXCEPTION DISPLAY 'none' NOT ON EXCEPTION DISPLAY 'fine' END-CALL GOBACK.\nEND PROGRAM T.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. Sub.\nPROCEDURE DIVISION.\nDISPLAY 'in Sub'.\nEND PROGRAM Sub.\n";
    // The phrase belongs to the DISPLAY, or to the CALL.
    assert_eq!(outcome(two, Dialect::GnuCobol, b""), "none\nfine\nin Sub\n");
    assert_eq!(outcome(two, Dialect::Ibm, b""), "in Sub\nfine\nin Sub\nfine\n");
}

/// Relative files keep all of the area, and so do the records for SORT.
#[test]
fn areas_of_relative_files_and_sort() {
    let file = temporary("r");
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT R ASSIGN TO '{}' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N STATUS S.\nSELECT W ASSIGN TO 'w'.\n\
        DATA DIVISION.\nFILE SECTION.\nFD R.\n01 R1 PIC X(2).\n01 R2 PIC X(4).\n\
        SD W.\n01 W1 PIC X(2).\n01 W2 PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 N PIC 9.\n\
        PROCEDURE DIVISION.\nMAIN SECTION.\nOPEN OUTPUT R MOVE 1 TO N MOVE 'qqqq' TO R2 MOVE 'aa' TO R1 WRITE R1 CLOSE R\n\
        OPEN I-O R MOVE 'wwww' TO R2 READ R DISPLAY R2 MOVE 'cccc' TO R2 REWRITE R2 DISPLAY S MOVE 'wwww' TO R2\n\
        READ R DISPLAY R2 CLOSE R\n\
        SORT W ASCENDING W1 INPUT PROCEDURE INP OUTPUT PROCEDURE OUTP STOP RUN.\n\
        INP SECTION. MOVE 'pppp' TO W2 MOVE 'bb' TO W1 RELEASE W1.\n\
        OUTP SECTION. MOVE SPACES TO W2 RETURN W AT END DISPLAY 'no' END-RETURN DISPLAY W2\n\
        RETURN W AT END DISPLAY 'end' END-RETURN RETURN W AT END DISPLAY 'end' END-RETURN.\n",
        file.display()
    );
    let shown = outcome(&text, Dialect::GnuCobol, b"");
    let bytes = std::fs::read(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert_eq!(bytes, b"\x02\0\0\0\0\0\0\0cccc");
    assert_eq!(shown, "aaqq\n00\ncccc\nbbpp\nend\nend\n");
}

/// Two descriptions of one relative file see at once what the other changes, as cobc 3.2
/// writes each change to the file. Those of an indexed file each have it as it was opened.
#[test]
fn two_descriptions_of_one_file() {
    for (organization, key) in [("RELATIVE", "RELATIVE KEY"), ("INDEXED", "RECORD KEY")] {
        let file = temporary(&format!("2{organization}"));
        let text = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
            SELECT F1 ASSIGN TO {file:?} ORGANIZATION {organization} ACCESS DYNAMIC {key} K1 STATUS S1.\n\
            SELECT F2 ASSIGN TO {file:?} ORGANIZATION {organization} ACCESS DYNAMIC {key} K2 STATUS S2.\n\
            DATA DIVISION.\nFILE SECTION.\nFD F1.\n01 R1.\n 05 {k1} PIC 9.\n 05 D1 PIC X(4).\nFD F2.\n01 R2.\n 05 {k2} PIC 9.\n 05 D2 PIC X(4).\n\
            WORKING-STORAGE SECTION.\n01 S1 PIC XX.\n01 S2 PIC XX.\n{numbers}\
            PROCEDURE DIVISION.\nMAIN SECTION.\n\
            OPEN OUTPUT F1 MOVE 1 TO K1 MOVE \x27AAAA\x27 TO D1 WRITE R1 CLOSE F1\n\
            OPEN I-O F1 OPEN I-O F2 MOVE 2 TO K1 MOVE \x27BBBB\x27 TO D1 WRITE R1\n\
            MOVE 2 TO K2 MOVE SPACES TO D2 READ F2 DISPLAY S2 \x27 \x27 D2\n\
            MOVE 1 TO K2 READ F2 MOVE \x27CCCC\x27 TO D2 REWRITE R2 MOVE 1 TO K1 READ F1 DISPLAY S1 \x27 \x27 D1\n\
            MOVE 2 TO K2 DELETE F2 DISPLAY S2 MOVE 2 TO K1 READ F1 DISPLAY S1\n\
            MOVE 3 TO K2 MOVE \x27DDDD\x27 TO D2 WRITE R2 CLOSE F2 CLOSE F1\n\
            OPEN INPUT F1 PERFORM 3 TIMES MOVE SPACES TO D1 READ F1 NEXT DISPLAY S1 \x27 \x27 K1 D1 END-PERFORM CLOSE F1 STOP RUN.\n",
            file = file.display().to_string(),
            // The relative key is outside of the record.
            k1 = if organization == "RELATIVE" { "C1" } else { "K1" },
            k2 = if organization == "RELATIVE" { "C2" } else { "K2" },
            numbers = if organization == "RELATIVE" { "01 K1 PIC 9.\n01 K2 PIC 9.\n" } else { "" },
        );
        let shown = outcome(&text, Dialect::GnuCobol, b"");
        std::fs::remove_file(&file).unwrap();
        let expected = match organization {
            "RELATIVE" => "00 BBBB\n00 CCCC\n00\n23\n00 1CCCC\n00 3DDDD\n10 3    \n",
            _ => "23     \n00 AAAA\n23\n00\n00 1AAAA\n00 2BBBB\n10 2    \n",
        };
        assert_eq!(shown, expected, "{organization}");
    }
}

/// A file whose name is only spaces: cobc 3.2 gives 31 to OPEN for every organization, OPTIONAL
/// or not, then 47 to READ and 42 to CLOSE. A relative file which the run has open is not opened by a description with another record length: the run ends (FBR-193; cobc 3.2
/// reads and writes parts of records then, which is not done here).
#[test]
fn files_without_names_and_longer_records() {
    let file = temporary("long").display().to_string();
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT OPTIONAL C ASSIGN TO NC FILE STATUS FS.\nSELECT L ASSIGN TO NC LINE SEQUENTIAL FILE STATUS FS.\n\
        SELECT OPTIONAL K ASSIGN TO NC ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N FILE STATUS FS.\n\
        SELECT X ASSIGN TO NC ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY XK FILE STATUS FS.\n\
        SELECT E ASSIGN TO {file:?} ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY N FILE STATUS FS.\n\
        SELECT D ASSIGN TO {file:?} ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY N FILE STATUS FS.\n\
        DATA DIVISION.\nFILE SECTION.\nFD C.\n01 CR PIC X(3).\nFD L.\n01 LR PIC X(3).\nFD K.\n01 KR PIC X(3).\n\
        FD X.\n01 XR.\n 05 XK PIC XX.\n 05 XV PIC X.\nFD E.\n01 ER PIC X(8).\nFD D.\n01 DR PIC X(4).\n\
        WORKING-STORAGE SECTION.\n01 FS PIC XX.\n01 N PIC 9.\n01 NC PIC X(200) VALUE SPACES.\n\
        PROCEDURE DIVISION.\nMAIN SECTION.\n\
        OPEN INPUT C DISPLAY FS READ C DISPLAY FS CLOSE C DISPLAY FS OPEN OUTPUT C DISPLAY FS\n\
        OPEN EXTEND L DISPLAY FS OPEN I-O K DISPLAY FS OPEN INPUT X DISPLAY FS OPEN OUTPUT X DISPLAY FS\n\
        OPEN OUTPUT E DISPLAY FS MOVE 1 TO N WRITE ER FROM \x27ABCDEFGH\x27 DISPLAY FS CLOSE E OPEN I-O E DISPLAY FS OPEN INPUT D DISPLAY FS\n\
        MOVE \x27WXYZ\x27 TO DR READ D DISPLAY FS \x27 \x27 DR CLOSE D E STOP RUN.\n"
    );
    let shown = outcome(&text, Dialect::GnuCobol, b"");
    std::fs::remove_file(&file).unwrap();
    let ends = "31\n47\n42\n31\n31\n31\n31\n31\n00\n00\n00\nnot supported: OPEN INPUT of the file D (";
    assert!(shown.starts_with(ends), "{shown}");
    assert!(shown.contains(") with a longest record of 4 characters, while the run has it open by the file E with a longest record of 8 characters: cobc 3.2 opens it too"), "{shown}");
}

/// A directory opened for input, and an OPTIONAL file opened I-O in a directory which is not
/// there. What is shown is what cobc 3.2 shows.
#[test]
fn directories_and_missing_ones() {
    let directory = std::env::temp_dir().display().to_string();
    let missing = temporary("none").join("x").display().to_string();
    let program = |optional: &str, path: &str, organization: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
            SELECT {optional} F ASSIGN TO {path:?} ORGANIZATION {organization} STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\n\
            WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 N PIC 9(4) VALUE 1.\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n"
        )
    };
    let read = "OPEN INPUT F. DISPLAY \x27open \x27 S. READ F. DISPLAY \x27read \x27 S. READ F. DISPLAY \x27read \x27 S. CLOSE F. DISPLAY \x27close \x27 S.";
    let read_missing = "OPEN I-O F. DISPLAY \x27open \x27 S. READ F. DISPLAY \x27read \x27 S. CLOSE F. DISPLAY \x27close \x27 S.";
    let write = "OPEN I-O F. DISPLAY \x27open \x27 S. MOVE \x27ABCD\x27 TO R. WRITE R. DISPLAY \x27write \x27 S. REWRITE R. DISPLAY \x27rewrite \x27 S.
        CLOSE F. DISPLAY \x27close \x27 S. OPEN I-O F. DISPLAY \x27again \x27 S.";
    for organization in ["SEQUENTIAL", "LINE SEQUENTIAL", "RELATIVE"] {
        let reads = if organization == "LINE SEQUENTIAL" { "10\nread 46" } else { "30\nread 30" };
        assert_eq!(outcome(&program("", &directory, organization, read), Dialect::GnuCobol, b""), format!("open 00\nread {reads}\nclose 00\n"));
        // I-O of a file which is LINE SEQUENTIAL is refused before.
        if organization != "LINE SEQUENTIAL" {
            assert_eq!(outcome(&program("OPTIONAL", &missing, organization, read_missing), Dialect::GnuCobol, b""), "open 05\nread 10\nclose 00\n");
            let written = "open 05\nwrite 48\nrewrite 43\nclose 00\nagain 05\n";
            assert_eq!(outcome(&program("OPTIONAL", &missing, organization, write), Dialect::GnuCobol, b""), written);
        }
    }
    let dynamic = "RELATIVE ACCESS DYNAMIC RELATIVE KEY N";
    let keyed = "OPEN INPUT F. DISPLAY \x27open \x27 S. READ F. DISPLAY \x27read \x27 S. START F KEY >= N. DISPLAY \x27start \x27 S.
        READ F NEXT. DISPLAY \x27next \x27 S. CLOSE F. DISPLAY \x27close \x27 S.";
    assert_eq!(outcome(&program("", &directory, dynamic, keyed), Dialect::GnuCobol, b""), "open 00\nread 23\nstart 23\nnext 46\nclose 00\n");
    let next = "OPEN INPUT F. READ F NEXT. DISPLAY \x27next \x27 S. READ F NEXT. DISPLAY \x27next \x27 S. CLOSE F.
        OPEN INPUT F. READ F. DISPLAY \x27read \x27 S. READ F NEXT. DISPLAY \x27next \x27 S. CLOSE F.";
    assert_eq!(outcome(&program("", &directory, dynamic, next), Dialect::GnuCobol, b""), "next 30\nnext 30\nread 23\nnext 30\n");
    let changes = "OPEN I-O F. DISPLAY \x27open \x27 S. READ F. DISPLAY \x27read \x27 S. READ F. DISPLAY \x27read \x27 S. START F KEY >= N. DISPLAY \x27start \x27 S.
        MOVE \x27ABCD\x27 TO R. WRITE R. DISPLAY \x27write \x27 S. REWRITE R. DISPLAY \x27rewrite \x27 S. DELETE F. DISPLAY \x27delete \x27 S. CLOSE F. DISPLAY \x27close \x27 S.";
    assert_eq!(
        outcome(&program("OPTIONAL", &missing, dynamic, changes), Dialect::GnuCobol, b""),
        "open 05\nread 10\nread 23\nstart 23\nwrite 24\nrewrite 23\ndelete 23\nclose 00\n"
    );
    assert!(!std::path::Path::new(&missing).parent().unwrap().exists());
}

/// Lines opened I-O: REWRITE replaces them where they are. The output and the file are those
/// of cobc 3.2.
#[test]
fn rewritten_lines() {
    let path = temporary("lines");
    std::fs::write(&path, b"abcd\nef\r\nghijklm\nst\nuv\nno").unwrap();
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT C ASSIGN TO {:?} ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.\nDATA DIVISION.\nFILE SECTION.\nFD C.\n01 R PIC X(4).\n\
        WORKING-STORAGE SECTION.\n01 FS PIC XX.\nPROCEDURE DIVISION.\n\
        OPEN I-O C. DISPLAY FS. MOVE 'A' TO R. REWRITE R. DISPLAY FS.\n\
        READ C. DISPLAY FS ' ' R. REWRITE R FROM 'XY'. DISPLAY FS. REWRITE R FROM 'A'. DISPLAY FS.\n\
        READ C. DISPLAY FS ' ' R. REWRITE R FROM 'LONG'. DISPLAY FS. REWRITE R FROM 'A'. DISPLAY FS.\n\
        READ C. DISPLAY FS ' ' R. REWRITE R FROM 'Z'. DISPLAY FS.\n\
        READ C. DISPLAY FS ' ' R. REWRITE R FROM X'5101'. DISPLAY FS.\n\
        READ C. DISPLAY FS ' ' R. REWRITE R FROM 'Q'. DISPLAY FS.\n\
        READ C. DISPLAY FS ' ' R. REWRITE R FROM 'NO'. DISPLAY FS.\n\
        READ C. DISPLAY FS. REWRITE R. DISPLAY FS. WRITE R. DISPLAY FS. CLOSE C. DISPLAY FS.\nSTOP RUN.\n",
        path.display().to_string()
    );
    let expected = "00\n43\n00 abcd\n00\n43\n00 ef  \n44\n43\n06 ghij\n00\n00 klm \n71\n00 klm \n00\n00 st  \n00\n00\n00\n48\n00\n";
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), expected);
    assert_eq!(std::fs::read(&path).unwrap(), b"XY  \nef\r\nZ  jQ  \nNO\nuv\nno");
    std::fs::remove_file(&path).unwrap();
}

/// After CLOSE the declarative for the mode is still for the file. For IBM
/// there is none, so the program ends with an error.
#[test]
fn declaratives_of_closed_files() {
    let file = temporary("d");
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT A ASSIGN TO '{}'.\nDATA DIVISION.\nFILE SECTION.\nFD A.\n01 AR PIC X(4).\nPROCEDURE DIVISION.\n\
        DECLARATIVES.\nDI SECTION. USE AFTER ERROR PROCEDURE ON INPUT. DISPLAY 'INPUT'.\n\
        DO1 SECTION. USE AFTER ERROR PROCEDURE ON OUTPUT. DISPLAY 'OUTPUT'.\nEND DECLARATIVES.\nMAIN SECTION.\n\
        OPEN OUTPUT A OPEN INPUT A WRITE AR FROM 'a' DISPLAY 'ON' CLOSE A CLOSE A.",
        file.display()
    );
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), "OUTPUT\nON\nOUTPUT\n");
    assert_eq!(outcome(&text, Dialect::Ibm, b""), format!("OUTPUT\nON\nclosing A ({}) failed with the status 42", file.display()));
    std::fs::remove_file(&file).unwrap();
}

const FLOATS: &str = "01 F COMP-1.\n01 F2 COMP-1 VALUE 1.1.\n01 D COMP-2.\n01 B REDEFINES D PIC 9(18) COMP-5.\n01 D2 COMP-2.\n\
    01 N PIC S9(5)V999.\n01 I PIC 9(3).\n01 E PIC -(5)9.99.\n01 J PIC S99.\n01 BIG PIC 9(30) VALUE 1000000000000000000000000000.\n\
    01 X PIC X(8).\n01 G. 02 GF COMP-1. 02 GD COMP-2 VALUE 1.5.";

/// Binary floating point. Nearly all of these numbers are a little less than
/// what they should be, as a decimal number is not rounded for them.
#[test]
fn floating_point() {
    let check = |statements: &str, expected: &str| {
        assert_eq!(outcome(&source(FLOATS, statements), Dialect::GnuCobol, b""), expected, "{statements}");
    };
    check("DISPLAY F ' ' D ' ' F2 ' ' GD.", "0 0 1.1 1.5\n");
    check("MOVE 0.1 TO F D DISPLAY F ' ' D MOVE 123456789 TO F D DISPLAY F ' ' D.", "0.1 0.09999999999999999\n1.2345679E+8 123456789\n");
    check("COMPUTE D = 2 / 3 MOVE D TO N I E DISPLAY N I E COMPUTE N ROUNDED = D DISPLAY N.", "+00000.666000     0.66\n+00000.667\n");
    check("MOVE F2 TO D DISPLAY D ADD 1 TO F2 DISPLAY F2 COMPUTE D = D + 0.1 DISPLAY D.", "1.100000023841858\n2.0999999\n1.200000023841858\n");
    check("PERFORM VARYING D FROM 0 BY 0.1 UNTIL D > 0.3 DISPLAY D END-PERFORM.", "0\n0.09999999999999999\n0.2\n0.2999999999999999\n");
    check("MOVE -2.5 TO D MOVE D TO J DISPLAY J COMPUTE J ROUNDED = D DISPLAY J SUBTRACT D FROM 1 GIVING D2 DISPLAY D2.", "-02\n-03\n3.5\n");
    check("INITIALIZE G REPLACING NUMERIC BY 2.5 DISPLAY GF GD INITIALIZE G DISPLAY GF GD.", "2.52.5\n00\n");
    check("MOVE 1.25E2 TO N DISPLAY N MOVE 1.25E-2 TO N DISPLAY N COMPUTE N = 1.5E1 / 4.0E0 DISPLAY N.", "+00125.000\n+00000.012\n+00003.750\n");
    // What is too large.
    check("MOVE 150 TO D MOVE 7 TO J COMPUTE J = D ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY J.", "SIZE\n+07\n");
    check("MOVE 7 TO F COMPUTE F = BIG * BIG ON SIZE ERROR DISPLAY 'SIZE' END-COMPUTE DISPLAY F.", "SIZE\n7\n");
    check("COMPUTE F = BIG * BIG.", "a number is too large for COMP-1 or COMP-2");
    check("COMPUTE F = 1 / BIG / BIG DISPLAY F.", "0\n");
    check("MOVE HIGH-VALUES TO G DISPLAY GD.", "GD does not have a valid number in it, but X\"FFFFFFFFFFFFFFFF\"");
}

/// A number in floating point does not have to be the same as another one.
/// It has to if that has no decimals, or is computed.
#[test]
fn comparing_floating_point() {
    let is = |condition: &str, expected: bool| {
        let text = format!(
            "MOVE 1 TO D D2 N I MOVE 1.1 TO F ADD 100000000 TO B IF {condition} DISPLAY 'YES' ELSE DISPLAY 'NO'."
        );
        assert_eq!(outcome(&source(FLOATS, &text), Dialect::GnuCobol, b""), if expected { "YES\n" } else { "NO\n" }, "{condition}");
    };
    for (other, is_same) in [("D2", true), ("N", true), ("1.0", true), ("1", false), ("I", false), ("(D2 + 0)", false)] {
        is(&format!("D = {other}"), is_same);
        is(&format!("{other} = D"), is_same);
        is(&format!("D > {other}"), !is_same);
        is(&format!("D < {other}"), false);
        is(&format!("{other} < D"), !is_same);
    }
    is("F = 1.1", true);
    is("F = F2", true);
    is("F POSITIVE AND D NOT NEGATIVE AND GF = ZERO", true);
}

#[test]
fn what_floating_point_cannot_do() {
    let refused = |statement: &str, expected: &str| {
        let errors = lowered(&source(FLOATS, statement), Dialect::GnuCobol).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{statement}: {errors:?}");
    };
    refused("MOVE D TO X.", "not supported: this MOVE to X");
    refused("MOVE X TO D.", "not supported: this MOVE to D");
    refused("MOVE SPACES TO D.", "not supported: this MOVE to D");
    refused("COMPUTE D ROUNDED = 1 / 3.", "not supported: ROUNDED for D");
    refused("DIVIDE D BY 3 GIVING I REMAINDER J.", "not supported: REMAINDER in floating point");
    refused("COMPUTE I = FUNCTION MOD(D 2).", "MOD needs integers");
    refused("IF D NUMERIC DISPLAY 'NO'.", "not supported: a class condition for D");
    refused("IF D = X DISPLAY 'NO'.", "only an integer with USAGE DISPLAY can be compared with characters");
    refused("ACCEPT D.", "not supported: ACCEPT for D");
    refused("STRING D DELIMITED SIZE INTO X.", "D has to be an integer with USAGE DISPLAY here");
    refused("DISPLAY D(1:2).", "D has no characters to take a part of");
}

/// GLOBAL files and declaratives, with files whose names start with `@`.
const GLOBAL_FILES: &str = r#"IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
SELECT A ASSIGN TO "@a" STATUS S.
SELECT B ASSIGN TO "@b".
DATA DIVISION.
FILE SECTION.
FD A GLOBAL.
01 AR PIC X(3).
FD B GLOBAL.
01 BR PIC X(3).
WORKING-STORAGE SECTION.
01 S PIC XX GLOBAL VALUE "--".
PROCEDURE DIVISION.
DECLARATIVES.
D1 SECTION. USE GLOBAL AFTER ERROR PROCEDURE ON A. DISPLAY "dA " S.
D2 SECTION. USE AFTER ERROR PROCEDURE ON B. DISPLAY "dB ".
D3 SECTION. USE GLOBAL AFTER ERROR PROCEDURE ON INPUT. DISPLAY "dI " S.
END DECLARATIVES.
MAIN SECTION.
  CALL "N1". DISPLAY "back " AR S. 
  OPEN INPUT A. DISPLAY S. READ A AT END DISPLAY "main end". OPEN INPUT B.
  STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. N1.
PROCEDURE DIVISION.
DECLARATIVES.
D2 SECTION. USE GLOBAL AFTER ERROR PROCEDURE ON OUTPUT. DISPLAY "n1 dO " S.
END DECLARATIVES.
MAIN SECTION.
  OPEN OUTPUT A. MOVE "abc" TO AR. WRITE AR. CLOSE A.
  OPEN INPUT A. READ A. DISPLAY AR. READ A AT END DISPLAY "end" END-READ. READ A. CLOSE A. CLOSE A.
  CALL "N2". DISPLAY "n1". GOBACK.
IDENTIFICATION DIVISION.
PROGRAM-ID. N2.
PROCEDURE DIVISION.
MAIN SECTION.
  OPEN OUTPUT B. OPEN OUTPUT B. DISPLAY "after b". CLOSE B. OPEN INPUT B. CLOSE B.
  READ B. OPEN INPUT A.
END PROGRAM N2.
END PROGRAM N1.
END PROGRAM M.
"#;

/// A declarative for the file goes before the one for the mode, even if that
/// is further in. For IBM it is the other way round.
#[test]
fn global_files() {
    let file = temporary("g");
    let text = GLOBAL_FILES.replace('@', &file.display().to_string());
    let both = "abc\nend\ndA 46\ndA 42\nn1 dO 42\nafter b\n";
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), format!("{both}dI 42\nn1\nback abc00\ndA 41\n41\n"));
    let ibm = format!("{both}reading B ({}b) failed with the status 47", file.display());
    assert_eq!(outcome(&text, Dialect::Ibm, b""), ibm);
    let text = text.replace("ON OUTPUT. DISPLAY", "ON INPUT. DISPLAY").replace("  OPEN OUTPUT A.", "  OPEN INPUT A.");
    for (dialect, expected) in [(Dialect::GnuCobol, "dA 35\n"), (Dialect::Ibm, "n1 dO 35\n")] {
        std::fs::remove_file(format!("{}a", file.display())).unwrap();
        assert!(outcome(&text, dialect, b"").starts_with(expected));
        std::fs::write(format!("{}a", file.display()), "").unwrap();
    }
    for name in ["a", "b"] {
        std::fs::remove_file(format!("{}{name}", file.display())).unwrap();
    }
}

/// Data which is shared by name, and the special registers.
const EXTERNAL: &str = r#"IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 I1. 02 E PIC X OCCURS 3 INDEXED BY IX.
01 E1 EXTERNAL. 02 F1 PIC 9(2). 02 T1 PIC X OCCURS 2 INDEXED BY J. 88 IS-A VALUE 'a'.
01 R1 REDEFINES E1 PIC X(4).
01 E2 EXTERNAL PIC X(4).
01 OTHR EXTERNAL PIC X(2).
PROCEDURE DIVISION.
IF E2 = LOW-VALUES DISPLAY 'low'. SET IX TO IX DISPLAY IX J.
MOVE 4 TO RETURN-CODE SORT-RETURN. CALL 'IN1'. DISPLAY RETURN-CODE SORT-RETURN.
MOVE 5 TO F1 MOVE 'a' TO T1(2) MOVE 'z' TO T1(1) MOVE 'wxyz' TO E2 MOVE 'pq' TO OTHR.
CALL 'S'. CANCEL 'S'. CALL 'S'. DISPLAY R1 E2 OTHR.
CALL 'S2'.
STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. IN1.
DATA DIVISION.
WORKING-STORAGE SECTION.
PROCEDURE DIVISION.
DISPLAY RETURN-CODE SORT-RETURN. ADD 1 TO RETURN-CODE SORT-RETURN.
END PROGRAM IN1.
END PROGRAM T.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 K PIC 9 VALUE 1.
01 e1 EXTERNAL. 02 F1 PIC 9(2). 02 T1 PIC X OCCURS 2 INDEXED BY J. 88 IS-A VALUE 'a'.
01 E2 EXTERNAL. 02 HALF PIC X(2). 02 OTHERHALF PIC X(2).
01 OTHR PIC X(2) EXTERNAL.
PROCEDURE DIVISION.
DISPLAY K F1 HALF OTHR. IF IS-A(2) AND NOT IS-A(1) DISPLAY 'a'. ADD 1 TO K F1. MOVE 'H' TO OTHERHALF.
MOVE 'ot' TO OTHR.
END PROGRAM S.
IDENTIFICATION DIVISION.
PROGRAM-ID. S2.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 E2 EXTERNAL PIC X(3).
PROCEDURE DIVISION.
DISPLAY E2.
END PROGRAM S2.
"#;

#[test]
fn external_data() {
    let shared = "105wxpq\na\n106wxot\na\n07zawxH ot\n";
    let gnucobol = format!("low\n+000000001+000000001\n+000000004+000000000\n+000000005+000000004\n{shared}wxH\n");
    assert_eq!(outcome(EXTERNAL, Dialect::GnuCobol, b""), gnucobol);
    // A VALUE is not used, and the case of the names does not matter.
    let text = EXTERNAL.replace("E2 EXTERNAL PIC X(4)", "E2 EXTERNAL PIC X(4) VALUE 'abcd'");
    let text = text.replace("01 OTHR PIC X(2) EXTERNAL", "01 OTHR PIC X(2) EXTERNAL AS 'Othr'");
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), gnucobol);
    assert_eq!(lowered(&text, Dialect::Ibm).unwrap_err()[0], "not supported: VALUE in an EXTERNAL record");
    let wrong = "the EXTERNAL record E2 has 3 bytes in S2, but 4 bytes in the program before";
    // CANCEL does nothing there: with NODYNAM CALL with a literal made S a part of the program.
    let ibm = format!("low\n+0000000000+0000000000\n+0004+0004\n+0005+0005\n{}{wrong}", shared.replace("106", "206"));
    assert_eq!(outcome(EXTERNAL, Dialect::Ibm, b""), ibm);
    let text = EXTERNAL.replace("PIC X(3).", "PIC X(5).");
    assert!(outcome(&text, Dialect::GnuCobol, b"").ends_with("E2 has 5 bytes in S2, but 4 bytes in the program before"));
}

/// A program T and a program S which it calls: for each what is in SELECT, the
/// FD, the WORKING-STORAGE and what it does. `@` is the file.
fn two_programs(all: [[&str; 4]; 2]) -> String {
    let one = |id: &str, [select, fd, data, procedure]: [&str; 4]| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             {select}\nDATA DIVISION.\nFILE SECTION.\n{fd}\nWORKING-STORAGE SECTION.\n01 S PIC XX VALUE '--'. {data}\n\
             PROCEDURE DIVISION.\n{procedure}\nEND PROGRAM {id}.\n"
        )
    };
    let [t, s] = all;
    one("T", t) + &one("S", s)
}

/// They are open for all programs which have them, with the same record.
#[test]
fn external_files() {
    let file = temporary("x");
    let select = "SELECT F ASSIGN TO '@' STATUS S.";
    let fd = "FD F EXTERNAL.\n01 R PIC X(4).";
    let run = |all: [[&str; 4]; 2], dialect: Dialect| {
        let _ = std::fs::remove_file(&file);
        outcome(&two_programs(all).replace('@', &file.display().to_string()), dialect, b"").replace('\0', "0")
    };
    let check = |all: [[&str; 4]; 2], gnucobol: &str, ibm: &str| {
        assert_eq!(run(all, Dialect::GnuCobol), gnucobol);
        assert_eq!(run(all, Dialect::Ibm), ibm);
    };
    // Each has its own FILE STATUS. For GnuCOBOL, CANCEL closes the file.
    let t = "DISPLAY R OPEN OUTPUT F MOVE 'abcd' TO R CALL 'S' DISPLAY S R WRITE R DISPLAY S CANCEL 'S' CANCEL 'S' WRITE R DISPLAY S\n\
        CLOSE F DISPLAY S OPEN INPUT F READ F CALL 'S2' DISPLAY S R STOP RUN.\nIDENTIFICATION DIVISION. PROGRAM-ID. S2.\n\
        PROCEDURE DIVISION. DISPLAY 'S2'.\nEND PROGRAM S2.";
    let s = "DISPLAY S Q2 WRITE Q DISPLAY S OPEN OUTPUT F DISPLAY S MOVE 'wxyz' TO Q.";
    let s = [select, "FD F EXTERNAL.\n01 Q. 02 Q1 PIC XX. 02 Q2 PIC XX.", "", s];
    check([[select, fd, "", t], s], "0000\n--cd\n00\n41\n00wxyz\n00\n48\n42\nS2\n00abcd\n", "0000\n--cd\n00\n41\n00wxyz\n00\n00\n00\nS2\n00abcd\n");
    let initial = two_programs([[select, fd, "", "OPEN OUTPUT F CALL 'S' WRITE R DISPLAY S."], [select, fd, "", "MOVE 'abcd' TO R."]]);
    let initial = initial.replace("PROGRAM-ID. S.", "PROGRAM-ID. S INITIAL.").replace('@', &file.display().to_string());
    assert_eq!(outcome(&initial, Dialect::GnuCobol, b""), "48\n");
    assert_eq!(outcome(&initial, Dialect::Ibm, b""), "00\n");

    // The case of the name in SELECT.
    let t = [select, fd, "", "MOVE 'abcd' TO R CALL 'S'."];
    check([t, ["SELECT f ASSIGN TO '@' STATUS S.", fd, "", "DISPLAY R."]], "0000\n", "abcd\n");
    check([t, [select, "FD f EXTERNAL.\n01 R PIC X(4).", "", "DISPLAY R."]], "abcd\n", "abcd\n");

    // The declarative is that of the program with the statement, also for a mode
    // in which the other one opened the file.
    let declared = |name: &str, then: &str| format!(
        "DECLARATIVES. D SECTION. USE AFTER ERROR ON OUTPUT. DISPLAY '{name}'. END DECLARATIVES. MAIN SECTION. {then}"
    );
    let (t, s) = (declared("dT", "OPEN OUTPUT F CALL 'S' READ F."), declared("dS", "READ F."));
    check([["SELECT F ASSIGN TO '@'.", fd, "", &t], ["SELECT F ASSIGN TO '@'.", fd, "", &s]], "dS\ndT\n", "dS\ndT\n");

    // What a key and a length are in has to be EXTERNAL.
    let select = "SELECT F ASSIGN TO '@' RELATIVE ACCESS DYNAMIC RELATIVE KEY K.";
    let key = "01 K PIC 9 EXTERNAL.";
    let t = "MOVE 2 TO K OPEN OUTPUT F MOVE 'two' TO R WRITE R MOVE 3 TO K WRITE R FROM 'thre' CLOSE F OPEN INPUT F MOVE 2 TO K CALL 'S' DISPLAY K.";
    let s = "READ F DISPLAY R ADD 1 TO K READ F DISPLAY R.";
    check([[select, fd, key, t], [select, fd, key, s]], "two \nthre\n3\n", "two \nthre\n3\n");
    let own = two_programs([[select, fd, "01 K PIC 9.", t], [select, fd, key, s]]);
    assert_eq!(lowered(&own, Dialect::GnuCobol).unwrap_err()[0], "not supported: the file F is EXTERNAL, but K is not");

    // ADVANCING in one of them is for all.
    let select = "SELECT F ASSIGN TO '@' STATUS S.";
    let t = [select, fd, "", "OPEN OUTPUT F WRITE R FROM 'aaaa' CALL 'S' WRITE R FROM 'cccc' CLOSE F."];
    let s = [select, fd, "", "WRITE R FROM 'bbbb' AFTER 1 WRITE R FROM 'eeee'."];
    assert_eq!(run([t, s], Dialect::GnuCobol), "");
    assert_eq!(std::fs::read(&file).unwrap(), b"aaaa\nbbbbeeeecccc\n");
    let no = |what: &str| format!("not supported: {what} the EXTERNAL file F, which another program writes with ADVANCING");
    assert_eq!(run([t, s], Dialect::Ibm), no("writing without ADVANCING to"));
    assert_eq!(run([[select, fd, "", "OPEN INPUT F."], s], Dialect::GnuCobol), no("reading"));

    // It has to be described in the same way.
    let t = [select, fd, "", "CALL 'S'."];
    for (s, what) in [
        ([select, "FD F EXTERNAL.\n01 R PIC X(3).", "", "EXIT."], "the length of its records"),
        (["SELECT F ASSIGN TO 'other'.", fd, "", "EXIT."], "what it is assigned to"),
        (["SELECT F ASSIGN TO '@' LINE SEQUENTIAL.", fd, "", "EXIT."], "its organization"),
    ] {
        let expected = format!("not supported: {what} is not the same for the EXTERNAL file F in T and in S");
        check([t, s], &expected, &expected);
    }
    let _ = std::fs::remove_file(&file);
}

/// SORT leaves out files which it cannot open. For IBM that is an error.
#[test]
fn sorting_without_files() {
    let file = temporary("s");
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT A ASSIGN TO '{0}'.\nSELECT B ASSIGN TO '{0}.none' STATUS S.\nSELECT C ASSIGN TO '{0}.none/c'.\nSELECT W ASSIGN TO 'w'.\n\
        DATA DIVISION.\nFILE SECTION.\nFD A.\n01 AR PIC X.\nFD B.\n01 BR PIC X.\nFD C.\n01 CR PIC X.\nSD W.\n01 WR PIC X.\n\
        WORKING-STORAGE SECTION.\n01 S PIC XX VALUE '--'.\n01 U. 02 T PIC X OCCURS 2 VALUE 'a'.\n\
        PROCEDURE DIVISION.\nMAIN SECTION.\n\
        OPEN OUTPUT A WRITE AR FROM 'b' WRITE AR FROM 'a' CLOSE A MOVE 5 TO SORT-RETURN SORT T ASCENDING DISPLAY SORT-RETURN\n\
        SORT W ASCENDING WR USING A OUTPUT PROCEDURE OUTP DISPLAY SORT-RETURN\n\
        SORT W ASCENDING WR USING B A OUTPUT PROCEDURE OUTP DISPLAY SORT-RETURN S\n\
        SORT W ASCENDING WR USING A GIVING C A DISPLAY SORT-RETURN\n\
        SORT W ASCENDING WR INPUT PROCEDURE INP OUTPUT PROCEDURE OUTP DISPLAY SORT-RETURN STOP RUN.\n\
        INP SECTION. MOVE 16 TO SORT-RETURN RELEASE WR FROM 'x' RELEASE WR FROM 'y'.\n\
        OUTP SECTION. PERFORM 2 TIMES RETURN W AT END CONTINUE NOT AT END DISPLAY WR END-RETURN END-PERFORM DISPLAY SORT-RETURN.\n",
        file.display()
    );
    let expected = "+000000005\na\nb\n+000000000\n+000000000\na\nb\n+000000016\n+000000016--\n+000000016\nx\ny\n+000000016\n+000000016\n";
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), expected);
    assert_eq!(std::fs::read(&file).unwrap(), b"ab");
    let expected = "+0005\na\nb\n+0005\n+0000\nopening B for SORT failed with the status 35";
    assert_eq!(outcome(&text, Dialect::Ibm, b""), expected);
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn files() {
    let folder = temporary("files");
    std::fs::create_dir_all(&folder).unwrap();
    let path = |name: &str| format!("{}/{name}", folder.display()).replace('\\', "/");
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        SELECT A ASSIGN TO PLACE STATUS S.\nSELECT B ASSIGN TO '{}' STATUS S.\nSELECT C ASSIGN TO '{}' STATUS S.\n\
        SELECT D ASSIGN TO '{}' STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
        FD A RECORD VARYING FROM 2 TO 4 DEPENDING ON L.\n01 AR PIC X(4).\nFD B.\n01 BR PIC X(3).\nFD C.\n01 CR PIC X(2).\n\
        FD D RECORD VARYING FROM 1 TO 2.\n01 DR PIC X(2).\n\
        WORKING-STORAGE SECTION.\n01 S PIC XX. 01 L PIC 9. 01 PLACE PIC X(200) VALUE '{}'.\nPROCEDURE DIVISION.\n\
        OPEN OUTPUT A MOVE 'abcd' TO AR MOVE 3 TO L WRITE AR MOVE 9 TO L WRITE AR MOVE 1 TO L WRITE AR DISPLAY S CLOSE A\n\
        OPEN INPUT A MOVE 'zzzz' TO AR READ A DISPLAY AR L READ A DISPLAY AR L CLOSE A\n\
        OPEN INPUT D DISPLAY S\n\
        OPEN OUTPUT C WRITE CR FROM 'aa' WRITE CR FROM 'bb' AFTER 1 WRITE CR FROM 'cc' CLOSE C\n\
        MOVE 'zzz' TO BR OPEN INPUT B READ B READ B READ B DISPLAY S BR.\n",
        path("c"), path("c"), path("a"), path("a")
    );
    let shown = outcome(&text, Dialect::GnuCobol, b"");
    let bytes = |name: &str| std::fs::read(folder.join(name)).unwrap();
    let (a, c) = (bytes("a"), bytes("c"));
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(a, b"\0\x03\0\0abc\0\x04\0\0abcd");
    assert_eq!(c, b"aa\nbbcc\n");
    // "aa\n", "bbc", and "c\n" with what was in its place before.
    assert_eq!(shown, "44\nabcz3\nabcd4\n39\n00c\nc\n");
}

/// By rules, as they are named in `--rules`.
fn shown_by(rules: &[&str], data: &str, procedure: &str) -> String {
    let names: Vec<String> = rules.iter().map(|r| r.to_string()).collect();
    let rules = cobaltite_rules::Rules::load(&names, std::path::Path::new("")).unwrap();
    let mut out = Vec::new();
    run(&lowered_with(&source(data, procedure), rules.into()).unwrap(), &mut out, &mut Vec::new()).unwrap();
    String::from_utf8(out).unwrap()
}

/// The examples of docs/using/control-flow.md by the rules of cobc -std=ibm and -std=mvs, with which the end of any active
/// PERFORM comes back, and those of -std=default: as cobc 3.2 shows them. What the guide tells of them is in each language.
#[test]
fn examples_of_the_user_guide_by_the_rules_of_ibm_and_mvs() {
    let pages = [
        include_str!("../../../docs/using/control-flow.md"),
        include_str!("../../../docs/zh/using/control-flow.md"),
        include_str!("../../../docs/ja/using/control-flow.md"),
    ];
    let examples: Vec<String> = pages[0].replace("\r\n", "\n").split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect();
    assert_eq!(examples.len(), 6);
    let rules_of = |rules: &[&str]| {
        let names: Vec<String> = rules.iter().map(|r| r.to_string()).collect();
        std::sync::Arc::new(cobaltite_rules::Rules::load(&names, std::path::Path::new("")).unwrap())
    };
    let free = |example: &str| -> String { example.lines().map(|l| format!("{}\n", l.trim_start())).collect() };
    let shown = |rules: &[&str], example: &str| {
        let mut out = Vec::new();
        run(&lowered_with(&format!("IDENTIFICATION DIVISION.\n{}", free(example)), rules_of(rules)).unwrap(), &mut out, &mut Vec::new()).unwrap();
        String::from_utf8(out).unwrap()
    };
    let all = |rules: &[&str]| -> Vec<String> { examples[..4].iter().map(|e| shown(rules, e)).collect() };
    assert_eq!(all(&["GC"]), ["OK\nCHECKED\nBACK\n", "BACK\n", "O\nN\n", "O\nBACK\n"]);
    for std in ["GC+IBM", "GC+MVS"] {
        assert_eq!(all(&["GC", std]), ["BACK\n", "BACK\n", "O\nBACK\n", "O\nBACK\n"], "{std}");
    }
    // The program which IBM refuses is RECURSIVE, which Cobaltite does not run under the rules of GnuCOBOL yet (GnuCOBOL has RECURSIVE, but what it does with the storage was not measured; crates/cobaltite-rules/rules/GC-run.toml); the program with GO TO ... DEPENDING ON runs.
    for rules in [&["GC"][..], &["GC", "GC+IBM"][..], &["GC", "GC+MVS"][..]] {
        let errors = lowered_with(&format!("IDENTIFICATION DIVISION.\n{}", free(&examples[4])), rules_of(rules)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("R is RECURSIVE")), "{rules:?}: {errors:?}");
        assert_eq!(shown(rules, &examples[5]), "P2\n", "{rules:?}");
    }
    // The refusal whose program is CTL-229 of design/cases/control-flow.tsv.
    assert!(pages.iter().all(|p| p.contains("is sorted again before that came to its end")));
}

/// Indexes as GnuCOBOL keeps them, by the rule `return-code = "s9(9)-comp-5"`, are in the
/// order of the bytes which the rule run.byte-order gives, as COMP-5 is.
#[test]
fn bytes_of_indexes() {
    let data = "01 G.\n 05 X USAGE INDEX.\n01 H REDEFINES G PIC X(4).";
    let procedure = "SET X TO 258. IF H = X'00000102' DISPLAY 'BIG' END-IF. IF H = X'02010000' DISPLAY 'LITTLE' END-IF.";
    for (is_little, expected) in [(true, "LITTLE\n"), (false, "BIG\n")] {
        let mut rules = (*readable(cobaltite_semantics::Rules::of(Dialect::GnuCobol))).clone();
        rules.run.is_little_endian = Some(is_little);
        let mut out = Vec::new();
        run(&lowered_with(&source(data, procedure), rules.into()).unwrap(), &mut out, &mut Vec::new()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected);
    }
}

#[test]
fn displayed_numbers() {
    let data = "01 A PIC S9(2)V9 VALUE 5.1.\n01 B PIC S9(2)V9 SIGN LEADING VALUE -5.1.\n01 C PIC S9(2)V9 SIGN TRAILING SEPARATE VALUE -5.1.\n\
                01 D PIC S9(2)V9 COMP-3 VALUE -5.1.\n01 E PIC S9(2)V9 COMP VALUE 5.1.\n01 F PIC 9(2)V9 VALUE 5.1.";
    let code = "DISPLAY A ' ' B ' ' C ' ' D ' ' E ' ' F ' ' -1.5.";
    assert_eq!(shown_by(&["GC"], data, code), "+05.1 -05.1 05.1- -05.1 +05.1 05.1 -1.5\n");
    assert_eq!(shown_by(&["GC", "GC+IBM"], data, code), "051+ -051 051- -051 +00051 051 -15\n");
    assert_eq!(shown_by(&["IBM"], data, code), "05A }51 051- 05J 051 051 -1.5\n");
}

/// As cobc 3.2 does it with -std=ibm and -std=mf: what fits the bytes is kept, and
/// the second only shows the digits of the picture.
#[test]
fn binaries_with_more_than_their_picture() {
    let data = "01 S PIC S9(4) COMP.\n01 U PIC 9(4) COMP.\n01 V PIC S9(2)V99 COMP.\n01 D PIC S9(6).\n01 N PIC S9(4) COMP-5.";
    let code = "MOVE 20000 TO S MOVE S TO D DISPLAY S ' ' D. MOVE 70000 TO U DISPLAY U. MOVE 327.68 TO V DISPLAY V.\n\
        MOVE 32767 TO S ADD 1 TO S ON SIZE ERROR DISPLAY 'SIZE'. MOVE S TO N DISPLAY N. ADD 1 TO S DISPLAY S. MOVE S TO D DISPLAY D.\n\
        COMPUTE D = FUNCTION LOWEST-ALGEBRAIC(S) DISPLAY D. IF S < -9999 DISPLAY 'LESS'.";
    let after = |rules: &str| shown_by(&["GC", rules], data, code);
    assert_eq!(after("GC+IBM"), "+20000 020000+\n04464\n-32768\nSIZE\n+32767\n-32768\n032768-\n032768-\nLESS\n");
    assert_eq!(after("GC+MF"), "+0000 +020000\n4464\n-27.68\nSIZE\n+32767\n-2768\n-032768\n-032768\nLESS\n");
    assert!(shown_by(&["GC"], data, code).starts_with("+0000 +000000\n0000\n+27.68\n"));
}

#[test]
fn binaries_without_a_picture() {
    let data = "01 A BINARY-CHAR UNSIGNED VALUE 200.\n01 B BINARY-SHORT VALUE -5.\n01 C BINARY-LONG.\n01 D USAGE BINARY-DOUBLE UNSIGNED.\n01 T PIC X(4).";
    let code = "MOVE 2147483647 TO C COMPUTE D = C * 4 DISPLAY A ' ' B ' ' C ' ' D ' ' LENGTH OF C MOVE 12 TO C MOVE C TO T DISPLAY T '.'.";
    assert_eq!(shown_by(&["GC"], data, code), "200 -00005 +2147483647 00000000008589934588 4\n0000.\n");
}

/// What is in data without a VALUE, also in the bytes which SYNCHRONIZED leaves
/// free.
#[test]
fn first_values() {
    let data = "01 G. 05 A PIC X. 05 B COMP-5 PIC S9(9) SYNC. 05 C PIC S9. 05 D COMP-5 PIC S9(9) SYNC. 05 E PIC S9 SIGN TRAILING SEPARATE. 05 F COMP-5 PIC S9(4) SYNC VALUE 0.\n\
                01 H. 05 I OCCURS 2. 10 J. 15 K PIC 9. 10 L COMP-5 PIC S9(4) SYNC.\n01 M. 05 N PIC X VALUE 'N'. 05 O COMP-5 PIC S9(4) SYNC.";
    let code = "INSPECT G REPLACING ALL LOW-VALUE BY '.' INSPECT H REPLACING ALL LOW-VALUE BY '.' INSPECT M REPLACING ALL LOW-VALUE BY '.' DISPLAY G H M.";
    assert_eq!(shown_by(&["GC"], data, code), "    ....0000....0+..00..00..N...\n");
    assert_eq!(shown_by(&["GC", "GC+IBM"], data, code), "................0+..........N...\n");
    // SYNCHRONIZED does nothing.
    assert_eq!(shown_by(&["GC", "GC+MF"], data, code), "          0+..      N  \n");
}

#[test]
fn functions_of_floats() {
    let data = "01 G. 02 F COMP-2 OCCURS 3 VALUE 1.5.\n01 N PIC 9.9.\n01 D COMP-2 VALUE 2.1.\n01 S COMP-1 VALUE 2.1.";
    let is = |function: &str, expected: &str| {
        assert_eq!(outcome(&source(data, &format!("DISPLAY FUNCTION {function}.")), Dialect::GnuCobol, b""), format!("{expected}\n"), "{function}");
    };
    // As cobc 3.2 has it, but for the subscript ALL.
    is("SUM(F(ALL))", "00000004.5");
    is("SQRT(F(1) + 0.75)", "00000001.5");
    is("SUM(D D)", "4.199999999999999289457264239899814128875732421875");
    is("SUM(S 1)", "3.099999904632568359375");
    is("INTEGER(D)", "000000002");
    is("SQRT(D)", "1.44913767461894373479159881848194019512076979155605771197379556868041094460575282768754059586491");
    // One of the arguments itself.
    is("MAX(D 1)", "2.1");
    is("MAX(S 1)", "2.0999999");
    let text = source(data, "COMPUTE N = FUNCTION ORD(FUNCTION CHAR(F(1))).");
    let errors = lowered(&text, Dialect::GnuCobol).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("in floating point")), "{errors:?}");
}

/// What cobc 3.2 shows, by default and with -std=ibm.
/// For IBM each argument has the most decimals of all of them.
#[test]
fn quotients_in_arguments() {
    let data = "01 X PIC S9(3)V9(4).\n01 B PIC 9 VALUE 7.\n01 E PIC 9V99 VALUE 1.25.";
    for (expression, gnucobol, ibm) in [
        ("REM(3 / 2, .75)", "+000.0000", "+000.0000"),
        ("SUM(E, B / 2)", "+004.7500", "+004.7500"),
        ("SUM(E, B / 3)", "+003.5833", "+003.5800"),
        ("MAX(3 / 2, 1)", "+001.5000", "+001.0000"),
    ] {
        let procedure = format!("COMPUTE X = FUNCTION {expression} DISPLAY X.");
        check(data, &procedure, &format!("{gnucobol}\n"), &format!("{ibm}\n"));
    }
}

#[test]
fn displaying_functions() {
    let data = "01 N PIC 9(3) VALUE 12.\n01 M PIC S9(3)V99 VALUE -2.5.\n01 P PIC S9(5)V9 COMP-3 VALUE 3.5.\n01 C PIC S9(4) COMP-5 VALUE -3.\n\
        01 L PIC 9(18) VALUE 999999999999999999.\n01 B PIC 9(30) VALUE 123456789012345678901234567890.\n01 X PIC X(3) VALUE 'A'.";
    let all = [
        ("PI", "3.14159265358979323846264338327950288419716939937510582097494459230781640628620899862803482534212",
            "314159265358979323846264338327950288419716939937510582097494459230781640628620899862803482534212"),
        ("SIN(1)", "0.841470984807896506652502321630298999622563060798371065672751709991910404391239668948639743543053",
            "0841470984807896506652502321630298999622563060798371065672751709991910404391239668948639743543053"),
        // In 4 bytes, in 8, and in as many as are needed.
        ("SUM(N 1.25)", "0000013.25", "0000001325"),
        ("SUM(1.50 1.50)", "000000003", "0000000003"),
        ("INTEGER(M)", "-000000003", "-0000000003"),
        ("SUM(L 1)", "01000000000000000000", "01000000000000000000"),
        ("SUM(0.1234567891 0)", "0000000000.1234567891", "00000000001234567891"),
        ("SUM(0 - L -0.1)", "-0999999999999999999.1", "09999999999999999991-"),
        ("FACTORIAL(25)", "15511210043330985984000000", "15511210043330985984000000"),
        ("SUM(B 0.5)", "123456789012345678901234567890.5", "1234567890123456789012345678905"),
        ("PRESENT-VALUE(.1 100)", "090.9090909090909090909090909090909090909", "0909090909090909090909090909090909090909"),
        ("DATE-OF-INTEGER(154558)", "20240301", "20240301"),
        ("DAY-OF-INTEGER(154558)", "2024061", "2024061"),
        // These are one of their arguments.
        ("MAX(N M)", "012", "012"),
        ("MIN(N M)", "-002.50", "00250-"),
        ("MAX(P C)", "+00003.5", "+000035"),
        ("MAX(007 1)", "007", "007"),
        ("MAX(1 N + 1)", "000000013", "0000000013"),
        ("MEDIAN(1 4.50 N M 9)", "4.50", "450"),
        ("MEDIAN(1 2 4 7)", "000000003", "0000000003"),
        ("ABS(M)", "+002.50", "00250+"),
        ("ABS(N)", "012", "012"),
        ("ABS(-3)", "+3", "+3"),
        ("ABS(M - 1)", "+00000003.5", "+0000000035"),
        ("ABS(FUNCTION MAX(M -5))", "+002.50", "00250+"),
        // The minus is that of another argument, or of a difference.
        ("MAX(N -5)", "012", "012"),
        ("MAX(N - 5)", "000000007", "0000000007"),
        ("MAX(N, -5)", "012", "012"),
        // Characters.
        ("MAX('abc' 'abd  ')", "abd  ", "abd  "),
        ("MAX('ab' 'ab  ')", "ab", "ab"),
        ("MIN(X 'A ')", "A  ", "A  "),
        ("MAX(X FUNCTION UPPER-CASE('b'))", "B", "B"),
        ("ORD-MIN('ab' 'ab  ' 'aa')", "000000003", "0000000003"),
    ];
    for (function, default, ibm) in all {
        let code = format!("DISPLAY FUNCTION {function}.");
        assert_eq!(shown_by(&["GC"], data, &code), format!("{default}\n"), "{function}");
        assert_eq!(shown_by(&["GC", "GC+IBM"], data, &code), format!("{ibm}\n"), "{function}");
    }
    // cobc 3.2 loses the first digit of this one: 000000000.
    assert_eq!(shown_by(&["GC"], data, "DISPLAY FUNCTION SUM(999999999 1)."), "1000000000\n");
    let errors = lowered(&source(data, "DISPLAY FUNCTION MAX(X 1)."), Dialect::GnuCobol).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("have to be all numbers or all characters")), "{errors:?}");
}

/// The same for functions of characters, dates and times.
#[test]
fn displaying_more_functions() {
    let data = "01 X PIC X(3) VALUE 'AB'. 01 N PIC 99 VALUE 5. 01 S PIC S9(3)V99 VALUE -12.5. 01 B PIC S9(4) COMP VALUE 258.\n\
        01 P PIC S9(3) COMP-3 VALUE -12. 01 C5 PIC 9(4) COMP-5 VALUE 7. 01 LP PIC S9(3)PP.";
    let all = [
        ("HEX-OF(X)", "414220", "414220"),
        ("HEX-OF('ab1 ')", "61623120", "61623120"),
        ("HEX-OF(N)", "3035", "3035"),
        ("HEX-OF(S)", "3031323570", "3031323570"),
        ("HEX-OF(B)", "0102", "0102"),
        ("HEX-OF(P)", "012D", "012D"),
        ("HEX-OF(12)", "3132", "3132"),
        ("HEX-OF(X(1:1))", "41", "41"),
        ("HEX-OF(C5)", "0700", "0700"),
        ("HEX-TO-CHAR('4142')", "AB", "AB"),
        ("HEX-TO-CHAR('4a4B')", "JK", "JK"),
        ("BIT-OF(X)", "010000010100001000100000", "010000010100001000100000"),
        ("BIT-OF(B)", "0000000100000010", "0000000100000010"),
        ("BIT-OF(12)", "0011000100110010", "0011000100110010"),
        ("BIT-TO-CHAR('0100000101000010')", "AB", "AB"),
        ("COMBINED-DATETIME(1 1)", "0001.00001", "0000100001"),
        ("COMBINED-DATETIME(143951 18867)", "000000000143951.18867", "00000000014395118867"),
        ("COMBINED-DATETIME(143951 18867.5)", "00000000143951.188675", "00000000143951188675"),
        ("COMBINED-DATETIME(1 86400)", "000001.864", "0000001864"),
        ("NUMVAL-F('1.5E3')", "000001500", "0000001500"),
        ("NUMVAL-F(' - 1.5 E - 3 ')", "-00000.0015", "-0000000015"),
        ("NUMVAL-F('+12')", "000000012", "0000000012"),
        ("NUMVAL-F('1.5E+03')", "000001500", "0000001500"),
        ("NUMVAL-F('12E-40')", ".0000000000000000000000000000000000000012", "0000000000000000000000000000000000000012"),
        ("NUMVAL-F('1.5e3')", "000001500", "0000001500"),
        ("NUMVAL-F('0E5')", "000000000", "0000000000"),
        ("TEST-NUMVAL-F('1.5E3')", "000000005", "0000000005"),
        ("TEST-NUMVAL-F(' - 1.5 E - 3 ')", "000000000", "0000000000"),
        ("TEST-NUMVAL-F('1E')", "000000003", "0000000003"),
        ("TEST-NUMVAL-F('ABC')", "000000001", "0000000001"),
        ("TEST-NUMVAL-F(' ')", "000000002", "0000000002"),
        ("TEST-NUMVAL-F('1.5E1234')", "000000005", "0000000005"),
        ("TEST-NUMVAL-F('1.5E 3')", "000000006", "0000000006"),
        ("TEST-NUMVAL-F('1.5E3X')", "000000005", "0000000005"),
        ("TEST-NUMVAL-F('1.5-')", "000000000", "0000000000"),
        ("TEST-NUMVAL-F('12')", "000000000", "0000000000"),
        ("TEST-NUMVAL-F('.5E1')", "000000004", "0000000004"),
        ("TEST-NUMVAL-F('5.E1')", "000000004", "0000000004"),
        ("STORED-CHAR-LENGTH(X)", "000000002", "0000000002"),
        ("STORED-CHAR-LENGTH('   ')", "000000000", "0000000000"),
        ("STORED-CHAR-LENGTH('  A  ')", "000000003", "0000000003"),
        ("STORED-CHAR-LENGTH(N)", "000000002", "0000000002"),
        ("SUBSTITUTE-CASE('abcABC' 'Ab' 'xyz')", "xyzcxyzC", "xyzcxyzC"),
        ("HIGHEST-ALGEBRAIC(N)", "000000099", "0000000099"),
        ("HIGHEST-ALGEBRAIC(S)", "0000999.99", "0000099999"),
        ("LOWEST-ALGEBRAIC(S)", "-0000999.99", "-0000099999"),
        ("LOWEST-ALGEBRAIC(N)", "000000000", "0000000000"),
        ("HIGHEST-ALGEBRAIC(C5)", "000065535", "0000065535"),
        ("HIGHEST-ALGEBRAIC(P)", "000000999", "0000000999"),
        ("BYTE-LENGTH(N)", "2", "2"),
    ];
    let more = [
        ("HIGHEST-ALGEBRAIC(B)", "000009999"),
        ("LOWEST-ALGEBRAIC(B)", "-000009999"),
        ("TEST-NUMVAL-F('1.5E+3')", "000000000"),
        ("TEST-NUMVAL-F('1.5E+ 3')", "000000000"),
        ("TEST-NUMVAL-F('1.5E+')", "000000006"),
        ("TEST-NUMVAL-F('1.5E+  ')", "000000008"),
        ("TEST-NUMVAL-F('1.5 E+3 X')", "000000009"),
        ("TEST-NUMVAL-F('1..5')", "000000003"),
        ("TEST-NUMVAL-F('+')", "000000002"),
        ("TEST-NUMVAL-F('+ .')", "000000004"),
        ("TEST-NUMVAL-F('.')", "000000002"),
        ("TEST-NUMVAL-F('1.5E+12345')", "000000010"),
        ("TEST-NUMVAL-F('1.5E+1234')", "000000000"),
        ("TEST-NUMVAL-F('1.5E+03 ')", "000000000"),
        ("TEST-NUMVAL-F('1 2')", "000000003"),
        ("TEST-NUMVAL-F('-+1')", "000000002"),
        ("TEST-NUMVAL-F('1.5 +')", "000000000"),
        ("TEST-NUMVAL-F('1.5e+3')", "000000000"),
        ("TEST-NUMVAL-F('123456789012345678901234567890123456789012')", "000000039"),
        ("TEST-NUMVAL-F('1.E+3')", "000000000"),
        ("TEST-NUMVAL-F('12CR')", "000000003"),
        ("NUMVAL-F('12CR')", "-000000012"),
        ("TEST-NUMVAL('12CR')", "000000000"),
        ("TEST-NUMVAL('12cr')", "000000003"),
        ("TEST-NUMVAL-C('12Db')", "000000004"),
        ("NUMVAL('12cr')", "-000000012"),
        ("TEST-NUMVAL-F('1.')", "000000000"),
        ("TEST-NUMVAL-F('E+3')", "000000001"),
        ("TEST-NUMVAL-F('0E+3')", "000000000"),
        ("TEST-NUMVAL-F('0E+0')", "000000000"),
        ("TEST-NUMVAL-F('-0')", "000000000"),
        ("TEST-NUMVAL-F('1.5E+3.0')", "000000007"),
        ("NUMVAL-F('-.5E2')", "-000000050"),
        ("NUMVAL-F('5.E2')", "000000500"),
        ("NUMVAL-F('1.5E 3')", "000001500"),
        ("NUMVAL-F('1.5 E3')", "000001500"),
        ("NUMVAL-F('1.5E-0')", "00000001.5"),
        ("FORMATTED-DATE('YYYYMMDD' 143951)", "19950215"),
        ("FORMATTED-DATE('YYYY-MM-DD' 143951)", "1995-02-15"),
        ("FORMATTED-DATE('YYYYDDD' 143951)", "1995046"),
        ("FORMATTED-DATE('YYYY-DDD' 143951)", "1995-046"),
        ("FORMATTED-DATE('YYYYWwwD' 143951)", "1995W073"),
        ("FORMATTED-DATE('YYYY-Www-D' 143951)", "1995-W07-3"),
        ("FORMATTED-DATE('YYYY-Www-D' 150115)", "2011-W52-7"),
        ("FORMATTED-DATE('YYYY-Www-D' 1)", "1601-W01-1"),
        ("FORMATTED-DATE('YYYYMMDD' 3067671)", "99991231"),
        ("FORMATTED-TIME('hhmmss' 45296)", "123456"),
        ("FORMATTED-TIME('hh:mm:ss' 45296)", "12:34:56"),
        ("FORMATTED-TIME('hh:mm:ssZ' 45296)", "12:34:56Z"),
        ("FORMATTED-TIME('hh:mm:ssZ' 45296 60)", "11:34:56Z"),
        ("FORMATTED-TIME('hh:mm:ss+hh:mm' 45296 60)", "12:34:56+01:00"),
        ("FORMATTED-TIME('hh:mm:ss+hh:mm' 45296 -90)", "12:34:56-01:30"),
        ("FORMATTED-TIME('hhmmss+hhmm' 45296 -90)", "123456-0130"),
        ("FORMATTED-TIME('hh:mm:ss+hh:mm' 45296)", "12:34:56+00:00"),
        ("FORMATTED-TIME('hh:mm:ss+hh:mm' 45296 0)", "12:34:56+00:00"),
        ("FORMATTED-TIME('hh:mm:ss.ss' 45296.789)", "12:34:56.78"),
        ("FORMATTED-TIME('hhmmss.sss' 45296.5)", "123456.500"),
        ("FORMATTED-TIME('hh:mm:ss.sssssssss' 45296.123456789)", "12:34:56.123456789"),
        ("FORMATTED-TIME('hhmmss' 86399)", "235959"),
        ("FORMATTED-TIME('hhmmss' 45296.9)", "123456"),
        ("FORMATTED-TIME('hh:mm:ssZ' 100 60)", "23:01:40Z"),
        ("FORMATTED-TIME('hh:mm:ssZ' 86399 -60)", "00:59:59Z"),
        ("FORMATTED-TIME('hhmmss' 45296 60)", "123456"),
        ("FORMATTED-DATETIME('YYYYMMDDThhmmss' 143951 45296)", "19950215T123456"),
        ("FORMATTED-DATETIME('YYYY-MM-DDThh:mm:ss' 143951 45296)", "1995-02-15T12:34:56"),
        ("FORMATTED-DATETIME('YYYY-MM-DDThh:mm:ssZ' 143951 100 60)", "1995-02-14T23:01:40Z"),
        ("FORMATTED-DATETIME('YYYY-MM-DDThh:mm:ss+hh:mm' 143951 100 60)", "1995-02-15T00:01:40+01:00"),
        ("FORMATTED-DATETIME('YYYY-DDDThh:mm:ss.sss' 143951 100.5)", "1995-046T00:01:40.500"),
        ("FORMATTED-DATETIME('YYYY-Www-DThh:mm:ss' 143951 100)", "1995-W07-3T00:01:40"),
        ("INTEGER-OF-FORMATTED-DATE('YYYYMMDD' '19950215')", "000143951"),
        ("INTEGER-OF-FORMATTED-DATE('YYYY-MM-DD' '1995-02-15')", "000143951"),
        ("INTEGER-OF-FORMATTED-DATE('YYYY-Www-D' '1995-W07-3')", "000143951"),
        ("INTEGER-OF-FORMATTED-DATE('YYYYDDD' '1995046')", "000143951"),
        ("INTEGER-OF-FORMATTED-DATE('YYYY-MM-DDThh:mm:ss' '1995-02-15T01:02:03')", "000143951"),
        ("INTEGER-OF-FORMATTED-DATE('YYYYMMDD' '19950215 ')", "000143951"),
        ("SECONDS-FROM-FORMATTED-TIME('hhmmss' '123456')", "000045296"),
        ("SECONDS-FROM-FORMATTED-TIME('hh:mm:ss.ss' '12:34:56.78')", "0045296.78"),
        ("SECONDS-FROM-FORMATTED-TIME('hh:mm:ssZ' '12:34:56Z')", "000045296"),
        ("SECONDS-FROM-FORMATTED-TIME('hh:mm:ss+hh:mm' '12:34:56+01:00')", "000045296"),
        ("SECONDS-FROM-FORMATTED-TIME('YYYY-MM-DDThh:mm:ss' '1995-02-15T01:02:03')", "000003723"),
        ("TEST-FORMATTED-DATETIME('YYYYMMDD' '19950215')", "000000000"),
        ("TEST-FORMATTED-DATETIME('YYYYMMDD' '19950230')", "000000007"),
        ("TEST-FORMATTED-DATETIME('YYYYMMDD' '19951315')", "000000006"),
        ("TEST-FORMATTED-DATETIME('YYYYMMDD' '1995A215')", "000000005"),
        ("TEST-FORMATTED-DATETIME('YYYYMMDD' '15001215')", "000000002"),
        ("TEST-FORMATTED-DATETIME('YYYY-MM-DD' '1995/02-15')", "000000005"),
        ("TEST-FORMATTED-DATETIME('YYYY-MM-DD' '1995-02-1')", "000000010"),
        ("TEST-FORMATTED-DATETIME('YYYY-Www-D' '1995-W07-8')", "000000010"),
        ("TEST-FORMATTED-DATETIME('YYYY-Www-D' '1995-W53-1')", "000000008"),
        ("TEST-FORMATTED-DATETIME('YYYYDDD' '1995366')", "000000007"),
        ("TEST-FORMATTED-DATETIME('hh:mm:ss' '24:00:00')", "000000002"),
        ("TEST-FORMATTED-DATETIME('hh:mm:ss' '12:60:00')", "000000004"),
        ("TEST-FORMATTED-DATETIME('hh:mm:ss' '12:00:60')", "000000007"),
        ("TEST-FORMATTED-DATETIME('hh:mm:ssZ' '12:00:00')", "000000009"),
        ("TEST-FORMATTED-DATETIME('hh:mm:ss+hh:mm' '12:00:00-25:00')", "000000011"),
        ("TEST-FORMATTED-DATETIME('hh:mm:ss.ss' '12:00:00,00')", "000000009"),
        ("TEST-FORMATTED-DATETIME('YYYY-MM-DDThh:mm:ss' '1995-02-15 01:02:03')", "000000011"),
        ("TEST-FORMATTED-DATETIME('YYYY-MM-DDThh:mm:ss' '1995-02-15T01:02:03')", "000000000"),
    ];
    for (function, default, ibm) in all {
        let code = format!("DISPLAY FUNCTION {function}.");
        assert_eq!(shown_by(&["GC"], data, &code), format!("{default}\n"), "{function}");
        assert_eq!(shown_by(&["GC", "GC+IBM"], data, &code), format!("{ibm}\n"), "{function}");
    }
    // cobc 3.2 has 9999900 here, and 99999 with -std=ibm.
    assert_eq!(shown_by(&["GC"], data, "DISPLAY FUNCTION HIGHEST-ALGEBRAIC(LP)."), "000099900\n");
    for (function, default) in more {
        assert_eq!(shown_by(&["GC"], data, &format!("DISPLAY FUNCTION {function}.")), format!("{default}\n"), "{function}");
    }
}

/// With these paragraphs in the ENVIRONMENT DIVISION.
fn with_environment(environment: &str, data: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\n{environment}\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

#[test]
fn orders_of_characters() {
    let environment = "CONFIGURATION SECTION.\nOBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS S.\nSPECIAL-NAMES.\n\
        ALPHABET S IS 'C' THRU 'A' 'X' ALSO 'Y' 'N' ALSO HIGH-VALUE ALSO LOW-VALUE\nALPHABET R IS 'Z' THRU 'A'\nALPHABET EB IS EBCDIC\n\
        ALPHABET D IS 'AB' 'A'\nALPHABET TW IS 'AB' ALSO 'C'.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL. SELECT W ASSIGN 'W'.";
    let data = "FILE SECTION.\nSD W.\n01 WR. 02 WK PIC X. 02 WN PIC 9.\nWORKING-STORAGE SECTION.\n01 A PIC X. 88 A-TO-C VALUE 'C' THRU 'A'.\n\
        01 B PIC XX.\n01 H PIC X VALUE HIGH-VALUE.\n01 N PIC 999.\n01 T. 02 E PIC X OCCURS 5 ASCENDING E INDEXED I.";
    let run = |procedure: &str, dialect| outcome(&with_environment(environment, data, procedure), dialect, b"");
    let check = |procedure: &str, gnucobol: &str, ibm: &str| {
        assert_eq!(run(procedure, Dialect::GnuCobol), gnucobol, "{procedure}");
        assert_eq!(run(procedure, Dialect::Ibm), ibm, "{procedure}");
    };
    let same = |procedure: &str, expected: &str| check(procedure, expected, expected);
    same("IF 'C' < 'A' DISPLAY '1'. IF 'A' < 'D' DISPLAY '2'. MOVE 'XA' TO B IF B = 'YA' DISPLAY '3'. IF 'Z' > '0' DISPLAY '4'.", "1\n2\n3\n4\n");
    same("MOVE 'B' TO A IF A-TO-C DISPLAY '1'. EVALUATE A WHEN 'C' THRU 'A' DISPLAY '2'.", "1\n2\n");
    // X"FF" has the place of N, so that X"FE" is the highest.
    same("IF H = X'FE' DISPLAY '1'. MOVE LOW-VALUE TO A DISPLAY A. IF X'FF' = 'N' DISPLAY '2'.", "1\nC\n2\n");
    same("DISPLAY FUNCTION MAX('C' 'A' 'B') FUNCTION MIN('C' 'A' 'B'). COMPUTE N = FUNCTION ORD-MIN('A' 'C') DISPLAY N.", "AC\n002\n");
    same("MOVE 'CBAXD' TO T SEARCH ALL E AT END DISPLAY 'NONE' WHEN E(I) = 'B' DISPLAY 'FOUND'.", "FOUND\n");
    // Only for IBM functions go by it, and only for GnuCOBOL tables.
    check("COMPUTE N = FUNCTION ORD('C') DISPLAY N. MOVE FUNCTION CHAR(4) TO A IF A = 'X' DISPLAY '1'.", "068\n", "001\n1\n");
    check("MOVE 'DACBX' TO T SORT E ASCENDING E DISPLAY T.", "CBAXD\n", "ABCDX\n");
    same("MOVE 'DACBX' TO T SORT E ASCENDING E SEQUENCE R DISPLAY T. SORT E DESCENDING E COLLATING SEQUENCE S DISPLAY T.", "XDCBA\nDXABC\n");
    let sort = |sequence: &str| format!(
        "M SECTION. SORT W ASCENDING WK {sequence} INPUT PROCEDURE P1 OUTPUT PROCEDURE P2. STOP RUN.\n\
         P1 SECTION. MOVE 'DACBX' TO T. PERFORM VARYING N FROM 1 BY 1 UNTIL N > 5 MOVE E(N) TO WK MOVE N TO WN RELEASE WR END-PERFORM.\n\
         P2 SECTION. PERFORM 5 TIMES RETURN W AT END CONTINUE END-RETURN DISPLAY WR END-PERFORM."
    );
    same(&sort(""), "C3\nB4\nA2\nX5\nD1\n");
    same(&sort("SEQUENCE IS R"), "X5\nD1\nC3\nB4\nA2\n");

    // Programs in it.
    let inner = "CALL 'U' STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nPROCEDURE DIVISION.\nIF 'C' < 'A' DISPLAY 'C' ELSE DISPLAY 'A'.\nEND PROGRAM U.\nEND PROGRAM T.";
    check(inner, "A\n", "C\n");

    let wrong = |sequence: &str| {
        let text = with_environment(environment, data, &format!("SORT E ASCENDING E SEQUENCE {sequence}."));
        lowered(&text, Dialect::GnuCobol).unwrap_err().remove(0)
    };
    assert_eq!(wrong("EB"), "not supported: the order of characters of EB, which is EBCDIC");
    assert_eq!(wrong("B"), "B is not an ALPHABET");
    assert_eq!(wrong("D"), "the character A is there twice");
    assert_eq!(wrong("TW"), "not supported: 'AB' ALSO 'C'");
}

#[test]
fn records_at_the_same_place() {
    let file = |name: &str, more: &str| format!("SELECT {name} ASSIGN TO '{name}' {more}.\n");
    let keyed = |name: &str| file(name, &format!("INDEXED RECORD KEY {name}-K"));
    let environment = |clauses: &str| {
        let files = file("F", "") + &file("G", "") + &file("W", "") + &keyed("X") + &keyed("Y");
        format!("INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{files}I-O-CONTROL.\n{clauses}.")
    };
    // That of G is the longest, and comes after other data.
    let data = "FILE SECTION.\nFD F.\n01 F-R PIC XX.\nFD X.\n01 X-R. 02 X-K PIC XX.\nFD G.\n01 G-R PIC X(4).\n01 G-Q. 02 PIC XX. 02 G-E PIC XX.\n\
        SD W.\n01 W-R PIC XXX.\nFD Y.\n01 Y-R. 02 Y-K PIC XX.";
    let procedure = "MOVE 'xy' TO X-R MOVE '--' TO Y-R MOVE 'abcd' TO G-R MOVE 'AB' TO F-R DISPLAY G-R W-R G-E X-R Y-R.";
    let run = |clauses: &str, dialect| outcome(&with_environment(&environment(clauses), data, procedure), dialect, b"").replace('\0', "0");
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        assert_eq!(run("SAME RECORD AREA FOR F G W", dialect), "ABcdABccdxy--\n");
        assert_eq!(run("SAME RECORD F G\nSAME RECORD AREA X Y", dialect), "ABcd000cd----\n");
        assert_eq!(run("SAME SORT AREA FOR F G W", dialect), "abcd000cdxy--\n");
    }
    // For IBM this is enough for indexed files, but not for others.
    assert_eq!(run("SAME AREA F G X Y", Dialect::GnuCobol), "abcd000cdxy--\n");
    assert_eq!(run("SAME AREA F G X Y", Dialect::Ibm), "abcd000cd----\n");
    // For Micro Focus the files share all their storage, whatever their organization. That of W starts with spaces (HRLHLHCPRO01U052).
    assert_eq!(run("SAME AREA F G X Y", Dialect::MicroFocus), "ABcd   cdABAB\n");

    let wrong = |clauses: &str, data: &str| lowered(&with_environment(&environment(clauses), data, procedure), Dialect::Ibm).unwrap_err().remove(0);
    assert_eq!(wrong("SAME RECORD F G SAME RECORD G W", data), "G is in SAME RECORD AREA twice");
    assert_eq!(wrong("SAME RECORD F G", &data.replace("FD G", "FD G EXTERNAL")), "G is EXTERNAL, so it cannot be in SAME AREA");
}

/// B is edited also between letters.
#[test]
fn letters_with_spaces() {
    let data = "01 A PIC ABA.\n01 V PIC ABA VALUE 'DEF'.\n01 G.\n 02 G1 PIC ABA.\n 02 G2 PIC AAA.\n 02 G3 PIC XBX.";
    let procedure = "MOVE 'DEF' TO A DISPLAY A V. MOVE ALL '*' TO G INITIALIZE G REPLACING ALPHABETIC BY 'XYZ' DISPLAY G.\n\
        INITIALIZE G REPLACING ALPHANUMERIC-EDITED BY 'XYZ' DISPLAY G.";
    let expected = "D EDEF\n***XYZ***\nX YXYZX Y\n";
    check(data, procedure, expected, expected);
}

/// The continued line counts up to column 72, also if the file has it without the
/// spaces at its end.
#[test]
fn literals_continued_on_the_next_line() {
    let parser = CobolParser::new(ParserConfig::default()).unwrap();
    let display = |literal: &str| {
        let source = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           DISPLAY {literal} \"|\".\n"
        );
        let padded: String = source.lines().map(|l| format!("{l:<72}\n")).collect();
        let shown = [source, padded].map(|source| {
            let results = parser.parse_string(&source);
            assert!(results.valid, "{:?}\n{source}", results.errors);
            let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options::of(Dialect::Ibm));
            let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap_or_else(|_| panic!("{source}"));
            let mut out = Vec::new();
            let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
            assert!(run_in(&programs, world).is_ok());
            String::from_utf8(out).unwrap()
        });
        assert_eq!(shown[0], shown[1], "{literal}");
        shown[0].clone()
    };
    let space = |n: usize| " ".repeat(n);
    assert_eq!(display("\"a\n      -    \"b\""), format!("a{}b|\n", space(51)));
    assert_eq!(display("\"a\"\"\n      -    \"b\""), format!("a\"{}b|\n", space(49)));
    // Lines with nothing but a quote, or a comma.
    assert_eq!(display("\"a\n      -    \"\n      -    \"b\""), format!("a{}b|\n", space(51 + 60)));
    assert_eq!(display("\"a\n      -    \",\n      -    \"b\""), format!("a{},{}b|\n", space(51), space(59)));
    // A comment and an empty line in between.
    assert_eq!(display("\"a\n      * comment\n\n      -    \"b\""), format!("a{}b|\n", space(51)));
    // With as much text as there is room for.
    let full = "a".repeat(52);
    assert_eq!(display(&format!("\"{full}\n      -    \"b\"")), format!("{full}b|\n"));
}

#[test]
fn altered_paragraphs() {
    let both = |text: &str, gnucobol: &str, ibm: &str| {
        let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n{text}");
        assert_eq!(outcome(&text, Dialect::GnuCobol, b""), gnucobol, "{text}");
        assert_eq!(outcome(&text, Dialect::Ibm, b""), ibm, "{text}");
    };
    let switch = "SW. GO TO A.\nA. DISPLAY 'A' GO TO E.\nB. DISPLAY 'B'.\nE. EXIT.";
    let text = format!(
        "M. PERFORM SW THRU E ALTER SW TO PROCEED TO B PERFORM SW THRU E ALTER SW TO A SW2 TO F PERFORM SW THRU E.\n\
         SW2. GO TO M.\n{switch}\nF. DISPLAY 'F' STOP RUN."
    );
    both(&text, "A\nB\nA\nF\n", "A\nB\nA\nF\n");
    // It does nothing until it is altered.
    both("X. GO TO.\nZ. DISPLAY 'Z' ALTER X TO Y GO TO X.\nY. DISPLAY 'Y' STOP RUN.", "Z\nY\n", "Z\nY\n");
    both("X. GO TO.\nZ. DISPLAY 'Z'.", "Z\n", "Z\n");
    // A program which starts anew has nothing altered.
    let calls = |is_initial: &str| format!(
        "CALL 'S' CALL 'S' CANCEL 'S' CALL 'S' STOP RUN.\nIDENTIFICATION DIVISION. PROGRAM-ID. S{is_initial}.\nPROCEDURE DIVISION.\n\
         P. GO TO P1.\nP1. DISPLAY '1' ALTER P TO P2 GOBACK.\nP2. DISPLAY '2' GOBACK.\nEND PROGRAM S.\nEND PROGRAM T."
    );
    both(&calls(""), "1\n2\n1\n", "1\n2\n1\n");
    both(&calls(" INITIAL"), "1\n1\n1\n", "1\n1\n1\n");
    // Independent segments are as at first, if control comes from another one.
    let segments = |number: &str| format!(
        "M SECTION. N. PERFORM S PERFORM S STOP RUN.\nS SECTION {number}.\nP. GO TO P1.\n\
         P1. DISPLAY '1' ALTER P TO P2 GO TO P.\nP2. DISPLAY '2'."
    );
    both(&segments("49"), "1\n2\n2\n", "1\n2\n2\n");
    both(&segments("50"), "1\n2\n2\n", "1\n2\n1\n2\n");

    let refused = |procedure: &str| lowered(&source("01 N PIC 9.", procedure), Dialect::GnuCobol).unwrap_err();
    let no = "X is not a paragraph with nothing but a GO TO";
    for x in ["X. DISPLAY 'X'.", "X. IF N = 1 GO TO Y.", "X. GO TO Y M DEPENDING ON N.", "X SECTION. GO TO Y."] {
        assert_eq!(refused(&format!("GO TO M.\nM. ALTER X TO Y.\n{x}\nY. EXIT.")), [no], "{x}");
    }
}

#[test]
fn closing_for_good_and_tapes() {
    let file = temporary("c");
    let text = |kind: &str, procedure: &str| format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT A ASSIGN TO '{}' {kind} STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD A.\n01 R PIC X(4).\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{procedure}",
        file.display()
    )
    .replace('!', " DISPLAY S ");
    let check = |kind: &str, procedure: &str, gnucobol: &str, ibm: &str| {
        for (dialect, expected) in [(Dialect::GnuCobol, gnucobol), (Dialect::Ibm, ibm)] {
            let _ = std::fs::remove_file(&file);
            assert_eq!(outcome(&text(kind, procedure), dialect, b"").replace('\n', " "), expected, "{kind} {procedure}");
        }
    };
    let lock = "OPEN OUTPUT A CLOSE A LOCK! OPEN INPUT A! CLOSE A REEL! OPEN INPUT A! CLOSE A! OPEN INPUT A!";
    check("", lock, "00 38 07 38 00 00 ", "00 38 42 38 42 38 ");
    let lock = "OPEN OUTPUT A CLOSE A WITH LOCK! OPEN OUTPUT A! CLOSE A WITH LOCK! OPEN INPUT A!";
    check("RELATIVE", lock, "00 38 00 38 ", "00 38 42 38 ");
    let reel = "OPEN OUTPUT A WRITE R FROM 'a' CLOSE A REEL! WRITE R FROM 'b'! CLOSE A UNIT FOR REMOVAL! CLOSE A! CLOSE A REEL!";
    check("", reel, "07 00 07 00 42 ", "07 00 07 00 42 ");
    check("LINE SEQUENTIAL", reel, "07 00 07 00 42 ", "07 00 07 00 42 ");
    let rewind = "OPEN OUTPUT A NO REWIND! CLOSE A WITH NO REWIND! CLOSE A! OPEN INPUT A REEL-END.";
    let rewind = rewind.replace(" OPEN INPUT A REEL-END", " OPEN INPUT A WITH NO REWIND! CLOSE A REEL WITH NO REWIND! CLOSE A!");
    check("", &rewind, "00 07 42 00 07 00 ", "07 07 42 07 07 00 ");
    // GnuCOBOL does not look at these for indexed files.
    let indexed = text("INDEXED RECORD KEY R", "OPEN OUTPUT A CLOSE A REEL! CLOSE A!");
    let _ = std::fs::remove_file(&file);
    assert_eq!(outcome(&indexed, Dialect::GnuCobol, b""), "00\n42\n");
    assert_eq!(lowered(&indexed, Dialect::Ibm).unwrap_err(), ["A is not a sequential file"]);
    let _ = std::fs::remove_file(&file);

    // The lock ends with CANCEL.
    let cancelled = two_programs([["", "", "", "CALL 'S' CALL 'S' CANCEL 'S' CALL 'S'."], ["SELECT F ASSIGN TO '@' STATUS S.", "FD F.\n01 R PIC X.", "", "OPEN OUTPUT F DISPLAY S CLOSE F LOCK."]]);
    let cancelled = cancelled.replace('@', &file.display().to_string());
    assert_eq!(outcome(&cancelled, Dialect::GnuCobol, b""), "00\n38\n00\n");
    // For IBM CANCEL does nothing to a program which CALL with a literal made a part of the
    // one which calls it, with NODYNAM, the default.
    assert_eq!(outcome(&cancelled, Dialect::Ibm, b""), "00\n38\n38\n");
    let _ = std::fs::remove_file(&file);
}

#[test]
fn corresponding() {
    // The same names at all levels. FILLER, tables and REDEFINES do not count.
    let data = "01 A.\n05 X PIC X(3) VALUE 'abc'.\n05 N PIC 9(3) VALUE 123.\n05 G.\n10 P PIC X VALUE 'p'.\n10 Q PIC 99V9 VALUE 45.6.\n\
        05 E PIC X(4) VALUE 'wxyz'.\n05 FILLER.\n10 F PIC X VALUE 'f'.\n05 T PIC 9 OCCURS 2 VALUE 7.\n05 D PIC S9(3)V99 COMP-3 VALUE -12.34.\n\
        01 B.\n05 N PIC Z(4)9.\n05 X PIC X(5).\n05 G.\n10 Q PIC 9V99.\n10 R PIC X.\n10 P PIC XX.\n05 E.\n10 E1 PIC XX.\n10 E2 PIC XXX.\n\
        05 F PIC X.\n05 T PIC 9 OCCURS 2.\n05 D PIC -(4)9.9.\n05 N2 REDEFINES D PIC X.";
    let expected = "  123abc  560*p wxyz ***  -12.3\n";
    check(data, "MOVE ALL '*' TO B MOVE CORRESPONDING A TO B DISPLAY B.", expected, expected);

    // GnuCOBOL finds the subscripts again for each of them, IBM once before the first (Enterprise COBOL 6.4 Language Reference, p. 787).
    let data = "01 T.\n03 V OCCURS 3.\n05 J PIC 9.\n05 P PIC X.\n01 K.\n05 J PIC 9 VALUE 1.\n05 P PIC X.";
    check(data, "MOVE '3a2b1c' TO T MOVE CORR V(J OF K) TO K DISPLAY K.", "3c\n", "3a\n");

    // All are computed, whether one has a size error or not. Edited items are not numbers.
    let data = "01 A.\n05 P PIC 9(3) VALUE 500.\n05 Q PIC 9V9 VALUE 1.5.\n05 R PIC 9 VALUE 3.\n05 S PIC X VALUE '5'.\n05 E PIC Z9.\n\
        01 B.\n05 R PIC 99 VALUE 10.\n05 P PIC 9(3) VALUE 400.\n05 Q PIC 9 VALUE 1.\n05 S PIC 9 VALUE 1.\n05 E PIC 99 VALUE 20.\n01 C.\n05 X PIC 9.";
    let phrases = "ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY 'OK' END-ADD";
    let add = format!("ADD CORR A TO B ROUNDED {phrases} DISPLAY B ADD CORR A TO B {phrases} DISPLAY B ADD CORR A TO C {phrases}.");
    let expected = "OK\n139003120\nSE\n169004120\nOK\n";
    check(data, &add, expected, expected);
    check(data, "SUBTRACT CORRESPONDING A FROM B DISPLAY B ADD 600 TO P OF A.", "071000120\n", "071000120\n");
    let floats = "01 A.\n05 F COMP-2 VALUE 1.5E0.\n05 N PIC 9 VALUE 2.\n01 B.\n05 F PIC 9V99 VALUE 1.\n05 N PIC 99 VALUE 5.";
    check(floats, "ADD CORR A TO B DISPLAY B.", "25007\n", "25007\n");

    for (data, why) in [
        ("01 A.\n05 P PIC X.\n01 B.\n05 P PIC X.\n05 P PIC X.", "not supported: CORRESPONDING with P, as one of the groups has it more than once"),
        ("01 A.\n05 P PIC A.\n01 B.\n05 P PIC 9.", "not supported: CORRESPONDING with P, which cannot be moved to the other one"),
        ("01 A.\n05 P PIC X.\n01 B PIC X.", "B is not a group"),
    ] {
        assert_eq!(lowered(&source(data, "MOVE CORR A TO B."), Dialect::Ibm).unwrap_err(), [why]);
    }
}

#[test]
fn optional_files() {
    let file = temporary("o");
    let text = |kind: &str, procedure: &str| format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT OPTIONAL A ASSIGN TO '{}' {kind} STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD A.\n01 R.\n05 K PIC X.\n05 L PIC X.\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 N PIC 9 VALUE 1.\nPROCEDURE DIVISION.\n{procedure}",
        file.display()
    )
    .replace('!', " DISPLAY S ");
    let check = |kind: &str, procedure: &str, gnucobol: &str, ibm: &str, is_made: bool| {
        for (dialect, expected) in [(Dialect::GnuCobol, gnucobol), (Dialect::Ibm, ibm)] {
            let _ = std::fs::remove_file(&file);
            assert_eq!(outcome(&text(kind, procedure), dialect, b"").replace('\n', " "), expected, "{kind} {procedure}");
            assert_eq!(file.exists(), is_made, "{kind} {procedure}");
        }
    };
    let keys = "ACCESS DYNAMIC RELATIVE KEY N";
    for kind in ["", "LINE SEQUENTIAL", "RELATIVE", "INDEXED RECORD KEY K"] {
        let read = "OPEN INPUT A! READ A AT END DISPLAY 'END' END-READ! READ A! CLOSE A! CLOSE A!";
        check(kind, read, "05 END 10 46 00 42 ", "05 END 10 46 00 42 ", false);
        let extend = "OPEN EXTEND A! WRITE R FROM 'ab'! CLOSE A! OPEN EXTEND A! CLOSE A! OPEN INPUT A! READ A! DISPLAY R.";
        check(kind, extend, "05 00 00 00 00 00 00 ab ", "05 00 00 00 00 00 00 ab ", true);
        let new = if kind == "LINE SEQUENTIAL" { "05 00 " } else { "00 00 " };
        check(kind, "OPEN OUTPUT A! CLOSE A! .", new, "00 00 ", true);
    }
    check("", "OPEN I-O A! READ A! CLOSE A! OPEN I-O A! .", "05 10 00 00 ", "05 10 00 00 ", true);
    // For GnuCOBOL the first READ by a key finds the end. INVALID KEY is not for that.
    let read = "READ A INVALID KEY DISPLAY 'INV' NOT INVALID KEY DISPLAY 'OK' END-READ!";
    let start = "START A KEY = N INVALID KEY DISPLAY 'INV' END-START!";
    for (kind, start) in [(format!("RELATIVE {keys}"), start.to_string()), ("INDEXED ACCESS DYNAMIC RECORD KEY K".to_string(), start.replace("= N", "= K"))] {
        check(&kind, &format!("OPEN INPUT A! {read} {read} {start}"), "05 10 INV 23 INV 23 ", "05 INV 23 INV 23 INV 23 ", false);
        check(&kind, &format!("OPEN INPUT A! {start} {read}"), "05 INV 23 INV 23 ", "05 INV 23 INV 23 ", false);
        check(&kind, &format!("OPEN I-O A! {read} WRITE R FROM 'ab'!"), "05 INV 23 00 ", "05 INV 23 00 ", true);
    }
    // There is no tape to look for, so GnuCOBOL just closes it.
    let reel = "OPEN INPUT A CLOSE A REEL! CLOSE A! OPEN INPUT A CLOSE A NO REWIND!";
    check("", reel, "00 42 00 ", "07 00 07 ", false);

    let sort = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT OPTIONAL A ASSIGN TO '{0}'.\nSELECT B ASSIGN TO '{0}b'.\nSELECT W ASSIGN TO 'w'.\nDATA DIVISION.\nFILE SECTION.\n\
         FD A.\n01 R PIC X.\nFD B.\n01 Q PIC X.\nSD W.\n01 V PIC X.\nPROCEDURE DIVISION.\nOPEN OUTPUT B WRITE Q FROM 'b' WRITE Q FROM 'a' CLOSE B\n\
         SORT W ASCENDING KEY V USING A B GIVING B OPEN INPUT B READ B DISPLAY Q READ B DISPLAY Q.",
        file.display()
    );
    let _ = std::fs::remove_file(&file);
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        assert_eq!(outcome(&sort, dialect, b""), "a\nb\n");
    }
    std::fs::remove_file(format!("{}b", file.display())).unwrap();
}

/// DELETE and REWRITE of relative records which are not there, as cobc 3.2 has them.
#[test]
fn relative_records_which_are_missing() {
    let file = temporary("room");
    let text = |access: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT A ASSIGN TO '{}' RELATIVE ACCESS {access} RELATIVE KEY N STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD A.\n01 R PIC X(4).\n\
             WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 N PIC 9.\nPROCEDURE DIVISION.\n{procedure}",
            file.display()
        )
        .replace('!', " DISPLAY S ")
    };
    let procedure = "OPEN OUTPUT A MOVE 'aaaa' TO R MOVE 1 TO N WRITE R MOVE 3 TO N WRITE R CLOSE A OPEN I-O A
        DELETE A INVALID KEY DISPLAY 'INV' NOT INVALID KEY DISPLAY 'OK' END-DELETE!
        DELETE A INVALID KEY DISPLAY 'INV' NOT INVALID KEY DISPLAY 'OK' END-DELETE!
        MOVE 2 TO N DELETE A! REWRITE R! READ A! MOVE 4 TO N DELETE A! REWRITE R! MOVE 0 TO N DELETE A! CLOSE A.";
    let more = "OPEN EXTEND A WRITE R! DISPLAY N.";
    for (dialect, expected, number) in [
        (Dialect::GnuCobol, "OK 00 OK 00 00 00 23 23 23 24 ", "00 4 "),
        (Dialect::Ibm, "OK 00 INV 23 23 23 23 23 23 23 ", "00 2 "),
    ] {
        let of = |access, procedure| outcome(&text(access, procedure), dialect, b"").replace('\n', " ");
        assert_eq!(of("DYNAMIC", procedure), expected, "{dialect:?}");
        assert_eq!(of("SEQUENTIAL", more), number, "{dialect:?}");
    }
    std::fs::remove_file(&file).unwrap();
}

/// An independent segment is as at first when control goes to it, but not when it comes
/// back to it.
#[test]
fn independent_segments() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n\
                  M SECTION 1.\nM1.\n    PERFORM S.\n    DISPLAY 'AGAIN'.\n    PERFORM S.\n    STOP RUN.\n\
                  P SECTION 2.\nP1.\n    DISPLAY 'PERFORMED'.\n\
                  S SECTION 50.\nS1.\n    GO TO S2.\nS2.\n    DISPLAY 'FIRST'.\n    ALTER S1 TO S3.\n    PERFORM P.\n    GO TO S1.\n\
                  S3.\n    DISPLAY 'ALTERED'.\n";
    let first = "FIRST\nPERFORMED\nALTERED\nAGAIN\n";
    // cobc 3.2 does the same, with -std=cobol85 and by default.
    for dialect in [Dialect::Iso1985, Dialect::Ibm] {
        assert_eq!(outcome(source, dialect, b""), format!("{first}FIRST\nPERFORMED\nALTERED\n"));
    }
    assert_eq!(outcome(source, Dialect::GnuCobol, b""), format!("{first}ALTERED\n"));
}

/// With these clauses in SPECIAL-NAMES.
fn with_names(names: &str, data: &str, procedure: &str) -> String {
    let data = format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{names}.\n{data}\
         PROCEDURE DIVISION.\n{procedure}\n"
    )
}

#[test]
fn switches() {
    // All programs have the same ones, and CANCEL does not change them.
    let inner = "\nIDENTIFICATION DIVISION.\nPROGRAM-ID. I.\nPROCEDURE DIVISION.\nIF ON0 DISPLAY 'I0'. IF OFF7 DISPLAY 'I7'. SET SW7 TO OFF.\n\
                 IF OFF7 DISPLAY 'I7'.\nEND PROGRAM I.\nEND PROGRAM T.\n";
    let other = with_names("UPSI-0 ON A0 UPSI-2 IS S2 ON IS A2", "", "IF A0 DISPLAY 'O0'. IF A2 DISPLAY 'O2'. SET S2 TO ON.\nEND PROGRAM O.").replace("ID. T", "ID. O");
    let procedure = "PERFORM SHOW SET SW0 SW7 TO ON SW1 TO OFF PERFORM SHOW CALL 'O' PERFORM SHOW CANCEL 'O' CALL 'O' CALL 'I'\n\
                     SET SW0 TO OFF IF NOT ON0 AND OFF0 OR OFF1 OF SW1 DISPLAY 'A' END-IF\n\
                     EVALUATE TRUE WHEN ON0 DISPLAY 'B' WHEN OFF0 DISPLAY 'C' END-EVALUATE\n\
                     EVALUATE ON0 ALSO OFF0 WHEN TRUE ALSO ANY DISPLAY 'D' WHEN FALSE ALSO TRUE DISPLAY 'E' END-EVALUATE\n\
                     STOP RUN.\nSHOW.\nIF ON0 DISPLAY '0' END-IF IF NOT OFF1 DISPLAY '1' END-IF IF ON2 DISPLAY '2' END-IF IF ON7 DISPLAY '7' END-IF DISPLAY '='.";
    let names = "UPSI-0 IS SW0 ON STATUS IS ON0 OFF STATUS IS OFF0 UPSI-1 IS SW1 OFF IS OFF1 UPSI-2 ON ON2 UPSI-7 IS SW7 ON ON7 OFF OFF7";
    let text = with_names(names, "", procedure) + inner + &other;
    for (text, dialect) in [(text.clone(), Dialect::Ibm), (text.clone(), Dialect::GnuCobol), (text.replace("UPSI", "SWITCH"), Dialect::GnuCobol)] {
        let programs = lowered(&text, dialect).unwrap();
        for (switches, first, called) in [(vec![], "=", "O0"), (vec![true, false, true], "0 2 =", "O0 O2"), (vec![false, true], "1 =", "O0")] {
            let mut out = Vec::new();
            let second = if switches.len() == 3 { "0 2 7 =" } else { "0 7 =" };
            let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches, arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
            run_in(&programs, world).unwrap();
            let expected = format!("{first} {second} {called} 0 2 7 = O0 O2 I0 I7 A C E ");
            assert_eq!(String::from_utf8(out).unwrap().replace('\n', " "), expected);
        }
    }
    for (names, procedure, why) in [
        ("UPSI-8 IS S", "SET S TO ON.", "not supported: UPSI-8 as a switch"),
        ("SWITCH-37 ON IS S", "IF S DISPLAY 'A'.", "not supported: SWITCH-37 as a switch"),
        ("SYSOUT IS S", "SET S TO ON.", "not supported: SYSOUT as a switch"),
        ("UPSI-1 IS S", "SET S TO 1.", "not supported: SET S TO 1"),
        ("UPSI-1 IS S", "DISPLAY 'A' UPON S.", "not supported: UPON S"),
        ("UPSI-1 IS S ON IS T UPSI-2 IS U", "IF T OF U DISPLAY 'A'.", "T OF U is not a condition"),
    ] {
        assert_eq!(lowered(&with_names(names, "", procedure), Dialect::Ibm).unwrap_err().last().unwrap(), why);
    }
}

#[test]
fn names_for_devices() {
    // What a program names goes before what is always there.
    let names = "SYSIN IS INP SYSOUT IS OUTP SYSERR IS CONSOLE SYSLST IS LIST";
    let procedure = "ACCEPT X FROM INP DISPLAY X UPON OUTP DISPLAY 'E' UPON CONSOLE DISPLAY 'L' UPON LIST DISPLAY 'S' UPON SYSLIST CALL 'I' STOP RUN.\n\
                     IDENTIFICATION DIVISION.\nPROGRAM-ID. I.\nPROCEDURE DIVISION.\nDISPLAY 'I' UPON OUTP.\nEND PROGRAM I.\nEND PROGRAM T.";
    for dialect in [Dialect::Ibm, Dialect::GnuCobol] {
        assert_eq!(outcome(&with_names(names, "01 X PIC X(3).", procedure), dialect, b"hello\n"), "hel\nL\nS\nI\n");
    }

    // For IBM the system input has records of 80 characters, and those which are needed are read.
    let data = "01 X PIC X(170).\n01 Y PIC X(3).";
    let input = format!("{}b\nc\n\nd\n", "a".repeat(79));
    for (from, ibm) in [("", "abc d  "), ("FROM SYSIN", "abc d  "), ("FROM CONSOLE", "ab  c  ")] {
        let text = source(data, &format!("ACCEPT X {from} ACCEPT Y {from} DISPLAY X(79:3) X(170:1) Y."));
        assert_eq!(outcome(&text, Dialect::Ibm, input.as_bytes()), format!("{ibm}\n"), "{from}");
        assert_eq!(outcome(&text, Dialect::GnuCobol, input.as_bytes()), "ab  c  \n");
    }
    let text = source(data, "ACCEPT X DISPLAY X(1:2) X(81:2) X(161:2) '.'.");
    assert_eq!(outcome(&text, Dialect::Ibm, b"ab\ncd\n"), "abcd  .\n");

    let file = temporary("d");
    let text = |names: &str, advancing: &str| format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{names}.\n\
         INPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO '{}'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\n\
         PROCEDURE DIVISION.\nOPEN OUTPUT F WRITE R FROM 'a' AFTER 1 WRITE R FROM 'b' {advancing} CLOSE F.",
        file.display()
    );
    for (name, advancing, gnucobol, ibm) in [
        ("C01", "AFTER ADVANCING N", "\na\x0Cb\n", Ok("\na\x0Cb\n")),
        ("C01", "BEFORE N", "\nab\x0C", Ok("\nab\x0C")),
        ("CSP", "AFTER N", "\na\x0Cb\n", Ok("\na\rb\n")),
        ("C12", "AFTER N", "\na\x0Cb\n", Err("not supported: ADVANCING with a name for C12: only C01 and CSP")),
        ("S05", "AFTER N", "\na\x0Cb\n", Err("not supported: ADVANCING with a name for S05: only C01 and CSP")),
    ] {
        let text = text(&format!("{name} IS N"), advancing);
        assert_eq!(outcome(&text, Dialect::GnuCobol, b""), "");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), gnucobol, "{name} {advancing}");
        match ibm {
            Ok(expected) => {
                assert_eq!(outcome(&text, Dialect::Ibm, b""), "");
                assert_eq!(std::fs::read_to_string(&file).unwrap(), expected, "{name} {advancing}");
            }
            Err(why) => assert_eq!(lowered(&text, Dialect::Ibm).unwrap_err(), [why]),
        }
    }
    std::fs::remove_file(&file).unwrap();
    for (names, procedure, why) in [
        ("SYSPUNCH IS N", "DISPLAY 'A' UPON N.", "not supported: UPON N"),
        ("SYSOUT IS N", "ACCEPT X FROM N.", "not supported: ACCEPT X FROM N"),
        ("SYSOUT IS N SYSERR IS N", "DISPLAY 'A' UPON N.", "N is ambiguous"),
    ] {
        assert_eq!(lowered(&with_names(names, "01 X PIC X.", procedure), Dialect::GnuCobol).unwrap_err().last().unwrap(), why);
    }
}

#[test]
fn classes_of_characters() {
    // Numbers are those of characters, from 1 on.
    let names = "CLASS HEXA IS '0' THRU '9' 'A' THROUGH 'F' CLASS BACK IS 'D' THRU 'A' CLASS MANY IS 'XYZ' '1' CLASS ORDI IS 66 THRU 68 50\n\
                 CLASS FIG IS SPACE ZERO CLASS HIGHS IS HIGH-VALUE LOW-VALUE";
    let data = "01 G.\n05 A PIC X(3).\n05 N PIC 9(3) VALUE 123.\n01 D PIC 9V99 VALUE 1.11.\n01 E PIC ZZ9.\n01 S PIC S9(3) VALUE -123.";
    let procedure = "MOVE '0AF' TO A MOVE 0 TO E IF A HEXA DISPLAY '1' END-IF IF G IS HEXA DISPLAY '2' END-IF IF N HEXA DISPLAY '3' END-IF\n\
                     IF D MANY DISPLAY '5' END-IF IF A IS NOT BACK DISPLAY '6' END-IF\n\
                     MOVE 'DAB' TO A IF A BACK DISPLAY '7' END-IF IF A NOT BACK DISPLAY '8' END-IF MOVE 'ZX1' TO A IF A MANY DISPLAY '9' END-IF\n\
                     MOVE 'AC1' TO A IF A ORDI DISPLAY '10' END-IF MOVE 'BD2' TO A IF A ORDI DISPLAY '11' END-IF IF E FIG DISPLAY '12' END-IF\n\
                     MOVE HIGH-VALUES TO A IF A HIGHS AND N(2:1) HEXA DISPLAY '13' END-IF EVALUATE TRUE WHEN N HEXA DISPLAY '14' END-EVALUATE.";
    for dialect in [Dialect::Ibm, Dialect::GnuCobol] {
        let shown = outcome(&with_names(names, data, procedure), dialect, b"").replace('\n', " ");
        assert_eq!(shown, "1 2 3 5 6 7 9 10 12 13 14 ");
    }
    let signed = "IF S HEXA DISPLAY 'A' ELSE DISPLAY 'B'.";
    assert_eq!(outcome(&with_names(names, data, signed), Dialect::GnuCobol, b""), "B\n");
    for (names, data, why) in [
        ("CLASS C IS '0'", "01 A PIC S9.", "not supported: the class C for A, which has a sign"),
        ("CLASS C IS '0'", "01 A PIC 9 COMP.", "A has to have USAGE DISPLAY here"),
        ("CLASS C IS 257", "01 A PIC X.", "there is no character with the number 257"),
        ("CLASS C IS 'AB' THRU 'C'", "01 A PIC X.", "there can only be one character before and after THROUGH"),
    ] {
        assert_eq!(lowered(&with_names(names, data, "IF A IS C DISPLAY 'A'."), Dialect::Ibm).unwrap_err(), [why]);
    }
}

/// A file F with this description and SELECT, and what is in it after the
/// program, with `/` for the end of a line. `!` displays the FILE STATUS.
fn with_file(name: &str, (kind, fd): (&str, &str), procedure: &str, dialect: Dialect) -> (String, String) {
    let file = temporary(&format!("{name}-{dialect:?}"));
    let _ = std::fs::remove_file(&file);
    let text = with_file_text(&file.display().to_string(), kind, fd, procedure);
    let shown = outcome(&text, dialect, b"").replace('\n', " ");
    let bytes = std::fs::read(&file).unwrap_or_default();
    let _ = std::fs::remove_file(&file);
    (shown, String::from_utf8(bytes).unwrap().replace('\n', "/"))
}

fn with_file_text(file: &str, kind: &str, fd: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '{file}' {kind} STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F {fd}\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 N PIC 99 VALUE 3.\n01 W PIC X(9).\nPROCEDURE DIVISION.\n{procedure}"
    )
    .replace('!', " DISPLAY S ")
}

#[test]
fn clauses_of_files_which_do_little() {
    let write = "OPEN OUTPUT F WRITE R FROM 'ab'! CLOSE F.";
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        for (kind, fd) in [
            ("PADDING CHARACTER IS '9'", ""), ("PADDING S", ""), ("RECORD DELIMITER IS STANDARD-1", ""),
            ("RECORD DELIMITER ANY-NAME", ""), ("", "LABEL RECORDS ARE STANDARD VALUE OF FILE-LABEL IS 'x'"),
        ] {
            let (shown, bytes) = with_file("clauses", (kind, &format!("{fd}.\n01 R PIC X(3).")), write, dialect);
            assert_eq!((&*shown, &*bytes), ("00 ", "ab "), "{dialect:?} {kind} {fd}");
        }
        // GnuCOBOL has a name for this one.
        let lines = if dialect == Dialect::GnuCobol { "ab/" } else { "ab " };
        let (_, bytes) = with_file("clauses", ("RECORD DELIMITER IS LINE-SEQUENTIAL", ".\n01 R PIC X(3)."), write, dialect);
        assert_eq!(bytes, lines, "{dialect:?}");

        let with_code_set = |alphabet: &str| {
            let text = with_file_text("f", "", "CODE-SET IS A.\n01 R PIC X(3).", "CLOSE F.");
            let names = format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES. ALPHABET A IS {alphabet}.");
            lowered(&text.replace("ENVIRONMENT DIVISION.", &names), dialect).map(|_| ())
        };
        assert_eq!(with_code_set("STANDARD-1"), Ok(()));
        assert_eq!(with_code_set("NATIVE"), Ok(()));
        assert_eq!(with_code_set("'A' ALSO 'B'").unwrap_err(), ["not supported: A for CODE-SET"]);
        assert!(with_code_set("EBCDIC").is_err());
    }
    let wrong = |kind: &str| lowered(&with_file_text("f", kind, ".\n01 R PIC X(3).", "CLOSE F."), Dialect::GnuCobol).map(|_| ());
    assert!(wrong("LINE SEQUENTIAL RECORD DELIMITER IS STANDARD-1").is_err());
    assert!(wrong("RELATIVE RECORD DELIMITER IS ANY-NAME").is_err());
}

/// GnuCOBOL does not write them as lines, and tells if it reads one.
#[test]
fn control_characters_in_lines() {
    let write = "OPEN OUTPUT F WRITE R FROM X'610161'! WRITE R FROM X'610961'! WRITE R FROM X'61FF7F'! WRITE R FROM 'abc'! CLOSE F.";
    let gnucobol = outcome(&write_lines(write), Dialect::GnuCobol, b"");
    assert_eq!(gnucobol.replace('\n', " "), "71 71 00 00 ");
    let ibm = outcome(&write_lines(write), Dialect::Ibm, b"");
    assert_eq!(ibm.replace('\n', " "), "00 00 00 00 ");

    let file = temporary("control");
    std::fs::write(&file, b"a\x01c\na\tc\na\x0Cc\nabc\x00\nabc\n").unwrap();
    let read = "OPEN INPUT F PERFORM 6 TIMES READ F! END-PERFORM CLOSE F.";
    let text = with_file_text(&file.display().to_string(), "LINE SEQUENTIAL", ".\n01 R PIC X(3).", read);
    // What is too long comes with the next record.
    assert_eq!(outcome(&text, Dialect::GnuCobol, b"").replace('\n', " "), "09 00 00 06 09 00 ");
    std::fs::remove_file(&file).unwrap();
}

fn write_lines(procedure: &str) -> String {
    let file = temporary("lines");
    with_file_text(&file.display().to_string(), "LINE SEQUENTIAL", ".\n01 R PIC X(3).", procedure)
}

#[test]
fn logical_pages() {
    let check = |fd: &str, procedure: &str, shown: &str, gnucobol: &str, ibm: &str| {
        let fd = format!("{fd}.\n01 R PIC X(2).");
        for (dialect, file) in [(Dialect::GnuCobol, gnucobol), (Dialect::Ibm, ibm)] {
            // How many digits LINAGE-COUNTER has is another matter.
            let procedure = procedure.replace("SHOW", "MOVE LINAGE-COUNTER TO N DISPLAY N");
            let expected = (shown.to_string(), file.to_string());
            assert_eq!(with_file("pages", ("", &fd), &procedure, dialect), expected, "{fd} {procedure}");
        }
    };
    let eop = "AT END-OF-PAGE DISPLAY 'E' NOT AT EOP DISPLAY 'N' END-WRITE SHOW";
    // The footing starts at line 3. What does not fit goes to the next page.
    let lines = format!(
        "OPEN OUTPUT F SHOW WRITE R FROM 'a' BEFORE 1 LINE {eop} WRITE R FROM 'b' AFTER ADVANCING 1 LINE {eop}\n\
         WRITE R FROM 'c' BEFORE 2 LINES {eop} WRITE R FROM 'd' AFTER PAGE {eop} CLOSE F."
    );
    check("LINAGE IS 3 LINES WITH FOOTING AT 3 LINES AT TOP 1 LINES AT BOTTOM 2", &lines, "01 N 02 E 03 E 01 N 01 ", "/a/b/c/////////d/", "/a //b c //////////d /");
    // Without a footing only the end of the page counts.
    let plain = format!("OPEN OUTPUT F WRITE R FROM 'a' {eop} WRITE R FROM 'b' {eop} WRITE R FROM 'c' CLOSE F.");
    check("LINAGE 2", &plain, "N 02 E 01 ", "a/b/c/", "/a /b /c /");
    // The values of items count for the next page.
    let items = format!("OPEN OUTPUT F MOVE 1 TO N WRITE R FROM 'a' BEFORE PAGE {eop} CLOSE F.");
    let items = items.replace("SHOW", "IF LINAGE-COUNTER OF F = 1 DISPLAY 'ONE' END-IF MOVE LINAGE-COUNTER TO W DISPLAY W(1:1)");
    let (shown, _) = with_file("pages-items", ("", "LINAGE N.\n01 R PIC X(2)."), &items, Dialect::GnuCobol);
    assert_eq!(shown, "N ONE 0 ");

    let of = |linage: &str, procedure: &str, dialect| with_file("pages-wrong", ("", &format!("LINAGE {linage}.\n01 R PIC X(2).")), procedure, dialect);
    // No page has so many lines.
    let wrong = "OPEN OUTPUT F! WRITE R FROM 'a'! CLOSE F! .";
    assert_eq!(of("2 FOOTING 3", wrong, Dialect::GnuCobol), ("57 30 00 ".into(), String::new()));
    assert_eq!(of("2 FOOTING 3", wrong, Dialect::Ibm).0, "the numbers of lines for the LINAGE of F are not valid");
    let later = "OPEN OUTPUT F! MOVE 0 TO N WRITE R FROM 'a' BEFORE 3! WRITE R FROM 'b' BEFORE 1! WRITE R FROM 'c' AFTER 1! CLOSE F! .";
    assert_eq!(of("N TOP 1", later, Dialect::GnuCobol), ("00 57 57 57 00 ".into(), "/a///b/".into()));
    // Control characters are not for lines.
    let control = "OPEN OUTPUT F MOVE LOW-VALUES TO R WRITE R BEFORE 1! WRITE R AFTER 2! CLOSE F.";
    assert_eq!(of("3", control, Dialect::GnuCobol), ("71 71 ".into(), "/".into()));

    // Programs in the one which has the file see its LINAGE-COUNTER, too.
    let nested = "OPEN OUTPUT F CALL 'I' IF LINAGE-COUNTER = 2 DISPLAY 'TWO' END-IF CLOSE F STOP RUN.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. I.\nPROCEDURE DIVISION.\nWRITE R FROM 'i' BEFORE 1\n\
                  IF LINAGE-COUNTER OF F = 2 DISPLAY 'IN' END-IF.\nEND PROGRAM I.\nEND PROGRAM F.\n";
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        assert_eq!(with_file("pages-nested", ("", "GLOBAL LINAGE 5.\n01 R PIC X(2)."), nested, dialect).0, "IN TWO ");
    }

    let errors = |kind: &str, fd: &str, procedure: &str, dialect| {
        lowered(&with_file_text("f", kind, &format!("{fd}.\n01 R PIC X(2)."), procedure), dialect).unwrap_err().remove(0)
    };
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        let of = |fd: &str, procedure: &str| errors("", fd, procedure, dialect);
        assert_eq!(of("LINAGE 5", "MOVE 1 TO LINAGE-COUNTER."), "only WRITE can change LINAGE-COUNTER");
        assert_eq!(of("", "IF LINAGE-COUNTER = 1 STOP RUN."), "there is no LINAGE for this LINAGE-COUNTER");
        assert_eq!(of("LINAGE 5", "OPEN INPUT F."), "not supported: reading a file with LINAGE");
        assert_eq!(of("EXTERNAL LINAGE 5", "CLOSE F."), "not supported: LINAGE for the EXTERNAL file F");
        let relative = errors("RELATIVE", "LINAGE 5", "CLOSE F.", dialect);
        assert_eq!(relative, "LINAGE is not possible for F, as it is not a sequential file");
    }
    let no_page = "WRITE R EOP DISPLAY 'E' END-WRITE.";
    assert_eq!(errors("", "", no_page, Dialect::Ibm), "END-OF-PAGE is not possible for F, as it has no LINAGE");
    // For GnuCOBOL it never comes.
    let never = "OPEN OUTPUT F WRITE R FROM 'a' AFTER 1 EOP DISPLAY 'E' NOT EOP DISPLAY 'N' END-WRITE CLOSE F.";
    assert_eq!(with_file("pages-none", ("", ".\n01 R PIC X(2)."), never, Dialect::GnuCobol).0, "N ");
}

#[test]
fn lengths_by_record_contains() {
    let check = |kind: &str, fd: &str, procedure: &str, gnucobol: (&str, &str), ibm: (&str, &str)| {
        for (dialect, (shown, file)) in [(Dialect::GnuCobol, gnucobol), (Dialect::Ibm, ibm)] {
            let (a, b) = with_file("contains", (kind, fd), procedure, dialect);
            assert_eq!((&*a, &*b.replace('\0', "0")), (shown, file), "{dialect:?} {fd}");
        }
    };
    let one = "OPEN OUTPUT F WRITE R FROM 'abc' CLOSE F OPEN INPUT F MOVE ALL '-' TO W READ F INTO W! DISPLAY R '|' CLOSE F.";
    // For IBM all records have this length, with what is in the area. For GnuCOBOL
    // it only is what they have at most.
    check("", "RECORD CONTAINS 5 CHARACTERS.\n01 R PIC X(3).", one, ("00 abc| ", "0\u{3}00abc"), ("00 abc| ", "abc00"));
    // Lines end where they end.
    check("LINE SEQUENTIAL", "RECORD 5.\n01 R PIC X(3).", one, ("00 abc| ", "abc/"), ("00 abc| ", "abc/"));
    let two = "OPEN OUTPUT F WRITE Q FROM 'defgh' WRITE R FROM 'abc' CLOSE F\n\
               OPEN INPUT F READ F INTO W DISPLAY W '|' READ F INTO W DISPLAY W '|' Q '|' CLOSE F.";
    // INTO takes what was read, though the rest is still in the area. For IBM the rest is
    // undefined, and Q cannot be used.
    let gnucobol = ("defgh    | abc      |abcgh| ", "0\u{5}00defgh0\u{3}00abc");
    let undefined = "defgh    | Q is used, but READ left it undefined, as the record of F was shorter (\"READ statement notes\" in the Language Reference of 6.4; no IBM manual from OS/VS COBOL of 1983 to Enterprise COBOL 6.4 tells what these bytes hold, see docs/evidence/README.md#ibm-rest-of-area)";
    let varying = (undefined, "0\u{9}00defgh0\u{7}00abc");
    check("", "RECORD 5.\n01 R PIC X(3).\n01 Q PIC X(5).", two, gnucobol, ("defgh    | abcgh    |abcgh| ", "defghabcgh"));
    check("", "RECORD 3 TO 5.\n01 R PIC X(3).\n01 Q PIC X(5).", two, gnucobol, varying);
    // TO tells IBM nothing new about records of the same length.
    check("", "RECORD 2 TO 3.\n01 R PIC X(3).", one, ("00 abc| ", "0\u{3}00abc"), ("00 abc| ", "abc"));

    // The shortest has as many occurrences as OCCURS has at least.
    let table = ".\n01 R. 02 C PIC 9. 02 T PIC X OCCURS 2 TO 4 DEPENDING ON C.";
    let write = "OPEN OUTPUT F MOVE '3abcd' TO R WRITE R! MOVE 1 TO C WRITE R! CLOSE F.";
    assert_eq!(with_file("contains", ("", &format!("RECORD 3 TO 5{table}")), write, Dialect::GnuCobol), ("00 44 ".to_string(), "\0\u{4}\0\03abc".to_string()));
    // For IBM the length of a record with fewer occurrences is the point URR060, so WRITE does not get there.
    let (shown, bytes) = with_file("contains", ("", &format!("RECORD 3 TO 5{table}")), write, Dialect::Ibm);
    assert!(shown.starts_with("00 the number of occurrences in R is 1, and has to be from 2 to 4 (URR060 "), "{shown}");
    assert_eq!(bytes, "\0\u{8}\0\03abc");
    // With DEPENDING ON it is the same if no other number is given.
    let write = "OPEN OUTPUT F MOVE 2 TO N WRITE R FROM 'abc'! MOVE 4 TO N WRITE Q FROM 'defgh'! CLOSE F.";
    check("", "RECORD VARYING DEPENDING ON N.\n01 R PIC X(3).\n01 Q PIC X(5).", write, ("44 00 ", "0\u{4}00defg"), ("44 00 ", "0\u{8}00defg"));

    // GnuCOBOL cuts a length which is too large, but not for REWRITE. There it also has
    // to be the one which the record is described with.
    let write = "OPEN OUTPUT F MOVE 9 TO N WRITE R FROM 'abc'! WRITE Q FROM 'defgh'! CLOSE F OPEN I-O F READ F MOVE 4 TO N\n\
                 REWRITE R FROM 'xyz'! CLOSE F OPEN I-O F READ F MOVE 3 TO N REWRITE R FROM 'xyz'! CLOSE F.";
    let (shown, bytes) = with_file("rewrite", ("", "RECORD VARYING FROM 2 TO 5 DEPENDING ON N.\n01 R PIC X(3).\n01 Q PIC X(5)."), write, Dialect::GnuCobol);
    assert_eq!((&*shown, &*bytes), ("00 00 44 00 ", "\0\u{3}\0\0xyz\0\u{5}\0\0defgh"));

    let wrong = |fd: &str, dialect| lowered(&with_file_text("f", "", &format!("{fd}.\n01 R PIC X(3)."), "CLOSE F."), dialect).map(|_| ());
    for fd in ["RECORD 2", "RECORD 4 TO 5", "RECORD 2 TO 5", "RECORD VARYING FROM 4 TO 5"] {
        assert_eq!(wrong(fd, Dialect::Ibm).unwrap_err(), ["the records of F have from 3 to 3 bytes"], "{fd}");
        // GnuCOBOL goes by the records then, with a warning.
        assert_eq!(wrong(fd, Dialect::GnuCobol), Ok(()), "{fd}");
    }
}

#[test]
fn currency_signs_for_functions() {
    let data = "01 N PIC S9(5)V99.\n01 T PIC 99.\n01 F PIC X(3) VALUE 'F'.\n01 CHF PIC X(3) VALUE 'CHF'.";
    let show = |arguments: &str| format!("COMPUTE N = FUNCTION NUMVAL-C({arguments}) COMPUTE T = FUNCTION TEST-NUMVAL-C({arguments}) DISPLAY N ' ' T.");
    let both = |arguments: &str, shown: &str| check(data, &show(arguments), &format!("{shown}\n"), &format!("{shown}\n"));
    both("' - $ 1,234.5' '$'", "-01234.50 00");
    both("'CHF 12.50-' CHF", "-00012.50 00");
    both("'F5CR' 'F'", "-00005.00 00");
    both("'12' 'F'", "+00012.00 00");
    // cobc gets a number from these as well, though its TEST-NUMVAL-C objects.
    check(data, &show("'$5' 'F'"), "NUMVAL cannot get a number from \"$5\"", "NUMVAL cannot get a number from \"$5\"");
    let test = "COMPUTE T = FUNCTION TEST-NUMVAL-C('chf 5' CHF) DISPLAY T COMPUTE T = FUNCTION TEST-NUMVAL-C('5 F' 'F') DISPLAY T.";
    check(data, test, "01\n03\n", "01\n03\n");
    // Spaces around the sign are not allowed for IBM.
    check(data, &show("'F5' F"), "+00005.00 00\n", "\"F  \" cannot be a currency sign");
    check(data, &show("'-5' '-'"), "\"-\" cannot be a currency sign", "\"-\" cannot be a currency sign");

    let with_clause = |clause: &str, arguments: &str| {
        source(data, &show(arguments)).replace("DATA DIVISION", &format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{clause}.\nDATA DIVISION"))
    };
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        let clause = "CURRENCY SIGN IS 'F'";
        assert_eq!(outcome(&with_clause(clause, "'F5'"), dialect, b""), "+00005.00 00\n");
        assert_eq!(outcome(&with_clause(clause, "'$5' '$'"), dialect, b""), "+00005.00 00\n");
        assert_eq!(outcome(&with_clause(clause, "'$5'"), dialect, b""), "NUMVAL cannot get a number from \"$5\"");
        let refused = |clause: &str, why: &str| {
            let errors = lowered(&with_clause(clause, "'F5'"), dialect).map(|_| ()).unwrap_err();
            assert!(errors.iter().all(|e| e.contains(why)), "{errors:?}");
        };
        if dialect == Dialect::GnuCobol {
            refused("CURRENCY SIGN IS 'EUR' PICTURE SYMBOL '@'", "PICTURE SYMBOL");
        }
        refused("CURRENCY 'F' CURRENCY 'H'", "more than one");
    }
    // Without argument-2 and with PICTURE SYMBOL, which cobc does not tell: IBM takes the symbol ("the
    // currency symbol specified for the program", NUMVAL-C, p. 607 of the Language Reference of Enterprise
    // COBOL 6.4), Micro Focus the currency string (HRLHLHPDF711).
    let eur = "CURRENCY SIGN IS 'EUR' PICTURE SYMBOL '@'";
    assert_eq!(outcome(&with_clause(eur, "'@5'"), Dialect::Ibm, b""), "+00005.00 00\n");
    assert_eq!(outcome(&with_clause(eur, "'EUR5'"), Dialect::Ibm, b""), "NUMVAL cannot get a number from \"EUR5\"");
    assert_eq!(outcome(&with_clause(eur, "'EUR5'"), Dialect::MicroFocus, b""), "+00005.00 00\n");
}

/// A program which calls another one.
fn calling(data: &str, call: &str, linkage: &str, header: &str, body: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n\
         MOVE 5 TO RETURN-CODE.\n{call}\nDISPLAY ' RC ' RETURN-CODE. STOP RUN.\nEND PROGRAM T.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION {header}.\n{body}\nGOBACK.\nEND PROGRAM SUB.\n"
    )
}

#[track_caller]
fn check_call(data: &str, call: &str, linkage: &str, header: &str, body: &str, expected: &str) {
    assert_eq!(outcome(&calling(data, call, linkage, header, body), Dialect::GnuCobol, b""), expected, "{data} {call}");
}

#[test]
fn numbers_by_value() {
    let long = |item: &str, expected: &str| {
        let data = format!("01 A {item}.");
        check_call(&data, "CALL 'SUB' USING BY VALUE A.", "01 X PIC S9(18) COMP-5.", "USING BY VALUE X", "DISPLAY X NO ADVANCING.", &format!("{expected} RC +000000000\n"));
    };
    // The decimal point does not count.
    long("PIC S9(5)V99 COMP-3 VALUE 99999.99", "+00000000000009999999");
    long("PIC 9(9)V9(9) COMP VALUE 12.5", "+00000000012500000000");
    long("PIC S9(4)P COMP VALUE 120", "+00000000000000000012");
    long("PIC S9(9) COMP-3 VALUE -123456789", "-00000000000123456789");
    long("PIC S9(12) COMP VALUE -99999999999", "-00000000099999999999");
    long("PIC 9(9) COMP-5 VALUE 4000000000", "+00000000004000000000");
    long("PIC 9(10) COMP-5 VALUE 9999999999", "+00000000009999999999");
    // Only 4 bytes of those which are not binary.
    long("PIC 9(18) COMP-3 VALUE 99999999999", "+00000000001215752191");
    long("PIC 9(10) VALUE 9999999999", "+00000000001410065407");
    long("PIC 9(12) VALUE 999999999999", "-00000000000727379969");
    let data = "01 A PIC S9(9) VALUE 70006.\n01 B COMP-1 VALUE 1.5.\n01 C2 COMP-2 VALUE -2.25.";
    check_call(
        data,
        "CALL 'SUB' USING BY VALUE -3 1.50 99999999999 LENGTH OF A A A ZERO.",
        "01 X PIC S9(18) COMP-5. 01 Y PIC S9(4) COMP-5. 01 Z PIC S9(18) COMP-5. 01 V PIC 9(4) COMP-5. 01 P PIC S9(4) COMP-5. 01 Q PIC 9(2) COMP. 01 R PIC 9(2) COMP-5.",
        "USING BY VALUE Y X Z V P Q R",
        "DISPLAY X Y Z V P ' ' R.",
        "+00000000000000000150-00003+0000000009999999999900009+04470 000\n RC +000000000\n",
    );
    check_call(data, "CALL 'SUB' USING BY VALUE B C2 BY REFERENCE A. DISPLAY B ' ' C2 A.", "01 X COMP-1. 01 Y COMP-2. 01 Z PIC S9(9).", "USING BY VALUE X Y BY REFERENCE Z",
        "DISPLAY X ' ' Y. ADD 1 TO X Y Z.", "1.5 -2.25\n1.5 -2.25+000070007\n RC +000000000\n");
    // A sign right before a number belongs to it.
    check_call("01 A PIC S9(9) COMP-5 VALUE 9.", "CALL 'SUB' USING BY VALUE 10 -3 A +2.", "01 W PIC S9(4) COMP-5. 01 X PIC S9(4) COMP-5. 01 Y PIC S9(4) COMP-5. 01 Z PIC S9(4) COMP-5.",
        "USING BY VALUE W X Y Z", "DISPLAY W X Y Z.", "+00010-00003+00009+00002\n RC +000000000\n");
    // What is not a number is passed BY CONTENT.
    check_call("01 A PIC X(3) VALUE 'ABC'.", "CALL 'SUB' USING BY VALUE A 'xy'. DISPLAY A.", "01 X PIC X(3). 01 Y PIC XX.", "USING X Y", "DISPLAY X Y. MOVE 'Z' TO X.", "ABCxy\nABC\n RC +000000000\n");
    // Numeric literals are passed in any way.
    check_call("01 A PIC S9(9).", "CALL 'SUB' USING 1.50 BY CONTENT -3 99999999999 LENGTH OF A.", "01 X PIC S9(18) COMP-5. 01 Y PIC S9(9) COMP-5. 01 Z PIC S9(18) COMP-5. 01 V PIC 9(9) COMP-5.",
        "USING X Y Z V", "DISPLAY X Y Z V.", "+00000000000000000150-0000000003+000000000999999999990000000009\n RC +000000000\n");
}

#[test]
fn what_is_undefined_by_value() {
    let fails = |call: &str, linkage: &str, header: &str, expected: &str| {
        let data = "01 A PIC 9(4) COMP-5 VALUE 1. 01 F COMP-1 VALUE 1.";
        assert_eq!(outcome(&calling(data, call, linkage, header, "DISPLAY X."), Dialect::GnuCobol, b""), expected, "{call}");
    };
    let number = "01 X PIC 9(4) COMP-5.";
    fails("CALL 'SUB' USING BY VALUE A.", number, "USING X", "A is passed BY VALUE, but SUB has the parameter X BY REFERENCE");
    fails("CALL 'SUB' USING A.", number, "USING BY VALUE X", "A is passed BY REFERENCE or BY CONTENT, but SUB has the parameter X BY VALUE");
    fails("CALL 'SUB' USING BY VALUE F.", number, "USING BY VALUE X", "F is passed BY VALUE, but is not described as the parameter X");
    fails("CALL 'SUB' USING OMITTED.", number, "USING X", "X is used, but the program was called without it");
    let refused = |call: &str, linkage: &str, header: &str, expected: &str| {
        let errors = lowered(&calling("01 A PIC X. 01 N PIC S9(9) COMP-5.", call, linkage, header, "CONTINUE."), Dialect::GnuCobol).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("CONTINUE.", "01 X PIC 9(4) COMP-3.", "USING BY VALUE X", "the parameter X is BY VALUE, and so has to be COMP-5, COMP-1 or COMP-2");
    refused("CONTINUE.", "01 X PIC S9(9) COMP-5.", "RETURNING X", "cobc does not give its item any storage");
    refused("CALL 'SUB' RETURNING A.", "", "", "A after RETURNING has to be a number");
    refused("CALL 'SUB' USING BY VALUE SIZE 4 N.", "", "", "not supported");
    refused("CALL 'SUB' USING BY VALUE 1.5E0.", "", "", "a literal in floating point BY VALUE");
}

#[test]
fn returning() {
    // It gets the RETURN-CODE of the other program, and that of this one stays.
    check_call("01 A PIC 99 VALUE 5. 01 B PIC S9(3)V9 COMP-3 VALUE 1. 01 C1 COMP-1. 01 U PIC 9(4) COMP. 01 N PIC S9(4) COMP-5.",
        "CALL 'SUB' RETURNING A. CALL 'SUB' RETURNING INTO B. CALL 'SUB' GIVING C1. CALL 'SUB' RETURNING U. DISPLAY A ' ' B ' ' C1 ' ' U. CALL 'SUB' RETURNING NOTHING. DISPLAY RETURN-CODE.",
        "", "", "MOVE -12345 TO RETURN-CODE.", "45 -345.0 -12345 2345\n+000000005\n RC +000000005\n");
    check_call("01 A PIC S9(9) COMP-5 VALUE 1 OCCURS 3. 01 I PIC 9 VALUE 1.", "CALL 'SUB' USING I RETURNING A(I). DISPLAY A(1) A(2).\nCALL 'NONE' RETURNING A(1) ON EXCEPTION DISPLAY 'E' A(1) END-CALL.\nCALL 'SUB' USING I RETURNING RETURN-CODE.",
        "01 X PIC 9.", "USING X", "MOVE 2 TO X. MOVE 8 TO RETURN-CODE.", "+0000000001+0000000008\nE+0000000001\n RC +000000008\n");
}

/// As cobc 3.2 does it with -std=ibm.
#[test]
fn items_after_variable_tables() {
    let data = "01 C PIC 9 VALUE 2.\n01 G.\n 05 G1.\n 10 N PIC 9 VALUE 4.\n 10 P PIC 9 VALUE 3.\n 10 T PIC X(2) OCCURS 1 TO 4 DEPENDING ON N.\n\
        05 E PIC X(3) VALUE 'eee'.\n 05 U PIC 99 OCCURS 1 TO 3 DEPENDING ON P INDEXED BY X.\n 05 Z.\n 10 Z1 PIC S9(3) COMP-3.\n\
        10 Z2 PIC X OCCURS 3.\n 05 V PIC X OCCURS 1 TO 3 DEPENDING ON C.\n\
        01 H.\n 05 HN PIC 9.\n 05 HT PIC X OCCURS 1 TO 4 DEPENDING ON HN.\n01 W PIC X(40).\n01 K PIC 99.";
    let measured = [
        ("MOVE '43a1a2a3a4eee112233' TO G MOVE FUNCTION LENGTH(G) TO K DISPLAY K ' ' G1 '|' E '|' E(2:2) '|' U(1) U(3)", "26 43a1a2a3a4|eee|ee|1133\n"),
        ("MOVE '43a1a2a3a4eee112233' TO G MOVE 3 TO N DISPLAY G1 '|' E '|' E(2:2)", "33a1a2a3|a4e|4e\n"),
        ("MOVE '43a1a2a3a4eee112233' TO G SET X TO 1 SEARCH U WHEN U(X) = 22 DISPLAY 'FOUND'", "FOUND\n"),
        // The number in the group is that from before.
        ("MOVE 'xyz' TO E MOVE '24MNOPQRST' TO G1 DISPLAY G1 '|' E '|' E(2:1)", "24MNOP|QRS|R\n"),
        ("MOVE 2 TO N MOVE 'xyz' TO E INITIALIZE E U(1) Z DISPLAY E U(1) Z2(1) '.' IF Z1 = 0 DISPLAY 'ZERO'", "   00 .\nZERO\n"),
        ("MOVE 4 TO HN MOVE '4ABCD' TO H MOVE 1 TO HN MOVE '4WXYZ' TO H DISPLAY H", "4WBCD\n"),
        ("MOVE 2 TO HN MOVE ALL 'x' TO H MOVE 2 TO HN INITIALIZE H MOVE 4 TO HN DISPLAY H '.'", "4    .\n"),
        ("MOVE 1 TO N MOVE 2 TO P MOVE '12zzEEE4455' TO G STRING 'abcde' DELIMITED BY SIZE INTO E DISPLAY G1 E U(1) U(2)", "12zzabc4455\n"),
    ];
    for (code, expected) in measured {
        assert_eq!(shown_by(&["GC", "GC+IBM"], data, &format!("{code}.")), expected, "{code}");
    }
    // Neither is what cobc does right, nor the same in all statements.
    let refused = |rules: &[&str], data: &str, code: &str, expected: &str| {
        let names: Vec<String> = rules.iter().map(|r| r.to_string()).collect();
        let rules = cobaltite_rules::Rules::load(&names, std::path::Path::new("")).unwrap();
        let errors = lowered_with(&source(data, code), rules.into()).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused(&["GC", "GC+IBM"], data, "INITIALIZE G.", "INITIALIZE of G, as there is something after an OCCURS DEPENDING ON in it");
    refused(&["GC", "GC+IBM"], data, "INITIALIZE G1.", "INITIALIZE of G1, which has an OCCURS DEPENDING ON, and something after it");
    let nested = "01 C PIC 9.\n01 T.\n 02 R OCCURS 2.\n 03 E PIC X OCCURS 1 TO 5 DEPENDING ON C.";
    refused(&["GC", "GC+IBM"], nested, "DISPLAY R(2).", "an OCCURS DEPENDING ON is in another table");
    refused(&["GC"], nested, "DISPLAY R(2).", "an OCCURS DEPENDING ON is in another table");
    let redefined = "01 C PIC 9.\n01 G.\n 02 T PIC X OCCURS 1 TO 3 DEPENDING ON C.\n 02 E PIC X(3).\n 02 F REDEFINES E PIC 9(3).";
    refused(&["GC", "GC+IBM"], redefined, "DISPLAY E.", "there are both REDEFINES and something after an OCCURS DEPENDING ON");
    // With -std=default cobc refuses these items, and with -std=mf some of them move and some do not.
    refused(&["GC"], data, "DISPLAY E.", "E is after an OCCURS DEPENDING ON");
    refused(&["GC", "GC+MF"], data, "DISPLAY E.", "E is after an OCCURS DEPENDING ON");
}

/// One program with one file, which is not there before and after.
fn shown_in_file(name: &str, source: &str) -> String {
    let file = temporary(name);
    let shown = outcome(&source.replace("FILE'", &format!("{}'", file.display())), Dialect::GnuCobol, b"");
    let _ = std::fs::remove_file(&file);
    shown
}

const BACK: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. Back.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
SELECT I ASSIGN TO 'FILE' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY K
ALTERNATE RECORD KEY A WITH DUPLICATES LOCK MODE MANUAL SHARING ALL STATUS S.
DATA DIVISION.
FILE SECTION.
FD I.
01 R. 02 K PIC 9. 02 A PIC X.
WORKING-STORAGE SECTION.
01 S PIC XX.
PROCEDURE DIVISION.
MAIN SECTION.
OPEN OUTPUT I
MOVE '1a' TO R WRITE R MOVE '2b' TO R WRITE R MOVE '3b' TO R WRITE R MOVE '5c' TO R WRITE R CLOSE I
OPEN I-O I WITH LOCK
DISPLAY 'opened' PERFORM BACK PERFORM BACK PERFORM NEXT-ONE
DISPLAY 'start' MOVE 3 TO K START I KEY <= K PERFORM BACK PERFORM BACK PERFORM NEXT-ONE
DISPLAY 'alternate' MOVE 'b' TO A START I KEY = A PERFORM NEXT-ONE PERFORM NEXT-ONE PERFORM BACK PERFORM BACK PERFORM BACK
PERFORM NEXT-ONE
DISPLAY 'end' MOVE 5 TO K READ I PERFORM NEXT-ONE PERFORM NEXT-ONE PERFORM BACK PERFORM BACK
DISPLAY 'no key' MOVE 4 TO K READ I PERFORM BACK MOVE 'z' TO A READ I KEY A PERFORM BACK
DISPLAY 'no start' MOVE 9 TO K START I KEY = K PERFORM NEXT-ONE PERFORM BACK PERFORM BACK
MOVE 9 TO K START I KEY = K DELETE I MOVE 2 TO K DELETE I MOVE 9 TO K START I KEY = K PERFORM BACK
DISPLAY 'unlock' UNLOCK I DISPLAY S CLOSE I UNLOCK I RECORDS DISPLAY S
STOP RUN.
BACK. READ I PREVIOUS WITH NO LOCK AT END DISPLAY S ' end' NOT AT END DISPLAY S ' ' R END-READ.
NEXT-ONE. READ I NEXT RETRY 2 TIMES AT END DISPLAY S ' end' NOT AT END DISPLAY S ' ' R END-READ.";

/// Back from where it is, also after the end, and after a READ or START which finds
/// nothing. The phrases for locks do nothing. All as cobc 3.2 shows it.
#[test]
fn reading_backwards() {
    let expected = "opened\n10 end\n00 1a\nstart\n00 3b\n00 2b\n00 3b\n\
        alternate\n00 2b\n00 3b\n00 2b\n00 1a\n10 end\n00 1a\nend\n10 end\n00 5c\n00 3b\n\
        no key\n00 2b\n10 end\nno start\n00 2b\n00 1a\n00 1a\nunlock\n00\n00\n";
    assert_eq!(shown_in_file("back", BACK), expected);
}

/// A READ by a number which is not there goes on from it, except after the end or with zero.
#[test]
fn relative_numbers_without_records() {
    let source = "IDENTIFICATION DIVISION.
PROGRAM-ID. RelK.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
SELECT I ASSIGN TO 'FILE' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY N STATUS S.
DATA DIVISION.
FILE SECTION.
FD I.
01 R PIC X.
WORKING-STORAGE SECTION.
01 S PIC XX.
01 N PIC 9.
PROCEDURE DIVISION.
MAIN SECTION.
OPEN OUTPUT I MOVE 1 TO N WRITE R FROM 'a' MOVE 2 TO N WRITE R FROM 'b' MOVE 5 TO N WRITE R FROM 'e' CLOSE I OPEN I-O I
MOVE 3 TO N READ I DISPLAY S PERFORM NEXT-ONE PERFORM NEXT-ONE
MOVE 1 TO N READ I MOVE 3 TO N START I KEY = N MOVE 3 TO N READ I PERFORM NEXT-ONE
MOVE 1 TO N READ I MOVE 0 TO N READ I PERFORM NEXT-ONE STOP RUN.
NEXT-ONE. READ I NEXT AT END DISPLAY S ' end' NOT AT END DISPLAY S ' ' R END-READ.";
    assert_eq!(shown_in_file("numbers", source), "23\n00 e\n10 end\n00 b\n");
}

#[test]
fn what_files_cannot_do() {
    let refused = |source: &str, dialect: Dialect, why: &str| {
        let errors = lowered(source, dialect).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
    };
    let relative = BACK
        .replace("INDEXED", "RELATIVE")
        .replace("RECORD KEY K\nALTERNATE RECORD KEY A WITH DUPLICATES", "RELATIVE KEY N")
        .replace("01 S PIC XX.", "01 S PIC XX. 01 N PIC 9.");
    refused(&relative, Dialect::GnuCobol, "READ PREVIOUS for a relative file");
    refused(&BACK.replace("DYNAMIC", "RANDOM"), Dialect::GnuCobol, "NEXT and PREVIOUS are not possible with ACCESS MODE RANDOM");
    refused(&BACK.replace("LOCK MODE MANUAL", "LOCK MODE AUTOMATIC"), Dialect::GnuCobol, "I has LOCK AUTOMATIC, so there can be no phrase for locks");
}

const EXCEPTIONS: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. Main-One.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
SELECT My-File ASSIGN TO 'FILE' STATUS S.
SELECT Other-File ASSIGN TO 'FILE' STATUS S.
DATA DIVISION.
FILE SECTION.
FD My-File.
01 MR PIC X.
FD Other-File.
01 OTR PIC X.
WORKING-STORAGE SECTION.
01 S PIC XX.
01 N PIC 99.
01 Z PIC 9 VALUE 0.
01 X PIC XXX.
PROCEDURE DIVISION.
MAIN SECTION.
PERFORM SHOW-IT
OPEN INPUT My-File PERFORM SHOW-IT
OPEN OUTPUT Other-File PERFORM SHOW-IT
COMPUTE N = 1 / Z ON SIZE ERROR CONTINUE END-COMPUTE PERFORM SHOW-IT
COMPUTE N = 100 ON SIZE ERROR CONTINUE END-COMPUTE PERFORM SHOW-IT
COMPUTE N = 10 ON SIZE ERROR CONTINUE END-COMPUTE PERFORM SHOW-IT
STRING 'abcd' DELIMITED BY SIZE INTO X PERFORM SHOW-IT
CALL 'nowhere' ON EXCEPTION CONTINUE END-CALL PERFORM SHOW-IT
CLOSE Other-File CLOSE Other-File PERFORM SHOW-IT
SET LAST EXCEPTION TO OFF PERFORM SHOW-IT
DISPLAY FUNCTION MODULE-ID '<' FUNCTION MODULE-CALLER-ID '>' FUNCTION LENGTH(FUNCTION MODULE-DATE) ' '
FUNCTION LENGTH(FUNCTION MODULE-TIME) ' ' FUNCTION LENGTH(FUNCTION MODULE-FORMATTED-DATE)
CALL 'Inner' STOP RUN.
SHOW-IT. DISPLAY '[' FUNCTION EXCEPTION-STATUS '] ' FUNCTION EXCEPTION-FILE.
IDENTIFICATION DIVISION.
PROGRAM-ID. Inner.
PROCEDURE DIVISION.
DISPLAY FUNCTION MODULE-ID '<' FUNCTION MODULE-CALLER-ID '>'.
END PROGRAM Inner.
END PROGRAM Main-One.";

/// The last exception stays until there is another one, and its file is the last one which
/// something was done with.
#[test]
fn exceptions() {
    let status = |s: &str, file: &str| format!("[{s:31}] {file}\n");
    let expected = [
        status("", "00"),
        status("EC-I-O-PERMANENT-ERROR", "35My-File"),
        status("EC-I-O-PERMANENT-ERROR", "00Other-File"),
        status("EC-SIZE-ZERO-DIVIDE", "00"),
        status("EC-SIZE-OVERFLOW", "00"),
        status("EC-SIZE-OVERFLOW", "00"),
        status("EC-OVERFLOW-STRING", "00"),
        status("EC-PROGRAM-NOT-FOUND", "00"),
        status("EC-I-O-LOGIC-ERROR", "42Other-File"),
        status("", "00"),
        "Main-One<>000000008 000000006 000000020\nInner<Main-One>\n".into(),
    ];
    assert_eq!(shown_in_file("exceptions", EXCEPTIONS), expected.concat());
    // What cobc does then depends on the statement and on the item.
    let text = source("01 N PIC 9.", "ADD 9 9 GIVING N DISPLAY N FUNCTION EXCEPTION-STATUS.");
    let expected = "not supported: the last exception after a number which was too large, without ON SIZE ERROR";
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), expected);
    for name in ["EXCEPTION-LOCATION", "EXCEPTION-STATEMENT", "MODULE-PATH", "MODULE-SOURCE", "LOCALE-DATE('20260131')"] {
        let errors = lowered(&source("", &format!("DISPLAY FUNCTION {name}.")), Dialect::GnuCobol).map(|_| ()).unwrap_err();
        let name = name.split('(').next().unwrap();
        assert!(errors.iter().all(|e| e.starts_with(&format!("not supported: {name}, as what it gives depends on"))), "{errors:?}");
    }
}

/// cobc 3.2 refuses a part of these, also after `()`, and takes one of WHEN-COMPILED.
#[test]
fn functions_without_parts() {
    for name in ["EXCEPTION-STATUS", "EXCEPTION-FILE", "MODULE-ID", "MODULE-CALLER-ID", "MODULE-DATE", "MODULE-TIME", "MODULE-FORMATTED-DATE"] {
        for call in [format!("{name}(1:2)"), format!("{name} ()(1:2)")] {
            let errors = lowered(&source("", &format!("DISPLAY FUNCTION {call}.")), Dialect::GnuCobol).map(|_| ()).unwrap_err();
            assert_eq!(errors, [format!("{name} cannot have reference modification")], "{call}");
        }
    }
    let text = source("", "DISPLAY FUNCTION LENGTH(FUNCTION WHEN-COMPILED(3:2)).");
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), "000000002\n");
}

/// cobc 3.2 takes empty parentheses after these, with the same outcome as without.
#[test]
fn empty_parentheses() {
    for name in ["EXCEPTION-LOCATION", "EXCEPTION-STATEMENT"] {
        let refused = |call: &str| lowered(&source("", &format!("DISPLAY FUNCTION {call}.")), Dialect::GnuCobol).map(|_| ()).unwrap_err();
        assert_eq!(refused(&format!("{name} ()")), refused(name), "{name}");
    }
    for name in ["PI", "E", "EXCEPTION-STATUS", "EXCEPTION-FILE", "MODULE-ID"] {
        let shown = |call: &str| outcome(&source("", &format!("DISPLAY FUNCTION {call}.")), Dialect::GnuCobol, b"");
        assert_eq!(shown(&format!("{name} ()")), shown(name), "{name}");
    }
    let text = source("01 N PIC 9(5).", "MOVE FUNCTION SECONDS-PAST-MIDNIGHT () TO N.");
    assert!(lowered(&text, Dialect::GnuCobol).is_ok());
}

/// For other dialects there is nothing which tells what they do.
#[test]
fn only_for_gnucobol() {
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        let refuses = |text: &str, why: &str| {
            let errors = lowered(text, dialect).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains(&format!("not supported: {why}"))), "{errors:?}");
        };
        for name in ["EXCEPTION-STATUS", "EXCEPTION-FILE", "MODULE-ID", "MODULE-CALLER-ID", "MODULE-DATE", "MODULE-TIME", "MODULE-FORMATTED-DATE"] {
            refuses(&source("", &format!("DISPLAY FUNCTION {name}.")), &format!("FUNCTION {name}"));
        }
        // Micro Focus has LOCK MODE, and WITH LOCK of OPEN (HRLHLHPDF209, HRLHLHPDFA07, see tests/mf_one_path.rs).
        if dialect == Dialect::Ibm {
            refuses(BACK, "LOCK MODE MANUAL");
        }
        let plain = BACK.replace(" LOCK MODE MANUAL SHARING ALL", "");
        for part in ["READ I PREVIOUS", "OPEN I-O I WITH LOCK", "UNLOCK I"] {
            // Micro Focus has READ PREVIOUS (HRLHLHPDFB03, see tests/mf_record_locks/cases.rs) and UNLOCK (HRLHLHPDFC0A of Visual COBOL 11.0, see
            // tests/micro_focus.rs).
            if dialect == Dialect::Ibm {
                refuses(&plain, part);
            }
        }
    }
    // Format 3 of READ, which has PREVIOUS, is for relative and indexed files, read in sequence (HRLHLHPDFB03).
    let back = |clauses: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. BackOfMf.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT I ASSIGN TO 'FILE' {clauses}.\nDATA DIVISION.\n\
             FILE SECTION.\nFD I.\n01 R PIC X.\nWORKING-STORAGE SECTION.\n01 N PIC 9.\nPROCEDURE DIVISION.\nOPEN INPUT I READ I PREVIOUS AT END DISPLAY 'END' END-READ CLOSE I STOP RUN.\n"
        )
    };
    let refused = |text: &str, why: &str| {
        let errors = lowered(text, Dialect::MicroFocus).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}\n{text}");
    };
    for organization in ["", "ORGANIZATION SEQUENTIAL", "ORGANIZATION LINE SEQUENTIAL"] {
        refused(&back(organization), "I is a sequential file, and READ PREVIOUS is only for relative and indexed files (format 3 of HRLHLHPDFB03)");
    }
    for organization in ["ORGANIZATION RELATIVE ACCESS RANDOM RELATIVE KEY N", "ORGANIZATION INDEXED ACCESS RANDOM RECORD KEY R"] {
        refused(&back(organization), "NEXT and PREVIOUS are not possible with ACCESS MODE RANDOM");
    }
}

/// When the program was compiled is when it starts here.
#[test]
fn time_of_the_module() {
    let now = || cobaltite_runtime::functions::Now { year: 2026, month: 1, day: 4, hour: 8, minute: 0, second: 5, hundredths: 0, offset_minutes: 0 };
    let text = source("", "DISPLAY FUNCTION MODULE-DATE ' ' FUNCTION MODULE-TIME ' ' FUNCTION MODULE-FORMATTED-DATE.");
    let mut out = Vec::new();
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    run_in(&lowered(&text, Dialect::GnuCobol).unwrap(), world).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "20260104 080005 Jan 04 2026 08:00:05\n");
}

/// A word which is not understood is not skipped: cobc 3.2 has a syntax error.
#[test]
fn words_which_are_not_understood() {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    for after in ["UNLOCK I XYZ.", "UNLOCK I XYZ\n", "UNLOCK I XYZ"] {
        let text = BACK.replacen("CLOSE I", &format!("{after} CLOSE I"), 1);
        let results = parser.parse_string(&text);
        if results.valid {
            let rules = readable(cobaltite_semantics::Rules::of(Dialect::GnuCobol));
            let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules, ..cobaltite_semantics::Options::of(Dialect::GnuCobol) });
            assert!(cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).is_err(), "{after:?} is skipped");
        }
    }
}

/// As cobc 3.2 has them: all operators alike from left to right, AND and OR of
/// truth, and results below zero.
#[test]
fn constant_expressions() {
    let data = "78 K1 VALUE 1 + 2 * 3.\n78 K2 VALUE 6 AND 3.\n78 K3 VALUE 0 OR 0.\n78 K4 VALUE 2 - 5.\n78 K5 VALUE 1 + 2 AND 0.\n\
                78 K6 VALUE 2 - 5 + 4.\n78 K7 VALUE LENGTH OF \"AB\" + 1.";
    let text = source(data, "DISPLAY K1 ' ' K2 ' ' K3 ' ' K4 ' ' K5 ' ' K6 ' ' K7.");
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), "9 1 0 -3 0 1 3\n");
}

/// NUMERIC SIGN counts for signed zoned items without a SIGN clause: with cobc 3.2 the record
/// has `12-q2`. cobc takes only TRAILING SEPARATE there.
#[test]
fn numeric_sign() {
    let data = "01 G.\n 05 A PIC S99 VALUE -12.\n 05 B PIC S99 SIGN LEADING VALUE -12.";
    let text = with_names("NUMERIC SIGN IS TRAILING SEPARATE", data, "DISPLAY G.");
    assert_eq!(outcome(&text, Dialect::GnuCobol, b""), "12-q2\n");
}

/// DISPLAY numbers whose bytes are not digits, by `run.invalid-zoned`: cobc 3.2 reads the last
/// four bits of each, also 10 to 15, and the zone of the negative ones in the byte with the
/// sign. For the others nothing is known, and the program ends.
#[test]
fn numbers_which_are_not_digits() {
    let data = "01 X PIC X(3).\n01 N REDEFINES X PIC 9(3).\n01 Y PIC X(3).\n01 SN REDEFINES Y PIC S9(3).\n\
                01 Z PIC X(4).\n01 LS REDEFINES Z PIC S9(3) SIGN LEADING SEPARATE.\n01 D PIC S9(4) SIGN LEADING SEPARATE.";
    let mut procedure = String::new();
    for x in ["AB1", " 1 ", "1?2", "-12"] {
        procedure += &format!("MOVE '{x}' TO X. COMPUTE D = N. DISPLAY D.\n");
    }
    for y in ["12:", "12}", ":12", "12y"] {
        procedure += &format!("MOVE '{y}' TO Y. COMPUTE D = SN. DISPLAY D.\n");
    }
    for z in ["+1:2", "*012", "-1A2"] {
        procedure += &format!("MOVE '{z}' TO Z. COMPUTE D = LS. DISPLAY D.\n");
    }
    procedure += "MOVE 'AB1' TO X. IF N = 121 DISPLAY 'EQUAL' END-IF. IF N NOT NUMERIC DISPLAY 'NOT NUMERIC' END-IF.";
    let gnucobol = "+0121\n+0010\n+0252\n+1312\n+0130\n-0133\n+1012\n-0129\n+0202\n+0012\n-0112\nEQUAL\nNOT NUMERIC\n";
    let ended = "N does not have a valid number in it, but X\"414231\"";
    check(data, &procedure, gnucobol, ended);
    assert_eq!(outcome(&source(data, &procedure), Dialect::Iso1985, b""), ended);
    // As intermediate code of Micro Focus does by default.
    assert_eq!(outcome(&source(data, &procedure), Dialect::MicroFocus, b""), format!("{ended} (error 163, COBRT163: the characters of a numeric item do not agree with its picture)"));
    // A digit which is one, and a sign which is one of those of the item, are read.
    let valid = "MOVE '12p' TO Y. COMPUTE D = SN. DISPLAY D. MOVE '-012' TO Z. COMPUTE D = LS. DISPLAY D.\nMOVE '12 ' TO Y. COMPUTE D = SN. DISPLAY D.";
    check(data, valid, "-0120\n-0012\n+0120\n", "-0120\n-0012\nSN does not have a valid number in it, but X\"313220\"");
}

/// The items of `zoned_moves`: sources and targets of USAGE DISPLAY seen as their characters, and a binary one.
const ZONED_MOVES: &str = "01 X3 PIC X(3).\n01 U3 REDEFINES X3 PIC 999.\n01 XS PIC X(3).\n01 S3 REDEFINES XS PIC S999.\n\
    01 XV PIC X(3).\n01 UV REDEFINES XV PIC 9V99.\n01 XL PIC X(4).\n01 LS REDEFINES XL PIC S999 SIGN LEADING SEPARATE.\n\
    01 T1 PIC X(4).\n01 A4 REDEFINES T1 PIC 9999.\n01 T2 PIC X(2).\n01 A2 REDEFINES T2 PIC 99.\n\
    01 T3 PIC X(4).\n01 S4 REDEFINES T3 PIC S9999.\n01 T4 PIC X(5).\n01 L4 REDEFINES T4 PIC S9999 SIGN LEADING SEPARATE.\n\
    01 T5 PIC X(5).\n01 R4 REDEFINES T5 PIC S9999 SIGN TRAILING SEPARATE.\n01 T6 PIC X(4).\n01 O4 REDEFINES T6 PIC S9999 SIGN LEADING.\n\
    01 T7 PIC X(4).\n01 V4 REDEFINES T7 PIC 99V99.\n01 T8 PIC X(3).\n01 A3 REDEFINES T8 PIC 999.\n01 B4 PIC 9(4) BINARY.\n\
    01 T9 PIC X(3).\n01 S9 REDEFINES T9 PIC S999.\n01 T0 PIC X(3).\n01 O3 REDEFINES T0 PIC S999 SIGN LEADING.";

/// run.zoned-moves = "by-characters": a MOVE from a numeric item of USAGE DISPLAY to another one moves the
/// characters, aligned by the point, also where they are not digits, as cobc 3.2 does with every value of -std
/// (measured 2026-12-23; -std=acu and acu-strict with
/// -fno-console-is-crt too). A space or x"00" becomes 0; the digit with the sign
/// is a digit, p to y (negative), or else 0; a negative sign sets x"40" of the character where the target has it. Of
/// the same description the bytes stay as they are. A sign which is not valid becomes 0 or + in the source, which
/// the targets after it then get. Binary items get the number of run.invalid-zoned. Micro Focus and IBM do not
/// change: they move the number, which is not valid.
#[test]
fn zoned_moves() {
    let all = "A4 A2 S4 L4 R4 O4 V4 A3 B4";
    let show = "DISPLAY T1 ' ' T2 ' ' T3 ' ' T4 ' ' T5 ' ' T6 ' ' T7 ' ' T8 ' ' B4.";
    let mut procedure = String::new();
    for x in ["12A", " 1 ", "-12", "12y"] {
        procedure += &format!("MOVE '{x}' TO X3. MOVE U3 TO {all}. {show}\n");
    }
    for x in ["12y", "12:", "1A2", " 1 "] {
        procedure += &format!("MOVE '{x}' TO XS. MOVE S3 TO {all}. {show} DISPLAY XS.\n");
    }
    for x in ["-1A2", "*012"] {
        procedure += &format!("MOVE '{x}' TO XL. MOVE LS TO {all}. {show} DISPLAY XL.\n");
    }
    procedure += &format!("MOVE '1A2' TO XV. MOVE UV TO {all}. {show}\n");
    // A negative sign in a character which is no digit, after a space became 0, and in a negative zero.
    for x in ["-12A", "-12 ", "-A12", "-000"] {
        procedure += &format!("MOVE '{x}' TO XL. MOVE LS TO S9 O3. DISPLAY T9 ' ' T0.\n");
    }
    // Of the same description: the bytes, and the source as it was.
    procedure += "MOVE '12:' TO XS. MOVE S3 TO S9. DISPLAY T9 ' ' XS. MOVE ' 1 ' TO X3. MOVE U3 TO A3. DISPLAY '[' T8 ']'.";
    let gnucobol = "012A 2A 012A +012A 012A+ 012A 2A00 12A 0121\n\
                    0010 10 0010 +0010 0010+ 0010 1000  1  0010\n\
                    0-12 12 0-12 +0-12 0-12+ 0-12 1200 -12 1312\n\
                    012y 2y 012y +012y 012y+ 012y 2y00 12y 0129\n\
                    0129 29 012y -0129 0129- p129 2900 129 0129\n12y\n\
                    0120 20 0120 +0120 0120+ 0120 2000 120 0120\n120\n\
                    01A2 A2 01A2 +01A2 01A2+ 01A2 A200 1A2 0112\n1A2\n\
                    0010 10 0010 +0010 0010+ 0010 1000 010 0010\n 1 \n\
                    01A2 A2 01Ar -01A2 01A2- p1A2 A200 1A2 0112\n-1A2\n\
                    0012 12 0012 +0012 0012+ 0012 1200 012 0012\n+012\n\
                    0001 01 0001 +0001 0001+ 0001 01A2 001 0001\n\
                    12A q2A\n12p q20\nA1r A12\n00p p00\n\
                    12: 12:\n[ 1 ]\n";
    check(ZONED_MOVES, &procedure, gnucobol, "U3 does not have a valid number in it, but X\"313241\"");
    assert_eq!(
        outcome(&source(ZONED_MOVES, &procedure), Dialect::MicroFocus, b""),
        "U3 does not have a valid number in it, but X\"313241\" (error 163, COBRT163: the characters of a numeric item do not agree with its picture)"
    );
}

/// run.zoned-moves = "by-characters": to alphanumeric and alphanumeric edited items cobc 3.2 moves the digits as it
/// reads them, keeps a space where the sign is, and makes a sign which is not valid valid in the source; to a group it
/// moves the bytes as they are. A source with subscripts is made valid where it was when the MOVE started, with
/// several targets only in a copy. The expected
/// lines are those of cobc 3.2 (measured 2026-12-23, the same with -std=default, mf, ibm, cobol85 and acu).
#[test]
fn zoned_moves_to_characters() {
    let data = format!(
        "{ZONED_MOVES}\n01 X5 PIC X(5).\n01 XE PIC XBXXX.\n01 XF PIC X/XX.\n01 G.\n02 G1 PIC X(5).\n\
         01 TB.\n02 ZT PIC X(3) OCCURS 3.\n01 TR REDEFINES TB.\n02 ZS PIC S999 OCCURS 3.\n01 I PIC 9."
    );
    let procedure = "MOVE '12:' TO XS. MOVE S3 TO X5. DISPLAY X5 ' ' XS.\n\
                     MOVE '12:' TO XS. MOVE S3 TO XE. DISPLAY XE ' ' XS.\n\
                     MOVE '12 ' TO XS. MOVE S3 TO XE. DISPLAY XE ' ' XS.\n\
                     MOVE '1A2' TO XS. MOVE S3 TO XE. DISPLAY XE ' ' XS.\n\
                     MOVE '12y' TO XS. MOVE S3 TO XE. DISPLAY XE ' ' XS.\n\
                     MOVE '1A2' TO X3. MOVE U3 TO XF. DISPLAY XF.\n\
                     MOVE ' 1 ' TO X3. MOVE U3 TO XF. DISPLAY XF.\n\
                     MOVE '*1:' TO XL. MOVE LS TO XE. DISPLAY XE ' ' XL.\n\
                     MOVE '1A}' TO XS. MOVE S3 TO X5. DISPLAY X5 ' ' XS.\n\
                     MOVE '12:' TO XS. MOVE S3 TO G. DISPLAY G ' ' XS.\n\
                     MOVE '12:' TO XS. MOVE SPACES TO X5. MOVE S3 TO X5(2:3). DISPLAY '[' X5 '] ' XS.\n\
                     MOVE '12:45:78:' TO TB. MOVE 2 TO I. MOVE ZS(I) TO A4. DISPLAY TB ' ' T1.\n\
                     MOVE '12:45:78:' TO TB. MOVE 2 TO I. MOVE ZS(I) TO I A4. DISPLAY TB ' ' I ' ' T1.";
    let gnucobol = "120   120\n1 20  120\n1 2   12 \n1 A2  1A2\n1 29  12y\n1/A2\n /1 \n1 :   +1: \n1A0   1A0\n12:   12:\n[ 120 ] 120\n\
                    12:45078: 0450\n12:45:78: 0 0450\n";
    assert_eq!(outcome(&source(&data, procedure), Dialect::GnuCobol, b""), gnucobol);
}

/// run.zoned-moves = "by-characters": to numeric edited and packed items cobc 3.2 moves characters which are not
/// digits by rules which are not followed (measured 2026-12-23: to ZZZ9 ' 1 ' gives '  1 ', to $$$9 '  1$'; to
/// COMP-3 '12:' gives 0120 with -std=default and 012: with -std=ibm). These are refused (USAGE NATIONAL, unfinished in
/// cobc 3.2, is refused where it is declared); with digits, and to binary items, the number is moved. Also refused: a target which shares bytes with the
/// source, where cobc 3.2 gives zeros or bytes of the source (S999 to a 9999 over it gives 0000, also with digits).
#[test]
fn zoned_moves_refused() {
    let data = format!(
        "{ZONED_MOVES}\n01 Z4 PIC ZZZ9.\n01 P4 PIC S9(4) COMP-3.\n01 X5 PIC X(5).\n\
         01 OV PIC X(4).\n01 OS REDEFINES OV PIC S999.\n01 OW REDEFINES OV PIC 9999.\n\
         01 TB.\n02 ZT PIC X(3) OCCURS 3.\n01 TR REDEFINES TB.\n02 ZS PIC S999 OCCURS 3.\n01 I PIC 9."
    );
    let refused = [
        ("MOVE '12A' TO X3. MOVE U3 TO Z4.", cobaltite_runtime::zoned_move_text("a numeric edited item")),
        ("MOVE '1?2' TO X3. MOVE U3 TO P4.", cobaltite_runtime::zoned_move_text("a packed item")),
        ("MOVE '123 ' TO OV. MOVE OS TO OW.", cobaltite_runtime::ZONED_OVERLAP.to_string()),
    ];
    for (statements, refusal) in refused {
        let text = outcome(&source(&data, &format!("DISPLAY 'BEFORE'. {statements} DISPLAY 'AFTER'.")), Dialect::GnuCobol, b"");
        assert!(text.starts_with("BEFORE\n") && text.contains(&refusal) && !text.contains("AFTER"), "{statements}: {text}");
    }
    let moved = "MOVE '123' TO X3. MOVE U3 TO Z4 P4. DISPLAY Z4 ' ' P4. MOVE '12 ' TO XS. MOVE S3 TO X5. DISPLAY X5. \
                 MOVE '12:' TO XS. MOVE S3 TO B4. DISPLAY B4 ' ' XS. MOVE '123' TO OV. MOVE OS TO OS. DISPLAY OV. \
                 MOVE '12345678p' TO TB. MOVE 2 TO I. MOVE ZS(I) TO I A4. DISPLAY I ' ' T1.";
    assert_eq!(outcome(&source(&data, moved), Dialect::GnuCobol, b""), " 123 +0123\n12   \n0130 12:\n123 \n6 0456\n");
}

/// `(N) = Z` in the other dialects: a numeric operand compared with characters must be an integer data item or an
/// integer literal, and `(N)` is an arithmetic expression (ANSI X3.23-1985 6.3.1.1.2, VI-55; ISO/IEC FCD 1989:2001
/// 8.8.4.1.1.4; Enterprise COBOL 4.2 Language Reference, Table 24, p. 282; MF HRLHLHPDF60C). No GnuCOBOL manual tells;
/// cobc 3.2 accepts it, which is the measured point of T0442, so GC is refused with the same pages for now.
#[test]
fn arithmetic_expression_compared_with_characters_by_dialect_vi_55() {
    let data = "01 N PIC 9(3) VALUE 12.\n01 Z PIC X(3) VALUE '012'.";
    let refusal = "an arithmetic expression cannot be compared with characters: a numeric operand compared with characters must be \
                   an integer data item or an integer literal (Micro Focus HRLHLHPDF60C; ANSI X3.23-1985 6.3.1.1.2; \
                   ISO/IEC FCD 1989:2001 8.8.4.1.1.4; IBM Enterprise COBOL 4.2 Language Reference, Table 24, p. 282)";
    for dialect in [Dialect::Ibm, Dialect::Iso1985, Dialect::GnuCobol] {
        for procedure in ["IF (N) = Z DISPLAY 'EQ' END-IF.", "IF Z = (N + 1) DISPLAY 'EQ' END-IF.", "EVALUATE (N) WHEN Z DISPLAY 'EQ' END-EVALUATE."] {
            let errors = lowered(&source(data, procedure), dialect).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains(refusal)), "{dialect:?} {procedure}: {errors:?}");
            assert!(errors.iter().all(|e| !e.contains("GnuCOBOL")), "{dialect:?} {procedure}: {errors:?}");
        }
        assert_eq!(outcome(&source(data, "IF N = Z DISPLAY 'EQ' END-IF."), dialect, b""), "EQ\n", "{dialect:?}");
    }
}

//! Options in the source: `CBL`, `$SET` and `>>SET`. What is here for GnuCOBOL is what
//! programs do which were compiled with cobc 3.2. The others are from the manuals.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered(dialect: Dialect, source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(dialect);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(dialect) });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true });
    programs.map_err(|e| e.into_iter().map(|e| format!("{}:{}", e.position.line, e.text)).collect())
}

/// A program in fixed format.
fn program(name: &str, data: &str, procedure: &str) -> String {
    let lines = |text: &str| text.split('\n').map(|l| format!("       {l}\n")).collect::<String>();
    lines(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n    {}\n    GOBACK.\nEND PROGRAM {name}.",
        procedure.replace('\n', "\n    ")
    ))
}

#[track_caller]
fn shows(dialect: Dialect, source: &str, expected: &str) {
    let programs = lowered(dialect, source).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    assert_eq!(String::from_utf8(out).unwrap(), expected, "{source}");
}

#[track_caller]
fn refused(dialect: Dialect, source: &str, expected: &[&str]) {
    let errors = lowered(dialect, source).map(|p| p[0].to_string()).unwrap_err();
    assert_eq!(errors, expected, "{source}");
}

/// One with an option before it.
#[track_caller]
fn with(dialect: Dialect, option: &str, data: &str, procedure: &str, expected: &str) {
    shows(dialect, &format!("{option}\n{}", program("T", data, procedure)), expected);
}

const IBM: Dialect = Dialect::Ibm;
const MF: Dialect = Dialect::MicroFocus;
const GC: Dialect = Dialect::GnuCobol;

#[test]
fn ibm_numbers() {
    let data = "01 N PIC S9(4) COMP.\n01 Z PIC S9(3)V9 VALUE -1.5.\n01 L PIC S99 SIGN LEADING VALUE 5.\n01 U PIC 99 VALUE 7.";
    let show = "MOVE 12345 TO N DISPLAY N ' ' Z ' ' L ' ' U";
    with(IBM, "", data, show, "2345 001N {5 07\n");
    with(IBM, "       CBL TRUNC(BIN)", data, show, "12345 001N {5 07\n");
    with(IBM, "       PROCESS TRUNC(OPT),DS(S),NOLIST", data, show, "+2345 -0015 +05 07\n");
}

#[test]
fn ibm_digits() {
    let data = "01 B PIC 9(31) COMP-3.\n01 Q PIC 9V9(30).";
    let extend = "000100 CBL ARITH(EXTEND)";
    with(IBM, extend, data, "COMPUTE B = 1234567890123456789012345678901 - 1\nDISPLAY B", "1234567890123456789012345678900\n");
    with(IBM, extend, data, "DIVIDE 2 BY 3 GIVING Q DISPLAY Q", "0666666666666666666666666666666\n");
    with(IBM, extend, data, "COMPUTE B = FUNCTION FACTORIAL(29) DISPLAY B", "8841761993739701954543616000000\n");
    refused(IBM, &program("T", data, "DISPLAY B"), &["5:not supported: B has more than 18 digits"]);
    let wrong = |procedure: &str| lowered(IBM, &format!("{extend}\n{}", program("T", "01 N PIC 9(5).\n01 F COMP-2.", procedure))).map(|_| ()).unwrap_err();
    for (procedure, expected) in [
        ("COMPUTE N = F + 1", "not supported: computing with F with ARITH(EXTEND)"),
        ("COMPUTE N = 2 ** N", "not supported: an exponent which is not an integer literal with ARITH(EXTEND)"),
        ("COMPUTE N = N ** 9", "not supported: a power which has more than 31 digits with ARITH(EXTEND)"),
        ("COMPUTE N = FUNCTION SQRT(N)", "not supported: FUNCTION SQRT(N) with ARITH(EXTEND)"),
    ] {
        let errors = wrong(procedure);
        assert!(errors.len() == 1 && errors[0].contains(expected), "{errors:?}");
    }
}

#[test]
fn ibm_others() {
    with(IBM, "       CBL APOST", "01 X PIC X(3) VALUE QUOTE.", "DISPLAY X QUOTE", "''''\n");
    let dates = "COMPUTE N = FUNCTION INTEGER-OF-DATE(20000101) DISPLAY N\nCOMPUTE N = FUNCTION DATE-OF-INTEGER(N + 1) DISPLAY N\n\
                 COMPUTE N = FUNCTION INTEGER-OF-DAY(2000001) DISPLAY N\nCOMPUTE N = FUNCTION DAY-OF-INTEGER(N) DISPLAY N";
    with(IBM, "       CBL INTDATE(LILIAN)", "01 N PIC 9(8).", dates, "00152385\n20000102\n00152385\n02000001\n");
    with(IBM, "       CBL INTDATE(ANSI)", "01 N PIC 9(8).", dates, "00145732\n20000102\n00145732\n02000001\n");
    with(IBM, "       CBL CURRENCY('E')", "01 A PIC EE9.99.", "MOVE 12.5 TO A DISPLAY A", "E12.50\n");
    with(IBM, "       CBL LP(64)", "01 G.\n  05 A POINTER.\n  05 I INDEX.\n01 N PIC 9(4).", "MOVE LENGTH OF G TO N DISPLAY N", "0016\n");
    // A procedure-pointer has 8 bytes, and SYNC puts it on a fullword with LP(32), on a
    // doubleword with LP(64). A function-pointer is as long as an address.
    let synced = "01 G.\n  05 C PIC X.\n  05 P PROCEDURE-POINTER SYNC.\n01 H.\n  05 C PIC X.\n  05 F FUNCTION-POINTER SYNC.\n01 N PIC 9(4).";
    let lengths = "MOVE LENGTH OF G TO N DISPLAY N\nMOVE LENGTH OF H TO N DISPLAY N";
    with(IBM, "", synced, lengths, "0012\n0008\n");
    with(IBM, "       CBL LP(32)", synced, lengths, "0012\n0008\n");
    with(IBM, "       CBL LP(64)", synced, lengths, "0016\n0016\n");
    with(IBM, "       CBL DEFINE(LEVEL=2)\n       >>DEFINE LEVEL AS PARAMETER", "01 N PIC 9.", ">>IF LEVEL = 2\nDISPLAY 'TWO'\n>>ELSE\nDISPLAY 'OTHER'\n>>END-IF", "TWO\n");
    let count = program("B", "01 N PIC 9 VALUE 0.", "ADD 1 TO N DISPLAY N");
    let twice = program("A", "01 N PIC 9.", "CALL 'B' CALL 'B'");
    shows(IBM, &format!("{twice}       CBL INITIAL\n{count}"), "1\n1\n");
    shows(IBM, &format!("       CBL INITIAL\n{twice}       CBL LIST\n{count}"), "1\n2\n");
    // PGMNAME(COMPAT) does not care for the case.
    let called = program("B", "01 N PIC 9.", "DISPLAY 'B'");
    shows(IBM, &format!("{}{called}", program("A", "01 N PIC 9.", "CALL 'b'")), "B\n");
    let called = program("'B'", "01 N PIC 9.", "DISPLAY 'B'");
    let mixed = lowered(IBM, &format!("       CBL PGMNAME(LM)\n{}{called}", program("'A'", "01 N PIC 9.", "CALL 'b'"))).unwrap();
    assert!(matches!(run(&mixed, &mut Vec::new(), &mut Vec::new()), Err(Failure::Program { .. })));
}

/// "DYNAM" in the Programming Guide of 6.4 and the CANCEL statement in the Language Reference:
/// with NODYNAM, the default, CALL with a literal makes the program a part of the one which
/// calls it, and CANCEL does nothing to it.
#[test]
fn ibm_static_calls() {
    let count = program("B", "01 N PIC 9 VALUE 0.", "ADD 1 TO N DISPLAY N");
    let caller = |procedure: &str| program("A", "01 W PIC X(8) VALUE 'b'.", procedure);
    let cancels = "CALL 'B' CANCEL 'B' CALL 'B'";
    shows(IBM, &format!("{}{count}", caller(cancels)), "1\n2\n");
    shows(IBM, &format!("       CBL NODYNAM\n{}{count}", caller(cancels)), "1\n2\n");
    shows(IBM, &format!("       CBL DYNAM\n{}{count}", caller(cancels)), "1\n1\n");
    shows(IBM, &format!("{}{count}", caller("CALL W CANCEL 'B' CALL W")), "1\n1\n");
    // Then B is there twice.
    let twice = "not supported: B is called with a literal, which with NODYNAM makes it a part of the program which calls it, and dynamically as well: then it is there twice";
    shows(IBM, &format!("{}{count}", caller("CALL 'B' CALL W")), &format!("1\n{twice}"));
    shows(IBM, &format!("       CBL DYNAM\n{}{count}", caller("CALL 'B' CALL W CANCEL W CALL 'B'")), "1\n2\n1\n");
    // Others cancel it.
    shows(GC, &format!("{}{count}", caller(cancels)), "1\n1\n");
}

/// "PGMNAME" in the Programming Guide of 6.4. With COMPAT, the default, the name of a program
/// which is not in another one is that of its module: cut after 8 characters, with 0 for
/// hyphens. A dynamic call finds a program by such a name, whatever the option.
#[test]
fn ibm_program_names() {
    let long = program("LONG-PROGRAM-NAME", "01 N PIC 9.", "DISPLAY 'LONG'");
    let caller = |procedure: &str| program("A", "01 W PIC X(20) VALUE 'long-program-xyz'.", procedure);
    shows(IBM, &format!("{}{long}", caller("CALL 'LONG-PROGRAM-NAME'")), "LONG\n");
    shows(IBM, &format!("{}{long}", caller("CALL 'Long-Program-Other'")), "LONG\n");
    shows(IBM, &format!("{}{long}", caller("CALL W")), "LONG\n");
    shows(IBM, &format!("{}{}", caller("CALL '1ST-ONE'"), program("1ST-ONE", "01 N PIC 9.", "DISPLAY 'FIRST'")), "FIRST\n");
    // With LONGUPPER the name is not cut, and a dynamic call does not find it.
    let upper = |procedure: &str| format!("       CBL PGMNAME(LU)\n{}       CBL PGMNAME(LU)\n{long}", caller(procedure));
    shows(IBM, &upper("CALL 'long-program-name'"), "LONG\n");
    shows(IBM, &upper("CALL 'LONG-PROGRAM-OTHER'"), "there is no program \"LONG-PROGRAM-OTHER\"");
    shows(IBM, &upper("CALL W"), "there is no program \"long-program-xyz\"");
    // Nor with LONGMIXED, where the case counts.
    let mixed_caller = |procedure: &str| program("'A'", "01 N PIC 9.", procedure);
    let mixed = |procedure: &str| format!("       CBL PGMNAME(LM)\n{}       CBL PGMNAME(LM)\n{}", mixed_caller(procedure), program("'Mixed'", "01 N PIC 9.", "DISPLAY 'MIXED'"));
    shows(IBM, &mixed("CALL 'Mixed'"), "MIXED\n");
    shows(IBM, &mixed("CALL 'MIXED'"), "there is no program \"MIXED\"");
    // There "all program-name definitions must be specified using the literal format".
    let word = format!("       CBL PGMNAME(LM)\n{}", program("Mixed", "01 N PIC 9.", "DISPLAY 'MIXED'"));
    refused(IBM, &word, &["2:MIXED is not a literal, which PROGRAM-ID needs with PGMNAME(LONGMIXED)"]);
    // Programs in another one are only in upper case.
    let nested = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER-PROGRAM-NAME.\nPROCEDURE DIVISION.\n    DISPLAY 'INNER'.\nEND PROGRAM INNER-PROGRAM-NAME.\n";
    let outer = |procedure: &str| caller(procedure).replace("       END PROGRAM A.", &format!("{}       END PROGRAM A.", nested.lines().map(|l| format!("       {l}\n")).collect::<String>()));
    shows(IBM, &outer("CALL 'inner-program-name'"), "INNER\n");
    shows(IBM, &outer("CALL 'INNER-PROGRAM-OTHER'"), "there is no program \"INNER-PROGRAM-OTHER\"");
    // A name in an item finds a program in this one by its own name, and one outside by the
    // name of its module, even if that is the same.
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S170LONG.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n    ADD 1 TO N DISPLAY 'INNER ' N.\nEND PROGRAM S170LONG.\n";
    let calls = "CALL W.\nMOVE 's17-long-name' TO W.\nCALL W. CALL W.\nMOVE 'S170LONG' TO W. CANCEL W. CALL W.\nMOVE 's17-long-name' TO W.\nCANCEL W. CALL W.";
    let a = program("A", "01 W PIC X(20) VALUE 'S170LONG'.", calls)
        .replace("       END PROGRAM A.", &format!("{}       END PROGRAM A.", inner.lines().map(|l| format!("       {l}\n")).collect::<String>()));
    let outside = program("S17-LONG-NAME", "01 N PIC 9 VALUE 0.", "ADD 1 TO N DISPLAY 'OUTER ' N");
    shows(IBM, &format!("{a}{outside}"), "INNER 1\nOUTER 1\nOUTER 2\nINNER 1\nOUTER 1\n");
}

/// "Batch compiling" in the guide: a program without options has those of the one before it, and
/// one with some of its own only these.
#[test]
fn programs_of_a_batch() {
    let data = "01 N PIC S9(4) COMP.";
    let show = "MOVE 12345 TO N DISPLAY N QUOTE";
    let (a, b, c) = (program("A", data, &format!("{show} CALL 'B' CALL 'C'")), program("B", data, show), program("C", data, show));
    shows(IBM, &format!("       CBL TRUNC(BIN)\n       CBL APOST\n{a}{b}       CBL LIST\n{c}"), "12345'\n12345'\n2345\"\n");
}

#[test]
fn refused_options() {
    let t = program("T", "01 N PIC 9.", "DISPLAY N");
    refused(IBM, &format!("       CBL LIST,NOZWB,FOO(1)\n{t}"), &[
        "1:not supported: the option NOZWB, as signs would count when a number is compared with characters",
        "1:there is no option FOO(1)",
    ]);
    // It is for nothing, but would be if a program was added.
    refused(IBM, &format!("{t}       CBL EXIT(INEXIT(X))\n"), &["10:not supported: the option EXIT(INEXIT(X)), which cannot be in the source"]);
    refused(MF, &format!("      $SET IBMCOMP CHARSET\"EBCDIC\"\n{t}"), &["1:not supported: the option CHARSET\"EBCDIC\""]);
    refused(MF, &format!("{t}      $SET NOTRUNC\n{}", program("B", "01 N PIC 9.", "DISPLAY N")), &[
        "10:not supported: the option NOTRUNC, which is not before the first program",
    ]);
    refused(GC, &format!("      $SET ASSIGN\"IBM\"\n{t}"), &["1:not supported: the option ASSIGN\"IBM\""]);
    // A literal of DBCS characters then, whose code page is not known.
    refused(IBM, &format!("       CBL NSYMBOL(DBCS)\n{}", program("T", "01 N PIC 9.", "DISPLAY N\"AB\"")), &[
        "8:not supported: the DBCS literal N\"AB\", which NSYMBOL(DBCS) makes it, as its code page is not known",
    ]);
    let inside = program("T", "01 N PIC 9.", ">>SET ASSIGN\"EXTERNAL\"\nDISPLAY N");
    refused(GC, &inside, &["7:not supported: the option ASSIGN\"EXTERNAL\", which is not before a program"]);
}

#[test]
fn micro_focus() {
    let data = "01 N PIC 9(4) COMP.\n01 P PIC X(3).";
    let show = "MOVE 12345 TO N DISPLAY N QUOTE";
    with(MF, "", data, show, "2345\"\n");
    with(MF, "      $SET APOST", data, show, "2345'\n");
    with(MF, "      $SET NOTRUNC", data, "MOVE 12345 TO N IF N = 12345 DISPLAY 'ALL' END-IF", "ALL\n");
    with(MF, "      $set defaultbyte\"0\"", data, "IF P = LOW-VALUES DISPLAY 'LOW' END-IF", "LOW\n");
    with(MF, "      $SET CHECKDIV\"OSVS\"", data, "MOVE 0 TO N DIVIDE 5 BY N GIVING N", "division by zero");
    with(MF, "      $SET IBMCOMP NOLIST", "01 N PIC 9(1) COMP.\n01 L PIC 99.", "MOVE LENGTH OF N TO L DISPLAY L", "02\n");
    with(MF, "      $SET INTDATE\"LILIAN\"", "01 N PIC 9(8).", "COMPUTE N = FUNCTION INTEGER-OF-DATE(20000101) DISPLAY N", "00152385\n");
    // They stay for the programs which follow, until they are changed.
    let (b, c) = (program("B", data, show), program("C", data, show));
    let a = program("A", data, &format!("{show} CALL 'B' CALL 'C'"));
    shows(MF, &format!("      $SET APOST\n{a}{b}      $SET QUOTE\n{c}"), "2345'\n2345'\n2345\"\n");
}

#[test]
fn gnucobol() {
    // It does not honour these, and ignores the line with CBL.
    with(GC, "      $SET NOTRUNC APOST IBMCOMP FOO", "01 N PIC 9(4) COMP.", "MOVE 12345 TO N DISPLAY N QUOTE", "2345\"\n");
    with(GC, "       CBL APOST,TRUNC(BIN)", "01 N PIC 9(4) COMP.", "MOVE 12345 TO N DISPLAY N QUOTE", "2345\"\n");
    let table = "01 G.\n  05 N PIC 9 VALUE 3.\n  05 T PIC X OCCURS 1 TO 5 DEPENDING ON N.\n  05 A PIC X.";
    let show = "MOVE 5 TO N MOVE '5abcdez' TO G\nMOVE 3 TO N MOVE 'A' TO A MOVE 5 TO N DISPLAY G";
    with(GC, "      $SET ODOSLIDE", table, show, "5abcAez\n");
    let files = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO A-B-N1.\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n       01 R PIC X.\n       PROCEDURE DIVISION.\n           OPEN OUTPUT F.\n";
    let name = |option: &str| match lowered(GC, &format!("{option}{files}")).unwrap().remove(0).files.remove(0).assigned {
        cobaltite_ir::Operand::Text(name) => String::from_utf8(name).unwrap(),
        other => panic!("{other:?}"),
    };
    assert_eq!((name("       >>SET ASSIGN\"EXTERNAL\"\n"), name("")), ("N1".into(), "A-B-N1".into()));
}

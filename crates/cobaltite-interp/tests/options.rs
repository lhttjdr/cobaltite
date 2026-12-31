//! Options in the source: `CBL`, `$SET` and `>>SET`. What is here for GnuCOBOL is what
//! programs do which were compiled with cobc 3.2. The others are from the manuals.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered(dialect: Dialect, source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_read_as(dialect, None, source)
}

/// With `read_as`, the parser reads the source as `--dialect` does, with the directives of that dialect.
fn lowered_read_as(dialect: Dialect, read_as: Option<&str>, source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let read_as = read_as.map(|name| cobaltite_parser::Dialect::from_name(name).unwrap());
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, dialect: read_as, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(dialect);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(dialect) });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false });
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

/// A CBL or PROCESS card is "placed before the IDENTIFICATION DIVISION header of an outermost program",
/// "before any comment lines or other compiler-directing statements", one card after the other
/// (PROCESS(CBL) statement, chapter 113 of the Enterprise COBOL 6.4 Language Reference, p. 686): so
/// also before the next program of a batch, after END PROGRAM. In a program the words are names, as
/// `PROCESS SECTION.` of a program of Micro Focus, which has no such card.
#[test]
fn where_cards_are() {
    let procedure = "MAIN SECTION.\nPERFORM PROCESS\nGOBACK.\nPROCESS SECTION.\nDISPLAY 'IN PROCESS'";
    for dialect in [IBM, MF, GC] {
        shows(dialect, &program("T", "", procedure), "IN PROCESS\n");
    }
    let data = "01 N PIC S9(4) COMP.";
    let show = "MOVE 12345 TO N DISPLAY N";
    let batch = format!("{}       CBL TRUNC(BIN)\n{}", program("T", "", "CALL 'U'"), program("U", data, show));
    shows(IBM, &batch, "12345\n");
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

/// "Floating-point data and intermediate results" in the Programming Guide of 6.4 (SC27-8714-03, p. 800): with
/// ARITH(EXTEND) an expression in floating point is computed in single precision where all receivers and operands
/// are COMP-1 items and there is no multiplication or exponentiation, in long precision where they are COMP-1 or
/// COMP-2 items, so, and otherwise in extended precision, which is refused (EXTENDED_FLOATS in cobaltite-ir). The
/// first two are what ARITH(COMPAT) does with them, so such statements do the same with either option.
#[test]
fn ibm_extended_floats_sc27_8714_03_p800() {
    let data = "01 F COMP-2 VALUE 1.25E0.\n01 G COMP-2 VALUE 1.05E1.\n01 H COMP-2 VALUE 0.0E0.\n01 S COMP-1 VALUE 2.5E0.\n\
                01 T COMP-1 VALUE 7.5E-1.\n01 N PIC S9(5)V99 VALUE 3.";
    let procedure = "ADD F TO G DISPLAY G\nSUBTRACT F FROM G GIVING H DISPLAY H\nCOMPUTE H = F + G - H DISPLAY H\n\
                     DIVIDE F INTO G DISPLAY G\nDIVIDE G BY F GIVING H ROUNDED DISPLAY H\nCOMPUTE H = - F / G DISPLAY H\n\
                     ADD S TO T DISPLAY T\nCOMPUTE S = S - T / S DISPLAY S\nADD S T TO H DISPLAY H\n\
                     ADD F TO G ON SIZE ERROR DISPLAY 'SIZE'\nNOT ON SIZE ERROR DISPLAY G END-ADD";
    let output = |option: &str| {
        let source = format!("{option}\n{}", program("T", data, procedure));
        let programs = lowered(IBM, &source).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        String::from_utf8(out).unwrap()
    };
    let compat = output("       CBL ARITH(COMPAT)");
    assert_eq!(compat.lines().count(), 10, "{compat}");
    assert_eq!(output("       CBL ARITH(EXTEND)"), compat);
    // Extended precision: a product, a power, a literal, an item which is not COMP-1 or COMP-2 among the operands
    // or receivers, also in ON SIZE ERROR, and a comparison with a floating-point literal.
    let extend = "000100 CBL ARITH(EXTEND)";
    let wrong = |procedure: &str| lowered(IBM, &format!("{extend}\n{}", program("T", data, procedure))).map(|_| ()).unwrap_err();
    for (procedure, what) in [
        ("MULTIPLY F BY G", "computing with F with ARITH(EXTEND)"),
        ("COMPUTE H = F * G", "computing with F with ARITH(EXTEND)"),
        ("COMPUTE H = F ** 2", "an exponentiation in floating point with ARITH(EXTEND)"),
        ("ADD 1 TO F", "computing with F with ARITH(EXTEND)"),
        ("COMPUTE N = F + G", "computing with F with ARITH(EXTEND)"),
        ("ADD F TO N", "computing with F with ARITH(EXTEND)"),
        ("COMPUTE N = N + 1.5E0", "computing with a floating-point literal with ARITH(EXTEND)"),
        ("ADD F TO G ON SIZE ERROR ADD N TO F END-ADD", "computing with F with ARITH(EXTEND)"),
        ("IF N > 1.5E0 DISPLAY N END-IF", "comparing in floating point with ARITH(EXTEND)"),
        ("IF F > G DISPLAY N END-IF", "computing with F with ARITH(EXTEND)"),
        // "floating-point exponentiations are always evaluated using extended-precision" (p. 800), also by 1.
        ("COMPUTE H = F ** 1 + G", "an exponentiation in floating point with ARITH(EXTEND)"),
        ("COMPUTE H = G - F ** 2", "an exponentiation in floating point with ARITH(EXTEND)"),
    ] {
        let errors = wrong(procedure);
        assert!(errors.len() == 1 && errors[0].contains(what) && errors[0].contains("SC27-8714-03, p"), "{procedure}: {errors:?}");
    }
}

/// ARITHMETIC"ENTCOBOL" and "OS390" of Micro Focus have the arithmetic of ARITH(EXTEND) (HRLHLPDF603S005), but no
/// page of Micro Focus tells how they compute in floating point, so p. 800 of the Programming Guide of IBM does not
/// make COMP-1 and COMP-2 statements run there: they stay refused, as before.
#[test]
fn mf_entcobol_floats_hrlhlpdf603s005() {
    let data = "01 F COMP-2 VALUE 1.25E0.\n01 G COMP-2 VALUE 1.05E1.";
    for set in ["      $SET ARITHMETIC\"ENTCOBOL\"", "      $SET ARITHMETIC\"OS390\""] {
        let source = format!("{set}\n{}", program("T", data, "ADD F TO G DISPLAY G"));
        let errors = lowered(MF, &source).map(|_| ()).unwrap_err();
        assert!(errors.len() == 1 && errors[0].contains("not supported: computing with F"), "{set}: {errors:?}");
    }
}

/// CURRENCY keeps the case of its literal (Programming Guide of 6.4, SC27-8714-03, p. 358), which goes through the
/// parser as it is written, and editing puts in the sign in that case. A currency symbol is case sensitive (the
/// CURRENCY SIGN clause, Language Reference of Enterprise COBOL 6.4, p. 129), so that with `f` an `F` in a picture
/// is no symbol, and the item is refused.
#[test]
fn ibm_currency_option_case_sc27_8714_03_p358_language_reference_p129() {
    let edited = "MOVE 12.5 TO A DISPLAY A";
    with(IBM, "       CBL CURRENCY('f')", "01 A PIC ff9.99.", edited, "f12.50\n");
    with(IBM, "       CBL CURR(\"w\")", "01 A PIC w(3)9.99.", edited, " w12.50\n");
    with(IBM, "       CBL CURRENCY(X'66')", "01 A PIC ff9.99.", edited, "f12.50\n");
    with(IBM, "       CBL CURRENCY(x'40')", "01 A PIC @@9.99.", edited, "@12.50\n");
    let errors = lowered(IBM, &format!("       CBL CURRENCY('f')\n{}", program("T", "01 A PIC FF9.99.", edited))).map(|_| ()).unwrap_err();
    let why = "picture FF9.99 has 'F', which is not the currency symbol 'f', as currency symbols are case sensitive (the CURRENCY SIGN clause, p. 129 of the Language Reference of Enterprise COBOL 6.4)";
    assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
    let errors = lowered(IBM, &format!("       CBL CURRENCY(F)\n{}", program("T", "01 A PIC FF9.99.", edited))).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: the option CURRENCY(F), as its literal must be one alphanumeric or hexadecimal literal")), "{errors:?}");
}

#[test]
fn ibm_others() {
    with(IBM, "       CBL APOST", "01 X PIC X(3) VALUE QUOTE.", "DISPLAY X QUOTE", "''''\n");
    let dates = "COMPUTE N = FUNCTION INTEGER-OF-DATE(20000101) DISPLAY N\nCOMPUTE N = FUNCTION DATE-OF-INTEGER(N + 1) DISPLAY N\n\
                 COMPUTE N = FUNCTION INTEGER-OF-DAY(2000001) DISPLAY N\nCOMPUTE N = FUNCTION DAY-OF-INTEGER(N) DISPLAY N";
    with(IBM, "       CBL INTDATE(LILIAN)", "01 N PIC 9(8).", dates, "00152385\n20000102\n00152385\n02000001\n");
    with(IBM, "       CBL INTDATE(ANSI)", "01 N PIC 9(8).", dates, "00145732\n20000102\n00145732\n02000001\n");
    // E is no currency sign for IBM (Programming Guide of 6.4, SC27-8714-03, p. 358).
    with(IBM, "       CBL CURRENCY('F')", "01 A PIC FF9.99.", "MOVE 12.5 TO A DISPLAY A", "F12.50\n");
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

/// "SSRANGE" in the Programming Guide of 6.4: with ZLEN reference modification can have the
/// length 0 when the program is executed, and then is an item of no characters. The start
/// still has to be within the item. Without ZLEN the length has to be at least 1, as
/// "Reference modification" in the Language Reference wants.
#[test]
fn ibm_parts_of_length_0() {
    let data = "01 X PIC X(5) VALUE 'ABCDE'.\n01 L PIC 9 VALUE 0.\n01 Y PIC X(3) VALUE 'xyz'.\n01 N PIC 9(3) VALUE 7.\n\
                01 S PIC X(6) VALUE ALL '*'.\n01 P PIC 9 VALUE 1.\n01 C PIC 9 VALUE 0.";
    let procedure = "DISPLAY '[' X(2:L) ']'\nMOVE X(2:L) TO Y DISPLAY '[' Y ']'\nMOVE 'Q' TO X(3:L) DISPLAY X\n\
                     IF X(1:L) = SPACES DISPLAY 'SPACES' END-IF\nIF X(1:L) < 'A' DISPLAY 'LESS' END-IF\n\
                     MOVE X(1:L) TO N DISPLAY N\nSTRING 'AB' X(4:L) 'C' DELIMITED BY SIZE\nINTO S WITH POINTER P DISPLAY S ' ' P\n\
                     INSPECT X(5:L) TALLYING C FOR ALL 'E' DISPLAY C\nDISPLAY '[' FUNCTION UPPER-CASE('abc')(2:L) ']'";
    let shown = "[]\n[   ]\nABCDE\nSPACES\nLESS\n000\nABC*** 4\n0\n[]\n";
    with(IBM, "       CBL SSRANGE(ZLEN)", data, procedure, shown);
    with(IBM, "       CBL SSR(ABD,ZLEN)", data, procedure, shown);
    with(IBM, "       CBL SSRANGE(ZLEN)", data, "MOVE 6 TO P DISPLAY X(P:L)", "X(6:0) is not within its 5 characters");
    with(IBM, "       CBL SSRANGE(ZLEN)", data, "MOVE 9 TO L DISPLAY X(2:L)", "X(2:9) is not within its 5 characters");
    for option in ["", "       CBL SSRANGE", "       CBL SSRANGE(ZLEN) SSRANGE(NOZLEN)", "       CBL SSRANGE(ZLEN) NOSSRANGE"] {
        with(IBM, option, data, "DISPLAY X(2:L)", "X(2:0) is not within its 5 characters");
    }
    // A literal of length 0 is wrong anyway.
    let literal = lowered(IBM, &format!("       CBL SSRANGE(ZLEN)\n{}", program("T", data, "DISPLAY X(2:0)"))).map(|_| ()).unwrap_err();
    assert!(literal.iter().any(|e| e.contains("the length of a part of X cannot be 0")), "{literal:?}");
}

#[test]
fn refused_options() {
    let t = program("T", "01 N PIC 9.", "DISPLAY N");
    // Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, pp. 388-392; Migration Guide, GC27-8715-03, pp. xl, 172.
    let errors = lowered(IBM, &format!("       CBL LIST,NUMCHECK(BIN,ABD),FOO(1)\n{t}")).map(|_| ()).unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    let binary = "1:not supported: the option NUMCHECK(BIN,ABD), as the manual does not tell which uses of binary items it checks";
    assert!(errors[0].starts_with(binary) && errors[0].contains("GC27-8715-03, pp. xl, 172"), "{errors:?}");
    assert_eq!(errors[1], "1:there is no option FOO(1)");
    // It is for nothing, but would be if a program was added.
    refused(IBM, &format!("{t}       CBL EXIT(INEXIT(X))\n"), &["10:not supported: the option EXIT(INEXIT(X)), which cannot be in the source"]);
    refused(MF, &format!("{t}      $SET NOTRUNC\n{}", program("B", "01 N PIC 9.", "DISPLAY N")), &[
        "10:not supported: the option NOTRUNC, which is not before the first line of COBOL code (HRCDRHCDIR73: \"$SET: 最初の行\", Initial, HRCDRHCDIR0X)",
    ]);
    refused(GC, &format!("      $SET ASSIGN\"IBM\"\n{t}"), &["1:not supported: the option ASSIGN\"IBM\""]);
    // A literal of DBCS characters then, whose code page is not known.
    refused(IBM, &format!("       CBL NSYMBOL(DBCS)\n{}", program("T", "01 N PIC 9.", "DISPLAY N\"AB\"")), &[
        "8:not supported: the DBCS literal N\"AB\", which NSYMBOL(DBCS) makes it, as its code page is not known",
    ]);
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
    // >>EVALUATE FALSE takes the first >>WHEN whose condition is false (GUID-6AF0F900).
    let evaluate = |subject: &str| {
        format!(">>EVALUATE {subject}\n>>WHEN L = 2\nDISPLAY 'TWO'\n>>WHEN L = 3\nDISPLAY 'NOT THREE'\n>>WHEN OTHER\nDISPLAY 'OTHER'\n>>END-EVALUATE")
    };
    with(MF, "       >>DEFINE L AS 2", "01 N PIC 9.", &evaluate("TRUE"), "TWO\n");
    with(MF, "       >>DEFINE L AS 2", "01 N PIC 9.", &evaluate("FALSE"), "NOT THREE\n");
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
    // Measured with cobc 3.2: COMP-1 is BINARY-SHORT SIGNED, and its picture does not count.
    let comp_1 = "MOVE 1.75 TO X MOVE LENGTH OF X TO L DISPLAY X ' ' L\nMOVE -5 TO X DISPLAY X";
    with(GC, "      $SET COMP1\"BINARY\"", "01 X PIC 9V99 COMP-1.\n01 L PIC 9.", comp_1, "+00001 2\n-00005\n");
    let files = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO A-B-N1.\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n       01 R PIC X.\n       PROCEDURE DIVISION.\n           OPEN OUTPUT F.\n";
    let name = |option: &str| match lowered(GC, &format!("{option}{files}")).unwrap().remove(0).files.remove(0).assigned {
        cobaltite_ir::Operand::Text(name) => String::from_utf8(name).unwrap(),
        other => panic!("{other:?}"),
    };
    assert_eq!((name("       >>SET ASSIGN\"EXTERNAL\"\n"), name("")), ("N1".into(), "A-B-N1".into()));
}

/// Measured with cobc 3.2 (-std=default, ibm and mf): it ignores a CBL line with DEFINE ("ignoring unknown
/// directive"), so `>>DEFINE X AS PARAMETER` gets no value from it, and `>>IF X DEFINED` is false; with
/// `-DX=1` it is true. For IBM, DEFINE in CBL gives the parameter (Programming Guide of 6.4, "DEFINE").
#[test]
fn gnucobol_ignores_define_in_cbl_cobc_3_2_measured() {
    let condition = ">>DEFINE X AS PARAMETER\n>>IF X DEFINED\nDISPLAY 'X'\n>>ELSE\nDISPLAY 'NOX'\n>>END-IF";
    let source = |option: &str| format!("{option}\n{}", program("T", "01 N PIC 9.", condition));
    let shown = |dialect: Dialect, read_as: &str, source: &str| {
        let programs = lowered_read_as(dialect, Some(read_as), source).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        String::from_utf8(out).unwrap()
    };
    for option in ["       CBL DEFINE(X=1)", "       CBL DEFINE(X)", "       PROCESS DEF(X=1),APOST"] {
        assert_eq!(shown(GC, "GC", &source(option)), "NOX\n", "{option}");
        assert_eq!(shown(IBM, "IBM", &source(option)), "X\n", "{option}");
    }
}

/// A library caller can give the parser no dialect, or another one than the rules are for. DEFINE or NODEFINE in a
/// CBL line is then read otherwise than the rules take it: given to `>>DEFINE … AS PARAMETER` (or the parameters
/// dropped) where cobc 3.2 ignores the line (measured), or ignored where IBM takes it (Programming Guide of 6.4,
/// SC27-8714-03, pp. 360-361). That is refused, not executed.
#[test]
fn define_in_cbl_read_otherwise_refused_cobc_3_2_measured_sc27_8714_03_pp_360_361() {
    let condition = ">>DEFINE X AS PARAMETER\n>>IF X DEFINED\nDISPLAY 'X'\n>>ELSE\nDISPLAY 'NOX'\n>>END-IF";
    let source = |option: &str| format!("{option}\n{}", program("T", "01 N PIC 9.", condition));
    let refused = |errors: Vec<String>, why: &str| assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
    let counted = "not supported: DEFINE or NODEFINE in a CBL or PROCESS line which counted when the source was read, as cobc 3.2 ignores the line (measured)";
    let ignored = "not supported: DEFINE or NODEFINE in a CBL or PROCESS line which was ignored when the source was read, as for IBM they count (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, pp. 360-361)";
    let options = ["       CBL DEFINE(X=1)", "       CBL DEF(X)", "       PROCESS DEF(X=1),APOST", "       CBL NODEFINE", "       PROCESS APOST,NODEF"];
    for option in options {
        // The rules of GnuCOBOL, the source read with no dialect or as IBM, which take the line.
        refused(lowered(GC, &source(option)).map(|_| ()).unwrap_err(), counted);
        refused(lowered_read_as(GC, Some("IBM"), &source(option)).map(|_| ()).unwrap_err(), counted);
        // The rules of IBM, the source read as GnuCOBOL, which ignores it.
        refused(lowered_read_as(IBM, Some("GC"), &source(option)).map(|_| ()).unwrap_err(), ignored);
        // Read as the rules take it: no refusal.
        assert!(lowered(IBM, &source(option)).is_ok(), "{option}");
        assert!(lowered_read_as(IBM, Some("IBM"), &source(option)).is_ok(), "{option}");
        assert!(lowered_read_as(GC, Some("GC"), &source(option)).is_ok(), "{option}");
    }
    // A line without DEFINE or NODEFINE is not looked at so.
    assert!(lowered(GC, &source("       CBL APOST")).is_ok());
}

/// Measured with cobc 3.2: ASSIGN in a program counts for the names in the ASSIGN clauses after
/// it, also between ASSIGN and its name, and for the programs after it.
#[test]
fn gnucobol_assign_between_files() {
    let select = |name: &str, to: &str| format!("           SELECT {name} ASSIGN TO {to}.\n");
    let fd = |name: &str| format!("       FD {name}.\n       01 {name}-R PIC X.\n");
    let unit = |id: &str, selects: &str, fds: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {id}.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n{selects}       DATA DIVISION.\n       FILE SECTION.\n{fds}       WORKING-STORAGE SECTION.\n       01 N1 PIC X(8) VALUE \"a.txt\".\n       PROCEDURE DIVISION.\n           GOBACK.\n       END PROGRAM {id}.\n")
    };
    let external = "      $SET ASSIGN\"EXTERNAL\"\n";
    let selects = [select("F", "N1"), external.into(), select("G", "A-B-N1"), "      $SET ASSIGN\"DYNAMIC\"\n".into(), select("H", "N1")].concat();
    let last = format!("           SELECT K ASSIGN TO\n{external}               N1.\n");
    let source = [unit("A", &selects, &[fd("F"), fd("G"), fd("H")].concat()), unit("B", &last, &fd("K")), unit("C", &select("M", "N1"), &fd("M"))].concat();
    let assigned = |p: &cobaltite_ir::Program| -> Vec<String> {
        p.files.iter().map(|f| match &f.assigned {
            cobaltite_ir::Operand::Text(name) => String::from_utf8(name.clone()).unwrap(),
            cobaltite_ir::Operand::Item(_) => "item".into(),
            other => panic!("{other:?}"),
        }).collect()
    };
    let programs = lowered(GC, &source).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let all: Vec<Vec<String>> = programs.iter().map(assigned).collect();
    assert_eq!(all, [vec!["item", "N1", "item"], vec!["N1"], vec!["N1"]], "{source}");
}

/// "ZWB" in the Programming Guide of 6.4, and "Alphanumeric comparisons" in the Language
/// Reference: with ZWB, the default, a signed zoned integer is compared with characters
/// without its sign. With NOZWB the sign stays in its digit, as DISPLAY shows it, so that a
/// number can be tested for spaces. An item with P in its picture loses its sign anyway.
#[test]
fn ibm_signs_in_comparisons() {
    let data = "01 S PIC S9(3) VALUE -12.\n01 P PIC S9(3) VALUE 12.\n01 U PIC 9(3) VALUE 12.\n\
                01 L PIC S9(3) SIGN LEADING VALUE 12.\n01 Q PIC S9(3)PP VALUE -1200.\n01 BX PIC X(3) VALUE SPACES.\n01 B REDEFINES BX PIC S9(3).";
    let compare = "IF S = '012' DISPLAY 'A' ELSE DISPLAY 'B' END-IF\nIF S = '01K' DISPLAY 'C' ELSE DISPLAY 'D' END-IF\n\
                   IF P = '01B' DISPLAY 'E' ELSE DISPLAY 'F' END-IF\nIF U = '012' DISPLAY 'G' END-IF\n\
                   IF L = '{12' DISPLAY 'H' ELSE DISPLAY 'I' END-IF\nIF Q = '01200' DISPLAY 'J' END-IF";
    with(IBM, "", data, compare, "A\nD\nF\nG\nI\nJ\n");
    with(IBM, "       CBL ZWB", data, compare, "A\nD\nF\nG\nI\nJ\n");
    with(IBM, "       CBL NOZWB", data, compare, "B\nC\nE\nG\nH\nJ\n");
    with(IBM, "       CBL NOZWB", data, "IF B = SPACES DISPLAY 'SPACES' END-IF\nEVALUATE S WHEN '01K' DISPLAY 'K' END-EVALUATE", "SPACES\nK\n");
    // With a sign of its own the manual does not tell what is compared.
    let separate = program("T", "01 T PIC S9(3) SIGN TRAILING SEPARATE VALUE 1.", "IF T = '+001' DISPLAY 'T' END-IF");
    refused(IBM, &format!("       CBL NOZWB\n{separate}"), &[
        "8:not supported: comparing T with characters with NOZWB, as its sign is a character of its own, and the manual does not tell what is compared then",
    ]);
}

/// A line of fixed format whose literal goes past column 72, as the name of a file in a
/// long temporary folder does, continued on the next lines: up to column 72 is the
/// literal, and each line after it has `-` in column 7 and goes on after a quote.
fn continued(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    if chars.len() <= 72 {
        return line.to_string();
    }
    assert!(chars[..72].contains(&'\''), "only a literal can be continued: {line}");
    let mut out: String = chars[..72].iter().collect();
    for part in chars[72..].chunks(60) {
        out += &format!("\n      -    '{}", part.iter().collect::<String>());
    }
    out
}

/// A program in fixed format with files, after an option. `@` is a folder of its own,
/// whose files are given back. Its name is continued on the next lines, see [`continued`].
fn with_files(option: &str, files: &str, descriptions: &str, data: &str, procedure: &str, expected: &str, names: &[&str]) -> Vec<Vec<u8>> {
    // A name so long that the names of the files always have to be continued, wherever
    // the temporary folder is.
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-{}-{long}", std::process::id(), names.join("-")));
    std::fs::create_dir_all(&folder).unwrap();
    let lines = |text: &str| text.split('\n').map(|l| format!("       {l}\n")).collect::<String>();
    let source = format!(
        "{option}\n{}",
        lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{files}\nDATA DIVISION.\nFILE SECTION.\n\
             {descriptions}\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n    {}\n    GOBACK.",
            procedure.replace('\n', "\n    ")
        ))
    )
    .replace('@', folder.to_str().unwrap());
    let source: String = source.lines().map(|l| continued(l) + "\n").collect();
    shows(IBM, &source, expected);
    let found = names.iter().map(|n| std::fs::read(folder.join(n)).unwrap()).collect();
    std::fs::remove_dir_all(&folder).unwrap();
    found
}

/// "ADV" in the Programming Guide of 6.4: with NOADV the first byte of each record of a
/// file which is written with ADVANCING is for the control character of the printer.
#[test]
fn ibm_records_for_the_printer() {
    let select = "    SELECT P ASSIGN TO\n    '@/p'\n    FILE STATUS S.";
    let fd = "FD P.\n01 R PIC X(5).";
    let write = "OPEN OUTPUT P\nWRITE R FROM 'XABCD' AFTER ADVANCING 1 LINE\nWRITE R FROM ' EF'\nWRITE R FROM 'YGH' BEFORE PAGE\nCLOSE P DISPLAY S";
    let adv = with_files("       CBL ADV", select, fd, "01 S PIC XX.", write, "00\n", &["p"]);
    assert_eq!(String::from_utf8_lossy(&adv[0]), "\nXABCD\n EF  YGH  \x0C");
    let noadv = with_files("       CBL NOADV", select, fd, "01 S PIC XX.", write, "00\n", &["p"]);
    assert_eq!(String::from_utf8_lossy(&noadv[0]), "\nABCD\nEF  GH  \x0C");
    // Files which are not written with ADVANCING keep all their bytes.
    let plain = with_files("       CBL NOADV", select, fd, "01 S PIC XX.", "OPEN OUTPUT P WRITE R FROM 'XABCD'\nCLOSE P DISPLAY S", "00\n", &["p"]);
    assert_eq!(String::from_utf8_lossy(&plain[0]), "XABCD");
    let linage = "       CBL NOADV\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT P ASSIGN TO 'p'.\n       DATA DIVISION.\n       FILE SECTION.\n       FD P LINAGE 10.\n       01 R PIC X(5).\n       PROCEDURE DIVISION.\n           OPEN OUTPUT P.\n";
    refused(IBM, linage, &["10:not supported: LINAGE for P with NOADV, as the manual does not tell whether its records have a byte for the printer"]);
}

/// "VLR" in the Programming Guide of 6.4, with the example of its table: records of 5, 15, 40
/// and 70 bytes, RECORD VARYING FROM 10 TO 80, and records of the program of 20 and 50.
#[test]
fn ibm_lengths_of_records_read() {
    let select = "    SELECT W ASSIGN TO\n    '@/v'\n    FILE STATUS S.\n    SELECT V ASSIGN TO\n    '@/v'\n    FILE STATUS S.";
    let fd = "FD W RECORD VARYING FROM 1 TO 80 DEPENDING ON L.\n01 WR PIC X(80).\n\
              FD V RECORD VARYING IN SIZE FROM 10 TO 80\n    DEPENDING ON L RECORDING MODE V.\n01 R20 PIC X(20).\n01 R50 PIC X(50).";
    let data = "01 S PIC XX.\n01 L PIC 99.";
    let procedure = "OPEN OUTPUT W MOVE ALL 'x' TO WR\nMOVE 5 TO L WRITE WR MOVE 15 TO L WRITE WR\nMOVE 40 TO L WRITE WR MOVE 70 TO L WRITE WR CLOSE W\n\
                     OPEN INPUT V PERFORM 4 TIMES READ V\nDISPLAY S ' ' L END-PERFORM CLOSE V";
    let standard = "04 05\n04 15\n00 40\n04 70\n";
    with_files("       CBL LIST", select, fd, data, procedure, standard, &["v"]);
    with_files("       CBL VLR(S)", select, fd, data, procedure, standard, &["v"]);
    with_files("       CBL VLR(COMPAT)", select, fd, data, procedure, "04 05\n00 15\n00 40\n00 70\n", &["v"]);
}

/// VLR for relative and indexed files, as in the test before: the Language Reference of 6.4 has it
/// for each READ ("READ statement notes", and 04 in "File status key"), and the Migration Guide
/// of 6.4 has 04 for VSAM files (table 11).
#[test]
fn ibm_lengths_of_keyed_records_read() {
    let relative = |file: &str, access: &str| format!("    SELECT {file} ASSIGN TO\n    '@/k'\n    ORGANIZATION RELATIVE ACCESS {access}\n    RELATIVE KEY K FILE STATUS S.");
    let indexed = |file: &str, access: &str| format!("    SELECT {file} ASSIGN TO\n    '@/k'\n    ORGANIZATION INDEXED ACCESS {access}\n    RECORD KEY {file}K FILE STATUS S.");
    let write = "OPEN OUTPUT W MOVE ALL 'x' TO WR\nMOVE 1 TO K MOVE 'a' TO WK MOVE 5 TO L WRITE WR\nMOVE 2 TO K MOVE 'b' TO WK MOVE 15 TO L WRITE WR\n\
                 MOVE 3 TO K MOVE 'c' TO WK MOVE 40 TO L WRITE WR\nMOVE 4 TO K MOVE 'd' TO WK MOVE 70 TO L WRITE WR CLOSE W\n\
                 OPEN INPUT V PERFORM 4 TIMES READ V\nDISPLAY S ' ' L END-PERFORM CLOSE V";
    let fd = "FD W RECORD VARYING FROM 1 TO 80 DEPENDING ON L.\n01 WR.\n    05 WK PIC X.\n    05 PIC X(79).\n\
              FD V RECORD VARYING IN SIZE FROM 10 TO 80\n    DEPENDING ON L.\n01 R20.\n    05 VK PIC X.\n    05 PIC X(19).\n01 R50 PIC X(50).";
    let data = "01 S PIC XX.\n01 L PIC 99.\n01 K PIC 9.";
    let (standard, compat) = ("04 05\n04 15\n00 40\n04 70\n", "04 05\n00 15\n00 40\n00 70\n");
    let relative_files = format!("{}\n{}", relative("W", "RANDOM"), relative("V", "SEQUENTIAL"));
    let indexed_files = format!("{}\n{}", indexed("W", "RANDOM"), indexed("V", "SEQUENTIAL"));
    for (files, name) in [(relative_files, "relative"), (indexed_files, "indexed")] {
        let files = files.replace("'@/k'", &format!("'@/{name}'"));
        with_files("       CBL VLR(S)", &files, fd, data, write, standard, &[name]);
        with_files("       CBL VLR(COMPAT)", &files, fd, data, write, compat, &[name]);
    }
}

/// What follows a record which is shorter than the area is undefined ("READ statement notes" in
/// the Language Reference of 6.4), and using it is an error. What INTO moves is only the record,
/// and what was put there after READ can be used.
#[test]
fn ibm_rest_of_area() {
    let select = "    SELECT F ASSIGN TO\n    '@/f'\n    FILE STATUS S.";
    let fd = "FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).";
    let data = "01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).";
    let read = "OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\nOPEN INPUT F\n\
                READ F INTO W DISPLAY S ' ' L ' ' R(1:L) '|' W '|'\nMOVE 'XY' TO R(4:2) DISPLAY R(1:5)\nDISPLAY R";
    let undefined = "R is used, but READ left it undefined, as the record of F was shorter (\"READ statement notes\" in the Language Reference of 6.4; no IBM manual from OS/VS COBOL of 1983 to Enterprise COBOL 6.4 tells what these bytes hold, see docs/evidence/README.md#ibm-rest-of-area)";
    with_files("", select, fd, data, read, &format!("04 3 ABC|ABC   |\nABCXY\n{undefined}"), &["f"]);
    // A statement which is not followed forgets only the marks of what it changes.
    let read = read.replace("\nDISPLAY R", "\nACCEPT S FROM DATE DISPLAY R(6:1) '|'");
    with_files("", select, fd, data, &read, &format!("04 3 ABC|ABC   |\nABCXY\n{undefined}"), &["f"]);
}

/// A MOVE of characters to characters puts the bytes of the sending item into each receiving item
/// as they are, from the left, truncated or padded with spaces on the right ("Alignment rules",
/// p. 174, "Elementary moves", p. 403 of the Language Reference of 6.4), or with JUSTIFIED from
/// the right ("JUSTIFIED clause", p. 198). So what READ left undefined ("READ statement notes")
/// goes with them, and only a later use of the receiving item's undefined bytes is an error: NIST
/// IX217A and SQ224A copy whole records and never look at the copied rest. A group move is such a
/// move also to a numeric or edited item ("Group moves", p. 405). An elementary item moved to a
/// number is converted: all of it is used.
#[test]
fn ibm_rest_of_area_carried_by_move() {
    let select = "    SELECT F ASSIGN TO\n    '@/g'\n    FILE STATUS S.";
    let fd = "FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R.\n 05 R1 PIC X(6).";
    let data = "01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).\n01 T PIC X(3).\n01 U PIC XX.\n01 J PIC X(3) JUSTIFIED RIGHT.\n\
                01 J8 PIC X(8) JUSTIFIED RIGHT.\n01 N PIC 9(3).\n01 N6 PIC 9(6).\n01 E PIC ZZZ9.99.\n01 G.\n 05 G1 PIC X(3).\n\
                01 TB.\n 05 TE PIC X(6) OCCURS 2.";
    let read = "OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\nOPEN INPUT F READ F\n";
    let undefined = |name: &str| cobaltite_ir::undefined::message(name, "F");
    let run = |procedure: &str, expected: &str| with_files("", select, fd, data, &format!("{read}{procedure}"), expected, &["g"]);
    // What is truncated on the right does not reach the receiving item (p. 403).
    run("MOVE R TO T U DISPLAY T '|' U '|'\nMOVE R1 TO T DISPLAY T\nMOVE R TO G DISPLAY G1\nMOVE R(1:4) TO T DISPLAY T", "ABC|AB|\nABC\nABC\nABC\n");
    // The receiving item has the undefined bytes where they were moved to.
    run("MOVE R TO T W DISPLAY T W(1:3) '|'\nDISPLAY W", &format!("ABCABC|\n{}", undefined("W")));
    run("MOVE R(2:4) TO W DISPLAY W(1:2) '|'\nDISPLAY W(3:1)", &format!("BC|\n{}", undefined("W")));
    // Something put there later defines it again.
    run("MOVE R TO W MOVE 'XYZ' TO W(4:3) DISPLAY W", "ABCXYZ\n");
    // From one item to the next, and into an occurrence of a table, as IX217A does.
    run("MOVE ALL '-' TO TB MOVE R TO W MOVE W TO TE(2)\nDISPLAY TE(2)(1:3) '|' TE(1) '|'\nIF TE(2) = SPACES DISPLAY 'NO' END-IF", &format!("ABC|------|\n{}", undefined("TE")));
    // JUSTIFIED RIGHT takes the characters on the right (p. 198).
    run("MOVE R1 TO J DISPLAY 'MOVED'\nDISPLAY J", &format!("MOVED\n{}", undefined("J")));
    run("MOVE R TO J8 DISPLAY J8(1:5) '|'\nDISPLAY J8", &format!("  ABC|\n{}", undefined("J8")));
    // A group to a numeric or edited item is a group move (p. 405).
    run("MOVE R TO N N6 DISPLAY N(1:3)\nDISPLAY N6", &format!("ABC\n{}", undefined("N6")));
    run("MOVE R TO E DISPLAY E(1:3) '|'\nDISPLAY E", &format!("ABC|\n{}", undefined("E")));
    // An elementary item to a number is converted, which uses all of it (p. 403).
    run("MOVE R1 TO N", &undefined("R1"));
}

/// ACCEPT puts its value into the whole of its item, as MOVE does, so it forgets only the marks of
/// that item (`cobaltite_ir::undefined::stored_into`), and what a MOVE carried (pp. 174, 403 of the
/// Language Reference of 6.4) stays undefined after ACCEPT of another item. STRING changes only the
/// part of its item which it fills ("STRING statement", p. 461), and INSPECT REPLACING and
/// CONVERTING only some characters, so what they and UNSTRING change is not known: all that they
/// use, their receiving items too, is checked, and only the marks of those items are forgotten after them.
/// A program with such a statement does not carry marks: a MOVE of undefined bytes is the error
/// there, as the use of undefined bytes stays refused ("READ statement notes"); a shorter
/// receiving item still uses only what reaches it (p. 403). Nor are marks carried into storage
/// which other programs use: EXTERNAL and GLOBAL items, and LINKAGE (see the next test).
#[test]
fn ibm_rest_of_area_forgetting() {
    let select = "    SELECT F ASSIGN TO\n    '@/k'\n    FILE STATUS S.";
    let fd = "FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).";
    let data = "01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).\n01 T PIC X(3).\n01 U PIC XX.\n01 N PIC 99 VALUE 0.\n\
                01 P PIC X(8) VALUE 'NOSUCH'.\n01 GL PIC X(6) GLOBAL.\n01 EX PIC X(6) EXTERNAL.";
    let read = "OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\nOPEN INPUT F READ F\n";
    let undefined = |name: &str| cobaltite_ir::undefined::message(name, "F");
    let run = |procedure: &str, expected: &str| with_files("", select, fd, data, &format!("{read}{procedure}"), expected, &["k"]);
    run("MOVE R TO W\nACCEPT S FROM DATE\nDISPLAY W(1:3) '|'\nDISPLAY W", &format!("ABC|\n{}", undefined("W")));
    // With STRING, UNSTRING or INSPECT in the program, the MOVE is the error.
    run("MOVE R TO T DISPLAY T\nMOVE R TO W DISPLAY 'NO'\nSTRING 'X' DELIMITED BY SIZE INTO W", &format!("ABC\n{}", undefined("R")));
    run("MOVE R TO W DISPLAY 'NO'\nINSPECT W REPLACING ALL 'A' BY 'B'", &undefined("R"));
    // What they use is checked: the sending item, the receiving item, the inspected item.
    run("STRING R DELIMITED BY SIZE INTO W DISPLAY 'NO'", &undefined("R"));
    run("STRING 'X' DELIMITED BY SIZE INTO R DISPLAY 'NO'", &undefined("R"));
    run("UNSTRING R INTO T U DISPLAY 'NO'", &undefined("R"));
    run("INSPECT R TALLYING N FOR ALL 'A' DISPLAY 'NO'", &undefined("R"));
    run("INSPECT R REPLACING ALL 'A' BY 'B' DISPLAY 'NO'", &undefined("R"));
    // They leave the marks of what they do not change.
    run("STRING 'X' DELIMITED BY SIZE INTO W DISPLAY 'YES'\nDISPLAY R", &format!("YES\n{}", undefined("R")));
    run("UNSTRING P DELIMITED BY 'S' INTO T U DISPLAY 'YES'\nDISPLAY R", &format!("YES\n{}", undefined("R")));
    run("INSPECT P TALLYING N FOR ALL 'O' DISPLAY 'YES'\nDISPLAY R", &format!("YES\n{}", undefined("R")));
    run("MOVE 'ABCDEF' TO R\nINSPECT R REPLACING ALL 'A' BY 'B'\nDISPLAY R", "BBCDEF\n");
    let call = "\nCALL P ON EXCEPTION DISPLAY 'NONE' END-CALL";
    run(&format!("MOVE R TO T DISPLAY T\nMOVE R TO W DISPLAY 'NO'{call}"), &format!("ABC\n{}", undefined("R")));
    // Not into storage which other programs use.
    run("MOVE R TO GL DISPLAY 'NO'", &undefined("R"));
    run("MOVE R TO EX DISPLAY 'NO'", &undefined("R"));
}

/// SET takes the address in a pointer ("SET statement", format 5, p. 443 of the Language Reference of 6.4) and the
/// name in the item after ENTRY (format 6, p. 445): what READ left undefined there ("READ statement notes") is the
/// error. The pointers which SET and ALLOCATE fill are not used, and have an address then.
#[test]
fn ibm_rest_of_area_read_by_set() {
    let select = "    SELECT F ASSIGN TO\n    '@/s'\n    FILE STATUS S.";
    let fd = "FD F RECORD VARYING FROM 1 TO 8 DEPENDING ON L.\n01 R PIC X(8).\n01 G.\n 05 G1 PIC X(4).\n 05 FP POINTER.\n01 H.\n 05 H1 PIC X(4).\n 05 FN PIC X(4).";
    let data = "01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).\n01 P POINTER.\n01 PP PROCEDURE-POINTER.";
    let read = "OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\nOPEN INPUT F READ F\n";
    let undefined = |name: &str| cobaltite_ir::undefined::message(name, "F");
    let run = |procedure: &str, expected: &str| with_files("", select, fd, data, &format!("{read}{procedure}"), expected, &["s"]);
    run("SET P TO FP DISPLAY 'NO'", &undefined("FP"));
    run("SET PP TO ENTRY FN DISPLAY 'NO'", &undefined("FN"));
    run("SET FP TO ADDRESS OF W SET P TO FP\nIF P = ADDRESS OF W DISPLAY 'YES' END-IF", "YES\n");
    run("ALLOCATE 4 CHARACTERS RETURNING FP SET P TO FP\nIF P NOT = NULL DISPLAY 'YES' END-IF", "YES\n");
    // The other marks stay.
    run("SET P TO ADDRESS OF W DISPLAY 'YES'\nDISPLAY R", &format!("YES\n{}", undefined("R")));
    run("ALLOCATE 4 CHARACTERS RETURNING P DISPLAY 'YES'\nDISPLAY R", &format!("YES\n{}", undefined("R")));
}

/// A subprogram does not carry marks into its LINKAGE items, whose storage is its caller's, which
/// does not check them: the MOVE is the error ("READ statement notes" of the Language Reference of
/// 6.4).
#[test]
fn ibm_rest_of_area_moved_to_linkage() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-linkage-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(6).\n\
                PROCEDURE DIVISION.\n    CALL 'SUB' USING W\n    DISPLAY W\n    GOBACK.\nEND PROGRAM T.\n\
                IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/m'\n    FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
                FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n\
                LINKAGE SECTION.\n01 K PIC X(6).\nPROCEDURE DIVISION USING K.\n    OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\n    OPEN INPUT F READ F\n    MOVE R TO K\n    DISPLAY 'MOVED'\n    GOBACK.\nEND PROGRAM SUB.";
    let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
    shows(IBM, &source, &cobaltite_ir::undefined::message("R", "F"));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A program which can go back to its caller does not carry marks into its own WORKING-STORAGE,
/// which keeps its contents until the next call, as a CALL in the caller forgets all marks: the
/// MOVE is the error ("READ statement notes" of the Language Reference of 6.4). The first program
/// of the run still carries them with GOBACK (the tests above).
#[test]
fn ibm_rest_of_area_kept_between_calls() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-calls-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL 'SUB'\n    CALL 'SUB'\n    GOBACK.\nEND PROGRAM T.\n\
                IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/c'\n    FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
                FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).\n01 N PIC 9 VALUE 0.\n\
                PROCEDURE DIVISION.\n    IF N = 0\n      MOVE 1 TO N\n      OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\n      OPEN INPUT F READ F\n      MOVE R TO W\n      DISPLAY 'MOVED'\n    ELSE\n      DISPLAY W '|'\n    END-IF\n    GOBACK.\nEND PROGRAM SUB.";
    let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
    shows(IBM, &source, &cobaltite_ir::undefined::message("R", "F"));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A CALL uses its arguments: BY REFERENCE the program called "occupies the same storage area", and
/// BY CONTENT gets a copy ("CALL statement", pp. 320 and 321 of the Language Reference of 6.4), and
/// no program called checks what its LINKAGE items have; so passing bytes which READ left undefined
/// ("READ statement notes") is the error. After the CALL only the marks of what the program called
/// can change are forgotten: the rest of the record stays undefined. What is after an argument is not used
/// by a parameter of its length, as both "must describe the same number of character positions" (p. 320).
#[test]
fn ibm_rest_of_area_passed_by_call() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-passed-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let undefined = cobaltite_ir::undefined::message("R", "F");
    let cases = [
        ("CALL 'SUB' USING R", undefined.clone()),
        ("CALL 'SUB' USING BY CONTENT R", undefined.clone()),
        ("CALL 'SUB' USING R(1:3)\n    DISPLAY R", format!("CALLED ABC\n{undefined}")),
        ("CALL 'SUB' USING R(2:2)\n    DISPLAY 'NO'", cobaltite_runtime::undefined::text_behind("R", "SUB", "K", "F")),
        ("CALL 'SUB' USING BY CONTENT R(1:3)\n    DISPLAY R(4:1)", format!("CALLED ABC\n{undefined}")),
        ("CALL 'SUB' USING W\n    DISPLAY W '|'\n    DISPLAY R(3:2)", format!("CALLED XYZ\nXYZ|\n{undefined}")),
    ];
    for (procedure, expected) in cases {
        let text = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/p'\n    FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n\
             01 W PIC X(3) VALUE 'XYZ'.\nPROCEDURE DIVISION.\n    OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\n    OPEN INPUT F READ F\n    {procedure}\n    GOBACK.\nEND PROGRAM T.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 K PIC X(3).\nPROCEDURE DIVISION USING K.\n    DISPLAY 'CALLED ' K\n    GOBACK.\nEND PROGRAM SUB."
        );
        let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
        shows(IBM, &source, &expected);
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The address which CALL passes BY CONTENT is put into a copy, which forgets nothing else: the
/// arguments after it are checked ("CALL statement", pp. 320 and 321 of the Language Reference of
/// 6.4). OMITTED passes nothing. The record of a GLOBAL file keeps its
/// marks after the CALL, though another program can change it: a later use is refused rather than
/// let through ("READ statement notes").
#[test]
fn ibm_rest_of_area_passed_with_addresses() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-addresses-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let undefined = cobaltite_ir::undefined::message("R", "F");
    let cases = [
        ("", "CALL 'SUB' USING BY CONTENT ADDRESS OF W R", undefined.clone()),
        ("", "CALL 'SUB' USING BY CONTENT ADDRESS OF W R(1:3)\n    DISPLAY R", format!("CALLED ABC\n{undefined}")),
        ("", "CALL 'SUB' USING OMITTED BY CONTENT R(1:3)\n    DISPLAY R", format!("CALLED ABC\n{undefined}")),
        ("", "CALL 'SUB' USING OMITTED R(1:3)\n    DISPLAY R", format!("CALLED ABC\n{undefined}")),
        ("", "CALL 'SUB' USING OMITTED R(2:2)", cobaltite_runtime::undefined::text_behind("R", "SUB", "K", "F")),
        (" IS GLOBAL", "CALL 'SUB' USING OMITTED BY CONTENT R(1:3)", cobaltite_ir::undefined::message("F", "F")),
    ];
    for (global, procedure, expected) in cases {
        let text = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/a'\n    FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F{global} RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n\
             01 W PIC X(3) VALUE 'XYZ'.\nPROCEDURE DIVISION.\n    OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\n    OPEN INPUT F READ F\n    {procedure}\n    GOBACK.\nEND PROGRAM T.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Q USAGE POINTER.\n01 K PIC X(3).\nPROCEDURE DIVISION USING Q K.\n    DISPLAY 'CALLED ' K\n    GOBACK.\nEND PROGRAM SUB."
        );
        let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
        shows(IBM, &source, &expected);
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A program contained in another uses the records of its GLOBAL files as its own, without checking
/// them: so a CALL uses those records ("READ statement notes" and "CALL statement", pp. 320 and 321
/// of the Language Reference of 6.4). RETURNING puts the value into its item, which is defined then.
#[test]
fn ibm_rest_of_area_global_and_returning() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-nested-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let caller = |global: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/n'\n    FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F{global} RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R.\n 05 R1 PIC X(3).\n 05 R2 PIC X(3).\n\
             WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\nPROCEDURE DIVISION.\n    OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\n    OPEN INPUT F READ F\n    {procedure}\n    GOBACK.\n"
        )
    };
    let nested = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    DISPLAY R '|'\n    GOBACK.\nEND PROGRAM INNER.\nEND PROGRAM T.";
    let returning = "END PROGRAM T.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 RV PIC X(3).\nPROCEDURE DIVISION RETURNING RV.\n    MOVE 'XYZ' TO RV\n    GOBACK.\nEND PROGRAM SUB.";
    let cases = [
        (caller(" IS GLOBAL", "CALL 'INNER'\n    DISPLAY 'NO'") + nested, cobaltite_ir::undefined::message("F", "F")),
        (caller("", "CALL 'SUB' RETURNING R2\n    DISPLAY R") + returning, "ABCXYZ\n".to_string()),
    ];
    for (text, expected) in cases {
        let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
        shows(IBM, &source, &expected);
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A routine which is not executed reads nothing: its refusal comes, and not the bytes after the argument, which READ left undefined (Programming
/// Guide of 6.4, p. 825 of the PDF).
#[test]
fn ibm_rest_of_area_passed_to_a_routine_which_is_not_executed() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-routine-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/r'\n    FILE STATUS S.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\nPROCEDURE DIVISION.\n\
         \x20   OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\n    OPEN INPUT F READ F\n    CALL 'CEELOCT' USING R(1:3) R(1:3) R(1:3)\n    GOBACK.";
    let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
    let programs = lowered(IBM, &source).unwrap();
    match run(&programs, &mut Vec::new(), &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => assert!(text.starts_with("not supported: CALL \"CEELOCT\", a routine of the libraries of IBM"), "{text}"),
        other => panic!("{other:?}"),
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// ENTRY with parameters is not executed for IBM (docs/dialects/compatibility), so no CALL of an entry point asks for the bytes after an
/// argument ("ENTRY statement" and "CALL statement", p. 320 of the Language Reference of 6.4).
#[test]
fn ibm_entry_with_parameters_refused_before_the_run() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n    DISPLAY 'NO'\n    CALL 'SUB' USING S\n    CALL 'ENT' USING S\n    GOBACK.\nEND PROGRAM T.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC XX.\n01 B PIC X(6).\nPROCEDURE DIVISION USING A.\n    GOBACK.\n    ENTRY 'ENT' USING B.\n    GOBACK.\nEND PROGRAM SUB.";
    let source: String = source.lines().map(|l| format!("       {l}\n")).collect();
    let errors = lowered(IBM, &source).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: ENTRY 'ENT' USING B")), "{errors:?}");
}

/// A program called can keep the address of a LINKAGE item ("ADDRESS OF", p. 19 of the Language
/// Reference of 6.4), and read a record through it after a later READ left its rest undefined
/// ("READ statement notes"): a run which takes such an address and passes an item of such a record
/// BY REFERENCE is refused before it starts.
#[test]
fn ibm_rest_of_area_address_kept() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-kept-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let refused = "not supported: R is passed BY REFERENCE, and a program of the run takes the address of a LINKAGE item: a program called could keep the address of the record (\"ADDRESS OF\", p. 19 of the Language Reference of 6.4) and read it later, when a shorter record left its rest undefined (\"READ statement notes\"), which is not followed";
    for (argument, expected) in [("R", refused.to_string()), ("W", "CALLED XYZ\n".to_string())] {
        let text = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/k'\n    FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n\
             01 W PIC X(3) VALUE 'XYZ'.\nPROCEDURE DIVISION.\n    CALL 'SUB' USING {argument}\n    GOBACK.\nEND PROGRAM T.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nLINKAGE SECTION.\n01 K PIC X(3).\nPROCEDURE DIVISION USING K.\n\
             \x20   SET P TO ADDRESS OF K\n    DISPLAY 'CALLED ' K\n    GOBACK.\nEND PROGRAM SUB."
        );
        let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
        shows(IBM, &source, &expected);
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The rest of the record area after a shorter record is undefined ("READ statement notes" in the
/// Language Reference of 6.4). It is followed only in the program's own record areas, so a READ
/// which gives a shorter record of a parent's GLOBAL file in a contained program, or of an EXTERNAL
/// file, ends the run as not supported; a READ of a record as long as the area runs on.
#[test]
fn ibm_rest_of_area_global_and_external_reads() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-outer-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let refused = |whose: &str| {
        format!("not supported: READ F gave a record shorter than its record area, whose rest is undefined (\"READ statement notes\" in the Language Reference of 6.4), and F is {whose}: that rest is followed only in the record areas of the program's own files")
    };
    let program = |kind: &str, record: &str, read: &str, inner: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/{kind}'.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F IS {kind} RECORD VARYING FROM 3 TO 6.\n01 R PIC X(6).\n01 R3 PIC X(3).\n\
             PROCEDURE DIVISION.\n    OPEN OUTPUT F MOVE 'ABCDEF' TO R WRITE {record} CLOSE F\n    OPEN INPUT F\n    {read}\n    CLOSE F\n    GOBACK.\n{inner}END PROGRAM T.\n"
        )
    };
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    READ F DISPLAY R '|'\n    GOBACK.\nEND PROGRAM INNER.\n";
    let cases = [
        (program("GLOBAL", "R3", "CALL 'INNER'", inner), refused("GLOBAL in a program around this one")),
        (program("GLOBAL", "R", "CALL 'INNER'", inner), "ABCDEF|\n".to_string()),
        (program("EXTERNAL", "R3", "READ F DISPLAY R '|'", ""), refused("EXTERNAL")),
        (program("EXTERNAL", "R", "READ F DISPLAY R '|'", ""), "ABCDEF|\n".to_string()),
    ];
    for (text, expected) in cases {
        let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
        shows(IBM, &source, &expected);
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A statement of a program called which forgets all marks, such as STRING, forgets only those of
/// its own storage: the bytes which READ left undefined in the record of its caller stay so, and a
/// later use of them there is the error ("READ statement notes" of the Language Reference of 6.4).
#[test]
fn ibm_rest_of_area_kept_by_callee() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-callee-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/p'\n    FILE STATUS S.\n\
                DATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n\
                PROCEDURE DIVISION.\n    OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\n    OPEN INPUT F READ F\n    CALL 'SUB'\n    DISPLAY R(1:3) '|'\n    DISPLAY R\n    GOBACK.\nEND PROGRAM T.\n\
                IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT G ASSIGN TO\n    '@/q'\n    FILE STATUS S.\n\
                DATA DIVISION.\nFILE SECTION.\nFD G RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 GR PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(6).\n\
                PROCEDURE DIVISION.\n    STRING 'X' DELIMITED BY SIZE INTO W\n    DISPLAY 'DONE'\n    GOBACK.\nEND PROGRAM SUB.";
    let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
    shows(IBM, &source, &format!("DONE\nABC|\n{}", cobaltite_ir::undefined::message("R", "F")));
    // A program called without a file which can leave bytes undefined forgets nothing, also at the
    // end of the INPUT PROCEDURE of its SORT, as compiled programs and Java.
    let sub = text.split("IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.").next().unwrap().to_string()
        + "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT W ASSIGN TO 'w'.\n\
           DATA DIVISION.\nFILE SECTION.\nSD W.\n01 SR.\n 05 SK PIC X(3).\nPROCEDURE DIVISION.\nM SECTION.\nM1.\n\
           \x20   SORT W ASCENDING KEY SK\n      INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE\n    GOBACK.\nGIVE SECTION.\nG1.\n    RELEASE SR FROM 'XYZ'.\n\
           TAKE SECTION.\nT1.\n    RETURN W AT END DISPLAY 'NONE'\n      NOT AT END DISPLAY SR\n    END-RETURN.\nEND PROGRAM SUB.";
    let source: String = sub.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
    shows(IBM, &source, &format!("XYZ\nABC|\n{}", cobaltite_ir::undefined::message("R", "F")));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// RELEASE ... FROM is "MOVE identifier-1 TO record-name-1" and then the RELEASE ("RELEASE
/// statement", FROM phrase, p. 430 of the Language Reference of 6.4): the MOVE uses the bytes which
/// READ left undefined ("READ statement notes"), as a program with SORT carries no marks. RELEASE
/// changes nothing else in storage, so the marks stay after it.
#[test]
fn ibm_rest_of_area_released() {
    let long = "with-a-name-so-long-that-the-names-of-its-files-go-past-column-72";
    let folder = std::env::temp_dir().join(format!("cobaltite-options-{}-released-{long}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let undefined = cobaltite_ir::undefined::message("R", "F");
    let cases = [
        ("RELEASE SR FROM R", undefined.clone()),
        ("RELEASE SR FROM R(1:3)", "ABC   |\n".to_string()),
        ("RELEASE SR FROM R(1:3)\n    DISPLAY R", undefined.clone()),
    ];
    for (release, expected) in cases {
        let text = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO\n    '@/q'\n    FILE STATUS S.\n\
             \x20   SELECT W ASSIGN TO 'w'.\nDATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\n\
             SD W.\n01 SR.\n 05 SK PIC X(3).\n 05 SREST PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\nPROCEDURE DIVISION.\nM SECTION.\nM1.\n\
             \x20   OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\n    SORT W ASCENDING KEY SK\n      INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE\n    STOP RUN.\n\
             GIVE SECTION.\nG1.\n    OPEN INPUT F READ F\n    {release}\n    CLOSE F.\n\
             TAKE SECTION.\nT1.\n    RETURN W AT END DISPLAY 'NONE'\n      NOT AT END DISPLAY SR '|'\n    END-RETURN.\nEND PROGRAM T."
        );
        let source: String = text.replace('@', folder.to_str().unwrap()).lines().map(|l| continued(&format!("       {l}")) + "\n").collect();
        shows(IBM, &source, &expected);
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// REWRITE writes the part of the record which the item of RECORD VARYING ... DEPENDING ON tells
/// (RECORD clause format 3, p. 188 of the Language Reference of 6.4): after a shorter READ it can
/// rewrite the record with the bytes which were read, but not with the undefined rest.
#[test]
fn ibm_rest_of_area_rewrite() {
    let select = "    SELECT F ASSIGN TO\n    '@/h'\n    FILE STATUS S.";
    let fd = "FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).";
    let data = "01 S PIC XX.\n01 L PIC 9.";
    let read = "OPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F\nOPEN I-O F READ F\n";
    with_files("", select, fd, data, &format!("{read}MOVE 3 TO L REWRITE R DISPLAY S"), "00\n", &["h"]);
    with_files("", select, fd, data, &format!("{read}MOVE 6 TO L REWRITE R DISPLAY S"), &cobaltite_ir::undefined::message("R", "F"), &["h"]);
}

/// `-fhp-octal-literals=ok` of cobc 3.2: `%377` is the number 255. What cobc 3.2 shows, measured.
#[test]
fn gnucobol_octal_literals() {
    let data = "01 ITEM-ALPHA PIC XX.\n01 ITEM-NUMERIC PIC 99 BINARY VALUE %47.\n01 ITEM-NUM PIC 9(5) VALUE %30462.\n01 X5 PIC X(5).\n01 N9 PIC 9(12).";
    let procedure = "DISPLAY %54131\nDISPLAY ITEM-NUMERIC ' ' ITEM-NUM\nADD %23 TO ITEM-NUM DISPLAY ITEM-NUM\n\
                     MOVE %101 TO ITEM-ALPHA DISPLAY '[' ITEM-ALPHA ']'\nMOVE %101 TO X5 DISPLAY '[' X5 ']'\n\
                     MOVE %37777777777 TO N9 DISPLAY N9\nCOMPUTE N9 = %17 * 2 + %0 DISPLAY N9\nDISPLAY %0 ' ' %7 ' ' %10 ' ' %00017\n\
                     IF %10 = 8 DISPLAY 'EQ' END-IF\nIF ITEM-NUMERIC = %47 DISPLAY 'EQ47' END-IF";
    let source = program("T", data, procedure);
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let tree = results.tree.unwrap();
    let lower = |octal: bool| {
        let rules = std::sync::Arc::new(Rules { hp_octal_literals: Some(octal), ..Rules::clone(&Rules::of(GC)) });
        let model = cobaltite_semantics::analyze(&tree, Options { rules, ..Options::of(GC) });
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false })
    };
    let programs = lower(true).unwrap_or_else(|e| panic!("{e:?}"));
    let mut out = Vec::new();
    run(&programs, &mut out, &mut Vec::new()).unwrap();
    let shown = "22617\n39 12594\n12613\n[65]\n[65   ]\n004294967295\n000000000030\n0 7 8 15\nEQ\nEQ47\n";
    assert_eq!(String::from_utf8(out).unwrap(), shown);
    let refused = lower(false).map(|_| ()).unwrap_err();
    assert!(refused.iter().all(|e| e.text.contains("hp-octal-literals")), "{refused:?}");
}

/// The most characters of a name, names.length: 30 for IBM, 63 for GnuCOBOL. The parser takes
/// longer words, so a longer name is an error of the program.
#[test]
fn name_lengths() {
    let source = |length: usize| program("T", &format!("01 {}\n    PIC X VALUE 'A'.", "B".repeat(length)), &format!("DISPLAY {}", "B".repeat(length)));
    shows(IBM, &source(30), "A\n");
    let name = "B".repeat(31);
    let expected = format!("5:the name {name} has more than 30 characters, the most which the dialect allows");
    refused(IBM, &source(31), &[expected.as_str()]);
    shows(GC, &source(50), "A\n");
}

/// HRCDRHCDIR6Q of Visual COBOL 11.0: SSRANGE"3" is SSRANGE"2", but a reference modification can have the length 0
/// when the program is executed, and is then an item of no characters; a length of 0 known when it is compiled
/// is an error. Without "3" the length has to be at least 1 (T0204).
#[test]
fn micro_focus_parts_of_length_0_hrcdrhcdir6q() {
    let data = "01 X PIC X(5) VALUE 'ABCDE'.\n01 L PIC 9 VALUE 0.\n01 Y PIC X(3) VALUE 'xyz'.\n01 P PIC 9 VALUE 1.";
    let procedure = "DISPLAY '[' X(2:L) ']'\nMOVE X(2:L) TO Y DISPLAY '[' Y ']'\nMOVE 'Q' TO X(3:L) DISPLAY X";
    with(MF, "      $SET SSRANGE\"3\"", data, procedure, "[]\n[   ]\nABCDE\n");
    with(MF, "      $SET SSRANGE\"3\"", data, "MOVE 6 TO P DISPLAY X(P:L)", "X(6:0) is not within its 5 characters");
    for option in ["", "      $SET SSRANGE\"2\"", "      $SET SSRANGE", "      $SET SSRANGE\"3\" SSRANGE\"2\"", "      $SET SSRANGE\"3\" NOSSRANGE"] {
        with(MF, option, data, "DISPLAY X(2:L)", "X(2:0) is not within its 5 characters");
    }
    let literal = lowered(MF, &format!("      $SET SSRANGE\"3\"\n{}", program("T", data, "DISPLAY X(2:0)"))).map(|_| ()).unwrap_err();
    assert!(literal.iter().any(|e| e.contains("the length of a part of X cannot be 0")), "{literal:?}");
}

/// `source` (fixed format) lowered by the rules of `dialect` with these levels of the policy of behaviour no manual
/// settles (`--unspecified`).
fn lowered_under(dialect: Dialect, levels: &[&str], source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(dialect)).clone();
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let options = Options { rules: std::sync::Arc::new(rules), ..Options::of(dialect) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// Two options no manual settles, points of the registry with no value to take (ledger T0361), refused before anything
/// runs at the default level and at the others: NUMCHECK(BIN) of IBM, as the manuals do not tell which uses of binary
/// items it checks (UDI009: Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, pp. 388-392; Migration Guide,
/// GC27-8715-03, pp. xl, 172), and a CBL or PROCESS card in a program of Micro Focus, which no page of its directives
/// tells (UDI059).
#[test]
fn options_no_manual_settles_udi009_udi059_sc27_8714_03_p388() {
    let t = program("T", "01 N PIC 9.", "DISPLAY 'NOT HERE'");
    let cases = [
        (IBM, "       CBL NUMCHECK(BIN,ABD)", "UDI009", "not supported: the option NUMCHECK(BIN,ABD), as the manual does not tell which uses of binary items it checks", "IBM"),
        (MF, "       CBL APOST", "UDI059", "not supported: the option APOST, as it is not known what CBL and PROCESS do for Micro Focus", "MF"),
    ];
    for (dialect, card, code, place, scope) in cases {
        let point = cobaltite_rules::unspecified::registry().point(code).unwrap();
        let named = format!("({code} {}, unknown: ", point.name);
        for levels in [&[][..], &["unguaranteed"], &[&format!("{code}=unguaranteed")[..]][..], &["UDI=measured"]] {
            let errors = lowered_under(dialect, levels, &format!("{card}\n{t}")).map(|_| ()).unwrap_err();
            let error = errors.iter().find(|e| e.contains(&named)).unwrap_or_else(|| panic!("{code} {levels:?}: {errors:?}"));
            assert!(error.starts_with(place) && error.ends_with("; no level accepts it)"), "{code} {levels:?}: {error}");
            let unguaranteed = levels.iter().any(|l| l.ends_with("unguaranteed"));
            assert_eq!(error.contains("; unguaranteed was asked, but no choice is recorded;"), unguaranteed, "{code} {levels:?}: {error}");
            let measured = format!("; measured was asked, but no source may be measured for {scope};");
            assert_eq!(error.contains(&measured), levels == ["UDI=measured"], "{code} {levels:?}: {error}");
        }
    }
}

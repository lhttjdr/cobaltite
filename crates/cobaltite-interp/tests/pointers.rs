//! Pointers. What is expected with GnuCOBOL is what cobc 3.2 makes of these programs,
//! where it does not crash. With IBM it is what the Language Reference tells.

use cobaltite_interp::{run_in, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Rules};

fn lowered(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, String> {
    lowered_in(source, dialect, Rules::of(dialect))
}

/// With these rules, which may be other than those of `dialect`.
fn lowered_in(source: &str, dialect: Dialect, rules: std::sync::Arc<Rules>) -> Result<Vec<cobaltite_ir::Program>, String> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules, ..cobaltite_semantics::Options::of(dialect) });
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false });
    lowered.map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n"))
}

/// What it displays, and then what is wrong, if anything.
#[track_caller]
fn outcome(source: &str, dialect: Dialect) -> String {
    let mut out = Vec::new();
    let programs = lowered(source, dialect).unwrap_or_else(|e| panic!("{e}\n{source}"));
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let result = run_in(&programs, world);
    let mut text = String::from_utf8(out).unwrap();
    match result {
        Err(Failure::Program { text: wrong, .. }) => text += &wrong,
        Err(other) => panic!("{other}"),
        Ok(_) => {}
    }
    text
}

const BOTH: [Dialect; 2] = [Dialect::GnuCobol, Dialect::Ibm];
const G: [Dialect; 1] = [Dialect::GnuCobol];
const I: [Dialect; 1] = [Dialect::Ibm];

fn program(name: &str, data: &str, header: &str, statements: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION{header}.\n{statements}\n")
}

#[track_caller]
fn check(dialects: &[Dialect], data: &str, statements: &str, expected: &str) {
    check_all(dialects, &program("T", data, "", &format!("{statements}\nSTOP RUN.")), expected);
}

#[track_caller]
fn check_all(dialects: &[Dialect], source: &str, expected: &str) {
    for &d in dialects {
        assert_eq!(outcome(source, d), expected, "{d:?}\n{source}");
    }
}

#[track_caller]
fn refused(dialects: &[Dialect], data: &str, statements: &str, expected: &str) {
    for &d in dialects {
        let source = program("T", data, "", &format!("{statements}\nSTOP RUN."));
        let wrong = lowered(&source, d).err().unwrap_or_else(|| panic!("{d:?} accepts it: {source}"));
        assert!(wrong.contains(expected), "{d:?}: {wrong}\n{source}");
    }
}

/// DAT-966: MOVE of IBM takes no pointer (Enterprise COBOL 6.4 Language Reference, MOVE).
#[test]
fn ibm_has_no_pointer_in_move() {
    refused(&I, DATA, "MOVE P TO Q", "a pointer cannot be in a MOVE, only in SET");
}

const DATA: &str = "WORKING-STORAGE SECTION.
01 P USAGE POINTER.
01 Q USAGE POINTER VALUE NULL.
01 R. 05 A PIC X(3) VALUE 'ABC'. 05 B PIC X(3) VALUE 'DEF'.
01 N PIC 9(4).
LINKAGE SECTION.
01 L. 05 L1 PIC X(2). 05 L2 PIC X(4).
01 M PIC X(6).
77 O PIC X(100).";

#[test]
fn address_of_linkage_items() {
    check(&BOTH, DATA, "SET ADDRESS OF L TO ADDRESS OF R DISPLAY L1 '-' L2
        MOVE 'XY' TO L1 DISPLAY R
        SET P TO ADDRESS OF L SET ADDRESS OF M TO P DISPLAY M
        SET Q TO ADDRESS OF R IF P = Q DISPLAY 'SAME' END-IF
        SET Q TO NULL IF Q = NULL AND P NOT = NULL DISPLAY 'NULL' END-IF
        IF ADDRESS OF L = ADDRESS OF R DISPLAY 'ALSO' END-IF
        SET P Q TO ADDRESS OF B IF P = Q AND P NOT = ADDRESS OF A DISPLAY 'B' END-IF
        SET ADDRESS OF L TO P DISPLAY L1", "AB-CDEF\nXYCDEF\nXYCDEF\nSAME\nNULL\nALSO\nB\nDE\n");
    check(&BOTH, DATA, "IF ADDRESS OF L = NULL DISPLAY 'NO' END-IF DISPLAY L1", "NO\nL is used, but it has no address");
    check(&BOTH, DATA, "SET ADDRESS OF L TO ADDRESS OF R SET ADDRESS OF L TO NULL MOVE 'A' TO L1", "L is used, but it has no address");
    check(&BOTH, DATA, "SET ADDRESS OF O TO ADDRESS OF R DISPLAY O(1:6) DISPLAY O(2:6)",
        "ABCDEF\nO goes up to byte 7, but there are only 6 bytes from the address of its record on");
}

#[test]
fn groups_and_tables_of_pointers() {
    let data = "WORKING-STORAGE SECTION.
01 G. 05 P USAGE POINTER OCCURS 3. 05 X PIC X.
01 H. 05 Q USAGE POINTER OCCURS 3. 05 Y PIC X.
01 I PIC 9 VALUE 2.
01 A PIC X(3) VALUE 'ABC'.
LINKAGE SECTION.
01 L PIC X(3).";
    check(&BOTH, data, "SET P(1) P(3) TO NULL SET P(I) TO ADDRESS OF A MOVE 'Z' TO X MOVE G TO H
        SET ADDRESS OF L TO Q(2) DISPLAY L Y IF Q(3) = NULL AND Q(2) = P(2) DISPLAY 'OK' END-IF
        IF G = H DISPLAY 'SAME' END-IF", "ABCZ\nOK\nSAME\n");
}

#[test]
fn order_and_arithmetic() {
    check(&G, DATA, "SET P TO ADDRESS OF A MOVE P TO Q SET Q UP BY 3 MOVE 2 TO N SET Q UP BY N SET Q DOWN BY 2
        IF Q = ADDRESS OF B DISPLAY 'B' END-IF IF P < Q AND Q >= P DISPLAY 'LESS' END-IF
        SET ADDRESS OF L TO Q DISPLAY L1 MOVE NULL TO P DISPLAY P
        EVALUATE Q WHEN NULL DISPLAY 'NULL' WHEN ADDRESS OF B DISPLAY 'AT B' END-EVALUATE
        IF NULL = P DISPLAY 'YES' END-IF
        SET ADDRESS OF L TO NULL SET P TO ADDRESS OF L2 DISPLAY P
        MOVE LOW-VALUES TO R SET Q DOWN BY 200 SET ADDRESS OF M TO Q DISPLAY M",
        "B\nLESS\nDE\n0x0000000000000000\nAT B\nYES\n0x0000000000000002\nM is used, but its address is not that of any storage, or of storage which is gone");
    refused(&I, DATA, "IF P < Q DISPLAY 'A' END-IF", "addresses can only be equal or not");
    refused(&I, DATA, "SET P UP BY 1", "cannot go up or down");
    refused(&I, DATA, "MOVE P TO Q", "");
    refused(&BOTH, DATA, "MOVE P TO N", "");
    refused(&BOTH, DATA, "MOVE 0 TO P", "");
    refused(&BOTH, DATA, "ADD 1 TO P", "");
    refused(&BOTH, DATA, "IF P = N DISPLAY 'A' END-IF", "");
    refused(&BOTH, DATA, "IF NULL = NULL DISPLAY 'A' END-IF", "");
    check(&I, DATA, "DISPLAY Q", "0000000000\n");
}

#[test]
fn addresses_which_cannot_be_set() {
    refused(&BOTH, DATA, "SET ADDRESS OF R TO P", "the address of R cannot be set");
    refused(&BOTH, DATA, "SET ADDRESS OF L1 TO P", "the address of L1 cannot be set");
    refused(&BOTH, DATA, "SET P TO 5", "");
    refused(&BOTH, DATA, "SET N TO ADDRESS OF A", "");
    refused(&BOTH, DATA, "STRING P DELIMITED BY SIZE INTO R", "");
}

#[test]
fn initialize() {
    let data = "WORKING-STORAGE SECTION.
01 G. 05 P USAGE POINTER. 05 X PIC X VALUE 'A'.";
    let statements = "SET P TO ADDRESS OF G INITIALIZE G IF P = NULL DISPLAY 'NULL' X ELSE DISPLAY 'KEPT' X END-IF";
    check(&G, data, statements, "NULL \n");
    check(&I, data, statements, "KEPT \n");
    check(&G, data, "SET P TO ADDRESS OF G INITIALIZE P IF P = NULL DISPLAY 'NULL' END-IF", "NULL\n");
    refused(&I, data, "INITIALIZE P", "which is a pointer");
    let data = "WORKING-STORAGE SECTION.
01 G. 05 P USAGE POINTER. 05 X PIC X VALUE 'A'.
01 H. 05 P USAGE POINTER. 05 X PIC X VALUE 'B'.";
    let statements = "SET P OF G TO ADDRESS OF G SET P OF H TO NULL MOVE CORRESPONDING G TO H
        IF P OF H = NULL DISPLAY 'NULL' X OF H ELSE DISPLAY 'SET' X OF H END-IF";
    check(&G, data, statements, "SETA\n");
    check(&I, data, statements, "NULLA\n");
}

/// The callee can change the special register of IBM, but for cobc it gets a copy.
#[test]
fn parameters() {
    let data = "WORKING-STORAGE SECTION.
01 P USAGE POINTER.
01 R PIC X(4) VALUE 'ABCD'.
LINKAGE SECTION.
01 L PIC X(4).";
    let sub = |header: &str, statements: &str| {
        program("S", "WORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE 'WXYZ'.\nLINKAGE SECTION.\n01 Q USAGE POINTER.\n01 K PIC X(4).", header, &format!("{statements}\nGOBACK.\nEND PROGRAM S."))
    };
    let main = |statements: &str, s: &str| format!("{}END PROGRAM T.\n{s}", program("T", data, "", &format!("{statements}\nSTOP RUN.")));
    let get = sub(" USING Q", "SET Q TO ADDRESS OF W");
    check_all(&BOTH, &main("CALL 'S' USING P SET ADDRESS OF L TO P DISPLAY L MOVE 'ZZ' TO L CALL 'S' USING P DISPLAY L", &get), "WXYZ\nZZ  \n");
    check_all(&BOTH, &main("SET P TO NULL CALL 'S' USING BY CONTENT P IF P = NULL DISPLAY 'NULL' END-IF", &get), "NULL\n");
    let text = main("SET ADDRESS OF L TO ADDRESS OF R CALL 'S' USING BY REFERENCE ADDRESS OF L DISPLAY L", &get);
    check_all(&G, &text, "ABCD\n");
    check_all(&I, &text, "WXYZ\n");
    let show = sub(" USING BY VALUE Q", "SET ADDRESS OF K TO Q DISPLAY K SET Q TO NULL");
    check_all(&BOTH, &main("SET P TO ADDRESS OF R CALL 'S' USING BY VALUE P IF P = ADDRESS OF R DISPLAY 'KEPT' END-IF", &show), "ABCD\nKEPT\n");
    check_all(&I, &main("CALL 'S' USING BY VALUE ADDRESS OF R", &show), "ABCD\n");
    assert!(lowered(&main("CALL 'S' USING BY VALUE ADDRESS OF R", &show), Dialect::GnuCobol).unwrap_err().contains("cobc passes something else"));
}

/// The address of a parameter can be set, until the next call.
#[test]
fn address_of_parameters() {
    let main = program("T", "WORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE 'ABCD'.", "", "CALL 'S' USING R CALL 'S' USING R DISPLAY R STOP RUN.\nEND PROGRAM T.");
    let sub = program("S", "WORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE 'WXYZ'.\nLINKAGE SECTION.\n01 K PIC X(4).\n01 O PIC X(4).", " USING K",
        "DISPLAY K IF ADDRESS OF O = NULL SET ADDRESS OF O TO ADDRESS OF W END-IF MOVE 'N' TO O
         SET ADDRESS OF K TO ADDRESS OF W MOVE 'ZZ' TO K DISPLAY O GOBACK.\nEND PROGRAM S.");
    check_all(&BOTH, &format!("{main}{sub}"), "ABCD\nZZ  \nABCD\nZZ  \nABCD\n");
    // What is not there is NULL.
    let main = program("T", "WORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE 'ABCD'.", "", "CALL 'S' USING OMITTED CALL 'S' USING R STOP RUN.\nEND PROGRAM T.");
    let sub = program("S", "LINKAGE SECTION.\n01 K PIC X(4).", " USING K", "IF ADDRESS OF K = NULL DISPLAY 'NONE' ELSE DISPLAY K END-IF GOBACK.\nEND PROGRAM S.");
    check_all(&BOTH, &format!("{main}{sub}"), "NONE\nABCD\n");
}

/// NULL as an argument of CALL, as in `CALL "SQLROWIDGET" USING NULL rowid` (Pro*COBOL
/// Programmer's Guide 10.2, 4-27). cobc 3.2 passes a null address for it BY REFERENCE, BY CONTENT
/// and without either, as for OMITTED (measured with -std=default, mf, ibm, mvs, gcos, cobol2002,
/// cobol2014, bs2000 and rm), and makes C which does not compile of NULL BY VALUE; with
/// -std=cobol85 it refuses NULL, which COBOL 85 does not have (ANSI X3.23-1985, 4.2.2.2.3, IV-10):
/// the rules GC+COBOL85 and ISO1985. IBM allows no NULL there (Enterprise COBOL 6.4 Language
/// Reference, CALL statement: literal-2 "except ALL literal or NULL/NULLS", literal-3); nor Micro
/// Focus, whose literal-3, literal-4 and literal-5 "cannot be figurative constants" (HRLHLHPDF804),
/// NULL being one (HRLHLHCLANU014F004); nor NetCOBOL, whose BY CONTENT takes only nonnumeric
/// literals (NetCOBOL 12.2 Language Reference, 6.4.6). Hitachi takes NULL only BY VALUE
/// (`constants_of_hitachi_call_25_4_5`). RM/COBOL allows
/// it (Language Reference Manual, second edition, p. 26), BY CONTENT as a pointer of 24 bytes
/// whose fields are not told (pp. 145, 282), so it is not supported.
#[test]
fn null_as_an_argument_of_call() {
    let sub = program("S", "LINKAGE SECTION.\n01 K PIC X(4).\n01 L PIC X(4).", " USING K L", "IF ADDRESS OF K = NULL DISPLAY 'NONE ' L ELSE DISPLAY K END-IF GOBACK.\nEND PROGRAM S.");
    let main = |using: &str| program("T", "WORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE 'ABCD'.", "", &format!("CALL 'S' USING {using} STOP RUN.\nEND PROGRAM T."));
    for using in ["NULL R", "NULLS R", "BY REFERENCE NULL R", "BY CONTENT NULL BY REFERENCE R"] {
        check_all(&G, &format!("{}{sub}", main(using)), "NONE ABCD\n");
    }
    let cobc = lowered(&format!("{}{sub}", main("BY VALUE NULL BY REFERENCE R")), Dialect::GnuCobol).unwrap_err();
    assert!(cobc.contains("not supported: NULL BY VALUE as an argument of CALL, as cobc 3.2 makes C of it which does not compile"), "{cobc}");
    // GC+COBOL85 does not tell all that executing needs (cobaltite-rules tests/files.rs,
    // other_standards_of_cobc): its rule on NULL, with those of GC for the rest.
    let of_cobol85 = Rules::load(&["GC".into(), "GC+COBOL85".into()], std::path::Path::new("")).unwrap().null_arguments;
    assert_eq!(of_cobol85, Some(cobaltite_rules::NullArguments::Refused));
    let cobol85 = std::sync::Arc::new(Rules { null_arguments: of_cobol85, ..(*Rules::of(Dialect::GnuCobol)).clone() });
    for using in ["NULL R", "BY CONTENT NULL BY REFERENCE R", "BY VALUE NULL BY REFERENCE R"] {
        let source = format!("{}{sub}", main(using));
        let refused = |dialect: Dialect, rules: std::sync::Arc<Rules>, expected: &str| {
            let text = lowered_in(&source, dialect, rules).unwrap_err();
            assert!(text.contains(expected), "{dialect:?}: {text}");
        };
        let cobol_85 = "NULL cannot be an argument of CALL here: COBOL 85 has no figurative constant NULL (ANSI X3.23-1985, IV-10), and cobc 3.2 -std=cobol85 refuses it";
        refused(Dialect::GnuCobol, cobol85.clone(), cobol_85);
        refused(Dialect::Iso1985, Rules::of(Dialect::Iso1985), cobol_85);
        refused(Dialect::Ibm, Rules::of(Dialect::Ibm), "NULL cannot be an argument of CALL: the literal BY CONTENT cannot be NULL, the one BY VALUE is numeric, ZERO or one character, and BY REFERENCE takes none (Enterprise COBOL 6.4 Language Reference, CALL statement)");
        refused(Dialect::MicroFocus, Rules::of(Dialect::MicroFocus), "NULL cannot be an argument of CALL, as the literals of BY REFERENCE, BY CONTENT and BY VALUE cannot be figurative constants (HRLHLHPDF804, HRLHLHCLANU014F004)");
        // These rules do not tell all that executing needs: their syntax and rule on NULL, with
        // those of GC for the rest.
        let like = |d: Dialect| {
            let of = Rules::of(d);
            std::sync::Arc::new(Rules { syntax: of.syntax.clone(), null_arguments: of.null_arguments, ..(*Rules::of(Dialect::GnuCobol)).clone() })
        };
        for fujitsu in [Dialect::Fujitsu, Dialect::Fujitsu64] {
            refused(Dialect::GnuCobol, like(fujitsu), "NULL cannot be an argument of CALL: BY CONTENT takes only nonnumeric, hexadecimal and national literals, and BY REFERENCE and BY VALUE only identifiers (NetCOBOL 12.2 Language Reference, 6.4.6)");
        }
        refused(Dialect::GnuCobol, like(Dialect::Rm), "not supported: NULL as an argument of CALL, which RM/COBOL passes BY CONTENT as a pointer (Language Reference Manual, second edition, pp. 26, 282)");
        // Rules without calls.null-arguments, as those of a file of `--rules` can be.
        let unknown = std::sync::Arc::new(Rules { null_arguments: None, ..(*Rules::of(Dialect::GnuCobol)).clone() });
        refused(Dialect::GnuCobol, unknown, "not supported: NULL as an argument of CALL, as these rules have no calls.null-arguments");
    }
}

/// Hitachi COBOL2002: constants BY CONTENT and BY VALUE, none BY REFERENCE (言語 拡張仕様編 of
/// 04-70, 25.4.5, p. 502, syntax rule 1). BY CONTENT the program which is called gets an
/// alphanumeric constant as an item of its length, a numeric one and ZERO as a binary item of 4
/// bytes, a floating-point one as COMP-2 (general rule 3). NULL is a constant only BY VALUE (25.4.5,
/// syntax rule 1; 25.1.4, general rule 1 (e)), a pointer of 4 bytes on AIX(32) and Linux(x86) and
/// of 8 on AIX(64) and Linux(x64) (使用の手引 手引編 3021-3-602-50, 17.1.3 (2), p. 345, whose
/// table 17-1 lets index data, address data and pointer items receive it). Hitachi's rules have no
/// names for programs (`run.program-names`, `run.finding-programs`), so CALL is refused by name; these
/// use the run rules of Micro Focus, and of IBM for BY VALUE, with those of Hitachi on CALL and its addresses.
#[test]
fn constants_of_hitachi_call_25_4_5() {
    let like = |base: Dialect, hitachi: Dialect| {
        let of = Rules::of(hitachi);
        let mut rules = (*Rules::of(base)).clone();
        rules.syntax = of.syntax.clone();
        rules.numeric_arguments = of.numeric_arguments;
        rules.null_arguments = of.null_arguments;
        rules.storage.address = of.storage.address;
        std::sync::Arc::new(rules)
    };
    let sub = program("S", "WORKING-STORAGE SECTION.\n01 E PIC -(9)9.\n01 D PIC -(4)9.99.\nLINKAGE SECTION.\n01 K PIC S9(9) COMP.\n01 F COMP-2.\n01 X PIC X(3).", " USING K F X", "MOVE K TO E MOVE F TO D DISPLAY E D X GOBACK.\nEND PROGRAM S.");
    let main = |statements: &str| format!("{}END PROGRAM T.\n{sub}", program("T", "WORKING-STORAGE SECTION.\n01 R PIC X(4) VALUE 'ABCD'.", "", &format!("{statements}\nSTOP RUN.")));
    let calls = main("CALL 'S' USING BY CONTENT 123 1.5E1 'ABC' CALL 'S' USING BY CONTENT -7 -2.5E-1 'XYZ' CALL 'S' USING BY CONTENT ZERO 0.0E0 X'414243'");
    for hitachi in [Dialect::Hitachi, Dialect::Hitachi64] {
        // The rules of Hitachi themselves do not give the names of programs.
        let whole = lowered(&calls, hitachi).unwrap_err();
        assert!(whole.contains("run.program-names") && whole.contains("calls of Hitachi programs are not done yet"), "{whole}");
        let rules = like(Dialect::MicroFocus, hitachi);
        let mut out = Vec::new();
        let programs = lowered_in(&calls, Dialect::MicroFocus, rules.clone()).unwrap_or_else(|e| panic!("{hitachi:?}: {e}"));
        let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
        run_in(&programs, world).unwrap_or_else(|e| panic!("{hitachi:?}: {e}"));
        assert_eq!(String::from_utf8(out).unwrap(), "       123   15.00ABC\n        -7   -0.25XYZ\n         0    0.00ABC\n", "{hitachi:?}");
        let refused = |statements: &str, rules: std::sync::Arc<Rules>, base: Dialect, expected: &str| {
            let text = lowered_in(&main(statements), base, rules).unwrap_err();
            assert!(text.contains(expected), "{hitachi:?}: {statements}: {text}");
        };
        let rule_1 = "(COBOL2002 言語 拡張仕様編 25.4.5, syntax rule 1)";
        refused("CALL 'S' USING 123 BY CONTENT 1.5E1 'ABC'", rules.clone(), Dialect::MicroFocus, &format!("123 cannot be an argument of CALL, as COBOL2002 takes no constant BY REFERENCE {rule_1}"));
        refused("CALL 'S' USING BY CONTENT 1.5 1.5E1 'ABC'", rules.clone(), Dialect::MicroFocus, &format!("1.5 cannot be an argument of CALL, as a numeric constant there is an integer of up to 9 digits without a decimal point, or floating-point {rule_1}"));
        let null = "NULL cannot be an argument of CALL other than BY VALUE: BY REFERENCE takes no constant, and NULL is a constant only BY VALUE (COBOL2002 言語 拡張仕様編 of 04-70, 25.4.5, syntax rule 1; 25.1.4, general rule 1 (e))";
        for using in ["NULL R", "BY REFERENCE NULL R", "BY CONTENT NULL BY REFERENCE R"] {
            refused(&format!("CALL 'S' USING {using}"), rules.clone(), Dialect::MicroFocus, null);
        }
        // NULL BY VALUE: a pointer of the length of addresses.
        let by_value = program("S", "LINKAGE SECTION.\n01 Q USAGE POINTER.", " USING BY VALUE Q", "IF Q = NULL DISPLAY 'NULL' END-IF GOBACK.\nEND PROGRAM S.");
        let null_by_value = format!("{}END PROGRAM T.\n{by_value}", program("T", "", "", "CALL 'S' USING BY VALUE NULL STOP RUN."));
        let ibm = like(Dialect::Ibm, hitachi);
        let mut out = Vec::new();
        let programs = lowered_in(&null_by_value, Dialect::Ibm, ibm.clone()).unwrap_or_else(|e| panic!("{hitachi:?}: {e}"));
        let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
        run_in(&programs, world).unwrap_or_else(|e| panic!("{hitachi:?}: {e}"));
        assert_eq!(String::from_utf8(out).unwrap(), "NULL\n", "{hitachi:?}");
        let mut unknown = (*ibm).clone();
        unknown.storage.address = None;
        let text = lowered_in(&null_by_value, Dialect::Ibm, std::sync::Arc::new(unknown)).unwrap_err();
        assert!(text.contains("not supported: NULL BY VALUE, as the length of addresses is not known, and COBOL2002 passes it as a pointer of 4 bytes on AIX(32) and Linux(x86) and of 8 on AIX(64) and Linux(x64), and names no other (使用の手引 手引編 3021-3-602-50, 17.1.3 (2), p. 345)"), "{hitachi:?}: {text}");
        // Addresses of another length, as a file of `--rules` can give: 17.1.3 (2) names none.
        let mut other = (*ibm).clone();
        other.storage.address = Some(2);
        let text = lowered_in(&null_by_value, Dialect::Ibm, std::sync::Arc::new(other)).unwrap_err();
        assert!(text.contains("not supported: NULL BY VALUE with addresses of 2 bytes, as COBOL2002 passes it as a pointer of 4 bytes on AIX(32) and Linux(x86) and of 8 on AIX(64) and Linux(x64), and names no other (使用の手引 手引編 3021-3-602-50, 17.1.3 (2), p. 345)"), "{hitachi:?}: {text}");
        // Rules which extend those of Hitachi with calls.null-arguments = "refused" still name
        // 25.4.5, not COBOL 85.
        let mut refusing = (*ibm).clone();
        refusing.null_arguments = Some(cobaltite_rules::NullArguments::Refused);
        let refusing = std::sync::Arc::new(refusing);
        let text = lowered_in(&null_by_value, Dialect::Ibm, refusing.clone()).unwrap_err();
        assert!(text.contains("not supported: NULL BY VALUE, which COBOL2002 takes (言語 拡張仕様編 of 04-70, 25.4.5, syntax rule 1; 25.1.4, general rule 1 (e)), as these rules have calls.null-arguments = \"refused\""), "{hitachi:?}: {text}");
        refused("CALL 'S' USING BY CONTENT NULL BY REFERENCE R", refusing, Dialect::Ibm, null);
    }
    // Without a rule for BY VALUE, NULL BY VALUE is not executed.
    let mut no_by_value = (*like(Dialect::Ibm, Dialect::Hitachi)).clone();
    no_by_value.run.by_value = None;
    let source = format!("{}END PROGRAM T.\n{}", program("T", "", "", "CALL 'S' USING BY VALUE NULL STOP RUN."), program("S", "", "", "GOBACK.\nEND PROGRAM S."));
    let text = lowered_in(&source, Dialect::Ibm, std::sync::Arc::new(no_by_value)).unwrap_err();
    assert!(text.contains("there is no rule for run.by-value"), "{text}");
}

/// What has no address is passed as nothing by cobc.
#[test]
fn arguments_without_address() {
    let main = program("T", "LINKAGE SECTION.\n01 L PIC X(4).", "", "SET ADDRESS OF L TO NULL CALL 'S' USING L STOP RUN.\nEND PROGRAM T.");
    let sub = program("S", "LINKAGE SECTION.\n01 K PIC X(4).", " USING K", "IF ADDRESS OF K = NULL DISPLAY 'NONE' END-IF GOBACK.\nEND PROGRAM S.");
    check_all(&G, &format!("{main}{sub}"), "NONE\n");
    check_all(&I, &format!("{main}{sub}"), "L is used, but it has no address");
}

#[test]
fn storage_which_is_gone() {
    let main = |statements: &str| program("T", "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).", "", &format!("{statements} SET ADDRESS OF L TO P DISPLAY L STOP RUN.\nEND PROGRAM T."));
    let gone = "L is used, but its address is not that of any storage, or of storage which is gone";
    let sub = |section: &str| program("S", &format!("{section} SECTION.\n01 W PIC X(4) VALUE 'WXYZ'.\nLINKAGE SECTION.\n01 Q USAGE POINTER."), " USING Q", "SET Q TO ADDRESS OF W GOBACK.\nEND PROGRAM S.");
    check_all(&BOTH, &(main("CALL 'S' USING P") + &sub("WORKING-STORAGE")), "WXYZ\n");
    check_all(&G, &(main("CALL 'S' USING P CANCEL 'S'") + &sub("WORKING-STORAGE")), gone);
    // For IBM with NODYNAM CANCEL does nothing to a program which a CALL with a literal made a
    // part of the one which calls it.
    check_all(&I, &(main("CALL 'S' USING P CANCEL 'S'") + &sub("WORKING-STORAGE")), "WXYZ\n");
    check_all(&BOTH, &(main("CALL 'S' USING P") + &sub("LOCAL-STORAGE")), gone);
}

#[test]
fn global_linkage_items() {
    let main = "IDENTIFICATION DIVISION. PROGRAM-ID. T. DATA DIVISION. WORKING-STORAGE SECTION.
        01 R PIC X(4) VALUE 'ABCD'. LINKAGE SECTION. 01 L GLOBAL PIC X(4).
        PROCEDURE DIVISION. CALL 'S' USING R DISPLAY L STOP RUN.
        IDENTIFICATION DIVISION. PROGRAM-ID. S. DATA DIVISION. LINKAGE SECTION. 01 K PIC X(4).
        PROCEDURE DIVISION USING K. SET ADDRESS OF L TO ADDRESS OF K MOVE 'XY' TO L GOBACK.
        END PROGRAM S. END PROGRAM T.";
    check_all(&I, main, "XY  \n");
    assert!(lowered(main, Dialect::GnuCobol).unwrap_err().contains("in another program, as cobc cannot compile it"));
}

const BASED: &str = "WORKING-STORAGE SECTION.
01 P USAGE POINTER.
01 Q USAGE POINTER.
01 N PIC 9(9) VALUE 5.
01 D PIC 9V9 VALUE 4.5.
01 B BASED. 05 B1 PIC X(3) VALUE 'ABC'. 05 B2 PIC 9(3). 05 FILLER PIC X(2). 05 B3 PIC 9(4) COMP VALUE 7.
LINKAGE SECTION.
01 L PIC X(5).
01 K PIC X(20).";

const LINKED: &str = "WORKING-STORAGE SECTION.
01 P USAGE POINTER.
01 Q USAGE POINTER.
01 N PIC S9(9) VALUE 5.
01 D PIC 9V9 VALUE 4.5.
LINKAGE SECTION.
01 B. 05 B1 PIC X(3) VALUE 'ABC'. 05 B2 PIC 9(3). 05 FILLER PIC X(2). 05 B3 PIC 9(4) COMP VALUE 7.
01 L PIC X(5).
01 K PIC X(20).";

#[test]
fn allocate_and_free() {
    let statements = "ALLOCATE B INITIALIZED RETURNING P DISPLAY B1 '/' B2 '/' B3 IF P = ADDRESS OF B DISPLAY 'P' END-IF
        MOVE 'XYZ' TO B1 ALLOCATE B INITIALIZED SET ADDRESS OF L TO P DISPLAY L(1:3) B1
        FREE P IF P = NULL AND ADDRESS OF L NOT = NULL DISPLAY 'FREE' END-IF DISPLAY L";
    let wrong = "L is used, but its address is not that of any storage, or of storage which is gone";
    check(&G, BASED, statements, &format!("ABC/000/0007\nP\nXYZABC\nFREE\n{wrong}"));
    check(&I, LINKED, statements, &format!("ABC/000/0007\nP\nXYZABC\nFREE\n{wrong}"));
    for (d, data) in [(G, BASED), (I, LINKED)] {
        check(&d, data, "ALLOCATE N CHARACTERS INITIALIZED RETURNING P SET ADDRESS OF L TO P
            IF L = LOW-VALUES DISPLAY 'LOW' END-IF MOVE 'ABCDE' TO L SET Q TO P ALLOCATE 5 CHARACTERS RETURNING P DISPLAY L
            IF P NOT = Q DISPLAY 'OTHER' END-IF SET ADDRESS OF K TO Q DISPLAY K", "LOW\nABCDE\nOTHER\nK goes up to byte 20, but there are only 5 bytes from the address of its record on");
        check(&d, data, "MOVE 0 TO N ALLOCATE N CHARACTERS RETURNING P IF P = NULL DISPLAY 'NULL' END-IF
            ALLOCATE 2 * 3 + 1 CHARACTERS RETURNING P IF P NOT = NULL DISPLAY 'SOME' END-IF", "NULL\nSOME\n");
        refused(&d, data, "ALLOCATE N CHARACTERS", "");
    }
    check(&I, LINKED, "ALLOCATE D CHARACTERS INITIALIZED RETURNING P SET ADDRESS OF L TO P IF L = LOW-VALUES DISPLAY 'FIVE' END-IF", "FIVE\n");
    refused(&G, BASED, "ALLOCATE D CHARACTERS RETURNING P", "a length with decimals");
    refused(&G, BASED, "ALLOCATE L", "has to be BASED");
    refused(&I, LINKED, "ALLOCATE B LOC 64 RETURNING P", "LP(64)");
    check(&I, LINKED, "ALLOCATE B LOC 24 RETURNING P IF P NOT = NULL DISPLAY 'YES' END-IF", "YES\n");
    check(&G, BASED, "ALLOCATE 5 CHARACTERS INITIALIZED TO 'AB' RETURNING P SET ADDRESS OF L TO P DISPLAY L '.'
        ALLOCATE 5 CHARACTERS INITIALIZED TO ALL 'XY' RETURNING P SET ADDRESS OF L TO P DISPLAY L '.'", "AB   .\nXYXYX.\n");
}

/// Memory which was given back is used again, but with another address.
#[test]
fn free() {
    check(&G, BASED, "FREE P SET P TO ADDRESS OF N SET Q TO P FREE P IF P = Q DISPLAY 'KEPT' END-IF
        ALLOCATE B FREE B IF ADDRESS OF B = NULL DISPLAY 'NULL' END-IF
        ALLOCATE B SET P TO ADDRESS OF B SET Q TO P FREE P FREE Q IF Q NOT = NULL DISPLAY 'TWICE' END-IF
        FREE ADDRESS OF B DISPLAY B1", "KEPT\nNULL\nTWICE\nB is used, but its address is not that of any storage, or of storage which is gone");
    check(&I, LINKED, "FREE P", "FREE for P, which does not have the address of storage from ALLOCATE");
    check(&I, LINKED, "ALLOCATE 9 CHARACTERS RETURNING P SET Q TO P FREE P FREE Q", "FREE for Q, which does not have the address of storage from ALLOCATE");
    for (d, data) in [(G, BASED), (I, LINKED)] {
        check(&d, data, "PERFORM 3000 TIMES ALLOCATE 1000000 CHARACTERS RETURNING P IF P = NULL DISPLAY 'NONE' END-IF FREE P END-PERFORM DISPLAY 'DONE'", "DONE\n");
    }
}

/// A program cannot go on with what another one has freed.
#[test]
fn freed_parameters() {
    let main = program("T", "WORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).", "",
        "ALLOCATE 4 CHARACTERS RETURNING P SET ADDRESS OF L TO P CALL 'S' USING L P STOP RUN.\nEND PROGRAM T.");
    let sub = program("S", "LINKAGE SECTION.\n01 K PIC X(4).\n01 Q USAGE POINTER.", " USING K Q", "MOVE 'A' TO K DISPLAY K FREE Q DISPLAY K GOBACK.\nEND PROGRAM S.");
    check_all(&BOTH, &(main + &sub), "A   \nK is used, but its storage is gone");
}

#[test]
fn pointers_to_programs() {
    let data = |usage: &str| format!("WORKING-STORAGE SECTION.\n01 P USAGE {usage}.\n01 Q USAGE {usage}.\n01 X PIC X(8) VALUE 'S'.\n01 D USAGE POINTER.");
    let sub = program("S", "WORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.", "", "ADD 1 TO N DISPLAY 'S' N GOBACK.\nEND PROGRAM S.");
    let main = |usage: &str, statements: &str| program("T", &data(usage), "", &format!("{statements} STOP RUN.\nEND PROGRAM T.")) + &sub;
    let all = [(G, "PROGRAM-POINTER"), (G, "PROCEDURE-POINTER"), (I, "PROCEDURE-POINTER"), (I, "FUNCTION-POINTER")];
    for (d, usage) in all {
        // For IBM with NODYNAM SET with a literal finds S in the same program object, and with
        // an item one which it loads: two copies, which the program must not mix.
        let first = if d == I { "SET P TO ENTRY X" } else { "SET P TO ENTRY 'S'" };
        check_all(&d, &main(usage, &format!("{first} CALL P SET Q TO ENTRY X CALL Q IF P = Q DISPLAY 'SAME' END-IF SET Q TO P CALL Q")), "S1\nS2\nSAME\nS3\n");
        check_all(&d, &main(usage, "SET P TO NULL IF P = NULL DISPLAY 'NULL' END-IF CALL P"), "NULL\nthe program in P is called, but it is NULL");
        let wrong = lowered(&main(usage, "SET P TO ENTRY 'S' SET D TO P"), d[0]).unwrap_err();
        assert!(wrong.contains("D can only have the address of a data item"), "{wrong}");
        assert!(lowered(&main(usage, "SET D TO ENTRY 'S'"), d[0]).is_err());
        assert!(lowered(&main(usage, "CALL D"), d[0]).is_err());
    }
    let cancelled = main("PROCEDURE-POINTER", "SET P TO ENTRY 'S' CALL P CANCEL 'S' CALL P");
    check_all(&G, &cancelled, "S1\nS1\n");
    // For IBM SET with a literal and NODYNAM finds S in the same program object, which CANCEL
    // does not touch. With an item it loads S, and CANCEL takes that away.
    check_all(&I, &cancelled, "S1\nS2\n");
    let loaded = main("PROCEDURE-POINTER", "SET P TO ENTRY X CALL P CANCEL 'S' CALL P");
    check_all(&I, &loaded, "S1\nP is called, but it does not have the address of a program, or of one which was cancelled");
    let mixed = main("PROCEDURE-POINTER", "SET P TO ENTRY 'S' CALL P SET Q TO ENTRY X");
    check_all(&I, &mixed, "S1\nnot supported: S is called with a literal, which with NODYNAM makes it a part of the program which calls it, and dynamically as well: then it is there twice");
    let unknown = main("PROCEDURE-POINTER", "SET P TO ENTRY 'NOPE' IF P = NULL DISPLAY 'NULL' END-IF");
    check_all(&G, &unknown, "NULL\n");
    check_all(&I, &unknown, "there is no program \"NOPE\"");
}

/// LENGTH OF and ADDRESS OF as the argument of LENGTH and BYTE-LENGTH have as many
/// bytes as an address: 4 with LP(32), says the Language Reference. cobc 3.2 refuses them.
#[test]
fn lengths_of_registers() {
    for call in ["LENGTH(LENGTH OF R)", "LENGTH(ADDRESS OF R)", "BYTE-LENGTH(LENGTH OF O)", "BYTE-LENGTH(ADDRESS OF L)", "LENGTH(P)"] {
        check(&I, DATA, &format!("COMPUTE N = FUNCTION {call} DISPLAY N"), "0004\n");
    }
    refused(&G, DATA, "DISPLAY FUNCTION LENGTH(ADDRESS OF R)", "ADDRESS OF R cannot be the argument of LENGTH");
}

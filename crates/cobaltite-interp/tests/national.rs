//! Items with national characters, and what is done with DBCS characters, by
//! the rules of IBM. What is expected follows its Language Reference; texts are
//! in UTF-8 instead of EBCDIC. DISPLAY UPON CONSOLE converts national
//! characters, and others leave them in UTF-16.

use cobaltite_interp::{run, run_in, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Rules};

fn source(data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    )
}

fn lowered(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with(source, dialect, (*Rules::of(dialect)).clone())
}

fn lowered_with(source: &str, dialect: Dialect, mut rules: Rules) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    let rules: std::sync::Arc<Rules> = rules.into();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.clone(), ..cobaltite_semantics::Options::of(dialect) });
    let options = cobaltite_ir::Options { utf8: true, coverage: false };
    cobaltite_ir::lower(&model, options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn outcome(source: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    match run(&lowered(source, Dialect::default()).unwrap(), &mut out, &mut Vec::new()) {
        Ok(_) => Ok(out),
        Err(Failure::Program { text, .. }) => Err(text),
        Err(e) => panic!("{e}"),
    }
}

#[track_caller]
fn check(data: &str, procedure: &str, expected: &str) {
    let out = outcome(&source(data, procedure)).unwrap();
    assert_eq!(String::from_utf8_lossy(&out), expected, "{procedure}");
}

/// Whether a condition is true.
#[track_caller]
fn holds(data: &str, before: &str, condition: &str, expected: bool) {
    let text = format!("{before} IF {condition} DISPLAY 'Y' ELSE DISPLAY 'N' END-IF.");
    check(data, &text, if expected { "Y\n" } else { "N\n" });
}

#[track_caller]
fn fails(data: &str, procedure: &str, expected: &str) {
    let text = outcome(&source(data, procedure)).unwrap_err();
    assert!(text.contains(expected), "{text}");
}

#[track_caller]
fn refused_by(dialect: Dialect, data: &str, procedure: &str, expected: &str) {
    match lowered(&source(data, procedure), dialect) {
        Ok(p) => panic!("{}", p[0]),
        Err(errors) => assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}"),
    }
}

#[track_caller]
fn refused(data: &str, procedure: &str, expected: &str) {
    refused_by(Dialect::default(), data, procedure, expected);
}

const N: &str = "01 N PIC N(4).\n01 M PIC N(2).\n01 X PIC X(4).\n01 K PIC 9(3).\n01 E PIC X(12).";

#[test]
fn moves() {
    check(N, "MOVE 'añ' TO N DISPLAY N '|' UPON CONSOLE.", "añ  |\n");
    check(N, "MOVE N'añ€' TO N MOVE N TO M DISPLAY M '|' UPON CONSOLE.", "añ|\n");
    check(N, "MOVE NX'00410042' TO N DISPLAY N '|' UPON CONSOLE.", "AB  |\n");
    check(N, "MOVE 'xy' TO X MOVE X TO N DISPLAY N '|' UPON CONSOLE.", "xy  |\n");
    check(N, "MOVE 12 TO N DISPLAY N '|' UPON CONSOLE.", "12  |\n");
    check(N, "MOVE 7 TO K MOVE K TO N DISPLAY N '|' UPON CONSOLE.", "007 |\n");
    check(N, "MOVE ALL 'ab' TO N DISPLAY N UPON CONSOLE MOVE ALL N'cd' TO N DISPLAY N UPON CONSOLE.", "abab\ncdcd\n");
    check(N, "MOVE ZERO TO N MOVE QUOTE TO M DISPLAY N M UPON CONSOLE.", "0000\"\"\n");
    check(N, "MOVE N'12' TO N MOVE N TO M MOVE M TO K DISPLAY K.", "012\n");
    // As they are in the storage.
    check(N, "MOVE 'ab' TO M DISPLAY M.", "\0a\0b\n");
    check(N, "MOVE HIGH-VALUE TO N MOVE FUNCTION HEX-OF(N) TO E DISPLAY E.", "FFFFFFFFFFFF\n");
    check("01 R PIC N(4) JUSTIFIED.", "MOVE 'ab' TO R DISPLAY R UPON CONSOLE MOVE N'abcdef' TO R DISPLAY R UPON CONSOLE.", "  ab\ncdef\n");
}

#[test]
fn values() {
    check("01 N PIC N(3) VALUE N'añ'.\n01 M PIC NN USAGE NATIONAL VALUE 'xy'.", "DISPLAY N '|' M UPON CONSOLE.", "añ |xy\n");
    check("01 N PIC N(3) VALUE SPACES.\n01 M PIC N(3) VALUE ALL N'ab'.", "DISPLAY N '|' M UPON CONSOLE.", "   |aba\n");
    refused("01 N PIC N VALUE N'ab'.", "DISPLAY N.", "");
}

#[test]
fn invalid_characters() {
    fails(N, "MOVE X'FF41' TO X MOVE X TO N.", "character");
    fails(N, "MOVE NX'D800' TO M MOVE FUNCTION DISPLAY-OF(M) TO X.", "character");
    refused(N, "MOVE X'FF' TO N.", "not valid UTF-8");
    refused(N, "MOVE NX'004' TO N.", "4 digits for each character");
}

#[test]
fn moves_which_are_not_valid() {
    refused(N, "MOVE N TO X.", "DISPLAY-OF");
    refused(N, "MOVE N'ab' TO X.", "DISPLAY-OF");
    refused(N, "MOVE 1.5 TO N.", "");
    refused("01 N PIC N.\n01 V PIC 9V9.", "MOVE V TO N.", "");
}

#[test]
fn numbers() {
    let data = "01 N PIC 9(4) USAGE NATIONAL VALUE 12.\n01 S PIC S9(3) USAGE NATIONAL SIGN LEADING SEPARATE.
        01 V PIC 9(2)V9 USAGE NATIONAL.\n01 K PIC S9(5) COMP-3.\n01 X PIC X(4).";
    check(data, "ADD 5 TO N DISPLAY N UPON CONSOLE.", "0017\n");
    check(data, "MOVE -7 TO S COMPUTE K = S * 3 DISPLAY S ' ' K UPON CONSOLE.", "-007 -00021\n");
    check(data, "COMPUTE V ROUNDED = 10 / 3 DISPLAY LENGTH OF N ' ' LENGTH OF S UPON CONSOLE.", "000000008 000000008\n");
    check(data, "MOVE N TO X DISPLAY X.", "0012\n");
    check(data, "MOVE '34' TO N DISPLAY N UPON CONSOLE.", "0034\n");
    holds(data, "", "N = 12", true);
    holds(data, "", "N IS NUMERIC", true);
    refused("01 S PIC S9 USAGE NATIONAL.", "DISPLAY S.", "has to be SEPARATE");
}

#[test]
fn edited_items() {
    let data = "01 A PIC ZZ9.99 USAGE NATIONAL.\n01 B PIC NNBN/N.\n01 C PIC 9(3) USAGE NATIONAL BLANK WHEN ZERO.\n01 K PIC 99V99.";
    check(data, "MOVE 7.5 TO A DISPLAY A '|' LENGTH OF A UPON CONSOLE.", "  7.50|000000012\n");
    check(data, "MOVE 'añcd' TO B DISPLAY B '|' UPON CONSOLE.", "añ c/d|\n");
    check(data, "MOVE ZERO TO C DISPLAY C '|' UPON CONSOLE.", "   |\n");
    check(data, "MOVE 7.5 TO A MOVE A TO K DISPLAY K.", "07.50\n");
}

#[test]
fn comparisons() {
    holds(N, "MOVE 'ab' TO N", "N = 'ab'", true);
    holds(N, "MOVE 'ab' TO N", "N = N'ab'", true);
    holds(N, "MOVE 'ab' TO N X", "N = X", true);
    holds(N, "MOVE 'ab' TO N", "N > 'b'", false);
    holds(N, "MOVE N'ñ' TO N", "N > 'z'", true);
    holds(N, "MOVE SPACES TO N", "N = SPACES", true);
    holds(N, "MOVE ZERO TO N", "N = ZERO AND N NOT = SPACE", true);
    holds(N, "MOVE 12 TO K MOVE '012' TO N", "N = K", true);
    holds(N, "MOVE 'ab' TO N", "N = LOW-VALUE OR N = HIGH-VALUE", false);
    let data = "01 N PIC N(2).\n 88 YES VALUE N'ja' 'da'.\n 88 NO VALUE 'a' THRU 'c'.";
    holds(data, "MOVE 'da' TO N", "YES AND NOT NO", true);
    holds(data, "SET YES TO TRUE", "N = 'ja'", true);
}

#[test]
fn classes() {
    holds(N, "MOVE 'ab' TO N", "N IS ALPHABETIC", true);
    holds(N, "MOVE 'a1' TO N", "N IS ALPHABETIC", false);
    holds(N, "MOVE '1234' TO N", "N IS NUMERIC", true);
    holds(N, "MOVE '12' TO N", "N IS NUMERIC", false);
    holds(N, "MOVE 'ab' TO N", "N IS ALPHABETIC-LOWER", true);
}

/// An alphanumeric group has bytes, without any conversion.
#[test]
fn groups() {
    let data = "01 G.\n 05 A PIC N(2) VALUE 'ab'.\n 05 B PIC X VALUE 'c'.\n01 H PIC X(5).\n01 N PIC N(2).\n01 E PIC X(10).";
    check(data, "MOVE G TO H DISPLAY H '|'.", "\0a\0bc|\n");
    check(data, "MOVE NX'00780079' TO N MOVE N TO G DISPLAY G '|'.", "\0x\0y |\n");
    check(data, "MOVE SPACES TO G MOVE FUNCTION HEX-OF(A) TO E DISPLAY E.", "20202020  \n");
    holds(data, "MOVE G TO H", "G = H", true);
    check(data, "INITIALIZE G DISPLAY G '|'.", "\0 \0  |\n");
    check(data, "INITIALIZE G REPLACING NATIONAL DATA BY N'xy' DISPLAY A B '|' UPON CONSOLE.", "xyc|\n");
}

#[test]
fn national_groups() {
    let data = "01 G GROUP-USAGE NATIONAL.\n 05 A PIC N(2) VALUE 'ab'.\n 05 B PIC 99 VALUE 7.\n01 N PIC N(5).\n01 P.\n 05 Q PIC X(8).\n01 E PIC X(16).\n01 K PIC 99.";
    check(data, "COMPUTE K = FUNCTION LENGTH(G) DISPLAY G '|' LENGTH OF G '|' K UPON CONSOLE.", "ab07|000000008|04\n");
    check(data, "MOVE G TO N DISPLAY N '|' UPON CONSOLE.", "ab07 |\n");
    check(data, "MOVE 'xy3' TO G DISPLAY G '|' UPON CONSOLE.", "xy3 |\n");
    check(data, "MOVE SPACES TO G DISPLAY G '|' UPON CONSOLE.", "    |\n");
    check(data, "INITIALIZE G DISPLAY G '|' UPON CONSOLE.", "  00|\n");
    holds(data, "", "G = 'ab07'", true);
    // With an alphanumeric group there is no conversion.
    check(data, "MOVE 'abcdefgh' TO P MOVE P TO G MOVE FUNCTION HEX-OF(G) TO E DISPLAY E.", "6162636465666768\n");
    check(data, "DISPLAY G(2:2) UPON CONSOLE.", "b0\n");
    refused("01 G GROUP-USAGE NATIONAL.\n 05 A PIC X.", "DISPLAY G.", "has USAGE NATIONAL with the picture X");
    refused("01 G GROUP-USAGE NATIONAL.\n 05 A PIC 9 USAGE COMP.", "DISPLAY G.", "has to be national");
}

#[test]
fn reference_modification() {
    check(N, "MOVE 'añcd' TO N DISPLAY N(2:2) UPON CONSOLE MOVE N'€' TO N(3:1) DISPLAY N UPON CONSOLE.", "ñc\nañ€d\n");
    check(N, "MOVE 'abcd' TO N MOVE 3 TO K DISPLAY N(K:) '|' UPON CONSOLE COMPUTE K = FUNCTION LENGTH(N(K:)) DISPLAY K.", "cd|\n002\n");
    fails(N, "MOVE 4 TO K DISPLAY N(K:2).", "");
}

#[test]
fn string_unstring_and_inspect() {
    let data = "01 N PIC N(6).\n01 A PIC N(3).\n01 B PIC N(3).\n01 K PIC 99 VALUE 1.\n01 X PIC X(3).";
    check(data, "MOVE SPACES TO N STRING N'añ' N'b c' DELIMITED BY SPACE N'€' DELIMITED BY SIZE INTO N POINTER K DISPLAY N '|' K UPON CONSOLE.", "añb€  |05\n");
    check(
        data,
        "MOVE 'añ,b,c' TO N UNSTRING N DELIMITED BY N',' INTO A B POINTER K DISPLAY A '|' B '|' K UPON CONSOLE.",
        "añ |b  |06\n",
    );
    check(data, "MOVE 'añaña' TO N MOVE 0 TO K INSPECT N TALLYING K FOR ALL N'ñ' REPLACING ALL N'a' BY N'€' DISPLAY N '|' K UPON CONSOLE.", "€ñ€ñ€ |02\n");
    check(data, "MOVE 'abcabc' TO N INSPECT N CONVERTING N'ab' TO N'ñx' DISPLAY N UPON CONSOLE.", "ñxcñxc\n");
    check(data, "MOVE ' ab' TO N MOVE 0 TO K INSPECT N TALLYING K FOR LEADING SPACES DISPLAY K.", "01\n");
    refused(data, "STRING X DELIMITED BY SIZE INTO N.", "national characters, or none");
    refused(data, "INSPECT N REPLACING ALL 'a' BY N'b'.", "national characters, or none");
}

#[test]
fn functions() {
    let data = "01 N PIC N(4) VALUE 'añ€'.\n01 X PIC X(8).\n01 K PIC 99.\n01 D PIC N(5) VALUE ' 1.5'.\n01 V PIC 9.9.";
    check(data, "MOVE FUNCTION DISPLAY-OF(N) TO X DISPLAY X '|'.", "añ€  |\n");
    check(data, "MOVE FUNCTION NATIONAL-OF('ñb') TO N DISPLAY N '|' UPON CONSOLE.", "ñb  |\n");
    check(data, "MOVE FUNCTION DISPLAY-OF(N, 1208) TO X DISPLAY X '|'.", "añ€  |\n");
    check(data, "COMPUTE K = FUNCTION LENGTH(N) DISPLAY K COMPUTE K = FUNCTION BYTE-LENGTH(N) DISPLAY K.", "04\n08\n");
    check(data, "DISPLAY FUNCTION UPPER-CASE(N) '|' UPON CONSOLE.", "AÑ€ |\n");
    check(data, "DISPLAY FUNCTION REVERSE(N) '|' UPON CONSOLE.", " €ña|\n");
    check(data, "COMPUTE K = FUNCTION LENGTH(FUNCTION TRIM(N)) DISPLAY FUNCTION TRIM(N) '|' K UPON CONSOLE.", "añ€|03\n");
    check(data, "DISPLAY FUNCTION MAX(N N'b') '|' FUNCTION MIN(N N'b') '|' UPON CONSOLE.", "b|añ€ |\n");
    check(data, "MOVE FUNCTION NUMVAL(D) TO V DISPLAY V.", "1.5\n");
    refused(data, "MOVE FUNCTION DISPLAY-OF(N, 1140) TO X.", "code page");
    refused(data, "MOVE FUNCTION DISPLAY-OF(X) TO X.", "needs national characters");
    refused(data, "MOVE FUNCTION NATIONAL-OF(N) TO N.", "has national or DBCS characters");
    refused(data, "DISPLAY FUNCTION MAX(N X).", "");
    refused(data, "COMPUTE K = FUNCTION ORD(N).", "");
}

#[test]
fn accept() {
    let of = |procedure: &str, mut input: &[u8]| {
        let now = || cobaltite_runtime::functions::Now {
            year: 2024, month: 2, day: 29, hour: 13, minute: 5, second: 9, hundredths: 7, offset_minutes: 60,
        };
        let mut out = Vec::new();
        let world = World {
            input: &mut input, out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(),
            debugging: false, mcs: None, described: None, terminal: None,
        };
        run_in(&lowered(&source(N, procedure), Dialect::default()).unwrap(), world).unwrap();
        String::from_utf8(out).unwrap()
    };
    assert_eq!(of("ACCEPT N FROM CONSOLE DISPLAY N '|' UPON CONSOLE.", "ñb\n".as_bytes()), "ñb  |\n");
    assert_eq!(of("ACCEPT N FROM DAY-OF-WEEK DISPLAY N '|' UPON CONSOLE.", b""), "4   |\n");
    refused(N, "ACCEPT N.", "");
}

#[test]
fn sorting() {
    let data = "01 T.\n 05 E PIC N(2) OCCURS 3 ASCENDING KEY E INDEXED BY I.";
    let sorted = "MOVE N'z' TO E(1) MOVE N'ñ' TO E(2) MOVE N'a' TO E(3) SORT E ASCENDING KEY E";
    check(data, &format!("{sorted} DISPLAY E(1) E(2) E(3) UPON CONSOLE."), "a z ñ \n");
    check(data, &format!("{sorted} SEARCH ALL E WHEN E(I) = N'z' DISPLAY 'found' END-SEARCH."), "found\n");
}

fn with_file(organization: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN 'national-{}.tmp' {organization} FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n 05 A PIC N(3).\n 05 B PIC G(2) USAGE DISPLAY-1.\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{procedure}\n",
        std::process::id()
    )
}

#[test]
fn files() {
    let text = with_file(
        "",
        "OPEN OUTPUT F MOVE SPACES TO R MOVE 'ñb' TO A WRITE R CLOSE F MOVE ZERO TO R
         OPEN INPUT F READ F END-READ DISPLAY A '|' S UPON CONSOLE CLOSE F DELETE FILE F.",
    );
    // There is no DELETE FILE of IBM.
    let text = text.replace(" DELETE FILE F", "");
    let out = outcome(&text);
    let _ = std::fs::remove_file(format!("national-{}.tmp", std::process::id()));
    assert_eq!(String::from_utf8(out.unwrap()).unwrap(), "ñb |00\n");
    let errors = lowered(&with_file("ORGANIZATION LINE SEQUENTIAL", "OPEN INPUT F."), Dialect::default());
    assert!(errors.unwrap_err().iter().any(|e| e.contains("LINE SEQUENTIAL")));
}

#[test]
fn calls() {
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC N(3) VALUE 'ab'.\n\
        PROCEDURE DIVISION.\nCALL N'SUB' USING N. CALL 'SUB' USING BY CONTENT N'xyz'. DISPLAY N UPON CONSOLE. STOP RUN.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC N(3).\n\
        PROCEDURE DIVISION USING P.\nDISPLAY P '|' UPON CONSOLE. MOVE N'ñ' TO P(2:1).\nEND PROGRAM SUB.\nEND PROGRAM T.\n";
    assert_eq!(String::from_utf8(outcome(text).unwrap()).unwrap(), "ab |\nxyz|\nañ \n");
}

/// One national character can be BY VALUE, also as a part of an item or as a literal.
#[test]
fn by_value() {
    let call = |data: &str, argument: &str, parameter: &str| {
        outcome(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
             PROCEDURE DIVISION.\nCALL 'SUB' USING BY VALUE {argument}. DISPLAY N UPON CONSOLE. STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P {parameter}.\n\
             PROCEDURE DIVISION USING BY VALUE P.\nDISPLAY P UPON CONSOLE. MOVE N'q' TO P.\nEND PROGRAM SUB.\nEND PROGRAM T.\n"
        ))
        .map(|out| String::from_utf8(out).unwrap())
    };
    assert_eq!(call("01 N PIC N VALUE N'ñ'.", "N", "PIC N").unwrap(), "ñ\nñ\n");
    assert_eq!(call("01 N PIC N(3) VALUE N'añb'.", "N(2:1)", "PIC N").unwrap(), "ñ\nañb\n");
    assert_eq!(call("01 N PIC N VALUE N'a'.", "N'é'", "PIC N").unwrap(), "é\na\n");
    let error = call("01 N PIC N VALUE N'a'.", "'x'", "PIC N").unwrap_err();
    assert!(error.contains("is not described as the parameter P"), "{error}");
}

/// Two characters or a group cannot.
#[test]
fn not_by_value() {
    let refused = |data: &str, argument: &str| {
        let errors = lowered(&source(data, &format!("CALL 'SUB' USING BY VALUE {argument}. STOP RUN.")), Dialect::default()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("cannot be passed BY VALUE")), "{errors:?}");
    };
    refused("01 N PIC N(2).", "N");
    refused("01 N PIC N(3).", "N(1:2)");
    refused("01 N GROUP-USAGE NATIONAL. 02 M PIC N.", "N");
}

/// Their code page is not known: only what does not need it.
#[test]
fn dbcs() {
    let data = "01 G PIC G(2) USAGE DISPLAY-1.\n01 N PIC N(3) USAGE DISPLAY-1.\n01 R REDEFINES N PIC X(6).\n01 H.\n 05 I PIC G(2) USAGE DISPLAY-1.\n01 X PIC X(4).";
    check(data, "MOVE 'abcdef' TO R MOVE N TO G MOVE G TO I DISPLAY H ' ' LENGTH OF G ' ' LENGTH OF N.", "abcd 000000004 000000006\n");
    check(data, "MOVE 'abcdef' TO R MOVE N(2:2) TO G MOVE G TO I DISPLAY H.", "cdef\n");
    holds(data, "MOVE 'abcd' TO H MOVE I TO G", "G = I", true);
    refused(data, "MOVE G TO N.", "");
    refused(data, "MOVE SPACES TO G.", "");
    refused(data, "MOVE G TO X.", "");
    refused(data, "MOVE GX'4142' TO G.", "");
    refused(data, "DISPLAY G.", "");
    holds(data, "MOVE 'abcd' TO H MOVE 'abcdef' TO R", "I = N(1:2)", true);
    refused(data, "IF G = N DISPLAY 'Y'.", "different lengths");
    refused("01 G PIC G(2) USAGE DISPLAY-1 VALUE SPACES.", "DISPLAY 'a'.", "");
}

#[test]
fn others_are_refused() {
    refused_by(Dialect::GnuCobol, "01 N PIC N(2).", "MOVE SPACES TO N.", "cobc 3.2 has not finished them");
    refused_by(Dialect::GnuCobol, "01 X PIC X(4).", "DISPLAY N'ab'.", "national literals");
    refused_by(Dialect::MicroFocus, "01 N PIC N(2) USAGE NATIONAL.", "MOVE SPACES TO N.", "only for IBM");
    refused_by(Dialect::MicroFocus, "01 N PIC N(2).", "MOVE SPACES TO N.", "the rules do not tell the platform");
}

/// `PIC U` and `U"..."` of IBM are in UTF-8, CCSID 1208 (Enterprise COBOL 6.4 Language Reference, pp. 7-8), but the
/// runtime has none of their forms: PIC U(n), 4 bytes a character (p. 176), BYTE-LENGTH (p. 207), DYNAMIC LENGTH
/// (p. 195). Dialects other than IBM and Micro Focus have no such items: among the manuals only Enterprise COBOL 6.4 and
/// Micro Focus from 6.0 (HRLHLHPDF40G) have them.
#[test]
fn utf8_items_are_refused_with_the_reason() {
    for expected in ["USAGE UTF-8", "CCSID 1208", "pp. 7-8", "p. 176", "p. 207", "p. 195", "not executed yet"] {
        refused("01 U PIC U(4).", "DISPLAY 'a'.", expected);
        refused(N, "MOVE U'ab' TO X.", expected);
    }
    for expected in ["only those of IBM Enterprise COBOL 6.4", "Micro Focus from Visual COBOL and Enterprise Developer 6.0", "HRLHLHPDF40G"] {
        refused_by(Dialect::GnuCobol, "01 X PIC X(4).", "MOVE U'ab' TO X.", expected);
    }
}

/// [MF] Micro Focus has `PIC U` (class UTF-8) from Visual COBOL and Enterprise Developer 6.0, level MF"21" (What's New
/// of 6.0, GUID-60E2DD1E; PICTURE, HRLHLHPDF40G; levels of the directive MF, HRCDRHCDIR4E), and `DISPLAY-PICU` from 8.0,
/// level 22 (GUID-44E3F22D, GUID-D7ABC936). From level 21, and at the last level (`MF` alone), they are refused with the
/// rules of their pages, which the runtime does not have yet: 4 bytes a character, x'20' padding, cut on a character
/// boundary (UTF-8 data, GUID-ED574236), BYTE-LENGTH (HRLHLHPDF40G), VALUE (HRLHLHPDF40R), U and UX literals
/// (GUID-03D75585), MOVE (HRLHLHPDFA02), comparison (HRLHLHPDF60C), GROUP-USAGE UTF-8 (HRLHLHPDF40V), LENGTH
/// (HRLHLHPDF70O) and DISPLAY-PICU (GUID-D7ABC936). It is not "IBM only" (docs/evidence/micro-focus.md#mf-pic-u).
#[test]
fn micro_focus_utf8_items_from_level_21_are_refused_with_their_pages() {
    let pages = [
        "level MF\"21\"",
        "HRCDRHCDIR4E",
        "GUID-ED574236",
        "HRLHLHPDF40G",
        "HRLHLHPDF40R",
        "GUID-03D75585",
        "HRLHLHPDFA02",
        "HRLHLHPDF60C",
        "HRLHLHPDF40V",
        "HRLHLHPDF70O",
        "GUID-D7ABC936",
        "not executed yet",
    ];
    for syntax in [None, Some("MF:LEVEL-21"), Some("MF:LEVEL-22"), Some("MF:LEVEL-23")] {
        refused_in(Dialect::MicroFocus, syntax, "01 U PIC U(4).", "DISPLAY 'a'.", &["USAGE UTF-8"]);
        refused_in(Dialect::MicroFocus, syntax, "01 U PIC U(4).", "DISPLAY 'a'.", &pages);
        refused_in(Dialect::MicroFocus, syntax, "01 X PIC X(4).", "MOVE U'ab' TO X.", &pages);
        let errors = match lowered_with(&source("01 U PIC U(4).", "DISPLAY 'a'."), Dialect::MicroFocus, micro_focus(syntax)) {
            Ok(p) => panic!("{}", p[0]),
            Err(errors) => errors,
        };
        assert!(errors.iter().all(|e| !e.contains("IBM")), "{syntax:?}: {errors:?}");
    }
}

/// [MF] Below level 21 (6.0) Micro Focus has no `PIC U` and no UTF-8 literals (PICTURE, HRLHLHPDF40G, not in the
/// Language References of 3.0 to 5.0; HRCDRHCDIR4E): they are refused as not in that version, also at level 18 of
/// COBOL Server 2.3J, which has only the U functions on alphanumeric text (GUID-B1074B5A).
#[test]
fn micro_focus_utf8_items_below_level_21_are_refused_as_not_in_the_version() {
    for (syntax, level) in [("MF:LEVEL-18", "level 18"), ("MF:LEVEL-20", "level 20")] {
        let expected = ["from Visual COBOL and Enterprise Developer 6.0", "HRLHLHPDF40G", "HRCDRHCDIR4E", level];
        refused_in(Dialect::MicroFocus, Some(syntax), "01 U PIC U(4).", "DISPLAY 'a'.", &expected);
        refused_in(Dialect::MicroFocus, Some(syntax), "01 X PIC X(4).", "MOVE U'ab' TO X.", &expected);
    }
}

/// The rules of Micro Focus with the syntax `syntax`, if given, and GnuCOBOL's rules for executing programs where
/// they have none, as for [`refused_in`].
fn micro_focus(syntax: Option<&str>) -> Rules {
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.run = rules.run.or(&Rules::of(Dialect::GnuCobol).run);
    if let Some(syntax) = syntax {
        rules.syntax = Some(syntax.into());
    }
    rules
}

/// The rules of `dialect` with the syntax `syntax`, if given, and GnuCOBOL's rules for executing programs where they
/// have none, so that the program comes to its national items: otherwise those of NetCOBOL, COBOL2002 and RM/COBOL are
/// refused as a whole (FUJITSU-run.toml, HITACHI-run.toml, RM-run.toml).
#[track_caller]
fn refused_in(dialect: Dialect, syntax: Option<&str>, data: &str, procedure: &str, expected: &[&str]) {
    let mut rules = (*Rules::of(dialect)).clone();
    rules.run = rules.run.or(&Rules::of(Dialect::GnuCobol).run);
    if let Some(syntax) = syntax {
        rules.syntax = Some(syntax.into());
    }
    let errors = match lowered_with(&source(data, procedure), dialect, rules) {
        Ok(p) => panic!("{}", p[0]),
        Err(errors) => errors,
    };
    for e in expected {
        assert!(errors.iter().any(|t| t.contains(e)), "{e}: {errors:?}");
    }
}

const ITEM: &str = "01 N PIC N(2) USAGE NATIONAL.";
const LITERAL: (&str, &str) = ("01 X PIC X(4).", "DISPLAY N'ab'.");

/// NetCOBOL: the clause ENCODING (Language Reference 12.2, 5.4.4, pp. 159-160), else the compiler option ENCODE,
/// Shift_JIS by default on Windows (User's Guide V13.0 Windows, 6.2.3, p. 67), UTF-16LE on Linux(64) (User's Guide
/// V12.2 Linux(64), 6.2.3, p. 60). Neither ENCODE nor the platform is in the rules.
#[test]
fn netcobol_national_items_need_encode() {
    for dialect in [Dialect::Fujitsu, Dialect::Fujitsu64] {
        refused_in(dialect, None, ITEM, "MOVE SPACES TO N.", &["NetCOBOL", "ENCODING", "ENCODE", "pp. 159-160", "p. 67", "p. 60"]);
        refused_in(dialect, None, "01 N PIC N(2).", "MOVE SPACES TO N.", &["ENCODE"]);
        refused_in(dialect, None, LITERAL.0, LITERAL.1, &["national literals", "ENCODE"]);
    }
}

/// COBOL2002: Shift_JIS, or UTF-16 with -UniObjGen (言語 拡張仕様編 04-70, 1.2, p. 30; 使用の手引 手引編
/// 3021-3-602-50, 27.1.1, pp. 621-627); without it only the example of 24.3.5 (pp. 467-468) tells the space.
#[test]
fn cobol2002_national_items_need_uniobjgen() {
    for dialect in [Dialect::Hitachi, Dialect::Hitachi64] {
        refused_in(dialect, None, ITEM, "MOVE SPACES TO N.", &["COBOL2002", "-UniObjGen", "-UniEndian", "p. 30", "pp. 621-627", "pp. 467-468"]);
        refused_in(dialect, None, LITERAL.0, LITERAL.1, &["national literals", "-UniObjGen"]);
    }
}

/// ILE COBOL: UCS-2 of CCSID 13488 unless NTLCCSID, PIC N DBCS unless the PROCESS option NATIONAL, comparisons padded
/// with NX"3000" unless NTLPADCHAR (ILE COBOL Language Reference 7.3, SC09-2539-09, pp. 7-8, 10-11, 34 and 240).
/// Cobaltite has no rule file of ILE COBOL; the syntax ILE is given to those of GnuCOBOL.
#[test]
fn ile_national_items_need_its_options() {
    refused_in(Dialect::GnuCobol, Some("ILE"), ITEM, "MOVE SPACES TO N.", &["ILE COBOL", "CCSID 13488", "NTLCCSID", "NATIONAL", "NTLPADCHAR", "SC09-2539-09"]);
    refused_in(Dialect::GnuCobol, Some("ILE"), LITERAL.0, LITERAL.1, &["national literals", "NTLCCSID"]);
}

/// ACUCOBOL-GT 8.1.3 (Reference Manual p. 5-52; Appendices pp. B-10-B-11, H-44) and RM/COBOL 12 (Language Reference
/// pp. 124 and 140; User's Guide p. 374) have no national items; nor has the standard of 1985 (ANSI X3.23-1985, 5.9.4,
/// p. VI-29). The standards of 2002 on leave their encoding to the implementor (FCD 1989:2001 and CD 1.2 of 2009, 8.1.1).
#[test]
fn dialects_without_national_items_say_so() {
    let none = |dialect: Dialect, syntax: Option<&str>, expected: &[&str]| {
        refused_in(dialect, syntax, ITEM, "MOVE SPACES TO N.", expected);
        refused_in(dialect, syntax, "01 G PIC G(2) USAGE DISPLAY-1.", "MOVE SPACES TO G.", expected);
        refused_in(dialect, syntax, LITERAL.0, LITERAL.1, expected);
    };
    none(Dialect::GnuCobol, Some("ACU"), &["ACUCOBOL-GT has no national or DBCS items", "p. 5-52", "B-10", "H-44"]);
    none(Dialect::Rm, None, &["RM/COBOL 12 has no national or DBCS items", "p. 124", "p. 140", "p. 374"]);
    none(Dialect::Iso1985, None, &["the standard of 1985 has no national or DBCS items", "p. VI-29"]);
    for syntax in ["ISO:2002", "ISO:2014", "ISO"] {
        refused_in(Dialect::Iso1985, Some(syntax), ITEM, "MOVE SPACES TO N.", &["to the implementor", "8.1.1"]);
    }
}

//! CHARSET"EBCDIC" of Micro Focus (HRCDRHCDIR1T): data and literals are EBCDIC, of CCSID 37, and
//! are converted to ASCII for DISPLAY, from it for ACCEPT, and for names of programs in items
//! (prnals 8.11 of Server Express 2.0). From the manuals, not compared with a compiler.

use cobaltite_interp::{now, run_in, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    // UNIX, for the ends of the lines of line sequential files (BKFHFHORGSS005), which are not known without it.
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_semantics::Platform::Unix);
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// A program in fixed format with `$SET` of `options`, and the programs after it.
fn source(options: &str, data: &str, procedure: &str, after: &str) -> String {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    format!("      $SET {options}\n")
        + &lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n{after}"
        ))
}

/// What the programs show with this input, or how they fail.
fn shown(source: &str, input: &[u8]) -> String {
    String::from_utf8(shown_bytes(source, input)).unwrap()
}

fn shown_bytes(source: &str, input: &[u8]) -> Vec<u8> {
    let programs = lowered(source).unwrap_or_else(|e| panic!("{e:?}"));
    let mut out = Vec::new();
    let world = World { input: &mut &input[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    match run_in(&programs, world) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    out
}

#[track_caller]
fn refused(source: &str, expected: &str) {
    let errors = lowered(source).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

const EBCDIC: &str = "CHARSET\"EBCDIC\"";

/// For programs with the paths of files, which may go beyond column 72.
const VARIABLE: &str = "SOURCEFORMAT\"VARIABLE\"";

/// Literals are EBCDIC, as the bytes which a hexadecimal literal gives show; SPACE and ZERO are
/// X"40" and X"F0".
#[test]
fn literals_and_figurative_constants() {
    let data = "01 T PIC X(3) VALUE 'Ab1'.\n01 S PIC X(3).\n01 Z PIC X(2) VALUE ZERO.\n01 Q PIC X VALUE QUOTE.";
    let procedure = "    IF T = X'C182F1' DISPLAY 'LITERAL' END-IF\n    MOVE 'A' TO S\n    IF S = X'C14040' DISPLAY 'PADDED' END-IF\n\
                     \x20   IF Z = X'F0F0' DISPLAY 'ZERO' END-IF\n    IF Q = X'7F' DISPLAY 'QUOTE' END-IF\n    DISPLAY T ' ' S '|' Z Q";
    assert_eq!(shown(&source(EBCDIC, data, procedure, ""), b""), "LITERAL\nPADDED\nZERO\nQUOTE\nAb1 A  |00\"\n");
}

/// Zoned digits are F0 to F9, and the sign is in the last digit as on the mainframe: C for
/// positive, D for negative, also without SIGN"EBCDIC", which CHARSET"EBCDIC" sets at the end
/// (HRCDRHCDIR1T; HRLHLHCLANU933).
#[test]
fn zoned_numbers() {
    let data = "01 N PIC S9(3) VALUE -12.\n01 X REDEFINES N PIC X(3).\n01 U PIC 9(3) VALUE 5.\n01 Y REDEFINES U PIC X(3).\n\
                01 P PIC S9(3) VALUE 7.\n01 Z REDEFINES P PIC X(3).\n01 L PIC S9(3) SIGN LEADING SEPARATE VALUE -4.\n01 W REDEFINES L PIC X(4).";
    let procedure = "    IF X = X'F0F1D2' DISPLAY 'NEGATIVE' END-IF\n    IF Y = X'F0F0F5' DISPLAY 'UNSIGNED' END-IF\n\
                     \x20   IF Z = X'F0F0C7' DISPLAY 'POSITIVE' END-IF\n    IF W = X'60F0F0F4' DISPLAY 'SEPARATE' END-IF\n\
                     \x20   ADD 20 TO N COMPUTE U = N * 3\n    DISPLAY X ' ' U\n    MOVE X'F1F2D3' TO X\n    ADD 1 TO N\n    DISPLAY X\n\
                     \x20   IF N NUMERIC DISPLAY 'NUMERIC' END-IF\n    MOVE '123' TO X\n    IF N NOT NUMERIC DISPLAY 'NOT NUMERIC' END-IF";
    // 8 is F0F0C8, which DISPLAY shows as "00H"; -122 is F1F2D2, "12K".
    assert_eq!(shown(&source(EBCDIC, data, procedure, ""), b""), "NEGATIVE\nUNSIGNED\nPOSITIVE\nSEPARATE\n00H 024\n12K\nNUMERIC\nNOT NUMERIC\n");
}

/// Characters compare by their bytes, the order of EBCDIC, which NATIVE"EBCDIC" is
/// (HRCDRHCDIR4I): lower case letters before upper case ones, and letters before digits.
#[test]
fn order_of_ebcdic() {
    let data = "01 A PIC X VALUE 'a'.\n01 B PIC X VALUE 'A'.\n01 C PIC X VALUE '1'.";
    let procedure = "    IF A < B AND B < C DISPLAY 'EBCDIC'\n    ELSE DISPLAY 'ASCII' END-IF\n    IF A IS ALPHABETIC-LOWER AND C IS NUMERIC\n    DISPLAY 'CLASSES' END-IF";
    assert_eq!(shown(&source(EBCDIC, data, procedure, ""), b""), "EBCDIC\nCLASSES\n");
    assert_eq!(shown(&source("CHARSET\"ASCII\"", data, procedure, ""), b""), "ASCII\nCLASSES\n");
}

/// ACCEPT converts the line from ASCII, also for a number. Beyond ASCII it is the code page 437
/// (8.11 of prnals): its "é", 0x82, is X"51" in CCSID 37, and DISPLAY gives it back.
#[test]
fn accept() {
    let data = "01 T PIC X(4).\n01 N PIC 9(3).\n01 Y REDEFINES N PIC X(3).";
    let procedure = "    ACCEPT T\n    IF T = X'C1C24040' DISPLAY 'CONVERTED' END-IF\n    ACCEPT N\n    IF Y = X'F0F4F2' DISPLAY 'NUMBER' END-IF\n    DISPLAY T N\n\
                     \x20   ACCEPT T\n    IF T = X'51404040' DISPLAY 'BEYOND ASCII' END-IF\n    DISPLAY T";
    assert_eq!(shown_bytes(&source(EBCDIC, data, procedure, ""), b"AB\n042\n\x82\n"), b"CONVERTED\nNUMBER\nAB  042\nBEYOND ASCII\n\x82   \n");
}

/// DISPLAY converts all bytes, also those which are no characters of ASCII: X"41" of CCSID 37
/// is 0xFF of the code page 437.
#[test]
fn display_of_other_bytes() {
    let procedure = "    MOVE X'C141' TO T\n    DISPLAY T";
    assert_eq!(shown_bytes(&source(EBCDIC, "01 T PIC X(2).", procedure, ""), b""), b"A\xFF\n");
}

/// The name of a program in an item is converted to ASCII for CALL and CANCEL; a literal is the
/// name itself.
#[test]
fn names_of_programs() {
    let after = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nPROCEDURE DIVISION.\n    DISPLAY 'IN SUB'\n    GOBACK.\nEND PROGRAM SUB.\nEND PROGRAM T.";
    let procedure = "    MOVE 'SUB' TO P\n    CALL P\n    CANCEL P\n    CALL 'SUB'";
    assert_eq!(shown(&source(EBCDIC, "01 P PIC X(8).", procedure, after), b""), "IN SUB\nIN SUB\n");
}

/// What is not supported yet with CHARSET"EBCDIC" is refused with the reason.
#[test]
fn not_yet() {
    let with = |data: &str, procedure: &str| source(EBCDIC, data, procedure, "");
    refused(&with("01 T PIC X(3).", "    MOVE '\u{e9}' TO T"), "not supported: characters other than ASCII in literals with CHARSET\"EBCDIC\"");
    refused(&with("01 T PIC X(3).", "    DISPLAY FUNCTION NATIONAL-OF(T)"), "not supported: national items with CHARSET\"EBCDIC\"");
    refused(&with("01 T PIC X(3).", "    DISPLAY 'HOME' UPON ENVIRONMENT-NAME"), "not supported: ACCEPT and DISPLAY other than those of the standard with CHARSET\"EBCDIC\"");
}

/// NATIVE"EBCDIC" without CHARSET"EBCDIC" orders ASCII data as EBCDIC, unless CHARSET"ASCII" comes after it, which sets
/// NATIVE"ASCII" at once (HRCDRHCDIR4I).
#[test]
fn native_ebcdic_and_charset_ascii_hrcdrhcdir4i() {
    let order = |directives: &str| shown(&source(directives, "01 T PIC X VALUE '1'.", "    IF T > 'A' DISPLAY 'BEHIND' ELSE DISPLAY 'BEFORE' END-IF", ""), b"");
    assert_eq!(order("NATIVE\"EBCDIC\""), "BEHIND\n");
    assert_eq!(order("CHARSET\"ASCII\" NATIVE\"EBCDIC\""), "BEHIND\n");
    assert_eq!(order("NATIVE\"EBCDIC\" CHARSET\"ASCII\""), "BEFORE\n");
}

/// Records of line sequential files and printers are ASCII on disk: converted after READ and
/// before WRITE (8.11.1 of prnals), so the NUL which Micro Focus writes before a control character
/// is before the ASCII one, here the tab of X"05". FILE STATUS is EBCDIC, as all data; the name of
/// a file in an item is converted to ASCII.
#[test]
fn line_sequential_files_and_printers() {
    let folder = std::env::temp_dir().join(format!("cobaltite-ebcdic-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = |name: &str| folder.join(name).to_str().unwrap().to_string();
    std::fs::write(path("in"), b"AB\n\x82X\n").unwrap();
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. T.",
        "ENVIRONMENT DIVISION.",
        "INPUT-OUTPUT SECTION.",
        "FILE-CONTROL.",
        &format!("    SELECT I ASSIGN TO '{}'", path("in")),
        "    ORGANIZATION LINE SEQUENTIAL FILE STATUS S.",
        "    SELECT O ASSIGN TO N",
        "    ORGANIZATION LINE SEQUENTIAL.",
        &format!("    SELECT P ASSIGN TO '{}'.", path("printed")),
        "DATA DIVISION.",
        "FILE SECTION.",
        "FD I.",
        "01 R PIC X(4).",
        "FD O.",
        "01 Q PIC X(4).",
        "FD P.",
        "01 L PIC X(4).",
        "WORKING-STORAGE SECTION.",
        "01 S PIC XX.",
        "01 N PIC X(80).",
        "PROCEDURE DIVISION.",
        "    OPEN INPUT I",
        "    IF S = X'F0F0' DISPLAY 'OPENED' END-IF",
        "    READ I",
        "    IF R = X'C1C24040' DISPLAY 'READ' END-IF",
        "    READ I",
        "    IF R = X'51E74040' DISPLAY 'BEYOND ASCII' END-IF",
        "    READ I AT END CONTINUE END-READ",
        "    IF S = X'F1F0' DISPLAY 'AT END' END-IF",
        "    CLOSE I",
        &format!("    MOVE '{}' TO N", path("out")),
        "    OPEN OUTPUT O P",
        "    MOVE 'Ab' TO Q",
        "    WRITE Q",
        "    MOVE X'C105F1' TO Q",
        "    WRITE Q",
        "    MOVE 'Ab' TO L",
        "    WRITE L AFTER ADVANCING 1 LINE",
        "    CLOSE O P",
        "    STOP RUN.",
    ];
    let source = format!("      $SET {VARIABLE} {EBCDIC} ASSIGN\"DYNAMIC\"\n") + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>();
    assert_eq!(shown(&source, b""), "OPENED\nREAD\nBEYOND ASCII\nAT END\n");
    assert_eq!(std::fs::read(path("out")).unwrap(), b"Ab\nA\0\t1\n");
    assert_eq!(std::fs::read(path("printed")).unwrap(), b"\nAb  \n");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Records of other files are kept as they are, in EBCDIC as on the mainframe (8.11.1 of prnals),
/// and the keys of an indexed file are in the order of their bytes: lower case letters, upper case
/// letters, then digits (8.11.3).
#[test]
fn other_files() {
    let folder = std::env::temp_dir().join(format!("cobaltite-ebcdic-other-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = |name: &str| folder.join(name).to_str().unwrap().to_string();
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. T.",
        "ENVIRONMENT DIVISION.",
        "INPUT-OUTPUT SECTION.",
        "FILE-CONTROL.",
        &format!("    SELECT F ASSIGN TO '{}'", path("f")),
        "    ORGANIZATION SEQUENTIAL.",
        &format!("    SELECT X ASSIGN TO '{}'", path("x")),
        "    ORGANIZATION INDEXED ACCESS DYNAMIC",
        "    RECORD KEY K FILE STATUS S.",
        "DATA DIVISION.",
        "FILE SECTION.",
        "FD F.",
        "01 R PIC X(4).",
        "FD X.",
        "01 Q.",
        "   02 K PIC X.",
        "   02 V PIC X(3).",
        "WORKING-STORAGE SECTION.",
        "01 S PIC XX.",
        "PROCEDURE DIVISION.",
        "    OPEN OUTPUT F",
        "    MOVE 'Ab' TO R",
        "    WRITE R",
        "    CLOSE F",
        "    OPEN INPUT F",
        "    READ F",
        "    IF R = X'C1824040' DISPLAY 'SEQUENTIAL ' R END-IF",
        "    CLOSE F",
        "    OPEN OUTPUT X",
        "    MOVE '1' TO K",
        "    WRITE Q",
        "    MOVE 'A' TO K",
        "    WRITE Q",
        "    MOVE 'a' TO K",
        "    WRITE Q",
        "    CLOSE X",
        "    OPEN INPUT X",
        "    PERFORM 3 TIMES",
        "        READ X NEXT",
        "        DISPLAY K WITH NO ADVANCING",
        "    END-PERFORM",
        "    READ X NEXT AT END CONTINUE END-READ",
        "    DISPLAY ' ' S",
        "    CLOSE X",
        "    STOP RUN.",
    ];
    let source = format!("      $SET {VARIABLE} {EBCDIC}\n") + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>();
    assert_eq!(shown(&source, b""), "SEQUENTIAL Ab  \naA1 10\n");
    assert_eq!(std::fs::read(path("f")).unwrap(), b"\xC1\x82\x40\x40");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// SORT orders characters by their bytes, the order of EBCDIC (8.11.3), and numbers by their
/// values; the records of line sequential files of USING and GIVING are converted as for READ and
/// WRITE.
#[test]
fn sort() {
    let folder = std::env::temp_dir().join(format!("cobaltite-ebcdic-sort-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = |name: &str| folder.join(name).to_str().unwrap().to_string();
    std::fs::write(path("in"), b"b2\nA1\n13\na9\n").unwrap();
    let lines = [
        "IDENTIFICATION DIVISION.",
        "PROGRAM-ID. T.",
        "ENVIRONMENT DIVISION.",
        "INPUT-OUTPUT SECTION.",
        "FILE-CONTROL.",
        &format!("    SELECT I ASSIGN TO '{}'", path("in")),
        "    ORGANIZATION LINE SEQUENTIAL.",
        &format!("    SELECT O ASSIGN TO '{}'", path("out")),
        "    ORGANIZATION LINE SEQUENTIAL.",
        "    SELECT W ASSIGN TO 'work'.",
        "DATA DIVISION.",
        "FILE SECTION.",
        "FD I.",
        "01 R PIC XX.",
        "FD O.",
        "01 Q PIC XX.",
        "SD W.",
        "01 S.",
        "   02 K PIC X.",
        "   02 N PIC S9.",
        "WORKING-STORAGE SECTION.",
        "01 T.",
        "   02 E PIC X OCCURS 3.",
        "PROCEDURE DIVISION.",
        "    SORT W ASCENDING K USING I GIVING O",
        "    SORT W DESCENDING N",
        "        INPUT PROCEDURE MAKE OUTPUT PROCEDURE SHOW",
        "    MOVE 'Zz5' TO T",
        "    SORT E ASCENDING",
        "    DISPLAY T",
        "    STOP RUN.",
        "MAKE.",
        "    MOVE -1 TO N RELEASE S",
        "    MOVE 3 TO N RELEASE S",
        "    MOVE 0 TO N RELEASE S.",
        "SHOW.",
        "    PERFORM 3 TIMES",
        "        RETURN W AT END CONTINUE END-RETURN",
        "        DISPLAY N WITH NO ADVANCING",
        "    END-PERFORM",
        "    DISPLAY ' '.",
    ];
    let source = format!("      $SET {VARIABLE} {EBCDIC}\n") + &lines.iter().map(|l| format!("       {l}\n")).collect::<String>();
    assert_eq!(shown(&source, b""), "3+0+1- \nzZ5\n");
    assert_eq!(std::fs::read(path("out")).unwrap(), b"a9\nb2\nA1\n13\n");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Edited items are made as for ASCII and converted: the sign, point, spaces, currency sign,
/// asterisks and inserted characters are EBCDIC, and MOVE from one takes the number back.
#[test]
fn edited_items() {
    let data = "01 E PIC -ZZ9.99.\n01 X REDEFINES E PIC X(7).\n01 F PIC $**9.\n01 Y REDEFINES F PIC X(4).\n\
                01 A PIC XBX/X0.\n01 Z REDEFINES A PIC X(6).\n01 N PIC S9(3)V99.";
    let procedure = "    MOVE -12.5 TO E\n    IF X = X'6040F1F24BF5F0' DISPLAY 'NUMERIC' END-IF\n\
                     \x20   MOVE 5 TO F\n    IF Y = X'5B5C5CF5' DISPLAY 'CURRENCY' END-IF\n\
                     \x20   MOVE 'ABCD' TO A\n    IF Z = X'C140C261C3F0' DISPLAY 'ALPHANUMERIC' END-IF\n\
                     \x20   MOVE E TO N\n    IF N = -12.5 DISPLAY 'DE-EDITED' END-IF\n    DISPLAY E '|' F '|' A";
    assert_eq!(shown(&source(EBCDIC, data, procedure, ""), b""), "NUMERIC\nCURRENCY\nALPHANUMERIC\nDE-EDITED\n- 12.50|$**5|A B/C0\n");
}

/// Intrinsic functions work on the same ASCII characters, and give EBCDIC ones; ORD, CHAR, MAX
/// and ORD-MAX take the bytes themselves, whose order is that of EBCDIC.
#[test]
fn intrinsic_functions() {
    let data = "01 T PIC X(4) VALUE 'aB1 '.\n01 U PIC X(4).\n01 N PIC 9(3)V99.\n01 C PIC X(4) VALUE ' 1.5'.";
    let procedure = "    MOVE FUNCTION UPPER-CASE(T) TO U\n    IF U = X'C1C2F140' DISPLAY 'UPPER' END-IF\n\
                     \x20   DISPLAY FUNCTION LOWER-CASE(T)\n    DISPLAY FUNCTION REVERSE(T)\n    DISPLAY FUNCTION TRIM(T) '|'\n\
                     \x20   COMPUTE N = FUNCTION NUMVAL(C) + 1\n    IF N = 2.5 DISPLAY 'NUMVAL' END-IF\n\
                     \x20   COMPUTE N = FUNCTION NUMVAL-C('$1.25')\n    IF N = 1.25 DISPLAY 'NUMVAL-C' END-IF\n\
                     \x20   IF FUNCTION ORD('A') = 194 DISPLAY 'ORD' END-IF\n    IF FUNCTION CHAR(194) = 'A' DISPLAY 'CHAR' END-IF\n\
                     \x20   IF FUNCTION ORD-MAX('a' 'A' '1') = 3 DISPLAY 'ORD-MAX' END-IF\n    DISPLAY FUNCTION MAX('a' 'A' '1')\n\
                     \x20   IF FUNCTION LENGTH(T) = 4 DISPLAY 'LENGTH' END-IF\n\
                     \x20   IF FUNCTION CURRENT-DATE(1:2) = '20' DISPLAY 'DATE' END-IF";
    let expected = "UPPER\nab1 \n 1Ba\naB1|\nNUMVAL\nNUMVAL-C\nORD\nCHAR\nORD-MAX\n1\nLENGTH\nDATE\n";
    assert_eq!(shown(&source(EBCDIC, data, procedure, ""), b""), expected);
}

/// What the programs show with this description of the input, or how they fail.
fn shown_described(source: &str, toml: &str) -> String {
    shown_with(source, Some(toml), &[])
}

/// The same, with the description if there is one, and the arguments of the command line.
fn shown_with(source: &str, toml: Option<&str>, arguments: &[&str]) -> String {
    shown_with_programs(lowered(source).unwrap_or_else(|e| panic!("{e:?}")), toml, arguments)
}

/// As [`shown_with`] without a description, with `policy` for behaviour no manual settles as the programs' own.
fn shown_with_policy(source: &str, arguments: &[&str], policy: &cobaltite_rules::unspecified::Policy) -> String {
    let mut programs = lowered(source).unwrap_or_else(|e| panic!("{e:?}"));
    for p in &mut programs {
        p.unspecified = policy.clone();
    }
    shown_with_programs(programs, None, arguments)
}

fn shown_with_programs(programs: Vec<cobaltite_ir::Program>, toml: Option<&str>, arguments: &[&str]) -> String {
    let parse = |toml: &str| cobaltite_interp::description::Description::parse(&format!("format = 1\n{toml}"), "in.toml", std::path::Path::new("")).unwrap();
    let mut described = toml.map(parse).map(cobaltite_interp::Described::new);
    let mut out = Vec::new();
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: arguments.iter().map(|a| a.to_string()).collect(), debugging: false, mcs: None, described: described.as_mut(), terminal: None };
    match run_in(&programs, world) {
        Err(Failure::Program { text, .. } | Failure::Input(text)) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// What a program which is not there sets, as the description tells, is EBCDIC as all data (HRCDRHCDIR1T; prnals
/// 8.11 of Server Express 2.0): texts are converted, also into a group and an edited item, zoned numbers have the
/// digits F0 to F9 and the sign of IBM, packed and binary numbers are as they are.
#[test]
fn described_calls_hrcdrhcdir1t() {
    let data = "01 A PIC X(4).\n01 N PIC S9(3).\n01 NX REDEFINES N PIC X(3).\n01 P PIC S9(3) COMP-3.\n01 PX REDEFINES P PIC X(2).\n\
                01 B PIC S9(4) COMP.\n01 BX REDEFINES B PIC X(2).\n01 G.\n   05 G1 PIC X(2).\n   05 G2 PIC 9(2).\n01 E PIC ZZ9.\n01 EX REDEFINES E PIC X(3).";
    let procedure = "    CALL 'SUB' USING A N P B G E\n    IF A = X'C1C24040' DISPLAY 'TEXT' END-IF\n    IF NX = X'F0F1D2' DISPLAY 'ZONED' END-IF\n\
                     \x20   IF PX = X'012D' DISPLAY 'PACKED' END-IF\n    IF BX = X'0102' DISPLAY 'BINARY' END-IF\n\
                     \x20   IF G = X'E7E8F1F2' AND G2 = 12 DISPLAY 'GROUP' END-IF\n    IF EX = X'40F4F2' DISPLAY 'EDITED' END-IF\n\
                     \x20   IF RETURN-CODE = 4 DISPLAY 'CODE' END-IF\n    DISPLAY A '|' G '|' E\n    MOVE 0 TO RETURN-CODE";
    let toml = "[[calls]]\nprogram = 'SUB'\nreturn-code = 4\n[calls.sets]\nA = 'AB'\nN = -12\nP = -12\nB = 258\nG = 'XY12'\nE = ' 42'";
    let expected = "TEXT\nZONED\nPACKED\nBINARY\nGROUP\nEDITED\nCODE\nAB  |XY12| 42\n";
    assert_eq!(shown_described(&source(EBCDIC, data, procedure, ""), toml), expected);
    // With CHARSET"ASCII" the same texts are ASCII.
    let ascii = procedure.replace("X'C1C24040'", "'AB'").replace("NX = X'F0F1D2'", "N = -12").replace("X'E7E8F1F2'", "'XY12'").replace("X'40F4F2'", "' 42'");
    assert_eq!(shown_described(&source("CHARSET\"ASCII\"", data, &ascii, ""), toml), expected);
}

/// The first program gets `parm` and `parameters` in EBCDIC: the length of `parm` is binary, its text converted; a
/// `rest` of spaces is X"40" (HRCDRHCDIR1T; prnals 8.11).
#[test]
fn described_parameters_hrcdrhcdir1t() {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let program = |using: &str, procedure: &str| {
        format!("      $SET {EBCDIC}\n")
            + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L.\n   05 LL PIC S9(4) COMP.\n   05 LC PIC X(6).\nPROCEDURE DIVISION USING {using}.\n{procedure}\n    STOP RUN."))
    };
    let parm = program("L", "    IF LL = 4 AND LC(1:4) = X'C16BF4F2' DISPLAY 'PARM' END-IF\n    DISPLAY LC(1:LL)");
    assert_eq!(shown_described(&parm, "parm = 'A,42'"), "PARM\nA,42\n");
    let given = program("L", "    IF LC = X'A7A840404040' AND LL = 3 DISPLAY 'PARAMETER' END-IF\n    DISPLAY LC '|'");
    let toml = "[[parameters]]\nname = 'L'\nrest = 'spaces'\n[parameters.values]\nLL = 3\nLC = 'xy'";
    assert_eq!(shown_described(&given, toml), "PARAMETER\nxy    |\n");
}

/// A text of the description with characters beyond ASCII is refused before the first program starts: which
/// characters of the code page 437 of the manual (prnals 8.11) those of UTF-8 are is not known here, as for literals
/// (HRCDRHCDIR1T).
#[test]
fn described_beyond_ascii_refused_hrcdrhcdir1t() {
    let program = source(EBCDIC, "01 A PIC X(4).", "    DISPLAY 'STARTED'\n    CALL 'SUB' USING A", "");
    let expected = "not supported: the text \"\u{c4}\" for A in the call of SUB in the description of the input with CHARSET\"EBCDIC\", as only ASCII is converted to EBCDIC here";
    assert_eq!(shown_described(&program, "[[calls]]\nprogram = 'SUB'\n[calls.sets]\nA = '\u{c4}'"), expected);
    let expected = "not supported: the text \"\u{c4}\" for `parm` in the description of the input with CHARSET\"EBCDIC\", as only ASCII is converted to EBCDIC here";
    let lines = "      $SET CHARSET\"EBCDIC\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 L PIC X(8).\n       PROCEDURE DIVISION USING L.\n           DISPLAY 'STARTED'\n           STOP RUN.\n";
    assert_eq!(shown_described(lines, "parm = '\u{c4}'"), expected);
    // With CHARSET"ASCII" the bytes of UTF-8 are given as they are.
    let ascii = source("CHARSET\"ASCII\"", "01 A PIC X(4).", "    CALL 'SUB' USING A\n    IF A = X'C3842020' DISPLAY 'AS THEY ARE' END-IF", "");
    assert_eq!(shown_described(&ascii, "[[calls]]\nprogram = 'SUB'\n[calls.sets]\nA = '\u{c4}'"), "AS THEY ARE\n");
}

/// More kinds of what the description gives with CHARSET"EBCDIC" (HRCDRHCDIR1T; prnals 8.11): a JUSTIFIED RIGHT
/// item gets EBCDIC spaces before the text, what a program returns into a zoned item has EBCDIC digits and into an
/// alphanumeric one EBCDIC characters (HRLHLHPDF804), and `{ hex = … }` is put as it is.
#[test]
fn described_justified_returning_and_bytes_hrcdrhcdir1t() {
    let data = "01 J PIC X(4) JUSTIFIED RIGHT.\n01 H PIC X(4).\n01 R PIC S9(3).\n01 RX REDEFINES R PIC X(3).";
    let procedure = "    CALL 'SUB' USING J H RETURNING R\n    IF J = X'4040C1C2' DISPLAY 'JUSTIFIED' END-IF\n\
                     \x20   IF H = X'41424344' DISPLAY 'BYTES' END-IF\n    IF RX = X'F0F1D2' DISPLAY 'RETURNED' END-IF\n    DISPLAY J '|'\n\
                     \x20   CALL 'BACK' RETURNING H\n    IF H = X'C1C24040' DISPLAY 'TEXT' END-IF";
    let toml = "[[calls]]\nprogram = 'SUB'\nreturning = -12\n[calls.sets]\nJ = 'AB'\nH = { hex = '41424344' }\n[[calls]]\nprogram = 'BACK'\nreturning = 'AB'";
    assert_eq!(shown_described(&source(EBCDIC, data, procedure, ""), toml), "JUSTIFIED\nBYTES\nRETURNED\n  AB|\nTEXT\n");
}

/// `rest = "initialized"` gives a parameter EBCDIC spaces and zoned zeros, X"40" and X"F0" (HRCDRHCDIR1T; prnals 8.11).
#[test]
fn described_rest_initialized_hrcdrhcdir1t() {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L.\n   05 LN PIC 9(2).\n   05 LC PIC X(3).\n\
                PROCEDURE DIVISION USING L.\n    IF L = X'F0F0814040' DISPLAY 'INITIALIZED' END-IF\n    DISPLAY LN '|' LC '|'\n    STOP RUN.";
    let program = format!("      $SET {VARIABLE} {EBCDIC}\n") + &lines(text);
    let toml = "[[parameters]]\nname = 'L'\nrest = 'initialized'\n[parameters.values]\nLC = 'a'";
    assert_eq!(shown_described(&program, toml), "INITIALIZED\n00|a  |\n");
}

/// COMMAND-LINE-LINKAGE (GUID-5C6BEF2F, HRRTRHRTCF05) with CHARSET"EBCDIC" (HRCDRHCDIR1T) is refused before the
/// program starts where it gets the command line: no manual tells whether that is converted to EBCDIC, and ACCEPT
/// FROM COMMAND-LINE is refused then too. Without a parameter it gets nothing, and runs.
#[test]
fn command_line_linkage_refused_hrcdrhcdir1t() {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let program = |using: &str| {
        format!("      $SET {EBCDIC} COMMAND-LINE-LINKAGE\n")
            + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P.\n   03 P-LEN PIC 9(4) COMP.\n   03 P-TEXT PIC X(80).\nPROCEDURE DIVISION{using}.\n    DISPLAY 'STARTED'\n    STOP RUN."))
    };
    let place = "not supported: T gets the command line with COMMAND-LINE-LINKAGE and CHARSET\"EBCDIC\", as no manual tells whether it is converted to EBCDIC (searched: COMMAND-LINE-LINKAGE, the tunable command_line_linkage, CHARSET)";
    // The point UDI001 of the registry, which no level accepts (ledger T0361): refused before the program starts, at the
    // default level and at the others, with the code.
    use cobaltite_rules::unspecified::{registry, Decision, Level, Policy};
    for policy in [Policy::default(), Policy::all(Level::Unguaranteed), Policy::all(Level::Measured)] {
        let Decision::Refuse(r) = registry().decide("UDI001", &policy) else { panic!("UDI001 is refused") };
        let expected = r.with(place);
        assert!(expected.contains("(UDI001 unspecified.directives.command-line-ebcdic, unknown: ") && expected.ends_with("; no level accepts it)"), "{expected}");
        assert_eq!(shown_with_policy(&program(" USING P"), &["one"], &policy), expected);
    }
    assert_eq!(shown_with(&program(""), None, &["one"]), "STARTED\n");
}

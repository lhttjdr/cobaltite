//! DBCS items and literals of Micro Focus with the DBCS directive, by the chapter "DBCS Support" of the
//! manual of Visual COBOL (HRLHLHDBCS01), and not compared with its compiler. NCHAR and JAPANESE, which
//! turn on the other chapter of DBCS (HRLHLHEDBC01), are in `micro_focus.rs`.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

/// A program in fixed format, after a line with `$SET` if there are `options`.
fn source(options: &str, environment: &str, data: &str, procedure: &str) -> String {
    let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let environment = if environment.is_empty() { String::new() } else { format!("ENVIRONMENT DIVISION.\n{environment}\n") };
    set + &lines(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n{environment}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n    STOP RUN."
    ))
}

/// Lowered by the rules of Micro Focus on `platform`, with the source in `encoding`.
fn lowered(source: &str, platform: Option<Platform>, encoding: Option<&str>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    cobaltite_core::util::set_thread_source_encoding(encoding).unwrap();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = platform;
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true }).map_err(|e| e.into_iter().map(|e| e.text).collect());
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    lowered
}

/// The bytes the program shows, or how it fails.
#[track_caller]
fn shown(source: &str, encoding: &str) -> Vec<u8> {
    let programs = lowered(source, Some(Platform::Windows), Some(encoding)).unwrap();
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    out
}

/// Why it is refused on `platform` with the source in `encoding`, which must have `expected`.
#[track_caller]
fn refused(source: &str, platform: Option<Platform>, encoding: Option<&str>, expected: &str) {
    let e = lowered(source, platform, encoding).unwrap_err();
    assert!(e.iter().any(|e| e.contains(expected)), "{expected}: {e:?}");
}

const SJIS: &str = "Shift_JIS";
/// 日, あ and 本 in Shift JIS, and the DBCS space of it, X"8140" (HRLHLHEDBC0N).
const NICHI: [u8; 2] = [0x93, 0xFA];
const A: [u8; 2] = [0x82, 0xA0];
const HON: [u8; 2] = [0x96, 0x7B];
const SPACE: [u8; 2] = [0x81, 0x40];

fn bytes(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// DBCS"3", the default on Windows (HRCDRHCDIR2I), allows PIC N, PIC G and N and G literals; PIC N is
/// DISPLAY-1 with NSYMBOL"DBCS", the default (HRCDRHCDIR8A, HRLHLHDBCS0T, HRLHLHDBCS0W). A VALUE is a DBCS
/// literal or SPACE (HRLHLHDBCS0X, HRLHLHDBCS01U777); what is shorter is padded with the DBCS space of
/// the code page, X"8140" in Shift JIS, with DBSPACE, the default (HRCDRHCDIR2J, HRLHLHEDBC0N).
#[test]
fn values() {
    let data = "01 R.\n   05 N PIC N(3) VALUE N\"日\".\n   05 G PIC G(2) USAGE DISPLAY-1 VALUE G\"あ本\".\n   05 S PIC N(1) VALUE SPACE.";
    assert_eq!(shown(&source("", "", data, "    DISPLAY R"), SJIS), bytes(&[&NICHI, &SPACE, &SPACE, &A, &HON, &SPACE, b"\n"]));
    // The same with DBCS"3" in the program, and on UNIX when the program gives it.
    let set = source("DBCS\"3\"", "", data, "    DISPLAY R");
    assert!(lowered(&set, Some(Platform::Unix), Some(SJIS)).is_ok());
}

/// MOVE: DBCS items mix with alphanumeric and alphabetic ones, their bytes as they are, and what is
/// moved to a DBCS item is padded with DBCS spaces (HRLHLHDBCS16). A DBCS item can be where an alphanumeric
/// one can (HRLHLHDBCS01S010), so DISPLAY shows its bytes; INITIALIZE fills it with DBCS spaces (HRLHLHDBCS14).
#[test]
fn moves() {
    let data = "01 R.\n   05 N PIC N(3).\n01 X PIC X(6).\n01 A4 PIC A(4) VALUE \"abcd\".\n01 X2 PIC X(2).";
    let procedure = "    MOVE N\"日\" TO N\n    DISPLAY R\n    MOVE \"ab\" TO X\n    MOVE X TO N\n    DISPLAY R\n\
                     \x20   MOVE A4 TO N\n    DISPLAY R\n    MOVE N\"あ本日\" TO N\n    MOVE N TO X\n    DISPLAY X\n\
                     \x20   MOVE N TO X2\n    DISPLAY X2\n    MOVE SPACES TO N\n    DISPLAY R\n    MOVE N\"本\" TO N\n    DISPLAY N\n\
                     \x20   INITIALIZE N\n    DISPLAY R";
    let expected = bytes(&[
        &NICHI, &SPACE, &SPACE, b"\n",
        b"ab    \n",
        b"abcd", &SPACE, b"\n",
        &A, &HON, &NICHI, b"\n",
        &A, b"\n",
        &SPACE, &SPACE, &SPACE, b"\n",
        &HON, &SPACE, &SPACE, b"\n",
        &SPACE, &SPACE, &SPACE, b"\n",
    ]);
    assert_eq!(shown(&source("", "", data, procedure), SJIS), expected);
}

/// NODBSPACE: the space of DBCS items is x"2020" (HRCDRHCDIR2J).
#[test]
fn nodbspace() {
    let data = "01 R.\n   05 N PIC N(3) VALUE N\"日\".";
    assert_eq!(shown(&source("NODBSPACE", "", data, "    DISPLAY R"), SJIS), bytes(&[&NICHI, b"    \n"]));
    // DBSPACE"MIXED" is refused, as its page does not tell which spaces it pads with.
    refused(&source("DBSPACE\"MIXED\"", "", data, "    DISPLAY R"), Some(Platform::Windows), Some(SJIS), "HRCDRHCDIR2J");
}

/// In EUC the DBCS space is X"A1A1" (HRLHLHEDBC0N).
#[test]
fn euc() {
    let data = "01 R.\n   05 N PIC N(2) VALUE N\"日\".";
    assert_eq!(shown(&source("", "", data, "    DISPLAY R"), "EUC-JP"), bytes(&[&[0xC6, 0xFC], &[0xA1, 0xA1], b"\n"]));
}

/// Comparisons are of the bytes: PROGRAM COLLATING SEQUENCE is ignored, and the shorter operand is padded
/// with DBCS spaces. Each operand is a DBCS item, a group, a DBCS literal or SPACE (HRLHLHDBCS0ZU902,
/// HRLHLHDBCS01U777).
#[test]
fn comparisons() {
    // The sequence has 日 before あ by their first bytes, X"93" and X"82", the 148th and 131st characters.
    let environment = "CONFIGURATION SECTION.\nOBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS S.\nSPECIAL-NAMES.\n    ALPHABET S IS 148, 131.";
    let data = "01 R.\n   05 N PIC N(2) VALUE N\"あ\".\n01 M PIC N(1) VALUE N\"日\".";
    let procedure = "    IF N = N\"あ\" DISPLAY \"EQ\" END-IF\n    IF N < N\"日\" DISPLAY \"LT\" END-IF\n\
                     \x20   IF N < M DISPLAY \"LT\" END-IF\n    IF R = N DISPLAY \"GROUP\" END-IF\n\
                     \x20   MOVE SPACE TO N\n    IF N = SPACE DISPLAY \"SPACE\" END-IF\n    IF M > N DISPLAY \"GT\" END-IF";
    assert_eq!(shown(&source("", environment, data, procedure), SJIS), b"EQ\nLT\nLT\nGROUP\nSPACE\nGT\n");
    let data = "01 N PIC N(2).\n01 X PIC X(4).";
    let refusal = "HRLHLHDBCS0ZU902";
    refused(&source("", "", data, "    IF N = \"ab\" DISPLAY \"Y\" END-IF"), Some(Platform::Windows), Some(SJIS), refusal);
    refused(&source("", "", data, "    IF N = X DISPLAY \"Y\" END-IF"), Some(Platform::Windows), Some(SJIS), refusal);
    refused(&source("", "", data, "    IF X = N\"日\" DISPLAY \"Y\" END-IF"), Some(Platform::Windows), Some(SJIS), refusal);
}

/// SORT by a DBCS key compares as relation conditions do (HRLHLHPDFC04, HRLHLHDBCS0ZU902): by the bytes,
/// whatever the collating sequence.
#[test]
fn sort_by_dbcs_keys() {
    let environment = "CONFIGURATION SECTION.\nOBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS S.\nSPECIAL-NAMES.\n    ALPHABET S IS 148, 131.";
    let data = "01 T.\n   05 E OCCURS 3.\n      10 K PIC N(1).";
    let procedure = "    MOVE N\"日\" TO K(1)\n    MOVE N\"本\" TO K(2)\n    MOVE N\"あ\" TO K(3)\n\
                     \x20   SORT E ON ASCENDING KEY K\n    DISPLAY T\n    SORT E ON DESCENDING KEY K\n    DISPLAY T";
    let expected = bytes(&[&A, &NICHI, &HON, b"\n", &HON, &NICHI, &A, b"\n"]);
    assert_eq!(shown(&source("", environment, data, procedure), SJIS), expected);
}

/// Where the directive or the code page is not known, and what the manuals do not tell.
#[test]
fn refusals() {
    let data = "01 N PIC N(2).\n01 G PIC G(2) USAGE DISPLAY-1.\n01 X PIC X(4).\n01 X3 PIC X(3).\n01 X6 PIC X(6).";
    let win = Some(Platform::Windows);
    let refused_in = |set: &str, procedure: &str, expected: &str| refused(&source(set, "", data, procedure), win, Some(SJIS), expected);
    let moved = "    MOVE SPACES TO N";
    // DBCS"3" on Windows and NODBCS on UNIX are the defaults (HRCDRHCDIR2I), but DIALECT"MF" sets
    // DBCS"3" (HRCDRHCDIR2P, HRCDRHCDIRB7).
    refused(&source("", "", data, moved), None, Some(SJIS), "the rules do not tell the platform");
    refused(&source("", "", data, moved), Some(Platform::Unix), Some(SJIS), "give DBCS or NODBCS in the program");
    // The code page comes from the encoding of the source.
    refused(&source("", "", data, moved), win, None, "the code page of DBCS characters is not known");
    refused_in("NODBCS", moved, "NODBCS is in effect");
    refused_in("DBCS\"1\"", moved, "DBCS\"1\" is that of older versions");
    refused_in("DBCS\"2\"", moved, "PIC N and N literals of DBCS come with DBCS\"3\"");
    // DBCS"2" allows PIC G (HRCDRHCDIR2I).
    assert!(lowered(&source("DBCS\"2\"", "", "01 G PIC G(2) USAGE DISPLAY-1.", "    MOVE G\"日\" TO G"), win, Some(SJIS)).is_ok());
    refused(&source("DBCSSOSI", "", "01 G PIC G(2) USAGE DISPLAY-1.", "    MOVE G\"日\" TO G"), win, Some(SJIS), "HRCDRHCDIR8M");
    // Class conditions call the operating system (HRLHLHDBCS0ZU903), and ACCEPT does not tell its padding
    // (HRLHLHDBCS11).
    refused_in("", "    IF N IS DBCS DISPLAY \"Y\" END-IF", "HRLHLHDBCS0ZU903");
    refused_in("", "    ACCEPT N", "HRLHLHDBCS11");
    // INIT-BY-TYPE does not list DBCS items (GUID-FC6FFD2F).
    refused_in("INIT-BY-TYPE", "    DISPLAY X", "GUID-FC6FFD2F");
    // DBCS literals only where the manual tells what is done with them.
    refused_in("", "    DISPLAY N\"日\"", "only in VALUE, MOVE and relation conditions");
    refused_in("", "    MOVE N\"日\" TO X", "HRLHLHDBCS16");
    refused_in("", "    MOVE 1 TO N", "HRLHLHDBCS16");
    // The page pads an alphanumeric receiver with DBCS spaces, which it does not have.
    refused_in("", "    MOVE N TO X6", "which an alphanumeric item does not have");
    // Three bytes moved to four would need half a DBCS space.
    refused_in("", "    MOVE X3 TO N", "half a DBCS space");
    refused(&source("", "", "01 N PIC N(2) VALUE \"ab\".", "    DISPLAY \"A\""), win, Some(SJIS), "HRLHLHDBCS0X");
}

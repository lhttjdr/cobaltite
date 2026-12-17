//! How data are stored by the rules of RM/COBOL 12: all from its User's Guide, second edition
//! ("UG", Appendix C: Internal Data Formats) and its Language Reference Manual, second edition
//! ("LRM"), and not compared with its compiler. A group is shown as its bytes are.
//!
//! The manuals leave rules for executing programs unknown which every program needs (see
//! rules/RM-run.toml), so RM/COBOL programs are refused. These tests only depend on how data are
//! stored: VALUE, MOVE and DISPLAY of a group, which shows its bytes. For them the rules which
//! RM/COBOL does not have are those of GnuCOBOL, and nothing here depends on them.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, Dialect as Syntax, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options};

/// Those of RM/COBOL, with GnuCOBOL's for the rules for executing programs which it does not have.
fn options() -> Options {
    let mut rules = (*Options::of(Dialect::Rm).rules).clone();
    rules.run = rules.run.or(&Options::of(Dialect::GnuCobol).rules.run);
    Options { rules: rules.into(), ..Options::of(Dialect::Rm) }
}

fn analyzed(source: &str, options: Options) -> cobaltite_semantics::Model {
    let syntax = Some(Syntax::from_name("RM").unwrap());
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: syntax, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    cobaltite_semantics::analyze(&results.tree.unwrap(), options)
}

fn lowered(data: &str, procedure: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_source(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n"
    ))
}

fn lowered_source(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let model = analyzed(source, options());
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// The bytes which the program shows.
#[track_caller]
fn shown(data: &str, procedure: &str) -> Vec<u8> {
    let mut out = Vec::new();
    match run(&lowered(data, procedure).unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    out
}

/// The bytes of a group with one item of this description, and a `*` after it.
#[track_caller]
fn stored(description: &str) -> Vec<u8> {
    let out = shown(&format!("01 G.\n 05 N {description}.\n 05 E PIC X VALUE \"*\"."), "DISPLAY G.");
    let end = out.iter().rposition(|b| *b == b'*').expect("the group is shown");
    out[..end].to_vec()
}

/// The bytes of the item N, by the semantic analysis.
#[track_caller]
fn size(data: &str) -> u64 {
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\nSTOP RUN.\n");
    let model = analyzed(&source, options());
    let item = model.programs[0].items.iter().find(|i| i.name.as_deref() == Some("N")).expect("N is there");
    item.layout.expect("it has a layout").size
}

#[track_caller]
fn refused(data: &str, procedure: &str, expected: &str) {
    let errors = lowered(data, procedure).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

/// UG p. 458, Table 42 (and LRM p. 138, Table 13): the sign with the last digit is {, A to I for
/// positive numbers and }, J to R for negative ones; it is the default (UG p. 458). The examples
/// NTC1 and NLC1 of UG pp. 459-460.
#[test]
fn signs_with_a_digit() {
    assert_eq!(stored("PIC S9(3)V9(2) VALUE -731.24 SIGN TRAILING"), b"7312M");
    assert_eq!(stored("PIC S9(3)V9(2) VALUE -731.24 SIGN LEADING"), b"P3124");
    assert_eq!(stored("PIC S9(3)V9(2) VALUE -731.24"), b"7312M");
    assert_eq!(stored("PIC S99 VALUE 10"), b"1{");
    assert_eq!(stored("PIC S99 VALUE -10"), b"1}");
    assert_eq!(stored("PIC S99 VALUE 19"), b"1I");
    assert_eq!(stored("PIC S99 VALUE -19"), b"1R");
    // NTS1 and NLS1 (UG pp. 456-457): a sign of its own is + or -.
    assert_eq!(stored("PIC S9(3)V9(2) VALUE -731.24 SIGN TRAILING SEPARATE"), b"73124-");
    assert_eq!(stored("PIC S9(3)V9(2) VALUE +731.24 SIGN LEADING SEPARATE"), b"+73124");
}

/// UG pp. 461-462: COMP is a digit in each byte; a sign has a byte of its own after them, 0Dh for
/// negative numbers and 0Ch for others. The examples NCU1, NCU2, NCS1 and NCS2.
#[test]
fn comp_has_a_digit_in_each_byte() {
    assert_eq!(stored("PIC 9(3)V9(2) VALUE 731.24 COMP"), [7, 3, 1, 2, 4]);
    assert_eq!(stored("PIC 9(3)V9(4) VALUE 23.45 COMPUTATIONAL"), [0, 2, 3, 4, 5, 0, 0]);
    assert_eq!(stored("PIC S9(3)V9(2) VALUE -731.24 COMP"), [7, 3, 1, 2, 4, 0x0D]);
    assert_eq!(stored("PIC S9(3)V9(4) VALUE 123.4567 COMP"), [1, 2, 3, 4, 5, 6, 7, 0x0C]);
}

/// UG p. 463: COMP-1 is a binary item of two bytes, the highest first, with a sign also without S;
/// the 9s do not change its size. As COMP-4 of two bytes (UG p. 168).
#[test]
fn comp_1_has_two_bytes() {
    assert_eq!(stored("PIC S9(4) VALUE +1000 COMP-1"), [0x03, 0xE8]);
    assert_eq!(stored("PIC S9(4) VALUE -1000 COMP-1"), [0xFC, 0x18]);
    assert_eq!(stored("PIC 9(4) VALUE 1000 COMP-1"), [0x03, 0xE8]);
    assert_eq!(stored("PIC 9 VALUE 7 COMPUTATIONAL-1"), [0x00, 0x07]);
}

/// UG pp. 466-469, Tables 43 and 44, BINARY-ALLOCATION=RM: 2 bytes for 1 to 4 digits, 4 for 5 to
/// 9, 8 for 10 to 18 and 16 for 19 to 30, the highest byte first, with or without a sign.
/// BINARY (n) has n bytes (LRM p. 140).
#[test]
fn binary_items_by_their_digits() {
    assert_eq!(stored("PIC 9 VALUE 1 BINARY"), [0, 1]);
    assert_eq!(stored("PIC S9(4) VALUE -2 COMP-4"), [0xFF, 0xFE]);
    assert_eq!(stored("PIC 9(5) VALUE 258 BINARY"), [0, 0, 1, 2]);
    assert_eq!(stored("PIC S9(9) VALUE 258 BINARY"), [0, 0, 1, 2]);
    assert_eq!(stored("PIC 9(10) VALUE 1 BINARY").len(), 8);
    assert_eq!(stored("PIC S9(18) VALUE 1 BINARY").len(), 8);
    assert_eq!(stored("PIC 9(19) VALUE 1 BINARY").len(), 16);
    assert_eq!(stored("PIC S9(30) VALUE -1 BINARY"), [0xFF; 16]);
    assert_eq!(stored("PIC 9(2) VALUE 95 BINARY (1)"), [0x5F]);
    // With fewer bytes than the picture needs a size error is by the bytes (LRM p. 143), but what
    // MOVE and arithmetic without ON SIZE ERROR store is not told.
    refused("01 N PIC 9(3) BINARY (1).", "MOVE 1 TO N.", "fewer bytes than its picture needs");
}

/// UG p. 464: COMP-3 has two digits in each byte and the sign in the last half, F without S;
/// examples NPP1 and NPS1 (UG p. 465).
#[test]
fn packed_decimal() {
    assert_eq!(stored("PIC 9(3)V9(3) VALUE 731.246 PACKED-DECIMAL"), [0x07, 0x31, 0x24, 0x6F]);
    assert_eq!(stored("PIC S9(3)V9(3) VALUE -731.246 COMP-3"), [0x07, 0x31, 0x24, 0x6D]);
}

/// LRM p. 144 and UG p. 472: COMP-6 has two digits in each byte and no sign; with an odd number of
/// them the half byte at the left holds none. A MOVE keeps the digits of the picture, and a
/// negative number is stored without its sign.
#[test]
fn comp_6() {
    assert_eq!(stored("PIC 9(4) VALUE 1234 COMP-6"), [0x12, 0x34]);
    assert_eq!(stored("PIC 9(3) VALUE 123 COMPUTATIONAL-6"), [0x01, 0x23]);
    assert_eq!(stored("PIC 9(3)V9(2) VALUE 731.24 COMP-6"), [0x07, 0x31, 0x24]);
    assert_eq!(size("01 N PIC 9(5) COMP-6."), 3);
    let after = |procedure: &str| {
        let out = shown("01 G.\n 05 N PIC 9(3) COMP-6.\n 05 E PIC X VALUE \"*\".", procedure);
        out[..out.iter().rposition(|b| *b == b'*').expect("the group is shown")].to_vec()
    };
    assert_eq!(after("MOVE 1234 TO N. DISPLAY G."), [0x02, 0x34]);
    assert_eq!(after("MOVE -56 TO N. DISPLAY G."), [0x00, 0x56]);
    assert_eq!(after("MOVE 120 TO N. ADD 3 TO N. DISPLAY G."), [0x01, 0x23]);
}

/// UG pp. 461-462: a MOVE to COMP keeps a digit in each byte, with the sign after them.
#[test]
fn moves_to_comp() {
    let after = |procedure: &str| {
        let out = shown("01 G.\n 05 N PIC S9(3) COMP.\n 05 E PIC X VALUE \"*\".", procedure);
        out[..out.iter().rposition(|b| *b == b'*').expect("the group is shown")].to_vec()
    };
    assert_eq!(after("MOVE -1234 TO N. DISPLAY G."), [2, 3, 4, 0x0D]);
    assert_eq!(after("MOVE 5 TO N. ADD 3 TO N. DISPLAY G."), [0, 0, 8, 0x0C]);
}

/// LRM pp. 139-140: SYNCHRONIZED puts an item of any usage on an even byte, and pads one of an odd
/// length, which the rules cannot say; such items are refused, not put where they may not be.
#[test]
fn synchronized() {
    refused("01 G.\n 05 A PIC X.\n 05 N PIC X(3) SYNC.", "MOVE G TO G.", "the length of G is not known");
}

/// LRM p. 145: a pointer has 24 bytes; UG p. 168: an index data item has 4.
#[test]
fn pointers_and_indexes() {
    assert_eq!(size("01 N USAGE POINTER."), 24);
    assert_eq!(size("01 N USAGE INDEX."), 4);
}

/// LRM p. 199: a declarative for INPUT is for the files which are open in that mode or being opened
/// in it; such programs are no longer refused for the lack of the rule.
#[test]
fn declaratives_for_modes() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                  SELECT F ASSIGN TO \"F\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nPROCEDURE DIVISION.\n\
                  DECLARATIVES.\nERRORS SECTION.\nUSE AFTER STANDARD ERROR PROCEDURE ON INPUT.\nE1.\nEXIT.\nEND DECLARATIVES.\n\
                  M SECTION.\nM1.\nSTOP RUN.\n";
    lowered_source(source).unwrap();
}

/// LRM pp. 151-152: RM/COBOL has the communication description, so it is not refused for that.
#[test]
fn communication() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nCOMMUNICATION SECTION.\nCD C FOR INPUT.\n\
                  01 M PIC X(87).\nPROCEDURE DIVISION.\nM1.\nSTOP RUN.\n";
    lowered_source(source).unwrap();
}

/// What the rules do not tell is refused with the name of the rule. With only those of RM/COBOL
/// every program is, as its arithmetic is not told of (LRM p. 201; UG p. 448).
#[test]
fn unknown_rules() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nSTOP RUN.\n";
    let model = analyzed(source, Options::of(Dialect::Rm));
    let errors = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false }).unwrap_err();
    let expected = "it is not known how RM executes programs: there are no rules for run.arithmetic";
    assert!(errors[0].text.starts_with(expected), "{}", errors[0].text);
    // COMP-6 has no sign (LRM p. 144).
    refused("01 N PIC S9(3) COMP-6.", "MOVE 1 TO N.", "has USAGE COMP-6, which has no sign");
}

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
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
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

/// UG p. 466: of a binary item without a sign "the most significant bit is not indicative of the sign. The value is always
/// interpreted as a positive number". Of 16 bytes, for 19 to 30 digits (Table 43), such a number is refused (T0655).
#[test]
fn sixteen_bytes_without_a_sign() {
    let data = "01 N PIC 9(19) BINARY.\n01 X REDEFINES N PIC X(16).\n01 G.\n 05 M PIC 9(30).";
    // 2 ** 120 - 1 is 1329227995784915872903807060280344575.
    assert_eq!(shown(data, "MOVE HIGH-VALUES TO X. MOVE LOW-VALUES TO X(1:1). MOVE N TO M. DISPLAY G."), b"995784915872903807060280344575\n");
    let out = String::from_utf8(shown(data, "MOVE HIGH-VALUES TO X. MOVE N TO M. DISPLAY G.")).unwrap();
    assert!(out.contains(cobaltite_runtime::HIGHEST_BIT), "{out}");
}

/// LRM pp. 139-140: SYNCHRONIZED puts an item of any usage on an even byte; one of an odd length gets a FILLER byte after it
/// (LEFT, or neither) or before it (RIGHT). USAGE INDEX is so without the clause (LRM pp. 140, 145).
#[test]
fn synchronized_on_even_bytes() {
    let after_one = |description: &str| {
        let out = shown(&format!("01 G.\n 05 A PIC X VALUE \"a\".\n 05 N {description}.\n 05 E PIC X VALUE \"*\"."), "DISPLAY G.");
        out.iter().rposition(|b| *b == b'*').expect("the group is shown")
    };
    assert_eq!(after_one("PIC X(3) VALUE \"bbb\""), 4);
    assert_eq!(after_one("PIC X(3) VALUE \"bbb\" SYNC"), 6);
    assert_eq!(after_one("PIC X(4) VALUE \"bbbb\" SYNC"), 6);
    assert_eq!(after_one("PIC S9(4) VALUE 1 BINARY SYNC"), 4);
    let out = shown("01 G.\n 05 A PIC X(2) VALUE \"aa\".\n 05 N PIC X(3) VALUE \"bbb\" SYNC RIGHT.\n 05 E PIC X VALUE \"*\".", "DISPLAY G.");
    assert_eq!((&out[3..6], out[6]), (&b"bbb"[..], b'*'));
    // Not on a group (LRM p. 139); where the FILLER byte goes for the first item of a group is the point UDT050.
    refused("01 G SYNC.\n 05 A PIC X.", "DISPLAY A.", "G is a group and has SYNCHRONIZED");
    refused("01 G.\n 05 A PIC X.\n 05 H.\n  10 N PIC 9 BINARY SYNC.", "DISPLAY A.", "(UDT050 unspecified.data.sync-filler-in-group-rm, unknown: ");
    // Each occurrence has a FILLER byte of its own (LRM pp. 139-140), which Cobaltite does not do.
    refused("01 G.\n 05 A PIC X(3) SYNC OCCURS 2.", "DISPLAY G.", "not supported: A with both OCCURS and SYNCHRONIZED and an odd length");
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

/// What a run of these programs shows; the first one is executed.
#[track_caller]
fn ran(source: &str) -> String {
    let mut out = Vec::new();
    match run(&lowered_source(source).unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(format!("error: {text}").bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A program SUB with this header and procedure, called by one which has an item G of 3 digits,
/// at first 111, and shows it after `call`.
fn giving(call: &str, header: &str, procedure: &str) -> String {
    ran(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 A PIC 9(3) VALUE 5.\n01 G PIC 9(3) VALUE 111.\nPROCEDURE DIVISION.\n{call}\nDISPLAY G.\nSTOP RUN.\n\
         END PROGRAM MAIN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n\
         01 X PIC 9(3).\n01 Y PIC 9(3).\n01 Z PIC 9(3).\nPROCEDURE DIVISION {header}.\n{procedure}\nEXIT PROGRAM.\n\
         END PROGRAM SUB.\n"
    ))
}

/// LRM pp. 189-191 and 283: GIVING (or RETURNING) of CALL and of the header is one more argument
/// BY REFERENCE, after those of USING. Without it in the header the item of the CALL is not
/// changed; without it in the CALL, the program can use its item only as the operand of ADDRESS
/// OF, which is NULL.
#[test]
fn giving_by_reference() {
    let sets = "ADD X TO Y.";
    assert_eq!(giving("CALL \"SUB\" USING A GIVING G.", "USING X GIVING Y", sets), "116\n");
    assert_eq!(giving("CALL \"SUB\" USING A RETURNING G.", "USING X RETURNING Y", sets), "116\n");
    assert_eq!(giving("CALL \"SUB\" GIVING G.", "GIVING Y", "MOVE 7 TO Y."), "007\n");
    // GIVING or RETURNING can be before USING in the header (p. 189).
    assert_eq!(giving("CALL \"SUB\" USING A GIVING G.", "GIVING Y USING X", sets), "116\n");
    assert_eq!(giving("CALL \"SUB\" USING A GIVING G.", "RETURNING Y USING X", sets), "116\n");
    // The CALL has fewer arguments of USING than the header: the item of GIVING still goes to Y.
    assert_eq!(giving("CALL \"SUB\" USING A GIVING G.", "USING X Z GIVING Y", sets), "116\n");
    // The header has no GIVING.
    assert_eq!(giving("CALL \"SUB\" USING A GIVING G.", "USING X", "MOVE 9 TO X."), "111\n");
    // The CALL has no GIVING.
    assert_eq!(giving("CALL \"SUB\" USING A.", "USING X GIVING Y", "IF ADDRESS OF Y = NULL DISPLAY \"NULL\"."), "NULL\n111\n");
    // More arguments of USING than the header has before GIVING.
    let more = giving("CALL \"SUB\" USING A A GIVING G.", "USING X GIVING Y", sets);
    assert!(more.contains("SUB is called with 2 arguments, but has 1 parameters before GIVING"), "{more}");
}

/// LRM p. 145: a pointer has 24 bytes; UG p. 168: an index data item has 4.
#[test]
fn pointers_and_indexes() {
    assert_eq!(size("01 N USAGE POINTER."), 24);
    assert_eq!(size("01 N USAGE INDEX."), 4);
}

/// HRLHLHDRMF01U922 and RM/COBOL Language Reference 12, p. 424: STOP RUN with an integer data item or an integer literal
/// sets RETURN-CODE from it and ends the run.
#[test]
fn stop_run_with_an_integer_hrlhlhdrmf01u922() {
    let returns = |data: &str, procedure: &str| {
        let programs = lowered(data, procedure).unwrap();
        let mut out = Vec::new();
        let mut err = Vec::new();
        match run(&programs, &mut out, &mut err) {
            Ok(code) => (code, String::from_utf8(out).unwrap()),
            Err(f) => panic!("{f:?}"),
        }
    };
    let data = "01 N PIC 9(3) VALUE 5.";
    assert_eq!(returns(data, "    STOP RUN 7."), (7, String::new()));
    assert_eq!(returns(data, "    STOP RUN N."), (5, String::new()));
    assert_eq!(returns(data, "    STOP RUN N.\n    DISPLAY \"NO\"."), (5, String::new()));
    let d = format!("{data}\n01 X PIC X(2) VALUE \"AB\".");
    for procedure in ["    STOP RUN X.", "    STOP RUN \"AB\"."] {
        let errors = lowered(&d, procedure).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("is not an integer data item or an integer literal") && e.contains("HRLHLHDRMF01U922")), "{procedure}: {errors:?}");
    }
    // RM/COBOL Language Reference 12, p. 424: the usage of identifier-1 must be DISPLAY.
    let comp = format!("{data}\n01 B PIC S9(4) COMP VALUE 5.");
    let errors = lowered(&comp, "    STOP RUN B.").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("USAGE DISPLAY") && e.contains("p. 424")), "{errors:?}");
}

/// HRLHLHDRMF01U913: with RM the bounds of table subscripts are not checked (RM/COBOL Language Reference 12, p. 181, gives
/// the result to the programmer). Cobaltite ends the program for a subscript out of range in any case.
#[test]
fn subscripts_out_of_range_hrlhlhdrmf01u913() {
    let out = shown("01 T.\n    05 E PIC X OCCURS 3.\n01 J PIC 9 VALUE 4.", "    DISPLAY E(J).");
    let shown = String::from_utf8_lossy(&out);
    assert!(shown.contains("a subscript of E is 4, and has to be from 1 to 3"), "{shown}");
}

/// HRLHLHDRMF01U920 and sjz1742952238557: a procedure-name may be the same as a data-name.
#[test]
fn procedure_name_same_as_data_name_hrlhlhdrmf01u920() {
    let out = shown("01 X PIC X(3) VALUE \"abc\".", "    DISPLAY X\n    PERFORM X\nX.\n    DISPLAY \"P\".");
    assert_eq!(String::from_utf8(out).unwrap(), "abc\nP\n");
}

/// RM/COBOL Language Reference 12, p. 120: a data-name after OCCURS ... DEPENDING ON which is not defined in the Data
/// Division is assumed in the Working-Storage Section, as PIC 9(9) BINARY(4) (p. 69 and others; sjz1742952238557 for
/// DIALECT"RM").
#[test]
fn implicit_data_name_occurs_depending_on_lrm_p120() {
    let data = "01 TBL.\n    05 EL PIC X OCCURS 1 TO 3 TIMES DEPENDING ON K.";
    let out = shown(data, "    MOVE 2 TO K\n    MOVE \"b\" TO EL(2)\n    DISPLAY EL(2).");
    assert_eq!(String::from_utf8(out).unwrap(), "b\n");
}

/// RM/COBOL Language Reference 12, pp. 79, 80 and User's Guide p. 70: ASSIGN TO PRINTER without a name assigns the file
/// to its SELECT name, DISC and PRINTER with a name ignore the device, PRINTER1 is a data-name (not a printer), a
/// data-name after ASSIGN which is not declared is an item of PIC X(256), and a qualified data-name is an item too;
/// "PRINTER?" is a file access name (a literal or data-name), not a device (User's Guide p. 342).
#[test]
fn assigned_devices_and_implicit_assign_name_lrm_p79_p80() {
    let source = |select: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             {select}\nDATA DIVISION.\nFILE SECTION.\nFD P.\n01 RP PIC X.\nPROCEDURE DIVISION.\n    STOP RUN.\n"
        )
    };
    let assigned = |select: &str| {
        let programs = lowered_source(&source(select)).unwrap_or_else(|errors| panic!("{select}: {errors:?}"));
        programs[0].files[0].assigned.clone()
    };
    let qualified = |assign: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT P {assign}\nDATA DIVISION.\nFILE SECTION.\nFD P.\n01 RP PIC X.\nWORKING-STORAGE SECTION.\n\
             01 REC.\n    05 FILE-NAME PIC X(8).\nPROCEDURE DIVISION.\n    STOP RUN.\n"
        );
        let programs = lowered_source(&source).unwrap_or_else(|errors| panic!("{assign}: {errors:?}"));
        programs[0].files[0].assigned.clone()
    };
    let text = |operand: &cobaltite_ir::Operand| match operand {
        cobaltite_ir::Operand::Text(t) => String::from_utf8(t.clone()).unwrap(),
        other => panic!("not a text: {other:?}"),
    };
    let item = |operand: &cobaltite_ir::Operand| match operand {
        cobaltite_ir::Operand::Item(p) => p.name.clone(),
        other => panic!("not an item: {other:?}"),
    };
    let select = |assign: &str| format!("    SELECT P {assign}");
    assert_eq!(text(&assigned(&select("ASSIGN TO PRINTER."))), "P");
    assert_eq!(text(&assigned(&select("ASSIGN TO PRINTER \"out.txt\"."))), "out.txt");
    assert_eq!(text(&assigned(&select("ASSIGN TO DISC \"disk.dat\"."))), "disk.dat");
    assert_eq!(text(&assigned(&select("ASSIGN TO \"PRINTER?\"."))), "PRINTER?");
    assert_eq!(item(&assigned(&select("ASSIGN TO PRINTER1."))), "PRINTER1");
    assert_eq!(item(&assigned(&select("ASSIGN TO FILE-NAME."))), "FILE-NAME");
    assert_eq!(item(&assigned(&select("ASSIGN TO DISC FILE-NAME."))), "FILE-NAME");
    assert_eq!(item(&qualified("ASSIGN TO DISC FILE-NAME OF REC.")), "FILE-NAME");
    assert_eq!(item(&qualified("ASSIGN TO FILE-NAME OF REC.")), "FILE-NAME");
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

/// What a program shows with the rules of RM/COBOL alone (rules/RM-run.toml), or why it is refused.
fn ran_by_rm(data: &str, procedure: &str) -> Result<String, Vec<String>> {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n"
    );
    let model = analyzed(&source, Options::of(Dialect::Rm));
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false });
    let programs = programs.map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())?;
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(format!("error: {text}").bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    Ok(String::from_utf8_lossy(&out).into_owned())
}

#[track_caller]
fn refused_by_rm(data: &str, procedure: &str, expected: &str) {
    let errors = ran_by_rm(data, procedure).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

/// No rule which every program needs is unknown any more, so programs run with the rules of RM/COBOL
/// alone: data without a VALUE has the fill character, a space (UG pp. 205, 367); LENGTH OF is an
/// integer (LRM p. 17); ROUNDED (LRM pp. 201-202); and arithmetic which only adds, subtracts and
/// multiplies with at most 30 digits, which RM/COBOL computes exactly as it guarantees 36 (UG p. 448).
#[test]
fn programs_run_with_the_rules_of_rm_ug448() {
    let data = "01 A PIC X(3).\n01 N PIC 9(3) VALUE 5.\n01 M PIC 9(5)V99 VALUE 1.25.\n01 R PIC 9(7)V99.";
    let procedure = "DISPLAY \"[\" A \"]\".\nADD 1 TO N.\nDISPLAY N.\nCOMPUTE R ROUNDED = M * 3 + N - 0.005.\nDISPLAY R.\n\
                     MOVE LENGTH OF A TO N.\nDISPLAY N.\nIF N + 1 > 3 DISPLAY \"MORE\" END-IF.\nMULTIPLY 2 BY N.\nDISPLAY N.";
    assert_eq!(ran_by_rm(data, procedure).unwrap(), "[   ]\n006\n000000975\n003\nMORE\n006\n");
}

/// The arithmetic which the manuals do not tell is refused with run.arithmetic: how many decimals a
/// quotient keeps and how intermediate results are cut (LRM pp. 200-205, 292, 316), of which 36 digits are
/// guaranteed, and 18 of exponentiation (UG p. 448).
#[test]
fn arithmetic_not_told_lrm_p201() {
    let data = "01 M PIC 9(5)V99 VALUE 1.25.\n01 R PIC 9(7)V99.\n01 N PIC 9(3).\n01 B PIC 9(30) VALUE 1.";
    refused_by_rm(data, "COMPUTE R = M / 3.", "there is no rule for run.arithmetic, and it divides");
    refused_by_rm(data, "DIVIDE 3 INTO M.", "there is no rule for run.arithmetic, and it divides");
    refused_by_rm(data, "DIVIDE M BY 3 GIVING R REMAINDER N.", "there is no rule for run.arithmetic");
    refused_by_rm(data, "COMPUTE R = M ** 2.", "there is no rule for run.arithmetic, and it raises to a power");
    refused_by_rm(data, "ADD 1 TO B.", "there is no rule for run.arithmetic, and a result can have more than 30 digits");
    refused_by_rm(data, "IF M / 2 > 1 DISPLAY \"MORE\" END-IF.", "there is no rule for run.arithmetic, and it divides");
}

/// "results are undefined" where a numeric item does not hold a number (LRM p. 203): the program ends.
#[test]
fn incompatible_data_lrm_p203() {
    let shown = ran_by_rm("01 G.\n 05 D PIC 9(3).", "MOVE \"1A3\" TO G.\nADD 1 TO D.\nDISPLAY D.").unwrap();
    assert!(shown.starts_with("error: "), "{shown}");
}

/// An index data item "can be part of a group that is referred to in a MOVE statement ..., in which case, no
/// conversion will take place" (LRM p. 145), but its bytes are not told: a group which holds one, and an item
/// which redefines it, are refused where they are used; the index data item itself runs.
#[test]
fn bytes_of_index_data_items_lrm_p145() {
    let data = "01 G.\n 05 I INDEX.\n 05 A PIC X.\n01 H REDEFINES G PIC X(5).\n01 J INDEX.\n01 T.\n 05 E PIC X OCCURS 3 INDEXED BY K.\n01 N PIC 9.";
    let expected = "here, as its bytes are those of the index data item I";
    refused_by_rm(data, "MOVE G TO T.", expected);
    refused_by_rm(data, "DISPLAY G.", expected);
    refused_by_rm(data, "DISPLAY H.", expected);
    let shown = ran_by_rm(data, "SET K TO 2.\nSET J TO K.\nSET I TO J.\nSET K TO I.\nSET N TO K.\nMOVE \"Z\" TO A.\nDISPLAY N A.");
    assert_eq!(shown.unwrap(), "2Z\n");
}

/// RETURN-CODE is PICTURE S9999 COMP-4 (LRM p. 21), and COMP-4 holds the digits of its picture.
#[test]
fn return_code_lrm_p21() {
    assert_eq!(ran_by_rm("01 N PIC 9(5).", "MOVE 12345 TO RETURN-CODE.\nMOVE RETURN-CODE TO N.\nDISPLAY N.").unwrap(), "02345\n");
}

/// What depends on a rule which the manuals do not tell is refused with its name (rules/RM-run.toml).
#[test]
fn refused_where_a_rule_is_not_told() {
    // COMP-5 has the size errors of BINARY, by its picture, and no sign without S (LRM pp. 143-144).
    refused_by_rm("01 C PIC 9(4) COMP-5.", "MOVE 1 TO C.", "there is no rule for run.comp-5");
    // Whether the case of a name counts when CALL matches it (UG p. 240; LRM p. 21).
    refused_by_rm("01 A PIC X.", "CALL \"SUB\".", "there is no rule for run.program-names");
    refused_by_rm("01 A PIC X.", "CANCEL \"SUB\".", "there is no rule for run.program-names");
    // The end of the input ends the run (UG p. 44).
    refused_by_rm("01 A PIC X(3).", "ACCEPT A.", "there is no rule for run.accept");
    // DISPLAY shows the bytes of a number as they are (LRM pp. 301, 306); those of a number without a sign
    // of USAGE DISPLAY are its digits, which every value of the rule shows.
    refused_by_rm("01 S PIC S9(3) VALUE -12.", "DISPLAY S.", "there is no rule for run.display-numbers");
    refused_by_rm("01 S PIC 9(3) COMP-3 VALUE 12.", "DISPLAY S.", "there is no rule for run.display-numbers");
    assert_eq!(ran_by_rm("01 S PIC 9(3)V9 VALUE 12.5.", "DISPLAY S.").unwrap(), "0125\n");
    // The fill character is in EXTERNAL records too (UG pp. 205, 367).
    refused_by_rm("01 E PIC X(4) EXTERNAL.", "DISPLAY E.", "the EXTERNAL record E, which RM/COBOL fills with its fill character");
}

/// Every file depends on five rules which the manuals leave unknown (LRM pp. 80, 105-106, 379, 440;
/// UG pp. 248, 419): files are refused, with their names.
#[test]
fn files_not_told() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                  SELECT F ASSIGN TO \"F\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nPROCEDURE DIVISION.\nM1.\nSTOP RUN.\n";
    let model = analyzed(source, Options::of(Dialect::Rm));
    let errors = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false }).unwrap_err();
    let expected = "it is not known how RM executes the file F: there are no rules for run.files.assigned-name, run.files.length-of-record, \
                    run.files.rest-of-area, run.files.status and run.files.record-contains";
    assert!(errors.iter().any(|e| e.text == expected), "{errors:?}");
    // COMP-6 has no sign (LRM p. 144).
    refused("01 N PIC S9(3) COMP-6.", "MOVE 1 TO N.", "has USAGE COMP-6, which has no sign");
}

/// What `procedure` shows with these items, in a program "Regs" whose statements are in the
/// paragraph P-ONE of the section MAIN-S. R is numeric edited, to show the numbers.
fn registers(procedure: &str) -> String {
    ran(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"Regs\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 T.\n 05 E PIC X OCCURS 3.\n01 N PIC 9 VALUE 2.\n01 V.\n 05 F PIC X OCCURS 1 TO 5 DEPENDING ON N.\n\
         01 A PIC X(3) VALUE \"ABC\".\n01 H PIC X(3).\n01 B PIC S9(4) BINARY (2).\n01 P PIC S9(2) COMP-3.\n\
         01 U PIC 9(3) COMP-6.\n01 Z PIC S9(3)V9 VALUE -12.5.\n01 R PIC -9(6).99.\n\
         LINKAGE SECTION.\n01 L PIC X(3).\n\
         PROCEDURE DIVISION.\nMAIN-S SECTION.\nP-ONE.\n{procedure}\nSTOP RUN.\n"
    ))
}

/// LRM p. 14: COUNT is the number of occurrences, by DEPENDING ON if there is one; COUNT-MAX and
/// COUNT-MIN those of OCCURS, all three the same for a fixed table.
#[test]
fn count_registers() {
    let shows = |what: &str| registers(&format!("MOVE {what} TO R. DISPLAY R."));
    assert_eq!(shows("COUNT OF E"), " 000003.00\n");
    assert_eq!(shows("COUNT-MIN IN E"), " 000003.00\n");
    assert_eq!(shows("COUNT-MAX OF F"), " 000005.00\n");
    assert_eq!(shows("COUNT-MIN OF F"), " 000001.00\n");
    assert_eq!(shows("COUNT OF F"), " 000002.00\n");
    assert_eq!(registers("MOVE 4 TO N. MOVE COUNT OF F TO R. DISPLAY R."), " 000004.00\n");
    refused("01 A PIC X.", "DISPLAY COUNT OF A.", "A after COUNT has no OCCURS");
}

/// LRM pp. 15-20 and Tables 3 and 4: HIGHEST-VALUE and LOWEST-VALUE by the picture, unless the
/// bytes hold less; MAX-VALUE and MIN-VALUE by the bytes. Unsigned items have ZERO as the least,
/// alphanumeric ones HIGH-VALUES and LOW-VALUES.
#[test]
fn value_registers() {
    let shows = |what: &str| registers(&format!("MOVE {what} TO R. DISPLAY R."));
    // PIC S9(4) BINARY (2).
    assert_eq!(shows("HIGHEST-VALUE OF B"), " 009999.00\n");
    assert_eq!(shows("MAX-VALUE OF B"), " 032767.00\n");
    assert_eq!(shows("LOWEST-VALUE OF B"), "-009999.00\n");
    assert_eq!(shows("MIN-VALUE OF B"), "-032768.00\n");
    // PIC S9(2) COMP-3: two bytes, three digits.
    assert_eq!(shows("HIGHEST-VALUE OF P"), " 000099.00\n");
    assert_eq!(shows("MAX-VALUE OF P"), " 000999.00\n");
    assert_eq!(shows("MIN-VALUE OF P"), "-000999.00\n");
    // PIC 9(3) COMP-6: two bytes, four digits, no sign.
    assert_eq!(shows("HIGHEST-VALUE OF U"), " 000999.00\n");
    assert_eq!(shows("MAX-VALUE OF U"), " 009999.00\n");
    assert_eq!(shows("LOWEST-VALUE OF U"), " 000000.00\n");
    assert_eq!(shows("MIN-VALUE OF U"), " 000000.00\n");
    // PIC S9(3)V9, one digit in a byte.
    assert_eq!(shows("HIGHEST-VALUE OF Z"), " 000999.90\n");
    assert_eq!(shows("MIN-VALUE OF Z"), "-000999.90\n");
    // LRM p. 19: MOVE cuts the digits, and COMPUTE without ON SIZE ERROR keeps what the bytes hold (run.size-error-binary =
    // "bytes"); beyond them, and for other items, the value is undefined (LRM p. 202), and the program ends.
    assert_eq!(registers("MOVE MAX-VALUE OF B TO B. MOVE B TO R. DISPLAY R."), " 002767.00\n");
    assert_eq!(registers("COMPUTE B = MAX-VALUE OF B. MOVE B TO R. DISPLAY R."), " 032767.00\n");
    assert_eq!(registers("MOVE 9999 TO B. ADD 20000 TO B. MOVE B TO R. DISPLAY R."), " 029999.00\n");
    let ended = registers("MOVE 9999 TO B. ADD 30000 TO B. DISPLAY \"NOT HERE\".");
    assert!(ended.contains("a size error without ON SIZE ERROR, where the result does not fit the bytes of the binary target") && ended.contains("LRM pp. 19-20, 202"), "{ended}");
    let ended = registers("COMPUTE P = 999 + 1. DISPLAY \"NOT HERE\".");
    assert!(ended.contains("a size error without ON SIZE ERROR, after which") && ended.contains("RM/COBOL: LRM p. 202"), "{ended}");
    let high = "MOVE HIGHEST-VALUE OF A TO H. IF H = HIGH-VALUES DISPLAY \"HIGH\" END-IF.\n\
                MOVE MIN-VALUE OF A TO H. IF H = LOW-VALUES DISPLAY \"LOW\" END-IF.";
    assert_eq!(registers(high), "HIGH\nLOW\n");
}

/// LRM p. 16: INITIAL-VALUE is the literal of VALUE, or else ZERO, SPACES or NULL.
#[test]
fn initial_value_register() {
    assert_eq!(registers("MOVE \"XYZ\" TO A. MOVE INITIAL-VALUE OF A TO H. DISPLAY H \"|\"."), "ABC|\n");
    assert_eq!(registers("MOVE INITIAL-VALUE OF Z TO R. DISPLAY R."), "-000012.50\n");
    assert_eq!(registers("MOVE 5 TO B. MOVE INITIAL-VALUE OF B TO R. DISPLAY R."), " 000000.00\n");
    assert_eq!(registers("MOVE \"Q\" TO H. MOVE INITIAL-VALUE OF H TO H. DISPLAY H \"|\"."), "   |\n");
    refused("01 A PIC X(3).", "DISPLAY INITIAL-VALUE OF A(1:2).", "A(1:2) after INITIAL-VALUE cannot have reference modification");
    refused("01 N PIC ZZ9.", "MOVE INITIAL-VALUE OF N TO N.", "INITIAL-VALUE of N, which is numeric edited and has no VALUE");
}

/// LRM p. 21: PROCEDURE-NAME is the name of the paragraph, of the section or both, in upper case;
/// PROGRAM-ID is the name of the program, as the literal has it. LRM p. 17: LENGTH IN is LENGTH
/// OF; p. 14 and p. 406: ADDRESS IN is ADDRESS OF.
#[test]
fn names_lengths_and_addresses() {
    let names = "DISPLAY PROCEDURE-NAME OF PARAGRAPH. DISPLAY PROCEDURE-NAME IN SECTION.\n\
                 DISPLAY PROCEDURE-NAME OF PROCEDURE. DISPLAY PROGRAM-ID.";
    assert_eq!(registers(names), "P-ONE\nMAIN-S\nP-ONE IN MAIN-S\nRegs\n");
    assert_eq!(registers("MOVE LENGTH IN A TO R. DISPLAY R."), " 000003.00\n");
    assert_eq!(registers("SET ADDRESS IN L TO ADDRESS IN A. DISPLAY L."), "ABC\n");
    assert_eq!(registers("IF ADDRESS IN L = NULL DISPLAY \"NULL\" END-IF."), "NULL\n");
}

/// What `procedure` shows with S, "  Ab12  ", and the pattern P, "Ab\d+" and spaces.
fn like(procedure: &str) -> String {
    ran(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 S PIC X(8) VALUE \"  Ab12  \".\n01 P PIC X(10) VALUE \"Ab\\d+\".\n\
         PROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n"
    ))
}

/// LRM pp. 209-217: LIKE matches all of the subject, or without its leading or trailing spaces with
/// TRIMMED, against a regular expression; trailing spaces of a pattern in an item are not part of
/// it (UG p. 355); a pattern in an item which is not one makes the condition false, a literal one
/// is an error.
#[test]
fn like_condition() {
    assert_eq!(like("IF \"ABC\" LIKE \"A.C\" DISPLAY \"1\" END-IF."), "1\n");
    assert_eq!(like("IF S LIKE \"Ab12\" DISPLAY \"no\" ELSE DISPLAY \"2\" END-IF."), "2\n");
    assert_eq!(like("IF S LIKE TRIMMED \"Ab[0-9]+\" DISPLAY \"3\" END-IF."), "3\n");
    assert_eq!(like("IF S IS LIKE TRIMMED LEFT \"Ab12 *\" DISPLAY \"4\" END-IF."), "4\n");
    assert_eq!(like("IF S NOT LIKE TRIMMED RIGHT \"Ab12\" DISPLAY \"5\" END-IF."), "5\n");
    assert_eq!(like("IF S LIKE TRIMMED CASE-INSENSITIVE \"AB12\" DISPLAY \"6\" END-IF."), "6\n");
    assert_eq!(like("IF S LIKE TRIMMED CASE-SENSITIVE \"AB12\" DISPLAY \"no\" ELSE DISPLAY \"7\" END-IF."), "7\n");
    assert_eq!(like("IF S LIKE TRIMMED P DISPLAY \"8\" END-IF."), "8\n");
    assert_eq!(like("MOVE \"(A\" TO P. IF S LIKE P DISPLAY \"no\" ELSE DISPLAY \"9\" END-IF."), "9\n");
    refused("01 A PIC X.", "IF A LIKE \"(A\" DISPLAY A END-IF.", "the pattern of LIKE is not valid");
    refused("01 N PIC 9.", "IF N LIKE \"1\" DISPLAY N END-IF.", "the subject of LIKE has to be an alphanumeric item");
    // Whether the letters of 80h to FFh have another case the manual does not tell.
    let unknown = like("IF X\"E9\" LIKE CASE-INSENSITIVE X\"C9\" DISPLAY \"no\" END-IF.");
    assert!(unknown.contains("depends on whether CASE-INSENSITIVE"), "{unknown}");
}

/// LRM p. 73: a symbolic character is the character at its place, from 1 on, in the order of the
/// bytes, or in the alphabet after IN; p. 26: it is a figurative constant, also after ALL.
#[test]
fn symbolic_characters() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n\
                  ALPHABET BACKWARDS IS \"ZYX\"\n\
                  SYMBOLIC CHARACTERS STAR PLUS-SIGN ARE 43 44\n\
                  SYMBOLIC CHARACTER LAST-ONE IS 1 IN BACKWARDS.\n\
                  DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 H PIC X(3).\n\
                  PROCEDURE DIVISION.\nMOVE ALL STAR TO H. DISPLAY H \"|\" PLUS-SIGN \"|\" LAST-ONE.\n\
                  MOVE STAR TO H. IF H = ALL STAR DISPLAY \"ALL\" END-IF.\nSTOP RUN.\n";
    assert_eq!(ran(source), "***|+|Z\nALL\n");
}

/// LRM p. 22 and UG p. 334: WHEN-COMPILED is "hh.mm.ssMmm dd, yyyy" by default (OSVS), such as
/// "15.21.39Apr 23, 2008"; the program is compiled when the run starts here.
#[test]
fn when_compiled_register() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(22).\n\
                  PROCEDURE DIVISION.\nMOVE WHEN-COMPILED TO W. DISPLAY W \"|\".\n\
                  IF W LIKE TRIMMED \"\\d\\d\\.\\d\\d\\.\\d\\d(Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) \\d\\d, \\d{4}\"\n\
                  DISPLAY \"OSVS\" END-IF.\nSTOP RUN.\n";
    let out = ran(source);
    let (shown, rest) = out.split_once('|').expect("W is shown");
    assert_eq!(shown.len(), 22, "{out}");
    assert!(shown.ends_with("  "), "20 characters: {out}");
    assert_eq!(rest, "\nOSVS\n", "{out}");
}

/// "If the SIZE ERROR phrase is not specified ...: The values of resultant identifiers for which a size error condition
/// exists are undefined ... and the NOT SIZE ERROR phrase, if specified, is ignored" (LRM p. 202): NOT ON SIZE ERROR
/// alone ends the program at a size error of a DISPLAY item as no phrase does.
#[test]
fn not_on_size_error_alone_p202() {
    let data = "01 D PIC 99 VALUE 13.";
    let ended = String::from_utf8(shown(data, "ADD 150 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD DISPLAY D.")).unwrap();
    assert!(ended.starts_with("not supported: a size error without ON SIZE ERROR, ") && ended.contains("RM/COBOL: LRM p. 202"), "{ended}");
    assert_eq!(shown(data, "ADD 1 TO D NOT ON SIZE ERROR DISPLAY 'NOT' END-ADD DISPLAY D."), b"NOT\n14\n");
}

/// The order of the machine is assumed for RM/COBOL too (LRM pp. 143-144), but only COMP-5, pointers and the like have it, which need rules that its
/// manuals do not give: it is not told for BINARY, nor for GIVING of the header, which is one more argument by reference (LRM pp. 189-191).
#[test]
fn byte_order_is_not_told_for_giving_by_reference() {
    let giving = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 Y PIC 9(3).\nPROCEDURE DIVISION GIVING Y.\nMOVE 7 TO Y.\nEXIT PROGRAM.\n";
    for programs in [lowered_source(giving), lowered("01 A PIC 9(4) BINARY VALUE 1.", "ADD 1 TO A.")] {
        assert!(!programs.unwrap_or_else(|e| panic!("{e:?}"))[0].unsettled.contains("run.byte-order"));
    }
}

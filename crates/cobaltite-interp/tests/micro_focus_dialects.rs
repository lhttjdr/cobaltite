//! What DIALECT of Micro Focus sets by the pages of each product, driven through programs (T0401): the pages of the dialects
//! (HRCDRHCDIRB0 to BC, GUID-890698BF for DOSVS) of the Japanese Enterprise Developer 2.1 to 5.0 differ from those of 11.0,
//! and so do the names of the dialect of COBOL/370 in RECMODE (HRCDRHCDIR5H) and PERFORM-TYPE (HRCDRHCDIR53). See
//! `MF_DIALECT_CHANGES` of cobaltite-rules.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

/// The programs of `source` (fixed format) under the syntax `syntax`, with `outside` as the directives from outside the
/// source.
fn lowered(source: &str, syntax: &str, outside: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
    let lines: Vec<String> = outside.iter().map(|l| l.to_string()).collect();
    let directives = std::sync::Arc::new(cobaltite_semantics::Directives::gather(&std::env::temp_dir(), None, None, &lines).unwrap());
    let options = Options { rules, directives, byte_order_mark: Some(false), ..Options::of(Dialect::MicroFocus) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn at(source: &str, syntax: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered(source, syntax, &[])
}

/// What the programs show, or how they fail.
#[track_caller]
fn shown(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>) -> String {
    let mut out = Vec::new();
    match run(&programs.unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// A program in fixed format, with `$SET options` before it if there are any.
fn fixed(options: &str, data: &str, procedure: &str) -> String {
    let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    set + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN."))
}

/// Refused before anything runs, with `expected` among the errors.
#[track_caller]
fn refused(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>, expected: &str) {
    let errors = programs.map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{expected}: {errors:?}");
}

/// HRCDRHCDIRB7: DIALECT"MF" sets FASTINIT from 3.0 on, not in 2.1 to 2.3 Update 2, whose page has neither FASTINIT nor
/// NOFASTINIT, so that a FASTINIT or NOFASTINIT before it stays. With FASTINIT INITIALIZE gives the other elements of a table
/// the FILLER of the first (HRLHLHPDF90B, GUID-4ADDAE29). In 2.1 to 2.2 Update 1 it also sets COMP5-BYTE-ORDER"NATIVE", the
/// default (HRCDRHCDIRCD), which changes nothing.
#[test]
fn dialect_mf_sets_fastinit_from_3_0_hrcdrhcdirb7() {
    let data = "01 T.\n  05 TE OCCURS 3.\n    10 FILLER PIC X.\n    10 TX PIC X.\n01 TV REDEFINES T PIC X(6).\n01 C PIC S9(4) COMP-5 VALUE -2.";
    let procedure = "    MOVE 'abcdef' TO TV\n    INITIALIZE T\n    DISPLAY '[' TV '] ' C";
    let (fast, standard) = ("[a a a ] -00002\n", "[a c e ] -00002\n");
    for syntax in ["MF:2.1", "MF:2.2", "MF:2.2U1", "MF:2.2U2", "MF:2.3", "MF:2.3U1", "MF:2.3U2", "MF:16", "MF:17", "MF:18"] {
        assert_eq!(shown(at(&fixed("NOFASTINIT DIALECT\"MF\"", data, procedure), syntax)), standard, "{syntax}");
        assert_eq!(shown(at(&fixed("DIALECT\"MF\"", data, procedure), syntax)), standard, "{syntax}");
        assert_eq!(shown(at(&fixed("FASTINIT DIALECT\"MF\"", data, procedure), syntax)), fast, "{syntax}");
        assert_eq!(shown(lowered(&fixed("", data, procedure), syntax, &["FASTINIT", "DIALECT\"MF\""])), fast, "{syntax}");
    }
    for syntax in ["MF:3.0", "MF:4.0", "MF:5.0", "MF:11.0", "MF"] {
        assert_eq!(shown(at(&fixed("NOFASTINIT DIALECT\"MF\"", data, procedure), syntax)), fast, "{syntax}");
    }
}

/// HRCDRHCDIRB0: DIALECT"ANS85" sets COMS85 in 2.1 to 4.0, which the compilers from level 13 on do not support (COBCH1895),
/// so the program is refused before it runs; from 5.0 on it does not, and the program runs.
#[test]
fn dialect_ans85_sets_coms85_up_to_4_0_hrcdrhcdirb0() {
    let source = fixed("DIALECT\"ANS85\"", "01 N PIC 9 VALUE 7.", "    DISPLAY N");
    let coms85 = "not supported: the option DIALECT\"ANS85\", as it sets COMS85: not supported: the option COMS85, as the compiler does not support the communication module from level 13 on (COBCH1895)";
    for syntax in ["MF:2.1", "MF:2.2U1", "MF:2.3", "MF:2.3U2", "MF:18", "MF:3.0", "MF:4.0", "MF:19"] {
        refused(at(&source, syntax), coms85);
        refused(lowered(&fixed("", "01 N PIC 9 VALUE 7.", "    DISPLAY N"), syntax, &["DIALECT\"ANS85\""]), coms85);
    }
    for syntax in ["MF:5.0", "MF:6.0", "MF"] {
        assert_eq!(shown(at(&source, syntax)), "7\n", "{syntax}");
    }
}

/// GUID-890698BF: the page of DOSVS is not in the books of 2.1 and 2.2 (their DIALECT page links HRCDRHCDIRB4, which is not
/// there), so DIALECT"DOSVS" is refused there for that; from 2.2 Update 1 on it is refused as it sets NOANS85.
#[test]
fn dialect_dosvs_without_page_in_2_1_and_2_2_guid_890698bf() {
    let source = fixed("DIALECT\"DOSVS\"", "01 N PIC 9 VALUE 7.", "    DISPLAY N");
    for syntax in ["MF:2.1", "MF:2.2", "MF:16"] {
        refused(at(&source, syntax), "not supported: the option DIALECT\"DOSVS\", as the page of what it sets is not in the books of Enterprise Developer 2.1 and 2.2");
    }
    for syntax in ["MF:2.2U1", "MF:2.3", "MF:3.0", "MF"] {
        refused(at(&source, syntax), "not supported: the option DIALECT\"DOSVS\", as it sets NOANS85");
    }
}

/// HRCDRHCDIRB3: in 2.1 to 2.3 Update 2 the page of the dialects of COBOL/370 names them COB370, COB371 and COB372, the list
/// of the DIALECT page of 2.1 to 2.3 (HRCDRHCDIR2P) COBOL370; both names give the list, which sets COBFSTATCONV and is refused
/// by it. From 3.0 on the page names them COBOL370 to COBOL372, and COB370 is refused for its name.
#[test]
fn dialect_cob370_names_hrcdrhcdirb3() {
    let program = |dialect: &str| fixed(&format!("DIALECT\"{dialect}\""), "01 N PIC 9 VALUE 7.", "    DISPLAY N");
    let cobfstatconv = "as it sets COBFSTATCONV: not supported: the option COBFSTATCONV";
    for syntax in ["MF:2.1", "MF:2.3", "MF:2.3U2", "MF:18"] {
        for dialect in ["COB370", "COB371", "COB372", "COBOL370", "COBOL371", "COBOL372"] {
            refused(at(&program(dialect), syntax), &format!("not supported: the option DIALECT\"{dialect}\", {cobfstatconv}"));
        }
    }
    for syntax in ["MF:3.0", "MF:5.0", "MF"] {
        refused(at(&program("COB370"), syntax), "not supported: the option DIALECT\"COB370\", which is the name of the dialect on its page in Enterprise Developer 2.1 to 2.3 Update 2 only (HRCDRHCDIRB3)");
        refused(at(&program("COBOL370"), syntax), &format!("not supported: the option DIALECT\"COBOL370\", {cobfstatconv}"));
    }
}

/// HRCDRHCDIR5H: RECMODE"COB370" of 2.1 to 2.3, COBOL370 from 2.3 Update 1: a file is of fixed length if all its records
/// are of the same length or the FD has RECORD CONTAINS.
#[test]
fn recmode_cob370_up_to_2_3_hrcdrhcdir5h() {
    let program = |set: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        format!("      $SET {set}\n")
            + &lines(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"f.dat\".\n\
                 DATA DIVISION.\nFILE SECTION.\nFD F RECORD CONTAINS 20 CHARACTERS.\n01 R1 PIC X(10).\n01 R2 PIC X(20).\nPROCEDURE DIVISION.\n    STOP RUN.",
            )
    };
    let fixed_length = |programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>| programs.unwrap()[0].files[0].organization == cobaltite_runtime::files::Organization::Fixed;
    for syntax in ["MF:2.1", "MF:2.2U1", "MF:2.3", "MF:16", "MF:17"] {
        assert!(fixed_length(at(&program("RECMODE\"COB370\""), syntax)), "{syntax}");
        assert!(!fixed_length(at(&program("RECMODE\"OSVS\""), syntax)), "{syntax}");
        refused(at(&program("RECMODE\"COBOL370\""), syntax), "not supported: the option RECMODE\"COBOL370\", which came with Visual COBOL and Enterprise Developer 2.3 Update 1");
    }
    for syntax in ["MF:2.3U1", "MF:18", "MF"] {
        assert!(fixed_length(at(&program("RECMODE\"COBOL370\""), syntax)), "{syntax}");
        refused(at(&program("RECMODE\"COB370\""), syntax), "not supported: the option RECMODE\"COB370\", which is the name on the page of RECMODE of Enterprise Developer 2.1 to 2.3 only (HRCDRHCDIR5H)");
    }
}

/// HRCDRHCDIR53: PERFORM-TYPE"COB370" of 2.1 to 4.0, COBOL370 and OS390 from 5.0: the end of a procedure comes back from any
/// PERFORM which ends there, as with OSVS.
#[test]
fn perform_type_cob370_up_to_4_0_hrcdrhcdir53() {
    let out = "    PERFORM A THRU A-EXIT\n    DISPLAY \"BACK\"\n    STOP RUN.\nA.\n    PERFORM B THRU B-EXIT.\n    DISPLAY \"AFTER B\".\n\
               A-EXIT.\n    DISPLAY \"A-EXIT\".\nB.\n    ADD 1 TO N\n    IF N = 1 GO TO A-EXIT.\n    DISPLAY \"B \" N.\nB-EXIT.\n    DISPLAY \"B-EXIT\".\nZ.";
    let program = |set: &str| fixed(set, "01 N PIC 9 VALUE 0.", out);
    for syntax in ["MF:2.1", "MF:2.3", "MF:2.3U2", "MF:3.0", "MF:4.0", "MF:19"] {
        assert_eq!(shown(at(&program("PERFORM-TYPE\"COB370\""), syntax)), "A-EXIT\nBACK\n", "{syntax}");
        for value in ["COBOL370", "OS390"] {
            refused(at(&program(&format!("PERFORM-TYPE\"{value}\"")), syntax), &format!("not supported: the option PERFORM-TYPE\"{value}\", which came with Visual COBOL and Enterprise Developer 5.0"));
        }
    }
    for syntax in ["MF:5.0", "MF"] {
        assert_eq!(shown(at(&program("PERFORM-TYPE\"COBOL370\""), syntax)), "A-EXIT\nBACK\n", "{syntax}");
        refused(at(&program("PERFORM-TYPE\"COB370\""), syntax), "not supported: the option PERFORM-TYPE\"COB370\", which is the name on the page of PERFORM-TYPE of Visual COBOL and Enterprise Developer 2.1 to 4.0 only (HRCDRHCDIR53)");
    }
}

/// HRCDRHCDIRCD: COMP5-BYTE-ORDER is a directive of 2.1 to 2.2 Update 2 (level 18 has what one of its products has), with
/// NATIVE, the order of the bytes of the machine, as its default, so NATIVE changes nothing; PORTABLE is not done. The books
/// of the other levels do not have it.
#[test]
fn comp5_byte_order_of_2_1_to_2_2_update_2_hrcdrhcdircd() {
    let data = "01 C PIC S9(4) COMP-5 VALUE -2.\n01 X REDEFINES C PIC X(2).";
    let procedure = "    DISPLAY C";
    for syntax in ["MF:2.1", "MF:2.2U1", "MF:2.2U2", "MF:16", "MF:17", "MF:18"] {
        assert_eq!(shown(at(&fixed("COMP5-BYTE-ORDER\"NATIVE\"", data, procedure), syntax)), shown(at(&fixed("", data, procedure), syntax)), "{syntax}");
        refused(at(&fixed("COMP5-BYTE-ORDER\"PORTABLE\"", data, procedure), syntax), "not supported: the option COMP5-BYTE-ORDER\"PORTABLE\"");
    }
    refused(at(&fixed("COMP5-BYTE-ORDER\"NATIVE\"", data, procedure), "MF:19"), "not supported: the option COMP5-BYTE-ORDER\"NATIVE\", which is no directive of level 19");
    refused(at(&fixed("COMP5-BYTE-ORDER\"NATIVE\"", data, procedure), "MF"), "not supported: the option COMP5-BYTE-ORDER\"NATIVE\", which none of the 430 pages of the directives of Visual COBOL 11.0 has");
}

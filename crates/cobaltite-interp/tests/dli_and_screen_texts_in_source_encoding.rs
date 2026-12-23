//! The texts of `ims` (the segments of `records` and the `messages`) and the keys typed for ACCEPT on the screen
//! (`keys`) of a description of the input, for a program whose source is read in Shift_JIS or EUC-JP. They are the
//! bytes of their characters in the encoding of the source, as its literals have them: Micro Focus does not convert a
//! literal while RUNTIME-ENCODING is the encoding of the source (GUID-12D27CD2, SOURCE-ENCODING GUID-8D8BB85B), and
//! what the program gets from outside, such as what ACCEPT gets (HRLHLHPDF801), is in that encoding too. DL/I compares
//! the keys of segments with what the program gives byte by byte, and counts the lengths of segments in these bytes.
//! A character which the encoding has no code for (한), or more than one (∪ is X'81BE' and X'879B' of Shift_JIS), is
//! refused naming it.
//!
//! The tests are named `ims_texts_*` and `screen_keys_*`.

use std::path::Path;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

const ENCODINGS: [&str; 2] = ["Shift_JIS", "EUC-JP"];

/// The source lowered, read in `encoding` as `cobaltite run --encoding` has it, with Micro Focus on UNIX.
fn lowered(source: &str, encoding: &str) -> Vec<cobaltite_ir::Program> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_rules::Platform::Unix);
    let rules = std::sync::Arc::new(rules);
    cobaltite_core::util::set_thread_source_encoding(Some(encoding)).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::MicroFocus) });
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false });
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let programs = lowered.unwrap_or_else(|e| panic!("{encoding}: {:?}\n{source}", e.into_iter().map(|e| e.text).collect::<Vec<_>>()));
    assert!(programs.iter().all(|p| p.source_encoding.as_deref() == Some(encoding)));
    programs
}

/// What comes out with the description `toml` (bytes which are not UTF-8 as U+FFFD), and why it ended early.
fn outcome(toml: &str, source: &str, encoding: &str) -> (String, Result<i32, String>) {
    let programs = lowered(source, encoding);
    let toml = format!("format = 1\n{toml}");
    let mut d = Described::new(Description::parse(&toml, "in.toml", Path::new("")).unwrap_or_else(|e| panic!("{e}\n{toml}")));
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
    let result = run_in(&programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (String::from_utf8_lossy(&out).into_owned(), result)
}

fn program(data: &str, linkage: &str, using: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nLINKAGE SECTION.\n{linkage}\n\
         PROCEDURE DIVISION{using}.\n{procedure}\nEND PROGRAM MAIN.\n"
    )
}

/// A database whose segments have keys of a kanji and two digits: 表 is X'955C' in Shift_JIS, ソ X'835C', whose
/// second byte is the backslash of ASCII. In UTF-8 the first segment would have 14 bytes, not 10.
const SHOP: &str = r#"
[ims]
[[ims.pcbs]]
type = "db"
name = "SHOP"
database = "SHOPDB"
procopt = "AP"
[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [{ name = "CUST", length = 10, key = { name = "CUSTNO", start = 1, length = 4 }, fields = [{ name = "CNAME", start = 5, length = 6 }] }]
records = [["CUST", "表01日本語"], ["CUST", "表02ソ表  "]]
"#;

const DB_PCB: &str = "01 PCB. 05 DBD PIC X(8). 05 LEV PIC XX. 05 ST PIC XX. 05 PROC PIC X(4). 05 FILLER PIC X(4). 05 SEG PIC X(8).
05 KFBL PIC 9(9) COMP. 05 NSENS PIC 9(9) COMP. 05 KFB PIC X(4).";

/// A batch program which gets its PCB with ENTRY 'DLITCBL'.
fn batch(data: &str, procedure: &str) -> String {
    program(data, DB_PCB, "", &format!("ENTRY 'DLITCBL' USING PCB.\n{procedure}\nGOBACK."))
}

/// The segments of `records` are what GN gives the I/O area, in the bytes of the source (GUID-12D27CD2), and GU
/// finds a segment by its key as the program has it, '表02', compared byte by byte; the key feedback area has it too.
#[test]
fn ims_texts_segments_in_the_encoding_of_the_source_guid_12d27cd2() {
    let data = "01 GU PIC X(4) VALUE 'GU'. 01 GN PIC X(4) VALUE 'GN'. 01 AREA PIC X(10).
01 Q-CUST. 05 FILLER PIC X(19) VALUE 'CUST    (CUSTNO  = '. 05 Q-KEY PIC X(4) VALUE '表02'. 05 FILLER PIC X VALUE ')'.";
    let procedure = "CALL 'CBLTDLI' USING GN PCB AREA
        IF ST = SPACES AND AREA = '表01日本語' DISPLAY 'GN 1' END-IF
        CALL 'CBLTDLI' USING GU PCB AREA Q-CUST
        IF ST = SPACES AND AREA = '表02ソ表' AND KFB = '表02' DISPLAY 'GU 2' END-IF";
    for encoding in ENCODINGS {
        let (out, result) = outcome(SHOP, &batch(data, procedure), encoding);
        assert_eq!((out.as_str(), result), ("GN 1\nGU 2\n", Ok(0)), "{encoding}");
    }
}

/// The text of a message is what GU of the I/O PCB gives, after its length LL and ZZ: '日本語ソ表' has 10 bytes in
/// Shift_JIS and EUC-JP, so LL is 14 (GUID-12D27CD2).
#[test]
fn ims_texts_messages_in_the_encoding_of_the_source_guid_12d27cd2() {
    let toml = "now = 2024-12-31T08:30:05+01:00\n[ims]\n[[ims.pcbs]]\ntype = 'io'\n[[ims.messages]]\nterminal = 'LTERM1'\ntext = '日本語ソ表'\n";
    let linkage = "01 IOPCB. 05 IO-LTERM PIC X(8). 05 FILLER PIC XX. 05 IO-ST PIC XX. 05 FILLER PIC X(52).";
    let data = "01 GU PIC X(4) VALUE 'GU'. 01 MSG. 05 MSG-LL PIC S9(4) COMP. 05 MSG-ZZ PIC XX. 05 MSG-TEXT PIC X(10).";
    let procedure = "CALL 'CBLTDLI' USING GU IOPCB MSG
        IF IO-ST = SPACES AND MSG-LL = 14 AND MSG-TEXT = '日本語ソ表' DISPLAY 'MESSAGE 14' END-IF
        GOBACK.";
    for encoding in ENCODINGS {
        let (out, result) = outcome(toml, &program(data, linkage, " USING IOPCB", procedure), encoding);
        assert_eq!((out.as_str(), result), ("MESSAGE 14\n", Ok(0)), "{encoding}");
    }
}

/// A character which the encoding has no code for, or more than one, is refused naming it, before the program starts;
/// and the length of a segment is checked in the bytes of the encoding.
#[test]
fn ims_texts_refused_guid_12d27cd2() {
    let source = batch("", "DISPLAY 'STARTED'");
    for (encoding, c) in [("Shift_JIS", '∪'), ("EUC-JP", '한')] {
        let toml = SHOP.replace("表02ソ表  ", &format!("表02ソ表 {c}"));
        let (out, result) = outcome(&toml, &source, encoding);
        let error = result.unwrap_err();
        let expected = format!("not supported: records has {c:?}, for which {encoding}, the encoding in which the source of the program is read, has no code, or more than one");
        assert!(error.contains(&expected) && !out.contains("STARTED"), "{encoding}: {error}\n{out}");
        let toml = SHOP.replace("表02ソ表  ", "表02ソ表表表");
        let error = outcome(&toml, &source, encoding).1.unwrap_err();
        assert!(error.contains("a segment CUST of SHOPDB has 12 bytes, not 10"), "{encoding}: {error}");
    }
}

/// The keys typed for ACCEPT on the screen go into the item in the bytes of the source (HRLHLHPDF801, GUID-12D27CD2):
/// '日本' fills PIC X(4). Left goes back over all of 表, X'955C' in Shift_JIS, and what is typed there replaces it all.
#[test]
fn screen_keys_in_the_encoding_of_the_source_hrlhlhpdf801() {
    let toml = "keys = ['表{Left}x{Enter}', '日本{Enter}']\n";
    let procedure = "    ACCEPT A AT 0101\n    ACCEPT B AT 0201\n    IF A = 'x' DISPLAY 'LEFT' AT 0301 END-IF\n    IF B = '日本' DISPLAY 'KEYS' AT 0401 END-IF\n    STOP RUN.";
    let source = program("01 A PIC X(4). 01 B PIC X(4).", "", "", procedure);
    for encoding in ENCODINGS {
        let (out, result) = outcome(toml, &source, encoding);
        assert!(out.contains("LEFT") && out.contains("KEYS") && result == Ok(0), "{encoding}: {result:?}\n{out}");
    }
}

/// A key of the description with a character which the encoding has no code for, or more than one, is refused
/// naming it (GUID-12D27CD2).
#[test]
fn screen_keys_refused_guid_12d27cd2() {
    let source = program("01 A PIC X(4).", "", "", "    ACCEPT A AT 0101\n    DISPLAY 'ACCEPTED' AT 0201\n    STOP RUN.");
    for (encoding, c) in [("Shift_JIS", '∪'), ("EUC-JP", '한')] {
        let (out, result) = outcome(&format!("keys = ['a{c}{{Enter}}']\n"), &source, encoding);
        let expected = format!(
            "not supported: \"{c}\" for value 1 of `keys` has {c:?}, for which {encoding}, the encoding in which the source of the program is read, has no code, or more than one"
        );
        let error = result.unwrap_err();
        assert!(error.contains(&expected) && !out.contains("ACCEPTED"), "{encoding}: {error}\n{out}");
    }
}

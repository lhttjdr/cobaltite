//! EXEC CICS in a source read in Shift_JIS or EUC-JP: the names which a command gives (PROGRAM, FILE, QUEUE,
//! MAP, MAPSET and the others) are the bytes of their characters in the encoding of the source, as those which
//! CALL gives (HRLHLHPDF902), so LINK finds a program with a Japanese PROGRAM-ID; bytes which are no character of
//! the encoding are refused, naming them, before the command does anything, instead of PGMIDERR or NOTFND for a
//! name with U+FFFD. The macros of a mapset are read in the encoding which the description gives it, and their
//! texts in quotes go to the screen as their bytes are (dfhp3cf, "Writing BMS macros").
//!
//! The tests are named `cics_names_*`.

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

/// The bytes which come out, and why it ended early.
fn outcome(toml: &str, source: &str, encoding: &str) -> (Vec<u8>, Result<i32, String>) {
    let toml = format!("format = 1\n[cics]\n{toml}");
    let description = Description::parse(&toml, "in.toml", Path::new("")).unwrap_or_else(|e| panic!("{e}\n{toml}"));
    let mut d = Described::new(description);
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
    let programs = lowered(source, encoding);
    let result = run_in(&programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (out, result)
}

fn program(name: &str, data: &str, procedure: &str) -> String {
    let procedure = procedure.replace("CICS{", "EXEC CICS ").replace('}', " END-EXEC");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nLINKAGE SECTION.\n01 DFHCOMMAREA PIC X(4).\n\
         PROCEDURE DIVISION.\n{procedure}\nEND PROGRAM {name}.\n"
    )
}

/// HRLHLHPDF902 (CALL finds the program by the characters of its name, in the encoding of the source), for LINK
/// and XCTL (dfhp4_link, dfhp4_xctl): a literal and an item with the Japanese PROGRAM-ID find it.
#[test]
fn cics_names_link_and_xctl_find_a_japanese_program_hrlhlhpdf902() {
    let main = program(
        "MAIN",
        "01 N PIC X(8) VALUE \"日本語\".",
        "    CICS{LINK PROGRAM('日本語')}\n    CICS{LINK PROGRAM(N)}\n    CICS{XCTL PROGRAM(\"日本語\")}\n    DISPLAY \"NO\".",
    );
    let called = program("\"日本語\"", "", "    DISPLAY \"IN\"\n    CICS{RETURN}.");
    for encoding in ENCODINGS {
        let (out, result) = outcome("", &format!("{main}{called}"), encoding);
        assert_eq!((String::from_utf8(out).unwrap().as_str(), result), ("IN\nIN\nIN\n", Ok(0)), "{encoding}");
    }
}

/// A name with bytes which are no character of the encoding is refused before the command does anything, naming
/// the option and the bytes, rather than PGMIDERR for the name with U+FFFD (HRLHLHPDF804, as CALL).
#[test]
fn cics_names_with_bytes_of_no_character_are_refused_hrlhlhpdf804() {
    for (encoding, bad) in [("Shift_JIS", "81FD"), ("EUC-JP", "8EFF")] {
        let main = program("MAIN", "01 N PIC X(8).", &format!("    MOVE X\"{bad}\" TO N\n    DISPLAY \"BEFORE\"\n    CICS{{LINK PROGRAM(N)}}\n    DISPLAY \"AFTER\"."));
        let (out, result) = outcome("", &main, encoding);
        let error = result.unwrap_err();
        assert!(error.contains(&format!("not supported: PROGRAM of EXEC CICS LINK: bytes X'{bad}' at offset 0 are no character of {encoding}")), "{error}");
        assert_eq!(String::from_utf8(out).unwrap(), "BEFORE\n", "{encoding}");
    }
}

/// The macros of a mapset in the encoding of the description's `encoding` (dfhp3cf): INITIAL goes to the screen as
/// its bytes are in the file, those of the characters in the encoding of the program, also 表, whose second byte
/// is X'5C' in Shift_JIS.
#[test]
fn cics_names_mapset_in_the_encoding_of_the_source_dfhp3cf() {
    let macros = "S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,20)\n         DFHMDF POS=(1,1),LENGTH=8,INITIAL='日本表示'\nS        DFHMSD TYPE=FINAL\n";
    let procedure = "    CICS{SEND MAP('M1') MAPSET('S') MAPONLY ERASE}\n    CICS{RETURN}.";
    for encoding in ENCODINGS {
        let toml = format!("[cics.mapsets.S]\nsource = '''\n{macros}'''\nencoding = '{encoding}'\n");
        let (out, result) = outcome(&toml, &program("MAIN", "", procedure), encoding);
        assert_eq!(result, Ok(0), "{encoding}");
        // What is shown of the screen is told in characters, as the rest of what EXEC CICS tells.
        let line = "    01| 日本表示\n".as_bytes();
        assert!(out.windows(line.len()).any(|w| w == line), "{encoding}: {}", String::from_utf8_lossy(&out));
    }
}

/// A mapset in UTF-8 (no `encoding`) with a text which is not ASCII, sent by a program whose source is read in
/// Shift_JIS or EUC-JP, is refused: the bytes of the text would not be those of the program (dfhp3cf).
#[test]
fn cics_names_mapset_in_another_encoding_is_refused_dfhp3cf() {
    let toml = "[cics.mapsets.S]\nsource = '''\nS        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,20)\nA        DFHMDF POS=(1,1),LENGTH=6,INITIAL='日本'\nS        DFHMSD TYPE=FINAL\n'''\n";
    for encoding in ENCODINGS {
        let (_, result) = outcome(toml, &program("MAIN", "", "    CICS{SEND MAP('M1') MAPSET('S') MAPONLY ERASE}."), encoding);
        let error = result.unwrap_err();
        assert!(error.contains(&format!("not supported: INITIAL of A in the map M1 of the mapset S, which is in UTF-8, has characters which are not ASCII, but the source of the program is read in {encoding}")), "{error}");
    }
}

/// WEB PARSE URL (dfhp4_webparseurl) with a URL which is not ASCII, and WEB SEND (dfhp4_websend) with a MEDIATYPE
/// which is not ASCII, are refused, naming the bytes: a URL (RFC 3986, 2) and a media type (RFC 6838, 4.2) are ASCII,
/// and the API reference does not say what CICS does with other bytes.
#[test]
fn cics_names_url_and_media_type_which_are_not_ascii_dfhp4_webparseurl() {
    let web = "[cics.web]\nmethod = 'GET'\npath = '/'\nversion = 'HTTP/1.1'\nscheme = 'http'\nhost = 'h'\n";
    for (encoding, hex) in [("Shift_JIS", "93FA"), ("EUC-JP", "C6FC")] {
        let url = program("MAIN", "01 U PIC X(12) VALUE \"http://日/\".", "    CICS{WEB PARSE URL(U) URLLENGTH(12)}.");
        let error = outcome("", &url, encoding).1.unwrap_err();
        assert!(error.contains(&format!("not supported: a URL with the bytes X'{hex}', which are not ASCII")), "{encoding}: {error}");
        let send = program("MAIN", "01 MT PIC X(56) VALUE \"text/日\".", "    CICS{WEB SEND FROM(\"x\") FROMLENGTH(1) MEDIATYPE(MT)}.");
        let error = outcome(web, &send, encoding).1.unwrap_err();
        assert!(error.contains(&format!("not supported: a MEDIATYPE with the bytes X'{hex}', which are not ASCII")), "{encoding}: {error}");
    }
}

/// The texts of the description go into the data of the program as the bytes of their characters in the encoding of
/// its source, as its literals have them: the COMMAREA (dfhp4_link), what RECEIVE (dfhp4_receive) and RETRIEVE
/// (dfhp4_retrieve) get, with their lengths in those bytes, and the records of a file, whose key and length are
/// counted in them (dfhp4_read): "日本ABCD" has 8 bytes in Shift_JIS and EUC-JP, 10 in UTF-8.
#[test]
fn cics_texts_of_the_description_in_the_encoding_of_the_source_dfhp4_receive() {
    let toml = "commarea = { value = '日本' }\n[[cics.input]]\naid = 'ENTER'\ntext = '日本'\n[[cics.retrieve]]\ndata = '日本語'\n\
        [[cics.files]]\nname = 'F'\nkey = { start = 1, length = 4 }\nrecord-length = 8\nrecords = ['日本ABCD']\n";
    let procedure = "    IF DFHCOMMAREA = \"日本\" AND EIBCALEN = 4 DISPLAY \"COMMAREA\" END-IF\n\
        MOVE 10 TO L\n    CICS{RECEIVE INTO(R) LENGTH(L)}\n    IF R(1:4) = \"日本\" AND L = 4 DISPLAY \"RECEIVE\" END-IF\n\
        MOVE 10 TO L\n    CICS{RETRIEVE INTO(R) LENGTH(L)}\n    IF R(1:6) = \"日本語\" AND L = 6 DISPLAY \"RETRIEVE\" END-IF\n\
        CICS{READ FILE('F') INTO(F) RIDFLD(K)}\n    IF F = \"日本ABCD\" DISPLAY \"READ\" END-IF\n    CICS{RETURN}.";
    let main = program("MAIN", "01 R PIC X(10). 01 L PIC S9(4) COMP. 01 K PIC X(4) VALUE \"日本\". 01 F PIC X(8).", procedure);
    for encoding in ENCODINGS {
        let (out, result) = outcome(toml, &main, encoding);
        assert_eq!((String::from_utf8(out).unwrap().as_str(), result), ("COMMAREA\nRECEIVE\nRETRIEVE\nREAD\n", Ok(0)), "{encoding}");
    }
    // In UTF-8 the record has 10 bytes, so it is not one of 8: told when the encoding of the program is known.
    let mut d = Description::parse(&format!("format = 1\n[cics]\n{toml}"), "in.toml", Path::new("")).unwrap();
    let error = d.with_cics_in(None).unwrap_err().to_string();
    assert!(error.contains("a record of F has 10 bytes, which does not fit"), "{error}");
}

/// ASSIGN PROGRAM gives the name of the program as CALL has it, in the bytes of the encoding of the source
/// (dfhp4_assign, HRLHLHPDF902); a value of `cics.assign`, such as USERID, is a text which goes in the same way.
#[test]
fn cics_texts_assign_in_the_encoding_of_the_source_dfhp4_assign() {
    let main = program("MAIN", "", "    CICS{LINK PROGRAM(\"日本語\")}\n    CICS{RETURN}.");
    let procedure = "    CICS{ASSIGN PROGRAM(P) USERID(U)}\n    IF P = \"日本語\" DISPLAY \"PROGRAM\" END-IF\n\
        IF U = \"利用者\" DISPLAY \"USERID\" END-IF\n    CICS{RETURN}.";
    let called = program("\"日本語\"", "01 P PIC X(8). 01 U PIC X(8).", procedure);
    for encoding in ENCODINGS {
        let (out, result) = outcome("assign = { USERID = '利用者' }\n", &format!("{main}{called}"), encoding);
        assert_eq!((String::from_utf8(out).unwrap().as_str(), result), ("PROGRAM\nUSERID\n", Ok(0)), "{encoding}");
    }
}

/// A text of the description with a character which the encoding of the source has no code for (한), or two codes
/// for (∪ is X'81BE' and X'879B' of Shift_JIS), is refused naming it, before the task starts: its bytes in the
/// program would not be known.
#[test]
fn cics_texts_without_one_code_are_refused_dfhp4_receive() {
    let main = program("MAIN", "01 R PIC X(10).", "    DISPLAY \"STARTED\"\n    CICS{RECEIVE INTO(R)}.");
    for (encoding, text) in [("Shift_JIS", "한"), ("EUC-JP", "한"), ("Shift_JIS", "∪")] {
        let toml = format!("[[cics.input]]\naid = 'ENTER'\ntext = '{text}'\n");
        let (out, result) = outcome(&toml, &main, encoding);
        let error = result.unwrap_err();
        let c = text.chars().next().unwrap();
        assert!(error.contains(&format!("not supported: text has {c:?}, for which {encoding}, the encoding in which the source of the program is read, has no code, or more than one")), "{encoding}: {error}");
        assert!(out.is_empty(), "{encoding}");
    }
    let (_, result) = outcome("assign = { USERID = '한' }\n", &program("MAIN", "01 U PIC X(8).", "    CICS{ASSIGN USERID(U)}."), "Shift_JIS");
    assert!(result.unwrap_err().contains("not supported: \"한\" for U has '한', for which Shift_JIS"));
}

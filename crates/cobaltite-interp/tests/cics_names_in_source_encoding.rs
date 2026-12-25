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
    outcome_of(toml, &lowered(source, encoding))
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

/// A mapset in ISO-2022-JP sent by a program in ISO-2022-JP (dfhp3cf): the screen shows the kanji of INITIAL, bytes
/// of ASCII after ESC $ B (WHATWG Encoding Standard 12.2.1), as kanji, not as the letters $BF|K\, and the escape
/// sequences as blanks; ESC $ B, which goes on from the end of line 1 to line 2, is read with the kanji after it.
#[test]
fn cics_names_mapset_in_iso_2022_jp_shown_as_kanji_dfhp3cf_whatwg_12_2_1() {
    let macros = "S        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,20)\n         DFHMDF POS=(1,1),LENGTH=10,INITIAL='日本'\n\
                  \x20        DFHMDF POS=(1,12),LENGTH=16,INITIAL='ABCDEF日本'\nS        DFHMSD TYPE=FINAL\n";
    let toml = format!("screen = [2, 20]\n[cics.mapsets.S]\nsource = '''\n{macros}'''\nencoding = 'ISO-2022-JP'\n");
    let (out, result) = outcome(&toml, &program("MAIN", "", "    CICS{SEND MAP('M1') MAPSET('S') MAPONLY ERASE}\n    CICS{RETURN}."), "ISO-2022-JP");
    assert_eq!(result, Ok(0));
    let out = String::from_utf8(out).unwrap();
    assert!(out.contains("    01|    日本    ABCDEF\n    02| 日本\n"), "{out}");
}

/// A mapset in ISO-2022-JP with kanji in INITIAL, bytes of ASCII after ESC $ B (WHATWG Encoding Standard 12.2.1),
/// sent by a program in Shift_JIS is refused as one in UTF-8 is: its bytes are not those of the program (dfhp3cf).
#[test]
fn cics_names_mapset_in_iso_2022_jp_for_shift_jis_is_refused_dfhp3cf() {
    let toml = "[cics.mapsets.S]\nsource = '''\nS        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,20)\nA        DFHMDF POS=(1,1),LENGTH=10,INITIAL='日本'\nS        DFHMSD TYPE=FINAL\n'''\nencoding = 'ISO-2022-JP'\n";
    let (out, result) = outcome(toml, &program("MAIN", "", "    DISPLAY \"BEFORE\"\n    CICS{SEND MAP('M1') MAPSET('S') MAPONLY ERASE}\n    DISPLAY \"AFTER\"."), "Shift_JIS");
    let error = result.unwrap_err();
    assert!(error.contains("not supported: INITIAL of A in the map M1 of the mapset S, which is in ISO-2022-JP, has characters which are not ASCII, but the source of the program is read in Shift_JIS"), "{error}");
    assert_eq!(String::from_utf8(out).unwrap(), "BEFORE\n");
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
        // Points which no manual settles (UCI041, UCI048; docs/unspecified-behaviour.md): no level accepts them.
        assert!(error.contains(" (UCI041 unspecified.cics.") && error.contains("; no level accepts it)"), "{encoding}: {error}");
        let send = program("MAIN", "01 MT PIC X(56) VALUE \"text/日\".", "    CICS{WEB SEND FROM(\"x\") FROMLENGTH(1) MEDIATYPE(MT)}.");
        let error = outcome(web, &send, encoding).1.unwrap_err();
        assert!(error.contains(&format!("not supported: a MEDIATYPE with the bytes X'{hex}', which are not ASCII")), "{encoding}: {error}");
        assert!(error.contains(" (UCI048 unspecified.cics.") && error.contains("; no level accepts it)"), "{encoding}: {error}");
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

/// ¥ (U+00A5), ‾ (U+203E) and − (U+2212) have no code of Shift_JIS or EUC-JP which comes back as them: the encoders
/// of the WHATWG Encoding Standard write X'5C', X'7E' and the code of － (U+FF0D) (12.1.2 "EUC-JP encoder", 12.3.2
/// "Shift_JIS encoder"), which its decoders, and the mapping of CP932 (unicode.org MICSFT/WINDOWS/CP932.TXT), read as
/// \, ~ and －. A text of the description with one is refused, naming the encoding as it was given (`sjis`), not
/// put into the program as the bytes of another character (T0313). \, ~ and － themselves go in.
#[test]
fn cics_texts_with_characters_written_as_another_are_refused_whatwg_12_3_2() {
    let main = program("MAIN", "01 R PIC X(10).", "    DISPLAY \"STARTED\"\n    CICS{RECEIVE INTO(R)}.");
    for encoding in ["Shift_JIS", "sjis", "EUC-JP"] {
        for c in ['\u{00A5}', '\u{203E}', '\u{2212}'] {
            let toml = format!("[[cics.input]]\naid = 'ENTER'\ntext = 'A{c}'\n");
            let (out, result) = outcome(&toml, &main, encoding);
            let error = result.unwrap_err();
            assert!(error.contains(&format!("not supported: text has {c:?}, for which {encoding}, the encoding in which the source of the program is read, has no code, or more than one")), "{encoding}: {error}");
            assert!(out.is_empty(), "{encoding}");
        }
    }
    let shown = program("MAIN", "01 R PIC X(10).", "    CICS{RECEIVE INTO(R)}\n    DISPLAY R\n    CICS{RETURN}.");
    for (encoding, code) in [("Shift_JIS", [0x81, 0x7C]), ("EUC-JP", [0xA1, 0xDD])] {
        let (out, result) = outcome("[[cics.input]]\naid = 'ENTER'\ntext = '\\~\u{FF0D}'\n", &shown, encoding);
        assert_eq!(result, Ok(0), "{encoding}");
        assert_eq!(out[..4], [b'\\', b'~', code[0], code[1]], "{encoding}: {out:02X?}");
    }
}

/// What `programs` do with the description `toml`, as [`outcome`].
fn outcome_of(toml: &str, programs: &[cobaltite_ir::Program]) -> (Vec<u8>, Result<i32, String>) {
    let toml = format!("format = 1\n[cics]\n{toml}");
    let mut d = Described::new(Description::parse(&toml, "in.toml", Path::new("")).unwrap_or_else(|e| panic!("{e}\n{toml}")));
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
    let result = run_in(programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (out, result)
}

/// The bytes of `text` in `encoding`, in hexadecimal.
fn hex(text: &str, encoding: &str) -> String {
    cobaltite_core::util::encode_with(text, Some(encoding)).unwrap().iter().map(|b| format!("{b:02X}")).collect()
}

/// What the operator types into a field of a map (RECEIVE MAP, dfhp4_receivemap) is in the characters of the
/// program: '日本' in a field of LENGTH=4 is X'93FA967B' in Shift_JIS, X'C6FCCBDC' in EUC-JP, and NAMEL, the length
/// of what was typed, counts those 4 bytes. '日本語' has 6, more
/// than the field has.
#[test]
fn cics_texts_typed_into_a_map_in_the_encoding_of_the_source_dfhp4_receivemap() {
    let mapset = "[cics.mapsets.S]\nsource = '''\nS        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,20)\nNAME     DFHMDF POS=(1,1),LENGTH=4,ATTRB=(UNPROT,IC)\nS        DFHMSD TYPE=FINAL\n'''\n";
    let data = "01 M1I. 02 FILLER PIC X(12). 02 NAMEL PIC S9(4) COMP. 02 NAMEF PIC X. 02 NAMEI PIC X(4).";
    for encoding in ENCODINGS {
        let procedure = format!(
            "    CICS{{SEND MAP('M1') MAPSET('S') MAPONLY ERASE}}\n    CICS{{RECEIVE MAP('M1') MAPSET('S')}}\n\
             IF NAMEI = X\"{}\" AND NAMEL = 4 DISPLAY \"MAP 4\" END-IF\n    CICS{{RETURN}}.",
            hex("日本", encoding)
        );
        let main = program("MAIN", data, &procedure);
        let (out, result) = outcome(&format!("{mapset}[[cics.input]]\naid = 'ENTER'\nvalues = {{ NAMEI = '日本' }}\n"), &main, encoding);
        let out = String::from_utf8(out).unwrap();
        assert!(result == Ok(0) && out.ends_with("MAP 4\n"), "{encoding}: {result:?}\n{out}");
        let (out, result) = outcome(&format!("{mapset}[[cics.input]]\naid = 'ENTER'\nvalues = {{ NAMEI = '日本語' }}\n"), &main, encoding);
        assert!(result.is_err() && !String::from_utf8(out).unwrap().contains("MAP 4"), "{encoding}");
    }
}

/// The names of the description have as many bytes as the program has for them, counted in the encoding of its
/// source: TRANSID and TERMID 4 (dfhp4_start), so '取引' and '端末' fit in Shift_JIS and EUC-JP, as EIBTRNID and
/// EIBTRMID show, but not in UTF-8, where they have 6; '端末A' has 5. The names of `transactions` and of the
/// programs of `load` (8, dfhp4_load) too.
#[test]
fn cics_names_of_the_description_count_bytes_of_the_encoding_dfhp4_start() {
    let toml = "transaction = '取引'\nterminal = '端末'\n[cics.transactions]\n'取引' = 'MAIN'\n";
    let main = program("MAIN", "", "    IF EIBTRNID = \"取引\" AND EIBTRMID = \"端末\" DISPLAY \"EIB\" END-IF\n    CICS{RETURN}.");
    for encoding in ENCODINGS {
        let (out, result) = outcome(toml, &main, encoding);
        assert_eq!((String::from_utf8(out).unwrap().as_str(), result), ("EIB\n", Ok(0)), "{encoding}");
    }
    let in_utf8 = |toml: &str| {
        let mut d = Description::parse(&format!("format = 1\n[cics]\n{toml}"), "in.toml", Path::new("")).unwrap();
        d.with_cics_in(None).unwrap_err().to_string()
    };
    assert!(in_utf8("transaction = '取引'\n").contains("transaction has 4 bytes at most in the encoding of the source"));
    assert!(in_utf8("terminal = '端末'\n").contains("terminal has 4 bytes at most in the encoding of the source"));
    assert!(in_utf8("[cics.transactions]\n'取引' = 'MAIN'\n").contains("the name of the transaction 取引 must have 1 to 4 bytes in the encoding of the source"));
    assert!(in_utf8("[cics.load]\n'日本語' = 'x'\n").contains("the name of the program 日本語 must have 1 to 8 bytes in the encoding of the source"));
    let error = outcome("terminal = '端末A'\n", &main, "Shift_JIS").1.unwrap_err();
    assert!(error.contains("terminal has 4 bytes at most in the encoding of the source"), "{error}");
}

/// START (dfhp4_start) with TRANSID, TERMID and REQID in the characters of the source: EIBREQID is the REQID, the
/// started task has the transaction and terminal in EIBTRNID and EIBTRMID. RETRIEVE (dfhp4_retrieve) gives RTRANSID,
/// RTERMID and QUEUE of `cics.retrieve` in those bytes; READ (dfhp4_read) puts the name of the file into EIBRSRCE
/// and EIBDS.
#[test]
fn cics_texts_start_retrieve_and_eib_in_the_encoding_of_the_source_dfhp4_start() {
    let main = program(
        "MAIN",
        "01 R PIC X(4). 01 L PIC S9(4) COMP. 01 A PIC X(4). 01 B PIC X(4). 01 Q PIC X(8). 01 K PIC X(4) VALUE \"日本\". 01 F PIC X(4).",
        "    CICS{START TRANSID('取引') TERMID('端末') REQID('要求')}\n    IF EIBREQID = \"要求\" DISPLAY \"REQID\" END-IF\n\
             MOVE 4 TO L\n    CICS{RETRIEVE INTO(R) LENGTH(L) RTRANSID(A) RTERMID(B) QUEUE(Q)}\n\
             IF R = \"日本\" AND L = 4 AND A = \"取引\" AND B = \"端末\" AND Q = \"日本語\" DISPLAY \"RETRIEVE\" END-IF\n\
             CICS{READ FILE('ファイル') INTO(F) RIDFLD(K)}\n    IF EIBRSRCE = \"ファイル\" AND EIBDS = \"ファイル\" AND F = \"日本\" DISPLAY \"EIBDS\" END-IF\n\
             CICS{RETURN}.",
    );
    let started = program("T", "", "    IF EIBTRNID = \"取引\" AND EIBTRMID = \"端末\" DISPLAY \"STARTED\" END-IF\n    CICS{RETURN}.");
    let toml = "[cics.transactions]\n'取引' = 'T'\n[[cics.retrieve]]\ndata = '日本'\nrtransid = '取引'\nrtermid = '端末'\nqueue = '日本語'\n\
        [[cics.files]]\nname = 'ファイル'\nkey = { start = 1, length = 4 }\nrecord-length = 4\nrecords = ['日本']\n";
    for encoding in ENCODINGS {
        let (out, result) = outcome(toml, &format!("{main}{started}"), encoding);
        let out = String::from_utf8(out).unwrap();
        assert_eq!(result, Ok(0), "{encoding}: {out}");
        assert!(out.contains("\nREQID\nRETRIEVE\nEIBDS\nSTARTED\n"), "{encoding}: {out}");
    }
}

/// The values of `cics.ts` (dfhp4_readqts), `cics.td` (dfhp4_readqtd), `cics.tctua` (dfhp4_address), `cics.load`
/// (dfhp4_load) and of a template (dfhp4_documentcreate), with a symbol of `#set`, go into the data of the program
/// in the bytes of the encoding of its source, and their lengths count those.
#[test]
fn cics_texts_queues_tctua_load_and_templates_in_the_encoding_of_the_source_dfhp4_readqts() {
    let data = "01 R PIC X(8). 01 L PIC S9(4) COMP. 01 P1 POINTER. 01 DT PIC X(16). 01 BUF PIC X(20). 01 N PIC S9(8) COMP.";
    let procedure = "    MOVE 8 TO L\n    CICS{READQ TS QUEUE('一時') INTO(R) LENGTH(L)}\n    IF R(1:4) = \"日本\" AND L = 4 DISPLAY \"TS\" END-IF\n\
        MOVE 8 TO L\n    CICS{READQ TD QUEUE('一') INTO(R) LENGTH(L)}\n    IF R(1:4) = \"日本\" AND L = 4 DISPLAY \"TD\" END-IF\n\
        CICS{ADDRESS TCTUA(P1)}\n    SET ADDRESS OF TU TO P1\n    IF TU = \"日本\" DISPLAY \"TCTUA\" END-IF\n\
        CICS{LOAD PROGRAM('表') SET(P1) LENGTH(L)}\n    SET ADDRESS OF TU TO P1\n    IF TU = \"日本\" AND L = 4 DISPLAY \"LOAD\" END-IF\n\
        CICS{DOCUMENT CREATE DOCTOKEN(DT) TEMPLATE('雛形')}\n    CICS{DOCUMENT RETRIEVE DOCTOKEN(DT) INTO(BUF) LENGTH(N) DATAONLY}\n\
        IF BUF(1:N) = \"日本語!\" AND N = 7 DISPLAY \"TEMPLATE\" END-IF\n    CICS{RETURN}.";
    let main = program("MAIN", data, procedure).replace("01 DFHCOMMAREA PIC X(4).", "01 DFHCOMMAREA PIC X(4).\n01 TU PIC X(4).");
    let toml = "tctua = '日本'\n[cics.load]\n'表' = '日本'\n[cics.templates]\n'雛形' = \"<!--#set var=W value='日本語'-->&W;!\"\n\
        [[cics.ts]]\nname = '一時'\nitems = ['日本']\n[[cics.td]]\nname = '一'\nrecords = ['日本']\n";
    for encoding in ENCODINGS {
        let (out, result) = outcome(toml, &main, encoding);
        assert_eq!((String::from_utf8(out).unwrap().as_str(), result), ("TS\nTD\nTCTUA\nLOAD\nTEMPLATE\n", Ok(0)), "{encoding}");
    }
}

/// The keys of a file are checked when the description is read again in the encoding of the source: '日本語' and
/// '日本人' have the same key of 4 bytes, '日本', in Shift_JIS, so two records have the same key (dfhp4_read).
#[test]
fn cics_texts_keys_checked_in_the_encoding_of_the_source_dfhp4_read() {
    let toml = "[[cics.files]]\nname = 'F'\nkey = { start = 1, length = 4 }\nrecord-length = 6\nrecords = ['日本語', '日本人']\n";
    let error = outcome(toml, &program("MAIN", "", "    CICS{RETURN}."), "Shift_JIS").1.unwrap_err();
    assert!(error.contains("two records of F have the same key, or number"), "{error}");
}

/// What the operator types after SEND PAGE (dfhp4_sendpage) is read in the encoding of the source: a chain request of
/// CSPG (C/, SC33-0511-1 (1991) p. 127) with the transaction '取引' starts it, with its 4 bytes in EIBTRNID; bytes
/// which are no character of the encoding are refused as a request (ENTER), and shown in hexadecimal after another
/// key, which sends no request (dfhp322).
#[test]
fn cics_texts_typed_to_cspg_in_the_encoding_of_the_source_dfhp4_sendpage() {
    let head = "terminal = '端末'\npage = [6, 20]\nscreen = [6, 20]\n[cics.paging]\nretrieve = 'P/'\npurge = 'T/'\nchain = 'C/'\nati = true\n\
        [cics.mapsets.S]\nsource = '''\nS        DFHMSD TYPE=MAP\nH        DFHMDI SIZE=(1,20)\n         DFHMDF POS=(1,1),LENGTH=6,INITIAL='Header'\nS        DFHMSD TYPE=FINAL\n'''\n\
        [cics.transactions]\n'取引' = 'R'\n";
    let main = program("MAIN", "", "    CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING}\n    CICS{SEND PAGE RELEASE}.");
    let chained = program("R", "", "    IF EIBTRNID = \"取引\" AND EIBTRMID = \"端末\" DISPLAY \"CHAINED\" END-IF\n    CICS{RETURN}.");
    for encoding in ENCODINGS {
        let (out, result) = outcome(&format!("{head}[[cics.input]]\naid = 'ENTER'\ntext = 'C/取引'\n"), &format!("{main}{chained}"), encoding);
        let out = String::from_utf8(out).unwrap();
        assert!(result == Ok(0) && out.contains("    ENTER C/取引\nCHAINED\n"), "{encoding}: {result:?}\n{out}");
    }
    // With ENTER the bytes are read as a request, so bytes which are no character are refused; with another key
    // they are no request, and are shown as they are, in hexadecimal.
    let typed = |aid: &str| outcome(&format!("{head}[[cics.input]]\naid = '{aid}'\ntext = {{ hex = '81FD' }}\n"), &format!("{main}{chained}"), "Shift_JIS");
    let error = typed("ENTER").1.unwrap_err();
    assert!(error.contains("for CSPG: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read"), "{error}");
    let (out, result) = typed("PF3");
    let out = String::from_utf8(out).unwrap();
    assert!(out.contains("    PF3 X'81FD'\n"), "{result:?}\n{out}");
}

/// The texts of `cics` are read once, in the encoding of the sources, so programs whose sources are read in different
/// encodings are refused before the task starts.
#[test]
fn cics_texts_programs_in_different_encodings_are_refused_dfhp4_link() {
    let mut programs = lowered(&program("MAIN", "", "    DISPLAY \"STARTED\"\n    CICS{LINK PROGRAM('SUB')}."), "Shift_JIS");
    programs.extend(lowered(&program("SUB", "", "    CICS{RETURN}."), "EUC-JP"));
    let (out, result) = outcome_of("", &programs);
    let error = result.unwrap_err();
    assert!(error.contains("not supported: EXEC CICS with programs whose sources are read in different encodings: MAIN in Shift_JIS, SUB in EUC-JP"), "{error}");
    assert!(out.is_empty());
}

//! The texts of a description of the input which go into the data of a program whose source is read in Shift_JIS or
//! EUC-JP: the values for ACCEPT, `parm`, `parameters`, what `calls` set and return (also by EXEC CICS LINK, which
//! takes the path of CALL), `environment`, and the request of `cics.web` which WEB EXTRACT and WEB READ give. They are
//! the bytes of their characters in the encoding of the source, as its literals have them: Micro Focus does not
//! convert a literal while RUNTIME-ENCODING is the encoding of the source (GUID-12D27CD2, SOURCE-ENCODING
//! GUID-8D8BB85B), and what the program gets from outside is in that encoding too (ACCEPT HRLHLHPDF801, ENVIRONMENT-VALUE
//! HRLHLHPDF80D, CALL HRLHLHPDF902). A character which the encoding has no code for (한), or more than one (∪ is
//! X'81BE' and X'879B' of Shift_JIS), is refused naming it: its bytes in the program would not be known.
//!
//! The tests are named `description_texts_*`.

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

/// The bytes which come out with the description `toml`, and why it ended early.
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
    (String::from_utf8(out).unwrap(), result)
}

fn program(data: &str, linkage: &str, using: &str, procedure: &str) -> String {
    let procedure = procedure.replace("CICS{", "EXEC CICS ").replace('}', " END-EXEC");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nLINKAGE SECTION.\n{linkage}\n\
         PROCEDURE DIVISION{using}.\n{procedure}\nEND PROGRAM MAIN.\n"
    )
}

/// Why a text of the description with `c` is refused.
fn refused(text: &str, what: &str, encoding: &str) -> String {
    let c = text.chars().next().unwrap();
    format!("not supported: {text:?} for {what} has {c:?}, for which {encoding}, the encoding in which the source of the program is read, has no code, or more than one")
}

/// The values for ACCEPT (HRLHLHPDF801) are the bytes of the encoding of the source, as what the operator types on
/// such a system: '日本語' fills PIC X(6) in Shift_JIS and EUC-JP, and equals the literal; in UTF-8 it has 9 bytes.
#[test]
fn description_texts_accept_lines_in_the_encoding_of_the_source_hrlhlhpdf801() {
    let main = program("01 A PIC X(6). 01 B PIC X(8).", "", "", "    ACCEPT A\n    ACCEPT B\n    IF A = \"日本語\" AND B = \"ｶﾅ日本\" DISPLAY \"ACCEPT\" END-IF.");
    for encoding in ENCODINGS {
        let (out, result) = outcome("accept = ['日本語', 'ｶﾅ日本']\n", &main, encoding);
        assert_eq!((out.as_str(), result), ("ACCEPT\n", Ok(0)), "{encoding}");
    }
}

/// `parm` (GUID-12D27CD2: the text in the bytes of the source) is the length of its bytes in the encoding of the
/// source, in two bytes, and then those bytes: '日本語' has 6.
#[test]
fn description_texts_parm_in_the_encoding_of_the_source_guid_12d27cd2() {
    let main = program("", "01 P. 05 L PIC S9(4) COMP. 05 T PIC X(10).", " USING P", "    IF L = 6 AND T(1:6) = \"日本語\" DISPLAY \"PARM 6\" END-IF.");
    for encoding in ENCODINGS {
        let (out, result) = outcome("parm = '日本語'\n", &main, encoding);
        assert_eq!((out.as_str(), result), ("PARM 6\n", Ok(0)), "{encoding}");
    }
}

/// The values of `parameters` go into the items of the parameter in the bytes of the encoding of the source
/// (GUID-12D27CD2): '日本語' fits PIC X(6), as `value` for all of a parameter of 4 bytes '日本' does.
#[test]
fn description_texts_parameters_in_the_encoding_of_the_source_guid_12d27cd2() {
    let main = program(
        "",
        "01 P. 05 T PIC X(6). 05 U PIC X(4).\n01 Q PIC X(4).",
        " USING P Q",
        "    IF T = \"日本語\" AND U = SPACES AND Q = \"日本\" DISPLAY \"PARAMETERS\" END-IF.",
    );
    let toml = "[[parameters]]\nname = 'P'\nrest = 'spaces'\n[parameters.values]\nT = '日本語'\n[[parameters]]\nname = 'Q'\nvalue = '日本'\n";
    for encoding in ENCODINGS {
        let (out, result) = outcome(toml, &main, encoding);
        assert_eq!((out.as_str(), result), ("PARAMETERS\n", Ok(0)), "{encoding}");
    }
}

/// What a program which is not there sets (`sets`) goes into the items of the program which calls it in the bytes of
/// the encoding of its source (CALL HRLHLHPDF902; GUID-12D27CD2), and so does a text of `returning`, in
/// an item which is not a number (HRLHLHPDF804).
#[test]
fn description_texts_calls_set_in_the_encoding_of_the_source_hrlhlhpdf902() {
    let main = program(
        "01 W PIC X(6). 01 X PIC X(4). 01 Y PIC X(4).",
        "",
        "",
        "    CALL \"SUB\" USING W X\n    IF W = \"日本語\" AND X = \"日本\" DISPLAY \"CALL\" END-IF\n    CALL \"BACK\" RETURNING Y\n    IF Y = \"日\" DISPLAY \"BACK\" END-IF.",
    );
    let toml = "[[calls]]\nprogram = 'SUB'\n[calls.sets]\nW = '日本語'\nX = '日本'\n[[calls]]\nprogram = 'BACK'\nreturning = '日'\n";
    for encoding in ENCODINGS {
        let (out, result) = outcome(toml, &main, encoding);
        assert_eq!((out.as_str(), result), ("CALL\nBACK\n", Ok(0)), "{encoding}");
    }
}

/// T0684: an object reference (HRLHLHPDF620S008) gets no text of `returning` in these encodings either: '日' is two bytes,
/// which would be the number of an object. In UTF-8 see `described_programs_give_items_of_any_type_with_1024_sjz1742952238557`.
#[test]
fn description_texts_returning_into_an_object_reference_hrlhlhpdf620s008() {
    let main = program("01 R OBJECT REFERENCE.", "", "", "    DISPLAY \"STARTED\"\n    CALL \"BACK\" RETURNING R\n    DISPLAY \"NOT HERE\".");
    for encoding in ENCODINGS {
        for text in ["日", "ab"] {
            let (out, result) = outcome(&format!("[[calls]]\nprogram = 'BACK'\nreturning = '{text}'\n"), &main, encoding);
            let expected = "in the description of the input, R is an object reference, and cannot get a value".to_string();
            assert_eq!((out.as_str(), result), ("STARTED\n", Err(expected)), "{encoding} {text}");
        }
    }
}

/// The value of an environment variable of the description (ENVIRONMENT-VALUE, HRLHLHPDF80D) is in the bytes of the
/// encoding of the source, as the system gives it to a program on UNIX.
#[test]
fn description_texts_environment_in_the_encoding_of_the_source_hrlhlhpdf80d() {
    let main = program(
        "01 V PIC X(6).",
        "",
        "",
        "    DISPLAY \"NAME\" UPON ENVIRONMENT-NAME\n    ACCEPT V FROM ENVIRONMENT-VALUE\n    IF V = \"日本語\" DISPLAY \"ENVIRONMENT\" END-IF.",
    );
    for encoding in ENCODINGS {
        let (out, result) = outcome("environment = { NAME = '日本語' }\n", &main, encoding);
        assert_eq!((out.as_str(), result), ("ENVIRONMENT\n", Ok(0)), "{encoding}");
    }
}

/// A text with a character which the encoding of the source has no code for (한), or two codes for (∪ in Shift_JIS),
/// is refused naming it: `parm` and `parameters` before the program starts, a value for ACCEPT, of an environment
/// variable and what a call sets when the program needs it, before it gets anything of it (GUID-12D27CD2).
#[test]
fn description_texts_without_one_code_are_refused_guid_12d27cd2() {
    for (encoding, text) in [("Shift_JIS", "한"), ("EUC-JP", "한"), ("Shift_JIS", "∪")] {
        let accept = program("01 A PIC X(6).", "", "", "    DISPLAY \"STARTED\"\n    ACCEPT A\n    DISPLAY \"ACCEPTED\".");
        let (out, result) = outcome(&format!("accept = ['{text}']\n"), &accept, encoding);
        assert!(result.as_ref().unwrap_err().contains(&refused(text, "the value 1 for ACCEPT", encoding)), "{encoding}: {result:?}");
        assert_eq!(out, "STARTED\n", "{encoding}");

        let parm = program("", "01 P. 05 L PIC S9(4) COMP. 05 T PIC X(10).", " USING P", "    DISPLAY \"STARTED\".");
        let (out, result) = outcome(&format!("parm = '{text}'\n"), &parm, encoding);
        assert!(result.as_ref().unwrap_err().contains(&refused(text, "`parm`", encoding)), "{encoding}: {result:?}");
        assert!(out.is_empty(), "{encoding}");

        let parameters = program("", "01 P. 05 T PIC X(6).", " USING P", "    DISPLAY \"STARTED\".");
        let (out, result) = outcome(&format!("[[parameters]]\nname = 'P'\n[parameters.values]\nT = '{text}'\n"), &parameters, encoding);
        assert!(result.as_ref().unwrap_err().contains(&refused(text, "T", encoding)), "{encoding}: {result:?}");
        assert!(out.is_empty(), "{encoding}");

        let environment = program("01 V PIC X(6).", "", "", "    DISPLAY \"NAME\" UPON ENVIRONMENT-NAME\n    ACCEPT V FROM ENVIRONMENT-VALUE\n    DISPLAY \"ACCEPTED\".");
        let (out, result) = outcome(&format!("environment = {{ NAME = '{text}' }}\n"), &environment, encoding);
        assert!(result.as_ref().unwrap_err().contains(&refused(text, "environment.NAME", encoding)), "{encoding}: {result:?}");
        assert!(!out.contains("ACCEPTED"), "{encoding}");

        let call = program("01 W PIC X(6).", "", "", "    CALL \"SUB\" USING W\n    DISPLAY \"CALLED\".");
        let (out, result) = outcome(&format!("[[calls]]\nprogram = 'SUB'\n[calls.sets]\nW = '{text}'\n"), &call, encoding);
        assert!(result.as_ref().unwrap_err().contains(&refused(text, "W", encoding)), "{encoding}: {result:?}");
        assert!(!out.contains("CALLED"), "{encoding}");
    }
}

/// What a program which is not there sets by EXEC CICS LINK (dfhp4_link), which the description tells as for CALL,
/// goes into the COMMAREA in the bytes of the encoding of the source; a character without one code is refused.
#[test]
fn description_texts_cics_link_sets_in_the_encoding_of_the_source_dfhp4_link() {
    let main = program("01 C PIC X(6).", "01 DFHCOMMAREA PIC X(4).", "", "    CICS{LINK PROGRAM('SUB') COMMAREA(C)}\n    IF C = \"日本語\" DISPLAY \"LINK\" END-IF\n    CICS{RETURN}.");
    for encoding in ENCODINGS {
        let (out, result) = outcome("[cics]\n[[calls]]\nprogram = 'SUB'\n[calls.sets]\nC = '日本語'\n", &main, encoding);
        assert_eq!((out.as_str(), result), ("LINK\n", Ok(0)), "{encoding}");
    }
    let (out, result) = outcome("[cics]\n[[calls]]\nprogram = 'SUB'\n[calls.sets]\nC = '한'\n", &main, "Shift_JIS");
    assert!(result.as_ref().unwrap_err().contains(&refused("한", "C", "Shift_JIS")), "{result:?}");
    assert!(!out.contains("LINK"));
}

/// The request of `cics.web` is in the characters of the program, as CICS gives it "in the EBCDIC code page specified
/// by the LOCALCCSID": WEB EXTRACT (dfhp4_webextract; EXTRACT WEB of Enterprise Developer, HRRHCAPISE0I) gives the
/// path and the query string, WEB READ HTTPHEADER and QUERYPARM (dfhp4_webread) the value of a header and of a
/// parameter, in the bytes of the encoding of the source, with their lengths in them: '/日本' has 5. A character
/// without one code is refused naming it.
#[test]
fn description_texts_web_extract_in_the_encoding_of_the_source_dfhp4_webextract() {
    let data = "01 T PIC X(20). 01 PL PIC S9(8) COMP. 01 QS PIC X(20). 01 QL PIC S9(8) COMP. 01 V PIC X(20). 01 VL PIC S9(8) COMP.";
    let procedure = "    MOVE 20 TO PL\n    MOVE 20 TO QL\n    CICS{WEB EXTRACT PATH(T) PATHLENGTH(PL) QUERYSTRING(QS) QUERYSTRLEN(QL)}\n\
        IF PL = 5 AND T(1:5) = \"/日本\" AND QL = 6 AND QS(1:6) = \"a=日本\" DISPLAY \"EXTRACT\" END-IF\n\
        MOVE 20 TO VL\n    CICS{WEB READ HTTPHEADER('X-Name') NAMELENGTH(6) VALUE(V) VALUELENGTH(VL)}\n\
        IF VL = 6 AND V(1:6) = \"日本語\" DISPLAY \"HEADER\" END-IF\n\
        MOVE 20 TO VL\n    CICS{WEB READ QUERYPARM('a') NAMELENGTH(1) VALUE(V) VALUELENGTH(VL)}\n\
        IF VL = 4 AND V(1:4) = \"日本\" DISPLAY \"QUERYPARM\" END-IF\n    CICS{RETURN}.";
    let main = program(data, "01 DFHCOMMAREA PIC X(4).", "", procedure);
    let web = |path: &str| {
        format!("[cics]\n[cics.web]\nmethod = 'GET'\npath = '{path}'\nquery = 'a=日本'\nversion = 'HTTP/1.1'\nscheme = 'http'\nhost = 'h'\nheaders = [{{ name = 'X-Name', value = '日本語' }}]\n")
    };
    for encoding in ENCODINGS {
        let (out, result) = outcome(&web("/日本"), &main, encoding);
        assert_eq!((out.as_str(), result), ("EXTRACT\nHEADER\nQUERYPARM\n", Ok(0)), "{encoding}");
    }
    let (out, result) = outcome(&web("/한"), &main, "Shift_JIS");
    let error = result.unwrap_err();
    assert!(
        error.contains("not supported: PATH of `cics.web` is \"/한\", with '한', for which Shift_JIS, the encoding in which the source is read, has no code, or more than one"),
        "{error}"
    );
    assert!(!out.contains("EXTRACT"));
}

/// The `arguments` (ACCEPT FROM ARGUMENT-VALUE and COMMAND-LINE, HRLHLHPDF801) are in the bytes of the encoding of the
/// source, as the system gives them to a program on UNIX; one with a character without one code is refused before the
/// program starts, as compiled programs read them then.
#[test]
fn description_texts_arguments_in_the_encoding_of_the_source_hrlhlhpdf801() {
    let main = program(
        "01 A PIC X(6). 01 L PIC X(12).",
        "",
        "",
        "    ACCEPT A FROM ARGUMENT-VALUE\n    ACCEPT L FROM COMMAND-LINE\n    IF A = \"日本語\" AND L = \"日本語 日本\" DISPLAY \"ARGUMENTS\" END-IF.",
    );
    for encoding in ENCODINGS {
        let (out, result) = outcome("arguments = ['日本語', '日本']\n", &main, encoding);
        assert_eq!((out.as_str(), result), ("ARGUMENTS\n", Ok(0)), "{encoding}");
    }
    for (encoding, text) in [("Shift_JIS", "∪"), ("EUC-JP", "한")] {
        let (out, result) = outcome(&format!("arguments = ['a', '{text}']\n"), &main, encoding);
        assert!(result.as_ref().unwrap_err().contains(&refused(text, "the argument 2", encoding)), "{encoding}: {result:?}");
        assert!(out.is_empty(), "{encoding}");
    }
}

/// The length of `parm` has to fit into a halfword (GUID-12D27CD2: in the bytes of the source), counted in the bytes
/// of the encoding of the source: 11000 kanji have 22000 bytes in Shift_JIS and EUC-JP, and so fit, though they have
/// 33000 in UTF-8; 16384 have 32768, one too many.
#[test]
fn description_texts_parm_length_counts_bytes_of_the_encoding_guid_12d27cd2() {
    let main = program("", "01 P. 05 L PIC S9(4) COMP. 05 T PIC X(22000).", " USING P", "    IF L = 22000 AND T(1:2) = \"日\" AND T(21999:2) = \"日\" DISPLAY \"PARM 22000\" END-IF.");
    for encoding in ENCODINGS {
        let (out, result) = outcome(&format!("parm = '{}'\n", "日".repeat(11000)), &main, encoding);
        assert_eq!((out.as_str(), result), ("PARM 22000\n", Ok(0)), "{encoding}");
    }
    let (out, result) = outcome(&format!("parm = '{}'\n", "日".repeat(16384)), &main, "Shift_JIS");
    let error = result.unwrap_err();
    assert!(error.contains("parm is too long: it has 32768 bytes in Shift_JIS, and its length has to fit into a halfword"), "{error}");
    assert!(out.is_empty());
}

/// The names of query parameters and headers "are not case sensitive" (dfhp4_webread; RFC 7230, 3.2), but only letters
/// of single-byte characters are folded: the second byte of ア (X'8341') and of ヂ (X'8361') in Shift_JIS are 'A' and
/// 'a', and still QUERYPARM('ヂ'), STARTBROWSE QUERYPARM('ヂ') and HTTPHEADER('ヂ') do not find ア, while 'x-name'
/// finds 'X-Name'.
#[test]
fn description_texts_web_names_fold_only_single_bytes_dfhp4_webread() {
    let data = "01 V PIC X(20). 01 VL PIC S9(8) COMP. 01 R PIC S9(8) COMP. 01 NM PIC X(2).";
    let procedure = "    MOVE 20 TO VL\n    CICS{WEB READ QUERYPARM('ヂ') NAMELENGTH(2) VALUE(V) VALUELENGTH(VL) RESP(R)}\n    IF R = 13 DISPLAY \"NOTFND\" END-IF\n\
        MOVE 'ヂ' TO NM\n    CICS{WEB STARTBROWSE QUERYPARM(NM) NAMELENGTH(2) RESP(R)}\n    IF R = 13 DISPLAY \"NOTFND\" END-IF\n\
        MOVE 20 TO VL\n    CICS{WEB READ HTTPHEADER('ヂ') NAMELENGTH(2) VALUE(V) VALUELENGTH(VL) RESP(R)}\n    IF R = 13 DISPLAY \"NOTFND\" END-IF\n\
        MOVE 20 TO VL\n    CICS{WEB READ QUERYPARM('ア') NAMELENGTH(2) VALUE(V) VALUELENGTH(VL)}\n    DISPLAY V(1:VL)\n\
        MOVE 20 TO VL\n    CICS{WEB READ HTTPHEADER('x-name') NAMELENGTH(6) VALUE(V) VALUELENGTH(VL)}\n    DISPLAY V(1:VL)\n    CICS{RETURN}.";
    let main = program(data, "01 DFHCOMMAREA PIC X(4).", "", procedure);
    let toml = "[cics]\n[cics.web]\nmethod = 'GET'\npath = '/'\nquery = 'ア=1'\nversion = 'HTTP/1.1'\nscheme = 'http'\nhost = 'h'\n\
        headers = [{ name = 'ア', value = '2' }, { name = 'X-Name', value = '3' }]\n";
    let (out, result) = outcome(toml, &main, "Shift_JIS");
        assert_eq!((out.as_str(), result), ("NOTFND\nNOTFND\nNOTFND\n1\n3\n", Ok(0)));
}

/// In ISO-2022-JP every byte of a name is of ASCII, also those of a kanji after ESC $ B (WHATWG Encoding Standard
/// 12.2.1): チ is ESC $ B %A ESC ( B and メ ESC $ B %a ESC ( B, so the names are compared by their characters
/// (dfhp4_webread, "not case sensitive"): HTTPHEADER('メ'), QUERYPARM('メ') and STARTBROWSE QUERYPARM('メ') do not find
/// チ, while HTTPHEADER('チ') does, and 'x-name' finds 'X-Name'. Only characters of ASCII separate the pairs of the
/// query string and escape: 界 is ESC $ B 3& ESC ( B and ア ESC $ B %" ESC ( B, and QUERYPARM('界') and FORMFIELD('ア')
/// of GET find them in 'チ=1&界=4&ア=5'.
#[test]
fn description_texts_web_names_in_iso_2022_jp_fold_only_single_bytes_dfhp4_webread_whatwg_12_2_1() {
    let data = "01 V PIC X(20). 01 VL PIC S9(8) COMP. 01 R PIC S9(8) COMP. 01 NM PIC X(8).";
    let procedure = "    MOVE 20 TO VL\n    CICS{WEB READ HTTPHEADER('メ') NAMELENGTH(8) VALUE(V) VALUELENGTH(VL) RESP(R)}\n    IF R = 13 DISPLAY \"NOTFND\" END-IF\n\
        MOVE 20 TO VL\n    CICS{WEB READ QUERYPARM('メ') NAMELENGTH(8) VALUE(V) VALUELENGTH(VL) RESP(R)}\n    IF R = 13 DISPLAY \"NOTFND\" END-IF\n\
        MOVE 'メ' TO NM\n    CICS{WEB STARTBROWSE QUERYPARM(NM) NAMELENGTH(8) RESP(R)}\n    IF R = 13 DISPLAY \"NOTFND\" END-IF\n\
        MOVE 20 TO VL\n    CICS{WEB READ HTTPHEADER('チ') NAMELENGTH(8) VALUE(V) VALUELENGTH(VL)}\n    DISPLAY V(1:VL)\n\
        MOVE 20 TO VL\n    CICS{WEB READ QUERYPARM('チ') NAMELENGTH(8) VALUE(V) VALUELENGTH(VL)}\n    DISPLAY V(1:VL)\n\
        MOVE 20 TO VL\n    CICS{WEB READ QUERYPARM('界') NAMELENGTH(8) VALUE(V) VALUELENGTH(VL)}\n    DISPLAY V(1:VL)\n\
        MOVE 20 TO VL\n    CICS{WEB READ FORMFIELD('ア') NAMELENGTH(8) VALUE(V) VALUELENGTH(VL)}\n    DISPLAY V(1:VL)\n\
        MOVE 20 TO VL\n    CICS{WEB READ HTTPHEADER('x-name') NAMELENGTH(6) VALUE(V) VALUELENGTH(VL)}\n    DISPLAY V(1:VL)\n    CICS{RETURN}.";
    let main = program(data, "01 DFHCOMMAREA PIC X(4).", "", procedure);
    let toml = "[cics]\n[cics.web]\nmethod = 'GET'\npath = '/'\nquery = 'チ=1&界=4&ア=5'\nversion = 'HTTP/1.1'\nscheme = 'http'\nhost = 'h'\n\
        headers = [{ name = 'チ', value = '2' }, { name = 'X-Name', value = '3' }]\n";
    let (out, result) = outcome(toml, &main, "ISO-2022-JP");
    assert_eq!((out.as_str(), result), ("NOTFND\nNOTFND\nNOTFND\n2\n1\n4\n5\n3\n", Ok(0)));
}

/// The parse of `parm` refuses a text of more than 32767 characters, which has more bytes in every encoding; one of
/// fewer characters, but more than 32767 bytes in the encoding of the source, is refused when the program starts
/// (GUID-12D27CD2): 11000 kanji have 33000 bytes in UTF-8, 22000 in Shift_JIS.
#[test]
fn description_texts_parm_too_long_when_read_and_when_started_guid_12d27cd2() {
    let error = Description::parse(&format!("format = 1\nparm = '{}'\n", "a".repeat(32768)), "in.toml", Path::new("")).unwrap_err().to_string();
    assert!(error.contains("parm is too long"), "{error}");
    Description::parse(&format!("format = 1\nparm = '{}'\n", "a".repeat(32767)), "in.toml", Path::new("")).unwrap();
    let d = Description::parse(&format!("format = 1\nparm = '{}'\n", "日".repeat(11000)), "in.toml", Path::new("")).unwrap();
    let error = cobaltite_interp::description::given::given(&d, "MAIN", &["P".to_string()], &|_| false, None).unwrap_err();
    assert_eq!(error, "parm is too long: it has 33000 bytes in UTF-8, and its length has to fit into a halfword");
    let fits = cobaltite_interp::description::given::given(&d, "MAIN", &["P".to_string()], &|_| false, Some("Shift_JIS")).unwrap().unwrap();
    assert_eq!(fits.len(), 2 + 22000);
}

/// Texts whose second bytes in Shift_JIS are X'5C', the backslash of ASCII: ソ (X'835C') and 表 (X'955C'), go in as
/// they are through ACCEPT (HRLHLHPDF801), `parm`, `arguments` and the query string of `cics.web` (dfhp4_webread),
/// where '&' and '=' are found only between characters.
#[test]
fn description_texts_with_5c_second_bytes_hrlhlhpdf801() {
    let main = program(
        "01 A PIC X(4). 01 G PIC X(4).",
        "01 P. 05 L PIC S9(4) COMP. 05 T PIC X(4).",
        " USING P",
        "    ACCEPT A\n    ACCEPT G FROM ARGUMENT-VALUE\n    IF A = \"ソ表\" AND G = \"表ソ\" AND L = 4 AND T = \"ソ表\" DISPLAY \"5C\" END-IF.",
    );
    let (out, result) = outcome("accept = ['ソ表']\narguments = ['表ソ']\nparm = 'ソ表'\n", &main, "Shift_JIS");
    assert_eq!((out.as_str(), result), ("5C\n", Ok(0)));
    let web = program(
        "01 V PIC X(20). 01 VL PIC S9(8) COMP.",
        "01 DFHCOMMAREA PIC X(4).",
        "",
        "    MOVE 20 TO VL\n    CICS{WEB READ QUERYPARM('表') NAMELENGTH(2) VALUE(V) VALUELENGTH(VL)}\n    IF VL = 4 AND V(1:4) = \"ソ表\" DISPLAY \"QUERY\" END-IF\n    CICS{RETURN}.",
    );
    let toml = "[cics]\n[cics.web]\nmethod = 'GET'\npath = '/'\nquery = '表=ソ表&ソ=1'\nversion = 'HTTP/1.1'\nscheme = 'http'\nhost = 'h'\n";
    let (out, result) = outcome(toml, &web, "Shift_JIS");
    assert_eq!((out.as_str(), result), ("QUERY\n", Ok(0)));
}

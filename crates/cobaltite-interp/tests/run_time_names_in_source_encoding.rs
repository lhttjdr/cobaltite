//! Names which a program gives at run time, of programs (CALL, CANCEL, HRLHLHPDF902 ENTRY), methods (INVOKE,
//! HRLHLHOOXT07 METHOD-ID), files (ASSIGN, the filename mapping BKFHFHNAMEU002) and environment variables, in a
//! source read in Shift_JIS or EUC-JP. A literal has the bytes of its characters in the encoding of the source,
//! and so has an item to which one was moved (prnals 8.11 of Server Express 2.0: the name is the characters of
//! the run unit), so the name is those bytes read in it: the characters which the called program, the method or
//! the file has. Bytes which are no character of the encoding are refused, naming them, before the statement
//! does anything, as they would name another program or file, or none.
//!
//! The tests are named `run_time_names_*`; the Java and native back ends check the same programs.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

const ENCODINGS: [&str; 2] = ["Shift_JIS", "EUC-JP"];

/// The sources lowered, each read in `encoding` as `cobaltite run --encoding` has it, with Micro Focus on UNIX.
fn lowered(sources: &[&str], encoding: &str) -> Vec<cobaltite_ir::Program> {
    lowered_with(sources, encoding, &[])
}

/// [`lowered`] under the policy of `--unspecified` with these arguments.
fn lowered_with(sources: &[&str], encoding: &str, policy: &[&str]) -> Vec<cobaltite_ir::Program> {
    lowered_on(Some(cobaltite_rules::Platform::Unix), sources, encoding, policy)
}

/// [`lowered_with`] by the rules for this platform; `None` is what the command line has without rules which name one.
fn lowered_on(platform: Option<cobaltite_rules::Platform>, sources: &[&str], encoding: &str, policy: &[&str]) -> Vec<cobaltite_ir::Program> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = platform;
    for a in policy {
        rules.unspecified.take(a).unwrap();
    }
    let rules = std::sync::Arc::new(rules);
    let mut all = Vec::new();
    for source in sources {
        cobaltite_core::util::set_thread_source_encoding(Some(encoding)).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
        let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: false, coverage: false });
        cobaltite_core::util::set_thread_source_encoding(None).unwrap();
        all.push(lowered.unwrap_or_else(|e| panic!("{encoding}: {:?}\n{source}", e.into_iter().map(|e| e.text).collect::<Vec<_>>())));
    }
    let programs = cobaltite_ir::join(all);
    assert!(programs.iter().all(|p| p.source_encoding.as_deref() == Some(encoding)));
    programs
}

/// What the programs show, and how they fail.
fn shown(sources: &[&str], encoding: &str) -> String {
    shown_with(sources, encoding, &[])
}

/// [`shown`] under the policy of `--unspecified` with these arguments.
fn shown_with(sources: &[&str], encoding: &str, policy: &[&str]) -> String {
    shown_by(&lowered_with(sources, encoding, policy))
}

/// What these programs show, and how they fail.
fn shown_by(programs: &[cobaltite_ir::Program]) -> String {
    let mut out = Vec::new();
    match run(programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

const CALLED: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"日本語\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C PIC 9 VALUE 0.\n\
                      PROCEDURE DIVISION.\n    ADD 1 TO C\n    DISPLAY \"IN \" C\n    GOBACK.\nENTRY \"入口\".\n    DISPLAY \"ENTRY\"\n    GOBACK.\n\
                      END PROGRAM \"日本語\".\n";

fn caller(data: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC X(20) VALUE \"日本語\".\n\
         01 E PIC X(20) VALUE \"入口\".\n{data}\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM MAIN.\n"
    )
}

/// HRLHLHPDF902: CALL of a literal or an item with the Japanese PROGRAM-ID and ENTRY name finds them, in
/// Shift_JIS and EUC-JP; CANCEL of the name makes the next CALL find the program in its initial state. A
/// DBCS literal (N"..." with DBCS, HRCDRHCDIR2I) names it too, in the encoding of the source.
#[test]
fn run_time_names_call_and_cancel_japanese_programs_hrlhlhpdf902() {
    let statements = "    CALL \"日本語\"\n    CALL N\n    CALL \"入口\"\n    CALL E\n    CANCEL \"日本語\"\n    CALL N\n    CANCEL N\n    CALL \"日本語\"\n    CALL N\"日本語\"\n    CALL N\"入口\"\n    CANCEL N\"日本語\"\n    CALL N";
    for encoding in ENCODINGS {
        assert_eq!(shown(&[&format!("$SET DBCS\"3\"\n{}", caller("", statements)), CALLED], encoding), "IN 1\nIN 2\nENTRY\nENTRY\nIN 1\nIN 1\nIN 2\nENTRY\nIN 1\n", "{encoding}");
    }
}

/// CALL (HRLHLHPDF804) of a name with bytes which are no character of the encoding is refused, with the item and
/// the bytes, before CALL looks for a program. One byte from X"80" on is the number of a routine for Micro Focus
/// (design/library-routines.md).
#[test]
fn run_time_names_call_with_bytes_of_no_character_is_refused_hrlhlhpdf804() {
    let shown_sjis = shown(&[&caller("", "    DISPLAY \"BEFORE\"\n    CALL X\"81FD\"\n    DISPLAY \"AFTER\""), CALLED], "Shift_JIS");
    assert!(shown_sjis.starts_with("BEFORE\nnot supported: the name of the program: bytes X'81FD' at offset 0 are no character of Shift_JIS"), "{shown_sjis}");
    assert!(!shown_sjis.contains("AFTER"), "{shown_sjis}");
    let shown_euc = shown(&[&caller("", "    MOVE X\"8EFF\" TO N\n    CANCEL N\n    DISPLAY \"AFTER\""), CALLED], "EUC-JP");
    assert!(shown_euc.starts_with("not supported: the name of the program in N: bytes X'8EFF' at offset 0 are no character of EUC-JP"), "{shown_euc}");
}

/// [MF] METHOD-ID with a Japanese literal (HRLHLHOOXT07): INVOKE with that literal, or an item which has it,
/// finds the method; with bytes of no character it is refused.
#[test]
fn run_time_names_invoke_japanese_method_hrlhlhooxt07() {
    let method = |name: &str, statements: &str| format!("METHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n{statements}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    let class = format!(
        "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
         CLASS-OBJECT.\n{}END CLASS-OBJECT.\nOBJECT.\n{}END OBJECT.\nEND CLASS Account.\n",
        method("作成", "    DISPLAY \"MADE\""),
        method("入金", "    DISPLAY \"DEPOSIT\""),
    );
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 M PIC X(10) VALUE \"入金\".\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    for encoding in ENCODINGS {
        let statements = "    INVOKE Account \"作成\"\n    INVOKE Account \"new\" RETURNING A\n    INVOKE A \"入金\"\n    INVOKE A M";
        assert_eq!(shown(&[&client(statements), &class], encoding), "MADE\nDEPOSIT\nDEPOSIT\n", "{encoding}");
    }
    let statements = "    INVOKE Account \"new\" RETURNING A\n    MOVE X\"81FD\" TO M\n    INVOKE A M";
    let shown = shown(&[&client(statements), &class], "Shift_JIS");
    assert!(shown.starts_with("not supported: the name of the method in M: bytes X'81FD' at offset 0 are no character of Shift_JIS"), "{shown}");
}

/// The name which the file system has for these characters of a program in `encoding`: on UNIX the bytes of the
/// program as they are, elsewhere the characters (user decision of 2026-12-23).
#[cfg(unix)]
fn on_disk(name: &str, encoding: &str) -> std::ffi::OsString {
    use std::os::unix::ffi::OsStringExt;
    std::ffi::OsString::from_vec(cobaltite_core::util::encode_with(name, Some(encoding)).unwrap())
}

#[cfg(not(unix))]
fn on_disk(name: &str, _encoding: &str) -> std::ffi::OsString {
    name.into()
}

/// A folder of its own for each test, with the folder 日本 in it as the file system names it for `encoding`.
fn folder(name: &str, encoding: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("names-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join(on_disk("日本", encoding))).unwrap();
    dir
}

fn writer(select: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO {select} FILE STATUS S.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 V PIC X(200).\n\
         PROCEDURE DIVISION.\n{statements}\n    OPEN OUTPUT F\n    DISPLAY S\n    WRITE R FROM \"abc\"\n    CLOSE F\n    STOP RUN.\n"
    )
}

/// The Japanese name of a file in ASSIGN is the file of those characters, which on UNIX has the bytes of the program
/// as its name (Shift_JIS ASSIGN "データ.txt" is the file X'8366815B835E2E747874'), and on Windows the characters.
/// So is a path in an environment variable which the program sets, which the filename mapping of Micro Focus reads
/// for an element of the name (BKFHFHNAMEU002); one which the environment of the run has is joined to the rest of
/// the name as bytes.
#[test]
fn run_time_names_assign_japanese_file_names_bkfhfhnameu002() {
    for encoding in ENCODINGS {
        let dir = folder(&encoding.replace('-', "_"), encoding);
        let japan = dir.join(on_disk("日本", encoding));
        // A literal with the whole path.
        let select = format!("\"{}/日本/データ.txt\"", dir.display());
        assert_eq!(shown(&[&writer(&select, "")], encoding), "00\n", "{encoding}");
        assert_eq!(std::fs::read(japan.join(on_disk("データ.txt", encoding))).unwrap(), b"abc", "{encoding}");
        // dd_フォルダ names the folder 日本, as the program sets it: the name of the variable is bytes too.
        let variable = "フォルダ";
        let set = format!("    DISPLAY \"dd_{variable}\" UPON ENVIRONMENT-NAME\n    DISPLAY \"{}/日本\" UPON ENVIRONMENT-VALUE", dir.display());
        assert_eq!(shown(&[&writer(&format!("\"{variable}/帳票.txt\""), &set)], encoding), "00\n", "{encoding}");
        assert_eq!(std::fs::read(japan.join(on_disk("帳票.txt", encoding))).unwrap(), b"abc", "{encoding}");
        // dd_台帳 (with the encoding) names it in the environment of the run, whose name and value are bytes.
        let real = format!("台帳{}", encoding.replace(['-', '_'], ""));
        let mut name = std::ffi::OsString::from("dd_");
        name.push(on_disk(&real, encoding));
        std::env::set_var(name, &japan);
        assert_eq!(shown(&[&writer(&format!("\"{real}/台帳.txt\""), "")], encoding), "00\n", "{encoding}");
        assert_eq!(std::fs::read(japan.join(on_disk("台帳.txt", encoding))).unwrap(), b"abc", "{encoding}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// On UNIX the name is not made UTF-8: the file whose name is the characters in UTF-8 is not the one opened.
#[cfg(unix)]
#[test]
fn run_time_names_assign_bytes_not_utf8_on_unix_bkfhfhnameu002() {
    let dir = folder("unix", "Shift_JIS");
    let select = format!("\"{}/データ.txt\"", dir.display());
    assert_eq!(shown(&[&writer(&select, "")], "Shift_JIS"), "00\n");
    assert!(!dir.join("データ.txt").exists());
    let names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert!(names.contains(&on_disk("データ.txt", "Shift_JIS")), "{names:?}");
    use std::os::unix::ffi::OsStrExt;
    assert_eq!(on_disk("データ.txt", "Shift_JIS").as_bytes(), b"\x83\x66\x81\x5B\x83\x5E.txt");
    let _ = std::fs::remove_dir_all(&dir);
}

/// On UNIX a name in ISO-2022-JP whose kanji has the byte X'2F', the separator of UNIX, is refused when OPEN maps it
/// (BKFHFHNAMEU002), naming the file, before anything is opened: 渥 is ESC $ B 0/ ESC ( B (WHATWG Encoding Standard
/// 12.2.1), which UNIX would take as the folder ESC $ B 0 and the file ESC ( B. No page tells how such a name is given
/// to UNIX: the point UFI015, which no level accepts, at the default and with `UFI015=unguaranteed` and `unguaranteed`.
#[cfg(unix)]
#[test]
fn run_time_names_assign_kanji_with_separator_byte_refused_bkfhfhnameu002() {
    let dir = folder("iso2022", "ISO-2022-JP");
    let select = format!("\"{}/渥.dat\"", dir.display());
    let expected = format!(
        "not supported: the file {}/渥.dat, a character of whose name has the byte X'2F' among its bytes, which UNIX takes as the separator of folders",
        dir.display()
    );
    for (policy, added) in [(&[][..], " (UFI015 unspecified.files."), (&["UFI015=unguaranteed"][..], "; unguaranteed was asked, but "), (&["unguaranteed"][..], "; unguaranteed was asked, but ")] {
        let shown = shown_with(&[&writer(&select, "")], "ISO-2022-JP", policy);
        assert!(shown.starts_with(&expected) && shown.contains("(UFI015 ") && shown.contains(added) && shown.contains("; no level accepts it)"), "{policy:?}: {shown}");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "only the folder 日本");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// On Windows the same name is the characters 渥.dat (BKFHFHNAMEU002), none of which a name cannot have there (Microsoft, "Naming Files, Paths,
/// and Namespaces"): the file is written, and no folder ESC $ B 0. So it is by the rules for Windows, by those which name no platform, as the
/// command line has them, and by those for UNIX: the system decides it, not the rules. FILES-1025.
#[cfg(windows)]
#[test]
fn run_time_names_assign_kanji_with_separator_byte_on_windows_bkfhfhnameu002() {
    use cobaltite_rules::Platform;
    let top = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("names-platforms-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    for (name, platform) in [("windows", Some(Platform::Windows)), ("none", None), ("unix", Some(Platform::Unix))] {
        let dir = top.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let source = writer(&format!("\"{}\\渥.dat\"", dir.display()), "");
        assert_eq!(shown_by(&lowered_on(platform, &[&source], "ISO-2022-JP", &[])), "00\n", "{name}");
        let names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, ["渥.dat"], "{name}");
        assert_eq!(std::fs::read(dir.join("渥.dat")).unwrap(), b"abc", "{name}");
    }
    let _ = std::fs::remove_dir_all(&top);
}

/// A value of an environment variable with bytes which are no character of the encoding is refused when OPEN
/// maps the name of the file with it, naming the variable, the file and the bytes.
#[test]
fn run_time_names_assign_with_bytes_of_no_character_is_refused_bkfhfhnameu002() {
    let set = "    DISPLAY \"dd_JPBAD\" UPON ENVIRONMENT-NAME\n    MOVE X\"81FD\" TO V\n    DISPLAY V UPON ENVIRONMENT-VALUE";
    let shown = shown(&[&writer("\"JPBAD/x.txt\"", set)], "Shift_JIS");
    assert!(
        shown.starts_with("not supported: the value of the environment variable dd_JPBAD, which gives the file F: bytes X'81FD' at offset 0 are no character of Shift_JIS"),
        "{shown}"
    );
}

/// COBDATA which the program sets, with two folders, the second named in Japanese (HRENRHENVV01: a file which is not
/// in the first is looked for in the next): the file データ.txt, which only the second has, is found there, as the
/// bytes of its name and of the folder are those which the system has.
#[cfg(unix)]
#[test]
fn run_time_names_cobdata_with_japanese_folders_hrenrhenvv01() {
    for encoding in ENCODINGS {
        let dir = folder(&format!("cobdata-{}", encoding.replace('-', "_")), encoding);
        let (first, second) = (dir.join(on_disk("甲", encoding)), dir.join(on_disk("日本", encoding)));
        std::fs::create_dir_all(&first).unwrap();
        std::fs::write(second.join(on_disk("データ.txt", encoding)), b"xyz").unwrap();
        // 表 is X'955C' in Shift_JIS: its second byte is no separator, so 表.dat is looked for in COBDATA too.
        std::fs::write(second.join(on_disk("表.dat", encoding)), b"uvw").unwrap();
        let source = |file: &str| format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"{file}\" FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n\
             PROCEDURE DIVISION.\n    DISPLAY \"COBDATA\" UPON ENVIRONMENT-NAME\n    DISPLAY \"{d}/甲:{d}/日本\" UPON ENVIRONMENT-VALUE\n\
             \x20   OPEN INPUT F\n    DISPLAY S\n    READ F\n    DISPLAY R\n    CLOSE F\n    STOP RUN.\n",
            d = dir.display()
        );
        assert_eq!(shown(&[&source("データ.txt")], encoding), "00\nxyz\n", "{encoding}");
        assert_eq!(shown(&[&source("表.dat")], encoding), "00\nuvw\n", "{encoding}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// A message of the filename mapping names the file in the characters of the source, and its own text stays: dd_日本
/// with several paths, of which one before the last is empty, is refused for 日本/表 (BKFHFHNAMEU002, BKFHFHNAMES009).
#[cfg(unix)]
#[test]
fn run_time_names_messages_of_the_mapping_in_japanese_bkfhfhnameu002() {
    let set = "    DISPLAY \"dd_日本\" UPON ENVIRONMENT-NAME\n    DISPLAY \"a;;b\" UPON ENVIRONMENT-VALUE";
    for encoding in ENCODINGS {
        let shown = shown(&[&writer("\"日本/表\"", set)], encoding);
        assert!(shown.starts_with("not supported: the file 日本/表, whose environment variable for 日本 has several paths, a;;b, with an empty one"), "{encoding}: {shown}");
    }
}

/// The class Account of `run_time_names_invoke_japanese_method_hrlhlhooxt07`, with the method 作成 of its class object
/// and 入金 of its objects.
fn account() -> String {
    let method = |name: &str, statements: &str| format!("METHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n{statements}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    format!(
        "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
         CLASS-OBJECT.\n{}END CLASS-OBJECT.\nOBJECT.\n{}END OBJECT.\nEND CLASS Account.\n",
        method("作成", "    DISPLAY \"MADE\""),
        method("入金", "    DISPLAY \"DEPOSIT\""),
    )
}

/// A client of Account with the classes of the class library which the tests of names in data use, and these items.
fn library_client(data: &str, statements: &str) -> String {
    format!(
        "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    \
         Callback IS CLASS \"callback\"\n    entryCallback IS CLASS \"entrycll\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 R PIC 99 COMP-5.\n{data}\n\
         PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM Bank.\n"
    )
}

/// [MF] The component framework (chapter 21 of "OO Programming with Object COBOL", opfwcm; "connect", clbase0a): the
/// null-terminated names of a signal, a socket and a method are read in the encoding of the source, so that the
/// Japanese signal 合図 on the socket 受口 invokes the method 入金 (HRLHLHOOXT07), in Shift_JIS and EUC-JP. Bytes which
/// are no character are refused, naming them; and so are other bytes of the same characters, X'FA5C' after X'ED40'
/// (both U+7E8A in Shift_JIS), as the pages tell only that the names are null-terminated (21.2), not whether such
/// two are one name.
#[test]
fn run_time_names_component_signals_in_japanese_clbase0a() {
    let data = "01 SG PIC X(10) VALUE \"合図\".\n01 SK PIC X(10) VALUE \"受口\".\n01 MT PIC X(10) VALUE \"入金\".";
    let statements = "    MOVE X\"00\" TO SG(5:1) SK(5:1) MT(5:1)\n    INVOKE Account \"new\" RETURNING A\n    INVOKE Account \"new\" RETURNING B\n\
                      \x20   INVOKE A \"makeComponent\"\n    INVOKE B \"makeComponent\"\n    INVOKE A \"defineOutSignal\" USING SG\n\
                      \x20   INVOKE B \"defineInSocket\" USING SK\n    INVOKE B \"defineInSignal\" USING SG SK MT\n    INVOKE A \"connect\" USING B SK\n\
                      \x20   INVOKE A \"isOutputSignal\" USING SG RETURNING R\n    IF R = 1 DISPLAY \"OUT\" END-IF\n\
                      \x20   INVOKE B \"isInputSignal\" USING SK SG RETURNING R\n    IF R = 1 DISPLAY \"IN\" END-IF\n    INVOKE A \"signal\" USING SG";
    for encoding in ENCODINGS {
        assert_eq!(shown(&[&library_client(data, statements), &account()], encoding), "OUT\nIN\nDEPOSIT\n", "{encoding}");
    }
    let data = "01 S1 PIC X(3) VALUE X\"ED4000\".\n01 S2 PIC X(3) VALUE X\"FA5C00\".\n01 S3 PIC X(3) VALUE X\"81FD00\".";
    let made = "    INVOKE Account \"new\" RETURNING A\n    INVOKE A \"makeComponent\"\n";
    let bad = shown(&[&library_client(data, &format!("{made}    INVOKE A \"defineOutSignal\" USING S3")), &account()], "Shift_JIS");
    let expected = "not supported: the name of a signal for \"defineOutSignal\" in S3: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read";
    assert!(bad.starts_with(expected), "{bad}");
    let twice = shown(&[&library_client(data, &format!("{made}    INVOKE A \"defineOutSignal\" USING S1\n    DISPLAY \"DEFINED\"\n    INVOKE A \"signal\" USING S2")), &account()], "Shift_JIS");
    let expected = "DEFINED\nnot supported: the signal 纊 in X'FA5C', which was given in X'ED40' before: the same characters in other bytes, as the pages tell only that the names are null-terminated (21.2), not whether such two are one";
    assert!(twice.starts_with(expected), "{twice}");
}

/// [MF] "getMessage" of a Callback or entryCallback gives back the name which "new" got, "81 characters as it includes
/// the space terminator" (clentr06): the bytes which the program gave, in the encoding of its source, not the UTF-8 of
/// their characters. X'ED40', one of the two codes of U+7E8A in Shift_JIS, stays X'ED40'.
#[test]
fn run_time_names_get_message_gives_the_bytes_of_the_program_clentr06() {
    let data = "01 M PIC X(80) VALUE \"入金\".\n01 G PIC X(81).";
    let statements = "    INVOKE Account \"new\" RETURNING A\n    INVOKE Callback \"new\" USING A M RETURNING C\n    INVOKE C \"getMessage\" RETURNING G\n\
                      \x20   IF G(1:80) = M AND G(81:1) = SPACE DISPLAY \"CALLBACK\" END-IF\n\
                      \x20   MOVE \"表示\" TO M\n    INVOKE entryCallback \"new\" USING M RETURNING C\n    INVOKE C \"getMessage\" RETURNING G\n\
                      \x20   IF G(1:80) = M DISPLAY \"ENTRY\" END-IF\n\
                      \x20   MOVE X\"ED40\" TO M\n    INVOKE Callback \"new\" USING A M RETURNING C\n    INVOKE C \"getMessage\" RETURNING G\n\
                      \x20   IF G(1:2) = X\"ED40\" AND G(3:79) = SPACES DISPLAY \"ED40\" END-IF";
    assert_eq!(shown(&[&library_client(data, statements), &account()], "Shift_JIS"), "CALLBACK\nENTRY\nED40\n");
    let statements = statements.split("    MOVE X\"ED40\"").next().unwrap();
    assert_eq!(shown(&[&library_client(data, statements), &account()], "EUC-JP"), "CALLBACK\nENTRY\n");
}

/// On UNIX the variables which the program sets are those of its bytes (HRLHLHPDF80D, BKFHFHNAMEU002): dd_ with X'ED40'
/// maps the element of X'ED40' of the name of a file, and dd_ with X'FA5C', the other code of the same character
/// U+7E8A in Shift_JIS, does not; the file is then the folder X'ED40', which is not there.
#[cfg(unix)]
#[test]
fn run_time_names_variables_are_bytes_on_unix_hrlhlhpdf80d() {
    let dir = folder("two-codes", "Shift_JIS");
    let source = |code: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO W FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 V PIC X(20) VALUE \"dd_\".\n01 W PIC X(20).\n\
             PROCEDURE DIVISION.\n    MOVE X\"{code}\" TO V(4:2)\n    DISPLAY V UPON ENVIRONMENT-NAME\n    DISPLAY \"{}\" UPON ENVIRONMENT-VALUE\n\
             \x20   MOVE X\"ED40\" TO W(1:2)\n    MOVE \"/a.txt\" TO W(3:6)\n    OPEN OUTPUT F\n    DISPLAY S\n    STOP RUN.\n",
            dir.display()
        )
    };
    assert_eq!(shown(&[&source("ED40")], "Shift_JIS"), "00\n");
    assert!(dir.join("a.txt").exists());
    assert_ne!(shown(&[&source("FA5C")], "Shift_JIS"), "00\n");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the programs write, as bytes, and how they fail.
fn written(sources: &[&str], encoding: &str) -> Vec<u8> {
    let mut out = Vec::new();
    match run(&lowered(sources, encoding), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    out
}

/// [MF] A class `word` whose file in CLASS-CONTROL is `file` (11.2), whose objects display what they do not
/// understand, which "whatdidntIUnderstand" gives (clbase25).
fn class_named(word: &str, file: &str) -> String {
    format!(
        "CLASS-ID. {word} INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {word} IS CLASS \"{file}\"\n    Base IS CLASS \"base\".\n\
         OBJECT.\nMETHOD-ID. \"doesNotUnderstand\".\nLOCAL-STORAGE SECTION.\n01 S OBJECT REFERENCE.\nPROCEDURE DIVISION.\n\
         \x20   INVOKE SELF \"whatdidntIUnderstand\" RETURNING S\n    INVOKE S \"display\"\n    DISPLAY \" not understood\"\n    EXIT METHOD.\n\
         END METHOD \"doesNotUnderstand\".\nEND OBJECT.\nEND CLASS {word}.\n"
    )
}

/// [MF] A client of the classes 口座Α (the file "口座Α") and Å (the file "Å"), which asks the class library for
/// the names of the class and of a message which an object does not understand.
fn names_client(statements: &str) -> String {
    format!(
        "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    口座Α IS CLASS \"口座Α\"\n    Å IS CLASS \"Å\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\nPROCEDURE DIVISION.\n{statements}\n\
         \x20   STOP RUN.\nEND PROGRAM Bank.\n"
    )
}

/// What [`names_client`] asks for 口座Α.
const NAMES_ASKED: &str = "    INVOKE 口座Α \"new\" RETURNING A\n    INVOKE A \"display\"\n    DISPLAY \" \"\n    INVOKE A \"displayRecursion\"\n    DISPLAY \" \"\n\
                           \x20   INVOKE A \"className\" RETURNING T\n    INVOKE T \"display\"\n    DISPLAY \" \"\n\
                           \x20   INVOKE A \"description\" RETURNING T\n    INVOKE T \"display\"\n    DISPLAY \" \"\n\
                           \x20   INVOKE 口座Α \"Name\" RETURNING T\n    INVOKE T \"display\"\n    DISPLAY \" \"\n\
                           \x20   INVOKE 口座Α \"display\"\n    DISPLAY \" \"\n    INVOKE A \"飛ぶα\"";

/// What [`NAMES_ASKED`] shows, as characters.
const NAMES_SHOWN: &str = "an instance of the class 口座α \n...recursive reference to an instance of the class 口座α... \n口座α \n\
                           an instance of the class 口座α \n口座α \nthe class 口座α \n飛ぶα not understood\n";

/// [MF] The class library gives the program the name of a class, "Name" of Behavior (clbeha0i of Server Express 4.0
/// SP2), "className" of Base (clbase06), "description" (clbase0j) and "display" (clbase0m, 17.4.1), and the name of a message,
/// "whatdidntIUnderstand" (clbase25), in the encoding of the source, as all the names of the program (T0261): the
/// file of the class in CLASS-CONTROL "names the class at run time" (11.2), in lower case, 口座α for "口座Α", which
/// is X'8CFB8DC083BF' in Shift_JIS and X'B8FDBAC2A6C1' in EUC-JP, not its UTF-8. A name in lower case with a
/// character which the encoding does not have is refused: å (U+00E5) for the file "Å" (the angstrom sign U+212B, X'81F0' in Shift_JIS and X'A2F2'
/// in EUC-JP), which Shift_JIS does not have, and EUC-JP only in JIS X 0212, whose characters its encoder does not
/// write (the WHATWG encoding standard). The message 飛ぶα has a lower case Greek letter, which "whatdidntIUnderstand"
/// gives back, as its check for upper case letters looks at the characters (clbase25); Java looked at the bytes of
/// their UTF-8, of which X'CE' of α is Î. A user-defined character (gaiji) of Shift_JIS, X'F040', which is read as
/// U+E000, goes back to X'F040'.
#[test]
fn run_time_names_class_names_in_the_encoding_of_the_source_clbase06() {
    for encoding in ENCODINGS {
        let sources = [names_client(NAMES_ASKED), class_named("口座Α", "口座Α"), class_named("Å", "Å")];
        let expected = cobaltite_core::util::encode_with(NAMES_SHOWN, Some(encoding)).unwrap();
        assert_eq!(written(&[&sources[0], &sources[1], &sources[2]], encoding), expected, "{encoding}");
        let statements = "    INVOKE Å \"new\" RETURNING A\n    DISPLAY \"MADE\"\n    INVOKE A \"className\" RETURNING T\n    DISPLAY \"NOT HERE\"";
        let shown = shown(&[&names_client(statements), &class_named("口座Α", "口座Α"), &class_named("Å", "Å")], encoding);
        let refused = format!(
            "MADE\nnot supported: \"className\" of the class library gives a name with the character å (U+00E5), for which {encoding}, the encoding in which the source is read, has no single sequence of bytes"
        );
        assert!(shown.starts_with(&refused), "{encoding}: {shown}");
    }
    let gaiji = [names_client("    INVOKE 口座Α \"new\" RETURNING A\n    INVOKE A \"外\u{E000}\""), class_named("口座Α", "口座Α"), class_named("Å", "Å")];
    let expected = [&[0x8A, 0x4F, 0xF0, 0x40][..], b" not understood\n"].concat();
    assert_eq!(written(&[&gaiji[0], &gaiji[1], &gaiji[2]], "Shift_JIS"), expected);
    let bytes = |text: &str, encoding: &str| cobaltite_core::util::encode_with(text, Some(encoding)).unwrap();
    assert_eq!(bytes("口座α", "Shift_JIS"), [0x8C, 0xFB, 0x8D, 0xC0, 0x83, 0xBF]);
    assert_eq!(bytes("口座α", "EUC-JP"), [0xB8, 0xFD, 0xBA, 0xC2, 0xA6, 0xC1]);
    assert_eq!(bytes("Å", "Shift_JIS"), [0x81, 0xF0]);
    assert_eq!(bytes("Å", "EUC-JP"), [0xA2, 0xF2]);
    assert!(cobaltite_core::util::encode_with("å", Some("EUC-JP")).is_err());
}

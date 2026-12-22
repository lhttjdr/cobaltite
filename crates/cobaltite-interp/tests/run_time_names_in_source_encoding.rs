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
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_rules::Platform::Unix);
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
    let mut out = Vec::new();
    match run(&lowered(sources, encoding), &mut out, &mut Vec::new()) {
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
/// the bytes, before CALL looks for a program (CALL X"91" of Micro Focus, a routine called by number, is not a name
/// either).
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

/// A message of the filename mapping names the file in the characters of the source, and its own text stays: the
/// last element $表 of 日本/$表, with $ and not mapped, is refused (BKFHFHNAMEU002, HHFLCHNAME06).
#[cfg(unix)]
#[test]
fn run_time_names_messages_of_the_mapping_in_japanese_bkfhfhnameu002() {
    for encoding in ENCODINGS {
        let shown = shown(&[&writer("\"日本/$表\"", "")], encoding);
        assert!(shown.starts_with("not supported: the file 日本/$表, whose last element $表 has $ and is not mapped"), "{encoding}: {shown}");
    }
}

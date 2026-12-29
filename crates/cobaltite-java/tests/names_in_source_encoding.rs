//! Names which a program gives, of programs (CALL, CANCEL, HRLHLHPDF902 ENTRY), methods (INVOKE,
//! HRLHLHOOXT07 METHOD-ID, and those which the class library takes in data), files (ASSIGN) and
//! environment variables (DISPLAY UPON ENVIRONMENT-NAME), in a source read in Shift_JIS or EUC-JP,
//! in Java. A literal has the bytes of its characters in the encoding of the source, and so has an
//! item to which one was moved (prnals 8.11 of Server Express 2.0: the name is the characters of
//! the run unit), so the name is those bytes read in it. A literal is read when the program is
//! translated; an item when it runs, by `Cobol.nameOf`, which reads as `decode_strict_with` of
//! cobaltite-core: `decoders_are_those_of_cobaltite_core` compares the two for every sequence of
//! one and two bytes, and of three in EUC-JP.
//!
//! The programs are those of `run_time_names_in_source_encoding.rs` of cobaltite-interp, whose
//! tests pin what they show: `check` runs them in both and compares what they show and write.
//! Where Java refuses what the interpreter does (a file name beyond ASCII of a program in Shift_JIS
//! or EUC-JP on a JVM in UTF-8), the refusal is pinned instead.

mod common;
#[path = "../../cobaltite-interp/tests/unix_names/mod.rs"]
mod unix_names;

use cobaltite_semantics::Dialect;
use common::{check_groups_by, java_main, java_shown, translated_together, with_encoding, with_env, with_rules};

const ENCODINGS: [&str; 2] = ["Shift_JIS", "EUC-JP"];

/// Micro Focus on UNIX, as the tests of the interpreter have it, not in a double-byte environment
/// (run.dbcs-environment, clbase14), where the class library takes the bytes of Japanese names as
/// they are.
fn on_unix() -> cobaltite_semantics::Rules {
    on(cobaltite_rules::Platform::Unix)
}

/// The same with this platform.
fn on(platform: cobaltite_rules::Platform) -> cobaltite_semantics::Rules {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(platform);
    rules.run.dbcs_environment = Some(Some(false));
    rules
}

/// The name of a run for `what` in `encoding`.
fn named(what: &str, encoding: &str) -> String {
    format!("{what}-{}", encoding.replace(['-', '_'], ""))
}

/// What the programs show in Java, the first of them started, and why it failed, with the sources
/// read in `encoding`, with Micro Focus on UNIX.
fn shown(what: &str, sources: &[&str], encoding: &str) -> String {
    let group = vec![sources.iter().map(|s| s.to_string()).collect::<Vec<_>>()];
    with_rules(on_unix(), || with_encoding(encoding, || java_shown(&named(what, encoding), &group, Dialect::MicroFocus))).remove(0)
}

/// Checks that the programs, the first of them started, show and write in Java what they do in
/// the interpreter, with the sources read in `encoding`, with Micro Focus on UNIX, and the JVM
/// in a locale of UTF-8. `@` stands for the folder of their files.
fn check(what: &str, sources: &[&str], encoding: &str) {
    let group = vec![sources.iter().map(|s| s.to_string()).collect::<Vec<_>>()];
    with_rules(on_unix(), || {
        with_encoding(encoding, || with_env("LC_ALL", "C.UTF-8".into(), || check_groups_by(&named(what, encoding), &group, &[], Dialect::MicroFocus)))
    });
}

/// [`check`] of a program which opens its file F for output: it does, in Java (with status 00) and so in the
/// interpreter, and writes the same file.
fn check_writes(what: &str, sources: &[&str], encoding: &str) {
    assert_eq!(shown(what, sources, encoding), "00\n", "{what} {encoding}");
    check(what, sources, encoding);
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
/// DBCS literal (N"..." with DBCS, HRCDRHCDIR2I) names it too, in the encoding of the source. As
/// `run_time_names_call_and_cancel_japanese_programs_hrlhlhpdf902` of the interpreter.
#[test]
fn call_and_cancel_japanese_programs_hrlhlhpdf902() {
    let statements = "    CALL \"日本語\"\n    CALL N\n    CALL \"入口\"\n    CALL E\n    CANCEL \"日本語\"\n    CALL N\n    CANCEL N\n    CALL \"日本語\"";
    let dbcs = "    CALL N\"日本語\"\n    CALL N\"入口\"\n    CANCEL N\"日本語\"\n    CALL N";
    for encoding in ENCODINGS {
        assert_eq!(shown("names-call", &[&caller("", statements), CALLED], encoding), "IN 1\nIN 2\nENTRY\nENTRY\nIN 1\nIN 1\n", "{encoding}");
        check("names-call", &[&caller("", statements), CALLED], encoding);
        check("names-call-dbcs", &[&format!("$SET DBCS\"3\"\n{}", caller("", &format!("{statements}\n{dbcs}"))), CALLED], encoding);
    }
}

/// A name in an item with bytes which are no character of the encoding is refused when the program
/// runs, with the item and the bytes, before CALL or CANCEL looks for a program, as in the
/// interpreter (`run_time_names_call_with_bytes_of_no_character_is_refused_hrlhlhpdf804`); in a
/// literal it is refused when the program is translated.
#[test]
fn names_with_bytes_of_no_character_are_refused() {
    let euc = caller("", "    MOVE X\"8EFF\" TO N\n    CANCEL N\n    DISPLAY \"AFTER\"");
    let shown_euc = shown("names-bad", &[&euc, CALLED], "EUC-JP");
    let expected = "not supported: the name of the program in N: bytes X'8EFF' at offset 0 are no character of EUC-JP, the encoding in which the source is read";
    assert!(shown_euc.contains(expected) && !shown_euc.contains("AFTER"), "{shown_euc}");
    check("names-bad", &[&euc, CALLED], "EUC-JP");
    let sjis = caller("", "    DISPLAY \"BEFORE\"\n    MOVE X\"81FD\" TO N\n    CALL N\n    DISPLAY \"AFTER\"");
    let shown_sjis = shown("names-bad", &[&sjis, CALLED], "Shift_JIS");
    let expected = "not supported: the name of the program in N: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read";
    assert!(shown_sjis.starts_with("BEFORE\n") && shown_sjis.contains(expected) && !shown_sjis.contains("AFTER"), "{shown_sjis}");
    check("names-bad", &[&sjis, CALLED], "Shift_JIS");
    let errors = with_encoding("Shift_JIS", || translated_together(&[caller("", "    CALL X\"81FD\""), CALLED.to_string()], Dialect::MicroFocus)).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("CALL X'81FD': bytes X'81FD' at offset 0 are no character of Shift_JIS")), "{errors:?}");
}

fn method(name: &str, statements: &str) -> String {
    format!("METHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n{statements}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n")
}

/// The class Account, with the method 作成 of its class object and 入金 of its objects.
fn account() -> String {
    format!(
        "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
         CLASS-OBJECT.\n{}END CLASS-OBJECT.\nOBJECT.\n{}END OBJECT.\nEND CLASS Account.\n",
        method("作成", "    DISPLAY \"MADE\""),
        method("入金", "    DISPLAY \"DEPOSIT\""),
    )
}

/// [MF] METHOD-ID with a Japanese literal (HRLHLHOOXT07): INVOKE with that literal, or an item which has it,
/// finds the method; with bytes of no character it is refused, as in the interpreter
/// (`run_time_names_invoke_japanese_method_hrlhlhooxt07`).
#[test]
fn invoke_japanese_method_hrlhlhooxt07() {
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 M PIC X(10) VALUE \"入金\".\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\n"
        )
    };
    let class = account();
    for encoding in ENCODINGS {
        let statements = "    INVOKE Account \"作成\"\n    INVOKE Account \"new\" RETURNING A\n    INVOKE A \"入金\"\n    INVOKE A M";
        assert_eq!(shown("names-invoke", &[&client(statements), &class], encoding), "MADE\nDEPOSIT\nDEPOSIT\n", "{encoding}");
        check("names-invoke", &[&client(statements), &class], encoding);
    }
    let statements = "    INVOKE Account \"new\" RETURNING A\n    MOVE X\"81FD\" TO M\n    INVOKE A M";
    let shown = shown("names-invoke-bad", &[&client(statements), &class], "Shift_JIS");
    let expected = "not supported: the name of the method in M: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read";
    assert!(shown.contains(expected), "{shown}");
    check("names-invoke-bad", &[&client(statements), &class], "Shift_JIS");
}

/// [MF] Names which the class library takes in data are read in the encoding of the source, as INVOKE
/// reads them, and as the interpreter reads them: the message of "respondsTo" (clbeha0m) and "implements"
/// (clbeha0b), in a CharacterArray, the message of a Callback (clcalb06) and the entry-point of an
/// entryCallback (clentr09), in PIC X(80). Bytes which are no character are refused.
#[test]
fn names_which_the_class_library_takes_clbeha0m() {
    let shows = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"表示\".\nPROCEDURE DIVISION.\n    DISPLAY \"SHOWN\"\n    GOBACK.\nEND PROGRAM \"表示\".\n";
    let client = |statements: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    \
             CharacterArray IS CLASS \"chararry\"\n    Callback IS CLASS \"callback\"\n    entryCallback IS CLASS \"entrycll\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n\
             01 X PIC X(10) VALUE \"入金\".\n01 L PIC S9(9) COMP-5 VALUE 4.\n01 R PIC 99 COMP-5.\n01 M PIC X(80) VALUE \"表示\".\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM Bank.\n"
        )
    };
    let asked = "    INVOKE CharacterArray \"withLengthValue\" USING L X RETURNING T\n";
    let statements = format!(
        "{asked}    INVOKE Account \"implements\" USING T RETURNING R\n    DISPLAY \"implements deposit \" R\n\
         \x20   INVOKE Account \"respondsTo\" USING T RETURNING R\n    DISPLAY \"responds to deposit \" R\n\
         \x20   MOVE \"作成\" TO X\n{asked}    INVOKE Account \"respondsTo\" USING T RETURNING R\n    DISPLAY \"responds to make \" R\n\
         \x20   INVOKE Account \"implements\" USING T RETURNING R\n    DISPLAY \"implements make \" R\n\
         \x20   INVOKE Account \"new\" RETURNING A\n    MOVE \"入金\" TO M\n    INVOKE Callback \"new\" USING A M RETURNING C\n    INVOKE C \"invoke\"\n\
         \x20   MOVE \"表示\" TO M\n    INVOKE entryCallback \"new\" USING M RETURNING C\n    INVOKE C \"invoke\""
    );
    let class = account();
    let expected = "implements deposit 001\nresponds to deposit 000\nresponds to make 001\nimplements make 000\nDEPOSIT\nSHOWN\n";
    for encoding in ENCODINGS {
        assert_eq!(shown("names-library", &[&client(&statements), &class, shows], encoding), expected, "{encoding}");
        check("names-library", &[&client(&statements), &class, shows], encoding);
    }
    for (what, bad) in [("respondsTo", "    MOVE X\"81FD\" TO X\n"), ("Callback", "    MOVE X\"81FD\" TO M\n")] {
        let statements = match what {
            "respondsTo" => format!("{bad}{asked}    INVOKE Account \"respondsTo\" USING T RETURNING R"),
            _ => format!("    INVOKE Account \"new\" RETURNING A\n{bad}    INVOKE Callback \"new\" USING A M RETURNING C"),
        };
        let item = if what == "respondsTo" { "T" } else { "M" };
        let shown = shown("names-library-bad", &[&client(&statements), &class, shows], "Shift_JIS");
        let expected = format!("not supported: the name which {item} gives to {}: bytes X'81FD' at offset 0 are no character of Shift_JIS", if what == "respondsTo" { "\"respondsTo\"" } else { what });
        assert!(shown.contains(&expected), "{shown}");
        check("names-library-bad", &[&client(&statements), &class, shows], "Shift_JIS");
    }
}

fn writer(select: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO {select} FILE STATUS S.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 V PIC X(200).\n\
         PROCEDURE DIVISION.\n{statements}\n    OPEN OUTPUT F\n    DISPLAY S\n    WRITE R FROM \"abc\"\n    CLOSE F\n    STOP RUN.\n"
    )
}

/// The Japanese name of a file in ASSIGN, a literal or an item (BKFHFHNAMEU002), on UNIX: its bytes go
/// to the file system as the program has them, as in the interpreter
/// (`run_time_names_assign_japanese_file_names_bkfhfhnameu002`). Java gives a name to the file system
/// as characters, which the JVM makes bytes in its encoding of file names (UTF-8 here): a program in
/// UTF-8 opens the file of those characters, the same as the interpreter; one in Shift_JIS or EUC-JP
/// is refused, as Java would open a file of other bytes. Bytes which are no character are refused too.
#[test]
fn assign_japanese_file_names_bkfhfhnameu002() {
    check_writes("names-assign-literal", &[&writer("\"@/データ.txt\"", "")], "UTF-8");
    check_writes("names-assign-item", &[&writer("V", "    MOVE \"@/帳票.txt\" TO V")], "UTF-8");
    for encoding in ENCODINGS {
        // Windows has names of characters, not of bytes: the file is made.
        if cfg!(windows) {
            check_writes("names-assign-literal", &[&writer("\"@/データ.txt\"", "")], encoding);
            check_writes("names-assign-item", &[&writer("V", "    MOVE \"@/帳票.txt\" TO V")], encoding);
            continue;
        }
        let by_literal = shown("names-assign", &[&writer("\"日本/データ.txt\"", "")], encoding);
        let by_item = shown("names-assign", &[&writer("V", "    MOVE \"日本/帳票.txt\" TO V")], encoding);
        let refused = "whose bytes go to the file system of UNIX as the program has them";
        assert!(by_literal.contains(refused) && by_literal.contains("not supported in Java: the name to which the file F is assigned"), "{by_literal}");
        assert!(by_item.contains(refused) && by_item.contains("which the JVM makes bytes in UTF-8"), "{by_item}");
    }
    let shown = shown("names-assign-bad", &[&writer("V", "    MOVE X\"81FD\" TO V")], "Shift_JIS");
    let expected = "not supported: the name to which the file F is assigned: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read";
    assert!(shown.contains(expected), "{shown}");
    check("names-assign-bad", &[&writer("V", "    MOVE X\"81FD\" TO V")], "Shift_JIS");
}

/// A literal file name beyond ASCII in a program read in ISO-2022-JP, whose kanji are bytes of ASCII after
/// ESC $ B (WHATWG Encoding Standard 12.2.1), is refused when the program is translated, before it runs:
/// `Cobol.nameOf` has no decoder of ISO-2022-JP, and the interpreter gives the file system those bytes
/// (`run_time_names_assign_kanji_with_separator_byte_refused_bkfhfhnameu002`), not the UTF-8 which the JVM would make
/// of the characters (BKFHFHNAMEU002). A name of ASCII is translated. The rules for Windows change nothing of it (FILES-1025).
#[test]
fn assign_file_names_in_iso_2022_jp_refused_bkfhfhnameu002() {
    use cobaltite_rules::Platform;
    for platform in [Platform::Unix, Platform::Windows] {
        let translated = |name: &str| with_rules(on(platform), || with_encoding("ISO-2022-JP", || translated_together(&[writer(&format!("\"{name}\""), "")], Dialect::MicroFocus)));
        for name in ["日本/データ.txt", "渥.dat"] {
            let errors = translated(name).map(|_| ()).unwrap_err();
            let expected = "not supported in Java: the name to which is assigned the file F, read in ISO-2022-JP when the program runs: Cobol.nameOf reads only UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII";
            assert!(errors.iter().any(|e| e.contains(expected)), "{platform:?} {name}: {errors:?}");
        }
        assert!(translated("data.txt").is_ok(), "{platform:?}");
    }
}

/// An environment variable which the program sets with DISPLAY UPON ENVIRONMENT-NAME and
/// ENVIRONMENT-VALUE (HRLHLHPDF80D) maps the name of a file (BKFHFHNAMEU002) before one of the system,
/// as in the interpreter (`run_time_names_assign_japanese_file_names_bkfhfhnameu002`): dd_フォルダ, a
/// Japanese name, in UTF-8, and in Shift_JIS and EUC-JP for フォルダ/a.txt: Java looks at the parts of the name which go to the file
/// system after the mapping, here ASCII, not the Japanese element which dd_ maps; dd_ and COBDATA
/// (HRENRHENVV01) whose names are in an item, in Shift_JIS and EUC-JP. A value with bytes of no
/// character is refused when the file is opened, naming the variable, the file and the bytes
/// (`run_time_names_assign_with_bytes_of_no_character_is_refused_bkfhfhnameu002`).
#[test]
fn variables_which_the_program_sets_map_files_bkfhfhnameu002() {
    let set = |name: &str, value: &str| format!("    DISPLAY \"{name}\" UPON ENVIRONMENT-NAME\n    DISPLAY \"{value}\" UPON ENVIRONMENT-VALUE");
    check_writes("names-set-variable", &[&writer("\"フォルダ/台帳.txt\"", &set("dd_フォルダ", "@"))], "UTF-8");
    for encoding in ENCODINGS {
        let by_item = "    MOVE \"dd_FOLDER\" TO V\n    DISPLAY V UPON ENVIRONMENT-NAME\n    DISPLAY \"@\" UPON ENVIRONMENT-VALUE";
        check_writes("names-set-variable", &[&writer("\"FOLDER/a.txt\"", by_item)], encoding);
        // The colon after the drive of Windows would end a path of COBDATA, which has a list of them on UNIX.
        if cfg!(windows) {
            let dir = unix_names::folder(&format!("names-set-cobdata-{encoding}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            check_writes("names-set-cobdata", &[&writer("\"b.txt\"", &set("COBDATA", dir.to_str().unwrap()))], encoding);
            assert_eq!(std::fs::read(dir.join("b.txt")).unwrap(), b"abc");
            let _ = std::fs::remove_dir_all(&dir);
        } else {
            check_writes("names-set-cobdata", &[&writer("\"b.txt\"", &set("COBDATA", "@"))], encoding);
        }
        check_writes("names-set-japanese-element", &[&writer("\"フォルダ/a.txt\"", &set("dd_フォルダ", "@"))], encoding);
    }
    let bad = "    DISPLAY \"dd_JPBAD\" UPON ENVIRONMENT-NAME\n    MOVE X\"81FD\" TO V\n    DISPLAY V UPON ENVIRONMENT-VALUE";
    let failed = shown("names-set-bad", &[&writer("\"JPBAD/x.txt\"", bad)], "Shift_JIS");
    let expected = "not supported: the value of the environment variable dd_JPBAD, which gives the file F: bytes X'81FD' at offset 0 are no character of Shift_JIS";
    assert!(failed.contains(expected), "{failed}");
    check("names-set-bad", &[&writer("\"JPBAD/x.txt\"", bad)], "Shift_JIS");
    // A Japanese value in Shift_JIS: the interpreter gives its bytes to the file system, which Java does not on a JVM in UTF-8.
    // Windows takes its characters.
    if cfg!(windows) {
        return check_writes("names-set-japanese", &[&writer("\"JP\"", &set("dd_JP", "@/日本.txt"))], "Shift_JIS");
    }
    let japanese = shown("names-set-japanese", &[&writer("\"JP/x.txt\"", &set("dd_JP", "@/日本"))], "Shift_JIS");
    let refused = "not supported in Java: the value of the environment variable dd_JP, which gives the file F, ";
    assert!(japanese.contains(refused) && japanese.contains("/日本, whose bytes go to the file system of UNIX"), "{japanese}");
}

/// How a name goes to the file system is of the machine, not of the platform of the rules: with that of Windows on UNIX a
/// name is still bytes there (BKFHFHNAMEU002 for the mapping). A program in UTF-8 makes the file which the interpreter
/// makes; in Shift_JIS and EUC-JP a Japanese name, or the value which the program sets for its variable, is refused on a
/// JVM in UTF-8, as is a value of the environment with bytes of no character.
#[cfg(unix)]
#[test]
fn names_by_the_machine_with_the_platform_windows_bkfhfhnameu002() {
    use std::os::unix::ffi::OsStringExt;
    let on_windows = || on(cobaltite_rules::Platform::Windows);
    let shown = |what: &str, source: &str, encoding: &str| {
        let group = vec![vec![source.to_string()]];
        with_rules(on_windows(), || with_encoding(encoding, || java_shown(&named(what, encoding), &group, Dialect::MicroFocus))).remove(0)
    };
    let japanese = writer("\"@/データ.txt\"", "");
    assert_eq!(shown("names-windows", &japanese, "UTF-8"), "00\n");
    let group = vec![vec![japanese]];
    with_rules(on_windows(), || with_encoding("UTF-8", || with_env("LC_ALL", "C.UTF-8".into(), || check_groups_by("names-windows-both", &group, &[], Dialect::MicroFocus))));
    let set = "    DISPLAY \"dd_JP\" UPON ENVIRONMENT-NAME\n    DISPLAY \"@/日本.txt\" UPON ENVIRONMENT-VALUE";
    let refused = "whose bytes go to the file system of UNIX as the program has them";
    for encoding in ENCODINGS {
        let by_name = shown("names-windows", &writer("\"データ.txt\"", ""), encoding);
        assert!(by_name.contains("not supported in Java: the name to which the file F is assigned") && by_name.contains(refused), "{by_name}");
        let by_value = shown("names-windows-set", &writer("\"JP\"", set), encoding);
        assert!(by_value.contains("not supported in Java: the value of the environment variable dd_JP, which gives the file F, ") && by_value.contains(refused), "{by_value}");
    }
    let value = std::ffi::OsString::from_vec(b"/tmp/\x81\xFD".to_vec());
    let bad = with_env("dd_JPBAD", value, || shown("names-windows-bad", &writer("\"JPBAD\"", ""), "UTF-8"));
    assert!(bad.contains("not supported in Java: the value of the environment variable dd_JPBAD, which gives the file") && bad.contains("has bytes which are no character of UTF-8"), "{bad}");
}

/// SET ENVIRONMENT of GnuCOBOL sets a variable whose value has no spaces at its end, which the mapping
/// of the name of a file reads before one of the system (DD_ and the name), as in the interpreter.
#[test]
fn set_environment_of_gnucobol() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"OUT\" FILE STATUS S.\n\
                  DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 V PIC X(200) VALUE \"@/g.txt\".\n\
                  PROCEDURE DIVISION.\n    SET ENVIRONMENT \"DD_OUT\" TO V\n    OPEN OUTPUT F\n    DISPLAY S\n    WRITE R FROM \"abc\"\n    CLOSE F\n    STOP RUN.\n";
    check_groups_by("names-set-gnucobol", &[vec![source.to_string()]], &[], Dialect::GnuCobol);
    assert_eq!(java_shown("names-set-gnucobol", &[vec![source.to_string()]], Dialect::GnuCobol), ["00\n"]);
}

/// SORT USING and GIVING (BKFHFHNAMEU002 for the names) open their files as OPEN does: on UNIX a
/// Japanese name of a program in UTF-8 is the file of those characters; one in Shift_JIS or EUC-JP
/// is refused on a JVM in UTF-8, never a file of other bytes.
#[test]
fn sort_files_with_japanese_names_bkfhfhnameu002() {
    for encoding in ["UTF-8", "Shift_JIS", "EUC-JP"] {
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("names-sort-{}-{}", encoding.replace('-', "_"), std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("日本")).unwrap();
        let (from, to) = (dir.join("日本").join("入力.dat"), dir.join("日本").join("出力.dat"));
        std::fs::write(&from, b"cbaabc").unwrap();
        let path = |p: &std::path::Path| p.display().to_string().replace('\\', "/");
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT I ASSIGN TO \"{}\".\n\
             SELECT O ASSIGN TO \"{}\".\n    SELECT W ASSIGN TO \"work\".\nDATA DIVISION.\nFILE SECTION.\nFD I.\n01 IR PIC X(3).\nFD O.\n01 OUT-R PIC X(3).\n\
             SD W.\n01 WR PIC X(3).\nPROCEDURE DIVISION.\n    SORT W ON ASCENDING KEY WR USING I GIVING O\n    DISPLAY \"SORTED\"\n    STOP RUN.\n",
            path(&from),
            path(&to)
        );
        let sorted = shown("names-sort", &[&source], encoding);
        // Windows has names of characters, not of bytes.
        if encoding == "UTF-8" || cfg!(windows) {
            assert_eq!(sorted, "SORTED\n");
            assert_eq!(std::fs::read(&to).unwrap(), b"abccba");
        } else {
            let refused = "not supported in Java: the name to which the file I is assigned";
            assert!(sorted.contains(refused) && sorted.contains("whose bytes go to the file system of UNIX") && !sorted.contains("SORTED"), "{sorted}");
            assert!(!to.exists());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// A client of Account with the classes of the class library which the tests of names in data use, and these items,
/// as `library_client` of the interpreter's tests.
fn library_client(data: &str, statements: &str) -> String {
    format!(
        "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    \
         Callback IS CLASS \"callback\"\n    entryCallback IS CLASS \"entrycll\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 A OBJECT REFERENCE.\n01 B OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\n01 R PIC 99 COMP-5.\n{data}\n\
         PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM Bank.\n"
    )
}

/// [MF] The component framework (opfwcm; "connect", clbase0a) reads the null-terminated names of signals, sockets and
/// methods in the encoding of the source, as the interpreter does (`run_time_names_component_signals_in_japanese_clbase0a`):
/// the Japanese signal 合図 on the socket 受口 invokes 入金. Bytes of no character, and other bytes of the same
/// characters (X'FA5C' after X'ED40', both U+7E8A in Shift_JIS), are refused with the same messages.
#[test]
fn component_signals_in_japanese_clbase0a() {
    let data = "01 SG PIC X(10) VALUE \"合図\".\n01 SK PIC X(10) VALUE \"受口\".\n01 MT PIC X(10) VALUE \"入金\".";
    let statements = "    MOVE X\"00\" TO SG(5:1) SK(5:1) MT(5:1)\n    INVOKE Account \"new\" RETURNING A\n    INVOKE Account \"new\" RETURNING B\n\
                      \x20   INVOKE A \"makeComponent\"\n    INVOKE B \"makeComponent\"\n    INVOKE A \"defineOutSignal\" USING SG\n\
                      \x20   INVOKE B \"defineInSocket\" USING SK\n    INVOKE B \"defineInSignal\" USING SG SK MT\n    INVOKE A \"connect\" USING B SK\n\
                      \x20   INVOKE A \"isOutputSignal\" USING SG RETURNING R\n    IF R = 1 DISPLAY \"OUT\" END-IF\n\
                      \x20   INVOKE B \"isInputSignal\" USING SK SG RETURNING R\n    IF R = 1 DISPLAY \"IN\" END-IF\n    INVOKE A \"signal\" USING SG";
    let class = account();
    for encoding in ENCODINGS {
        assert_eq!(shown("names-components", &[&library_client(data, statements), &class], encoding), "OUT\nIN\nDEPOSIT\n", "{encoding}");
        check("names-components", &[&library_client(data, statements), &class], encoding);
    }
    let data = "01 S1 PIC X(3) VALUE X\"ED4000\".\n01 S2 PIC X(3) VALUE X\"FA5C00\".\n01 S3 PIC X(3) VALUE X\"81FD00\".";
    let made = "    INVOKE Account \"new\" RETURNING A\n    INVOKE A \"makeComponent\"\n";
    let bad = library_client(data, &format!("{made}    INVOKE A \"defineOutSignal\" USING S3"));
    let shown_bad = shown("names-components-bad", &[&bad, &class], "Shift_JIS");
    let expected = "not supported: the name of a signal for \"defineOutSignal\" in S3: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read";
    assert!(shown_bad.contains(expected), "{shown_bad}");
    check("names-components-bad", &[&bad, &class], "Shift_JIS");
    let twice = library_client(data, &format!("{made}    INVOKE A \"defineOutSignal\" USING S1\n    DISPLAY \"DEFINED\"\n    INVOKE A \"signal\" USING S2"));
    let shown_twice = shown("names-components-twice", &[&twice, &class], "Shift_JIS");
    let expected = "not supported: the signal 纊 in X'FA5C', which was given in X'ED40' before: the same characters in other bytes";
    assert!(shown_twice.starts_with("DEFINED\n") && shown_twice.contains(expected), "{shown_twice}");
    check("names-components-twice", &[&twice, &class], "Shift_JIS");
}

/// [MF] "getMessage" of a Callback or entryCallback gives back the bytes of the name which the program gave (clentr06),
/// not the UTF-8 of their characters, as the interpreter does
/// (`run_time_names_get_message_gives_the_bytes_of_the_program_clentr06`): X'ED40' stays X'ED40'.
#[test]
fn get_message_gives_the_bytes_of_the_program_clentr06() {
    let data = "01 M PIC X(80) VALUE \"入金\".\n01 G PIC X(81).";
    let statements = "    INVOKE Account \"new\" RETURNING A\n    INVOKE Callback \"new\" USING A M RETURNING C\n    INVOKE C \"getMessage\" RETURNING G\n\
                      \x20   IF G(1:80) = M AND G(81:1) = SPACE DISPLAY \"CALLBACK\" END-IF\n\
                      \x20   MOVE \"表示\" TO M\n    INVOKE entryCallback \"new\" USING M RETURNING C\n    INVOKE C \"getMessage\" RETURNING G\n\
                      \x20   IF G(1:80) = M DISPLAY \"ENTRY\" END-IF\n\
                      \x20   MOVE X\"ED40\" TO M\n    INVOKE Callback \"new\" USING A M RETURNING C\n    INVOKE C \"getMessage\" RETURNING G\n\
                      \x20   IF G(1:2) = X\"ED40\" AND G(3:79) = SPACES DISPLAY \"ED40\" END-IF";
    let class = account();
    assert_eq!(shown("names-get-message", &[&library_client(data, statements), &class], "Shift_JIS"), "CALLBACK\nENTRY\nED40\n");
    check("names-get-message", &[&library_client(data, statements), &class], "Shift_JIS");
    let statements = statements.split("    MOVE X\"ED40\"").next().unwrap();
    assert_eq!(shown("names-get-message", &[&library_client(data, statements), &class], "EUC-JP"), "CALLBACK\nENTRY\n");
    check("names-get-message", &[&library_client(data, statements), &class], "EUC-JP");
}

/// On UNIX the interpreter has the variables which the program sets by the bytes of their names
/// (`run_time_names_variables_are_bytes_on_unix_hrlhlhpdf80d`), Java by characters: a name with a character of more
/// than one code, as U+7E8A (X'ED40' and X'FA5C' in Shift_JIS), is refused in Java when it is set (HRLHLHPDF80D), so
/// that two names are never one variable in Java and two in the interpreter.
#[cfg(unix)]
#[test]
fn variables_with_a_character_of_two_codes_are_refused_hrlhlhpdf80d() {
    let set = "    MOVE \"dd_\" TO V\n    MOVE X\"ED40\" TO V(4:2)\n    DISPLAY V UPON ENVIRONMENT-NAME\n    DISPLAY \"@\" UPON ENVIRONMENT-VALUE";
    let refused = shown("names-set-two-codes", &[&writer("\"x.txt\"", set)], "Shift_JIS");
    let expected = "not supported in Java: the name of the environment variable, dd_纊, whose character 纊 is X'ED40' and X'FA5C' in Shift_JIS";
    assert!(refused.contains(expected), "{refused}");
}

/// On UNIX the value of an environment variable which gives the place of a file (dd_ of Micro Focus,
/// BKFHFHNAMEU002) goes to the file system as its bytes; Java has it as characters of the encoding of
/// file names of the JVM, so a value with bytes which are no character of it is refused.
#[cfg(unix)]
#[test]
fn environment_values_with_bytes_of_no_character_are_refused_bkfhfhnameu002() {
    use std::os::unix::ffi::OsStringExt;
    let value = std::ffi::OsString::from_vec(b"/tmp/\x81\xFD".to_vec());
    let shown = common::with_env("dd_JPBAD", value, || shown("names-env-bad", &[&writer("\"JPBAD/x.txt\"", "")], "UTF-8"));
    let expected = "not supported in Java: the value of the environment variable dd_JPBAD, which gives the file";
    assert!(shown.contains(expected) && shown.contains("has bytes which are no character of UTF-8"), "{shown}");
}

/// [MF] Messages of the class library which name a method or entry point show its characters, as the interpreter's do,
/// not the bytes of its UTF-8 which `Cobol.Objects` keeps (T0294): a Japanese method which Account does not have stops
/// the run, as Base does not understand it (11.3.1); a Callback (clcalb06) and an entryCallback (clentr09) whose
/// Japanese message is no method or program of the run are refused. In Shift_JIS and EUC-JP, compared byte for byte.
#[test]
fn messages_show_japanese_method_names_clcalb06() {
    let data = "01 M PIC X(80) VALUE \"出金\".";
    let class = account();
    let cases = [
        ("    INVOKE Account \"new\" RETURNING A\n    INVOKE A \"出金\"", "does not understand \"出金\", so Base stops the run"),
        (
            "    INVOKE Account \"new\" RETURNING A\n    INVOKE Callback \"new\" USING A M RETURNING C\n    INVOKE C \"invoke\"",
            "not supported: \"invoke\" of a Callback with \"出金\", which an object of ",
        ),
        (
            "    MOVE \"未定\" TO M\n    INVOKE entryCallback \"new\" USING M RETURNING C\n    INVOKE C \"invoke\"",
            "not supported: \"invoke\" of an entryCallback for \"未定\", which is not a program of this run",
        ),
    ];
    for encoding in ENCODINGS {
        for (statements, expected) in cases {
            let source = library_client(data, statements);
            let shown = shown("names-messages", &[&source, &class], encoding);
            assert!(shown.contains(expected), "{encoding}: {shown}");
            check("names-messages", &[&source, &class], encoding);
        }
    }
}

/// The class 口座 (its file in CLASS-CONTROL, "OO Programming with Object COBOL" 11.2), whose objects have 入金, with
/// a parameter BY VALUE, and 照会, which gives back a number; its items have Japanese data-names (HRLHLHDBCS01S007).
fn japanese_account() -> String {
    let method = |name: &str, data: &str, header: &str, statements: &str| {
        format!("METHOD-ID. \"{name}\".\nDATA DIVISION.\nLINKAGE SECTION.\n{data}\nPROCEDURE DIVISION{header}.\n{statements}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n")
    };
    format!(
        "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"口座\"\n    Base IS CLASS \"base\".\n\
         OBJECT.\n{}{}END OBJECT.\nEND CLASS Account.\n",
        method("入金", "01 金額 PIC S9(9) COMP-5.", " USING BY VALUE 金額", "    DISPLAY \"DEPOSIT\""),
        method("照会", "01 残高 PIC S9(9) COMP-5.", " RETURNING 残高", "    MOVE 1 TO 残高"),
    )
}

/// [MF] Messages which name data-names (HRLHLHDBCS01S007) and the file of a class show their characters, as the
/// interpreter's do, not the bytes of their UTF-8 (T0304): an argument of INVOKE ("becomes" with null, clbase04),
/// the item after RETURNING of INVOKE and of "invoke" of a Callback (clcalb06),
/// the parameter BY VALUE of the method which a Callback calls, the item after RETURNING of that method, the
/// class 口座, which does not understand a message (11.3.1), the class extension 追加 of 口座, which gets no messages
/// (17.3), and the handler registered for the class object of 口座, which an object of its subclass 支店 does not get
/// (20.2.2). In Shift_JIS and EUC-JP, compared byte for byte.
#[test]
fn messages_show_japanese_data_and_class_names_hrlhlhdbcs01s007() {
    let data = "01 依存 OBJECT REFERENCE.\n01 結果 PIC 99 COMP-5.\n01 参照 OBJECT REFERENCE.\n01 預入額 PIC S9(9) COMP-5 VALUE 5.\n\
                01 番号 PIC X(4) COMP-5 VALUE 7.\n01 Q OBJECT REFERENCE.\n01 M PIC X(80) VALUE \"入金\".";
    let others = |head: &str, word: &str, file: &str| {
        format!(
            "CLASS-ID. {head}.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {word} IS CLASS \"{file}\"\n    Account IS CLASS \"口座\"\n    Base IS CLASS \"base\".\n\
             CLASS-OBJECT.\nEND CLASS-OBJECT.\nOBJECT.\nEND OBJECT.\nEND CLASS {word}.\n"
        )
    };
    let classes = [japanese_account(), others("Extra EXTEND Account", "Extra", "追加"), others("Branch INHERITS FROM Account", "Branch", "支店")];
    let made = "    INVOKE Account \"new\" RETURNING A\n";
    let cases = [
        (format!("{made}    INVOKE A \"becomes\" USING 依存"), "not supported: \"becomes\" with 依存, which is null"),
        (format!("{made}    INVOKE A \"入金\" USING BY VALUE 預入額 RETURNING 結果"), "the method \"入金\" gives nothing back, but INVOKE has 結果 after RETURNING"),
        (
            format!("{made}    INVOKE Callback \"new\" USING A M RETURNING C\n    INVOKE C \"invoke\" USING 依存"),
            "Callback passes the addresses of its parameters, but 入金 has the parameter 金額 BY VALUE",
        ),
        (
            format!("{made}    MOVE \"照会\" TO M\n    INVOKE Callback \"new\" USING A M RETURNING C\n    INVOKE C \"invoke\" RETURNING 参照"),
            "照会 gives back 残高, which is not described as 参照",
        ),
        (format!("{made}    INVOKE A \"出金\""), "an object of 口座 does not understand \"出金\", so Base stops the run"),
        ("    INVOKE Extra \"new\" RETURNING B".to_string(), "\"new\" is sent to the class extension 追加, which gets no messages: its methods are those of 口座 (17.3)"),
        (
            "    SET Q TO Account\n    INVOKE Callback \"new\" USING Q M RETURNING C\n    INVOKE ExceptionManager \"register\" USING Q C\n\
             \x20   INVOKE Branch \"new\" RETURNING B\n    INVOKE B \"raiseException\" USING 番号 RETURNING 参照"
                .to_string(),
            "not supported: an exception of an object of 支店 with an exception handler registered for the class object of 口座, which it inherits from",
        ),
    ];
    let controls = "\"口座\"\n    Extra IS CLASS \"追加\"\n    Branch IS CLASS \"支店\"\n    ExceptionManager IS CLASS \"exptnmgr\"";
    for encoding in ENCODINGS {
        for (statements, expected) in &cases {
            let source = library_client(data, statements).replace("\"account\"", controls);
            let sources = [source.as_str(), classes[0].as_str(), classes[1].as_str(), classes[2].as_str()];
            let shown = shown("names-data-messages", &sources, encoding);
            assert!(shown.contains(expected), "{encoding}: {shown}");
            check("names-data-messages", &sources, encoding);
        }
    }
}

/// [MF] Messages of statements which name a data-name (HRLHLHDBCS01S007) show its characters, as the interpreter's
/// do, not the bytes of its UTF-8 (T0306): SET UP BY which would leave the record (HRLHLHPDFC03), CALL through a
/// PROCEDURE-POINTER which is NULL (with the program SUB there to be called), and INSPECT REPLACING which would put a
/// letter into a signed number. In Shift_JIS and EUC-JP, compared byte for byte.
#[test]
fn messages_of_statements_show_japanese_data_names_hrlhlhdbcs01s007() {
    let main = |statements: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 記録.\n 05 前 PIC X(4) VALUE \"abcd\".\n 05 後 PIC X(4) VALUE \"efgh\".\n01 指標 USAGE POINTER.\n\
             01 手続 USAGE PROCEDURE-POINTER.\n01 数値 PIC S9(3) VALUE 123.\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM MAIN.\n"
        )
    };
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\n\
               PROCEDURE DIVISION.\n    DISPLAY \"SUB\"\n    GOBACK.\nEND PROGRAM SUB.\n";
    let cases = [
        ("    SET 指標 TO ADDRESS OF 記録\n    SET 指標 UP BY 9", "指標 would point outside the record which it points into"),
        ("    SET 手続 TO NULL\n    CALL 手続", "the program in 手続 is called, but it is NULL"),
        ("    INSPECT 数値 REPLACING ALL \"1\" BY \"A\"", "数値 has a sign, and can only get digits from INSPECT"),
    ];
    for encoding in ENCODINGS {
        for (statements, expected) in cases {
            let source = main(statements);
            let shown = shown("names-statement-messages", &[&source, sub], encoding);
            assert!(shown.contains(expected), "{encoding}: {shown}");
            check("names-statement-messages", &[&source, sub], encoding);
        }
    }
}

/// [MF] "className" (clbase06) and "display" (clbase0m, 17.4.1) of an object of the class 口座Α, whose file in CLASS-CONTROL is
/// "口座α" (11.2): the two names are the same in lower case, as characters, so the class library gives the name, in
/// Java as in the interpreter, whose `to_lowercase` lowers characters; Java lowered the bytes of their UTF-8, which
/// made X'CE91' of Α X'EE91' (T0306). A class whose CLASS-ID is not its file is refused with the same message.
#[test]
fn class_names_for_people_are_compared_as_characters_clbase06() {
    let class_of = |word: &str| {
        format!(
            "CLASS-ID. {word} INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {word} IS CLASS \"口座α\"\n    Base IS CLASS \"base\".\n\
             OBJECT.\nMETHOD-ID. \"入金\".\nPROCEDURE DIVISION.\n    EXIT METHOD.\nEND METHOD \"入金\".\nEND OBJECT.\nEND CLASS {word}.\n"
        )
    };
    let client_of = |word: &str| {
        format!(
            "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {word} IS CLASS \"口座α\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\nPROCEDURE DIVISION.\n\
             \x20   INVOKE {word} \"new\" RETURNING A\n    INVOKE A \"display\"\n    DISPLAY \" \"\n\
             \x20   INVOKE A \"className\" RETURNING T\n    INVOKE T \"display\"\n    DISPLAY \" \"\n    STOP RUN.\nEND PROGRAM Bank.\n"
        )
    };
    for encoding in ENCODINGS {
        let (source, class) = (client_of("口座Α"), class_of("口座Α"));
        let text = shown("names-class-name", &[&source, &class], encoding);
        assert!(text.starts_with("an instance of the class ") && !text.contains("not supported"), "{encoding}: {text}");
        check("names-class-name", &[&source, &class], encoding);
        let (source, class) = (client_of("口座"), class_of("口座"));
        let text = shown("names-class-name-other", &[&source, &class], encoding);
        assert!(text.contains("not supported: \"display\" of an object of ") && text.contains("whose file is \"口座α\""), "{encoding}: {text}");
        check("names-class-name-other", &[&source, &class], encoding);
    }
}

/// The class `word` whose file in CLASS-CONTROL is `file`, of `run_time_names_class_names_in_the_encoding_of_the_source_clbase06`
/// of the interpreter.
fn class_named(word: &str, file: &str) -> String {
    format!(
        "CLASS-ID. {word} INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    {word} IS CLASS \"{file}\"\n    Base IS CLASS \"base\".\n\
         OBJECT.\nMETHOD-ID. \"doesNotUnderstand\".\nLOCAL-STORAGE SECTION.\n01 S OBJECT REFERENCE.\nPROCEDURE DIVISION.\n\
         \x20   INVOKE SELF \"whatdidntIUnderstand\" RETURNING S\n    INVOKE S \"display\"\n    DISPLAY \" not understood\"\n    EXIT METHOD.\n\
         END METHOD \"doesNotUnderstand\".\nEND OBJECT.\nEND CLASS {word}.\n"
    )
}

/// The client of the classes 口座Α and Å of the same test.
fn names_client(statements: &str) -> String {
    format!(
        "PROGRAM-ID. Bank.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    口座Α IS CLASS \"口座Α\"\n    Å IS CLASS \"Å\".\n\
         DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 T OBJECT REFERENCE.\nPROCEDURE DIVISION.\n{statements}\n\
         \x20   STOP RUN.\nEND PROGRAM Bank.\n"
    )
}

/// [MF] "Name" of Behavior (clbeha0i of Server Express 4.0 SP2), "className" of Base (clbase06), "description"
/// (clbase0j), "display" (clbase0m, 17.4.1) and "whatdidntIUnderstand" (clbase25) give the name in the encoding of the source,
/// in Java as in the interpreter (`run_time_names_class_names_in_the_encoding_of_the_source_clbase06`): 口座α, the
/// file "口座Α" (11.2) in lower case, is X'8CFB8DC083BF' in Shift_JIS, not its UTF-8, which both gave before (T0311).
/// å, the file "Å" in lower case, which neither encoding has, is refused with the interpreter's message. The message
/// 飛ぶα, with a lower case Greek letter, is no longer refused for upper case letters (clbase25): Java looked at the
/// bytes of its UTF-8, of which X'CE' is Î. The gaiji X'F040' of Shift_JIS comes back as X'F040'.
#[test]
fn class_names_in_the_encoding_of_the_source_clbase06() {
    let asked = "    INVOKE 口座Α \"new\" RETURNING A\n    INVOKE A \"display\"\n    DISPLAY \" \"\n    INVOKE A \"displayRecursion\"\n    DISPLAY \" \"\n\
                 \x20   INVOKE A \"className\" RETURNING T\n    INVOKE T \"display\"\n    DISPLAY \" \"\n\
                 \x20   INVOKE A \"description\" RETURNING T\n    INVOKE T \"display\"\n    DISPLAY \" \"\n\
                 \x20   INVOKE 口座Α \"Name\" RETURNING T\n    INVOKE T \"display\"\n    DISPLAY \" \"\n\
                 \x20   INVOKE 口座Α \"display\"\n    DISPLAY \" \"\n    INVOKE A \"飛ぶα\"";
    let expected = "an instance of the class 口座α \n...recursive reference to an instance of the class 口座α... \n口座α \n\
                    an instance of the class 口座α \n口座α \nthe class 口座α \n飛ぶα not understood\n";
    let refusing = "    INVOKE Å \"new\" RETURNING A\n    DISPLAY \"MADE\"\n    INVOKE A \"className\" RETURNING T\n    DISPLAY \"NOT HERE\"";
    // `sjis`: the refusal names the encoding as it was given, in Java (the label `encoding[1]`) as in the interpreter
    // (T0313).
    for encoding in ["Shift_JIS", "EUC-JP", "sjis"] {
        let (client, account, eleven) = (names_client(asked), class_named("口座Α", "口座Α"), class_named("Å", "Å"));
        // Java writes bytes, a character each.
        let bytes: String = cobaltite_core::util::encode_with(expected, Some(encoding)).unwrap().into_iter().map(char::from).collect();
        assert_eq!(shown("names-class-bytes", &[&client, &account, &eleven], encoding), bytes, "{encoding}");
        check("names-class-bytes", &[&client, &account, &eleven], encoding);
        let client = names_client(refusing);
        let text = shown("names-class-refused", &[&client, &account, &eleven], encoding);
        let refused = format!(
            "not supported: \"className\" of the class library gives a name with the character å (U+00E5), for which {encoding}, the encoding in which the source is read, has no single sequence of bytes"
        );
        assert!(text.contains(&refused) && !text.contains("NOT HERE"), "{encoding}: {text}");
        check("names-class-refused", &[&client, &account, &eleven], encoding);
    }
    // The user-defined character X'F040' of Shift_JIS (U+E000) goes back to X'F040', as in core's `encode_with`.
    let (client, account, eleven) = (names_client("    INVOKE 口座Α \"new\" RETURNING A\n    INVOKE A \"外\u{E000}\""), class_named("口座Α", "口座Α"), class_named("Å", "Å"));
    let expected: String = [&[0x8A, 0x4F, 0xF0, 0x40][..], b" not understood\n"].concat().into_iter().map(char::from).collect();
    assert_eq!(shown("names-class-gaiji", &[&client, &account, &eleven], "Shift_JIS"), expected);
    check("names-class-gaiji", &[&client, &account, &eleven], "Shift_JIS");
}

/// T0317: the refusal of å of [`class_names_in_the_encoding_of_the_source_clbase06`], run first in a thread of its
/// own, is the same as after the other runs of that test: nothing depends on what ran before it in its thread. The
/// class is the ANGSTROM SIGN U+212B, which Shift_JIS has (X'81F0'); T0313's copy of the case, which was not
/// translated alone ("Å is not defined", and a literal with no code), had the LATIN CAPITAL LETTER A WITH RING ABOVE
/// U+00C5 that the editor makes of it, which neither encoding has. Hence the escapes.
#[test]
fn class_names_refused_in_a_thread_of_their_own_clbase06() {
    for encoding in ["Shift_JIS", "EUC-JP", "sjis"] {
        let text = std::thread::spawn(move || {
            let refusing = "    INVOKE \u{212B} \"new\" RETURNING A\n    DISPLAY \"MADE\"\n    INVOKE A \"className\" RETURNING T\n    DISPLAY \"NOT HERE\"";
            let (client, account, eleven) = (names_client(refusing), class_named("口座Α", "口座Α"), class_named("\u{212B}", "\u{212B}"));
            let text = shown("names-class-alone", &[&client, &account, &eleven], encoding);
            check("names-class-alone", &[&client, &account, &eleven], encoding);
            text
        })
        .join()
        .unwrap_or_else(|e| std::panic::resume_unwind(e));
        let refused = format!(
            "not supported: \"className\" of the class library gives a name with the character å (U+00E5), for which {encoding}, the encoding in which the source is read, has no single sequence of bytes"
        );
        assert!(text.contains(&refused) && !text.contains("NOT HERE"), "{encoding}: {text}");
    }
}

/// `Cobol.nameOf` reads as `decode_strict_with` of cobaltite-core, which is the WHATWG encoding
/// standard of encoding_rs: the same characters, or the same bytes refused at the same offset, for
/// every byte, every two bytes after one of Shift_JIS or EUC-JP which can begin a character, every
/// three of EUC-JP after X'8F', and sequences of UTF-8 at the bounds of each byte.
#[test]
fn decoders_are_those_of_cobaltite_core() {
    let mut cases: Vec<(&str, Vec<u8>)> = Vec::new();
    for decoder in ["Shift_JIS", "EUC-JP", "UTF-8", "ISO-8859-1", "US-ASCII"] {
        cases.extend((0..=255u8).map(|b| (decoder, vec![b])));
        cases.extend((0..=255u8).map(|b| (decoder, vec![b'A', b, b'B'])));
    }
    for decoder in ["Shift_JIS", "EUC-JP", "UTF-8"] {
        cases.extend((0x80..=0xFFu8).flat_map(|a| (0..=255u8).map(move |b| (decoder, vec![a, b]))));
    }
    cases.extend((0xA1..=0xFEu8).flat_map(|a| (0..=255u8).map(move |b| ("EUC-JP", vec![0x8F, a, b]))));
    cases.extend((0..=255u8).map(|b| ("EUC-JP", vec![0x8F, b])));
    let bounds = [0x00, 0x7F, 0x80, 0x8F, 0x90, 0x9F, 0xA0, 0xBF, 0xC0, 0xFF];
    for a in 0xE0..=0xF7u8 {
        for b in bounds {
            cases.extend((0..=255u8).map(|c| ("UTF-8", vec![a, b, c])));
            for c in [0x7F, 0x80, 0xBF, 0xC0] {
                cases.extend(bounds.iter().map(|&d| ("UTF-8", vec![a, b, c, d])));
            }
        }
    }
    let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02X}")).collect::<String>();
    let expected: String = cases
        .iter()
        .map(|(decoder, bytes)| match cobaltite_core::util::decode_strict_with(bytes, Some(decoder)) {
            Ok(text) => format!("={}\n", hex(text.as_bytes())),
            Err(e) => format!("!not supported: N: {e}, the encoding in which the source is read\n"),
        })
        .collect();
    let input: String = cases.iter().map(|(decoder, bytes)| format!("{decoder}\t{}\n", hex(bytes))).collect();
    let out = java_main("names-decoders", "NameCheck", NAME_CHECK, input.as_bytes());
    let out = String::from_utf8(out).unwrap();
    let wrong: Vec<String> = cases
        .iter()
        .zip(expected.lines().zip(out.lines()))
        .filter(|(_, (a, b))| a != b)
        .take(20)
        .map(|((decoder, bytes), (a, b))| format!("{decoder} {}: {a}, but in Java {b}", hex(bytes)))
        .collect();
    assert!(wrong.is_empty() && out.lines().count() == cases.len(), "{} of {} lines:\n{}", out.lines().count(), cases.len(), wrong.join("\n"));
}

/// Reads lines of a decoder and bytes in hexadecimal, and writes for each what `Cobol.nameOf` makes of them.
const NAME_CHECK: &str = r#"
import java.io.*;
import java.nio.charset.StandardCharsets;

public class NameCheck {
    public static void main(String[] args) throws IOException {
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.ISO_8859_1));
        StringBuilder out = new StringBuilder();
        String digits = "0123456789ABCDEF";
        String line;
        while ((line = in.readLine()) != null) {
            String[] parts = line.split("\t", -1);
            StringBuilder chars = new StringBuilder();
            for (int i = 0; i < parts[1].length(); i += 2) {
                chars.append((char) Integer.parseInt(parts[1].substring(i, i + 2), 16));
            }
            try {
                String name = Cobol.nameOf(chars.toString(), parts[0], parts[0], "N");
                out.append('=');
                for (byte b : name.getBytes(StandardCharsets.UTF_8)) {
                    out.append(digits.charAt((b >> 4) & 15)).append(digits.charAt(b & 15));
                }
            } catch (IllegalStateException e) {
                out.append('!').append(e.getMessage());
            }
            out.append('\n');
        }
        System.out.write(out.toString().getBytes(StandardCharsets.UTF_8));
        System.out.flush();
    }
}
"#;

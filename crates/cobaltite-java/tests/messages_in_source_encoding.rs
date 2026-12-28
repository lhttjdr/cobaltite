//! Messages of run-time errors which name a data-name, a file or a program, in a source read in
//! Shift_JIS (HRLHLHDBCS01S007: Japanese names): Java tells their characters, as the interpreter
//! does, not the bytes of their UTF-8 (T0306, T0312). Each program runs in both; the message is the
//! same in both, nothing after the failing statement is done, and what the programs show and write
//! before it is the same (`check_groups_by`).

mod common;

use cobaltite_semantics::Dialect;
use common::{check_groups_by, interpreted_failure, java_shown, with_encoding, with_env, with_rules};

const ENCODING: &str = "Shift_JIS";

/// Micro Focus on UNIX, as the tests of the interpreter have it, not in a double-byte environment.
fn on_unix() -> cobaltite_semantics::Rules {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_rules::Platform::Unix);
    rules.run.dbcs_environment = Some(Some(false));
    rules
}

/// With the rules of `dialect`, and those of Micro Focus on UNIX for Micro Focus.
fn by<T>(dialect: Dialect, f: impl FnOnce() -> T) -> T {
    match dialect {
        Dialect::MicroFocus => with_rules(on_unix(), f),
        _ => f(),
    }
}

/// Runs the programs, the first started, in Java and in the interpreter, with the sources read in
/// Shift_JIS: both fail with `expected`, Java shows nothing after `before`, and the two show and
/// write the same. `@` stands for the folder of their files.
fn fails_alike(what: &str, sources: &[&str], dialect: Dialect, before: &str, expected: &str) {
    let group = vec![sources.iter().map(|s| s.to_string()).collect::<Vec<_>>()];
    let shown = by(dialect, || with_encoding(ENCODING, || java_shown(what, &group, dialect))).remove(0);
    assert!(shown.starts_with(before) && shown.contains(expected), "{what}: Java shows {shown}");
    assert!(!shown.contains("AFTER"), "{what}: Java went on: {shown}");
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-interp-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let at = folder.display().to_string().replace('\\', "/");
    let theirs: Vec<String> = sources.iter().map(|s| s.replace('@', &at)).collect();
    let failure = by(dialect, || with_encoding(ENCODING, || interpreted_failure(&theirs, dialect)));
    assert!(failure.contains(expected), "{what}: the interpreter says {failure}");
    let _ = std::fs::remove_dir_all(&folder);
    by(dialect, || with_encoding(ENCODING, || with_env("LC_ALL", "C.UTF-8".into(), || check_groups_by(what, &group, &[], dialect))));
}

/// [MF] An EXTERNAL record which a program called later describes longer than the program which made it
/// (HRLHLHPDF409: the same length) ends the run when that program is called, before anything of it is done,
/// with the message of the interpreter (`external_record` of cobaltite-runtime). In Java the object of the
/// program is made when it is first called, in the initializer of its class: the failure there was told as
/// ExceptionInInitializerError, and is now the message (T0312).
#[test]
fn external_record_described_longer_later_hrlhlhpdf409() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 共有 PIC X(4) EXTERNAL.\n\
                PROCEDURE DIVISION.\n    MOVE \"abcd\" TO 共有\n    DISPLAY \"BEFORE\"\n    CALL \"副\"\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"副\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 共有 PIC X(6) EXTERNAL.\n\
               PROCEDURE DIVISION.\n    DISPLAY \"AFTER\" 共有\n    GOBACK.\nEND PROGRAM \"副\".\n";
    fails_alike("messages-external", &[main, sub], Dialect::MicroFocus, "BEFORE\n", "the EXTERNAL record 共有 has 6 bytes in 副, but 4 bytes in the program before");
}

/// [MF] The same where the program called later does not use the EXTERNAL record which it describes longer: the
/// interpreter makes every EXTERNAL record of a program when it loads it (`Machine::external`), and so does Java now
/// when it makes the object of the program; it made only those which the program uses (T0312, T0317).
#[test]
fn external_record_described_longer_later_and_not_used_hrlhlhpdf409() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 共有 PIC X(4) EXTERNAL.\n\
                PROCEDURE DIVISION.\n    MOVE \"abcd\" TO 共有\n    DISPLAY \"BEFORE\"\n    CALL \"副\"\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"副\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 共有 PIC X(6) EXTERNAL.\n\
               PROCEDURE DIVISION.\n    DISPLAY \"AFTER\"\n    GOBACK.\nEND PROGRAM \"副\".\n";
    fails_alike("messages-external-unused", &[main, sub], Dialect::MicroFocus, "BEFORE\n", "the EXTERNAL record 共有 has 6 bytes in 副, but 4 bytes in the program before");
}

/// [MF] CALL of an entry point (HRPGRHPROG03 of Visual COBOL 11.0) of a program which was not called itself
/// names the entry point and the program in their characters (calls.rs, T0306).
#[test]
fn entry_point_before_its_program_hrpgrhprog03() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n    DISPLAY \"BEFORE\"\n    CALL \"入口\"\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    let called = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"日本語\".\nPROCEDURE DIVISION.\n    DISPLAY \"IN\"\n    GOBACK.\nENTRY \"入口\".\n    DISPLAY \"ENTRY\"\n    GOBACK.\nEND PROGRAM \"日本語\".\n";
    let expected = "CALL of the entry point 入口 before 日本語 itself was called, which an entry point can only be after (HRPGRHPROG03)";
    fails_alike("messages-entry", &[main, called], Dialect::MicroFocus, "BEFORE\n", expected);
}

/// [MF] Pointers (HRLHLHPDFC03) to what has no address: an item after the start of a LINKAGE record which has
/// none, and the item at its start passed to a program which takes the address of its parameter (the message
/// names the record, as the interpreter does; Java named the item before T0312); FREE
/// (HRLHLHPDF3V4) of an address which ALLOCATE did not give. The messages name the data-names in their
/// characters (pointers.rs, calls.rs, T0306).
#[test]
fn messages_of_pointers_show_japanese_data_names_hrlhlhpdfc03() {
    let main = |statements: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 指標 USAGE POINTER.\n01 作業 PIC X(4) VALUE \"abcd\".\n\
             LINKAGE SECTION.\n01 親.\n 05 子 PIC X(4).\n 05 孫 PIC X(2).\nPROCEDURE DIVISION.\n    DISPLAY \"BEFORE\"\n{statements}\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM MAIN.\n"
        )
    };
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).\n\
               PROCEDURE DIVISION USING L.\n    SET P TO ADDRESS OF L\n    DISPLAY \"AFTER\"\n    GOBACK.\nEND PROGRAM SUB.\n";
    let cases = [
        ("messages-address-in", "    SET 指標 TO ADDRESS OF 孫", "there is no address of 孫, as the record which it is in has none"),
        ("messages-argument-at", "    SET ADDRESS OF 親 TO NULL\n    CALL \"SUB\" USING 子", "親 is used, but it has no address"),
        ("messages-free", "    SET 指標 TO ADDRESS OF 作業\n    FREE 指標", "FREE for 指標, which does not have the address of storage from ALLOCATE"),
    ];
    for (what, statements, expected) in cases {
        fails_alike(what, &[&main(statements), sub], Dialect::MicroFocus, "BEFORE\n", expected);
    }
}

/// [IBM] The rest of the record area after a shorter record is undefined ("READ statement notes" in the Language
/// Reference of 6.4): using it, or writing it, ends the run with the names of the record and of the file in their
/// characters (undefined.rs `used`, `read_to`, `writing`, T0306); a READ of a GLOBAL file in a contained program
/// which gives a shorter record is refused with the name of the file (files.rs `shortRead`).
#[test]
fn messages_of_undefined_bytes_show_japanese_names() {
    let program = |procedure: &str, inner: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT 帳簿 ASSIGN TO '@/MSGUNDEF.dat' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD 帳簿 IS GLOBAL RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 記録 PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9 GLOBAL.\n\
             PROCEDURE DIVISION.\n    OPEN OUTPUT 帳簿\n    MOVE \"ABC\" TO 記録\n    MOVE 3 TO L\n    WRITE 記録\n    CLOSE 帳簿\n\
                 OPEN I-O 帳簿\n    DISPLAY \"BEFORE\"\n{procedure}\n    DISPLAY \"AFTER\"\n    CLOSE 帳簿\n    STOP RUN.\n{inner}END PROGRAM MAIN.\n"
        )
    };
    let undefined = "記録 is used, but READ left it undefined, as the record of 帳簿 was shorter";
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    READ 帳簿\n    DISPLAY \"AFTER\"\n    GOBACK.\nEND PROGRAM INNER.\n";
    let cases = [
        ("messages-used", program("    READ 帳簿\n    DISPLAY 記録", ""), undefined.to_string()),
        ("messages-writing", program("    READ 帳簿\n    MOVE 6 TO L\n    REWRITE 記録", ""), undefined.to_string()),
        (
            "messages-short-read",
            program("    CALL \"INNER\"", inner),
            "not supported: READ 帳簿 gave a record shorter than its record area, whose rest is undefined".to_string(),
        ),
    ];
    for (what, source, expected) in &cases {
        fails_alike(what, &[source], Dialect::Ibm, "BEFORE\n", expected);
    }
}

/// What the program does in the interpreter with the description of the input `toml`, read in Shift_JIS, by
/// Micro Focus on UNIX: what it displays, and the message if it fails.
fn interpreted_with_description(source: &str, toml: &str) -> (String, Option<String>) {
    interpreted_described(source, toml, true)
}

/// The same, recording the statements of SQL or not.
fn interpreted_described(source: &str, toml: &str, recording: bool) -> (String, Option<String>) {
    use cobaltite_interp::description::Description;
    use cobaltite_interp::{run_in, Described, Failure, World};
    let models = with_rules(on_unix(), || with_encoding(ENCODING, || common::models_together(&[source.to_string()], Dialect::MicroFocus))).unwrap();
    let lowered = models.iter().map(|m| cobaltite_ir::lower(m, cobaltite_ir::Options { utf8: false, coverage: false }).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>())));
    let programs = cobaltite_ir::join(lowered.collect());
    let description = Description::parse(toml, "in.toml", std::path::Path::new("")).unwrap();
    let mut described = if recording { Described::recording(description) } else { Described::new(description) };
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut described), terminal: None };
    let failure = match run_in(&programs, world) {
        Ok(_) => None,
        Err(Failure::Program { text, .. }) => Some(text),
        Err(e) => panic!("{e}"),
    };
    (out.into_iter().map(char::from).collect(), failure)
}

/// [MF] A parameter of the program which is started, which the description of the input does not have
/// (docs/using/input/README.md), is not known: a statement which uses it ends the run, with the data-name in its characters
/// (unknown.rs `known`, `knownBool`; strings.rs `before`, `split`, `count`, `tally`; functions.rs TRIM; T0306).
/// Java, started with the description in COBALTITE_INPUT, says what the interpreter says, and shows the same
/// before it.
#[test]
fn messages_of_unknown_parameters_show_japanese_data_names() {
    let program = |statements: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 作業 PIC X(10).\n01 数 PIC 9(2) VALUE 0.\n\
             LINKAGE SECTION.\n01 入力 PIC X(10).\nPROCEDURE DIVISION USING 入力.\n    DISPLAY \"BEFORE\"\n{statements}\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM MAIN.\n"
        )
    };
    let toml = "format = 1\n";
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("messages-unknown-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("in.toml");
    std::fs::write(&path, toml).unwrap();
    let expected = "入力 is used, but what is in it is not known, as it comes from the parameter 入力, which the description of the input does not have";
    let cases = [
        ("messages-known", "    DISPLAY 入力"),
        ("messages-known-bool", "    IF 入力 = SPACES\n        DISPLAY \"SPACES\"\n    END-IF"),
        ("messages-before", "    STRING 入力 DELIMITED BY \",\" INTO 作業"),
        ("messages-split", "    UNSTRING 入力 DELIMITED BY \",\" INTO 作業"),
        ("messages-tally", "    INSPECT 入力 TALLYING 数 FOR ALL \"A\""),
        ("messages-trim", "    MOVE FUNCTION TRIM(入力) TO 作業"),
    ];
    for (what, statements) in cases {
        let source = program(statements);
        let (out, failure) = interpreted_with_description(&source, toml);
        assert_eq!((out.as_str(), failure.as_deref()), ("BEFORE\n", Some(expected)), "{what}: the interpreter");
        let group = vec![vec![source.clone()]];
        let record = format!("-Dcobaltite.sql.record={}", folder.join("statements.txt").display());
        let shown = with_env("JAVA_TOOL_OPTIONS", record.into(), || with_env("COBALTITE_INPUT", path.clone().into_os_string(), || {
            with_rules(on_unix(), || with_encoding(ENCODING, || java_shown(what, &group, Dialect::MicroFocus))).remove(0)
        }));
        // The name of the parameter in the reason is in its characters too, since `CobolSql.parameters` has the names
        // of the parameters as Java strings, not the bytes of their UTF-8 (T0317): the whole message is the same.
        assert!(shown.starts_with("BEFORE\nFAILED") && shown.contains(expected) && !shown.contains("AFTER"), "{what}: Java shows {shown}");
    }
    // EXIT PROGRAM in the program which runs first reads nothing of its GIVING (HRLHLHPDF907), whether the parameter is not known or missing.
    let source = program("    EXIT PROGRAM GIVING 入力(1:4)");
    for recorded in [true, false] {
        let ran = if recorded { interpreted_with_description(&source, toml) } else { interpreted_described(&source, toml, false) };
        assert_eq!(ran, ("BEFORE\nAFTER\n".to_string(), None), "the interpreter");
        let shows = || with_rules(on_unix(), || with_encoding(ENCODING, || java_shown("messages-goes-on", &[vec![source.clone()]], Dialect::MicroFocus))).remove(0);
        let shown = with_env("COBALTITE_INPUT", path.clone().into_os_string(), || {
            if !recorded {
                return shows();
            }
            let record = format!("-Dcobaltite.sql.record={}", folder.join("statements.txt").display());
            with_env("JAVA_TOOL_OPTIONS", record.into(), shows)
        });
        assert!(shown.starts_with("BEFORE\nAFTER") && !shown.contains("FAILED"), "Java shows {shown}");
    }
    // Without recording the statements of SQL the program is called without the parameter, and using it ends the run
    // with `missing_parameter` (described.rs of the interpreter; `Cobol.reach` in Java, T0317).
    let source = program("    DISPLAY 入力");
    let missing = "入力 is used, but the program was called without it";
    assert_eq!(interpreted_described(&source, toml, false), ("BEFORE\n".to_string(), Some(missing.to_string())), "the interpreter");
    let group = vec![vec![source]];
    let shown = with_env("COBALTITE_INPUT", path.clone().into_os_string(), || {
        with_rules(on_unix(), || with_encoding(ENCODING, || java_shown("messages-missing", &group, Dialect::MicroFocus))).remove(0)
    });
    assert!(shown.starts_with("BEFORE\nFAILED") && shown.contains(missing) && !shown.contains("AFTER"), "Java shows {shown}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// [MF] What a CALL of a program without RETURNING gives back through the system area (HRLHLHPDF804): an item
/// after RETURNING which does not have the type and usage of what is given back ends the run with the names in
/// their characters, when the program comes back (calls.rs, T0306). The program is named in Japanese: the local
/// variable of its object in Java is no longer named as its class, which it hid, and the message names what was
/// given back, RETURN-CODE, as the interpreter does, not "the system area" (T0312). The interpreter tells the
/// GOBACK of the program called as the place, Java the CALL.
#[test]
fn messages_of_the_system_area_show_japanese_names_hrlhlhpdf804() {
    let main = |directive: &str, data: &str, call: &str| {
        format!(
            "{directive}IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 作業 PIC X.\n{data}\
             PROCEDURE DIVISION.\n    DISPLAY \"BEFORE\"\n{call}\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM MAIN.\n"
        )
    };
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"副\".\nPROCEDURE DIVISION.\n    DISPLAY \"IN\"\n    GOBACK.\nEND PROGRAM \"副\".\n";
    let returning = main("", "01 戻値 USAGE POINTER.\n", "    CALL \"副\" RETURNING 戻値");
    fails_alike("messages-system-area", &[&returning, sub], Dialect::MicroFocus, "BEFORE\nIN\n", "副 gives back RETURN-CODE, but 戻値 after RETURNING does not have its type and usage");
}

/// [MF] RETURNING of a CALL of a program which gives back one of two items of the same type and usage with GIVING
/// (HRLHLHPDF804), into an item of another: the message names the item which was given back, as the
/// interpreter's does; Java knows it only when the program comes back (`areaName`, T0312).
#[test]
fn returning_names_the_item_given_back_hrlhlhpdf804() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 戻値 USAGE POINTER.\n\
                PROCEDURE DIVISION.\n    DISPLAY \"BEFORE\"\n    CALL \"副\" RETURNING 戻値\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"副\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 甲 PIC X(4) VALUE \"abcd\".\n01 乙 PIC X(4) VALUE \"efgh\".\n01 N PIC 9 VALUE 1.\n\
               PROCEDURE DIVISION.\n    IF N = 1\n        GOBACK GIVING 甲\n    END-IF\n    GOBACK GIVING 乙.\nEND PROGRAM \"副\".\n";
    fails_alike("messages-given-back", &[main, sub], Dialect::MicroFocus, "BEFORE\n", "副 gives back 甲, but 戻値 after RETURNING does not have its type and usage");
}

/// [MF] CANCEL of a program which was not called yet does nothing in the interpreter (`unload` acts only on a
/// loaded program), and so in Java: its class is not touched, which would make its object,
/// and so its EXTERNAL record, which is longer than in the program before. The run ends at the CALL after it (T0312).
#[test]
fn cancel_before_the_first_call_does_not_load_the_program() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 共有 PIC X(4) EXTERNAL.\n\
                PROCEDURE DIVISION.\n    MOVE \"abcd\" TO 共有\n    DISPLAY \"BEFORE\"\n    CANCEL \"副\"\n    DISPLAY \"MID\"\n    CALL \"副\"\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"副\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 共有 PIC X(6) EXTERNAL.\n\
               PROCEDURE DIVISION.\n    DISPLAY \"AFTER\" 共有\n    GOBACK.\nEND PROGRAM \"副\".\n";
    fails_alike("messages-cancel-first", &[main, sub], Dialect::MicroFocus, "BEFORE\nMID\n", "the EXTERNAL record 共有 has 6 bytes in 副, but 4 bytes in the program before");
}

/// [MF] A record without a name (FILLER) of the LINKAGE SECTION, without an address: an item of it passed to a
/// program which takes the address of its parameter is refused with FILLER, as the interpreter names the record
/// (`based_record` of cobaltite-ir, T0312). ADDRESS OF its first item, which is NULL, makes it a record whose address
/// the program follows.
#[test]
fn argument_in_a_filler_record_without_an_address_hrlhlhpdfc03() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 指標 USAGE POINTER.\nLINKAGE SECTION.\n01 FILLER.\n 05 子 PIC X(4).\n\
                PROCEDURE DIVISION.\n    SET 指標 TO ADDRESS OF 子\n    DISPLAY \"BEFORE\"\n    CALL \"SUB\" USING 子\n    DISPLAY \"AFTER\"\n    STOP RUN.\nEND PROGRAM MAIN.\n";
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P USAGE POINTER.\nLINKAGE SECTION.\n01 L PIC X(4).\n\
               PROCEDURE DIVISION USING L.\n    SET P TO ADDRESS OF L\n    DISPLAY \"AFTER\"\n    GOBACK.\nEND PROGRAM SUB.\n";
    fails_alike("messages-argument-filler", &[main, sub], Dialect::MicroFocus, "BEFORE\n", "FILLER is used, but it has no address");
}

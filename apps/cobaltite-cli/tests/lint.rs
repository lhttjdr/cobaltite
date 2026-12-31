//! `cobaltite lint` (docs/using/lint.md): the remarks of `check` as findings of rules, `--rule`,
//! `--list-rules`, suppression comments, and the exit code.

use std::path::{Path, PathBuf};
use std::process::Command;

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("cobaltite-lint-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn run(args: &[&str], files: &[&Path]) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(args).args(["--format", "FREE"]).args(files).output().unwrap();
    (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
}

/// P1 on line 5 is never executed; `comment` comes before it.
fn program(comment: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    STOP RUN.\nP1. {comment}\n    DISPLAY 'X'.\n")
}

#[test]
fn lint_and_check() {
    let folder = folder("remarks");
    let file = folder.join("t.cob");
    std::fs::write(&file, program("")).unwrap();
    // check prints the remark with its rule, and does not fail for it.
    let (text, _, code) = run(&["check"], &[&file]);
    assert!(text.ends_with("t.cob:5:1: remark: paragraph P1 is never executed [FLW001]\n"), "{text}");
    assert_eq!(code, Some(0));
    // lint gives it the severity of its rule, which fails.
    let (text, _, code) = run(&["lint"], &[&file]);
    assert!(text.ends_with("t.cob:5:1: warning: paragraph P1 is never executed [FLW001]\n"), "{text}");
    assert_eq!(code, Some(1));
    // As info it does not fail; off, it is not there.
    let (text, _, code) = run(&["lint", "--rule", "lint.flow.never-executed=info"], &[&file]);
    assert!(text.contains(": info: paragraph P1 is never executed"), "{text}");
    assert_eq!(code, Some(0));
    assert_eq!(run(&["lint", "--rule", "lint.flow.never-executed=off"], &[&file]), (String::new(), String::new(), Some(0)));
    // A comment turns it off.
    std::fs::write(&file, program("*> cobaltite-lint: allow lint.flow.never-executed")).unwrap();
    assert_eq!(run(&["lint"], &[&file]), (String::new(), String::new(), Some(0)));
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn wrong_settings() {
    let folder = folder("settings");
    let file = folder.join("t.cob");
    std::fs::write(&file, program("")).unwrap();
    let (_, errors, code) = run(&["lint", "--rule", "lint.flow.nothing=off"], &[&file]);
    assert!(errors.contains("lint.flow.nothing is not a rule of the linter"), "{errors}");
    assert_eq!(code, Some(2));
    let (_, errors, code) = run(&["lint", "--rule", "lint.flow.never-executed"], &[&file]);
    assert!(errors.contains("Expected <rule>=<severity> instead of lint.flow.never-executed."), "{errors}");
    assert_eq!(code, Some(2));
    let (_, errors, code) = run(&["check", "--rule", "lint.flow.never-executed=off"], &[&file]);
    assert!(errors.contains("--rule and --list-rules are only for lint."), "{errors}");
    assert_eq!(code, Some(2));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Each rule on a line: its ID, default, what it finds and its basis.
#[test]
fn list_rules() {
    let (text, _, code) = run(&["lint", "--list-rules"], &[]);
    assert_eq!(code, Some(0));
    assert_eq!(text.lines().count(), cobaltite_lint::RULES.len());
    assert!(text.lines().any(|l| l.starts_with("FLW001\tlint.flow.never-executed\twarning\tcheck\t")), "{text}");
}

/// In `folder`, as the project there tells; the paths of standard output with `/`.
fn in_project(folder: &Path, args: &[&str]) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(folder).args(args).output().unwrap();
    (String::from_utf8(out.stdout).unwrap().replace('\\', "/"), String::from_utf8(out.stderr).unwrap(), out.status.code())
}

/// `[lint]` of cobaltite.toml, then that of an exception for some files, then `--rule` (docs/using/lint.md,
/// Settings). check and lint read the files as the project says: here in free form.
#[test]
fn settings_of_the_project() {
    let folder = folder("project");
    std::fs::create_dir_all(folder.join("old")).unwrap();
    let toml = "[source]\nformat = \"free\"\n[lint]\nrules = { \"lint.flow.never-executed\" = \"info\" }\n\
                [[override]]\nfiles = \"old/**\"\nlint = { rules = { \"lint.flow.never-executed\" = \"off\" } }\n";
    std::fs::write(folder.join("cobaltite.toml"), toml).unwrap();
    std::fs::write(folder.join("t.cob"), program("")).unwrap();
    std::fs::write(folder.join("old/t.cob"), program("")).unwrap();
    let (text, errors, code) = in_project(&folder, &["lint", "--project", ".", "t.cob", "old/t.cob"]);
    // The places are full paths, as without a project.
    assert!(text.ends_with("/t.cob:5:1: info: paragraph P1 is never executed [FLW001]\n") && text.lines().count() == 1, "{text}");
    assert_eq!((errors.as_str(), code), ("", Some(0)));
    let (text, _, code) = in_project(&folder, &["lint", "--project", ".", "--rule", "lint.flow.never-executed=error", "old/t.cob"]);
    assert!(text.ends_with("/old/t.cob:5:1: error: paragraph P1 is never executed [FLW001]\n") && text.lines().count() == 1, "{text}");
    assert_eq!(code, Some(1));
    // check is not changed by [lint].
    let (text, errors, code) = in_project(&folder, &["check", "--project", ".", "old/t.cob"]);
    assert!(text.ends_with("/old/t.cob:5:1: remark: paragraph P1 is never executed [FLW001]\n") && text.lines().count() == 1, "{text}");
    assert_eq!((errors.as_str(), code), ("", Some(0)));
    // An ID which is not a rule is a mistake of the file, whichever files are read.
    std::fs::write(folder.join("cobaltite.toml"), "[[override]]\nfiles = \"new/**\"\nlint = { rules = { \"lint.flow.nothing\" = \"off\" } }\n").unwrap();
    let (_, errors, code) = in_project(&folder, &["check", "--project", ".", "t.cob"]);
    assert!(errors.contains("cobaltite.toml: [lint]: lint.flow.nothing is not a rule of the linter"), "{errors}");
    assert_eq!(code, Some(2));
    std::fs::write(folder.join("cobaltite.toml"), "[lint]\nrules = { \"lint.flow.never-executed\" = \"loud\" }\n").unwrap();
    let (_, errors, code) = in_project(&folder, &["lint", "--project", ".", "t.cob"]);
    assert!(errors.contains("cobaltite.toml: [lint]: "), "{errors}");
    assert_eq!(code, Some(2));
    // Options which tell how to read the sources are the project's.
    let (_, errors, code) = in_project(&folder, &["lint", "--project", ".", "--format", "FREE", "t.cob"]);
    assert!(errors.starts_with("--format cannot be used together with --project"), "{errors}");
    assert_eq!(code, Some(2));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// `--grammars` with `--project` is refused by every command which takes both, whether the folder
/// exists or not: the project gives the grammars (`grammars` of its [parser]), and an option which
/// were ignored would hide a mistake (T0146; docs/using/lint.md, Settings).
#[test]
fn grammars_with_a_project_are_refused() {
    let folder = folder("grammars-project");
    std::fs::write(folder.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\n").unwrap();
    std::fs::write(folder.join("t.cob"), "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           STOP RUN.\n").unwrap();
    for command in ["check", "lint", "format", "run", "analyze"] {
        for grammars in [".", "no-such-folder"] {
            let (text, errors, code) = in_project(&folder, &[command, "--project", ".", "--grammars", grammars, "t.cob"]);
            assert!(errors.starts_with("--grammars cannot be used together with --project, which tells how to read the sources: the grammar folder of a project is `grammars` in its [parser]."), "{command} {grammars}: {errors}");
            assert_eq!((text.as_str(), code), ("", Some(2)), "{command} {grammars}");
        }
    }
    // The same for the word length, which the project gives in its [parser] too.
    let (_, errors, code) = in_project(&folder, &["check", "--project", ".", "--word-length", "60", "t.cob"]);
    assert!(errors.contains("the word length of a project is `word-length` in its [parser]"), "{errors}");
    assert_eq!(code, Some(2));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The SQL rules with the grammar of Pro*COBOL too (docs/using/lint.md, First rules).
#[test]
fn sql_rules_of_pro_cobol() {
    let folder = folder("sql");
    let file = folder.join("s.cob");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(10).\nPROCEDURE DIVISION.\n    EXEC SQL SELECT * INTO :A FROM T END-EXEC.\n    EXEC SQL DELETE FROM T END-EXEC.\n    STOP RUN.\n";
    std::fs::write(&file, source).unwrap();
    for sql in ["db2", "oracle"] {
        let (text, errors, code) = run(&["lint", "--sql", sql, "--rule", "lint.data.never-set=off"], &[&file]);
        let ours: Vec<&str> = text.lines().filter(|l| l.contains("[SQL") && !l.contains("[SQL005]")).collect();
        assert_eq!(ours.len(), 2, "{sql}: {text}{errors}");
        assert!(ours[0].ends_with("s.cob:7:21: warning: SELECT * into host variables, which no longer match when the columns of the table change [SQL004]"), "{sql}: {text}");
        assert!(ours[1].ends_with("s.cob:8:14: warning: DELETE without WHERE deletes every row of the table [SQL003]"), "{sql}: {text}");
        assert_eq!(code, Some(1), "{sql}: {text}{errors}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// With `--jobs 2` the text and the JSON document are the same as with one thread, and `--json`
/// has the findings of the rules which look at the model and the tree.
#[test]
fn jobs_do_not_change_the_output() {
    let folder = folder("jobs");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\n01 B PIC X.\nPROCEDURE DIVISION.\n    MOVE 'X' TO B.\n    IF B = 'X'\n        DISPLAY 'Y'.\n    STOP RUN.\n";
    std::fs::write(folder.join("a.cob"), source).unwrap();
    std::fs::write(folder.join("b.cob"), source).unwrap();
    let run_jobs = |jobs: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&folder).args(["lint", "--format", "FREE", "-j", jobs, "a.cob", "b.cob"]).output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
    };
    let (one, errors, code) = run_jobs("1");
    assert_eq!((errors.as_str(), code), ("", Some(0)), "{one}");
    assert_eq!((one.matches(": info: IF is not ended by END-IF [SCP001]").count(), one.matches(": info: data item A is never referenced [DAT010]").count()), (2, 2), "{one}");
    assert_eq!(run_jobs("2"), (one, String::new(), Some(0)));
    let json = |jobs: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&folder).args(["lint", "--json", "--format", "FREE", "-j", jobs, "a.cob", "b.cob"]).output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        (serde_json::from_str::<serde_json::Value>(&text).unwrap(), out.status.code())
    };
    let (first, code) = json("1");
    assert_eq!(code, Some(0), "{first}");
    assert_eq!(json("2"), (first.clone(), Some(0)));
    let ids: Vec<&str> = first["diagnostics"].as_array().unwrap().iter().filter_map(|d| d["id"].as_str()).collect();
    assert_eq!(ids, ["SCP001", "DAT010", "SCP001", "DAT010"]);
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The options of rules in cobaltite.toml, an exception's options, and mistakes in them.
#[test]
fn options_of_the_project() {
    let folder = folder("options");
    std::fs::create_dir_all(folder.join("old")).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    DISPLAY 'A'.\n    DISPLAY 'B'.\n    DISPLAY 'C'.\n    STOP RUN.\n";
    std::fs::write(folder.join("a.cob"), program).unwrap();
    std::fs::write(folder.join("old/b.cob"), program).unwrap();
    let toml = "[source]\nformat = \"free\"\n[lint.options.\"lint.size.paragraph\"]\nmax-lines = 3\n";
    std::fs::write(folder.join("cobaltite.toml"), toml).unwrap();
    let (text, errors, code) = in_project(&folder, &["lint", "--project", ".", "a.cob"]);
    assert!(text.contains(": warning: paragraph MAIN has 5 lines, more than max-lines 3 [SIZ002]"), "{text}{errors}");
    assert_eq!((errors.as_str(), code), ("", Some(1)));
    // An exception takes its own, which wins for its files.
    let toml = format!("{toml}[[override]]\nfiles = \"old/**\"\nlint = {{ options = {{ \"lint.size.paragraph\" = {{ max-lines = 20 }} }} }}\n");
    std::fs::write(folder.join("cobaltite.toml"), toml).unwrap();
    let (text, errors, code) = in_project(&folder, &["lint", "--project", ".", "old/b.cob"]);
    assert!(!text.contains("SIZ002"), "{text}{errors}");
    assert_eq!(code, Some(0));
    // Mistakes of the file: an option the rule does not have, another kind, and below the least.
    for (bad, message) in [
        ("[lint.options.\"lint.size.paragraph\"]\nmaxdepth = 1\n", "maxdepth is not an option of lint.size.paragraph: it has max-lines"),
        ("[lint.options.\"lint.flow.alter\"]\nx = 1\n", "lint.flow.alter has no options"),
        ("[lint.options.\"lint.size.paragraph\"]\nmax-lines = \"x\"\n", "max-lines of lint.size.paragraph takes a number, not a text"),
        ("[lint.options.\"lint.size.paragraph\"]\nmax-lines = 0\n", "max-lines of lint.size.paragraph must be at least 1, not 0"),
    ] {
        std::fs::write(folder.join("cobaltite.toml"), format!("[source]\nformat = \"free\"\n{bad}")).unwrap();
        let (_, errors, code) = in_project(&folder, &["check", "--project", ".", "a.cob"]);
        assert!(errors.contains(&format!("cobaltite.toml: [lint]: {message}")), "{errors}");
        assert_eq!(code, Some(2), "{bad}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Names which COPY ... REPLACING makes the same as others (docs/using/lint.md, Later rules): the
/// partial word :P: is replaced in :P:-A, so WS-A is defined in the program and in the copybook.
#[test]
fn copy_replacing_clash() {
    let folder = folder("replacing");
    let main = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 WS-A PIC X.\n           COPY CPY REPLACING ==:P:== BY ==WS==.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let copy = "       01 :P:-REC.\n          05 :P:-A PIC X.\n";
    std::fs::write(folder.join("M.cbl"), main).unwrap();
    std::fs::write(folder.join("CPY.cpy"), copy).unwrap();
    let run = |main: &str| {
        std::fs::write(folder.join("M.cbl"), main).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&folder).args(["lint", "--preprocess", "-I", ".", "M.cbl"]).output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
    };
    let (text, errors, code) = run(main);
    assert_eq!(errors, "", "{text}");
    let ours: Vec<&str> = text.lines().filter(|l| l.contains("[CPY001]")).collect();
    assert_eq!(ours.len(), 1, "{text}");
    assert!(ours[0].contains(": warning: WS-A is defined more than once after COPY ... REPLACING"), "{text}");
    assert_eq!(code, Some(1), "{text}");
    // Another replacement: no name is the same.
    let (text, errors, _) = run(&main.replace("BY ==WS==", "BY ==XX=="));
    assert_eq!(errors, "", "{text}");
    assert!(!text.contains("replacing-clash"), "{text}");
    // The copybook in two records, with a name which REPLACING leaves: it is in both, and the program uses it with OF.
    std::fs::write(folder.join("CPY.cpy"), "          05 SAME PIC X.\n          05 :P:-B PIC X.\n").unwrap();
    let twice = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 R1.\n           COPY CPY REPLACING ==:P:== BY ==XX==.\n       01 R2.\n           COPY CPY REPLACING ==:P:== BY ==YY==.\n       PROCEDURE DIVISION.\n           MOVE 'a' TO SAME OF R1 SAME OF R2 XX-B YY-B.\n           DISPLAY R1 R2.\n           STOP RUN.\n";
    let (text, errors, _) = run(twice);
    assert_eq!(errors, "", "{text}");
    assert!(!text.contains("[CPY001]") && !text.contains("not defined"), "{text}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// `lint.sql.host-length` needs the database of `--input`: `--sql oracle`, a description with
/// `[database] connect`, and the credentials in the environment (docs/using/lint.md). Without them, 2;
/// without connect, the rule does nothing.
#[test]
fn host_length_needs_the_credentials() {
    let folder = folder("hostlen");
    let desc = folder.join("db.toml");
    std::fs::write(&desc, "format = 1\n[database]\nkind = \"oracle\"\nconnect = \"//127.0.0.1:1/NONE\"\n").unwrap();
    std::fs::write(folder.join("s.cob"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(10).\nPROCEDURE DIVISION.\n    EXEC SQL SELECT NAME INTO :A FROM EMP END-EXEC.\n    DISPLAY A.\n    STOP RUN.\n").unwrap();
    let lint = |input: &Path, user: Option<&str>, password: Option<&str>| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.current_dir(&folder).env_remove("ORACLE_HOME").env_remove("COBALTITE_DATABASE_USER").env_remove("COBALTITE_DATABASE_PASSWORD");
        if let Some(u) = user {
            c.env("COBALTITE_DATABASE_USER", u);
        }
        if let Some(p) = password {
            c.env("COBALTITE_DATABASE_PASSWORD", p);
        }
        c.args(["lint", "--format", "FREE", "--sql", "oracle", "--input"]).arg(input).arg("s.cob").output().unwrap()
    };
    for (user, password) in [(None, None), (Some("COBALTITE"), None), (None, Some("COBALTITE"))] {
        let out = lint(&desc, user, password);
        let errors = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{user:?} {password:?}: {errors}");
        assert!(errors.contains("COBALTITE_DATABASE_USER") && errors.contains("COBALTITE_DATABASE_PASSWORD"), "{errors}");
    }
    // A description without [database] connect: no database, no credentials needed, no findings.
    let plain = folder.join("plain.toml");
    std::fs::write(&plain, "format = 1\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .current_dir(&folder)
        .env_remove("ORACLE_HOME")
        .env_remove("COBALTITE_DATABASE_USER")
        .env_remove("COBALTITE_DATABASE_PASSWORD")
        .args(["lint", "--format", "FREE", "--sql", "oracle", "--rule", "lint.sql.unchecked=off", "--input"])
        .arg(&plain)
        .arg("s.cob")
        .output()
        .unwrap();
    assert_eq!((String::from_utf8_lossy(&out.stderr).as_ref(), out.status.code()), ("", Some(0)), "{}", String::from_utf8_lossy(&out.stdout));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Codes, the start of codes (a group, as `SCP`, or a group and digits), names and sources select
/// rules, as `select` of ruff does (docs/using/lint.md, Rules and Settings).
#[test]
fn codes_prefixes_and_sources() {
    let folder = folder("codes");
    let file = folder.join("t.cob");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\n01 B PIC X.\nPROCEDURE DIVISION.\n    MOVE 'X' TO B.\n    IF B = 'X'\n        DISPLAY 'Y'.\n    STOP RUN.\n";
    std::fs::write(&file, source).unwrap();
    let ids = |args: &[&str]| -> Vec<String> {
        let (text, errors, _) = run(&[&["lint"], args].concat(), &[&file]);
        assert_eq!(errors, "", "{args:?}");
        text.lines().filter_map(|l| l.rsplit_once(" [").map(|(_, id)| id.trim_end_matches(']').to_string())).collect()
    };
    assert_eq!(ids(&[]), ["SCP001", "DAT010"]);
    // By code, in any case, by name, and by the start of codes.
    assert_eq!(ids(&["--rule", "scp001=off"]), ["DAT010"]);
    assert_eq!(ids(&["--rule", "lint.data.unreferenced=off"]), ["SCP001"]);
    assert_eq!(ids(&["--rule", "SCP=off", "--rule", "DAT0=off"]), Vec::<String>::new());
    // A start of codes which no code has, and a word which is not one.
    let (_, errors, code) = run(&["lint", "--rule", "XYZ=off"], &[&file]);
    assert!(errors.contains("XYZ is not a rule of the linter, nor the start of codes of rules"), "{errors}");
    assert_eq!(code, Some(2));
    // Suppression comments take codes and their start too.
    std::fs::write(&file, source.replace("    IF B = 'X'\n", "    IF B = 'X' *> cobaltite-lint: allow SCP\n")).unwrap();
    assert_eq!(ids(&[]), ["DAT010"]);
    // [lint] sources sets all rules of a source, before [lint] rules.
    std::fs::write(&file, source).unwrap();
    std::fs::write(folder.join("cobaltite.toml"), "[source]\nformat = \"free\"\n[lint]\nsources = { style = \"off\" }\nrules = { DAT010 = \"warning\" }\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&folder).args(["lint", "--project", ".", "t.cob"]).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.ends_with(": warning: data item A is never referenced [DAT010]\n") && text.lines().count() == 1, "{text}");
    std::fs::write(folder.join("cobaltite.toml"), "[lint]\nsources = { taste = \"off\" }\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&folder).args(["lint", "--project", ".", "t.cob"]).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stderr).contains("taste is not a source of rules: it can be ISO, MF, IBM, CICS, Oracle, check, style, lint"), "{out:?}");
    assert_eq!(out.status.code(), Some(2));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// A parameter longer than its argument is a remark, also where the program called passes its own on: both "must describe the same number of
/// character positions" (Enterprise COBOL 6.4 Language Reference, p. 320). One of the same length is none.
#[test]
fn call_with_a_longer_parameter_p320() {
    let check = |name: &str| {
        let file = format!("{}/tests/compile/undefined-call-{name}-ibm.cbl", env!("CARGO_MANIFEST_DIR"));
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(["check", "--dialect", "IBM", &file]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr)
    };
    let longer = "remark: SUB uses 6 bytes of A, but R3 has only 3 bytes";
    for (name, told) in [("longer", longer), ("redefined", longer), ("passed-on-longer", "remark: SUB2 uses 6 bytes of A, but A has only 3 bytes")] {
        let shown = check(name);
        assert!(shown.contains(told) && shown.contains("[CAL002]"), "{name}: {shown}");
    }
    assert!(!check("same").contains("CAL002"));
}

/// FML-056: the translator of CICS gives a program without USING the parameters DFHEIBLK and DFHCOMMAREA (CICS TS 5.3 Application
/// Programming Guide, SC34-7401-00, pp. 34, 89), so a CALL can pass them. A program without CICS has none.
#[test]
fn call_of_a_program_with_cics_sc34_7401() {
    let folder = folder("call-cics");
    let lint = |statement: &str| {
        let source = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 E PIC X(85) VALUE SPACE.\n       01 C PIC X(9) VALUE SPACE.\n       PROCEDURE DIVISION.\n           CALL 'U' USING E C.\n           STOP RUN.\n       END PROGRAM T.\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. U.\n       PROCEDURE DIVISION.\n           {statement}\n           GOBACK.\n       END PROGRAM U.\n");
        std::fs::write(folder.join("T.cbl"), source).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(&folder).args(["lint", "T.cbl"]).output().unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let with_cics = lint("EXEC CICS ASKTIME END-EXEC.");
    assert!(!with_cics.contains("[CAL002]"), "{with_cics}");
    let without = lint("DISPLAY 'A'.");
    assert!(without.contains("U has only 0 parameters, but gets 2 arguments [CAL002]"), "{without}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// FML-037 with the commands: `check` and `lint` report only the section which nothing uses, and `flow` shows that the statement performs
/// the other one, which it uses as a function (GUID-5F718DAC, GUID-7241BE36 of Enterprise Developer 9.0).
#[test]
fn a_section_as_a_function_with_check_lint_and_flow_guid_5f718dac_guid_7241be36() {
    let folder = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("section-function-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN SECTION.\n    DECLARE D1 AS BINARY-LONG = PLUS1(3)\n    DISPLAY D1\n    STOP RUN.\n\
                  PLUS1 SECTION (A AS BINARY-LONG) RETURNING B AS BINARY-LONG.\n    COMPUTE B = A + 1.\nLAST-ONE SECTION.\n    DISPLAY 'L'.\n";
    std::fs::write(folder.join("s.cob"), source).unwrap();
    let shown = |command: &str| {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "s.cob", "--dialect", "MF", "--format", "free"]).current_dir(&folder).output().unwrap();
        String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr)
    };
    for command in ["check", "lint"] {
        let text = shown(command);
        let told: Vec<&str> = text.lines().filter(|l| l.contains("FLW001")).collect();
        assert!(matches!(told[..], [one] if one.contains("s.cob:10:1: ") && one.contains("section LAST-ONE is never executed")), "{command}: {text}");
    }
    let flow = shown("flow");
    assert!(flow.contains("  MAIN SECTION\n    performs PLUS1\n") && flow.contains("  PLUS1 SECTION\n") && flow.contains("  LAST-ONE SECTION  (never executed)\n"), "{flow}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The status, and what a command shows of SHOW.cbl for a dialect.
fn shown_of(folder: &Path, args: &[&str], source: &str) -> (Option<i32>, String) {
    std::fs::write(folder.join("SHOW.cbl"), source).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(args).current_dir(folder).output().unwrap();
    (o.status.code(), (String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr)).replace('\r', ""))
}

/// The section of docs/using/lint.md on names with their groups, the same in the three languages: the example, its message and both
/// remedies, and each row of its table (HRLHLHCLANU045F001 and GUID-5F718DAC of 9.0, HRLHLHPDF40F, HRCDRHCDIR5S). What `analyze` has is in
/// DFL-955 and 956.
#[test]
fn the_example_of_the_guide_on_names_and_functions() {
    let pages = [
        (include_str!("../../../docs/using/lint.md"), "## Findings on names with their groups"),
        (include_str!("../../../docs/zh/using/lint.md"), "## 带所属组的名称"),
        (include_str!("../../../docs/ja/using/lint.md"), "## 集団で修飾した名前"),
    ];
    let [blocks, chinese, japanese] = pages.map(|(page, title)| {
        let page = page.replace('\r', "");
        let section = page.split(title).nth(1).unwrap().split("\n## ").next().unwrap();
        section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>()
    });
    assert_eq!((&blocks, &blocks), (&chinese, &japanese));
    let [bad, command, message, good] = &blocks[..] else { panic!("{blocks:?}") };
    let folder = folder("guide-names");
    let args: Vec<&str> = command.split_whitespace().skip(1).collect();
    let (status, text) = shown_of(&folder, &args, bad);
    assert!(status == Some(1) && text.contains(&**message), "{status:?} {text}");
    let (status, text) = shown_of(&folder, &args, good);
    assert!(status == Some(0) && !text.contains("FIL001"), "{status:?} {text}");
    let off: Vec<&str> = args.iter().map(|a| if *a == "FIL001=error" { "FIL001=off" } else { a }).collect();
    let (status, text) = shown_of(&folder, &off, bad);
    assert!(status == Some(0) && !text.contains("FIL001"), "{status:?} {text}");

    let run = |source: &str| shown_of(&folder, &["run", "--dialect", "MF", "--format", "free", "SHOW.cbl"], source);
    let program = |set: &str, data: &str, procedure: &str| format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. SHOW.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n");
    for name in ["N OF G", "G::N"] {
        let table = program("$SET ODOSLIDE\n", &format!("01 G.\n    05 N PIC 9 VALUE 2.\n    05 T PIC X OCCURS 1 TO 3 DEPENDING ON {name}."), "    MOVE \"A\" TO T(2)\n    DISPLAY \"shown \" T(2)");
        let (status, text) = run(&table);
        assert!(status == Some(0) && text.contains("shown A\n") && !text.contains("HRLHLHPDF40F"), "{name}: {text}");
    }
    let code = |to: &str| program("", "01 G.\n    05 N PIC 9(4).", &format!("    MOVE RETURN-CODE TO {to}\n    DISPLAY \"shown \" N"));
    let (status, text) = run(&code("N OF G"));
    assert!(status == Some(0) && text.contains("shown 0000\n"), "{text}");
    let (status, text) = run(&code("G"));
    assert!(status == Some(1) && text.contains("moving RETURN-CODE to the group G") && !text.contains("shown"), "{text}");
    let function = "IDENTIFICATION DIVISION.\nFUNCTION-ID. F1.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n    05 V PIC 9 VALUE 0.\n        88 C VALUE 5.\nLINKAGE SECTION.\n01 A PIC 9.\n01 R PIC 9.\nPROCEDURE DIVISION USING A RETURNING R.\n    SET G::C TO TRUE\n    MOVE V TO R\n    EXIT FUNCTION.\nEND FUNCTION F1.\n\
                    IDENTIFICATION DIVISION.\nPROGRAM-ID. SHOW.\nREPOSITORY.\n    FUNCTION F1.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC 9.\nPROCEDURE DIVISION.\n    MOVE FUNCTION F1(1) TO X\n    DISPLAY \"shown \" X\n    STOP RUN.\nEND PROGRAM SHOW.\n";
    let (status, text) = run(function);
    assert!(status == Some(0) && text.contains("shown 5\n"), "{text}");
    let section = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SHOW.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 U PIC 9.\nPROCEDURE DIVISION.\nMAIN SECTION.\n    DECLARE D AS BINARY-LONG = PLUS(3)\n    DISPLAY D\n    STOP RUN.\nPLUS SECTION (A AS BINARY-LONG) RETURNING B AS BINARY-LONG.\n    DISPLAY U\n    COMPUTE B = A + 1.\n";
    let (status, text) = shown_of(&folder, &["check", "--dialect", "MF", "--format", "free", "SHOW.cbl"], section);
    assert!(status == Some(0) && !text.contains("FLW001") && text.contains("SHOW.cbl:12:13: remark: U is used, but never given a value [DAT003]"), "{text}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// FML-036, 049, 053, 054, 124 to 129 with the commands: `check` and `lint` tell the rule at these lines and no others, also for FML-130 and 131; the tests of the crates
/// have all forms. FIL001 is of `lint` alone.
#[test]
fn the_remarks_of_these_rows_with_check_and_lint() {
    let folder = folder("rows");
    let of = |dialect: &str, rule: &str, data: &str, procedure: &str, expected: &[i32]| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SHOW.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 J PIC X(99). 01 X PIC 9(4). {data}\nPROCEDURE DIVISION.\n{procedure}\n");
        for command in ["check", "lint"] {
            let (_, text) = shown_of(&folder, &[command, "--dialect", dialect, "--format", "free", "SHOW.cbl"], &source);
            let told = text.lines().filter(|l| l.contains(&format!("[{rule}]")));
            let mut lines: Vec<i32> = told.map(|l| l.split(':').nth(1).unwrap().parse().unwrap()).collect();
            lines.sort_unstable();
            assert_eq!(lines, expected, "{command} {procedure}\n{text}");
        }
    };
    // FML-036
    of("IBM", "FLW001", "", "    GOBACK.\nP1.\n    GO TO P1.\nP2.\n    EXIT.\nP3.\n    EXEC CICS RETURN END-EXEC.", &[]);
    of("IBM", "FLW001", "", "    GOBACK.\nP1.\n    EXEC CICS RETURN NOHANDLE END-EXEC.\nP2.\n    EXEC CICS XCTL PROGRAM('P') RESP(X) END-EXEC.", &[8, 10]);
    // FML-131
    of("MF", "FLW001", "", "    GOBACK.\nP1.\n    STOP 'WAIT FOR TAPE'.\nP2.\n    STOP RUN.", &[8]);
    // FML-124, 125
    let plus = "PLUS SECTION (A AS BINARY-LONG) RETURNING B AS BINARY-LONG.\n    COMPUTE B = A + 1.";
    of("MF", "FLW001", "", &format!("M SECTION.\n    IF X = 1 COMPUTE X = 1 + PLUS(3) END-IF\n    STOP RUN.\n{plus}"), &[]);
    of("MF", "FLW001", "", &format!("M SECTION.\n    CONTINUE\n    STOP RUN.\n{plus}"), &[10]);
    // FML-053, 126, 127
    let table = "01 G. 02 T OCCURS 2. 03 A PIC X. 03 B PIC X.";
    for dialect in ["IBM", "MF"] {
        of(dialect, "DAT008", table, "    JSON GENERATE J FROM G NAME OF T IS 'tt' SUPPRESS A\n    JSON PARSE J INTO G NAME OF A IS 'aa' SUPPRESS B\n    XML GENERATE J FROM G NAME OF T IS 'tt' TYPE OF A IS ATTRIBUTE SUPPRESS B WHEN SPACE\n    STOP RUN.", &[]);
        of(dialect, "DAT008", table, "    JSON GENERATE J FROM G CONVERTING A TO JSON BOOLEAN USING 'a'\n    JSON GENERATE J FROM G INDICATING B IS JSON NULL USING 'a' IN A\n    JSON PARSE J INTO G IGNORING JSON NULL FOR B\n    STOP RUN.", &[]);
        of(dialect, "DAT008", table, "    JSON GENERATE J FROM T\n    XML GENERATE J FROM T\n    STOP RUN.", &[7, 8]);
        // FML-130: the indicator is in a table and C in none; K is no item of the group.
        let more = format!("{table} 02 C PIC X. 01 V. 02 VT OCCURS 2. 03 K PIC X.");
        of(dialect, "DAT008", &more, "    JSON PARSE J INTO G INDICATING C IS JSON NULL USING 'Y' AND 'N' IN K\n    JSON GENERATE J FROM G CONVERTING A TO JSON NULL USING K\n    STOP RUN.", &[7, 8]);
        of(dialect, "DAT008", &more, "    JSON PARSE J INTO G INDICATING B IS JSON NULL USING 'Y' AND 'N' IN K\n    STOP RUN.", &[]);
    }
    // FML-049: W has no value, which only DISPLAY reads.
    of("RM", "DAT003", "01 W PIC 9(4).", "    MOVE MAX-VALUE OF W TO X\n    DISPLAY X\n    STOP RUN.", &[]);
    of("RM", "DAT003", "01 E. 02 W PIC 9 OCCURS 2.", "    MOVE COUNT OF W TO X\n    DISPLAY X\n    STOP RUN.", &[]);
    of("RM", "DAT003", "01 W PIC 9(4).", "    MOVE MAX-VALUE OF W TO X\n    DISPLAY X W\n    STOP RUN.", &[8]);
    // FML-054, 128
    of("RM", "DAT008", table, "    MOVE COUNT OF T TO X\n    MOVE COUNT-MAX IN T OF G TO X\n    MOVE COUNT-MIN OF T TO X\n    MOVE HIGHEST-VALUE OF A TO J\n    STOP RUN.", &[10]);
    // FML-129
    let file = |test: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SHOW.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN 'f' FILE STATUS IS G::ST.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nWORKING-STORAGE SECTION.\n01 G.\n    05 ST PIC XX.\n    05 K PIC 9 VALUE 1.\nPROCEDURE DIVISION.\n    OPEN INPUT F\n    IF {test} DISPLAY 'E' END-IF\n    STOP RUN.\n");
    for (command, test, found) in [("lint", "ST NOT = '00'", false), ("lint", "K = 1", true), ("check", "K = 1", false)] {
        let (_, text) = shown_of(&folder, &[command, "--dialect", "MF", "--format", "free", "SHOW.cbl"], &file(test));
        assert_eq!(text.contains("SHOW.cbl:16:5: warning: OPEN of file F has no test of FILE STATUS ST which control reaches after it [FIL001]"), found, "{command} {test}\n{text}");
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// The programs which `call_cases.rs::own_part_cases` runs (HRLHLHCLANU045F005): `check` has nothing against those which run, and tells of the
/// others what stops them. The lowering alone refuses an expression as a subscript of IBM (OWP-008) and a part with REPLACING (OWP-017).
#[test]
fn own_part_cases_with_check() {
    let folder = folder("own-part-cases");
    std::fs::write(folder.join("unix-mf.toml"), "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n[storage]\naddress = 4\n").unwrap();
    let cases = include_str!("own_part_cases.txt").replace('\r', "");
    for case in cases.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.split(' ').collect();
        let (source, end) = rest.split_once("--- out\n").unwrap();
        // The words of what Java does not do yet stand before the program.
        let source = source.split_inclusive('\n').filter(|l| !l.starts_with("--- not yet ")).collect::<String>();
        let told = end.split_once("--- told\n").map(|(_, told)| told.trim_end());
        let rules: &[&str] = if facts[4] == "MF" { &["--rules", "unix-mf.toml"] } else { &[] };
        let (_, shown) = shown_of(&folder, &[&["check", "--dialect", facts[4], "--format", "free"], rules, &["SHOW.cbl"]].concat(), &source);
        let is_clean = !shown.contains(": problem: ") && !shown.contains(": uncertain: ");
        let is_right = match told {
            _ if facts.contains(&"wrong") => continue,
            Some(told) if !title.starts_with("owp-008") && !title.starts_with("owp-017") => shown.contains(told),
            _ => is_clean,
        };
        assert!(is_right, "{title}: {shown}");
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// Rows of design/cases/own-part.tsv (HRLHLHCLANU045F005) with the commands, for Micro Focus, IBM and GnuCOBOL: `own_part_checks.txt` has all
/// that `check` tells of each program, and its status. `lint` tells the same at the same lines, beside its remarks on style.
#[test]
fn own_part_checks() {
    let table = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/own-part.tsv")).unwrap();
    let named: Vec<&str> = table.lines().filter(|l| l.contains("lint.rs::own_part_checks")).map(|l| l.split('\t').next().unwrap()).collect();
    let folder = folder("own-part");
    std::fs::write(folder.join("unix-mf.toml"), "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n[storage]\naddress = 4\n").unwrap();
    let text = include_str!("own_part_checks.txt").replace('\r', "");
    let mut rows = Vec::new();
    let mut wrong = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.split(' ').collect();
        let (status, dialect) = (facts[2].parse::<i32>().unwrap(), facts[4]);
        let (source, told) = rest.split_once("--- told\n").unwrap();
        rows.push(title[..7].to_uppercase());
        let rules: &[&str] = if dialect == "MF" { &["--rules", "unix-mf.toml"] } else { &[] };
        for command in ["check", "lint"] {
            let args = [&[command, "--dialect", dialect, "--format", "free"], rules, &["SHOW.cbl"]].concat();
            let (code, shown) = shown_of(&folder, &args, source);
            // `<line>: <text>`; `check` has remarks where `lint` has warnings and notes.
            let plain = |line: &str| ["remark: ", "warning: ", "info: "].iter().fold(line.to_string(), |l, level| l.replacen(&format!(": {level}"), ": ", 1));
            let found = shown.lines().filter_map(|l| l.split_once("SHOW.cbl:")).filter_map(|(_, l)| l.split_once(':')).filter_map(|(line, l)| Some(format!("{line}: {}", l.split_once(": ")?.1)));
            let is_style = |l: &String| command == "lint" && ["[SCP001]", "[DAT010]"].iter().any(|code| l.contains(code));
            let mut found: Vec<String> = found.filter(|l| !is_style(l)).map(|l| if command == "lint" { plain(&l) } else { l }).collect();
            let mut expected: Vec<String> = told.lines().map(|l| if command == "lint" { plain(l) } else { l.to_string() }).collect();
            found.sort();
            expected.sort();
            if found != expected || command == "check" && code != Some(status) {
                wrong.push(format!("{title} ({command}, {code:?} for {status}): {found:#?} instead of {expected:#?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let wrong: Vec<&str> = rows.iter().map(String::as_str).filter(|r| !named.contains(r)).chain(named.iter().copied().filter(|n| !rows.iter().any(|r| r == n))).collect();
    assert!(wrong.is_empty(), "only in the cases or only in the table: {wrong:?}");

    // OWP-047 and 048 in the graph: whether the routine can reach the item behind its argument is `unknown` there.
    let project = folder.join("prj");
    let _ = std::fs::remove_dir_all(&project);
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(project.join("cobaltite.toml"), "[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    for (row, item, is_unknown) in [("owp-047 ", "QD", true), ("owp-048 ", "QE", false)] {
        let case = text.split("=== ").find(|c| c.starts_with(row)).unwrap();
        let source = case.split_once("--- told\n").unwrap().0.splitn(3, '\n').nth(2).unwrap();
        std::fs::write(project.join("SHOW.cbl"), source).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--project", "prj", "-o", "graph", "--compress", "none"]).current_dir(&folder).output().unwrap();
        assert!(o.status.success(), "{row}: {}", String::from_utf8_lossy(&o.stderr));
        let graph = std::fs::read_to_string(folder.join("graph/graph.ndjson")).unwrap();
        let nodes: Vec<&str> = graph.lines().filter(|l| l.contains("\"DataItem\"") && l.contains(&format!("\"name\":\"{item}\""))).collect();
        assert!(!nodes.is_empty(), "{row}: no {item}");
        assert_eq!(nodes.iter().any(|n| n.contains("\"unknown\"") && n.contains("linkage-memory")), is_unknown, "{row}: {nodes:?}");
        std::fs::remove_dir_all(folder.join("graph")).unwrap();
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// OWP-054 to 056 with `cobaltite sql`: the text of a dynamic statement which the program puts together (HRLHLHCLANU045F005).
#[test]
fn own_part_in_the_text_of_dynamic_sql() {
    let folder = folder("own-part-sql");
    std::fs::write(folder.join("input.toml"), "format = 1\n").unwrap();
    let (trim, element) = ("'_OLD' DELIMITED BY SIZE INTO Q.", "'DELETE FROM T1' DELIMITED BY SIZE INTO V-TEXT. MOVE V-TEXT (9:14) TO Q.");
    for (text, expected) in [
        (format!("STRING 'DELETE FROM S.' FUNCTION TRIM (PGM (1:2)) {trim}"), "E writes S.T7_OLD"),
        (format!("STRING 'DELETE FROM S.' FUNCTION TRIM (PGM) (1:2) {trim}"), "E writes S.?_OLD, from part of the text"),
        (format!("STRING TE (2) {element}"), "E writes T1"),
        (format!("STRING TE (FUNCTION NUMVAL (X)) {element}"), "E writes T1"),
        (format!("STRING TE (FUNCTION NUMVAL (X (1:1))) {element}"), "E writes T1"),
    ] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 Q PIC X(80).\n01 PGM PIC X(8).\n01 X PIC X VALUE \"2\".\n\
             01 V. 05 V-TEXT PIC X(80).\n01 TB. 05 TE PIC X(8) OCCURS 3.\n01 SQLCODE PIC S9(9) COMP-5.\nPROCEDURE DIVISION.\nA. MOVE SPACES TO Q V-TEXT.\n\
             IF X = \"9\" PERFORM E.\nSTOP RUN.\nE. MOVE 'T7X' TO PGM. {text}\nEXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.\n"
        );
        let (status, shown) = shown_of(&folder, &["sql", "--dialect", "MF", "--format", "FREE", "--input", "input.toml", "SHOW.cbl"], &source);
        assert!(status == Some(0) && shown.lines().any(|l| l.trim() == expected), "{text}: {status:?} {shown}");
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// The blocks of a section in the three languages of a page of the guide, which have to be the same.
fn blocks_of(pages: [(&str, &str); 3]) -> Vec<String> {
    let [english, chinese, japanese] = pages.map(|(page, title)| {
        let page = page.replace('\r', "");
        let section = page.split(title).nth(1).unwrap_or_else(|| panic!("no {title}")).split("\n## ").next().unwrap();
        section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>()
    });
    assert!(english == chinese && english == japanese);
    english
}

/// The section of docs/using/other-results.md on a reference modification within a subscript (OWP-070 to 074): the messages of the
/// statements which are refused before the run, and what its table says to do, for each dialect named.
#[test]
fn the_guide_on_a_part_in_a_subscript_when_run() {
    let blocks = blocks_of([
        (include_str!("../../../docs/using/other-results.md"), "\n## A reference modification within a subscript\n"),
        (include_str!("../../../docs/zh/using/other-results.md"), "\n## 下标中的部分引用\n"),
        (include_str!("../../../docs/ja/using/other-results.md"), "\n## 添字の中の部分参照\n"),
    ]);
    let [stops, messages, runs, shown, index, message, instead] = &blocks[..] else { panic!("{blocks:?}") };
    let folder = folder("guide-own-part");
    let run = |dialect: &str, source: &str| shown_of(&folder, &["run", "--dialect", dialect, "--format", "free", "SHOW.cbl"], source);
    let refused = |dialect: &str, source: &str, messages: &str| {
        let (status, text) = run(dialect, source);
        assert_eq!(status, Some(1), "{text}");
        let told: Vec<&str> = text.lines().filter_map(|l| l.find("SHOW.cbl:").map(|at| &l[at..])).collect();
        assert_eq!(told, messages.lines().collect::<Vec<_>>());
    };
    refused("MF", stops, messages);
    for dialect in ["MF", "IBM", "GC"] {
        let (status, text) = run(dialect, runs);
        assert!(status == Some(0) && text.starts_with(&**shown), "{dialect}: {status:?} {text}");
    }
    refused("IBM", index, message);
    let statement = index.lines().find(|l| l.contains("MOVE IDX(")).unwrap();
    let (status, text) = run("IBM", &index.replace(&format!("{statement}\n"), instead));
    assert!(status == Some(0) && text.starts_with("003\n"), "{status:?} {text}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The section of docs/using/lint.md on the same (OWP-043, 050): the messages of its program, and none with what it says to do.
#[test]
fn the_guide_on_a_part_in_a_subscript_when_checked() {
    let blocks = blocks_of([
        (include_str!("../../../docs/using/lint.md"), "\n## A reference modification within a subscript\n"),
        (include_str!("../../../docs/zh/using/lint.md"), "\n## 下标中的部分引用\n"),
        (include_str!("../../../docs/ja/using/lint.md"), "\n## 添字の中の部分参照\n"),
    ]);
    let [program, messages] = &blocks[..] else { panic!("{blocks:?}") };
    let folder = folder("guide-own-part-check");
    let (binary, long) = (program.replace("01 L PIC 9(4).", "01 L PIC S9(9) COMP-5."), "01 A PIC X(13) VALUE");
    let right = binary.replace("01 A PIC X(5) VALUE", long);
    assert!(binary != *program && right.contains(long));
    for dialect in ["MF", "IBM", "GC"] {
        for (source, expected, code) in [(program, messages.as_str(), 1), (&right, "", 0)] {
            let (status, text) = shown_of(&folder, &["check", "--dialect", dialect, "--format", "free", "SHOW.cbl"], source);
            let told: Vec<&str> = text.lines().filter_map(|l| l.find("SHOW.cbl:").map(|at| &l[at..])).collect();
            assert_eq!((told, status), (expected.lines().collect(), Some(code)), "{dialect}: {text}");
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// The section of docs/using/lint.md on names of programs in items (CALLS-1600, 1606, 1614; HRLHLHPDF804): the remark of its program, none with the
/// whole name, and the size of SUB where a space makes that name.
#[test]
fn the_guide_on_names_of_programs_in_items_hrlhlhpdf804() {
    let blocks = blocks_of([
        (include_str!("../../../docs/using/lint.md"), "\n## Names of programs in items\n"),
        (include_str!("../../../docs/zh/using/lint.md"), "\n## 数据项中的程序名\n"),
        (include_str!("../../../docs/ja/using/lint.md"), "\n## 項目の中のプログラム名\n"),
    ]);
    let [program, message, whole] = &blocks[..] else { panic!("{blocks:?}") };
    let folder = folder("guide-names-in-items");
    let parts = "    MOVE \"X\" TO OTHER (1:1).\n    MOVE \"SUBB\" TO OTHER (1:4).\n";
    let one = "MOVE \"B\" TO PGM (4:1)";
    assert!(program.contains(parts) && program.contains(one));
    let right = program.replace(parts, whole);
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X(5).\nPROCEDURE DIVISION USING L.\n    DISPLAY \"SUB \" L.\n    GOBACK.\nEND PROGRAM SUB.\n";
    let space = right.replace(one, "MOVE SPACE TO PGM (4:1)") + sub;
    let variable = right.replace(one, "MOVE \"B\" TO PGM (N:1)").replace("01 A PIC", "01 N PIC 9 VALUE 4.\n01 A PIC");
    for dialect in ["MF", "IBM", "GC"] {
        let run = |source: &str| shown_of(&folder, &["run", "--dialect", dialect, "--format", "free", "SHOW.cbl"], source);
        for source in [program, &right, &variable] {
            let (status, text) = run(source);
            assert!(status == Some(0) && text.starts_with("SUBB ab\nSUBB ab\n"), "{dialect}: {status:?} {text}");
        }
        for command in ["check", "lint"] {
            let of = |source: &str| {
                let (status, text) = shown_of(&folder, &[command, "--dialect", dialect, "--format", "free", "SHOW.cbl"], source);
                let told: Vec<String> = text.lines().filter_map(|l| l.find("SHOW.cbl:").map(|at| l[at..].to_string())).filter(|l| l.contains("the programs which") || l.contains("bytes of L")).collect();
                (told, status)
            };
            let (told, status) = of(program);
            assert!(told.len() == 1 && told[0].contains("[CAL001]") && status == Some(0), "{dialect} {command}: {told:?}");
            if command == "check" {
                assert_eq!(told[0], message.trim_end(), "{dialect}");
            }
            assert_eq!(of(&right), (Vec::new(), Some(0)), "{dialect} {command}");
            let (told, status) = of(&space);
            assert!(told.len() == 1 && told[0].contains("SUB uses 5 bytes of L, but A has only 2 bytes") && status == Some(1), "{dialect} {command}: {told:?}");
            let (told, status) = of(&variable);
            assert!(told.len() == 1 && told[0].contains("PGM is given a value in a part whose place is not known here") && status == Some(0), "{dialect} {command}: {told:?}");
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}


/// CALLS-1501 to 1507 and 1512 to 1516: what `check` and `lint` tell of a parameter which is an item of a program around the one called:
/// once that it is not known what is done with the argument, and no problem by the number of the item. For every dialect, as the scope of
/// names is that of all; `check --for run` has the refusal too, and where the dialect has no rules to run nothing panics.
#[test]
fn parameters_which_are_items_of_another_program() {
    let folder = folder("outer-parameters");
    // The container M with `linkage`, and S in it with `storage`, `own` in its LINKAGE SECTION and `header`.
    let program = |storage: &str, linkage: &str, call: &str, own_storage: &str, own: &str, header: &str, body: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(3) VALUE 1.\n{storage}\nLINKAGE SECTION.\n{linkage}\n\
             PROCEDURE DIVISION.\n{call}\nDISPLAY A.\nSTOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{own_storage}\n\
             LINKAGE SECTION.\n{own}\nPROCEDURE DIVISION{header}.\n{body}\nGOBACK.\nEND PROGRAM S.\nEND PROGRAM M.\n"
        )
    };
    let (outer, using) = ("01 R PIC 9(3) GLOBAL.", "CALL \"S\" USING A.");
    let three = "01 V1 PIC X(9).\n01 V2 PIC X(9).\n01 V3 PIC X(9).";
    let line = |name: &str, after: &str| format!("uncertain: {name} after {after} is an item of M, a program around S: what S does with its argument is not known");
    // Only what is certain or not known; remarks on values are not looked at.
    let told = |command: &[&str], dialect: &str, source: &str| {
        let (status, shown) = shown_of(&folder, &[command, &["--dialect", dialect, "--format", "free", "SHOW.cbl"]].concat(), source);
        assert!(!shown.contains("panicked"), "{dialect}: {shown}");
        let mut lines: Vec<String> = shown.lines().filter_map(|l| l.split_once("SHOW.cbl:").and_then(|(_, l)| Some(l.split_once(": ")?.1.to_string()))).filter(|l| l.starts_with("problem: ") || l.starts_with("uncertain: ")).collect();
        lines.sort();
        (status, lines)
    };
    let both = |dialect: &str, source: &str, expected: &[String]| {
        for command in ["check", "lint"] {
            let (status, lines) = told(&[command], dialect, source);
            assert_eq!(lines, expected, "{command} {dialect}\n{source}");
            // `lint` ends with 1 for its own remarks too.
            if command == "check" {
                assert_eq!(status, Some(i32::from(expected.iter().any(|l| l.starts_with("problem: ")))), "{dialect}\n{source}");
            }
        }
    };
    let plain = program("", outer, using, "", "", " USING R", "MOVE 42 TO R.");
    const ALL: [&str; 14] = ["MF", "IBM", "GC", "ISO:1985", "ISO:2002", "ISO:2014", "ISO:2023", "RM", "ACU", "FUJITSU:13", "FUJITSU:10.2", "HITACHI", "TANDEM", "ILE"];
    for dialect in ALL {
        both(dialect, &plain, &[line("R", "USING")]);
        both(dialect, &program("", outer, "DISPLAY \"M\".", "", "", " USING R", "MOVE 42 TO R."), &[line("R", "USING")]);
        // CALLS-1502: the number of R is that of an item of S too.
        both(dialect, &program("", outer, using, three, "", " USING R", "MOVE 42 TO R."), &[line("R", "USING")]);
        // CALLS-1516
        both(dialect, &program("", "", using, "", "", " USING NIX", "CONTINUE."), &["problem: NIX is not defined".to_string()]);
    }
    // CALLS-1503: the other parameter is compared as before.
    let second = program("", outer, "CALL \"S\" USING A A.", "", "01 Z PIC 9(5).", " USING Z R", "MOVE 1 TO Z. MOVE 42 TO R.");
    both("MF", &second, &["problem: S uses 5 bytes of Z, but A has only 3 bytes".to_string(), line("R", "USING")]);
    // CALLS-1504
    both("MF", &program("01 K PIC 9(3) GLOBAL.", "", using, "", "", " USING K", "MOVE 42 TO K."), &[line("K", "USING")]);
    let record = program("", "", using, "", "", " USING FR", "MOVE 42 TO FR.")
        .replacen("DATA DIVISION.\n", "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"x.dat\".\nDATA DIVISION.\nFILE SECTION.\nFD F GLOBAL.\n01 FR PIC 9(3).\n", 1);
    both("MF", &record, &[line("FR", "USING")]);
    // CALLS-1505, 1514 and 1515
    for storage in ["", three] {
        both("MF", &program("", outer, "CALL \"S\" RETURNING A.", storage, "", " RETURNING R", "MOVE 42 TO R."), &[line("R", "RETURNING")]);
    }
    both("RM", &program("", outer, "CALL \"S\" GIVING A.", "", "", " GIVING R", "MOVE 42 TO R."), &[line("R", "GIVING")]);
    both("RM", &program("", outer, "CALL \"S\" USING A GIVING A.", "", "01 Q PIC 9(3).", " USING Q GIVING R", "MOVE Q TO R."), &[line("R", "GIVING")]);
    for dialect in ["MF", "IBM", "GC", "RM"] {
        both(dialect, &program("", outer, "DISPLAY \"M\".", "", "", " CHAINING R", "MOVE 42 TO R."), &[line("R", "CHAINING")]);
    }
    // CALLS-1506: S is in O, which is in M.
    let deep = plain.replacen(using, "CALL \"O\".", 1).replacen("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.", &format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. O.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(3) VALUE 1.\nPROCEDURE DIVISION.\n{using}\nDISPLAY A.\nGOBACK.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S."), 1).replacen("END PROGRAM S.\n", "END PROGRAM S.\nEND PROGRAM O.\n", 1);
    both("MF", &deep, &[line("R", "USING")]);
    // CALLS-1507
    for dialect in ["MF", "IBM", "GC"] {
        both(dialect, &program("", outer, "CALL \"S\".", "", "", "", "GOBACK.\nENTRY \"E\" USING R.\nMOVE 42 TO R."), &[line("R", "USING of ENTRY")]);
    }
    // CALLS-1501: with the program which is to be run the refusal is told too, in the document of check --json --for run.
    std::fs::write(folder.join("SHOW.cbl"), &plain).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--json", "--for", "run", "--dialect", "MF", "--format", "free", "SHOW.cbl"]).current_dir(&folder).output().unwrap();
    let doc: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    let all = doc["diagnostics"].as_array().unwrap();
    let refused = "not supported: R, which belongs to another program: describe R in the LINKAGE SECTION of S";
    let unsure = line("R", "USING");
    let unsure = unsure.trim_start_matches("uncertain: ");
    assert_eq!(o.status.code(), Some(1), "{doc}");
    assert!(all.iter().any(|d| d["kind"] == "uncertain" && d["text"].as_str().is_some_and(|t| t.contains(unsure))), "{doc}");
    assert!(all.iter().any(|d| d["refused_by"].as_array().is_some_and(|r| r.contains(&serde_json::json!("run"))) && d["text"].as_str().is_some_and(|t| t.contains(refused))), "{doc}");
    // CALLS-1508: what the message says.
    both("MF", &program("", outer, using, "", "01 R PIC 9(3).", " USING R", "MOVE 42 TO R."), &[]);
    // CALLS-1513: dialects without rules to run are refused by what is not known of them, and RM and HITACHI by the words of CALLS-1500 too.
    std::fs::write(folder.join("SHOW.cbl"), &plain).unwrap();
    let storage = |name: &str| format!("The storage rules of {name} are not known: give them with --rules");
    let run_rules = |name: &str| format!("it is not known how {name} executes programs: there are no rules for run.");
    for (dialect, code, words) in [
        ("RM", 1, vec!["URR042 unspecified.run.program-names-rm".to_string(), refused.to_string()]),
        ("ACU", 2, vec![storage("ACUCOBOL-GT")]),
        ("FUJITSU:13", 2, vec![storage("Fujitsu NetCOBOL 13")]),
        ("FUJITSU:10.2", 1, vec![run_rules("FUJITSU")]),
        ("HITACHI", 1, vec!["it is not known how HITACHI executes this: there is no rule for run.program-names".to_string(), refused.to_string()]),
        ("TANDEM", 2, vec![storage("HP NonStop COBOL")]),
        ("ILE", 2, vec![storage("IBM ILE COBOL")]),
        ("ISO:2002", 2, vec![storage("ISO standard COBOL 2002")]),
        ("ISO:2014", 2, vec![storage("ISO standard COBOL 2014")]),
        ("ISO:2023", 2, vec![storage("ISO standard COBOL 2023")]),
    ] {
        for command in ["run", "compile", "java"] {
            let (status, shown) = shown_of(&folder, &[command, "--dialect", dialect, "--format", "free", "SHOW.cbl", "-o", "out"][..if command == "run" { 6 } else { 8 }], &plain);
            assert!(status == Some(code) && words.iter().all(|w| shown.contains(w.as_str())), "{command} {dialect}: {status:?} {shown}");
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}

/// CALLS-1545: `check` and `lint` tell nothing of RETURNING in the header of a contained program of Micro Focus (HRLHLHDPF602), and the
/// coverage of a run counts both programs. The graph is in `graph.rs`.
#[test]
fn returning_of_a_contained_program_with_check_lint_and_coverage_hrlhlhdpf602() {
    let folder = folder("contained-returning");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(3) VALUE 1.\nPROCEDURE DIVISION.\n    CALL \"S\" RETURNING A END-CALL\n    DISPLAY A\n    STOP RUN.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 R PIC 9(3).\nPROCEDURE DIVISION RETURNING R.\n    MOVE 42 TO R\n    GOBACK.\nEND PROGRAM S.\nEND PROGRAM M.\n";
    for command in ["check", "lint"] {
        let (status, shown) = shown_of(&folder, &[command, "--dialect", "MF", "--format", "free", "SHOW.cbl"], source);
        assert!(status == Some(0) && !shown.contains("SHOW.cbl:"), "{command}: {status:?} {shown}");
    }
    let (status, shown) = shown_of(&folder, &["run", "--dialect", "MF", "--format", "free", "--coverage", "SHOW.cbl"], source);
    assert!(status == Some(0) && shown.contains("042\n"), "{status:?} {shown}");
    let (status, shown) = shown_of(&folder, &["coverage", "report", "cobaltite-coverage.json"], source);
    assert!(status == Some(0) && shown.contains("lines 100.0% (5/5)"), "{status:?} {shown}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The section of docs/using/other-results.md on a parameter which is an item of the program around it, the same in the three languages: its
/// program with `run` and `check`, and with the lines which it says to add (CALLS-1500, 1501, 1508; Enterprise COBOL 6.4 Language Reference,
/// PDF p. 288; HRLHLHDPF602).
#[test]
fn the_guide_on_a_parameter_of_the_container() {
    let pages = [
        (include_str!("../../../docs/using/other-results.md"), "\n## A parameter which is an item of the program around it\n"),
        (include_str!("../../../docs/zh/using/other-results.md"), "\n## 属于外层程序的形参\n"),
        (include_str!("../../../docs/ja/using/other-results.md"), "\n## 外側のプログラムの項目であるパラメーター\n"),
    ];
    let [blocks, chinese, japanese] = pages.map(|(page, title)| {
        let page = page.replace('\r', "");
        let section = page.split(title).nth(1).unwrap().split("\n## ").next().unwrap();
        section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>()
    });
    assert_eq!((&blocks, &blocks), (&chinese, &japanese));
    let [program, refused, told, lines] = &blocks[..] else { panic!("{blocks:?}") };
    let folder = folder("guide-outer-parameter");
    let args = |command: &'static str, dialect: &'static str| [command, "--dialect", dialect, "--format", "free", "SHOW.cbl"];
    let inner = "PROGRAM-ID. INNER.\n";
    let right = program.replacen(inner, &format!("{inner}{lines}"), 1);
    assert_ne!(&right, program);
    for dialect in ["MF", "IBM", "GC", "ISO:1985"] {
        let (status, text) = shown_of(&folder, &args("run", dialect), program);
        assert!(status == Some(1) && text.contains(&**refused) && !text.contains("042"), "{dialect}: {status:?} {text}");
        let (status, text) = shown_of(&folder, &args("check", dialect), program);
        assert!(status == Some(0) && text.contains(&**told), "{dialect}: {status:?} {text}");
        let (status, text) = shown_of(&folder, &args("run", dialect), &right);
        assert!(status == Some(0) && text.starts_with("042\n"), "{dialect}: {status:?} {text}");
    }
    let _ = std::fs::remove_dir_all(&folder);
}

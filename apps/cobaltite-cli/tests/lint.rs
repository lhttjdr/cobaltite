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

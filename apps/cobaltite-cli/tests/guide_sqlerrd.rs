//! The examples of the user guide on the SQLCA as a whole and SQLERRD(3) after an error (docs/using/input/sql.md) and on a variable of INTO after an exception
//! (docs/using/input/interpreters.md), the same ones in the three languages: their COBOL text and their command are run as they are
//! there, and the message quoted is that of the program.

mod native;

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const PAGES: [(&str, &str); 3] = [
    (include_str!("../../../docs/using/input/sql.md"), "SQLERRD(3) after an error"),
    (include_str!("../../../docs/zh/using/input/sql.md"), "出错之后的 SQLERRD(3)"),
    (include_str!("../../../docs/ja/using/input/sql.md"), "エラーの後の SQLERRD(3)"),
];

/// The texts between fences below the heading of a page, up to the next one, each with its language.
fn examples((page, heading): (&str, &str)) -> Vec<(String, String)> {
    let page = page.replace('\r', "");
    let after = page.split_once(&format!("\n## {heading}\n")).unwrap_or_else(|| panic!("no {heading}")).1;
    let section = &after[..after.find("\n## ").unwrap_or(after.len())];
    section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap()).map(|(l, t)| (l.to_string(), t.to_string())).collect()
}

fn done(command: &mut Command, folder: &Path) -> (Option<i32>, String, String) {
    let Output { status, stdout, stderr } = command.current_dir(folder).env_remove("ORACLE_HOME").stdin(Stdio::null()).output().unwrap();
    (status.code(), String::from_utf8_lossy(&stdout).into_owned(), String::from_utf8_lossy(&stderr).into_owned())
}

/// Pro*COBOL Programmer's Guide 10.2, 8-9: SQLERRD(3) after a statement which failed is undefined. The example looks at it
/// only after a success, so `run` and the compiled program go on at the default, and a look after the failure ends both with
/// the message of the guide, unless the point USQ118 is accepted. The paragraph for errors which displays the field ends at that DISPLAY,
/// after the MOVE of the field to an item of the program.
#[test]
fn the_example_of_sqlerrd3_after_an_error_8_9() {
    let [english, chinese, japanese] = PAGES.map(examples);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let [(_, message), (first, paragraph), _, (language, example), (_, command)] = &english[..] else { panic!("{english:?}") };
    assert_eq!((first.as_str(), language.as_str()), ("cobol", "cobol"));
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-sqlerrd-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let write = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
    write("input.toml", "format = 1\n[[sql]]\nstatement = \"DELETE FROM ORDERS ...\"\nsqlcode = -942\nsqlstate = \"42000\"\n");
    let program = |statements: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
             \x20          EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 ORDER-ID PIC S9(9) COMP-5 VALUE 7.\n       01 DELETED PIC S9(9) COMP-5.\n\
             \x20      PROCEDURE DIVISION.\n{statements}           STOP RUN.\n"
        )
    };
    let cobaltite = || Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    let words: Vec<&str> = command.split_whitespace().collect();
    assert_eq!(words[..2], ["cobaltite", "run"]);
    let point = words.iter().position(|w| *w == "--unspecified").unwrap();
    let without_the_point: Vec<&str> = words[1..point].iter().chain(&words[point + 2..]).copied().collect();

    write("PROG.cbl", &program(example));
    let (code, out, errors) = done(cobaltite().args(&without_the_point), &folder);
    assert_eq!((code, out.as_str()), (Some(0), "FAILED\n"), "{errors}");
    assert!(!errors.contains("USQ118"), "{errors}");
    // Accepted, the warning comes although this run does not look at the field.
    let (code, out, errors) = done(cobaltite().args(&words[1..]), &folder);
    assert_eq!((code, out.as_str()), (Some(0), "FAILED\n"), "{errors}");
    assert!(errors.contains("USQ118"), "{errors}");

    // The paragraph for errors. It ends with its own period.
    let affected = program(paragraph).replace("END-EXEC.\n           STOP RUN.\n", "END-EXEC.\n");
    write("PROG.cbl", &affected);
    let (code, out, errors) = done(cobaltite().args(&without_the_point), &folder);
    assert!(code != Some(0) && out.starts_with("SQLCODE ") && out.lines().count() == 1, "{code:?} {out}{errors}");
    assert!(errors.contains("DELETED is used, but ") && errors.contains(message.trim()) && errors.contains("USQ118"), "{errors}");

    // The look is not guarded: the message at the default, and a warning with the command of the guide.
    let delete = example.split_once("END-EXEC\n").unwrap().0;
    write("PROG.cbl", &program(&format!("{delete}END-EXEC\n           MOVE SQLERRD(3) TO DELETED\n           DISPLAY \"DELETED \" DELETED\n")));
    let (code, out, errors) = done(cobaltite().args(&without_the_point), &folder);
    assert!(code != Some(0) && out.is_empty() && errors.contains(message.trim()) && errors.contains("USQ118"), "{code:?} {out}{errors}");
    let (code, out, errors) = done(cobaltite().args(&words[1..]), &folder);
    assert!(code == Some(0) && out.starts_with("DELETED ") && errors.contains("USQ118"), "{code:?} {out}{errors}");

    // Compiled.
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => return eprintln!("Skipped: {why}."),
    };
    let compiled = |policy: &[&str]| {
        let made = done(cobaltite().arg("compile").args(options).args(["--dialect", "ibm", "--sql", "oracle", "--preprocess"]).args(policy).args(["PROG.cbl", "-o", "prog"]), &folder);
        assert_eq!(made.0, Some(0), "{}{}", made.1, made.2);
        done(Command::new(folder.join("prog")).env("COBALTITE_INPUT", folder.join("input.toml")), &folder)
    };
    let (code, out, errors) = compiled(&[]);
    assert_eq!((code, out.as_str()), (Some(3), ""), "{errors}");
    assert!(errors.contains(message.trim()) && errors.contains("USQ118"), "{errors}");
    let (code, out, errors) = compiled(&words[point..point + 2]);
    assert!(code == Some(0) && out.starts_with("DELETED "), "{code:?} {out}{errors}");
    write("PROG.cbl", &program(example));
    let (code, out, errors) = compiled(&[]);
    assert_eq!((code, out.as_str()), (Some(0), "FAILED\n"), "{errors}");
    write("PROG.cbl", &affected);
    let (code, out, errors) = compiled(&[]);
    assert!(code == Some(3) && out.starts_with("SQLCODE ") && out.lines().count() == 1 && errors.contains("USQ118"), "{code:?} {out}{errors}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// SQLERRD(3) is 0 after a definition statement and LOCK TABLE, which process no rows (Pro*COBOL Programmer's Guide 10.2, 8-9): the example of the guide
/// shows 0 and not the rows of the statement before, by `run` and compiled.
#[test]
fn the_example_of_sqlerrd3_after_a_definition_statement_8_9() {
    let [english, chinese, japanese] = PAGES.map(examples);
    assert_eq!((&english, &english), (&chinese, &japanese));
    let example = &english[2].1;
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-sqlerrd-defined-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("input.toml"), "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = \"UPDATE ORDERS ...\"\nsqlcode = 0\nrow-count = 3\nrepeat = true\n").unwrap();
    let options = native::options();
    // Each statement which the guide names, in the place of the one of the example.
    let lock = "LOCK TABLE ORDERS IN SHARE MODE";
    assert!(example.contains(lock), "{example}");
    for statement in [lock, "CREATE INDEX I ON ORDERS (ID)", "ALTER TABLE ORDERS ADD (N NUMBER)", "DROP INDEX I", "GRANT SELECT ON ORDERS TO SCOTT", "SET TRANSACTION READ ONLY"] {
        let program = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
             \x20          EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 UPDATED PIC Z(8)9.\n       PROCEDURE DIVISION.\n{}           STOP RUN.\n",
            example.replace(lock, statement)
        );
        std::fs::write(folder.join("PROG.cbl"), program).unwrap();
        let cobaltite = || Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
        let (code, out, errors) = done(cobaltite().arg("run").args(language).args(["--input", "input.toml", "PROG.cbl"]), &folder);
        assert_eq!((code, out.as_str()), (Some(0), "UPDATED         0\n"), "{statement}: {errors}");
        let options = match &options {
            Ok(o) => o,
            Err(why) => {
                eprintln!("Skipped: {why}.");
                continue;
            }
        };
        let made = done(cobaltite().arg("compile").args(*options).args(language).args(["PROG.cbl", "-o", "prog"]), &folder);
        assert_eq!(made.0, Some(0), "{}{}", made.1, made.2);
        let (code, out, errors) = done(Command::new(folder.join("prog")).env("COBALTITE_INPUT", folder.join("input.toml")), &folder);
        assert_eq!((code, out.as_str()), (Some(0), "UPDATED         0\n"), "{statement}: {errors}");
    }
}

/// Pro*COBOL Programmer's Guide 19, 8.3.3.4: SQLERRD(5) after COMMIT is not known (USQ076). The example of the guide names it in a branch which is
/// not taken and goes on; it ends where it looks at the field in the copy, and without that look it runs to its end. The text of a dynamic
/// statement with such bytes ends a compiled program, where `run` goes on.
#[test]
fn the_example_of_the_sqlca_as_a_whole_8_3_3_4_usq076() {
    let heading = ["The SQLCA as a whole", "整个 SQLCA", "SQLCA 全体"];
    let [english, chinese, japanese] = [0, 1, 2].map(|i| examples((PAGES[i].0, heading[i])));
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    // The first one is of OpenESQL: `dynamic_sql_through_odbc_jmt1742952515913`.
    let [_, (data_is, data), (code_is, example), (_, message)] = &english[..] else { panic!("{english:?}") };
    assert_eq!((data_is.as_str(), code_is.as_str()), ("cobol", "cobol"));
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-sqlca-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let write = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
    write("input.toml", "format = 1\nother-sql = { sqlcode = 0 }\n");
    let program = |statements: &str| {
        write(
            "PROG.cbl",
            &format!(
                "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
                 \x20          EXEC SQL INCLUDE SQLCA END-EXEC.\n{data}       01 Q PIC X(40).\n       PROCEDURE DIVISION.\n{statements}           STOP RUN.\n"
            ),
        );
    };
    let cobaltite = || Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    let language = ["--dialect", "ibm", "--sql", "oracle", "--preprocess"];
    let run = |level: &[&str]| done(cobaltite().arg("run").args(language).args(["--input", "input.toml"]).args(level).arg("PROG.cbl"), &folder);
    let options = native::options();
    if let Err(why) = &options {
        eprintln!("Skipped: {why}.");
    }
    let compiled = |level: &[&str]| {
        let options = options.as_ref().ok()?;
        let made = done(cobaltite().arg("compile").args(options.iter()).args(language).args(level).args(["PROG.cbl", "-o", "prog"]), &folder);
        assert_eq!(made.0, Some(0), "{}{}", made.1, made.2);
        Some(done(Command::new(folder.join("prog")).env("COBALTITE_INPUT", folder.join("input.toml")), &folder))
    };
    let ways = |level: &[&str]| [Some(run(level)), compiled(level)].into_iter().flatten().collect::<Vec<_>>();

    program(example);
    for (code, out, errors) in ways(&[]) {
        assert_eq!((code, out.as_str()), (Some(3), "COMMITTED\n"), "{errors}");
        assert!(errors.contains(message.trim()) && errors.contains("USQ076"), "{errors}");
    }
    for (code, out, errors) in ways(&["--unspecified", "USQ076=unguaranteed"]) {
        assert!(code == Some(0) && out.strip_prefix("COMMITTED\nOFFSET ").is_some_and(|n| n.trim().trim_start_matches(['+', '0']).is_empty()), "{code:?} {out}{errors}");
    }
    let without = example.lines().filter(|l| !l.contains("SAVED-OFFSET")).map(|l| format!("{l}\n")).collect::<String>();
    program(&without);
    for (code, out, errors) in ways(&[]) {
        assert_eq!((code, out.as_str()), (Some(0), "COMMITTED\n"), "{errors}");
    }
    program(&format!(
        "{without}           MOVE \"DELETE FROM T WHERE K = \" TO Q\n           MOVE SAVED-SQLCA(113:4) TO Q(25:4)\n\
         \x20          EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC\n           DISPLAY \"EXECUTED\"\n"
    ));
    let (code, out, errors) = run(&[]);
    assert_eq!((code, out.as_str()), (Some(0), "COMMITTED\nEXECUTED\n"), "{errors}");
    if let Some((code, out, errors)) = compiled(&[]) {
        assert_eq!((code, out.as_str()), (Some(3), "COMMITTED\n"), "{errors}");
        assert!(errors.contains("Q is used, but what is in it is not known") && errors.contains("USQ076"), "{errors}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// PL/SQL Language Reference 23, 7-2: a host variable which TOO_MANY_ROWS leaves undefined (UPL002). The example of the guide ends at its
/// second DISPLAY with the message of the guide; with the value which the guide gives in the handler, or at `measured`, it goes on.
/// The same for the target whose subscript raised NO_DATA_FOUND, which the handler reads.
#[test]
fn the_example_of_a_variable_of_into_7_2() {
    let pages = [
        include_str!("../../../docs/using/input/interpreters.md"),
        include_str!("../../../docs/zh/using/input/interpreters.md"),
        include_str!("../../../docs/ja/using/input/interpreters.md"),
    ];
    let [english, chinese, japanese] = pages.map(|page| {
        let page = page.replace('\r', "");
        let start = page.find("SELECT NAME INTO :CUST-NAME").expect("the example");
        let start = page[..start].rfind("```cobol\n").unwrap();
        let blocks: Vec<String> = page[start..].split("```").skip(1).step_by(2).take(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        blocks
    });
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let [example, message] = &english[..] else { panic!("{english:?}") };
    // The example is four columns to the right there, as it is in a list.
    let example: String = example.lines().map(|l| format!("{}\n", l.strip_prefix("    ").unwrap_or(l))).collect();
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-into-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let write = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
    write(
        "input.toml",
        "format = 1\n[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n[[sql]]\nstatement = \"SELECT NAME INTO ... FROM CUST ...\"\nrows = [[\"Ann\"], [\"Bob\"]]\n",
    );
    let run = |statements: &str, level: &[&str]| {
        let program = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
             \x20          EXEC SQL INCLUDE SQLCA END-EXEC.\n       01 CUST-NAME PIC X(5) VALUE \"old\".\n       01 CITY PIC X(5) VALUE \"Rome\".\n\
             \x20      01 HOW-MANY PIC S9(4) COMP-5 VALUE 1.\n       PROCEDURE DIVISION.\n{statements}           STOP RUN.\n"
        );
        write("PROG.cbl", &program);
        let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        done(command.args(["run", "--dialect", "ibm", "--sql", "oracle", "--preprocess", "--input", "input.toml"]).args(level).arg("PROG.cbl"), &folder)
    };
    let (code, out, errors) = run(&example, &[]);
    assert!(code != Some(0) && out.starts_with("FOUND ") && out.lines().count() == 1, "{code:?} {out}{errors}");
    assert!(errors.contains(message.trim()) && errors.contains("UPL002"), "{errors}");
    let given = example.replace(":HOW-MANY := 2;", ":HOW-MANY := 2;\n                 :CUST-NAME := ' ';");
    let (code, out, errors) = run(&given, &[]);
    assert!(code == Some(0) && out.lines().count() == 2 && !errors.contains("UPL002"), "{code:?} {out}{errors}");
    let (code, out, errors) = run(&example, &["--unspecified", "UPL002=measured"]);
    assert!(code == Some(0) && out.lines().nth(1).is_some_and(|l| l.trim_end() == "old") && errors.contains("UPL002"), "{code:?} {out}{errors}");
    // NO_DATA_FOUND of a subscript is not that of a SELECT without a row: the second example, whose query has one.
    let [english, chinese, japanese] = pages.map(|page| {
        let page = page.replace('\r', "");
        let start = page.find("SELECT NAME INTO NAMES(PLACES(9))").expect("the example");
        let start = page[..start].rfind("```cobol\n").unwrap();
        page[start..].split("```").skip(1).step_by(2).take(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>()
    });
    assert_eq!((&english, &english), (&chinese, &japanese));
    let example: String = english[0].lines().map(|l| format!("{}\n", l.strip_prefix("    ").unwrap_or(l))).collect();
    write("input.toml", "format = 1\n[database]\nkind = \"oracle:23\"\nplsql = \"interpreter\"\n[[sql]]\nstatement = \"SELECT NAME INTO ... FROM CUST ...\"\nrows = [[\"Ann\"]]\n");
    let (code, out, errors) = run(&example, &[]);
    assert!(code != Some(0) && out.is_empty() && errors.contains(english[1].trim()) && errors.contains("UPL002"), "{code:?} {out}{errors}");
    let tested = example.replace("SELECT NAME", "IF PLACES.EXISTS(9) THEN\n               SELECT NAME").replace("WHERE CITY = :CITY;", "WHERE CITY = :CITY;\n               END IF;");
    let given = example.replace(":CUST-NAME := NAMES(1);", ":CUST-NAME := 'none';");
    for (changed, level, shows, warns) in [(&tested, &[][..], "old", false), (&given, &[][..], "none", false), (&example, &["--unspecified", "UPL002=measured"][..], "none", true)] {
        let (code, out, errors) = run(changed, level);
        assert!(code == Some(0) && out.trim_end() == shows && errors.contains("UPL002") == warns, "{code:?} {out}{errors}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

//! `--input`: programs which get their input from a description.

use std::path::PathBuf;
use std::process::Command;

/// A folder for a test, and how the tool is executed there.
struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Place {
        let folder = std::env::temp_dir().join(format!("cobaltite-input-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        // As the tool shows it. The folder for temporary files can have a short name.
        Place(PathBuf::from(&*cobaltite_core::sources::canonical_name(&folder)))
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// The exit status, what is displayed, and the messages.
    /// Without ORACLE_HOME, whose configuration file of Pro*COBOL would count.
    fn run(&self, arguments: &[&str]) -> (i32, String, String) {
        self.run_at(None, arguments)
    }

    /// [`Place::run`] with ORACLE_HOME `home`, a folder of the place, if one is given.
    fn run_at(&self, home: Option<&str>, arguments: &[&str]) -> (i32, String, String) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        match home {
            Some(home) => command.env("ORACLE_HOME", self.0.join(home)),
            None => command.env_remove("ORACLE_HOME"),
        };
        self.output(command.args(arguments))
    }

    fn output(&self, command: &mut Command) -> (i32, String, String) {
        let out = command.current_dir(&self.0).output().unwrap();
        let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
        (out.status.code().unwrap(), text(out.stdout), text(out.stderr))
    }
}

/// The lines in the format FIXED, as Pro*COBOL reads them by default (FORMAT=ANSI, Coding Areas,
/// GUID-776F3ADD): from column 8, up to column 72.
fn fixed(text: &str) -> String {
    text.lines().map(|l| format!("       {l}\n")).inspect(|l| assert!(l.trim_end().len() <= 72, "{l}")).collect()
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// SET TRACELEVEL of OpenESQL, whose traces are not written (dkf1742952517148 of Visual COBOL 12.0): one warning in the
/// document of `run --json`, without a position (docs/using/json.md, "The document of run").
#[test]
fn traces_of_openesql_are_a_warning_of_run_dkf1742952517148() {
    let p = Place::new("tracelevel");
    let line = |t: &str| format!("       {t}\n");
    let program = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. P.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 SQLCODE PIC S9(9) COMP-5.", "PROCEDURE DIVISION."].map(line).concat()
        + &["EXEC SQL SET TRACELEVEL 2 END-EXEC", "EXEC SQL SET TRACELEVEL 3 END-EXEC", "STOP RUN."].map(|t| line(&format!("    {t}"))).concat();
    p.write("p.cbl", &format!("      $SET SQL(GEN-SQLCA)\n{program}"));
    p.write("in.toml", "format = 1\n[database]\nkind = \"postgresql\"\n");
    let (code, out, messages) = p.run(&["run", "--json", "--dialect", "MF", "--input", "in.toml", "p.cbl"]);
    assert_eq!(code, 0, "{out} {messages}");
    let document: serde_json::Value = serde_json::from_str(&out).unwrap();
    let warned: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "run.sql.not-done").collect();
    assert_eq!(warned.len(), 1, "{document}");
    assert_eq!((&warned[0]["severity"], &warned[0]["kind"], warned[0]["position"].is_null()), (&"warning".into(), &"not-done".into(), true), "{document}");
    assert!(warned[0]["text"].as_str().unwrap().contains("dkf1742952517148"), "{document}");
}

#[test]
fn running_with_a_description() {
    let p = Place::new("run");
    p.write(
        "p.cob",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(4).\n01 D PIC 9(6).\n\
         LINKAGE SECTION.\n01 K PIC X(2).\nPROCEDURE DIVISION USING K.\n    ACCEPT A.\n    ACCEPT D FROM DATE.\n    DISPLAY K A D.\n    ACCEPT A.\n    STOP RUN.\n",
    );
    p.write("in.toml", "format = 1\nname = 'first'\naccept = ['one']\nnow = 2024-05-17T10:00:00Z\nparameters = [{ name = 'K', value = 'k' }]\ncalls = [{ program = 'X' }]\n");
    let (code, out, messages) = p.run(&["run", "--format", "FREE", "--input", "in.toml", "p.cob"]);
    assert_eq!((code, out.as_str()), (3, "k one 240517\n"), "{messages}");
    assert!(messages.contains("p.cob:13:5: the description of the input has 1 values for ACCEPT, but this is another one"), "{messages}");
    assert!(messages.contains("first: not used: the call of X in line 6"), "{messages}");

    let (code, _, messages) = p.run(&["run", "--format", "FREE", "--input", "none.toml", "p.cob"]);
    assert!(code == 2 && messages.starts_with("none.toml: "), "{messages}");
    let (code, _, messages) = p.run(&["run", "--format", "FREE", "--input", "in.toml", "--input", "in.toml", "p.cob"]);
    assert_eq!((code, messages.as_str()), (2, "run takes only one --input.\n"));
}

#[test]
fn debugging() {
    let p = Place::new("debugging");
    p.write(
        "p.cob",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X WITH DEBUGGING MODE.\n\
         PROCEDURE DIVISION.\nDECLARATIVES.\nDX SECTION. USE FOR DEBUGGING ON M1.\nD1. DISPLAY 'D'.\nEND DECLARATIVES.\nM1.\nD   DISPLAY 'L'.\n    STOP RUN.\n",
    );
    p.write("in.toml", "format = 1\ndebugging = true\n");
    let run = |arguments: &[&str]| p.run(&[&["run", "--format", "FREE"], arguments, &["p.cob"]].concat());
    assert_eq!(run(&[]), (0, "L\n".into(), String::new()));
    assert_eq!(run(&["--debugging"]), (0, "D\nL\n".into(), String::new()));
    assert_eq!(run(&["--input", "in.toml"]), (0, "D\nL\n".into(), String::new()));
    let (code, _, messages) = run(&["--input", "in.toml", "--debugging"]);
    assert_eq!((code, messages.as_str()), (2, "With --input this is in that file, as debugging = true, so --debugging cannot be used.\n"));
}

const SQL: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. Q.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01 TABNAME PIC X(8).
01 ID-NO PIC S9(4) COMP VALUE 7.
01 TXT PIC X(60) VALUE SPACES.
PROCEDURE DIVISION.
MAIN SECTION.
    EXEC SQL SELECT NAME INTO :TABNAME FROM CONFIG END-EXEC.
    IF SQLCODE NOT = 0
        PERFORM NONE
    ELSE
        STRING 'DELETE FROM ' TABNAME DELIMITED BY SIZE INTO TXT
        PERFORM CLEAR
    END-IF.
    STOP RUN.
CLEAR SECTION.
    EXEC SQL EXECUTE IMMEDIATE :TXT END-EXEC.
    DISPLAY 'CLEARED ' TABNAME.
NONE SECTION.
    EXEC SQL PREPARE S1 FROM 'DELETE FROM OLD' END-EXEC.
    DISPLAY 'NONE'.
";

#[test]
fn sql() {
    let p = Place::new("sql");
    p.write("q.cob", SQL);
    p.write("in.toml", "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT ... FROM CONFIG'\nrows = [['T24']]\n");
    let run = ["run", "--format", "FREE", "--preprocess", "--sql", "db2", "--input", "in.toml", "q.cob"];
    assert_eq!(p.run(&run), (0, "CLEARED T24     \n".into(), String::new()));
    let (code, out, messages) = p.run(&["run", "--format", "FREE", "--preprocess", "--sql", "db2", "q.cob"]);
    assert_eq!((code, out.as_str()), (3, ""));
    assert!(messages.contains("q.cob:11:5: EXEC SQL is only executed with a description of the input"), "{messages}");
    // Translated to Java, whose runtime has the same rules of EXEC SQL (docs/translation/java.md, "EXEC SQL"):
    // with the description it does what `run` does, and without one it ends as `run` ends.
    let (code, _, messages) = p.run(&["java", "--format", "FREE", "--preprocess", "--sql", "db2", "-o", "java", "q.cob"]);
    assert_eq!(code, 0, "{messages}");
    let folder = p.0.join("java");
    let sources: Vec<PathBuf> = std::fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).collect();
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"]).arg(&folder).args(&sources).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let java = |input: Option<&str>| {
        let mut c = Command::new("java");
        c.arg("-XX:-UsePerfData").arg("-cp").arg(&folder).arg("Q").current_dir(&p.0).env_remove("COBALTITE_INPUT");
        if let Some(file) = input {
            c.env("COBALTITE_INPUT", file);
        }
        let out = c.output().expect("java has to be on the PATH");
        let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
        (out.status.code().unwrap(), text(out.stdout), text(out.stderr))
    };
    assert_eq!(java(Some("in.toml")), (0, "CLEARED T24     \n".into(), String::new()));
    let (code, out, messages) = java(None);
    assert_eq!((code, out.as_str()), (3, ""));
    assert!(messages.contains("EXEC SQL is only executed with a description of the input"), "{messages}");
}

/// There is no COPY or INCLUDE for the SQLCA, which is the same one in all programs.
#[test]
fn sqlca_of_hirdb() {
    let p = Place::new("hirdb");
    p.write("m.cob", "IDENTIFICATION DIVISION.
PROGRAM-ID. M.
PROCEDURE DIVISION.
    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.
    EXEC SQL DELETE FROM T END-EXEC.
    IF SQLCODE OF SQLCA < 0 DISPLAY SQLCODE SQLERRMC(1:SQLERRML) SQLERRD(3).
    CALL 'O'.
    STOP RUN.
");
    p.write("o.cob", "IDENTIFICATION DIVISION.
PROGRAM-ID. O.
PROCEDURE DIVISION.
    DISPLAY SQLCODE.
    EXEC SQL COMMIT END-EXEC.
    DISPLAY SQLCODE ' ' SQLERRM(3:4).
");
    p.write("in.toml", "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'DELETE ...'\nsqlcode = -404\nmessage = 'KFPA'\nrow-count = 3\n");
    let run = |sql: &str| p.run(&["run", "--format", "FREE", "--sql", sql, "--input", "in.toml", "m.cob", "o.cob"]);
    let (code, out, messages) = run("hirdb");
    assert_eq!((code, out.as_str()), (0, "00000040MKFPA000000003\n00000040M\n000000000     \n"), "{messages}");
    let (code, _, messages) = run("none");
    assert!(code == 1 && messages.contains("SQLCODE is not defined"), "{messages}");
}

/// What was found with an input is told apart from what always holds.
#[test]
fn dynamic_sql() {
    let p = Place::new("dynamic");
    p.write("q.cob", SQL);
    let with = |table: &str| format!("format = 1\nother-sql = {{ sqlcode = 0 }}\n[[sql]]\nstatement = 'SELECT ... FROM CONFIG'\nrows = [['{table}']]\n");
    p.write("a.toml", &with("T24"));
    p.write("b.toml", &with("T25"));
    p.write("c.toml", "format = 1\nname = 'nothing'\n");
    let run = |more: &[&str]| p.run(&[&["sql", "--format", "FREE", "--preprocess", "--sql", "db2", "q.cob"], more].concat());
    // Without the folder.
    let short = |text: String| text.replace(&format!("{}{}", p.0.display(), std::path::MAIN_SEPARATOR), "");
    let (code, out, messages) = run(&["--input", "a.toml", "--input", "b.toml"]);
    assert_eq!((code, messages.as_str()), (0, ""));
    let expected = "PROGRAM Q
  q.cob:20:5: EXECUTE IMMEDIATE :TXT
      DELETE FROM T24
          with a.toml
      DELETE FROM T25
          with b.toml
  q.cob:23:5: PREPARE S1 FROM 'DELETE FROM OLD'
      was not executed
  Tables, as the program itself tells:
      MAIN reads CONFIG
      CLEAR writes SQL which is not known
  Tables, only known from these inputs:
      CLEAR writes T24, with a.toml
      CLEAR writes T25, with b.toml

Other inputs can lead to other SQL.
";
    assert_eq!(short(out), expected);
    // The same for programs, also where one program has it twice.
    let (code, _, messages) = run(&["--input", "a.toml", "--input", "b.toml", "-o", "found.json"]);
    assert_eq!((code, messages.as_str()), (0, ""));
    let text = std::fs::read_to_string(p.0.join("found.json")).unwrap();
    let found: Vec<cobaltite_api::ExecutedSql> = serde_json::from_str(&text).unwrap();
    let file = p.0.join("q.cob").to_string_lossy().into_owned();
    let one = |table: &str, input: &str| (file.clone(), file.clone(), 20, 5, 0, format!("DELETE FROM {table}"), input.to_string());
    let found: Vec<_> = found.into_iter().map(|e| (e.file, e.resource, e.line, e.column, e.nth, e.text, e.input)).collect();
    assert_eq!(found, [one("T24", "a.toml"), one("T25", "b.toml")]);
    // What ends with an error does not hide the others.
    let (code, out, messages) = run(&["--input", "c.toml", "--input", "a.toml", "--all"]);
    assert_eq!(code, 3);
    assert!(messages.contains("the description of the input has no answer for SELECT NAME INTO"), "{messages}");
    assert!(messages.contains("nothing: what comes after this was not executed"), "{messages}");
    let all = "nothing
  q.cob:11:5: SELECT NAME INTO :TABNAME FROM CONFIG
      ended with an error

a.toml
  q.cob:11:5: SELECT NAME INTO :TABNAME FROM CONFIG
      SQLCODE 0
  q.cob:20:5: EXECUTE IMMEDIATE :TXT
      is DELETE FROM T24
      SQLCODE 0

PROGRAM Q
";
    let out = short(out);
    assert!(out.starts_with(all) && out.contains("CLEAR writes T24, with a.toml"), "{out}");
    let (code, _, messages) = run(&[]);
    assert_eq!((code, messages.as_str()), (2, "sql needs at least one --input, see docs/using/input/README.md.\n"));
}

/// A parameter which the description does not have is not known, but it can be part of the
/// text of a statement: the tables are found from the rest.
#[test]
fn sql_known_in_part() {
    let p = Place::new("sql-part");
    p.write("r.cob", "IDENTIFICATION DIVISION.
PROGRAM-ID. R.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01 TABNAME PIC X(8).
01 TXT PIC X(60) VALUE SPACES.
LINKAGE SECTION.
01 COND PIC X(20).
PROCEDURE DIVISION USING COND.
MAIN SECTION.
    EXEC SQL SELECT NAME INTO :TABNAME FROM CONFIG END-EXEC.
    MOVE 'DELETE FROM ' TO TXT(1:12).
    MOVE TABNAME TO TXT(13:8).
    MOVE ' WHERE ' TO TXT(21:7).
    MOVE COND TO TXT(28:20).
    PERFORM CLEAR.
    GOBACK.
CLEAR SECTION.
    EXEC SQL EXECUTE IMMEDIATE :TXT END-EXEC.
");
    p.write("a.toml", "format = 1\n[[sql]]\nstatement = 'SELECT ... FROM CONFIG'\nrows = [['T24']]\n");
    let (code, out, messages) = p.run(&["sql", "--format", "FREE", "--preprocess", "--sql", "db2", "--input", "a.toml", "--all", "r.cob"]);
    assert_eq!((code, messages.as_str()), (0, ""));
    let out = out.replace(&format!("{}{}", p.0.display(), std::path::MAIN_SEPARATOR), "");
    let expected = "  r.cob:20:5: EXECUTE IMMEDIATE :TXT
      is DELETE FROM T24      WHERE …
      only part of its text is known, so what it does is not
";
    assert!(out.contains(expected), "{out}");
    assert!(out.contains("CLEAR writes T24, from part of the text, with a.toml"), "{out}");
}

/// The program of a transaction which START starts comes after the task, by
/// `--transaction` or by the description.
#[test]
fn started_tasks() {
    let p = Place::new("started");
    p.write("p.cob", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    EXEC CICS START TRANSID('CU09') END-EXEC.\n    DISPLAY 'first'.\n    EXEC CICS RETURN END-EXEC.\n");
    p.write("q.cob", "IDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nPROCEDURE DIVISION.\n    DISPLAY 'second'.\n    EXEC CICS RETURN END-EXEC.\n");
    p.write("in.toml", "format = 1\n[cics]\n");
    let started = "EXEC CICS START TRANSID('CU09')\nfirst\nsecond\n";
    let (code, out, messages) = p.run(&["run", "--format", "FREE", "--input", "in.toml", "--transaction", "cu09=q", "p.cob", "q.cob"]);
    assert_eq!((code, out.as_str()), (0, started), "{messages}");
    let (code, out, messages) = p.run(&["run", "--format", "FREE", "--input", "in.toml", "p.cob", "q.cob"]);
    assert_eq!((code, out.as_str()), (0, "EXEC CICS START TRANSID('CU09')\nfirst\n"), "{messages}");
    // That of the description comes first.
    p.write("in.toml", "format = 1\n[cics.transactions]\nCU09 = 'Q'\n");
    let (code, out, messages) = p.run(&["run", "--format", "FREE", "--input", "in.toml", "--transaction", "CU09=P", "p.cob", "q.cob"]);
    assert_eq!((code, out.as_str()), (0, started), "{messages}");
}

/// The same with `[cics.transactions]` of `cobaltite.toml`.
#[test]
fn started_tasks_of_a_project() {
    let p = Place::new("started-project");
    p.write("p.cob", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    EXEC CICS START TRANSID('CU09') END-EXEC.\n    DISPLAY 'first'.\n    EXEC CICS RETURN END-EXEC.\n");
    p.write("q.cob", "IDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nPROCEDURE DIVISION.\n    DISPLAY 'second'.\n    EXEC CICS RETURN END-EXEC.\n");
    p.write("cobaltite.toml", "[source]\nformat = \"free\"\n\n[cics.transactions]\nCU09 = \"Q\"\n");
    p.write("in.toml", "format = 1\n[cics]\n");
    let (code, out, messages) = p.run(&["run", "--project", ".", "--input", "in.toml", "p.cob", "q.cob"]);
    assert_eq!((code, out.as_str()), (0, "EXEC CICS START TRANSID('CU09')\nfirst\nsecond\n"), "{messages}");
}

/// END_OF_FETCH of Pro*COBOL from the command line, and from a project, where the command line
/// comes after it.
#[test]
fn precompiler_options() {
    let p = Place::new("precompiler-options");
    p.write(
        "p.cob",
        &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC.\n\
         01 NAME PIC X(5).\n01 C PIC -(9)9.\nPROCEDURE DIVISION.\n    EXEC SQL SELECT NAME INTO :NAME FROM CUST END-EXEC.\n\
         MOVE SQLCODE TO C.\n    DISPLAY C.\n"),
    );
    p.write("in.toml", "format = 1\n[[sql]]\nstatement = 'SELECT NAME ...'\nrows = []\n");
    let run = |more: &[&str]| p.run(&[&["run", "--preprocess", "--sql", "oracle", "--input", "in.toml"], more, &["p.cob"]].concat());
    assert_eq!(run(&[]), (0, "      1403\n".into(), String::new()));
    assert_eq!(run(&["--precompiler-option", "END_OF_FETCH=100"]), (0, "       100\n".into(), String::new()));
    let (code, _, messages) = run(&["--precompiler-option", "END_OF_FETCH=99"]);
    assert!(code == 2 && messages.contains("END_OF_FETCH=99 is neither 100 nor 1403"), "{messages}");
    let (code, _, messages) = p.run(&["run", "--precompiler-option", "MODE=ANSI", "p.cob"]);
    assert!(code == 2 && messages.contains("--precompiler-option is only for --sql oracle"), "{messages}");

    p.write("cobaltite.toml", "[source]\nformat = \"fixed\"\nsql = \"oracle\"\nprecompiler-options = [\"END_OF_FETCH=100\"]\n[copybooks]\nexpand = true\n");
    let project = |more: &[&str]| p.run(&[&["run", "--project", ".", "--input", "in.toml"], more, &["p.cob"]].concat());
    assert_eq!(project(&[]), (0, "       100\n".into(), String::new()));
    assert_eq!(project(&["--precompiler-option", "END_OF_FETCH=1403"]), (0, "      1403\n".into(), String::new()));
}

/// The configuration files of Pro*COBOL: the system one, `precomp/admin/pcbcfg.cfg` below ORACLE_HOME (Programmer's
/// Guide 26, 14.4.3; Getting Started for Windows 10.2, 2-2), and that of CONFIG= (26, 14.8.8; 10.2, 14-4), below the
/// command line (26, 14.3.1; 10.2, 14-3), in every command and in a project, where the last CONFIG= counts. A file which
/// cannot be read is an error of every command, before anything is executed.
#[test]
fn pro_cobol_configuration_files_14_3_1_14_4_3_14_8_8() {
    let p = Place::new("pro-cobol-config");
    let program = fixed(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC.\n\
         01 NAME PIC X(5).\n01 C PIC -(9)9.\nPROCEDURE DIVISION.\n    EXEC SQL SELECT NAME INTO :NAME FROM CUST END-EXEC.\n\
         MOVE SQLCODE TO C.\n    DISPLAY C.\n",
    );
    p.write("p.cob", &program);
    p.write("in.toml", "format = 1\n[[sql]]\nstatement = 'SELECT NAME ...'\nrows = []\n");
    std::fs::create_dir_all(p.0.join("home/precomp/admin")).unwrap();
    std::fs::create_dir_all(p.0.join("empty")).unwrap();
    p.write("home/precomp/admin/pcbcfg.cfg", "end_of_fetch=100\n");
    p.write("fetch.cfg", "END_OF_FETCH=100\n");
    p.write("oracle.cfg", "END_OF_FETCH=1403\n");
    let given = |options: &[&str]| -> Vec<String> { options.iter().flat_map(|o| ["--precompiler-option".to_string(), o.to_string()]).collect() };
    let at = |home: Option<&str>, start: &[&str], options: &[&str]| {
        let options = given(options);
        let options: Vec<&str> = options.iter().map(String::as_str).collect();
        p.run_at(home, &[start, &options[..], &["p.cob"]].concat())
    };
    let shown = |code: &str| (0, format!("{code:>10}\n"), String::new());
    let plain = ["run", "--preprocess", "--sql", "oracle", "--input", "in.toml"];
    assert_eq!(at(None, &plain, &[]), shown("1403"));
    assert_eq!(at(None, &plain, &["CONFIG=fetch.cfg"]), shown("100"));
    assert_eq!(at(None, &plain, &["END_OF_FETCH=1403", "CONFIG=fetch.cfg"]), shown("1403"));
    // The system file, the user file above it, and the command line above both; none is no error.
    assert_eq!(at(Some("home"), &plain, &[]), shown("100"));
    assert_eq!(at(Some("home"), &plain, &["CONFIG=oracle.cfg"]), shown("1403"));
    assert_eq!(at(Some("home"), &plain, &["END_OF_FETCH=1403"]), shown("1403"));
    assert_eq!(at(Some("empty"), &plain, &[]), shown("1403"));
    // Only for Pro*COBOL.
    let (code, _, messages) = p.run_at(None, &["run", "--sql", "db2", "--precompiler-option", "CONFIG=fetch.cfg", "p.cob"]);
    assert!(code == 2 && messages.contains("--precompiler-option is only for --sql oracle"), "{messages}");
    let missing = "none.cfg of Pro*COBOL: ";
    for command in ["check", "lint", "run", "ir", "sql", "java"] {
        let (code, out, messages) = at(None, &[command, "--preprocess", "--sql", "oracle", "--input", "in.toml"], &["CONFIG=none.cfg"]);
        assert!(code == 2 && out.is_empty() && messages.contains(missing), "{command}: {code} {out} {messages}");
    }

    // PREPROCESS(cobsql) passes CONFIG= as the command line of Pro*COBOL does (qfm1742952511753).
    p.write("cobsql.cob", &format!("      $SET P(cobsql) END-C CONFIG=fetch.cfg ENDP\n{program}"));
    let (code, out, messages) = p.run_at(None, &["run", "--dialect", "MF", "--preprocess", "--input", "in.toml", "cobsql.cob"]);
    assert_eq!((code, out), (0, format!("{:>10}\n", "100")), "{messages}");

    // DEFINE= of a file, for the conditional precompilation (26, 14.8.13).
    p.write("site.cfg", "DEFINE=SITE2\n");
    p.write(
        "d.cob",
        &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. D.\nPROCEDURE DIVISION.\n    EXEC ORACLE IFDEF SITE2 END-EXEC.\n    DISPLAY 'SITE2'.\n    EXEC ORACLE ELSE END-EXEC.\n    DISPLAY 'OTHER'.\n    EXEC ORACLE ENDIF END-EXEC.\n    STOP RUN.\n"),
    );
    let site = |more: &[&str]| p.run_at(None, &[&["run", "--preprocess", "--sql", "oracle"], more, &["d.cob"]].concat());
    assert_eq!(site(&[]), (0, "OTHER\n".into(), String::new()));
    assert_eq!(site(&["--precompiler-option", "CONFIG=site.cfg"]), (0, "SITE2\n".into(), String::new()));

    // In a project: its folder is the current one, and the last CONFIG= counts.
    p.write("cobaltite.toml", "[source]\nformat = \"fixed\"\nsql = \"oracle\"\nprecompiler-options = [\"CONFIG=fetch.cfg\"]\n[copybooks]\nexpand = true\n");
    let project = ["run", "--project", ".", "--input", "in.toml"];
    assert_eq!(at(None, &project, &[]), shown("100"));
    assert_eq!(at(None, &project, &["END_OF_FETCH=1403"]), shown("1403"));
    assert_eq!(at(None, &project, &["CONFIG=oracle.cfg"]), shown("1403"));
    assert_eq!(at(Some("home"), &project, &["CONFIG=oracle.cfg"]), shown("1403"));
    for command in ["check", "lint", "run", "ir", "sql", "format", "java", "compile", "test"] {
        let output: &[&str] = match command {
            "java" | "compile" => &["-o", "made"],
            "sql" => &["--input", "in.toml"],
            _ => &[],
        };
        let (code, out, messages) = at(None, &[&[command, "--project", "."], output].concat(), &["CONFIG=none.cfg"]);
        assert!(code != 0 && format!("{out}{messages}").contains(missing), "{command}: {code} {out} {messages}");
    }
}

/// DATE_FORMAT other than LOCAL gives dates in the format of Table 14-3 or of a model (Programmer's Guide 10.2, 14-12; 26, 14.8.9):
/// refused as not done, before the program runs; LOCAL, the default, is taken.
#[test]
fn date_format_of_pro_cobol_14_12() {
    let p = Place::new("date-format");
    p.write("p.cob", &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n    STOP RUN.\n"));
    let run = |value: &str| p.run(&["run", "--sql", "oracle", "--precompiler-option", &format!("DATE_FORMAT={value}"), "p.cob"]);
    for value in ["ISO", "USA", "EUR", "JIS"] {
        let (code, out, messages) = run(value);
        assert_eq!((code, out.as_str()), (2, ""), "{value}: {messages}");
        assert!(messages.contains(&format!("not supported: the option DATE_FORMAT={value} of Pro*COBOL")) && messages.contains("only the default DATE_FORMAT=LOCAL is taken"), "{messages}");
    }
    let (code, out, _) = run("LOCAL");
    assert_eq!((code, out.as_str()), (0, "A\n"));
}

/// `rules` shows "the complete option set, along with current values" as `procob ?` does (Programmer's Guide 26, 14.3.3; 10.2,
/// 14-4), and where each is from, by the precedence of 14.3.1: the system file, that of CONFIG=, the project, the command line;
/// a value which MODE gives with that of MODE (Table 14-1); and the EXEC ORACLE OPTION of the sources. As
/// docs/using/input/procobol-options.md, "Which options are in force", and docs/using/json.md show it.
#[test]
fn options_of_pro_cobol_in_force_with_their_sources_14_3_3() {
    let p = Place::new("pro-cobol-in-force");
    std::fs::create_dir_all(p.0.join("home/precomp/admin")).unwrap();
    p.write("home/precomp/admin/pcbcfg.cfg", "COMP-5= yes\nMODE=ANSI\nPICX=VARCHAR2\n");
    p.write("my.cfg", "\nPICX=CHARF\n");
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    EXEC ORACLE OPTION (MAXO=20) END-EXEC.\n    STOP RUN.\n";
    p.write("p.cob", &fixed(program));
    // The name, the value and the source of each option.
    let options = |text: &str| -> Vec<(String, String, String)> {
        let (_, list) = text.split_once("Options of Pro*COBOL ").unwrap_or_else(|| panic!("{text}"));
        let lines = list.lines().skip(1).take_while(|l| !l.is_empty());
        lines.map(|l| l.split_once(' ').and_then(|(name, rest)| rest.trim_start().split_once(' ').map(|(value, source)| (name.into(), value.into(), source.trim_start().replace('\\', "/")))).unwrap_or_else(|| panic!("{l}"))).collect()
    };
    let has = |text: &str, name: &str, value: &str, source: &str| {
        let found: Vec<_> = options(text).into_iter().filter(|(n, _, _)| n == name).collect();
        assert!(matches!(&found[..], [(_, v, s)] if v == value && (s == source || source.starts_with('/') && s.ends_with(source))), "{name}={value} of {source}: {found:?}");
    };

    // Without a file and an option: the defaults. The rules come first.
    let (code, out, messages) = p.run_at(None, &["rules", "--sql", "oracle"]);
    assert_eq!((code, messages.as_str()), (0, ""));
    assert!(out.starts_with(&p.run_at(None, &["rules"]).1) && out.contains("\n\nOptions of Pro*COBOL 26:\nASACC "), "{out}");
    has(&out, "MODE", "ORACLE", "default");
    has(&out, "END_OF_FETCH", "1403", "default");
    assert!(!options(&out).iter().any(|(name, _, source)| name == "COMP5" || source != "default"), "{out}");
    assert!(!p.run_at(None, &["rules", "--sql", "db2"]).1.contains("Pro*COBOL"));

    // The files, the command line and MODE.
    let given = ["rules", "--sql", "oracle:19", "--precompiler-option", "CONFIG=my.cfg", "--precompiler-option", "NESTED=NO", "p.cob"];
    let (code, out, messages) = p.run_at(Some("home"), &given);
    assert_eq!((code, messages.as_str()), (0, ""), "{out}");
    assert!(out.contains("\nOptions of Pro*COBOL 19:\n"), "{out}");
    has(&out, "COMP5", "YES", "/home/precomp/admin/pcbcfg.cfg:1");
    has(&out, "MODE", "ANSI", "/home/precomp/admin/pcbcfg.cfg:2");
    has(&out, "PICX", "CHARF", "/my.cfg:2");
    has(&out, "NESTED", "NO", "--precompiler-option");
    let (_, _, source) = options(&out).into_iter().find(|(name, value, _)| name == "END_OF_FETCH" && value == "100").unwrap();
    assert!(source.starts_with("MODE=ANSI, ") && source.ends_with("/pcbcfg.cfg:2"), "{source}");
    assert!(out.ends_with("\nEXEC ORACLE OPTION in p.cob, from its line on:\nMAXOPENCURSORS  20  p.cob:4\n"), "{out}");

    // PREPROCESS(cobsql) (qfm1742952511753).
    p.write("cobsql.cob", &format!("      $SET P(cobsql) END-C ORACA=YES ENDP\n{}", fixed(program)));
    let (_, out, _) = p.run_at(None, &["rules", "--dialect", "MF", "cobsql.cob"]);
    has(&out, "ORACA", "YES", "PREPROCESS(cobsql)");

    // MODE=ANSI14 leaves open whether COMMIT closes the cursors, which the run meets as the point USQ080 (Table 14-1; 26,
    // 3.6); CLOSE_ON_COMMIT settles it.
    let mode = ["rules", "--sql", "oracle", "--precompiler-option", "MODE=ANSI14"];
    has(&p.run_at(None, &mode).1, "CLOSE_ON_COMMIT", "USQ080", "MODE=ANSI14, --precompiler-option");
    has(&p.run_at(None, &[&mode[..], &["--precompiler-option", "CLOSE_ON_COMMIT=NO"]].concat()).1, "CLOSE_ON_COMMIT", "NO", "--precompiler-option");

    // As JSON.
    let json = |home: Option<&str>, args: &[&str]| -> (i32, serde_json::Value) {
        let (code, out, messages) = p.run_at(home, args);
        (code, serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{messages}")))
    };
    let (code, d) = json(Some("home"), &[&given[..], &["--json"]].concat());
    assert_eq!((code, serde_json::json!([d["version"], d["command"], d["pro_cobol"], d["exit"]])), (0, serde_json::json!([1, "rules", "19", 0])));
    let option = |list: &serde_json::Value, name: &str| list.as_array().unwrap().iter().find(|o| o["name"] == name).cloned().unwrap_or_default();
    let system = "home/precomp/admin/pcbcfg.cfg";
    for (name, expected) in [
        ("END_OF_FETCH", serde_json::json!({ "name": "END_OF_FETCH", "value": "100", "source": "file", "file": system, "line": 2, "by_mode": "ANSI" })),
        ("PICX", serde_json::json!({ "name": "PICX", "value": "CHARF", "source": "file", "file": "my.cfg", "line": 2 })),
        ("NESTED", serde_json::json!({ "name": "NESTED", "value": "NO", "source": "command-line" })),
        ("ORACA", serde_json::json!({ "name": "ORACA", "value": "NO", "source": "default" })),
        ("USERID", serde_json::json!({ "name": "USERID", "value": null, "source": "default" })),
    ] {
        assert_eq!(option(&d["options"], name), expected);
        assert_eq!(option(&d["files"][0]["options"], name), expected);
    }
    let inline = &d["files"][0]["inline"][0];
    assert_eq!(serde_json::json!([d["files"][0]["file"], inline["name"], inline["value"], inline["position"]["line"]]), serde_json::json!(["p.cob", "MAXOPENCURSORS", "20", 4]), "{d}");
    let (code, d_cobsql) = json(None, &["rules", "--dialect", "MF", "--json", "cobsql.cob"]);
    assert_eq!((code, option(&d_cobsql["options"], "ORACA")), (0, serde_json::json!({ "name": "ORACA", "value": "YES", "source": "cobsql" })));
    let (code, d_mode) = json(None, &[&mode[..], &["--json"]].concat());
    let open = serde_json::json!({ "name": "CLOSE_ON_COMMIT", "value": null, "source": "command-line", "by_mode": "ANSI14", "unspecified": "USQ080" });
    assert_eq!((code, option(&d_mode["options"], "CLOSE_ON_COMMIT")), (0, open));

    // The password of USERID is not shown, neither in the text nor as JSON.
    p.write("user.cob", &fixed(&program.replace("MAXO=20", "USERID=SCOTT/TIGER")));
    let user = ["rules", "--sql", "oracle", "user.cob"];
    let (code, out, _) = p.run_at(None, &user);
    assert!(code == 0 && out.ends_with("\nUSERID  ...  user.cob:4\n") && !out.contains("TIGER"), "{code} {out}");
    let (code, d_user) = json(None, &[&user[..], &["--json"]].concat());
    assert_eq!((code, &d_user["files"][0]["inline"][0]["value"]), (0, &serde_json::json!("...")));
    assert!(!d_user.to_string().contains("TIGER"), "{d_user}");

    // A source which is not parsed: exit 1, and a message, as its EXEC ORACLE OPTION may be missing. No such file: exit 3.
    p.write("bad.cob", &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID BAD\nXYZ.\n"));
    let bad = ["rules", "--sql", "oracle", "bad.cob"];
    let (code, out, messages) = p.run_at(None, &bad);
    assert!(code == 1 && out.contains("\nOptions of Pro*COBOL 26:\n"), "{code} {out}");
    assert_eq!(messages, "bad.cob: not parsed, so EXEC ORACLE OPTION may be missing here; see check\n");
    let (code, d_bad) = json(None, &[&bad[..], &["--json"]].concat());
    assert_eq!((code, &d_bad["exit"]), (1, &serde_json::json!(1)));
    let (code, out, messages) = p.run_at(None, &["rules", "--sql", "oracle", "none.cob"]);
    assert_eq!((code, out.as_str(), messages.as_str()), (3, "", "No such file or folder: none.cob\n"));

    assert!(d["rules"].as_array().is_some_and(|r| r.iter().all(|r| r["key"].is_string() && r["value"].is_string() && r["file"].is_string())) && d["missing"].is_array(), "{d}");

    // Of a project: for each source, by its settings.
    p.write("db2.cob", &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. D.\nPROCEDURE DIVISION.\n    STOP RUN.\n"));
    p.write("cobaltite.toml", "[source]\nformat = \"fixed\"\nsql = \"oracle\"\nprecompiler-options = [\"END_OF_FETCH=1403\", \"CONFIG=my.cfg\"]\n[[override]]\nfiles = \"db2.cob\"\nsql = \"db2\"\nprecompiler-options = []\n");
    let project = ["rules", "--project", ".", "--precompiler-option", "NESTED=NO", "p.cob"];
    let (code, out, messages) = p.run_at(Some("home"), &project);
    assert_eq!((code, messages.as_str()), (0, ""), "{out}");
    assert!(out.starts_with("Options of Pro*COBOL 26 for p.cob:\n"), "{out}");
    has(&out, "END_OF_FETCH", "1403", "cobaltite.toml");
    has(&out, "NESTED", "NO", "--precompiler-option");
    has(&out, "MODE", "ANSI", "/home/precomp/admin/pcbcfg.cfg:2");
    let (_, d) = json(Some("home"), &[&project[..], &["--json"]].concat());
    assert_eq!(option(&d["files"][0]["options"], "END_OF_FETCH"), serde_json::json!({ "name": "END_OF_FETCH", "value": "1403", "source": "project" }));
    assert!(d.get("rules").is_none() && d.get("options").is_none(), "{d}");
    let (code, out, messages) = p.run_at(Some("home"), &["rules", "--project", ".", "db2.cob"]);
    assert_eq!((code, out.as_str(), messages.as_str()), (0, "No Pro*COBOL for db2.cob.\n", ""));

    // What is refused is told, and nothing is shown.
    for (args, why) in [
        (&["rules", "--project", ".", "--precompiler-option", "END_OF_FETCH=7", "p.cob"][..], "END_OF_FETCH=7"),
        (&["rules", "--sql", "oracle", "--precompiler-option", "CONFIG=none.cfg"][..], "none.cfg of Pro*COBOL: "),
        (&["rules", "--project", "."][..], "No source files given."),
        // Not an option of `rules`, as the guide says.
        (&["rules", "--sql", "oracle", "--unspecified", "USQ080=unguaranteed"][..], "--unspecified is only for check, run, test, ir, java and compile."),
    ] {
        let (code, out, messages) = p.run_at(None, args);
        assert!(code == 2 && out.is_empty() && messages.contains(why), "{args:?}: {code} {out} {messages}");
    }
}

/// The `pcbcfg.cfg` of Oracle on Windows, with `COMP-5= yes` and `include=` (Getting Started for Windows 10.2, A96113-04,
/// 2-2), as docs/using/input/procobol-options.md, "With ORACLE_HOME set", shows it: the COMP items of the program are COMP-5,
/// those of a copybook of COPY, which Pro*COBOL does not read (26, 2.2.8, GUID-0499C071), are not. `COMP-5= no` is refused
/// with the file and line, unless COMP5=YES is given above it (26, 14.3.1).
#[test]
fn pro_cobol_configuration_file_of_windows_a96113_04_2_2() {
    let p = Place::new("pro-cobol-comp5");
    for folder in ["home/precomp/admin", "home/precomp/public"] {
        std::fs::create_dir_all(p.0.join(folder)).unwrap();
    }
    let include = format!("include={}\n", p.0.join("home/precomp/public").display());
    p.write("home/precomp/admin/pcbcfg.cfg", &format!("{include}COMP-5= yes\n"));
    p.write("REC.cpy", &fixed("01 C PIC S9(4) COMP.\n01 CX REDEFINES C PIC X(2)."));
    p.write("WS.cob", &fixed("01 I PIC S9(4) COMP.\n01 IX REDEFINES I PIC X(2)."));
    p.write(
        "p.cob",
        &fixed(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    COPY REC.\n    EXEC SQL INCLUDE WS END-EXEC.\n\
             01 A PIC S9(4) COMP.\n01 AX REDEFINES A PIC X(2).\nPROCEDURE DIVISION.\n    MOVE 1 TO A C I.\n\
             \x20   IF AX = X'0100' DISPLAY 'A COMP-5' ELSE DISPLAY 'A COMP'.\n\
             \x20   IF CX = X'0100' DISPLAY 'C COMP-5' ELSE DISPLAY 'C COMP'.\n\
             \x20   IF IX = X'0100' DISPLAY 'I COMP-5' ELSE DISPLAY 'I COMP'.\n    STOP RUN.\n",
        ),
    );
    let start = ["run", "--dialect", "MF", "--sql", "oracle", "--preprocess"];
    let run = |home: Option<&str>, more: &[&str]| p.run_at(home, &[&start, more, &["p.cob"]].concat());
    let (code, out, messages) = run(None, &[]);
    assert_eq!((code, out.as_str()), (0, "A COMP\nC COMP\nI COMP\n"), "{messages}");
    let converted = "A COMP-5\nC COMP\nI COMP-5\n";
    let (code, out, messages) = run(Some("home"), &[]);
    assert_eq!((code, out.as_str()), (0, converted), "{messages}");

    p.write("home/precomp/admin/pcbcfg.cfg", &format!("{include}COMP-5= no\n"));
    let (code, out, messages) = run(Some("home"), &[]);
    // As the guide quotes it, in each language, with the workaround of the page.
    let quoted = format!("pcbcfg.cfg:2: {}", cobaltite_rules::oracle::COMP5_NO_REFUSED);
    assert!(code == 2 && out.is_empty() && messages.contains(&quoted), "{code} {out} {messages}");
    assert!(quoted.contains("COMP5=NO of Pro*COBOL (COMP-5=no in pcbcfg.cfg)") && quoted.contains("MAKESYN \"COMP-5\" = \"COMP\""));
    for guide in [
        include_str!("../../../docs/using/input/procobol-options.md"),
        include_str!("../../../docs/zh/using/input/procobol-options.md"),
        include_str!("../../../docs/ja/using/input/procobol-options.md"),
    ] {
        assert!(guide.contains(&quoted));
    }
    let (code, out, messages) = run(Some("home"), &["--precompiler-option", "COMP5=YES"]);
    assert_eq!((code, out.as_str()), (0, converted), "{messages}");
    // The copy without the line, and no ORACLE_HOME: as the source declares them.
    p.write("cobaltite.cfg", &include);
    let (code, out, messages) = run(None, &["--precompiler-option", "CONFIG=cobaltite.cfg"]);
    assert_eq!((code, out.as_str()), (0, "A COMP\nC COMP\nI COMP\n"), "{messages}");
    // The workaround of the page for COMP-5=no, the directive of the compiler, which takes the copybook too.
    let source = std::fs::read_to_string(p.0.join("p.cob")).unwrap();
    p.write("p.cob", &format!("      $SET MAKESYN \"COMP-5\" = \"COMP\"\n{source}"));
    for more in [&["--precompiler-option", "CONFIG=cobaltite.cfg"][..], &["--precompiler-option", "COMP5=YES"]] {
        let (code, out, messages) = run(None, more);
        assert_eq!((code, out.as_str()), (0, "A COMP-5\nC COMP-5\nI COMP-5\n"), "{messages}");
    }
    p.write("p.cob", &source);
    p.write("cobaltite.toml", "[source]\nformat = \"fixed\"\ndialect = \"mf\"\nsql = \"oracle\"\nprecompiler-options = [\"COMP5=YES\"]\n[copybooks]\nexpand = true\n");
    for home in [None, Some("home")] {
        let (code, out, messages) = p.run_at(home, &["run", "--project", ".", "p.cob"]);
        assert_eq!((code, out.as_str()), (0, converted), "{messages}");
    }
}

/// docs/using/input/procobol-options.md, "COMP5=YES with the SQLCA, ORACA, SQLDA and SQLCODE": its program, which passes the SQLCA
/// to one with a COMP copy of it, is refused with the message which the guide quotes in each language (the point UDT053; Visual
/// COBOL 12.0, cpe1742952510998, against wsr1742952511382), and runs with each of the three ways out.
#[test]
fn pro_cobol_comp5_and_the_sqlca_cpe1742952510998() {
    let p = Place::new("pro-cobol-comp5-sqlca");
    let guides = [
        include_str!("../../../docs/using/input/procobol-options.md"),
        include_str!("../../../docs/zh/using/input/procobol-options.md"),
        include_str!("../../../docs/ja/using/input/procobol-options.md"),
    ]
    .map(|g| g.replace("\r\n", "\n"));
    let example = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\nPROCEDURE DIVISION.\n\
                   \x20   MOVE 1403 TO SQLCODE.\n    CALL \"ERR\" USING SQLCA.\n    STOP RUN.\n";
    let called = |copy: &str| {
        fixed(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. ERR.\nDATA DIVISION.\nLINKAGE SECTION.\n    COPY {copy}.\nPROCEDURE DIVISION USING SQLCA.\n\
             \x20   IF SQLCODE = 1403 DISPLAY '1403'\n    ELSE DISPLAY 'ANOTHER VALUE'.\n    GOBACK.\n"
        ))
    };
    p.write("SQLCA.cpy", include_str!("../../../crates/cobaltite-copybooks/builtin/oracle/SQLCA.cpy"));
    p.write("SQLCA5.cpy", include_str!("../../../crates/cobaltite-copybooks/builtin/oracle/SQLCA5.cpy"));
    p.write("p.cob", &fixed(example));
    p.write("err.cob", &called("SQLCA"));
    let run = |more: &[&str]| p.run_at(None, &[&["run", "--dialect", "MF", "--sql", "oracle", "--preprocess"], more, &["p.cob", "err.cob"]].concat());
    let comp5 = ["--precompiler-option", "COMP5=YES"];
    let (code, out, messages) = run(&[]);
    assert_eq!((code, out.as_str()), (0, "1403\n"), "{messages}");
    let (code, out, messages) = run(&comp5);
    assert!(code != 0 && out.is_empty() && messages.contains("(UDT053 unspecified.data.sql-areas-comp5-procobol, unknown: "), "{code} {out} {messages}");
    let from = messages.find("not supported: the bytes of SQLCA").unwrap_or_else(|| panic!("{messages}"));
    let message = messages[from..].split(" (UDT053 ").next().unwrap();
    let set = "      $SET MAKESYN \"COMP-5\" = \"COMP\"\n";
    let project = "[unspecified]\nrules = { UDT053 = \"unguaranteed\" }\n";
    for guide in &guides {
        // The guide indents what is in a list by two columns.
        for text in [example, message, &format!("  {set}"), &project.lines().map(|l| format!("  {l}\n")).collect::<String>(), "--unspecified UDT053=unguaranteed"] {
            assert!(guide.contains(text), "{text}");
        }
    }

    // Accepted: with a warning, and the COMP copy reads another value.
    let (code, out, messages) = run(&[&comp5[..], &["--unspecified", "UDT053=unguaranteed"]].concat());
    assert!(code == 0 && out == "ANOTHER VALUE\n" && messages.contains("UDT053"), "{code} {out} {messages}");
    p.write("cobaltite.toml", &format!("[source]\nformat = \"fixed\"\ndialect = \"mf\"\nsql = \"oracle\"\nprecompiler-options = [\"COMP5=YES\"]\n[copybooks]\nexpand = true\n{project}"));
    let (code, out, messages) = p.run_at(None, &["run", "--project", ".", "p.cob", "err.cob"]);
    assert!(code == 0 && out == "ANOTHER VALUE\n" && messages.contains("UDT053"), "{code} {out} {messages}");
    std::fs::remove_file(p.0.join("cobaltite.toml")).unwrap();

    // The files with COMP-5 items, and MAKESYN, in both programs.
    p.write("p.cob", &fixed(&example.replace("INCLUDE SQLCA ", "INCLUDE SQLCA5 ")));
    p.write("err.cob", &called("SQLCA5"));
    let (code, out, messages) = run(&comp5);
    assert!(code == 0 && out == "1403\n" && !messages.contains("UDT053"), "{code} {out} {messages}");
    p.write("p.cob", &format!("{set}{}", fixed(example)));
    p.write("err.cob", &format!("{set}{}", called("SQLCA")));
    let (code, out, messages) = run(&comp5);
    assert!(code == 0 && out == "1403\n" && !messages.contains("UDT053"), "{code} {out} {messages}");
}

/// `pcbcfg.cfg` has `include=ORACLE_BASE\ORACLE_HOME\precomp\public`, for "the provided .cob files" (Getting Started for
/// Windows 10.2, 2-2), so INCLUDE= on the command line is a second level. A standard file is the same member whether the
/// levels add or not (19c, 14.3.1; 2.3.3.2, GUID-29FE45D4): it is taken, as is a member of the folder of the command line.
/// Files of two folders `precomp/public` are the same member only with the same bytes.
#[test]
fn pro_cobol_standard_files_of_the_system_configuration_guid_29fe45d4() {
    let p = Place::new("pro-cobol-config-include");
    for folder in ["home/precomp/admin", "home/precomp/public", "inc1"] {
        std::fs::create_dir_all(p.0.join(folder)).unwrap();
    }
    p.write("home/precomp/admin/pcbcfg.cfg", &format!("include={}\n", p.0.join("home/precomp/public").display()));
    p.write("home/precomp/public/SQLCA.cob", include_str!("../../../crates/cobaltite-copybooks/builtin/oracle/SQLCA.cpy"));
    p.write("inc1/WHO.cob", &fixed("01 WHO PIC X(4) VALUE 'INC1'."));
    p.write(
        "p.cob",
        &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\n    EXEC SQL INCLUDE WHO END-EXEC.\nPROCEDURE DIVISION.\n    DISPLAY WHO.\n    STOP RUN.\n"),
    );
    let run = |more: &[&str]| p.run_at(Some("home"), &[&["run", "--preprocess", "--sql", "oracle", "--precompiler-option", "INCLUDE=inc1"], more, &["p.cob"]].concat());
    let taken = (0, "INC1\n".to_string(), String::new());
    assert_eq!(run(&[]), taken);
    // The folder of another release: with the same file, and with another one.
    let old = ["--precompiler-option", "INCLUDE=old/precomp/public"];
    std::fs::create_dir_all(p.0.join("old/precomp/public")).unwrap();
    std::fs::copy(p.0.join("home/precomp/public/SQLCA.cob"), p.0.join("old/precomp/public/SQLCA.cob")).unwrap();
    assert_eq!(run(&old), taken);
    let other = format!("{}      *> of another release\n", include_str!("../../../crates/cobaltite-copybooks/builtin/oracle/SQLCA.cpy"));
    p.write("old/precomp/public/SQLCA.cob", &other);
    let refused = |(code, out, messages): (i32, String, String), file: &str| {
        let messages = messages.replace('\\', "/");
        assert!(code != 0 && out.is_empty() && messages.contains("not supported: EXEC SQL INCLUDE SQLCA"), "{code} {out} {messages}");
        assert!(messages.contains("home/precomp/public/SQLCA.cob") && messages.contains(file), "{messages}");
    };
    refused(run(&old), "old/precomp/public/SQLCA.cob");
    // Another file in a folder of the user.
    p.write("inc1/SQLCA.cob", &other);
    refused(run(&[]), "inc1/SQLCA.cob");
}

/// INCLUDE= of Pro*COBOL: "Specifies a directory path for EXEC SQL INCLUDE files", searched "first in the
/// current directory, then in the directory named by path1, then in the directory named by path2, and
/// finally in the directory for standard INCLUDE files" (Programmer's Guide 19c, 14.7.24, GUID-FEDE115B;
/// 2.3.3.2, GUID-29FE45D4). The folders of copybooks (-I) after them are a rule of Cobaltite, not of Pro*COBOL.
/// An empty value adds none; a relative one is of the current folder; COPY does not look there. From the
/// command line, a cobaltite.toml and its [[override]]. With INCLUDE= at two levels a member is taken only where
/// the folders added (either level first) and replaced (14.3.1) give the same file: no page tells which holds.
#[test]
fn pro_cobol_include_option_guid_fede115b_29fe45d4() {
    let p = Place::new("pro-cobol-include");
    let member = |folder: &str, who: &str| {
        std::fs::create_dir_all(p.0.join(folder)).unwrap();
        p.write(&format!("{folder}/WHO.cob"), &fixed(&format!("01 WHO PIC X(4) VALUE '{who}'.")));
    };
    for (folder, who) in [("inc1", "INC1"), ("inc2", "INC2"), ("lib", "LIB")] {
        member(folder, who);
    }
    std::fs::create_dir_all(p.0.join("src")).unwrap();
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE WHO END-EXEC.\nPROCEDURE DIVISION.\n    DISPLAY WHO.\n";
    p.write("src/p.cob", &fixed(program));
    p.write("src/q.cob", &fixed(&program.replace("PROGRAM-ID. P.", "PROGRAM-ID. Q.")));
    let with = |options: &[&str]| -> Vec<String> { options.iter().flat_map(|o| ["--precompiler-option".to_string(), o.to_string()]).collect() };
    let run = |options: &[&str]| {
        let options = with(options);
        let options: Vec<&str> = options.iter().map(String::as_str).collect();
        p.run(&[&["run", "--preprocess", "--sql", "oracle", "-I", "lib"], &options[..], &["src/p.cob"]].concat())
    };
    let shown = |who: &str| (0, format!("{who}\n"), String::new());
    // In the order given, before the folders of copybooks.
    assert_eq!(run(&["INCLUDE=inc1", "INCLUDE=inc2"]), shown("INC1"));
    assert_eq!(run(&["INCLUDE=inc2", "INCLUDE=inc1"]), shown("INC2"));
    // An abbreviation and a whole path; an empty value adds no folder.
    let whole = format!("INC={}", p.0.join("inc2").display());
    assert_eq!(run(&[&whole]), shown("INC2"));
    assert_eq!(run(&["include="]), shown("LIB "));
    assert_eq!(run(&[]), shown("LIB "));
    // The list of Pro*C/C++ is refused.
    let (code, _, messages) = run(&["INCLUDE=(inc1,inc2)"]);
    assert!(code == 2 && messages.contains("a list in parentheses is the syntax of Pro*C/C++"), "{messages}");
    // The current folder comes first, even with INCLUDE=.
    member(".", "HERE");
    assert_eq!(run(&["INCLUDE=inc1"]), shown("HERE"));
    std::fs::remove_file(p.0.join("WHO.cob")).unwrap();
    // Only for EXEC SQL INCLUDE: COPY is the compiler's.
    std::fs::write(p.0.join("inc1/CPY.cpy"), fixed("01 CPY PIC X.")).unwrap();
    p.write("src/c.cob", &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. C.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY CPY.\nPROCEDURE DIVISION.\n    DISPLAY 'C'.\n"));
    let (code, out, messages) = p.run(&["run", "--preprocess", "--sql", "oracle", "--precompiler-option", "INCLUDE=inc1", "src/c.cob"]);
    assert!(code != 0 && out.is_empty() && messages.contains("Missing copybook CPY"), "{code} {out} {messages}");

    // In a project, relative to its folder; an override replaces the options of [source] for its files,
    // and the command line adds a level.
    p.write(
        "cobaltite.toml",
        "[source]\nformat = \"fixed\"\nsql = \"oracle\"\nprecompiler-options = [\"INCLUDE=inc1\"]\n[copybooks]\nexpand = true\n\
         [[override]]\nfiles = \"src/q.cob\"\nprecompiler-options = [\"INCLUDE=inc2\"]\n",
    );
    let project = |file: &str, options: &[&str]| {
        let options = with(options);
        let options: Vec<&str> = options.iter().map(String::as_str).collect();
        p.run(&[&["run", "--project", "."], &options[..], &[file]].concat())
    };
    assert_eq!(project("src/p.cob", &[]), shown("INC1"));
    assert_eq!(project("src/q.cob", &[]), shown("INC2"));
    // INCLUDE= at two levels: no page tells whether those of the command line add to those of the
    // configuration or replace them (14.3.1 only says that the command line overrides). Taken where
    // all readings give the same file, as with the same folder at both levels.
    assert_eq!(project("src/p.cob", &["INCLUDE=inc1"]), shown("INC1"));
    // A folder of the command line without the member: added, the one of the configuration finds it;
    // replaced, none does.
    std::fs::create_dir_all(p.0.join("empty")).unwrap();
    let (code, out, messages) = project("src/p.cob", &["INCLUDE=empty"]);
    assert!(code != 0 && out.is_empty() && messages.contains("not supported: EXEC SQL INCLUDE WHO") && messages.contains("not found with them replaced by the highest level"), "{code} {out} {messages}");
    // Both levels find it, as other files: which comes first no page tells.
    let (code, out, messages) = project("src/p.cob", &["INCLUDE=inc2"]);
    assert!(code != 0 && out.is_empty() && messages.contains("not supported: EXEC SQL INCLUDE WHO") && messages.contains("with them added, the higher level first") && messages.contains("give the folders at one level"), "{code} {out} {messages}");
}

/// FORMAT and IRECLEN of Pro*COBOL: how it reads its lines, which have to agree with the format in which
/// Cobaltite reads them, or the program is not executed.
/// - FORMAT=ANSI, the default (26, GUID-B054DAC4; 10.2, 14-16), puts EXEC SQL in area B, "columns 12
///   through 72" (26, Coding Areas, GUID-776F3ADD; 10.2, 2-8): only the format FIXED, also when FORMAT is
///   not given (the user's decision of 2026-12-22).
/// - FORMAT=VARIABLE, from 11.1 on (11.1, 14-17), "Flexible B Area Length" (26, GUID-B871F7A4): the format
///   VARIABLE, which it sets where no format is given.
/// - IRECLEN, 80 by default, "the record length of the input file" (26, GUID-251BA944; 10.2, 14-19): text
///   after it is refused; not above ORECLEN (26, GUID-0CB1B401; 10.2, 14-24).
/// - FORMAT=TERMINAL (8.0.5, 3-2; 8.1.5, 2-12) and COMP5 (10.2, A96113-04, 2-2; 26, GUID-AFBB4EE2) are refused.
/// - Lines of copybooks of COPY are not read by Pro*COBOL (26, 2.2.8, GUID-0499C071; 10.2, 2-10).
#[test]
fn pro_cobol_format_and_ireclen() {
    let p = Place::new("pro-cobol-format");
    let fixed = |lines: &[&str]| lines.iter().map(|l| format!("       {l}\n")).collect::<String>();
    let program = |more: &[&str]| {
        let head = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. P.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.", "01 NAME PIC X(5).", "PROCEDURE DIVISION.", "    EXEC SQL SELECT NAME INTO :NAME FROM CUST END-EXEC.", "    DISPLAY NAME."];
        fixed(&[&head[..], more].concat())
    };
    p.write("in.toml", "format = 1\n[[sql]]\nstatement = 'SELECT NAME ...'\nrows = [['ABC']]\n");
    let run = |more: &[&str]| p.run(&[&["run", "--preprocess", "--input", "in.toml"], more, &["p.cob"]].concat());
    let refused = |more: &[&str], text: &str| {
        let (code, out, messages) = run(more);
        assert!(code != 0 && out.is_empty() && messages.contains(text), "{code} {out} {messages}");
    };

    // FORMAT=ANSI, given or not: the format FIXED, and no other.
    p.write("p.cob", &program(&[]));
    assert_eq!(run(&["--sql", "oracle"]), (0, "ABC  \n".into(), String::new()));
    assert_eq!(run(&["--sql", "oracle", "--precompiler-option", "FORMAT=ANSI"]), (0, "ABC  \n".into(), String::new()));
    let ansi = "in the format FREE with FORMAT=ANSI, which is the default (26, GUID-B054DAC4; 10.2, 14-16): its area B ends at column 72 (26, Coding Areas, GUID-776F3ADD; 10.2, 2-8)";
    refused(&["--sql", "oracle", "--format", "FREE"], ansi);
    refused(&["--sql", "oracle", "--format", "VARIABLE"], "in the format VARIABLE with FORMAT=ANSI");
    // Only once, with the number of the other lines.
    let (_, _, messages) = run(&["--sql", "oracle", "--format", "FREE"]);
    assert!(messages.matches("with FORMAT=ANSI").count() == 1 && messages.contains("p.cob: error: ") && messages.contains("p.cob: line 1: not supported") && messages.contains(" more lines)"), "{messages}");
    // Not for other precompilers, nor where nothing is executed.
    assert_eq!(run(&["--sql", "db2", "--format", "FREE"]).0, 0);
    assert_eq!(p.run(&["check", "--preprocess", "--sql", "oracle", "--format", "FREE", "p.cob"]).0, 0);
    // A directive of Micro Focus which changes the format on the way.
    p.write("p.cob", &format!("{}      $SET SOURCEFORMAT\"FREE\"\nDISPLAY 'B'.\n", program(&[])));
    refused(&["--dialect", "MF", "--sql", "oracle"], "line 11: not supported: a line of Pro*COBOL in the format FREE with FORMAT=ANSI");

    // FORMAT=VARIABLE: the format VARIABLE where none is given; text up to IRECLEN, 80.
    let to_80 = format!("    DISPLAY NAME '{}'.", "X".repeat(53));
    assert_eq!(fixed(&[&to_80]).trim_end().len(), 80);
    p.write("p.cob", &program(&[&to_80]));
    let variable = ["--sql", "oracle", "--precompiler-option", "FORMAT=VARIABLE"];
    assert_eq!(run(&variable), (0, format!("ABC  \nABC  {}\n", "X".repeat(53)), String::new()));
    assert_eq!(run(&[&variable[..], &["--format", "VARIABLE"]].concat()).0, 0);
    refused(&[&variable[..], &["--format", "FIXED"]].concat(), "in the format FIXED with FORMAT=VARIABLE, which is the format VARIABLE (26, GUID-B054DAC4, GUID-B871F7A4)");
    let (code, _, messages) = run(&["--sql", "oracle:10.2", "--precompiler-option", "FORMAT=VARIABLE"]);
    assert!(code == 2 && messages.contains("FORMAT=VARIABLE is only in Pro*COBOL from 11.1 on (Programmer's Guide 11.1, 14-17"), "{messages}");
    assert_eq!(run(&["--sql", "oracle:11.1", "--precompiler-option", "FORMAT=VARIABLE"]).0, 0);
    let to_81 = format!("    DISPLAY NAME '{}'.", "X".repeat(54));
    p.write("p.cob", &program(&[&to_81]));
    refused(&variable, "line 10: not supported: text in column 81 of a line of Pro*COBOL, beyond IRECLEN=80, \"the record length of the input file\" (26, GUID-251BA944; 10.2, 14-19)");
    // With FORMAT=ANSI as well: the columns 73 to 80 are left out, those after IRECLEN refused.
    p.write("p.cob", &format!("{}{:<72}ORDER001\n", program(&[]), "           DISPLAY 'A'."));
    assert_eq!(run(&["--sql", "oracle"]), (0, "ABC  \nA\n".into(), String::new()));
    p.write("p.cob", &format!("{}{:<72}ORDER0001\n", program(&[]), "           DISPLAY 'A'."));
    refused(&["--sql", "oracle"], "text in column 81 of a line of Pro*COBOL, beyond IRECLEN=80");
    // Text in columns 73 to 80 of EXEC SQL is ignored, "columns 73 through 80 are ignored" (Programmer's
    // Guide 8.0.5, 3-2; the later guides put it in area B, columns 12 through 72, 10.2, 2-8, GUID-776F3ADD),
    // and so does Cobaltite, silently: the DELETE is executed without `OR X=2`.
    p.write("or.toml", "format = 1\n[[sql]]\nstatement = 'SELECT NAME ...'\nrows = [['ABC']]\n[[sql]]\nstatement = 'DELETE FROM T WHERE ID = 1'\nsqlcode = 0\n");
    p.write("p.cob", &format!("{}{:<72}OR X=2\n           END-EXEC.\n", program(&[]), "           EXEC SQL DELETE FROM T WHERE ID = 1"));
    let (code, out, messages) = p.run(&["run", "--preprocess", "--input", "or.toml", "--sql", "oracle", "p.cob"]);
    assert!(code == 0 && out == "ABC  \n" && !messages.contains("73"), "{code} {out} {messages}");
    // A comment line with a tab after END-EXEC. is not in the block: it runs.
    p.write("p.cob", &format!("{}           EXEC SQL DELETE FROM T WHERE ID = 1 END-EXEC.\n      *\tcomment\n", program(&[])));
    let (code, out, messages) = p.run(&["run", "--preprocess", "--input", "or.toml", "--sql", "oracle", "p.cob"]);
    assert!(code == 0 && out == "ABC  \n", "{code} {out} {messages}");
    // Each line is checked: comment lines and continuation lines too.
    p.write("p.cob", &format!("{}      *{}\n", program(&[]), "C".repeat(74)));
    refused(&["--sql", "oracle"], "line 10: not supported: text in column 81 of a line of Pro*COBOL, beyond IRECLEN=80");
    p.write("p.cob", &format!("{}{:<72}\n      -    'BB{}'.\n", program(&[]), "           DISPLAY 'AAAA", "B".repeat(65)));
    refused(&["--sql", "oracle"], "line 11: not supported: text in column 81 of a line of Pro*COBOL, beyond IRECLEN=80");
    // A tab in EXEC SQL goes to its stop, see pro_cobol_tabs_go_to_stops_of_8_columns_lobdemo1_guid_f7e1c804_guid_0499c071.
    p.write("p.cob", &format!("{}           EXEC SQL DELETE FROM T\tWHERE ID = 1 END-EXEC.\n", program(&[])));
    for dialect in [&[][..], &["--dialect", "MF"]] {
        let (code, out, messages) = p.run(&[&["run", "--preprocess", "--input", "or.toml", "--sql", "oracle"], dialect, &["p.cob"]].concat());
        assert!(code == 0 && out == "ABC  \n", "{dialect:?}: {code} {out} {messages}");
    }
    p.write("p.cob", &format!("{}           DISPLAY\t'A'.\n", program(&[])));
    assert_eq!(run(&["--sql", "oracle"]), (0, "ABC  \nA\n".into(), String::new()));

    // UTF-8: from 11.1 on only ASCII, in a comment too (Programmer's Guide 11.1, B28428-03, 4-30; 26,
    // GUID-E8EED541); before 11.1 Japanese text which ends in the same place counted either way runs.
    p.write("p.cob", &format!("{}      * テスト\n", program(&[])));
    refused(&["--sql", "oracle"], "line 10: not supported: a character which is not ASCII in a source of Pro*COBOL read as UTF-8, also in a comment");
    refused(&["--sql", "oracle:11.1"], "GUID-E8EED541");
    assert_eq!(run(&["--sql", "oracle:10.2"]), (0, "ABC  \n".into(), String::new()));
    // Shift_JIS: the columns count bytes, so a sequence number in columns 73 to 80 after Japanese text
    // in EXEC SQL is ignored, where Pro*COBOL has it (GUID-776F3ADD; bug 265143 of the README of 8.0.5):
    // the DELETE is the one without 00000010.
    // NLS_LANG is JA16SJIS, the set of the source, as Pro*COBOL sends the bytes of the text (T0301, GUID-50BE1BB8).
    p.write("sjis.toml", "format = 1\nenvironment = { NLS_LANG = \"JAPANESE_JAPAN.JA16SJIS\" }\n[[sql]]\nstatement = 'SELECT NAME ...'\nrows = [['ABC']]\n[[sql]]\nstatement = \"DELETE FROM T WHERE NAME = 'テスト'\"\nsqlcode = 0\n");
    let source = format!("{}{:<60}'@@@@@@'    00000010\n           END-EXEC.\n", program(&[]), "           EXEC SQL DELETE FROM T WHERE NAME =");
    let at = source.find("@@@@@@").unwrap();
    // テスト in Shift_JIS: six bytes, as many as columns.
    let bytes = [source[..at].as_bytes(), b"\x83\x65\x83\x58\x83\x67", source[at + 6..].as_bytes()].concat();
    std::fs::write(p.0.join("p.cob"), &bytes).unwrap();
    let (code, out, messages) = p.run(&["run", "--preprocess", "--input", "sjis.toml", "--sql", "oracle", "--encoding", "Shift_JIS", "p.cob"]);
    assert!(code == 0 && out == "ABC  \n", "{code} {out} {messages}");

    // IRECLEN=300 needs ORECLEN=300 (GUID-B871F7A4 gives it alone); Cobaltite's VARIABLE ends at column 250.
    let to = |column: usize| format!("    DISPLAY '{}'.", "X".repeat(column - 22));
    assert_eq!(fixed(&[&to(250)]).trim_end().len(), 250);
    p.write("p.cob", &program(&[&to(250)]));
    let long = ["--sql", "oracle", "--precompiler-option", "FORMAT=VARIABLE", "--precompiler-option", "IRECLEN=300"];
    let (code, _, messages) = run(&long);
    assert!(code == 2 && messages.contains("IRECLEN=300 above ORECLEN=80"), "{messages}");
    let long = [&long[..], &["--precompiler-option", "ORECLEN=300"]].concat();
    assert_eq!(run(&long), (0, format!("ABC  \n{}\n", "X".repeat(228)), String::new()));
    p.write("p.cob", &program(&[&to(251)]));
    refused(&long, "text in column 251 of a line of Pro*COBOL, beyond column 250, where the format VARIABLE of Cobaltite ends");

    // TERMINAL and COMP5=NO.
    p.write("p.cob", &program(&[]));
    for (option, text) in [("FORMAT=TERMINAL", "not supported: FORMAT=TERMINAL of Pro*COBOL"), ("COMP5=NO", "A96113-04, 2-2")] {
        let (code, _, messages) = run(&["--sql", "oracle", "--precompiler-option", option]);
        assert!(code == 2 && messages.contains(text), "{option}: {messages}");
    }

    // A project: format = "free" is refused, FORMAT=VARIABLE without a format is VARIABLE; a
    // copybook of COPY in another format is not read by Pro*COBOL.
    p.write("p.cob", &program(&[&to_80]));
    p.write("cobaltite.toml", "[source]\nsql = \"oracle\"\nformat = \"free\"\n[copybooks]\nexpand = true\n");
    let project = |more: &[&str]| p.run(&[&["run", "--project", ".", "--input", "in.toml"], more, &["p.cob"]].concat());
    let (code, _, messages) = project(&[]);
    assert!(code != 0 && messages.contains("in the format FREE with FORMAT=ANSI"), "{messages}");
    p.write("cobaltite.toml", "[source]\nsql = \"oracle\"\nprecompiler-options = [\"FORMAT=VARIABLE\"]\n[copybooks]\nexpand = true\n");
    assert_eq!(project(&[]), (0, format!("ABC  \nABC  {}\n", "X".repeat(53)), String::new()));
    p.write("cobaltite.toml", "[source]\nsql = \"oracle\"\nformat = \"fixed\"\ndialect = \"mf\"\n[copybooks]\nexpand = true\n");
    p.write("FREE.cpy", "      $SET SOURCEFORMAT\"FREE\"\nDISPLAY 'C'.\n");
    p.write("p.cob", &program(&["    COPY 'FREE.cpy'."]));
    let (code, out, _) = project(&[]);
    assert_eq!((code, out.as_str()), (0, "ABC  \nC\n"));
    // FORMAT=VARIABLE of the command line where the project gives no format.
    p.write("cobaltite.toml", "[source]\nsql = \"oracle\"\n[copybooks]\nexpand = true\n");
    p.write("p.cob", &program(&[&to_80]));
    assert_eq!(project(&["--precompiler-option", "FORMAT=VARIABLE"]), (0, format!("ABC  \nABC  {}\n", "X".repeat(53)), String::new()));
}

/// A tab in a literal of EXEC SQL, and one for which SOURCETABSTOP gives another stop than that of 8 columns, are the point USQ052:
/// Micro Focus (HRCDRHCDIRCE) and cobc 3.2 (measured) pad tabs with spaces, and no guide tells whether Pro*COBOL, which reads the line
/// first, does so too. A tab in a literal is asked for in every dialect.
/// - `refuse`, the default: refused, with the code, before anything runs.
/// - `measured`: no source may be measured for the precompiler, so refused too.
/// - `unguaranteed`: the line is read by SOURCETABSTOP (or as one column with NOSOURCETABSTOP), and the program runs with the warning of
///   the point; the literal shows the stops: the tab in column 50 becomes 7 spaces with "8" and 3 with "4". GC pads it as cobc
///   does, to stops of 8 or of `--tab-length`; IBM and the default dialect keep x"09". Also through a project, by its
///   `[unspecified]` and by `--unspecified`, and for `java`, which reads the lines alike.
#[test]
fn pro_cobol_tab_in_a_literal_usq052_hrcdrhcdirce() {
    let p = Place::new("pro-cobol-tab-usq052");
    let head = ["IDENTIFICATION DIVISION.", "PROGRAM-ID. P.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.", "PROCEDURE DIVISION."];
    let lines: String = head.iter().map(|l| format!("       {l}\n")).collect();
    // The quotation mark in column 48, A in 49, the tab in 50.
    let sql = "           EXEC SQL DELETE FROM T WHERE NAME = 'A\tB' END-EXEC.";
    assert_eq!(sql.find('\t'), Some(49));
    p.write("p.cob", &format!("{lines}{sql}\n           DISPLAY 'DONE'.\n"));
    p.write("eight.toml", "format = 1\n[[sql]]\nstatement = \"DELETE FROM T WHERE NAME = 'A       B'\"\nsqlcode = 0\n");
    p.write("four.toml", "format = 1\n[[sql]]\nstatement = \"DELETE FROM T WHERE NAME = 'A   B'\"\nsqlcode = 0\n");
    p.write("one.toml", "format = 1\n[[sql]]\nstatement = \"DELETE FROM T WHERE NAME = 'A\\tB'\"\nsqlcode = 0\n");
    let run = |command: &str, input: &str, more: &[&str]| p.run(&[&[command, "--preprocess", "--input", input, "--sql", "oracle"], more, &["p.cob"]].concat());
    let head = "line 7: not supported: a tab in a line of EXEC SQL of Pro*COBOL, in a literal or where SOURCETABSTOP gives another stop than that of 8 columns: Micro Focus (HRCDRHCDIRCE) and cobc 3.2 (measured) pad it with spaces";
    let point = "(USQ052 unspecified.sql.tab-in-sql-line, unknown: ";
    let refused = |more: &[&str], why: &str| {
        let (code, out, messages) = run("run", "eight.toml", more);
        assert!(code != 0 && out.is_empty() && messages.contains(head) && messages.contains(point) && messages.contains(why), "{more:?}: {code} {out} {messages}");
    };
    let accepts = "; [unspecified] in cobaltite.toml or --unspecified USQ052=<level> accepts it with unguaranteed)";
    // refuse, the default, and given; measured: no source for the precompiler.
    let mf: &[&str] = &["--dialect", "MF"];
    refused(mf, accepts);
    refused(&[mf, &["--unspecified", "USQ052=refuse"]].concat(), accepts);
    refused(&[mf, &["--unspecified", "measured"]].concat(), "; measured was asked, but no source may be measured for SQL");
    // The other dialects too, in run, java and check --for; accepted, the default dialect and IBM keep the byte, and GC pads as cobc does.
    let warning = "warning: USQ052 unspecified.sql.tab-in-sql-line, unknown: ";
    let cases: [(&[&str], &str, &str); 4] = [
        (&[], "one.toml", "eight.toml"),
        (&["--dialect", "IBM"], "one.toml", "eight.toml"),
        (&["--dialect", "GC"], "eight.toml", "one.toml"),
        (&["--dialect", "GC", "--tab-length", "4"], "four.toml", "eight.toml"),
    ];
    for (dialect, sent, other) in cases {
        refused(dialect, accepts);
        refused(&[dialect, &["--unspecified", "measured"]].concat(), "; measured was asked, but no source may be measured for SQL");
        let accepted = [dialect, &["--unspecified", "USQ052=unguaranteed"]].concat();
        let (code, out, messages) = run("run", sent, &accepted);
        assert!(code == 0 && out == "DONE\n" && messages.matches(warning).count() == 1, "{dialect:?}: {code} {out} {messages}");
        assert_ne!(run("run", other, &accepted).0, 0, "{dialect:?}");
        let ask = |command: &[&str], more: &[&str]| p.run(&[command, &["--preprocess", "--sql", "oracle"], more, &["p.cob"]].concat());
        let (code, _, messages) = ask(&["java"], dialect);
        assert!(code != 0 && messages.contains(head) && messages.contains(point), "{dialect:?}: {code} {messages}");
        let (code, out, messages) = ask(&["java"], &accepted);
        let text = if sent == "one.toml" { "'A\\\\tB'" } else if sent == "eight.toml" { "'A       B'" } else { "'A   B'" };
        assert!(code == 0 && out.contains(text) && messages.contains(warning), "{dialect:?} {text}: {code} {messages} {out}");
        let (code, out, messages) = ask(&["check", "--json", "--for", "run,compile,java"], dialect);
        assert!(code != 0 && out.contains("USQ052"), "{dialect:?}: {code} {out} {messages}");
    }
    // unguaranteed with MF: the stops of SOURCETABSTOP, "8" by default, and "4".
    for level in ["USQ052=unguaranteed", "unguaranteed"] {
        let (code, out, messages) = run("run", "eight.toml", &["--dialect", "MF", "--unspecified", level]);
        assert!(code == 0 && out == "DONE\n" && messages.matches(warning).count() == 1, "{level}: {code} {out} {messages}");
        let (code, out, messages) = run("run", "four.toml", &["--dialect", "MF", "--directives", "SOURCETABSTOP\"4\"", "--unspecified", level]);
        assert!(code == 0 && out == "DONE\n" && messages.contains(warning), "{level} 4: {code} {out} {messages}");
        // The other stops do not give the statement of the description.
        assert_ne!(run("run", "four.toml", &["--dialect", "MF", "--unspecified", level]).0, 0);
        // NOSOURCETABSTOP: a tab is one column (HRCDRHCDIRCE), kept as it is in the text sent, and these are still the compiler's tab stops.
        let (code, out, messages) = run("run", "one.toml", &["--dialect", "MF", "--directives", "NOSOURCETABSTOP", "--unspecified", level]);
        assert!(code == 0 && out == "DONE\n" && messages.contains(warning), "{level} NOSOURCETABSTOP: {code} {out} {messages}");
    }
    let (code, _, messages) = run("run", "one.toml", &["--dialect", "MF", "--directives", "NOSOURCETABSTOP"]);
    assert!(code != 0 && messages.contains(point), "NOSOURCETABSTOP refused by default: {code} {messages}");
    // Java reads the lines alike: refused by default, translated with the warning under unguaranteed.
    let java = |more: &[&str]| p.run(&[&["java", "--preprocess", "--sql", "oracle", "--dialect", "MF"], more, &["p.cob"]].concat());
    let (code, out, messages) = java(&[]);
    assert!(code != 0 && messages.contains(head) && messages.contains(point), "{code} {out} {messages}");
    let (code, out, messages) = java(&["--unspecified", "USQ052=unguaranteed"]);
    assert!(code == 0 && out.contains("class") && messages.contains(warning), "{code} {messages}");

    // A project: [unspecified] of cobaltite.toml, and --unspecified over it.
    let project = |more: &[&str]| p.run(&[&["run", "--project", ".", "--input", "eight.toml"], more, &["p.cob"]].concat());
    let config = "[source]\nsql = \"oracle\"\nformat = \"fixed\"\ndialect = \"mf\"\n[copybooks]\nexpand = true\n";
    p.write("cobaltite.toml", config);
    let (code, _, messages) = project(&[]);
    assert!(code != 0 && messages.contains(head) && messages.contains(point), "{code} {messages}");
    let (code, out, messages) = project(&["--unspecified", "USQ052=unguaranteed"]);
    assert!(code == 0 && out == "DONE\n" && messages.contains(warning), "{code} {out} {messages}");
    p.write("cobaltite.toml", &format!("{config}[unspecified]\nrules = {{ USQ052 = \"unguaranteed\" }}\n"));
    let (code, out, messages) = project(&[]);
    assert!(code == 0 && out == "DONE\n" && messages.contains(warning), "{code} {out} {messages}");
    let (code, _, messages) = project(&["--unspecified", "refuse"]);
    assert!(code != 0 && messages.contains(point), "{code} {messages}");
    // format executes nothing, so it refuses no point, with or without [unspecified] (it rewrites p.cob in place); it takes no --unspecified.
    for config in [config.to_string(), format!("{config}[unspecified]\nrules = {{ USQ052 = \"unguaranteed\" }}\n")] {
        p.write("cobaltite.toml", &config);
        let (code, out, messages) = p.run(&["format", "--project", ".", "p.cob"]);
        assert!(code == 0 && std::fs::read_to_string(p.0.join("p.cob")).unwrap().contains("EXEC SQL DELETE FROM T") && !messages.contains("USQ052"), "{config}: {code} {out} {messages}");
    }
    let (code, _, messages) = p.run(&["format", "--project", ".", "--unspecified", "USQ052=unguaranteed", "p.cob"]);
    assert!(code == 2 && messages.contains("--unspecified is only for check, run, test, ir, java and compile."), "{code} {messages}");
}

/// A tab goes to the next stop of 8 columns in a block of EXEC SQL, in every dialect: Oracle's sample LOBDEMO1.PCO has the lines
/// `<TAB><TAB>WHENEVER ...`, `<TAB>      END-EXEC.` and `<TAB><TAB><TAB>SELECT ...` in the guides 12.2 to 26 (26,
/// GUID-F7E1C804), and those of 11.2 and 12.1 have the same lines with 16, 14 and 24 spaces. A block is found by the columns of its
/// lines, so in a copybook of COPY it is refused behind a tab too (GUID-0499C071). Rows of design/cases/procobol-lines.tsv.
#[test]
fn pro_cobol_tabs_go_to_stops_of_8_columns_lobdemo1_guid_f7e1c804_guid_0499c071() {
    let p = Place::new("pro-cobol-behind-tab");
    p.write("in.toml", "format = 1\n[[sql]]\nstatement = \"DELETE FROM T WHERE ID = 1\"\nsqlcode = 0\n");
    p.write("C.cpy", "\tEXEC SQL DELETE FROM T WHERE ID = 1 END-EXEC.\n");
    // The seventh line is the first of `body`.
    let source = |include: &str, body: &str| {
        let head = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n";
        format!("{head}{include}\n       PROCEDURE DIVISION.\n{body}           DISPLAY 'DONE'.\n           STOP RUN.\n       Z900-SQLERROR.\n           DISPLAY 'ERROR'.\n")
    };
    let sqlca = "           EXEC SQL INCLUDE SQLCA END-EXEC.";
    let dialects = [&[][..], &["--dialect", "IBM"], &["--dialect", "GC"], &["--dialect", "MF"]];
    let ask = |command: &[&str], more: &[&str]| p.run(&[command, &["--preprocess", "--sql", "oracle"], more, &["p.cob"]].concat());
    let run: &[&str] = &["run", "--input", "in.toml"];
    let whole = "\tEXEC SQL DELETE FROM T WHERE ID = 1 END-EXEC.\n";
    let plain = "           EXEC SQL DELETE FROM T WHERE ID = 1 END-EXEC.\n";
    // OR is behind column 72 only by the stops: the text before it ends in column 46, and four tabs lead to column 73.
    let beyond = format!("           EXEC SQL DELETE FROM T WHERE ID = 1{}OR ID = 2\n           END-EXEC.\n", "\t".repeat(4));
    let runs = [
        ("LOBDEMO1.PCO", source(sqlca, &format!("              EXEC SQL \n\t\tWHENEVER SQLERROR DO PERFORM Z900-SQLERROR \n\t      END-EXEC.\n           EXEC SQL DELETE FROM T\n\t\t\tWHERE ID = 1\n\t   END-EXEC.\n")), "DONE\n"),
        ("behind a tab", source(sqlca, whole), "DONE\n"),
        ("behind two", source(sqlca, "\t\tEXEC SQL DELETE FROM T WHERE ID = 1 END-EXEC.\n"), "DONE\n"),
        ("behind a tab and spaces", source(sqlca, "\t   EXEC SQL\n           DELETE FROM T WHERE ID = 1\n           END-EXEC.\n"), "DONE\n"),
        ("INCLUDE", source("\tEXEC SQL INCLUDE SQLCA END-EXEC.", plain), "DONE\n"),
        ("only END-EXEC", source(sqlca, "           EXEC SQL DELETE FROM T WHERE ID = 1\n\tEND-EXEC.\n"), "DONE\n"),
        ("EXEC at the end of the line", source(sqlca, "\tEXEC\n           SQL DELETE FROM T WHERE ID = 1 END-EXEC.\n"), "DONE\n"),
        ("EXEC, a comment and SQL", source(sqlca, "\tEXEC\n      * NOTE\n\n           SQL DELETE FROM T WHERE ID = 1 END-EXEC.\n"), "DONE\n"),
        ("between words", source(sqlca, "\tEXEC\tSQL\tDELETE FROM T\tWHERE ID = 1\tEND-EXEC.\n"), "DONE\n"),
        ("beyond column 72 by the stops", source(sqlca, &beyond), "DONE\n"),
        ("around a block", source(sqlca, &format!("\tDISPLAY\t'A'.\n{plain}\tDISPLAY\t'B'.\n")), "A\nB\nDONE\n"),
        ("the words in a literal", source(sqlca, &format!("\tDISPLAY 'EXEC SQL'.\n{plain}")), "EXEC SQL\nDONE\n"),
        ("the words in comments", source(sqlca, &format!("      *\tEXEC SQL\n\t*> EXEC SQL\n{plain}")), "DONE\n"),
        ("a comment line in a block", source(sqlca, "           EXEC\n      *\tNOTE\n           SQL DELETE FROM T\n      *\tNOTE\n           WHERE ID = 1 END-EXEC.\n"), "DONE\n"),
    ];
    for (what, text, expected) in &runs {
        p.write("p.cob", text);
        for dialect in dialects {
            let (code, out, messages) = ask(run, dialect);
            assert!(code == 0 && out == *expected && !messages.contains("USQ052"), "{what} {dialect:?}: {code} {out} {messages}");
            for command in [&["java"][..], &["check", "--json", "--for", "run,compile,java"]] {
                let (code, out, messages) = ask(command, dialect);
                assert!(code == 0 && !format!("{out}{messages}").contains("USQ052"), "{what} {dialect:?} {command:?}: {code} {out} {messages}");
            }
        }
    }
    // `--tab-length` gives other stops: OR is then before column 72. Micro Focus has SOURCETABSTOP for it, which is the point here.
    p.write("p.cob", &source(sqlca, &beyond));
    let (code, out, messages) = ask(run, &["--tab-length", "2"]);
    assert!(code != 0 && out.is_empty(), "{code} {out} {messages}");
    p.write("p.cob", &source(sqlca, "\t\t\tEXEC SQL DELETE FROM T WHERE ID = 1 END-EXEC.\n"));
    let four = ["--dialect", "MF", "--directives", "SOURCETABSTOP\"4\""];
    let (code, out, messages) = ask(run, &four);
    assert!(code != 0 && out.is_empty() && messages.contains("line 7: not supported: a tab in a line of EXEC SQL") && messages.contains("USQ052"), "{code} {out} {messages}");
    // A copybook of COPY.
    p.write("p.cob", &source(sqlca, "           COPY 'C.cpy'.\n"));
    for dialect in dialects {
        let (code, out, messages) = ask(run, dialect);
        assert!(code != 0 && out.is_empty() && messages.contains("line 1: not supported: EXEC SQL in a copybook of COPY, which Pro*COBOL does not read"), "{dialect:?}: {code} {out} {messages}");
    }
    // FORMAT=VARIABLE.
    p.write("p.cob", &source(sqlca, whole));
    for dialect in dialects {
        let (code, out, messages) = ask(run, &[dialect, &["--precompiler-option", "FORMAT=VARIABLE", "--format", "VARIABLE"]].concat());
        assert!(code == 0 && out == "DONE\n", "{dialect:?}: {code} {out} {messages}");
    }
    // The next word tells whose block it is: CICS is not of the precompiler, and neither is a source without it.
    p.write("p.cob", &source(sqlca, "\tEXEC\n           CICS RETURN END-EXEC.\n"));
    for dialect in dialects {
        let (_, out, messages) = ask(run, dialect);
        assert!(!format!("{out}{messages}").contains("a tab in a line"), "{dialect:?}: {out} {messages}");
    }
    p.write("p.cob", &source(sqlca, whole));
    let (code, out, messages) = p.run(&["run", "--preprocess", "--input", "in.toml", "--sql", "db2", "--dialect", "IBM", "p.cob"]);
    assert!(code == 0 && out == "DONE\n", "db2: {code} {out} {messages}");

    // Three characters of two bytes are the six columns of the sequence number, so EXEC is in column 8.
    let text = source(sqlca, "@@@@@@ EXEC SQL DELETE FROM T\tWHERE ID = 1 END-EXEC.\n");
    let at = text.find("@@@@@@").unwrap();
    std::fs::write(p.0.join("p.cob"), [&text.as_bytes()[..at], b"\x83\x65\x83\x58\x83\x67", &text.as_bytes()[at + 6..]].concat()).unwrap();
    for dialect in dialects {
        let (code, out, messages) = ask(run, &[dialect, &["--encoding", "Shift_JIS"]].concat());
        assert!(code == 0 && out == "DONE\n", "Shift_JIS {dialect:?}: {code} {out} {messages}");
    }

    // The guide quotes the message, and its line with a literal runs as it says.
    p.write("p.cob", &source(sqlca, "           EXEC SQL DELETE FROM T WHERE N = 'A\tB' END-EXEC.\n"));
    p.write("chr.toml", "format = 1\n[[sql]]\nstatement = \"DELETE FROM T WHERE N = 'A' || CHR(9) || 'B'\"\nsqlcode = 0\n");
    let quoted = "line 7: not supported: a tab in a line of EXEC SQL of Pro*COBOL, in a literal or where SOURCETABSTOP gives another stop than that of 8 columns";
    for dialect in dialects {
        let (code, out, messages) = ask(run, dialect);
        assert!(code != 0 && out.is_empty() && messages.contains(quoted), "{dialect:?}: {code} {out} {messages}");
    }
    let written = "WHERE N = 'A' || CHR(9) || 'B'";
    p.write("p.cob", &source(sqlca, &format!("\tEXEC SQL DELETE FROM T {written} END-EXEC.\n")));
    for dialect in dialects {
        let (code, out, messages) = ask(&["run", "--input", "chr.toml"], dialect);
        assert!(code == 0 && out == "DONE\n", "{dialect:?}: {code} {out} {messages}");
    }
    for page in [include_str!("../../../docs/using/input/procobol-options.md"), include_str!("../../../docs/zh/using/input/procobol-options.md"), include_str!("../../../docs/ja/using/input/procobol-options.md")] {
        assert!(page.contains(quoted) && page.contains(written) && page.contains("--unspecified USQ052=unguaranteed"), "{}", &page[..80]);
    }
}

/// Strict mode follows SQLCHECK and COMMON_PARSER of Pro*COBOL from the command line and from a
/// project: the joins of SQL99 need COMMON_PARSER=YES from 11.1 on (14-13 of the Programmer's Guide
/// 11.1), and SQLCHECK=NONE of 8.0.5 reports no reserved words (7-35 of the guide 8.0.5).
#[test]
fn strict_mode_follows_precompiler_options() {
    let p = Place::new("strict-precompiler-options");
    p.write(
        "p.cob",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(5).\nPROCEDURE DIVISION.\n\
         \x20   EXEC SQL SELECT A INTO :X FROM T JOIN U ON T.K = U.K END-EXEC.\n    EXEC SQL UPDATE T SET MODE = 1 END-EXEC.\n",
    );
    let check = |more: &[&str]| {
        let (_, out, messages) = p.run(&[&["check", "--format", "FREE", "--strict"], more, &["p.cob"]].concat());
        format!("{out}{messages}")
    };
    let join = "takes the joins of SQL99 only with COMMON_PARSER=YES";
    let mode = "MODE: a reserved word of PL/SQL";
    let all = check(&["--sql", "oracle"]);
    assert!(all.contains(join) && all.contains(mode), "{all}");
    let yes = check(&["--sql", "oracle", "--precompiler-option", "COMMON_PARSER=YES"]);
    assert!(!yes.contains(join) && yes.contains(mode), "{yes}");
    let none = check(&["--sql", "oracle:8.0.5", "--precompiler-option", "SQLCHECK=NONE"]);
    assert!(!none.contains(mode) && none.contains("does not have the joins of SQL99, which came with 11.1"), "{none}");
    let wrong = check(&["--sql", "oracle:10.2", "--precompiler-option", "SQLCHECK=NONE"]);
    assert!(wrong.contains("SQLCHECK=NONE is not of Pro*COBOL 10.2"), "{wrong}");

    // ir executes nothing but lowers as for executing: in the format of FORMAT=ANSI.
    p.write(
        "p.cob",
        &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(5).\nPROCEDURE DIVISION.\n\
         \x20   EXEC SQL SELECT A INTO :X FROM T JOIN U\n        ON T.K = U.K END-EXEC.\n    EXEC SQL UPDATE T SET MODE = 1 END-EXEC.\n"),
    );
    p.write("cobaltite.toml", "[source]\nformat = \"fixed\"\nsql = \"oracle\"\nstrict = true\nprecompiler-options = [\"COMMON_PARSER=YES\"]\n");
    let (_, out, messages) = p.run(&["ir", "--project", ".", "p.cob"]);
    let project = format!("{out}{messages}");
    assert!(!project.contains(join) && project.contains(mode), "{project}");
}

/// Pro*COBOL: RELEASE_CURSOR=YES wants another PREPARE before each execution from 8.1.6 on (Pro*COBOL Programmer's Guide 10.2, 9-4), and not
/// in 8.1.5 (9-6): by the version of the command line and of a project, which has three numbers there.
#[test]
fn release_cursor_by_the_version_9_4_9_6() {
    let p = Place::new("release-cursor-version");
    p.write(
        "p.cob",
        &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 SQLCODE PIC S9(9) COMP.\nPROCEDURE DIVISION.\n\
         \x20   EXEC SQL PREPARE S1 FROM\n        'DELETE FROM T WHERE A = 1' END-EXEC.\n    EXEC SQL EXECUTE S1 END-EXEC.\n    DISPLAY 'ONE'.\n\
         \x20   EXEC SQL EXECUTE S1 END-EXEC.\n    DISPLAY 'TWO'.\n    STOP RUN.\n"),
    );
    p.write("input.toml", "format = 1\nother-sql = { sqlcode = 0 }\n");
    let mut wrong = Vec::new();
    for (version, runs) in [("8.1.5", true), ("8.1.6", false), ("10.2", false)] {
        p.write("cobaltite.toml", &format!("[source]\nformat = \"fixed\"\nsql = \"oracle:{version}\"\nprecompiler-options = [\"RELEASE_CURSOR=YES\", \"MODE=ANSI\"]\n"));
        let sql = format!("oracle:{version}");
        let line = ["run", "--format", "FIXED", "--sql", &sql, "--precompiler-option", "RELEASE_CURSOR=YES", "--precompiler-option", "MODE=ANSI", "--input", "input.toml", "p.cob"];
        for command in [&line[..], &["run", "--project", ".", "--input", "input.toml", "p.cob"]] {
            let (_, out, messages) = p.run(command);
            let is_as_told = if runs { out == "ONE\nTWO\n" && messages.is_empty() } else { out == "ONE\n" && messages.contains("USQ129 unspecified.sql.prepared-executed-release-cursor") };
            if !is_as_told {
                wrong.push(format!("{command:?} {version}:\n{out}{messages}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Pro*COBOL: the database of AT, by its name or what a host variable has, is shown after the
/// table, apart from its name.
#[test]
fn sql_at_a_database() {
    let p = Place::new("sql-at");
    p.write("t.cob", &fixed("IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01 DB PIC X(8) VALUE 'SALES'.
PROCEDURE DIVISION.
MAIN SECTION.
    EXEC SQL DECLARE REMOTE DATABASE END-EXEC.
    EXEC SQL AT REMOTE DELETE FROM EMP@LINK END-EXEC.
    EXEC SQL AT :DB UPDATE DEPT SET N = 1 END-EXEC.
    EXEC SQL INSERT INTO LOG VALUES (1) END-EXEC.
    GOBACK.
"));
    let answers = "[[sql]]\nstatement = 'AT REMOTE DELETE ...'\nsqlcode = 0\n\
        [[sql]]\nstatement = 'AT :DB UPDATE ...'\nwith = { DB = 'SALES' }\nsqlcode = 0\n\
        [[sql]]\nstatement = 'INSERT ...'\nsqlcode = 0\n";
    p.write("a.toml", &format!("format = 1\n{answers}"));
    let (code, out, messages) = p.run(&["sql", "--preprocess", "--sql", "oracle", "--input", "a.toml", "t.cob"]);
    assert_eq!((code, messages.as_str()), (0, ""), "{out}");
    assert!(out.contains("MAIN writes EMP through the database link LINK at the database REMOTE\n"), "{out}");
    assert!(out.contains("MAIN writes DEPT at the database SALES\n"), "{out}");
    assert!(out.contains("MAIN writes LOG\n"), "{out}");
}

/// Pro*COBOL: the tables of INSERT, UPDATE and DELETE with RETURNING are found (G 5-7).
#[test]
fn sql_returning_of_pro_cobol() {
    let p = Place::new("sql-returning");
    p.write("t.cob", &fixed("IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01 N PIC S9(4) COMP.
01 NAME PIC X(5).
PROCEDURE DIVISION.
MAIN SECTION.
    EXEC SQL INSERT INTO CUST (NAME) VALUES (:NAME)
        RETURNING NAME INTO :NAME END-EXEC.
    EXEC SQL UPDATE DEPT SET N = :N WHERE N = 1
        RETURN N INTO :N END-EXEC.
    EXEC SQL DELETE FROM LOG WHERE N = :N
        RETURN ROWID INTO :NAME END-EXEC.
    GOBACK.
"));
    let answers = "[[sql]]\nstatement = 'INSERT INTO CUST ...'\nrows = [['A']]\n\
        [[sql]]\nstatement = 'UPDATE DEPT ...'\nrows = [[1]]\n\
        [[sql]]\nstatement = 'DELETE FROM LOG ...'\nrows = [['R']]\n";
    p.write("a.toml", &format!("format = 1\n{answers}"));
    let (code, out, messages) = p.run(&["sql", "--preprocess", "--sql", "oracle", "--input", "a.toml", "t.cob"]);
    assert_eq!((code, messages.as_str()), (0, ""), "{out}");
    assert!(out.contains("MAIN writes CUST\n"), "{out}");
    assert!(out.contains("MAIN writes DEPT\n"), "{out}");
    assert!(out.contains("MAIN writes LOG\n"), "{out}");
}

/// Pro*COBOL: the table of INSERT, UPDATE and DELETE with PARTITION is found (G E-23, E-40, E-64).
#[test]
fn sql_partition_of_pro_cobol() {
    let p = Place::new("sql-partition");
    p.write("t.cob", &fixed("IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01 N PIC S9(4) COMP.
PROCEDURE DIVISION.
MAIN SECTION.
    EXEC SQL DELETE FROM EMP PARTITION (P1) WHERE N = :N
        END-EXEC.
    EXEC SQL UPDATE DEPT PARTITION (P2) SET N = :N END-EXEC.
    EXEC SQL INSERT INTO LOG PARTITION (P3) VALUES (:N) END-EXEC.
    GOBACK.
"));
    p.write("a.toml", "format = 1\nother-sql = { sqlcode = 0 }\n");
    let (code, out, messages) = p.run(&["sql", "--preprocess", "--sql", "oracle", "--input", "a.toml", "t.cob"]);
    assert_eq!((code, messages.as_str()), (0, ""), "{out}");
    assert!(out.contains("MAIN writes EMP\n"), "{out}");
    assert!(out.contains("MAIN writes DEPT\n"), "{out}");
    assert!(out.contains("MAIN writes LOG\n"), "{out}");
}

/// Pro*COBOL: the base table of a subquery which is the table of INSERT, UPDATE or DELETE is
/// changed, as that of a view is (G E-23, E-40, E-64).
#[test]
fn sql_subquery_as_the_table() {
    let p = Place::new("sql-subquery-table");
    p.write("t.cob", &fixed("IDENTIFICATION DIVISION.
PROGRAM-ID. T.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01 N PIC S9(4) COMP.
PROCEDURE DIVISION.
MAIN SECTION.
    EXEC SQL DELETE FROM (SELECT A FROM EMP WHERE A = :N)
        WHERE B = 1 END-EXEC.
    EXEC SQL UPDATE (SELECT A FROM DEPT) SET A = :N END-EXEC.
    EXEC SQL INSERT INTO (SELECT * FROM LOG) VALUES (:N)
        END-EXEC.
    GOBACK.
"));
    p.write("a.toml", "format = 1\nother-sql = { sqlcode = 0 }\n");
    let (code, out, messages) = p.run(&["sql", "--preprocess", "--sql", "oracle", "--input", "a.toml", "t.cob"]);
    assert_eq!((code, messages.as_str()), (0, ""), "{out}");
    for table in ["EMP", "DEPT", "LOG"] {
        assert!(out.contains(&format!("MAIN reads and writes {table}\n")), "{out}");
    }
}

/// Pro*COBOL, as a batch program of practice would have it: fixed format, the ORACA with ORACA=YES,
/// WHENEVER, and the statement put together with STRING from what the operator gives, with methods
/// 1, 2 and 3 of dynamic SQL (G 9-6 to 9-17). The samples of the Guide for these (G 9-7 to 9-17)
/// run the same way.
#[test]
fn pro_cobol_dynamic_sql_of_a_batch_program() {
    let p = Place::new("sql-batch");
    p.write("ORDPURGE.cbl", r#"      * Nightly clean-up of the orders of one region. The operator
      * gives the region and how many days orders may wait.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDPURGE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL INCLUDE ORACA END-EXEC.
           EXEC ORACLE OPTION (ORACA=YES) END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USERID      PIC X(20) VALUE "BATCH/BATCH".
       01 STMT        PIC X(200) VARYING.
       01 DAYS        PIC S9(4) COMP.
       01 ORDER-NO    PIC 9(8).
       01 CUSTOMER    PIC X(12).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 REGION      PIC X(4).
       01 DAYS-IN     PIC 9(4).
       01 PTR         PIC 9(4) COMP.
       01 COUNTER     PIC 9(6) VALUE 0.
       01 LINE-NO     PIC 9(4).
       PROCEDURE DIVISION.
       MAIN-LINE.
           EXEC SQL WHENEVER SQLERROR GO TO DB-ERROR END-EXEC.
           MOVE 1 TO ORASTXTF.
           EXEC SQL CONNECT :USERID END-EXEC.
           ACCEPT REGION.
           ACCEPT DAYS-IN.
           MOVE DAYS-IN TO DAYS.
      * Method 1: the region is in the name of the table.
           MOVE 1 TO PTR.
           STRING "DELETE FROM ORDERS_" DELIMITED BY SIZE
                  REGION DELIMITED BY SPACE
                  " WHERE STATUS = 'X'" DELIMITED BY SIZE
               INTO STMT-ARR WITH POINTER PTR.
           COMPUTE STMT-LEN = PTR - 1.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
      * Method 2: with a parameter.
           MOVE 1 TO PTR.
           STRING "UPDATE ORDERS_" DELIMITED BY SIZE
                  REGION DELIMITED BY SPACE
                  " SET STATUS = 'A' WHERE AGE > :D" DELIMITED BY SIZE
               INTO STMT-ARR WITH POINTER PTR.
           COMPUTE STMT-LEN = PTR - 1.
           EXEC SQL PREPARE UPD FROM :STMT END-EXEC.
           EXEC SQL EXECUTE UPD USING :DAYS END-EXEC.
      * Method 3: a cursor over what is left.
           MOVE 1 TO PTR.
           STRING "SELECT ORDER_NO, CUSTOMER" DELIMITED BY SIZE
                  " FROM ORDERS_" DELIMITED BY SIZE
                  REGION DELIMITED BY SPACE
                  " WHERE STATUS = 'A'" DELIMITED BY SIZE
               INTO STMT-ARR WITH POINTER PTR.
           COMPUTE STMT-LEN = PTR - 1.
           EXEC SQL PREPARE SEL FROM :STMT END-EXEC.
           EXEC SQL DECLARE LEFTOVER CURSOR FOR SEL END-EXEC.
           EXEC SQL OPEN LEFTOVER END-EXEC.
           EXEC SQL WHENEVER NOT FOUND GO TO END-OF-ROWS END-EXEC.
       NEXT-ROW.
           EXEC SQL FETCH LEFTOVER INTO :ORDER-NO, :CUSTOMER END-EXEC.
           ADD 1 TO COUNTER.
           DISPLAY ORDER-NO " " CUSTOMER.
           GO TO NEXT-ROW.
       END-OF-ROWS.
           EXEC SQL CLOSE LEFTOVER END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           DISPLAY COUNTER " ORDERS LEFT IN " REGION.
           STOP RUN.
       DB-ERROR.
           DISPLAY SQLERRMC.
           DISPLAY "IN " ORASTXTC.
           MOVE ORASLNR TO LINE-NO.
           DISPLAY "ON LINE " LINE-NO " OF " ORASFNMC.
           EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.
           EXEC SQL ROLLBACK WORK RELEASE END-EXEC.
           STOP RUN.
"#);
    let input = |region: &str| format!("format = 1\naccept = ['{region}', '0030']\nother-sql = {{ sqlcode = 0 }}\n\
        [[sql]]\nstatement = \"SELECT ORDER_NO, CUSTOMER FROM ORDERS_{region} WHERE STATUS = 'A'\"\nrows = [[17, 'ACME'], [18, 'GLOBEX']]\n");
    p.write("eu.toml", &input("EU"));
    p.write("us.toml", &input("US"));
    let (code, out, messages) =
        p.run(&["sql", "--format", "FIXED", "--preprocess", "--sql", "oracle", "--input", "eu.toml", "--input", "us.toml", "--all", "ORDPURGE.cbl"]);
    assert_eq!((code, messages.as_str()), (0, ""), "{out}");
    let out = out.replace(&format!("{}{}", p.0.display(), std::path::MAIN_SEPARATOR), "");
    // The rows are fetched until there are none, which MODE=ORACLE tells with 1403.
    let eu = out.split("\nus.toml\n").next().unwrap();
    assert!(eu.contains("  ORDPURGE.cbl:46:12: EXECUTE UPD USING :DAYS\n      is UPDATE ORDERS_EU SET STATUS = 'A' WHERE AGE > :D\n      :DAYS = '30'\n"), "{eu}");
    assert_eq!(eu.matches("FETCH LEFTOVER INTO").count(), 3, "{eu}");
    assert!(eu.contains("      SQLCODE 1403\n  ORDPURGE.cbl:65:12: CLOSE LEFTOVER\n"), "{eu}");
    let found = "PROGRAM ORDPURGE
  ORDPURGE.cbl:37:12: EXECUTE IMMEDIATE :STMT
      DELETE FROM ORDERS_EU WHERE STATUS = 'X'
          with eu.toml
      DELETE FROM ORDERS_US WHERE STATUS = 'X'
          with us.toml
  ORDPURGE.cbl:45:12: PREPARE UPD FROM :STMT
      UPDATE ORDERS_EU SET STATUS = 'A' WHERE AGE > :D
          with eu.toml
      UPDATE ORDERS_US SET STATUS = 'A' WHERE AGE > :D
          with us.toml
  ORDPURGE.cbl:55:12: PREPARE SEL FROM :STMT
      SELECT ORDER_NO, CUSTOMER FROM ORDERS_EU WHERE STATUS = 'A'
          with eu.toml
      SELECT ORDER_NO, CUSTOMER FROM ORDERS_US WHERE STATUS = 'A'
          with us.toml
  Tables, as the program itself tells:
      MAIN-LINE writes ORDERS_?, from part of the text
      NEXT-ROW reads ORDERS_?, from part of the text
  Tables, only known from these inputs:
      MAIN-LINE writes ORDERS_EU, with eu.toml
      MAIN-LINE writes ORDERS_US, with us.toml
      NEXT-ROW reads ORDERS_EU, with eu.toml
      NEXT-ROW reads ORDERS_US, with us.toml

Other inputs can lead to other SQL.
";
    assert!(out.ends_with(found), "{out}");
    // With an error of EXECUTE, the ORACA has the text of the statement, its line and the file.
    p.write("error.toml", "format = 1\naccept = ['EU', '0030']\nother-sql = { sqlcode = 0 }\n[[sql]]\n\
        statement = \"UPDATE ORDERS_EU SET STATUS = 'A' WHERE AGE > :D\"\nsqlcode = -942\nmessage = 'ORA-00942: table or view does not exist'\n");
    let (code, out, messages) = p.run(&["run", "--format", "FIXED", "--preprocess", "--sql", "oracle", "--input", "error.toml", "ORDPURGE.cbl"]);
    assert_eq!((code, messages.as_str()), (0, ""), "{out}");
    let lines: Vec<&str> = out.lines().map(str::trim_end).collect();
    assert_eq!(lines, ["ORA-00942: table or view does not exist", "IN UPDATE ORDERS_EU SET STATUS = 'A' WHERE AGE > :D", "ON LINE 0046 OF ORDPURGE.cbl"]);
}

/// Of what Micro Focus defines from 9.0 on for conditional compilation, `__dotnet`, `__jvm` or
/// `__native` (the page of $IF of Visual COBOL and Enterprise Developer 9.0, HRLHLHCOMP0N), a
/// program which runs or is compiled has `__native`, and one translated to Java `__jvm`.
#[test]
fn compiled_for_the_jvm_or_natively() {
    let p = Place::new("targets");
    let lines = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n$IF __native DEFINED\nDISPLAY \"is-native\"\n$END\n\
                 $IF __jvm DEFINED\nDISPLAY \"is-jvm\"\n$END\nSTOP RUN.\n";
    p.write("t.cob", lines);
    let (code, out, _) = p.run(&["run", "--format", "FREE", "--dialect", "MF", "t.cob"]);
    assert_eq!((code, out.as_str()), (0, "is-native\n"));
    let (code, out, _) = p.run(&["java", "--format", "FREE", "--dialect", "MF", "t.cob"]);
    assert_eq!(code, 0);
    // What is not compiled stays as a comment.
    let shown = |out: &str, what: &str| out.contains(&format!("Cobol.outPrintln(\"{what}\")"));
    assert!(shown(&out, "is-jvm") && !shown(&out, "is-native"), "{out}");
}

/// `--encoding` tells the encoding of the source: a literal has the bytes which it has there, and
/// DISPLAY and WRITE give them as they are. Without it the file is read as UTF-8, which it is not,
/// and the literal is refused rather than guessed.
#[test]
fn literals_in_the_encoding_of_the_source() {
    let p = Place::new("encoding");
    // あ日 in Shift_JIS.
    let literal: &[u8] = b"\x82\xa0\x93\xfa";
    let mut source = b"IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    \
        SELECT F ASSIGN TO 'out.txt' ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\n\
        PROCEDURE DIVISION.\n    DISPLAY '"
        .to_vec();
    source.extend_from_slice(literal);
    source.extend_from_slice(b"'.\n    OPEN OUTPUT F.\n    MOVE '");
    source.extend_from_slice(literal);
    source.extend_from_slice(b"' TO R.\n    WRITE R.\n    CLOSE F.\n    STOP RUN.\n");
    std::fs::write(p.0.join("p.cob"), &source).unwrap();
    let run = |arguments: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&p.0).output().unwrap();
    let without_cr = |b: &[u8]| b.iter().copied().filter(|&c| c != b'\r').collect::<Vec<u8>>();
    let out = run(&["run", "--format", "FREE", "--encoding", "Shift_JIS", "p.cob"]);
    assert_eq!((out.status.code(), without_cr(&out.stdout)), (Some(0), [literal, &b"\n"[..]].concat()), "{}", String::from_utf8_lossy(&out.stderr));
    let written = std::fs::read(p.0.join("out.txt")).unwrap();
    assert_eq!(without_cr(&written), [literal, &b"\n"[..]].concat());
    let out = run(&["run", "--format", "FREE", "p.cob"]);
    let messages = String::from_utf8_lossy(&out.stderr);
    // The reader tells each byte at its place, and nothing runs (docs/using/input/README.md, the encoding of the
    // source); the refusal of the literal when it is lowered is not reached any more.
    assert!(out.status.code() != Some(0) && messages.contains("p.cob: error: 12:14: bytes X'82' are no character of UTF-8"), "{messages}");
}

/// The columns of fixed format count bytes of `--encoding`: a katakana of half width has one byte in
/// Shift_JIS and two in EUC, so the same line puts text after it in area B in Shift_JIS and in columns
/// 73 to 80, which are ignored, in EUC.
/// - Micro Focus: FLAGEUC, message 1092, "moves source code" (Visual COBOL 8.0, HRCDRHCDIRCH); a line
///   of variable format has "250 single-byte or 125 double-byte characters" (HRLHLHINTR01U999).
/// - IBM: a column is "a byte position within a print line or within a reference format line"
///   (Enterprise COBOL 6.4 Language Reference, SC27-8713-03, glossary, p. 809).
/// - GnuCOBOL: cobc 3.2 gives the same with -std=default, mf and ibm (measured).
/// - Other dialects keep the columns of Koopa, a katakana of half width one, as their manuals were not
///   found to say (docs/evidence/micro-focus.md, euc-halfwidth-kana-columns).
#[test]
fn fixed_format_columns_count_bytes_of_the_encoding() {
    let p = Place::new("euc-columns");
    // ｱ in Shift_JIS and in EUC-JP.
    let source = |kana: &[u8]| {
        let line = format!("           MOVE '@@@@@@' TO K{}DISPLAY 'A' 'B'\n", " ".repeat(26));
        let at = line.find("@@@@@@").unwrap();
        let line = [line[..at].as_bytes(), &kana.repeat(6), line[at + 6..].as_bytes()].concat();
        let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X(12).\nPROCEDURE DIVISION.");
        [head.as_bytes(), &line, fixed("    DISPLAY 'C'.\n    STOP RUN.").as_bytes()].concat()
    };
    let sjis = source(b"\xb1");
    // 'B' in columns 68 to 70 in Shift_JIS.
    assert_eq!(sjis.split(|&b| b == b'\n').nth(6).unwrap().len(), 70);
    let euc = source(b"\x8e\xb1");
    let run = |bytes: &[u8], encoding: &str, dialect: &str| {
        std::fs::write(p.0.join("p.cob"), bytes).unwrap();
        let (code, out, messages) = p.run(&["run", "--format", "FIXED", "--dialect", dialect, "--encoding", encoding, "p.cob"]);
        assert_eq!(code, 0, "{dialect} {encoding}: {messages}");
        out
    };
    for dialect in ["MF", "IBM", "GC"] {
        assert_eq!(run(&sjis, "Shift_JIS", dialect), "AB\nC\n", "{dialect}");
        assert_eq!(run(&euc, "EUC-JP", dialect), "A\nC\n", "{dialect}");
    }
    // Which dialects count bytes: `columns_count_bytes_by_dialect` of cobaltite-grammars.
}

/// A tab goes to its stop in the columns of the line, which are bytes of `--encoding`: here seven of the
/// bytes before the tab are bytes of multibyte characters beyond their first, so counting each character
/// as one column would stop the tab at 56 counted in characters, column 63 in bytes, and push
/// `DISPLAY 'B'` across column 72 (docs/evidence/micro-focus.md, mf-tab-stops-in-bytes).
/// - Micro Focus: SOURCETABSTOP"8", the default of the command line, pads a tab with spaces to "the next
///   specified tab position" (HRCDRHCDIRCE); the tabs are expanded before the areas are told (Upgrading to
///   Visual COBOL for Visual Studio 10.0, p. 15), and the columns are bytes (FLAGEUC, message 1092,
///   HRCDRHCDIRCH; HRLHLHINTR01U999).
/// - IBM: no page tells how a tab is read; the tab length of the project counts in its columns, "a byte
///   position" (SC27-8713-03, glossary, p. 809).
/// - GnuCOBOL: cobc 3.2 with -std=default, mf and ibm stops a tab at a multiple of 8 counted in bytes of
///   Shift_JIS and UTF-8 (measured).
#[test]
fn tab_stops_count_bytes_of_the_encoding() {
    let p = Place::new("tab-bytes");
    let source = |literal: &[u8]| {
        let line = [&b"           MOVE '"[..], literal, b"' TO K"].concat();
        let line = [line.clone(), vec![b' '; 55 - line.len()], b"\tDISPLAY 'B'\n".to_vec()].concat();
        let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X(14).\nPROCEDURE DIVISION.");
        [head.as_bytes(), &line, fixed("    DISPLAY 'C'.\n    STOP RUN.").as_bytes()].concat()
    };
    // Seven あ in Shift_JIS and in EUC-JP, two bytes each; あああé in UTF-8, eleven bytes for four characters.
    let cases: [(&str, Vec<u8>); 3] =
        [("Shift_JIS", b"\x82\xa0".repeat(7)), ("EUC-JP", b"\xa4\xa2".repeat(7)), ("UTF-8", "\u{3042}\u{3042}\u{3042}\u{e9}".as_bytes().to_vec())];
    for (encoding, literal) in cases {
        let bytes = source(&literal);
        std::fs::write(p.0.join("p.cob"), &bytes).unwrap();
        for dialect in ["MF", "IBM", "GC"] {
            let (code, out, messages) = p.run(&["run", "--format", "FIXED", "--dialect", dialect, "--encoding", encoding, "p.cob"]);
            assert!(code == 0 && out == "B\nC\n", "{dialect} {encoding}: {code} {out} {messages}");
        }
    }
}

/// Pro*COBOL counts the columns of a line in bytes of its encoding (the user's decision of 2026-12-22;
/// docs/evidence/sql.md, procobol-multibyte-columns), and so does Cobaltite (MF HRCDRHCDIRCH, HRLHLHINTR01U999;
/// docs/evidence/micro-focus.md, euc-halfwidth-kana-columns): a katakana of half width in EUC, two bytes, is no longer
/// refused, and `OR X=2` after it is in columns 73 to 80 of EXEC SQL, which are ignored ("columns 73
/// through 80 are ignored", Programmer's Guide 8.0.5, 3-2; area B, GUID-776F3ADD), where it is in area
/// B in Shift_JIS.
#[test]
fn pro_cobol_columns_of_euc_and_shift_jis() {
    let p = Place::new("pro-cobol-euc");
    // NLS_LANG is the set of the source, as Pro*COBOL sends the bytes of the text (T0301, GUID-50BE1BB8).
    let describe = |set: &str, statement: &str| {
        format!("format = 1\nenvironment = {{ NLS_LANG = \"JAPANESE_JAPAN.{set}\" }}\n[[sql]]\nstatement = \"{statement}\"\nsqlcode = 0\n")
    };
    p.write("sjis.toml", &describe("JA16SJIS", "DELETE FROM T WHERE NAME = 'ｱｱｱｱｱｱ' OR X=2"));
    p.write("euc-or.toml", &describe("JA16EUC", "DELETE FROM T WHERE NAME = 'ｱｱｱｱｱｱ' OR X=2"));
    p.write("euc.toml", &describe("JA16EUC", "DELETE FROM T WHERE NAME = 'ｱｱｱｱｱｱ'"));
    let source = |kana: &[u8]| {
        let line = format!("{:<50}'@@@@@@'        OR X=2\n", "           EXEC SQL DELETE FROM T WHERE NAME =");
        let at = line.find("@@@@@@").unwrap();
        let line = [line[..at].as_bytes(), &kana.repeat(6), line[at + 6..].as_bytes()].concat();
        let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\nPROCEDURE DIVISION.");
        [head.as_bytes(), &line, fixed("    END-EXEC.\n    DISPLAY 'D'.\n    STOP RUN.").as_bytes()].concat()
    };
    let sjis = source(b"\xb1");
    // OR X=2 in columns 67 to 72 in Shift_JIS.
    assert_eq!(sjis.split(|&b| b == b'\n').nth(6).unwrap().len(), 72);
    let euc = source(b"\x8e\xb1");
    let run = |bytes: &[u8], encoding: &str, input: &str| {
        std::fs::write(p.0.join("p.cob"), bytes).unwrap();
        p.run(&["run", "--preprocess", "--input", input, "--sql", "oracle", "--encoding", encoding, "p.cob"])
    };
    let (code, out, messages) = run(&sjis, "Shift_JIS", "sjis.toml");
    assert!(code == 0 && out == "D\n", "{code} {out} {messages}");
    let (code, out, messages) = run(&euc, "EUC-JP", "euc.toml");
    assert!(code == 0 && out == "D\n", "{code} {out} {messages}");
    // In EUC the statement is the one without OR X=2.
    let (code, _, messages) = run(&euc, "EUC-JP", "euc-or.toml");
    assert!(code != 0 && messages.contains("no answer"), "{messages}");
}

/// The columns count bytes of `--encoding` in a copybook of COPY and in a member of EXEC SQL INCLUDE as
/// in the program, and in variable format, whose sequence number and indicator are columns 1 to 6 and 7
/// as in fixed format (Micro Focus HRCDRHCDIRCH, HRLHLHINTR01U999, "125 double-byte characters" also in
/// Visual COBOL 11.0, ErOIdWdzdhiEX9h8JCbgXw; IBM SC27-8713-03, p. 809; cobc 3.2
/// with -fformat=variable, measured: three katakana of half width and `*` are a comment line in EUC and
/// not in Shift_JIS). RM, whose manuals were not found to say, keeps the columns of Koopa, so a katakana
/// of half width takes one column in EUC as well (docs/evidence/micro-focus.md, euc-halfwidth-kana-columns).
#[test]
fn byte_columns_in_copybooks_includes_and_variable_format() {
    let p = Place::new("byte-columns");
    // 'B' in columns 68 to 70 in Shift_JIS, past column 72 in EUC.
    let moved = |kana: &[u8]| {
        let line = format!("           MOVE '@@@@@@' TO K{}DISPLAY 'A' 'B'\n", " ".repeat(26));
        let at = line.find("@@@@@@").unwrap();
        [line[..at].as_bytes(), &kana.repeat(6), line[at + 6..].as_bytes()].concat()
    };
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X(12).\nPROCEDURE DIVISION.");
    let tail = fixed("    DISPLAY 'C'.\n    STOP RUN.");
    let run = |program: &[u8], arguments: &[&str]| {
        std::fs::write(p.0.join("p.cob"), program).unwrap();
        let (code, out, messages) = p.run(&[&["run"], arguments, &["p.cob"]].concat());
        assert_eq!(code, 0, "{arguments:?}: {messages}");
        out
    };
    let (sjis, euc): (&[u8], &[u8]) = (b"\xb1", b"\x8e\xb1");
    for (kana, encoding, out) in [(sjis, "Shift_JIS", "AB\nC\n"), (euc, "EUC-JP", "A\nC\n")] {
        std::fs::write(p.0.join("K.cpy"), moved(kana)).unwrap();
        let copy = [head.as_bytes(), fixed("    COPY K.").as_bytes(), tail.as_bytes()].concat();
        assert_eq!(run(&copy, &["--format", "FIXED", "--dialect", "MF", "--preprocess", "-I", ".", "--encoding", encoding]), out, "COPY {encoding}");
        let include = [head.as_bytes(), fixed("    EXEC SQL INCLUDE K END-EXEC.").as_bytes(), tail.as_bytes()].concat();
        let db2 = ["--format", "FIXED", "--dialect", "IBM", "--preprocess", "-I", ".", "--sql", "db2", "--encoding", encoding];
        assert_eq!(run(&include, &db2), out, "EXEC SQL INCLUDE {encoding}");
    }
    // Variable format: `*` in column 7 in EUC, in column 4 in Shift_JIS.
    for (kana, encoding, out) in [(sjis, "Shift_JIS", "X\nC\n"), (euc, "EUC-JP", "C\n")] {
        let line = [&kana.repeat(3)[..], b"*   DISPLAY 'X'.\n"].concat();
        let program = [head.as_bytes(), &line, tail.as_bytes()].concat();
        for dialect in ["MF", "GC"] {
            assert_eq!(run(&program, &["--format", "VARIABLE", "--dialect", dialect, "--encoding", encoding]), out, "{dialect} {encoding}");
        }
    }
    // RM, which has no rules for run, by the layout: BEYOND in columns 57 to 72 as Koopa counts, after
    // sixteen katakana of half width, which are sixteen bytes more in EUC.
    for (kana, encoding) in [(sjis, "Shift_JIS"), (euc, "EUC-JP")] {
        let line = format!("       01 KANA PIC X(32) VALUE '@'.{}01 BEYOND PIC X.\n", " ".repeat(6));
        let at = line.find('@').unwrap();
        let line = [line[..at].as_bytes(), &kana.repeat(16), line[at + 1..].as_bytes()].concat();
        let program = [fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.").as_bytes(), &line].concat();
        std::fs::write(p.0.join("p.cob"), program).unwrap();
        for (dialect, beyond) in [("RM", true), ("MF", encoding == "Shift_JIS")] {
            let (code, layout, messages) = p.run(&["layout", "--format", "FIXED", "--dialect", dialect, "--encoding", encoding, "p.cob"]);
            assert!(code == 0 && layout.contains("KANA") && layout.contains("BEYOND") == beyond, "{dialect} {encoding}: {layout} {messages}");
        }
    }
}

/// A character other than a space across the end of an area of fixed or variable format is refused, as no
/// page found tells in which area the compiler takes it (docs/evidence/README.md, characters-across-the-end-of-an-area):
/// - Micro Focus, searched from Object COBOL 4.1 to Visual COBOL 12.0, says only that the programmer keeps
///   the two halves of a DBCS code together (HRLHLHDBCS01S015; Server Express 4.0 SP2, lhdbcs01.htm) and
///   that area B ends at column 72 counted in bytes (COBCH0570, qfg1742953180060);
/// - Enterprise COBOL lets no DBCS word, literal or comment run onto the next line (SC27-8713-03, pp. 12,
///   48, 58 and 117);
/// - GnuCOBOL: cobc 3.2 with -std=default, mf and ibm (measured) rejects such a line after column 6 or 7
///   ("invalid indicator" at column 7) and keeps the first bytes of a character split after column 72 up to
///   there, in EUC-JP and Shift_JIS as in UTF-8: outside a literal they are a word which is not defined, in a
///   literal which goes on they are compiled (output X'A5' of テ, X'82' of あ in Shift_JIS, before the
///   continuation), bytes which are no character. It compiles such a line when it is a comment line.
/// In a comment line columns 8 to 80 are all comment, so the end of column 72 does not matter there, and
/// a whole line of comment by `*` in column 1 of Micro Focus (GUID-66D06BD6) has no areas at all. An
/// ideographic space across column 72 is blank on both sides, unless a literal is open there (one which
/// the line leaves open, or on a continuation line): fixed format takes the literal up to column 72. A debugging line is program text WITH
/// DEBUGGING MODE and is checked. Where Cobaltite counts columns by its own convention (RM, TANDEM), the
/// refusal rests on that convention; MF, IBM and GC count bytes of UTF-8 too
/// ([`utf8_characters_across_an_area_are_refused`]).
#[test]
fn characters_across_the_end_of_an_area() {
    let p = Place::new("across");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.");
    let tail = fixed("    DISPLAY 'K'.\n    STOP RUN.");
    let source = |line: &[u8]| [head.as_bytes(), line, b"\n", tail.as_bytes()].concat();
    let euc = |text: &str| cobaltite_core::util::encode_with(text, Some("EUC-JP")).unwrap();
    // テ: X'A5C6' in EUC, three bytes and two columns in UTF-8.
    let te: &[u8] = b"\xa5\xc6";
    let at_72 = |text: &str, te: &[u8]| [format!("{text:<71}").as_bytes(), te].concat();
    let run = |line: &[u8], arguments: &[&str]| {
        std::fs::write(p.0.join("p.cob"), source(line)).unwrap();
        p.run(&[&["run"], arguments, &["p.cob"]].concat())
    };
    let refused = |line: &[u8], arguments: &[&str], what: &str| -> String {
        let (code, out, messages) = run(line, arguments);
        assert!(code != 0 && out.is_empty() && messages.contains(what), "{arguments:?}: {code} {out} {messages}");
        messages
    };
    let runs = |line: &[u8], arguments: &[&str]| {
        let (code, out, messages) = run(line, arguments);
        assert_eq!((code, out.as_str()), (0, "K\n"), "{arguments:?}: {messages}");
    };
    for (dialect, evidence) in [("MF", "HRLHLHDBCS01S015"), ("IBM", "SC27-8713-03, pp. 12, 48, 58 and 117"), ("GC", "cobc 3.2 of GnuCOBOL keeps the bytes of the character up to column 72 and drops the others (measured), which leaves bytes that are no character of EUC-JP: outside a literal it rejects them as a word which is not defined, in a literal which goes on it compiles them")] {
        let fixed_euc = ["--format", "FIXED", "--dialect", dialect, "--encoding", "EUC-JP"];
        let messages = refused(&at_72("           DISPLAY 'C'", te), &fixed_euc, "line 4: not supported: U+30C6 in columns 72 to 73, counted in bytes of EUC-JP, across the end of column 72, where an area of the format FIXED ends");
        // GnuCOBOL is evidence for GC alone.
        assert!(messages.contains(evidence) && (dialect == "GC") == messages.contains("cobc"), "{dialect}: {messages}");
        let messages = refused(&[b"     ", te, b"    DISPLAY 'D'."].concat(), &fixed_euc, "U+30C6 in columns 6 to 7, counted in bytes of EUC-JP, across the end of column 6");
        assert!((dialect == "GC") == messages.contains("cobc 3.2 of GnuCOBOL rejects such a line (measured)"), "{dialect}: {messages}");
        refused(&[b"      ", te, b"   DISPLAY 'D'."].concat(), &fixed_euc, "U+30C6 in columns 7 to 8, counted in bytes of EUC-JP, across the end of column 7");
        // A debugging line across 72.
        refused(&at_72("      D    DISPLAY 'C'", te), &fixed_euc, "U+30C6 in columns 72 to 73, counted in bytes of EUC-JP, across the end of column 72");
        runs(&at_72("      * A comment", te), &fixed_euc);
        // An ideographic space across 72, X'A1A1'.
        runs(&at_72("           CONTINUE", b"\xa1\xa1"), &fixed_euc);
        // But not where a literal is open at column 72, which fixed format takes up to there: one which
        // the line leaves open, and on a continuation line.
        refused(&[&at_72("           DISPLAY 'AB", b"\xa1\xa1")[..], b"\n      -    'CD'."].concat(), &fixed_euc, "line 4: not supported: U+3000 in columns 72 to 73");
        refused(&[format!("{:<72}", "           DISPLAY 'AB").as_bytes(), b"\n", &at_72("      -    'CD", b"\xa1\xa1"), b"\n      -    'EF'."].concat(), &fixed_euc, "line 5: not supported: U+3000 in columns 72 to 73");
        // Variable format: the ends of columns 6 and 7.
        let variable_euc = ["--format", "VARIABLE", "--dialect", dialect, "--encoding", "EUC-JP"];
        refused(&[b"     ", te, b"    DISPLAY 'D'."].concat(), &variable_euc, "U+30C6 in columns 6 to 7, counted in bytes of EUC-JP, across the end of column 6, where an area of the format VARIABLE ends");
        refused(&[b"      ", te, b"   DISPLAY 'D'."].concat(), &variable_euc, "U+30C6 in columns 7 to 8, counted in bytes of EUC-JP, across the end of column 7, where an area of the format VARIABLE ends");
    }
    // GC in Shift_JIS: あ (X'82A0') in bytes 72 and 73 of a literal which goes on, which cobc 3.2 compiles with
    // its lead byte X'82' alone (measured); Cobaltite executes no such bytes.
    let messages = refused(&[&at_72("           DISPLAY 'AB", b"\x82\xa0")[..], b"\n      -    'CD'."].concat(), &["--format", "FIXED", "--dialect", "GC", "--encoding", "Shift_JIS"], "line 4: not supported: U+3042 in columns 72 to 73");
    assert!(messages.contains("cobc 3.2 of GnuCOBOL keeps the bytes of the character up to column 72") && messages.contains("in a literal which goes on it compiles them") && !messages.contains("rejects such a line"), "{messages}");
    // A whole line of comment by `*` in column 1 (Micro Focus, GUID-66D06BD6): 理 in columns 6 and 7.
    runs(&euc("*\u{3000}処理"), &["--format", "FIXED", "--dialect", "MF", "--encoding", "EUC-JP"]);
    // RM counts columns by Cobaltite's convention: テ takes two in UTF-8 as well.
    refused(&at_72("           DISPLAY 'C'", "テ".as_bytes()), &["--format", "FIXED", "--dialect", "RM"], "U+30C6 in columns 72 to 73, as Cobaltite counts them by its own convention, two for a character of full width");
}

/// The same in a copybook, whose lines name it, and from a command which does not execute the program: a
/// warning there (docs/evidence/README.md, characters-across-the-end-of-an-area; MF HRLHLHDBCS01S015). TANDEM, whose
/// area of the indicator is column 1, by Cobaltite's convention for the columns, as no page of the
/// NonStop manual gives those of a character of full width.
#[test]
fn characters_across_in_copybooks_and_warnings() {
    let p = Place::new("across-more");
    let te: &[u8] = b"\xa5\xc6";
    std::fs::write(p.0.join("K.cpy"), [format!("{:<71}", "           DISPLAY 'C'").as_bytes(), te, b"\n"].concat()).unwrap();
    let program = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    COPY K.\n    STOP RUN.");
    p.write("p.cob", &program);
    let arguments = ["--format", "FIXED", "--dialect", "MF", "--preprocess", "-I", ".", "--encoding", "EUC-JP", "p.cob"];
    let what = "K.cpy: line 1: not supported: U+30C6 in columns 72 to 73, counted in bytes of EUC-JP";
    let (code, out, messages) = p.run(&[&["run"], &arguments[..]].concat());
    assert!(code != 0 && out.is_empty() && messages.contains(what), "{code} {out} {messages}");
    let (_, out, messages) = p.run(&[&["check"], &arguments[..]].concat());
    let all = format!("{out}{messages}");
    assert!(all.contains(what), "{all}");
    p.write("t.cob", "テ     IDENTIFICATION DIVISION.\n");
    let (_, out, messages) = p.run(&["check", "--format", "TANDEM", "--dialect", "TANDEM", "t.cob"]);
    let all = format!("{out}{messages}");
    assert!(all.contains("line 1: not supported: U+30C6 in columns 1 to 2, as Cobaltite counts them by its own convention, two for a character of full width, across the end of column 1, where an area of the format TANDEM ends"), "{all}");
}

/// Pro*COBOL refuses a character across the end of an area in a block of EXEC SQL in FIXED with its own
/// message (Coding Areas, GUID-776F3ADD; oracle.rs), and only that one is given: the precompiler comments
/// such lines out before the compiler reads them.
#[test]
fn pro_cobol_refuses_a_character_across_an_area_once() {
    let p = Place::new("pro-cobol-across");
    p.write("in.toml", "format = 1\n");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\nPROCEDURE DIVISION.");
    // テ in Shift_JIS, X'8365', in columns 72 and 73.
    let line = [format!("{:<71}", "           EXEC SQL DELETE FROM T").as_bytes(), b"\x83\x65", b"\n"].concat();
    std::fs::write(p.0.join("p.cob"), [head.as_bytes(), &line, fixed("    END-EXEC.\n    STOP RUN.").as_bytes()].concat()).unwrap();
    let (code, _, messages) = p.run(&["run", "--preprocess", "--input", "in.toml", "--sql", "oracle", "--encoding", "Shift_JIS", "p.cob"]);
    assert!(code != 0 && messages.contains("in columns 72 to 73 counted in bytes of Shift_JIS, across the end of an area"), "{messages}");
    assert!(!messages.contains("where an area of the format FIXED ends"), "{messages}");
    // `check`, which executes nothing, gives the message of Pro*COBOL as well, and only that.
    let (_, out, messages) = p.run(&["check", "--preprocess", "--sql", "oracle", "--encoding", "Shift_JIS", "p.cob"]);
    let all = format!("{out}{messages}");
    assert!(all.contains("in columns 72 to 73 counted in bytes of Shift_JIS, across the end of an area"), "{all}");
    assert!(!all.contains("where an area of the format FIXED ends"), "{all}");
}

/// Comment lines of a block of EXEC SQL are comment after column 7, "COBOL comment lines start with an
/// asterisk (*) in the indicator area" (Comments, GUID-EA15DD4C; 19c, 2.2.6, 2-10): テ across columns 11/12
/// or 72/73 and a tab after column 7 change nothing there, and the program runs. Pro*COBOL checks area A in a
/// block only for where EXEC begins (PCB-00403, Error Messages 9.2, A96525-01, p. 43-19). `/` in column 7 is
/// not such a line (the page names only the asterisk), and a tab in SQL text goes to its stop (LOBDEMO1.PCO, GUID-F7E1C804).
#[test]
fn pro_cobol_comment_lines_of_a_block_are_read() {
    let p = Place::new("pro-cobol-comments");
    p.write("in.toml", "format = 1\n[[sql]]\nstatement = 'DELETE FROM T WHERE ID = 1'\nsqlcode = 0\n");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\nPROCEDURE DIVISION.");
    // テ in Shift_JIS, X'8365'.
    let te: &[u8] = b"\x83\x65";
    let block = |comment: &[u8]| -> Vec<u8> {
        [head.as_bytes(), b"           EXEC SQL DELETE FROM T\n", comment, b"           WHERE ID = 1\n", fixed("    END-EXEC.\n    DISPLAY 'C'.\n    STOP RUN.").as_bytes()].concat()
    };
    let at_11 = [b"      *   ".as_slice(), te, b" COMMENT\n"].concat();
    let at_72 = [format!("{:<71}", "      * COMMENT").as_bytes(), te, b"\n"].concat();
    // A tab in column 10, which moves the text after it (to column 17 with SOURCETABSTOP"8" of MF).
    let tab = b"      *  \tCOMMENT AFTER A TAB\n".to_vec();
    // テ across 72/73 in a comment of SQL: after `--`, and on a line inside `/* ... */` opened on the line
    // before (GUID-EA15DD4C; "columns 73 through 80 are ignored", 8.0.5, 3-2). The check of the columns for the
    // compiler leaves lines of a block to the one of Pro*COBOL, which comments them out (docs/using/input/procobol-options.md,
    // procobol-block-area-ends).
    let dashes = [format!("{:<71}", "               -- COMMENT").as_bytes(), te, b"\n"].concat();
    let open = [b"               /* START\n".as_slice(), format!("{:<71}", "                  GOES ON").as_bytes(), te, b"\n                  END */\n"].concat();
    for (what, comment) in [("11/12", at_11), ("72/73", at_72), ("tab", tab), ("--", dashes), ("/* */", open)] {
        std::fs::write(p.0.join("p.cob"), block(&comment)).unwrap();
        // MF names the rules of its run which are assumed, and nothing else.
        let mf = "What the program does may depend on rules which are only assumed: run.byte-order, run.display-comp-5, run.display-numbers, run.files.assigned-name, run.files.status, run.pointers, run.program-names\n";
        for (dialect, expected) in [(&[][..], ""), (&["--dialect", "MF"][..], mf)] {
            let (code, out, messages) = p.run(&[&["run", "--preprocess", "--input", "in.toml", "--sql", "oracle", "--encoding", "Shift_JIS"], dialect, &["p.cob"]].concat());
            assert_eq!((code, out.as_str(), messages.as_str()), (0, "C\n", expected), "{what} {dialect:?}");
        }
    }
    // テ across 72/73 after a comment of SQL which the line closed, or in a literal: refused, by Pro*COBOL's message.
    let across = "in columns 72 to 73 counted in bytes of Shift_JIS, across the end of an area";
    for text in ["               /* A */ AND B = 1 ", "               AND B = '-- ", "      / COMMENT"] {
        std::fs::write(p.0.join("p.cob"), block(&[format!("{text:<71}").as_bytes(), te, b"\n"].concat())).unwrap();
        let (code, _, messages) = p.run(&["run", "--preprocess", "--input", "in.toml", "--sql", "oracle", "--encoding", "Shift_JIS", "p.cob"]);
        assert!(code != 0 && messages.contains(across) && !messages.contains("where an area of the format FIXED ends"), "{text}: {code} {messages}");
    }
    // A tab in the SQL text of the block: in column 12, and in column 16, where it is one space.
    p.write("tab.toml", "format = 1\n[[sql]]\nstatement = 'DELETE FROM T WHERE 1 = 1 AND ID = 1'\nsqlcode = 0\n");
    for line in ["           \tWHERE 1 = 1 AND\n           ID = 1\n", "           WHERE\t1 = 1 AND\n           ID = 1\n"] {
        let text = String::from_utf8(block(line.as_bytes())).unwrap();
        p.write("p.cob", &text.replace("           WHERE ID = 1\n", ""));
        for dialect in [&[][..], &["--dialect", "MF"][..]] {
            let (code, out, messages) = p.run(&[&["run", "--preprocess", "--input", "tab.toml", "--sql", "oracle"], dialect, &["p.cob"]].concat());
            assert!(code == 0 && out == "C\n", "{dialect:?}: {code} {out} {messages}");
        }
    }
}

/// Whether the reader told X'FF', no character of `encoding`, as in a comment: a warning, which does not
/// keep the program from running (docs/using/input/README.md, the encoding of the source).
fn told_in_comment(messages: &str, encoding: &str) -> bool {
    messages.contains(&format!("bytes X'FF' are no character of {encoding}")) && messages.contains("; in a comment, which does not change what runs")
}

/// Where the columns are bytes (MF HRCDRHCDIRCH, IBM SC27-8713-03, p. 809, GnuCOBOL measured), a character
/// whose bytes are not known makes the area of the text after it unknown, and is refused before the
/// end of column 72: one of JIS X 0212 in EUC-JP (three bytes, which encoding_rs decodes and never
/// encodes) and U+FFFD for bytes which are no character. In a comment line, after column 72, and last on
/// a short line, where no text follows whose area it could change, it is taken.
#[test]
fn characters_of_unknown_bytes_in_the_areas() {
    let p = Place::new("unknown-bytes");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.");
    let tail = fixed("    DISPLAY 'K'.\n    STOP RUN.");
    let run = |line: &[u8], dialect: &str| {
        std::fs::write(p.0.join("p.cob"), [head.as_bytes(), line, b"\n", tail.as_bytes()].concat()).unwrap();
        p.run(&["run", "--format", "FIXED", "--dialect", dialect, "--encoding", "EUC-JP", "p.cob"])
    };
    let comment = "           DISPLAY 'A'. *> ";
    for bytes in [&b"\x8f\xb0\xa1"[..], b"\xff"] {
        let c = cobaltite_core::util::decode_bytes_with(bytes, Some("EUC-JP")).chars().next().unwrap();
        assert_eq!(cobaltite_core::util::encoded_length(c, Some("EUC-JP")), None, "{c}");
        for dialect in ["MF", "IBM", "GC"] {
            let (code, out, messages) = run(&[comment.as_bytes(), bytes, b" X"].concat(), dialect);
            let what = format!("line 4: not supported: U+{:04X} in column {} of a line in the format FIXED", c as u32, comment.len() + 1);
            assert!(code != 0 && out.is_empty() && messages.contains(&what), "{dialect}: {code} {out} {messages}");
            let taken = [
                [b"      * ", bytes].concat(),
                [format!("{:<72}", "           DISPLAY 'A'.").as_bytes(), bytes].concat(),
                [comment.as_bytes(), bytes, b"  "].concat(),
            ];
            for line in taken {
                let (code, out, messages) = run(&line, dialect);
                assert!(code == 0 && out.ends_with("K\n") && (bytes != b"\xff" || told_in_comment(&messages, "EUC-JP")), "{dialect}: {code} {out} {messages}");
            }
            // At the edge of the bound: from column 69 it ends by column 72 even with four bytes, from 70 it may not.
            let edge = |column: usize| [format!("{:<width$}", "           DISPLAY 'A'. *>", width = column - 1).as_bytes(), bytes].concat();
            let (code, out, messages) = run(&edge(69), dialect);
            assert!(code == 0 && out == "A\nK\n" && (bytes != b"\xff" || told_in_comment(&messages, "EUC-JP")), "{dialect}: {code} {out} {messages}");
            let (code, out, messages) = run(&edge(70), dialect);
            let what = format!("line 4: not supported: U+{:04X} in column 70", c as u32);
            assert!(code != 0 && out.is_empty() && messages.contains(&what), "{dialect}: {code} {out} {messages}");
        }
    }
}

/// With a source in UTF-8 the columns of MF, IBM and GC are its bytes, not characters and not the widths
/// of Koopa (docs/evidence/README.md, utf8-source-columns):
/// - Micro Focus, on indirect evidence: "256 bytes of source when represented in UTF8 encoding" in free
///   format (Visual COBOL 12.0, qEqyn_rdUHZxTI1S~ofKyA; HRLHLHINTR01U008 from 3.0), and a column is a
///   character position, the storage of one character of USAGE DISPLAY (glossary, UlZubuEfG3a7MzmmzMWEYg);
/// - IBM: a column is "a byte position" (COBOL for Linux on x86 1.2, SC28-3117-01, p. 648), whose source
///   may be in UTF-8 (SC28-3118-01, pp. 201 and 205); Enterprise COBOL for z/OS reads only EBCDIC
///   sources (SC27-8714-03, p. 353);
/// - GnuCOBOL: cobc 3.2 with -std=default, mf and ibm, measured: `'B'` in characters 68 to 70 after six é
///   is in bytes 74 to 76 and not displayed, and after eight あ, which Koopa counts two columns each, in
///   bytes 76 to 78.
#[test]
fn utf8_columns_count_bytes() {
    let p = Place::new("utf8-bytes");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.");
    let tail = fixed("    DISPLAY 'K'.\n    STOP RUN.");
    // A DISPLAY of `literal` and of 'B' from character `at` on.
    let b_at = |literal: &str, at: usize| {
        let start = format!("           DISPLAY '{literal}'");
        format!("{start}{}'B'", " ".repeat(at - 1 - start.chars().count()))
    };
    assert_eq!(b_at("éééééé", 68).len(), 76);
    assert_eq!(b_at("ああああああああ", 60).len(), 78);
    for dialect in ["MF", "IBM", "GC"] {
        let run = |line: &str| {
            p.write("p.cob", &format!("{head}{line}\n{tail}"));
            let (code, out, messages) = p.run(&["run", "--format", "FIXED", "--dialect", dialect, "p.cob"]);
            assert_eq!(code, 0, "{dialect} {line}: {messages}");
            out
        };
        assert_eq!(run(&b_at("éééééé", 68)), "éééééé\nK\n", "{dialect}");
        assert_eq!(run(&b_at("eeeeee", 68)), "eeeeeeB\nK\n", "{dialect}");
        assert_eq!(run(&b_at("ああああああああ", 60)), "ああああああああ\nK\n", "{dialect}");
        // The same with --encoding UTF-8 given.
        p.write("p.cob", &format!("{head}{}\n{tail}", b_at("éééééé", 68)));
        let (code, out, _) = p.run(&["run", "--format", "FIXED", "--dialect", dialect, "--encoding", "utf-8", "p.cob"]);
        assert_eq!((code, out.as_str()), (0, "éééééé\nK\n"), "{dialect}");
    }
    // RM, which has no rules for run, keeps the columns of Koopa, by the layout: BEYOND in columns 57 to
    // 72 after sixteen é of one column each, sixteen bytes more in UTF-8, which put it after column 72.
    let line = format!("       01 ACC1 PIC X(32) VALUE '{}'.{}01 BEYOND PIC X.", "é".repeat(16), " ".repeat(6));
    assert_eq!((line.chars().count(), line.len()), (72, 88));
    p.write("p.cob", &format!("{}{line}\n", fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.")));
    for (dialect, beyond) in [("RM", true), ("MF", false), ("GC", false)] {
        let (code, layout, messages) = p.run(&["layout", "--format", "FIXED", "--dialect", dialect, "p.cob"]);
        assert!(code == 0 && layout.contains("ACC1") && layout.contains("BEYOND") == beyond, "{dialect}: {layout} {messages}");
    }
}

/// A character of UTF-8 whose bytes cross the end of an area is refused in MF, IBM and GC, as one of
/// Shift_JIS or EUC is ([`characters_across_the_end_of_an_area`]; docs/evidence/README.md, utf8-source-columns):
/// - Micro Focus says only that the programmer keeps the two halves of a DBCS code together
///   (HRLHLHDBCS01S015), nothing of a split sequence of UTF-8;
/// - IBM COBOL for Linux on x86 lets no word or literal with a multibyte character run onto the next line
///   (SC28-3117-01, pp. 12 and 48);
/// - cobc 3.2 (measured): "invalid indicator at column 7" for é in bytes 6 and 7 or 7 and 8, and after
///   column 72 it keeps the first byte of é, X'C3', in the literal, which is no character: Cobaltite
///   executes no such bytes.
/// In a comment line it is taken; a debugging line, a continued literal, variable format, a copybook and
/// `check`, which executes nothing and warns, are as for Shift_JIS. Bytes which are no character of UTF-8
/// are refused before the end of column 72, as there.
#[test]
fn utf8_characters_across_an_area_are_refused() {
    let p = Place::new("utf8-across");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.");
    let tail = fixed("    DISPLAY 'K'.\n    STOP RUN.");
    let at_72 = |text: &str, c: &str| format!("{text:<71}{c}");
    let run = |line: &[u8], arguments: &[&str]| {
        std::fs::write(p.0.join("p.cob"), [head.as_bytes(), line, b"\n", tail.as_bytes()].concat()).unwrap();
        p.run(&[&["run"], arguments, &["p.cob"]].concat())
    };
    let refused = |line: &str, arguments: &[&str], what: &str| -> String {
        let (code, out, messages) = run(line.as_bytes(), arguments);
        assert!(code != 0 && out.is_empty() && messages.contains(what), "{arguments:?} {line:?}: {code} {out} {messages}");
        messages
    };
    let runs = |line: &[u8], arguments: &[&str]| {
        let (code, out, messages) = run(line, arguments);
        assert_eq!((code, out.as_str()), (0, "K\n"), "{arguments:?}: {messages}");
    };
    let evidence = [
        ("MF", "HRLHLHDBCS01S015; Server Express 4.0 SP2, lhdbcs01.htm), nothing of a split sequence of UTF-8"),
        ("IBM", "SC28-3117-01, pp. 12 and 48"),
        ("GC", "cobc 3.2 of GnuCOBOL keeps the bytes of the character up to column 72"),
    ];
    for (dialect, at_72_evidence) in evidence {
        let fixed = ["--format", "FIXED", "--dialect", dialect];
        let messages = refused(&at_72("           DISPLAY 'C'", "é"), &fixed, "line 4: not supported: U+00E9 in columns 72 to 73, counted in bytes of UTF-8, across the end of column 72, where an area of the format FIXED ends");
        assert!(messages.contains(at_72_evidence), "{dialect}: {messages}");
        let messages = refused("12345é    DISPLAY 'D'.", &fixed, "U+00E9 in columns 6 to 7, counted in bytes of UTF-8, across the end of column 6");
        assert!((dialect == "GC") == messages.contains("cobc 3.2 of GnuCOBOL rejects such a line"), "{dialect}: {messages}");
        refused("123456é   DISPLAY 'D'.", &fixed, "U+00E9 in columns 7 to 8, counted in bytes of UTF-8, across the end of column 7");
        // あ in bytes 6 to 8, across both.
        refused("12345あ   DISPLAY 'D'.", &fixed, "U+3042 in columns 6 to 8, counted in bytes of UTF-8, across the end of column 6");
        // A debugging line, and a literal which goes on in a continuation line.
        refused(&at_72("      D    DISPLAY 'C'", "é"), &fixed, "U+00E9 in columns 72 to 73, counted in bytes of UTF-8");
        refused(&format!("{}\n      -    'CD'.", at_72("           DISPLAY 'AB", "é")), &fixed, "line 4: not supported: U+00E9 in columns 72 to 73");
        // Fits by bytes: é in bytes 70 and 71, and the literal goes on, which IBM does not let a literal
        // with a multibyte character do (SC28-3117-01, p. 48; ibm_literals_with_multibyte_characters_are_not_continued).
        let (code, out, messages) = run(format!("{:<69}é\n      -    'CD'.", "           DISPLAY 'AB").as_bytes(), &fixed);
        match dialect {
            "IBM" => assert!(code != 0 && out.is_empty() && messages.contains("SC28-3117-01, p. 48"), "{dialect}: {code} {out} {messages}"),
            _ => assert!(code == 0 && out.starts_with("AB ") && out.contains('é') && out.ends_with("CD\nK\n"), "{dialect}: {code} {out} {messages}"),
        }
        // A comment line, whose columns 8 to 80 are all comment.
        runs(at_72("      * A comment", "é").as_bytes(), &fixed);
        // Variable format: the ends of columns 6 and 7.
        let variable = ["--format", "VARIABLE", "--dialect", dialect];
        refused("12345é    DISPLAY 'D'.", &variable, "U+00E9 in columns 6 to 7, counted in bytes of UTF-8, across the end of column 6, where an area of the format VARIABLE ends");
        refused("123456é   DISPLAY 'D'.", &variable, "U+00E9 in columns 7 to 8, counted in bytes of UTF-8, across the end of column 7, where an area of the format VARIABLE ends");
        // X'FF', no character of UTF-8: refused in program text, taken in a comment line.
        let (code, out, messages) = run(b"           DISPLAY 'A'. *> \xff X", &fixed);
        assert!(code != 0 && out.is_empty() && messages.contains("line 4: not supported: U+FFFD in column 28 of a line in the format FIXED, bytes which are no character of UTF-8"), "{dialect}: {code} {out} {messages}");
        let (code, out, messages) = run(b"      * \xff X", &fixed);
        assert!(code == 0 && out == "K\n" && told_in_comment(&messages, "UTF-8"), "{dialect}: {code} {out} {messages}");
    }
    // In a copybook, whose lines name it, and from `check`, which warns.
    p.write("K.cpy", &format!("{}\n", at_72("           DISPLAY 'C'", "é")));
    p.write("p.cob", &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    COPY K.\n    STOP RUN."));
    let arguments = ["--format", "FIXED", "--dialect", "MF", "--preprocess", "-I", ".", "p.cob"];
    let what = "K.cpy: line 1: not supported: U+00E9 in columns 72 to 73, counted in bytes of UTF-8";
    let (code, out, messages) = p.run(&[&["run"], &arguments[..]].concat());
    assert!(code != 0 && out.is_empty() && messages.contains(what), "{code} {out} {messages}");
    let (_, out, messages) = p.run(&[&["check"], &arguments[..]].concat());
    let all = format!("{out}{messages}");
    assert!(all.contains(what), "{all}");
}

/// Pro*COBOL from 11.1 on refuses a character of UTF-8 which is not ASCII on any line it reads
/// (Programmer's Guide 11.1, B28428-03, 4-30; 26, GUID-E8EED541), whatever its columns, and only its
/// message is given for such a line, also where the bytes of the character cross column 72 of the host
/// dialect (docs/evidence/README.md, utf8-source-columns). Its message names the file, as those of the areas do.
#[test]
fn pro_cobol_utf8_non_ascii_still_refused_once() {
    let p = Place::new("pro-cobol-utf8");
    p.write("in.toml", "format = 1\n");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\nPROCEDURE DIVISION.");
    let unicode = "not supported: a character which is not ASCII in a source of Pro*COBOL read as UTF-8, also in a comment";
    let across = "where an area of the format FIXED ends";
    p.write("p.cob", &format!("{head}{:<71}é\n{}", "           DISPLAY 'C'", fixed("    STOP RUN.")));
    for dialect in ["MF", "IBM", "GC"] {
        let (code, _, messages) = p.run(&["run", "--preprocess", "--input", "in.toml", "--sql", "oracle", "--dialect", dialect, "p.cob"]);
        assert!(code != 0 && messages.matches(unicode).count() == 1 && messages.contains(&format!("p.cob: line 7: {unicode}")) && !messages.contains(across), "{dialect}: {messages}");
        let (_, out, messages) = p.run(&["check", "--preprocess", "--sql", "oracle", "--dialect", dialect, "p.cob"]);
        let all = format!("{out}{messages}");
        assert!(all.matches(unicode).count() == 1 && !all.contains(across), "{dialect}: {all}");
    }
}

/// A source in UTF-16 in fixed or variable format is refused where the columns are bytes (MF HRCDRHCDIRCH,
/// HRLHLHINTR01U999; IBM SC27-8713-03, p. 809): no manual tells what a column is there, where each
/// character has two or four bytes, and SOURCE-ENCODING"UTF16" of Micro Focus (GUID-8D8BB85B) says
/// nothing of columns; the only measure of a Unicode source line of Micro Focus is 256 bytes of UTF-8 in
/// free format (Visual COBOL 12.0, qEqyn_rdUHZxTI1S~ofKyA). Free format has no columns and runs; RM keeps the columns of Koopa.
#[test]
fn fixed_format_in_utf_16() {
    let p = Place::new("utf-16");
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 ITEM PIC X.\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n    STOP RUN.";
    let run = |text: &str, arguments: &[&str]| {
        let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        std::fs::write(p.0.join("p.cob"), bytes).unwrap();
        p.run(&[arguments, &["--encoding", "UTF-16LE", "p.cob"]].concat())
    };
    for dialect in ["MF", "IBM", "GC"] {
        for format in ["FIXED", "VARIABLE"] {
            let (code, out, messages) = run(&fixed(program), &["run", "--format", format, "--dialect", dialect]);
            let what = format!("line 1: not supported: the format {format} in a source in UTF-16LE");
            assert!(code != 0 && out.is_empty() && messages.contains(&what), "{dialect} {format}: {code} {out} {messages}");
        }
        let (code, out, messages) = run(program, &["run", "--format", "FREE", "--dialect", dialect]);
        assert_eq!((code, out.as_str()), (0, "A\n"), "{dialect}: {messages}");
    }
    // RM, which has no rules for run, by the layout.
    let (code, layout, messages) = run(&fixed(program), &["layout", "--format", "FIXED", "--dialect", "RM"]);
    assert!(code == 0 && layout.contains("ITEM"), "RM: {layout} {messages}");
}

/// An END-EXEC past column 72 of a fixed-format line: the remark names the ways out, and they work:
/// `format` of a project, and SOURCEFORMAT of Micro Focus in the `directives` of a project and on
/// the command line (HRCDRHCDIR63). `--format` may not say another format than these directives.
#[test]
fn end_exec_past_column_72_and_the_format_of_a_project() {
    let p = Place::new("cut-72");
    let cut = format!("{:<70}END-EXEC", "           EXEC SQL DELETE FROM CUSTOMER WHERE ID = 1");
    p.write(
        "cut.cbl",
        &format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CUT.\n       PROCEDURE DIVISION.\n{cut}\n           STOP RUN.\n"),
    );
    let (code, _, messages) = p.run(&["ir", "cut.cbl"]);
    assert_ne!(code, 0, "{messages}");
    assert!(messages.contains("line 4: END-EXEC goes on past column 72"), "{messages}");
    assert!(messages.contains("format = \"variable\" in [source] of a cobaltite.toml"), "{messages}");
    assert!(messages.contains("--directives, directives in [source] of a cobaltite.toml, or cobol.dir."), "{messages}");

    let read = |arguments: &[&str]| {
        let (code, out, messages) = p.run(arguments);
        assert_eq!(code, 0, "{messages}");
        assert!(out.contains("sql DELETE FROM CUSTOMER WHERE ID = 1"), "{out}");
        assert!(!messages.contains("column 72"), "{messages}");
    };
    read(&["ir", "--dialect", "MF", "--directives", "SOURCEFORMAT\"VARIABLE\"", "cut.cbl"]);
    read(&["ir", "--format", "VARIABLE", "--dialect", "MF", "--directives", "SOURCEFORMAT\"VARIABLE\"", "cut.cbl"]);
    let (code, _, messages) = p.run(&["ir", "--format", "FREE", "--dialect", "MF", "--directives", "SOURCEFORMAT\"VARIABLE\"", "cut.cbl"]);
    assert!(code != 0 && messages.contains("--format FREE and SOURCEFORMAT\"VARIABLE\" of the directives from outside the source disagree."), "{messages}");

    p.write("cobaltite.toml", "[source]\nformat = \"variable\"\n");
    read(&["ir", "--project", ".", "cut.cbl"]);
    p.write("cobaltite.toml", "[source]\ndialect = \"mf\"\ndirectives = ['SOURCEFORMAT\"VARIABLE\"']\n");
    read(&["ir", "--project", ".", "cut.cbl"]);
}

/// The lines of a member of EXEC SQL INCLUDE are lines of Pro*COBOL: "each EXEC SQL INCLUDE statement is
/// replaced by a copy of the file named in the statement" (Programmer's Guide 26, 2.3.3, GUID-807D6563;
/// 10.2, 2-15), and FORMAT and IRECLEN "cannot be entered inline", so they hold for the whole input
/// (GUID-B054DAC4, GUID-251BA944). A refusal names the member. A copybook of COPY is the compiler's,
/// also in a member: "Copy statements are not parsed by Pro*COBOL" (GUID-0499C071; 10.2, 2-10).
#[test]
fn pro_cobol_line_rules_in_include_members() {
    let p = Place::new("pro-cobol-members");
    p.write("in.toml", "format = 1\n");
    let program = |middle: &str| {
        let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\nPROCEDURE DIVISION.");
        p.write("p.cob", &format!("{head}{middle}{}", fixed("    DISPLAY 'C'.\n    STOP RUN.")));
    };
    let run = |more: &[&str]| p.run(&[&["run", "--preprocess", "-I", ".", "--input", "in.toml", "--sql", "oracle"], more, &["p.cob"]].concat());
    // A sequence number in columns 73 to 80, which the compiler leaves out, beyond IRECLEN=72.
    let numbered = format!("{:<72}00000010\n", "           DISPLAY 'M'.");
    let short = ["--precompiler-option", "IRECLEN=72"];
    let beyond = "line 2: not supported: text in column 80 of a line of Pro*COBOL, beyond IRECLEN=72";
    let refused = |more: &[&str], text: &str| {
        let (code, out, messages) = run(more);
        assert!(code != 0 && out.is_empty() && messages.contains(text), "{text}: {code} {out} {messages}");
    };

    // In a member: refused with its name; in a copybook of COPY: taken.
    p.write("M.cob", &format!("      * A MEMBER\n{numbered}"));
    program(&fixed("    EXEC SQL INCLUDE M END-EXEC."));
    assert_eq!(run(&[]), (0, "M\nC\n".into(), String::new()));
    refused(&short, &format!("M.cob: {beyond}"));
    p.write("C.cpy", &format!("      * A COPYBOOK\n{numbered}"));
    program(&fixed("    COPY C."));
    assert_eq!(run(&short), (0, "M\nC\n".into(), String::new()));
    // A copybook of COPY in a member is the compiler's as well.
    p.write("M.cob", "      * A MEMBER\n           COPY C.\n");
    program(&fixed("    EXEC SQL INCLUDE M END-EXEC."));
    assert_eq!(run(&short), (0, "M\nC\n".into(), String::new()));
    // A member of a member is read as well, and named.
    p.write("M.cob", "      * A MEMBER\n           EXEC SQL INCLUDE N END-EXEC.\n");
    p.write("N.cob", &format!("      * A MEMBER OF A MEMBER\n{numbered}"));
    assert_eq!(run(&[]), (0, "M\nC\n".into(), String::new()));
    refused(&short, &format!("N.cob: {beyond}"));
    // Lines of the program and of a member which have the same problem are told once, with the number
    // of the others.
    program(&format!("{}{:<72}00000020\n", fixed("    EXEC SQL INCLUDE N END-EXEC."), "           DISPLAY 'P'."));
    let (code, _, messages) = run(&short);
    assert!(code != 0 && messages.matches("beyond IRECLEN=72").count() == 1 && messages.contains("N.cob: line 2") && messages.contains("(and 1 more line)"), "{messages}");
    // The same member included twice is checked both times: two copies of the file (GUID-807D6563).
    program(&fixed("    EXEC SQL INCLUDE N END-EXEC.\n    EXEC SQL INCLUDE N END-EXEC."));
    assert_eq!(run(&[]), (0, "M\nM\nC\n".into(), String::new()));
    let (code, _, messages) = run(&short);
    assert!(code != 0 && messages.matches("beyond IRECLEN=72").count() == 1 && messages.contains("N.cob: line 2") && messages.contains("(and 1 more line)"), "{messages}");

    // The format of FORMAT=ANSI: a member which changes it with $SET of Micro Focus.
    p.write("M.cob", "      * A MEMBER\n      $SET SOURCEFORMAT\"FREE\"\nDISPLAY 'M'.\n      $SET SOURCEFORMAT\"FIXED\"\n");
    program(&fixed("    EXEC SQL INCLUDE M END-EXEC."));
    refused(&["--dialect", "MF"], "M.cob: line 3: not supported: a line of Pro*COBOL in the format FREE with FORMAT=ANSI");
    // FORMAT=TERMINAL is refused for the whole input, members and all (GUID-776F3ADD).
    refused(&["--precompiler-option", "FORMAT=TERMINAL"], "not supported: FORMAT=TERMINAL of Pro*COBOL");

    // A character across the end of an area in a block of EXEC SQL of a member: テ in Shift_JIS, X'8365',
    // in columns 72 and 73 (Coding Areas, GUID-776F3ADD; 10.2, 2-8).
    let across = [format!("{:<71}", "           EXEC SQL DELETE FROM T").as_bytes(), b"\x83\x65\n", b"           END-EXEC.\n"].concat();
    std::fs::write(p.0.join("M.cob"), [&b"      * A MEMBER\n"[..], &across].concat()).unwrap();
    refused(&["--encoding", "Shift_JIS"], "M.cob: line 2: not supported: a character of more than one byte in a line of EXEC SQL of Pro*COBOL in columns 72 to 73 counted in bytes of Shift_JIS, across the end of an area");

    // A member which is not there.
    std::fs::remove_file(p.0.join("M.cob")).unwrap();
    let (code, out, messages) = run(&[]);
    assert!(code != 0 && out.is_empty() && messages.contains("Missing SQL include file M"), "{code} {out} {messages}");
}

/// EXEC SQL in a copybook of COBOL COPY is never read by Pro*COBOL, so a program with it is not run:
/// "Copy statements are not parsed by Pro*COBOL. Therefore, files included with the COPY command should
/// not contain ... embedded SQL statements. Instead, use the INCLUDE precompiler statement" (Programmer's
/// Guide 26, 2.2.8, GUID-0499C071; 10.2, 2-10; 8.1.6, 2-14 "not supported"; 8.0.5, 2-12 "only INCLUDEd
/// files are precompiled"). That holds for EXEC SQL INCLUDE, for any other EXEC SQL, and for a copybook of
/// COPY in a member of EXEC SQL INCLUDE (GUID-807D6563); the refusal names the copybook and its line.
#[test]
fn pro_cobol_exec_sql_in_a_copybook_of_copy() {
    let p = Place::new("pro-cobol-exec-in-copy");
    p.write("in.toml", "format = 1\nother-sql = { sqlcode = 0 }\n");
    let program = |middle: &str| {
        let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\nPROCEDURE DIVISION.");
        p.write("p.cob", &format!("{head}{middle}{}", fixed("    DISPLAY 'C'.\n    STOP RUN.")));
    };
    let run = |more: &[&str]| p.run(&[&["run", "--preprocess", "-I", ".", "--input", "in.toml"], more, &["p.cob"]].concat());
    let oracle = ["--sql", "oracle"];
    let refused = |text: &str| {
        let (code, out, messages) = run(&oracle);
        assert!(code != 0 && out.is_empty() && messages.contains(text), "{text}: {code} {out} {messages}");
    };
    let not_read = "not supported: EXEC SQL in a copybook of COPY, which Pro*COBOL does not read";
    p.write("M.cob", "      * A MEMBER\n           DISPLAY 'M'.\n");

    // EXEC SQL INCLUDE in a copybook of COPY.
    p.write("C.cpy", "      * A COPYBOOK\n           EXEC SQL INCLUDE M END-EXEC.\n");
    program(&fixed("    COPY C."));
    refused(&format!("C.cpy: line 2: {not_read}"));
    // Another EXEC SQL, with EXEC and SQL on two lines: the line where the block starts.
    p.write("C.cpy", "      * A COPYBOOK\n           DISPLAY 'K'.\n           EXEC\n           SQL COMMIT END-EXEC.\n");
    refused(&format!("C.cpy: line 4: {not_read}"));
    // EXEC ORACLE is the precompiler's too.
    p.write("C.cpy", "           EXEC ORACLE OPTION (MAXLITERAL=100) END-EXEC.\n");
    refused(&format!("C.cpy: line 1: {not_read}"));
    // In a copybook of COPY of a member of EXEC SQL INCLUDE.
    p.write("C.cpy", "      * A COPYBOOK\n           EXEC SQL COMMIT END-EXEC.\n");
    p.write("M.cob", "      * A MEMBER\n           COPY C.\n");
    program(&fixed("    EXEC SQL INCLUDE M END-EXEC."));
    refused(&format!("C.cpy: line 2: {not_read}"));
    let (_, _, messages) = run(&oracle);
    assert!(messages.contains("GUID-0499C071"), "{messages}");
    // Not Pro*COBOL: the rule is not applied (the program does not run then, as SQLCA is a member of Pro*COBOL).
    let (_, _, messages) = run(&[]);
    assert!(!messages.contains(not_read) && messages.contains("Missing SQL include file SQLCA"), "{messages}");

    // In a branch of $IF of a copybook which is not compiled: the compiler drops it, so Pro*COBOL's not
    // reading it changes nothing; in a branch which is compiled it is refused.
    p.write("C.cpy", "      $IF NOSUCH DEFINED\n           EXEC SQL COMMIT END-EXEC.\n      $ELSE\n           DISPLAY 'E'.\n      $END\n");
    program(&fixed("    COPY C."));
    let (code, out, messages) = run(&["--sql", "oracle", "--dialect", "MF"]);
    assert!(code == 0 && out == "E\nC\n" && !messages.contains(not_read), "{code} {out} {messages}");
    p.write("C.cpy", "      $IF NOSUCH DEFINED\n           DISPLAY 'E'.\n      $ELSE\n           EXEC SQL COMMIT END-EXEC.\n      $END\n");
    let (code, out, messages) = run(&["--sql", "oracle", "--dialect", "MF"]);
    assert!(code != 0 && out.is_empty() && messages.contains(&format!("C.cpy: line 4: {not_read}")), "{code} {out} {messages}");
    program(&fixed("    EXEC SQL INCLUDE M END-EXEC."));

    // A copybook which only names EXEC SQL in a comment or a literal is the compiler's, also in a member.
    p.write("C.cpy", "      * EXEC SQL COMMIT END-EXEC.\n           DISPLAY 'EXEC SQL'.\n");
    assert_eq!(run(&oracle), (0, "EXEC SQL\nC\n".into(), String::new()));
    p.write("M.cob", "      * A MEMBER\n           DISPLAY 'M'.\n");
    program(&fixed("    COPY C."));
    assert_eq!(run(&oracle), (0, "EXEC SQL\nC\n".into(), String::new()));
    // EXEC SQL in the member itself, which Pro*COBOL copies in: run.
    p.write("M.cob", "      * A MEMBER\n           EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n           DISPLAY 'M'.\n");
    program(&fixed("    EXEC SQL INCLUDE M END-EXEC."));
    assert_eq!(run(&oracle), (0, "M\nC\n".into(), String::new()));
}

/// A host variable which Pro*COBOL does not see, as its entry is in a copybook of COPY: "Copy statements
/// are not parsed by Pro*COBOL. Therefore, files included with the COPY command should not contain
/// definitions of Host variables" (Programmer's Guide 26, 2.2.8, GUID-0499C071; 10.2, 2-10). Refused
/// where an SQL statement uses it, also as an indicator, as a group with an item from a copybook, and
/// from a copybook of a member of EXEC SQL INCLUDE, with DECLARE_SECTION=NO and YES; an item of a
/// copybook which no SQL statement uses, and a host variable of a member, stay accepted.
#[test]
fn pro_cobol_host_variables_in_a_copybook_of_copy() {
    let p = Place::new("pro-cobol-host-in-copy");
    p.write("in.toml", "format = 1\n[[sql]]\nstatement = 'SELECT A ...'\nrows = [['ABCDE']]\n");
    let program = |storage: &str, sql: &str| {
        let head = fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\n{storage}\nPROCEDURE DIVISION."));
        p.write("p.cob", &format!("{head}{}{}", fixed(sql), fixed("    DISPLAY 'C'.\n    STOP RUN.")));
    };
    let run = |more: &[&str]| p.run(&[&["run", "--preprocess", "-I", ".", "--input", "in.toml", "--sql", "oracle"], more, &["p.cob"]].concat());
    let refused = |more: &[&str], text: &str, at: &str| {
        let (code, out, messages) = run(more);
        assert!(code != 0 && out.is_empty() && messages.contains(text) && messages.contains(at) && messages.contains("GUID-0499C071"), "{text}: {code} {out} {messages}");
    };
    let runs = |more: &[&str]| {
        assert_eq!(run(more), (0, "ABCDE\nC\n".into(), String::new()));
    };
    let select = "    EXEC SQL SELECT A INTO :H FROM T END-EXEC.\n    DISPLAY H.";
    p.write("HV.cpy", "      * HOST VARIABLES\n       01 H PIC X(5).\n");

    // In a copybook of COPY, used in SQL.
    program("COPY HV.", select);
    refused(&[], "the host variable H, declared in a copybook of COPY (", "HV.cpy: line 2), which Pro*COBOL does not read");
    // With DECLARE_SECTION=YES, in a Declare Section.
    program("    EXEC SQL BEGIN DECLARE SECTION END-EXEC.\nCOPY HV.\n    EXEC SQL END DECLARE SECTION END-EXEC.", select);
    refused(&["--precompiler-option", "DECLARE_SECTION=YES"], "the host variable H, declared in a copybook of COPY (", "HV.cpy: line 2), which Pro*COBOL does not read");
    // Not used in SQL: the compiler's.
    program("COPY HV.", "    MOVE 'X' TO H.\n    DISPLAY H.");
    assert_eq!(run(&[]), (0, "X    \nC\n".into(), "in.toml: not used: the answer in line 2\n".into()));
    // An indicator from a copybook.
    p.write("IND.cpy", "       01 HI PIC S9(4) COMP.\n");
    program("01 H PIC X(5).\nCOPY IND.", "    EXEC SQL SELECT A INTO :H:HI FROM T END-EXEC.");
    refused(&[], "the host variable HI, declared in a copybook of COPY (", "IND.cpy: line 1), which Pro*COBOL does not read");
    // A group whose item is in a copybook.
    p.write("SUB.cpy", "           05 G1 PIC X(5).\n");
    program("01 G.\nCOPY SUB.", "    EXEC SQL SELECT A INTO :G FROM T END-EXEC.");
    refused(&[], "the host variable G, as the entry of G1 is in a copybook of COPY (", "SUB.cpy: line 1), which Pro*COBOL does not read");
    // In a copybook of COPY of a member of EXEC SQL INCLUDE.
    p.write("M.cob", "      * A MEMBER\n           COPY HV.\n");
    program("    EXEC SQL INCLUDE M END-EXEC.", select);
    refused(&[], "the host variable H, declared in a copybook of COPY (", "HV.cpy: line 2), which Pro*COBOL does not read");
    // In the member itself: Pro*COBOL reads it.
    p.write("M.cob", "      * A MEMBER\n       01 H PIC X(5).\n");
    runs(&[]);
    // In the program.
    program("01 H PIC X(5).", select);
    runs(&[]);

    // Two entries in the program and one in a copybook: ambiguous among those Pro*COBOL reads (PCB-00224, Error
    // Messages 9.2, A96525-01, p. 43-9).
    p.write("HG.cpy", "       01 G-COPY.\n           05 H PIC X(5).\n");
    let qualified = "    EXEC SQL SELECT A INTO :H FROM T END-EXEC.\n    DISPLAY H OF G-PROG.";
    program("01 G-PROG.\n    05 H PIC X(5).\n01 G-TWO.\n    05 H PIC X(5).\nCOPY HG.", qualified);
    let (code, out, messages) = run(&[]);
    assert!(code != 0 && out.is_empty() && messages.contains("H is ambiguous: it has 2 definitions; Pro*COBOL refuses it with PCB-00224"), "{code} {out} {messages}");
    // A nested program whose H is only in a copybook: that one, refused; the GLOBAL H of the program around it
    // does not stand in for it.
    let nested = fixed(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\n\
         01 H PIC X(5) GLOBAL.\nPROCEDURE DIVISION.\n    CALL 'N'.\n    DISPLAY 'C'.\n    STOP RUN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY HV.\nPROCEDURE DIVISION.\n    EXEC SQL SELECT A INTO :H FROM T END-EXEC.\n    EXIT PROGRAM.\n\
         END PROGRAM N.\nEND PROGRAM P.",
    );
    p.write("p.cob", &nested);
    refused(&[], "the host variable H, declared in a copybook of COPY (", "HV.cpy: line 2), which Pro*COBOL does not read");
    // DECLARE_SECTION=YES with only the one of the copybook in the Declare Section: that one, which is refused.
    program("    EXEC SQL BEGIN DECLARE SECTION END-EXEC.\nCOPY HG.\n    EXEC SQL END DECLARE SECTION END-EXEC.\n01 G-PROG.\n    05 H PIC X(5).", qualified);
    refused(&["--precompiler-option", "DECLARE_SECTION=YES"], "the host variable H, declared in a copybook of COPY (", "HG.cpy: line 2), which Pro*COBOL does not read");
}

/// A host name whose twins are in copybooks of COPY, run with `storage` in the Working-Storage Section, `HV.cpy`
/// (`01 H`) and `HG.cpy` (`01 G-COPY. 05 H`), and SELECT A INTO :H.
fn run_host_twins(dir: &str, storage: &str, more: &[&str]) -> (i32, String, String) {
    let p = Place::new(dir);
    p.write("in.toml", "format = 1\n[[sql]]\nstatement = 'SELECT A ...'\nrows = [['ABCDE']]\n");
    p.write("HV.cpy", "      * HOST VARIABLES\n       01 H PIC X(5).\n");
    p.write("HG.cpy", "       01 G-COPY.\n           05 H PIC X(5).\n");
    let head = fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\n{storage}\nPROCEDURE DIVISION."));
    p.write("p.cob", &format!("{head}{}", fixed("    EXEC SQL SELECT A INTO :H FROM T END-EXEC.\n    DISPLAY 'C'.\n    STOP RUN.")));
    p.run(&[&["run", "--preprocess", "-I", ".", "--input", "in.toml", "--sql", "oracle"], more, &["p.cob"]].concat())
}

/// Pro*COBOL takes the entry in the program, as it does not parse COPY (GUID-0499C071), and its generated code
/// names it `H IN G-PROG` by the group it parsed (`CALL "SQLADR" USING item IN group`, README bugs 634854 and
/// 631374; Japanese README of 11.1, E05740-04). That set of qualifiers is unique for the compiler
/// (HRLHLHCLANU045F001; Object COBOL 4.1, 2.6.5.1), so the program runs.
#[test]
fn host_name_in_source_group_with_copy_twins_passes() {
    let storage = "01 G-PROG.\n    05 H PIC X(5).\nCOPY HG.";
    assert_eq!(run_host_twins("host-twins-group", storage, &[]), (0, "C\n".into(), String::new()));
}

/// An item of level 01 is generated without qualifiers (inferred from README bugs 634854 and 631374, which show
/// only groups as qualifiers), and no qualifiers are unique where a copybook of COPY has the same name
/// (HRLHLHCLANU045F001): refused, with its own reason.
#[test]
fn host_name_level01_with_copy_twins_is_refused() {
    for (dir, storage) in [("host-twins-01", "01 H PIC X(5).\nCOPY HV."), ("host-twins-01-group", "01 H PIC X(5).\nCOPY HG.")] {
        let (code, out, messages) = run_host_twins(dir, storage, &[]);
        assert!(code != 0 && out.is_empty() && messages.contains("H has 2 definitions: Pro*COBOL takes one") && messages.contains("HRLHLHCLANU045F001") && messages.contains("634854"), "{storage}: {code} {out} {messages}");
    }
}

/// With DECLARE_SECTION=YES only the groups inside the Declare Section qualify the generated name: bug 634854
/// (MODE=ANSI, a Declare Section below `01 EMP-REC-VARS. 10 EMP-REC.`) was fixed to `EMP-NAME-LEN IN EMP-NAME`
/// (Japanese README of 11.1, E05740-04). So G-PROG, outside, does not tell H apart from G-COPY.H: refused. Without
/// the option it does, and the program runs.
#[test]
fn host_name_group_outside_declare_section_is_not_a_qualifier() {
    let storage = "01 G-PROG.\n    EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n    05 H PIC X(5).\n    EXEC SQL END DECLARE SECTION END-EXEC.\nCOPY HG.";
    let (code, out, messages) = run_host_twins("host-twins-declare", storage, &["--precompiler-option", "DECLARE_SECTION=YES"]);
    assert!(code != 0 && out.is_empty() && messages.contains("H has 2 definitions: Pro*COBOL takes one"), "{code} {out} {messages}");
    assert_eq!(run_host_twins("host-twins-declare-no", storage, &[]), (0, "C\n".into(), String::new()));
}

/// PREPROCESS(cobsql) of Micro Focus makes the precompiler of Oracle, Pro*COBOL, run (qfm1742952511753), so it
/// chooses Pro*COBOL before the source is parsed, as `--sql oracle` does: from a `$SET` at the start of the source
/// (column 7 in fixed format, HHBUCHCOMP08 of Visual COBOL 11.0; column 1 in free format) and from --directives,
/// with the options between END-C and ENDP for Pro*COBOL; without binary items it then runs (cobaltite-interp
/// tests/cobsql.rs). Here it shows in what is taken before: --precompiler-option, which is only for Pro*COBOL; a
/// --sql of another precompiler; an option for Pro*COBOL in both. Without the directive nothing changes.
#[test]
fn cobsql_chooses_pro_cobol() {
    let p = Place::new("cobsql");
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n";
    p.write("c.cob", &format!("      $SET P(cobsql) END-C END_OF_FETCH=100 ENDP\n{}", fixed(program)));
    p.write("f.cob", &format!("$SET P(cobsql) END-C END_OF_FETCH=100 ENDP\n{program}"));
    p.write("p.cob", &fixed(program));
    p.write("copied.cob", &format!("       COPY C.\n{}", fixed(program)));
    p.write("C.cpy", "      $SET P(cobsql) END-C ENDP\n");
    let run = |arguments: &[&str]| p.run(&[&["run", "--dialect", "MF"], arguments].concat());
    // Without binary items it runs as a program of Pro*COBOL (cobaltite-interp tests/cobsql.rs).
    let runs = |arguments: &[&str]| {
        let (code, out, messages) = run(arguments);
        assert!(code == 0 && out == "A\n", "{arguments:?}: {out}{messages}");
    };
    runs(&["--precompiler-option", "MODE=ANSI", "c.cob"]);
    // In free format, where Pro*COBOL refuses the lines with FORMAT=ANSI, its default (26, GUID-B054DAC4).
    let (code, _, messages) = run(&["--precompiler-option", "MODE=ANSI", "--format", "FREE", "f.cob"]);
    assert!(code != 0 && messages.contains("a line of Pro*COBOL in the format FREE with FORMAT=ANSI"), "{messages}");
    runs(&["--sql", "oracle", "c.cob"]);
    // The file of --input is a description, not a source.
    p.write("in.toml", "format = 1\n");
    runs(&["--input", "in.toml", "c.cob"]);
    runs(&["--directives", "P(cobsql) END-C ENDP", "--precompiler-option", "MODE=ANSI", "p.cob"]);
    let usage = |arguments: &[&str], text: &str| {
        let (code, _, messages) = run(arguments);
        assert!(code == 2 && messages.contains(text), "{arguments:?}: {messages}");
    };
    for other in ["db2", "none", "openesql", "hirdb"] {
        usage(&["--sql", other, "c.cob"], &format!("--sql {other} and PREPROCESS(cobsql)"));
    }
    // END_OF_FETCH of END-C reaches Pro*COBOL, and so cannot be given again.
    usage(&["--precompiler-option", "END_OF_FETCH=1403", "c.cob"], "the option END_OF_FETCH of Pro*COBOL both in PREPROCESS(cobsql)");
    usage(&["c.cob", "p.cob"], "but not in");
    // NOPREPROCESS cannot be in $SET, and no page tells whether it takes back PREPROCESS(cobsql) from outside (HRCDRHCDIR56).
    usage(&["--directives", "P(cobsql) END-C ENDP NOPREPROCESS", "p.cob"], "NOPREPROCESS with PREPROCESS(cobsql)");
    // Not from a copybook, nor where there is none.
    usage(&["--preprocess", "-I", ".", "--precompiler-option", "MODE=ANSI", "copied.cob"], "--precompiler-option is only for --sql oracle");
    usage(&["--precompiler-option", "MODE=ANSI", "p.cob"], "--precompiler-option is only for --sql oracle");
    // One in a copybook is refused where the directives are checked, with Pro*COBOL chosen or not: COBSQL is set on
    // the first line of the program or outside it (vpw1742952351254).
    for sql in [&["--sql", "oracle"][..], &[]] {
        let (code, _, messages) = run(&[&["--preprocess", "-I", "."], sql, &["copied.cob"]].concat());
        assert!(code != 0 && messages.contains("PREPROCESS(cobsql) in a copybook, after $IF or >>") && !messages.contains("a program with PREPROCESS(cobsql)"), "{sql:?}: {messages}");
    }
    let (code, out, _) = run(&["p.cob"]);
    assert_eq!((code, out.as_str()), (0, "A\n"));
}

/// Settings of a project which PREPROCESS(cobsql) cannot be taken with (qfm1742952511753), here `sql = "db2"`, carry
/// the reason (`ParserSettings::refused`), and every command which reads the file with them fails with it, as
/// cobaltite_backend::session::options and session::rules refuse them: run, check and format.
#[test]
fn cobsql_refused_by_the_project() {
    let p = Place::new("cobsql-project");
    p.write("c.cob", &format!("      $SET P(cobsql) END-C ENDP\n{}", fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n")));
    p.write("cobaltite.toml", "[source]\ndialect = \"mf\"\nsql = \"db2\"\n");
    for command in ["run", "check", "format"] {
        let (code, out, messages) = p.run(&[command, "--project", ".", "c.cob"]);
        assert!(code != 0 && (out.clone() + &messages).contains("sql = Db2 and PREPROCESS(cobsql)"), "{command}: {code} {out} {messages}");
    }
    p.write("cobaltite.toml", "[source]\ndialect = \"mf\"\nsql = \"oracle\"\nprecompiler-options = [\"MODE=ANSI\"]\n");
    p.write("c.cob", &format!("      $SET P(cobsql) END-C MODE=ORACLE ENDP\n{}", fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n")));
    let (code, out, messages) = p.run(&["check", "--project", ".", "c.cob"]);
    let messages = out + &messages;
    assert!(code != 0 && messages.contains("the option MODE of Pro*COBOL both in PREPROCESS(cobsql)"), "{messages}");
}

/// With PREPROCESS(cobsql), Pro*COBOL 8 and later reject pointers and level-88 items, "To overcome this you need to put
/// these items into copybooks which are not opened by Pro*COBOL" (Oracle 8 and Rocket COBOL, usv1742952511467): in a
/// copybook of COPY they are not refused for that, in a file of EXEC SQL INCLUDE, which Pro*COBOL opens, they are.
#[test]
fn cobsql_items_in_copybooks() {
    let p = Place::new("cobsql-copybooks");
    let program = |data: &str| format!("      $SET P(cobsql) END-C ENDP\n{}", fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n")));
    let items = fixed("01 PTR USAGE POINTER.\n01 X PIC X.\n    88 Y VALUE 'A'.\n");
    p.write("copied.cob", &program("COPY ITEMS."));
    p.write("ITEMS.cpy", &items);
    p.write("included.cob", &program("EXEC SQL INCLUDE PINC END-EXEC."));
    for name in ["PINC", "PINC.cpy", "PINC.cbl", "PINC.cob"] {
        p.write(name, &items);
    }
    let messages = |file: &str| p.run(&["run", "--dialect", "MF", "--preprocess", "-I", ".", file]).2;
    let copied = messages("copied.cob");
    assert!(!copied.contains("a pointer item") && !copied.contains("a level-88 item"), "{copied}");
    // A binary item is refused in a copybook too, as COBSQL converts it wherever it is (fcx1742952535182, wsr1742952511382).
    p.write("comp.cob", &program("COPY NUMS."));
    p.write("NUMS.cpy", &fixed("01 N PIC S9(4) COMP.\n"));
    assert!(messages("comp.cob").contains("an item of USAGE COMP, COMP-4 or BINARY"));
    let included = messages("included.cob");
    assert!(included.contains("a pointer item outside a copybook") && included.contains("a level-88 item outside a copybook"), "{included}");
}

/// The program text of the format VARIABLE ends at column 250, counted in bytes: Micro Focus restricts
/// such a line to "250 single-byte or 125 double-byte characters" (HRLHLHINTR01U999; Visual COBOL 12.0,
/// Variable Format, OBGYGeKWSP4ZyaeXvNcpBQ) and no page tells what the compiler does with text after
/// that, so it is refused; IBM has no format VARIABLE, its extended source format ending at column 252
/// (SC28-3117-01, p. 45); cobc 3.2 of GnuCOBOL ignores text after column 250 and keeps the bytes of a
/// character split there up to column 250 (measured with -fformat=variable and -std=default, mf and
/// ibm: `'B'` in columns 248 to 250 is displayed, in 251 to 253 not, X'C3' of é in columns 250 and 251
/// stays in a continued literal). Blanks and comment lines after column 250 are taken; tabs are
/// counted as their columns, copybooks as the program, and free format has no such end.
#[test]
fn variable_format_ends_at_column_250() {
    let p = Place::new("variable-250");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.");
    let tail = fixed("    STOP RUN.");
    let start = "           DISPLAY 'A'";
    // 'B' from column `at` on.
    let b_at = |at: usize| format!("{start}{}'B'", " ".repeat(at - 1 - start.len()));
    assert_eq!(b_at(248).len(), 250);
    let run = |line: &str, arguments: &[&str]| {
        p.write("p.cob", &format!("{head}{line}\n{tail}"));
        p.run(&[&["run"], arguments, &["p.cob"]].concat())
    };
    let refused = |line: &str, arguments: &[&str], what: &str| -> String {
        let (code, out, messages) = run(line, arguments);
        assert!(code != 0 && out.is_empty() && messages.contains(what), "{arguments:?}: {code} {out} {messages}");
        messages
    };
    let runs = |line: &str, arguments: &[&str], expected: &str| {
        let (code, out, messages) = run(line, arguments);
        assert_eq!((code, out.as_str()), (0, expected), "{arguments:?}: {messages}");
    };
    for dialect in ["MF", "IBM", "GC"] {
        let variable = ["--format", "VARIABLE", "--dialect", dialect];
        // A line of exactly 250 bytes, and one with blanks after column 250.
        runs(&b_at(248), &variable, "AB\n");
        runs(&format!("{}    ", b_at(248)), &variable, "AB\n");
        // A comment line with text after column 250.
        runs(&format!("      *{}X", " ".repeat(250)), &variable, "");
        let after = "line 4: not supported: text in column 251 of a line in the format VARIABLE, after column 250";
        match dialect {
            "GC" => runs(&b_at(251), &variable, "A\n"),
            "MF" => assert!(refused(&b_at(251), &variable, after).contains("HRLHLHINTR01U999")),
            _ => assert!(refused(&b_at(251), &variable, after).contains("SC28-3117-01, p. 45")),
        }
        // é in bytes 250 and 251 of a literal which goes on.
        let split = format!("{:<249}é\n      -    'YZ'.", "           DISPLAY 'A");
        let messages = refused(&split, &variable, "line 4: not supported: U+00E9 in columns 250 to 251, counted in bytes of UTF-8, across the end of column 250, where an area of the format VARIABLE ends (columns 1 to 6, 7, 8 to 250 and from 251)");
        assert!((dialect == "GC") == messages.contains("keeps the bytes of the character up to column 250"), "{dialect}: {messages}");
        // é in bytes 247 and 248 fits.
        runs(&format!("{:<246}é'.", "           DISPLAY 'A"), &variable, &format!("A{}é\n", " ".repeat(225)));
        // Free format has no column 250.
        runs(&b_at(251), &["--format", "FREE", "--dialect", dialect], "AB\n");
    }
    // Tabs, padded to stops of 8 for Micro Focus (SOURCETABSTOP, HRCDRHCDIRCE): 28 put 'B' in column 241,
    // 30 in column 257.
    let tabs = |n: usize| format!("{start}{}'B'", "\t".repeat(n));
    let variable = ["--format", "VARIABLE", "--dialect", "MF"];
    runs(&tabs(28), &variable, "AB\n");
    refused(&tabs(30), &variable, "line 4: not supported: text in column 257 of a line in the format VARIABLE");
    // In a copybook, whose lines name it, and from `check`, which warns.
    p.write("K.cpy", &format!("{}\n", b_at(251)));
    p.write("p.cob", &format!("{head}           COPY K.\n{tail}"));
    let arguments = ["--format", "VARIABLE", "--dialect", "MF", "--preprocess", "-I", ".", "p.cob"];
    let what = "K.cpy: line 1: not supported: text in column 251 of a line in the format VARIABLE";
    let (code, out, messages) = p.run(&[&["run"], &arguments[..]].concat());
    assert!(code != 0 && out.is_empty() && messages.contains(what), "{code} {out} {messages}");
    let (_, out, messages) = p.run(&[&["check"], &arguments[..]].concat());
    assert!(format!("{out}{messages}").contains(what), "{out}{messages}");
}

/// IBM lets no literal with multibyte characters be continued: "The following items cannot be
/// continued: ... DBCS literals, Alphanumeric literals containing multibyte characters" (COBOL for Linux
/// on x86 1.2, SC28-3117-01, p. 48); "Alphanumeric literals containing DBCS characters" (Enterprise COBOL
/// 6.4, SC27-8713-03, p. 58). A character of more than one byte in the encoding of the source, before or
/// after the line break, makes the continuation line refused in the dialect IBM; one of one byte (an
/// ASCII letter) does not, nor the same literal on one line. A comment line or a blank line between, which
/// may be anywhere (SC28-3117-01, p. 51), does not end the literal. Micro Focus lets a mixed literal be
/// continued ("This restriction has been removed", HRLHLHDBCS01S015), but not an N literal ("can not be
/// split over two lines", HRLHLHDBCS01S012) nor a DBCS literal ("cannot be continued across lines",
/// HRLHLHDBCS01S013). GC is bound by neither: cobc 3.2 continues such a literal (measured).
#[test]
fn ibm_literals_with_multibyte_characters_are_not_continued() {
    let p = Place::new("ibm-continued");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.");
    let tail = fixed("    STOP RUN.");
    let run = |lines: &[u8], arguments: &[&str]| {
        std::fs::write(p.0.join("p.cob"), [head.as_bytes(), lines, b"\n", tail.as_bytes()].concat()).unwrap();
        p.run(&[&["run"], arguments, &["p.cob"]].concat())
    };
    let what = "line 5: not supported: a continuation line which goes on with a literal that may not be continued: the literal has";
    let continued = |first: &str, second: &str| format!("{first:<72}\n      -    '{second}'.");
    let ibm = ["--format", "FIXED", "--dialect", "IBM"];
    // é before the line break, あ after it.
    for (lines, c) in [(continued("           DISPLAY 'ABé", "CD"), "U+00E9"), (continued("           DISPLAY 'AB", "CあD"), "U+3042")] {
        let (code, out, messages) = run(lines.as_bytes(), &ibm);
        assert!(code != 0 && out.is_empty() && messages.contains(&format!("{what} {c}, a character of more than one byte in UTF-8")) && messages.contains("SC28-3117-01, p. 48"), "{code} {out} {messages}");
        for dialect in ["MF", "GC"] {
            let (code, _, messages) = run(lines.as_bytes(), &["--format", "FIXED", "--dialect", dialect]);
            assert_eq!(code, 0, "{dialect}: {messages}");
        }
    }
    // A literal of ASCII which goes on, a doubled delimiter, and é in a literal on one line.
    let (code, out, messages) = run(continued("           DISPLAY 'AB", "CD").as_bytes(), &ibm);
    assert!(code == 0 && out.starts_with("AB ") && out.ends_with("CD\n"), "{code} {out} {messages}");
    let (code, out, messages) = run(b"           DISPLAY 'A''\xc3\xa9'.", &ibm);
    assert_eq!((code, out.as_str()), (0, "A'é\n"), "{messages}");
    // In the format VARIABLE, the literal goes on from column 250; a comment line between is skipped.
    let lines = format!("{:<250}\n      * note\n      -    'CD'.", "           DISPLAY 'ABé");
    let (code, _, messages) = run(lines.as_bytes(), &["--format", "VARIABLE", "--dialect", "IBM"]);
    assert!(code != 0 && messages.contains("line 6: not supported: a continuation line which goes on with a literal that may not be continued: the literal has U+00E9"), "{code} {messages}");
    // A blank line between, of spaces, and one with a sequence number only.
    for blank in ["          ", "000100    "] {
        let lines = format!("{:<72}\n{blank}\n      -    'CD'.", "           DISPLAY 'ABé");
        let (code, _, messages) = run(lines.as_bytes(), &ibm);
        assert!(code != 0 && messages.contains("line 6: not supported: a continuation line which goes on with a literal that may not be continued: the literal has U+00E9"), "{blank:?}: {code} {messages}");
    }
    // In EUC-JP: あ is X'A4A2'.
    let lines = [format!("{:<70}", "           DISPLAY 'AB").as_bytes(), b"\xa4\xa2\n      -    'CD'."].concat();
    let (code, _, messages) = run(&lines, &["--format", "FIXED", "--dialect", "IBM", "--encoding", "EUC-JP"]);
    assert!(code != 0 && messages.contains(&format!("{what} U+3042, a character of more than one byte in EUC-JP")), "{code} {messages}");
    // N and G literals in Micro Focus, and a G literal in IBM; MF continues a mixed literal (above).
    for (dialect, prefix, page) in [("MF", "N", "HRLHLHDBCS01S012"), ("MF", "G", "HRLHLHDBCS01S013"), ("IBM", "G", "SC28-3117-01, p. 48")] {
        let lines = format!("{:<72}\n      -    'うえ'.", format!("           DISPLAY {prefix}'あい"));
        let (code, out, messages) = run(lines.as_bytes(), &["--format", "FIXED", "--dialect", dialect]);
        assert!(code != 0 && out.is_empty() && messages.contains("line 5: not supported: a continuation line which goes on with a literal that may not be continued") && messages.contains(page), "{dialect} {prefix}: {code} {out} {messages}");
    }
    // XN' is no N literal: the word before goes on into it.
    let (code, _, messages) = run(continued("           DISPLAY XN'AB", "CD").as_bytes(), &["--format", "FIXED", "--dialect", "MF"]);
    assert!(!messages.contains("may not be continued"), "{code} {messages}");
}

/// Any continuation line of Micro Focus: "Area A of a continuation line must be blank", and the two characters of `X"`, `G"`, `H"`
/// and `N"` "must be on the same line" (HRLHLHCPRO01U070). Each is refused at the line with the hyphen, in all ways and before
/// anything is displayed; the same program with the text in column 12, or with both characters on one line, runs.
#[test]
fn continuation_lines_with_area_a_or_a_parted_prefix_hrlhlhcpro01u070() {
    let p = Place::new("mf-continuation-line");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'ran'.");
    let tail = fixed("    STOP RUN.");
    let options = ["--format", "FIXED", "--dialect", "MF", "--preprocess", "-I", ".", "p.cob"];
    let refused = |place: &str, what: &str| {
        let told = format!("{place}: not supported: {what} (HRLHLHCPRO01U070)");
        for way in [&["run"][..], &["compile", "-o", "made"], &["java", "-o", "java"]] {
            let (code, out, messages) = p.run(&[way, &options].concat());
            assert!(code != 0 && out.is_empty() && messages.contains(&told), "{way:?}, {told}: {code} {out} {messages}");
        }
        let (_, out, messages) = p.run(&[&["check"], &options[..]].concat());
        assert!(format!("{out}{messages}").contains(&told), "check, {told}: {out} {messages}");
    };
    let area_a = "text in area A, columns 8 to 11, of a line with a hyphen: \"Area A of a continuation line must be blank\"";
    // A literal and a word which go on in column 8, and a literal in column 11, the last one of area A.
    for lines in ["           DISPLAY \"abc\n      -\"def\".\n", "           DISP\n      -LAY \"abc\".\n", "           DISPLAY \"abc\n      -   \"def\".\n"] {
        p.write("p.cob", &format!("{head}{lines}{tail}"));
        refused("line 6", area_a);
    }
    for letter in ["X", "N", "G", "H"] {
        for quote in ["\"", "'"] {
            p.write("p.cob", &format!("{head}           DISPLAY {letter}\n      -    {quote}41{quote}.\n{tail}"));
            refused("line 6", &format!("{letter} and {quote} of a literal on two lines: both characters must be on one line"));
        }
    }
    // In a copybook, whose lines name it.
    p.write("p.cob", &format!("{head}           COPY K.\n{tail}"));
    p.write("K.cpy", "           DISPLAY \"abc\n      -\"def\".\n");
    refused("K.cpy: line 2", area_a);
    p.write("K.cpy", "           DISPLAY X\n      -    '41'.\n");
    refused("K.cpy: line 2", "X and ' of a literal on two lines: both characters must be on one line");
    // The same in column 12, and with both characters on one line.
    let continued = format!("{:<72}\n      -    \"def\".\n", "           DISPLAY \"abc");
    for (lines, shown) in [(continued.as_str(), format!("abc{}def", " ".repeat(49))), ("           DISPLAY X'41'.\n", "A".to_string())] {
        p.write("p.cob", &format!("{head}{lines}{tail}"));
        let (code, out, messages) = p.run(&[&["run"], &options[..]].concat());
        assert_eq!((code, out), (0, format!("ran\n{shown}\n")), "{lines}{messages}");
    }
}

/// Where the columns are bytes, a character whose bytes are not known before the end of column 250 of
/// variable format, where its program text ends (HRLHLHINTR01U999; cobc 3.2, measured), makes the area of
/// the text after it unknown, as before column 72 of fixed format ([`characters_of_unknown_bytes_in_the_areas`]):
/// refused when text follows it, or when it may end after column 250 with four bytes, from column 248 on;
/// taken last on a line up to column 247, and in a comment line. GC with Shift_JIS: a character split at
/// column 250 is refused with what cobc 3.2 does there, keeping its lead byte X'82' (measured).
#[test]
fn characters_of_unknown_bytes_in_variable_format() {
    let p = Place::new("unknown-bytes-variable");
    let head = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.");
    let tail = fixed("    DISPLAY 'K'.\n    STOP RUN.");
    let run = |line: &[u8], dialect: &str, encoding: &str| {
        std::fs::write(p.0.join("p.cob"), [head.as_bytes(), line, b"\n", tail.as_bytes()].concat()).unwrap();
        p.run(&["run", "--format", "VARIABLE", "--dialect", dialect, "--encoding", encoding, "p.cob"])
    };
    let comment = "           DISPLAY 'A'. *> ";
    for dialect in ["MF", "IBM", "GC"] {
        // X'FF', no character of EUC-JP, followed by text.
        let (code, out, messages) = run(&[comment.as_bytes(), b"\xff X"].concat(), dialect, "EUC-JP");
        let what = format!("line 4: not supported: U+FFFD in column {} of a line in the format VARIABLE", comment.len() + 1);
        assert!(code != 0 && out.is_empty() && messages.contains(&what), "{dialect}: {code} {out} {messages}");
        for line in [b"      * \xff X".to_vec(), [comment.as_bytes(), b"\xff  "].concat()] {
            let (code, out, messages) = run(&line, dialect, "EUC-JP");
            assert!(code == 0 && out.ends_with("K\n") && told_in_comment(&messages, "EUC-JP"), "{dialect}: {code} {out} {messages}");
        }
        let edge = |column: usize| [format!("{:<width$}", "           DISPLAY 'A'. *>", width = column - 1).as_bytes(), b"\xff"].concat();
        for column in [246, 247] {
            let (code, out, messages) = run(&edge(column), dialect, "EUC-JP");
            assert!(code == 0 && out == "A\nK\n" && told_in_comment(&messages, "EUC-JP"), "{dialect} {column}: {code} {out} {messages}");
        }
        let (code, out, messages) = run(&edge(248), dialect, "EUC-JP");
        assert!(code != 0 && out.is_empty() && messages.contains("line 4: not supported: U+FFFD in column 248"), "{dialect}: {code} {out} {messages}");
    }
    let split = [format!("{:<249}", "           DISPLAY 'A").as_bytes(), b"\x82\xa0\n      -    'YZ'."].concat();
    let (code, out, messages) = run(&split, "GC", "Shift_JIS");
    assert!(code != 0 && out.is_empty() && messages.contains("line 4: not supported: U+3042 in columns 250 to 251"), "{code} {out} {messages}");
    assert!(messages.contains("cobc 3.2 of GnuCOBOL keeps the bytes of the character up to column 250") && messages.contains("in a literal which goes on it compiles them"), "{messages}");
}

/// A program with PREPROCESS(cobsql) and no binary item runs as one of Pro*COBOL, with the options between END-C and
/// ENDP (qfm1742952511753): here against the description of the input. END_OF_FETCH=100 makes the SQLCODE of no row
/// 100 in place of 1403 (Pro*COBOL Programmer's Guide 26ai, 14-14); without options it is what `--sql oracle` gives.
#[test]
fn cobsql_runs_with_its_options() {
    let p = Place::new("cobsql-runs");
    let program = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL INCLUDE SQLCA END-EXEC.\n01 NAME PIC X(8).\nPROCEDURE DIVISION.\n    EXEC SQL SELECT NAME INTO :NAME FROM CONFIG END-EXEC.\n    DISPLAY NAME '/' SQLCODE.\n    EXEC SQL SELECT NAME INTO :NAME FROM OTHER END-EXEC.\n    DISPLAY SQLCODE.\n    STOP RUN.\n");
    p.write("eof.cob", &format!("      $SET P(cobsql) END-C END_OF_FETCH=100 ENDP\n{program}"));
    p.write("none.cob", &format!("      $SET P(cobsql) END-C ENDP\n{program}"));
    p.write("plain.cob", &program);
    p.write("in.toml", "format = 1\n[[sql]]\nstatement = 'SELECT NAME INTO ... FROM CONFIG'\nrows = [['T24']]\n[[sql]]\nstatement = 'SELECT NAME INTO ... FROM OTHER'\nrows = []\n");
    let run = |arguments: &[&str]| p.run(&[&["run", "--dialect", "MF", "--preprocess", "--input", "in.toml"], arguments].concat());
    let (code, eof, messages) = run(&["eof.cob"]);
    assert_eq!(code, 0, "{messages}");
    let (code, none, messages) = run(&["none.cob"]);
    assert_eq!(code, 0, "{messages}");
    let plain = run(&["--sql", "oracle", "plain.cob"]);
    assert_eq!((plain.0, plain.1.as_str()), (0, none.as_str()), "{}", plain.2);
    assert!(eof.starts_with("T24     /") && eof.trim_end().ends_with("100") && !eof.contains("1403"), "{eof}");
    assert!(none.trim_end().ends_with("1403"), "{none}");
}

/// DECLARE CURSOR and DECLARE DATABASE of a copybook hold from the place of its EXEC SQL INCLUDE on: "must physically (not just logically) precede"
/// (Pro*COBOL Programmer's Guide 10.2, 5-10), and the name after AT is declared before (3-5, E-19).
#[test]
fn declarations_of_pro_cobol_in_a_copybook() {
    let p = Place::new("pro-cobol-declared-in-a-copybook");
    p.write("DECL.cob", "           EXEC SQL DECLARE DB7 DATABASE END-EXEC.\n           EXEC SQL DECLARE C1 CURSOR FOR\n             SELECT NAME FROM CUST END-EXEC.\n");
    p.write("in.toml", "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT NAME ...'\nrows = [['ABC']]\n");
    let (copy, open, at) = ("    EXEC SQL INCLUDE DECL END-EXEC.", "    EXEC SQL OPEN C1 END-EXEC.", "    EXEC SQL AT DB7 DELETE FROM T END-EXEC.");
    let run = |lines: [&str; 3]| {
        let mut all = vec!["IDENTIFICATION DIVISION.", "PROGRAM-ID. P.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.", "01 NAME PIC X(5).", "PROCEDURE DIVISION."];
        all.extend(lines);
        all.extend(["    EXEC SQL FETCH C1 INTO :NAME END-EXEC.", "    DISPLAY NAME."]);
        p.write("p.cob", &all.iter().map(|l| format!("       {l}\n")).collect::<String>());
        p.run(&["run", "--sql", "oracle", "--preprocess", "--input", "in.toml", "p.cob"])
    };
    assert_eq!(run([copy, open, at]), (0, "ABC  \n".into(), String::new()));
    let (code, out, messages) = run([open, copy, at]);
    assert!(code != 0 && out.is_empty() && messages.contains("the cursor C1 is used before its DECLARE in the source"), "{code} {out} {messages}");
    let (code, out, messages) = run([at, copy, open]);
    assert!(code != 0 && out.is_empty() && messages.contains("AT DB7 without DECLARE DATABASE"), "{code} {out} {messages}");
}

/// The release of `--sql oracle:V` counts for what runs without a project too: CWH_SQL99, from 11.2 on,
/// closes held cursors at ROLLBACK by default, and before 11.2 they stay open (Programmer's Guide 11.2,
/// What's New xxvii; 26, E.14); options of a later release are refused (11.1, 14-34).
#[test]
fn pro_cobol_release_of_the_command_line() {
    let p = Place::new("pro-cobol-release");
    let lines = [
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. P.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "    EXEC SQL INCLUDE SQLCA END-EXEC.", "01 NAME PIC X(5).", "PROCEDURE DIVISION.",
        "    EXEC SQL DECLARE C1 CURSOR WITH HOLD FOR", "        SELECT NAME FROM CUST END-EXEC.", "    EXEC SQL OPEN C1 END-EXEC.", "    EXEC SQL ROLLBACK END-EXEC.", "    EXEC SQL FETCH C1 INTO :NAME END-EXEC.", "    DISPLAY NAME.",
    ];
    p.write("p.cob", &lines.iter().map(|l| format!("       {l}\n")).collect::<String>());
    p.write("in.toml", "format = 1\nother-sql = { sqlcode = 0 }\n[[sql]]\nstatement = 'SELECT NAME ...'\nrows = [['ABC']]\n");
    let run = |more: &[&str]| p.run(&[&["run", "--preprocess", "--input", "in.toml"], more, &["p.cob"]].concat());
    assert_eq!(run(&["--sql", "oracle:11.1"]), (0, "ABC  \n".into(), String::new()));
    assert_eq!(run(&["--sql", "oracle:11.1", "--precompiler-option", "CWH_SQL99=NO"]).0, 2);
    assert_eq!(run(&["--sql", "oracle", "--precompiler-option", "CWH_SQL99=NO"]), (0, "ABC  \n".into(), String::new()));
    // The held cursor which ROLLBACK closed: its FETCH is the point USQ077 (T0552; Pro*COBOL Programmer's Guide 10.2,
    // 5-11, E-10), refused by default; with `unguaranteed` the FETCH still needs an answer, as before.
    let (code, out, messages) = run(&["--sql", "oracle"]);
    assert!(code != 0 && out.is_empty() && messages.contains("FETCH C1 INTO :NAME, as ROLLBACK closed the cursor C1") && messages.contains("USQ077 unspecified.sql.closed-cursor-statement"), "{code} {out} {messages}");
    let (code, out, messages) = run(&["--sql", "oracle", "--unspecified", "USQ077=unguaranteed"]);
    assert!(code != 0 && out.is_empty() && messages.contains("whether the cursor C1 is still open after ROLLBACK"), "{code} {out} {messages}");
    let (code, _, messages) = run(&["--sql", "oracle:10.2", "--precompiler-option", "STMT_CACHE=10"]);
    assert!(code == 2 && messages.contains("STMT_CACHE is only in Pro*COBOL from 11.1 on (Programmer's Guide 11.1, 14-34), and this is 10.2"), "{messages}");
}

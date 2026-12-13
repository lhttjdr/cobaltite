//! `--input`: programs which get their input from a description.

use std::path::PathBuf;
use std::process::Command;

/// A folder for a test, and how the tool is executed there.
struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Place {
        let folder = std::env::temp_dir().join(format!("cobaltite-input-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        Place(folder)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// The exit status, what is displayed, and the messages.
    fn run(&self, arguments: &[&str]) -> (i32, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&self.0).output().unwrap();
        let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
        (out.status.code().unwrap(), text(out.stdout), text(out.stderr))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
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

const SQL: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. Q.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01 TABNAME PIC X(8).
01 ID-NO PIC S9(4) COMP VALUE 7.
01 TXT PIC X(60).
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
    // Not translated.
    let (code, _, messages) = p.run(&["java", "--format", "FREE", "--preprocess", "--sql", "db2", "q.cob"]);
    assert!(code == 1 && messages.contains("not supported"), "{messages}");
}

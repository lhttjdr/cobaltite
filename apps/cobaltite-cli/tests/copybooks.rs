//! The built-in copybooks, with `--preprocess`.

use std::path::{Path, PathBuf};
use std::process::Command;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-copybooks-{name}-{}", std::process::id())));
        files.iter().for_each(|(name, text)| f.write(name, text));
        f
    }

    fn write(&self, name: &str, text: &str) {
        let file = self.0.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(options: &[&str], file: &Path) -> (String, String, Option<i32>) {
    run_in(&std::env::current_dir().unwrap(), options, file)
}

/// As [`run`], from this folder.
fn run_in(folder: &Path, options: &[&str], file: &Path) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(folder).args(options).arg(file).output().unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (text(out.stdout), text(out.stderr), out.status.code())
}

const PROGRAM: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MENU.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY DFHAID.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       PROCEDURE DIVISION.
           EXEC SQL COMMIT END-EXEC.
           IF EIBAID = DFHENTER DISPLAY SQLCODE.
           EXEC CICS RETURN END-EXEC.
";

/// The size of SQLCA in the layout, which is another one for each of them.
fn size(text: &str) -> Option<&str> {
    text.lines().find(|l| l.split_whitespace().any(|w| w == "SQLCA")).map(|l| l.trim())
}

#[test]
fn instead_of_missing_ones() {
    let f = Folder::new("missing", &[("MENU.cbl", PROGRAM)]);
    let file = f.0.join("MENU.cbl");
    // That of CICS needs no option, but which SQLCA is meant has to be said.
    let (names, messages, _) = run(&["check", "--preprocess"], &file);
    assert!(!messages.contains("DFHAID") && messages.contains("SQLCA"), "{messages}");
    assert!(!names.contains("DFHENTER"), "{names}");
    let mut found = Vec::new();
    for sql in ["oracle", "db2", "HiRDB"] {
        let (names, messages, code) = run(&["check", "--preprocess", "--sql", sql], &file);
        assert_eq!((names.as_str(), messages.as_str(), code), ("", "", Some(0)), "{sql}");
        let (layout, _, _) = run(&["layout", "--preprocess", "--sql", sql], &file);
        found.push(size(&layout).unwrap().to_string());
    }
    assert!(found[0] == found[1] && found[1] != found[2], "{found:?}");
    let (_, messages, code) = run(&["check", "--sql", "ingres"], &file);
    assert!(messages.starts_with("Unknown SQL precompiler: ingres") && code == Some(2), "{messages}");
}

#[test]
fn those_of_the_project_come_first() {
    let own = "       01  SQLCA.\n           05 SQLCODE PIC S9(9) COMP.\n";
    let aid = "       01  DFHAID.\n           05 DFHENTER PIC XX.\n";
    // Next to the program, or in a folder for copybooks. IBM, the default, looks in the current
    // folder first, not in that of the program ("Copy member search order", rlcdscopc), so the
    // first is run from there.
    for place in ["src", "copy"] {
        let files = [("src/MENU.cbl", PROGRAM), (&format!("{place}/SQLCA.cpy"), own), (&format!("{place}/DFHAID.cpy"), aid)];
        let f = Folder::new(place, &files);
        let copies = f.0.join("copy");
        std::fs::create_dir_all(&copies).unwrap();
        let options = ["layout", "--preprocess", "--sql", "db2", "-I", copies.to_str().unwrap()];
        let (layout, messages, _) = run_in(&f.0.join(place), &options, &f.0.join("src/MENU.cbl"));
        assert_eq!(messages, "");
        assert!(layout.contains("SQLCODE") && !layout.contains("SQLERRM") && !layout.contains("DFHCLEAR"), "{place}: {layout}");
        // From elsewhere, the built-in DFHAID is taken for that next to the program, and it says
        // so. EXEC SQL INCLUDE of Db2 still looks next to the program.
        if place == "src" {
            let (layout, messages, _) = run_in(&f.0, &options, &f.0.join("src/MENU.cbl"));
            let next = f.0.join("src").join("DFHAID.cpy");
            assert!(messages.contains(&format!("{} is next to the program, but is not taken", next.display())), "{messages}");
            assert!(layout.contains("SQLCODE") && layout.contains("DFHCLEAR"), "{layout}");
            assert!(messages.contains("Copybook DFHAID: the built-in") && messages.contains("rlcdscopc"), "{messages}");
        }
    }
}

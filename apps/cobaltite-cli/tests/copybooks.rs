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

/// `COPY X OF LIB` of IBM in the z/OS UNIX shell: a user-defined word as library-name "is treated
/// as an environment variable. The value of the environment variable is used as the path", with
/// "multiple path names delimited by colon" (the separator of the platform here); a literal "is
/// treated as the actual path, relative or absolute"; the folders of -I and SYSLIB are only for
/// "COPY statements in which you have not coded an explicit library-name"; and "If the
/// environment variable is not set, an error occurs" (the COPY statement under "Compiling in the
/// z/OS UNIX shell", p. 440, and "library-name", p. 283, of the Programming Guide of Enterprise
/// COBOL 6.4).
#[test]
fn ibm_library_from_the_environment() {
    let program = |copy: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. LIBS.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       {copy}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")
    };
    let item = |name: &str| format!("       01  {name} PIC X.\n");
    let f = Folder::new(
        "library",
        &[
            ("one/B.cpy", &item("ONE-B")),
            ("two/A.cpy", &item("TWO-A")),
            ("two/B.cpy", &item("TWO-B")),
            ("copy/A.cpy", &item("COPY-A")),
            ("work/A.cpy", &item("WORK-A")),
            ("work/lib/A.cpy", &item("LIT-A")),
            ("work/MYLIB/A.cpy", &item("UNDER-A")),
        ],
    );
    let work = f.0.join("work");
    let libs = std::env::join_paths([f.0.join("one"), f.0.join("two")]).unwrap();
    let layout = |copy: &str, library: Option<&std::ffi::OsStr>| {
        f.write("work/LIBS.cbl", &program(copy));
        let copies = f.0.join("copy");
        let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        command.current_dir(&work).args(["layout", "--preprocess", "-I", copies.to_str().unwrap()]).arg(work.join("LIBS.cbl"));
        match library {
            Some(value) => command.env("MYLIB", value),
            None => command.env_remove("MYLIB"),
        };
        let out = command.output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    // The folders of the variable in order, not the current folder, -I, or MYLIB under them.
    let (text, messages) = layout("COPY A OF MYLIB.", Some(&libs));
    assert!(text.contains("TWO-A") && messages.is_empty(), "{text}{messages}");
    let (text, _) = layout("COPY B OF MYLIB.", Some(&libs));
    assert!(text.contains("ONE-B") && !text.contains("TWO-B"), "{text}");
    // In lower case, folded to the name of the variable.
    let (text, _) = layout("COPY A OF mylib.", Some(&libs));
    assert!(text.contains("TWO-A"), "{text}");
    // A literal: the path, from the current folder.
    let (text, messages) = layout("COPY A OF \"lib\".", None);
    assert!(text.contains("LIT-A") && messages.is_empty(), "{text}{messages}");
    // Not set: an error, not the folder MYLIB.
    let (text, messages) = layout("COPY A OF MYLIB.", None);
    assert!(!text.contains("UNDER-A"), "{text}");
    assert!(messages.contains("COPY A, library MYLIB: the environment variable MYLIB") && messages.contains("p. 440"), "{messages}");
    // Missing in the library: its name in the message, and no "null" where there is none.
    let (_, messages) = layout("COPY C OF MYLIB.", Some(&libs));
    assert!(messages.trim_end().ends_with("preprocessing: Missing copybook C in MYLIB"), "{messages}");
    let (_, messages) = layout("COPY C.", Some(&libs));
    assert!(messages.trim_end().ends_with("preprocessing: Missing copybook C"), "{messages}");
    // Without a library as before: the current folder first.
    let (text, _) = layout("COPY A.", Some(&libs));
    assert!(text.contains("WORK-A"), "{text}");
}

/// A text-name of IBM which is a user-defined word, in the z/OS UNIX shell: "If text-name is a
/// user-defined word, and an environment variable of that name is defined, the value of the
/// environment variable is used as the name of the file that contains the copybook", with no
/// extension tried; "If both library-name and text-name are specified, the compiler forms the
/// path name for the copybook by concatenating library-name and text-name", as with `export
/// MYCOPY=mystuff/today.cpy` and `export MYLIB=/u/user1` for `COPY MYCOPY OF MYLIB` (the COPY
/// statement under "Compiling in the z/OS UNIX shell", p. 440, and "text-name", p. 283, of the
/// Programming Guide of Enterprise COBOL 6.4). The name of the variable is in upper case ("The
/// environment-variable name text-name must be uppercase", p. 283), as the word is folded.
#[test]
fn ibm_copybook_named_by_the_environment() {
    let program = |copy: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. NAMED.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       {copy}\n       PROCEDURE DIVISION.\n           STOP RUN.\n")
    };
    let item = |name: &str| format!("       01  {name} PIC X.\n");
    let f = Folder::new(
        "named",
        &[
            ("user1/mystuff/today.cpy", &item("TODAY")),
            ("work/mystuff/today.cpy", &item("WORK-TODAY")),
            ("work/MYCOPY.cpy", &item("BY-NAME")),
        ],
    );
    let work = f.0.join("work");
    let layout = |copy: &str, vars: &[(&str, &std::ffi::OsStr)]| {
        f.write("work/NAMED.cbl", &program(copy));
        let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        command.current_dir(&work).args(["layout", "--preprocess"]).arg(work.join("NAMED.cbl"));
        command.env_remove("MYCOPY").env_remove("MYLIB");
        for (name, value) in vars {
            command.env(name, value);
        }
        let out = command.output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    let today = std::ffi::OsStr::new("mystuff/today.cpy");
    let user1 = f.0.join("user1");
    // The example of the page: the library and the value of the variable.
    let (text, messages) = layout("COPY MYCOPY OF MYLIB.", &[("MYCOPY", today), ("MYLIB", user1.as_os_str())]);
    assert!(text.contains("TODAY") && !text.contains("WORK-TODAY") && messages.is_empty(), "{text}{messages}");
    // Without a library: the value from the current folder; the word in lower case is the same variable.
    let (text, messages) = layout("COPY mycopy.", &[("MYCOPY", today)]);
    assert!(text.contains("WORK-TODAY") && messages.is_empty(), "{text}{messages}");
    // Without the variable: the word, folded, with its extensions.
    let (text, messages) = layout("COPY mycopy.", &[]);
    assert!(text.contains("BY-NAME") && messages.is_empty(), "{text}{messages}");
    // A literal is not a variable.
    let (_, messages) = layout("COPY \"MYCOPY\".", &[("MYCOPY", today)]);
    assert!(messages.trim_end().ends_with("preprocessing: Missing copybook \"MYCOPY\""), "{messages}");
}

/// -INC of Micro Focus includes its file with LIBRARIAN (HRLHLHCOMP0H; HRCDRHCDIR8W), and the program runs
/// with it; one whose file is not included is refused, as a COPY statement without its copybook:
/// a missing file, INC-FORMAT"MAINFRAME" (GUID-EDF17D22), and -INC without LIBRARIAN, which Micro Focus
/// does not recognise and reports as an error (HRCDRHCDIR8W).
#[test]
fn library_includes_run_or_are_refused() {
    let program = |set: &str, name: &str| {
        format!(
            "      $SET {set}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n-INC {name}\n       PROCEDURE DIVISION.\n           DISPLAY INC-ITEM.\n           STOP RUN.\n"
        )
    };
    let f = Folder::new(
        "inc",
        &[
            ("BOOK.cpy", "       01 INC-ITEM PIC X(4) VALUE \"BOOK\".\n"),
            ("OK.cbl", &program("LIBRARIAN", "BOOK")),
            ("MISSING.cbl", &program("LIBRARIAN", "ABSENT")),
            ("MAINFRAME.cbl", &program("LIBRARIAN INC-FORMAT\"MAINFRAME\"", "BOOK")),
            ("NONE.cbl", &program("NOLIBRARIAN", "BOOK")),
        ],
    );
    let (out, messages, code) = run(&["run", "--preprocess", "--dialect", "MF"], &f.0.join("OK.cbl"));
    assert_eq!((out.trim(), code), ("BOOK", Some(0)), "{messages}");
    for file in ["MISSING.cbl", "MAINFRAME.cbl", "NONE.cbl"] {
        let (out, messages, code) = run(&["run", "--preprocess", "--dialect", "MF"], &f.0.join(file));
        assert!(code != Some(0) && !out.contains("BOOK") && messages.contains("not supported: -INC"), "{file}: {out} {messages} {code:?}");
        // check prints its problems on the standard output.
        let (out, messages, _) = run(&["check", "--preprocess", "--dialect", "MF"], &f.0.join(file));
        assert!(out.contains("not supported: -INC"), "{file}: {out} {messages}");
    }
}

/// Micro Focus looks for a copybook "in the folder which has the main source program to be
/// compiled", then in the copybook paths (コピーブックの検索順序, HHBUCHCOMP0D of Visual COBOL
/// 11.0). That folder is the current one where the program is named without a folder, as
/// `cobaltite run MAIN.cbl` from its folder: its `parent()` is `""`, which could not be listed, so
/// the copybook next to it was missing (T0411). GnuCOBOL looks in the current folder, then in -I,
/// not in that of the program, as cobc 3.2 does (see `Dialect::copy_first_folder`).
#[test]
fn next_to_a_program_named_without_its_folder() {
    let program = |copy: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY {copy}.\n       PROCEDURE DIVISION.\n           DISPLAY C-ITEM.\n           STOP RUN.\n"
        )
    };
    let f = Folder::new(
        "relative",
        &[
            ("d/MAIN.cbl", &program("BESIDE")),
            ("d/BESIDE.cpy", "       01 C-ITEM PIC X(6) VALUE \"BESIDE\".\n"),
            ("d/PATHS.cbl", &program("INPATH")),
            ("copy/INPATH.cpy", "       01 C-ITEM PIC X(6) VALUE \"INPATH\".\n"),
        ],
    );
    let d = f.0.join("d");
    let copies = f.0.join("copy");
    let copies = copies.to_str().unwrap();
    let ran = |folder: &Path, options: &[&str], file: &Path| {
        let (out, messages, code) = run_in(folder, &[&["run"], options].concat(), file);
        // Micro Focus also lists the rules it only assumes.
        if code == Some(0) && !messages.contains("opybook") { Ok(out.trim().to_string()) } else { Err(format!("{code:?} {out} {messages}")) }
    };
    let mf = ["--preprocess", "--dialect", "MF"];
    let gc = ["--preprocess", "--dialect", "GC"];
    let mf_paths = ["--preprocess", "--dialect", "MF", "-I", copies];
    let gc_paths = ["--preprocess", "--dialect", "GC", "-I", copies];
    // Next to the program, named without its folder, by a relative path, and by an absolute one.
    for (folder, file) in [(d.as_path(), Path::new("MAIN.cbl")), (f.0.as_path(), Path::new("d/MAIN.cbl")), (f.0.as_path(), d.join("MAIN.cbl").as_path()), (d.as_path(), d.join("MAIN.cbl").as_path())] {
        assert_eq!(ran(folder, &mf, file), Ok("BESIDE".to_string()), "MF from {} with {}", folder.display(), file.display());
    }
    // In the copybook paths, also where the program is named without its folder.
    for (folder, file) in [(d.as_path(), Path::new("PATHS.cbl")), (f.0.as_path(), d.join("PATHS.cbl").as_path())] {
        assert_eq!(ran(folder, &mf_paths, file), Ok("INPATH".to_string()), "MF from {} with {}", folder.display(), file.display());
        assert_eq!(ran(folder, &gc_paths, file), Ok("INPATH".to_string()), "GC from {} with {}", folder.display(), file.display());
    }
    // GnuCOBOL: the current folder, however the program is named.
    for file in [Path::new("MAIN.cbl"), d.join("MAIN.cbl").as_path()] {
        assert_eq!(ran(&d, &gc, file), Ok("BESIDE".to_string()), "GC from d with {}", file.display());
    }
    for file in [Path::new("d/MAIN.cbl"), d.join("MAIN.cbl").as_path()] {
        let missing = ran(&f.0, &gc, file).unwrap_err();
        assert!(missing.contains("Missing copybook BESIDE") && missing.contains("is next to the program, but is not taken"), "{missing}");
    }
    // A project, whose copybook paths are its own: Micro Focus still looks next to the program first.
    f.write("cobaltite.toml", "[project]\nname = \"relative\"\nsources = [\"d\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n\n[copybooks]\nexpand = true\npaths = [\"copy\"]\nextensions = [\"cpy\"]\n");
    let project = ["--project", f.0.to_str().unwrap()];
    assert_eq!(ran(&d, &project, Path::new("MAIN.cbl")), Ok("BESIDE".to_string()));
    assert_eq!(ran(&d, &project, Path::new("PATHS.cbl")), Ok("INPATH".to_string()));
    assert_eq!(ran(&f.0, &project, Path::new("d/MAIN.cbl")), Ok("BESIDE".to_string()));
}

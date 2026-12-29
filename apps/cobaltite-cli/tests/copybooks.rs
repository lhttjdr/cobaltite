//! The built-in copybooks, with `--preprocess`.

use std::path::{Path, PathBuf};
use std::process::Command;

mod native;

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
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").current_dir(folder).args(options).arg(file).output().unwrap();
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
    // The folder lib in other letters, by a literal or by the variable: found on Windows, not on UNIX, which "is case
    // sensitive" (p. 440), and the platform is not known here.
    for (copy, library) in [("COPY A OF \"LIB\".", None), ("COPY A OF MYLIB.", Some(std::ffi::OsStr::new("LIB")))] {
        let (text, messages) = layout(copy, library);
        assert!(!text.contains("LIT-A") && messages.contains("the platform is not known") && messages.contains("none in the library on UNIX"), "{copy}: {text}{messages}");
    }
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

/// COBCPY, given with `--cobcpy` or `cobcpy` in `[copybooks]` of a project (the environment is not
/// read), COPYPATH, and where the folder of the program, the copybook paths and COBCPY come.
///
/// - Micro Focus from 4.0 on: the folder of the library or of the main source program, the copybook
///   paths, then the folders of COBCPY in their order (指定順) (HHBUCHCOMP0D of Visual COBOL 4.0 to
///   11.0); 2.1 to 3.0 the copybook paths first (HHBUCHCOMP0D of Enterprise Developer 2.1 to 3.0,
///   Visual COBOL 2.3 Update 2 and 3.0); before 2.1 only the folder and COBCPY (6.6.1 of the Compiler
///   chapter of Server Express 4.0 SP2; the same in the AMC FAQ SX03005 of Server Express: COBCPY when the
///   library or the default one does not have it, its folders in order), so the copybook paths against
///   COBCPY are not known. The library is not a folder under those of COBCPY (table 6-1 there).
/// - COPYPATH in place of COBCPY from 2.3 Update 2 on, "無効" before; not in $SET; no environment
///   variable and no empty folder; NOCOPYPATH does not tell whether COBCPY counts again (HRCDRHCDIRCQ).
/// - COPYSEARCH"RM" not in COBCPY, "RM-EXPANDED" in it (GUID-FBE3DF53).
/// - GnuCOBOL: the current folder, -I, then COBCPY, the library a folder under them too (cobc 3.2.0,
///   2026-12-25). IBM does not read COBCPY.
#[test]
fn cobcpy_copypath_and_the_order_hhbuchcomp0d() {
    let program = |copy: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY {copy}.\n       PROCEDURE DIVISION.\n           DISPLAY C-ITEM.\n           STOP RUN.\n"
        )
    };
    let item = |tag: &str| format!("       01 C-ITEM PIC X(4) VALUE \"{tag}\".\n");
    let mut files: Vec<(String, String)> = Vec::new();
    for (name, copy) in [("SI", "SI"), ("IC", "IC"), ("CC", "CC"), ("C2", "C2"), ("O1", "O1"), ("RT", "RT"), ("LM", "LM OF L"), ("LX", "LX OF L")] {
        files.push((format!("d/P{name}.cbl"), program(copy)));
    }
    for (folder, names) in [("d", &["SI"][..]), ("inc", &["SI", "IC"]), ("c1", &["IC", "CC", "O1", "LM"]), ("c2", &["CC", "C2"]), (".", &["RT"]), ("c1/L", &["LX"])] {
        for name in names {
            let tag = if folder == "c1/L" { "c1L" } else if folder == "." { "root" } else { folder };
            files.push((format!("{folder}/{name}.cpy"), item(tag)));
        }
    }
    let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
    let f = Folder::new("cobcpy", &files);
    let at = |p: &str| f.0.join(p).to_str().unwrap().to_string();
    let (inc, c1, c2) = (at("inc"), at("c1"), at("c2"));
    let ran = |options: &[&str], name: &str| {
        let file = f.0.join("d").join(format!("P{name}.cbl"));
        let (out, messages, code) = run_in(&f.0, &[&["run", "--preprocess"], options].concat(), &file);
        if code == Some(0) && !messages.contains("opybook") && !messages.contains("not supported") { Ok(out.trim().to_string()) } else { Err(format!("{code:?} {out} {messages}")) }
    };
    let ok = |tag: &str| Ok::<String, String>(tag.to_string());
    let both = std::env::join_paths([&c1, &c2]).unwrap();
    let both = both.to_str().unwrap();
    // Micro Focus, the latest: the folder of the program, -I, COBCPY in its order; one value parted as PATH is.
    for mf in [&["--dialect", "MF"][..], &["--dialect", "MF:VC-4.0", "--rules", "MF"]] {
        let given = [mf, &["-I", &inc, "--cobcpy", both]].concat();
        assert_eq!(ran(&given, "SI"), ok("d"), "{mf:?}");
        assert_eq!(ran(&given, "IC"), ok("inc"), "{mf:?}");
        assert_eq!(ran(&given, "CC"), ok("c1"), "{mf:?}");
        assert_eq!(ran(&given, "C2"), ok("c2"), "{mf:?}");
        // The library is no folder under COBCPY.
        assert_eq!(ran(&given, "LM"), ok("c1"), "{mf:?}");
    }
    // Twice, each one folder, in the order given.
    assert_eq!(ran(&["--dialect", "MF", "--cobcpy", &c2, "--cobcpy", &c1], "CC"), ok("c2"));
    // Without --cobcpy no COBCPY.
    assert!(ran(&["--dialect", "MF", "-I", &inc], "C2").unwrap_err().contains("Missing copybook C2"));
    // 2.1 to 3.0: the copybook paths before the folder of the program.
    for version in ["MF:VC-2.1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0"] {
        let given = ["--dialect", version, "--rules", "MF", "-I", &inc, "--cobcpy", both];
        assert_eq!(ran(&given, "SI"), ok("inc"), "{version}");
        assert_eq!(ran(&given, "IC"), ok("inc"), "{version}");
        assert_eq!(ran(&given, "CC"), ok("c1"), "{version}");
    }
    // Before 2.1: the copybook paths against COBCPY are not known, unless only one has the copybook.
    let old = ["--dialect", "MF:SX-4.0-SP2", "--rules", "MF", "-I", &inc, "--cobcpy", both];
    assert_eq!(ran(&old, "SI"), ok("d"));
    assert_eq!(ran(&old, "C2"), ok("c2"));
    let why = ran(&old, "IC").unwrap_err();
    assert!(why.contains("COPY IC: not supported:") && why.contains("Server Express 4.0 SP2"), "{why}");
    // COPYPATH in place of COBCPY, from 2.3 Update 2 on.
    let copypath = format!("COPYPATH\"{c2}\"");
    for version in ["MF", "MF:VC-2.3-U2"] {
        let given = ["--dialect", version, "--rules", "MF", "--cobcpy", &c1, "--directives", &copypath];
        assert_eq!(ran(&given, "CC"), ok("c2"), "{version}");
        assert!(ran(&given, "O1").unwrap_err().contains("Missing copybook O1"), "{version}");
    }
    let two = format!("COPYPATH\"{c2};{c1}\"");
    assert_eq!(ran(&["--dialect", "MF", "--directives", &two], "O1"), ok("c1"));
    // Up to 2.3 Update 1 it does nothing for native code: COBCPY counts.
    assert_eq!(ran(&["--dialect", "MF:VC-2.3-U1", "--rules", "MF", "--cobcpy", &c1, "--directives", &copypath], "CC"), ok("c1"));
    // NOCOPYPATH: COBCPY again, or no folder; taken where both give the same file.
    let no = ["--dialect", "MF", "--cobcpy", &c1, "--directives", "NOCOPYPATH"];
    assert_eq!(ran(&no, "SI"), ok("d"));
    let why = ran(&no, "O1").unwrap_err();
    assert!(why.contains("COPY O1: not supported:") && why.contains("NOCOPYPATH") && why.contains("HRCDRHCDIRCQ"), "{why}");
    assert!(ran(&["--dialect", "MF", "--directives", "NOCOPYPATH"], "O1").unwrap_err().contains("Missing copybook O1"));
    // COPYPATH($COBCPY), the default each edition writes: the folders of COBCPY, as without it.
    for version in ["MF", "MF:VC-2.3-U2"] {
        let given = ["--dialect", version, "--rules", "MF", "--cobcpy", &c1, "--directives", "COPYPATH($COBCPY)"];
        assert_eq!(ran(&given, "CC"), ok("c1"), "{version}");
        assert_eq!(ran(&given, "O1"), ok("c1"), "{version}");
    }
    // Up to 2.3 Update 1, where it does nothing for native code, nothing of it is refused either.
    let empty = format!("COPYPATH\"{c2};;{c2}\"");
    for directives in ["COPYPATH\"$X\"", empty.as_str()] {
        assert_eq!(ran(&["--dialect", "MF:VC-2.3-U1", "--rules", "MF", "--cobcpy", &c1, "--directives", directives], "CC"), ok("c1"), "{directives}");
    }
    // What COPYPATH does not take: refused before anything runs.
    for (directives, reason) in [("COPYPATH\"$CPY\"", "environment variable"), ("COPYPATH($CPY)", "environment variable"), (&*format!("COPYPATH\"{c1};;{c2}\""), "empty folder")] {
        let (out, messages, code) = run_in(&f.0, &["run", "--preprocess", "--dialect", "MF", "--directives", directives], &f.0.join("d/PSI.cbl"));
        assert!(code != Some(0) && out.is_empty() && messages.contains(reason) && messages.contains("HRCDRHCDIRCQ"), "{directives}: {code:?} {out} {messages}");
    }
    f.write("d/SET.cbl", &format!("      $SET COPYPATH\"{c1}\"\n{}", program("SI")));
    let (out, messages, code) = run_in(&f.0, &["run", "--preprocess", "--dialect", "MF"], &f.0.join("d/SET.cbl"));
    assert!(code != Some(0) && out.is_empty() && messages.contains("COPYPATH") && messages.contains("$SET"), "{code:?} {out} {messages}");
    // COPYSEARCH"RM": only the current folder, not COBCPY; "RM-EXPANDED" also COBCPY, after the current folder.
    let why = ran(&["--dialect", "MF", "--cobcpy", both, "--directives", "COPYSEARCH\"RM\""], "C2").unwrap_err();
    assert!(why.contains("Missing copybook C2"), "{why}");
    let expanded = ["--dialect", "MF", "-I", &inc, "--cobcpy", both, "--directives", "COPYSEARCH\"RM-EXPANDED\""];
    assert_eq!(ran(&expanded, "C2"), ok("c2"));
    assert_eq!(ran(&expanded, "RT"), ok("root"));
    let why = ran(&expanded, "IC").unwrap_err();
    assert!(why.contains("COPY IC: not supported:") && why.contains("GUID-FBE3DF53"), "{why}");
    // GnuCOBOL: the current folder, -I, COBCPY; the library under the folders of COBCPY too.
    let gc = ["--dialect", "GC", "-I", &inc, "--cobcpy", both];
    assert_eq!(ran(&gc, "IC"), ok("inc"));
    assert_eq!(ran(&gc, "CC"), ok("c1"));
    assert_eq!(ran(&gc, "C2"), ok("c2"));
    assert_eq!(ran(&gc, "RT"), ok("root"));
    assert_eq!(ran(&gc, "LX"), ok("c1L"));
    // EXEC SQL INCLUDE of OpenESQL "is the same as the COBOL COPY" (HRDBRHESQL0J).
    f.write("d/SQL.cbl", &program("C2").replace("COPY C2.", "EXEC SQL INCLUDE C2 END-EXEC."));
    let (out, messages, code) = run_in(&f.0, &["run", "--preprocess", "--dialect", "MF", "--sql", "openesql", "--cobcpy", both], &f.0.join("d/SQL.cbl"));
    assert!(code == Some(0) && out.trim() == "c2", "{code:?} {out} {messages}");
    f.write("d/SQLSI.cbl", &program("SI").replace("COPY SI.", "EXEC SQL INCLUDE SI END-EXEC."));
    for (version, tag) in [("MF", "d"), ("MF:VC-2.3-U2", "inc")] {
        let (out, messages, code) = run_in(&f.0, &["run", "--preprocess", "--dialect", version, "--rules", "MF", "--sql", "openesql", "-I", &inc], &f.0.join("d/SQLSI.cbl"));
        assert!(code == Some(0) && out.trim() == tag, "{version}: {code:?} {out} {messages}");
    }
    // IBM does not read COBCPY.
    assert!(ran(&["--dialect", "IBM", "--cobcpy", both], "C2").unwrap_err().contains("Missing copybook C2"));
    // A project: relative to its folder, "" the folder itself, after the copybook paths.
    f.write("cobaltite.toml", "[project]\nname = \"cobcpy\"\nsources = [\"d\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n\n[copybooks]\nexpand = true\npaths = [\"inc\"]\ncobcpy = [\"c1\", \"\"]\n");
    let project = |name: &str| {
        let (out, messages, code) = run_in(&f.0.join("d"), &["run", "--project", f.0.to_str().unwrap()], Path::new(&format!("P{name}.cbl")));
        if code == Some(0) && !messages.contains("opybook") { Ok(out.trim().to_string()) } else { Err(format!("{code:?} {out} {messages}")) }
    };
    assert_eq!(project("SI"), ok("d"));
    assert_eq!(project("IC"), ok("inc"));
    assert_eq!(project("CC"), ok("c1"));
    assert_eq!(project("RT"), ok("root"));
    assert!(project("C2").unwrap_err().contains("Missing copybook C2"));
}

/// Names of Micro Focus with a folder, and COBCPY: before Object COBOL 4.1 its folders count ("Copy Path-name", system-reference-1-45
/// of COBOL for UNIX, HP MPE/iX 5.0), from it on only the folder in the name (5.6.1 and 5.6.2 of cycomp of Object COBOL 4.1;
/// HHBUCHCOMP0D of 2.1 to 11.0). Nothing runs where it is refused.
#[test]
fn names_with_folders_and_cobcpy_by_version_hhbuchcomp0d() {
    let f = Folder::new("folder-cobcpy", &[("PROG.cbl", &custrec("\"SUB/BOOK\"")), ("cobcpy/SUB/BOOK.cpy", CUSTREC)]);
    let run = |version: &str| run_in(&f.0, &["run", "--preprocess", "--dialect", version, "--rules", "MF", "--cobcpy", "cobcpy"], Path::new("PROG.cbl"));
    let (out, messages, code) = run("MF:COBOL-3.2");
    assert!(code == Some(0) && out.trim() == "low", "{code:?} {out} {messages}");
    for version in ["MF:OC-4.1", "MF:SX-2.2", "MF:VC-2.3-U2", "MF"] {
        let (out, messages, code) = run(version);
        assert!(code != Some(0) && out.is_empty() && messages.contains("BOOK.cpy is there, which is not taken: a name with a folder is looked for only in that folder"), "{version}: {code:?} {out} {messages}");
    }
}

/// COPYDIR of Micro Focus, from 11.0 on (nge1742953117033): one folder each, "accumulative", "searched in addition to those specified by
/// the COPYPATH directive, with the list of COPYDIR directories being searched first". Where the order of HHBUCHCOMP0D, which does not
/// name it, leaves two copybooks, neither is taken.
#[test]
fn copydir_before_copypath_nge1742953117033() {
    let program = |before: &str, copy: &str| {
        format!(
            "{before}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       {copy}.\n       PROCEDURE DIVISION.\n           DISPLAY C-ITEM.\n           STOP RUN.\n"
        )
    };
    let item = |tag: &str| format!("       01 C-ITEM PIC X(5) VALUE \"{tag}\".\n");
    let f = Folder::new("copydir", &[("empty/x", "")]);
    for (path, tag) in [
        ("d1/ONE.cpy", "d1"),
        ("d1/TWO.cpy", "d1"),
        ("d2/TWO.cpy", "d2"),
        ("d2/LAST.cpy", "d2"),
        ("d1/PATH.cpy", "d1"),
        ("c1/PATH.cpy", "c1"),
        ("c1/ONLY.cpy", "c1"),
        ("d1/OWN.cpy", "d1"),
        ("s/OWN.cpy", "s"),
        ("d1/INC.cpy", "d1"),
        ("inc/INC.cpy", "inc"),
        ("a b/SPACE.cpy", "space"),
        ("d1/sub/BOOK.cpy", "sub"),
        ("d1/L/LIB.cpy", "lib"),
        ("d1/L/BOTH.cpy", "lib"),
        ("d1/BOTH.cpy", "d1"),
        ("d1/EXT.zzz", "zzz"),
        ("RT.cpy", "root"),
        ("d1/RT.cpy", "d1"),
        ("s/SAME.cpy", "same"),
        ("s/L/KEEP.cpy", "keep"),
    ] {
        f.write(path, &item(tag));
    }
    for name in ["ONE", "TWO", "LAST", "PATH", "ONLY", "OWN", "INC", "SPACE", "RT", "SAME", "EXT"] {
        f.write(&format!("s/P{name}.cbl"), &program("", &format!("COPY {name}")));
    }
    f.write("s/PLIB.cbl", &program("", "COPY LIB OF L"));
    f.write("s/PONEOFL.cbl", &program("", "COPY ONE OF L"));
    f.write("s/PKEEP.cbl", &program("", "COPY KEEP OF L"));
    f.write("s/PBOTH.cbl", &program("", "COPY BOTH OF L"));
    f.write("s/PSUB.cbl", &program("", "COPY \"sub/BOOK.cpy\""));
    let ran = |options: &[&str], name: &str| {
        let (out, messages, code) = run_in(&f.0, &[&["run", "--preprocess", "--dialect"], options].concat(), &f.0.join("s").join(format!("P{name}.cbl")));
        if code == Some(0) && !messages.contains("opybook") && !messages.contains("not supported") { Ok(out.trim().to_string()) } else { Err(format!("{code:?} [{out}] {messages}")) }
    };
    let ok = |tag: &str| Ok::<String, String>(tag.to_string());
    let given = |directives: &'static str, more: &[&'static str], name: &str| ran(&[&["MF", "--directives", directives], more].concat(), name);
    // A refusal, before which nothing ran.
    let refused = |result: Result<String, String>, parts: &[&str]| {
        // The messages have the separator of the system.
        let why = result.unwrap_err().replace('\\', "/");
        assert!(why.contains("[]") && !why.starts_with("Some(0)") && parts.iter().all(|p| why.contains(p)), "{parts:?}: {why}");
    };

    // Alone; before COPYPATH and COBCPY, which are still searched.
    assert_eq!(given("COPYDIR\"d1\"", &[], "ONE"), ok("d1"));
    assert!(given("NOCOPYDIR", &[], "ONE").unwrap_err().contains("Missing copybook ONE"));
    assert_eq!(given("COPYDIR\"d1\" COPYPATH\"c1\"", &[], "PATH"), ok("d1"));
    assert_eq!(given("COPYPATH\"c1\" COPYDIR\"d1\"", &[], "PATH"), ok("d1"));
    assert_eq!(given("COPYDIR\"d1\"", &["--cobcpy", "c1"], "PATH"), ok("d1"));
    assert_eq!(given("COPYDIR\"d1\" COPYPATH\"c1\"", &[], "ONLY"), ok("c1"));
    assert_eq!(given("COPYDIR\"d1\"", &["--cobcpy", "c1"], "ONLY"), ok("c1"));
    // Accumulative, in the order given; NOCOPYDIR empties the list.
    assert_eq!(given("COPYDIR\"d1\" COPYDIR\"d2\"", &[], "TWO"), ok("d1"));
    assert_eq!(given("COPYDIR\"d2\" COPYDIR\"d1\"", &[], "TWO"), ok("d2"));
    assert_eq!(given("COPYDIR\"d1\" COPYDIR\"d2\"", &[], "LAST"), ok("d2"));
    assert!(given("COPYDIR\"d1\" NOCOPYDIR", &[], "TWO").unwrap_err().contains("Missing copybook TWO"));
    assert_eq!(given("COPYDIR\"d1\" NOCOPYDIR COPYDIR\"d2\"", &[], "TWO"), ok("d2"));
    // Absolute, in parentheses, with a space, not there, and with an extension of COPYEXT.
    let absolute = format!("COPYDIR\"{}\"", f.0.join("d1").display());
    assert_eq!(ran(&["MF", "--directives", &absolute], "ONE"), ok("d1"));
    assert_eq!(given("COPYDIR(d1)", &[], "ONE"), ok("d1"));
    assert_eq!(given("COPYDIR\"a b\"", &[], "SPACE"), ok("space"));
    assert_eq!(given("COPYDIR\"gone\" COPYDIR\"d1\"", &[], "ONE"), ok("d1"));
    assert_eq!(given("COPYDIR\"d1\" COPYEXT\"zzz\"", &[], "EXT"), ok("zzz"));

    // Against the folder of the program and the copybook paths: no page tells the order.
    let place = "no page tells whether the folders of COPYDIR come before the folder of the program and the copybook paths";
    refused(given("COPYDIR\"d1\"", &[], "OWN"), &["COPY OWN: not supported:", "s/OWN.cpy", "d1/OWN.cpy", place, "nge1742953117033, HHBUCHCOMP0D"]);
    refused(given("COPYDIR\"d1\"", &["-I", "inc"], "INC"), &["COPY INC: not supported:", "inc/INC.cpy", "d1/INC.cpy", place]);
    assert_eq!(given("COPYDIR\"d1\" NOCOPYDIR", &[], "OWN"), ok("s"));
    // One file by both.
    assert_eq!(given("COPYDIR\"s\"", &[], "SAME"), ok("same"));
    assert_eq!(given("COPYDIR\"./inc\"", &["-I", "inc"], "INC"), ok("inc"));

    // One folder which is a copybook path and in COBCPY or COPYPATH too: the order against the copybook path is not told all the same.
    let c1 = f.0.join("c1").display().to_string();
    let c1 = c1.as_str();
    let of_c1 = format!("COPYDIR\"d1\" COPYPATH\"{c1}\"");
    for (directives, more) in [
        ("COPYDIR\"d1\"", &["-I", "c1", "--cobcpy", "c1"][..]),
        ("COPYDIR\"d1\"", &["-I", c1, "--cobcpy", c1]),
        ("COPYDIR\"d1\"", &["-I", "c1", "--cobcpy", c1]),
        ("COPYDIR\"d1\" COPYPATH\"c1\"", &["-I", "c1"]),
        (of_c1.as_str(), &["-I", c1]),
    ] {
        let in_both = |name: &str| ran(&[&["MF", "--directives", directives][..], more].concat(), name);
        refused(in_both("PATH"), &["COPY PATH: not supported:", "c1/PATH.cpy", "d1/PATH.cpy", place]);
        assert_eq!(in_both("ONLY"), ok("c1"), "{directives} {more:?}");
    }

    // Whether the library is a folder under them is not known: refused where one of them has the copybook, right in it or in the library.
    assert_eq!(given("COPYDIR\"d1\"", &[], "ONEOFL").map_err(|e| e.contains("whether the library of COPY is a folder under those of COPYDIR")), Err(true));
    refused(given("COPYDIR\"d1\"", &[], "BOTH"), &["d1/BOTH.cpy", "d1/L/BOTH.cpy", "no page tells whether the library of COPY is a folder under those of COPYDIR"]);
    for folder in ["COPYDIR\"d1\"", "COPYDIR\"s\""] {
        assert_eq!(given(folder, &[], "KEEP"), ok("keep"), "{folder}");
    }
    refused(given("COPYDIR\"d1\"", &[], "LIB"), &["d1/L/LIB.cpy", "no page tells whether the library of COPY is a folder under those of COPYDIR"]);
    // A name with a folder is looked for only there (HHBUCHCOMP0D).
    refused(given("COPYDIR\"d1\"", &[], "SUB"), &["a name with a folder is looked for only in that folder"]);

    // COPYSEARCH"RM": the current folder; "RM-EXPANDED": the others too.
    let rm = "no page tells whether \"RM\", which looks in the current folder, looks in those of COPYDIR too (GUID-FBE3DF53, nge1742953117033)";
    refused(given("COPYSEARCH\"RM\" COPYDIR\"d1\"", &[], "RT"), &["RT.cpy", "d1/RT.cpy", rm]);
    refused(given("COPYSEARCH\"RM\" COPYDIR\"d1\"", &[], "ONE"), &["the current folder has none", "d1/ONE.cpy", rm]);
    assert_eq!(given("COPYSEARCH\"RM\" COPYDIR\"d2\"", &[], "RT"), ok("root"));
    assert_eq!(given("COPYSEARCH\"RM-EXPANDED\" COPYDIR\"d1\"", &["--cobcpy", "c1"], "PATH"), ok("d1"));
    refused(given("COPYSEARCH\"RM-EXPANDED\" COPYDIR\"d1\"", &[], "RT"), &["RT.cpy", "d1/RT.cpy", place]);

    // $SET, for the COPY statements after it.
    let set = |name: &str, text: &str| {
        f.write(&format!("s/P{name}.cbl"), text);
        ran(&["MF"], name)
    };
    assert_eq!(set("SET", &program("      $SET COPYDIR\"d1\"\n", "COPY ONE")), ok("d1"));
    assert_eq!(set("SET2", &program("      $SET COPYDIR\"d1\"\n      $SET COPYDIR\"d2\"\n", "COPY LAST")), ok("d2"));
    let between = "COPY ONLY1.\n      $SET NOCOPYDIR COPYDIR\"d2\"\n       COPY TWO";
    f.write("d1/ONLY1.cpy", "       01 FIRST-ITEM PIC X.\n");
    assert_eq!(set("SET3", &program("      $SET COPYDIR\"d1\"\n", between)), ok("d2"));
    let after = "COPY ONE.\n      $SET COPYDIR\"d1\"\n       01 X PIC X";
    assert!(set("SET4", &program("", after)).unwrap_err().contains("Missing copybook ONE"));

    // cobol.dir of the current folder, as the other directives.
    f.write("cobol.dir", "COPYDIR(d1)\n");
    assert_eq!(ran(&["MF"], "ONE"), ok("d1"));
    std::fs::remove_file(f.0.join("cobol.dir")).unwrap();

    // GnuCOBOL and IBM have no such directive: nothing is looked for in its folder.
    for dialect in ["GC", "IBM"] {
        assert!(ran(&[dialect], "SET").unwrap_err().contains("Missing copybook ONE"), "{dialect}");
    }

    // What it does not take: refused before anything runs.
    for (directives, reason) in [
        ("COPYDIR\"$CPY\"", "with a $ in it"),
        ("COPYDIR\"\"", "without a folder"),
        ("COPYDIR\" \"", "without a folder"),
        ("COPYDIR\"d1;d2\"", "with a list, as it \"Specifies a single directory\""),
    ] {
        refused(given(directives, &[], "SAME"), &["COPYDIR", reason, "nge1742953117033"]);
    }
    // `java` reads the same copybooks as `run` (compiled programs: tests/compile/copydir-mf.cbl), and writes nothing where it is refused.
    let java = |more: &[&str], name: &str| run_in(&f.0, &[&["java", "--preprocess", "--dialect", "MF"][..], more].concat(), Path::new(&format!("s/P{name}.cbl")));
    let (of_dir, messages, code) = java(&["--directives", "COPYDIR\"d1\"", "--cobcpy", "c1"], "PATH");
    assert!(code == Some(0) && of_dir.contains("class "), "{code:?} {messages}");
    assert_eq!(of_dir, java(&["-I", "d1"], "PATH").0);
    assert_ne!(of_dir, java(&["-I", "c1"], "PATH").0);
    let (out, messages, code) = java(&["--directives", "COPYDIR\"d1\""], "OWN");
    assert!(code != Some(0) && out.is_empty() && messages.contains(place), "{code:?} {out} {messages}");
    // Before 11.0 it is no directive.
    for version in ["MF:VC-10.0", "MF:VC-2.1"] {
        let result = ran(&[version, "--rules", "MF", "--directives", "COPYDIR\"d1\""], "ONE").unwrap_err();
        assert!(result.contains("[]") && result.contains("COPYDIR"), "{version}: {result}");
    }
    assert_eq!(ran(&["MF:VC-11.0", "--rules", "MF", "--directives", "COPYDIR\"d1\""], "ONE"), ok("d1"));
}

/// `EXEC SQL INCLUDE` of OpenESQL "is the same as the COBOL COPY statement" (HRDBRHESQL0J): the folders of COPYDIR (nge1742953117033) too.
#[test]
fn copydir_for_sql_include_hrdbrhesql0j_nge1742953117033() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n           EXEC SQL INCLUDE BOOK END-EXEC.\n       PROCEDURE DIVISION.\n           DISPLAY C-ITEM.\n           STOP RUN.\n";
    let item = |tag: &str| format!("       01 C-ITEM PIC X(4) VALUE \"{tag}\".\n");
    let f = Folder::new("copydir-sql", &[("s/P.cbl", program), ("d1/BOOK.cpy", &item("d1")), ("c1/BOOK.cpy", &item("c1"))]);
    let ran = |sql: &str, directives: &str| run_in(&f.0, &["run", "--preprocess", "--dialect", "MF", "--sql", sql, "--directives", directives], Path::new("s/P.cbl"));
    let (out, messages, code) = ran("openesql", "COPYDIR\"d1\" COPYPATH\"c1\"");
    assert!(code == Some(0) && out.trim() == "d1", "{code:?} {out} {messages}");
    // Pro*COBOL reads its INCLUDE itself, before the compiler with its directives.
    let (out, messages, code) = ran("oracle", "COPYDIR\"d1\"");
    assert!(code != Some(0) && out.is_empty() && messages.contains("BOOK"), "{code:?} {out} {messages}");
    // Another file beside the program, or in a copybook path: no page tells which comes first (UCB012).
    let place = "no page tells whether the folders of COPYDIR come before the folder of the program and the copybook paths";
    let refused = |more: &[&str], other: &str| {
        let args = [&["run", "--preprocess", "--dialect", "MF", "--sql", "openesql", "--directives", "COPYDIR\"d1\""][..], more].concat();
        let (out, messages, code) = run_in(&f.0, &args, Path::new("s/P.cbl"));
        let messages = messages.replace('\\', "/");
        let is_told = ["EXEC SQL INCLUDE BOOK: not supported:", other, "d1/BOOK.cpy", place].iter().all(|p| messages.contains(p));
        assert!(code != Some(0) && out.is_empty() && is_told, "{more:?}: {code:?} {out} {messages}");
    };
    refused(&["-I", "c1"], "c1/BOOK.cpy");
    f.write("s/BOOK.cpy", &item("s"));
    refused(&[], "s/BOOK.cpy");
    std::fs::remove_file(f.0.join("s/BOOK.cpy")).unwrap();
    // With COPYSEARCH"RM" too.
    let (out, messages, code) = ran("openesql", "COPYSEARCH\"RM\" COPYDIR\"d1\"");
    assert!(code != Some(0) && out.is_empty() && messages.contains("looks in those of COPYDIR too"), "{code:?} {out} {messages}");
}

/// Copybooks by the directives and variables of files: COPYPATH in `directives.mf` with the folder of the root, by the pattern which the source
/// matches (chw1776857187575 and syf1742953090009 of Visual COBOL 12.0), COPYPATH with colons between its folders on UNIX from 10.0 on
/// (avm1743378378012_1 of 10.0, mtq1742953117195_1 of 11.0 and 12.0), and `set COBCPY=...` of cobopt and COBOPT, for UNIX alone, which comes before a
/// COBCPY given otherwise, with a warning (10.2.2.1.2 of cycobc, Server Express 4.0 SP2; system-reference-1-39 of COBOL for UNIX).
#[test]
fn copybooks_by_directives_mf_and_cobopt_chw1776857187575_avm1743378378012_1_mtq1742953117195_1_system_reference_1_39() {
    let item = |value: &str| CUSTREC.replace("low", value);
    let (one, two, both) = (item("one"), item("two"), item("own"));
    let program = custrec("CUSTREC");
    let f = Folder::new(
        "directives-mf",
        &[
            ("a/PA.cbl", &program),
            ("b/PB.cbl", &program),
            ("c1/CUSTREC.cpy", &one),
            ("c2/CUSTREC.cpy", &two),
            ("c2/OWN.cpy", &both),
            ("d/POWN.cbl", &custrec("OWN")),
            ("unix.toml", UNIX),
            ("windows.toml", &UNIX.replace("\"unix\"", "\"windows\"").replace("unix-mf", "windows-mf")),
            ("empty/x", ""),
            ("system/etc/x", ""),
        ],
    );
    // What the last one told on standard error.
    let warned = std::cell::RefCell::new(String::new());
    let ran = |options: &[&str], variables: &[(&str, &str)]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        for name in ["COBDIR", "COBOPT", "MFCROW_DISABLE", "MFCROW_CONFIG", "ORACLE_HOME"] {
            command.env_remove(name);
        }
        let out = command.envs(variables.iter().copied()).current_dir(&f.0).args(options).output().unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_string();
        *warned.borrow_mut() = text(&out.stderr);
        if out.status.success() { Ok(text(&out.stdout)) } else { Err(format!("{} {}", text(&out.stdout), text(&out.stderr))) }
    };
    let ok = |value: &str| Ok::<String, String>(value.to_string());
    let given = |rules: &'static str, more: &[&'static str], file: &'static str| [&["run", "--preprocess", "--dialect", "MF", "--rules", rules][..], more, &[file]].concat();

    // COPYPATH, its folders apart by colons and by semicolons.
    for separator in [":", ";"] {
        let list = format!("COPYPATH(c1{separator}c2)");
        assert_eq!(ran(&["run", "--preprocess", "--dialect", "MF", "--rules", "unix.toml", "--directives", &list, "d/POWN.cbl"], &[]), ok("own"), "{list}");
        assert_eq!(ran(&["run", "--preprocess", "--dialect", "MF", "--rules", "unix.toml", "--directives", &list, "a/PA.cbl"], &[]), ok("one"), "{list}");
    }
    for (dialect, rules, list, why) in [
        ("MF:VC-9.0", "unix.toml", "COPYPATH(c1:c2)", "with a : in its list, which parts the folders on UNIX alone, from 10.0 on"),
        ("MF", "windows.toml", "COPYPATH(c1:c2)", "with a : in its list, which parts the folders on UNIX alone, from 10.0 on"),
        ("MF", "MF", "COPYPATH(c1:c2)", "and the rules do not tell the platform"),
        ("MF", "unix.toml", "COPYPATH(c1::c2)", "with an empty folder in its list"),
        ("MF", "unix.toml", "COPYPATH(c1:)", "with an empty folder in its list"),
    ] {
        let error = ran(&["run", "--preprocess", "--dialect", dialect, "--rules", rules, "--directives", list, "a/PA.cbl"], &[]).unwrap_err();
        assert!(error.contains("not supported: ") && error.contains(why), "{dialect} {rules} {list}: {error}");
    }
    assert_eq!(ran(&["run", "--preprocess", "--dialect", "MF:VC-9.0", "--rules", "unix.toml", "--directives", "COPYPATH(c1;c2)", "d/POWN.cbl"], &[]), ok("own"));

    // cobopt and COBOPT.
    let set = |value: &str| format!("set COBCPY={value}\n");
    f.write("system/etc/cobopt", &set("empty:c2"));
    let system = f.0.join("system");
    let cobdir = ("COBDIR", system.to_str().unwrap());
    let is_warned = |by: &str| {
        let told = warned.borrow();
        let line = "cobopt has the line `set COBCPY=empty:c2`, so the folders of COBCPY are ";
        told.lines().filter(|l| l.starts_with("warning: ") && l.contains(line) && l.contains(&format!("not those of {by}, "))).count() == 1
    };
    let is_silent = || !warned.borrow().contains("COBCPY");
    assert_eq!(ran(&given("unix.toml", &[], "a/PA.cbl"), &[cobdir]), ok("two"));
    assert!(is_silent());
    assert_eq!(ran(&given("unix.toml", &["--cobcpy", "c1"], "a/PA.cbl"), &[cobdir]), ok("two"));
    assert!(is_warned("--cobcpy"), "{}", warned.borrow());
    // The same in the documents (docs/using/json.md).
    for command in ["run", "check"] {
        let arguments = [&[command, "--json"][..], &given("unix.toml", &["--cobcpy", "c1"], "a/PA.cbl")[1..]].concat();
        let document: serde_json::Value = serde_json::from_str(&ran(&arguments, &[cobdir]).unwrap()).unwrap();
        let told: Vec<_> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.dialect.cobcpy-replaced").collect();
        assert!(is_warned("--cobcpy") && told.len() == 1 && told[0]["position"].is_null(), "{document}");
        assert!(told[0]["text"].as_str().unwrap().contains("`set COBCPY=empty:c2`"), "{}", told[0]);
    }
    assert_eq!(ran(&given("unix.toml", &["--cobcpy", "empty", "--cobcpy", "c2"], "a/PA.cbl"), &[cobdir]), ok("two"));
    assert!(is_silent());
    // With COPYPATH the compiler does not look in COBCPY.
    assert_eq!(ran(&given("unix.toml", &["--cobcpy", "c1", "--directives", "COPYPATH(c1)"], "a/PA.cbl"), &[cobdir]), ok("one"));
    assert!(is_silent());
    assert_eq!(ran(&given("unix.toml", &[], "a/PA.cbl"), &[cobdir, ("COBOPT", "set COBCPY=c1")]), ok("one"));
    assert_eq!(ran(&given("windows.toml", &["--cobcpy", "c1"], "a/PA.cbl"), &[cobdir]), ok("one"));
    assert!(is_silent());
    let help = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("--help").output().unwrap();
    let help = String::from_utf8_lossy(&[help.stdout, help.stderr].concat()).split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(help.contains("A line `set COBCPY=...` in cobopt or COBOPT of Micro Focus on UNIX counts in place of these, with a warning."), "{help}");
    let why = ran(&given("unix.toml", &["--cobcpy", "c1"], "a/PA.cbl"), &[("COBOPT", "set COBCPY=$HOME/c1")]).unwrap_err();
    assert!(why.contains("COPY CUSTREC: not supported: the environment variable COBOPT has the line `set COBCPY=$HOME/c1`, but its value has a $ or quotes"), "{why}");
    // Such a line stops only what depends on it: not where a later one sets COBCPY, where a folder before COBCPY has the copybook, where nothing is
    // copied, nor where COBCPY is not looked in, with COPYPATH (HRCDRHCDIRCQ) and COPYSEARCH"RM" (GUID-FBE3DF53).
    let untold = ("COBOPT", "set COBCPY=$HOME/c1");
    f.write("untold/etc/cobopt", "set COBCPY=$HOME/c1\n");
    let of_file = f.0.join("untold");
    let of_file = ("COBDIR", of_file.to_str().unwrap());
    f.write("e/CUSTREC.cpy", &item("own"));
    f.write("e/PE.cbl", &program);
    f.write("e/NONE.cbl", &custrec("X").replace("       COPY X.\n", CUSTREC));
    f.write("HERE.cpy", &item("rm"));
    f.write("e/HERE.cbl", &custrec("HERE"));
    f.write("e/SET.cbl", &format!("      $SET COPYSEARCH\"RM\"\n{}", custrec("HERE")));
    assert_eq!(ran(&given("unix.toml", &[], "a/PA.cbl"), &[of_file, ("COBOPT", "set COBCPY=c1")]), ok("one"));
    for variable in [untold, of_file] {
        for (more, file, value) in [
            (&["--directives", "COPYPATH(c1)"][..], "a/PA.cbl", "one"),
            (&["--directives", "COPYSEARCH\"RM\""], "e/HERE.cbl", "rm"),
            (&[], "e/SET.cbl", "rm"),
            (&[], "e/PE.cbl", "own"),
            (&["-I", "c2"], "a/PA.cbl", "two"),
            (&[], "e/NONE.cbl", "low"),
        ] {
            assert_eq!(ran(&given("unix.toml", more, file), &[variable]), ok(value), "{variable:?} {more:?} {file}");
        }
        for (more, file) in [(&[][..], "a/PA.cbl"), (&["--directives", "NOCOPYPATH"], "a/PA.cbl"), (&["--directives", "COPYSEARCH\"RM-EXPANDED\""], "a/PA.cbl")] {
            let why = ran(&given("unix.toml", more, file), &[variable]).unwrap_err();
            assert!(why.contains("COPY CUSTREC: not supported: ") && why.contains("has the line `set COBCPY=$HOME/c1`, but its value has a $ or quotes"), "{variable:?} {more:?}: {why}");
        }
    }
    // INCLUDE of OpenESQL looks where COPY does (HRDBRHESQL0J).
    let include = custrec("X").replace("COPY X.", "EXEC SQL INCLUDE CUSTREC END-EXEC.");
    f.write("a/SQL.cbl", &include);
    f.write("e/SQL.cbl", &include);
    let why = ran(&given("unix.toml", &["--sql", "openesql"], "a/SQL.cbl"), &[untold]).unwrap_err();
    assert!(why.contains("EXEC SQL INCLUDE CUSTREC: not supported: the environment variable COBOPT has the line"), "{why}");
    assert_eq!(ran(&given("unix.toml", &["--sql", "openesql"], "e/SQL.cbl"), &[untold]), ok("own"));
    // Where it is not known whether the copybook paths or COBCPY come first, one of the copybook paths is not taken: before 2.1 (6.6.1 of cycomp of
    // Server Express 4.0 SP2), also for a name with a folder before Object COBOL 4.1 (system-reference-1-45), and with COPYSEARCH"RM-EXPANDED"
    // (GUID-FBE3DF53). One of the first folder is.
    f.write("c2/SUB/BOOK.cpy", &two);
    f.write("a/SUB.cbl", &custrec("\"SUB/BOOK\""));
    let (old, expanded) = ("the manual of this version names only the folder of the program and COBCPY", "COPYSEARCH\"RM-EXPANDED\" adds COBCPY to \"RM\"");
    let rm = ["--directives", "COPYSEARCH\"RM-EXPANDED\""];
    let esql = [&rm[..], &["--sql", "openesql"]].concat();
    for (dialect, more, file, taken, order) in [
        ("MF:SX-4.0-SP2", &[][..], "a/PA.cbl", "e/PE.cbl", old),
        ("MF:COBOL-3.2", &[][..], "a/SUB.cbl", "e/PE.cbl", old),
        ("MF", &rm[..], "a/PA.cbl", "e/HERE.cbl", expanded),
        ("MF", &esql[..], "a/SQL.cbl", "e/HERE.cbl", expanded),
    ] {
        let with_paths = |file: &str, variables: &[(&str, &str)]| ran(&[&["run", "--preprocess", "--dialect", dialect, "--rules", "unix.toml", "-I", "c2"][..], more, &[file]].concat(), variables);
        assert_eq!(with_paths(file, &[]), ok("two"), "{dialect} {more:?} {file}");
        let why = with_paths(file, &[untold]).unwrap_err();
        assert!(why.contains("has the line `set COBCPY=$HOME/c1`, but its value has a $ or quotes") && why.contains(" of the copybook paths is not taken, as ") && why.contains(order), "{dialect} {more:?} {file}: {why}");
        assert_eq!(with_paths(taken, &[untold]), ok(if taken == "e/PE.cbl" { "own" } else { "rm" }), "{dialect} {more:?} {taken}");
    }
    for file in ["SQL.cbl", "SUB.cbl"] {
        std::fs::remove_file(f.0.join("a").join(file)).unwrap();
    }
    // `java` writes nothing.
    let to_java = |file: &'static str| ["java", "--preprocess", "--dialect", "MF", "--rules", "unix.toml", file];
    assert!(ran(&to_java("e/PE.cbl"), &[untold]).unwrap().contains("class "));
    let why = ran(&to_java("a/PA.cbl"), &[untold]).unwrap_err();
    assert!(why.contains("COPY CUSTREC: not supported: the environment variable COBOPT has the line `set COBCPY=$HOME/c1`") && !why.contains("class "), "{why}");
    f.write("cobaltite.toml", "[project]\nsources = [\"a\", \"b\"]\n\n[source]\ndialect = \"mf\"\nrules = [\"unix.toml\"]\n\n[copybooks]\ncobcpy = [\"c1\"]\n");
    let project = |command: &'static str, file: &'static str| [command, "--project", ".", file];
    assert_eq!(ran(&project("run", "a/PA.cbl"), &[]), ok("one"));
    assert!(is_silent());
    assert_eq!(ran(&project("run", "a/PA.cbl"), &[cobdir]), ok("two"));
    assert!(is_warned("`cobcpy` in cobaltite.toml"), "{}", warned.borrow());
    // Once, whatever the number of sources.
    for command in [&["check", "--project", ".", "a/PA.cbl", "b/PB.cbl"][..], &["analyze", "--project", ".", "-o", "graph"]] {
        ran(command, &[cobdir]).unwrap();
        assert!(is_warned("`cobcpy` in cobaltite.toml"), "{command:?}: {}", warned.borrow());
    }
    // The graph has a copybook which such a line stops as one which was not found, not that of the `cobcpy` of the project.
    for (folder, variables, book) in [("graph-told", &[][..], "copybook:c1/CUSTREC.cpy"), ("graph-untold", &[untold][..], "copybook:?CUSTREC")] {
        ran(&["analyze", "--project", ".", "-o", folder, "--compress", "none"], variables).unwrap();
        let graph = std::fs::read_to_string(f.0.join(folder).join("graph.ndjson")).unwrap();
        let books: Vec<&str> = graph.split('"').filter(|t| t.starts_with("copybook:")).collect();
        assert!(!books.is_empty() && books.iter().all(|b| *b == book), "{folder}: {books:?}");
    }

    // directives.mf: each source by its own pattern, alone and in a project.
    f.write("directives.mf", "@root\n[a/*.cbl]\nCOPYPATH(${root.dir}c1)\n[b/*.cbl]\nCOPYPATH(${root.dir}c2)\n");
    for (file, value) in [("a/PA.cbl", "one"), ("b/PB.cbl", "two")] {
        assert_eq!(ran(&given("unix.toml", &[], file), &[]), ok(value));
        assert_eq!(ran(&project("run", file), &[]), ok(value));
        assert_eq!(ran(&project("check", file), &[]).map(|_| ()), Ok(()));
        // Another COPYPATH after it counts.
        assert_eq!(ran(&given("unix.toml", &["--directives", "COPYPATH(c1)"], file), &[]), ok("one"));
    }
    let why = ran(&["check", "--preprocess", "--dialect", "MF", "--rules", "unix.toml", "a/PA.cbl", "b/PB.cbl"], &[]).unwrap_err();
    assert!(why.contains("other directives than") && why.contains("so give them separately or in a project"), "{why}");
    assert_eq!(ran(&["check", "--project", ".", "a/PA.cbl", "b/PB.cbl"], &[]).map(|_| ()), Ok(()));

    // A file which only a line `set MFCROW_CONFIG` of COBOPT names is for the sources of a project by their patterns too (pby1745568686328).
    std::fs::remove_file(f.0.join("directives.mf")).unwrap();
    f.write("directives.debug.mf", "[a/*.cbl]\nNOLIST\n");
    let debug = [("COBOPT", "set MFCROW_CONFIG=debug")];
    assert_eq!(ran(&project("run", "b/PB.cbl"), &debug), ok("one"));
    let why = ran(&project("run", "a/PA.cbl"), &debug).unwrap_err();
    assert!(why.contains("directives.debug.mf gives directives for ") && why.contains("PA.cbl, but neither it nor one in a folder above is marked @root"), "{why}");
}

/// A program which shows what its copybook has.
fn custrec(copy: &str) -> String {
    format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY {copy}.\n       PROCEDURE DIVISION.\n           DISPLAY CUST-ITEM.\n           STOP RUN.\n")
}

const CUSTREC: &str = "       01 CUST-ITEM PIC X(3) VALUE \"low\".\n";

/// Rules for programs of Micro Focus on UNIX, where names match in their case.
const UNIX: &str = "format = 1\nname = \"unix-mf\"\nextends = [\"MF\"]\nplatform = \"unix\"\n";

/// What is said of `COPY custrec` where only custrec.cpy is there.
const LOOKED_FOR: &str = "Missing copybook custrec; looked for as CUSTREC, as names without quotation marks are converted to upper case with NOFOLDCOPYNAME, the default (HRLHLHCOMP02). For files in lower case set FOLDCOPYNAME\"LOWER\"; or write the name in quotation marks, in the letters of the file";

/// The cobaltite.toml of docs/using/copybooks.md, with these directives.
fn custrec_project(directives: &str) -> String {
    format!("[project]\nname = \"custrec\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\nrules = [\"unix.toml\"]\ndirectives = [{directives}]\n\n[copybooks]\npaths = [\"copy\"]\n")
}

/// FOLDCOPYNAME"LOWER" (HRCDRHCDIR3G) counts from every place where directives are given: the command line, the project, cobol.dir in
/// the folder of the project and in the current one, and $SET. Without it `COPY custrec` looks for CUSTREC (HRLHLHCOMP02), and the
/// message says what to set. Its syntax needs a value: without one, or with another, it is refused at each place.
#[test]
fn foldcopyname_from_every_place_hrcdrhcdir3g() {
    let f = Folder::new("fold-places", &[("src/PROG.cbl", &custrec("custrec")), ("src/LITERAL.cbl", &custrec("\"custrec\"")), ("copy/custrec.cpy", CUSTREC), ("unix.toml", UNIX)]);
    let given = ["run", "--preprocess", "--dialect", "MF", "--rules", "unix.toml", "-I", "copy"];
    let alone = |more: &[&str], file: &str| run_in(&f.0, &[&given[..], more].concat(), Path::new(file));
    let project = |file: &str| run_in(&f.0, &["run", "--project", "."], Path::new(file));
    let ran = |(out, messages, code): (String, String, Option<i32>), place: &str| assert!(code == Some(0) && out.trim() == "low", "{place}: {code:?} {out} {messages}");
    let refused = |(out, messages, code): (String, String, Option<i32>), why: &str, place: &str| assert!(code != Some(0) && out.is_empty() && messages.contains(why), "{place}: {code:?} {out} {messages}");

    // Nowhere. A name in quotation marks is taken as written.
    refused(alone(&[], "src/PROG.cbl"), LOOKED_FOR, "nowhere");
    ran(alone(&[], "src/LITERAL.cbl"), "a literal");
    let wrong = |given: &str| format!("not supported: the option {given}, as it needs a value, FOLDCOPYNAME\"UPPER\" or FOLDCOPYNAME\"LOWER\" (HRCDRHCDIR3G)");
    let (no_value, no_case) = (wrong("FOLDCOPYNAME"), wrong("FOLDCOPYNAME\"MIXED\""));

    // The command line.
    ran(alone(&["--directives", "FOLDCOPYNAME\"LOWER\""], "src/PROG.cbl"), "--directives");
    ran(alone(&["--directives", "FOLDCOPYNAME(LOWER)"], "src/PROG.cbl"), "--directives, in parentheses");
    refused(alone(&["--directives", "FOLDCOPYNAME"], "src/LITERAL.cbl"), &no_value, "--directives");
    refused(alone(&["--directives", "FOLDCOPYNAME\"MIXED\""], "src/LITERAL.cbl"), &no_case, "--directives");

    // The project.
    f.write("cobaltite.toml", &custrec_project(""));
    refused(project("src/PROG.cbl"), LOOKED_FOR, "a project without it");
    f.write("cobaltite.toml", &custrec_project("'FOLDCOPYNAME\"LOWER\"'"));
    ran(project("src/PROG.cbl"), "cobaltite.toml");
    // After DIALECT"MF", which sets NOFOLDCOPYNAME and COPYEXT"cbl,CPY,": custrec.cpy needs its extension too (HRCDRHCDIRB7).
    f.write("cobaltite.toml", &custrec_project("'DIALECT\"MF\"', 'FOLDCOPYNAME\"LOWER\"'"));
    refused(project("src/PROG.cbl"), "Missing copybook custrec", "cobaltite.toml, after DIALECT");
    f.write("cobaltite.toml", &custrec_project("'DIALECT\"MF\"', 'COPYEXT\"cpy\"', 'FOLDCOPYNAME\"LOWER\"'"));
    ran(project("src/PROG.cbl"), "cobaltite.toml, after DIALECT, with COPYEXT");
    f.write("cobaltite.toml", &custrec_project("'FOLDCOPYNAME'"));
    refused(project("src/LITERAL.cbl"), &no_value, "cobaltite.toml");

    // cobol.dir, of the project and of the current folder.
    f.write("cobaltite.toml", &custrec_project(""));
    f.write("cobol.dir", "FOLDCOPYNAME\"LOWER\"\n");
    ran(project("src/PROG.cbl"), "cobol.dir of the project");
    ran(alone(&[], "src/PROG.cbl"), "cobol.dir of the current folder");
    f.write("cobol.dir", "FOLDCOPYNAME\n");
    refused(project("src/LITERAL.cbl"), &no_value, "cobol.dir of the project");
    refused(alone(&[], "src/LITERAL.cbl"), &no_value, "cobol.dir of the current folder");
    std::fs::remove_file(f.0.join("cobol.dir")).unwrap();

    // The source.
    f.write("src/SET.cbl", &format!("      $SET FOLDCOPYNAME\"LOWER\"\n{}", custrec("custrec")));
    ran(alone(&[], "src/SET.cbl"), "$SET");
    f.write("src/SET.cbl", &format!("      $SET FOLDCOPYNAME\n{}", custrec("\"custrec\"")));
    refused(alone(&[], "src/SET.cbl"), &no_value, "$SET");
}

/// One cobaltite.toml with FOLDCOPYNAME"LOWER" (HRCDRHCDIR3G) serves every command: each finds custrec.cpy with it, and without it none
/// does. `--json` has the message as `check.preprocessing.problem`.
#[test]
fn foldcopyname_of_a_project_in_every_command_hrcdrhcdir3g() {
    let f = Folder::new("fold-commands", &[("src/PROG.cbl", &custrec("custrec")), ("copy/custrec.cpy", CUSTREC), ("unix.toml", UNIX)]);
    let command = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&f.0).args(args).args(["--project", "."]).output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
    };
    let read = |name: &str| std::fs::read_to_string(f.0.join(name)).unwrap();
    let native = native::options();
    if let Err(why) = &native {
        eprintln!("Skipped: compile: {why}.");
    }
    for (directives, is_found) in [("'FOLDCOPYNAME\"LOWER\"'", true), ("", false)] {
        f.write("cobaltite.toml", &custrec_project(directives));
        for args in [&["check", "src/PROG.cbl"][..], &["check", "--json", "src/PROG.cbl"], &["lint", "src/PROG.cbl"], &["lint", "--json", "src/PROG.cbl"], &["run", "src/PROG.cbl"], &["java", "src/PROG.cbl"]] {
            let (out, messages, code) = command(args);
            let all = format!("{out}{messages}");
            assert_eq!(all.contains("Missing copybook custrec"), !is_found, "{args:?}: {code:?} {all}");
            if args.contains(&"--json") {
                let document: serde_json::Value = serde_json::from_str(&out).unwrap();
                let of_copybooks: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("Missing copybook")).collect();
                assert_eq!(of_copybooks.len(), usize::from(!is_found), "{args:?}: {document}");
                assert!(of_copybooks.iter().all(|d| d["id"] == "check.preprocessing.problem" && d["text"].as_str().unwrap().contains(LOOKED_FOR)), "{args:?}: {document}");
            }
            match args[0] {
                "run" => assert_eq!((code == Some(0), out.trim()), (is_found, if is_found { "low" } else { "" }), "{messages}"),
                "java" => assert_eq!((code == Some(0), out.is_empty()), (is_found, !is_found), "{messages}"),
                _ => {}
            }
        }
        if let Ok(options) = native {
            let program = f.0.join(if cfg!(windows) { "prog.exe" } else { "prog" });
            let mut args = vec!["compile"];
            args.extend(options.iter().map(String::as_str));
            args.extend(["src/PROG.cbl", "-o", program.to_str().unwrap()]);
            let (out, messages, code) = command(&args);
            assert_eq!((code == Some(0), program.exists()), (is_found, is_found), "{out}{messages}");
            assert_eq!(messages.contains("Missing copybook custrec"), !is_found, "{messages}");
            if is_found {
                let ran = Command::new(&program).current_dir(&f.0).output().unwrap();
                assert_eq!(String::from_utf8(ran.stdout).unwrap().trim(), "low");
                std::fs::remove_file(&program).unwrap();
            }
        }
        let (_, messages, code) = command(&["export", "-o", "out"]);
        assert_eq!(code, Some(0), "{messages}");
        assert_eq!(read("out/copybooks.csv").contains("copy/custrec.cpy"), is_found, "{}", read("out/copybooks.csv"));
        assert_eq!(read("out/missing-copybooks.csv").lines().count(), if is_found { 1 } else { 2 }, "{}", read("out/missing-copybooks.csv"));
        let (found, messages, _) = command(&["find", "copybooks", "PROG"]);
        assert_eq!(found.contains("copy/custrec.cpy"), is_found, "{found}{messages}");
        let graph = if is_found { "graph-found" } else { "graph-missing" };
        let (_, messages, code) = command(&["analyze", "-o", graph, "--compress", "none"]);
        assert_eq!(code, Some(0), "{messages}");
        assert_eq!(read(&format!("{graph}/graph.ndjson")).contains("copy/custrec.cpy"), is_found, "{messages}");
    }
}

/// What docs/using/copybooks.md says besides, for Micro Focus:
/// - Folders below a copybook path are not looked in; `-I` with a folder which is not there is an error.
/// - `extensions` of `[copybooks]` does not count for COPY, only COPYEXT does (HRCDRHCDIR27).
/// - EXEC SQL INCLUDE of Pro*COBOL does not follow FOLDCOPYNAME, which is for COPY (HRCDRHCDIR3G).
/// - Without --preprocess the copybooks are not read, and nothing runs.
#[test]
fn folders_and_extensions_of_a_project_hrcdrhcdir27() {
    let f = Folder::new("fold-besides", &[("src/PROG.cbl", &custrec("\"custrec\"")), ("copy/below/custrec.cpy", CUSTREC), ("unix.toml", UNIX)]);
    let given = ["run", "--preprocess", "--dialect", "MF", "--rules", "unix.toml"];
    let alone = |more: &[&str]| run_in(&f.0, &[&given[..], more].concat(), Path::new("src/PROG.cbl"));
    let (out, messages, code) = alone(&["-I", "copy"]);
    assert!(code != Some(0) && out.is_empty() && messages.contains("Missing copybook \"custrec\""), "{code:?} {out} {messages}");
    let (out, messages, code) = alone(&["-I", "copy/below"]);
    assert!(code == Some(0) && out.trim() == "low", "{code:?} {out} {messages}");
    let (out, messages, code) = alone(&["-I", "copy/below", "-I", "not-there"]);
    assert!(code != Some(0) && out.is_empty() && messages.contains("not-there"), "{code:?} {out} {messages}");

    let (out, messages, code) = run_in(&f.0, &["run", "--dialect", "MF", "--rules", "unix.toml", "-I", "copy/below"], Path::new("src/PROG.cbl"));
    assert!(code != Some(0) && out.is_empty() && messages.contains("something is missing here: COPY"), "{code:?} {out} {messages}");

    f.write("copy/custrec.inc", CUSTREC);
    let project = |directives: &str| {
        f.write("cobaltite.toml", &(custrec_project(directives) + "extensions = [\"inc\"]\n"));
        run_in(&f.0, &["run", "--project", "."], Path::new("src/PROG.cbl"))
    };
    let (out, messages, code) = project("");
    assert!(code != Some(0) && out.is_empty() && messages.contains("Missing copybook \"custrec\""), "{code:?} {out} {messages}");
    let (out, messages, code) = project("'COPYEXT\"cpy,inc\"'");
    assert!(code == Some(0) && out.trim() == "low", "{code:?} {out} {messages}");

    f.write("copy/HostRec.cob", CUSTREC);
    f.write("src/SQL.cbl", &custrec("X").replace("COPY X.", "    EXEC SQL INCLUDE HostRec END-EXEC."));
    let (out, messages, code) = run_in(&f.0, &[&given[..], &["--sql", "oracle", "-I", "copy", "--directives", "FOLDCOPYNAME\"LOWER\""]].concat(), Path::new("src/SQL.cbl"));
    assert!(code == Some(0) && out.trim() == "low", "{code:?} {out} {messages}");
}

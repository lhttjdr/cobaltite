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
    for mf in [&["--dialect", "MF"][..], &["--dialect", "MF:4.0", "--rules", "MF"]] {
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
    for version in ["MF:2.1", "MF:2.3U2", "MF:18", "MF:3.0"] {
        let given = ["--dialect", version, "--rules", "MF", "-I", &inc, "--cobcpy", both];
        assert_eq!(ran(&given, "SI"), ok("inc"), "{version}");
        assert_eq!(ran(&given, "IC"), ok("inc"), "{version}");
        assert_eq!(ran(&given, "CC"), ok("c1"), "{version}");
    }
    // Before 2.1: the copybook paths against COBCPY are not known, unless only one has the copybook.
    let old = ["--dialect", "MF:SX4.0SP2", "--rules", "MF", "-I", &inc, "--cobcpy", both];
    assert_eq!(ran(&old, "SI"), ok("d"));
    assert_eq!(ran(&old, "C2"), ok("c2"));
    let why = ran(&old, "IC").unwrap_err();
    assert!(why.contains("COPY IC: not supported:") && why.contains("Server Express 4.0 SP2"), "{why}");
    // COPYPATH in place of COBCPY, from 2.3 Update 2 on.
    let copypath = format!("COPYPATH\"{c2}\"");
    for version in ["MF", "MF:2.3U2"] {
        let given = ["--dialect", version, "--rules", "MF", "--cobcpy", &c1, "--directives", &copypath];
        assert_eq!(ran(&given, "CC"), ok("c2"), "{version}");
        assert!(ran(&given, "O1").unwrap_err().contains("Missing copybook O1"), "{version}");
    }
    let two = format!("COPYPATH\"{c2};{c1}\"");
    assert_eq!(ran(&["--dialect", "MF", "--directives", &two], "O1"), ok("c1"));
    // Up to 2.3 Update 1 it does nothing for native code: COBCPY counts.
    assert_eq!(ran(&["--dialect", "MF:2.3U1", "--rules", "MF", "--cobcpy", &c1, "--directives", &copypath], "CC"), ok("c1"));
    // NOCOPYPATH: COBCPY again, or no folder; taken where both give the same file.
    let no = ["--dialect", "MF", "--cobcpy", &c1, "--directives", "NOCOPYPATH"];
    assert_eq!(ran(&no, "SI"), ok("d"));
    let why = ran(&no, "O1").unwrap_err();
    assert!(why.contains("COPY O1: not supported:") && why.contains("NOCOPYPATH") && why.contains("HRCDRHCDIRCQ"), "{why}");
    assert!(ran(&["--dialect", "MF", "--directives", "NOCOPYPATH"], "O1").unwrap_err().contains("Missing copybook O1"));
    // COPYPATH($COBCPY), the default each edition writes: the folders of COBCPY, as without it.
    for version in ["MF", "MF:2.3U2"] {
        let given = ["--dialect", version, "--rules", "MF", "--cobcpy", &c1, "--directives", "COPYPATH($COBCPY)"];
        assert_eq!(ran(&given, "CC"), ok("c1"), "{version}");
        assert_eq!(ran(&given, "O1"), ok("c1"), "{version}");
    }
    // Up to 2.3 Update 1, where it does nothing for native code, nothing of it is refused either.
    let empty = format!("COPYPATH\"{c2};;{c2}\"");
    for directives in ["COPYPATH\"$X\"", empty.as_str()] {
        assert_eq!(ran(&["--dialect", "MF:2.3U1", "--rules", "MF", "--cobcpy", &c1, "--directives", directives], "CC"), ok("c1"), "{directives}");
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
    for (version, tag) in [("MF", "d"), ("MF:2.3U2", "inc")] {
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

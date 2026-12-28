//! The examples of the user guide on copybooks (docs/using/copybooks.md; the same ones in the three languages): each
//! `cobaltite.toml`, `cobol.dir`, `$SET`, COPY and command is run as it is there, and the messages quoted are those of the program.

use std::path::PathBuf;
use std::process::Command;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/copybooks.md"),
    include_str!("../../../docs/zh/using/copybooks.md"),
    include_str!("../../../docs/ja/using/copybooks.md"),
];

/// The examples between fences, which have to be the same in the three languages, in their order.
fn examples() -> Vec<String> {
    let of = |page: &str| -> Vec<String> { page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect() };
    let [english, chinese, japanese] = PAGES.map(of);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english
}

/// The one example which has this text.
fn with(text: &str) -> String {
    let found: Vec<String> = examples().into_iter().filter(|e| e.contains(text)).collect();
    let [one] = &found[..] else { panic!("{text}: {found:?}") };
    one.clone()
}

/// What the table of messages quotes in the rows, in its first column, without the names of commands and COPY statements.
fn quoted() -> Vec<Vec<String>> {
    let of = |page: &str| -> Vec<Vec<String>> {
        let page = page.replace('\r', "");
        let table = page.split("\n\n").find(|p| p.contains("| `Missing copybook")).unwrap();
        let first = |row: &str| row.split(" | ").next().unwrap().split('`').skip(1).step_by(2).filter(|q| *q != "run").map(String::from).collect();
        table.lines().skip(2).map(first).collect()
    };
    let [english, chinese, japanese] = PAGES.map(of);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-copybooks-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Folder(dir)
    }

    fn write(&self, name: &str, text: &str) {
        let file = self.0.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn remove(&self, name: &str) {
        std::fs::remove_file(self.0.join(name)).unwrap();
    }

    /// Runs a command of the guide in this folder: its exit code, its output and its errors.
    fn command(&self, folder: &str, command: &str) -> (Option<i32>, String, String) {
        let mut words = command.split_whitespace().map(|w| w.replace('"', ""));
        assert_eq!(words.next().as_deref(), Some("cobaltite"), "{command}");
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(self.0.join(folder)).env_remove("COBCPY").output().unwrap();
        (out.status.code(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    }

    /// The command as it is in the guide finds the copybook; with `run` in place of `check` the program shows its item.
    fn finds(&self, folder: &str, command: &str, place: &str) {
        let checked = self.command(folder, command);
        assert_eq!((checked.0, checked.1.as_str(), checked.2.as_str()), (Some(0), "", ""), "{place}: {command}");
        let (code, out, errors) = self.command(folder, &command.replace(" check ", " run "));
        assert_eq!((code, out.trim()), (Some(0), "found"), "{place}: {command}: {errors}");
    }

    /// Nothing runs, and the errors have this message of the guide, whose left out parts are "…".
    fn tells(&self, command: &str, message: &str) {
        let (code, out, errors) = self.command("", &command.replace(" check ", " run "));
        assert!(code != Some(0) && out.is_empty(), "{command}: {code:?} {out} {errors}");
        let mut rest = errors.as_str();
        for piece in message.split('…').map(str::trim).filter(|p| !p.is_empty()) {
            rest = rest.split_once(piece).unwrap_or_else(|| panic!("{command}: {piece}: {errors}")).1;
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A program with this COPY, which shows the item of the copybook.
fn program(copy: &str) -> String {
    format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{copy}\
         \x20      PROCEDURE DIVISION.\n           DISPLAY CUST-ITEM.\n           STOP RUN.\n"
    )
}

const BOOK: &str = "       01 CUST-ITEM PIC X(5) VALUE \"found\".\n";
const CUSTREC: &str = "           COPY custrec.\n";
const PROJECT: &str = "cobaltite check --project . src/PROG.cbl";

/// The project of the guide with `COPY custrec` and custrec.cpy in lower case, for UNIX.
fn project(name: &str) -> Folder {
    let folder = Folder::new(name);
    folder.write("src/PROG.cbl", &program(CUSTREC));
    folder.write("copy/custrec.cpy", BOOK);
    folder.write("unix.toml", &with("platform = \"unix\""));
    folder
}

/// That of the guide, with these directives.
fn settings(directives: &str) -> String {
    let all = with("paths = [\"copy\"]\n");
    assert!(all.contains("directives = ['FOLDCOPYNAME\"LOWER\"']\n"), "{all}");
    all.replace("directives = ['FOLDCOPYNAME\"LOWER\"']\n", directives)
}

/// FOLDCOPYNAME (HRCDRHCDIR3G) in each place which the guide names, and what wins; after DIALECT"MF", which sets
/// COPYEXT"cbl,CPY," (HRCDRHCDIRB7), with COPYEXT.
#[test]
fn foldcopyname_in_each_place_hrcdrhcdir3g_hrcdrhcdirb7() {
    let f = project("places");
    let commands: Vec<String> = examples().into_iter().filter(|e| e.starts_with("cobaltite check ")).collect();
    let [in_project, alone] = &commands[..] else { panic!("{commands:?}") };
    assert_eq!(in_project.trim(), PROJECT);
    f.finds("", alone, "the command line");
    let without = alone.replace("--directives \"FOLDCOPYNAME(LOWER)\" ", "");
    assert_ne!(*alone, without);
    f.tells(&without, "Missing copybook custrec; looked for as CUSTREC");

    f.write("cobaltite.toml", &settings("directives = ['FOLDCOPYNAME\"LOWER\"']\n"));
    f.finds("", in_project, "cobaltite.toml");
    let dialect = with("DIALECT\"MF\"");
    f.write("cobaltite.toml", &settings(&dialect));
    f.finds("", in_project, "after DIALECT");
    f.write("cobaltite.toml", &settings(&dialect.replace(", 'COPYEXT\"cpy,cbl\"'", "")));
    f.tells(in_project, "Missing copybook custrec; tried with the extensions of COPYEXT\"cbl,CPY,\"");

    // cobol.dir, of the project and of the current folder; cobaltite.toml and $SET win over it.
    let cobol_dir = examples().into_iter().find(|e| e.trim() == "FOLDCOPYNAME\"LOWER\"").unwrap();
    f.write("cobol.dir", &cobol_dir);
    f.write("cobaltite.toml", &settings(""));
    f.finds("", in_project, "cobol.dir of the project");
    f.finds("", &without, "cobol.dir of the current folder");
    f.write("cobaltite.toml", &settings("directives = ['FOLDCOPYNAME\"UPPER\"']\n"));
    f.tells(in_project, "Missing copybook custrec");
    let set = with("$SET FOLDCOPYNAME");
    f.write("src/PROG.cbl", &(set + &program(CUSTREC)));
    f.finds("", in_project, "$SET");
    f.remove("cobol.dir");
    f.finds("", &without, "$SET alone");
}

/// `[[override]]` for a folder whose programs need FOLDCOPYNAME"UPPER" (HRCDRHCDIR3G).
#[test]
fn foldcopyname_for_some_folders_hrcdrhcdir3g() {
    let f = project("override");
    f.write("src/old/OLD.cbl", &program("           COPY \"oldrec\".\n"));
    f.write("copy/OLDREC.cpy", BOOK);
    let old = "cobaltite check --project . src/old/OLD.cbl";
    f.write("cobaltite.toml", &with("paths = [\"copy\"]\n"));
    f.tells(old, "Missing copybook \"oldrec\"");
    f.write("cobaltite.toml", &format!("{}\n{}", with("paths = [\"copy\"]\n"), with("[[override]]")));
    f.finds("", PROJECT, "src");
    f.finds("", old, "src/old");
}

/// The `$SET COPYDIR` of the guide (nge1742953117033): its folder comes before COBCPY; another file in a copybook path is refused with the
/// message of the table, and the remedy, that folder as COBCPY, is taken.
#[test]
fn copydir_in_the_source_nge1742953117033() {
    let f = project("copydir");
    f.write("src/PROG.cbl", &(with("$SET COPYDIR") + &program(CUSTREC)));
    f.write("copy/new/custrec.cpy", BOOK);
    f.write("copy/custrec.cpy", &BOOK.replace("found", "other"));
    let config = settings("directives = ['FOLDCOPYNAME\"LOWER\"']\n");
    f.write("cobaltite.toml", &config.replace("paths = [\"copy\"]", "cobcpy = [\"copy\"]"));
    f.finds("", PROJECT, "before COBCPY");
    f.write("cobaltite.toml", &config);
    f.tells(PROJECT, "it is … by one reading and … by the other");
    f.remove("copy/custrec.cpy");
    f.finds("", PROJECT, "only there");
}

/// A name with a folder is looked for only in that folder (HHBUCHCOMP0D): the library in its place, or another current folder.
#[test]
fn a_name_with_a_folder_hhbuchcomp0d() {
    let f = Folder::new("folder");
    let mut files = Vec::new();
    for line in with("copy/SUB/BOOK.cpy").lines() {
        let (file, copy) = line.split_once(' ').unwrap_or((line, ""));
        files.push(file.to_string());
        match file.rsplit_once('.').unwrap().1 {
            "toml" => f.write(file, &settings("")),
            "cbl" => f.write(file, &program(&format!("           {}\n", copy.trim()))),
            _ => f.write(file, BOOK),
        }
    }
    assert_eq!(files, ["project/cobaltite.toml", "project/src/PROG.cbl", "project/copy/SUB/BOOK.cpy"]);
    f.write("project/unix.toml", &with("platform = \"unix\""));

    let (code, out, errors) = f.command("project", &PROJECT.replace(" check ", " run "));
    assert!(code != Some(0) && out.is_empty() && errors.replace('\\', "/").contains("copy/SUB/BOOK.cpy is there, which is not taken: a name with a folder is looked for only in that folder"), "{code:?} {out} {errors}");
    let elsewhere = with("cd ");
    let (cd, command) = elsewhere.split_once('\n').unwrap();
    f.finds(cd.strip_prefix("cd ").unwrap(), command, "from the folder which has SUB");
    f.write("project/src/PROG.cbl", &program(&with("COPY BOOK OF")));
    f.finds("project", PROJECT, "a library");
}

/// COPYEXT for other extensions (HRCDRHCDIR27), and the complete project, whose second folder is outside of it.
#[test]
fn extensions_and_the_complete_project_hrcdrhcdir27() {
    let f = project("extensions");
    let copyext = with("COPYEXT\"cpy,CPY,inc\"");
    for file in ["custrec.CPY", "custrec.inc"] {
        std::fs::remove_dir_all(f.0.join("copy")).unwrap();
        f.write(&format!("copy/{file}"), BOOK);
        f.write("cobaltite.toml", &settings("directives = ['FOLDCOPYNAME\"LOWER\"']\n"));
        f.tells(PROJECT, "Missing copybook custrec");
        f.write("cobaltite.toml", &settings(&copyext));
        f.finds("", PROJECT, file);
    }

    // Files all in upper case, for UNIX and without a platform.
    std::fs::remove_dir_all(f.0.join("copy")).unwrap();
    f.write("copy/CUSTREC.CPY", BOOK);
    for rules in ["unix.toml", "MF"] {
        let settings = |directives: &str| settings(directives).replace("unix.toml", rules);
        f.write("cobaltite.toml", &settings(""));
        f.tells(PROJECT, "custrec");
        f.write("cobaltite.toml", &settings("directives = ['COPYEXT\"CPY,CBL\"']\n"));
        f.finds("", PROJECT, rules);
    }

    let f = Folder::new("complete");
    f.write("app/unix.toml", &with("platform = \"unix\""));
    f.write("app/cobaltite.toml", &with("[project]"));
    f.write("app/src/PROG.cbl", &program(CUSTREC));
    f.write("app/src/OTHER.cbl", &program("           COPY other.\n").replace("PROG.", "OTHER."));
    f.write("app/copy/custrec.cpy", BOOK);
    f.write("shared/copy/other.inc", BOOK);
    f.finds("app", PROJECT, "copy");
    f.finds("app", "cobaltite check --project . src/OTHER.cbl", "../shared/copy");
    for option in ["--directives FOLDCOPYNAME(LOWER)", "--rules unix.toml", "-I copy"] {
        let (code, out, errors) = f.command("app", &format!("cobaltite check --project . {option} src/PROG.cbl"));
        assert!(code != Some(0) && out.is_empty() && !errors.is_empty(), "{option}: {code:?} {out} {errors}");
    }
}

/// Each message of the table, in a program which gets it, and the list of the missing copybooks of a project.
#[test]
fn the_messages_of_the_table_hrlhlhcomp02_hrcdrhcdir3g_hhbuchcomp0d() {
    let rows = quoted();
    assert_eq!(rows.len(), 8, "{rows:?}");
    let f = project("messages");
    let copy = |statement: &str| f.write("src/PROG.cbl", &program(&format!("           COPY {statement}.\n")));
    let alone = "cobaltite check --dialect MF --rules unix.toml --preprocess -I copy src/PROG.cbl";

    f.tells(alone, &rows[0][0]);
    f.tells(&alone.replace("unix.toml", "MF"), &rows[1][0]);
    copy("\"CustRec\"");
    f.tells(alone, &rows[2][0]);
    copy("CUSTREC");
    f.tells(alone, &rows[2][1]);
    let with_directives = |given: &str| alone.replace("src/", &format!("--directives {given} src/"));
    f.finds("", &with_directives("FOLDCOPYNAME(LOWER)"), "a name in upper case with a file in lower case");
    // Before Server Express 4.0 DIALECT"MF" sets no COPYEXT (cyadir).
    let before_4_0 = with_directives("DIALECT(MF),FOLDCOPYNAME(LOWER)").replace("--dialect MF", "--dialect MF:SX-2.2");
    let (code, out, errors) = f.command("", &before_4_0);
    assert!(code == Some(0) && !format!("{out}{errors}").contains("custrec"), "{before_4_0}: {code:?} {out} {errors}");
    f.tells(&with_directives("DIALECT(MF)"), &rows[3][0]);
    copy("\"sub/custrec.cpy\"");
    f.write("copy/sub/custrec.cpy", BOOK);
    f.tells(alone, &rows[4][0]);
    f.tells(&with_directives("FOLDCOPYNAME"), &rows[5][0]);

    // Two files: with other extensions in two folders, and in COBCPY and a copybook path before 2.1.
    copy("\"two\"");
    f.write("copy/two.cpy", BOOK);
    f.write("other/two.cbl", BOOK);
    f.tells(&alone.replace("-I copy", "-I copy -I other"), &rows[6][0]);
    f.write("other/two.cpy", BOOK);
    f.remove("other/two.cbl");
    f.tells(&alone.replace("--dialect MF --rules unix.toml", "--dialect MF:SX-2.2 --rules MF").replace("-I copy", "-I copy --cobcpy other"), &rows[6][1]);

    copy("\"custrec\"");
    f.tells(&alone.replace("--preprocess ", ""), &rows[7][0]);

    f.write("cobaltite.toml", &settings(""));
    copy("custrec");
    let export = "cobaltite export --project . -o out";
    for page in PAGES {
        assert!(page.contains(export) && page.contains("`out/missing-copybooks.csv`"));
    }
    let (code, _, errors) = f.command("", export);
    assert_eq!(code, Some(0), "{errors}");
    let missing = std::fs::read_to_string(f.0.join("out/missing-copybooks.csv")).unwrap();
    assert!(missing.lines().count() == 2 && missing.to_lowercase().contains("custrec"), "{missing}");
}

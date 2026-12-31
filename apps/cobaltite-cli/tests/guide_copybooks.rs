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
        let first = |row: &str| row.split(" | ").next().unwrap().split('`').skip(1).step_by(2).filter(|q| !matches!(*q, "run" | "check")).map(String::from).collect();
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
        self.has((code, out, errors), code, message);
    }

    /// What a command gave has this exit status and this message.
    #[track_caller]
    fn has(&self, (code, out, errors): (Option<i32>, String, String), status: Option<i32>, message: &str) {
        assert_eq!(code, status, "{out}{errors}");
        let mut rest = errors.as_str();
        for piece in message.split('…').map(str::trim).filter(|p| !p.is_empty()) {
            rest = rest.split_once(piece).unwrap_or_else(|| panic!("{piece}: {errors}")).1;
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
    let commands: Vec<String> = examples().into_iter().filter(|e| e.starts_with("cobaltite check ") && e.contains("src/PROG.cbl")).collect();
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
    assert_eq!(rows.len(), 10, "{rows:?}");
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
    let not_read = alone.replace("--preprocess ", "");
    f.tells(&not_read, &rows[7][0]);
    let (_, _, errors) = f.command("", &not_read.replace(" check ", " run "));
    assert!(!errors.contains("preprocessing: "), "{errors}");
    f.has(f.command("", &not_read), Some(0), &rows[9][0]);
    copy("nowhere");
    f.tells(alone, &format!("preprocessing: Missing copybook nowhere … {}", rows[8][0]));
    copy("\"custrec\"");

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

/// The program of the guide whose copybook has the VALUE of an item (HRLHLHCOMP02): refused without `--preprocess`, with the message
/// quoted, by every command which runs programs, and `GOOD` with it. Then the other programs of its two tables: who is affected, with
/// each remedy, and what `check` and `lint` tell.
#[test]
fn a_copy_which_is_not_done_stops_the_program_hrlhlhcomp02_hrlhlhcomp03_hrcdrhcdir93() {
    let f = Folder::new("left");
    let state = with("ORDER-STATE PIC X(4) COPY");
    f.write("STATE.cbl", &state);
    f.write("VAL.CPY", &with("           VALUE \"GOOD\"."));
    let commands: Vec<String> = examples().into_iter().filter(|e| e.starts_with("cobaltite run ") && e.contains("STATE.cbl")).map(|c| c.trim().to_string()).collect();
    let [refused, runs] = &commands[..] else { panic!("{commands:?}") };
    let message = with("STATE.cbl:5:32: something is missing here");
    for command in [refused.clone(), refused.replace(" run ", " compile ") + " -o made", refused.replace(" run ", " java ") + " -o made"] {
        let (code, out, errors) = f.command("", &command);
        assert!(code == Some(1) && out.is_empty() && errors == message, "{command}: {code:?} {out}{errors}");
    }
    let good = |command: &str, shown: &str| {
        let (code, out, errors) = f.command("", command);
        assert!(code == Some(0) && out.trim() == shown, "{command}: {code:?} {out}{errors}");
    };
    good(runs, "GOOD");
    // In a project: `expand = false`, and without it.
    f.write("cobaltite.toml", "[project]\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\n\n[copybooks]\nexpand = false\n");
    let project = "cobaltite run --project . STATE.cbl";
    f.tells(project, message.trim());
    f.write("cobaltite.toml", "[project]\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\n");
    good(project, "GOOD");
    f.remove("cobaltite.toml");

    // The copybook is missing, copies itself, or is refused.
    for (copy, why) in [("\"NO.CPY\"", "Missing copybook"), ("\"SELF.CPY\"", "Recursive inclusion of copybook"), ("\"VAL.CPY\" REPLACING ==== BY ==A==", "not supported: COPY")] {
        f.write("SELF.CPY", "           VALUE \"GOOD\" COPY \"SELF.CPY\".\n");
        f.write("STATE.cbl", &state.replace("\"VAL.CPY\"", copy));
        f.tells(runs, &format!("preprocessing: {why} … something is missing here: COPY"));
    }

    // REPLACE, and REPLACE OFF alone.
    let replacing = |statement: &str| state.replace("       01 ORDER", &format!("           {statement}\n       01 ORDER")).replace("COPY \"VAL.CPY\"", "VALUE \"GOOD\"");
    f.write("STATE.cbl", &replacing("REPLACE ==GOOD-X== BY ==X==."));
    f.tells(refused, "something is missing here: REPLACE ==GOOD-X== BY ==X==.");
    good(runs, "GOOD");
    f.write("STATE.cbl", &replacing("REPLACE OFF."));
    good(refused, "GOOD");

    // A section of USE FOR DEBUGGING in a program without WITH DEBUGGING MODE.
    let section = |statement: &str| {
        let declaratives = format!("       DECLARATIVES.\n       D SECTION.\n           USE FOR DEBUGGING ON ALL PROCEDURES.\n       E.\n           {statement}\n       END DECLARATIVES.\n       M SECTION.\n       P.\n");
        replacing("").replace("       PROCEDURE DIVISION.\n", &format!("       PROCEDURE DIVISION.\n{declaratives}"))
    };
    f.write("STATE.cbl", &section("REPLACE ==GOOD-X== BY ==X==."));
    f.tells(refused, "something is missing here: REPLACE");
    good(runs, "GOOD");
    f.write("STATE.cbl", &section("COPY \"SHOWS.CPY\"."));
    f.write("SHOWS.CPY", "           DISPLAY \"not executed\".\n");
    f.tells(refused, "something is missing here: COPY \"SHOWS.CPY\".");
    good(runs, "GOOD");
    f.remove("SHOWS.CPY");
    f.tells(runs, "preprocessing: Missing copybook … something is missing here: COPY");

    // ++INCLUDE in a comment line.
    f.write("STATE.cbl", &replacing("").replace("           \n", "      *++INCLUDE MORE\n"));
    f.write("MORE.cpy", "       01 MORE PIC X.\n");
    let with_directives = |command: &str, given: &str| command.replace("--dialect MF", &format!("--dialect MF --directives {given}"));
    f.tells(&with_directives(refused, "PANVALET(2)"), "not supported: ++INCLUDE MORE");
    good(&with_directives(runs, "PANVALET(2)"), "GOOD");
    good(&with_directives(refused, "PANVALET(2),NOPANVALET-INCLUDES-IN-COMMENTS"), "GOOD");

    // The table of `check` and `lint`: what is told, or `None`, and the exit status.
    let program = |data: &str, name: &str| state.replace("       01 ORDER-STATE PIC X(4) COPY \"VAL.CPY\".\n", data).replace("ORDER-STATE", name);
    let copy = "       01 A PIC X COPY \"VAL.CPY\".\n";
    let (wrong, group) = ("           05 B PIC X.\n", "       01 G PIC X.\n           05 B PIC X.\n");
    for command in ["check", "lint"] {
        let given = refused.replace(" run ", &format!(" {command} "));
        let told = |source: String, status: i32, text: Option<&str>, not: &str| {
            f.write("STATE.cbl", &source);
            let (code, out, errors) = f.command("", &given);
            let all = out + &errors;
            assert!(code == Some(status) && text.is_none_or(|t| all.contains(t)) && !all.contains(not) && all.matches("not known here").count() == 1, "{given}: {code:?}\n{source}{all}");
        };
        told(program("       01 A COPY \"VAL.CPY\".\n", "A"), 0, None, "the length of A");
        told(program(copy, "NOPE"), 0, Some("uncertain: NOPE is not defined"), "problem: ");
        told(program(&format!("{wrong}{copy}"), "A"), 1, Some("problem: level 05 item without a level 01 item"), "uncertain: level");
        told(program(&format!("{copy}       77 C PIC X.\n{wrong}"), "A"), 0, Some("uncertain: level 05 item without a level 01 item"), "problem: ");
        for data in [format!("{copy}{group}"), format!("{group}{copy}")] {
            told(program(&data, "A"), 0, Some("uncertain: G cannot have a PICTURE clause"), "problem: ");
        }
        told(program(&format!("{copy}       01 UNUSED PIC X.\n"), "A"), 0, None, "DAT010");
    }
    f.write("STATE.cbl", &state);
    let (code, _, _) = f.command("", &refused.replace(" run ", " check --json --for run "));
    assert_eq!(code, Some(1));
}

/// The two places of a statement which was not read, with `check` and `lint`, by the option and in a
/// project: the message, the exit status, and what the table says to do.
#[test]
fn each_statement_which_was_not_read_is_told() {
    let f = Folder::new("not-read");
    let programs = [("PRICE", "MF", 1), ("STOCK", "MF", 0)];
    let commands = with("cobaltite check --dialect MF PRICE.cbl");
    let messages = with("PRICE.cbl: preprocessing: COPY MORE. in line 6");
    assert_eq!((commands.lines().count(), messages.lines().count()), (2, 2));
    f.write("MORE.cpy", "           \"B\".\n");
    for (((name, dialect, status), command), message) in programs.into_iter().zip(commands.lines()).zip(messages.lines()) {
        assert_eq!(command, format!("cobaltite check --dialect {dialect} {name}.cbl"));
        let source = with(&format!("PROGRAM-ID. {name}."));
        f.write(&format!("{name}.cbl"), &source);
        for given in [command.to_string(), command.replace(" check ", " lint ")] {
            let (code, out, errors) = f.command("", &given);
            let all = out + &errors;
            assert!(code == Some(status) && all.lines().filter(|l| *l == message).count() == 1, "{given}: {code:?} {all}");
            assert_eq!(all.contains("Incomplete parse"), name == "PRICE", "{given}: {all}");
            // With the copybooks nothing is left to tell.
            let (code, out, errors) = f.command("", &given.replace(" --dialect", " --preprocess --dialect"));
            assert!(code == Some(0) && !(out.clone() + &errors).contains("was not read"), "{given}: {code:?} {out}{errors}");
        }
        f.write("cobaltite.toml", &format!("[project]\nsources = [\".\"]\n\n[source]\ndialect = \"{}\"\n\n[copybooks]\nexpand = false\n", dialect.to_lowercase()));
        let (code, out, errors) = f.command("", &format!("cobaltite check --project . {name}.cbl"));
        assert!(code == Some(status) && (out.clone() + &errors).contains(message.split_once(": ").unwrap().1), "{name}: {code:?} {out}{errors}");
        f.remove("cobaltite.toml");
        let (code, out, errors) = f.command("", &format!("cobaltite run --preprocess --dialect {dialect} {name}.cbl"));
        assert_eq!((code, out.trim()), (Some(0), "RAN"), "{name}: {errors}");
    }
    // `run` refuses the REPLACE which was not done; -INC and ++INCLUDE have a message of their own.
    let (code, out, _) = f.command("", "cobaltite run --dialect MF STOCK.cbl");
    assert_eq!((code, out.as_str()), (Some(1), ""));
    f.write("LIB.cbl", &with("PROGRAM-ID. STOCK.").replace("       REPLACE ==:LEN:== BY ==4==.\n", "").replace("       PROCEDURE", "-INC NOPE\n       PROCEDURE"));
    let (code, out, errors) = f.command("", "cobaltite check --dialect MF LIB.cbl");
    let all = out + &errors;
    assert!(code == Some(0) && all.contains("not supported: -INC NOPE, as its file was not included") && !all.contains("was not read"), "{code:?} {all}");
}

/// COPY in a comment-entry (HRLHLHCOMP02, HRLHLHDDVS01; the pages of the others are in design/copy-replace.md): the example runs without its copybook and with
/// one whose text would end the comment, and `check` tells nothing; the dialects of the guide where it is a statement copy it.
#[test]
fn a_copy_in_a_comment_entry_hrlhlhcomp02() {
    let f = Folder::new("comment-entry");
    f.write("WRITER.cbl", &with("PROGRAM-ID. WRITER."));
    let command = with("cobaltite run --dialect IBM --preprocess WRITER.cbl").trim().to_string();
    let given = |options: &str| command.replace("--dialect IBM", options);
    let as_text = ["MF", "IBM", "ILE", "GC", "FUJITSU", "RM", "TANDEM", "ISO:1985"].map(|d| format!("--dialect {d}"));
    let as_statement = ["MF --directives OSVS", "MF --directives DOSVS", "ACU", "HITACHI", "ISO:2002"].map(|d| format!("--dialect {d}"));
    let no_book = "Missing copybook";
    for has_book in [false, true] {
        if has_book {
            f.write("WHO.cpy", "           J. DOE.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 W PIC X.\n");
        }
        let (code, out, errors) = f.command("", &command);
        assert_eq!((code, out.trim(), errors.as_str()), (Some(0), "RAN", ""));
        for options in as_text.iter().map(String::as_str).chain([""]) {
            for how in ["check --preprocess", "check"] {
                let (_, out, errors) = f.command("", &given(options).replace("run", how).replacen(" --preprocess WRITER", " WRITER", 1));
                let all = out + &errors;
                assert!(![no_book, "was not read"].iter().any(|t| all.contains(t)), "{options} {how}: {all}");
            }
        }
        for options in &as_statement {
            let (_, out, errors) = f.command("", &given(options).replace("run", "check"));
            assert_eq!((out.clone() + &errors).contains(no_book), !has_book, "{options}: {out}{errors}");
            let (_, out, errors) = f.command("", &given(options).replace("run", "check").replace(" --preprocess", ""));
            assert!((out.clone() + &errors).contains("COPY WHO. in line 3 was not read"), "{options}: {out}{errors}");
        }
    }
}

/// OLDCOPY (HRCDRHCDIR90): the example of the guide, after that of the vendor (zzo1742953059363), and each row of its table: the entry with
/// this copybook is refused with the message, by `run`, `compile` and `java`, and what the row writes instead runs.
#[test]
fn oldcopy_and_each_of_its_messages_hrcdrhcdir90_zzo1742953059363() {
    let f = Folder::new("oldcopy");
    f.write("PRODUCT.cbl", &with("01 PRODUCT-CODE COPY COPYPROD."));
    f.write("COPYPROD.cpy", &with("05 ITEM-NUMBER"));
    let command = with("PRODUCT.cbl");
    let (code, out, errors) = f.command("", command.trim());
    assert!(code == Some(0) && out.trim() == "SCREW00035" && PAGES.iter().all(|p| p.contains("`SCREW00035`")), "{code:?} {out}{errors}");

    let rows = |page: &str| -> Vec<Vec<Vec<String>>> {
        let page = page.replace('\r', "");
        let table = page.split("\n\n").find(|p| p.contains("| `a report group, not yet` |")).unwrap();
        let cells = |row: &str| row.trim_matches('|').split(" | ").map(|c| c.split('`').skip(1).step_by(2).map(String::from).collect()).collect();
        table.lines().skip(2).map(cells).collect()
    };
    let [english, chinese, japanese] = PAGES.map(rows);
    assert!(english.len() == 12 && english == chinese && english == japanese, "{english:?}");
    let placed = |l: &String| match l.as_bytes() {
        [b'$', ..] => format!("      {l}\n"),
        [b'0', b'1', ..] | [b'7', b'7', ..] => format!("       {l}\n"),
        _ => format!("           {l}\n"),
    };
    for row in &english {
        let [message, entry, member, instead] = &row[..] else { panic!("{row:?}") };
        let program = |entry: &[String]| {
            let entry: String = entry.iter().map(placed).collect();
            let (files, data) = match message[0].as_str() {
                m if m.contains("Screen") => ("", format!("       SCREEN SECTION.\n{entry}")),
                m if m.contains("report group") => (
                    "       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN \"f.txt\".\n",
                    format!("       FILE SECTION.\n       FD F REPORT IS R.\n       REPORT SECTION.\n       RD R.\n{entry}"),
                ),
                m if m.contains("of level 05 or") => ("", format!("       WORKING-STORAGE SECTION.\n       01 G.\n{entry}")),
                _ => ("", format!("       WORKING-STORAGE SECTION.\n       01 Y PIC X(4).\n{entry}")),
            };
            format!("      $SET OLDCOPY\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n{files}       DATA DIVISION.\n{data}       PROCEDURE DIVISION.\n           DISPLAY \"ran\".\n           GOBACK.\n")
        };
        f.write("M.cpy", &member.iter().map(placed).collect::<String>());
        f.write("ELEM.cpy", "       01 OLD PIC X(5).\n");
        f.write("P.cbl", &program(entry));
        for command in ["run", "compile", "java"] {
            let made = if command == "run" { "" } else { " -o made" };
            let (code, out, errors) = f.command("", &format!("cobaltite {command} --dialect MF --preprocess P.cbl{made}"));
            assert!(code == Some(1) && out.is_empty() && !f.0.join("made").exists(), "{command} {row:?}: {code:?} {out}{errors}");
            assert!(errors.contains("not supported: COPY M with OLDCOPY") && errors.contains(&message[0]), "{command} {row:?}: {errors}");
        }
        f.write("P.cbl", &program(instead));
        let (code, out, errors) = f.command("", "cobaltite run --dialect MF --preprocess P.cbl");
        assert!(code == Some(0) && out.trim() == "ran", "{row:?}: {code:?} {out}{errors}");
    }
}

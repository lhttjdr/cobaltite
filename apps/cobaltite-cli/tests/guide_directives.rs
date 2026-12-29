//! The examples of the user guide on directives which are refused (docs/using/directives.md; the same ones in the three languages):
//! each program and command is run as it is there, with its message and its remedies.

use std::path::PathBuf;
use std::process::Command;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/directives.md"),
    include_str!("../../../docs/zh/using/directives.md"),
    include_str!("../../../docs/ja/using/directives.md"),
];

/// The examples between fences, which have to be the same in the three languages, in their order.
fn examples() -> Vec<String> {
    let of = |page: &str| -> Vec<String> { page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect() };
    let [english, chinese, japanese] = PAGES.map(of);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english
}

/// The one example which starts with this text.
fn starting(text: &str) -> String {
    let mut found: Vec<String> = examples().into_iter().filter(|e| e.starts_with(text)).collect();
    // The same command can stand below two programs.
    found.sort();
    found.dedup();
    let [one] = &found[..] else { panic!("{text}: {found:?}") };
    one.clone()
}

/// The messages which the table has in its first column, the same in the three languages.
fn quoted() -> Vec<String> {
    let of = |page: &str| -> Vec<String> {
        let page = page.replace('\r', "");
        let table = page.split("\n\n").find(|p| p.contains("| --- |")).unwrap();
        table.lines().skip(2).map(|row| row.split('`').nth(1).unwrap().to_string()).collect()
    };
    let [english, chinese, japanese] = PAGES.map(of);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english
}

/// `text` with the one place which has `old` changed.
fn changed(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old}: {text}");
    text.replace(old, new)
}

/// `code`, which the text of the page has in each of the three languages.
fn quoted_in_text(code: &str) -> &str {
    assert!(PAGES.iter().all(|page| page.contains(&format!("`{code}`"))), "{code}");
    code
}

/// Whether a command which refuses a source ends so: `analyze` with 0, as it writes the export, whose manifest has the reason
/// (docs/ai/graph-export/README.md).
fn is_refusal(command: &str, code: Option<i32>) -> bool {
    (code == Some(0)) == command.starts_with("cobaltite analyze ")
}

/// That a text has this message of the guide, whose left out parts are "…". The paths in it have the separators of the system
/// and those which the test wrote, so `\` and `/` are one here.
#[track_caller]
fn has_pieces(text: &str, message: &str, what: &str) {
    let (all, message) = (text.replace('\\', "/"), message.replace('\\', "/"));
    let mut rest = all.as_str();
    for piece in message.split('…').map(str::trim).filter(|p| !p.is_empty()) {
        let Some((_, after)) = rest.split_once(piece) else { panic!("{what}: {piece}: {all}") };
        rest = after;
    }
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-directives-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// Runs a command of the guide in this folder: its exit code, its output and its errors.
    fn command(&self, command: &str) -> (Option<i32>, String, String) {
        self.command_with(command, None)
    }

    /// As `command`, with this COBDIR, or none.
    fn command_with(&self, command: &str, cobdir: Option<&str>) -> (Option<i32>, String, String) {
        self.command_in(command, &cobdir.map(|c| ("COBDIR", c)).into_iter().collect::<Vec<_>>())
    }

    /// As `command`, with these environment variables, and without the others which tell of files of directives.
    fn command_in(&self, command: &str, variables: &[(&str, &str)]) -> (Option<i32>, String, String) {
        let mut words = command.split_whitespace();
        assert_eq!(words.next(), Some("cobaltite"), "{command}");
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(&self.0).env_remove("COBDIR").env_remove("COBOPT").env_remove("MFCROW_DISABLE").env_remove("MFCROW_CONFIG").envs(variables.iter().copied()).output().unwrap();
        (out.status.code(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    }

    #[track_caller]
    fn shows(&self, command: &str, expected: &str) {
        let (code, out, errors) = self.command(command);
        assert_eq!((code, out.trim()), (Some(0), expected), "{command}: {errors}");
    }

    /// Nothing runs, and the errors have this message of the guide, whose left out parts are "…".
    #[track_caller]
    fn tells(&self, command: &str, message: &str) {
        let (code, out, errors) = self.command(command);
        assert!(code != Some(0) && out.is_empty(), "{command}: {code:?} {out} {errors}");
        has_pieces(&errors, message, command);
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Items with a PICTURE in a COMP-1 group with DIALECT"ACU" have two bytes (GUID-04C1CFF2, GUID-45C29E5B), and with COMP-1 on the item
/// itself the picture of the other one counts.
#[test]
fn comp_1_groups_with_dialect_acu_guid_45c29e5b() {
    let f = Folder::new("comp-1");
    let (program, command) = (starting("      $SET DIALECT\"ACU\""), starting("cobaltite run --dialect MF COUNTS.cbl"));
    for directives in ["DIALECT\"ACU\"", "COMP1\"BINARY\""] {
        f.write("COUNTS.cbl", &changed(&program, "DIALECT\"ACU\"", directives));
        f.shows(&command, starting("000000004").trim());
    }
    f.write("COUNTS.cbl", &changed(&program, "DIALECT\"ACU\" ", ""));
    f.shows(&command, "000000008");
    f.write("COUNTS.cbl", &changed(&program, "DIALECT\"ACU\"", "DIALECT\"RM\""));
    f.tells(&command, "not supported: running a program with DIALECT\"RM\"");
    let (head, rest) = program.split_once("       01 TOTALS COMP-1.\n").unwrap();
    let (_, procedure) = rest.split_once("       PROCEDURE DIVISION.\n").unwrap();
    f.write("COUNTS.cbl", &format!("{head}{}       PROCEDURE DIVISION.\n{procedure}", starting("       01 TOTALS.\n")));
    f.shows(&command, "000000010");
}

/// The record after a WRITE with FDCLEAR (HRCDRHCDIR35): it stays after an invalid key (HRLHLHPDFC0E), and without the directive always.
#[test]
fn the_record_after_a_write_with_fdclear_hrlhlhpdfc0e() {
    let f = Folder::new("fdclear");
    let (program, command) = (starting("      $SET FDCLEAR\n"), starting("cobaltite run --dialect MF ADDS.cbl"));
    f.write("ADDS.cbl", &program);
    f.shows(&command, starting("added: [").trim());
    f.write("ADDS.cbl", &changed(&program, "FDCLEAR", "DIALECT\"ENTCOBOL\" NOINDD NOOUTDD"));
    // It sets DEFAULTBYTE"00" (HRCDRHCDIRB5).
    f.shows(&command, "added: [\0\0\0\0\0\0\0\0]\nnot added: [A01SCREW]");
    f.write("ADDS.cbl", &changed(&program, "FDCLEAR", "NOFDCLEAR"));
    f.shows(&command, "added: [A01BOLTS]\nnot added: [A01SCREW]");
}

/// LEVEL78-PREC with AND beside another operator (chq1747658133654, the point UDT059): the message, the parentheses, and the
/// default, from left to right.
#[test]
fn level78_prec_with_logical_operators_chq1747658133654() {
    let f = Folder::new("level-78");
    let (program, command) = (starting("      $SET LEVEL78-PREC"), starting("cobaltite run --dialect MF:VC-11.0 MASKS.cbl"));
    f.write("MASKS.cbl", &program);
    f.tells(&command, starting("not supported: FLAG-MASK").trim());
    f.tells(&command, &quoted().into_iter().find(|m| m.contains("LEVEL78-PREC")).unwrap());
    let mixed = "       78 FLAG-MASK  VALUE 6 AND 3 + 1.\n";
    f.write("MASKS.cbl", &changed(&program, mixed, &starting("       78 FLAG-MASK  VALUE (6 AND 3) + 1.\n")));
    f.shows(&command, starting("66 3").trim());
    // NOT with an operator after its operand, and the form which the message names.
    f.write("MASKS.cbl", &changed(&program, mixed, "       78 FLAG-MASK  VALUE 6 AND NOT 3 AND 5.\n"));
    f.tells(&command, "and around NOT with the operator before it, as in (a AND NOT b) AND c");
    f.write("MASKS.cbl", &changed(&program, mixed, "       78 FLAG-MASK  VALUE (6 AND NOT 3) AND 5.\n"));
    f.shows(&command, "66 4");
    f.write("MASKS.cbl", &changed(&program, "      $SET LEVEL78-PREC\n", &starting("      $SET NOLEVEL78-PREC\n")));
    f.shows(&command, "132 3");
}

/// ODOSLIDE with a boolean data item after a variable-length table (GUID-653C3E8B, HRCDRHCDIR4N): the message, a record of its own,
/// the item before the table up to 4.0, and NOODOSLIDE. The other two messages of the table with the same program changed.
#[test]
fn odoslide_with_boolean_data_items_guid_653c3e8b_hrcdrhcdir4n() {
    let f = Folder::new("odoslide");
    let (program, command) = (starting("      $SET ODOSLIDE\n"), starting("cobaltite run --dialect MF FLAGS.cbl"));
    let (table, item) = ("          05 ITEM-CODE OCCURS 1 TO 3 DEPENDING ON N PIC X.\n", "          05 IS-PAID PIC 1.\n");
    let rows = quoted();
    let by_version = |version: &str| changed(&command, "--dialect MF", &format!("--dialect MF:{version} --rules MF"));

    f.write("FLAGS.cbl", &program);
    f.tells(&command, starting("not supported: IS-PAID, ").trim());
    f.tells(&command, &rows[0]);
    f.tells(&changed(&command, "run ", "run --unspecified unguaranteed "), &rows[0]);

    f.write("FLAGS.cbl", &changed(&program, item, &starting("       01 PAID-REC.\n")));
    for version in ["VC-2.1", "VC-4.0", "VC-5.0", "VC-11.0"] {
        f.shows(&by_version(version), "done");
    }
    f.shows(&command, "done");

    f.write("FLAGS.cbl", &changed(&changed(&program, item, ""), table, &format!("{item}{table}")));
    f.shows(&by_version("VC-4.0"), "done");
    for command in [by_version("VC-5.0"), command.clone()] {
        f.tells(&command, &rows[2]);
    }

    f.write("FLAGS.cbl", &changed(&program, "      $SET ODOSLIDE\n", &starting("      $SET NOODOSLIDE\n")));
    f.shows(&command, "done");
    f.write("FLAGS.cbl", &changed(&program, "      $SET ODOSLIDE\n", ""));
    f.shows(&command, "done");

    let booleans = changed(&changed(&program, "DEPENDING ON N PIC X.", "DEPENDING ON N.\n             10 IS-SENT PIC 1."), "05 IS-PAID PIC 1.", "05 REST PIC X.");
    f.write("FLAGS.cbl", &booleans);
    f.tells(&command, &rows[1]);
}

/// A COBDIR with several folders, one of which has `etc/cobol.dir` (HHBUCHCOMP09), `etc/cobopt` (GUID-BC811861, UNIX alone) or a file which USE
/// names (HHBUCHCOMP0A, HRCDRHCDIR2R): no page tells whether each folder is looked in, so every command refuses it, alone and in a project,
/// with the message of the guide, and its remedies run. Without such a file the list changes nothing.
#[test]
fn cobdir_with_several_folders_hhbuchcomp09_guid_bc811861() {
    let f = Folder::new("cobdir");
    let rows = quoted();
    let [cobol_dir, cobopt, named] = &rows[12..15] else { panic!("{rows:?}") };
    let both = starting("export COBDIR=/opt/cobol:");
    let [export, command] = both.lines().collect::<Vec<_>>()[..] else { panic!("{both}") };
    let message = starting("not supported: COBDIR has several paths, ");
    let one_folder = starting("export COBDIR=/opt/app\n");
    let copy = starting("cp ");
    let words: Vec<&str> = copy.split_whitespace().collect();
    let ["cp", from, "."] = words[..] else { panic!("{copy}") };
    // The folders of the guide, below that of the test.
    let real = |text: &str| text.replace("/opt/", &format!("{}/opt/", f.0.display()));
    let value = |line: &str| real(line.trim().strip_prefix("export COBDIR=").unwrap());
    let file = |path: &str, text: &str| {
        let path = PathBuf::from(real(path));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let gone = |path: &str| std::fs::remove_file(real(path)).unwrap();
    f.write("HELLO.cbl", &starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO."));
    let rules = starting("format = 1\n");
    f.write("unix.toml", &rules);
    f.write("windows.toml", &changed(&changed(&rules, "platform = \"unix\"", "platform = \"windows\""), "unix-mf", "windows-mf"));
    // Files without a directive, which do not count.
    file("/opt/cobol/etc/cobol.dir", "");
    file("/opt/cobol/etc/cobopt", "set COBPATH=/opt/copy\n");
    file("/opt/app/etc/other", "");
    let project = "[project]\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\n";
    f.write("cobaltite.toml", project);
    let shows = |command: &str, cobdir: &str| {
        let (code, out, errors) = f.command_with(command, Some(cobdir));
        assert_eq!((code, out.trim()), (Some(0), "done"), "{command}, {cobdir}: {errors}");
    };
    let tells = |command: &str, cobdir: &str, message: &str| {
        let (code, out, errors) = f.command_with(command, Some(cobdir));
        assert!(is_refusal(command, code) && !out.contains("done"), "{command}, {cobdir}: {code:?} {out} {errors}");
        has_pieces(&(out + &errors), message, &format!("{command}, {cobdir}"));
    };
    let list = value(export);
    let in_project = "cobaltite run --project . HELLO.cbl";
    let of_unix = "cobaltite run --dialect MF --rules unix.toml HELLO.cbl";
    let root = f.0.display();
    let lists = [list.clone(), list.replace(&format!(":{root}"), &format!(";{root}"))];
    assert!(lists[0].contains("opt/cobol:") && lists[1].contains("opt/cobol;"), "{lists:?}");

    for list in &lists {
        for command in [command, in_project, of_unix] {
            shows(command, list);
        }
    }

    file(from, "TRUNC\n");
    tells(command, &list, &real(message.trim()));
    for list in &lists {
        let others = ["check", "lint", "java", "compile -o hello"].map(|c| format!("cobaltite {c} --dialect MF HELLO.cbl"));
        let of_project = ["cobaltite check --project . HELLO.cbl", "cobaltite analyze --project . -o graph"].map(String::from);
        for command in [command, in_project, of_unix].map(String::from).into_iter().chain(others).chain(of_project) {
            tells(&command, list, cobol_dir);
        }
        assert!(!f.0.join("hello").exists() && !f.0.join("hello.exe").exists());
        shows(starting("cobaltite run --dialect MF --directives NOCOBOLDIR").trim(), list);
        // As the guide has it for cobaltite.toml.
        let line = "directives = [\"NOCOBOLDIR\"]";
        assert!(PAGES.iter().all(|p| p.contains(&format!("`{line}`"))));
        f.write("cobaltite.toml", &format!("{project}{line}\n"));
        shows(in_project, list);
        f.write("cobaltite.toml", project);
    }
    tells("cobaltite run --dialect MF --unspecified unguaranteed HELLO.cbl", &list, cobol_dir);
    shows(command, &value(&one_folder));
    std::fs::copy(real(from), f.0.join("cobol.dir")).unwrap();
    for command in [command, in_project] {
        shows(command, &list);
    }

    // cobopt counts for UNIX alone, and the cobol.dir here does not settle it.
    gone(from);
    file("/opt/app/etc/cobopt", "-C TRUNC\n");
    for list in &lists {
        tells(of_unix, list, cobopt);
        shows(&of_unix.replace("unix.toml", "windows.toml"), list);
    }
    shows(of_unix, &value(&one_folder));
    gone("/opt/app/etc/cobopt");

    // A file of directives, in the list, then with its whole path, then here.
    file("/opt/app/mine.dir", "TRUNC\n");
    let uses = |name: &str| format!("cobaltite run --dialect MF --directives USE\"{name}\" HELLO.cbl");
    for list in &lists {
        tells(&uses("mine"), list, named);
        shows(&uses(&real("/opt/app/mine.dir")), list);
    }
    f.write("mine.dir", "TRUNC\n");
    shows(&uses("mine"), &list);
}

/// Which file of COBDIR counts by the version (HHBUCHCOMP09; cycobc of Server Express 4.0 SP2 to 5.1), a COBOPT which names a file (cyaenv), and
/// its lines `set` (10.2.2.1.2 of cycobc): the messages of the guide, alone and in a project, and its remedies.
#[test]
fn files_of_directives_by_version_hhbuchcomp09_cycobc() {
    let f = Folder::new("places");
    let rows = quoted();
    let [no_version, no_page, of_2_3, cobopt_no_version, cobopt_no_page, _, _, _, value, read_by_then, no_file, warning, colon] = &rows[15..28] else { panic!("{rows:?}") };
    f.write("HELLO.cbl", &starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO."));
    f.write("unix.toml", &starting("format = 1\n"));
    let project = |dialect: &str| f.write("cobaltite.toml", &format!("[project]\nsources = [\".\"]\n\n[source]\ndialect = \"{dialect}\"\nrules = [\"MF\"]\n"));
    let shows = |command: &str, variables: &[(&str, &str)]| {
        let (code, out, errors) = f.command_in(command, variables);
        assert_eq!((code, out.trim()), (Some(0), "done"), "{command}, {variables:?}: {errors}");
    };
    let tells = |command: &str, variables: &[(&str, &str)], message: &str| {
        let (code, out, errors) = f.command_in(command, variables);
        assert!(is_refusal(command, code) && !out.contains("done"), "{command}, {variables:?}: {code:?} {out} {errors}");
        has_pieces(&(out + &errors), message, &format!("{command}, {variables:?}"));
    };
    let in_project = "cobaltite run --project . HELLO.cbl";
    let others = ["check", "lint", "java", "compile -o hello"].map(|c| format!("cobaltite {c} --dialect MF HELLO.cbl"));

    // cobol.dir in the folder of COBDIR itself.
    let example = starting("export COBDIR=/opt/microfocus\n");
    let command = example.lines().nth(1).unwrap();
    let system = f.0.join("opt").join("microfocus");
    std::fs::create_dir_all(system.join("etc")).unwrap();
    std::fs::write(system.join("cobol.dir"), "TRUNC\n").unwrap();
    let cobdir = [("COBDIR", system.to_str().unwrap())];
    project("mf");
    for command in [command, in_project, "cobaltite analyze --project . -o graph"].into_iter().chain(others.iter().map(String::as_str)) {
        tells(command, &cobdir, no_version);
    }
    shows(starting("cobaltite run --dialect MF:SX-5.0").trim(), &cobdir);
    project("MF:SX-5.0");
    shows(in_project, &cobdir);
    // That file is the one which was read.
    std::fs::write(system.join("cobol.dir"), "NOSUCHDIRECTIVE\n").unwrap();
    tells(in_project, &cobdir, "NOSUCHDIRECTIVE");
    std::fs::write(system.join("cobol.dir"), "TRUNC\n").unwrap();
    // A version without a page, and the current folder first.
    let no_page_command = "cobaltite run --dialect MF:SX-2.2 --rules MF HELLO.cbl";
    tells(no_page_command, &cobdir, no_page);
    project("MF:SX-2.2");
    tells(in_project, &cobdir, no_page);
    f.write("cobol.dir", "TRUNC\n");
    shows(no_page_command, &cobdir);
    shows(in_project, &cobdir);
    std::fs::remove_file(f.0.join("cobol.dir")).unwrap();

    // 2.3 with both files: NOCOBOLDIR would leave out both, the one which counts goes to the current folder.
    std::fs::write(system.join("etc").join("cobol.dir"), "NOTRUNC\n").unwrap();
    project("MF:VC-2.3");
    for command in ["cobaltite run --dialect MF:VC-2.3 HELLO.cbl", in_project] {
        tells(command, &cobdir, of_2_3);
        f.write("cobol.dir", "TRUNC\n");
        shows(command, &cobdir);
        // It is that one which is read.
        f.write("cobol.dir", "NOSUCHDIRECTIVE\n");
        tells(command, &cobdir, "NOSUCHDIRECTIVE");
        std::fs::remove_file(f.0.join("cobol.dir")).unwrap();
    }
    std::fs::remove_file(system.join("etc").join("cobol.dir")).unwrap();

    // cobopt in the folder of COBDIR itself: no version, and one without a page.
    std::fs::remove_file(system.join("cobol.dir")).unwrap();
    std::fs::write(system.join("cobopt"), "-C TRUNC\n").unwrap();
    let project_of_unix = |dialect: &str| f.write("cobaltite.toml", &format!("[project]\nsources = [\".\"]\n\n[source]\ndialect = \"{dialect}\"\nrules = [\"unix.toml\"]\n"));
    project_of_unix("mf");
    for command in ["cobaltite run --dialect MF --rules unix.toml HELLO.cbl", in_project] {
        tells(command, &cobdir, cobopt_no_version);
    }
    project_of_unix("MF:VC-12.0");
    for command in ["cobaltite run --dialect MF:VC-12.0 --rules unix.toml HELLO.cbl", in_project] {
        shows(command, &cobdir);
    }
    let remedy = starting("export COBOPT=/opt/microfocus/cobopt\n");
    let [cobopt, empty, of_remedy] = remedy.lines().collect::<Vec<_>>()[..] else { panic!("{remedy}") };
    let real = |line: &str, name: &str| line.strip_prefix(&format!("export {name}=")).unwrap().replace("/opt/", &format!("{}/opt/", f.0.display()));
    let (cobopt, empty) = (real(cobopt, "COBOPT"), real(empty, "COBDIR"));
    let variables = [("COBOPT", cobopt.as_str()), ("COBDIR", empty.as_str())];
    project_of_unix("MF:SX-2.2");
    for command in [of_remedy, in_project] {
        tells(command, &cobdir, cobopt_no_page);
        f.write("cobol.dir", "TRUNC\n");
        shows(command, &variables);
        // Neither file is lost: a directive which is refused shows that each is read.
        f.write("cobol.dir", "NOSUCHDIRECTIVE\n");
        tells(command, &variables, "NOSUCHDIRECTIVE");
        std::fs::remove_file(f.0.join("cobol.dir")).unwrap();
        std::fs::write(system.join("cobopt"), "-C NOSUCHDIRECTIVE\n").unwrap();
        tells(command, &variables, "NOSUCHDIRECTIVE");
        std::fs::write(system.join("cobopt"), "-C TRUNC\n").unwrap();
    }

    // COBOPT with a path.
    let of_unix = "cobaltite run --dialect MF --rules unix.toml HELLO.cbl";
    tells(of_unix, &[("COBOPT", "temp/options")], no_file);
    std::fs::create_dir_all(f.0.join("temp")).unwrap();
    f.write("temp/options", "-C TRUNC\n");
    shows(of_unix, &[("COBOPT", "temp/options")]);
    f.write("temp/options", "-C NOSUCHDIRECTIVE\n");
    tells(of_unix, &[("COBOPT", "temp/options")], "NOSUCHDIRECTIVE");

    // The lines `set`.
    f.write("temp/options", &starting("set COBCPY="));
    shows(of_unix, &[("COBOPT", "temp/options")]);
    f.write("temp/options", "set COBPATH=$HOME/lib\n");
    shows(of_unix, &[("COBOPT", "temp/options")]);
    project_of_unix("mf");
    f.write("ASKS.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. ASKS.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY NOSUCH.\n       PROCEDURE DIVISION.\n           DISPLAY \"done\"\n           STOP RUN.\n");
    for line in ["set COBCPY=$HOME/copy", "set COBCPY='/u/copy'", "set COBCPY=/u/my copy", "set LANG=C COBCPY=/u/copy"] {
        for command in [of_unix.replace("--dialect", "--preprocess --dialect"), in_project.to_string()] {
            tells(&command.replace("HELLO.cbl", "ASKS.cbl"), &[("COBOPT", line)], value);
            // Not where no copybook is looked for there.
            shows(&command, &[("COBOPT", line)]);
        }
    }
    std::fs::remove_file(f.0.join("ASKS.cbl")).unwrap();
    for line in ["set COBDIR=/opt/other", "set COBDIR=$HOME/cobol"] {
        for command in [of_unix, in_project] {
            tells(command, &[("COBOPT", line)], read_by_then);
        }
    }
    // Other variables on such a line, which nothing reads, stop nothing.
    shows(of_unix, &[("COBOPT", "set LANG=$HOME LC_ALL=C")]);
    // As the shell leaves it with the quotes of the guide.
    let quoted_line = "export COBOPT=\"set COBCPY=$HOME/copy\"";
    assert!(PAGES.iter().all(|p| p.contains(&format!("`{quoted_line}`"))));
    let as_set = quoted_line.split('"').nth(1).unwrap().replace("$HOME", "/home/u");
    shows(of_unix, &[("COBOPT", as_set.as_str())]);
    // The line counts, with a warning where --cobcpy has other folders.
    let with_cobcpy = of_unix.replace("--dialect MF", "--dialect MF --cobcpy temp");
    let (code, out, errors) = f.command_in(&with_cobcpy, &[("COBOPT", as_set.as_str())]);
    assert_eq!((code, out.trim()), (Some(0), "done"), "{errors}");
    has_pieces(&errors, warning, &with_cobcpy);

    // Colons between the folders of COPYPATH: for UNIX from 10.0 on (avm1743378378012_1, mtq1742953117195_1; not in mqm1743705986778_1 of 9.0).
    let copy_path = |dialect: &str, separator: &str| format!("cobaltite run --dialect {dialect} --rules unix.toml --directives COPYPATH(temp{separator}opt) HELLO.cbl");
    for dialect in ["MF", "MF:VC-10.0", "MF:VC-12.0"] {
        shows(&copy_path(dialect, ":"), &[]);
    }
    for command in [copy_path("MF:VC-9.0", ":"), copy_path("MF", ":").replace("unix.toml", "MF")] {
        tells(&command, &[], colon);
        shows(&command.replace("temp:opt", "temp;opt"), &[]);
    }
    assert!(!f.0.join("hello").exists() && !f.0.join("hello.exe").exists());
}

/// READY TRACE, RESET TRACE and ENTER alone on a line end the IF before them (HRLHLHDEBU08, HRLHLHDEBU09, HRLHLHPDF901); with TRACE the first
/// two are refused (HRCDRHCDIR71), and with GC the last one, as cobc 3.2 does (measured).
#[test]
fn lines_of_trace_and_enter_hrlhlhdebu08_hrlhlhdebu09_hrlhlhpdf901_hrcdrhcdir71() {
    let f = Folder::new("trace-lines");
    let (program, command) = (starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. ORDERS.\n       DATA DIVISION."), starting("cobaltite run --dialect MF ORDERS.cbl"));
    for statement in ["READY TRACE.", "RESET TRACE.", "ENTER COBOL."] {
        for dialect in ["MF", "IBM", "GC"] {
            let command = command.replace("MF", dialect);
            f.write("ORDERS.cbl", &changed(&program, "READY TRACE.", statement));
            match (dialect, statement) {
                ("GC", "ENTER COBOL.") => f.tells(&command, "not supported: ENTER COBOL"),
                _ => f.shows(&command, starting("DONE").trim()),
            }
        }
        // Without the line the statements after it belong to the IF, up to END-IF.
        f.write("ORDERS.cbl", &changed(&program, "           READY TRACE.\n", ""));
        f.shows(&command, "");
        f.write("ORDERS.cbl", &changed(&program, "           READY TRACE.\n", "           END-IF\n"));
        f.shows(&command, "DONE");
    }
    for statement in ["READY TRACE", "RESET TRACE"] {
        f.write("ORDERS.cbl", &format!("      $SET TRACE\n{}", changed(&program, "READY TRACE", statement)));
        f.tells(&command, &format!("not supported: {statement}"));
        f.write("ORDERS.cbl", &format!("      $SET NOTRACE\n{}", changed(&program, "READY TRACE", statement)));
        f.shows(&command, "DONE");
    }
    // Another dialect reads the line as a directive.
    f.write("ORDERS.cbl", &program);
    f.shows("cobaltite run --dialect ISO:1985 ORDERS.cbl", "");
}

/// `directives.mf` (GUID-F4E050FE of 9.0, yqb1776857029111 and chw1776857187575 of 12.0), `directives.CONFIG.mf` (pby1745568686328) and MFCROW_DISABLE
/// (GUID-18794181), as the guide has them: every command reads them, alone and in a project, and refuses what the pages leave open.
#[test]
fn directives_mf_of_the_guide_guid_f4e050fe_chw1776857187575_pby1745568686328() {
    let f = Folder::new("common");
    let rows = quoted();
    let [no_root, line, sources] = &rows[20..23] else { panic!("{rows:?}") };
    f.write("HELLO.cbl", &starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO."));
    f.write("cobaltite.toml", "[project]\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\nrules = [\"MF\"]\n");
    let (alone, in_project) = ("cobaltite run --dialect MF HELLO.cbl", "cobaltite run --project . HELLO.cbl");
    let all: Vec<String> = ["check", "lint", "java", "compile -o hello"]
        .map(|c| format!("cobaltite {c} --dialect MF HELLO.cbl"))
        .into_iter()
        .chain([alone, in_project, "cobaltite check --project . HELLO.cbl", "cobaltite analyze --project . -o graph"].map(String::from))
        .collect();
    let shows = |command: &str, variables: &[(&str, &str)]| {
        let (code, out, errors) = f.command_in(command, variables);
        assert_eq!((code, out.trim()), (Some(0), "done"), "{command}, {variables:?}: {errors}");
    };
    let tells = |command: &str, variables: &[(&str, &str)], message: &str| {
        let (code, out, errors) = f.command_in(command, variables);
        assert!(is_refusal(command, code) && !out.contains("done"), "{command}, {variables:?}: {code:?} {out} {errors}");
        has_pieces(&(out + &errors), message, &format!("{command}, {variables:?}"));
    };
    let common = starting("@root\n");
    // Read by every command: a file of directives which is not there is refused.
    f.write("directives.mf", &common);
    shows(alone, &[]);
    shows(in_project, &[]);
    f.write("directives.mf", &changed(&common, "trunc", "use\"nowhere\""));
    for command in &all {
        tells(command, &[], "the file of directives nowhere is not there");
    }
    // Not by versions before 9.0, nor for other sources.
    shows("cobaltite run --dialect MF:VC-2.3-U2 HELLO.cbl", &[]);
    f.write("directives.mf", "@root\n[*.{psb,PSB}]\nuse\"nowhere\"\n");
    shows(alone, &[]);

    // The configuration.
    f.write("directives.mf", &common);
    f.write("directives.debug.mf", &starting("[*.cbl]\n"));
    let example = starting("export MFCROW_CONFIG=debug\n");
    let command = example.lines().nth(1).unwrap();
    let debug = [("MFCROW_CONFIG", "debug")];
    shows(command, &debug);
    shows(in_project, &debug);
    f.write("directives.debug.mf", "[*.cbl]\nuse\"nowhere\"\n");
    shows(command, &[]);
    for command in [command, in_project] {
        tells(command, &debug, "the file of directives nowhere is not there");
    }

    // What the pages leave open, and MFCROW_DISABLE.
    let remedy = starting("export MFCROW_DISABLE=Y\n");
    let command_of_remedy = remedy.lines().nth(1).unwrap();
    for (text, row) in [(changed(&common, "@root\n", ""), no_root), (changed(&common, "[*.cbl]\n", ""), line)] {
        f.write("directives.mf", &text);
        for command in &all {
            tells(command, &[], row);
        }
        for off in ["Y", "true"] {
            shows(command_of_remedy, &[("MFCROW_DISABLE", off)]);
            shows(in_project, &[("MFCROW_DISABLE", off)]);
        }
        tells(alone, &[("MFCROW_DISABLE", "N")], row);
    }

    // What no page has stops a source only where a directive counts for it: attributes, a - in square brackets and a name in MFCROW_CONFIG.
    let block = common.strip_prefix("@root\n").unwrap();
    for attribute in ["@other", "@ROOT"] {
        f.write("directives.mf", &format!("@root\n{attribute}\n{block}"));
        tells(alone, &[], line);
        tells(in_project, &[], line);
        f.write("directives.mf", &format!("@root\n{attribute}\n[*.psb]\ntrunc\n"));
        shows(alone, &[]);
        shows(in_project, &[]);
    }
    f.write("directives.mf", &changed(&common, "[*.cbl]", "[[G-I]ELLO.cbl]"));
    tells(alone, &[], line);
    f.write("directives.mf", &changed(&common, "[*.cbl]", "[[GHI]ELLO.cbl]"));
    shows(alone, &[]);
    f.write("directives.mf", &common);
    f.write("directives.debug.mf", "[*.cbl]\ntrunc\n");
    tells(alone, &[("MFCROW_CONFIG", "debug, 64")], "not supported: MFCROW_CONFIG has the name ` 64`");
    shows(alone, &[("MFCROW_CONFIG", "debug,64")]);

    // Two sources with other directives: separately, or in a project.
    f.write("directives.mf", &format!("{common}[*.cob]\nnotrunc\n"));
    f.write("OTHER.cob", &changed(&starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO."), "HELLO", "OTHER"));
    tells("cobaltite check --dialect MF HELLO.cbl OTHER.cob", &[], sources);
    for command in ["cobaltite check --dialect MF HELLO.cbl", "cobaltite check --dialect MF OTHER.cob", "cobaltite check --project . HELLO.cbl OTHER.cob"] {
        assert_eq!(f.command_in(command, &[]).0, Some(0), "{command}");
    }
    assert!(!f.0.join("hello").exists() && !f.0.join("hello.exe").exists());
}

/// PIC N without DBCS or NODBCS (HRCDRHCDIR2I, rhcdir2i, HRCDRHCDIRB7, cyadir) is the point UDI007, refused by default, at levels
/// 8 to 10 and with 2.1 to 4.0 on every platform, at level 11 on Windows, and with the other products from level 12 on on UNIX.
/// At level 11 on UNIX, where NODBCS is the default, and up to level 7 it is refused at every level of the policy. DBCS"3" in the
/// program or in cobaltite.toml settles it at every version, NODBCS too, with which PIC N is refused for another reason;
/// `unguaranteed` runs the program with a warning.
#[test]
fn pic_n_without_dbcs_udi007_hrcdrhcdir2i_hrcdrhcdirb7() {
    let f = Folder::new("dbcs");
    let (program, before) = (starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. NAMES."), starting("cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml NAMES.cbl"));
    let (set, unix) = (starting("      $SET DBCS\"3\"\n"), starting("format = 1\n"));
    let rows = quoted();
    let [on_unix, everywhere, no_platform, level_7, level_11, no_platform_11] = &rows[6..12] else { panic!("{rows:?}") };
    let at = |version: &str| changed(&before, "--dialect MF ", &format!("--dialect MF:{version} "));
    let accepting = starting("cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml --unspecified ");
    let accepting_at = |version: &str| changed(&accepting, "--dialect MF ", &format!("--dialect MF:{version} "));
    f.write("unix.toml", &unix);
    f.write("windows.toml", &changed(&changed(&unix, "platform = \"unix\"", "platform = \"windows\""), "unix-mf", "windows-mf"));
    let windows = |command: &str| changed(command, "unix.toml", "windows.toml");

    f.write("NAMES.cbl", &program);
    f.tells(&before, on_unix);
    f.tells(&changed(&before, "run ", "run --unspecified measured "), on_unix);
    for version in ["LEVEL-12", "LEVEL-14", "VC-5.0", "VC-11.0"] {
        f.tells(&at(version), on_unix);
        f.shows(&windows(&at(version)), "done");
    }
    f.shows(&windows(&before), "done");
    for version in ["VC-2.1", "VC-2.3-U2", "VC-4.0", "LEVEL-17", "LEVEL-8", "LEVEL-9", "COBOL-3.2", "OC-4.1"] {
        f.tells(&at(version), everywhere);
        f.tells(&windows(&at(version)), everywhere);
    }
    f.tells(&changed(&before, "--rules unix.toml ", ""), no_platform);
    for version in ["LEVEL-11", "SX-2.2", "NE-3.1"] {
        f.tells(&changed(&at(version), "--rules unix.toml", "--rules MF"), no_platform_11);
    }
    // At level 11 on UNIX and up to level 7 it is not the point, and no level accepts it.
    for version in ["LEVEL-11", "SX-2.2", "LEVEL-7"] {
        for command in [at(version), accepting_at(version)] {
            f.tells(&command, if version == "LEVEL-7" { level_7 } else { level_11 });
            assert!(!f.command(&command).2.contains("UDI007"), "{command}");
        }
    }
    for command in [at("LEVEL-7"), accepting_at("LEVEL-7")] {
        f.tells(&windows(&command), level_7);
    }
    for version in ["LEVEL-11", "NE-3.1"] {
        f.tells(&windows(&at(version)), everywhere);
    }

    // Accepted, with the warning.
    for command in [accepting.clone(), accepting_at("COBOL-3.2"), accepting_at("LEVEL-12"), accepting_at("VC-2.3-U2"), windows(&accepting_at("VC-2.3-U2")), windows(&accepting_at("COBOL-3.2")), windows(&accepting_at("LEVEL-11")), accepting_at("VC-5.0")] {
        f.shows(&command, "done");
        let errors = f.command(&command).2;
        assert!(errors.contains("warning: ") && errors.contains("UDI007"), "{command}: {errors}");
    }

    // With the directive there is no question and no warning.
    f.write("NAMES.cbl", &format!("{set}{program}"));
    for command in [before.clone(), windows(&at("LEVEL-7")), windows(&at("COBOL-3.2")), windows(&at("LEVEL-11")), at("LEVEL-7"), at("COBOL-3.2"), at("LEVEL-11"), at("LEVEL-12"), at("VC-2.3-U2"), at("VC-5.0"), accepting.clone(), changed(&before, "--rules unix.toml ", "")] {
        f.shows(&command, "done");
        assert!(!f.command(&command).2.contains("UDI007"), "{command}");
    }
    f.write("NAMES.cbl", &format!("{}{program}", changed(&set, "DBCS\"3\"", "NODBCS")));
    for command in [&before, &accepting] {
        f.tells(command, "NODBCS is in effect");
        assert!(!f.command(command).2.contains("UDI007"), "{command}");
    }

    // For the project.
    f.write("NAMES.cbl", &program);
    let settings = starting("[source]\n");
    let in_project = "cobaltite run --project . NAMES.cbl";
    f.write("cobaltite.toml", &format!("[project]\nsources = [\".\"]\n\n{settings}"));
    f.shows(in_project, "done");
    f.write("cobaltite.toml", &format!("[project]\nsources = [\".\"]\n\n{}", changed(&settings, "directives = ['DBCS\"3\"']\n", "")));
    f.tells(in_project, on_unix);
}

/// Values by version: SSRANGE"3" came with 3.0 (HRCDRHCDIR6Q); SSRANGE"2" before 3.0 is the point UDI073, and COMP-6"3" before
/// 2.2 Update 2 (GUID-338E190E, HRCDRHCDIR21) UDI074. The version is set in cobaltite.toml or on the command line, the value
/// is left out, or the point is accepted.
#[test]
fn values_which_came_with_a_version_hrcdrhcdir6q_guid_338e190e_hrcdrhcdir21() {
    let f = Folder::new("values");
    let (program, before) = (starting("      $SET SSRANGE\"3\"\n"), starting("cobaltite run --dialect MF:VC-2.3-U2 PART.cbl"));
    let with_set = |set: &str| f.write("PART.cbl", &changed(&program, "SSRANGE\"3\"", set));
    let rows = quoted();
    let at = |version: &str| changed(&before, "MF:VC-2.3-U2", &format!("{version} --rules MF"));
    let [three, two, comp_6] = &rows[3..6] else { panic!("{rows:?}") };

    f.write("PART.cbl", &program);
    f.tells(&before, three);
    let remedies = starting("cobaltite run --project . PART.cbl");
    let [in_project, alone] = remedies.lines().collect::<Vec<_>>()[..] else { panic!("{remedies}") };
    f.shows(alone, "ab");
    f.shows(&at("MF"), "ab");
    let settings = starting("[project]\n");
    f.write("cobaltite.toml", &settings);
    f.shows(in_project, "ab");
    f.write("cobaltite.toml", &changed(&settings, "MF:VC-3.0", "MF:VC-2.3-U2"));
    f.tells(in_project, three);
    std::fs::remove_file(f.0.join("cobaltite.toml")).unwrap();

    with_set("SSRANGE\"2\"");
    f.tells(&before, two);
    f.tells(&changed(&before, "run ", "run --unspecified measured "), two);
    f.shows(alone, "ab");
    // Accepted, on the command line and in the project, with a warning which has the code.
    let warns = |command: &str, code: &str| {
        f.shows(command, "ab");
        let errors = f.command(command).2;
        assert!(errors.contains("warning: ") && errors.contains(code), "{command}: {errors}");
    };
    let accepting = starting("cobaltite run --dialect MF:VC-2.3-U2 --unspecified UDI073=unguaranteed PART.cbl");
    warns(accepting.trim(), "UDI073");
    let accepted = format!("{}\n{}", changed(&settings, "MF:VC-3.0", "MF:VC-2.2-U1"), starting("[unspecified]\n"));
    f.write("cobaltite.toml", &accepted);
    warns(in_project, "UDI073");
    with_set("COMP-6\"3\"");
    warns(in_project, "UDI074");
    std::fs::remove_file(f.0.join("cobaltite.toml")).unwrap();
    // SSRANGE"3" stays refused.
    f.write("PART.cbl", &program);
    f.tells(&changed(&before, "run ", "run --unspecified unguaranteed "), three);
    with_set("COMP-6\"3\"");
    f.tells(&at("MF:VC-2.2-U1"), comp_6);
    f.tells(&at("MF:LEVEL-17"), comp_6);
    for version in ["MF:VC-2.2-U2", "MF:LEVEL-18", "MF"] {
        f.shows(&at(version), "ab");
    }

    // Without the value, and without the directive.
    let plain = changed(&program, "      $SET SSRANGE\"3\"\n", &starting("      $SET SSRANGE\n"));
    f.write("PART.cbl", &plain);
    f.shows(&before, "ab");
    f.write("PART.cbl", &changed(&program, "      $SET SSRANGE\"3\"\n", ""));
    f.shows(&at("MF:VC-2.2-U1"), "ab");

    // A part of the length 0 is for "3" alone.
    let empty = |source: &str| f.write("PART.cbl", &changed(source, "L PIC 9 VALUE 2.", "L PIC 9 VALUE 0."));
    empty(&program);
    f.shows(alone, "");
    empty(&plain);
    let (code, out, errors) = f.command(&before);
    assert!(code != Some(0) && format!("{out}{errors}").contains("X(1:0) is not within its 5 characters"), "{code:?} {out} {errors}");
}

/// FP-ROUNDING by version (HRCDRHCDIR8R): COB370 is COBOL370 from 5.0 on, and ISO2002 came with 2.2 Update 2. Each program which
/// the page has refused runs with the other name at the same version, and with the same name at the other one.
#[test]
fn fp_rounding_by_version_hrcdrhcdir8r() {
    let f = Folder::new("fp-rounding");
    let program = starting("      $SET FP-ROUNDING\"COB370\"\n");
    let with = |value: &str| f.write("ROUND.cbl", &changed(&program, "\"COB370\"", &format!("\"{value}\"")));
    let command = starting("cobaltite run --dialect MF ROUND.cbl");
    let at = |version: &str| changed(command.trim(), "MF ", &format!("{version} --rules MF "));
    let message = |value: &str| format!("the option FP-ROUNDING\"{value}\", which ");
    let (old, new) = (quoted_in_text("FP-ROUNDING\"COB370\""), quoted_in_text("FP-ROUNDING\"COBOL370\""));
    assert!(old.contains("COB370") && new.contains("COBOL370"));

    with("COB370");
    f.tells(command.trim(), &message("COB370"));
    f.tells(&at("MF:VC-5.0"), &message("COB370"));
    for version in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-4.0"] {
        f.shows(&at(version), "008");
    }
    with("COBOL370");
    f.shows(command.trim(), "008");
    f.shows(&at("MF:VC-5.0"), "008");
    f.tells(&at("MF:VC-4.0"), &message("COBOL370"));
    with("ISO2002");
    f.tells(&at("MF:VC-2.2-U1"), &message("ISO2002"));
    f.shows(&at("MF:VC-2.2-U2"), "007");
    f.shows(command.trim(), "007");
    // The values of level 12, and the one which rounds the same before it.
    for value in ["ENTCOBOL", "MVS", "OS390"] {
        with(value);
        f.tells(&at("MF:LEVEL-11"), &message(value));
        f.shows(&at("MF:LEVEL-12"), "008");
    }
    with(&quoted_in_text("\"VSC2\"").trim_matches('"'));
    for version in ["MF:LEVEL-11", "MF:LEVEL-12"] {
        f.shows(&at(version), "008");
    }
    // Without the directive the result is cut, as with ISO2002.
    f.write("ROUND.cbl", &changed(&program, "      $SET FP-ROUNDING\"COB370\"\n", ""));
    f.shows(&at("MF:VC-2.2-U1"), "007");
}

/// The same values from outside the source, in cobol.dir (HHBUCHCOMP09) and with --directives: SSRANGE"2" before 3.0 (UDI073,
/// HRCDRHCDIR6Q) and COMP-6"3" before 2.2 Update 2 (UDI074, HRCDRHCDIR21, GUID-338E190E) are refused at the default and at
/// `measured`, and taken with one warning at `unguaranteed`. SSRANGE"3" before 3.0 is refused at every level.
#[test]
fn values_from_outside_the_source_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hhbuchcomp09() {
    let f = Folder::new("outside");
    f.write("PART.cbl", &changed(&starting("      $SET SSRANGE\"3\"\n"), "      $SET SSRANGE\"3\"\n", ""));
    let rows = quoted();
    let [three, two, comp_6] = &rows[3..6] else { panic!("{rows:?}") };
    let cases = [
        ("SSRANGE\"3\"", ["MF:VC-2.1", "MF:VC-2.3-U2"], "MF:VC-3.0", three, None),
        ("SSRANGE\"2\"", ["MF:VC-2.1", "MF:VC-2.3-U2"], "MF:VC-3.0", two, Some("UDI073")),
        ("COMP-6\"3\"", ["MF:VC-2.1", "MF:VC-2.2-U1"], "MF:VC-2.2-U2", comp_6, Some("UDI074")),
    ];
    for (directive, before, from, message, code) in cases {
        for in_cobol_dir in [true, false] {
            let given = if in_cobol_dir { String::new() } else { format!("--directives {directive} ") };
            if in_cobol_dir {
                f.write("cobol.dir", &format!("{directive}\n"));
            }
            for version in before {
                for level in ["", "--unspecified measured ", "--unspecified unguaranteed "] {
                    let command = format!("cobaltite run --dialect {version} {level}{given}PART.cbl");
                    match code.filter(|_| level.contains("unguaranteed")) {
                        None => f.tells(&command, message),
                        Some(code) => {
                            f.shows(&command, "ab");
                            let errors = f.command(&command).2;
                            let warnings = errors.lines().filter(|l| l.contains("warning: ") && l.contains(code)).count();
                            assert_eq!(warnings, 1, "{command}: {errors}");
                        }
                    }
                }
            }
            // From the version on which the page has the value, without a warning.
            let command = format!("cobaltite run --dialect {from} --rules MF {given}PART.cbl");
            f.shows(&command, "ab");
            assert!(!f.command(&command).2.contains("UDI07"), "{command}");
            if in_cobol_dir {
                std::fs::remove_file(f.0.join("cobol.dir")).unwrap();
            }
        }
    }
}

/// The dialects of the mainframe (HRCDRHCDIRB3, B5, B9, BC): DISPLAY with OUTDD (HRCDRHCDIR4Z, the point UDI030), ACCEPT
/// with INDD, whose file is missing, there, and at its end (HRCDRHCDIR3O, the point UDI078), and lines without the platform (BKFHFHORGSS005), NOINDD and NOOUTDD after DIALECT and before it, the signs of DISPSIGN (GUID-D16C5A95), ASCII data, and STICKY-LINKAGE
/// without a value (HRCDRHCDIR6S, the point UDI075).
#[test]
fn dialects_of_the_mainframe_hrcdrhcdirb5_hrcdrhcdir4z_hrcdrhcdir3o_guid_d16c5a95() {
    let f = Folder::new("mainframe");
    let rows = quoted();
    let [display, accept, parameters] = &rows[28..31] else { panic!("{rows:?}") };
    let (program, command) = (starting("      $SET DIALECT\"ENTCOBOL\"\n       IDENTIFICATION"), starting("cobaltite run --dialect MF BALANCE.cbl"));
    let (terminal, in_front) = (starting("      $SET DIALECT\"ENTCOBOL\" NOINDD NOOUTDD\n"), starting("      $SET DIALECT\"ENTCOBOL\" NOINDD NOOUTDD DISPSIGN\"SEP\"\n"));
    let set = "      $SET DIALECT\"ENTCOBOL\"\n";
    let (letter, sign) = (starting("AMOUNT 0"), starting("AMOUNT -"));
    f.write("BALANCE.cbl", &program);
    f.tells(&command, display);
    // The file of the mainframe: a record of 121 bytes in EBCDIC, the layout of which no page tells.
    let (code, out, errors) = f.command(&changed(&command, "run ", "run --unspecified UDI030=unguaranteed "));
    let record = std::fs::read(f.0.join("SYSOUT")).unwrap();
    assert!(code == Some(0) && out.is_empty() && errors.contains("UDI030") && record.len() == 121 && record[..8] == *b"\xC1\xD4\xD6\xE4\xD5\xE3\x40\xF0", "{code:?} {out} {errors} {record:?}");
    // Lines of text in another file, as the guide has the directive.
    f.write("BALANCE.cbl", &changed(&program, "\"ENTCOBOL\"", "\"ENTCOBOL\" OUTDD\"list.txt 132 L\""));
    f.tells(&command, "the rules do not tell the platform");
    f.write("unix.toml", "format = 1\nname = \"unix-mf\"\nextends = [\"MF\"]\nplatform = \"unix\"\n");
    let lines = changed(&command, "--dialect MF ", "--dialect MF --rules unix.toml ");
    f.shows(&lines, "");
    assert_eq!(std::fs::read_to_string(f.0.join("list.txt")).unwrap(), letter);
    f.write("BALANCE.cbl", &program);
    let (code, out, errors) = f.command(&changed(&command, "run ", "check --json --for run "));
    assert!(code == Some(1) && out.contains("DISPLAY without UPON with OUTDD") && out.contains("UDI030"), "{code:?} {out} {errors}");
    f.write("BALANCE.cbl", &changed(&program, "DISPLAY \"AMOUNT \" AMOUNT", "ACCEPT AMOUNT"));
    let (code, _, errors) = f.command(&command);
    assert!(code != Some(0) && errors.contains("opening SYSIN") && errors.contains("35"), "{code:?} {errors}");
    f.write("SYSIN", "");
    f.tells(&command, accept);
    // A record of 80 bytes in EBCDIC, and then the end.
    std::fs::write(f.0.join("SYSIN"), [&[0xF0, 0xF0, 0xF1, 0xF2, 0xF3][..], &[0x40; 75]].concat()).unwrap();
    let twice = "ACCEPT AMOUNT\n           DISPLAY AMOUNT UPON CONSOLE\n           ACCEPT AMOUNT\n           DISPLAY AMOUNT UPON CONSOLE";
    f.write("BALANCE.cbl", &changed(&changed(&program, "PIC S9(5)", "PIC 9(5)"), "DISPLAY \"AMOUNT \" AMOUNT", twice).replace("VALUE -120", "VALUE 120"));
    let (code, out, errors) = f.command(&command);
    assert!(code != Some(0) && out == "00123\n" && errors.contains("UDI078"), "{code:?} {out} {errors}");
    let (code, out, errors) = f.command(&changed(&command, "run ", "run --unspecified UDI078=unguaranteed "));
    assert!(code == Some(0) && out == "00123\n00123\n" && errors.contains("UDI078"), "{code:?} {out} {errors}");
    // Lines of text in another file, as the guide has the directive.
    f.write("cards.txt", "00045\n00046\n");
    f.write("BALANCE.cbl", &changed(&changed(&changed(&program, "PIC S9(5) VALUE -120", "PIC 9(5)"), "DISPLAY \"AMOUNT \" AMOUNT", twice), "\"ENTCOBOL\"", "\"ENTCOBOL\" INDD\"cards.txt 80 L\""));
    f.tells(&command, "the rules do not tell the platform");
    f.shows(&lines, "00045\n00046");
    // Up to 2.2 Update 1 only the name; then it is lines of 80.
    let old = changed(&lines, "--dialect MF ", "--dialect MF:VC-2.2 ");
    f.tells(&old, "as up to 2.2 Update 1 its value is only the name of the file (HRCDRHCDIR3O)");
    let named = std::fs::read_to_string(f.0.join("BALANCE.cbl")).unwrap();
    f.write("BALANCE.cbl", &changed(&named, "cards.txt 80 L", "cards.txt"));
    f.shows(&old, "00045\n00046");
    // Lines longer than the record: the length of the guide holds them, a shorter one stops the run; Object COBOL 4.1 drops the rest (cyadir), and
    // COBOL 3.2 has no INDD (system-reference-2-44 of COBOL for UNIX, MPE/iX 5.0).
    f.write("cards.txt", &format!("00045{0}\n00046{0}\n", "x".repeat(195)));
    f.write("BALANCE.cbl", &changed(&named, "INDD\"cards.txt 80 L\"", quoted_in_text("INDD\"cards.txt 200 L\"")));
    f.shows(&lines, "00045\n00046");
    f.write("BALANCE.cbl", &named);
    let (code, out, errors) = f.command(&lines);
    assert!(code != Some(0) && out.is_empty() && errors.contains("a line which is longer than the record"), "{code:?} {out} {errors}");
    f.write("BALANCE.cbl", &changed(&named, "DIALECT\"ENTCOBOL\" ", ""));
    f.shows(&changed(&lines, "--dialect MF ", "--dialect MF:OC-4.1 "), "00045\n00046");
    f.tells(&changed(&lines, "--dialect MF ", "--dialect MF:COBOL-3.2 "), "which came with Object COBOL 4.1");
    f.write("BALANCE.cbl", &changed(&program, "\" AMOUNT\n", "\" AMOUNT UPON CONSOLE\n"));
    f.shows(&command, letter.trim());
    f.write("BALANCE.cbl", &changed(&program, set, &terminal));
    f.shows(&command, letter.trim());
    f.write("BALANCE.cbl", &changed(&program, set, "      $SET NOINDD NOOUTDD DIALECT\"ENTCOBOL\"\n"));
    f.tells(&command, display);
    f.write("BALANCE.cbl", &changed(&program, set, &in_front));
    f.shows(&command, sign.trim());
    // From a file of directives and the command line.
    f.write("BALANCE.cbl", &changed(&program, set, ""));
    f.shows(&changed(&command, "BALANCE", "--directives DIALECT\"ENTCOBOL\" --directives NOOUTDD BALANCE"), letter.trim());
    f.write("cobol.dir", "DIALECT\"ENTCOBOL\"\nNOOUTDD\n");
    f.shows(&command, letter.trim());
    f.write("cobol.dir", "DIALECT\"ENTCOBOL\"\n");
    f.tells(&command, display);
    std::fs::remove_file(f.0.join("cobol.dir")).unwrap();

    f.write("BALANCE.cbl", &changed(&program, set, &changed(&terminal, "NOOUTDD", "NOOUTDD CHARSET\"ASCII\"")));
    f.tells(&command, "UDI076");
    for more in ["SIGN\"EBCDIC\"", "DISPSIGN\"SEP\""] {
        f.write("BALANCE.cbl", &changed(&program, set, &changed(&terminal, "NOOUTDD", &format!("NOOUTDD CHARSET\"ASCII\" {more}"))));
        f.shows(&command, if more.starts_with("SIGN") { letter.trim() } else { sign.trim() });
    }

    // For Java: the lines of the guide, and what it says of the ones which are missing.
    let of_java = starting("      $SET DIALECT\"ENTCOBOL\" CHARSET\"ASCII\"");
    let translate = "cobaltite java --dialect MF -o java BALANCE.cbl";
    let edited = changed(&changed(&program, "S9(5) VALUE -120.", "S9(5) VALUE -120.\n       01 SHOWN PIC -(5)9."), "           DISPLAY \"AMOUNT \" AMOUNT", "           MOVE AMOUNT TO SHOWN\n           DISPLAY \"AMOUNT \" SHOWN");
    f.write("BALANCE.cbl", &changed(&edited, set, &of_java));
    let (code, out, errors) = f.command(translate);
    assert_eq!(code, Some(0), "{out} {errors}");
    f.shows(&command, "AMOUNT   -120");
    for (program, gone, why) in [(&edited, " ARITHMETIC\"VSC2\"", "with ARITHMETIC\"VSC2\" it is translated"), (&program, "", "UDI076")] {
        f.write("BALANCE.cbl", &changed(program, set, &if gone.is_empty() { of_java.clone() } else { changed(&of_java, gone, "") }));
        let (code, _, errors) = f.command(translate);
        assert!(code != Some(0) && errors.contains(why), "{gone}: {code:?} {errors}");
    }
    // DISPSIGN before 4.0, without a value and with another one.
    for (more, dialect) in [("DISPSIGN\"SEP\"", "MF:VC-2.2"), ("DISPSIGN", "MF"), ("DISPSIGN\"ALL\"", "MF")] {
        f.write("BALANCE.cbl", &changed(&program, set, &changed(&terminal, "NOOUTDD", &format!("NOOUTDD {more}"))));
        let (code, _, errors) = f.command(&changed(&command, "--dialect MF ", &format!("--dialect {dialect} ")));
        assert!(code == Some(1) && errors.contains("DISPSIGN"), "{more} {dialect}: {code:?} {errors}");
    }

    let with_parameters = |more: &str| {
        let program = changed(&changed(&program, "\"ENTCOBOL\"", &format!("\"COBOL370\" NOOUTDD {more}")), "WORKING-STORAGE", "LINKAGE");
        changed(&changed(&program, "PROCEDURE DIVISION.", "PROCEDURE DIVISION USING AMOUNT."), " VALUE -120", "")
    };
    let old = changed(&command, "--dialect MF ", "--dialect MF:VC-2.2 ");
    let checked = changed(&old, "run ", "check --json --for run ");
    f.write("BALANCE.cbl", &with_parameters(""));
    f.tells(&old, parameters);
    for value in ["1", "2"] {
        f.write("BALANCE.cbl", &with_parameters(&format!("STICKY-LINKAGE\"{value}\"")));
        let (code, out, errors) = f.command(&checked);
        assert!(!out.contains("not supported") && !errors.contains("not supported"), "{value}: {code:?} {out} {errors}");
    }
}

/// Directives in the middle of a program (HRCDRHCDIR3N, HRCDRHCDIR37): the message for the file whose SELECT and OPEN differ, and
/// its remedies.
#[test]
fn directives_in_the_middle_of_a_program_hrcdrhcdir3n_hrcdrhcdir37() {
    let f = Folder::new("middle");
    let (program, command) = (starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. ORDERS.\n       ENVIRONMENT DIVISION."), starting("cobaltite run --dialect MF ORDERS.cbl"));
    f.write("ORDERS.cbl", &program);
    f.tells(&command, starting("not supported: opening ORDERS").trim());
    f.tells(&command, quoted().iter().find(|m| m.contains("whose SELECT has")).unwrap());
    let set = "      $SET IDXFORMAT\"3\"\n";
    f.write("ORDERS.cbl", &format!("{set}{}", changed(&program, set, "")));
    f.tells(&command, "not supported: opening ORDERS, an indexed file, with IDXFORMAT\"3\"");
    f.write("ORDERS.cbl", &changed(&program, set, &format!("{set}{}", starting("      $SET IDXFORMAT\"0\"\n"))));
    f.shows(&command, "done");

    // KEYCHECK (HRCDRHCDIR3Z), REMAINDER (HRCDRHCDIR96) and CASE (HRCDRHCDIR1R): the messages of the table, and what it advises.
    let (rows, plain) = (quoted(), changed(&program, set, ""));
    let (keys, late, case) = ("      $SET NOKEYCHECK\n", "      $SET REMAINDER\"2\"\n", "      $SET CASE\n");
    let before_stop = "           STOP RUN.\n";
    for (row, wrong, right) in [
        ("NOKEYCHECK", changed(&program, set, keys), format!("{keys}{plain}")),
        ("behind the first statement", changed(&plain, before_stop, &format!("{late}{before_stop}")), changed(&program, set, late)),
        ("which is not before a program", changed(&program, set, case), format!("{case}{plain}")),
    ] {
        f.write("ORDERS.cbl", &wrong);
        f.tells(&command, rows.iter().find(|m| m.contains(row)).unwrap());
        f.write("ORDERS.cbl", &right);
        f.shows(&command, "done");
    }
}

/// COMP-6"1" (HRCDRHCDIR21) and MFSYNC with an item of 3 bytes (HRCDRHCDIR83): the messages of the table, and the program with what
/// it advises.
#[test]
fn comp_6_and_mfsync_hrcdrhcdir21_hrcdrhcdir83() {
    let f = Folder::new("layouts");
    let rows = quoted();
    let command = "cobaltite run --dialect MF LAYOUT.cbl";
    let program = |set: &str, item: &str| {
        format!("      $SET {set}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. LAYOUT.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 R.\n          05 A PIC X.\n          05 B {item}.\n       PROCEDURE DIVISION.\n           DISPLAY \"done\"\n           STOP RUN.\n")
    };
    for (row, wrong, right) in [
        ("COMP-6 item of 11", ("ADDRSV\"COMP-6\" COMP-6\"1\"", "PIC 9(11) COMP-6 OCCURS 2"), ("ADDRSV\"COMP-6\"", "PIC 9(11) COMP-6 OCCURS 2")),
        ("COMP-6 item of 11", ("ADDRSV\"COMP-6\" COMP-6\"1\"", "PIC 9(11) COMP-6 OCCURS 2"), ("ADDRSV\"COMP-6\" COMP-6\"1\"", "OCCURS 2.\n             10 C PIC 9(11) COMP-6")),
        ("MFSYNC\"4\"", ("MFSYNC", "PIC 9(6) COMP SYNC"), ("MFSYNC NOMFSYNC", "PIC 9(6) COMP SYNC")),
    ] {
        f.write("LAYOUT.cbl", &program(wrong.0, wrong.1));
        f.tells(command, rows.iter().find(|m| m.contains(row)).unwrap());
        f.write("LAYOUT.cbl", &program(right.0, right.1));
        f.shows(command, "done");
    }
}

/// A constant of $SET CONSTANT in $IF (HRLHLHCOMP0N, HRCDRHCDIR24): the lines of its value, those of another one, and DEFINED.
#[test]
fn constants_in_if_hrlhlhcomp0n_hrcdrhcdir24() {
    let f = Folder::new("constant");
    let (program, command) = (starting("      $SET CONSTANT RELEASE (2)"), starting("cobaltite run --dialect MF BUILD.cbl"));
    f.write("BUILD.cbl", &program);
    f.shows(&command, starting("release 2").trim());
    f.write("BUILD.cbl", &changed(&program, "RELEASE (2)", "RELEASE (3)"));
    f.shows(&command, "another release");
    f.write("BUILD.cbl", &changed(&program, "RELEASE = 2", "RELEASE DEFINED"));
    f.shows(&command, "release 2");
}

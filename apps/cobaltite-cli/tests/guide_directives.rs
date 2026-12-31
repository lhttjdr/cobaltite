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

/// Conditions of $IF (HRLHLHCOMP0N): constants of CONSTANT and of level 78, a directive from the command line, and a constant which
/// nothing defines, with the message and the remedy.
#[test]
fn conditions_of_if_hrlhlhcomp0n() {
    let f = Folder::new("conditions");
    let (program, command) = (starting("      $SET CONSTANT SITE"), starting("cobaltite run --dialect MF --directives IBMCOMP BUILD.cbl"));
    f.write("BUILD.cbl", &program);
    f.tells(&command, starting("not supported: TRACE-LEVEL").trim());
    let remedy = starting("      $SET CONSTANT TRACE-LEVEL(0)");
    f.write("BUILD.cbl", &format!("{remedy}{program}"));
    f.shows(&command, starting("pc\n").trim());
    f.shows(&changed(&command, " --directives IBMCOMP", ""), "pc\nlong");
    f.write("BUILD.cbl", &changed(&program, "TRACE-LEVEL = 1", "TRACE-LEVEL DEFINED"));
    f.shows(&command, starting("pc\n").trim());
}

/// A condition on the platform (HRLHLHCOMP0N, F_OHIvRdNqw_07PRG8U6Yw), which is not known: the message, and both remedies.
#[test]
fn conditions_on_the_platform_f_ohivrdnqw_07prg8u6yw() {
    let f = Folder::new("platform");
    let program = starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PLACE.");
    let command = starting("cobaltite run --dialect MF PLACE.cbl");
    f.write("PLACE.cbl", &program);
    f.write("on-unix.toml", &starting("# on-unix.toml"));
    f.tells(&command, starting("not supported: >>IF __unix DEFINED").trim());
    let (_, _, errors) = f.command(&command);
    assert!(errors.trim_end().ends_with("; read as on UNIX: the branch for Windows was not checked"), "{errors}");
    f.shows(&starting("cobaltite run --dialect MF --rules on-unix.toml PLACE.cbl"), "unix");
    let define = starting("cobaltite run --dialect MF --define __unix PLACE.cbl");
    f.shows(&define, "unix");
    f.shows(&changed(&define, "__unix", "__windows"), "windows");
    // The rows of the table: the same on both platforms, and a name which the source defines itself.
    f.write("PLACE.cbl", &changed(&program, "__unix DEFINED", "__unix DEFINED OR __windows DEFINED"));
    f.shows(&command, "unix");
    f.write("PLACE.cbl", &changed(&program, "       >>IF __unix", "       >>DEFINE __unix AS 1\n       >>IF __unix"));
    f.shows(&command, "unix");
}

/// The last rows of the table of conditions: a boolean value alone (YG_KLQcp4_rj44fxtt1Gug, GUID-9B910ADC), the name of a symbol of
/// Pro*COBOL (GUID-1252DB09), and the text of $DISPLAY (HRLHLHCOMP0K).
#[test]
fn booleans_symbols_and_display_yg_klqcp4_rj44fxtt1gug_guid_9b910adc_guid_1252db09_hrlhlhcomp0k() {
    let f = Folder::new("condition-rows");
    let program = |body: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{body}           DISPLAY \"ran\".\n           STOP RUN.\n");
    let command = "cobaltite run --dialect MF --preprocess P.cbl";
    let boolean = program("       >>DEFINE V AS B'1'\n       >>IF V\n           DISPLAY \"true\".\n       >>END-IF\n");
    f.write("P.cbl", &boolean);
    f.tells(command, "a boolean value is a condition alone only with BINLIT\"BOOLEAN\" in effect");
    f.write("P.cbl", &format!("      $SET BINLIT\"BOOLEAN\"\n{boolean}"));
    f.shows(command, "true\nran");
    // The same after >>EVALUATE TRUE, and with a value of the directive DEFINE (kof1742953057980 of Visual COBOL 12.0).
    let when = program("       >>DEFINE V AS B'1'\n       >>EVALUATE TRUE\n       >>WHEN V\n           DISPLAY \"true\".\n       >>END-EVALUATE\n");
    let given = format!("      $SET DEFINE V(TRUE)\n{}", program("       >>DEFINE V AS PARAMETER\n       >>IF V\n           DISPLAY \"true\".\n       >>END-IF\n"));
    for source in [&when, &given] {
        f.write("P.cbl", source);
        f.tells(command, "a boolean value is a condition alone only with BINLIT\"BOOLEAN\" in effect");
        f.write("P.cbl", &format!("      $SET BINLIT\"BOOLEAN\"\n{source}"));
        f.shows(command, "true\nran");
    }
    let sql = "cobaltite run --dialect MF --sql oracle --preprocess P.cbl";
    let symbol = |name: &str| program(&format!("           EXEC ORACLE DEFINE {name} END-EXEC.\n           EXEC ORACLE IFDEF {name} END-EXEC.\n           DISPLAY \"defined\".\n           EXEC ORACLE ENDIF END-EXEC.\n"));
    for name in ["2SITE", "SITE-2"] {
        f.write("P.cbl", &symbol(name));
        f.tells(sql, "GUID-1252DB09");
    }
    f.write("P.cbl", &symbol("SITE_2"));
    f.shows(sql, "defined\nran");
    f.write("P.cbl", &program("      $DISPLAY step one\n"));
    f.shows(command, "ran");
    let (_, out, errors) = f.command(command);
    assert!(!out.contains("step one") && errors.contains("$DISPLAY: step one"), "{out}{errors}");
}

/// `$IF` in the source and its `$END` in a copybook, and the other way round (HRLHLHCOMP02, HRLHLHCOMP0M); a COPY in the text which is
/// left out is not read (HRLHLHCOMP0N), so its `$END` ends nothing.
#[test]
fn if_and_end_in_two_texts_hrlhlhcomp02_hrlhlhcomp0m_hrlhlhcomp0n() {
    let f = Folder::new("two-texts");
    f.write("BEGIN.cpy", "      $IF V DEFINED\n");
    f.write("END.cpy", "      $END\n");
    let program = |body: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{body}           DISPLAY \"ran\".\n           STOP RUN.\n");
    let command = "cobaltite run --dialect MF -I . --preprocess P.cbl";
    let begins = program("           COPY BEGIN.\n           DISPLAY \"defined\".\n      $END\n");
    let ends = program("      $IF V DEFINED\n           DISPLAY \"defined\".\n           COPY END.\n");
    for source in [&begins, &ends] {
        f.write("P.cbl", &format!("      $SET CONSTANT V\"1\"\n{source}"));
        f.shows(command, "defined\nran");
    }
    f.write("P.cbl", &begins);
    f.shows(command, "ran");
    f.write("P.cbl", &ends);
    f.tells(command, "a COPY in the text which is left out is not read");
    f.write("P.cbl", &ends.replace("           COPY END.\n", "           COPY END.\n      $END\n"));
    f.shows(command, "ran");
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

/// A count item after a variable-length table (HRLHLHPDF40F, general rule 3): check tells it and ends with 0 and the program runs, and
/// with ODOSLIDE, or ODOOSVS, which sets it (HRCDRHCDIR8Z), nothing runs; the remedies have no message.
#[test]
fn count_item_after_a_variable_table_hrlhlhpdf40f_hrcdrhcdir8z() {
    let f = Folder::new("count-item");
    let program = starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. NOTES.");
    let (check, message) = (starting("cobaltite check --dialect MF NOTES.cbl"), starting("uncertain: NOTES-USED"));
    let run = changed(&check, " check ", " run ");
    let text = message.trim().strip_prefix("uncertain: ").unwrap();
    f.write("NOTES.cbl", &program);
    let (code, out, errors) = f.command(&check);
    assert_eq!(code, Some(0), "{out}{errors}");
    has_pieces(&format!("{out}{errors}"), message.trim(), &check);
    f.shows(&run, "done");
    for set in ["ODOSLIDE", "ODOOSVS"] {
        f.write("NOTES.cbl", &format!("      $SET {set}\n{program}"));
        f.tells(&run, text);
    }
    // Behind its own table, with the text which the pages have for it.
    let count = "          05 NOTES-USED PIC 9 VALUE 1.\n";
    let table = "          05 NOTE-CODE PIC X OCCURS 1 TO 4 DEPENDING ON NOTES-USED.\n";
    let first = "          05 ITEM-CODE PIC X OCCURS 1 TO 3 DEPENDING ON ITEMS-USED.\n";
    let own = "NOTES-USED, the number of occurrences of NOTE-CODE, must not be between the start of NOTE-CODE and the end of its record (HRLHLHPDF40F, data-name-1 of OCCURS)";
    assert!(PAGES.iter().all(|page| page.contains(own)));
    f.write("NOTES.cbl", &format!("      $SET ODOSLIDE\n{}", changed(&changed(&changed(&program, first, ""), count, ""), table, &format!("{table}{count}"))));
    f.tells(&run, own);

    let (group, count) = ("       01 ORDER-REC.\n", "          05 NOTES-USED PIC 9 VALUE 1.\n");
    let without = changed(&program, count, "");
    let own = changed(&without, group, &format!("       01 NOTES-REC.\n{count}{group}"));
    for remedy in [changed(&without, group, &format!("{group}{count}")), own] {
        let remedy = format!("      $SET ODOSLIDE\n{remedy}");
        f.write("NOTES.cbl", &remedy);
        f.shows(&run, "done");
        let (code, out, errors) = f.command(&check);
        assert!(code == Some(0) && !format!("{out}{errors}").contains("HRLHLHPDF40F"), "{remedy}: {out}{errors}");
    }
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
    shows(starting("cobaltite run --dialect MF:SX-5.0 --rules MF HELLO.cbl").trim(), &cobdir);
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
    // The program with its number as it is, as the guide says, with DISPSIGN"SEP".
    f.write("BALANCE.cbl", &changed(&program, set, &changed(&of_java, "NOINDD NOOUTDD", "NOINDD NOOUTDD DISPSIGN\"SEP\"")));
    let (code, out, errors) = f.command(translate);
    assert_eq!(code, Some(0), "{out} {errors}");
    f.shows(&command, sign.trim());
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

    // KEYCHECK (HRCDRHCDIR3Z) and CASE (HRCDRHCDIR1R): the messages of the table, and what it advises.
    let (rows, plain) = (quoted(), changed(&program, set, ""));
    let (keys, case) = ("      $SET NOKEYCHECK\n", "      $SET CASE\n");
    for (row, wrong, right) in [
        ("NOKEYCHECK", changed(&program, set, keys), format!("{keys}{plain}")),
        ("which is not before a program", changed(&program, set, case), format!("{case}{plain}")),
    ] {
        f.write("ORDERS.cbl", &wrong);
        f.tells(&command, rows.iter().find(|m| m.contains(row)).unwrap());
        f.write("ORDERS.cbl", &right);
        f.shows(&command, "done");
    }
}

/// Where a directive can stand: the example with NOCOMS85 (HRCDRHCDIR22, HRCDRHCDIR0X) and its two remedies, the message of SWITCH-TYPE (HRCDRHCDIR6V)
/// with the remedy, REMAINDER of Server Express (cyadir), and what `lint` tells of a directive which cannot be in `$SET` (INT, HRCDRHCDIR3R). The list of
/// the forms is compared by `the_guide_names_every_late_form_which_changes_nothing_hrcdrhcdir0x` of cobaltite-rules.
#[test]
fn directives_behind_the_first_line_hrcdrhcdir0x_hrcdrhcdir22_hrcdrhcdir6v_hrcdrhcdir3r() {
    let f = Folder::new("late");
    let (program, command) = (starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TOTALS."), starting("cobaltite run --dialect MF TOTALS.cbl"));
    let row = |part: &str| quoted().into_iter().find(|m| m.contains(part)).unwrap();
    let set = "      $SET NOCOMS85\n";
    f.write("TOTALS.cbl", &program);
    f.tells(&command, starting("not supported: the option NOCOMS85").trim());
    f.tells(&command, &row("which is not before the first line of COBOL code"));
    let plain = changed(&program, set, "");
    for right in [plain.clone(), format!("{set}{plain}")] {
        f.write("TOTALS.cbl", &right);
        f.shows(&command, "done");
    }

    let names = "       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES.\n           SWITCH-1 IS S1 ON STATUS IS ON1.\n       PROCEDURE DIVISION.\n";
    let with = |before: &str, between: &str, behind: &str| {
        let uses = format!("{before}           SET S1 TO ON\n{between}           IF ON1 DISPLAY \"done\" END-IF.\n{behind}");
        changed(&changed(&plain, "       PROCEDURE DIVISION.\n", names), "           DISPLAY \"done\".\n", &uses)
    };
    let two = "      $SET SWITCH-TYPE\"2\"\n";
    f.write("TOTALS.cbl", &with("", two, ""));
    f.tells(&command, &row("a program has one kind of switches here"));
    for right in [with(two, "", ""), with("", "", two)] {
        f.write("TOTALS.cbl", &right);
        f.shows(&command, "done");
    }

    // The status of the command and whether its messages have this text.
    let has = |command: &str, text: &str| {
        let (code, out, errors) = f.command(command);
        (code, format!("{out}{errors}").contains(text))
    };
    let one = "      $SET REMAINDER\"1\"\n";
    let late = changed(&program, set, one);
    for release in ["SX-4.0-SP2", "LEVEL-11"] {
        let command = format!("cobaltite run --dialect MF:{release} --rules MF TOTALS.cbl");
        f.write("TOTALS.cbl", &late);
        f.tells(&command, "not supported: the option REMAINDER\"1\", which is not before the first line of COBOL code (cyadir of Server Express 1.0 to 5.1");
        f.write("TOTALS.cbl", &format!("{one}{plain}"));
        f.shows(&command, "done");
    }
    f.write("TOTALS.cbl", &late);
    f.shows(&command, "done");

    f.write("TOTALS.cbl", &changed(&program, set, "      $SET INT\"x\"\n"));
    f.shows(&command, "done");
    let lint = "cobaltite lint --dialect MF TOTALS.cbl";
    assert_eq!(has(lint, "leave it out, or give it with --directives"), (Some(1), true));
    f.write("TOTALS.cbl", &plain);
    f.shows("cobaltite run --dialect MF --directives INT\"x\" TOTALS.cbl", "done");
    assert_eq!(has(lint, "in the source is taken here"), (Some(0), false));

    // The example with TIME (HRCDRHCDIR70): what `check` and `lint` say of a directive which its page does not let be in $SET.
    let timed = starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TIMED.");
    let lint_command = starting("cobaltite lint --dialect MF TIMED.cbl");
    let time_warning = starting("the directive TIME in the source is taken here");
    assert_eq!(lint_command.trim(), "cobaltite lint --dialect MF TIMED.cbl");
    f.write("TIMED.cbl", &timed);
    f.shows("cobaltite run --dialect MF TIMED.cbl", "done");
    let (code, out, errors) = f.command("cobaltite check --dialect MF TIMED.cbl");
    assert!(code == Some(0) && format!("{out}{errors}").contains(time_warning.trim()), "check: {code:?} {out}{errors}");
    assert_eq!(has(lint_command.trim(), time_warning.trim()), (Some(1), true));
}

/// Each READ goes by the last RETRYLOCK or NORETRYLOCK before it (HRCDRHCDIR5P): the program of the guide stops as it is told there and goes on with its
/// remedy, the reverse has the other one, and one file can have a READ of each kind.
#[test]
fn retrylock_for_some_reads_of_the_guide_hrcdrhcdir5p() {
    let f = Folder::new("retrylock");
    let (retry, no_retry) = ("      $SET RETRYLOCK\n", "      $SET NORETRYLOCK\n");
    let program = starting("      $SET RETRYLOCK\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. STOCK.");
    let (command, message) = (starting("cobaltite run --dialect MF STOCK.cbl"), starting("READ of a record of the file LISTING"));
    let contained = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SHOWS.\n";
    let before_contained = |text: &str, set: &str| changed(text, contained, &format!("{set}{contained}"));
    let plain = program.strip_prefix(retry).unwrap();
    // The two programs which wait, and what the table tells for each.
    for (waits, remedy) in [(program.clone(), before_contained(&program, no_retry)), (before_contained(plain, retry), before_contained(plain, no_retry))] {
        f.write("STOCK.cbl", &waits);
        f.tells(&command, message.trim());
        f.write("STOCK.cbl", &remedy);
        f.shows(&command, "in use");
    }
    // What the reverse has to set to wait as before.
    f.write("STOCK.cbl", &before_contained(&program, retry));
    f.tells(&command, message.trim());
    // Two READ of one file.
    let read = "           READ CHANGES\n";
    f.write("STOCK.cbl", &before_contained(&changed(&program, read, &format!("{read}{no_retry}           READ LISTING\n           IF S2 = X\"3944\" DISPLAY \"in use\" END-IF\n")), no_retry));
    f.shows(&command, "in use\nin use");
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

/// SYNC with ACUSYNC (GUID-363C40C7): the filler, no SYNC, and what no page tells with MFSYNC"4" (HRCDRHCDIR83).
#[test]
fn sync_with_acusync_guid_363c40c7_hrcdrhcdir83() {
    let f = Folder::new("acusync");
    let (program, command) = (starting("      $SET ACUSYNC\n"), starting("cobaltite run --dialect MF RATES.cbl"));
    for (set, length) in [("ACUSYNC", starting("16\n").trim()), ("ACUSYNC MFSYNC\"8\"", "16")] {
        f.write("RATES.cbl", &changed(&program, "ACUSYNC", set));
        f.shows(&command, length);
    }
    // DISPLAY of DIALECT"ACU" needs a screen.
    f.write("RATES.cbl", &changed(&changed(&program, "ACUSYNC", "DIALECT\"ACU\""), "DISPLAY N", "MOVE N TO RETURN-CODE"));
    let (code, _, errors) = f.command(&command);
    assert_eq!(code, Some(16), "{errors}");
    f.write("RATES.cbl", &changed(&program, "COMP SYNC", "COMP"));
    f.shows(&command, "09");
    f.write("RATES.cbl", &changed(&program, "ACUSYNC", "ACUSYNC MFSYNC\"4\""));
    f.tells(&command, quoted().iter().find(|m| m.contains("UDI081")).unwrap());
}

/// A b"" literal is a number by default (GUID-9B910ADC), refused where its digits count, and characters with BINLIT"BOOLEAN".
#[test]
fn binary_literals_guid_9b910adc() {
    let f = Folder::new("binlit");
    let (program, command) = (starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. BITS."), starting("cobaltite run --dialect MF BITS.cbl"));
    let refusal = quoted().into_iter().find(|m| m.contains("UDI083")).unwrap();
    f.write("BITS.cbl", &program);
    f.shows(&command, starting("005\n").trim());
    f.write("BITS.cbl", &changed(&program, "MOVE B\"101\" TO N", "DISPLAY B\"101\""));
    f.tells(&command, &refusal);
    let characters = changed(&program, "PIC 9(3)", "PIC X(3)");
    f.write("BITS.cbl", &characters);
    f.tells(&command, &refusal);
    f.write("BITS.cbl", &format!("{}{characters}", starting("      $SET BINLIT\"BOOLEAN\"")));
    f.shows(&command, "101");
}

/// A sort in the order of NATIVE"EBCDIC" (HRCDRHCDIR4I, HRLHLHACHA01) with a name in kanji: it stops (UDI084), and each of the two
/// ways out gives the order which the guide shows; and of two ranges the certain one comes first.
#[test]
fn order_of_native_ebcdic_udi084_hrcdrhcdir4i_hrlhlhacha01() {
    let f = Folder::new("native-ebcdic");
    let refusal = quoted().into_iter().find(|m| m.contains("UDI084")).unwrap();
    let program = starting("      $SET NATIVE\"EBCDIC\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. NAMES.");
    let command = starting("cobaltite run --dialect MF NAMES.cbl");
    f.write("NAMES.cbl", &program);
    f.tells(&command, &refusal);
    let accepted = starting("cobaltite run --dialect MF --unspecified UDI084=unguaranteed NAMES.cbl");
    f.shows(&accepted, starting("山田\n").trim());
    assert!(f.command(&accepted).2.contains("warning: UDI084 "));
    // The order of ASCII, for the SORT and for the program.
    let ascii = starting("4711-A\n");
    let phrase = quoted_in_text("COLLATING SEQUENCE IS ASCII-ORDER");
    f.write("NAMES.cbl", &changed(&program, "KEY NAME\n", &format!("KEY NAME\n               {phrase}\n")));
    f.shows(&command, ascii.trim());
    let computer = quoted_in_text("OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS ASCII-ORDER.");
    f.write("NAMES.cbl", &changed(&program, "       SPECIAL-NAMES.\n", &format!("       {computer}\n       SPECIAL-NAMES.\n")));
    f.shows(&command, ascii.trim());

    let ranges = starting("      $SET NATIVE\"EBCDIC\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. RANGES.");
    let command = starting("cobaltite run --dialect MF RANGES.cbl");
    f.write("RANGES.cbl", &ranges);
    f.tells(&command, &refusal);
    f.write("RANGES.cbl", &changed(&ranges, "VALUE \"[\" THRU \"5\" \"1\" THRU \"3\"", quoted_in_text("VALUE \"1\" THRU \"3\" \"[\" THRU \"5\"")));
    f.shows(&command, "WANTED");
}

/// What is not done yet with NATIVE"EBCDIC" (HRLHLHPDF205, HRLHLHPDFC04, HRLHLHPDF406): each row of the table of the guide is
/// refused before the run, and what it says to write instead runs.
#[test]
fn alphabets_and_classes_with_native_ebcdic_hrlhlhpdf205_hrlhlhpdfc04_hrlhlhpdf406() {
    let f = Folder::new("native-ebcdic-not-yet");
    let rows = quoted();
    let message = |piece: &str| rows.iter().find(|m| m.contains(piece)).unwrap();
    let (alphabet, native) = (message("only STANDARD-1, STANDARD-2 and ASCII"), message("goes by the native order"));
    let command = |name: &str| format!("cobaltite run --dialect MF {name}.cbl");
    // A program of these special names, with a file F of this FD.
    let program = |computer: &str, names: &str, fd: &str, procedure: &str| {
        format!(
            "      $SET NATIVE\"EBCDIC\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n{computer}       SPECIAL-NAMES.\n           {names}.\n       \
             INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO \"f\".\n       DATA DIVISION.\n       FILE SECTION.\n       FD F{fd}.\n       01 R PIC X(2).\n       WORKING-STORAGE SECTION.\n       \
             01 X PIC X VALUE \"5\".\n       PROCEDURE DIVISION.\n{procedure}           STOP RUN.\n"
        )
    };
    let refused_and_runs = |refused: &str, message: &str, instead: &str, expected: &str| {
        f.write("P.cbl", refused);
        f.tells(&command("P"), message);
        assert_eq!(f.command(&command("P")).1, "", "{refused}");
        f.write("P.cbl", instead);
        f.shows(&command("P"), expected);
    };
    // The class.
    let test = "           DISPLAY \"START\"\n           IF X IS DIGITS DISPLAY \"DIGIT\" END-IF\n";
    let class = |text: &str| program("", quoted_in_text(text), "", test);
    refused_and_runs(&class("CLASS DIGITS IS \"0\" THRU \"9\""), native, &class("CLASS DIGITS IS \"0123456789\""), "START\nDIGIT");
    // The symbolic character.
    let symbol = |text: &str| program("", &format!("ALPHABET ASCII-ORDER IS STANDARD-1\n           {}", quoted_in_text(text)), "", "           MOVE BIG-A TO X\n           DISPLAY X\n");
    refused_and_runs(&symbol("SYMBOLIC CHARACTERS BIG-A IS 194"), native, &symbol("SYMBOLIC CHARACTERS BIG-A IS 66 IN ASCII-ORDER"), "A");
    // CODE-SET.
    let host = quoted_in_text("ALPHABET HOST IS NATIVE");
    let write = "           OPEN OUTPUT F\n           MOVE \"a1\" TO R\n           WRITE R\n           CLOSE F\n           DISPLAY \"WRITTEN\"\n";
    let coded = program("", host, &format!(" {}", quoted_in_text("CODE-SET IS HOST")), write);
    refused_and_runs(&coded, alphabet, &program("", host, "", write), "WRITTEN");
    assert_eq!(std::fs::read(f.0.join("f")).unwrap(), b"a1");

    // The order of a SORT, and of a program.
    let names = starting("      $SET NATIVE\"EBCDIC\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. NAMES.").replace("山田", "ACME-1");
    let (standard, key) = ("ALPHABET ASCII-ORDER IS STANDARD-1", "KEY NAME\n");
    let sorts = |alphabet: &str, name: &str| changed(&changed(&names, standard, quoted_in_text(alphabet)), key, &format!("KEY NAME\n               COLLATING SEQUENCE IS {name}\n"));
    let whole = |alphabet: &str, name: &str| {
        let computer = format!("       OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS {name}.\n       SPECIAL-NAMES.\n");
        changed(&changed(&names, standard, quoted_in_text(alphabet)), "       SPECIAL-NAMES.\n", &computer)
    };
    for text in ["ALPHABET HOST IS EBCDIC", "ALPHABET HOST IS NATIVE"] {
        for refused in [sorts(text, "HOST"), whole(text, "HOST")] {
            refused_and_runs(&refused, alphabet, &names, "suzuki\nACME-1\nSUZUKI\n4711-A");
        }
    }
    let own = sorts("ALPHABET OWN IS \"Z\" \"A\"", "OWN");
    refused_and_runs(&own, alphabet, &changed(&own, "      $SET NATIVE\"EBCDIC\"\n", ""), "ACME-1\n4711-A\nSUZUKI\nsuzuki");
    // A program with another order: the SORT is in a program of its own, which it calls.
    let computer = "       OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS ASCII-ORDER.\n       SPECIAL-NAMES.\n           ALPHABET HOST IS EBCDIC\n";
    let both = changed(&changed(&names, "       SPECIAL-NAMES.\n", computer), key, "KEY NAME\n               COLLATING SEQUENCE IS HOST\n");
    f.write("P.cbl", &both);
    f.tells(&command("P"), alphabet);
    let caller = program("       OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS ASCII-ORDER.\n", standard, "", "           IF X < \"A\" DISPLAY \"ASCII\" END-IF\n           CALL \"NAMES\"\n");
    f.write("P.cbl", &caller);
    f.write("NAMES.cbl", &changed(&names, "STOP RUN", "GOBACK"));
    f.shows("cobaltite run --dialect MF P.cbl NAMES.cbl", "ASCII\nsuzuki\nACME-1\nSUZUKI\n4711-A");
}

/// The special register CURRENT-DATE (HRLHLHCLANU020) by its directive (HRCDRHCDIR2C), and where it is refused.
#[test]
fn current_date_hrcdrhcdir2c_hrlhlhclanu020() {
    let f = Folder::new("current-date");
    let (program, command) = (starting("      $SET CURRENT-DATE\"DDMMYY\""), starting("cobaltite run --dialect MF TODAY.cbl"));
    let line = "      $SET CURRENT-DATE\"DDMMYY\"\n";
    // Both orders in one run, with the date of the function, so that midnight between two runs does not count.
    let both = changed(&changed(&program, "           DISPLAY D\n", "           DISPLAY D\n      $SET CURRENT-DATE\"MMDDYY\"\n           MOVE CURRENT-DATE TO D\n           DISPLAY D\n           DISPLAY FUNCTION CURRENT-DATE\n"), line, line);
    f.write("TODAY.cbl", &both);
    let (code, out, errors) = f.command(&command);
    assert_eq!(code, Some(0), "{errors}");
    let lines: Vec<&str> = out.lines().collect();
    let [day_first, month_first, now] = &lines[..] else { panic!("{out}") };
    let (year, month, day) = (&now[2..4], &now[4..6], &now[6..8]);
    assert_eq!((*day_first, *month_first), (&*format!("{day}/{month}/{year}"), &*format!("{month}/{day}/{year}")));
    f.write("TODAY.cbl", &program);
    let (code, out, errors) = f.command(&command);
    assert_eq!((code, out.trim().len()), (Some(0), 8), "{errors}");
    let rows = quoted();
    f.write("TODAY.cbl", &changed(&program, "DISPLAY D", "DISPLAY CURRENT-DATE"));
    f.tells(&command, rows.iter().find(|m| m.contains("valid only as the sending area")).unwrap());
    let server_express = starting("cobaltite run --dialect MF:SX-2.2 --rules MF TODAY.cbl");
    let without = changed(&program, line, "");
    f.write("TODAY.cbl", &program);
    f.tells(&server_express, "its value is DDMMYYYY or MMDDYYYY in Server Express 2.0 and 2.2");
    // Also "MMDDYY", in a program without the register, which runs when the directive is removed.
    let no_register = changed(&program, "MOVE CURRENT-DATE TO D", "MOVE \"X\" TO D");
    f.write("TODAY.cbl", &changed(&no_register, line, "      $SET CURRENT-DATE\"MMDDYY\"\n"));
    f.tells(&server_express, "its value is DDMMYYYY or MMDDYYYY in Server Express 2.0 and 2.2");
    f.write("TODAY.cbl", &changed(&no_register, line, ""));
    let (code, out, errors) = f.command(&server_express);
    assert_eq!((code, out.trim()), (Some(0), "X"), "{errors}");
    f.write("TODAY.cbl", &without);
    f.tells(&server_express, rows.iter().find(|m| m.contains("UDI082")).unwrap());
    f.write("TODAY.cbl", &changed(&without, "MOVE CURRENT-DATE", "MOVE FUNCTION CURRENT-DATE"));
    let (code, out, errors) = f.command(&server_express);
    assert!(code == Some(0) && out.starts_with("20") && out.trim().len() == 8, "{out} {errors}");
}

/// The size of pointers by the platform, as the guide has it (HRCDRHCDIR92, wxl1742952461947): refused without one, then the two outputs.
#[test]
fn size_of_pointers_of_the_guide_hrcdrhcdir92_wxl1742952461947() {
    let f = Folder::new("p64");
    f.write("SIZES.cbl", &starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SIZES."));
    let refused = "not supported: NODE, whose length or contents depend on the size of a pointer, as addresses and RETURN-CODE have 8 bytes with P64, …";
    assert!(PAGES.iter().all(|page| page.contains(refused)));
    let (code, out, errors) = f.command(starting("cobaltite run --dialect MF SIZES.cbl").trim());
    assert!(code != Some(0) && !out.contains("a node has"), "{code:?} {out}");
    has_pieces(&(out + &errors), refused, "run");
    let command = starting("cobaltite run --dialect MF --rules unix.toml SIZES.cbl");
    for (platform, length) in [("unix", 14), ("windows", 10)] {
        assert!(PAGES.iter().all(|page| page.contains(&format!("| `{platform}` | `a node has {length:09} bytes` |"))));
        f.write("unix.toml", &format!("format = 1\nname = \"unix-mf\"\nextends = [\"MF\"]\nplatform = \"{platform}\"\n"));
        let (code, out, errors) = f.command(command.trim());
        assert_eq!((code, out.trim()), (Some(0), format!("a node has {length:09} bytes").as_str()), "{platform}: {errors}");
    }
}

/// The two uses of RETURN-CODE which give another result with 8 bytes (HRCDRHCDIR5S), as the guide has them with each remedy, and
/// LITVAL-SIZE, which is refused with 8 bytes (HRCDRHCDIR47).
#[test]
fn return_code_of_eight_bytes_of_the_guide_hrcdrhcdir5s_hrcdrhcdir47() {
    let f = Folder::new("return-code");
    f.write("unix.toml", "format = 1\nname = \"unix-mf\"\nextends = [\"MF\"]\nplatform = \"unix\"\n");
    let command = starting("cobaltite run --dialect MF --rules unix.toml CODES.cbl");
    let program = starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CODES.");
    let shows = |source: &str, text: &str, argument: &str| {
        f.write("CODES.cbl", source);
        f.shows(command.trim(), &format!("{}\n{}", quoted_in_text(&format!("as text {text}")), quoted_in_text(&format!("as argument {argument}"))));
    };
    let (small, none) = ("000000012", "000000000");
    shows(&program, none, none);
    let by_number = changed(&program, "           MOVE RETURN-CODE TO SHORT-TEXT.", "           MOVE RETURN-CODE TO SHORT-NUMBER.\n           MOVE SHORT-NUMBER TO SHORT-TEXT.");
    let as_text = changed(&by_number, "       01 SHORT-TEXT PIC X(9).", "       01 SHORT-TEXT PIC X(9).\n       01 SHORT-NUMBER PIC 9(9).");
    shows(&as_text, small, none);
    shows(&changed(&program, "PIC S9(9) COMP", quoted_in_text("PIC S9(18) COMP")), none, small);
    for directive in ["NOP64", "RTNCODE-SIZE\"4\"", "NOP64 LITVAL-SIZE\"2\""] {
        shows(&format!("      $SET {directive}\n{program}"), small, small);
    }
    f.write("CODES.cbl", &format!("      $SET LITVAL-SIZE\"2\"\n{program}"));
    f.tells(command.trim(), "LITVAL-SIZE");
}

/// CALL with GIVING takes the system area, which has the size of an address (HRLHLHPDFC06, HRLHLHPDF602): with 8 bytes an item of 4 stops
/// the run, and each remedy of the guide gives the 7. RTNCODE-SIZE is none.
#[test]
fn call_giving_with_eight_bytes_of_the_guide_hrlhlhpdfc06_hrlhlhpdf602() {
    let f = Folder::new("call-giving");
    f.write("unix.toml", "format = 1\nname = \"unix-mf\"\nextends = [\"MF\"]\nplatform = \"unix\"\n");
    let command = starting("cobaltite run --dialect MF --rules unix.toml ASKS.cbl");
    let program = starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. ASKS.");
    let message = starting("GIVES gives back 8 bytes");
    f.write("ASKS.cbl", &program);
    f.tells(command.trim(), message.trim());
    f.write("ASKS.cbl", &format!("      $SET RTNCODE-SIZE\"4\"\n{program}"));
    f.tells(command.trim(), message.trim());
    f.write("ASKS.cbl", &format!("      $SET NOP64\n{program}"));
    f.shows(command.trim(), quoted_in_text("answer +0000000007"));
    f.write("ASKS.cbl", &changed(&program, "PIC S9(9) COMP-5", quoted_in_text("PIC S9(18) COMP-5")));
    f.shows(command.trim(), "answer +0000000000000000007");
    // After the CALL, RETURN-CODE has what the program gave back, which is also the status of the run.
    f.write("ASKS.cbl", &changed(&changed(&program, " GIVING ANSWER", ""), "DISPLAY \"answer \" ANSWER.", "DISPLAY \"answer \" RETURN-CODE."));
    let (code, out, errors) = f.command(command.trim());
    assert_eq!((code, out.trim()), (Some(7), "answer +000000000000000007"), "{errors}");
    let by_code = changed(&changed(&program, " GIVING ANSWER", ""), "DISPLAY \"answer \" ANSWER.", "DISPLAY \"answer \" RETURN-CODE.");
    f.write("ASKS.cbl", &changed(&by_code, "           STOP RUN.", &format!("           {}.\n           STOP RUN.", quoted_in_text("MOVE 0 TO RETURN-CODE"))));
    f.shows(command.trim(), "answer +000000000000000007");
}

/// IDENTIFIERLEN (GUID-E0DE015B): the messages of the table, the program with the remedy, and the warning with the written word
/// and the cut one, from `run` and `check`. The literal of CALL is not cut (HRCDRHCDIR99).
#[test]
fn names_longer_than_identifierlen_guid_e0de015b_hrcdrhcdir99() {
    let f = Folder::new("identifierlen");
    let (program, command) = (starting("      $SET IDENTIFIERLEN\"30\"\n"), starting("cobaltite run --dialect MF BALANCES.cbl"));
    f.write("BALANCES.cbl", &program);
    f.tells(&command, starting("not supported: CALL of CUSTOMER-").trim());
    f.tells(&command, quoted().iter().find(|m| m.contains("UDI080")).unwrap());
    // No level has a value to take, and it is the same where the program is in another file.
    let (main, called) = program.split_once("       END PROGRAM BALANCES.\n").unwrap();
    f.write("MAIN.cbl", main);
    f.write("PRINT.cbl", &format!("{}{called}", starting("      $SET IDENTIFIERLEN\"30\"\n").lines().next().unwrap().to_string() + "\n"));
    for level in ["refuse", "measured", "unguaranteed"] {
        for files in ["BALANCES.cbl", "MAIN.cbl PRINT.cbl"] {
            let (code, out, errors) = f.command(&command.replace("BALANCES.cbl", files).replace(" run ", &format!(" run --unspecified {level} ")));
            assert!(code == Some(1) && out.is_empty() && errors.contains("(UDI080 "), "{level} {files}: {code:?} {out} {errors}");
        }
    }
    let call = starting("           CALL \"CUSTOMER-");
    let right = changed(&program, "           CALL \"CUSTOMER-BALANCE-OF-LAST-MONTH-PRINT\"\n", &call);
    f.write("BALANCES.cbl", &right);
    f.shows(&command, starting("120\n").trim());
    let warning = starting("BALANCES.cbl: warning: 6:11: the word CUSTOMER-");
    for command in [command.clone(), command.replace(" run ", " check ")] {
        let (code, _, errors) = f.command(&command);
        assert_eq!(code, Some(0), "{command}: {errors}");
        has_pieces(&errors, warning.trim(), &command);
    }
    // The last byte which counts is within a character.
    f.write("BALANCES.cbl", &right.replace("CUSTOMER-BALANCE-OF-LAST-MONTH-202", "A漢漢漢漢漢漢漢漢漢漢-"));
    f.tells(&command, quoted().iter().find(|m| m.contains("is within a character")).unwrap());
}

/// SSRANGE (HRCDRHCDIR6Q): a part of an item of LINKAGE goes on in the level 01 of the argument (HRLHLHEXAM04), what stops it, and
/// that an item of WORKING-STORAGE stops as before.
#[test]
fn parts_beyond_an_item_of_linkage_hrlhlhexam04_hrcdrhcdir6q() {
    let f = Folder::new("parts-of-linkage");
    let (program, command) = (starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PARTS."), starting("cobaltite run --dialect MF PARTS.cbl"));
    f.write("PARTS.cbl", &program);
    f.shows(&command, starting("ATANAKA").trim());
    let outside = starting("FIRST-BYTE(1:7) is not within");
    let checked = starting("      $SET SSRANGE\"2\"\n");
    for set in [checked.clone(), checked.replace('2', "3"), checked.replace("\"2\"", "")] {
        f.write("PARTS.cbl", &format!("{set}{program}"));
        f.tells(&command, outside.trim());
    }
    f.write("PARTS.cbl", &format!("{}{program}", checked.replace('2', "1")));
    f.shows(&command, "ATANAKA");
    f.write("PARTS.cbl", &changed(&program, "VALUE 7.", "VALUE 8."));
    f.tells(&command, starting("FIRST-BYTE goes up to byte 8").trim());
    f.write("PARTS.cbl", &changed(&program, "FIRST-BYTE(1:N)", "FIRST-BYTE(1:7)"));
    f.shows(&command, "ATANAKA");
    // The item of RETURNING in the header (HRLHLHDPF602).
    let (program, command) = (starting("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. GETS."), starting("cobaltite run --dialect MF GETS.cbl"));
    f.write("GETS.cbl", &program);
    f.shows(&command, starting("BSUZUKI").trim());
    f.write("GETS.cbl", &format!("{checked}{program}"));
    f.tells(&command, "RESULT(1:7) is not within its 1 characters");
}

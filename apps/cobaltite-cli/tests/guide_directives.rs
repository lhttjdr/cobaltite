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
    let found: Vec<String> = examples().into_iter().filter(|e| e.starts_with(text)).collect();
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
        let mut words = command.split_whitespace();
        assert_eq!(words.next(), Some("cobaltite"), "{command}");
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(&self.0).output().unwrap();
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
        let mut rest = errors.as_str();
        for piece in message.split('…').map(str::trim).filter(|p| !p.is_empty()) {
            let Some((_, after)) = rest.split_once(piece) else { panic!("{command}: {piece}: {errors}") };
            rest = after;
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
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
    for version in ["2.1", "4.0", "5.0", "11.0"] {
        f.shows(&by_version(version), "done");
    }
    f.shows(&command, "done");

    f.write("FLAGS.cbl", &changed(&changed(&program, item, ""), table, &format!("{item}{table}")));
    f.shows(&by_version("4.0"), "done");
    for command in [by_version("5.0"), command.clone()] {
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

/// Values by version: SSRANGE"3" came with 3.0 (HRCDRHCDIR6Q); SSRANGE"2" before 3.0 is the point UDI073, and COMP-6"3" before
/// 2.2 Update 2 (GUID-338E190E, HRCDRHCDIR21) UDI074. The version is set in cobaltite.toml or on the command line, the value
/// is left out, or the point is accepted.
#[test]
fn values_which_came_with_a_version_hrcdrhcdir6q_guid_338e190e_hrcdrhcdir21() {
    let f = Folder::new("values");
    let (program, before) = (starting("      $SET SSRANGE\"3\"\n"), starting("cobaltite run --dialect MF:2.3U2 PART.cbl"));
    let with_set = |set: &str| f.write("PART.cbl", &changed(&program, "SSRANGE\"3\"", set));
    let rows = quoted();
    let [three, two, comp_6] = &rows[3..] else { panic!("{rows:?}") };
    let at = |version: &str| changed(&before, "MF:2.3U2", &format!("{version} --rules MF"));

    f.write("PART.cbl", &program);
    f.tells(&before, three);
    let remedies = starting("cobaltite run --project . PART.cbl");
    let [in_project, alone] = remedies.lines().collect::<Vec<_>>()[..] else { panic!("{remedies}") };
    f.shows(alone, "ab");
    f.shows(&at("MF"), "ab");
    let settings = starting("[project]\n");
    f.write("cobaltite.toml", &settings);
    f.shows(in_project, "ab");
    f.write("cobaltite.toml", &changed(&settings, "MF:3.0", "MF:2.3U2"));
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
    let accepting = starting("cobaltite run --dialect MF:2.3U2 --unspecified UDI073=unguaranteed PART.cbl");
    warns(accepting.trim(), "UDI073");
    let accepted = format!("{}\n{}", changed(&settings, "MF:3.0", "MF:2.2U1"), starting("[unspecified]\n"));
    f.write("cobaltite.toml", &accepted);
    warns(in_project, "UDI073");
    with_set("COMP-6\"3\"");
    warns(in_project, "UDI074");
    std::fs::remove_file(f.0.join("cobaltite.toml")).unwrap();
    // SSRANGE"3" stays refused.
    f.write("PART.cbl", &program);
    f.tells(&changed(&before, "run ", "run --unspecified unguaranteed "), three);
    with_set("COMP-6\"3\"");
    f.tells(&at("MF:2.2U1"), comp_6);
    f.tells(&at("MF:17"), comp_6);
    for version in ["MF:2.2U2", "MF:18", "MF"] {
        f.shows(&at(version), "ab");
    }

    // Without the value, and without the directive.
    let plain = changed(&program, "      $SET SSRANGE\"3\"\n", &starting("      $SET SSRANGE\n"));
    f.write("PART.cbl", &plain);
    f.shows(&before, "ab");
    f.write("PART.cbl", &changed(&program, "      $SET SSRANGE\"3\"\n", ""));
    f.shows(&at("MF:2.2U1"), "ab");

    // A part of the length 0 is for "3" alone.
    let empty = |source: &str| f.write("PART.cbl", &changed(source, "L PIC 9 VALUE 2.", "L PIC 9 VALUE 0."));
    empty(&program);
    f.shows(alone, "");
    empty(&plain);
    let (code, out, errors) = f.command(&before);
    assert!(code != Some(0) && format!("{out}{errors}").contains("X(1:0) is not within its 5 characters"), "{code:?} {out} {errors}");
}

/// The same values from outside the source, in cobol.dir (HHBUCHCOMP09) and with --directives: SSRANGE"2" before 3.0 (UDI073,
/// HRCDRHCDIR6Q) and COMP-6"3" before 2.2 Update 2 (UDI074, HRCDRHCDIR21, GUID-338E190E) are refused at the default and at
/// `measured`, and taken with one warning at `unguaranteed`. SSRANGE"3" before 3.0 is refused at every level.
#[test]
fn values_from_outside_the_source_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e_hhbuchcomp09() {
    let f = Folder::new("outside");
    f.write("PART.cbl", &changed(&starting("      $SET SSRANGE\"3\"\n"), "      $SET SSRANGE\"3\"\n", ""));
    let rows = quoted();
    let [three, two, comp_6] = &rows[3..] else { panic!("{rows:?}") };
    let cases = [
        ("SSRANGE\"3\"", ["MF:2.1", "MF:2.3U2"], "MF:3.0", three, None),
        ("SSRANGE\"2\"", ["MF:2.1", "MF:2.3U2"], "MF:3.0", two, Some("UDI073")),
        ("COMP-6\"3\"", ["MF:2.1", "MF:2.2U1"], "MF:2.2U2", comp_6, Some("UDI074")),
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

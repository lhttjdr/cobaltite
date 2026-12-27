//! The user guide on the names of the versions of Micro Focus (docs/using/versions.md; the same in the three languages): the
//! table from the old names to the new ones is that of releases/MF.toml, an old name is refused with the message of the guide
//! wherever a setting has it, and the examples pass.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

use cobaltite_rules::releases::micro_focus;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/versions.md"),
    include_str!("../../../docs/zh/using/versions.md"),
    include_str!("../../../docs/ja/using/versions.md"),
];
const PROGRAM: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       PROCEDURE DIVISION.\n           DISPLAY \"RUN\".\n           STOP RUN.\n";

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-versions-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = Folder(dir);
        f.write("PROG.cbl", PROGRAM);
        f
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::create_dir_all(self.0.join(name).parent().unwrap()).unwrap();
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// Runs a command in this folder: its exit code, its output and its errors.
    fn command(&self, command: &str) -> (Option<i32>, String, String) {
        let mut words = command.split_whitespace();
        assert_eq!(words.next(), Some("cobaltite"), "{command}");
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(&self.0).output().unwrap();
        (out.status.code(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    }

    /// The command stops with this message, and nothing was executed or found.
    #[track_caller]
    fn refuses(&self, command: &str, message: &str) {
        let (code, out, errors) = self.command(command);
        assert_eq!((code, out.as_str()), (Some(2), ""), "{command}: {errors}");
        assert!(errors.contains(message), "{command}: {message}: {errors}");
    }

    #[track_caller]
    fn passes(&self, command: &str) -> String {
        let (code, out, errors) = self.command(command);
        assert_eq!(code, Some(0), "{command}: {out}{errors}");
        out
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What is between backquotes in a cell of a table: ``a \`b\` `` has backquotes itself.
fn quoted(cell: &str) -> &str {
    let cell = cell.trim();
    match cell.strip_prefix("``") {
        Some(rest) => rest.trim_end_matches("``").trim(),
        None => cell.trim_matches('`'),
    }
}

/// The rows of the tables of a page, by their cells, without the headings.
fn rows(page: &str) -> Vec<Vec<&str>> {
    let lines: Vec<&str> = page.lines().collect();
    let is_heading = |i: usize| lines.get(i + 1).is_some_and(|next| next.starts_with("| ---"));
    let of_table = (0..lines.len()).filter(|&i| lines[i].starts_with("| ") && !lines[i].starts_with("| ---") && !is_heading(i));
    of_table.map(|i| lines[i].trim_matches('|').split(" | ").map(str::trim).collect()).collect()
}

/// The table: each product with its old name and its new one, and the levels in one row.
#[test]
fn table_of_the_names() {
    let mut names: BTreeSet<(String, String)> = BTreeSet::new();
    for release in micro_focus().releases() {
        let was = release.was.unwrap();
        if was.parse::<u32>().is_ok() {
            assert_eq!(release.name, format!("LEVEL-{was}"));
        } else {
            names.insert((format!("MF:{was}"), format!("MF:{}", release.name)));
        }
    }
    for page in PAGES {
        let table: Vec<_> = rows(page).into_iter().filter(|r| r.len() == 3).collect();
        let (levels, products) = table.split_last().unwrap();
        let of_page: BTreeSet<(String, String)> = products.iter().map(|r| (quoted(r[1]).to_string(), quoted(r[2]).to_string())).collect();
        assert_eq!((of_page, products.len()), (names.clone(), names.len()));
        assert!(levels[1].starts_with("`MF:1`") && levels[1].ends_with("`MF:24`"), "{levels:?}");
        assert!(levels[2].starts_with("`MF:LEVEL-1`") && levels[2].ends_with("`MF:LEVEL-24`"), "{levels:?}");
    }
}

/// An old name in each of the settings is refused with the message of the guide, and nothing is executed.
#[test]
fn old_names_are_refused_with_the_new_one() {
    let messages = PAGES.map(|page| rows(page).into_iter().filter(|r| r.len() == 2).map(|r| quoted(r[1])).collect::<Vec<_>>());
    assert!(messages[0] == messages[1] && messages[0] == messages[2], "{messages:?}");
    let [option, dialect, syntax, rule_file, mark] = messages[0][..] else { panic!("{messages:?}") };
    let f = Folder::new("old");
    for command in ["run", "check", "lint", "java", "rules"] {
        f.refuses(&format!("cobaltite {command} --dialect MF:2.3U2 PROG.cbl"), option);
    }
    f.refuses("cobaltite run --dialect mf:2.3u2 PROG.cbl", option);
    f.refuses("cobaltite run --dialect MF:12 PROG.cbl", "Unknown dialect: MF:12. It is now called MF:LEVEL-12.");

    for (setting, message) in [("dialect", dialect), ("syntax", syntax)] {
        for table in ["[source]\n", "[[override]]\nfiles = \"PROG.cbl\"\n"] {
            f.write("cobaltite.toml", &format!("[project]\nsources = [\".\"]\n{table}{setting} = \"MF:2.3U2\"\n"));
            for command in ["run", "check", "lint"] {
                f.refuses(&format!("cobaltite {command} --project . PROG.cbl"), message);
            }
        }
    }

    f.write("our.toml", "format = 1\nname = \"our\"\nextends = [\"MF\"]\nsyntax = \"MF:2.3U2\"\n");
    for command in ["run", "check"] {
        f.refuses(&format!("cobaltite {command} --rules our.toml PROG.cbl"), rule_file);
    }
    f.write("our.toml", "format = 1\nname = \"our\"\nextends = [\"MF\"]\nsyntax = \"MF:VC-2.3-U2\"\n");
    assert_eq!(f.passes("cobaltite run --rules our.toml PROG.cbl").trim(), "RUN");

    let grammar = |mark: &str| format!("grammar Our extends Cobol.\n\nextend def statement = %only({mark}) ourStatement end\nextend def verb = OUR-VERB end\n\ndef ourStatement = OUR-VERB end\n");
    f.write("kg/Our.kg", &grammar("MF<2.3U1"));
    f.refuses("cobaltite check --grammars kg PROG.cbl", mark);
    f.write("cobaltite.toml", "[project]\nsources = [\".\"]\n[source]\ndialect = \"mf\"\n[parser]\ngrammars = \"kg\"\n");
    let (code, _, errors) = f.command("cobaltite check --project . PROG.cbl");
    assert!(code != Some(0) && errors.contains(mark), "{code:?}: {errors}");
    std::fs::remove_file(f.0.join("cobaltite.toml")).unwrap();
    // One with a service pack, and one which there never was, for which there is no new name.
    f.write("kg/Our.kg", &grammar("MF=SX4.0SP2"));
    f.refuses("cobaltite check --grammars kg PROG.cbl", "unknown dialect `MF=SX4.0SP2`, it is now called `MF=SX-4.0-SP2`");
    f.write("kg/Our.kg", &grammar("MF<2.4"));
    let (_, _, errors) = f.command("cobaltite check --grammars kg PROG.cbl");
    assert!(errors.contains("unknown dialect `MF<2.4`") && !errors.contains("now called"), "{errors}");
    f.write("kg/Our.kg", &grammar("MF<VC-2.3-U1 MF>=19"));
    f.passes("cobaltite check --grammars kg PROG.cbl");
}

/// The examples, which are the same in the three languages, and the new names in the output of `dialects`.
#[test]
fn examples_with_the_new_name() {
    let [english, chinese, japanese] = PAGES.map(|page| {
        let page = page.replace('\r', "");
        page.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>()
    });
    assert!(english == chinese && english == japanese);
    let [project, command] = &english[..] else { panic!("{english:?}") };
    let f = Folder::new("new");
    f.passes(command.trim());
    assert_eq!(f.passes(&command.trim().replace("check", "run")).trim(), "RUN");
    f.write("cobaltite.toml", project);
    f.passes("cobaltite check --project . PROG.cbl");
    assert_eq!(f.passes("cobaltite run --project . PROG.cbl").trim(), "RUN");
    let (_, _, listed) = f.command("cobaltite dialects PROG.cbl");
    assert!(listed.contains("  MF:VC-2.3-U2  Micro Focus Visual COBOL and Enterprise Developer 2.3 Update 2"), "{listed}");
}

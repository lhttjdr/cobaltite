//! The examples of the user guide on ASSIGN and on the level of Micro Focus (docs/using/input/README.md; the same ones in the three languages): each COBOL
//! text, `cobaltite.toml` and command is run as it is there, and the messages quoted are those of the program.

use std::path::PathBuf;
use std::process::Command;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/input/README.md"),
    include_str!("../../../docs/zh/using/input/README.md"),
    include_str!("../../../docs/ja/using/input/README.md"),
];

/// The examples between fences below a heading, up to the next one, each with its language and without the spaces of the
/// list which it is in. `headings` are those of the pages, whose examples have to be the same.
fn examples(headings: [&str; 3]) -> Vec<(String, String)> {
    let of = |(page, heading): (&str, &str)| -> Vec<(String, String)> {
        let page = page.replace('\r', "");
        let after = page.split_once(&format!("\n### {heading}\n")).unwrap_or_else(|| panic!("no {heading}")).1;
        let end = ["\n## ", "\n### "].iter().filter_map(|h| after.find(h)).min().unwrap_or(after.len());
        let block = |b: &str| {
            let (language, text) = b.split_once('\n').unwrap();
            let is_in_list = text.ends_with("  ");
            let lines = text.trim_end().lines().map(|l| format!("{}\n", l.strip_prefix("  ").filter(|_| is_in_list).unwrap_or(l)));
            (language.to_string(), lines.collect::<String>())
        };
        after[..end].split("```").skip(1).step_by(2).map(block).collect()
    };
    let [english, chinese, japanese] = [0, 1, 2].map(|i| of((PAGES[i], headings[i])));
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english
}

fn of(examples: &[(String, String)], language: &str) -> Vec<String> {
    examples.iter().filter(|e| e.0 == language).map(|e| e.1.clone()).collect()
}

/// The folder in which the commands run, with the program PROG.cbl, and the COBDATA with which they do, if any.
struct Folder(PathBuf, Option<&'static str>);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-assign-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir, None)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// A program which writes one record, AB, to the file `file` of the clause `select`. `first` is what comes before
    /// PROGRAM-ID, and `data` the WORKING-STORAGE SECTION.
    fn program(&self, first: &str, select: &str, file: &str, data: &str) {
        self.write(
            "PROG.cbl",
            &format!(
                "{first}       PROGRAM-ID. PROG.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n{select}\
                 \x20      DATA DIVISION.\n       FILE SECTION.\n       FD {file}.\n       01 REC PIC X(4).\n{data}       PROCEDURE DIVISION.\n\
                 \x20          OPEN OUTPUT {file}\n           MOVE \"AB\" TO REC\n           WRITE REC\n           CLOSE {file}\n           STOP RUN.\n"
            ),
        );
    }

    /// Runs a command of the guide: its exit code, its errors, and the files which it made, with what is in them.
    fn run(&self, command: &str) -> (Option<i32>, String, Vec<(String, String)>) {
        let mut words = command.split_whitespace();
        assert_eq!(words.next(), Some("cobaltite"), "{command}");
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(&self.0).env_remove("COBDATA").envs(self.1.map(|d| ("COBDATA", d))).output().unwrap();
        let mut made = Vec::new();
        for entry in std::fs::read_dir(&self.0).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if !["PROG.cbl", "cobaltite.toml", "unix.toml"].contains(&name.as_str()) {
                let path = self.0.join(&name);
                made.push((name, String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned()));
                std::fs::remove_file(path).unwrap();
            }
        }
        (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned(), made)
    }

    /// Runs right, and makes the file `file` alone: its content and the errors.
    fn makes(&self, command: &str, file: &str) -> (String, String) {
        let (code, errors, made) = self.run(command);
        assert_eq!((code, made.iter().map(|m| m.0.as_str()).collect::<Vec<_>>()), (Some(0), vec![file]), "{command}: {errors}");
        (made[0].1.clone(), errors)
    }

    /// Refused before anything is made, with the message of the guide, whose left out parts are "…".
    fn refuses(&self, command: &str, message: &str) {
        let (code, errors, made) = self.run(command);
        assert_eq!((code, made.len()), (Some(1), 0), "{command}: {errors}");
        for piece in message.trim().trim_end_matches(')').split('…').map(str::trim).filter(|p| !p.is_empty()) {
            assert!(errors.contains(piece), "{command}: {piece}: {errors}");
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const FIRST: &str = "       IDENTIFICATION DIVISION.\n";

/// LANGLEVEL"10" cuts data names to 30 characters (HRCDRHCDIR4E), so a longer one is refused, from $SET and from the project;
/// with "11" in the project the program runs. With Object COBOL 4.1 the name is refused with and without the level (lrclan), and
/// with `MF:LEVEL-14` INITIALIZE of a pointer, the point UDI071, which can be accepted (lhpdf90b, HRLHLHPDF90B).
#[test]
fn level_of_micro_focus_hrcdrhcdir4e() {
    let all = examples(["The level: LANGLEVEL, MFLEVEL and MF", "级别：LANGLEVEL、MFLEVEL 和 MF", "レベル：LANGLEVEL、MFLEVEL、MF"]);
    let (sources, texts, projects) = (of(&all, "cobol"), of(&all, ""), of(&all, "toml"));
    let ([source, pointer], [command, message, old, old_message, at_14, pointer_message, accepting], [project]) = (&sources[..], &texts[..], &projects[..]) else {
        panic!("{all:?}")
    };
    let folder = Folder::new("level");
    folder.write("PROG.cbl", source);
    folder.refuses(command, message);
    let by_project = "cobaltite run --project . PROG.cbl";
    folder.write("PROG.cbl", source.split_once('\n').unwrap().1);
    folder.refuses(old, old_message);
    folder.write("cobaltite.toml", &project.replace("\"11\"", "\"10\""));
    folder.refuses(by_project, message);
    folder.write("cobaltite.toml", project);
    let (code, errors, made) = folder.run(by_project);
    assert_eq!((code, errors.contains("not supported"), made.len()), (Some(0), false, 0), "{errors}");
    std::fs::remove_file(folder.0.join("cobaltite.toml")).unwrap();
    folder.write("PROG.cbl", pointer);
    folder.refuses(at_14, pointer_message);
    let (code, errors, made) = folder.run(accepting);
    assert_eq!((code, errors.contains("UDI071"), errors.contains("not supported"), made.len()), (Some(0), true, false, 0), "{errors}");
}

/// Of several names the first is the file (HRLHLHPDF209); a qualified name with ASSIGN"EXTERNAL" (HRCDRHCDIR1D) is the point
/// UFI026, and $SET ASSIGN"DYNAMIC" before the program overrides the directive of `cobaltite.toml`.
#[test]
fn several_names_and_a_qualified_name_hrlhlhpdf209_hrcdrhcdir1d() {
    let several = of(&examples(["Several names", "多个名称", "複数の名前"]), "cobol");
    let qualified = examples(["A qualified name with ASSIGN\"EXTERNAL\"", "限定名称与 ASSIGN\"EXTERNAL\"", "修飾された名前と ASSIGN\"EXTERNAL\""]);
    let texts = of(&qualified, "");
    let [message, plain] = &texts[..] else { panic!("{texts:?}") };
    let sources = of(&qualified, "cobol");
    let [item, word] = &sources[..] else { panic!("{sources:?}") };
    let folder = Folder::new("names");

    let [several] = &several[..] else { panic!("{several:?}") };
    folder.program(FIRST, several, "CUST", "");
    folder.makes(plain, "cust.dat");

    let pieces: Vec<&str> = item.split("      * …\n").collect();
    let [first, select, data] = &pieces[..] else { panic!("{pieces:?}") };
    let external = "      $SET ASSIGN\"EXTERNAL\"\n";
    folder.program(&format!("{external}{FIRST}"), select, "LISTING", data);
    folder.refuses(plain, message);
    folder.program(first, select, "LISTING", data);
    folder.makes(plain, "list.prt");
    folder.makes(&plain.replace("--dialect MF", "--dialect MF:SX-4.0-SP2 --rules MF"), "list.prt");
    folder.program(&format!("{external}{FIRST}"), word, "LISTING", "");
    folder.makes(plain, "PRTLIST");

    // The directive in the project.
    let project = "cobaltite run --project . PROG.cbl";
    folder.write("cobaltite.toml", "[source]\ndialect = \"mf\"\ndirectives = ['ASSIGN\"EXTERNAL\"']\n");
    folder.program(FIRST, select, "LISTING", data);
    folder.refuses(project, message);
    folder.program(first, select, "LISTING", data);
    folder.makes(project, "list.prt");
}

/// A device before the name of a file is ignored (HRLHLHPDF209). In Server Express 4.0 SP2 the chapter on devices (prdevc) and
/// the language reference (lhpdf209) disagree on KEYBOARD, the point UFI029.
#[test]
fn a_device_before_the_name_and_ufi029_hrlhlhpdf209_prdevc_lhpdf209() {
    let all = examples(["A device before the name", "名称之前的设备", "名前の前の装置"]);
    let texts = of(&all, "");
    let [message, by_version, in_project, by_option] = &texts[..] else { panic!("{texts:?}") };
    let sources = of(&all, "cobol");
    let [disk, lines] = &sources[..] else { panic!("{sources:?}") };
    let tomls = of(&all, "toml");
    let [rules, accepting] = &tomls[..] else { panic!("{tomls:?}") };
    let folder = Folder::new("device");
    let is_line = |content: &str| content.ends_with('\n') && content.trim_end() == "AB";

    folder.write("unix.toml", rules);
    folder.program(FIRST, disk, "CUST", "");
    folder.makes("cobaltite run --dialect MF PROG.cbl", "cust.dat");

    // What to write: LINE SEQUENTIAL, or no device.
    folder.program(FIRST, lines, "CUST", "");
    let (content, errors) = folder.makes(by_version, "cust.dat");
    assert!(is_line(&content) && !errors.contains("UFI029"), "{content:?} {errors}");
    folder.program(FIRST, &disk.replace("DISK ", ""), "CUST", "");
    assert_eq!(folder.makes(by_version, "cust.dat").0, "AB  ");

    // What to set.
    folder.program(FIRST, &disk.replace("DISK", "KEYBOARD"), "CUST", "");
    folder.refuses(by_version, message);
    let accepted = |command: &str| {
        let (content, errors) = folder.makes(command, "cust.dat");
        assert!(is_line(&content) && errors.contains("warning: UFI029 "), "{command}: {content:?} {errors}");
    };
    accepted(by_option);
    folder.write("cobaltite.toml", accepting);
    accepted(in_project);
    folder.write("cobaltite.toml", &accepting.replace("unguaranteed", "refuse"));
    folder.refuses(in_project, message);
}

/// An item which was never set, with FILE STATUS: the run ends at OPEN with the message, with COBDATA (HRENRHENVV01) and without
/// it, and with the name moved to it the file is made (BKFHFHNAMES005).
#[test]
fn an_item_without_a_name_bkfhfhnames005_hrenrhenvv01() {
    let all = examples(["An item which has no name in it yet", "还没有名称的数据项", "まだ名前の入っていない項目"]);
    let (sources, texts) = (of(&all, "cobol"), of(&all, ""));
    let ([source], [message, command]) = (&sources[..], &texts[..]) else { panic!("{all:?}") };
    let pieces: Vec<&str> = source.split("      * …\n").collect();
    let [select, data, opens] = &pieces[..] else { panic!("{pieces:?}") };
    let device = examples(["A device before the name", "名称之前的设备", "名前の前の装置"]);
    let mut folder = Folder::new("no-name");
    folder.write("unix.toml", &of(&device, "toml")[0]);
    let open = "           OPEN OUTPUT CUST\n";
    assert!(opens.ends_with(open) && opens.len() > open.len(), "{opens}");
    for cobdata in [None, Some(".")] {
        folder.1 = cobdata;
        folder.program(FIRST, select, "CUST", data);
        // The run ends there, with the exit code of a program which fails, and no file is made.
        let (code, errors, made) = folder.run(command);
        assert!(code == Some(3) && made.is_empty() && errors.contains(message.trim()), "{cobdata:?}: {code:?} {made:?} {errors}");
        let text = std::fs::read_to_string(folder.0.join("PROG.cbl")).unwrap();
        folder.write("PROG.cbl", &text.replacen(open, opens, 1));
        folder.makes(command, "cust.dat");
    }
}

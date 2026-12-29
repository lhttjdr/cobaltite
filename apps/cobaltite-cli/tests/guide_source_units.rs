//! The user guide on sources which execute nothing (docs/using/source-units.md; the same examples in the three languages): each
//! program and command is run as it is there, with its message and its remedy, and so are the rows of its table.

use std::path::PathBuf;
use std::process::Command;

mod native;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/source-units.md"),
    include_str!("../../../docs/zh/using/source-units.md"),
    include_str!("../../../docs/ja/using/source-units.md"),
];

/// What `of` takes from a page, which has to be the same in the three languages.
fn same(of: impl Fn(&str) -> Vec<String>) -> Vec<String> {
    let [english, chinese, japanese] = PAGES.map(|p| of(&p.replace('\r', "")));
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    english
}

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-source-units-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    /// The status, the output and the errors of `cobaltite` with `source` in SHOW.cbl.
    fn command(&self, args: &[&str], source: &str) -> (Option<i32>, String, String) {
        std::fs::write(self.0.join("SHOW.cbl"), source).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&self.0).env_remove("COBDIR").env_remove("COBOPT").output().unwrap();
        (o.status.code(), String::from_utf8(o.stdout).unwrap().replace('\r', ""), String::from_utf8(o.stderr).unwrap().replace('\r', ""))
    }
}

/// The examples: SHOW.cbl is refused with the message (HRLHLHPDF101, HRLHLHOOXT04), and shows its line with the remedy.
#[test]
fn the_example_and_its_remedy() {
    let blocks = same(|page| page.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect());
    let [lost, command, message, right] = &blocks[..] else { panic!("{blocks:?}") };
    let args: Vec<&str> = command.split_whitespace().skip(1).collect();
    let f = Folder::new("example");
    let (status, out, err) = f.command(&args, lost);
    assert_eq!((status, &*out), (Some(1), ""), "{err}");
    assert!(err.starts_with(&**message), "{err}");
    let (status, out, err) = f.command(&args, right);
    assert_eq!((status, &*out), (Some(0), "shown\n"), "{err}");
    let (status, _, err) = f.command(&["java", "--dialect", "MF", "-o", "out", "SHOW.cbl"], right);
    assert_eq!(status, Some(0), "{err}");
    if let Ok(options) = native::options() {
        let options: Vec<&str> = options.iter().map(|o| &**o).collect();
        let (status, _, err) = f.command(&[&["compile", "--dialect", "MF", "-o", "show", "SHOW.cbl"], &options[..]].concat(), right);
        assert_eq!(status, Some(0), "{err}");
        assert_eq!(Command::new(f.0.join("show")).output().unwrap().stdout, b"shown\n");
    }
}

/// The rows of the table: the status and the words, before and after what the last column says (HRLHLHPDF102, HRLHLHPDF601).
#[test]
fn the_rows_of_the_table() {
    let quoted = same(|page| page.lines().filter(|l| l.starts_with("| ")).flat_map(|l| l.split('`').skip(1).step_by(2)).filter(|t| [" so it does nothing", " which does nothing", "there is no"].iter().any(|w| t.contains(w))).map(str::to_string).collect());
    let quoted: Vec<&String> = quoted.iter().filter(|q| *q != "there is no program").collect();
    let [unended, contains, nameless, none] = quoted[..] else { panic!("{quoted:?}") };
    let source = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let next = "IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nPROCEDURE DIVISION.\nDISPLAY \"n\"\nGOBACK.\nEND PROGRAM N.\n";
    let own = "PROCEDURE DIVISION.\nDISPLAY \"own\"\nGOBACK.\n";
    let head = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SHOW.\n";
    let f = Folder::new("rows");
    let run = ["run", "--dialect", "MF", "SHOW.cbl"];
    let tells = |err: &str, words: &str| words.split('…').all(|w| err.contains(w));
    for (text, words) in [(format!("{head}{next}"), unended), (format!("{head}{next}END PROGRAM SHOW.\n"), contains), ("ENVIRONMENT DIVISION.\n".to_string(), nameless)] {
        let (status, out, err) = f.command(&run, &source(&text));
        assert!((status, &*out) == (Some(0), "") && tells(&err, words), "{words}: {err}");
    }
    for (text, shown) in [(format!("{head}END PROGRAM SHOW.\n{next}"), ""), (format!("{head}{own}END PROGRAM SHOW.\n{next}"), "own\n"), (format!("{head}{own}{next}END PROGRAM SHOW.\n"), "own\n"), (format!("{head}ENVIRONMENT DIVISION.\n{own}"), "own\n")] {
        let (status, out, err) = f.command(&run, &source(&text));
        assert!((status, &*out) == (Some(0), shown) && !err.contains("does nothing"), "{text}: {err}");
    }
    // Another source of the run: the text there, and one without a program.
    let main = |call: &str| source(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n{call}DISPLAY \"main\"\nGOBACK.\n"));
    std::fs::write(f.0.join("LIB.cbl"), source(&format!("ENVIRONMENT DIVISION.\n{next}"))).unwrap();
    std::fs::write(f.0.join("NONE.cbl"), "").unwrap();
    for (library, call, expected, words) in [("LIB.cbl", "", (Some(0), "main\n"), "the text before PROGRAM-ID N"), ("LIB.cbl", "CALL \"LIB\" ON EXCEPTION DISPLAY \"not there\" END-CALL\n", (Some(0), "not there\nmain\n"), "the text before PROGRAM-ID N"), ("LIB.cbl", "CALL \"N\"\n", (Some(3), ""), "there is no program \"N\""), ("NONE.cbl", "", (Some(0), "main\n"), "NONE.cbl: warning: there is no program")] {
        let (status, out, err) = f.command(&["run", "--dialect", "MF", "SHOW.cbl", library], &main(call));
        assert!((status, &*out) == expected && err.contains(words), "{library} {call}: {status:?} {out} {err}");
    }
    let (status, _, _) = f.command(&["check", "--dialect", "MF", "SHOW.cbl", "LIB.cbl"], &main(""));
    assert_eq!(status, Some(1));
    // The program has the division itself: the words of the guide.
    for (text, own, words) in [("SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n", "ENVIRONMENT DIVISION.\n", "put its paragraphs into the Environment Division of …"), ("DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\n", "DATA DIVISION.\n", "put its entries into the Data Division of …")] {
        assert!(PAGES.iter().all(|p| p.contains(&format!("`{words}`"))), "{words}");
        let (status, _, err) = f.command(&run, &source(&format!("{text}{head}{own}PROCEDURE DIVISION.\nGOBACK.\n")));
        assert!(status == Some(1) && tells(&err, words), "{err}");
    }
    let behind = source(&format!("{head}{own}END PROGRAM SHOW.\nDISPLAY \"more\".\n"));
    for dialect in ["MF", "IBM", "GC"] {
        assert_eq!(f.command(&["run", "--dialect", dialect, "SHOW.cbl"], &behind).0, Some(1));
        assert!(f.command(&["check", "--dialect", dialect, "SHOW.cbl"], &behind).1.contains("it has no PROGRAM-ID"));
        for text in ["", "      * A NOTE\n", "       01 A PIC X.\n"] {
            let (status, _, err) = f.command(&["run", "--dialect", dialect, "SHOW.cbl"], text);
            assert!(status == Some(1) && err.contains("there is no program\n"), "{err}");
            for command in ["check", "lint"] {
                let (status, _, err) = f.command(&[command, "--dialect", dialect, "SHOW.cbl"], text);
                assert!(status == Some(0) && tells(&err, none), "{err}");
            }
        }
        let (status, out, err) = f.command(&["check", "--dialect", dialect, "-I", ".", "SHOW.cbl"], "       01 A PIC X.\n");
        assert_eq!((status, &*out, &*err), (Some(0), "", ""), "a folder of copybooks");
    }
}

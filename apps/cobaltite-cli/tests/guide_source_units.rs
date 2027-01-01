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
    let [lost, command, message, right, ..] = &blocks[..] else { panic!("{blocks:?}") };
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

/// "A header behind the program name or in a comment" (HRLHLHCPRO01U984, HRLHLHPDFX01, HRLHLHPDFX02, HRLHLHPDF307): the header which runs, the one in a
/// comment with its warning, and each of the three kinds of programs which are refused, with its message and its remedy, in each way. What
/// else the part says is in `program_headers_cases.txt`.
#[test]
fn a_header_behind_the_name_and_the_three_kinds_which_are_refused_hrlhlhpdfx01() {
    let blocks = same(|page| page.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect());
    let [runs, lost, warning, kinds @ ..] = &blocks[7..] else { panic!("{blocks:?}") };
    assert_eq!(kinds.len(), 9);
    let f = Folder::new("headers");
    // A warning names the file by its whole path.
    let here = format!("{}/", f.0.canonicalize().unwrap().display());
    // What each way tells and what the program shows.
    let ways = |source: &str, expected: (Option<i32>, &str), told: &str| {
        let (status, out, err) = f.command(&["run", "--dialect", "MF", "SHOW.cbl"], source);
        let err = err.replace(&here, "");
        assert!((status, &*out) == expected && err.starts_with(told) && err.is_empty() == told.is_empty(), "{source}{status:?} {out} {err}");
        let (status, _, err) = f.command(&["java", "--dialect", "MF", "-o", "out", "SHOW.cbl"], source);
        let err = err.replace(&here, "");
        assert!(status == expected.0 && err.starts_with(told), "java: {source}{status:?} {err}");
        if let Ok(options) = native::options() {
            let options: Vec<&str> = options.iter().map(|o| &**o).collect();
            let (status, _, err) = f.command(&[&["compile", "--dialect", "MF", "-o", "show", "SHOW.cbl"], &options[..]].concat(), source);
            let err = err.replace(&here, "");
            assert!(status == expected.0 && err.starts_with(told), "compile: {source}{status:?} {err}");
            assert!(status != Some(0) || Command::new(f.0.join("show")).output().unwrap().stdout == expected.1.as_bytes(), "{source}");
        }
    };
    ways(runs, (Some(0), "shown\n"), "");
    ways(lost, (Some(0), ""), warning);
    for kind in kinds.chunks(3) {
        let [refused, message, remedy] = kind else { unreachable!() };
        ways(refused, (Some(1), ""), message.trim_end());
        ways(remedy, (Some(0), "shown\n"), "");
    }
    // The header runs with every dialect; what else each does is in the cases.
    for dialect in ["IBM", "GC", "ISO:1985", "RM", "HITACHI"] {
        let (status, out, err) = f.command(&["run", "--dialect", dialect, "SHOW.cbl"], runs);
        assert_eq!((status, &*out), (Some(0), "shown\n"), "{dialect}: {err}");
    }
    // PROGID-COMMENT keeps the comment of the second kind.
    let (status, out, err) = f.command(&["run", "--dialect", "MF", "--directives", "PROGID-COMMENT", "SHOW.cbl"], &kinds[3]);
    assert_eq!((status, &*out, &*err), (Some(0), "shown\n", ""));
}

/// The copybook of the guide which is a part of an entry: its folder is right with --preprocess, and as a project; without it the program
/// has the warning which the page quotes; the program runs. The mistake it names is told in the program (HRLHLHCOMP02).
#[test]
fn the_copybook_of_the_guide_which_is_a_part_hrlhlhcomp02() {
    let blocks = same(|page| page.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect());
    let [_, _, _, _, copybook, program, command, ..] = &blocks[..] else { panic!("{blocks:?}") };
    let quoted = same(|page| page.lines().filter(|l| l.contains("was not read")).map(|l| l.split('`').find(|t| t.contains("was not read")).unwrap().to_string()).collect());
    let [without] = &quoted[..] else { panic!("{quoted:?}") };
    assert!(PAGES.iter().all(|p| p.contains("`check.syntax.copybook-part`") && p.contains("`MVOE 2 TO A.`")));
    let f = Folder::new("part");
    std::fs::create_dir_all(f.0.join("src")).unwrap();
    std::fs::write(f.0.join("src/NAMEPIC.cpy"), copybook).unwrap();
    std::fs::write(f.0.join("src/CUST.cbl"), program).unwrap();
    let args: Vec<&str> = command.split_whitespace().skip(1).collect();
    let none = (Some(0), String::new(), String::new());
    for check in ["check", "lint"] {
        let args = [&[check], &args[1..]].concat();
        assert_eq!(f.command(&args, ""), none);
        let (status, out, err) = f.command(&args.iter().filter(|a| **a != "--preprocess").copied().collect::<Vec<_>>(), "");
        assert!((status, &*out) == (Some(0), "") && err.starts_with(&format!("src/CUST.cbl: preprocessing: {without}")) && err.lines().count() == 1, "{out}{err}");
    }
    let (status, out, _) = f.command(&[&args[..], &["--json"]].concat(), "");
    assert!(status == Some(0) && out.contains("\"check.syntax.copybook-part\"") && out.contains("\"infos\":1"), "{out}");
    // The mistake in an entry which the page names, in the first of the bullets on it.
    let of_entry = same(|page| page.lines().find(|l| l.contains("VALU")).unwrap().split('`').skip(1).step_by(2).filter(|q| q.contains(' ') && !q.contains(" = ")).map(str::to_string).collect());
    let quoted = |words: &str| of_entry.iter().find(|q| q.contains(words)).unwrap_or_else(|| panic!("{words}: {of_entry:?}"));
    let error = quoted("not understood: \"A\"");
    std::fs::write(f.0.join("src/NAMEPIC.cpy"), format!("           {}\n", quoted("VALU"))).unwrap();
    for check in ["check", "lint"] {
        let (status, out, err) = f.command(&[&[check], &args[1..]].concat(), "");
        assert!((status, &*err) == (Some(1), "") && out.lines().next().is_some_and(|l| l.replace('\\', "/").ends_with(&**error)) && out.lines().count() == 2 && out.ends_with(&format!("uncertain: {}\n", quoted("the length of"))), "{out}{err}");
    }
    let (status, _, err) = f.command(&["run", "--dialect", "MF", "--preprocess", "src/CUST.cbl"], "");
    assert!(status == Some(1) && err.replace('\\', "/").contains(&error.replacen("problem: ", "", 1)), "{err}");
    // A form which is not taken yet, and what a COPY which was not done leaves open: the ID and the statuses of the next two bullets.
    let sorted = |mut all: Vec<String>| {
        all.sort();
        all
    };
    let next = same(|page| sorted(page.lines().skip_while(|l| !l.contains("VALU")).skip(1).take(2).flat_map(|l| l.split('`').skip(1).step_by(2)).map(str::to_string).collect()));
    let form = next.iter().find(|q| q.starts_with("01 D type")).unwrap();
    assert!(next.iter().any(|q| q == "check.syntax.not-understood"), "{next:?}");
    let source = |entries: &str| format!("       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{entries}       PROCEDURE DIVISION.\n           GOBACK.\n");
    for (entries, status, word) in [(format!("       {form}\n"), 1, "problem"), (format!("       COPY NOTHERE.\n       {form}\n"), 0, "uncertain")] {
        std::fs::write(f.0.join("T.cbl"), source(&entries)).unwrap();
        let (ended, out, err) = f.command(&["check", "--dialect", "MF", "T.cbl"], "");
        assert!(ended == Some(status) && out.contains(&format!(": {word}: not understood: type \"System.DateTime\"")), "{out}{err}");
        let (_, json, _) = f.command(&["check", "--json", "--dialect", "MF", "T.cbl"], "");
        assert!(json.contains("\"check.syntax.not-understood\""), "{json}");
    }
    // Whatever check reports before the entry, as the value of a condition which is missing, and the remedy of the page.
    let quotes = same(|page| page.lines().filter(|l| l.contains("$IF NOSUCH")).flat_map(|l| l.split('`').skip(1).step_by(2)).filter(|q| q.starts_with("$IF ") || q.starts_with("--directives ")).map(str::to_string).collect());
    let [condition, value] = &quotes[..] else { panic!("{quotes:?}") };
    let value: Vec<&str> = value.split('"').map(str::trim).filter(|v| !v.is_empty()).collect();
    let heads = format!("      {condition}\n       01 N PIC X(4)\n      $ELSE\n       01 N PIC X(8)\n      $END\n           VALUE \"A\".\n");
    std::fs::write(f.0.join("T.cbl"), source(&heads)).unwrap();
    for (more, is_uncertain) in [(&[][..], true), (&value, false)] {
        let (ended, out, err) = f.command(&[&["check", "--dialect", "MF"], more, &["T.cbl"]].concat(), "");
        assert!(ended == Some(0) && out.contains(": uncertain: not understood: ") == is_uncertain && err.contains(&**condition) == is_uncertain, "{out}{err}");
    }
    std::fs::write(f.0.join("src/NAMEPIC.cpy"), copybook).unwrap();
    std::fs::write(f.0.join("cobaltite.toml"), "[project]\nname = \"t\"\nsources = [\"src\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n").unwrap();
    assert_eq!(f.command(&["check", "--project", ".", "src"], ""), none);
    let (status, out, err) = f.command(&["run", "--dialect", "MF", "--preprocess", "src/CUST.cbl"], "");
    assert_eq!((status, out.trim_end()), (Some(0), "Smith"), "{err}");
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
    // The first rows: text before the program in the source which starts, and where it was refused before.
    let program = |name: &str, header: &str| format!("{header}PROGRAM-ID. {name}.\nPROCEDURE DIVISION.\nDISPLAY \"{name}\"\nGOBACK.\n");
    let header = "IDENTIFICATION DIVISION.\n";
    let class_control = "CLASS-CONTROL.\nK IS CLASS \"k\".\n";
    let names = "SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n";
    let repository = "REPOSITORY. CLASS K AS \"k\".\n";
    let first: Vec<String> = ["ENVIRONMENT DIVISION.\n", "DATA DIVISION.\n", header, class_control, names, repository].iter().map(|t| format!("{t}{}", program("N", header))).chain(["ENVIRONMENT DIVISION.\n", "DATA DIVISION.\n", "WORKING-STORAGE SECTION.\n", "DATA DIVISION.\nLINKAGE SECTION.\n"].iter().map(|t| format!("{t}{}", program("N", "")))).chain(["ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n", "INPUT-OUTPUT SECTION.\n", "DATA DIVISION.\nFILE SECTION.\n", "SCREEN SECTION.\n"].iter().map(|t| format!("{t}{}", program("N", header)))).collect();
    let refused: Vec<String> = [class_control, names, repository, "CONFIGURATION SECTION.\n", "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n", "INPUT-OUTPUT SECTION.\n", "FILE SECTION.\n", "DATA DIVISION.\nFILE SECTION.\n", "SCREEN SECTION.\n"].iter().map(|t| format!("{t}{}", program("N", ""))).chain([format!("{}END PROGRAM A.\nENVIRONMENT DIVISION.\n{}", program("A", ""), program("N", "")), format!("{class_control}CLASS-ID. C INHERITS FROM K.\nEND CLASS C.\n")]).collect();
    let main = |call: &str| source(&format!("{header}PROGRAM-ID. MAIN.\nPROCEDURE DIVISION.\n{call}DISPLAY \"main\"\nGOBACK.\n"));
    for (texts, goes_on) in [(&first, true), (&refused, false)] {
        for text in texts {
            for dialect in ["MF", "IBM"] {
                // The other dialects with --rules MF, and without a page.
                let rules: &[&str] = if dialect == "MF" { &[] } else { &["--rules", "MF"] };
                let (status, out, err) = f.command(&[&["run", "--dialect", dialect, "SHOW.cbl"], rules].concat(), &source(text));
                let has_cause = err.contains("the text before ");
                assert!((status, &*out) == (Some(1), "") && has_cause && err.contains("(HRLHLH") == (dialect == "MF"), "{text} {dialect}: {err}");
                std::fs::write(f.0.join("LIB.cbl"), source(text)).unwrap();
                let (status, out, err) = f.command(&[&["run", "--dialect", dialect, "SHOW.cbl", "LIB.cbl"], rules].concat(), &main(""));
                assert_eq!((status, &*out), if goes_on { (Some(0), "main\n") } else { (Some(1), "") }, "{text} {dialect}: {err}");
                assert!(!goes_on || err.contains("LIB.cbl:1:8: warning: the text before "), "{err}");
                assert!(err.contains("the text before "), "{text} {dialect}: {err}");
                for command in ["check", "lint"] {
                    assert_eq!(f.command(&[&[command, "--dialect", dialect, "SHOW.cbl", "LIB.cbl"], rules].concat(), &main("")).0, Some(1), "{text} {command}");
                }
            }
        }
    }
    // No CALL finds LIB; N only where it has no header.
    for (header, call, expected) in [
        ("", "CALL \"LIB\" ON EXCEPTION DISPLAY \"not there\" END-CALL\n", (Some(0), "not there\nmain\n")),
        ("", "CALL \"LIB\"\n", (Some(if cfg!(windows) { 32 } else { 255 }), "")),
        ("", "CALL \"N\"\n", (Some(0), "N\nmain\n")),
        (header, "CALL \"N\" ON EXCEPTION DISPLAY \"not there\" END-CALL\n", (Some(0), "not there\nmain\n")),
    ] {
        std::fs::write(f.0.join("LIB.cbl"), source(&format!("ENVIRONMENT DIVISION.\n{}", program("N", header)))).unwrap();
        let (status, out, err) = f.command(&["run", "--dialect", "MF", "SHOW.cbl", "LIB.cbl"], &main(call));
        assert_eq!((status, &*out), expected, "{header}{call}: {err}");
    }
    // A program which takes in the next one, and its remedy.
    for text in ["ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n", "SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n", "DATA DIVISION.\nFILE SECTION.\n", "DATA DIVISION.\nSCREEN SECTION.\n"] {
        let both = format!("{head}{text}{}", program("N", ""));
        for command in ["run", "check", "lint"] {
            let (status, out, err) = f.command(&[command, "--dialect", "MF", "SHOW.cbl"], &source(&both));
            assert!(status == Some(1) && format!("{out}{err}").contains("PROGRAM-ID SHOW takes in PROGRAM-ID N"), "{command} {text}: {out} {err}");
        }
        let (status, _, err) = f.command(&run, &source(&both.replace("PROGRAM-ID. N.", "END PROGRAM SHOW.\nPROGRAM-ID. N.")));
        assert_eq!(status, Some(0), "{text}: {err}");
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

/// STR-266: the program and the member of docs/using/input/procobol-options.md, "A host variable whose entry is only partly in a copybook", corrected as the
/// page says (GUID-0499C071 of the Pro*COBOL Programmer's Guide 26), as a folder and as a project: no word of a source without a program, as the member has
/// an extension of copybooks (docs/using/source-units.md), and `run` gives the row.
#[test]
fn the_member_of_the_guide_on_entries_partly_in_a_copybook_guid_0499c071() {
    let page = include_str!("../../../docs/using/input/procobol-options.md").replace('\r', "");
    let part = page.split_once("<a id=\"procobol-host-partly-in-copy\"></a>").unwrap().1;
    let blocks: Vec<&str> = part.split("```").skip(1).step_by(2).take(5).map(|b| b.split_once('\n').unwrap().1).collect();
    let [program, _, _, entry, include] = blocks[..] else { panic!("{blocks:?}") };
    let partly = "       01 CUST-NAME COPY NAMEPIC.\n";
    assert_eq!(program.matches(partly).count(), 1);
    let f = Folder::new("member");
    std::fs::write(f.0.join("CUST.cbl"), program.replace(partly, include)).unwrap();
    std::fs::write(f.0.join("CUSTNAME.cpy"), entry).unwrap();
    std::fs::write(f.0.join("in.toml"), "format = 1\n[[sql]]\nstatement = \"SELECT NAME ...\"\nrows = [[\"SMITH\"]]\n").unwrap();
    std::fs::write(f.0.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\".\"]\n\n[source]\ndialect = \"mf\"\nsql = \"oracle\"\n").unwrap();
    let ask = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&f.0).env_remove("COBDIR").env_remove("COBOPT").output().unwrap();
        (o.status.code(), String::from_utf8_lossy(&o.stdout).replace('\r', ""), String::from_utf8_lossy(&o.stderr).replace('\r', ""))
    };
    for command in ["check", "lint"] {
        for of in [&["--dialect", "MF", "--sql", "oracle", "--preprocess", "."][..], &["--project", ".", "."]] {
            let (status, out, err) = ask(&[&[command], of].concat());
            let all = format!("{out}{err}");
            assert!(!all.contains(".cpy") && !all.contains("no program"), "{command} {of:?}: {status:?}\n{all}");
            // lint has a remark on the program itself, which tests no SQLCODE (SQL005).
            let others = all.lines().filter(|l| l.contains(".cbl:") && !(command == "lint" && l.ends_with("[SQL005]"))).count();
            assert!(others == 0 && (command == "lint" || status == Some(0)), "{command} {of:?}: {status:?}\n{all}");
        }
    }
    let (status, out, err) = ask(&["run", "--dialect", "MF", "--sql", "oracle", "--preprocess", "--input", "in.toml", "CUST.cbl"]);
    assert_eq!((status, out.trim_end()), (Some(0), "SMITH"), "{err}");
}

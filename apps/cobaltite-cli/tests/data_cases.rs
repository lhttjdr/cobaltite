//! Data description entries and the structure of programs of Micro Focus: the rows of `design/cases/data-descriptions.tsv` and
//! `program-structure.tsv`, each a program in `data_cases.txt` or `structure_cases.txt` with the pages it rests on. `run`, the
//! compiled program and Java have to show the same, `check --for` has to say beforehand whether they refuse it, and `analyze` has
//! to have its items with their lengths, its programs, sections and paragraphs.
//!
//! A case starts with `=== <id> <what it is> (<pages>)`. A line `--- options` has options which the commands get besides, as an
//! older level of the dialect. The next line has the status (`stops`: refused, nothing is shown), and
//! for each of the five ways `yes`, `no` (a valid program is refused, or an item is not known) or `wrong` (another result, or a
//! program is executed which has to be refused). Both are known defects: the test fails if the case holds, and who corrects it
//! writes `yes`. `no` of the first three has the words of the refusal, `--- not yet` (`not_yet/mod.rs`). A row `unsettled` has `stops`, as no page decides; it can be executed today (`wrong`), until it is refused or is
//! a registered point. The graph has `n/a` where the program is refused, and `check` where only a call at run time is.
//! `--- told` is a part of the message, words which only the refusal of the row has. `--- file` is another file
//! beside the source; `keys.toml` is the description of the input with the keys of a program which uses the screen, for `run` and the
//! compiled program. `--- items` are the items of the program M, with `=` and the length where the page gives it, or the ids of
//! nodes of the graph, as `paragraph:M/S1/P1`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod not_yet;
mod parallel;

use not_yet::NotYet;

/// The programs of a table: `tests/<first>.txt`, `design/cases/<second>.tsv`.
const TABLES: [(&str, &str); 2] = [("data_cases", "data-descriptions"), ("structure_cases", "program-structure")];
const WAYS: [&str; 5] = ["run", "compiled", "java", "check", "graph"];

struct Case {
    id: String,
    title: String,
    options: Vec<String>,
    status: Option<i32>,
    marks: [String; 5],
    source: String,
    /// Name and text of the files beside the source.
    files: Vec<(String, String)>,
    out: String,
    told: Option<String>,
    items: Vec<(String, Option<i64>)>,
}

fn cases(file: &str) -> Vec<Case> {
    let text = not_yet::cases_of(&format!("{file}.txt"));
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let (options, rest) = match rest.strip_prefix("--- options ") {
            Some(rest) => rest.split_once('\n').unwrap(),
            None => ("", rest),
        };
        let (facts, rest) = rest.split_once('\n').unwrap();
        let facts: Vec<&str> = facts.strip_prefix("--- ").unwrap().split(' ').collect();
        let fact = |name: &str| facts[facts.iter().position(|f| *f == name).unwrap_or_else(|| panic!("{title}: no {name}")) + 1].to_string();
        let (rest, items) = rest.split_once("--- items\n").map_or((rest, ""), |(rest, items)| (rest, items.trim()));
        let (source, rest) = rest.split_once("--- out\n").unwrap();
        let mut parts = source.split("--- file ");
        let source = parts.next().unwrap();
        let files = parts.map(|f| f.split_once('\n').unwrap()).map(|(name, text)| (name.to_string(), text.to_string())).collect();
        let (out, told) = rest.split_once("--- told\n").map_or((rest, None), |(out, told)| (out, Some(told.trim_end().to_string())));
        all.push(Case {
            id: title.split(' ').next().unwrap().to_string(),
            title: title.to_string(),
            options: options.split_whitespace().map(String::from).collect(),
            status: fact("status").parse().ok(),
            marks: WAYS.map(fact),
            source: source.to_string(),
            files,
            out: out.trim_end_matches('\n').to_string(),
            told,
            items: items
                .split_whitespace()
                .map(|i| i.split_once('=').map_or((i.to_string(), None), |(name, length)| (name.to_string(), Some(length.parse().unwrap()))))
                .collect(),
        });
    }
    all
}

impl Case {
    /// The options of each command, with the source, which is one folder up.
    fn arguments(&self) -> Vec<String> {
        let mut all: Vec<String> = ["--format", "FREE"].map(String::from).to_vec();
        if !self.options.iter().any(|o| o == "--dialect") {
            all.extend(["--dialect", "MF"].map(String::from));
        }
        all.extend(self.options.iter().cloned());
        all.push("../M.cbl".to_string());
        all
    }

    /// The description of the input, from the folder where a way runs.
    fn input(&self) -> Option<&'static str> {
        self.files.iter().any(|f| f.0 == "keys.toml").then_some("../keys.toml")
    }

    /// The bytes of the source, in the encoding which the options name.
    fn bytes(&self) -> Vec<u8> {
        let encoding = self.options.iter().position(|o| o == "--encoding").map(|at| self.options[at + 1].as_str());
        cobaltite_core::util::encode_with(&self.source, encoding).unwrap()
    }

    /// Writes the source as `M.cbl` and the files beside it.
    fn write(&self, folder: &Path) {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join("M.cbl"), self.bytes()).unwrap();
        for (name, text) in &self.files {
            let file = folder.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
    }
}

fn shown(o: &Output) -> String {
    // Java can end with a trace of thousands of lines.
    let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    format!("{:?}\n{}", o.status.code(), text.lines().take(30).collect::<Vec<_>>().join("\n"))
}

fn tells(case: &Case, text: &str) -> bool {
    case.told.as_ref().is_none_or(|t| text.contains(t.as_str()))
}

/// What a way did: made nothing from the program, or this.
enum Did {
    Refused(Output),
    Ran(Output),
}

/// The mark which a way deserves.
fn mark(case: &Case, did: &Did) -> &'static str {
    match did {
        Did::Refused(o) if case.status.is_none() => if tells(case, &shown(o)) { "yes" } else { "no" },
        Did::Refused(_) => "no",
        Did::Ran(o) => {
            let out = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n");
            let nothing = o.stdout.is_empty() && o.status.code().is_some_and(|c| c != 0);
            match case.status {
                Some(status) if o.status.code() == Some(status) && out.trim_end_matches('\n') == case.out => "yes",
                None if nothing && tells(case, &shown(o)) => "yes",
                // `run` refuses with a status and without output, too.
                _ if nothing => "no",
                _ => "wrong",
            }
        }
    }
}

/// The files of a folder which the runtime does not have already.
fn javac(folder: &Path, runtime: Option<&Path>) -> Output {
    let is_new = |n: &String| runtime.is_none_or(|r| fs::read(r.join(n)).ok() != fs::read(folder.join(n)).ok());
    let is_runtime = |n: &str| ["Cobol", "Functions.java", "HexFloat.java", "Unspecified.java"].iter().any(|r| n.starts_with(r));
    let files: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".java") && is_new(n) && (runtime.is_some() || is_runtime(n)))
        .collect();
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(runtime) = runtime {
        c.arg("-cp").arg(runtime);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

/// What `check --json --for run,compile,java` says before anything runs.
fn check(case: &Case, folder: &Path) -> (&'static str, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .args(["check", "--json", "--for", "run,compile,java"])
        .args(case.arguments())
        .current_dir(folder)
        .output()
        .unwrap();
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&o.stdout) else { return ("wrong", shown(&o)) };
    let refused = ["run", "compile", "java"].map(|way| json["for"][way]["refused"].as_u64().unwrap() > 0);
    let texts: Vec<&str> = json["diagnostics"].as_array().unwrap().iter().filter_map(|d| d["text"].as_str()).collect();
    let mark = match case.status {
        Some(_) if refused.contains(&true) => "no",
        // The program ends where a program it calls does not fit, which only the run finds.
        None if case.marks[3] == "n/a" && !refused.contains(&true) => "n/a",
        None if refused.contains(&false) => "wrong",
        None if !texts.iter().any(|t| tells(case, t)) => "no",
        _ => "yes",
    };
    (mark, texts.join("\n"))
}

/// The nodes of the graph of the case: id, and the length of an item.
fn graph(case: &Case, folder: &Path) -> Result<BTreeMap<String, Option<i64>>, String> {
    case.write(&folder.join("src"));
    let option = |name: &str, default: &str| {
        let value = case.options.iter().position(|o| o == name).map_or(default, |at| &case.options[at + 1]);
        if value.is_empty() { String::new() } else { format!("{} = \"{value}\"\n", &name[2..]) }
    };
    let format = case.options.iter().position(|o| o == "--format").map_or("free", |at| &case.options[at + 1]);
    let settings = format!("[project]\nname = \"case\"\nsources = [\"src\"]\n\n[source]\nformat = \"{}\"\n{}{}", format.to_lowercase(), option("--dialect", "mf"), option("--encoding", ""));
    fs::write(folder.join("cobaltite.toml"), settings).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--compress", "none", "--project", ".", "-o", "out"]).current_dir(folder).output().unwrap();
    let Ok(lines) = fs::read_to_string(folder.join("out/graph.ndjson")) else { return Err(shown(&o)) };
    let nodes = lines.lines().map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()).filter(|n| n["type"] == "node");
    Ok(nodes.map(|n| (n["id"].as_str().unwrap().to_string(), n["properties"]["length"].as_i64())).collect())
}

/// What the graph says of an item of the case: a node id, or the name of an item of the program M at any level.
fn node(graph: &BTreeMap<String, Option<i64>>, name: &str) -> Option<Option<i64>> {
    if name.contains(':') {
        return graph.get(name).copied();
    }
    let of_m = |id: &String| id.strip_prefix("data:M/").is_some_and(|path| path.rsplit('.').next() == Some(name));
    graph.iter().find(|(id, _)| of_m(id)).map(|(_, length)| *length)
}

#[test]
fn data_cases() {
    each_in_every_way("data_cases");
}

#[test]
fn structure_cases() {
    each_in_every_way("structure_cases");
}

/// A program of sentences alone (HRLHLHPDF601) is refused, with its own message and nothing on the output: it is not taken for one
/// without a Procedure Division, which does nothing. STR-003 is the same program.
#[test]
fn a_program_of_sentences_alone_is_told_hrlhlhpdf601() {
    let case = cases("structure_cases").into_iter().find(|c| c.id == "STR-003").unwrap();
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sentences-alone-{}", std::process::id()));
    case.write(&folder);
    let here = folder.join("w");
    fs::create_dir_all(&here).unwrap();
    let told = "not supported: a program of sentences alone, without the header of its Procedure Division (HRLHLHPDF601)";
    let native = native::options().map(|o| [vec!["compile"], o.iter().map(|o| &**o).collect(), vec!["-o", "program"]].concat());
    for way in [Some(vec!["run"]), Some(vec!["java", "-o", "."]), native.ok()].into_iter().flatten() {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(way[0]).args(case.arguments()).args(&way[1..]).current_dir(&here).stdin(Stdio::null()).output().unwrap();
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(told), "{way:?}: {}", shown(&o));
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// BLANK WHEN ZERO of an item with S has one message (HRLHLHPDF404, HRLHLHPDF506; ISO/IEC FCD 1989:2001, p. 829): that no sign without
/// SEPARATE can be on the screen (DAT-454), and that no clause can be beside TYPE (DAT-459, DAT-466), are not told besides, as what they
/// ask for would be refused too.
#[test]
fn one_message_of_blank_when_zero_with_sign_hrlhlhpdf404() {
    let all = cases("data_cases");
    let native = native::options().map(|o| [vec!["compile"], o.iter().map(|o| &**o).collect(), vec!["-o", "program"]].concat());
    for id in ["DAT-454", "DAT-459", "DAT-466"] {
        let case = all.iter().find(|c| c.id == id).unwrap();
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("one-message-{id}-{}", std::process::id()));
        case.write(&folder);
        let here = folder.join("w");
        fs::create_dir_all(&here).unwrap();
        let (_, texts) = check(case, &here);
        assert!(texts.lines().count() == 1 && tells(case, &texts), "{id}: {texts}");
        for way in [Some(vec!["run"]), Some(vec!["java", "-o", "."]), native.as_ref().ok().cloned()].into_iter().flatten() {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(way[0]).args(case.arguments()).args(&way[1..]).current_dir(&here).stdin(Stdio::null()).output().unwrap();
            let errors = String::from_utf8_lossy(&o.stderr);
            let told: Vec<&str> = errors.lines().filter(|l| !l.trim().is_empty()).collect();
            assert!(!o.status.success() && o.stdout.is_empty() && told.len() == 1 && told[0].contains(&texts), "{id} {way:?}: {}", shown(&o));
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}

/// What `run`, `compile` and `java` give for a program in free format before Java or the compiled program runs: `compile` only where the
/// native options are there.
fn made(name: &str, source: &str, options: &[&str]) -> Vec<Output> {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    fs::create_dir_all(folder.join("w")).unwrap();
    fs::write(folder.join("M.cbl"), source).unwrap();
    let native = native::options().map(|o| [vec!["compile"], o.iter().map(|o| &**o).collect(), vec!["-o", "program"]].concat());
    let ways = [Some(vec!["run"]), Some(vec!["java", "-o", "."]), native.ok()].into_iter().flatten();
    let all = ways.map(|way| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(way[0]).args(["--format", "FREE"]).args(options).arg("../M.cbl").args(&way[1..]).current_dir(folder.join("w")).stdin(Stdio::null()).output().unwrap()
    });
    let all = all.collect();
    fs::remove_dir_all(&folder).unwrap();
    all
}

fn with_items(items: &str, statements: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}\nPROCEDURE DIVISION.\n{statements}\nSTOP RUN.\n")
}

/// UDT076 (ISO/IEC FCD 1989:2001, 13.16.38 rule 8 against item 101 of p. 837): refused by default at both pictures, and with
/// `unguaranteed` accepted with a warning (DAT-640, 641); no word of it where the picture is not valid with the symbol (DAT-658, 661).
#[test]
fn a_space_before_the_period_udt076() {
    const ISO: [&str; 4] = ["--dialect", "ISO:2002", "--rules", "ISO1985"];
    let accepted = [&ISO[..], &["--unspecified", "UDT076=unguaranteed"]].concat();
    let source = with_items("01 X PIC 99, .\n01 Y PIC 99. .", "DISPLAY \"RAN\"");
    for o in made("space-refused", &source, &ISO) {
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(!o.status.success() && o.stdout.is_empty() && errors.matches("(UDT076 ").count() == 2, "{}", shown(&o));
    }
    for o in made("space-accepted", &source, &accepted) {
        let errors = String::from_utf8_lossy(&o.stderr);
        assert!(o.status.success() && errors.contains("warning") && errors.contains("UDT076 "), "{}", shown(&o));
    }
    for o in made("space-separator", &with_items("01 X PIC S99, .\n01 Y PIC ZZ9CR. .", "DISPLAY \"RAN\""), &ISO) {
        assert!(o.status.success() && !String::from_utf8_lossy(&o.stderr).contains("UDT076"), "{}", shown(&o));
    }
}

/// No page tells whether the ideographic space behind a picture is a space for Micro Focus with DBSPACE, the default, and for IBM
/// (HRLHLHCLANU904; Enterprise COBOL 6.4 Language Reference, p. 50): it is taken as one, as everywhere in a source (DAT-645). A period
/// with a separator behind it ends the entry for GnuCOBOL, and what follows is told at its place (DAT-594).
#[test]
fn a_double_byte_space_behind_a_picture_hrlhlhclanu904() {
    let source = with_items("01 X PIC 99\u{3000}VALUE 5.\n01 Y PIC 99,\u{3000}VALUE 5.", "DISPLAY X\nDISPLAY Y");
    for dialect in ["MF", "IBM"] {
        let all = made("double-byte-space", &source, &["--dialect", dialect]);
        assert!(all.iter().all(|o| o.status.success()), "{dialect}: {}", shown(&all[0]));
        assert_eq!(String::from_utf8_lossy(&all[0].stdout), "05\n05\n", "{dialect}");
    }
    for o in made("period-separator", &with_items("01 X PIC 99., VALUE \"12.\".", "DISPLAY X"), &["--dialect", "GC"]) {
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains(" 5:15: Incomplete parse"), "{}", shown(&o));
    }
}

/// The section of docs/using/other-results.md on the clauses of a group on the screen (HRLHLHPDF501, 505, 506, 50G), the same in the three
/// languages: what its program shows with `run` and compiled, what it shows first, the program with BLANK SCREEN in an entry of its own,
/// and the refusal it quotes with its remedy (HRLHLHPDF50A).
#[test]
fn the_guide_on_clauses_of_a_screen_group_hrlhlhpdf501() {
    let pages = [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")];
    let [blocks, chinese, japanese] = pages.map(|p| {
        let p = p.replace('\r', "");
        let all: Vec<String> = p.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        let at = all.iter().position(|b| b.contains("PROGRAM-ID. GROUPED.")).unwrap();
        all[at..at + 4].to_vec()
    });
    assert!(blocks == chinese && blocks == japanese);
    let [program, shows, own_entry, message] = &blocks[..] else { unreachable!() };
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("screen-group-guide-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("in.toml"), "format = 1\nkeys = []\n").unwrap();
    let cobaltite = |command: &str, name: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "--dialect", "MF", name]).current_dir(&folder).stdin(Stdio::null());
        c
    };
    let shown_by = |source: &str| -> Vec<String> {
        fs::write(folder.join("m.cbl"), source).unwrap();
        let mut all = vec![cobaltite("run", "m.cbl").args(["--input", "in.toml"]).output().unwrap()];
        if let Ok(options) = native::options() {
            let made = cobaltite("compile", "m.cbl").args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            all.push(Command::new(folder.join("program")).env("COBALTITE_INPUT", "in.toml").current_dir(&folder).stdin(Stdio::null()).output().unwrap());
        }
        all.iter().map(|o| if o.status.success() { String::from_utf8_lossy(&o.stdout).to_string() } else { panic!("{}", shown(o)) }).collect()
    };
    let is = |source: &str, expected: &str| shown_by(source).iter().for_each(|out| assert_eq!(out, expected, "{source}"));
    is(program, shows);
    let second = "           MOVE 7 TO STOCK\n           DISPLAY F-STOCK\n";
    assert!(program.contains(second));
    is(&program.replace(second, ""), "--- screen at the end, cursor at 3,4 ---\n   kg\n\nend\n---\n");
    let group = "       01 STOCK-FORM BLANK SCREEN JUSTIFIED BLANK WHEN ZERO.\n          05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.\n";
    assert!(program.contains(group));
    is(&program.replace(group, own_entry), "--- screen at the end, cursor at 2,3 ---\nkg\n07\nend\n---\n");
    // Refused, with the message of the page, and what it asks for.
    let refused = program.replace("BLANK SCREEN JUSTIFIED BLANK WHEN ZERO", "ERASE EOS");
    fs::write(folder.join("m.cbl"), &refused).unwrap();
    for (command, more) in [("run", &[][..]), ("compile", &["-o", "program"])] {
        let o = cobaltite(command, "m.cbl").args(more).output().unwrap();
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(message.trim_end()), "{}", shown(&o));
    }
    let entry = "05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF ERASE EOS.";
    assert!(pages.iter().all(|p| p.contains(&format!("`{entry}`"))));
    let item = "05 F-KIND LINE 1 COLUMN 1 PIC X(5) FROM KIND-OF.";
    assert!(refused.contains(item));
    is(&refused.replace("STOCK-FORM ERASE EOS.\n", "STOCK-FORM.\n").replace(item, entry), "--- screen at the end, cursor at 2,3 ---\nkg\n07\nend\n---\n");
    fs::remove_dir_all(&folder).unwrap();
}

/// Colours and REVERSE-VIDEO of a group on a terminal, which `script` gives, with `run` and compiled: its item is cyan, the colour 3, on
/// red, the colour 4 (HRLHLHPDF501, HRLHLHPDF503, HRLHLHPDF50B, HRLHLHPDF50P). DAT-747: the screen of a description tells no colours.
#[cfg(target_os = "linux")]
#[test]
fn colours_of_a_screen_group_on_a_terminal_hrlhlhpdf501_503_50b_50p() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("screen-group-colours-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let items = "01 N PIC 99 VALUE 5.\nSCREEN SECTION.\n01 S FOREGROUND-COLOR 3 BACKGROUND-COLOR 4 REVERSE-VIDEO.\n 05 LINE 2 COL 1 PIC 99 FROM N.\n 05 LINE 3 COL 1 PIC 99 FROM N FOREGROUND-COLOR 2.";
    fs::write(folder.join("m.cbl"), with_items(items, "DISPLAY S")).unwrap();
    for (way, text) in on_terminal(&folder, &["--dialect", "MF", "--format", "FREE", "m.cbl"]) {
        // Cyan is 6, red is 1 and green is 2 for the terminal.
        for look in ["\x1b[38;5;6m\x1b[48;5;1m\x1b[7m05", "\x1b[38;5;2m\x1b[48;5;1m\x1b[7m05"] {
            assert!(text.contains(look), "{way}: {look:?} in {text:?}");
        }
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// The bell of DAT-704 and DAT-706 on a terminal, with `run` and compiled, as the screen of a description tells none: once for DISPLAY S,
/// and not for DISPLAY J of DAT-704, whose group rings by USC051=unguaranteed only when it is displayed itself (HRLHLHPDF504).
#[cfg(target_os = "linux")]
#[test]
fn bell_of_a_screen_group_on_a_terminal_hrlhlhpdf504() {
    let all = cases("data_cases");
    for id in ["DAT-704", "DAT-706"] {
        let case = all.iter().find(|c| c.id == id).unwrap();
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("screen-group-bell-{id}-{}", std::process::id()));
        case.write(&folder);
        let here = folder.join("w");
        fs::create_dir_all(&here).unwrap();
        let arguments = case.arguments();
        for (way, text) in on_terminal(&here, &arguments.iter().map(String::as_str).collect::<Vec<_>>()) {
            assert_eq!(text.matches('\x07').count(), 1, "{id} {way}: {text:?}");
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}

/// DAT-800: HIGHLIGHT with NO LOWLIGHT in the item of CONTROL, and LOWLIGHT with NO HIGHLIGHT, on a terminal with `run` and compiled: each
/// clause stays (HRLHLHPDF509), so green, the colour 2, is bright, and 10, bright green, is not.
#[cfg(target_os = "linux")]
#[test]
fn no_takes_away_only_its_own_word_on_a_terminal_hrlhlhpdf509() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("control-light-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let items = "01 D PIC X(12) VALUE \"NO LOWLIGHT\".\n01 E PIC X(12) VALUE \"NO HIGHLIGHT\".\nSCREEN SECTION.\n01 S.\n 05 LINE 2 COL 1 VALUE \"bright\" FOREGROUND-COLOR 2 HIGHLIGHT CONTROL D.\n 05 LINE 3 COL 1 VALUE \"dark\" FOREGROUND-COLOR 10 LOWLIGHT CONTROL E.";
    fs::write(folder.join("m.cbl"), with_items(items, "DISPLAY S")).unwrap();
    // Also for a source of another dialect with the rules of Micro Focus.
    let sources = [&["--dialect", "MF"][..], &["--dialect", "ACU", "--rules", "MF"], &["--dialect", "RM", "--rules", "MF"], &["--dialect", "GC", "--rules", "MF"]];
    let all = sources.iter().flat_map(|s| on_terminal(&folder, &[s, &["--format", "FREE", "m.cbl"][..]].concat()));
    for (way, text) in all {
        for look in ["\x1b[38;5;10m\x1b[48;5;0mbright", "\x1b[38;5;2m\x1b[48;5;0mdark"] {
            assert!(text.contains(look), "{way}: {look:?} in {text:?}");
        }
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// What a program writes on a terminal of 25 lines and 80 columns, which `script` of util-linux gives, with `run` and compiled.
#[cfg(target_os = "linux")]
fn on_terminal(folder: &Path, arguments: &[&str]) -> Vec<(&'static str, String)> {
    let mut commands = vec![("run", format!("{} run {}", env!("CARGO_BIN_EXE_cobaltite"), arguments.join(" ")))];
    match native::options() {
        Ok(options) => {
            let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("compile").args(arguments).args(options).args(["-o", "program"]).current_dir(folder).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            commands.push(("compiled", "./program".to_string()));
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    let shows = |(way, command): (&'static str, String)| {
        let command = format!("stty rows 25 cols 80; {command}");
        let o = Command::new("script").args(["-qec", &command, "/dev/null"]).env("TERM", "xterm-256color").current_dir(folder).stdin(Stdio::null()).output().expect("script of util-linux");
        assert!(o.status.success(), "{way}: {}", shown(&o));
        (way, String::from_utf8_lossy(&o.stdout).to_string())
    };
    commands.into_iter().map(shows).collect()
}

fn each_in_every_way(file: &str) {
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{file}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let cases = cases(file);
    let cobaltite = |command: &str, case: &Case, folder: &Path| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.arg(command).args(case.arguments()).current_dir(folder).stdin(Stdio::null());
        c
    };
    // The runtime of Java is compiled once, from the first case.
    let runtime = work.join("runtime/j");
    fs::create_dir_all(&runtime).unwrap();
    let first = cases.iter().find(|c| c.marks[2] == "yes" && c.status == Some(0)).unwrap();
    first.write(&work.join("runtime"));
    for made in [cobaltite("java", first, &runtime).args(["-o", "."]).output().unwrap(), javac(&runtime, None)] {
        assert!(made.status.success(), "{}", shown(&made));
    }
    let not_yet = NotYet::of(&[&format!("{file}.txt")]);
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }

    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let here = work.join(&case.id);
        let [run, compiled, java] = ["r", "c", "j"].map(|f| here.join(f));
        [&run, &compiled, &java].iter().for_each(|f| fs::create_dir_all(f).unwrap());
        case.write(&here);
        let mut found: Vec<(usize, &str, String)> = Vec::new();
        let mut otherwise = Vec::new();
        let mut add = |way: usize, did: Did| {
            let (Did::Refused(o) | Did::Ran(o)) = &did;
            let mark = mark(case, &did);
            if (mark, case.marks[way].as_str()) == ("no", "no") {
                // A CALL of a program which is not found is refused only where the run comes to it.
                let stopped = matches!(did, Did::Ran(_)) && o.status.code() == Some(3);
                otherwise.extend(if stopped { not_yet.stops_otherwise(&case.id, WAYS[way], o) } else { not_yet.differs(&case.id, WAYS[way], o) });
            }
            found.push((way, mark, shown(o)));
        };
        add(0, Did::Ran(cobaltite("run", case, &run).args(case.input().iter().flat_map(|i| ["--input", i])).output().unwrap()));
        if let Ok(options) = options {
            let made = cobaltite("compile", case, &compiled).args(options).args(["-o", "program"]).output().unwrap();
            add(1, match made.status.success() {
                false => Did::Refused(made),
                true => Did::Ran(Command::new(compiled.join("program")).envs(case.input().map(|i| ("COBALTITE_INPUT", i))).current_dir(&compiled).stdin(Stdio::null()).output().unwrap()),
            });
        }
        let made = cobaltite("java", case, &java).args(["-o", "."]).output().unwrap();
        add(2, match made.status.success() {
            false => Did::Refused(made),
            true => {
                let made = javac(&java, Some(&runtime));
                let classes = std::env::join_paths([java.as_path(), runtime.as_path()]).unwrap();
                let start = || Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(&java).stdin(Stdio::null()).output().unwrap();
                Did::Ran(if made.status.success() { start() } else { made })
            }
        });
        let (said, text) = check(case, &run);
        found.push((3, said, text));
        // `analyze` does not take `--rules`.
        if case.status.is_some() && case.marks[4] != "n/a" {
            let graph = graph(case, &here.join("g"));
            let said = graph.as_ref().err().cloned().unwrap_or_default();
            let nodes = graph.unwrap_or_default();
            let of = |name: &String| node(&nodes, name);
            let other = case.items.iter().find(|(name, length)| of(name).is_none_or(|l| length.is_some() && l != *length));
            let mark = match other {
                None if said.is_empty() => "yes",
                Some((name, _)) if of(name).flatten().is_some() => "wrong",
                _ => "no",
            };
            found.push((4, mark, other.map_or(said, |(name, length)| format!("{name}: {:?} for {length:?}", of(name)))));
        }
        let mut wrong: Vec<String> =
            found.into_iter().filter(|(way, mark, _)| case.marks[*way] != *mark).map(|(way, mark, text)| format!("{} is {mark}, and {} in the case: {text}", WAYS[way], case.marks[way])).collect();
        wrong.extend(otherwise);
        (!wrong.is_empty()).then(|| format!("{}\nexpected: {}\n{}", case.title, case.out, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    // Also after a failure: a compiled program for each case fills the disk.
    fs::remove_dir_all(&work).unwrap();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
}

/// Each row of a table has its program and each program its row, with the same marks; the state says what the marks say; and one
/// program has one result.
#[test]
fn rows_and_programs() {
    for (file, table) in TABLES {
        rows_of(file, table);
    }
}

fn rows_of(file: &str, table: &str) {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../design/cases/{table}.tsv"))).unwrap().replace("\r\n", "\n");
    let mut rows: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in table.lines().skip(1) {
        let cells: Vec<String> = line.split('\t').map(String::from).collect();
        assert_eq!(cells.len(), 12, "{line}");
        assert!(rows.insert(cells[0].clone(), cells).is_none(), "twice: {line}");
    }
    let mut programs = BTreeMap::new();
    for case in cases(file) {
        let row = rows.remove(&case.id).unwrap_or_else(|| panic!("{} has no row", case.id));
        // In the table `yes` tells that a test runs it that way, also where the result is a known defect.
        let ways = case.marks.clone().map(|m| if m == "wrong" { "yes".to_string() } else { m });
        assert_eq!([&row[4], &row[5], &row[6], &row[10], &row[11]], [&ways[0], &ways[1], &ways[2], &ways[3], &ways[4]], "{}", case.id);
        assert!(case.marks[..3].iter().all(|m| ["yes", "no", "wrong"].contains(&m.as_str())), "{}", case.id);
        assert!((case.marks[4] == "n/a") == case.status.is_none() || case.options.iter().any(|o| o == "--rules"), "{}", case.id);
        assert_eq!(row[7], format!("apps/cobaltite-cli/tests/data_cases.rs::{file}"), "{}", case.id);
        assert!(case.title.ends_with(&format!("({})", row[3])), "{}: other pages", case.id);
        let is_defect = case.marks.iter().any(|m| m == "no" || m == "wrong");
        assert!(["ok", "refused", "defect", "unsettled"].contains(&row[8].as_str()), "{}: {}", case.id, row[8]);
        assert!((row[8] == "defect") == is_defect || row[8] == "unsettled" && case.status.is_none(), "{}: {}", case.id, row[8]);
        let executed = is_defect && case.marks[..3].iter().all(|m| m == "wrong");
        let has_words = case.told.as_ref().is_some_and(|t| t.split_whitespace().count() > 1);
        assert!(case.status.is_some() || executed || has_words, "{}: a refusal needs words of its own message", case.id);
        if let Some(other) = programs.insert((case.options, case.source), case.id.clone()) {
            panic!("{other} and {} are one program", case.id);
        }
    }
    // A row which only another test holds yet has no program here.
    rows.retain(|_, row| row[7] == format!("apps/cobaltite-cli/tests/data_cases.rs::{file}"));
    assert!(rows.is_empty(), "rows without a program: {:?}", rows.keys());
}

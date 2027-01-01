//! Data description entries and the structure of programs of Micro Focus: the rows of `design/cases/data-descriptions.tsv` and
//! `program-structure.tsv`, ADDRESS OF PROGRAM, `mf-program-address.tsv`, those of `json-null.tsv` about SUPPRESS, and those of
//! `reports.tsv` with a copybook, of `usage-bytes.tsv`, and the threads of `threads.tsv`, each a program in `data_cases.txt`, `structure_cases.txt`,
//! `program_address_cases.txt`, `json_cases.txt`, `report_copy_cases.txt`, `usage_bytes_cases.txt` or `thread_cases.txt` with the pages it rests on. `run`, the
//! compiled program and Java have to show the same, `check --for` has to say beforehand whether they refuse it, and `analyze` has
//! to have its items with their lengths, its programs, sections and paragraphs.
//!
//! A case starts with `=== <id> <what it is> (<pages>)`. A line `--- options` has options which the commands get besides, as an
//! older level of the dialect, or a rule file: `{rules}` is the folder of those in `tests/compile/rules`. The next line has the status (`stops`: refused, nothing is shown), and
//! for each of the five ways `yes`, `no` (a valid program is refused, or an item is not known) or `wrong` (another result, or a
//! program is executed which has to be refused). Both are known defects: the test fails if the case holds, and who corrects it
//! writes `yes`. `no` of the first three has the words of the refusal, `--- not yet` (`not_yet/mod.rs`). A row `unsettled` has `stops`, as no page decides; it can be executed today (`wrong`), until it is refused or is
//! a registered point. The graph has `n/a` where the program is refused, and `check` where only a call at run time is.
//! `--- told` is a part of the message, words which only the refusal of the row has. `--- file` is another file
//! beside the source; `keys.toml` is the description of the input with the keys of a program which uses the screen, for `run` and the
//! compiled program. `--- items` are the items of the program M, with `=` and the length where the page gives it, or the ids of
//! nodes of the graph, as `paragraph:M/S1/P1` and `data:S/P=4`. The length is worked out from the picture and the page, not taken from
//! our output; `=?` is one which the graph must not tell (`graph_items/mod.rs`). Without items
//! nothing would be compared, so `rows_and_programs` refuses such a case.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod graph_items;
mod native;
mod not_yet;
mod only;
mod parallel;

use graph_items::{Item, Nodes};
use not_yet::NotYet;

/// The programs of a table: `tests/<first>.txt`, `design/cases/<second>.tsv`.
const TABLES: [(&str, &str); 8] = [("data_cases", "data-descriptions"), ("structure_cases", "program-structure"), ("program_address_cases", "mf-program-address"), ("json_cases", "json-null"), ("report_copy_cases", "reports"), ("usage_bytes_cases", "usage-bytes"), ("thread_cases", "threads"), ("any_length_cases", "mf-any-length")];
/// A line of `program_address_cases.txt`, one for each warning which every way gives that carries the program out. Without a line there is none.
const WARNED: &str = "--- warned ";
/// The folder of the rule files, `{rules}` in the options of a case.
const RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/compile/rules");
const WAYS: [&str; 5] = ["run", "compiled", "java", "check", "graph"];

/// The exit status of a run-time error of Micro Focus (emrunt, 4.2.6 of Server Express 2.0).
const RUN_TIME_ERROR: i32 = if cfg!(windows) { 32 } else { 255 };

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
    items: Vec<Item>,
    /// The beginning of each warning of ADDRESS OF PROGRAM and SET ... TO ENTRY, in their order.
    warned: Vec<String>,
}

fn cases(file: &str) -> Vec<Case> {
    let text = not_yet::cases_of(&format!("{file}.txt"));
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let warned: Vec<String> = case.lines().filter_map(|l| l.strip_prefix(WARNED)).map(String::from).collect();
        let case: String = case.split_inclusive('\n').filter(|l| !l.starts_with(WARNED)).collect();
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
            options: options.split_whitespace().map(|o| o.replace("{rules}", RULES)).collect(),
            // `windows` behind it is that of Windows.
            status: if cfg!(windows) && facts.contains(&"windows") { fact("windows") } else { fact("status") }.parse().ok(),
            marks: WAYS.map(fact),
            source: source.to_string(),
            files,
            out: out.trim_end_matches('\n').to_string(),
            told,
            warned,
            items: graph_items::items(items),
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
                // One which ends after it has shown something, with the words of `told`.
                Some(status) if o.status.code() == Some(status) && out.trim_end_matches('\n') == case.out && (status == 0 || tells(case, &shown(o))) => "yes",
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
        // Java refuses it for another reason, not yet.
        None if case.marks[2] == "no" && case.marks[3] == "n/a" && refused == [false, false, true] => "n/a",
        None if refused.contains(&false) => "wrong",
        None if !texts.iter().any(|t| tells(case, t)) => "no",
        _ => "yes",
    };
    (mark, texts.join("\n"))
}

/// The nodes of the graph of the case: id, and the length of an item.
fn graph(case: &Case, folder: &Path) -> Result<Nodes, String> {
    case.write(&folder.join("src"));
    let option = |name: &str, default: &str| {
        let value = case.options.iter().position(|o| o == name).map_or(default, |at| &case.options[at + 1]);
        if value.is_empty() { String::new() } else { format!("{} = \"{value}\"\n", &name[2..]) }
    };
    let format = case.options.iter().position(|o| o == "--format").map_or("free", |at| &case.options[at + 1]);
    // The rule file of a case; built-in rules beside another dialect are not given to the graph.
    let rules = case.options.iter().find(|o| o.ends_with(".toml")).map_or(String::new(), |file| format!("rules = ['{file}']\n"));
    let settings = format!("[project]\nname = \"case\"\nsources = [\"src\"]\n\n[source]\nformat = \"{}\"\n{}{}{rules}", format.to_lowercase(), option("--dialect", "mf"), option("--encoding", ""));
    fs::write(folder.join("cobaltite.toml"), settings).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--compress", "none", "--project", ".", "-o", "out"]).current_dir(folder).output().unwrap();
    let Ok(lines) = fs::read_to_string(folder.join("out/graph.ndjson")) else { return Err(shown(&o)) };
    Ok(graph_items::nodes(&lines))
}

/// A mark for the graph without items would compare nothing, whatever the graph has.
fn compares_nothing(case: &Case) -> bool {
    case.marks[4] != "n/a" && case.items.is_empty()
}

#[test]
fn a_graph_without_items_is_refused() {
    let mut case = cases("data_cases").into_iter().find(|c| c.marks[4] == "yes").unwrap();
    assert!(!compares_nothing(&case));
    case.items.clear();
    assert!(compares_nothing(&case));
    case.marks[4] = "n/a".into();
    assert!(!compares_nothing(&case));
}

#[test]
fn data_cases() {
    each_in_every_way("data_cases");
}

/// The threads table (design/cases/threads.tsv): the programs in thread_cases.txt, through the same five ways.
#[test]
fn thread_cases() {
    each_in_every_way("thread_cases");
}

#[test]
fn structure_cases() {
    each_in_every_way("structure_cases");
}

#[test]
fn program_address_cases() {
    each_in_every_way("program_address_cases");
}

const OTHER_NAME_OF_FILE: &str = "what it is assigned to is not the same for the EXTERNAL file F";
const OTHER_FILE_IN_JAVA: &str = "the EXTERNAL file F, as its description is not the same in all programs";

/// What `run` and the compiled program do, and what `java` tells, for a program in free format.
fn ran_and_java(name: &str, source: &str, options: &[&str]) -> (Vec<Output>, Output) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("M.cbl"), source).unwrap();
    let cobaltite = |way: &str, more: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(way).args(["--format", "FREE"]).args(options).arg("M.cbl").args(more).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    let mut ran = vec![cobaltite("run", &[])];
    match native::options() {
        Ok(native) => {
            let made = cobaltite("compile", &[&["-o", "program"], &native.iter().map(|o| &**o).collect::<Vec<_>>()[..]].concat());
            assert!(made.status.success(), "{}", shown(&made));
            ran.push(Command::new(folder.join("program")).current_dir(&folder).stdin(Stdio::null()).output().unwrap());
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    let java = cobaltite("java", &["-o", "java"]);
    fs::remove_dir_all(&folder).unwrap();
    (ran, java)
}

/// DAT-763: the item with the name of an EXTERNAL file is AS "fname" in one program and AS "FNAME" in the other, so it is not the same
/// (HRLHLHPDF409, HRLHLHCLANU005): the CALL ends the run, and Java, which has all programs, is not made. With the same letters it runs
/// (DAT-762).
#[test]
fn items_of_an_external_file_by_letters_hrlhlhpdf409() {
    let same = cases("data_cases").into_iter().find(|c| c.id == "DAT-762").unwrap().source;
    let (first, second) = same.rsplit_once("\"fname\"").unwrap();
    let (ran, java) = ran_and_java("file-letters", &format!("{first}\"FNAME\"{second}"), &["--dialect", "MF"]);
    for o in &ran {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(OTHER_NAME_OF_FILE), "{}", shown(o));
    }
    assert!(!java.status.success() && String::from_utf8_lossy(&java.stderr).contains(&format!("not supported in Java: {OTHER_FILE_IN_JAVA}")), "{}", shown(&java));
}

/// DAT-768: with EXTINDEX the index I of a table in AS "rec" and of one in AS "REC" is EXTERNAL by its own name (cyadir of Object COBOL
/// 4.1), so it is one index, though the tables are two (HRLHLHCLANU005). Java does not have such an index yet.
#[test]
fn index_of_two_external_tables_by_letters_hrlhlhclanu005() {
    let source = r#"$SET EXTINDEX
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G EXTERNAL AS "rec".
   05 R PIC X OCCURS 3 INDEXED BY I.
PROCEDURE DIVISION.
SET I TO 1 MOVE "a" TO R(I) SET I TO 2 MOVE "x" TO R(I) SET I TO 1
CALL "S"
DISPLAY "M[" R(I) "]"
STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 H EXTERNAL AS "REC".
   05 Q PIC X OCCURS 3 INDEXED BY I.
PROCEDURE DIVISION.
DISPLAY "S[" Q(I) "]"
MOVE "b" TO Q(I) SET I TO 2
GOBACK.
END PROGRAM S.
"#;
    let (ran, java) = ran_and_java("index-letters", source, &["--dialect", "MF:OC-4.1", "--rules", "MF"]);
    for o in &ran {
        assert_eq!((o.status.code(), String::from_utf8_lossy(&o.stdout).as_ref()), (Some(0), "S[ ]\nM[x]\n"), "{}", shown(o));
    }
    assert!(!java.status.success() && String::from_utf8_lossy(&java.stderr).contains("not supported in Java: the EXTERNAL index I, with EXTINDEX"), "{}", shown(&java));
}

/// docs/using/calls.md, a rule file without `external-record-names` (HRLHLHCLANU005): a record with a literal after AS is refused; an
/// EXTERNAL record without one and a program without EXTERNAL run, and the lines of the page are enough.
#[test]
fn a_rule_file_without_external_record_names_hrlhlhclanu005() {
    let pages = [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")];
    let (line, told) = (block_of(pages, "toml", "external-record-names"), block_of(pages, "", "run.external-record-names"));
    let source = |clause: &str| with_items(&format!("01 R PIC X {clause}."), "MOVE \"a\" TO R\nDISPLAY R");
    let [without, with] = without_and_with_the_rule("rule-letters", &source("EXTERNAL AS \"rec\""), "MF", "external-record-names", &line);
    assert!(!without.status.success() && without.stdout.is_empty() && String::from_utf8_lossy(&without.stderr).contains(told.trim()), "{}", shown(&without));
    assert_eq!((with.status.code(), String::from_utf8_lossy(&with.stdout).as_ref()), (Some(0), "a\n"), "{}", shown(&with));
    for clause in ["EXTERNAL", ""] {
        let [without, _] = without_and_with_the_rule("rule-letters", &source(clause), "MF", "external-record-names", &line);
        assert_eq!((without.status.code(), String::from_utf8_lossy(&without.stdout).as_ref()), (Some(0), "a\n"), "{clause}: {}", shown(&without));
    }
}

/// The program of docs/using/calls.md on the letters of an external name is that of DAT-750, which `data_cases` runs; the page has what
/// it shows, the messages of DAT-759 and of a file (DAT-763), and its remedy, which makes one record of the two (HRLHLHCLANU005).
#[test]
fn guide_on_letters_of_external_names_hrlhlhclanu005() {
    let all = cases("data_cases");
    let [case, twice] = ["DAT-750", "DAT-759"].map(|id| all.iter().find(|c| c.id == id).unwrap());
    for page in [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")] {
        let page = page.replace('\r', "");
        assert!(page.contains(&format!("```cobol\n{}```", case.source)) && case.out == "S[ ]\nM[a]" && page.contains("`S[ ]`") && page.contains("`M[a]`"));
        for told in [twice.told.as_deref().unwrap(), OTHER_NAME_OF_FILE, OTHER_FILE_IN_JAVA] {
            assert!(page.contains(&format!("`{told}")), "{told}");
        }
    }
    let o = &made("letters-remedy", &case.source.replace("\"REC\"", "\"rec\""), &["--dialect", "MF"])[0];
    assert_eq!(String::from_utf8_lossy(&o.stdout), "S[a]\nM[b]\n", "{}", shown(o));
}

/// docs/using/move.md, a rule file without `renames-moves` (HRLHLHPDF40L; Enterprise COBOL 6.4 Language Reference, PDF p. 257): a level 66 of several items
/// or of a group moved to a number or from one, given to CHAIN USING or after GIVING is refused, and the lines of the page are enough; between
/// characters, for one of an elementary item, in a comparison, or where it is not used, the program runs.
#[test]
fn a_rule_file_without_renames_moves_hrlhlhpdf40l() {
    let pages = [include_str!("../../../docs/using/move.md"), include_str!("../../../docs/zh/using/move.md"), include_str!("../../../docs/ja/using/move.md")];
    let (line, told) = (block_of(pages, "toml", "renames-moves"), block_of(pages, "", "run.renames-moves"));
    let items = "01 R.\n 05 G.\n  10 B PIC X(3) VALUE \"12 \".\n  10 C PIC X VALUE \"3\".\n 05 H PIC 9(3) VALUE 123.\n66 A RENAMES B THRU C.\n66 K RENAMES G.\n66 E RENAMES H.\n01 N PIC 9(5).\n01 S PIC S9(2) COMP-3 VALUE 12.\n01 X PIC X(5).\n01 Z PIC XBXBX.";
    let chained = "END PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X(5).\nPROCEDURE DIVISION USING P.\nDISPLAY \"[\" P \"]\"\nSTOP RUN.\nEND PROGRAM S.\n";
    for (dialect, statements, shown) in [
        ("MF", "MOVE A TO N\nDISPLAY \"[\" N \"]\"", "[12 3 ]\n"),
        ("IBM", "MOVE K TO N\nDISPLAY \"[\" N \"]\"", "[12 3 ]\n"),
        ("MF", "MOVE K TO Z\nDISPLAY \"[\" Z \"]\"", "[12 3 ]\n"),
        ("MF", "MOVE SPACES TO G\nMOVE S TO A\nIF G = X\"012C2020\" DISPLAY \"bytes\" END-IF", "bytes\n"),
        ("MF", "CHAIN \"S\" USING A", "[12 3 ]\n"),
    ] {
        let source = with_items(items, statements) + if statements.starts_with("CHAIN") { chained } else { "" };
        let [without, with] = without_and_with_the_rule("rule-renames", &source, dialect, "renames-moves", &line);
        assert!(!without.status.success() && without.stdout.is_empty() && String::from_utf8_lossy(&without.stderr).contains(told.trim()), "{statements}: {}", self::shown(&without));
        assert_eq!(String::from_utf8_lossy(&with.stdout), shown, "{statements}: {}", self::shown(&with));
    }
    // Where a group counts besides, the rule decides for a level 66 of a group alone, and not for one of several items.
    let more = format!("{items}\n01 NN PIC N(4) USAGE NATIONAL VALUE N\"12 3\".\n01 T PIC 1(32) USAGE BIT.\n01 D PIC G(2) USAGE DISPLAY-1.");
    let only = |has: &str| more.lines().filter(|l| ["01 NN", "01 T ", "01 D "].iter().all(|x| !l.starts_with(x)) || l.starts_with(has)).collect::<Vec<_>>().join("\n");
    let (sixteen, mixed) = ("$SET DBCS\"3\"\n", "$SET DBCS\"3\" DBSPACE\"MIXED\"\n");
    for (dialect, set, item, statement) in [
        ("IBM", "", "01 NN", "IF ~ = NN DISPLAY \"eq\" END-IF"),
        ("MF", sixteen, "01 D ", "IF ~ = D DISPLAY \"eq\" END-IF"),
        ("MF", mixed, "-", "IF ~ = SPACES DISPLAY \"eq\" END-IF"),
        ("MF", "", "01 T ", "IF ~ = T DISPLAY \"eq\" END-IF"),
        ("MF", "", "01 T ", "INITIALIZE T REPLACING BOOLEAN BY ~"),
    ] {
        let of = |name: &str| {
            let source = set.to_string() + &with_items(&only(item), &statement.replace('~', name));
            without_and_with_the_rule_in("rule-renames", &source, dialect, "renames-moves", &line, "shift_jis").map(|o| String::from_utf8_lossy(&o.stderr).contains(told.trim()))
        };
        assert_eq!((of("K"), of("A")), ([true, false], [false, false]), "{statement}");
    }
    // As the status of the run it is refused with the rule too, as a group is (UCA041).
    let [without, with] = without_and_with_the_rule("rule-renames", &with_items(items, "STOP RUN GIVING K"), "MF", "renames-moves", &line);
    let [without, with] = [without, with].map(|o| String::from_utf8_lossy(&o.stderr).into_owned());
    assert!(without.contains(told.trim()) && !with.contains(told.trim()) && with.contains("UCA041"), "{without}\n{with}");
    for (statements, shown) in [
        ("DISPLAY \"a\"", "a\n"),
        ("MOVE A TO X\nMOVE \"45\" TO K\nDISPLAY X G", "12 3 45  \n"),
        ("MOVE X TO A\nMOVE SPACES TO K\nMOVE E TO N\nDISPLAY N", "00123\n"),
        ("MOVE A(1:2) TO N\nIF A = \"12 3\" DISPLAY N END-IF", "00012\n"),
    ] {
        let [without, _] = without_and_with_the_rule("rule-renames", &with_items(items, statements), "MF", "renames-moves", &line);
        assert_eq!((without.status.code(), String::from_utf8_lossy(&without.stdout).as_ref()), (Some(0), shown), "{statements}: {}", self::shown(&without));
    }
}

/// What `run` gives for a source in free format with rules which are those of a dialect without one of them, as in a rule file of a user
/// which was written before the rule, and then with `line` too, the lines which the guide has for it.
fn without_and_with_the_rule(name: &str, source: &str, dialect: &str, key: &str, line: &str) -> [Output; 2] {
    without_and_with_the_rule_in(name, source, dialect, key, line, "utf-8")
}

/// The same for a source in this encoding.
fn without_and_with_the_rule_in(name: &str, source: &str, dialect: &str, key: &str, line: &str, encoding: &str) -> [Output; 2] {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("M.cbl"), source).unwrap();
    fs::write(folder.join("without.toml"), format!("format = 1\nname = 'without'\nextends = ['{dialect}']\n[run]\n{key} = 'unknown'\n")).unwrap();
    fs::write(folder.join("with.toml"), format!("format = 1\nname = 'with'\n{line}")).unwrap();
    let run = |rules: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--format", "FREE", "--encoding", encoding, "--dialect", dialect]).args(rules).arg("M.cbl").current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    let all = [run(&["--rules", "without.toml"]), run(&["--rules", "without.toml", "--rules", "with.toml"])];
    fs::remove_dir_all(&folder).unwrap();
    all
}

/// The block of a page of the guide in this language behind a heading or text, the same in all three pages.
fn block_of(pages: [&str; 3], kind: &str, has: &str) -> String {
    block_which(pages, kind, has, |b| b.contains(has))
}

/// The same for a block which begins with `head`: its lines can be a part of another block too, as a group is of the program which has it.
fn block_from(pages: [&str; 3], kind: &str, head: &str) -> String {
    block_which(pages, kind, head, |b| b.starts_with(head))
}

fn block_which(pages: [&str; 3], kind: &str, what: &str, is_it: impl Fn(&str) -> bool) -> String {
    let of = pages.map(|p| only::only(p.replace('\r', "").split(&format!("```{kind}\n")).skip(1).map(|b| b.split("```").next().unwrap().to_string()).filter(|b| is_it(b)), what));
    assert!(of[0] == of[1] && of[0] == of[2]);
    of[0].clone()
}

/// docs/using/json-null.md, a rule file without `json-all-suppressed` (GUID-EA039140): JSON GENERATE with SUPPRESS is refused, also where
/// something is left; without SUPPRESS the program runs, and the lines of the page are enough.
#[test]
fn a_rule_file_without_json_all_suppressed_guid_ea039140() {
    let pages = [include_str!("../../../docs/using/json-null.md"), include_str!("../../../docs/zh/using/json-null.md"), include_str!("../../../docs/ja/using/json-null.md")];
    let (line, told) = (block_of(pages, "toml", "json-all-suppressed"), block_of(pages, "", "run.json-all-suppressed"));
    let source = |suppress: &str| with_items("01 G.\n   05 A PIC X VALUE \"a\".\n   05 B PIC X VALUE \"b\".\n01 T PIC X(40).\n01 N PIC 99.", &format!("JSON GENERATE T FROM G COUNT IN N {suppress}\nDISPLAY T(1:N)"));
    for (suppress, out) in [("SUPPRESS A", "{\"G\":{\"B\":\"b\"}}\n"), ("SUPPRESS A B", "{\"G\":{}}\n")] {
        let [without, with] = without_and_with_the_rule("rule-json", &source(suppress), "MF", "json-all-suppressed", &line);
        assert!(!without.status.success() && without.stdout.is_empty() && String::from_utf8_lossy(&without.stderr).contains(told.trim()), "{}", shown(&without));
        assert_eq!((with.status.code(), String::from_utf8_lossy(&with.stdout).as_ref()), (Some(0), out), "{}", shown(&with));
    }
    let [without, _] = without_and_with_the_rule("rule-json", &source(""), "MF", "json-all-suppressed", &line);
    assert_eq!(String::from_utf8_lossy(&without.stdout), "{\"G\":{\"A\":\"a\",\"B\":\"b\"}}\n", "{}", shown(&without));
}

/// JSON GENERATE whose SUPPRESS leaves nothing (GUID-EA039140 of Visual COBOL 3.0 and 4.0, bo4qNheOXKz7ZQdSPlaI1g of 12.0).
#[test]
fn json_cases() {
    each_in_every_way("json_cases");
}

/// The program of docs/using/json-null.md on this is that of JNU-088, which `json_cases` runs, and of JNU-090 at 3.0; the page has the
/// text of both, in each language (GUID-EA039140).
#[test]
fn guide_on_suppress_of_everything_guid_ea039140() {
    let all = cases("json_cases");
    let [now, first] = ["JNU-088", "JNU-090"].map(|id| all.iter().find(|c| c.id == id).unwrap());
    assert!(now.source == first.source && now.options.is_empty() && first.options.contains(&"MF:VC-3.0".to_string()));
    for page in [include_str!("../../../docs/using/json-null.md"), include_str!("../../../docs/zh/using/json-null.md"), include_str!("../../../docs/ja/using/json-null.md")] {
        let page = page.replace('\r', "");
        assert!(page.contains(&format!("```cobol\n{}```", now.source)), "{page}");
        assert!(page.contains(&format!("`{}`", now.out)) && page.contains(&format!("`{}`", first.out)), "{page}");
    }
}

/// Reports whose RD, GENERATE or next statement is in a copybook (HRLHLHRWRI10, HRLHLHRWRI11): the programs of `report_copy_cases.txt`.
#[test]
fn report_copy_cases() {
    each_in_every_way("report_copy_cases");
}

/// REPORT-077: `run` and the compiled program name the entry with SUM in its copybook, line 6 and column 2, for the number which GENERATE
/// cannot add (HRLHLHRWRI10).
#[test]
fn a_sum_in_a_copybook_is_named_hrlhlhrwri10() {
    let all = cases("report_copy_cases");
    let case = all.iter().find(|c| c.id == "REPORT-077").unwrap();
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sum-in-copybook-{}", std::process::id()));
    case.write(&folder);
    let here = folder.join("w");
    fs::create_dir_all(&here).unwrap();
    let cobaltite = |command: &str, more: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(case.arguments()).args(more).current_dir(&here).stdin(Stdio::null()).output().unwrap();
    let mut all = vec![cobaltite("run", &[])];
    if let Ok(options) = native::options() {
        let options: Vec<&str> = options.iter().map(|o| &**o).chain(["-o", "program"]).collect();
        let made = cobaltite("compile", &options);
        assert!(made.status.success(), "{}", shown(&made));
        all.push(Command::new(here.join("program")).current_dir(&here).stdin(Stdio::null()).output().unwrap());
    }
    for o in all {
        assert!(o.status.code() == Some(RUN_TIME_ERROR) && String::from_utf8_lossy(&o.stderr).contains("list.cpy:6:2: A does not have a valid number in it"), "{}", shown(&o));
    }
    // In Java the message is that of the guide, docs/using/other-results.md in the three languages.
    let o = in_java(&here, &cobaltite("java", &["-o", "j"]), None);
    assert!(o.status.code() == Some(RUN_TIME_ERROR) && o.stdout.is_empty(), "{}", shown(&o));
    let message = format!("```text\n{}\n```", String::from_utf8_lossy(&o.stderr).trim_end().replace("\r\n", "\n"));
    for page in [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")] {
        assert!(page.replace('\r', "").contains(&message), "{message}");
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// Compiles all classes of the folder `j`, which `made` has written, and starts `M`, with this description of the input.
fn in_java(folder: &Path, made: &Output, input: Option<&str>) -> Output {
    assert!(made.status.success(), "{}", shown(made));
    let folder = folder.join("j");
    let files = fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java"));
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]).args(files).current_dir(&folder).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", shown(&made));
    Command::new("java").args(["-XX:-UsePerfData", "-XX:TieredStopAtLevel=1", "-cp", ".", "M"]).envs(input.map(|i| ("COBALTITE_INPUT", i))).current_dir(&folder).stdin(Stdio::null()).output().unwrap()
}

/// EXEC SQL with its host variables in one copybook and the statement in another, which is copied twice, with an ADD before it: the same
/// with `run`, compiled and in Java, by the answers of a description of the input. Each statement of a copy is executed once.
#[test]
fn exec_sql_in_copybooks() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-in-copybooks-{}", std::process::id()));
    let source = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n    exec sql begin declare section end-exec.\n\
        copy \"vars.cpy\".\n    exec sql end declare section end-exec.\n01 n pic 9 value 0.\nprocedure division.\np.\n\
        \x20   copy \"get.cpy\".\n    add 1 to n.\n    display \"T \" a \" \" b \" \" n.\n    copy \"get.cpy\".\n    add 1 to n.\n    display \"T \" a \" \" b \" \" n.\n    stop run.\n";
    let answer = |row: &str| format!("[[sql]]\nstatement = \"SELECT QTY ...\"\nrows = [[{row}]]\n");
    fs::create_dir_all(&folder).unwrap();
    for (name, text) in [
        ("M.cbl", source.to_string()),
        ("vars.cpy", "01 a pic 9(4).\n01 b pic x(4).\n01 sqlcode pic s9(9) comp-5.\n".to_string()),
        ("get.cpy", "    add 1 to n.\n    exec sql select qty, name into :a, :b from stock end-exec.\n".to_string()),
        ("in.toml", format!("format = 1\n{}{}", answer("21, \"kg\""), answer("22, \"lb\""))),
    ] {
        fs::write(folder.join(name), text).unwrap();
    }
    let cobaltite = |command: &str, more: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--format", "FREE", "--dialect", "MF", "--preprocess", "M.cbl"]).args(more).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    let mut all = vec![cobaltite("run", &["--input", "in.toml"]), in_java(&folder, &cobaltite("java", &["-o", "j"]), Some("../in.toml"))];
    if let Ok(options) = native::options() {
        let options: Vec<&str> = options.iter().map(|o| &**o).chain(["-o", "program"]).collect();
        let made = cobaltite("compile", &options);
        assert!(made.status.success(), "{}", shown(&made));
        all.push(Command::new(folder.join("program")).env("COBALTITE_INPUT", "in.toml").current_dir(&folder).stdin(Stdio::null()).output().unwrap());
    }
    for o in all {
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == "T 0021 kg   2\nT 0022 lb   4\n", "{}", shown(&o));
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// The section of docs/using/other-results.md on reports in copybooks in Java, in the three languages: its copybooks, statements and lines
/// are those of REPORT-068 and REPORT-072, which run in every way (HRLHLHRWRI10).
#[test]
fn the_guide_on_reports_in_copybooks_hrlhlhrwri10() {
    let all = cases("report_copy_cases");
    let case = |id: &str| all.iter().find(|c| c.id == id).unwrap();
    let (list, twice) = (case("REPORT-068"), case("REPORT-072"));
    let copybook = &list.files.iter().find(|f| f.0 == "list.cpy").unwrap().1;
    assert!(list.source.contains("copy \"list.cpy\".\n") && twice.source.contains("    copy \"ag.cpy\".\n    copy \"ag.cpy\".\n"));
    assert_eq!(twice.files.iter().find(|f| f.0 == "ag.cpy").unwrap().1, "    add 1 to a.\n    generate d1.\n");
    for page in [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")] {
        let page = page.replace('\r', "");
        for block in [format!("```cobol\n{copybook}```"), format!("```text\n{}\n```", list.out), "```cobol\n    copy \"ag.cpy\".\n    copy \"ag.cpy\".\n```".to_string()] {
            assert!(page.contains(&block), "{block}");
        }
    }
}

/// The programs of docs/using/other-results.md on the first value of a group in Java, the same in the three languages, show what the page
/// has with `run`, compiled and in Java (HRLHLHPDF40R, HRLHLHDPF60RS005, HRCDRHCDIR2L; Enterprise COBOL 6.4 Language Reference, p. 246).
#[test]
fn the_guide_on_first_values_in_java_hrlhlhpdf40r() {
    let pages = [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")];
    shows_as_the_page(pages, "CODES", &["MF", "IBM", "GC"]);
    shows_as_the_page(pages, "LONGER", &["MF", "IBM"]);
    shows_as_the_page(pages, "MINUSES", &["MF"]);
    shows_as_the_page(pages, "BEHIND", &["MF"]);
}

/// The section of docs/using/other-results.md on AS with a TYPEDEF in SET and MOVE (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0;
/// HRLHLHPDFA02 of Enterprise Developer 2.1). Its refusals are the rows DAT-934, DAT-948, DAT-965 and DAT-947, whose words the page has.
#[test]
fn the_guide_on_as_with_a_typedef_orn0qz4xgkl2etab_kfgiw() {
    let pages = [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")];
    assert!(pages.iter().all(|p| p.contains("`there is no TYPEDEF KIND3 in this program for AS`") && p.contains("`the types must match`")));
    let told: Vec<String> = cases("data_cases").into_iter().filter(|c| ["DAT-965a", "DAT-947c"].contains(&c.id.as_str())).map(|c| c.told.unwrap()).collect();
    for (words, told) in ["a pointer in a MOVE at level 12 of Micro Focus", "both need the same type in a MOVE"].iter().zip([&told[1], &told[0]]) {
        assert!(told.contains(words) && pages.iter().all(|p| p.contains(&format!("`{words}`"))), "{words}");
    }
    shows_as_the_page(pages, "COERCED", &["MF"]);
}

/// A program of a page of the guide, which is the same in the three languages, shows the `text` block behind it, with `run`, compiled and in
/// Java.
fn shows_as_the_page(pages: [&str; 3], name: &str, dialects: &[&str]) {
    let head = format!("PROGRAM-ID. {name}.");
    let [english, chinese, japanese] = pages.map(|p| {
        let page = p.replace('\r', "");
        only::only(page.match_indices(&head), &head);
        let (before, after) = page.split_once(&head).unwrap();
        let start = before.rsplit_once("```cobol\n").unwrap().1;
        let (rest, after) = after.split_once("```").unwrap();
        let text = after.split_once("```text\n").unwrap().1.split_once("```").unwrap().0;
        (format!("{start}PROGRAM-ID. M.{rest}"), text.to_string())
    });
    assert!(english == chinese && english == japanese, "{name}");
    let (source, text) = english;
    for &dialect in dialects {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-{name}-{dialect}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("m.cbl"), &source).unwrap();
        let cobaltite = |command: &str, more: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--dialect", dialect, "m.cbl"]).args(more).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        let mut all = vec![cobaltite("run", &[]), in_java(&folder, &cobaltite("java", &["-o", "j"]), None)];
        match native::options() {
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            Ok(options) => {
                let options: Vec<&str> = options.iter().map(|o| &**o).chain(["-o", "program"]).collect();
                let made = cobaltite("compile", &options);
                assert!(made.status.success(), "{}", shown(&made));
                all.push(Command::new(folder.join("program")).current_dir(&folder).stdin(Stdio::null()).output().unwrap());
            }
        }
        for o in all {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") == text, "{name} {dialect}: {}", shown(&o));
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}

/// INITIALIZE leaves out an item of a type with CONSTANT, as it is no valid receiving operand of a MOVE (HRLHLHPDF90B): `check` tells a
/// literal which is no integer of the other number alone (HRLHLHPDFA02). DAT-919.
#[test]
fn a_literal_which_a_constant_never_gets_is_not_told_hrlhlhpdf90b() {
    let case = cases("data_cases").into_iter().find(|c| c.id == "DAT-919").unwrap();
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("constant-literal-{}", std::process::id()));
    case.write(&folder);
    for command in ["check", "lint"] {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args([command, "--format", "FREE", "--dialect", "MF", "M.cbl"]).current_dir(&folder).output().unwrap();
        let told = shown(&o);
        assert!(told.contains("\"AB1\" does not represent an integer, so zero is moved to N ") && !told.contains("moved to V1"), "{command}: {told}");
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// [MF] An item named CONSTANT is told with the table and the directive when the source is MF and the rules are those of an older
/// release: the words of the source parse the entry (fac1742952204520).
#[test]
fn a_mixed_dialect_and_older_rules_tell_the_reserved_word_fac1742952204520() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mixed-constant-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("rules.toml"), "format = 1\nname = 'old'\nextends = ['MF']\nsyntax = 'MF:VC-2.3'\n").unwrap();
    fs::write(
        folder.join("M.cbl"),
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 CONSTANT PIC X VALUE \"Q\".\n       PROCEDURE DIVISION.\n           DISPLAY CONSTANT\n           STOP RUN.\n",
    )
    .unwrap();
    let message = "CONSTANT is not defined: the word is reserved from level 21 on (fac1742952204520), so 01 CONSTANT is an item without a name: give the item another name, or write $SET REMOVE\"CONSTANT\" before the program";
    for way in [&["run"][..], &["java", "-o", "j"][..], &["check"][..]] {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
            .args(way)
            .args(["--dialect", "MF", "--rules", "rules.toml", "M.cbl"])
            .current_dir(&folder)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let told = shown(&o);
        assert!(!o.status.success() && !told.contains("Usage:") && told.contains(message), "{:?}: {told}", way);
    }
    // Another undefined name has its plain message, not the reserved-word text of CONSTANT.
    fs::write(
        folder.join("M.cbl"),
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 CONSTANT PIC X VALUE \"Q\".\n       PROCEDURE DIVISION.\n           DISPLAY OTHER\n           STOP RUN.\n",
    )
    .unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "MF", "--rules", "rules.toml", "M.cbl"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    let told = shown(&o);
    assert!(!o.status.success() && told.contains("OTHER is not defined") && !told.contains("reserved from level 21"), "{told}");
    fs::remove_dir_all(&folder).unwrap();
}

/// The constants of ISO and GnuCOBOL at level 01, whose entry is also tried for `01 T CONSTANT TYPEDEF.` of Micro Focus, stay constants
/// (ISO/IEC FCD 1989:2001, p. 249): with a literal, AS and FROM. DAT-922.
#[test]
fn constants_of_iso_and_gnucobol_at_level_01_p249() {
    let source = with_items("01 K CONSTANT AS 5.\n01 L CONSTANT 7.\n01 A PIC X(K) VALUE \"abcde\".", "DISPLAY K L\nDISPLAY A");
    let (ran, java) = ran_and_java("constants-gc", &source, &["--dialect", "GC"]);
    for o in &ran {
        assert_eq!(String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), "57\nabcde\n", "{}", shown(o));
    }
    assert!(java.status.success(), "{}", shown(&java));
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("constants-iso-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("M.cbl"), source.replace("01 A PIC", "01 N CONSTANT FROM M.\n01 A PIC")).unwrap();
    for dialect in ["GC", "ISO:2002"] {
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["query", "//constantEntry/entryName", "--format", "FREE", "--dialect", dialect, "M.cbl"]).current_dir(&folder).output().unwrap();
        let names: Vec<String> = String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| l.rsplit('\t').next()).map(String::from).collect();
        assert_eq!(names, ["K", "L", "N"], "{dialect}: {}", shown(&o));
    }
    fs::remove_dir_all(&folder).unwrap();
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

/// The points UDT073 to UDT075 (bfc1742953038379, HRLHLHPDF40K, HRLHLHPDF40Q): `check --json` has the code at the default, and each way
/// tells it once; with `unguaranteed` each way takes the program with one warning, and `check` has no error.
#[test]
fn points_of_constants_and_redefines_udt073() {
    let all = cases("data_cases");
    for (id, code) in [("DAT-573", "UDT073"), ("DAT-574", "UDT073"), ("DAT-629", "UDT073"), ("DAT-518", "UDT074"), ("DAT-486", "UDT075"), ("DAT-670", "UDT077"), ("DAT-674", "UDT077")] {
        let case = all.iter().find(|c| c.id == id).unwrap();
        for o in made(&format!("point-{id}"), &case.source, &["--dialect", "MF"]) {
            let errors = String::from_utf8_lossy(&o.stderr);
            assert!(!o.status.success() && o.stdout.is_empty() && errors.matches(&format!("({code} ")).count() == 1, "{id}: {}", shown(&o));
        }
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("point-check-{id}-{}", std::process::id()));
        case.write(&folder.join("src"));
        let check = |options: &[&str]| -> serde_json::Value {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--json", "--format", "FREE", "--dialect", "MF"]).args(options).arg("src/M.cbl").current_dir(&folder).output().unwrap();
            serde_json::from_slice(&o.stdout).unwrap_or_else(|_| panic!("{id}: {}", shown(&o)))
        };
        let of_code = |json: &serde_json::Value, severity: &str| {
            let all = json["diagnostics"].as_array().unwrap();
            all.iter().filter(|d| d["severity"] == severity && d["text"].as_str().is_some_and(|t| t.contains(&format!("{code} ")))).count()
        };
        assert_eq!(of_code(&check(&[]), "error"), 1, "{id}");
        let accepted = format!("{code}=unguaranteed");
        assert_eq!(of_code(&check(&["--unspecified", &accepted]), "error"), 0, "{id}");
        fs::remove_dir_all(&folder).unwrap();
        // The command of CICS is refused for another reason then.
        if id != "DAT-629" {
            for o in made(&format!("point-taken-{id}"), &case.source, &["--dialect", "MF", "--unspecified", &accepted]) {
                let errors = String::from_utf8_lossy(&o.stderr);
                assert!(o.status.success() && errors.matches(&format!("{code} ")).count() == 1, "{id}: {}", shown(&o));
            }
        }
    }
}

/// Each way and `check` tell a forbidden form once, and `lint` tells it too (GUID-7F6B6B3B, HRLHLHPDF40K, HRLHLHPDF40R,
/// HRLHLHCLANU014F005).
#[test]
fn forbidden_forms_are_told_once_guid_7f6b6b3b() {
    let all = cases("data_cases");
    for id in ["DAT-273", "DAT-274", "DAT-121", "DAT-530", "DAT-545", "DAT-570", "DAT-122", "DAT-814", "DAT-138", "DAT-238", "DAT-240"] {
        let case = all.iter().find(|c| c.id == id).unwrap();
        let words = case.told.as_ref().unwrap();
        for o in made(&format!("once-{id}"), &case.source, &["--dialect", "MF"]) {
            assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).matches(words.as_str()).count() == 1, "{id}: {}", shown(&o));
        }
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("once-{id}-{}", std::process::id()));
        case.write(&folder);
        for command in ["check", "lint"] {
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(["--format", "FREE", "--dialect", "MF", "M.cbl"]).current_dir(&folder).output().unwrap();
            assert_eq!(shown_whole(&o).matches(words.as_str()).count(), 1, "{id} {command}: {}", shown(&o));
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}

fn shown_whole(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// The examples of docs/using/data-descriptions.md, the same in the three languages, with their messages and with each remedy as it is
/// written there, in every way (GUID-7F6B6B3B, HRLHLHPDF40R, HRLHLHPDF40K).
#[test]
fn guide_on_data_descriptions() {
    let pages = [
        include_str!("../../../docs/using/data-descriptions.md"),
        include_str!("../../../docs/zh/using/data-descriptions.md"),
        include_str!("../../../docs/ja/using/data-descriptions.md"),
    ];
    let of = |page: &str| -> Vec<String> { page.replace('\r', "").split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect() };
    let [english, chinese, japanese] = pages.map(of);
    assert!(english == chinese && english == japanese && english.len() == 9);
    let (named, settings, constant, length, redefines, value, group, external, place) = (&english[0], &english[1], &english[2], &english[3], &english[4], &english[5], &english[6], &english[7], &english[8]);
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-data-{}", std::process::id()));
    let native = native::options().map(|o| [vec!["compile"], o.iter().map(|o| &**o).collect(), vec!["-o", "program"]].concat());
    // What each way makes of a program in fixed format, and does when it is made.
    let ways = |source: &str, options: &[&str]| -> Vec<Output> {
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("m.cbl"), source).unwrap();
        let command = |way: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(way[0]).args(["--dialect", "MF"]).args(options).arg("m.cbl").args(&way[1..]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        let mut all = vec![command(&["run"])];
        if let Ok(native) = &native {
            let made = command(native);
            all.push(if made.status.success() { Command::new(folder.join("program")).current_dir(&folder).output().unwrap() } else { made });
        }
        let made = command(&["java", "-o", "."]);
        all.push(if made.status.success() {
            let files: Vec<String> = fs::read_dir(&folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
            let classes = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]).args(&files).current_dir(&folder).output().unwrap();
            assert!(classes.status.success(), "{}", shown(&classes));
            let name = source.split("PROGRAM-ID. ").nth(1).unwrap().split('.').next().unwrap();
            let class = files.iter().filter_map(|n| n.strip_suffix(".java")).find(|n| n.eq_ignore_ascii_case(name)).unwrap_or_else(|| panic!("{name}: {files:?}"));
            Command::new("java").args(["-XX:-UsePerfData", "-cp", "."]).arg(class).current_dir(&folder).stdin(Stdio::null()).output().unwrap()
        } else {
            made
        });
        all
    };
    let tells = |source: &str, message: &str| {
        assert!(pages.iter().all(|p| p.contains(&format!("`{message}`"))), "{message}");
        for o in ways(source, &[]) {
            assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains(message), "{}", shown(&o));
        }
    };
    let shows = |source: &str, line: &str| {
        for o in ways(source, &[]) {
            assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).trim_end() == line, "{line}: {}\n{source}", shown(&o));
        }
    };
    // An item with the name CONSTANT (DAT-925 to DAT-927): another name, the directive, and an older release.
    tells(named, "CONSTANT is not defined: the word is reserved from level 21 on (fac1742952204520), so 01 CONSTANT is an item without a name: give the item another name, or write $SET REMOVE\"CONSTANT\" before the program");
    let directive = "$SET REMOVE\"CONSTANT\"";
    assert!(pages.iter().all(|p| p.contains(&format!("`{directive}`")) && p.contains("`--dialect MF:VC-2.3`")));
    shows(&format!("      {directive}\n{named}"), "OPEN");
    shows(&named.replace("01 CONSTANT", "01 STATE-NAME").replace("DISPLAY CONSTANT", "DISPLAY STATE-NAME"), "OPEN");
    // Below level 21 the guide's program runs as it is (--dialect MF:VC-2.3).
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("m.cbl"), named).unwrap();
    let older = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "MF:VC-2.3", "m.cbl"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    assert!(older.status.success() && String::from_utf8_lossy(&older.stdout).trim_end() == "OPEN", "{}", shown(&older));
    tells(constant, "RATE cannot be given a value, as it is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move RATE to another item and change that");
    // INITIALIZE of a group with an item which shares the storage of a constant (DAT-914), and both remedies of the guide.
    let shared = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SHARED.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 T TYPEDEF CONSTANT PIC X.\n       01 G.\n           05 V0 PIC X.\n           05 V1 REDEFINES V0 USAGE T.\n           05 V2 PIC X.\n       PROCEDURE DIVISION.\n           INITIALIZE G\n           DISPLAY \"RAN\"\n           STOP RUN.\n";
    tells(shared, "V0 cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change");
    shows(&shared.replace(" CONSTANT", ""), "RAN");
    shows(&shared.replace("INITIALIZE G", "INITIALIZE V2"), "RAN");
    shows(&constant.replace(" CONSTANT PIC", " PIC"), "020");
    shows(&constant.replace("ADD 1 TO RATE", "MOVE RATE TO NEW-RATE\n           ADD 1 TO NEW-RATE").replace("DISPLAY RATE", "DISPLAY RATE NEW-RATE"), "019020");
    tells(length, "CUST-LEN has LENGTH OF CUSTOMER, a group which is not complete there (HRLHLHPDF40R): put the level 78 behind the next item of the same or a lower level number, or describe such an item between the two");
    let entry = "       78 CUST-LEN VALUE LENGTH OF CUSTOMER.\n";
    let totals = "       01 TOTALS PIC 9(4).\n";
    shows(&length.replace(entry, "").replace(totals, &format!("{totals}{entry}")), "26");
    shows(&length.replace(totals, "").replace(entry, &format!("       01 FILLER PIC X.\n{entry}")), "26");
    tells(redefines, "AMOUNT-N cannot redefine AMOUNT, as COUNTER, which is between the two, has storage of its own (HRLHLHPDF40K): put AMOUNT-N right behind AMOUNT");
    let counter = "       01 COUNTER PIC 9(4).\n";
    shows(&redefines.replace(counter, "").replace("       PROCEDURE", &format!("{counter}       PROCEDURE")), "0042");
    tells(value, "ORDER-YEAR cannot have VALUE, as ORDER-PARTS, which it is in, redefines ORDER-DATE (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out, and give the value with a statement, such as MOVE");
    let entry = "01 ORDER-DATE PIC X(8) VALUE \"20261231\".";
    assert!(pages.iter().all(|p| p.contains(&format!("`{entry}`"))));
    let without = value.replace(" VALUE 2026", "").replace(" VALUE 12", "").replace(" VALUE 31", "");
    shows(&without.replace("01 ORDER-DATE PIC X(8).", entry), "20261231");
    shows(&without.replace("           DISPLAY", "           MOVE 2026 TO ORDER-YEAR\n           MOVE 12 TO ORDER-MONTH\n           MOVE 31 TO ORDER-DAY\n           DISPLAY"), "20261231");
    tells(group, "AMOUNT cannot have VALUE, as TOTALS, which it is in, has one (HRLHLHPDF40R): leave VALUE out, or leave it out of TOTALS and give the other items in TOTALS a VALUE of their own");
    let entry = "05 TITLE-LINE PIC X(5) VALUE SPACES.";
    assert!(pages.iter().all(|p| p.contains(&format!("`{entry}`"))));
    shows(&group.replace("01 TOTALS VALUE SPACES.", "01 TOTALS.").replace("05 TITLE-LINE PIC X(5).", entry), "     000");
    shows(&group.replace("9(3) VALUE ZERO", "9(3)").replace("VALUE SPACES", "VALUE \"TITLE042\""), "TITLE042");
    tells(external, "RUN-NO cannot have VALUE, as COUNTERS, which it is in, is EXTERNAL (HRLHLHPDF409): leave VALUE out, and give the value with a statement, such as MOVE");
    shows(&external.replace(" VALUE 1", "").replace("           DISPLAY", "           MOVE 1 TO RUN-NO\n           DISPLAY"), "0001");
    // INITIALIZE TO VALUE in it: refused with the VALUE, and MOVE in its place.
    let with_initialize = external.replace("           DISPLAY", "           INITIALIZE COUNTERS ALL TO VALUE\n           DISPLAY");
    for o in ways(&with_initialize, &[]) {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("RUN-NO cannot have VALUE, as COUNTERS"), "{}", shown(&o));
    }
    shows(&with_initialize.replace(" VALUE 1.", ".").replace("INITIALIZE COUNTERS ALL TO VALUE", "MOVE 1 TO RUN-NO"), "0001");
    // The MOVE of a program which is called again (DAT-875 calls it twice).
    let once = value.replace(" VALUE 2026", "").replace(" VALUE 12", "").replace(" VALUE 31", "").replace("       PROCEDURE", "       01 STARTED PIC X VALUE \"N\".\n       PROCEDURE").replace("           DISPLAY", "           IF STARTED = \"N\"\n           MOVE 2026 TO ORDER-YEAR\n           MOVE 12 TO ORDER-MONTH\n           MOVE 31 TO ORDER-DAY\n           MOVE \"Y\" TO STARTED\n           END-IF\n           DISPLAY");
    shows(&once, "20261231");
    tells(place, "STATE-CODE cannot be EXTERNAL, as it is of level 05 and not 01 (HRLHLHPDF402): describe it at level 01, or leave EXTERNAL out");
    let entry = "01 STATE-CODE EXTERNAL PIC X(4).";
    assert!(pages.iter().all(|p| p.contains(&format!("`{entry}`"))));
    shows(&place.replace("       01 SHARED-ITEMS.\n           05 STATE-CODE EXTERNAL PIC X(4).", &format!("       {entry}")), "OPEN");
    shows(&place.replace(" EXTERNAL PIC", " PIC"), "OPEN");
    // The short messages of the table, each with the row whose program tells it.
    let all = cases("data_cases");
    for (id, message) in [
        ("DAT-273", "K cannot be given a value, as it is described with CONSTANT"),
        ("DAT-485", "U cannot be given a value, as its type T is described with CONSTANT"),
        ("DAT-570", "the address of K cannot be given to L, as K is described with CONSTANT"),
        ("DAT-358", "K cannot have CONSTANT, as it has no VALUE"),
        ("DAT-511", "C cannot redefine A, as B, which is between the two, has storage of its own"),
        ("DAT-211", "a group which is not complete there"),
        ("DAT-212", "which is described only after it"),
        ("DAT-545", "K is used before it has been described"),
        ("DAT-502", "B cannot redefine K, which is described with CONSTANT"),
        ("DAT-122", "C cannot have VALUE, as B, which it is in, redefines A"),
        ("DAT-138", "A cannot have VALUE, as G, which it is in, has one"),
        ("DAT-238", "A cannot have VALUE, as E, which it is in, is EXTERNAL"),
        ("DAT-851", "E cannot be EXTERNAL, as it is of level 77 and not 01"),
    ] {
        assert!(pages.iter().all(|p| p.contains(message)), "{message}");
        let case = all.iter().find(|c| c.id == id).unwrap();
        for o in made(&format!("guide-row-{id}"), &case.source, &["--dialect", "MF"]) {
            let told = shown(&o);
            // The names of the row are its own.
            let is_told = told.contains(message) || message.split(", as ").nth(1).is_some_and(|m| told.contains(m.split_once(", ").map_or(m, |(_, rest)| rest)));
            assert!(!o.status.success() && is_told, "{id}: {told}");
        }
    }
    // The setting of the page takes the program of DAT-518.
    let case = all.iter().find(|c| c.id == "DAT-518").unwrap();
    fs::remove_dir_all(&folder).unwrap();
    case.write(&folder.join("src"));
    for (given, is_accepted) in [("", false), (settings.as_str(), true)] {
        fs::write(folder.join("cobaltite.toml"), format!("[project]\nname = \"case\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n\n{given}")).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--project", ".", "src/M.cbl"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        assert!(o.status.success() == is_accepted && shown(&o).contains("UDT074 "), "{}", shown(&o));
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// DAT-730: a CONSTANT before AS of INVOKE, which only the method can change (18.2.2 of opfwin, Server Express 2.0): nothing about CONSTANT, in the
/// ways, check and lint, and the same as without the clause, though the graph has the item as one which is changed. DAT-731: as the receiver of
/// RETURNING it is refused, once in each (bfc1742953038379).
#[test]
fn constant_in_invoke_opfwin_18_2_2_bfc1742953038379() {
    let program = |constant: &str, statement: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nCLASS-CONTROL. OB IS CLASS \"ob\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X(5) VALUE \"hello\"{constant}.\n01 N PIC S9(9) COMP-5.\n01 Y PIC X(5) VALUE \"other\".\nPROCEDURE DIVISION.\nDISPLAY \"in\"\n{statement}\nDISPLAY K\nSTOP RUN.\n")
    };
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("constant-invoke-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("src")).unwrap();
    fs::write(folder.join("cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let command = |arguments: &[&str], source: &str| {
        fs::write(folder.join("src/M.cbl"), source).unwrap();
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&folder).stdin(Stdio::null()).output().unwrap()
    };
    let read = |source: &str| ["check", "lint"].map(|c| command(&[c, "--project", ".", "src/M.cbl"], source));
    for statement in ["INVOKE K AS OB \"size\" RETURNING N", "INVOKE K AS OB \"setValue\" USING Y"] {
        let (with, without) = (program(" CONSTANT", statement), program("", statement));
        let all = |name: &str, source: &str| made(name, source, &["--dialect", "MF"]).into_iter().chain(read(source)).map(|o| shown(&o)).collect::<Vec<_>>();
        let (of_constant, of_item) = (all("constant-invoke-ways", &with), all("constant-invoke-ways", &without));
        assert!(of_constant.iter().all(|o| !o.contains("CONSTANT") && !o.contains("cannot be given a value")), "{statement}: {of_constant:?}");
        assert_eq!(of_constant, of_item, "{statement}");
        let o = command(&["analyze", "--compress", "none", "--project", ".", "-o", "graph"], &with);
        assert!(o.status.success(), "{}", shown(&o));
        let graph: Vec<serde_json::Value> = fs::read_to_string(folder.join("graph/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let uses: Vec<_> = graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == "statement:M//#2" && v["end"]["id"] == "data:M/K").map(|v| v["properties"]["access"].clone()).collect();
        assert_eq!(uses, ["update"], "{statement}");
        fs::remove_dir_all(folder.join("graph")).unwrap();
    }
    let returning = program(" CONSTANT", "INVOKE OB \"m\" RETURNING K");
    let told = "K cannot be given a value, as it is described with CONSTANT";
    for o in made("constant-invoke-returning", &returning, &["--dialect", "MF"]) {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).matches(told).count() == 1, "{}", shown(&o));
    }
    let [checked, linted] = read(&returning).map(|o| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)));
    assert_eq!((checked.matches(told).count(), linted.matches(told).count()), (1, 1), "{checked}\n{linted}");
    fs::remove_dir_all(&folder).unwrap();
}

/// DAT-732: CONSTANT without VALUE is an error (GUID-7F6B6B3B); with a missing copybook behind the item that is the error of the ways, which
/// write nothing, and check has the clause as uncertain only: nothing is certain beside the gap.
#[test]
fn constant_without_value_before_a_missing_copybook_guid_7f6b6b3b() {
    let told = "K cannot have CONSTANT, as it has no VALUE";
    let program = |more: &str| with_items(&format!("01 K PIC X CONSTANT.\n{more}"), "DISPLAY \"RAN\"");
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("constant-before-a-gap-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let severities = |source: &str| {
        fs::write(folder.join("M.cbl"), source).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--json", "--format", "FREE", "--dialect", "MF", "M.cbl"]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
        let all: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
        let of = |text: &str| all["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains(text)).map(|d| d["severity"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        (of(told), of("MISSING"))
    };
    for o in made("constant-alone", &program(""), &["--dialect", "MF"]) {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).matches(told).count() == 1, "{}", shown(&o));
    }
    assert_eq!(severities(&program("")), (vec!["error".to_string()], Vec::new()));
    for o in made("constant-gap", &program("COPY MISSING."), &["--dialect", "MF"]) {
        assert!(!o.status.success() && o.stdout.is_empty() && String::from_utf8_lossy(&o.stderr).contains("MISSING"), "{}", shown(&o));
    }
    let (constant, missing) = severities(&program("COPY MISSING."));
    assert!(constant.iter().all(|s| s != "error") && !missing.is_empty(), "{constant:?} {missing:?}");
    fs::remove_dir_all(&folder).unwrap();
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
        let at = only::only(all.iter().enumerate().filter(|(_, b)| b.contains("PROGRAM-ID. GROUPED.")), "PROGRAM-ID. GROUPED.").0;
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
/// clause stays, also with CONTROL at a group (HRLHLHPDF501, HRLHLHPDF509), so green, the colour 2, is bright, and 10, bright green, is not.
#[cfg(target_os = "linux")]
#[test]
fn no_takes_away_only_its_own_word_on_a_terminal_hrlhlhpdf509() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("control-light-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let items = "01 D PIC X(12) VALUE \"NO LOWLIGHT\".\n01 E PIC X(12) VALUE \"NO HIGHLIGHT\".\nSCREEN SECTION.\n01 S.\n 05 LINE 2 COL 1 VALUE \"bright\" FOREGROUND-COLOR 2 HIGHLIGHT CONTROL D.\n 05 LINE 3 COL 1 VALUE \"dark\" FOREGROUND-COLOR 10 LOWLIGHT CONTROL E.\n 05 CONTROL D.\n  10 LINE 4 COL 1 VALUE \"group-bright\" FOREGROUND-COLOR 2 HIGHLIGHT.\n 05 CONTROL E.\n  10 LINE 5 COL 1 VALUE \"group-dark\" FOREGROUND-COLOR 10 LOWLIGHT.";
    fs::write(folder.join("m.cbl"), with_items(items, "DISPLAY S")).unwrap();
    // Also for a source of another dialect with the rules of Micro Focus.
    let sources = [&["--dialect", "MF"][..], &["--dialect", "ACU", "--rules", "MF"], &["--dialect", "RM", "--rules", "MF"], &["--dialect", "GC", "--rules", "MF"]];
    let all = sources.iter().flat_map(|s| on_terminal(&folder, &[s, &["--format", "FREE", "m.cbl"][..]].concat()));
    for (way, text) in all {
        let (bright, dark) = ("\x1b[38;5;10m\x1b[48;5;0m", "\x1b[38;5;2m\x1b[48;5;0m");
        for look in [format!("{bright}bright"), format!("{dark}dark"), format!("{bright}group-bright"), format!("{dark}group-dark")] {
            assert!(text.contains(&look), "{way}: {look:?} in {text:?}");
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

/// What a way made of a program and what that did: `is_made` tells whether there is something which runs, `told` has first what was told when it was made.
struct Way {
    name: &'static str,
    is_made: bool,
    status: Option<i32>,
    out: String,
    told: String,
    /// What the program wrote to `new.dat`.
    new_file: Option<Vec<u8>>,
}

/// `run`, `compile` with its program, and `java` with its classes for `M.cbl` in free format and the files beside it, of which `in.toml`
/// is the description of the input.
fn in_each_way(name: &str, files: &[(&str, &str)], options: &[&str]) -> Vec<Way> {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("j")).unwrap();
    files.iter().for_each(|(file, text)| fs::write(folder.join(file), text).unwrap());
    let cobaltite = |way: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(way[0]).args(["--format", "FREE"]).args(options).arg("M.cbl").args(&way[1..]).current_dir(&folder).stdin(Stdio::null()).output().unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).replace('\r', "");
    let of = |name, made: Option<&Output>, ran: Option<&Output>| {
        let last = ran.or(made).unwrap();
        let told = [made, ran].into_iter().flatten().map(|o| text(&o.stderr)).collect();
        let new_file = fs::read(folder.join("new.dat")).ok();
        let _ = fs::remove_file(folder.join("new.dat"));
        Way { name, new_file, is_made: made.is_none_or(|m| m.status.success()), status: last.status.code(), out: text(&last.stdout), told }
    };
    let input = files.iter().any(|(file, _)| *file == "in.toml").then_some("in.toml");
    let mut all = vec![of("run", None, Some(&cobaltite(&[&["run"][..], &input.map_or(vec![], |i| vec!["--input", i])].concat())))];
    match native::options() {
        Ok(native) => {
            let made = cobaltite(&[&["compile", "-o", "program"], &native.iter().map(|o| &**o).collect::<Vec<_>>()[..]].concat());
            let ran = made.status.success().then(|| Command::new(folder.join("program")).envs(input.map(|i| ("COBALTITE_INPUT", i))).current_dir(&folder).stdin(Stdio::null()).output().unwrap());
            all.push(of("compiled", Some(&made), ran.as_ref()));
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    let made = cobaltite(&["java", "-o", "j"]);
    let ran = made.status.success().then(|| {
        let files: Vec<PathBuf> = fs::read_dir(folder.join("j")).unwrap().map(|e| e.unwrap().path()).collect();
        let classes = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "j"]).args(&files).current_dir(&folder).output().unwrap();
        assert!(classes.status.success(), "{}", shown(&classes));
        Command::new("java").args(["-XX:-UsePerfData", "-cp", "j", "M"]).envs(input.map(|i| ("COBALTITE_INPUT", i))).current_dir(&folder).stdin(Stdio::null()).output().unwrap()
    });
    assert!(made.status.success() || fs::read_dir(folder.join("j")).unwrap().next().is_none(), "{name}: java wrote something");
    all.push(of("java", Some(&made), ran.as_ref()));
    fs::remove_dir_all(&folder).unwrap();
    all
}

/// The diagnostics of `check --json` for the same.
fn checked(name: &str, files: &[(&str, &str)], options: &[&str]) -> Vec<serde_json::Value> {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-check-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    files.iter().for_each(|(file, text)| fs::write(folder.join(file), text).unwrap());
    let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["check", "--json", "--format", "FREE"]).args(options).arg("M.cbl").current_dir(&folder).output().unwrap();
    fs::remove_dir_all(&folder).unwrap();
    let all: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
    all["diagnostics"].as_array().unwrap().clone()
}

fn files_of(case: &Case) -> Vec<(&str, &str)> {
    [("M.cbl", case.source.as_str())].into_iter().chain(case.files.iter().map(|(n, t)| (n.as_str(), t.as_str()))).collect()
}

const WITH_COPYBOOKS: [&str; 5] = ["--dialect", "MF", "--preprocess", "--rules", "unix.toml"];

/// REPORT-183: a name in an item which is no program, asked for by a statement of a copybook which is copied twice: one warning at the end of the run,
/// for both (HRLHLHCLANU045F012; ours: told as what is reached in a run, PGA-103).
#[test]
fn one_warning_for_a_name_in_a_copybook_copied_twice_hrlhlhclanu045f012() {
    let case = cases("report_copy_cases").into_iter().find(|c| c.id == "REPORT-183").unwrap();
    for way in in_each_way("copied-twice", &files_of(&case), &WITH_COPYBOOKS) {
        let warnings: Vec<&str> = way.told.lines().filter(|l| l.contains("warning: ADDRESS OF PROGRAM")).collect();
        assert!(way.status == Some(0) && warnings.len() == 1 && warnings[0].contains("NOWHERE") && warnings[0].contains("(reached 2 times)"), "{}: {}", way.name, way.told);
    }
}

/// REPORT-180 to 184: `check` has no word of the items which these share with the report: V, D1 and Q (HRLHLHRWRI0Q, HRLHLHCLANU005), the name of the
/// program in N (HRLHLHCLANU045F012), and what JSON GENERATE uses.
#[test]
fn check_of_reports_beside_other_items_in_copybooks_hrlhlhrwri0q() {
    let all = cases("report_copy_cases");
    for (id, names) in [("REPORT-180", &["V", "D1", "Q"][..]), ("REPORT-181", &["V", "D1", "Q"]), ("REPORT-182", &["N", "A"]), ("REPORT-183", &["N", "A"]), ("REPORT-184", &["T", "N", "G", "A", "D1", "JSON", "GENERATE"])] {
        let case = all.iter().find(|c| c.id == id).unwrap();
        let found = checked(id, &files_of(case), &WITH_COPYBOOKS);
        let of_names = |d: &&serde_json::Value| d["text"].as_str().unwrap().split(|c: char| !c.is_ascii_alphanumeric() && c != '-').any(|w| names.iter().any(|n| w.eq_ignore_ascii_case(n) && (w.len() > 1 || w == *n)) && w != "a");
        let told: Vec<_> = found.iter().filter(of_names).collect();
        assert!(told.is_empty(), "{id}: {told:?}");
    }
}

/// PGA-130, 131: K is only read as the name of a program (HRLHLHCLANU045F012), so nothing is told of its CONSTANT (bfc1742953038379), nor of an address
/// which is set (UDT073).
#[test]
fn nothing_of_constant_for_the_address_of_a_program_hrlhlhclanu045f012() {
    for case in cases("program_address_cases").iter().filter(|c| ["PGA-130", "PGA-131"].contains(&c.id.as_str())) {
        let mut all: Vec<String> = in_each_way(&format!("address-constant-{}", case.id), &files_of(case), &["--dialect", "MF"]).into_iter().map(|w| w.told).collect();
        all.extend(checked(&case.id, &files_of(case), &["--dialect", "MF"]).iter().map(|d| d["text"].to_string()));
        assert!(all.iter().all(|t| !t.contains("CONSTANT") && !t.contains("UDT073") && !t.contains("the address of K")), "{}: {all:?}", case.id);
    }
}

/// JNU-126: rules with neither `external-record-names` (HRLHLHCLANU005) nor `json-all-suppressed` (GUID-EA039140), as in a rule file of a user from before
/// both. A program which needs both is refused in each way before it runs or anything is written, with both messages, each once and at its place; one
/// which needs one of them has only that; `check --for` tells the same. With the two lines of the guide it runs.
#[test]
fn a_rule_file_without_two_rules_hrlhlhclanu005_guid_ea039140() {
    let calls = [include_str!("../../../docs/using/calls.md"), include_str!("../../../docs/zh/using/calls.md"), include_str!("../../../docs/ja/using/calls.md")];
    let json = [include_str!("../../../docs/using/json-null.md"), include_str!("../../../docs/zh/using/json-null.md"), include_str!("../../../docs/ja/using/json-null.md")];
    let needed = ["there is no rule for run.external-record-names", "there is no rule for run.json-all-suppressed"];
    let with = |line: &str| format!("format = 1\nname = 'with'\n{line}");
    let (of_names, of_json) = (with(&block_of(calls, "toml", "external-record-names")), with(&block_of(json, "toml", "json-all-suppressed")));
    let without = "format = 1\nname = 'without'\nextends = ['MF']\n[run]\nexternal-record-names = 'unknown'\njson-all-suppressed = 'unknown'\n";
    let source = |clause: &str, suppress: &str| with_items(&format!("01 G {clause}.\n   05 B PIC X.\n01 H.\n   05 A PIC X VALUE \"a\".\n01 T PIC X(40).\n01 N PIC 99."), &format!("MOVE \"b\" TO B\nJSON GENERATE T FROM H COUNT IN N {suppress}\nDISPLAY T(1:N)"));
    let (literal, name) = ("EXTERNAL AS \"rec\"", "EXTERNAL");
    let mut wrong = Vec::new();
    // Whether the lines of the guide are given, how often each message is there, and what is shown.
    for (n, (clause, suppress, has_lines, times, shows)) in [
        (literal, "SUPPRESS A", false, [1, 1], ""),
        (literal, "", false, [1, 0], ""),
        (name, "SUPPRESS A", false, [0, 1], ""),
        (name, "", false, [0, 0], "{\"H\":{\"A\":\"a\"}}\n"),
        (literal, "SUPPRESS A", true, [0, 0], "{\"H\":{}}\n"),
    ].into_iter().enumerate() {
        let text = source(clause, suppress);
        let files = [("M.cbl", text.as_str()), ("without.toml", without), ("names.toml", &of_names), ("json.toml", &of_json)];
        let more: &[&str] = if has_lines { &["--rules", "names.toml", "--rules", "json.toml"] } else { &[] };
        let options = [&["--dialect", "MF", "--rules", "without.toml"], more].concat();
        let (at_literal, at_json) = (1 + text.lines().position(|l| l.starts_with("01 G ")).unwrap(), 1 + text.lines().position(|l| l.starts_with("JSON ")).unwrap());
        let is_refused = times != [0, 0];
        for way in in_each_way(&format!("two-rules-{n}"), &files, &options) {
            let found = needed.map(|m| way.told.matches(m).count());
            let places = [at_literal, at_json].iter().zip(needed).zip(times).all(|((line, m), times)| times == 0 || way.told.lines().any(|l| l.contains(m) && l.contains(&format!("M.cbl:{line}:"))));
            if found != times || !places || way.out != shows || (way.status == Some(0)) == is_refused || is_refused && way.name != "run" && way.is_made {
                wrong.push(format!("{n} {}: {:?} {}{}", way.name, way.status, way.out, way.told));
            }
        }
        let found = checked(&format!("two-rules-{n}"), &files, &[&["--for", "run,compile,java"], &options[..]].concat());
        let of_check = needed.map(|m| found.iter().any(|d| d["text"].as_str().unwrap().contains(m)));
        if of_check != times.map(|t| t > 0) {
            wrong.push(format!("{n} check: {found:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// CALLS-1440: a program links to itself, and the COMMAREA comes from a copybook in the block (docs/using/input/procobol-options.md, "The same holds in
/// EXEC CICS"). Each LINK gets new storage (docs/execution/cics.md), so W of the second run is not the COMMAREA, which is W of the first one.
#[test]
fn a_link_to_itself_has_new_storage() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(8) VALUE \"ABCDEFGH\".\nLINKAGE SECTION.\n01 DFHCOMMAREA PIC X(8).\nPROCEDURE DIVISION.\n\
        IF EIBCALEN = 0\nMOVE \"12345678\" TO W\nEXEC CICS LINK PROGRAM(\"M\")\nCOPY CA.\nEND-EXEC\nDISPLAY \"[\" W \"]\"\nELSE\nDISPLAY \"<\" W \">\"\nMOVE DFHCOMMAREA(3:6) TO W(1:6)\nDISPLAY \"<\" W \">\"\nEND-IF\nEXEC CICS RETURN END-EXEC.\n";
    let files = [("M.cbl", source), ("CA.cpy", "COMMAREA(W)\n"), ("in.toml", "format = 1\n[cics]\n")];
    for dialect in ["MF", "IBM"] {
        for way in in_each_way(&format!("link-to-itself-{dialect}"), &files, &["--dialect", dialect, "--preprocess"]) {
            let refused = match way.name {
                "run" => {
                    assert_eq!((way.status, way.out.as_str()), (Some(0), "<ABCDEFGH>\n<345678GH>\n[12345678]\n"), "{dialect}: {}", way.told);
                    continue;
                }
                "compiled" => "not supported when compiling: M is used in a program which LINK started, while its storage has the COMMAREA of a link level",
                _ => "not supported in Java: EXEC CICS",
            };
            assert!(way.status != Some(0) && way.told.contains(refused) && !way.told.contains("URR061"), "{dialect} {}: {:?} {}{}", way.name, way.status, way.out, way.told);
        }
    }
}

/// A program M which calls the recursive program AGAIN with the item F, whose first run has the statements `first` and whose second one `second`.
/// AGAIN has a LOCAL-STORAGE item, as Micro Focus refuses its second call else.
fn again(items: &str, length: usize, first: &str, second: &str, behind: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 F PIC X({length}).\nPROCEDURE DIVISION.\nCALL \"AGAIN\" USING F\nGOBACK.\nEND PROGRAM M.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. AGAIN RECURSIVE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}01 D PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 LO PIC X.\nLINKAGE SECTION.\n01 GIVEN PIC X({length}).\n\
         PROCEDURE DIVISION USING GIVEN.\nADD 1 TO D\nIF D = 1\n{first}ELSE\n{second}END-IF\nGOBACK.\n{behind}END PROGRAM AGAIN.\n"
    )
}

/// CALLS-1441 (HRLHLHPDF40F; HRLHLHDPF60RU031; Enterprise COBOL 6.4 Language Reference, SC27-8713-03, p. 206 and PDF p. 487): the item behind a table with
/// DEPENDING ON moves with ODOSLIDE and for IBM, so that it shares bytes with a part of the parameter only while there is one occurrence.
#[test]
fn a_shared_item_which_moves_hrlhlhpdf40f_hrlhlhdpf60ru031() {
    let items = "01 KEPT.\n05 N PIC 9.\n05 T PIC X OCCURS 1 TO 8 DEPENDING ON N.\n05 TAIL PIC X(3).\n";
    let (first, second) = ("MOVE \"8abcdefghXYZ\" TO KEPT\nCALL \"AGAIN\" USING KEPT\nDISPLAY KEPT\nMOVE 0 TO D\n", "MOVE GIVEN(4:3) TO TAIL\nDISPLAY \"[\" GIVEN \"]\"\nMOVE 1 TO N\nMOVE GIVEN(4:3) TO TAIL\nDISPLAY \"[\" GIVEN \"]\"\n");
    let source = again(items, 12, first, second, "");
    let slides = format!("$SET ODOSLIDE\n{source}");
    for (name, source, dialect, moves) in [("odoslide", &slides, "MF", true), ("ibm", &source, "IBM", true), ("mf", &source, "MF", false)] {
        let files = [("M.cbl", source.as_str())];
        for way in in_each_way(&format!("shared-moves-{name}"), &files, &["--dialect", dialect]) {
            let holds = match (moves, way.name) {
                (true, "java") => !way.is_made && way.told.contains("not supported in Java: TAIL, as its place or length depends on an OCCURS DEPENDING ON which is not at the end"),
                (true, _) => way.status != Some(0) && way.out == "[8abcdefghcde]\n" && way.told.contains("MOVE with GIVEN and TAIL, which share storage") && way.told.contains("URR061"),
                (false, _) => way.status == Some(0) && way.out == "[8abcdefghcde]\n[1abcdefghcde]\n1abcdefghcde\n",
            };
            assert!(holds, "{name} {}: {:?}\n{}{}", way.name, way.status, way.out, way.told);
        }
        // What only the run knows is no error of the check.
        let found = checked(&format!("shared-moves-{name}"), &files, &["--dialect", dialect]);
        assert!(found.iter().all(|d| d["severity"] != "error"), "{name}: {found:?}");
    }
}

/// CALLS-1442 (HRLHLHDPF60RU031, HRLHLHPDF804, HRLHLHPDF902): the MOVE of docs/using/overlapping-operands.md comes from a copybook, and the program is called
/// again by a literal, by an item, by its ENTRY, and with the group around the item. Java does not do the second and the third one yet.
#[test]
fn a_shared_item_in_a_copybook_after_each_call_hrlhlhdpf60ru031_hrlhlhpdf804_hrlhlhpdf902() {
    let kept = "01 KEPT PIC X(8) VALUE \"ABCDEFGH\".\n01 N PIC X(8) VALUE \"AGAIN\".\n";
    let group = "01 G.\n05 KEPT PIC X(8) VALUE \"ABCDEFGH\".\n05 REST PIC X(4).\n";
    let shift = "COPY SHIFT REPLACING ==:F:== BY ==GIVEN==.\n";
    let entry = format!("ENTRY \"AG2\" USING GIVEN.\n{shift}GOBACK.\n");
    let message = "MOVE with GIVEN and KEPT, which share storage, as the manual calls the result undefined";
    for (name, items, call, behind) in [("literal", kept, "\"AGAIN\" USING KEPT", ""), ("item", kept, "N USING KEPT", ""), ("entry", kept, "\"AG2\" USING KEPT", &entry), ("group", group, "\"AGAIN\" USING G", "")] {
        let source = again(items, 8, &format!("CALL {call}\nDISPLAY KEPT\n"), shift, behind);
        let files = [("M.cbl", source.as_str()), ("SHIFT.cpy", "MOVE :F:(3:6) TO KEPT(1:6)\n")];
        for level in [None, Some("URR061=unguaranteed")] {
            let options = [&["--dialect", "MF", "--preprocess"][..], &level.map_or(vec![], |l| vec!["--unspecified", l])].concat();
            for way in in_each_way(&format!("shared-copied-{name}-{}", level.is_some()), &files, &options) {
                let holds = match (way.name, name) {
                    ("java", "item") => way.is_made && way.status != Some(0) && way.told.contains("AGAIN cannot be called here"),
                    ("java", "entry") => !way.is_made,
                    _ if level.is_some() => way.status == Some(0) && way.out == "CDEFGHGH\n" && way.told.contains("URR061"),
                    _ => way.status != Some(0) && way.out.is_empty() && way.told.lines().any(|l| l.contains(message) && l.contains("SHIFT.cpy:1:")),
                };
                assert!(holds, "{name} {level:?} {}: {:?}\n{}{}", way.name, way.status, way.out, way.told);
            }
        }
    }
}

/// CALLS-1443 (Pro*COBOL Programmer's Guide 10.2, 8-13; HRLHLHDPF60RU031): WHENEVER ... DO CALL gives KEPT away, whose entry is in a copybook, in each way;
/// a parameter of DO CALL is no host variable, so nothing is told of the copybook.
#[test]
fn storage_of_a_copybook_given_by_do_call_8_13_hrlhlhdpf60ru031() {
    let first = "EXEC SQL WHENEVER SQLERROR DO CALL \"AGAIN\" USING KEPT\nEND-EXEC\nEXEC SQL COMMIT END-EXEC\nEXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC\nDISPLAY KEPT\n";
    let source = again("EXEC SQL INCLUDE SQLCA END-EXEC.\nCOPY KEPT.\n", 8, first, "MOVE GIVEN(3:6) TO KEPT(1:6)\n", "");
    // Pro*COBOL has no free format (GUID-B054DAC4): the headers and the entries of level 01 begin in area A, the rest in area B.
    let is_in_area_a = |l: &str| l.starts_with("01 ") || l.starts_with("END PROGRAM") || l.starts_with("PROGRAM-ID") || l.contains(" DIVISION") || l.contains(" SECTION");
    let source: String = source.lines().map(|l| format!("{}{l}\n", " ".repeat(if is_in_area_a(l) { 7 } else { 11 }))).collect();
    let files = [("M.cbl", source.as_str()), ("KEPT.cpy", "       01 KEPT PIC X(8) VALUE \"ABCDEFGH\".\n"), ("in.toml", "format = 1\n[[sql]]\nstatement = \"COMMIT\"\nsqlcode = -1\n")];
    for level in [None, Some("URR061=unguaranteed")] {
        let options = [&["--format", "FIXED", "--dialect", "MF", "--sql", "oracle", "--preprocess"][..], &level.map_or(vec![], |l| vec!["--unspecified", l])].concat();
        for way in in_each_way(&format!("do-call-copied-{}", level.is_some()), &files, &options) {
            let holds = match level {
                None => way.status != Some(0) && way.out.is_empty() && way.told.contains("MOVE with GIVEN and KEPT, which share storage") && way.told.contains("URR061"),
                Some(_) => way.status == Some(0) && way.out == "CDEFGHGH\n" && way.told.contains("URR061"),
            };
            assert!(holds && !way.told.contains("does not read"), "{level:?} {}: {:?}\n{}{}", way.name, way.status, way.out, way.told);
        }
        let found = checked(&format!("do-call-copied-{}", level.is_some()), &files, &options);
        assert!(found.iter().all(|d| !d.to_string().contains("KEPT.cpy") && !d.to_string().contains("does not read")), "{found:?}");
    }
}

/// CALLS-1444 (ours: docs/using/input/README.md, a use of bytes which the description does not tell stops the run; CALLS-1225): `ADD TN(2) TO U`, TN(2) is
/// not told and U was not given. The operand comes first; compiled programs refuse such a description.
#[test]
fn bytes_not_told_before_a_missing_parameter() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nLINKAGE SECTION.\n01 T.\n05 TN PIC 9 OCCURS 3.\n01 U PIC 9.\nPROCEDURE DIVISION USING T U.\nADD TN(2) TO U\nDISPLAY \"after\"\nGOBACK.\n";
    let input = "format = 1\n[[parameters]]\nname = 'T'\nrest = 'unknown'\n[parameters.values]\n'TN(1)' = 1\n";
    for dialect in ["MF", "IBM"] {
        for way in in_each_way(&format!("not-told-before-missing-{dialect}"), &[("M.cbl", source), ("in.toml", input)], &["--dialect", dialect]) {
            let words = match way.name {
                "compiled" => "not supported in compiled programs: `rest = \"unknown\"` for the parameter T",
                _ => "TN is used, but what is in it is not known",
            };
            assert!(way.status != Some(0) && way.out.is_empty() && way.told.contains(words), "{dialect} {}: {:?}\n{}{}", way.name, way.status, way.out, way.told);
        }
    }
}

/// Items of a group with a number of bytes, `BINARY (4)` and the like (HRLHLHPDF40Q; RM/COBOL Language Reference 12, p. 141;
/// HRLHLHDRMF01U909): the programs of `usage_bytes_cases.txt`.
#[test]
fn usage_bytes_cases() {
    each_in_every_way("usage_bytes_cases");
}

/// UBY-008, DIALECT"RM" (HRLHLHDRMF01U909): `layout`, `check` and the graph have 2 bytes for the item with a USAGE of its own, and with
/// IBMCOMP behind the dialect still, where C gets the 4 of the next word (HRLHLHPDF40Q). The program does not run, as every one with the dialect.
#[test]
fn dialect_rm_and_the_number_of_a_group_hrlhlhdrmf01u909() {
    for (directives, lengths) in [("DIALECT\"RM\"", [9, 4, 2, 3]), ("DIALECT\"RM\" IBMCOMP", [10, 4, 2, 4])] {
        let mut case = cases("usage_bytes_cases").into_iter().find(|c| c.id == "UBY-001").unwrap();
        case.options.clear();
        case.source = format!("$SET {directives}\n{}", case.source);
        let wanted: Vec<(&str, u64)> = ["G", "A", "B", "C"].into_iter().zip(lengths).collect();
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dialect-rm-group-{}-{}", lengths[0], std::process::id()));
        fs::create_dir_all(folder.join("w")).unwrap();
        case.write(&folder);
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("layout").args(case.arguments()).current_dir(folder.join("w")).output().unwrap();
        let text = String::from_utf8_lossy(&o.stdout).to_string();
        for (name, length) in &wanted {
            // offset, length, level, name
            let has = |line: &str| line.split_whitespace().collect::<Vec<_>>().get(1..4).is_some_and(|w| w[0] == length.to_string() && w[2] == *name);
            assert!(text.lines().any(has), "{directives} {name} {length}: {}", shown(&o));
        }
        let items: String = wanted.iter().map(|(name, length)| format!("{name}={length} ")).collect();
        let nodes = graph(&case, &folder.join("g")).unwrap();
        let (mark, other) = graph_items::mark(&nodes, &graph_items::items(items.trim()));
        assert_eq!(mark, "yes", "{directives}: {other}");
        fs::remove_dir_all(&folder).unwrap();
        let found = checked("dialect-rm-group", &files_of(&case), &["--dialect", "MF"]);
        assert!(found.is_empty(), "{directives}: {found:?}");
        for way in in_each_way("dialect-rm-group", &files_of(&case), &["--dialect", "MF"]) {
            assert!(way.status == Some(1) && way.out.is_empty() && way.told.contains("not supported: running a program with DIALECT\"RM\""), "{directives} {}: {}", way.name, way.told);
        }
    }
}

/// UBY-010: `storage.binary.group-bytes` in a rule file with the other rules of Micro Focus. B PIC 9(2) BINARY has 1 byte in its table of bytes
/// (HRLHLHCLANU935), or the 4 of the group (HRLHLHPDF40Q). Another word is refused, with the two which it can be.
#[test]
fn a_rule_file_with_group_bytes_hrlhlhpdf40q() {
    let case = cases("usage_bytes_cases").into_iter().find(|c| c.id == "UBY-018").unwrap();
    for (word, wanted) in [("items-without-usage", Some("G 0008\nB 0001\n")), ("binary-items", Some("G 0011\nB 0004\n")), ("all-items", None)] {
        let rules = format!("format = 1\nname = 'own'\nextends = ['MF']\n[storage.binary]\ngroup-bytes = '{word}'\n");
        for way in in_each_way(&format!("group-bytes-{word}"), &[("M.cbl", &case.source), ("own.toml", &rules)], &["--dialect", "MF", "--rules", "own.toml"]) {
            match wanted {
                Some(out) => assert!(way.status == Some(0) && way.out == out, "{word} {}: {}{}", way.name, way.out, way.told),
                None => assert!(way.status != Some(0) && way.out.is_empty() && ["storage.binary.group-bytes", "\"binary-items\", \"items-without-usage\""].iter().all(|w| way.told.contains(w)), "{word} {}: {}", way.name, way.told),
            }
        }
    }
}

/// UBY-037 and UBY-038, docs/using/other-results.md: a rule file which has the number of bytes and not `group-bytes`, and one which says 'unknown'.
/// The item with a USAGE has no known length, and the message names the rule; one without a USAGE or with a number of its own has. The line of
/// the page gives the length of before (HRLHLHPDF40Q).
#[test]
fn a_rule_file_without_group_bytes_hrlhlhpdf40q() {
    let pages = [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")];
    let line = block_of(pages, "toml", "group-bytes");
    assert!(pages.iter().all(|p| p.contains("(storage.binary.group-bytes)`")));
    let own = "format = 1\nname = 'own'\nsyntax = 'MF'\nextends = ['GC-run']\n[storage.binary]\nsigned = { 4 = 2, 9 = 4, 18 = 8 }\nunsigned = { 4 = 2, 9 = 4, 18 = 8 }\ngiven-bytes = true\n";
    let unknown = "format = 1\nname = 'own'\nextends = ['MF']\n[storage.binary]\ngroup-bytes = 'unknown'\n";
    let with_line = format!("format = 1\nname = 'more'\n{line}");
    let told = "the length of B is not known: the rules of own do not tell whether the number of bytes of its group is for an item with a USAGE clause too (storage.binary.group-bytes)";
    let shown = |items: &str| with_items(&format!("{items}\n01 L PIC 9(4)."), "MOVE LENGTH OF G TO L DISPLAY L");
    // B in the group, and an item without a USAGE in a group B with one and no number.
    let untold = ["01 G BINARY (4).\n   05 A PIC 9(2).\n   05 B PIC 9(2) BINARY.", "01 G BINARY (4).\n   05 H BINARY.\n      10 B PIC 9(2)."];
    let known = [("01 G BINARY (4).\n   05 A PIC 9(2).\n   05 B PIC 9(2) BINARY (3).", "0007\n"), ("01 G BINARY.\n   05 B PIC 9(4) BINARY.", "0002\n")];
    for (name, rules) in [("without", own), ("unknown", unknown)] {
        let files = |source: &'_ str| [("M.cbl", source.to_string()), ("own.toml", rules.to_string()), ("more.toml", with_line.clone())];
        for (at, items) in untold.iter().enumerate() {
            let files = files(&shown(items));
            let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
            let options = ["--dialect", "MF", "--rules", "own.toml"];
            for way in in_each_way(&format!("group-bytes-{name}-{at}"), &files, &options) {
                assert!(way.status == Some(1) && way.out.is_empty() && way.told.contains(told), "{name} {}: {}{}", way.name, way.out, way.told);
            }
            let found = checked(&format!("group-bytes-{name}-{at}"), &files, &options);
            assert!(found.iter().any(|d| d["text"].as_str().is_some_and(|t| t.contains(told))), "{name}: {found:?}");
        }
        for (items, out) in known {
            let files = files(&shown(items));
            let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
            for way in in_each_way(&format!("group-bytes-{name}-known"), &files, &["--dialect", "MF", "--rules", "own.toml"]) {
                assert!(way.status == Some(0) && way.out == out, "{name} {items} {}: {}{}", way.name, way.out, way.told);
            }
        }
        let files = files(&shown(untold[0]));
        let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        for way in in_each_way(&format!("group-bytes-{name}-remedy"), &files, &["--dialect", "MF", "--rules", "own.toml", "--rules", "more.toml"]) {
            assert!(way.status == Some(0) && way.out == "0008\n", "{name} {}: {}{}", way.name, way.out, way.told);
        }
    }
}

/// UBY-014, docs/using/other-results.md (RM/COBOL Language Reference 12, p. 141; HRLHLHDRMF01U909): a file with records of 11 bytes, as an
/// earlier Cobaltite wrote them, is converted by the program of the page, and is read wrongly with the description as it is, and rightly with
/// the number at the item. With the rules of Micro Focus and the storage of RM/COBOL, and with RM/COBOL and the rules for files of GnuCOBOL and
/// of Micro Focus, for which Java has no signs.
#[test]
fn guide_on_the_number_of_a_group_lrm_p141_hrlhlhdrmf01u909() {
    const OLD: &str = "\0\0\0\x01\0\0\0\x02\0\0\x03\0\0\0\x0b\0\0\0\x0c\0\0\x0d";
    const NEW: &[u8] = b"\0\0\0\x01\0\x02\0\0\x03\0\0\0\x0b\0\x0c\0\0\x0d";
    let pages = [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")];
    let (group, conversion) = (block_from(pages, "cobol", "01 G BINARY (4)."), block_of(pages, "cobol", "SELECT OLD-FILE ASSIGN TO \"old.dat\" ORGANIZATION SEQUENTIAL"));
    assert!(conversion.contains(&group));
    // The group of the page, and with the number at B, for who wants the bytes of before.
    let keeps = group.replace("05 B PIC 9(2) BINARY.", "05 B PIC 9(2) BINARY (4).");
    for (group, out) in [(&group, "0009\n"), (&keeps, "0011\n")] {
        let source = with_items(&format!("{group}01 L PIC 9(4)."), "MOVE LENGTH OF G TO L DISPLAY L");
        for way in in_each_way("group-of-the-page", &[("M.cbl", &source)], &["--dialect", "RM"]).iter().filter(|w| w.name != "java") {
            assert!(way.status == Some(0) && way.out == out, "{}: {}{}", way.name, way.out, way.told);
        }
    }
    let reads = |group: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"old.dat\" ORGANIZATION SEQUENTIAL.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F.\n{group}WORKING-STORAGE SECTION.\n01 AT-END PIC X VALUE \"N\".\n01 E PIC 9(4).\nPROCEDURE DIVISION.\nMAIN-1.\n    OPEN INPUT F\n\
             \x20   PERFORM UNTIL AT-END = \"Y\"\n        READ F\n            AT END MOVE \"Y\" TO AT-END\n\
             \x20           NOT AT END MOVE A TO E DISPLAY E MOVE B TO E DISPLAY E MOVE C TO E DISPLAY E\n        END-READ\n    END-PERFORM\n    CLOSE F\n    STOP RUN.\n"
        )
    };
    const RIGHT: &str = "0001\n0002\n0003\n0011\n0012\n0013\n";
    const WRONG: &str = "0001\n0000\n0512\n6608\n0011\n0000\n";
    let of_page = block_of(pages, "toml", "MF-run");
    for (at, (dialect, file)) in [("MF", "dialect-rm-storage-mf.toml"), ("RM", "comp-rm.toml"), ("RM", "own.toml")].into_iter().enumerate() {
        let rules = if file == "own.toml" { file.to_string() } else { format!("{RULES}/{file}") };
        let options = ["--dialect", dialect, "--rules", &rules];
        let ways = |source: &str, old: &str| {
            let mut all = in_each_way(&format!("group-file-{at}"), &[("M.cbl", source), ("old.dat", old), ("own.toml", &of_page)], &options);
            if dialect == "RM" {
                let java = all.pop().unwrap();
                assert!(!java.is_made && java.told.contains("not supported in Java: signs in digits other than those of SIGN\"ASCII\""), "{}", java.told);
            }
            all
        };
        for way in ways(&conversion, OLD) {
            assert!(way.status == Some(0) && way.new_file.as_deref() == Some(NEW), "{dialect} {}: {:?}\n{}", way.name, way.new_file, way.told);
        }
        for way in ways(&reads(&group), std::str::from_utf8(NEW).unwrap()).into_iter().chain(ways(&reads(&keeps), OLD)) {
            assert!(way.status == Some(0) && way.out == RIGHT, "{dialect} {}: {}{}", way.name, way.out, way.told);
        }
        for way in ways(&reads(&group), OLD) {
            // The rest of the file is no whole record: with RM one more is read, without a status. With the rules for files of RM the
            // rest of the record area keeps what the record before left there (11 and 0); with those of Micro Focus it is spaces.
            let (status, out) = match (dialect, file) {
                ("MF", _) => (Some(RUN_TIME_ERROR), WRONG.to_string()),
                (_, "own.toml") => (Some(0), format!("{WRONG}6605\n8224\n5376\n")),
                _ => (Some(0), format!("{WRONG}6605\n0011\n0000\n")),
            };
            assert!(way.status == status && way.out == out, "{}: {} {:?} {}{}", way.name, file, way.status, way.out, way.told);
            if dialect == "MF" {
                assert!(way.told.contains("reading F (old.dat) failed with the status 9/018"), "{}: {}", way.name, way.told);
            }
        }
    }
}

#[test]
fn any_length_cases() {
    each_in_every_way("any_length_cases");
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
        // What is told when the program is made comes first.
        let warnings = |way: usize, all: &[&Output]| {
            if file != "program_address_cases" || case.marks[way] != "yes" {
                return None;
            }
            let errors: String = all.iter().map(|o| String::from_utf8_lossy(&o.stderr).to_string()).collect();
            let found: Vec<String> = errors.lines().filter_map(|l| l.split_once("warning: ")).map(|(_, text)| text.to_string()).filter(|t| t.starts_with("ADDRESS OF PROGRAM") || t.starts_with("SET ... TO ENTRY")).collect();
            let is_told = found.len() == case.warned.len() && found.iter().zip(&case.warned).all(|(is, wanted)| is.starts_with(wanted.as_str()));
            (!is_told).then(|| format!("{} has the warnings {found:#?}, and the case {:#?}", WAYS[way], case.warned))
        };
        let mut other_warnings = Vec::new();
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
        let ran = cobaltite("run", case, &run).args(case.input().iter().flat_map(|i| ["--input", i])).output().unwrap();
        other_warnings.extend(warnings(0, &[&ran]));
        add(0, Did::Ran(ran));
        if let Ok(options) = options {
            let made = cobaltite("compile", case, &compiled).args(options).args(["-o", "program"]).output().unwrap();
            add(1, match made.status.success() {
                false => Did::Refused(made),
                true => {
                    let ran = Command::new(compiled.join("program")).envs(case.input().map(|i| ("COBALTITE_INPUT", i))).current_dir(&compiled).stdin(Stdio::null()).output().unwrap();
                    other_warnings.extend(warnings(1, &[&made, &ran]));
                    Did::Ran(ran)
                }
            });
        }
        let made = cobaltite("java", case, &java).args(["-o", "."]).output().unwrap();
        add(2, match made.status.success() {
            false => Did::Refused(made),
            true => {
                let translated = made;
                let made = javac(&java, Some(&runtime));
                let classes = std::env::join_paths([java.as_path(), runtime.as_path()]).unwrap();
                let start = || Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(&java).stdin(Stdio::null()).output().unwrap();
                Did::Ran(if made.status.success() {
                    let ran = start();
                    other_warnings.extend(warnings(2, &[&translated, &ran]));
                    ran
                } else {
                    made
                })
            }
        });
        let (said, text) = check(case, &run);
        found.push((3, said, text));
        if case.status.is_some() && case.marks[4] != "n/a" {
            let graph = graph(case, &here.join("g"));
            let (mark, other) = match graph {
                Err(said) => ("no", said),
                Ok(nodes) => graph_items::mark(&nodes, &case.items),
            };
            found.push((4, mark, other));
        }
        let mut wrong: Vec<String> =
            found.into_iter().filter(|(way, mark, _)| case.marks[*way] != *mark).map(|(way, mark, text)| format!("{} is {mark}, and {} in the case: {text}", WAYS[way], case.marks[way])).collect();
        wrong.extend(otherwise);
        wrong.extend(other_warnings);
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
    let runner = format!("apps/cobaltite-cli/tests/data_cases.rs::{file}");
    let has_runner = |cell: &str| cell.split("; ").any(|t| t == runner);
    let mut programs = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for case in cases(file) {
        let id = case.id.trim_end_matches(|c: char| c.is_ascii_lowercase()).to_string();
        let row = rows.get(&id).unwrap_or_else(|| panic!("{} has no row", case.id));
        seen.insert(id);
        // In the table `yes` tells that a test runs it that way, also where the result is a known defect.
        let ways = case.marks.clone().map(|m| if m == "wrong" { "yes".to_string() } else { m });
        assert_eq!([&row[4], &row[5], &row[6], &row[10], &row[11]], [&ways[0], &ways[1], &ways[2], &ways[3], &ways[4]], "{}", case.id);
        assert!(case.marks[..3].iter().all(|m| ["yes", "no", "wrong"].contains(&m.as_str())), "{}", case.id);
        assert!((case.marks[4] == "n/a") == case.status.is_none() || case.options.iter().any(|o| o == "--rules"), "{}", case.id);
        assert!(!compares_nothing(&case), "{}: `graph {}` without `--- items` compares nothing", case.id, case.marks[4]);
        assert!(has_runner(&row[7]), "{}: {}", case.id, row[7]);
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
    // A row which only another test holds yet has no program here; one of this file has at least one.
    rows.retain(|id, row| has_runner(&row[7]) && !seen.contains(id));
    assert!(rows.is_empty(), "rows without a program: {:?}", rows.keys());
}

// -- ANY LENGTH: tests of their own (design/mf-any-length.md, Tests) ----------------------------------

fn any_length_case(id: &str) -> Case {
    cases("any_length_cases").into_iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no case {id}"))
}

fn any_length_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("any-length-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn any_length_command(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(dir).stdin(Stdio::null()).output().unwrap()
}

fn any_length_json(o: &Output) -> serde_json::Value {
    serde_json::from_slice(&o.stdout).unwrap_or_else(|_| panic!("not json: {:?} {:?}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
}

/// ANL-022: the programs of ANL-001 in two source files of one run.
#[test]
fn any_length_two_sources() {
    let case = any_length_case("ANL-001");
    let split = case.source[case.source.find("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.").unwrap()..].to_string();
    let m = case.source[..case.source.len() - split.len()].to_string();
    let dir = any_length_dir("022");
    fs::write(dir.join("M.cbl"), &m).unwrap();
    fs::write(dir.join("S.cbl"), &split).unwrap();
    let o = any_length_command(&dir, &["run", "--format", "FREE", "--dialect", "MF", "M.cbl", "S.cbl"]);
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), format!("{}\n", case.out), "{}", String::from_utf8_lossy(&o.stderr));
    let _ = fs::remove_dir_all(&dir);
}

/// ANL-049: ACCEPT from the standard input `xyzuv`, and FROM DATE.
#[test]
fn any_length_accept_input_and_date() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 REC.\n 05 A PIC X(3) VALUE \"ABC\".\n 05 B PIC X(7) VALUE \"1234567\".\nPROCEDURE DIVISION.\nCALL \"S\" USING A\nSTOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(4).\nLINKAGE SECTION.\n01 P PIC X ANY LENGTH.\nPROCEDURE DIVISION USING P.\nACCEPT P DISPLAY \"[\" P \"]\" ACCEPT P FROM DATE DISPLAY P\nGOBACK.\nEND PROGRAM S.\n";
    let dir = any_length_dir("049");
    fs::write(dir.join("M.cbl"), source).unwrap();
    fs::write(dir.join("in.toml"), "format = 1\naccept = ['xyzuv']\nnow = 2024-05-17T10:00:00Z\n").unwrap();
    let o = any_length_command(&dir, &["run", "--format", "FREE", "--dialect", "MF", "--input", "in.toml", "M.cbl"]);
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), "[xyz]\n240\n");
    if let Ok(options) = native::options() {
        let mut args: Vec<String> = ["compile", "--format", "FREE", "--dialect", "MF"].iter().map(|s| s.to_string()).collect();
        args.extend(options.iter().cloned());
        args.extend(["-o", "program", "M.cbl"].iter().map(|s| s.to_string()));
        let made = any_length_command(&dir, &args.iter().map(String::as_str).collect::<Vec<_>>());
        assert!(made.status.success(), "compile: {}", String::from_utf8_lossy(&made.stderr));
        let o = Command::new(dir.join("program")).env("COBALTITE_INPUT", dir.join("in.toml")).current_dir(&dir).stdin(Stdio::null()).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "compiled: {}", String::from_utf8_lossy(&o.stderr));
        assert_eq!(String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), "[xyz]\n240\n");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// ANL-131: plain `check` and `lint` of the programs of ANL-030 to ANL-049 say nothing about P.
#[test]
fn any_length_check_and_lint_silent() {
    let dir = any_length_dir("131");
    let mut all: Vec<(String, String)> = cases("any_length_cases").into_iter().filter(|c| {
        let n: u32 = c.id[4..].parse().unwrap_or(0);
        (30..=49).contains(&n)
    }).map(|c| (c.id, c.source)).collect();
    all.sort();
    let source_049 = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 REC.\n 05 A PIC X(3) VALUE \"ABC\".\n 05 B PIC X(7) VALUE \"1234567\".\nPROCEDURE DIVISION.\nCALL \"S\" USING A\nSTOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(4).\nLINKAGE SECTION.\n01 P PIC X ANY LENGTH.\nPROCEDURE DIVISION USING P.\nACCEPT P DISPLAY \"[\" P \"]\" ACCEPT P FROM DATE DISPLAY P\nGOBACK.\nEND PROGRAM S.\n";
    all.push(("ANL-049".into(), source_049.into()));
    let mentions_p = |text: &str| {
        text.contains("ANY LENGTH") || text.contains("cut to 1 character")
            || text.split(|c: char| !c.is_alphanumeric() && c != '-').any(|w| w == "P")
    };
    for (id, source) in all {
        fs::write(dir.join("M.cbl"), &source).unwrap();
        for cmd in ["check", "lint"] {
            let o = any_length_command(&dir, &[cmd, "--json", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
            let json = any_length_json(&o);
            for d in json["diagnostics"].as_array().unwrap() {
                let text = d["text"].as_str().unwrap_or_default();
                assert!(!mentions_p(text), "{id} {cmd}: {d}");
            }
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

/// ANL-133: `check --for run,compile` says nothing about P; `--for java` says it once at P.
#[test]
fn any_length_check_for() {
    let case = any_length_case("ANL-001");
    let dir = any_length_dir("133");
    fs::write(dir.join("M.cbl"), &case.source).unwrap();
    let message = "not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it";
    let o = any_length_command(&dir, &["check", "--json", "--for", "run,compile", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
    let json = any_length_json(&o);
    assert_eq!(json["for"]["run"]["refused"], 0, "{json}");
    assert_eq!(json["for"]["compile"]["refused"], 0, "{json}");
    let o = any_length_command(&dir, &["check", "--json", "--for", "java", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
    let json = any_length_json(&o);
    let texts: Vec<&str> = json["diagnostics"].as_array().unwrap().iter().filter_map(|d| d["text"].as_str()).collect();
    assert_eq!(texts.iter().filter(|t| **t == message).count(), 1, "{json}");
    let _ = fs::remove_dir_all(&dir);
}

/// ANL-134: GnuCOBOL and IBM refuse ANY LENGTH as today, once.
#[test]
fn any_length_other_dialects() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(3) VALUE \"ABC\".\nPROCEDURE DIVISION.\nCALL \"S\" USING A\nDISPLAY \"AFTER\"\nSTOP RUN.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X ANY LENGTH.\nPROCEDURE DIVISION USING P.\nDISPLAY P\nGOBACK.\nEND PROGRAM S.\n";
    let dir = any_length_dir("134");
    fs::write(dir.join("M.cbl"), source).unwrap();
    let wanted = "not supported: P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet";
    for dialect in ["GC", "IBM"] {
        for command in [&["run"][..], &["compile", "-o", "program"][..], &["java", "-o", "made"][..]] {
            let mut argv = command.to_vec();
            argv.extend(["--format", "FREE", "--dialect", dialect, "M.cbl"]);
            let o = any_length_command(&dir, &argv);
            let err = String::from_utf8_lossy(&o.stderr);
            assert_ne!(o.status.code(), Some(0), "{dialect} {command:?}: {err}");
            assert!(o.stdout.is_empty(), "{dialect} {command:?}: {}", String::from_utf8_lossy(&o.stdout));
            assert_eq!(err.matches(wanted).count(), 1, "{dialect} {command:?}: {err}");
        }
        let o = any_length_command(&dir, &["check", "--json", "--for", "run,compile,java", "--format", "FREE", "--dialect", dialect, "M.cbl"]);
        let json = any_length_json(&o);
        let texts: Vec<String> = json["diagnostics"].as_array().unwrap().iter().filter_map(|d| d["text"].as_str().map(str::to_string)).collect();
        assert_eq!(texts.iter().filter(|t| t.contains(wanted)).count(), 1, "{dialect}: {json}");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// ANL-135: the programs of ANL-031, 033, 038 and 043 take their time and memory as with PIC X(3).
#[test]
fn any_length_time_and_memory() {
    let dir = any_length_dir("135");
    for id in ["ANL-031", "ANL-033", "ANL-038", "ANL-043"] {
        let case = any_length_case(id);
        fs::write(dir.join("M.cbl"), &case.source).unwrap();
        let started = std::time::Instant::now();
        let o = any_length_command(&dir, &["run", "--format", "FREE", "--dialect", "MF", "M.cbl"]);
        assert_eq!(o.status.code(), Some(0), "{id}: {}", String::from_utf8_lossy(&o.stderr));
        assert_eq!(String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"), format!("{}\n", case.out), "{id}");
        assert!(started.elapsed().as_secs() < 30, "{id} took {:?}", started.elapsed());
    }
    let _ = fs::remove_dir_all(&dir);
}

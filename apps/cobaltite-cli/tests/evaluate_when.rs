//! When a statement finds its operands, where it changes itself what one of them depends on: design/evaluate-when.md, cases:
//! design/cases/evaluate-when.tsv. `evaluate_when_programs.txt` has a program for each row which names a test here; `run`, the
//! compiled program and Java have to do the same.
//!
//! MOVE: "Any subscripting or indexing associated with identifier-2, is evaluated immediately before the data is moved to the
//! respective data item", and that of what is sent once, before the first (HRLHLHPDFA02; Enterprise COBOL 6.4 Language Reference,
//! p. 401; ANSI X3.23-1985, VI-103). GnuCOBOL reads a plain item again for each receiver, and finds any other once: measured with cobc 3.2.
//!
//! INITIALIZE finds the subscripts and the reference modification of all its operands once, before it sets the first item (ANSI X3.23-1985, IV-18
//! and VI-93; Enterprise COBOL 6.4 Language Reference, pp. 67 and 352; HRLHLHPDF90B; RM/COBOL 12 Language Reference, PDF pp. 195 and 350).
//!
//! A case starts with `=== <id> <dialects>`; `WHN-026a` and `WHN-026b` are two programs of one row. Then: `--- java <words>` where the
//! translation to Java refuses it with these words, `--- java stops <words>` where it stops as `run` does, in its own words, or `--- java
//! defect` where Java does something else, not yet as `run`, `--- run defect` where `run` and the compiled program do something else and Java is right, `--- compiled <words>` where compiling refuses it, and `--- waits <for what>` where it cannot run before that is there. Then the program, without its divisions if it has none, and behind
//! it `--- input`, a description of the input, `--- told`, words of the message with which it is refused or stops, `--- out`, what is
//! shown, and `--- unguaranteed <code>`, what is shown where this point is accepted.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;
mod parallel;
mod selection;

struct Case {
    id: String,
    dialects: Vec<String>,
    source: String,
    /// The description of the input.
    input: Option<String>,
    java: Option<String>,
    /// `run` and the compiled program do something else.
    is_run_wrong: bool,
    compiled: Option<String>,
    /// What has to be there before it can run.
    waits: Option<String>,
    told: Option<String>,
    out: Option<String>,
    unguaranteed: Option<(String, String)>,
}

fn whole(source: &str) -> String {
    if source.contains("program-id.") {
        return source.to_string();
    }
    let (set, rest) = if source.starts_with("$set") { source.split_once('\n').unwrap() } else { ("", source) };
    let set = if set.is_empty() { String::new() } else { format!("{set}\n") };
    format!("{set}identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n{rest}goback.\n")
}

fn cases() -> Vec<Case> {
    let text = include_str!("evaluate_when_programs.txt").replace("\r\n", "\n");
    let mut all = Vec::new();
    for case in text.split("=== ").skip(1) {
        let (title, rest) = case.split_once('\n').unwrap();
        let mut title = title.split(' ').map(String::from);
        let (id, dialects) = (title.next().unwrap(), title.collect());
        let (mut source, mut java, mut compiled, mut waits, mut parts) = (String::new(), None, None, None, Vec::<(&str, String)>::new());
        let mut is_run_wrong = false;
        for line in rest.lines() {
            match (line.strip_prefix("--- "), parts.last_mut()) {
                (Some(name), _) if name.starts_with("java ") => java = Some(name["java ".len()..].to_string()),
                (Some("run defect"), _) => is_run_wrong = true,
                (Some(name), _) if name.starts_with("compiled ") => compiled = Some(name["compiled ".len()..].to_string()),
                (Some(name), _) if name.starts_with("waits ") => waits = Some(name["waits ".len()..].to_string()),
                (Some(name), _) => parts.push((name, String::new())),
                (None, Some((_, part))) => *part += &format!("{line}\n"),
                (None, None) => source += &format!("{line}\n"),
            }
        }
        let mut c = Case { id, dialects, source: whole(&source), input: None, java, is_run_wrong, compiled, waits, told: None, out: None, unguaranteed: None };
        for (name, text) in parts {
            match name.split_once(' ') {
                Some(("unguaranteed", code)) => c.unguaranteed = Some((code.into(), text)),
                None if name == "input" => c.input = Some(text),
                None if name == "told" => c.told = Some(text.trim_end_matches('\n').into()),
                None if name == "out" => c.out = Some(text),
                _ => panic!("{}: {name}", c.id),
            }
        }
        assert!(c.told.is_some() || c.out.is_some(), "{}: nothing is expected", c.id);
        all.push(c);
    }
    all
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), text(&o.stdout), text(&o.stderr))
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("evaluate-when-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Folder(folder)
    }

    /// A program with the description of its input, if there is one.
    fn executed(&self, mut c: Command) -> Output {
        let input = self.0.join("in.toml");
        if input.is_file() {
            c.env("COBALTITE_INPUT", input);
        }
        c.current_dir(&self.0).stdin(Stdio::null()).output().unwrap()
    }

    fn cobaltite(&self, command: &str, options: &[String]) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "m.cbl"]).args(options);
        if command == "run" && self.0.join("in.toml").is_file() {
            c.args(["--input", "in.toml"]);
        }
        let o = c.current_dir(&self.0).stdin(Stdio::null()).output().unwrap();
        fs::write(self.0.join(format!("told-{command}.txt")), &o.stderr).unwrap();
        o
    }

    /// What was told on the way to what `way` executes: by `run` itself, or when the program was compiled or translated.
    fn told_before(&self, way: &str) -> String {
        let command = if way == "compiled" { "compile" } else { way };
        text(&fs::read(self.0.join(format!("told-{command}.txt"))).unwrap())
    }

    /// What `run`, the compiled program, if programs can be compiled here, and Java do; the output of the translation where it is refused.
    fn ways(&self, source: &str, options: &[String]) -> Vec<(&'static str, Output)> {
        fs::write(self.0.join("m.cbl"), source).unwrap();
        let mut all = vec![("run", self.cobaltite("run", options))];
        match native::options() {
            Ok(native) => {
                let made = self.cobaltite("compile", &[options, native, &["-o".to_string(), "program".to_string()]].concat());
                let ran = || self.executed(Command::new(self.0.join("program")));
                all.push(("compiled", if made.status.success() { ran() } else { made }));
            }
            Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        }
        all.push(("java", self.java(options)));
        all
    }

    fn java(&self, options: &[String]) -> Output {
        let folder = self.0.join("java");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let made = self.cobaltite("java", &[options, &["-o".to_string(), "java".to_string()]].concat());
        if !made.status.success() {
            return made;
        }
        let sources: Vec<PathBuf> = fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
        let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-proc:none", "-encoding", "UTF-8", "-d"]).arg(&folder).args(&sources).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        let mut program = Command::new("java");
        program.args(["-XX:-UsePerfData", "-cp"]).arg(&folder).arg("M");
        self.executed(program)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn options(dialect: &str, level: Option<&str>) -> Vec<String> {
    let mut all: Vec<String> = ["--format", "FREE", "--dialect", dialect].map(String::from).to_vec();
    if let Some(code) = level {
        all.extend(["--unspecified".to_string(), format!("{code}=unguaranteed")]);
    }
    all
}

/// What is wrong with a case in one of its dialects.
fn wrong_in(case: &Case, dialect: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    let folder = Folder::new(&format!("{}-{}", case.id, dialect.replace(':', "-")));
    if let Some(input) = &case.input {
        fs::write(folder.0.join("in.toml"), input).unwrap();
    }
    for (way, o) in folder.ways(&case.source, &options(dialect, None)) {
        // Java does not have the signs of RM/COBOL.
        if way == "java" && dialect == "RM" && text(&o.stderr).contains("not supported in Java") && o.stdout.is_empty() {
            continue;
        }
        let own = match way {
            "java" => case.java.as_deref(),
            "compiled" => case.compiled.as_deref(),
            _ => None,
        };
        let is_defect = own == Some("defect") || way != "java" && case.is_run_wrong;
        let as_run = case.out.as_deref().unwrap_or("");
        let (told, out) = match own.filter(|_| !is_defect) {
            Some(words) => words.strip_prefix("stops ").map_or((Some(words), ""), |words| (Some(words), as_run)),
            None => (case.told.as_deref(), as_run),
        };
        let is_told = match told {
            // A crash is no refusal: it has no status of its own.
            Some(told) => o.status.code().is_some_and(|c| c != 0) && text(&o.stderr).contains(told),
            None => o.status.success(),
        };
        // Who makes it right takes the line away.
        if (is_told && text(&o.stdout) == out) == is_defect {
            wrong.push(format!("{} {dialect}, {way}: {}", case.id, shown(&o)));
        }
    }
    let Some((code, out)) = &case.unguaranteed else { return wrong };
    for (way, o) in folder.ways(&case.source, &options(dialect, Some(code))) {
        // A compiled program and Java have the warning from their translation.
        let is_warned = folder.told_before(way).contains(code.as_str()) || text(&o.stderr).contains(code.as_str());
        if !o.status.success() || text(&o.stdout) != *out || !is_warned {
            wrong.push(format!("{} {dialect}, {way}, {code}=unguaranteed: {}, told before: {}", case.id, shown(&o), folder.told_before(way)));
        }
    }
    wrong
}

/// Each program of `evaluate_when_programs.txt` in each of its dialects.
#[test]
fn cases_in_every_way() {
    let cases = selection::selected(cases(), |c| &c.id);
    let (waiting, ready): (Vec<&Case>, Vec<&Case>) = cases.iter().partition(|c| c.waits.is_some());
    for case in waiting {
        eprintln!("{} waits for {}.", case.id, case.waits.as_deref().unwrap_or_default());
    }
    let all: Vec<(&Case, &str)> = ready.iter().flat_map(|c| c.dialects.iter().map(|d| (*c, d.as_str()))).collect();
    let wrong = parallel::each(&all, || (), |(), (case, dialect)| wrong_in(case, dialect)).concat();
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// Each program has its row in the table, which names the test, and the other way round.
#[test]
fn the_table_has_the_cases() {
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/evaluate-when.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = table.lines().map(|l| l.split('\t').collect()).collect();
    let mut named: Vec<&str> = rows.iter().filter(|r| r[7].contains("evaluate_when.rs::cases_in_every_way")).map(|r| r[0]).collect();
    named.sort_unstable();
    let all = cases();
    let mut ids: Vec<&str> = all.iter().filter(|c| c.waits.is_none()).map(|c| c.id.trim_end_matches(|l: char| l.is_ascii_lowercase())).collect();
    ids.dedup();
    assert_eq!(named, ids);
}

/// What a command says of a case.
fn told_by(folder: &Folder, id: &str, command: &[&str]) -> String {
    let case = cases().into_iter().find(|c| c.id == id).unwrap();
    fs::write(folder.0.join("m.cbl"), &case.source).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    let o = c.args(command).args(["--format", "FREE", "--dialect", "MF", "m.cbl"]).current_dir(&folder.0).stdin(Stdio::null()).output().unwrap();
    text(&o.stdout) + &text(&o.stderr)
}

/// `check --for` tells what is refused before the run (WHN-163 to 165): the page of overlapping operands says that it tells shared
/// storage where the descriptions alone do (HRLHLHDPF60RU031), and the refusal of WHN-100 is told for each way.
#[test]
fn check_tells_what_is_refused_before_the_run_hrlhlhdpfa02_hrlhlhdpf60ru031() {
    let folder = Folder::new("check");
    let check = |id: &str| {
        let told = told_by(&folder, id, &["check", "--json", "--for", "run,compile,java"]);
        let json: serde_json::Value = serde_json::from_str(&told).unwrap_or_else(|e| panic!("{id}: {e}: {told}"));
        let refused = ["run", "compile", "java"].map(|way| json["for"][way]["refused"].as_u64().unwrap());
        let texts: Vec<String> = json["diagnostics"].as_array().unwrap().iter().filter_map(|d| d["text"].as_str().map(String::from)).collect();
        (told, refused, texts)
    };
    for id in ["WHN-091", "WHN-018"] {
        let (told, refused, _) = check(id);
        assert!(!told.contains("URR061") && refused == [0, 0, 0], "{id}: {told}");
    }
    let (told, refused, texts) = check("WHN-100");
    let words = cases().into_iter().find(|c| c.id == "WHN-100").unwrap().told.unwrap();
    assert_eq!((refused, texts.iter().filter(|t| t.contains(&words)).count()), ([1, 1, 1], 1), "{told}");
    for id in ["WHN-007", "WHN-101", "WHN-010"] {
        let (told, refused, _) = check(id);
        assert_eq!(refused, [0, 0, 0], "{id}: {told}");
    }
}

/// `check`, `lint` and the graph read the syntax tree: nothing in their output is about an item which only the operations have (WHN-166).
#[test]
fn no_hidden_item_is_told_hrlhlhdpfa02() {
    let folder = Folder::new("hidden");
    let settings = "[project]\nname = \"case\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n";
    let hidden = ["(what a MOVE sends)", "(an argument)", "(the result of a function)", "\"a subscript\""];
    for id in ["WHN-001", "WHN-010", "WHN-101"] {
        let project = folder.0.join(id);
        fs::create_dir_all(project.join("src")).unwrap();
        fs::write(project.join("cobaltite.toml"), settings).unwrap();
        fs::write(project.join("src/m.cbl"), cases().into_iter().find(|c| c.id == id).unwrap().source).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["analyze", "--compress", "none", "--project", ".", "-o", "out"]).current_dir(&project).output().unwrap();
        assert!(o.status.success(), "{id}: {}", shown(&o));
        let graph = fs::read_to_string(project.join("out/graph.ndjson")).unwrap();
        assert!(graph.contains("\"node\""), "{id}: {graph}");
        for told in [graph, told_by(&folder, id, &["check", "--json"]), told_by(&folder, id, &["lint", "--json"])] {
            assert!(!told.is_empty() && hidden.iter().all(|h| !told.contains(h)), "{id}: {told}");
        }
    }
}

/// RM/COBOL finds the sender once too ("Subscripting", Language Reference Manual 12, PDF p. 195). Java does not have its signs.
#[test]
fn rm_cobol_finds_the_sender_once() {
    let case = cases().into_iter().find(|c| c.id == "WHN-001").unwrap();
    let folder = Folder::new("rm");
    for (way, o) in folder.ways(&case.source, &options("RM", None)) {
        assert!(way == "java" || o.status.success() && text(&o.stdout) == "33\n", "{way}: {}", shown(&o));
    }
}

/// A MOVE to a receiver which starts within what is sent, without BYTE-MODE-MOVE (HRCDRHCDIR8G): no level of what no page settles lets it go on.
/// WHN-302, WHN-307.
#[test]
fn a_move_which_stops_at_every_level_hrlhlhpdfa02() {
    let cases = cases();
    for id in ["WHN-302a", "WHN-307c"] {
        let case = cases.iter().find(|c| c.id == id).unwrap();
        let folder = Folder::new(&format!("levels-{id}"));
        for level in ["refuse", "measured", "unguaranteed"] {
            let options = [options("MF", None), vec!["--unspecified".to_string(), level.to_string()]].concat();
            for (way, o) in folder.ways(&case.source, &options) {
                let is_told = o.status.code().is_some_and(|c| c != 0) && text(&o.stderr).contains(case.told.as_deref().unwrap());
                assert!(is_told && text(&o.stdout) == *case.out.as_ref().unwrap(), "{id}, {level}, {way}: {}", shown(&o));
            }
        }
    }
}

/// The look at a place reads the variable of the loop, which is used nowhere else: in Java it is a field and no variable of the `for`.
/// WHN-305, WHN-306.
#[test]
fn the_variable_of_a_loop_is_a_field_where_a_look_reads_it_hrlhlhpdfa02_hrlhlhexam04() {
    let cases = cases();
    for id in ["WHN-305", "WHN-306"] {
        let folder = Folder::new(&format!("field-{id}"));
        fs::write(folder.0.join("m.cbl"), &cases.iter().find(|c| c.id == id).unwrap().source).unwrap();
        fs::create_dir_all(folder.0.join("java")).unwrap();
        let made = folder.cobaltite("java", &[options("MF", None), vec!["-o".to_string(), "java".to_string()]].concat());
        assert!(made.status.success(), "{id}: {}", shown(&made));
        let java = fs::read_to_string(folder.0.join("java/M.java")).unwrap();
        assert!(java.contains("for (i = 1;") && !java.contains("int i = 1;"), "{id}: {java}");
    }
}

/// The examples of docs/using/move-subscripts.md, the same in the three languages: the result (WHN-001 and WHN-002), the two statements
/// instead, CORRESPONDING (WHN-020 and WHN-189) and the statements instead, the program which stops (WHN-091), and the item of its own
/// instead. The ways out of a part behind its item are those of WHN-186 to WHN-188.
#[test]
fn the_guide() {
    let examples = [
        include_str!("../../../docs/using/move-subscripts.md"),
        include_str!("../../../docs/zh/using/move-subscripts.md"),
        include_str!("../../../docs/ja/using/move-subscripts.md"),
    ]
    .map(|page| page.replace('\r', "").split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect::<Vec<_>>());
    assert!(examples[0] == examples[1] && examples[0] == examples[2]);
    // Those of INITIALIZE are in `initialize_in_the_guide_hrlhlhpdf90b`.
    let [program, instead, pairs, each_pair, _, _, indexes, each_index, stops, goes_on] = &examples[0][..] else { panic!("{examples:?}") };
    let put = |program: &str, statement: &str, instead: &str| {
        assert_eq!(program.matches(statement).count(), 1);
        program.replace(statement, instead)
    };
    let (program, stops) = (program.replace("PROGRAM-ID. COLUMN-OF.", "PROGRAM-ID. M."), stops.replace("PROGRAM-ID. FIRST-OF.", "PROGRAM-ID. M."));
    let instead = put(&program, "           MOVE N(I) TO I SHOWN\n", instead);
    let goes_on = put(&stops, "           MOVE FIRST-N TO I SHOWN N(I)\n", goes_on);
    let pairs = pairs.replace("PROGRAM-ID. PAIRS.", "PROGRAM-ID. M.");
    // SHS-215 (HRLHLHPDFC03; Enterprise COBOL 6.4 Language Reference, PDF p. 470).
    let indexes = indexes.replace("PROGRAM-ID. STT.", "PROGRAM-ID. M.");
    let each_index = put(&indexes, "           SET JX IX TO TI(JX)\n", each_index);
    let each_pair = put(&pairs, "           MOVE CORRESPONDING NEW-ONES TO PLACE-OF(I)\n", each_pair);
    let folder = Folder::new("guide");
    let options = |dialect: &str| vec!["--dialect".to_string(), dialect.to_string()];
    for dialect in ["IBM", "ISO:1985", "MF", "GC"] {
        let of_pairs = if dialect == "GC" { "223756\n" } else { "273456\n" };
        let of_indexes = if dialect == "GC" { "2\n" } else { "3\n" };
        for (source, shows) in [(&program, "3 3\n"), (&instead, "3 5\n"), (&pairs, of_pairs), (&each_pair, "223756\n"), (&indexes, of_indexes), (&each_index, "2\n"), (&goes_on, "1 1 13542\n")] {
            for (way, o) in folder.ways(source, &options(dialect)) {
                assert!(o.status.success() && text(&o.stdout) == shows, "{dialect}, {way}: {}", shown(&o));
            }
        }
    }
    // The standard has it for Hitachi (ISO/IEC FCD 1989:2001, PDF p. 549; HIT-363).
    for dialect in ["HITACHI", "HITACHI64"] {
        for (source, shows) in [(&indexes, "3\n"), (&each_index, "2\n")] {
            let accepted = [options(dialect), vec!["--unspecified".to_string(), "URR070=unguaranteed".to_string()]].concat();
            for (way, o) in folder.ways(source, &accepted) {
                assert!(o.status.success() && text(&o.stdout) == shows, "{dialect}, {way}: {}", shown(&o));
            }
        }
    }
    for dialect in ["IBM", "MF"] {
        for (way, o) in folder.ways(&stops, &options(dialect)) {
            assert!(!o.status.success() && o.stdout.is_empty() && text(&o.stderr).contains("(URR061 "), "{dialect}, {way}: {}", shown(&o));
        }
    }
}

/// INITIALIZE in the guide, the same program in the three languages: the result (WHN-249), and the statements instead of it for the result of before,
/// also with a K for which it stops now, 0 and without a value (WHN-207 to 209, 252 and 258).
#[test]
fn initialize_in_the_guide_hrlhlhpdf90b() {
    let examples = [
        include_str!("../../../docs/using/move-subscripts.md"),
        include_str!("../../../docs/zh/using/move-subscripts.md"),
        include_str!("../../../docs/ja/using/move-subscripts.md"),
    ]
    .map(|page| {
        let page = page.replace('\r', "");
        let part = page.split("<a id=\"initialize\"></a>").nth(1).unwrap().split("<a id=").next().unwrap().to_string();
        part.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect::<Vec<_>>()
    });
    assert!(examples[0] == examples[1] && examples[0] == examples[2]);
    let [program, instead] = &examples[0][..] else { panic!("{examples:?}") };
    let program = program.replace("PROGRAM-ID. RESETS.", "PROGRAM-ID. M.");
    let statement = "           INITIALIZE K N(K) REPLACING NUMERIC BY 2\n";
    assert_eq!((program.matches(statement).count(), program.matches("K PIC 9 VALUE 3.").count()), (1, 1));
    let instead = program.replace(statement, instead);
    let folder = Folder::new("guide-initialize");
    for dialect in ["IBM", "ISO:1985", "MF", "RM", "GC"] {
        let options = ["--dialect".to_string(), dialect.to_string()];
        let is_left_out = |way: &str, o: &Output| way == "java" && dialect == "RM" && text(&o.stderr).contains("not supported in Java");
        for (source, shows) in [(&program, if dialect == "GC" { "2 12542\n" } else { "2 13242\n" }), (&instead, "2 12542\n")] {
            for (way, o) in folder.ways(source, &options) {
                assert!(is_left_out(way, &o) || o.status.success() && text(&o.stdout) == shows, "{dialect}, {way}: {}", shown(&o));
            }
        }
        for k in ["K PIC 9 VALUE 0.", "K PIC 9."] {
            let with = |source: &str| source.replace("K PIC 9 VALUE 3.", k);
            for (way, o) in folder.ways(&with(&program), &options) {
                assert!(is_left_out(way, &o) || o.status.success() == (dialect == "GC"), "{dialect}, {way}, {k}: {}", shown(&o));
            }
            for (way, o) in folder.ways(&with(&instead), &options) {
                assert!(is_left_out(way, &o) || o.status.success() && text(&o.stdout) == "2 12542\n", "{dialect}, {way}, {k}: {}", shown(&o));
            }
        }
    }
}

/// WHN-248: `check`, `lint` and the graph say nothing new of `INITIALIZE K C(K)`, and the K which it reads is that of the MOVE before it.
#[test]
fn check_and_the_graph_of_initialize_hrlhlhpdf90b() {
    let folder = Folder::new("initialize-graph");
    let source = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 t value \"13542\".\n   02 c pic 9 occurs 5.\n01 k pic 9.\n01 v pic 9 value 2.\n\
                  procedure division.\nmove 1 to k\ninitialize k c(k) replacing numeric by v\ndisplay k t\ngoback.\n";
    let project = folder.0.join("project");
    fs::create_dir_all(project.join("src")).unwrap();
    fs::write(project.join("cobaltite.toml"), "[project]\nname = \"case\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    fs::write(project.join("src/m.cbl"), source).unwrap();
    let command = |all: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(all).current_dir(&project).output().unwrap();
    let o = command(&["check", "--json", "--for", "run,compile,java", "--format", "FREE", "--dialect", "MF", "src/m.cbl"]);
    let json: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
    assert_eq!(json["diagnostics"].as_array().unwrap().len(), 0, "{json}");
    assert_eq!(["run", "compile", "java"].map(|way| json["for"][way]["refused"].as_u64().unwrap()), [0, 0, 0], "{json}");
    let o = command(&["lint", "--json", "--format", "FREE", "--dialect", "MF", "src/m.cbl"]);
    let json: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
    assert!(o.status.success() && json["command"] == "lint" && json["files"].as_array().unwrap().len() == 1 && json["diagnostics"].as_array().unwrap().is_empty(), "{json}");
    for (way, o) in folder.ways(source, &options("MF", None)) {
        assert!(o.status.success() && text(&o.stdout) == "223542\n", "{way}: {}", shown(&o));
    }
    let o = command(&["analyze", "--compress", "none", "--project", ".", "-o", "out"]);
    assert!(o.status.success(), "{}", shown(&o));
    let graph = fs::read_to_string(project.join("out/graph.ndjson")).unwrap();
    let edges: Vec<serde_json::Value> = graph.lines().map(|l| serde_json::from_str(l).unwrap()).filter(|e: &serde_json::Value| e["type"] == "relationship").collect();
    let ends = |label: &str, from: &str, to: &str| {
        let is = |e: &serde_json::Value, end: &str, id: &str| e[end]["id"].as_str().unwrap().starts_with(id);
        edges.iter().filter(|e| e["label"] == label && is(e, "start", from) && is(e, "end", to)).map(|e| (e["start"]["id"].clone(), e["end"]["id"].clone())).collect::<Vec<_>>()
    };
    let of_move = ends("DEFINES_INTO", "statement:M//#1", "definitions:M/K");
    let read = ends("REACHES", "definitions:M/K", "statement:M//#2");
    assert!(of_move.len() == 1 && read.len() == 1 && of_move[0].1 == read[0].0, "{of_move:?} {read:?}");
}

/// WHN-263, 265 to 267 and 269: the section of USE FOR DEBUGGING gets the occurrence of the reference which caused it, and what is in it then: "the occurrence
/// number of each level is entered in DEBUG-SUB-1, DEBUG-SUB-2, DEBUG-SUB-3" (HRLHLHDEBU0A; ANSI X3.23-1985, XV-8, rule 14, and XV-7, rule 7: once
/// for a statement). INITIALIZE has found that occurrence before it changed the subscript. GnuCOBOL: measured with cobc 3.2.
#[test]
fn the_debugging_section_gets_what_initialize_has_set_hrlhlhdebu0a() {
    const ONCE: &[&str] = &["MF", "ISO:1985"];
    const GC: &[&str] = &["GC"];
    // The row, the dialects, the item with a section, the statement, what the section shows and what stands in the items then.
    let all: &[(&str, &[&str], &str, &str, &str, &str)] = &[
        ("263", ONCE, "c", "initialize k c(k) replacing numeric by 2", "+0003       2", "2 4 13242 123456"),
        ("263 all", ONCE, "all references of c", "initialize k c(k) replacing numeric by 2", "+0003       2", "2 4 13242 123456"),
        ("263 without REPLACING", ONCE, "c", "initialize k c(k)", "+0003       0", "0 4 13042 123456"),
        ("265 first", ONCE, "c", "initialize k c(k) c(j) replacing numeric by 2", "+0003       2", "2 4 13222 123456"),
        ("265 second", ONCE, "c", "initialize c(j) k c(k) replacing numeric by 2", "+0004       2", "2 4 13222 123456"),
        ("266", ONCE, "c", "initialize c(k) k replacing numeric by 2", "+0003       2", "2 4 13242 123456"),
        ("266 more", ONCE, "c", "initialize k c(k + 1) replacing numeric by 2", "+0004       2", "2 4 13522 123456"),
        ("266 group", ONCE, "ge", "initialize ge(i) replacing numeric by 2", "+0001       2", "3 4 13542 223456"),
        ("263 two subscripts", ONCE, "ee", "initialize k j ee(k j) replacing numeric by 2", "+0003 +0004 2", "2 2 13542 123456"),
        ("269", GC, "c", "initialize k c(k) replacing numeric by 2", "+0002       2", "2 4 12542 123456"),
        ("269 last", GC, "c", "initialize c(k) k replacing numeric by 2", "+0002       3", "2 4 13242 123456"),
    ];
    let folder = Folder::new("initialize-debugging");
    for (row, dialects, item, statement, section, items) in all {
        let source = format!(
            "identification division.\nprogram-id. M.\nenvironment division.\nconfiguration section.\nsource-computer. X with debugging mode.\ndata division.\nworking-storage section.\n\
             01 t value \"13542\".\n   02 c pic 9 occurs 5.\n01 k pic 9 value 3.\n01 j pic 9 value 4.\n01 g value \"123456\".\n   02 ge occurs 3.\n      03 a pic 9.\n      03 b pic 9.\n\
             01 r redefines g.\n   02 i pic 9.\n01 e.\n   02 e1 occurs 3.\n      03 ee pic 9 occurs 4.\nprocedure division.\ndeclaratives.\ntold section.\n    use for debugging on {item}.\ntold-1.\n    \
             display \"[\" debug-sub-1 \" \" debug-sub-2 \" \" debug-contents(1:1) \"]\".\nend declaratives.\nmain-part section.\nmain-1.\n    {statement}\n    display k \" \" j \" \" t \" \" g\n    goback.\n"
        );
        fs::write(folder.0.join("m.cbl"), &source).unwrap();
        for dialect in *dialects {
            let options = options(dialect, None);
            let (told, without) = (format!("[{section}]\n{items}\n"), format!("{items}\n"));
            let shows = |way: &str, o: Output, expected: &str| assert!(o.status.success() && text(&o.stdout) == *expected, "WHN-{row} {dialect}, {way}: {}", shown(&o));
            shows("run", folder.cobaltite("run", &[&options[..], &["--debugging".to_string()]].concat()), &told);
            shows("run without --debugging", folder.cobaltite("run", &options), &without);
            // Java leaves the sections out.
            shows("java", folder.java(&options), &without);
            match native::options() {
                Ok(native) => {
                    let made = folder.cobaltite("compile", &[&options[..], native, &["-o".to_string(), "program".to_string()]].concat());
                    assert!(made.status.success(), "{}", shown(&made));
                    let mut program = Command::new(folder.0.join("program"));
                    program.env("COBALTITE_DEBUGGING", "1");
                    shows("compiled", folder.executed(program), &told);
                }
                Err(why) => eprintln!("Skipped: compiled programs: {why}."),
            }
        }
    }
    // WHN-267, not yet: nothing of CX is set, so nothing is held, and the section gets CX of the new K, "+0002       b". The page wants "+0003       c".
    // Who makes it right takes this away.
    let source = fs::read_to_string(folder.0.join("m.cbl")).unwrap();
    let source = source.replace("01 k pic 9 value 3.", "01 tx value \"abcde\".\n   02 cx pic x occurs 5.\n01 k pic 9 value 3.").replace("on c.", "on all references of cx.");
    let not_set = source.replace("initialize c(k) k replacing numeric by 2", "initialize k cx(k) replacing numeric by 2");
    assert!(not_set.contains("all references of cx.") && not_set.contains("initialize k cx(k)"));
    fs::write(folder.0.join("m.cbl"), not_set).unwrap();
    for dialect in ONCE {
        let o = folder.cobaltite("run", &[&options(dialect, None)[..], &["--debugging".to_string()]].concat());
        assert!(o.status.success() && text(&o.stdout) == "[+0002       b]\n2 4 13542 123456\n", "WHN-267 {dialect}: {}", shown(&o));
    }
    // WHN-269: without REPLACING K is 0 with GnuCOBOL when C(K) is found. That the run stops there is ours: cobc 3.2 does so with -debug only.
    let source = fs::read_to_string(folder.0.join("m.cbl")).unwrap().replace("initialize k cx(k) replacing numeric by 2", "initialize k c(k)");
    for (way, o) in folder.ways(&source, &options("GC", None)) {
        assert!(!o.status.success() && o.stdout.is_empty() && text(&o.stderr).contains("a subscript of C is 0, and has to be from 1 to 5"), "WHN-269, {way}: {}", shown(&o));
    }
}

/// WHN-255: REPLACING NCHAR by an alphanumeric literal is a MOVE of its own for each item, which gets it with a DBCS space (HRLHLHEDBC0Y).
#[test]
fn initialize_of_nchar_items_finds_its_subscript_once_hrlhlhedbc0w_hrlhlhedbc0y() {
    let folder = Folder::new("initialize-nchar");
    let head = "$set nchar\"2\"\nidentification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 g.\n   02 ge occurs 3.\n      03 a pic 9.\n      03 na pic n(2).\n\
                01 r redefines g.\n   02 i pic 9.\n01 rx redefines g pic x(15).\nprocedure division.\nmove all \"1\" to rx\ninitialize ge(i) replacing numeric by 2 nchar by \"";
    let source = [head.as_bytes(), b"\x82\xa0", b"\"\ndisplay rx\ngoback.\n"].concat();
    fs::write(folder.0.join("m.cbl"), &source).unwrap();
    let options = [options("MF", None), ["--encoding", "Shift_JIS"].map(String::from).to_vec()].concat();
    let expected = [&b"2\x82\xa0\x81\x40"[..], b"1111111111\n"].concat();
    let ran = folder.cobaltite("run", &options);
    assert!(ran.status.success() && ran.stdout == expected, "{:?} {}", ran.stdout, shown(&ran));
    match native::options() {
        Ok(native) => {
            let made = folder.cobaltite("compile", &[&options[..], native, &["-o".to_string(), "program".to_string()]].concat());
            assert!(made.status.success(), "{}", shown(&made));
            let ran = folder.executed(Command::new(folder.0.join("program")));
            assert!(ran.status.success() && ran.stdout == expected, "{:?} {}", ran.stdout, shown(&ran));
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    let java = folder.java(&options);
    assert!(!java.status.success() && text(&java.stderr).contains("DBCS"), "{}", shown(&java));
}

/// The messages which the guide quotes are those of the cases, whose programs run what the guide says to write too: WHN-298, 173 and 185.
#[test]
fn the_messages_of_the_guide() {
    let cases = cases();
    let of = |id: &str| cases.iter().find(|c| c.id == id).unwrap();
    let words = [
        of("WHN-298a").told.clone().unwrap(),
        format!("not supported in Java: {}", of("WHN-173a").java.clone().unwrap()),
        of("WHN-185").told.clone().unwrap(),
    ];
    for page in [
        include_str!("../../../docs/using/move-subscripts.md"),
        include_str!("../../../docs/zh/using/move-subscripts.md"),
        include_str!("../../../docs/ja/using/move-subscripts.md"),
    ] {
        let quoted: Vec<&str> = page.lines().filter(|l| l.starts_with('|')).flat_map(|l| l.split('`')).filter(|w| w.starts_with("not supported")).collect();
        assert_eq!(quoted, words.iter().map(|w| w.trim()).collect::<Vec<_>>());
    }
}

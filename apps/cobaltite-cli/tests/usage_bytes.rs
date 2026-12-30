//! `BINARY (4)`, `COMP (4)`, `COMP-4 (4)` and `COMP-5 (4)`: the number gives the bytes and nothing else (HRLHLHPDF40Q). Rows UBY-020 to
//! UBY-097 of `design/cases/usage-bytes.tsv`; those with one program each are in `usage_bytes_cases.txt`, which `data_cases.rs` runs.
//!
//! `with_and_without_the_bytes` takes each program of `usage-bytes/` with the word alone and with the word and the bytes which it has anyway.
//! `@ITEMS@` is the group G with the number N and the text T, `@REC@` its record, `@USAGE@` the USAGE of another item and `@WORD@` the word
//! of a parameter. There is no list of exceptions: a place which asks for the word alone, or for the whole text, turns it red.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;

mod native;
mod parallel;

const WORDS: [&str; 7] = ["COMP", "COMPUTATIONAL", "COMP-4", "COMPUTATIONAL-4", "BINARY", "COMP-5", "COMPUTATIONAL-5"];
const MF: [&str; 4] = ["--format", "FREE", "--dialect", "MF"];
const FIXED: [&str; 4] = ["--format", "FIXED", "--dialect", "MF"];

fn cobaltite(folder: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(folder).stdin(Stdio::null()).output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace('\r', "")
}

fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("usage-bytes-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn javac(folder: &Path, files: &[String], with: Option<&Path>) {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(with) = with {
        c.arg("-cp").arg(with);
    }
    let o = c.args(files).current_dir(folder).output().expect("javac has to be on the PATH");
    assert!(o.status.success(), "{}", text(&o.stderr));
}

fn java_files(folder: &Path) -> Vec<String> {
    fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect()
}

/// The classes of the runtime of Java, compiled once: those files which each translation has.
fn runtime() -> &'static Path {
    static RUNTIME: OnceLock<PathBuf> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        let at = folder("runtime");
        fs::write(at.join("M.cbl"), program("", "DISPLAY \"A\"")).unwrap();
        let o = cobaltite(&at, &[&["java", "-o", "."][..], &MF, &["M.cbl"]].concat());
        assert!(o.status.success(), "{}", text(&o.stderr));
        let own: Vec<String> = java_files(&at).into_iter().filter(|n| n != "M.java").collect();
        javac(&at, &own, None);
        at
    })
}

/// What a way did: whether there was something to run, the status, what was shown and what was told.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Way {
    name: &'static str,
    is_made: bool,
    status: Option<i32>,
    out: String,
    told: String,
}

impl Way {
    fn refused_with(&self, words: &str) -> bool {
        self.status != Some(0) && self.out.is_empty() && self.told.contains(words)
    }

    fn shows(&self, out: &str) -> bool {
        self.status == Some(0) && self.out == out
    }
}

/// `run`, and with `all` the compiled program and Java, of `M.cbl` in `at`. `in.toml` there is the description of the input.
fn ways_in(at: &Path, options: &[&str], all: bool) -> Vec<Way> {
    let input = at.join("in.toml").is_file().then_some("in.toml");
    let of = |name, made: Option<&Output>, ran: Option<&Output>| {
        let last = ran.or(made).unwrap();
        // The data files of one way are not those of the next.
        for file in fs::read_dir(at).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "dat")) {
            fs::remove_file(file.path()).unwrap();
        }
        let told = [made, ran].into_iter().flatten().map(|o| text(&o.stderr)).collect::<String>();
        Way { name, is_made: made.is_none_or(|m| m.status.success()), status: last.status.code(), out: text(&last.stdout), told }
    };
    let ran = cobaltite(at, &[&["run"][..], options, &input.map_or(vec![], |i| vec!["--input", i]), &["M.cbl"]].concat());
    let mut found = vec![of("run", None, Some(&ran))];
    if !all {
        return found;
    }
    match native::options() {
        Ok(native) => {
            let native: Vec<&str> = native.iter().map(|o| &**o).collect();
            let made = cobaltite(at, &[&["compile", "-o", "program"][..], options, &native, &["M.cbl"]].concat());
            let run = || Command::new(at.join("program")).envs(input.map(|i| ("COBALTITE_INPUT", i))).current_dir(at).stdin(Stdio::null()).output().unwrap();
            let ran = made.status.success().then(run);
            found.push(of("compiled", Some(&made), ran.as_ref()));
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    let j = at.join("j");
    fs::create_dir_all(&j).unwrap();
    let made = cobaltite(at, &[&["java", "-o", "j"][..], options, &["M.cbl"]].concat());
    let ran = made.status.success().then(|| {
        let own: Vec<String> = java_files(&j).into_iter().filter(|n| fs::read(runtime().join(n)).ok() != fs::read(j.join(n)).ok()).collect();
        javac(&j, &own, Some(runtime()));
        let classes = std::env::join_paths([j.as_path(), runtime()]).unwrap();
        let mut c = Command::new("java");
        c.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M");
        c.envs(input.map(|i| ("COBALTITE_INPUT", i))).current_dir(at).stdin(Stdio::null()).output().unwrap()
    });
    found.push(of("java", Some(&made), ran.as_ref()));
    let _ = fs::remove_dir_all(&j);
    found
}

fn ways(name: &str, source: &str, input: Option<&str>, options: &[&str]) -> Vec<Way> {
    let at = folder(name);
    fs::write(at.join("M.cbl"), source).unwrap();
    if let Some(input) = input {
        fs::write(at.join("in.toml"), input).unwrap();
    }
    let found = ways_in(&at, options, true);
    fs::remove_dir_all(&at).unwrap();
    found
}

/// The exit status of `check --json` with these options, and its findings: severity and text.
fn check(name: &str, source: &str, options: &[&str]) -> (Option<i32>, Vec<(String, String)>) {
    let at = folder(&format!("{name}-check"));
    fs::write(at.join("M.cbl"), source).unwrap();
    let o = cobaltite(&at, &[&["check", "--json"][..], options, &["M.cbl"]].concat());
    fs::remove_dir_all(&at).unwrap();
    let all: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{name}: {e}: {}", text(&o.stderr)));
    let of = |d: &serde_json::Value, key: &str| d[key].as_str().unwrap_or_default().to_string();
    (o.status.code(), all["diagnostics"].as_array().unwrap().iter().map(|d| (of(d, "severity"), of(d, "text"))).collect())
}

/// The lines of the graph of `source`.
fn graph(at: &Path, source: &str) -> String {
    let at = at.join("g");
    fs::create_dir_all(at.join("src")).unwrap();
    fs::write(at.join("src/M.cbl"), source).unwrap();
    fs::write(at.join("cobaltite.toml"), "[project]\nname = \"case\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let o = cobaltite(&at, &["analyze", "--compress", "none", "--project", ".", "-o", "out"]);
    fs::read_to_string(at.join("out/graph.ndjson")).unwrap_or_else(|_| panic!("{}", text(&o.stderr)))
}

fn program(items: &str, statements: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}\nPROCEDURE DIVISION.\nMAIN-1.\n{statements}\n    STOP RUN.\nEND PROGRAM M.\n")
}

/// The same in fixed format, which COBSQL and Pro*COBOL want.
fn fixed(source: &str) -> String {
    source.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect()
}

/// Of a text with the number and of one without it: the same.
fn without_number(text: &str) -> String {
    text.replace(" (4)", "").replace("(4)", "")
}

/// UBY-020, 027 (first part), 030, 031, 050 to 054, 059, 060 and 080: HRLHLHPDF40Q.
#[test]
fn with_and_without_the_bytes_hrlhlhpdf40q() {
    #[derive(Clone)]
    struct Job {
        name: String,
        template: String,
        word: &'static str,
        form: &'static str,
        /// How the USAGE is written: before the word, and between it and the number.
        written: (&'static str, &'static str),
        all: bool,
    }
    const FORMS: [&str; 4] = ["item", "group", "outer", "typedef"];
    const WRITTEN: [(&str, &str); 4] = [("", " "), ("USAGE ", ""), ("USAGE IS ", " "), ("", "")];
    let mut templates: Vec<(String, String)> = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/usage-bytes"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| (p.file_stem().unwrap().to_string_lossy().to_string(), fs::read_to_string(&p).unwrap().replace('\r', "")))
        .collect();
    templates.sort();
    assert!(templates.len() >= 36, "{} programs", templates.len());
    let mut jobs = Vec::new();
    for (t, (name, template)) in templates.iter().enumerate() {
        let in_file = template.contains("FD F.\n@ITEMS@") || template.contains("SD F.\n@ITEMS@");
        for (f, form) in FORMS.into_iter().enumerate() {
            // A type is not described in a file, and a program without the group has the item alone.
            if f > 0 && !template.contains("@ITEMS@") || form == "typedef" && in_file {
                continue;
            }
            for (w, word) in WORDS.into_iter().enumerate() {
                // Compiled and in Java one word for each program and form, and all words over the programs.
                let all = w == (t + f) % WORDS.len();
                jobs.push(Job { name: name.clone(), template: template.clone(), word, form, written: WRITTEN[(t + f + w) % WRITTEN.len()], all });
            }
        }
    }
    let source = |job: &Job, is_sized: bool| {
        let (before, blank) = job.written;
        // As wide, so that all places of the source are the same.
        let behind = |blank: &str| if is_sized { format!("{blank}(4)") } else { " ".repeat(blank.len() + 3) };
        let (usage, word) = (format!("{before}{}{}", job.word, behind(blank)), format!("{}{}", job.word, behind(" ")));
        // X is a number in a group with COMP-5 (UBY-023), and A is not.
        let x = if job.word.ends_with('5') { "A(3)" } else { "X(3)" };
        let items = match job.form {
            "item" => format!("01 G.\n   05 N PIC S9(9) {usage}.\n   05 T PIC {x}."),
            "group" => format!("01 G {usage}.\n   05 N PIC S9(9).\n   05 T PIC {x}."),
            "outer" => format!("01 O {usage}.\n   05 G.\n      10 N PIC S9(9).\n      10 T PIC {x}."),
            _ => format!("01 NT PIC S9(9) {usage} TYPEDEF.\n01 G.\n   05 N USAGE NT.\n   05 T PIC {x}."),
        };
        let record = if job.form == "outer" { "O" } else { "G" };
        job.template.replace("@ITEMS@", &items).replace("@REC@", record).replace("@USAGE@", &usage).replace("@WORD@", &word)
    };
    let wrong: Vec<String> = parallel::each(&jobs, || (), |(), job| {
        let id = format!("{}-{}-{}", job.name, job.word, job.form);
        let [plain, sized] = [false, true].map(|is_sized| {
            let at = folder(&format!("{id}-{is_sized}"));
            let source = source(job, is_sized);
            fs::write(at.join("M.cbl"), &source).unwrap();
            let mut found: Vec<(String, String)> =
                ways_in(&at, &MF, job.all).into_iter().map(|w| (w.name.to_string(), format!("{:?}\n{}\n{}", w.status, w.out, without_number(&w.told)))).collect();
            for command in ["check", "lint"] {
                let o = cobaltite(&at, &[&[command, "--json"][..], &MF, &["M.cbl"]].concat());
                found.push((command.to_string(), format!("{:?}\n{}", o.status.code(), without_number(&text(&o.stdout)))));
            }
            found.push(("graph".to_string(), without_number(&graph(&at, &source))));
            fs::remove_dir_all(&at).unwrap();
            found
        });
        let differ = plain.iter().zip(&sized).filter(|(a, b)| a != b).map(|(a, b)| {
            let line = a.1.lines().zip(b.1.lines()).find(|(x, y)| x != y).map_or_else(|| (a.1.as_str(), b.1.as_str()), |l| l);
            format!("{id}, {}: without the number\n  {}\nwith it\n  {}", a.0, line.0, line.1)
        });
        differ.collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} programs:\n{}", wrong.len(), jobs.len(), wrong.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

/// UBY-057: the pointer of a STRING into 200 characters. COMP (1) is cut to the digits of its picture, 99, and COMP-5 (2) holds what two bytes hold
/// (HRLHLHPDF40Q), so only the first is told, as without the number.
#[test]
fn a_pointer_with_a_number_of_bytes_hrlhlhpdf40q() {
    let found = |usage: &str| {
        let source = program(&format!("01 X PIC X(200).\n01 P PIC 9(2) {usage} VALUE 1."), "    STRING \"a\" DELIMITED BY SIZE INTO X WITH POINTER P\n    DISPLAY X (1:1)");
        check("pointer", &source, &MF).1.into_iter().map(|(_, t)| without_number(&t.replace(" (1)", "").replace(" (2)", ""))).collect::<Vec<_>>()
    };
    for word in ["COMP", "COMP-4", "BINARY"] {
        assert!(!found(word).is_empty() && found(word) == found(&format!("{word} (1)")) && found(word) == found(&format!("{word} (2)")), "{word}: {:?}", found(&format!("{word} (2)")));
    }
    assert_eq!(found("COMP-5 (2)"), Vec::<String>::new());
}

/// UBY-058: MFSYNC"8" with a word of 8 bytes, and with one of 3, for which its page has no boundary (HRCDRHCDIR83).
#[test]
fn mfsync_with_a_number_of_bytes_hrcdrhcdir83() {
    let source = |usage: &str| format!("$SET MFSYNC\"8\"\n{}", program(&format!("01 G.\n   05 A PIC X.\n   05 N PIC S9(4) {usage} SYNC.\n01 L PIC 9(4)."), "    MOVE LENGTH OF G TO L DISPLAY L"));
    for word in ["COMP", "BINARY", "COMP-5"] {
        for way in ways(&format!("mfsync-{word}"), &source(&format!("{word} (8)")), None, &MF) {
            assert!(way.shows("0016\n"), "{word} {}: {}{}", way.name, way.out, way.told);
        }
        for way in ways(&format!("mfsync-3-{word}"), &source(&format!("{word} (3)")), None, &MF) {
            assert!(way.refused_with("the boundaries of items of 2, 4 and 8 bytes, and this one has 3"), "{word} {}: {}{}", way.name, way.out, way.told);
        }
    }
}

/// UBY-027 and UBY-028: an item of another spelling and the same bytes conforms to the program prototype, and one of 8 bytes does not
/// (HRLHLHPDF620S004, HRLHLHPDF40Q). The message has both.
#[test]
fn prototypes_go_by_the_bytes_hrlhlhpdf620s004() {
    let source = |item: &str| {
        let parameter = "DATA DIVISION.\nLINKAGE SECTION.\n01 P PIC S9(9) COMP (4).\nPROCEDURE DIVISION USING P.\n";
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. S IS PROTOTYPE.\n{parameter}END PROGRAM S.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
             REPOSITORY.\n    PROGRAM S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC S9(9) {item} VALUE 5.\nPROCEDURE DIVISION.\n    CALL S USING N\n    STOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\n{parameter}    DISPLAY P\n    GOBACK.\nEND PROGRAM S.\n"
        )
    };
    for item in ["COMP(4)", "BINARY (4)", "COMPUTATIONAL (4)", "COMP-4 (4)", "COMP", "BINARY"] {
        for way in ways("prototype", &source(item), None, &MF) {
            assert!(way.shows("+000000005\n"), "{item} {}: {}{}", way.name, way.out, way.told);
        }
    }
    for way in ways("prototype", &source("COMP (8)"), None, &MF) {
        assert!(way.refused_with("N") && way.told.contains("BY REFERENCE") && way.told.contains("COMP (4)") && way.told.contains("COMP (8)"), "{}: {}{}", way.name, way.out, way.told);
    }
}

/// UBY-029: with PROTOTYPE"RELAXED", the default, a binary item BY VALUE and one after RETURNING of another size than in the call prototype are converted
/// (HRCDRHCDIR7K): for each word with 4 bytes against 2. Java does not have it yet.
#[test]
fn call_prototypes_convert_items_with_a_number_of_bytes_hrcdrhcdir7k() {
    let template = include_str!("usage-bytes/relaxed.cbl");
    for word in WORDS {
        let digits = if word.ends_with('5') { "+0000000006\n" } else { "+000000006\n" };
        for way in ways(&format!("relaxed-{word}"), &template.replace("@USAGE@", &format!("{word} (4)")), None, &MF) {
            match way.name {
                "java" => assert!(way.refused_with("not supported in Java yet: a copy which the call prototype of a CALL asks for"), "{word}: {}", way.told),
                _ => assert!(way.shows(&format!("         5\n{digits}")), "{word} {}: {}{}", way.name, way.out, way.told),
            }
        }
    }
}

/// UBY-032: GEN-SQLCA takes an own SQLCODE of a full word, also with its number of bytes, and none of 8 bytes (Db2 12 SC27-8845-02, p. 323-324).
#[test]
fn own_sqlcode_with_a_number_of_bytes_sc27_8845_02() {
    let source = |usage: &str| format!("$SET SQL(GEN-SQLCA)\n{}", program(&format!("01 SQLCODE PIC S9(9) {usage}.\n01 D PIC X(3)."), "    EXEC SQL SELECT A INTO :D FROM T END-EXEC\n    DISPLAY D\n    IF SQLCODE = 0 DISPLAY \"ZERO\" END-IF"));
    let input = "format = 1\n[[sql]]\nstatement = \"SELECT A INTO :D FROM T\"\nrows = [[\"abc\"]]\n";
    let options = [&MF[..], &["--sql", "openesql"]].concat();
    for usage in ["COMP-5 (4)", "BINARY (4)", "COMP (4)", "COMP-4 (4)"] {
        for way in ways("sqlcode", &source(usage), Some(input), &options) {
            match way.name {
                "java" => assert!(way.refused_with("not supported in Java: GEN-SQLCA of OpenESQL"), "{usage}: {}", way.told),
                _ => assert!(way.shows("abc\nZERO\n"), "{usage} {}: {}{}", way.name, way.out, way.told),
            }
        }
    }
    for usage in ["COMP-5 (8)", "COMP (8)", "COMP-5 (2)", "COMP-4 (2)", "BINARY (2)", "COMP (2)"] {
        for way in ways("sqlcode-wrong-size", &source(usage), Some(input), &options) {
            assert!(way.refused_with("GEN-SQLCA with an own SQLCODE which is not PIC S9(9) BINARY, COMP, COMP-4 or COMP-5"), "{usage} {}: {}{}", way.name, way.out, way.told);
        }
    }
}

/// UBY-034 and UBY-035: what stands between the parentheses is 1 to 16 (HRLHLHPDF40Q; COBCH1803, yam1742953264737; RM/COBOL Language Reference 12, p. 140), or a
/// constant of level 78 with such a number (HRLHLHPDF40R). Anything else is refused before anything runs, and a number is a problem in check.
#[test]
fn numbers_of_bytes_which_cannot_be_hrlhlhpdf40q_yam1742953264737() {
    let mut cases = Vec::new();
    for word in ["COMP", "COMP-4", "BINARY", "COMP-5"] {
        for number in ["0", "17", "-1"] {
            cases.push(("MF", format!("01 N PIC S9(9) {word} ({number})."), format!("USAGE {word} ({number}): the number of bytes has to be from 1 to 16 (HRLHLHPDF40Q, COBCH1803)"), true));
        }
    }
    for (value, shown) in [("17", "17"), ("-1", "-1"), ("0", "0")] {
        cases.push(("MF", format!("78 S VALUE {value}.\n01 N PIC S9(9) COMP (S)."), format!("USAGE COMP ({shown}): the number of bytes has to be from 1 to 16"), true));
    }
    cases.push(("MF", format!("$SET CONSTANT S(17)\n{}", program("01 N PIC S9(9) COMP (S).", "    DISPLAY \"RUNS\"\n    MOVE 5 TO N\n    DISPLAY N")), "USAGE COMP (17): the number of bytes has to be from 1 to 16".into(), true));
    cases.push(("MF", "01 N PIC S9(9) BINARY (17) VALUE 1.".into(), "USAGE BINARY (17): the number of bytes has to be from 1 to 16 (HRLHLHPDF40Q, COBCH1803)".into(), true));
    cases.push(("RM", "01 N PIC S9(9) BINARY (17).".into(), "USAGE BINARY (17): the number of bytes has to be from 1 to 16 (RM/COBOL Language Reference 12, p. 140)".into(), true));
    cases.push(("MF", "01 N PIC S9(9) COMP (S).".into(), "USAGE COMP (S): S is no constant of level 78 with an integer which is described before this entry".into(), false));
    cases.push(("MF", "78 S VALUE \"A\".\n01 N PIC S9(9) COMP-5 (S).".into(), "USAGE COMP-5 (S): S is no constant of level 78 with an integer".into(), false));
    let wrong = parallel::each(&cases, || (), |(), (dialect, items, told, is_sure)| {
        let id: String = items.chars().filter(char::is_ascii_alphanumeric).collect();
        let options = ["--format", "FREE", "--dialect", dialect];
        let source = if items.starts_with("$SET ") { items.clone() } else { program(items, "    DISPLAY \"RUNS\"\n    MOVE 5 TO N\n    DISPLAY N") };
        // Java refuses RM/COBOL as a whole.
        let ways = ways(&format!("number-{dialect}-{id}"), &source, None, &options).into_iter().filter(|w| (*dialect, w.name) != ("RM", "java"));
        let mut wrong: Vec<String> = ways.filter(|w| !w.refused_with(told)).map(|w| format!("{items} {}: {}{}", w.name, w.out, w.told)).collect();
        let (status, found) = check(&format!("number-{dialect}-{id}"), &source, &options);
        let severity = found.iter().find(|(_, t)| t.contains(told.as_str())).map(|(s, _)| s.as_str());
        if severity.is_none() || *is_sure != (status == Some(1) && severity == Some("error")) {
            wrong.push(format!("{items} check: {status:?} {found:?}"));
        }
        wrong
    });
    assert!(wrong.iter().flatten().next().is_none(), "{wrong:#?}");
}

/// UBY-055: 9(5) moved to S9(9) COMP (2) has no DAT006 finding, as the nine digits hold it, and check --for and the ways refuse it with UDT046
/// (HRLHLHPDF40Q).
#[test]
fn a_move_to_a_number_with_fewer_bytes_has_no_truncation_finding_hrlhlhpdf40q() {
    let source = program("01 X PIC 9(5) VALUE 99999.\n01 N PIC S9(9) COMP (2).", "    MOVE X TO N\n    DISPLAY N");
    let at = folder("fewer-bytes-check");
    fs::write(at.join("M.cbl"), &source).unwrap();
    let ids = |extra: &[&str]| -> Vec<(String, String)> {
        let mut arguments = vec!["check", "--json", "--format", "FREE", "--dialect", "MF"];
        arguments.extend_from_slice(extra);
        arguments.push("M.cbl");
        let o = cobaltite(&at, &arguments);
        let all: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", text(&o.stderr)));
        all["diagnostics"].as_array().unwrap().iter().map(|d| (d["id"].as_str().unwrap_or_default().to_string(), d["text"].as_str().unwrap_or_default().to_string())).collect()
    };
    let plain = ids(&[]);
    assert!(plain.iter().all(|(id, _)| id != "DAT006"), "{plain:?}");
    let with_for = ids(&["--for", "run,compile,java"]);
    assert!(with_for.iter().any(|(id, t)| id == "UDT046" && t.contains("has USAGE COMP (2), with fewer bytes than its picture needs")), "{with_for:?}");
    fs::remove_dir_all(&at).unwrap();
}

/// UBY-090: an item with a number of bytes as a parameter that is used is UDT046 with the USAGE as written, COMP (2) and COMP-5 (2)
/// (HRLHLHPDF40Q).
#[test]
fn parameters_with_a_number_of_bytes_show_the_usage_as_written_hrlhlhpdf40q() {
    let source = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 L PIC 9(4) VALUE 1.
PROCEDURE DIVISION.
CALL \"S1\" USING L
CALL \"S2\" USING L
DISPLAY \"RAN\"
STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. S1.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC S9(9) COMP (2).
PROCEDURE DIVISION USING P.
DISPLAY P
GOBACK.
END PROGRAM S1.
IDENTIFICATION DIVISION.
PROGRAM-ID. S2.
DATA DIVISION.
LINKAGE SECTION.
01 P PIC S9(9) COMP-5 (2).
PROCEDURE DIVISION USING P.
DISPLAY P
GOBACK.
END PROGRAM S2.
";
    for way in ways("params-usage", source, None, &MF) {
        for words in ["has USAGE COMP (2), with fewer bytes than its picture needs", "has USAGE COMP-5 (2), with fewer bytes than its picture needs"] {
            assert!(way.refused_with(words), "{}: {}{}", way.name, way.out, way.told);
        }
    }
}

/// UBY-074 to UBY-076: COMP is not binary with COMP"DISPLAY", "PACKED" and "UNPACKED", which DIALECT"RM" sets, nor with MS (HRCDRHCDIR1Z, HRLHLHDMSO01U906), and
/// then a number behind it is an error of the program (COBCH1804, afs1742953264826), at an item and at a group. The remedies run: COMP"BINARY", no number, and
/// BINARY (2), COMP-4 (2) and COMP-5 (2), which none of them changes.
#[test]
fn a_number_behind_comp_which_is_not_binary_afs1742953264826() {
    let source = |set: &str, item: &str, group: &str| {
        let items = format!("01 N PIC S9(4) {item}.\n01 G {group}.\n   05 K PIC S9(4).\n01 L PIC 9(4).");
        let set = if set.is_empty() { String::new() } else { format!("$SET {set}\n") };
        set + &program(&items, "    MOVE LENGTH OF N TO L DISPLAY L\n    MOVE LENGTH OF G TO L DISPLAY L\n    MOVE 7 TO N K\n    IF N = 7 AND K = 7 DISPLAY \"SEVEN\" END-IF")
    };
    let sets = [("COMP\"DISPLAY\"", "COMP\"DISPLAY\"", true), ("COMP\"PACKED\"", "COMP\"PACKED\"", true), ("COMP\"UNPACKED\"", "COMP\"UNPACKED\"", true), ("MS", "MS", false)];
    for (at, (set, with, has_binary)) in sets.into_iter().enumerate() {
        for word in ["COMP", "COMPUTATIONAL"] {
            let told = format!("USAGE {word} (2) with {with}: only a binary item can have a number of bytes, and COMP is none then (COBCH1804, afs1742953264826); remove the number");
            for (item, group) in [(format!("{word} (2)"), "BINARY (2)".to_string()), ("BINARY (2)".into(), format!("{word} (2)"))] {
                let source = source(set, &item, &group);
                for way in ways(&format!("not-binary-{at}"), &source, None, &MF) {
                    assert!(way.refused_with(&told) && way.told.contains("COMP\"BINARY\"") == has_binary, "{set} {item} {group} {}: {}{}", way.name, way.out, way.told);
                }
                let (status, found) = check(&format!("not-binary-{at}"), &source, &MF);
                assert!(status == Some(1) && found.iter().any(|(s, t)| s == "error" && t.contains(&told)), "{set}: {found:?}");
            }
        }
        for word in ["BINARY", "COMP-4", "COMP-5"] {
            for way in ways(&format!("binary-{at}"), &source(set, &format!("{word} (2)"), &format!("{word} (2)")), None, &MF) {
                assert!(way.shows("0002\n0002\nSEVEN\n"), "{set} {word} {}: {}{}", way.name, way.out, way.told);
            }
        }
        if has_binary {
            for way in ways(&format!("comp-binary-{at}"), &source(&format!("{set} COMP\"BINARY\""), "COMP (2)", "COMP (2)"), None, &MF) {
                assert!(way.shows("0002\n0002\nSEVEN\n"), "{set} COMP\"BINARY\" {}: {}{}", way.name, way.out, way.told);
            }
        }
    }
    // The examples of COBCH1803: BINARY(3) is valid, for 9(4) too.
    for way in ways("binary-3", &program("01 N PIC 9(4) BINARY(3).\n01 L PIC 9(4).", "    MOVE LENGTH OF N TO L DISPLAY L"), None, &MF) {
        assert!(way.shows("0003\n"), "{}: {}{}", way.name, way.out, way.told);
    }
    // Programs with DIALECT"RM" do not run; check has the same problem, and none for BINARY (2).
    let (_, found) = check("not-binary-rm", &source("DIALECT\"RM\"", "COMP (2)", "BINARY (2)"), &MF);
    assert!(found.iter().any(|(s, t)| s == "error" && t.contains("USAGE COMP (2) with COMP\"UNPACKED\"")), "{found:?}");
    let (_, found) = check("binary-rm", &source("DIALECT\"RM\"", "BINARY (2)", "BINARY (2)"), &MF);
    assert!(found.iter().all(|(_, t)| !t.contains("number of bytes")), "{found:?}");
}

/// UBY-056: VALUE at a redefinition is refused whatever the two have (HRLHLHPDF40K, HRLHLHPDF40R). The advice names the redefined item where both have the same
/// usage and bytes, and a statement where they do not.
#[test]
fn value_of_a_redefinition_with_a_number_of_bytes_hrlhlhpdf40k_hrlhlhpdf40r() {
    let forms = ["COMP", "COMP-4", "BINARY", "COMP (4)", "COMP-4 (4)", "BINARY (4)"];
    let mut pairs: Vec<(&str, &str, bool)> = forms.iter().flat_map(|a| forms.iter().map(move |b| (*a, *b, true))).collect();
    pairs.extend([("COMP-5", "COMP-5 (4)", true), ("COMP-5 (4)", "COMPUTATIONAL-5 (4)", true), ("COMP", "COMP-5 (4)", false), ("COMP (4)", "COMP-5", false), ("COMP", "COMP (8)", false), ("COMP (4)", "COMP (8)", false)]);
    let wrong = parallel::each(&pairs, || (), |(), (a, b, is_alike)| {
        let id: String = format!("{a}-{b}").chars().filter(|c| *c != ' ' && *c != '(' && *c != ')').collect();
        // A is as long as B can be.
        let source = program(&format!("01 A PIC S9(9) {a}.\n01 B REDEFINES A PIC S9(9) {b} VALUE 5."), "    DISPLAY A");
        let told = "B cannot have VALUE, as it redefines A (HRLHLHPDF40K, HRLHLHPDF40R): leave VALUE out";
        let found = ways(&format!("value-{id}"), &source, None, &MF);
        found.iter().filter(|w| !w.refused_with(told) || w.told.contains("give it to A") != *is_alike).map(|w| format!("{a} / {b} {}: {}{}", w.name, w.out, w.told)).collect::<Vec<_>>()
    });
    assert!(wrong.iter().flatten().next().is_none(), "{wrong:#?}");
}

const COBSQL: &str = "$SET PREPROCESS(cobsql) ENDP\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n    EXEC SQL BEGIN DECLARE SECTION END-EXEC.\n@N@\n01 T PIC X(5).\n    EXEC SQL END DECLARE SECTION END-EXEC.\n01 SQLCA.\n   05 SQLCAID PIC X(8).\n   05 SQLCABC PIC S9(9) COMP-5.\n   05 SQLCODE PIC S9(9) COMP-5.\n   05 SQLERRM.\n      49 SQLERRML PIC S9(4) COMP-5.\n      49 SQLERRMC PIC X(70).\n   05 SQLERRP PIC X(8).\n   05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.\n   05 SQLWARN PIC X(8).\n   05 SQLEXT PIC X(8).\n01 G.\n   05 K PIC S9(9) @U@.\n01 R REDEFINES G PIC X(4).\nPROCEDURE DIVISION.\nMAIN-1.\n    MOVE 7 TO N.\n    EXEC SQL SELECT A INTO :T FROM T1 WHERE B = :N END-EXEC.\n    DISPLAY T \"/\" N.\n    EXEC SQL SELECT B INTO :N FROM T1 WHERE A = :T END-EXEC.\n    DISPLAY N.\n    MOVE 65 TO K.\n    IF R (4:1) = \"A\" DISPLAY \"HIGH FIRST\"\n    ELSE DISPLAY \"LOW FIRST\" END-IF.\n    STOP RUN.\n";
const ANSWERS: &str = "format = 1\n[[sql]]\nstatement = 'SELECT A INTO :T FROM T1 WHERE B = :N'\nwith = { 'N' = 7 }\nrows = [['ABC']]\n[[sql]]\nstatement = 'SELECT B INTO :N FROM T1 WHERE A = :T'\nrows = [[42]]\n";

/// UBY-070, 071, 081, 082 and 083: a binary item with a number of bytes and COBSQL is the point USQ144, as no page tells whether COBSQL makes it COMP-5
/// (fcx1742952535182, wsr1742952511382). COMP-5 (4) is the remedy; `unguaranteed` leaves the item as it is, with a warning; COMP is refused at each level.
#[test]
fn cobsql_and_items_with_a_number_of_bytes_wsr1742952511382() {
    let source = |item: &str, usage: &str| fixed(&COBSQL.replace("@N@", item).replace("@U@", usage));
    let accepted = [&FIXED[..], &["--unspecified", "USQ144=unguaranteed"]].concat();
    for (at, word) in ["COMP", "BINARY", "COMP-4"].into_iter().enumerate() {
        let told = format!("not supported with PREPROCESS(cobsql): N, an item of USAGE {word} (4), as no page tells whether COBSQL converts an item with a number of bytes to COMP-5 (fcx1742952535182, wsr1742952511382); write COMP-5 (4)");
        for (form, item) in [format!("01 N PIC S9(9) {word} (4)."), format!("01 H {word} (4).\n   05 N PIC S9(9).")].into_iter().enumerate() {
            let sized = source(&item, &format!("{word} (4)"));
            for way in ways(&format!("cobsql-{at}-{form}"), &sized, Some(ANSWERS), &FIXED) {
                assert!(way.refused_with(&told) && way.told.contains("USQ144"), "{item} {}: {}{}", way.name, way.out, way.told);
            }
            let (status, found) = check("cobsql", &sized, &[&FIXED[..], &["--for", "run,compile,java"]].concat());
            assert!(status == Some(1) && found.iter().any(|(_, t)| t.contains(&told)), "{item}: {found:?}");
            for way in ways(&format!("cobsql-accepted-{at}-{form}"), &sized, Some(ANSWERS), &accepted) {
                assert!(way.shows("ABC  /+000000007\n+000000042\nHIGH FIRST\n") && way.told.contains("USQ144"), "{item} {}: {}{}", way.name, way.out, way.told);
            }
            let (status, found) = check("cobsql", &sized, &[&accepted[..], &["--for", "run,compile,java"]].concat());
            assert!(status == Some(0) && found.iter().all(|(s, _)| s != "error"), "{item}: {found:?}");
        }
    }
    for way in ways("cobsql-remedy", &source("01 N PIC S9(9) COMP-5 (4).", "COMP-5 (4)"), Some(ANSWERS), &FIXED) {
        assert!(way.shows("ABC  /+0000000007\n+0000000042\nLOW FIRST\n"), "{}: {}{}", way.name, way.out, way.told);
    }
    // COMP beside COMP (4): the first is refused at both levels, in its own words.
    let both = source("01 N PIC S9(9) COMP.", "COMP (4)");
    for (options, has_point) in [(FIXED.to_vec(), true), (accepted, false)] {
        for way in ways("cobsql-both", &both, Some(ANSWERS), &options) {
            assert!(way.refused_with("an item of USAGE COMP, COMP-4 or BINARY, which COBSQL converts to COMP-5 in a way that its pages do not tell alike"), "{}: {}", way.name, way.told);
            assert_eq!(way.told.contains("write COMP-5 (4)"), has_point, "{}: {}", way.name, way.told);
        }
    }
}

/// UBY-070 in a copybook: the point holds there too (wsr1742952511382).
#[test]
fn cobsql_and_a_number_of_bytes_in_a_copybook_wsr1742952511382() {
    let at = folder("cobsql-copy");
    fs::write(at.join("M.cbl"), fixed(&format!("$SET PREPROCESS(cobsql) ENDP\n{}", program("    COPY \"W.cpy\".", "    MOVE 1 TO W\n    DISPLAY W")))).unwrap();
    fs::write(at.join("W.cpy"), fixed("01 W PIC S9(9) BINARY (4).")).unwrap();
    for (level, status) in [(vec![], Some(1)), (vec!["--unspecified", "USQ144=unguaranteed"], Some(0))] {
        let o = cobaltite(&at, &[&["run"][..], &FIXED, &["--preprocess", "-I", "."], &level, &["M.cbl"]].concat());
        assert!(o.status.code() == status && text(&o.stderr).contains("USQ144"), "{level:?}: {}{}", text(&o.stdout), text(&o.stderr));
    }
    fs::remove_dir_all(&at).unwrap();
}

/// UBY-086 to UBY-088: in a SQLCA and an ORACA of the program's own, fields with a number of bytes are read by value at each level, as those of COMP, and the bytes of
/// the area are refused in the words of today; so is a SQLDA (wsr1742952511382; dbcsql of Server Express 4.0 SP2). COMP-5 (4) in the area runs.
#[test]
fn areas_of_cobsql_with_a_number_of_bytes_wsr1742952511382() {
    let areas = |usage: &str| {
        format!(
            "01 SQLCA.\n   05 SQLCAID PIC X(8).\n   05 SQLCABC PIC S9(9) {usage} VALUE 136.\n   05 SQLCODE PIC S9(9) {usage} VALUE 7.\n   05 SQLERRM.\n      49 SQLERRML PIC S9(4) COMP-5 VALUE 0.\n      49 SQLERRMC PIC X(70).\n   05 SQLERRP PIC X(8).\n\
             \x20  05 SQLERRD OCCURS 6 TIMES PIC S9(9) {usage} VALUE 3.\n   05 SQLWARN PIC X(8).\n   05 SQLEXT PIC X(8).\n01 ORACA.\n   05 ORACAID PIC X(8).\n   05 ORASTXTF PIC S9(9) {usage} VALUE 2.\n01 X PIC X(20)."
        )
    };
    let source = |usage: &str, statement: &str| fixed(&format!("$SET PREPROCESS(cobsql) ENDP\n{}", program(&areas(usage), statement)));
    let accepted = [&FIXED[..], &["--unspecified", "USQ144=unguaranteed"]].concat();
    for (at, word) in ["COMP", "COMP-4", "BINARY"].into_iter().enumerate() {
        for options in [FIXED.to_vec(), accepted.clone()] {
            let by_value = source(&format!("{word} (4)"), "    DISPLAY SQLCODE SQLERRD (3) ORASTXTF");
            for way in ways(&format!("area-value-{at}"), &by_value, None, &options) {
                assert!(way.shows("+000000007+000000003+000000002\n"), "{word} {}: {}{}", way.name, way.out, way.told);
            }
            for (statement, area) in [("    MOVE SQLCA TO X", "SQLCA"), ("    DISPLAY ORACA", "ORACA")] {
                for way in ways(&format!("area-bytes-{at}"), &source(&format!("{word} (4)"), statement), None, &options) {
                    assert!(way.refused_with(&format!("the bytes of {area}, which holds binary items that COBSQL converts to COMP-5")), "{word} {statement} {}: {}{}", way.name, way.out, way.told);
                }
            }
            let sqlda = fixed(&format!("$SET PREPROCESS(cobsql) ENDP\n{}", program(&format!("01 SQLDA.\n   05 SQLN PIC S9(9) {word} (4) VALUE 1."), "    DISPLAY SQLN")));
            for way in ways(&format!("area-sqlda-{at}"), &sqlda, None, &options) {
                assert!(way.refused_with("the SQLDA, whose binary items COBSQL converts"), "{word} {}: {}{}", way.name, way.out, way.told);
            }
        }
    }
    for way in ways("area-remedy", &source("COMP-5 (4)", "    MOVE SQLCA TO X\n    DISPLAY SQLCODE\n    DISPLAY \"RAN\""), None, &FIXED) {
        assert!(way.shows("+0000000007\nRAN\n"), "{}: {}{}", way.name, way.out, way.told);
    }
}

/// UBY-072, 073, 083, 084 and 085: the length at the start of a buffer of CALL "SQLADR" with a number of bytes is the point USQ145, and COMP-5 (2) runs. Without a
/// number it is USQ053, which no level accepts (Pro*COBOL Programmer's Guide 19c, F.1.2, GUID-5EBBE48C).
#[test]
fn a_length_for_sqladr_with_a_number_of_bytes_guid_5ebbe48c() {
    let source = |usage: &str| fixed(&program(&format!("01 BF.\n   05 VL PIC S9(4) {usage}.\n   05 VT PIC X(10).\n01 AD PIC S9(9) COMP-5."), "    CALL \"SQLADR\" USING BF AD\n    DISPLAY \"RAN\""));
    let options = [&FIXED[..], &["--sql", "oracle"]].concat();
    let accepted = [&options[..], &["--unspecified", "USQ145=unguaranteed", "--unspecified", "USQ053=unguaranteed"]].concat();
    for (at, word) in ["COMP", "BINARY", "COMP-4"].into_iter().enumerate() {
        let told = format!("not supported: the buffer BF of CALL \"SQLADR\" begins with VL, which is {word} (2) (big-endian) here, and no page tells whether the precompiler makes it COMP-5, the order in which SQLLIB reads a length (19c, F.1.2, GUID-5EBBE48C); write COMP-5 (2)");
        for way in ways(&format!("sqladr-{at}"), &source(&format!("{word} (2)")), None, &options) {
            assert!(way.refused_with(&told) && way.told.contains("USQ145"), "{word} {}: {}{}", way.name, way.out, way.told);
        }
        let (status, found) = check("sqladr", &source(&format!("{word} (2)")), &[&options[..], &["--for", "run,compile,java"]].concat());
        assert!(status == Some(1) && found.iter().any(|(_, t)| t.contains(&told)), "{word}: {found:?}");
        for way in ways(&format!("sqladr-accepted-{at}"), &source(&format!("{word} (2)")), None, &accepted) {
            assert!(way.shows("RAN\n") && way.told.contains("USQ145"), "{word} {}: {}{}", way.name, way.out, way.told);
        }
        let (status, found) = check("sqladr", &source(&format!("{word} (2)")), &[&accepted[..], &["--for", "run,compile,java"]].concat());
        assert!(status == Some(0) && found.iter().all(|(s, _)| s != "error"), "{word}: {found:?}");
        for way in ways(&format!("sqladr-plain-{at}"), &source(word), None, &accepted) {
            assert!(way.refused_with("begins with VL, which is COMP (big-endian) here") && way.told.contains("USQ053"), "{word} {}: {}{}", way.name, way.out, way.told);
        }
    }
    for way in ways("sqladr-remedy", &source("COMP-5 (2)"), None, &options) {
        assert!(way.shows("RAN\n"), "{}: {}{}", way.name, way.out, way.told);
    }
}

/// UBY-077: COMP5=YES of Pro*COBOL and an item with a number of bytes stays refused, as no page tells what the precompiler writes for it (Getting Started for Windows
/// 10.2, A96113-04, 2-2); COMP-5 (2) runs.
#[test]
fn comp5_and_items_with_a_number_of_bytes_a96113_04() {
    let source = |usage: &str| fixed(&program(&format!("01 N PIC S9(4) {usage}."), "    MOVE 1 TO N\n    IF N = 1 DISPLAY \"ONE\" END-IF"));
    let options = [&FIXED[..], &["--sql", "oracle", "--precompiler-option", "COMP5=YES"]].concat();
    for (at, word) in ["COMP", "COMP-4", "BINARY"].into_iter().enumerate() {
        for way in ways(&format!("comp5-{at}"), &source(&format!("{word} (2)")), None, &options) {
            assert!(way.refused_with("N, whose USAGE COMP, COMP-4 or BINARY a directive or a number of bytes makes another one, with COMP5=YES of Pro*COBOL"), "{word} {}: {}{}", way.name, way.out, way.told);
        }
    }
    for way in ways("comp5-remedy", &source("COMP-5 (2)"), None, &options) {
        assert!(way.shows("ONE\n"), "{}: {}{}", way.name, way.out, way.told);
    }
}

/// UBY-078 and UBY-079: the graph has the usage of the word, and the id of a method the number, by which two methods can differ (HRLHLHPDF40Q;
/// docs/ai/graph-export/README.md).
#[test]
fn the_graph_of_items_with_a_number_of_bytes_hrlhlhpdf40q() {
    let at = folder("graph");
    let lines = graph(&at, &program("01 A PIC S9(9) COMP (4).\n01 B PIC S9(9) BINARY (8).\n01 C PIC S9(9) COMP-5 (4).\n01 D PIC S9(9) COMP.", "    MOVE 1 TO A B C D\n    DISPLAY A B C D"));
    let items: Vec<(String, String, u64)> = lines
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|v| v["type"] == "node" && v["labels"][0] == "DataItem")
        .map(|v| v["properties"].clone())
        .map(|p| (p["name"].as_str().unwrap().to_string(), p["usage"].as_str().unwrap().to_string(), p["length"].as_u64().unwrap()))
        .collect();
    for (name, usage, length) in [("A", "binary", 4), ("B", "binary", 8), ("C", "native-binary", 4), ("D", "binary", 4)] {
        assert!(items.contains(&(name.to_string(), usage.to_string(), length)), "{name}: {items:?}");
    }
    let method = |usage: &str| format!("METHOD-ID. SHOW.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC S9(9) {usage}.\nPROCEDURE DIVISION USING BY VALUE P.\n    GOBACK.\nEND METHOD.\n");
    let class = format!("CLASS-ID. CLS.\nOBJECT.\nPROCEDURE DIVISION.\n{}{}{}{}END OBJECT.\nEND CLASS CLS.\n", method("COMP (4)"), method("COMP (8)"), method("COMP"), method("COMP-5 (2)"));
    let lines = graph(&at, &class);
    for id in ["BINARY(4))", "BINARY(8))", "BINARY)", "COMP-5(2))"] {
        assert!(lines.contains(&format!("S9(9):{id}")), "{id}: {lines}");
    }
    fs::remove_dir_all(&at).unwrap();
}

/// UBY-097: BINARY (4) is there from 2.3 on, and COMP (4) from 4.0 on (HRLHLHPDF40Q of the versions): parsed at every release; with
/// --strict refused before it runs with the warning that it came later, as the other syntax of a later release.
#[test]
fn releases_without_a_number_of_bytes_hrlhlhpdf40q() {
    let at = folder("releases");
    for (dialect, usage, release) in [("MF:VC-2.2", "BINARY (4)", "2.3"), ("MF:VC-2.3", "BINARY (4)", ""), ("MF:VC-3.0", "COMP (4)", "4.0"), ("MF:VC-4.0", "COMP (4)", "")] {
        fs::write(at.join("M.cbl"), program(&format!("01 N PIC S9(9) {usage}."), "    MOVE 1 TO N\n    DISPLAY N")).unwrap();
        // The storage rules of 3.0 and later are not known as a built-in release: the rules of MF are given beside the dialect.
        let rules: &[&str] = if dialect == "MF:VC-3.0" || dialect == "MF:VC-4.0" { &["--rules", "MF"] } else { &[] };
        let options: Vec<&str> = [&["run", "--format", "FREE", "--dialect", dialect][..], rules, &["M.cbl"]].concat();
        let o = cobaltite(&at, &options);
        assert_eq!(o.status.code(), Some(0), "{dialect} {usage}: {}{}", text(&o.stdout), text(&o.stderr));
        if !release.is_empty() {
            let strict: Vec<&str> = [&[options[0], "--strict"][..], &options[1..]].concat();
            let o = cobaltite(&at, &strict);
            let told = format!("does not have this usage operand, which came with Visual COBOL and Enterprise Developer {release}");
            assert!(o.status.code() == Some(1) && o.stdout.is_empty() && text(&o.stderr).contains(&told), "{dialect} {usage} --strict: {}{}", text(&o.stdout), text(&o.stderr));
        }
    }
    fs::remove_dir_all(&at).unwrap();
}

/// UBY-020 (second part): a number which differs from the table of its word is used by the layout, the graph, a group MOVE and Java,
/// so a place which asks the word alone turns this red (HRLHLHPDF40Q): S9(9) COMP (8) has 8 bytes where the table has 4, and
/// S9(4) COMP-5 (4) has 4 where the table has 2; COMP-5 (8) holds 4294967296 which 4 bytes do not.
#[test]
fn a_number_which_differs_from_the_table_is_used_everywhere_hrlhlhpdf40q() {
    let source = program(
        "01 N PIC S9(4) COMP-5 (4) VALUE 7.\n01 M PIC S9(9) COMP (8).\n01 G COMP (8).\n   05 G1 PIC 9(4).\n   05 G2 PIC 9(4) BINARY.\n01 X REDEFINES G PIC X(16).\n01 L PIC 9(4).\n01 C5 PIC S9(9) COMP-5 (8) VALUE 4294967296.\n01 E PIC -(17)9.",
        "    MOVE LENGTH OF N TO L DISPLAY L\n    MOVE LENGTH OF M TO L DISPLAY L\n    MOVE LENGTH OF G TO L DISPLAY L\n    MOVE LENGTH OF G1 TO L DISPLAY L\n    MOVE LENGTH OF G2 TO L DISPLAY L\n    MOVE LENGTH OF X TO L DISPLAY L\n    MOVE 7 TO G1\n    MOVE 8 TO G2\n    MOVE C5 TO E DISPLAY E",
    );
    let out = format!("0004\n0008\n0016\n0008\n0008\n0016\n{:>18}\n", "4294967296");
    for way in ways("unlike-table", &source, None, &MF) {
        assert!(way.shows(&out), "{}: {}{}", way.name, way.out, way.told);
    }
    let (status, found) = check("unlike-table", &source, &MF);
    assert!(status == Some(0) && found.iter().all(|(s, _)| s != "error"), "{status:?}: {found:?}");
    let at = folder("unlike-table-graph");
    let lines = graph(&at, &source);
    let items: Vec<(String, u64)> = lines
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|v| v["type"] == "node" && v["labels"][0] == "DataItem")
        .map(|v| {
            let p = v["properties"].clone();
            (p["name"].as_str().unwrap_or_default().to_string(), p["length"].as_u64().unwrap_or(0))
        })
        .collect();
    for (name, length) in [("N", 4), ("M", 8), ("G", 16), ("G1", 8), ("G2", 8), ("X", 16), ("C5", 8)] {
        assert!(items.contains(&(name.to_string(), length)), "{name} {length}: {items:?}");
    }
    fs::remove_dir_all(&at).unwrap();
}

/// P7: the refusal of a GnuCOBOL item of COMP-X names the usage as the program writes it, not the Rust word CompX (the 631
/// generated programs told by Changed-results: GC).
#[test]
fn a_refused_comp_x_item_of_gnucobol_names_the_usage_as_written_hrlhlhpdf40q() {
    let source = program("01 A PIC 9(4) COMP-X.", "    MOVE 1 TO A\n    DISPLAY A");
    let options = ["--format", "FREE", "--dialect", "GC"];
    for way in ways("gc-comp-x", &source, None, &options) {
        assert!(way.refused_with("not supported: A has USAGE COMP-X") && !way.told.contains("CompX"), "{}: {}{}", way.name, way.out, way.told);
    }
}

/// P7: COMP by the rule storage.comp = "decimal" is not binary, so a number behind it is COBCH1804 naming the rule, not MS; COMP"BINARY"
/// gives the binary item back (afs1742953264826).
#[test]
fn comp_decimal_by_the_rule_refuses_a_number_naming_the_rule_afs1742953264826() {
    let at = folder("comp-decimal");
    fs::write(at.join("rules.toml"), "format = 1\nname = 'dec'\nextends = ['MF']\n[storage]\ncomp = \"decimal\"\n").unwrap();
    let wrote = |source: &str| {
        fs::write(at.join("M.cbl"), source).unwrap();
        ways_in(&at, &["--format", "FREE", "--dialect", "MF", "--rules", "rules.toml"], true)
    };
    let told = "USAGE COMP (2) with storage.comp = \"decimal\": only a binary item can have a number of bytes, and COMP is none then (COBCH1804, afs1742953264826); remove the number, or give COMP\"BINARY\"; BINARY (2) is binary with every directive";
    for way in wrote(&program("01 N PIC S9(4) COMP (2).", "    MOVE 7 TO N\n    DISPLAY N")) {
        assert!(way.refused_with(told) && !way.told.contains(" with MS"), "{}: {}{}", way.name, way.out, way.told);
    }
    let remedy = format!("$SET COMP\"BINARY\"\n{}", program("01 N PIC S9(4) COMP (2).", "    MOVE 7 TO N\n    DISPLAY N"));
    for way in wrote(&remedy) {
        assert!(way.shows("+0007\n"), "{}: {}{}", way.name, way.out, way.told);
    }
    fs::remove_dir_all(&at).unwrap();
}

/// docs/using/other-results.md, in the three languages: what it says of COBSQL, CALL "SQLADR" and a COMP which is not binary has the words of the
/// messages above, and its examples and remedies run (wsr1742952511382, GUID-5EBBE48C, afs1742953264826).
#[test]
fn guide_on_a_number_of_bytes_wsr1742952511382_guid_5ebbe48c_afs1742953264826() {
    let pages = [include_str!("../../../docs/using/other-results.md"), include_str!("../../../docs/zh/using/other-results.md"), include_str!("../../../docs/ja/using/other-results.md")];
    let cobsql_told = "not supported with PREPROCESS(cobsql): N, an item of USAGE COMP (4), as no page tells whether COBSQL converts an item with a number of bytes to COMP-5 (fcx1742952535182, wsr1742952511382); write COMP-5 (4)";
    let sqladr_told = "not supported: the buffer BF of CALL \"SQLADR\" begins with VL, which is COMP (2) (big-endian) here, and no page tells whether the precompiler makes it COMP-5, the order in which SQLLIB reads a length (19c, F.1.2, GUID-5EBBE48C); write COMP-5 (2)";
    let comp_told = "USAGE COMP (2) with COMP\"DISPLAY\": only a binary item can have a number of bytes, and COMP is none then (COBCH1804, afs1742953264826); remove the number, or give COMP\"BINARY\"; BINARY (2) is binary with every directive";
    for page in pages {
        for words in [cobsql_told, sqladr_told, comp_told, "USQ144=unguaranteed", "USQ145=unguaranteed", "COMP-5 (4)", "COMP-5 (2)", "COBCH1804", "BINARY (2)", "COMP\"BINARY\"", "COMP-X", "CompX"] {
            assert!(page.contains(words), "{words}");
        }
    }
    let block = |kind: &str, has: &str| -> String {
        let of = pages.map(|p| p.replace('\r', "").split(&format!("```{kind}\n")).skip(1).map(|b| b.split("```").next().unwrap().to_string()).find(|b| b.contains(has)).unwrap_or_else(|| panic!("no {has}")));
        assert!(of[0] == of[1] && of[0] == of[2]);
        of[0].clone()
    };
    // UBY-074: COMP (2) with COMP"DISPLAY" is COBCH1804; BINARY (2) and COMP"BINARY" run.
    let comp = block("cobol", "COMP\"DISPLAY\"");
    for way in ways("guide-comp", &comp, None, &FIXED) {
        assert!(way.refused_with(comp_told), "{}: {}{}", way.name, way.out, way.told);
    }
    for source in [comp.replace("COMP (2)", "BINARY (2)"), comp.replace("$SET COMP\"DISPLAY\"", "$SET COMP\"BINARY\"")] {
        for way in ways("guide-comp-remedy", &source, None, &FIXED) {
            assert!(way.shows("+0007\n"), "{}: {}{}", way.name, way.out, way.told);
        }
    }
    // UBY-070: COBSQL with COMP (4), its remedy COMP-5 (4) and USQ144=unguaranteed.
    let cobsql = block("cobol", "PREPROCESS(cobsql)");
    for way in ways("guide-cobsql", &cobsql, None, &FIXED) {
        assert!(way.refused_with(cobsql_told), "{}: {}{}", way.name, way.out, way.told);
    }
    for way in ways("guide-cobsql-remedy", &cobsql.replace("COMP (4)", "COMP-5 (4)"), None, &FIXED) {
        assert!(way.shows("+0000000007\n"), "{}: {}{}", way.name, way.out, way.told);
    }
    let accepted = [&FIXED[..], &["--unspecified", "USQ144=unguaranteed"]].concat();
    for way in ways("guide-cobsql-accepted", &cobsql, None, &accepted) {
        assert!(way.shows("+000000007\n") && way.told.contains("USQ144"), "{}: {}{}", way.name, way.out, way.told);
    }
    // UBY-072: CALL "SQLADR" with COMP (2), its remedy COMP-5 (2) and USQ145=unguaranteed.
    let sqladr = block("cobol", "CALL \"SQLADR\"");
    let options = [&FIXED[..], &["--sql", "oracle"]].concat();
    for way in ways("guide-sqladr", &sqladr, None, &options) {
        assert!(way.refused_with(sqladr_told), "{}: {}{}", way.name, way.out, way.told);
    }
    for way in ways("guide-sqladr-remedy", &sqladr.replace("COMP (2)", "COMP-5 (2)"), None, &options) {
        assert!(way.shows("RAN\n"), "{}: {}{}", way.name, way.out, way.told);
    }
    let accepted = [&options[..], &["--unspecified", "USQ145=unguaranteed"]].concat();
    for way in ways("guide-sqladr-accepted", &sqladr, None, &accepted) {
        assert!(way.shows("RAN\n") && way.told.contains("USQ145"), "{}: {}{}", way.name, way.out, way.told);
    }
}

/// P7, return: other dialects keep the USAGE as written and the messages of before. IBM and GnuCOBOL have no number of bytes,
/// so `BINARY (4)`, `BINARY(4)`, `COMP-4 (4)` and `COMP-5 (4)` stay unknown in their written form (not "USAGE COMP (4)"), and 17 or a
/// name keeps "not supported: USAGE ..., with its number of bytes", without the RM/COBOL page. Another usage with parentheses,
/// `SQL TYPE IS LONG-VARBINARY(5)`, keeps its old message too. Ours: the number of bytes is of Micro Focus and RM/COBOL only.
#[test]
fn other_dialects_and_parenthesized_usages_keep_the_text_of_before() {
    for dialect in ["IBM", "GC"] {
        let options = ["--format", "FREE", "--dialect", dialect];
        let mut cases: Vec<(String, String, String)> = Vec::new();
        for usage in ["BINARY (4)", "BINARY(4)", "COMP-4 (4)", "COMP-5 (4)"] {
            let told = format!("the rules of {dialect} do not tell the size of USAGE {usage}");
            cases.push((format!("01 N PIC 9(4) {usage}."), told, "    DISPLAY N".into()));
        }
        for (usage, shown) in [("BINARY (17)", "BINARY (17)"), ("BINARY (S)", "BINARY (S)"), ("COMP-4 (0)", "COMP-4 (0)")] {
            let told = format!("not supported: USAGE {shown}, with its number of bytes");
            cases.push((format!("01 N PIC 9(4) {usage}."), told, "    DISPLAY N".into()));
        }
        cases.push(("01 L SQL TYPE IS LONG-VARBINARY(5).".into(), "not supported: USAGE SQL TYPE IS LONG-VARBINARY(5), with its number of bytes".into(), "    DISPLAY \"A\"".into()));
        for (i, (items, told, statements)) in cases.iter().enumerate() {
            let source = program(items, statements);
            let name = format!("other-{dialect}-{i}");
            for way in ways(&name, &source, None, &options) {
                assert!(way.refused_with(told), "{dialect} {items} {}: {}{}", way.name, way.out, way.told);
            }
            let (status, found) = check(&name, &source, &options);
            assert!(status == Some(0) && found.iter().all(|(s, _)| s != "error") && found.iter().any(|(_, t)| t.contains(told.as_str())), "{dialect} {items}: {status:?} {found:?}");
        }
    }
    // Micro Focus: the message names the USAGE as the program writes it, BINARY (4) and COMP-4 (4), not COMP (4) (UBY-100).
    for usage in ["BINARY (4)", "COMP-4 (4)"] {
        let source = program(&format!("01 N PIC X(4) {usage}."), "    DISPLAY N");
        let told = format!("USAGE {usage} needs a numeric picture, not X(4)");
        let name = format!("mf-written-{}", usage.chars().filter(char::is_ascii_alphanumeric).collect::<String>());
        for way in ways(&name, &source, None, &MF) {
            assert!(way.refused_with(&told), "MF {usage} {}: {}{}", way.name, way.out, way.told);
        }
        let (status, found) = check(&name, &source, &MF);
        assert!(status == Some(1) && found.iter().any(|(s, t)| s == "error" && t.contains(&told)), "MF {usage}: {status:?} {found:?}");
    }
}

/// P7, return: a rule file extending MF with `storage.binary given-bytes = false`, or with syntax MF and no such rule, has no
/// number of bytes. BINARY (4) and COMP (4) stay unknown as written (`the rules of own do not tell the size of USAGE BINARY (4)`),
/// check exits 0, and 17, S or a name keep `not supported: USAGE ..., with its number of bytes`; no COBCH1804 for COMP (4).
#[test]
fn a_rule_file_without_the_number_of_bytes_keeps_the_text_of_before_hrlhlhpdf40q() {
    let false_rule = "format = 1\nname = 'own'\nextends = ['MF']\n[storage.binary]\ngiven-bytes = false\n";
    let none_rule = "format = 1\nname = 'odd'\nsyntax = 'MF'\n";
    let cases = [
        ("own.toml", false_rule, "01 N PIC 9(4) BINARY (4).", "the rules of own do not tell the size of USAGE BINARY (4)"),
        ("own.toml", false_rule, "01 N PIC 9(4) COMP (4).", "the rules of own do not tell the size of USAGE COMP (4)"),
        ("own.toml", false_rule, "01 N PIC 9(4) BINARY (17).", "not supported: USAGE BINARY (17), with its number of bytes"),
        ("own.toml", false_rule, "01 N PIC 9(4) BINARY (S).", "not supported: USAGE BINARY (S), with its number of bytes"),
        ("odd.toml", none_rule, "01 N PIC 9(4) BINARY (4).", "the rules of odd do not tell the size of USAGE BINARY (4)"),
    ];
    for (i, (file, rules, items, told)) in cases.iter().enumerate() {
        let at = folder(&format!("given-bytes-false-{i}"));
        fs::write(at.join(file), rules).unwrap();
        let source = program(items, "    DISPLAY N");
        fs::write(at.join("M.cbl"), &source).unwrap();
        let options = ["--format", "FREE", "--dialect", "MF", "--rules", file];
        // The rule file with no extends has no rules for a run: its check message is compared alone.
        if *file == "own.toml" {
            for way in ways_in(&at, &options, true) {
                assert!(way.refused_with(told), "{items} {}: {}{}", way.name, way.out, way.told);
            }
        }
        fs::write(at.join("M.cbl"), &source).unwrap();
        let o = cobaltite(&at, &[&["check", "--json"][..], &options, &["M.cbl"]].concat());
        assert_eq!(o.status.code(), Some(0), "{items}: {}", text(&o.stderr));
        let all: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{items}: {e}: {}", text(&o.stderr)));
        let found: Vec<(&str, &str)> = all["diagnostics"].as_array().unwrap().iter().map(|d| (d["severity"].as_str().unwrap_or_default(), d["text"].as_str().unwrap_or_default())).collect();
        assert!(found.iter().all(|(s, _)| *s != "error") && found.iter().any(|(_, t)| t.contains(told)), "{items}: {found:?}");
        fs::remove_dir_all(&at).unwrap();
    }
}

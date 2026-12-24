//! Compares record layouts for GnuCOBOL with where its programs have the data.
//!
//!     cargo run --release -p cobaltite-semantics --example compare_layouts -- \
//!         [--cobc <path>] [--seed <n>] [--programs <n>] [--std <name>] [--rules <names>] [--words default]
//!
//! The first program has an item of each kind in a record of its own. The others
//! have random records with groups, tables, REDEFINES and SYNCHRONIZED. Some end with
//! an OCCURS DEPENDING ON; of those only the places are compared, as cobc has errors in
//! their length, see docs/dialects/gnucobol-layout.md. Each is compiled and executed, and tells the address and length of all its items.
//!
//! `--std ibm --rules GC,GC+IBM` compares other rules with what cobc does with
//! `-std=ibm`.
//!
//! `--words default` gives cobc the reserved words of `-std=default` instead of those of the
//! `-std`, as `cobol85` and `xopen` do not have `ADDRESS OF`. Which usages are tried still
//! depends on the `-std`.
//!
//! Without `--cobc`, `cobc` has to be on the path. On Windows it may need
//! `COB_CONFIG_DIR` as well.

use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::sync::Arc;

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{analyze, Options, Rules};

const KINDS: &[&str] = &[
    "PIC X", "PIC X(3)", "PIC 9(5)", "PIC S9(5) SIGN LEADING SEPARATE", "PIC ZZ,ZZ9.99", "PIC N(3)", "PIC 1(9)",
    "PIC 1(9) BIT", "PIC 9 COMP", "PIC S99 COMP", "PIC 9(3) COMP", "PIC S9(4) BINARY", "PIC S9(5) COMP",
    "PIC 9(9) COMP-4", "PIC 9(10) COMP", "PIC S9(18) COMP", "PIC 9(2)P(4) COMP", "PIC 99V9(3) COMP", "PIC 9(2) COMP-5",
    "PIC S9(5) COMP-5", "PIC X COMP-5", "PIC XX COMP-5", "PIC X(3) COMP-5", "PIC X(4) COMP-5", "PIC X(5) COMP-5",
    "PIC X(8) COMP-5", "PIC X COMP-X", "PIC X(3) COMP-X", "PIC X(4) COMP-X", "PIC X(8) COMP-X", "PIC X(9) COMP-X",
    "PIC 9(2) COMP-X", "PIC 9(5) COMP-X", "PIC 9(7) COMP-X", "PIC 9(8) COMP-X", "PIC 9(12) COMP-X", "PIC 9(18) COMP-X",
    "PIC 9(5) COMP-N", "PIC X(3) COMP-N", "PIC S9(5) COMP-3", "PIC S9(6) COMP-3", "PIC 9(5) COMP-6", "PIC 9(4) COMP-6",
    "COMP-1", "COMP-2", "INDEX", "POINTER", "PROGRAM-POINTER", "BINARY-CHAR", "BINARY-SHORT", "BINARY-INT",
    "BINARY-LONG", "BINARY-DOUBLE", "BINARY-LONG-LONG", "SIGNED-SHORT", "SIGNED-INT", "UNSIGNED-SHORT",
    "UNSIGNED-INT", "FLOAT-SHORT", "FLOAT-LONG", "FLOAT-DECIMAL-16", "FLOAT-DECIMAL-34",
];

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
}

struct Records<'a> {
    /// Those of [`KINDS`] which the compiler has.
    all: &'a [&'static str],
    data: String,
    /// Each with its record, and the number of subscripts it needs.
    items: Vec<(String, String, usize)>,
    /// Those which end with an OCCURS DEPENDING ON.
    of_any_length: Vec<String>,
}

impl<'a> Records<'a> {
    fn new(all: &'a [&'static str]) -> Records<'a> {
        Records { all, data: String::new(), items: Vec::new(), of_any_length: Vec::new() }
    }

    fn name(&mut self, record: Option<&str>, subscripts: usize) -> String {
        let name = format!("I{}", self.items.len());
        self.items.push((name.clone(), record.unwrap_or(&name).to_string(), subscripts));
        name
    }

    fn kinds(&mut self) {
        for kind in self.all {
            for sync in ["", " SYNC"] {
                let record = self.name(None, 0);
                let [a, b, c] = [(); 3].map(|_| self.name(Some(&record), 0));
                writeln!(self.data, "01 {record}.\n02 {a} PIC X.\n02 {b} {kind}{sync}.\n02 {c} PIC X.").unwrap();
            }
        }
    }

    fn record(&mut self, r: &mut Random) {
        let record = self.name(None, 0);
        writeln!(self.data, "01 {record}{}.", if r.one_in(6) { " SYNC" } else { "" }).unwrap();
        self.children(r, &record, 2, 0);
        if r.one_in(3) {
            let name = self.name(Some(&record), 1);
            let kind = self.all[r.below(self.all.len() as u64) as usize];
            let sync = if r.one_in(2) { " SYNC" } else { "" };
            writeln!(self.data, "02 {name} {kind}{sync} OCCURS 1 TO 4 DEPENDING ON N.").unwrap();
            self.of_any_length.push(record);
        }
    }

    fn children(&mut self, r: &mut Random, record: &str, level: usize, subscripts: usize) {
        // One which can be redefined by the next.
        let mut before: Option<String> = None;
        for _ in 0..1 + r.below(4) {
            let redefined = before.clone().filter(|_| r.one_in(4));
            let occurs = if redefined.is_none() && subscripts < 3 && r.one_in(4) { 1 + r.below(4) } else { 0 };
            let subscripts = subscripts + (occurs > 0) as usize;
            let name = self.name(Some(record), subscripts);
            write!(self.data, "{level:02} {name}").unwrap();
            if let Some(b) = &redefined {
                write!(self.data, " REDEFINES {b}").unwrap();
            }
            let group = level < 5 && r.one_in(3);
            if !group {
                write!(self.data, " {}", self.all[r.below(self.all.len() as u64) as usize]).unwrap();
            }
            if r.one_in(if group { 8 } else { 2 }) {
                self.data.push_str(" SYNC");
            }
            if occurs > 0 {
                write!(self.data, " OCCURS {occurs}").unwrap();
            }
            self.data.push_str(".\n");
            if group {
                self.children(r, record, level + 1, subscripts);
            }
            if redefined.is_none() {
                before = (occurs == 0).then_some(name);
            }
        }
    }

    fn program(&self) -> String {
        let mut s = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 PTR POINTER.\n01 AT-NUMBER REDEFINES PTR BINARY-DOUBLE UNSIGNED.\n01 AT-START BINARY-DOUBLE UNSIGNED.\n\
             01 D PIC 9(9).\n01 L PIC 9(9).\n01 N PIC 9 VALUE 4.\n{}PROCEDURE DIVISION.\n",
            self.data
        );
        for (name, record, subscripts) in &self.items {
            let ones = if *subscripts > 0 { format!("({})", vec!["1"; *subscripts].join(" ")) } else { String::new() };
            if name == record {
                writeln!(s, "SET PTR TO ADDRESS OF {name}\nMOVE AT-NUMBER TO AT-START").unwrap();
            }
            writeln!(
                s,
                "SET PTR TO ADDRESS OF {name}{ones}\nCOMPUTE D = AT-NUMBER - AT-START\n\
                 MOVE LENGTH OF {name} TO L\nDISPLAY \"{name} \" D \" \" L"
            )
            .unwrap();
        }
        s + "STOP RUN.\n"
    }
}

/// The configuration of cobc for the programs: that of the `-std`, but DISPLAY does not go to
/// the screen, as it does with `acu` and `realia`. The words of the program which finds the
/// places are added with `-freserved`, as those of the `-std` can make other usages of words
/// such as `COMP`, as with `gcos`. `cobol85` and `xopen` do not have `ADDRESS OF`, which only
/// the default words give them: theirs differ from these only in what they reserve.
fn configuration(folder: &Path, std: &str, default_words: bool) -> String {
    let words = if default_words { "reserved-words: default\n" } else { "" };
    let text = format!("include \"{std}.conf\"\nname: \"{std}, measured\"\nconsole-is-crt: no\n{words}");
    std::fs::write(folder.join("measured.conf"), text).expect("a configuration");
    "-conf=measured.conf".to_string()
}

/// Whether cobc with this `-std` has an item of this kind.
fn has_kind(cobc: &str, std: &str, folder: &Path, kind: &str) -> bool {
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. K.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X {kind}.\nPROCEDURE DIVISION.\nSTOP RUN.\n");
    std::fs::write(folder.join("k.cob"), source).expect("a program");
    let checked = Command::new(cobc).args(["-fsyntax-only", "-free", "-w", &format!("-std={std}"), "k.cob"]).current_dir(folder).output();
    checked.is_ok_and(|o| o.status.success())
}

/// The offset and length of each item, by its name.
fn run(cobc: &str, conf: &str, folder: &Path, source: &str) -> Result<HashMap<String, (u64, u64)>, String> {
    std::fs::write(folder.join("p.cob"), source).map_err(|e| e.to_string())?;
    let program = folder.join(format!("p{}", std::env::consts::EXE_SUFFIX));
    let compiled = Command::new(cobc)
        .args(["-x", "-free", "-w", "-flarger-redefines=ok", conf, "-freserved=BINARY-DOUBLE", "-freserved=UNSIGNED", "-o"])
        .arg(&program)
        .arg("p.cob")
        .current_dir(folder)
        .output()
        .map_err(|e| format!("{cobc}: {e}"))?;
    if !compiled.status.success() {
        return Err(String::from_utf8_lossy(&compiled.stderr).into_owned());
    }
    let output = Command::new(&program).stdin(std::process::Stdio::null()).output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("the program failed: {}", String::from_utf8_lossy(&output.stderr)));
    }
    let mut found = HashMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let [name, offset, length] = line.split_whitespace().collect::<Vec<_>>()[..] else {
            return Err(format!("unexpected output: {line}"));
        };
        let number = |t: &str| t.parse::<u64>().map_err(|e| format!("{line}: {e}"));
        found.insert(name.to_string(), (number(offset)?, number(length)?));
    }
    Ok(found)
}

fn main() -> ExitCode {
    let mut cobc = "cobc".to_string();
    let (mut seed, mut programs) = (1u64, 10u64);
    let (mut std, mut rules) = ("default".to_string(), "GC".to_string());
    let mut default_words = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let v = args.next().unwrap_or_else(|| panic!("missing value for {a}"));
        match a.as_str() {
            "--cobc" => cobc = v,
            "--seed" => seed = v.parse().expect("a number"),
            "--std" => std = v,
            "--rules" => rules = v,
            "--programs" => programs = v.parse().expect("a number"),
            "--words" => default_words = v == "default",
            _ => panic!("unknown option: {a}"),
        }
    }
    let names: Vec<String> = rules.split(',').map(String::from).collect();
    // The programs are Rust text, written for cobc in UTF-8: the model is given that encoding.
    let options = Options { rules: Arc::new(Rules::load(&names, Path::new("")).unwrap()), encoding: Some("UTF-8".into()), ..Default::default() };
    let folder = std::env::temp_dir().join(format!("cobaltite-layouts-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the programs");
    let conf = configuration(&folder, &std, default_words);
    // With the words of the rules, which can make one usage stand for another.
    let dialect = cobaltite_parser::Dialect::from_name("GC").unwrap().with_rules(&options.rules).expect("words which cobc has");
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: Some(dialect), ..Default::default() }).unwrap();
    let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    // With another -std, cobc does not have all usages.
    let mut kinds = Vec::new();
    for &kind in KINDS {
        if has_kind(&cobc, &std, &folder, kind) {
            kinds.push(kind);
        } else {
            println!("left out, as it does not compile: {kind}");
        }
    }
    if kinds.is_empty() {
        println!("nothing compiles with {cobc}");
        return ExitCode::from(2);
    }
    let (mut compared, mut different) = (0, 0);
    for n in 0..=programs {
        let mut records = Records::new(&kinds);
        if n == 0 {
            records.kinds();
        } else {
            (0..40).for_each(|_| records.record(&mut random));
        }
        let source = records.program();
        let theirs = match run(&cobc, &conf, &folder, &source) {
            Ok(t) => t,
            Err(e) => {
                println!("program {n}: {e}\n{source}");
                return ExitCode::from(2);
            }
        };
        let results = parser.parse_string(&source);
        assert!(results.valid, "program {n}: {:?}", results.errors);
        let model = analyze(&results.tree.unwrap(), options.clone());
        let program = &model.programs[0];
        for (name, record, _) in &records.items {
            let id = (0..program.items.len()).find(|&i| program.items[i].name.as_deref() == Some(name.as_str()));
            let id = id.unwrap_or_else(|| panic!("{name} is not in the model"));
            let ours = program.items[id].layout.map(|l| (l.offset, l.size));
            let only_place = records.of_any_length.contains(name);
            compared += 1;
            let is_same = |(a, b): ((u64, u64), &(u64, u64))| a.0 == b.0 && (only_place || a.1 == b.1);
            if !ours.zip(theirs.get(name)).is_some_and(is_same) {
                different += 1;
                println!("program {n}: {name} {} in {record}: {ours:?}, cobc {:?}", program.clauses(id), theirs.get(name));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
    println!("{compared} items compared, {different} different");
    if different == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

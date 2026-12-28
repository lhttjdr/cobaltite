//! What `cobaltite help` says, against what the command does and the data it comes from: the dialects which `run`
//! executes, the versions of the dialects and of Pro*COBOL, the options, the commands which take them, and the docs.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Output};

use cobaltite_grammars::pro_cobol;
use cobaltite_rules::releases;

fn cobaltite(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).output().unwrap()
}

fn help() -> String {
    let out = cobaltite(&["help"]);
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

/// The words of the help from `start` to the next `end`, with single spaces.
fn part(start: &str, end: &str) -> String {
    let help = help().split_whitespace().collect::<Vec<_>>().join(" ");
    let from = help.find(start).unwrap_or_else(|| panic!("no {start} in the help")) + start.len();
    let length = help[from..].find(end).unwrap_or_else(|| panic!("no {end} after {start} in the help"));
    help[from..from + length].to_string()
}

/// The names of `text`, a list as `A, B to D and E`, where a range has all of `all` from its first name to its last.
fn listed(text: &str, all: &[String]) -> Vec<String> {
    let place = |name: &str| all.iter().position(|a| a == name).unwrap_or_else(|| panic!("the help has {name}, which there is not: {all:?}"));
    let mut names = Vec::new();
    for item in text.split(", ").flat_map(|i| i.split(" and ")) {
        match item.split_once(" to ") {
            Some((first, last)) => names.extend_from_slice(&all[place(first)..=place(last)]),
            None => names.push(all[place(item)].clone()),
        }
    }
    names
}

fn full_names(dialect: &str) -> Vec<String> {
    releases::vendor(dialect).unwrap().versions().iter().map(|v| format!("{dialect}:{v}")).collect()
}

fn dialects() -> impl Iterator<Item = &'static str> {
    cobaltite_parser::DIALECTS.iter().map(|d| d.name).chain(["FUJITSU64", "HITACHI64", "ISO:1985"])
}

/// The dialects with which `command` takes a program, and prints `output`.
fn dialects_which(command: &str, output: &str) -> BTreeSet<&'static str> {
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("help-{command}-{}.cbl", std::process::id()));
    std::fs::write(&program, "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 AMOUNT PIC 9(4) COMP.\n       PROCEDURE DIVISION.\n           DISPLAY \"RUN\".\n           STOP RUN.\n").unwrap();
    let taken = dialects()
        .filter(|name| {
            let out = cobaltite(&[command, "--dialect", name, program.to_str().unwrap()]);
            assert_eq!(out.status.success(), String::from_utf8_lossy(&out.stdout).contains(output), "{name}: {out:?}");
            out.status.success()
        })
        .collect();
    std::fs::remove_file(&program).unwrap();
    taken
}

/// The names of dialects in `text`.
fn dialects_in(text: &str) -> BTreeSet<&str> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == ':')).filter(|w| dialects().any(|d| d == *w)).collect()
}

/// The help of `--dialect` parts the dialects into those with which `layout` prints a layout, and those with which it does not.
#[test]
fn dialects_of_layout() {
    let (with, without) = (part("--dialect <name> ", "Also, but not for layout, "), part("Also, but not for layout, ", " Some have versions"));
    let layout = dialects_which("layout", "AMOUNT");
    assert_eq!(dialects_in(&with), layout);
    assert_eq!(dialects_in(&without), dialects().filter(|d| !layout.contains(d)).collect());
}

/// The help of `run` names the dialects with which it executes a program, and no other.
#[test]
fn dialects_of_run() {
    let named = part("The rules are those of --dialect, which can be ", ", except that characters");
    assert_eq!(dialects_in(&named), dialects_which("run", "RUN"));
}

/// The versions which `--dialect` takes, and those whose storage pages were read, are those of `releases/*.toml`.
#[test]
fn versions_of_the_dialects() {
    for d in cobaltite_parser::DIALECTS.iter() {
        let text = part("--dialect <name> ", "--rules <names>");
        assert!(text.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == d.name), "{} is not in {text}", d.name);
    }
    let versions = part("Some have versions, the latest being the default: ", " A version has the storage rules");
    let iso = full_names("ISO").iter().enumerate().map(|(i, v)| if i == 0 { v.clone() } else { v["ISO".len()..].to_string() }).collect::<Vec<_>>().join(", ");
    assert!(versions.starts_with(&format!("{iso}, ")), "{iso} is not in {versions}");
    let range = |names: &[String]| format!("{} to {}", names[0], names[names.len() - 1]);
    let (levels, products): (Vec<String>, Vec<String>) = full_names("MF").into_iter().partition(|v| v.starts_with("MF:LEVEL-"));
    assert!(!levels.is_empty());
    let mf = releases::micro_focus();
    let levels: Vec<String> = mf.levels().iter().map(|l| format!("MF:LEVEL-{l}")).collect();
    assert!(levels.iter().all(|l| mf.find(&l["MF:".len()..]).is_some()), "{levels:?}");
    for range in [range(&full_names("IBM")), range(&full_names("FUJITSU")), range(&products), range(&levels)] {
        assert!(versions.contains(&range), "{range} is not in {versions}");
    }
    let of_vendors = ["MF", "IBM", "FUJITSU"];
    let all: Vec<String> = of_vendors.iter().flat_map(|d| full_names(d)).collect();
    let read: Vec<String> = of_vendors.iter().flat_map(|d| releases::vendor(d).unwrap().storage_checked()).collect();
    assert_eq!(listed(&part("only where its storage pages were read (", ")"), &all), read);
    assert_eq!(releases::vendors().iter().map(|v| v.name).collect::<BTreeSet<_>>(), ["IBM", "ISO", "FUJITSU", "MF"].into(), "a dialect with versions which the help does not tell");
}

/// The versions of Pro*COBOL which `--sql` takes.
#[test]
fn versions_of_pro_cobol() {
    let all: Vec<String> = pro_cobol::VERSIONS.iter().map(|v| v.to_string()).collect();
    assert_eq!(listed(&part("whose later SQL --strict reports: ", " (the default)"), &all), all);
    assert_eq!(all.last().unwrap(), pro_cobol::LATEST);
}

/// Every option which the command reads is in the help, and the commands of `--project`, `--unspecified` and `--json` are those which the
/// messages about other commands name.
#[test]
fn options() {
    let help = help();
    let words: BTreeSet<&str> = help.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).collect();
    let source = include_str!("../src/main.rs");
    let parsing = &source[source.find("fn parse_args(").unwrap()..];
    let parsing = &parsing[..parsing.find("\"Unknown option: ").unwrap()];
    let read: BTreeSet<&str> = parsing.lines().filter_map(|l| l.trim_start().split_once(" =>")).flat_map(|(names, _)| names.split(" | ")).filter_map(|n| n.strip_prefix('"')?.strip_suffix('"')).filter(|n| n.starts_with("--") && n.len() > 2).collect();
    assert!(read.len() > 50, "{read:?}");
    assert_eq!(read.difference(&words).collect::<Vec<_>>(), Vec::<&&str>::new());
    let commands = |text: &str| -> BTreeSet<String> { text.split(", ").flat_map(|t| t.split(" and ")).map(str::to_string).collect() };
    let refused = |option: &[&str]| {
        let out = cobaltite(&[&["parse"], option, &["none.cbl"]].concat());
        let text = String::from_utf8(out.stderr).unwrap();
        commands(text.trim().split_once(" is only for ").unwrap_or_else(|| panic!("{text}")).1.trim_end_matches('.'))
    };
    // The commands in the heading above `option`.
    let heading = |option: &str| {
        let lines: Vec<&str> = help.lines().collect();
        let at = lines.iter().position(|l| l.starts_with(&format!("  {option} <"))).unwrap();
        commands(lines[..at].iter().rfind(|l| l.starts_with("Options for ")).unwrap().trim_start_matches("Options for ").trim_end_matches(':'))
    };
    assert_eq!(heading("--project"), refused(&["--project", "."]));
    assert_eq!(heading("--unspecified"), refused(&["--unspecified", "measured"]));
    assert_eq!(commands(&part("--json For ", ": the outcome")), refused(&["--json"]));
}

/// The pages of the docs which the help names are there.
#[test]
fn pages() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let help = help();
    let pages: BTreeSet<&str> = help.split(|c: char| c.is_whitespace() || "();,".contains(c)).filter(|w| w.starts_with("docs/")).map(|w| w.trim_end_matches(['.', ':'])).collect();
    assert!(pages.len() > 5, "{pages:?}");
    for page in pages {
        assert!(root.join(page).is_file(), "{page}");
    }
}

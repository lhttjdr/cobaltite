//! What DISPLAY shows of numbers of Micro Focus, beside the programs of `directive_cases.txt` (`mdn-…`): the note on assumed rules in each
//! way, the warning of UDT078, rule files, `check --for`, and the guide. The rows are in `design/cases/mf-display-numbers.tsv`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;

const NOTE: &str = "What the program does may depend on rules which are only assumed: ";
const ASCII: &str = "DIALECT\"ENTCOBOL\" CHARSET\"ASCII\" NOMAPNAME TRUNC ARITHMETIC\"VSC2\" SOURCEFORMAT\"FREE\" NOOUTDD";
const EBCDIC: &str = "DIALECT\"ENTCOBOL\" SOURCEFORMAT\"FREE\" NOOUTDD";
const PACKED: &str = "01 A PIC S9(3) COMP-3 VALUE -5.";

fn folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("display-numbers-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn program(set: &str, data: &str, procedure: &str) -> String {
    let set = if set.is_empty() { String::new() } else { format!("$SET {set}\n") };
    format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nGOBACK.\n")
}

/// `cobaltite <command> … m.cbl` in the folder, of a source in free format.
fn cobaltite(dir: &Path, command: &str, options: &[&str], source: &str) -> Output {
    fs::write(dir.join("m.cbl"), source).unwrap();
    let dialect = if options.contains(&"--dialect") { &[][..] } else { &["--dialect", "MF"][..] };
    let format = if options.contains(&"FIXED") { &[][..] } else { &["--format", "FREE"][..] };
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.arg(command).args(format).args(dialect).args(options).arg("m.cbl").current_dir(dir).stdin(Stdio::null());
    c.output().unwrap()
}

fn compile(dir: &Path, options: &[&str], source: &str) -> Option<Output> {
    let native = native::options().map_err(|why| eprintln!("Skipped: compiled programs: {why}.")).ok()?;
    let all: Vec<&str> = options.iter().copied().chain(native.iter().map(String::as_str)).chain(["-o", "program"]).collect();
    Some(cobaltite(dir, "compile", &all, source))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), text(&o.stdout), text(&o.stderr))
}

/// The rules which the note names; `None` without a note. There is never more than one.
fn assumed(o: &Output) -> Option<Vec<String>> {
    let errors = text(&o.stderr);
    let notes: Vec<&str> = errors.lines().filter_map(|l| l.strip_prefix(NOTE)).collect();
    assert!(notes.len() < 2, "{}", shown(o));
    notes.first().map(|n| n.split(", ").map(str::to_string).collect())
}

/// Runs the Java program in the folder, which `cobaltite java -o .` wrote.
fn java(dir: &Path) -> Output {
    let files: Vec<String> = fs::read_dir(dir).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect();
    let made = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn"]).args(files).current_dir(dir).output().expect("javac has to be on the PATH");
    assert!(made.status.success(), "{}", shown(&made));
    Command::new("java").args(["-XX:TieredStopAtLevel=1", "-XX:-UsePerfData", "-cp", ".", "M"]).current_dir(dir).stdin(Stdio::null()).output().unwrap()
}

/// Where the sign of COMP-3 is no page tells, so `run.display-numbers` is told as assumed, once: by `run` before the program shows
/// something, by `compile` and `java` when they translate, and not by what they made. MDN-063 to 065.
#[test]
fn the_note_on_assumed_rules_hrlhlhpdf80d_guid_d16c5a95() {
    let dir = folder("note");
    let rocket = format!("{ASCII} DISPSIGN\"ROCKET\"");
    for set in ["", rocket.as_str()] {
        let source = program(set, PACKED, "DISPLAY A");
        let ran = cobaltite(&dir, "run", &[], &source);
        assert_eq!((ran.status.code(), text(&ran.stdout).as_str()), (Some(0), "-005\n"), "{}", shown(&ran));
        let named = assumed(&ran).unwrap_or_else(|| panic!("{}", shown(&ran)));
        assert!(named.iter().any(|r| r == "run.display-numbers"), "{named:?}");
        if let Some(made) = compile(&dir, &[], &source) {
            assert!(made.status.success(), "{}", shown(&made));
            assert_eq!(assumed(&made).as_ref(), Some(&named), "{}", shown(&made));
            let ran = Command::new(dir.join("program")).current_dir(&dir).output().unwrap();
            assert_eq!((text(&ran.stdout).as_str(), text(&ran.stderr).as_str()), ("-005\n", ""));
        }
        let made = cobaltite(&dir, "java", &["-o", "."], &source);
        assert!(made.status.success(), "{}", shown(&made));
        assert_eq!(assumed(&made).as_ref(), Some(&named), "{}", shown(&made));
        let ran = java(&dir);
        assert_eq!((text(&ran.stdout).as_str(), text(&ran.stderr).as_str()), ("-005\n", ""));
        // The next one writes its files again.
        fs::read_dir(&dir).unwrap().flatten().for_each(|e| fs::remove_file(e.path()).unwrap());
    }
    // The page of DISPSIGN tells the sign, and the program uses nothing else which is assumed.
    for (value, out) in [("COMPAT", "00N\n"), ("SEP", "-005\n")] {
        let source = program(&format!("{EBCDIC} DISPSIGN\"{value}\""), PACKED, "DISPLAY A");
        let ran = cobaltite(&dir, "run", &["--dialect", "MF:VC-12.0"], &source);
        assert_eq!(text(&ran.stdout), out, "{}", shown(&ran));
        assert_eq!(assumed(&ran), None, "{}", shown(&ran));
        if let Some(made) = compile(&dir, &["--dialect", "MF:VC-12.0"], &source) {
            assert_eq!(assumed(&made), None, "{}", shown(&made));
        }
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// `java` without `-o` has the note on the error output and not in the source, a program which is refused has none, and
/// `test --java` tells it once. MDN-066.
#[test]
fn the_note_of_java_hrlhlhpdf80d() {
    let dir = folder("java");
    let made = cobaltite(&dir, "java", &[], &program("", PACKED, "DISPLAY A"));
    assert!(made.status.success() && assumed(&made).is_some(), "{}", shown(&made));
    let source = text(&made.stdout);
    assert!(source.contains("class M") && !source.contains("only assumed"), "{source}");
    for set in ["VSC2", "NOTRUNC"] {
        let refused = cobaltite(&dir, "java", &[], &program(set, &format!("{PACKED}\n01 B PIC 9(3) COMP."), "MOVE 5 TO B DISPLAY A"));
        assert_eq!((refused.status.code(), assumed(&refused)), (Some(1), None), "{set}: {}", shown(&refused));
    }
    let suite = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUITE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC S9(3) COMP-3 VALUE -5.\nPROCEDURE DIVISION.\nGOBACK.\nENTRY \"MFUT_One\".\nDISPLAY A\nMOVE 0 TO RETURN-CODE\nGOBACK.\n";
    let tested = cobaltite(&dir, "test", &["--java", "-report:noprintfile"], suite);
    assert_eq!(tested.status.code(), Some(0), "{}", shown(&tested));
    assert!(assumed(&tested).is_some() && text(&tested.stdout).contains("-005"), "{}", shown(&tested));
    fs::remove_dir_all(&dir).unwrap();
}

/// UDT078 (KB 2315) accepted: the form of DISPSIGN"COMPAT" (GUID-D16C5A95), with a warning, once for each program; and what `check` tells of the
/// refusal. MDN-046, 059 and 060.
#[test]
fn comp_3_with_a_sign_and_the_mainframe_udt078_kb_2315() {
    let dir = folder("udt078");
    let accept = ["--unspecified", "UDT078=unguaranteed"];
    for (release, set) in [("MF:VC-2.2", EBCDIC), ("MF:VC-3.0", EBCDIC), ("MF:VC-12.0", "VSC2 SIGN\"EBCDIC\"")] {
        let source = program(set, &format!("{PACKED}\n01 B PIC S9(3) COMP-3 VALUE 5."), "DISPLAY A ' ' B");
        // The rules of storage of 3.0 are not known: `--rules MF` takes them.
        let options: Vec<&str> = ["--dialect", release, "--rules", "MF"].into_iter().chain(accept).collect();
        let ran = cobaltite(&dir, "run", &options, &source);
        assert_eq!((ran.status.code(), text(&ran.stdout).as_str()), (Some(0), "00N 005\n"), "{}", shown(&ran));
        let made = compile(&dir, &options, &source);
        for o in [Some(ran), made].into_iter().flatten() {
            assert_eq!(text(&o.stderr).lines().filter(|l| l.contains("warning: ") && l.contains("UDT078")).count(), 1, "{}", shown(&o));
        }
    }
    for (release, set) in [("MF:VC-2.2", "VSC2"), ("MF:VC-3.0", ASCII), ("MF:VC-12.0", "VSC2")] {
        let o = cobaltite(&dir, "check", &["--json", "--for", "run,compile,java", "--dialect", release, "--rules", "MF"], &program(set, PACKED, "DISPLAY A"));
        assert_eq!((o.status.code(), text(&o.stderr).as_str()), (Some(1), ""), "{}", shown(&o));
        let document: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        let refusals: Vec<_> = document["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).collect();
        let by: std::collections::BTreeSet<String> = refusals.iter().flat_map(|d| d["refused_by"].as_array().unwrap()).map(|w| w.as_str().unwrap().to_string()).collect();
        assert_eq!(by.into_iter().collect::<Vec<_>>(), ["compile", "java", "run"], "{document}");
        assert!(refusals.iter().all(|d| d["text"].as_str().unwrap().contains("DISPLAY of A, COMP-3 with a sign") && d["text"].as_str().unwrap().contains("UDT078")), "{document}");
        assert!(!text(&o.stdout).contains("only assumed"), "{document}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// A rule file which has another value for the signs keeps it with a directive of the mainframe (MDN-062). With the highest byte first COMP-5 has
/// the bytes of COMP-X, and both are shown alike (MDN-025; HRLHLHCLANU943). With the number of its bytes, and by a level 66 of it, COMP-5 stays
/// COMP-5, also with a sign (MDN-070; HRLHLHPDF40Q).
#[test]
fn rule_files_and_numbers_hrlhlhclanu943_hrlhlhpdf40q() {
    let dir = folder("rules");
    let ways = |name: &str, run: &str, source: &str, out: &str| {
        let rules = dir.join(format!("{name}.toml"));
        fs::write(&rules, format!("format = 1\nname = \"{name}\"\nextends = [\"MF\"]\n\n[run]\n{run}\n")).unwrap();
        let options = ["--rules", rules.to_str().unwrap()];
        let ran = cobaltite(&dir, "run", &options, source);
        assert_eq!((ran.status.code(), text(&ran.stdout).as_str()), (Some(0), out), "{name}: {}", shown(&ran));
        if let Some(made) = compile(&dir, &options, source) {
            assert!(made.status.success(), "{name}: {}", shown(&made));
            let ran = Command::new(dir.join("program")).current_dir(&dir).output().unwrap();
            assert_eq!(text(&ran.stdout), out, "{name}: {}", shown(&ran));
        }
        let made = cobaltite(&dir, "java", &[&options[..], &["-o", "."]].concat(), source);
        assert!(made.status.success(), "{name}: {}", shown(&made));
        assert_eq!(text(&java(&dir).stdout), out, "{name}");
    };
    for set in ["", "VSC2"] {
        ways("signs", "display-numbers = \"micro-focus-sep\"", &program(set, "01 A PIC S9(3) VALUE -5.", "DISPLAY A"), "-005\n");
    }
    let both = program("", "01 A PIC 9(6) COMP-X VALUE 9.\n01 B PIC 9(6) COMP-5 VALUE 9.", "DISPLAY A ' ' B");
    ways("order", "byte-order = \"big-endian\"", &both, "0000009 0000009\n");
    let items = "01 A PIC S9(4) COMP-5 (4) VALUE -5.\n01 B PIC S9(4) COMPUTATIONAL-5 (2) VALUE -5.\n01 C PIC 9(4) COMP-5 (4) VALUE 5.\n01 D PIC S9(4) COMP (2) VALUE -7.\n\
                 01 E PIC S9(4) BINARY (4) VALUE 7.\n01 G COMP-5 (4).\n 05 H PIC S9(4) VALUE -8.\n01 I.\n 05 J PIC S9(4) COMP-5 VALUE -9.\n 05 K PIC X.\n66 L RENAMES J.";
    let given = program("", items, "DISPLAY A ' ' B ' ' C ' ' D ' ' E ' ' H ' ' J ' ' L");
    for order in ["big-endian", "little-endian"] {
        ways(order, &format!("byte-order = \"{order}\""), &given, "-00005 -00005 00005 -0007 +0007 -00008 -00009 -00009\n");
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// A number of `USAGE NATIONAL` with DISPSIGN"SEP" is shown in its national characters, the sign where SIGN LEADING SEPARATE has it; Java has no
/// such number yet (MDN-085; GUID-D16C5A95).
#[test]
fn a_national_number_with_dispsign_sep_guid_d16c5a95() {
    let dir = folder("national");
    let source = program(&format!("{ASCII} DISPSIGN\"SEP\""), "01 N PIC S9(3) USAGE NATIONAL SIGN LEADING SEPARATE VALUE -5.", "DISPLAY N");
    let expected: Vec<u8> = "-005".bytes().flat_map(|b| [0, b]).chain(*b"\n").collect();
    let ran = cobaltite(&dir, "run", &[], &source);
    assert!(ran.status.success() && ran.stdout == expected, "{:?} {}", ran.stdout, shown(&ran));
    if let Some(made) = compile(&dir, &[], &source) {
        assert!(made.status.success(), "{}", shown(&made));
        let ran = Command::new(dir.join("program")).current_dir(&dir).output().unwrap();
        assert_eq!(ran.stdout, expected, "{}", shown(&ran));
    }
    let refused = cobaltite(&dir, "java", &["-o", "."], &source);
    assert!(refused.status.code() == Some(1) && text(&refused.stderr).contains("not supported in Java: DISPLAY of N by the rule run.display-numbers = \"micro-focus\""), "{}", shown(&refused));
    fs::remove_dir_all(&dir).unwrap();
}

const GUIDE: [&str; 3] =
    [include_str!("../../../docs/using/numbers.md"), include_str!("../../../docs/zh/using/numbers.md"), include_str!("../../../docs/ja/using/numbers.md")];

/// The section on DISPLAY of docs/using/numbers.md, the same examples in the three languages: what they show, the message with VSC2, and
/// each remedy which the page tells (gwe1742953112886, KB 2315, 2879364).
#[test]
fn the_guide_on_display_gwe1742953112886() {
    let sections = GUIDE.map(|page| page.replace('\r', "").split_once("<a id=\"display-signs\"></a>").expect("the section").1.to_string());
    let [english, chinese, japanese] = sections.each_ref().map(|s| s.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect::<Vec<_>>());
    assert_eq!((&english, &english), (&chinese, &japanese));
    let [source, out, message, remedy, remedy_out] = &english[..] else { panic!("{english:?}") };
    let dir = folder("guide");
    let fixed = ["--format", "FIXED"];
    let shows = |source: &str, options: &[&str], out: &str, in_java: bool| {
        let options = [&fixed[..], options].concat();
        let ran = cobaltite(&dir, "run", &options, source);
        assert_eq!((ran.status.code(), text(&ran.stdout).as_str()), (Some(0), out), "{source}{}", shown(&ran));
        if let Some(made) = compile(&dir, &options, source) {
            assert!(made.status.success(), "{}", shown(&made));
            assert_eq!(text(&Command::new(dir.join("program")).current_dir(&dir).output().unwrap().stdout), out, "{source}");
        }
        if in_java {
            let made = cobaltite(&dir, "java", &[&options[..], &["-o", "."]].concat(), source);
            assert!(made.status.success(), "{}", shown(&made));
            assert_eq!(text(&java(&dir).stdout), out, "{source}");
        }
    };
    let own = source.replace("PROGRAM-ID. SIGNS.", "PROGRAM-ID. M.");
    shows(&own, &[], out, true);
    // With VSC2 the message of the page, and what it tells to do; the last of these with the warning.
    let set = |directives: &str, text: &str| format!("      $SET {directives}\n{text}");
    for command in ["run", "java"] {
        let refused = cobaltite(&dir, command, &fixed, &set("VSC2", &own));
        assert!(refused.status.code() == Some(1) && refused.stdout.is_empty() && text(&refused.stderr).contains(message.trim()), "{}", shown(&refused));
    }
    shows(&set("VSC2", &remedy.replace("PROGRAM-ID. SIGNS.", "PROGRAM-ID. M.")), &[], remedy_out, true);
    let lines = out.replace("PACKED -012", "PACKED 01K");
    assert_ne!(&lines, out);
    shows(&set("VSC2 SIGN\"EBCDIC\"", &own), &["--unspecified", "UDT078=unguaranteed"], &lines, false);
    // With a dialect of the mainframe at 3.0 the sign is as it is stored, and the remedies of the page: SEPARATE and an edited item.
    let entcobol = "DIALECT\"ENTCOBOL\" NOINDD NOOUTDD";
    let item = |clause: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 Z PIC S9(3){clause} VALUE -12.\n       01 E PIC -(3)9.\n       PROCEDURE DIVISION.\n           MOVE Z TO E\n           DISPLAY Z \" \" E\n           GOBACK.\n");
    for (release, clause, out) in [("MF:VC-2.2", "", "012-  -12\n"), ("MF:VC-3.0", "", "01K  -12\n"), ("MF:VC-3.0", " SIGN TRAILING SEPARATE", "012-  -12\n")] {
        shows(&set(entcobol, &item(clause)), &["--dialect", release, "--rules", "MF"], out, false);
    }
    fs::remove_dir_all(&dir).unwrap();
}

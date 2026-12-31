//! The bytes which a CALL of DL/I uses, `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'`, and how long a segment is held, where ISRT puts one and what
//! ends parentage, also with `EXEC DLI`: the rows of `design/cases/dli.tsv` (design/dli.md). Their programs are in `dli_cases.txt`, in the form of `library/mod.rs`. IMS 13 Application Programming
//! APIs is SC19-3647-01, IMS 10 Application Programming Guide SC18-9698-01, IMS/ESA 6 Messages and Codes GC26-8739-05.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

mod library;
mod native;
mod parallel;
mod selection;

use library::{cases, cobaltite, folder, run_and_compiled, shown, work, Case, Java};

const FILES: &[&str] = &["dli_cases.txt"];
const TEST: &str = "apps/cobaltite-cli/tests/dli_cases.rs::dli_cases";

/// The word which names a case: `dli-041-read`.
fn id(case: &Case) -> &str {
    case.title.split(' ').next().unwrap()
}

/// Each program with `run` and compiled: what it displays before the CALL which ends it, the words of the refusal and where it is.
/// Java refuses it when it translates; one with the name in an item, or with a program of that name, it translates, and that refuses
/// `ims` in the description before it starts (`java_refuses_ims` in crates/cobaltite-java/tests/descriptions.rs).
#[test]
fn dli_cases() {
    let work = work("dli-cases");
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let cases = selection::selected(cases(FILES), id);
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let mut wrong = run_and_compiled(&work, case, options);
        let java = cobaltite("java", case, &folder(&work, case)).args(["-o", "java"]).output().unwrap();
        let is_right = match case.java {
            Java::Refused => !java.status.success() && shown(&java).contains(case.told_by_java.as_ref().unwrap().as_str()),
            _ => java.status.success(),
        };
        if !is_right {
            wrong = Some(format!("{}\njava: {}", wrong.unwrap_or_else(|| case.title.clone()), shown(&java)));
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The table and the programs have the same rows, with the same page. A row for both kinds of bytes which have no value has a
/// program of each: `-read`, the undefined rest of a record after a shorter READ, and `-memory`, new memory of CBL_ALLOC_MEM.
#[test]
fn rows_and_programs() {
    let selection = selection::Selection::given();
    let table = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/cases/dli.tsv")).unwrap().replace("\r\n", "\n");
    let mut programs: BTreeMap<String, Vec<Case>> = BTreeMap::new();
    for case in cases(FILES) {
        assert!(case.compiled && matches!(case.java, Java::Refused | Java::NeedsAnswers) && (case.ends_well || case.told.is_some()), "{}", case.title);
        programs.entry(id(&case)[..7].to_uppercase()).or_default().push(case);
    }
    let mut ids: Vec<&str> = programs.values().flatten().map(id).collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all, "an id twice");
    for line in table.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let Some(of) = programs.remove(row[0]) else {
            assert!(row[7] != TEST, "{} has no program", row[0]);
            continue;
        };
        if !selection.has(row[0]) {
            continue;
        }
        assert_eq!(row[4..8], ["yes", "yes", "no", TEST], "{}", row[0]);
        // The abend after a status of EXEC DLI is what the page has, and no refusal. `unsettled`: no page decides what stays as it was.
        let is_right = |c: &Case| c.ends_well || c.told.as_ref().is_some_and(|t| t.starts_with("the program ends with the abend U1041"));
        let state = if of.iter().any(is_right) { "ok" } else { "refused" };
        assert!(row[8] == state || row[8] == "unsettled" && state == "ok", "{}: {}", row[0], row[8]);
        assert!(of.iter().all(|c| c.title.ends_with(&format!("({})", row[3]))), "{}: other pages", row[0]);
        let has = |kind: &str| of.iter().any(|c| id(c)[7..].starts_with(kind));
        assert!(!row[1].contains("(both kinds)") || has("-read") && has("-memory"), "{}: both kinds", row[0]);
    }
    assert!(programs.is_empty(), "programs without a row: {:?}", programs.keys());
}

/// UDL005 is refused with each level, as no level accepts it (docs/unspecified-behaviour.md; SH20-9026-4, p. 3.5).
#[test]
fn first_and_last_of_insert_are_refused_at_each_level() {
    let work = work("dli-levels");
    let all = cases(FILES);
    for name in ["dli-146-key", "dli-146-no-key"] {
        let case = all.iter().find(|c| id(c) == name).unwrap();
        let here = folder(&work, case);
        for level in ["refuse", "measured", "unguaranteed"] {
            let out = cobaltite("run", case, &here).args(["--unspecified", &format!("UDL005={level}"), "--input", "in.toml"]).output().unwrap();
            let text = shown(&out);
            let is_named = text.contains("(UDL005 unspecified.dli.first-and-last-of-insert") && text.contains("no level accepts it");
            assert!(!library::differs(case, case.told.as_ref(), &out) && is_named, "{name} {level}: {text}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The examples of docs/execution/dli.md, "Calls which give something else than with an earlier Cobaltite", the same in the three
/// languages: the description, the program without its calls, and for each example the calls and what they give.
#[test]
fn examples_of_the_guide_on_hold_place_and_parentage() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let blocks = |page: &str| -> Vec<String> {
        let text = fs::read_to_string(docs.join(page)).unwrap().replace('\r', "");
        let section = text.split("<a id=\"calls-which-changed\"></a>").nth(1).unwrap();
        section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect()
    };
    let all = blocks("execution/dli.md");
    assert_eq!(all, blocks("zh/execution/dli.md"));
    assert_eq!(all, blocks("ja/execution/dli.md"));
    assert_eq!(all.len(), 2 + 8 * 2);
    let (start, end) = all[1].split_once("           GOBACK.\n").unwrap();
    let work = work("dli-guide-calls");
    fs::write(work.join("in.toml"), &all[0]).unwrap();
    let of = |command: &str, file: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args([command, "--dialect", "IBM"]).arg(file).current_dir(&work).stdin(Stdio::null()).env_remove("COBALTITE_INPUT");
        c
    };
    for (n, example) in all[2..].chunks(2).enumerate() {
        let (name, file) = (format!("calls{n}"), format!("calls{n}.cbl"));
        fs::write(work.join(&file), format!("{start}{}           GOBACK.\n{end}", example[0])).unwrap();
        let mut outs = vec![of("run", &file).args(["--input", "in.toml"]).output().unwrap()];
        if let Ok(options) = native::options() {
            let made = of("compile", &file).args(options).args(["-o", &name]).output().unwrap();
            assert!(made.status.success(), "{n}: {}", shown(&made));
            outs.push(Command::new(work.join(&name)).current_dir(&work).stdin(Stdio::null()).env("COBALTITE_INPUT", work.join("in.toml")).output().unwrap());
        }
        // Each line stands on the output, or is the reason why the run stops.
        let (stops, lines): (Vec<&str>, Vec<&str>) = example[1].lines().partition(|l| l.starts_with("not supported"));
        for out in outs {
            assert_eq!(String::from_utf8_lossy(&out.stdout).replace('\r', "").lines().collect::<Vec<_>>(), lines, "{n}: {}", shown(&out));
            assert_eq!(out.status.success(), stops.is_empty(), "{n}: {}", shown(&out));
            assert!(stops.iter().all(|s| shown(&out).contains(s)), "{n}: {}", shown(&out));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `check` and `lint` do not know the bytes of a call (design/dli.md, "Purpose and limits"): they tell the same of the program whose
/// CALL has all the bytes which it uses and of the one with one byte less, and nothing of bytes without a value.
#[test]
fn check_and_lint_do_not_know_the_bytes() {
    let work = work("dli-check");
    let all = cases(FILES);
    for (whole, less) in [("dli-064-read", "dli-065-read"), ("dli-064-memory", "dli-065-memory"), ("dli-019-memory", "dli-019-memory-less")] {
        for command in ["check", "lint"] {
            let told = |name: &str| {
                let case = all.iter().find(|c| id(c) == name).unwrap();
                let out = cobaltite(command, case, &folder(&work, case)).output().unwrap();
                let text = shown(&out);
                assert!(!text.contains("is used, but"), "{command} {name}: {text}");
                text.lines().filter_map(|l| l.split_once(": ").map(|(_, words)| words.to_string())).collect::<Vec<_>>()
            };
            assert_eq!(told(whole), told(less), "{command}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// DLI-211, DLI-212 (docs/using/program-names.md, "Arguments in check, lint and the graph"; HRCDRHCDIR1R): with CASE `check` and `lint` compare the arguments with the program
/// "cbltdli", whose third parameter is longer, only where the CALL has its letters.
#[test]
fn arguments_beside_a_program_with_the_name_of_dli_hrcdrhcdir1r() {
    let work = work("dli-letters");
    let all = cases(FILES);
    for (name, is_told) in [("dli-211-large", false), ("dli-212", true)] {
        let case = all.iter().find(|c| id(c) == name).unwrap();
        for command in ["check", "lint"] {
            let said = shown(&cobaltite(command, case, &folder(&work, case)).output().unwrap());
            assert_eq!(said.contains("MSG has 40 bytes, but L of CBLTDLI has 60 bytes"), is_told, "{command} {name}: {said}");
            assert_eq!(said.contains("of CBLTDLI"), is_told, "{command} {name}: {said}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// DLI-216 after `format` (docs/using/formatter.md, "What is not touched"; HRCDRHCDIRCE): the tab in the name of the segment is the spaces which the compiler reads for it, so the
/// same segment is found.
#[test]
fn an_ssa_with_a_tab_after_format_hrcdrhcdirce() {
    let work = work("dli-format");
    let all = cases(FILES);
    let case = all.iter().find(|c| id(c) == "dli-216").unwrap();
    let here = folder(&work, case);
    let format = |status: &str| {
        let o = cobaltite("format", case, &here).output().unwrap();
        assert!(o.status.success() && shown(&o).contains(status), "{}", shown(&o));
        fs::read_to_string(here.join("m.cbl")).unwrap()
    };
    assert!(fs::read_to_string(here.join("m.cbl")).unwrap().contains("CUST\t("));
    let formatted = format("a tab in a literal becomes the spaces");
    assert!(formatted.contains("\"CUST    (CUSTNO  = 002)\""), "{formatted}");
    let o = cobaltite("run", case, &here).args(["--input", "in.toml"]).output().unwrap();
    assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).replace('\r', "").trim_end_matches('\n') == case.out, "{}", shown(&o));
    assert_eq!(format("0 changed"), formatted);
    fs::remove_dir_all(&work).unwrap();
}

/// The way out of each line of the last table of docs/using/input/README.md, "An I/O area which is filled in part": the program which
/// ends at the CALL, corrected as the line has it (IMS 13 Application Programming APIs, SC19-3647-01, p. 40, 78; IMS 10 Application
/// Programming Guide, SC18-9698-01, p. 67). And what the page says of a filled memory where that is not enough: `AJ`, `GL`.
#[test]
fn ways_out_of_the_guide_for_short_items() {
    let work = work("dli-ways-out");
    let options = native::options();
    let all = cases(FILES);
    // The record is filled before the program puts its first bytes there.
    let filled: (&str, &str) = ("SET ADDRESS OF A TO P.\n", "SET ADDRESS OF A TO P.\nMOVE SPACES TO A.\n");
    let blank = "IO=   ALT=   MOD=   DB=  |";
    let ends = |db: &str| format!("IO=   ALT=   MOD=   DB={db}|");
    let first = "DL/I message to PRINTER1: 'FIRST'\n";
    for (name, changes, out) in [
        ("dli-119-memory", &[filled][..], format!("{blank}\nDL/I message to LTERM1: '     '")),
        ("dli-119-memory-purg", &[filled], format!("{first}{blank}\nDL/I message to PRINTER1: '     '")),
        ("dli-119-memory-log", &[filled], format!("DL/I LOG X'A0' '    '\n{blank}")),
        ("dli-119-memory-segment", &[filled], blank.into()),
        ("dli-119-memory-repl", &[filled], blank.into()),
        ("dli-180-memory", &[filled], format!("DL/I CHKP 'CHK1    '\n{blank}")),
        ("dli-180-memory-symbolic", &[filled], format!("DL/I CHKP 'CHK1    '\n{blank}")),
        ("dli-180-memory-messages", &[filled], format!("DL/I message to LTERM1: 'FIRST'\n{blank}")),
        ("dli-180-memory-chng", &[filled], blank.into()),
        ("dli-180-memory-modname", &[filled], format!("{blank}\nDL/I message to LTERM1 MOD(MYMOD): 'FIRST'")),
        ("dli-181-memory", &[("MOVE X'0028' TO A(1:2)", "MOVE X'00000028' TO A(1:4)"), (" A(1:2) MSG", " A(1:4) MSG")], blank.into()),
        ("dli-181-memory-chkp", &[("MOVE X'0028' TO A(1:2)", "MOVE X'00000028' TO A(1:4)"), (" A(1:2) MSG", " A(1:4) MSG")], format!("DL/I CHKP 'CHKP0001'\n{blank}")),
        ("dli-115-memory", &[filled], blank.into()),
        ("dli-117-memory-name", &[filled], blank.into()),
        ("dli-117-memory-byte-9", &[filled], blank.into()),
        ("dli-117-memory-parenthesis", &[("= 002' TO A(1:22)", "= 002)' TO A(1:23)"), ("MSG A(1:22)", "MSG A(1:23)")], blank.into()),
        ("dli-117-memory-parenthesis", &[filled], ends("AJ")),
        ("dli-117-memory-class", &[("*Q' TO A(1:10)", "*QA ' TO A(1:12)"), ("MSG A(1:10)", "MSG A(1:12)")], blank.into()),
        ("dli-117-memory-class", &[filled], ends("GL")),
    ] {
        let mut case = all.iter().find(|c| id(c) == name).unwrap().clone();
        for (from, to) in changes {
            assert_eq!(case.source.matches(from).count(), 1, "{name}: {from}");
            case.source = case.source.replace(from, to);
        }
        (case.ends_well, case.told, case.out) = (true, None, out);
        assert_eq!(run_and_compiled(&work, &case, options), None);
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The example of docs/using/input/README.md, "An I/O area which is filled in part", the same in the three languages: as it is, with a
/// look at the whole text, and with the way out (IMS 10 Application Programming Guide, SC18-9698-01, p. 215, 216).
#[test]
fn example_of_the_guide_on_an_area_filled_in_part() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let blocks = |page: &str| -> Vec<String> {
        let text = fs::read_to_string(docs.join(page)).unwrap().replace('\r', "");
        let section = text.split("\n## ").find(|s| s.starts_with("IMS\n")).unwrap();
        section.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect()
    };
    let all = blocks("using/input/README.md");
    assert_eq!(all, blocks("zh/using/input/README.md"));
    assert_eq!(all, blocks("ja/using/input/README.md"));
    let [program, input] = &all[..] else { panic!("{} blocks", all.len()) };
    let work = work("dli-guide");
    fs::write(work.join("in.toml"), input).unwrap();
    let last = "           GOBACK.\n";
    let get = "           CALL 'CBLTDLI' USING GET-UNIQUE IO-PCB OUT-SEG\n";
    assert!(program.contains(last) && program.contains(get));
    let looks = program.replace(last, &format!("           DISPLAY OUT-TEXT\n{last}"));
    let filled = looks.replace(get, &format!("           MOVE SPACES TO OUT-SEG\n{get}"));
    let message = "DL/I message to PRINTER1: 'HELLO'\n";
    let run = |out: Output, what: &str, displayed: &str, told: Option<&str>| {
        assert_eq!((String::from_utf8_lossy(&out.stdout).replace('\r', "").as_str(), out.status.success()), (displayed, told.is_none()), "{what}: {}", shown(&out));
        assert!(told.is_none_or(|t| shown(&out).contains(t)), "{what}: {}", shown(&out));
    };
    let shown_whole = format!("YES\nYES{}\n{message}", " ".repeat(33));
    for (name, source, displayed, told) in [
        ("example", program, &format!("YES\n{message}"), None),
        ("looks", &looks, &"YES\n".to_string(), Some("OUT-TEXT is used, but READ left it undefined")),
        ("filled", &filled, &shown_whole, None),
    ] {
        fs::write(work.join("REPLIES.cbl"), source).unwrap();
        let of = |command: &str| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
            c.args([command, "--dialect", "IBM"]).current_dir(&work).stdin(Stdio::null()).env_remove("COBALTITE_INPUT");
            c
        };
        run(of("run").args(["--input", "in.toml", "REPLIES.cbl"]).output().unwrap(), name, displayed, told);
        if let Ok(options) = native::options() {
            let made = of("compile").args(options).args(["-o", "program", "REPLIES.cbl"]).output().unwrap();
            assert!(made.status.success(), "{name}: {}", shown(&made));
            run(Command::new(work.join("program")).current_dir(&work).stdin(Stdio::null()).env("COBALTITE_INPUT", work.join("in.toml")).output().unwrap(), name, displayed, told);
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

//! CALLs of routines of the run-time libraries of the compilers which Cobaltite does not have (design/library-routines.md):
//! `run` and compiled programs name them before the first statement and end where one is reached, `check`, `lint`,
//! `test` and the graph tell them. Java is in `library_routines_java.rs`.

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};

mod library;
mod native;
mod parallel;
mod selection;

use library::{cases, cobaltite, differs, folder, run_and_compiled, shown, work, LIBRARY, WARNING};

/// The rows of the table which a program can show, each with its page: PC_PRINT_FILE (HRCLRHCALL5R), PC_FIND_DRIVES
/// (HRCLRHCALL5Q), the numbers (HRCLRHCALL6Q, HRCLRHCALL70, HRCLRHCALL73), ON EXCEPTION
/// (HRLHLHPDF804), CANCEL (HRLHLHPDF805). Each way out which a message names is a case, written as the message has it. And
/// the rows of design/cases/mf-library-text-logic.tsv: the text routines (HRCLRHCALL53, HRCLRHCALL52), the logic routines
/// (HRCLRHCALL0E, HRCLRHCALL1E, HRCLRHCALL3I, HRCLRHCALL5H, HRCLRHCALL1T, HRCLRHCALL2Q, HRCLRHCALL3F), X"F4" and X"F5"
/// (HRCLRHCALL74, HRCLRHCALL75) and their status (HRCLRHCALL18), with CHARSET"EBCDIC" (HRCLRHCALL13), in lower case
/// (HRCLRHCALL79), with LENGTH OF ... SIZE 4 (HRCLRHCALL2C), and PC_WIN_SET_CHARSET (HRCLRHCALL7P); at the default level
/// and accepted.
#[test]
fn library_cases() {
    let work = work("library-cases");
    let cases = cases(LIBRARY);
    assert!(cases.len() > 530, "{} cases", cases.len());
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let cases = selection::selected(cases, |c| c.title.split(' ').next().unwrap());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| run_and_compiled(&work, case, options)).into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

fn command(folder: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(folder).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").output().unwrap()
}

/// The document of a command with `--json`, and its exit code.
fn document(folder: &Path, args: &[&str]) -> (Value, Option<i32>) {
    let out = command(folder, args);
    (serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{args:?}: {e}: {}", shown(&out))), out.status.code())
}

/// The diagnostics with an ID: the severity, the kind, the line and the text.
fn told<'a>(document: &'a Value, id: &str) -> Vec<(&'a str, &'a str, i64, &'a str)> {
    let all = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == id);
    all.map(|d| (d["severity"].as_str().unwrap(), d["kind"].as_str().unwrap(), d["position"]["line"].as_i64().unwrap(), d["text"].as_str().unwrap())).collect()
}

/// Line 9: a literal; 10: an item whose value is known; 11: a number; 12: X"AF", of which Cobaltite has functions
/// (HRCLRHCALL6W); 13 to 17: one routine of each of the five families of threads (THR-034 to THR-038); 18: a name on no list.
const SEVERAL: &str = "identification division.
program-id. M.
data division.
working-storage section.
01 n pic x(20) value \"PC_PRINT_FILE\".
01 k pic x comp-x value 1.
01 g pic x(4).
procedure division.
call \"PC_PRINT_FILE\" on exception display \"E\" end-call
call n on exception display \"E\" end-call
call x\"91\" using k g on exception display \"E\" end-call
call x\"AF\" using k g end-call
call \"CBL_EVENT_CLEAR\" on exception display \"E\" end-call
call \"CBL_MUTEX_ACQUIRE\" on exception display \"E\" end-call
call \"CBL_SEMAPHORE_ACQUIRE\" on exception display \"E\" end-call
call \"CBL_MONITOR_BROWSE\" on exception display \"E\" end-call
call \"CBL_THREAD_CREATE\" on exception display \"E\" end-call
call \"CBL_MYPROG\" on exception display \"E\" end-call
stop run.
";

const RULE: &str = "CAL003";
const MF: [&str; 4] = ["--format", "FREE", "--dialect", "MF"];

/// `check` tells the routine also where a literal with a prefix names it (HRLHLHCLANU014F001; the control literal of 12.0,
/// 8kfo6_Dgq24rHRNIhKKfRg), itself, in an item or in a constant, and not that the programs of the item are not known.
#[test]
fn check_tells_them_in_literals_with_a_prefix_hrlhlhclanu014f001() {
    let work = work("library-check-prefix");
    let source = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 p pic x(20) value z\"PC_PRINT_FILE\".\n\
        78 k value c\"PC_PRINT_FILE\".\nprocedure division.\ncall z\"PC_PRINT_FILE\".\ncall c\"PC_PRINT_FILE\".\ncall X\"50435F5052494E545F46494C45\".\ncall p.\ncall k.\nstop run.\n";
    fs::write(work.join("m.cbl"), source).unwrap();
    let (all, code) = document(&work, &["check", "--json", "--format", "FREE", "--dialect", "MF:VC-12.0", "m.cbl"]);
    let found = told(&all, RULE);
    assert_eq!(found.iter().map(|f| f.2).collect::<Vec<_>>(), [8, 9, 10, 11, 12], "{all}");
    assert!(found.iter().all(|f| f.3.contains("CALL \"PC_PRINT_FILE\": a routine of the Micro Focus library (HRCLRHCALL5R")), "{all}");
    assert!(told(&all, "CAL001").is_empty(), "{all}");
    assert_eq!(code, Some(0), "{all}");
}

/// `check` tells each CALL with the page of the routine (HRCLRHCALL5R; X"91": prcblr of Object COBOL 4.1), as a remark,
/// which leaves the exit code; not X"AF" (HRCLRHCALL6W), and nothing about "the name of an item" for a number.
#[test]
fn check_tells_them() {
    let work = work("library-check");
    fs::write(work.join("m.cbl"), SEVERAL).unwrap();
    let (all, code) = document(&work, &[&["check", "--json"][..], &MF, &["m.cbl"]].concat());
    let found = told(&all, RULE);
    assert_eq!(found.iter().map(|f| (f.0, f.1, f.2)).collect::<Vec<_>>(), [("info", "remark", 9), ("info", "remark", 10), ("info", "remark", 11), ("info", "remark", 13), ("info", "remark", 14), ("info", "remark", 15), ("info", "remark", 16), ("info", "remark", 17)], "{all}");
    assert!(found[0].3.contains("CALL \"PC_PRINT_FILE\": a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0)") && found[0].3.contains(WARNING), "{all}");
    assert!(found[2].3.contains("CALL X\"91\": a routine of the Micro Focus library (prcblr, Object COBOL 4.1)"), "{all}");
    assert_eq!(code, Some(0), "{all}");
    assert!(told(&all, "CAL001").iter().all(|f| f.2 != 11 && f.2 != 12), "{all}");
    // As text.
    let out = command(&work, &[&["check"][..], &MF, &["m.cbl"]].concat());
    assert_eq!(shown(&out).lines().filter(|l| l.contains("[CAL003]")).count(), 8, "{}", shown(&out));
    // A program of that name in another file takes the place of the routine.
    fs::write(work.join("p.cbl"), "identification division.\nprogram-id. PC_PRINT_FILE.\nprocedure division.\ngoback.\n").unwrap();
    let (all, _) = document(&work, &[&["check", "--json"][..], &MF, &["m.cbl", "p.cbl"]].concat());
    assert_eq!(told(&all, RULE).iter().map(|f| f.2).collect::<Vec<_>>(), [11, 13, 14, 15, 16, 17], "{all}");
    // For GnuCOBOL it does not (measured, docs/evidence/README.md).
    fs::write(work.join("g.cbl"), "identification division.\nprogram-id. G.\nprocedure division.\ncall \"CBL_GC_NANOSLEEP\"\nstop run.\nend program G.\nidentification division.\nprogram-id. CBL_GC_NANOSLEEP.\nprocedure division.\ngoback.\nend program CBL_GC_NANOSLEEP.\n").unwrap();
    let (all, _) = document(&work, &["check", "--json", "--format", "FREE", "--dialect", "GC", "g.cbl"]);
    assert!(told(&all, RULE).iter().any(|f| f.2 == 4 && f.3.contains("cobc 3.2 takes it and not the given program")), "{all}");
    // RM/COBOL (User's Guide 12, C$Delay, p. 608 of the PDF) and ACUCOBOL-GT (Appendices 8.1.3, C$SLEEP, p. 551), in any case.
    for (dialect, name, page) in [("RM", "c$delay", "RM/COBOL 12 User's Guide"), ("ACU", "c$sleep", "ACUCOBOL-GT 8.1.3 Appendices")] {
        fs::write(work.join("o.cbl"), format!("identification division.\nprogram-id. O.\nprocedure division.\np1.\ncall \"{name}\".\nstop run.\n")).unwrap();
        let (all, code) = document(&work, &["check", "--json", "--format", "FREE", "--dialect", dialect, "o.cbl"]);
        assert!(told(&all, RULE).iter().any(|f| f.2 == 5 && f.3.contains(page)) && code == Some(0), "{dialect}: {all}");
    }
    // The rules of Micro Focus or IBM stand in for those of a dialect without any, not their library; named ones bring it.
    let of = |args: &[&str], name: &str| {
        fs::write(work.join("o.cbl"), format!("identification division.\nprogram-id. O.\nprocedure division.\np1.\ncall \"{name}\".\nstop run.\n")).unwrap();
        let (all, _) = document(&work, &[&["check", "--json", "--format", "FREE"][..], args, &["o.cbl"]].concat());
        told(&all, RULE).len()
    };
    assert_eq!([of(&["--dialect", "ACU"], "PC_PRINT_FILE"), of(&["--dialect", "ACU", "--rules", "MF"], "PC_PRINT_FILE")], [0, 1]);
    assert_eq!([of(&["--dialect", "ISO:2002"], "CEEDAYS"), of(&["--dialect", "IBM"], "CEEDAYS")], [0, 1]);
    fs::remove_dir_all(&work).unwrap();
}

/// CHARSET"EBCDIC": X"91" in an item is the number of a routine (prcblr of Object COBOL 4.1) and the letter j (prnals 8.11
/// of Server Express 2.0). check does not know which program is called, and says why, by VALUE and by MOVE. A constant is
/// its literal, the number.
#[test]
fn check_tells_a_number_in_an_ebcdic_item() {
    let work = work("library-check-ebcdic");
    let source = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 n pic x value x\"91\".\n01 o pic x(8).\n78 k value x\"91\".\n01 p usage procedure-pointer.\nprocedure division.\nmove x\"E5\" to o\ncall n\ncall o\ncall k\nset p to entry k\nstop run.\n";
    let of = |source: &str, rule: &str| {
        fs::write(work.join("m.cbl"), source).unwrap();
        let (all, _) = document(&work, &[&["check", "--json"][..], &MF, &["m.cbl"]].concat());
        told(&all, rule).iter().map(|f| f.3.to_string()).collect::<Vec<_>>()
    };
    let ebcdic = format!("$set charset\"ebcdic\"\n{source}");
    let [of_value, of_move] = &of(&ebcdic, "CAL001")[..] else { panic!("two CALLs of an item") };
    assert!(of_value.ends_with("the VALUE of N is X\"91\", which is the number of a routine of the library and a letter of EBCDIC"), "{of_value}");
    assert!(of_move.ends_with("O is given X\"E5\", which is the number of a routine of the library and a letter of EBCDIC"), "{of_move}");
    // Without the directive it is no letter.
    assert!(of(source, "CAL001").iter().all(|w| !w.contains("EBCDIC")));
    for source in [&ebcdic, source] {
        let constants = of(source, RULE);
        assert!(constants.len() == 2 && constants.iter().any(|t| t.starts_with("CALL X\"91\"")) && constants.iter().any(|t| t.starts_with("SET ... TO ENTRY X\"91\"")), "{constants:?}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A program of the user with the name of a routine which Cobaltite has.
const OWN_TOUPPER: &str = "identification division.\nprogram-id. CBL_TOUPPER.\nprocedure division.\ndisplay \"own\"\ngoback.\n";

/// The examples of docs/using/library-routines.md, the same in the three languages (HRCLRHCALL5R; X"91": prcblr of Object
/// COBOL 4.1): what the program shows, and each way out as the page has it, in `run` and compiled; in Java:
/// `library_routines_java.rs`.
#[test]
fn examples_of_the_guide_on_library_routines() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let blocks = |page: &str| -> Vec<String> { fs::read_to_string(docs.join(page)).unwrap().replace('\r', "").split("```").skip(1).step_by(2).map(str::to_string).collect() };
    let all = blocks("using/library-routines.md");
    assert_eq!(all, blocks("zh/using/library-routines.md"));
    assert_eq!(all, blocks("ja/using/library-routines.md"));
    assert_eq!(all.len(), 25, "blocks of the guide");
    let at = all.iter().position(|b| b.contains("program-id. SIZE.")).expect("the block of SIZE");
    let [sized, sized_command, told_of_sized] = &all[at..at + 3] else { unreachable!() };
    let others: Vec<String> = all[..at].iter().chain(&all[at + 3..]).cloned().collect();
    let [program, shown_of_it, stub, answer, number, missing, texts, shown_of_texts, faulty, told_of_faulty, held, shown_of_held, bytes, shown_of_bytes, files, shown_of_files, memory, shown_of_memory, called, shown_of_called, below, told_of_below] = &others[..] else { panic!("{} blocks", all.len()) };
    let work = work("library-guide");
    let write = |name: &str, block: &str| fs::write(work.join(name), block.split_once('\n').unwrap().1).unwrap();
    write("PRINTIT.cbl", program);
    write("PC_PRINT_FILE.cbl", stub);
    write("in.toml", answer);
    write("number.toml", number);
    write("missing.toml", missing);
    fs::write(work.join("N.cbl"), program.split_once('\n').unwrap().1.replace("\"PC_PRINT_FILE\"", "x\"91\"")).unwrap();
    let run = |more: &[&str]| command(&work, &[&["run"][..], &MF, more].concat());
    // The warning, what is displayed and the reason, in this order.
    let lines: Vec<&str> = shown_of_it.lines().skip(1).collect();
    let out = run(&["PRINTIT.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!((String::from_utf8_lossy(&out.stdout).trim_end(), out.status.success()), (lines[1], false), "{}", shown(&out));
    assert!(errors.lines().any(|l| l == lines[0]) && errors.lines().any(|l| l == lines[2]), "{}", shown(&out));
    for (what, more, displayed) in [
        ("a program", &["PRINTIT.cbl", "PC_PRINT_FILE.cbl"][..], "start\nprinted\nend\n"),
        ("an answer", &["--input", "in.toml", "PRINTIT.cbl"], "start\nend\n"),
        ("an answer for a number", &["--input", "number.toml", "N.cbl"], "start\nend\n"),
        ("missing = true", &["--input", "missing.toml", "PRINTIT.cbl"], "start\nno printer\nend\n"),
    ] {
        let out = run(more);
        assert_eq!((String::from_utf8_lossy(&out.stdout).replace('\r', ""), out.status.code()), (displayed.to_string(), Some(0)), "{what}: {}", shown(&out));
    }
    // A routine which is executed (HRCLRHCALL53), and the answer which takes ON EXCEPTION.
    write("TEXTS.cbl", texts);
    let out = run(&["TEXTS.cbl"]);
    assert_eq!((String::from_utf8_lossy(&out.stdout).replace('\r', ""), out.status.code()), (shown_of_texts.split_once('\n').unwrap().1.to_string(), Some(0)), "{}", shown(&out));
    fs::write(work.join("no-texts.toml"), missing.split_once('\n').unwrap().1.replace("PC_PRINT_FILE", "CBL_TOUPPER")).unwrap();
    let out = run(&["--input", "no-texts.toml", "TEXTS.cbl"]);
    assert_eq!((String::from_utf8_lossy(&out.stdout).replace('\r', ""), out.status.code()), ("no routine\nabcdef\n".to_string(), Some(0)), "{}", shown(&out));
    // A program of the user in another file (HRLHLHPDF804), and a CALL which the page does not allow, which is not reached.
    fs::write(work.join("CBL_TOUPPER.cbl"), OWN_TOUPPER).unwrap();
    let out = run(&["TEXTS.cbl", "CBL_TOUPPER.cbl"]);
    assert_eq!((String::from_utf8_lossy(&out.stdout).replace('\r', ""), out.status.code()), ("own\nabcdef\n".to_string(), Some(0)), "{}", shown(&out));
    write("FAULTY.cbl", faulty);
    let out = run(&["FAULTY.cbl"]);
    let told_of_faulty = told_of_faulty.trim();
    assert!(!out.status.success() && out.stdout.is_empty() && String::from_utf8_lossy(&out.stderr).lines().any(|l| l == told_of_faulty), "{}", shown(&out));
    let out = run(&["--input", "no-texts.toml", "FAULTY.cbl"]);
    assert_eq!((String::from_utf8_lossy(&out.stdout).trim_end(), out.status.code()), ("start", Some(0)), "{}", shown(&out));
    // The status goes to the occurrence of the time of the CALL (MLM-142; ANSI X3.23-1985 IV-18, HRCLRHCALL18), compiled too: below.
    write("HELD.cbl", held);
    let shown_of_held = shown_of_held.split_once('\n').unwrap().1;
    let out = run(&["HELD.cbl"]);
    assert_eq!((String::from_utf8_lossy(&out.stdout).replace('\r', ""), out.status.code()), (shown_of_held.to_string(), Some(0)), "{}", shown(&out));
    // Byte-stream files (HRCLRHCALL3K, HRCLRHCALL7C): the status of a read over the end is UCA051, asked where it is looked at.
    // After flags 128 check knows that the buffer is as it was (MLB-081).
    // The blocks stand in an item of a list, two columns in.
    let [sized, sized_command, told_of_sized] = [sized, sized_command, told_of_sized].map(|b| b.replace("\n  ", "\n"));
    write("SIZE.cbl", &sized);
    let told = |out: &std::process::Output| String::from_utf8_lossy(&out.stdout).replace('\r', "").replace(&format!("{}/", work.display()), "");
    let words: Vec<&str> = sized_command.split_whitespace().skip_while(|w| *w != "cobaltite").skip(1).collect();
    let out = command(&work, &words);
    assert_eq!((told(&out), out.status.code()), (told_of_sized.split_once('\n').unwrap().1.to_string(), Some(0)), "{}", shown(&out));
    write("SIZE.cbl", &sized.replace("01 buffer pic x(5).", "01 buffer pic x(5) value spaces."));
    let out = command(&work, &words);
    assert_eq!((told(&out), out.status.code()), (String::new(), Some(0)), "{}", shown(&out));
    write("BYTES.cbl", bytes);
    let shown_of_bytes = shown_of_bytes.split_once('\n').unwrap().1;
    let out = run(&["BYTES.cbl"]);
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stdout) == *shown_of_bytes && shown(&out).contains("UCA051"), "{}", shown(&out));
    let out = run(&["--unspecified", "UCA051=unguaranteed", "BYTES.cbl"]);
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).starts_with(shown_of_bytes) && shown(&out).contains("UCA051"), "{}", shown(&out));
    // Whole files and folders (HRCLRHCALL7J, HRCLRHCALL1N): the number for a missing folder is UCA057, asked where it is looked at.
    write("FILES.cbl", files);
    let shown_of_files = shown_of_files.split_once('\n').unwrap().1;
    let out = run(&["FILES.cbl"]);
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stdout) == *shown_of_files && shown(&out).contains("UCA057"), "{}", shown(&out));
    let out = run(&["--unspecified", "UCA057=unguaranteed", "FILES.cbl"]);
    let displayed = String::from_utf8_lossy(&out.stdout);
    assert!(displayed.starts_with(shown_of_files) && displayed.contains("14601") && shown(&out).contains("UCA057"), "{}", shown(&out));
    // Memory (HRCLRHCALL1B, HRCLRHCALL27): the record is on storage which is gone; a pointer below level 01, in a branch which is not
    // reached, is refused before the run (UCA074).
    write("MEMORY.cbl", memory);
    let shown_of_memory = shown_of_memory.split_once('\n').unwrap().1;
    let out = run(&["MEMORY.cbl"]);
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stdout).replace('\r', "") == *shown_of_memory && shown(&out).contains("storage which is gone"), "{}", shown(&out));
    // A called program which allocates the memory, and the caller which takes its address (HRLHLHPDF804, HRLHLHEXAM04).
    write("MEMCALL.cbl", called);
    let shown_of_called = shown_of_called.split_once('\n').unwrap().1;
    let out = run(&["MEMCALL.cbl"]);
    assert_eq!((String::from_utf8_lossy(&out.stdout).replace('\r', "").as_str(), out.status.code()), (shown_of_called, Some(0)), "{}", shown(&out));
    write("BELOW.cbl", below);
    let out = run(&["BELOW.cbl"]);
    let told_of_below = told_of_below.trim();
    assert!(!out.status.success() && out.stdout.is_empty() && String::from_utf8_lossy(&out.stderr).lines().any(|l| l.starts_with(told_of_below) && l.contains("UCA074")), "{}", shown(&out));
    let out = run(&["--unspecified", "UCA074=unguaranteed", "BELOW.cbl"]);
    assert_eq!((String::from_utf8_lossy(&out.stdout).trim_end(), out.status.code()), ("start", Some(0)), "{}", shown(&out));
    // Compiled, the description comes from COBALTITE_INPUT.
    match native::options() {
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
        Ok(options) => {
            let compiled = |files: &[&str], input: Option<&str>| {
                let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("compile").args(MF).args(options).args(["-o", "program"]).args(files).current_dir(&work).output().unwrap();
                assert!(made.status.success(), "{files:?}: {}", shown(&made));
                let mut program = Command::new(work.join("program"));
                program.current_dir(&work).stdin(Stdio::null()).env_remove("COBALTITE_INPUT");
                input.map(|i| program.env("COBALTITE_INPUT", work.join(i)));
                (made, program.output().unwrap())
            };
            let (made, out) = compiled(&["PRINTIT.cbl"], None);
            assert!(String::from_utf8_lossy(&made.stderr).lines().any(|l| l == lines[0]), "{}", shown(&made));
            assert_eq!((String::from_utf8_lossy(&out.stdout).trim_end(), out.status.success()), (lines[1], false), "{}", shown(&out));
            assert!(String::from_utf8_lossy(&out.stderr).lines().any(|l| l == lines[2]), "{}", shown(&out));
            for (files, input, displayed) in [
                (&["PRINTIT.cbl", "PC_PRINT_FILE.cbl"][..], None, "start\nprinted\nend\n"),
                (&["PRINTIT.cbl"], Some("in.toml"), "start\nend\n"),
                (&["N.cbl"], Some("number.toml"), "start\nend\n"),
                (&["PRINTIT.cbl"], Some("missing.toml"), "start\nno printer\nend\n"),
                (&["TEXTS.cbl"], None, "ABCdef\n"),
                (&["TEXTS.cbl"], Some("no-texts.toml"), "no routine\nabcdef\n"),
                (&["TEXTS.cbl", "CBL_TOUPPER.cbl"], None, "own\nabcdef\n"),
                (&["FAULTY.cbl"], Some("no-texts.toml"), "start\n"),
                (&["HELD.cbl"], None, shown_of_held),
                (&["MEMCALL.cbl"], None, shown_of_called),
            ] {
                let (_, out) = compiled(files, input);
                assert_eq!((String::from_utf8_lossy(&out.stdout).replace('\r', ""), out.status.code()), (displayed.to_string(), Some(0)), "{files:?}: {}", shown(&out));
            }
        }
    }
    // A description without the date: the program needs it from there.
    fs::write(work.join("D.cbl"), "identification division.\nprogram-id. D.\ndata division.\nworking-storage section.\n01 d pic 9(6).\nprocedure division.\naccept d from date\ndisplay \"end\"\nstop run.\n").unwrap();
    assert_eq!(run(&["D.cbl"]).status.code(), Some(0));
    assert!(!run(&["--input", "in.toml", "D.cbl"]).status.success());
    fs::remove_dir_all(&work).unwrap();
}

/// MLM-075: a physical and a logical cancel free the memory alike, so `default_cancel_mode` is accepted and changes nothing
/// (qdb1742951686781; HRCLRHCALL1B, "canceled (logically or physically)").
#[test]
fn cancel_frees_the_memory_with_each_cancel_mode_qdb1742951686781() {
    let work = work("library-cancel-mode");
    let cases = cases(LIBRARY);
    let case = cases.iter().find(|c| c.title.starts_with("mlm-066-0 ")).unwrap();
    let here = folder(&work, case);
    let is_compiled = match native::options() {
        Err(why) => {
            eprintln!("Skipped: compiled programs: {why}.");
            false
        }
        Ok(options) => {
            let made = cobaltite("compile", case, &here).args(options).args(["-o", "program"]).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            true
        }
    };
    for mode in 0..3 {
        fs::write(here.join("cobconfig"), format!("set default_cancel_mode={mode}\n")).unwrap();
        let ran = |mut c: Command| c.current_dir(&here).stdin(Stdio::null()).env("COBCONFIG", here.join("cobconfig")).output().unwrap();
        let out = ran(cobaltite("run", case, &here));
        assert!(!differs(case, case.told.as_ref(), &out), "run, {mode}: {}", shown(&out));
        if is_compiled {
            let out = ran(Command::new(here.join("program")));
            assert!(!differs(case, case.told.as_ref(), &out), "compiled, {mode}: {}", shown(&out));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A program of IBM which calls one of Micro Focus: the number of a routine is read by the dialect of the program which makes
/// the CALL (X"91": prcblr of Object COBOL 4.1), interpreted and compiled, and `[[calls]]` answers it.
#[test]
fn programs_of_two_dialects() {
    let work = work("library-dialects");
    fs::write(work.join("cobaltite.toml"), "[project]\nname = \"p\"\n\n[source]\nformat = \"free\"\ndialect = \"ibm\"\n\n[[override]]\nfiles = \"sub.cbl\"\ndialect = \"mf\"\n").unwrap();
    // DYNAM (Enterprise COBOL 6.4 Programming Guide): a run has one rule for CALL.
    fs::write(work.join("m.cbl"), "cbl dynam\nidentification division.\nprogram-id. M.\nprocedure division.\n    display \"start\"\n    call \"SUB\"\n    display \"end\"\n    stop run.\n").unwrap();
    let sub = |data: &str, name: &str| format!("identification division.\nprogram-id. SUB.\ndata division.\nworking-storage section.\n{data}procedure division.\ndisplay \"sub\"\ncall {name} on exception display \"E\" end-call\ngoback.\n");
    fs::write(work.join("in.toml"), "format = 1\n[[calls]]\nprogram = 'X\"91\"'\nreturn-code = 0\n").unwrap();
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    for (what, source) in [("literal", sub("", "x\"91\"")), ("item", sub("01 n pic x value x\"91\".\n", "n"))] {
        fs::write(work.join("sub.cbl"), source).unwrap();
        let checks = |way: &str, plain: Output, answered: Output| {
            let all = shown(&plain);
            assert_eq!((String::from_utf8_lossy(&plain.stdout).replace('\r', ""), plain.status.success()), ("start\nsub\n".to_string(), false), "{what}, {way}: {all}");
            assert!(all.contains("CALL X\"91\", a routine of the Micro Focus library (prcblr, Object COBOL 4.1)"), "{what}, {way}: {all}");
            assert_eq!((String::from_utf8_lossy(&answered.stdout).replace('\r', ""), answered.status.code()), ("start\nsub\nend\n".to_string(), Some(0)), "{what}, {way}: {}", shown(&answered));
        };
        checks("run", command(&work, &["run", "--project", ".", "m.cbl", "sub.cbl"]), command(&work, &["run", "--project", ".", "--input", "in.toml", "m.cbl", "sub.cbl"]));
        if let Ok(options) = options {
            let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["compile", "--project", "."]).args(options).args(["-o", "program", "m.cbl", "sub.cbl"]).current_dir(&work).output().unwrap();
            assert!(made.status.success(), "{}", shown(&made));
            let program = |input: bool| {
                let mut c = Command::new(work.join("program"));
                c.current_dir(&work).stdin(Stdio::null()).env_remove("COBALTITE_INPUT");
                if input {
                    c.env("COBALTITE_INPUT", work.join("in.toml"));
                }
                c.output().unwrap()
            };
            checks("compiled", program(false), program(true));
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `check --for`: a finding of the severity of its rule, which makes the command fail as in lint; the settings of
/// `[lint]` and the comments of the source count (HRCLRHCALL5R).
#[test]
fn check_for_gives_them_their_severity() {
    let work = work("library-for");
    let one = "identification division.\nprogram-id. M.\nprocedure division.\ncall \"PC_PRINT_FILE\" on exception display \"E\" end-call\nstop run.\n";
    let allowed = one.replace("end-call\n", "end-call *> cobaltite-lint: allow CAL003\n");
    let project = |rules: &str| format!("[project]\nname = \"p\"\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n{rules}");
    let set = |severity: &str| format!("\n[lint]\nrules = {{ CAL003 = \"{severity}\" }}\n");
    for (what, source, rules, severity, exit) in [
        ("by default", one, String::new(), Some("warning"), 1),
        ("error", one, set("error"), Some("error"), 1),
        ("info", one, set("info"), Some("info"), 0),
        ("off", one, set("off"), None, 0),
        ("allowed by a comment", allowed.as_str(), String::new(), None, 0),
    ] {
        fs::write(work.join("m.cbl"), source).unwrap();
        fs::write(work.join("cobaltite.toml"), project(&rules)).unwrap();
        for asked in ["run", "run,compile,java"] {
            let (all, code) = document(&work, &["check", "--json", "--for", asked, "--project", ".", "m.cbl"]);
            assert_eq!(told(&all, RULE).iter().map(|f| f.0).collect::<Vec<_>>(), Vec::from_iter(severity), "{what}: {all}");
            assert_eq!((code, &all["exit"]), (Some(exit), &json!(exit)), "{what}: {all}");
            // The commands do not refuse the program: it runs until the CALL is reached.
            assert_eq!(all["for"]["run"]["refused"], 0, "{what}: {all}");
        }
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The rule `lint.call.library-routine` (HRCLRHCALL5R): a warning, with another severity, off, and allowed by a comment.
#[test]
fn lint_rule_cal003() {
    let work = work("library-lint");
    fs::write(work.join("m.cbl"), SEVERAL).unwrap();
    let lint = |more: &[&str]| document(&work, &[&["lint", "--json"][..], &MF, more, &["m.cbl"]].concat());
    let (all, code) = lint(&[]);
    assert_eq!(told(&all, RULE).iter().map(|f| (f.0, f.1, f.2)).collect::<Vec<_>>(), [("warning", "lint", 9), ("warning", "lint", 10), ("warning", "lint", 11), ("warning", "lint", 13), ("warning", "lint", 14), ("warning", "lint", 15), ("warning", "lint", 16), ("warning", "lint", 17)], "{all}");
    assert_eq!(code, Some(1), "{all}");
    let (all, code) = lint(&["--rule", "lint.call.library-routine=info"]);
    assert_eq!((told(&all, RULE).iter().filter(|f| f.0 == "info").count(), code), (8, Some(0)), "{all}");
    let (all, code) = lint(&["--rule", "CAL003=off"]);
    assert_eq!((told(&all, RULE).len(), code), (0, Some(0)), "{all}");
    fs::write(work.join("m.cbl"), SEVERAL.replacen("end-call\n", "end-call *> cobaltite-lint: allow CAL003\n", 1)).unwrap();
    let (all, _) = lint(&[]);
    assert_eq!(told(&all, RULE).iter().map(|f| f.2).collect::<Vec<_>>(), [10, 11, 13, 14, 15, 16, 17], "{all}");
    fs::remove_dir_all(&work).unwrap();
}

/// Line 11: a literal; 12: an item whose value is known; 13: a number; 14: a routine which is executed only for a CALL
/// (HRCLRHCALL53); 15: a name on no list; 16: an item whose value is not known.
const ADDRESSES: &str = "identification division.
program-id. M.
data division.
working-storage section.
01 n pic x(20) value \"PC_PRINT_FILE\".
01 u pic x(20).
01 p usage procedure-pointer.
01 q usage procedure-pointer.
procedure division.
accept u
set p q to entry \"PC_PRINT_FILE\"
set p to entry n
set p to entry x\"91\"
set p to entry \"CBL_TOUPPER\"
set p to entry \"CBL_MYPROG\"
set p to entry u
stop run.
";

/// SET ... TO ENTRY of a routine in `check`, `lint` and `check --for`, with the words of `run` (HRCLRHCALL5R; X"91": prcblr
/// of Object COBOL 4.1); a program of the name in another file takes its place, and a comment or the setting turns it off.
#[test]
fn check_and_lint_tell_set_to_entry() {
    let work = work("library-addresses");
    fs::write(work.join("m.cbl"), ADDRESSES).unwrap();
    let ask = |command: &str, more: &[&str]| document(&work, &[&[command, "--json"][..], &MF, more, &["m.cbl"]].concat());
    let (all, code) = ask("check", &[]);
    let found = told(&all, RULE);
    assert_eq!(found.iter().map(|f| (f.0, f.1, f.2)).collect::<Vec<_>>(), [11, 12, 13, 14].map(|line| ("info", "remark", line)), "{all}");
    for (f, text) in found.iter().zip([
        "SET ... TO ENTRY \"PC_PRINT_FILE\": a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. The run ends there if it is reached",
        "SET ... TO ENTRY \"PC_PRINT_FILE\": a routine",
        "SET ... TO ENTRY X\"91\": a routine of the Micro Focus library (prcblr, Object COBOL 4.1)",
        "SET ... TO ENTRY \"CBL_TOUPPER\": a routine of the Micro Focus library (HRCLRHCALL53, Enterprise Developer 11.0), which Cobaltite executes only for a CALL of its name",
    ]) {
        assert!(f.3.starts_with(text) && !f.3.contains("ON EXCEPTION"), "{all}");
    }
    assert_eq!(code, Some(0), "{all}");
    let (all, code) = ask("lint", &[]);
    assert_eq!(told(&all, RULE).iter().map(|f| (f.0, f.1, f.2)).collect::<Vec<_>>(), [11, 12, 13, 14].map(|line| ("warning", "lint", line)), "{all}");
    assert_eq!(code, Some(1), "{all}");
    assert!(told(&ask("lint", &["--rule", "CAL003=off"]).0, RULE).is_empty());
    let (all, code) = ask("check", &["--for", "run"]);
    assert_eq!((told(&all, RULE).iter().map(|f| (f.0, f.2)).collect::<Vec<_>>(), code), ([11, 12, 13, 14].map(|line| ("warning", line)).to_vec(), Some(1)), "{all}");
    fs::write(work.join("p.cbl"), "identification division.\nprogram-id. PC_PRINT_FILE.\nprocedure division.\ngoback.\n").unwrap();
    let (all, _) = ask("check", &["p.cbl"]);
    assert_eq!(told(&all, RULE).iter().map(|f| f.2).collect::<Vec<_>>(), [13, 14], "{all}");
    fs::write(work.join("m.cbl"), ADDRESSES.replacen("entry x\"91\"", "entry x\"91\" *> cobaltite-lint: allow CAL003", 1)).unwrap();
    for (command, more) in [("lint", &[][..]), ("check", &["--for", "run"])] {
        let (all, _) = ask(command, more);
        assert_eq!(told(&all, RULE).iter().map(|f| f.2).collect::<Vec<_>>(), [11, 12, 14], "{command}: {all}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `run --json`: a warning of kind `library` at the CALL, and the failure where the run ends (HRCLRHCALL5R).
#[test]
fn run_json_has_the_warning_and_the_failure() {
    let work = work("library-json");
    fs::write(work.join("m.cbl"), "identification division.\nprogram-id. M.\nprocedure division.\ndisplay \"start\"\ncall \"PC_PRINT_FILE\" on exception display \"E\" end-call\nstop run.\n").unwrap();
    let (all, code) = document(&work, &[&["run", "--json"][..], &MF, &["m.cbl"]].concat());
    let found = told(&all, "run.call.library-routine");
    assert_eq!(found.iter().map(|f| (f.0, f.1, f.2)).collect::<Vec<_>>(), [("warning", "library", 5)], "{all}");
    assert!(code != Some(0) && all.to_string().contains("so ON EXCEPTION is not taken"), "{all}");
    fs::remove_dir_all(&work).unwrap();
}

/// The graph of a routine which is executed: its page, and what it reads and writes of its arguments (HRCLRHCALL53,
/// HRCLRHCALL3I, HRCLRHCALL74); X"AF" and those which Cobaltite does not have are above. And check, which tells a fault of the
/// CALL with its line and fails, and nothing of a right one.
#[test]
fn graph_and_check_of_executed_routines() {
    let work = work("library-executed");
    let source = "identification division.
program-id. M.
data division.
working-storage section.
01 s pic x(8) value \"abcdefgh\".
01 t pic x(8) value \"abcdefgh\".
01 b pic x comp-x value 1.
procedure division.
call \"CBL_TOUPPER\" using s by value 8
call \"CBL_OR\" using s t by value 8
call x\"F4\" using b t
stop run.
";
    fs::create_dir_all(work.join("p/src")).unwrap();
    fs::write(work.join("p/src/m.cbl"), source).unwrap();
    fs::write(work.join("p/cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let out = command(&work, &["analyze", "--compress", "none", "--project", "p", "-o", "out"]);
    assert_eq!(out.status.code(), Some(0), "{}", shown(&out));
    let lines = |file: &str| fs::read_to_string(work.join("out").join(file)).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect::<Vec<Value>>();
    let graph = [lines("graph.ndjson"), lines("links.jsonl")].concat();
    for (name, page) in [("CBL_TOUPPER", "HRCLRHCALL53"), ("CBL_OR", "HRCLRHCALL3I"), ("X\"F4\"", "HRCLRHCALL74")] {
        let of = graph.iter().find(|v| v["id"] == format!("routine:{name}")).unwrap_or_else(|| panic!("{name}"));
        assert_eq!((&of["properties"]["page"], &of["properties"]["executed"]), (&json!(page), &json!(true)), "{of}");
        // The statement which calls it, and what it uses.
        let call = graph.iter().find(|v| v["label"] == "CALLS" && v["end"]["id"] == format!("routine:{name}")).unwrap();
        let mut uses: Vec<(String, String)> = graph
            .iter()
            .filter(|v| v["label"] == "USES" && v["start"]["id"] == call["start"]["id"])
            .map(|v| (v["end"]["id"].as_str().unwrap().rsplit(['/', '.']).next().unwrap().to_string(), v["properties"]["access"].as_str().unwrap().to_string()))
            .collect();
        uses.sort();
        let expected: &[(&str, &str)] = match name {
            "CBL_TOUPPER" => &[("S", "update")],
            "CBL_OR" => &[("S", "read"), ("T", "update")],
            _ => &[("B", "write"), ("T", "read")],
        };
        assert_eq!(uses.iter().map(|(i, a)| (i.as_str(), a.as_str())).collect::<Vec<_>>(), expected, "{name}");
    }
    let check = |source: &str| {
        fs::write(work.join("m.cbl"), source).unwrap();
        document(&work, &[&["check", "--json"][..], &MF, &["m.cbl"]].concat())
    };
    let (all, code) = check(source);
    assert_eq!((told(&all, RULE).len(), code), (0, Some(0)), "{all}");
    let (all, code) = check(&source.replace("using s by value 8", "using s"));
    let found = all["diagnostics"].as_array().unwrap().iter().find(|d| d["text"].as_str().unwrap().contains("with 1 of the 2 parameters of its page")).unwrap_or_else(|| panic!("{all}"));
    assert!(found["severity"] != "info" && found["position"]["line"] == 9, "{all}");
    assert_ne!(code, Some(0), "{all}");
    fs::remove_dir_all(&work).unwrap();
}

/// CBL_ALLOC_MEM and CBL_FREE_MEM (HRCLRHCALL1B, HRCLRHCALL27), MLM-088 to MLM-094 of design/cases/mf-library-memory.tsv: the graph has
/// their pages and what they read and write. Check says nothing of a right CALL, also of ADDRESS OF a record of LINKAGE; it
/// names each CALL which is refused before the run, and an address which only a copy gets (HRLHLHPDF804).
#[test]
fn graph_and_check_of_the_routines_for_memory() {
    let work = work("library-memory-check");
    let program = |data: &str, statements: &str| {
        format!("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 p pointer.\n01 n pic x(4) comp-5 value 64.\n01 f pic x(4) comp-5 value 0.\n01 rc pic x(4) comp-5.\n{data}linkage section.\n01 a pic x(64).\nprocedure division.\n{statements}\nif rc not = 0 display \"no\" end-if\nstop run.\n")
    };
    let right = program("", "call \"CBL_ALLOC_MEM\" using p by value n f returning rc\nset address of a to p\nmove \"x\" to a\ndisplay a\ncall \"CBL_FREE_MEM\" using by value p returning rc");
    fs::create_dir_all(work.join("p/src")).unwrap();
    fs::write(work.join("p/src/m.cbl"), &right).unwrap();
    fs::write(work.join("p/cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let out = command(&work, &["analyze", "--compress", "none", "--project", "p", "-o", "out"]);
    assert_eq!(out.status.code(), Some(0), "{}", shown(&out));
    let lines = |file: &str| fs::read_to_string(work.join("out").join(file)).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect::<Vec<Value>>();
    let graph = [lines("graph.ndjson"), lines("links.jsonl")].concat();
    for (name, page, expected) in [
        ("CBL_ALLOC_MEM", "HRCLRHCALL1B", &[("F", "read"), ("N", "read"), ("P", "write"), ("RC", "write")][..]),
        ("CBL_FREE_MEM", "HRCLRHCALL27", &[("P", "read"), ("RC", "write")]),
    ] {
        let of = graph.iter().find(|v| v["id"] == format!("routine:{name}")).unwrap_or_else(|| panic!("{name}"));
        assert_eq!((&of["properties"]["page"], &of["properties"]["executed"]), (&json!(page), &json!(true)), "{of}");
        let call = graph.iter().find(|v| v["label"] == "CALLS" && v["end"]["id"] == format!("routine:{name}")).unwrap();
        let of_call = graph.iter().filter(|v| v["label"] == "USES" && v["start"]["id"] == call["start"]["id"]);
        let mut uses: Vec<(&str, &str)> = of_call.map(|v| (v["end"]["id"].as_str().unwrap().rsplit(['/', '.']).next().unwrap(), v["properties"]["access"].as_str().unwrap())).collect();
        uses.sort();
        assert_eq!(uses, expected, "{name}");
    }
    // MLM-091 to MLM-093: the memory is no item, so each statement which gives a record an address there tells `address` (the CALL
    // too, for ADDRESS OF), and what is written by the name of a record reaches the reads by that name. That B is the same memory
    // is told so at its SET.
    let records = program("", "call \"CBL_ALLOC_MEM\" using p by value n f returning rc\nset address of a to p\nset address of b to p\nmove \"x\" to a\ndisplay b\ndisplay a\n\
                               call \"CBL_ALLOC_MEM\" using address of a by value n f returning rc\ndisplay a")
        .replace("01 a pic x(64).", "01 a pic x(64).\n01 b pic x(64).");
    fs::write(work.join("p/src/m.cbl"), &records).unwrap();
    let out = command(&work, &["analyze", "--compress", "none", "--project", "p", "-o", "records"]);
    assert_eq!(out.status.code(), Some(0), "{}", shown(&out));
    let graph: Vec<Value> = fs::read_to_string(work.join("records/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let number = |id: &Value| id.as_str().unwrap().rsplit('#').next().unwrap().parse::<usize>().unwrap();
    let is_untold = |v: &&Value| v["properties"]["unknown"].as_array().is_some_and(|all| all.contains(&json!("address")));
    let mut untold: Vec<usize> = graph.iter().filter(|v| v["labels"][0] == "Statement").filter(is_untold).map(|v| number(&v["id"])).collect();
    untold.sort();
    assert_eq!(untold, [2, 3, 7]);
    let sets: Vec<&Value> = graph.iter().filter(|v| v["label"] == "DEFINES_INTO" && number(&v["start"]["id"]) == 4).map(|v| &v["end"]["id"]).collect();
    let reads: Vec<usize> = graph.iter().filter(|v| v["label"] == "REACHES" && sets.contains(&&v["start"]["id"])).map(|v| number(&v["end"]["id"])).collect();
    assert!(reads.contains(&6) && reads.contains(&8) && !reads.contains(&5), "{reads:?}");
    let check = |source: &str, more: &[&str]| {
        fs::write(work.join("m.cbl"), source).unwrap();
        document(&work, &[&["check", "--json"][..], &MF, more, &["m.cbl"]].concat())
    };
    let texts = |all: &Value| all["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains("CBL_")).map(|d| (d["severity"].as_str().unwrap().to_string(), d["text"].as_str().unwrap().to_string())).collect::<Vec<_>>();
    let register = program("", "call \"CBL_ALLOC_MEM\" using address of a by value n f returning rc\nmove \"x\" to a\ndisplay a");
    for source in [&right, &register] {
        let (all, code) = check(source, &[]);
        assert_eq!((texts(&all).len(), told(&all, RULE).len(), code), (0, 0, Some(0)), "{all}");
    }
    let alloc = |pointer: &str, rest: &str| format!("call \"CBL_ALLOC_MEM\" using {pointer} {rest} returning rc");
    let no_pointer = "is no POINTER with as many bytes as an address";
    for (data, statement, text) in [
        ("", alloc("p", "by value n"), "with 2 of the 3 parameters of its page"),
        ("", alloc("p", "n f"), "with mem-size BY REFERENCE"),
        ("", alloc("by value p", "n f"), "with mem-pointer BY VALUE"),
        ("", "call \"CBL_FREE_MEM\" using p returning rc".to_string(), "with mem-pointer BY REFERENCE"),
        ("01 x pic x(4) comp-5.\n", alloc("x", "by value n f"), no_pointer),
        ("01 x.\n03 y pointer.\n", alloc("x", "by value n f"), no_pointer),
        ("01 x procedure-pointer.\n", alloc("x", "by value n f"), no_pointer),
        ("01 x pic 9(4).\n", alloc("p", "by value x f"), "with mem-size in an item which is no binary integer of 4 bytes"),
        ("01 x.\n03 y pointer.\n", alloc("y", "by value n f"), "allocate into a pointer at level 01, then SET y TO it"),
        ("01 w pic x.\n", "call \"CBL_FREE_MEM\" using by value p returning w".to_string(), "the status is one (HRCLRHCALL18)"),
    ] {
        let (all, code) = check(&program(data, &statement), &[]);
        let found = texts(&all);
        assert!(found.len() == 1 && found[0].0 != "info" && found[0].1.contains(text) && code != Some(0), "{statement}: {all}");
    }
    // The point UCA074 where it is accepted, and what only a copy gets.
    let below = program("01 x.\n03 y pointer.\n", &alloc("y", "by value n f"));
    let (all, code) = check(&below, &["--unspecified", "UCA074=unguaranteed"]);
    assert_eq!((texts(&all).len(), code), (0, Some(0)), "{all}");
    for pointer in ["by content p", "address of n"] {
        let (all, code) = check(&program("", &alloc(pointer, "by value n f")), &[]);
        let found = texts(&all);
        assert!(found.len() == 1 && found[0].1.contains("what it gives is lost") && code == Some(0), "{pointer}: {all}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// MLM-044: with MS and without UPDATE a field of the screen starts empty (HRLHLHDMSO01U909), so ACCEPT does not look at an item in new
/// memory (HRCLRHCALL1B), and what is typed is known, with `run` and compiled.
#[test]
fn accept_of_an_empty_field_into_new_memory_hrlhlhdmso01u909() {
    let work = work("library-memory-screen");
    let source = "      $set ms\"2\" sourceformat\"free\"\nidentification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 p pointer.\nlinkage section.\n\
                  01 a pic x(6).\nprocedure division.\ncall \"CBL_ALLOC_MEM\" using p by value 6 0\nset address of a to p\naccept a at 0101\n\
                  if a = \"abc\" move 7 to return-code end-if\nstop run.\n";
    fs::write(work.join("m.cbl"), source).unwrap();
    fs::write(work.join("in.toml"), "format = 1\nkeys = [\"abc{Enter}\"]\n").unwrap();
    let ran = command(&work, &["run", "--dialect", "MF", "--input", "in.toml", "m.cbl"]);
    assert_eq!(ran.status.code(), Some(7), "{}", shown(&ran));
    match native::options() {
        Ok(options) => {
            let mut words = vec!["compile", "--dialect", "MF", "m.cbl", "-o", "program"];
            words.extend(options.iter().map(String::as_str));
            let made = command(&work, &words);
            assert!(made.status.success(), "{}", shown(&made));
            let compiled = Command::new(work.join("program")).current_dir(&work).stdin(Stdio::null()).env("COBALTITE_INPUT", work.join("in.toml")).output().unwrap();
            assert_eq!((compiled.status.code(), &compiled.stdout), (Some(7), &ran.stdout), "{}", shown(&compiled));
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    fs::remove_dir_all(&work).unwrap();
}

/// Without MS a field of the screen shows what the item has, so new memory needs `MOVE SPACES TO` the item first, as
/// docs/using/library-routines.md tells: then the ACCEPT gets its value and the run goes on (HRLHLHPDF801, HRCLRHCALL1B). MLM-044.
#[test]
fn accept_of_a_field_into_new_memory_after_move_spaces_hrlhlhpdf801_hrclrhcall1b() {
    let work = work("library-memory-screen-spaces");
    let source = "      $set sourceformat\"free\"\nidentification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 p pointer.\nlinkage section.\n\
                  01 a pic x(6).\nprocedure division.\ncall \"CBL_ALLOC_MEM\" using p by value 6 0\nset address of a to p\nmove spaces to a\naccept a at 0101\n\
                  if a = \"abc\" move 7 to return-code end-if\nstop run.\n";
    fs::write(work.join("m.cbl"), source).unwrap();
    fs::write(work.join("in.toml"), "format = 1\nkeys = [\"abc{Enter}\"]\n").unwrap();
    let ran = command(&work, &["run", "--dialect", "MF", "--input", "in.toml", "m.cbl"]);
    assert_eq!(ran.status.code(), Some(7), "{}", shown(&ran));
    match native::options() {
        Ok(options) => {
            let mut words = vec!["compile", "--dialect", "MF", "m.cbl", "-o", "program"];
            words.extend(options.iter().map(String::as_str));
            let made = command(&work, &words);
            assert!(made.status.success(), "{}", shown(&made));
            let compiled = Command::new(work.join("program")).current_dir(&work).stdin(Stdio::null()).env("COBALTITE_INPUT", work.join("in.toml")).output().unwrap();
            assert_eq!((compiled.status.code(), &compiled.stdout), (Some(7), &ran.stdout), "{}", shown(&compiled));
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    let java = command(&work, &["java", "--dialect", "MF", "-o", "java", "m.cbl"]);
    assert!(!java.status.success() && String::from_utf8_lossy(&java.stderr).contains("ACCEPT on the screen"), "{}", shown(&java));
    fs::remove_dir_all(&work).unwrap();
}

/// MLM-167: check tells for run and compile what each of them refuses, at the default and with UCA078 accepted (HRCLRHCALL1B, HRLHLHPDFC03).
#[test]
fn check_tells_an_address_of_two_parameters_with_one_storage_hrclrhcall1b_hrlhlhpdfc03() {
    let work = work("library-memory-two-parameters");
    let case = cases(LIBRARY).into_iter().find(|c| c.title.starts_with("mlm-167 ")).unwrap();
    fs::write(work.join("m.cbl"), &case.source).unwrap();
    for level in [&[][..], &["--unspecified", "UCA078=unguaranteed"]] {
        let (all, _) = document(&work, &[&["check", "--json", "--for", "run,compile"][..], &MF, level, &["m.cbl"]].concat());
        let texts: Vec<&str> = all["diagnostics"].as_array().unwrap().iter().filter(|d| !d["refused_by"].is_null()).map(|d| d["text"].as_str().unwrap()).collect();
        assert!(texts.iter().any(|t| t.contains(case.told.as_deref().unwrap())), "{level:?}: {all}");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// MLM-169: what a routine changes behind the item which it gets, by its number of bytes (HRCLRHCALL53, HRCLRHCALL1E), lint tells of the
/// item there, and what is refused (CBL_READ_FILE, HRCLRHCALL3K) it does not. So no routine changes a neighbour of which lint says nothing.
#[test]
fn what_a_routine_changes_behind_its_item_is_told_by_lint_hrclrhcall53_hrclrhcall3k() {
    use cobaltite_rules::libraries::{all_executed, Reach};
    let work = work("library-behind-an-item");
    let program = |call: &str, show: &str| {
        format!("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 q.\n 05 qa pic x value \"a\".\n 05 qd pic x(3).\n01 s0 pic x(4) value x\"00000000\".\n01 s1 pic x(4) value x\"FFFFFFFF\".\n\
                 01 h pic x(4) comp-5 value 0.\n01 off pic x(8) comp-x value 0.\n01 cnt pic x(4) comp-x value 4.\n01 b pic x comp-x value 3.\n01 z pic x comp-x value 0.\n01 nm pic x(9) value \"a.dat\".\n\
                 procedure division.\nmove \"bCd\" to qd\n{call}\ndisplay {show}\nmove 0 to return-code stop run.\n")
    };
    let unused = "QD is given a value, but it is never used";
    let remark = |source: &str| {
        fs::write(work.join("m.cbl"), source).unwrap();
        let out = shown(&command(&work, &[&["lint"][..], &MF, &["m.cbl"]].concat()));
        out.lines().find(|l| l.contains(unused)).unwrap_or_else(|| panic!("{out}")).to_string()
    };
    let options = native::options();
    let mut routines = 0;
    for e in all_executed().iter().filter(|e| e.parameters.iter().any(|p| p.count.is_some_and(|c| c.reach == Reach::Storage))) {
        routines += 1;
        let name = e.routine.name;
        let call = |source: &str| format!("call \"{name}\" using {source}qa by value 4");
        let calls = if e.parameters.len() == 2 { vec![call("")] } else { vec![call("s0 "), call("s1 ")] };
        let mut is_changed = false;
        for call in &calls {
            fs::write(work.join("m.cbl"), program(call, "q")).unwrap();
            let ran = command(&work, &[&["run"][..], &MF, &["m.cbl"]].concat());
            assert!(ran.status.success() && ran.stdout.len() >= 5, "{name}: {}", shown(&ran));
            is_changed |= &ran.stdout[1..4] != b"bCd";
            if let Ok(options) = options {
                let options: Vec<&str> = options.iter().map(String::as_str).collect();
                let made = command(&work, &[&["compile", "-o", "program"][..], &MF, &options, &["m.cbl"]].concat());
                assert!(made.status.success(), "{name}: {}", shown(&made));
                let compiled = Command::new(work.join("program")).current_dir(&work).stdin(Stdio::null()).output().unwrap();
                assert_eq!(compiled.stdout, ran.stdout, "{name}");
            }
            let told = remark(&program(call, "qa"));
            assert!(told.contains(&format!("{unused}, unless it is reached through QA, which {name} gets")), "{name}: {told}");
        }
        assert!(is_changed, "{name} changes nothing behind its item");
    }
    assert!(routines >= 8, "{routines} routines");
    let read = "call \"CBL_CREATE_FILE\" using nm b z z h\ncall \"CBL_READ_FILE\" using h off cnt z qa";
    fs::write(work.join("m.cbl"), program(read, "q")).unwrap();
    let ran = command(&work, &[&["run"][..], &MF, &["m.cbl"]].concat());
    assert!(!ran.status.success() && ran.stdout.is_empty() && shown(&ran).contains("UCA055"), "{}", shown(&ran));
    let told = remark(&program(read, "qa"));
    assert!(!told.contains("unless"), "{told}");
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    fs::remove_dir_all(&work).unwrap();
}

/// A suite whose second test case reaches the CALL (HRCLRHCALL5R): the warning is told once before the first test case, the
/// other one passes, and this one ends the run with exit code 42, as all that is not supported, interpreted and compiled.
#[test]
fn test_of_a_suite() {
    let work = work("library-suite");
    fs::write(work.join("suite.cbl"), library::suite()).unwrap();
    fs::write(work.join("given.cbl"), "       identification division.\n       program-id. PC_PRINT_FILE.\n       procedure division.\n       goback.\n").unwrap();
    let mut ways: Vec<Vec<&str>> = vec![Vec::new()];
    match native::options() {
        Ok(options) => ways.push(["--compiled"].into_iter().chain(options.iter().map(String::as_str)).collect()),
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
    for way in ways {
        let out = command(&work, &[&["test", "-report:noprintfile"][..], &way, &["suite.cbl"]].concat());
        library::check_suite(&out);
        // A program of the name, given with the suite, takes its place.
        let out = command(&work, &[&["test", "-report:noprintfile"][..], &way, &["suite.cbl", "given.cbl"]].concat());
        assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("2 run, 2 passed, 0 failed, 0 errored"), "{}", shown(&out));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// The graph has a `Routine` for each with its page (HRCLRHCALL5R), and no program which is missing; X"AF" (HRCLRHCALL6W)
/// is one which is executed.
#[test]
fn graph_has_them_as_routines() {
    let work = work("library-graph");
    fs::create_dir_all(work.join("p/src")).unwrap();
    fs::write(work.join("p/src/m.cbl"), SEVERAL).unwrap();
    fs::write(work.join("p/cobaltite.toml"), "[project]\nname = \"p\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let out = command(&work, &["analyze", "--compress", "none", "--project", "p", "-o", "out"]);
    assert_eq!(out.status.code(), Some(0), "{}", shown(&out));
    let lines = |file: &str| fs::read_to_string(work.join("out").join(file)).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect::<Vec<Value>>();
    let graph = [lines("graph.ndjson"), lines("links.jsonl")].concat();
    let vertex = |id: &str| graph.iter().find(|v| v["id"] == id).cloned().unwrap_or_default();
    for (name, page, book, executed) in [("PC_PRINT_FILE", "HRCLRHCALL5R", "Enterprise Developer 11.0", false), ("X\"91\"", "prcblr", "Object COBOL 4.1", false), ("X\"AF\"", "HRCLRHCALL6W", "Enterprise Developer 11.0", true), ("CBL_EVENT_CLEAR", "HRCLRHCALL1W", "Enterprise Developer 11.0", false), ("CBL_MUTEX_ACQUIRE", "HRCLRHCALL36", "Enterprise Developer 11.0", false), ("CBL_SEMAPHORE_ACQUIRE", "HRCLRHCALL46", "Enterprise Developer 11.0", false), ("CBL_MONITOR_BROWSE", "HRCLRHCALL2U", "Enterprise Developer 11.0", false), ("CBL_THREAD_CREATE", "HRCLRHCALL4I", "Enterprise Developer 11.0", false)] {
        let of = vertex(&format!("routine:{name}"));
        let has = |key: &str, value: Value| assert_eq!(of["properties"][key], value, "{name}: {of}");
        assert_eq!(of["labels"], json!(["Routine"]), "{name}: {of}");
        has("kind", json!("mf-library"));
        has("page", json!(page));
        has("book", json!(book));
        // `false` is left out, as everywhere in the graph.
        has("executed", if executed { json!(true) } else { Value::Null });
        assert!(vertex(&format!("program:{name}")).is_null(), "{name}");
        assert!(graph.iter().any(|v| v["label"] == "CALLS" && v["end"]["id"] == format!("routine:{name}")), "{name}");
    }
    assert_eq!(vertex("program:CBL_MYPROG")["properties"]["found"], json!(false));
    fs::remove_dir_all(&work).unwrap();
}

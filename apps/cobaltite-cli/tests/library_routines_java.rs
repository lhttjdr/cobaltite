//! The programs of `library_cases.txt` in Java: a CALL of a routine of the library which Cobaltite does not have is named when
//! the program is translated, and ends the run where it is reached (design/library-routines.md). Those which Cobaltite executes
//! (`library_text_cases.txt`, design/mf-library-text-logic.md) do what they do in `run`.

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

mod library;
mod parallel;
mod selection;

use library::{cases, cobaltite, differs, folder, shown, warns, work, wrongly_left, Case, Java, LIBRARY};

fn javac(folder: &Path, runtime: Option<&Path>, files: &[String]) -> Output {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "."]);
    if let Some(classes) = runtime {
        c.arg("-cp").arg(classes);
    }
    c.args(files).current_dir(folder).output().expect("javac has to be on the PATH")
}

fn java_files(folder: &Path) -> Vec<String> {
    fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".java")).collect()
}

/// PC_PRINT_FILE (HRCLRHCALL5R), CALL with ON EXCEPTION (HRLHLHPDF804), numbers (HRCLRHCALL6Q, HRCLRHCALL73): the text says
/// only what helps in Java. A run with a description that has `[[calls]]` ends before the first statement.
#[test]
fn library_cases_in_java() {
    let work = work("library-java");
    let translated = |case: &Case, here: &Path| cobaltite("java", case, here).args(["-o", "."]).output().unwrap();
    let cases = cases(LIBRARY);
    // The runtime is the same for all: it is compiled once, from a case with a name in an item, which needs CobolLibrary too.
    let runtime = work.join("runtime");
    fs::create_dir_all(&runtime).unwrap();
    let with_item = cases.iter().find(|c| c.title.starts_with("lib-032 ")).unwrap();
    fs::write(runtime.join("m.cbl"), &with_item.source).unwrap();
    let made = translated(with_item, &runtime);
    assert!(made.status.success(), "{}", shown(&made));
    // And the classes for files, which those of the byte-stream routines need (HRCLRHCALL3G).
    for (name, source) in [("CobolFile", cobaltite_java::FILES), ("CobolByteFiles", cobaltite_java::byte_files()), ("CobolWholeFiles", cobaltite_java::WHOLE_FILES)] {
        fs::write(runtime.join(format!("{name}.java")), source).unwrap();
    }
    let made = javac(&runtime, None, &java_files(&runtime));
    assert!(made.status.success(), "{}", shown(&made));
    fs::remove_file(runtime.join("M.class")).unwrap();
    let cases = selection::selected(cases, |c| c.title.split(' ').next().unwrap());
    let wrong: Vec<String> = parallel::each(&cases, || (), |_, case| {
        let here = folder(&work, case);
        let made = translated(case, &here);
        let mut wrong = Vec::new();
        if case.java == Java::Refused {
            let why = case.told_by_java.as_ref().expect("it is told why it is refused");
            let is_told = !made.status.success() && shown(&made).contains(why.as_str());
            return (!is_told).then(|| format!("{}\ntranslated: {}", case.title, shown(&made)));
        }
        // The description is not known yet, so the warning is there also for a CALL which it answers.
        if !made.status.success() || (case.java == Java::Runs && !warns(case.warned.as_ref(), &made)) {
            wrong.push(format!("translated: {}", shown(&made)));
        }
        let files: Vec<String> = java_files(&here).into_iter().filter(|n| !runtime.join(n).with_extension("class").exists()).collect();
        let made = javac(&here, Some(&runtime), &files);
        if !made.status.success() {
            wrong.push(format!("javac: {}", shown(&made)));
            return Some(format!("{}\n{}", case.title, wrong.join("\n")));
        }
        let classes = std::env::join_paths([here.as_path(), runtime.as_path()]).unwrap();
        let mut java = Command::new("java");
        java.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData", "-cp"]).arg(classes).arg("M").current_dir(&here).stdin(Stdio::null()).env_remove("COBALTITE_INPUT");
        if case.input.is_some() {
            java.env("COBALTITE_INPUT", here.join("in.toml"));
        }
        let ran = java.output().unwrap();
        let is_right = match case.java {
            Java::Runs => !differs(case, case.told_by_java.as_ref(), &ran),
            Java::Stops => {
                let shown_before = case.out_of_java.as_ref().expect("it is told what it displays");
                let told = case.told_by_java.as_ref().expect("it is told why it stops");
                let out = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
                !ran.status.success() && out.trim_end() == shown_before && String::from_utf8_lossy(&ran.stderr).contains(told.as_str())
            }
            _ => !ran.status.success() && ran.stdout.is_empty() && String::from_utf8_lossy(&ran.stderr).contains("calls"),
        };
        if !is_right {
            wrong.push(format!("java: {}", shown(&ran)));
        }
        if case.java == Java::Runs {
            wrong.extend(wrongly_left(case, &here).map(|w| format!("java: {w}")));
        }
        (!wrong.is_empty()).then(|| format!("{}\n{}", case.title, wrong.join("\n")))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{} of {} cases differ:\n{}", wrong.len(), cases.len(), wrong.join("\n\n"));
    fs::remove_dir_all(&work).unwrap();
}

/// The program of docs/using/library-routines.md in Java, alone and with the one in place of the routine (HRCLRHCALL5R): the
/// page has both for Java, and no answer of `[[calls]]`.
#[test]
fn examples_of_the_guide_in_java() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/using/library-routines.md");
    let text = fs::read_to_string(page).unwrap().replace('\r', "");
    let blocks: Vec<&str> = text.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1).collect();
    // A block is told by what is in it, not by its number: a block added to the page does not move the others.
    let at = |program: &str| blocks.iter().position(|b| b.contains(&format!("program-id. {program}."))).unwrap_or_else(|| panic!("no block of {program}"));
    let program = |name: &str| blocks[at(name)];
    // What the guide shows stands behind the program.
    let shown_of = |name: &str| blocks[at(name) + 1];
    let work = work("library-guide-java");
    for (folder, files, displayed, told) in [
        ("alone", &["PRINTIT.cbl"][..], "start\n", Some("so ON EXCEPTION is not taken. A given program of that name takes its place; the answers of [[calls]] are not for Java")),
        ("both", &["PRINTIT.cbl", "PC_PRINT_FILE.cbl"], "start\nprinted\nend\n", None),
        ("texts", &["TEXTS.cbl"], "ABCdef\n", None),
        ("own", &["TEXTS.cbl", "CBL_TOUPPER.cbl"], "own\nabcdef\n", None),
        ("held", &["HELD.cbl"], shown_of("HELD"), None),
        ("memory", &["MEMCALL.cbl"], shown_of("MEMCALL"), None),
    ] {
        let here = work.join(folder);
        fs::create_dir_all(&here).unwrap();
        fs::write(here.join("PRINTIT.cbl"), program("PRINTIT")).unwrap();
        fs::write(here.join("PC_PRINT_FILE.cbl"), program("PC_PRINT_FILE")).unwrap();
        fs::write(here.join("TEXTS.cbl"), program("TEXTS")).unwrap();
        fs::write(here.join("HELD.cbl"), program("HELD")).unwrap();
        fs::write(here.join("MEMCALL.cbl"), program("MEMCALL")).unwrap();
        fs::write(here.join("CBL_TOUPPER.cbl"), "identification division.\nprogram-id. CBL_TOUPPER.\nprocedure division.\ndisplay \"own\"\ngoback.\n").unwrap();
        let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["java", "--format", "FREE", "--dialect", "MF", "-o", "."]).args(files).current_dir(&here).stdin(Stdio::null()).output().unwrap();
        assert!(made.status.success(), "{}", shown(&made));
        let made = javac(&here, None, &java_files(&here));
        assert!(made.status.success(), "{}", shown(&made));
        // The class of PROGRAM-ID PRINTIT.
        let class = fs::read_dir(&here).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).find(|n| n.eq_ignore_ascii_case(&format!("{}.class", files[0].trim_end_matches(".cbl")))).unwrap();
        let ran = Command::new("java").args(["-XX:-UsePerfData", "-cp", ".", class.trim_end_matches(".class")]).current_dir(&here).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").output().unwrap();
        assert_eq!((String::from_utf8_lossy(&ran.stdout).replace('\r', "").as_str(), ran.status.success()), (displayed, told.is_none()), "{}", shown(&ran));
        assert!(told.is_none_or(|t| shown(&ran).contains(t)), "{}", shown(&ran));
    }
    // The CALL which its page does not allow is refused by the translation, with the text of the page.
    fs::write(work.join("FAULTY.cbl"), program("FAULTY")).unwrap();
    let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["java", "--format", "FREE", "--dialect", "MF", "-o", ".", "FAULTY.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    assert!(!made.status.success() && shown(&made).contains(shown_of("FAULTY").trim().split_once("not supported: ").unwrap().1), "{}", shown(&made));
    fs::remove_dir_all(&work).unwrap();
}

/// MLM-075: the configuration file with `default_cancel_mode` is that of native COBOL (HRRTRHRTCF01), and CANCEL frees the memory all the same
/// (qdb1742951686781, HRCLRHCALL1B).
#[test]
fn cancel_frees_the_memory_with_each_cancel_mode_in_java_qdb1742951686781() {
    let work = work("library-cancel-mode-java");
    let cases = cases(LIBRARY);
    let case = cases.iter().find(|c| c.title.starts_with("mlm-066-0 ")).unwrap();
    let here = folder(&work, case);
    let made = cobaltite("java", case, &here).args(["-o", "."]).output().unwrap();
    assert!(made.status.success(), "{}", shown(&made));
    let made = javac(&here, None, &java_files(&here));
    assert!(made.status.success(), "{}", shown(&made));
    for mode in 0..3 {
        fs::write(here.join("cobconfig"), format!("set default_cancel_mode={mode}\n")).unwrap();
        let ran = Command::new("java").args(["-XX:-UsePerfData", "-cp", ".", "M"]).current_dir(&here).stdin(Stdio::null()).env_remove("COBALTITE_INPUT").env("COBCONFIG", here.join("cobconfig")).output().unwrap();
        assert!(!differs(case, case.told.as_ref(), &ran), "{mode}: {}", shown(&ran));
    }
    fs::remove_dir_all(&work).unwrap();
}

/// `cobaltite test --java` of a suite whose second test case reaches the CALL (HRCLRHCALL5R): as interpreted.
#[test]
fn test_of_a_suite_in_java() {
    let work = work("library-suite-java");
    fs::write(work.join("suite.cbl"), library::suite()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["test", "--java", "-report:noprintfile", "suite.cbl"]).current_dir(&work).stdin(Stdio::null()).output().unwrap();
    library::check_suite(&out);
    fs::remove_dir_all(&work).unwrap();
}

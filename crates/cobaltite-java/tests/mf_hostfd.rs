//! The programs of crates/cobaltite-interp/tests/mf_hostfd/cases.rs in Java, which has the same results, refusals
//! and points as the interpreter: HOSTFD of Micro Focus, the record area of a file which is there only while the file
//! is open (HRCDRHCDIR8S).

use cobaltite_semantics::{Dialect, Platform, Rules};

mod common;

#[path = "../../cobaltite-interp/tests/mf_hostfd/cases.rs"]
mod cases;

pub struct Ran {
    /// What it displayed, each line after a space.
    pub out: String,
    /// The text with which it ended, if it did not end well, or why it was refused when translated.
    pub ended: Option<String>,
    /// The points which it reached and accepted.
    pub noticed: Vec<String>,
}

/// A run of these sources, which are translated together, in the folder `dir`, for which `@` stands.
pub fn ran_in(dir: &std::path::Path, sources: &[String], syntax: &str, levels: &[&str]) -> Ran {
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(if cfg!(windows) { Platform::Windows } else { Platform::Unix });
    rules.syntax = Some(syntax.to_string());
    levels.iter().for_each(|level| rules.unspecified.take(level).unwrap());
    let sources: Vec<String> = sources.iter().map(|s| s.replace('@', &dir.display().to_string())).collect();
    // What the lowering refuses comes back as the text of the refusal, before Java runs.
    if let Err(errors) = common::with_rules(rules.clone(), || common::translated_together(&sources, Dialect::MicroFocus)) {
        return Ran { out: String::new(), ended: Some(errors.join("\n")), noticed: Vec::new() };
    }
    let (shown, errors) = common::with_rules(rules, || common::java_ran(&format!("mf-hostfd-{n}"), &sources, Dialect::MicroFocus));
    let (shown, has_failed) = shown.strip_suffix("FAILED").map_or((shown.as_str(), false), |s| (s, true));
    // The first line after the name of the program is why it failed: the source with the line and the column, and the text.
    let is_failure = |l: &&str| l.split_once(": source").is_some_and(|(name, _)| name == "T");
    let failure = errors.lines().find(is_failure);
    assert_eq!(failure.is_some(), has_failed, "{errors}\n{}", sources.join("\n"));
    let ended = failure.map(|l| l.splitn(3, ": ").nth(2).unwrap().trim_end().to_string());
    let codes = errors.lines().filter(|l| !is_failure(l)).flat_map(|l| l.split(|c: char| !c.is_ascii_alphanumeric()));
    let noticed = codes.filter(|w| w.len() == 6 && w.starts_with("UFI")).map(str::to_string).collect();
    Ran { out: shown.lines().map(str::trim_end).collect::<Vec<_>>().join(" ").trim_end().to_string(), ended, noticed }
}

/// GIVING of GOBACK with an item of the record area ends the run in Java with the words of the interpreter, also where the
/// item is qualified, before OPEN (UFI039) and where nothing has filled it since (UFI040): the bytes go through the system area, which has the
/// name as it is written (HRLHLHPDF907, HRCDRHCDIR8S). EXIT PROGRAM in this program, which was not called, reads nothing and goes on
/// (HRLHLHPDF907, format 4); in one which was called it is in `cases`.
#[test]
fn giving_of_a_record_area_as_in_the_interpreter_hrcdrhcdir8s_hrlhlhpdf907() {
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(if cfg!(windows) { Platform::Windows } else { Platform::Unix });
    rules.syntax = Some("MF:VC-2.3-U2".to_string());
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("mf-hostfd-giving-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (n, (statement, item)) in [("GOBACK GIVING", "FB"), ("GOBACK GIVING", "FB OF FR"), ("EXIT PROGRAM GIVING", "FB"), ("EXIT PROGRAM GIVING", "FB OF FR")].into_iter().enumerate() {
        for (open, code) in [("", "UFI039"), ("OPEN OUTPUT F ", "UFI040")] {
            let source = format!(
                "$SET HOSTFD NOP64\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN TO '{}/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
                 01 FR.\n 05 FA PIC X(3).\n 05 FB PIC S9(9) COMP-5.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{open}{statement} {item}.\nSTOP RUN.\nEND PROGRAM T.\n",
                dir.display()
            );
            if statement.starts_with("EXIT") {
                let shown = source.replace("STOP RUN.", "DISPLAY 'ON' STOP RUN.");
                common::with_rules(rules.clone(), || {
                    assert_eq!(common::interpreted_by(&[shown.clone()], Dialect::MicroFocus), "ON\n", "{statement} {item}");
                    common::check_groups_by(&format!("mf-hostfd-exit-{n}-{code}"), &[vec![shown.clone()]], &[], Dialect::MicroFocus);
                });
                continue;
            }
            let ours = common::with_rules(rules.clone(), || common::interpreted_failure(&[source.clone()], Dialect::MicroFocus));
            assert!(ours.contains(code), "{statement} {item}: {ours}");
            let theirs = common::with_rules(rules.clone(), || common::java_failures(&format!("mf-hostfd-giving-{n}-{code}"), &[vec![source.clone()]], Dialect::MicroFocus));
            assert!(theirs.contains(ours.trim_end()), "{statement} {item}:\n{ours}\nin Java:\n{theirs}");
        }
        // With the file open and the item filled neither point is reached: the system gets its bytes, the number 5 as COMP-5.
        let source = format!(
            "$SET HOSTFD NOP64\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
             01 FR.\n 05 FA PIC X(3).\n 05 FB PIC S9(9) COMP-5.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n\
             OPEN OUTPUT F MOVE 5 TO FB DISPLAY S {statement} {item}.\nSTOP RUN.\nEND PROGRAM T.\n",
            dir.display()
        );
        // EXIT PROGRAM goes on in the program which runs first (HRLHLHPDF908), so there it is the code of STOP RUN.
        let code = if statement.starts_with("GOBACK") { 5 } else { 0 };
        common::with_rules(rules.clone(), || common::check_exit_code(&format!("mf-hostfd-giving-filled-{n}"), &source, Dialect::MicroFocus, code));
    }
    // A part of the record as the status is refused first (UCA041), whether the file is open or not; where that is accepted, the record area counts.
    let part = format!(
        "$SET HOSTFD NOP64\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '{}/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 FR PIC X(8).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\nDISPLAY 'A' GOBACK GIVING FR(1:4).\nEND PROGRAM T.\n",
        dir.display()
    );
    let mut accepted = rules.clone();
    accepted.unspecified.take("UCA041=unguaranteed").unwrap();
    for (n, (rules, text)) in [(rules.clone(), "not supported: FR(1:4) after GIVING as the status of the run"), (accepted, "UFI039")].into_iter().enumerate() {
        common::with_rules(rules, || {
            let ours = common::interpreted_failure(&[part.clone()], Dialect::MicroFocus);
            assert!(ours.contains(text), "{text}: {ours}");
            let theirs = common::java_failures(&format!("mf-hostfd-status-part-{n}"), &[vec![part.clone()]], Dialect::MicroFocus);
            assert!(theirs.contains(ours.trim_end()), "{ours}\nin Java:\n{theirs}");
        });
    }
    // STOP RUN GIVING takes its item before the implicit CLOSE (HRLHLHPDFC06) which ends the record area; so does GOBACK in this program.
    let source = |open: &str, statement: &str| {
        format!(
            "$SET HOSTFD NOP64\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}/f.dat' ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
             01 FR.\n 05 FA PIC X(3).\n 05 FB PIC S9(9) COMP-5.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{open} DISPLAY 'A' {statement}.\nEND PROGRAM T.\n",
            dir.display()
        )
    };
    for (n, statement) in ["STOP RUN GIVING FB OF FR", "GOBACK GIVING FB"].into_iter().enumerate() {
        common::with_rules(rules.clone(), || {
            common::check_exit_code(&format!("mf-hostfd-stop-{n}"), &source("OPEN OUTPUT F MOVE 6 TO FB", statement), Dialect::MicroFocus, 6);
            for (open, code) in [("", "UFI039"), ("OPEN OUTPUT F", "UFI040")] {
                let group = [source(open, statement)];
                let ours = common::interpreted_failure(&group, Dialect::MicroFocus);
                assert!(ours.contains(code), "{statement}: {ours}");
                let theirs = common::java_failures(&format!("mf-hostfd-stop-{n}-{code}"), &[group.to_vec()], Dialect::MicroFocus);
                assert!(theirs.contains(ours.trim_end()), "{statement}:\n{ours}\nin Java:\n{theirs}");
            }
        });
    }
    let _ = std::fs::remove_dir_all(&dir);
}

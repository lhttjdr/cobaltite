//! Two files of a run unit of Micro Focus which are open at once on one path (T0641). An OPEN must be allowed by all other file
//! connectors of the file, also within the same run unit (Sharing Mode, HRLHLHCPRO01U019 of Visual COBOL 2.3 Update 2; lrcpro of
//! Net Express 3.0 and Server Express 1.0 on), by the modes of BKFHFHSHAFS002 and the table of OPEN, HRLHLHPDFA07; if it is not,
//! its status is 9/065 (BKFHFHSHAFS012). The run-time system looks at the files of its own process: intra_process_record_locking
//! (HRRTRHRTCF0S) and strict_file_locking (GUID-0DC41FD2) are TRUE by default. COBOL 3.2 and Object COBOL 4.1 do not
//! (same_proc_excl_detection), and what happens then is the point UFI024. LOCK MODE, SHARING and WITH LOCK tell how a file is shared
//! (HRLHLHPDF209); the phrases for locks of a file which is open once are here too. What two files do to each other which have relative
//! or indexed records open together is in mf_record_locks.rs.

mod unix_names;

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

const MODES: [&str; 4] = ["INPUT", "OUTPUT", "I-O", "EXTEND"];

/// A run in a folder of its own, for which `@` stands in the source. The folder has the file `there`, two records of 5 bytes.
struct Ran {
    out: String,
    /// The text with which it ended, if it did not end well.
    ended: Option<String>,
    /// The points which it reached and accepted.
    noticed: Vec<String>,
    /// What the file `there` has in the end.
    there: String,
}

const THERE: &str = "one  two  ";

fn ran_by(source: &str, dialect: Dialect, syntax: Option<&str>, levels: &[&str]) -> Ran {
    ran_together(&[source], dialect, syntax, levels)
}

/// The same for sources which are compiled on their own.
fn ran_together(sources: &[&str], dialect: Dialect, syntax: Option<&str>, levels: &[&str]) -> Ran {
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = unix_names::folder(&format!("cobaltite-mf-one-path-{}-{n}", std::process::id()));
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("there"), THERE).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.join("there"), dir.join("link")).unwrap();
    }
    std::fs::hard_link(dir.join("there"), dir.join("hard")).unwrap();
    let mut rules = (*Rules::of(dialect)).clone();
    // The System Reference of COBOL 3.2 here is that of UNIX.
    let is_old = matches!(syntax, Some("MF:COBOL-3.2" | "MF:LEVEL-10" | "MF:LEVEL-9"));
    rules.platform = Some(if cfg!(windows) && !is_old { Platform::Windows } else { Platform::Unix });
    if let Some(syntax) = syntax {
        rules.syntax = Some(syntax.to_string());
    }
    levels.iter().for_each(|level| rules.unspecified.take(level).unwrap());
    let rules = std::sync::Arc::new(rules);
    let lowered = |source: &&str| {
        let source = source.replace('@', &dir.display().to_string());
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(dialect) });
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap()
    };
    let programs = cobaltite_ir::join(sources.iter().map(lowered).collect());
    let mut out = Vec::new();
    let ended = match run(&programs, &mut out, &mut Vec::new()) {
        Ok(_) => None,
        Err(Failure::Program { text, .. }) => Some(text),
        Err(_) => Some("another failure".into()),
    };
    let noticed = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    let there = std::fs::read_to_string(dir.join("there")).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    Ran { out: String::from_utf8(out).unwrap(), ended, noticed, there }
}

fn ran(source: &str) -> Ran {
    ran_by(source, Dialect::MicroFocus, Some("MF:VC-2.3-U2"), &[])
}

/// A program with the files F and G, assigned to `f` and `g`, with records of 5 bytes, and what it displays of the status of
/// each: `TELL` shows the second byte as a number after "9/".
fn program(head: &str, f: &str, g: &str, clauses: &str, procedure: &str) -> String {
    format!(
        "{head}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    \
         SELECT F ASSIGN TO {f} {clauses} FILE STATUS S.\n    SELECT G ASSIGN TO {g} {clauses} FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
         FD F.\n01 RF PIC X(5).\nFD G.\n01 RG PIC X(5).\nWORKING-STORAGE SECTION.\n01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\n01 K PIC 9(4).\n\
         PROCEDURE DIVISION.\n    {procedure}\n    STOP RUN.\nTELL.\n    IF S1 = '9' AND S2 = X'41' DISPLAY '9/065' ELSE DISPLAY S END-IF.\n"
    )
}

/// OPEN of G in the second mode while F is open in the first.
fn both(head: &str, first: &str, second: &str) -> String {
    program(head, "'@/there'", "'@/there'", "", &format!("OPEN {first} F PERFORM TELL OPEN {second} G PERFORM TELL"))
}

/// Every pair of modes: only two files for INPUT have the path open together. The OPEN which fails has done nothing to the
/// file on the disk, also OPEN OUTPUT.
#[test]
fn only_two_files_for_input_share_a_path_hrlhlhcpro01u019_hrlhlhpdfa07_bkfhfhshafs012() {
    for first in MODES {
        for second in MODES {
            let r = ran(&both("", first, second));
            let expected = if first == "INPUT" && second == "INPUT" { "00\n00\n" } else { "00\n9/065\n" };
            assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, expected), "{second} after {first}");
            let left = if first == "OUTPUT" { "" } else { THERE };
            assert_eq!(r.there, left, "{second} after {first}");
        }
    }
}

/// So it is from Net Express 3.0 and Server Express 1.0 on (lrcpro; HRRTRHRTCF0S; GUID-0DC41FD2).
#[test]
fn the_versions_which_look_at_the_run_unit_lrcpro_hrrtrhrtcf0s_guid_0dc41fd2() {
    for syntax in ["MF", "MF:NE-3.0", "MF:NE-5.1", "MF:SX-2.0", "MF:SX-4.0-SP1", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:LEVEL-11", "MF:LEVEL-12", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-11.0", "MF:VC-12.0"] {
        let r = ran_by(&both("", "INPUT", "OUTPUT"), Dialect::MicroFocus, Some(syntax), &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str(), r.there.as_str()), (None, "00\n9/065\n", THERE), "{syntax}");
    }
}

/// The two readers each have a place of their own, what the first file writes is not lost, and after CLOSE the other OPEN
/// succeeds.
#[test]
fn the_first_file_keeps_its_records_and_close_frees_the_path_bkfhfhshafs002() {
    let read = "OPEN INPUT F G READ F READ G DISPLAY RF RG READ F DISPLAY RF RG";
    assert_eq!(ran(&program("", "'@/there'", "'@/there'", "", read)).out, "one  one  \ntwo  one  \n");
    let written = "OPEN OUTPUT F WRITE RF FROM 'new' OPEN OUTPUT G PERFORM TELL WRITE RF FROM 'more' CLOSE F OPEN EXTEND G PERFORM TELL WRITE RG FROM 'last' CLOSE G";
    let r = ran(&program("", "'@/there'", "'@/there'", "", written));
    assert_eq!((r.ended.as_deref(), r.out.as_str(), r.there.as_str()), (None, "9/065\n00\n", "new  more last "));
}

/// Without FILE STATUS the run ends with the number of the status; a declarative gets the control first.
#[test]
fn without_file_status_the_run_ends_with_9_065_bkfhfhshafs012() {
    let source = both("", "INPUT", "I-O");
    let bare = ran(&source.replace("SELECT G ASSIGN TO '@/there'  FILE STATUS S", "SELECT G ASSIGN TO '@/there'"));
    assert_eq!(bare.out, "00\n");
    let text = bare.ended.unwrap();
    assert!(text.starts_with("opening G (") && text.ends_with(") failed with the status 9/065"), "{text}");
    let declared = source.replace("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION.\nDECLARATIVES.\nDEC SECTION.\n    USE AFTER ERROR PROCEDURE ON G.\nDP.\n    DISPLAY 'D'.\nEND DECLARATIVES.\nM SECTION.\n");
    assert_eq!(ran(&declared).out, "00\nD\n9/065\n");
}

/// Relative and indexed files, and LINE SEQUENTIAL ones (HRLHLHPDFA07: of every organization).
#[test]
fn files_of_every_organization_hrlhlhpdfa07() {
    for clauses in ["ORGANIZATION LINE SEQUENTIAL", "ORGANIZATION RELATIVE", "ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY K"] {
        let procedure = "OPEN OUTPUT F PERFORM TELL OPEN INPUT G PERFORM TELL CLOSE F OPEN I-O G PERFORM TELL OPEN INPUT F PERFORM TELL CLOSE G OPEN INPUT F G PERFORM TELL";
        assert_eq!(ran(&program("", "'@/new'", "'@/new'", clauses, procedure)).out, "00\n9/065\n00\n9/065\n00\n", "{clauses}");
    }
    let indexed = program("", "'@/new'", "'@/new'", "ORGANIZATION INDEXED RECORD KEY", "OPEN OUTPUT F PERFORM TELL OPEN I-O G PERFORM TELL CLOSE F OPEN I-O G PERFORM TELL");
    let indexed = indexed.replacen("RECORD KEY", "RECORD KEY KF", 1).replacen("RECORD KEY FILE", "RECORD KEY KG FILE", 1);
    let indexed = indexed.replace("01 RF PIC", "01 RF.\n 05 KF PIC").replace("01 RG PIC", "01 RG.\n 05 KG PIC");
    assert_eq!(ran(&indexed).out, "00\n9/065\n00\n");
}

/// The same file on the disk by other paths. A file which is not there is open nowhere (OPTIONAL), and so is a device, which
/// keeps no records.
#[test]
fn one_file_by_other_paths_hrlhlhcpro01u019() {
    let opened = |f: &str, g: &str, procedure: &str| ran(&program("", f, g, "", procedure)).out;
    let two = "OPEN INPUT F PERFORM TELL OPEN EXTEND G PERFORM TELL";
    assert_eq!(opened("'@/there'", "'@/sub/../there'", two), "00\n9/065\n");
    assert_eq!(opened("'@/there'", "'@/other'", &two.replace("EXTEND", "OUTPUT")), "00\n00\n");
    assert_eq!(opened("'@/hard'", "'@/there'", two), "00\n9/065\n");
    #[cfg(unix)]
    {
        assert_eq!(opened("'@/there'", "'@/link'", two), "00\n9/065\n");
        assert_eq!(opened("'/dev/null'", "'/dev/null'", &two.replace("INPUT", "OUTPUT")), "00\n00\n");
    }
    let missing = |mode: &str| ran(&program("", "'@/none'", "'@/none'", "", &format!("OPEN {mode} F PERFORM TELL OPEN OUTPUT G PERFORM TELL")).replace("SELECT F", "SELECT OPTIONAL F")).out;
    assert_eq!(missing("INPUT"), "05\n00\n");
    // I-O and EXTEND make the file, which is then open as any other.
    for mode in ["I-O", "EXTEND"] {
        assert_eq!(missing(mode), "05\n9/065\n", "{mode}");
        let keyed = program("", "'@/none'", "'@/none'", "ORGANIZATION RELATIVE", &format!("OPEN {mode} F PERFORM TELL OPEN INPUT G PERFORM TELL"));
        assert_eq!(ran(&keyed.replace("SELECT F", "SELECT OPTIONAL F")).out, "05\n9/065\n", "{mode}");
    }
}

/// An indexed file by F and G, with `clauses`, and the directives of `head`: opened as `first` and `second` tell.
fn indexed(head: &str, clauses: &str, first: &str, second: &str) -> String {
    let source = program(head, "'@/new'", "'@/new'", &format!("ORGANIZATION INDEXED RECORD KEY {clauses}"), &format!("OPEN OUTPUT F CLOSE F OPEN {first} F PERFORM TELL OPEN {second} G PERFORM TELL"));
    let source = source.replacen("RECORD KEY", "RECORD KEY KF", 1);
    let at = source.find("SELECT G").unwrap();
    let source = format!("{}{}", &source[..at], source[at..].replacen("RECORD KEY", "RECORD KEY KG", 1));
    source.replace("01 RF PIC", "01 RF.\n 05 KF PIC").replace("01 RG PIC", "01 RG.\n 05 KG PIC")
}

/// LOCKING with the directive MS: a relative or indexed file has AUTOMATIC without the clause, or MANUAL, with locks for its records
/// (HRLHLHDMSO01U913): both are open where the table lets them have the file. EXCLUSIVE, that of
/// the SELECT or of the OPEN, which NO LOCKING is too (HRLHLHDMSO01U914), OUTPUT, and sequential files have 9/065.
#[test]
fn locking_of_ms_hrlhlhdmso01u913_hrlhlhdmso01u914() {
    let ms = "$SET MS\"2\"";
    let shared = |source: &str| {
        let r = ran(source);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n00\n"), "{source}");
    };
    for clauses in ["", "LOCKING IS AUTOMATIC", "LOCKING IS MANUAL"] {
        for (first, second) in [("I-O", "I-O"), ("INPUT", "I-O"), ("I-O", "INPUT")] {
            shared(&indexed(ms, clauses, first, second));
        }
        assert_eq!(ran(&indexed(ms, clauses, "INPUT", "INPUT")).out, "00\n00\n", "{clauses}");
        for (first, second) in [("I-O", "OUTPUT"), ("OUTPUT", "I-O"), ("I-O", "EXTEND")] {
            assert_eq!(ran(&indexed(ms, clauses, first, second)).out, "00\n9/065\n", "{clauses} {first} {second}");
        }
    }
    shared(&program(ms, "'@/new'", "'@/new'", "ORGANIZATION RELATIVE", "OPEN OUTPUT F CLOSE F OPEN I-O F PERFORM TELL OPEN I-O G PERFORM TELL"));
    // That of the OPEN counts for it, in place of that of the SELECT.
    shared(&indexed(ms, "LOCKING IS EXCLUSIVE", "LOCKING IS MANUAL I-O", "LOCKING IS AUTOMATIC I-O"));
    for (clauses, first, second) in [
        ("LOCKING IS EXCLUSIVE", "I-O", "I-O"),
        ("LOCKING IS MANUAL", "LOCKING IS EXCLUSIVE I-O", "I-O"),
        ("", "I-O", "NO LOCKING I-O"),
        ("LOCKING IS EXCLUSIVE", "LOCKING IS MANUAL I-O", "I-O"),
    ] {
        assert_eq!(ran(&indexed(ms, clauses, first, second)).out, "00\n9/065\n", "{clauses}: {first}, {second}");
    }
    for clauses in ["", "LOCKING IS EXCLUSIVE", "ORGANIZATION LINE SEQUENTIAL"] {
        assert_eq!(ran(&program(ms, "'@/there'", "'@/there'", clauses, "OPEN I-O F PERFORM TELL OPEN I-O G PERFORM TELL")).out, "00\n9/065\n", "{clauses}");
    }
}

/// LOCKING IS EXCLUSIVE and NO LOCKING of MS, for INPUT: "open to one run unit only" (HRLHLHPDF61F), by the file and not by its name
/// (HRLHLHCPRO01U019). The programs of apps/cobaltite-cli/tests/one_path_cases.txt have the rest, in each way.
#[test]
fn exclusive_of_ms_by_other_names_of_the_file_hrlhlhpdf61f_hrlhlhdmso01u913() {
    let two = |f: &str, g: &str, clauses: &str, first: &str| {
        let r = ran(&program("$SET MS\"2\"", f, g, clauses, &format!("OPEN {first} F PERFORM TELL OPEN INPUT G PERFORM TELL")));
        assert_eq!(r.ended, None, "{f} {g}");
        (r.out, r.there)
    };
    let locked = ("00\n9/065\n".to_string(), THERE.to_string());
    for (f, g) in [("'@/there'", "'@/sub/../there'"), ("'@/hard'", "'@/there'"), ("'@/there'", "'@/hard'")] {
        assert_eq!(two(f, g, "LOCKING IS EXCLUSIVE", "INPUT"), locked, "{f} {g}");
        assert_eq!(two(f, g, "", "NO LOCKING INPUT"), locked, "{f} {g}");
        assert_eq!(two(f, g, "", "INPUT").0, "00\n00\n", "{f} {g}");
    }
    #[cfg(unix)]
    {
        assert_eq!(two("'@/link'", "'@/there'", "LOCKING IS EXCLUSIVE", "INPUT"), locked);
        // It holds no records (HRLHLHPDFA07 is about files on the disk).
        assert_eq!(two("'/dev/null'", "'/dev/null'", "LOCKING IS EXCLUSIVE", "INPUT").0, "00\n00\n");
    }
}

/// Two printers without names are both LPT1 on UNIX (15.2.3 of prdevc), which dd_LPT1 maps.
#[test]
fn two_printers_on_lpt1_prdevc_hrlhlhcpro01u019() {
    let sets = "DISPLAY 'dd_LPT1' UPON ENVIRONMENT-NAME DISPLAY '@/spool' UPON ENVIRONMENT-VALUE";
    let source = program("", "PRINTER", "PRINTER", "", &format!("{sets} OPEN OUTPUT F PERFORM TELL OPEN OUTPUT G PERFORM TELL CLOSE F OPEN EXTEND G PERFORM TELL"));
    if cfg!(unix) {
        assert_eq!(ran(&source).out, "00\n9/065\n00\n");
    }
}

/// A file of another program of the run unit, which is open after its program ended, and is not after CANCEL; an EXTERNAL file
/// is one file for both, so that the status is 41.
#[test]
fn files_of_two_programs_hrlhlhcpro01u019() {
    let main = "CALL 'U' OPEN OUTPUT F PERFORM TELL CANCEL 'U' OPEN OUTPUT F PERFORM TELL STOP RUN.\nTELL.\n    IF S1 = '9' AND S2 = X'41' DISPLAY '9/065' ELSE DISPLAY S END-IF";
    let files = |name: &str, clause: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    \
             SELECT F ASSIGN TO '@/there' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F{clause}.\n01 RF PIC X(5).\n\
             WORKING-STORAGE SECTION.\n01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\nPROCEDURE DIVISION.\n    {procedure}.\nEND PROGRAM {name}.\n"
        )
    };
    let two = |clause: &str| ran(&format!("{}{}", files("T", clause, main), files("U", clause, "OPEN INPUT F DISPLAY S GOBACK")));
    let r = two("");
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n9/065\n00\n"));
    assert_eq!(two(" IS EXTERNAL").out, "00\n41\n41\n");
    // The programs can differ in how it is shared, as no other file has the path (HRCDRHCDIR1F).
    let shared = format!("$SET AUTOLOCK\n{}", files("U", " IS EXTERNAL", "OPEN INPUT F DISPLAY S GOBACK"));
    let r = ran_together(&[&files("T", " IS EXTERNAL", &format!("DISPLAY 'FIRST' {main}")), &shared], Dialect::MicroFocus, Some("MF:VC-2.3-U2"), &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "FIRST\n00\n41\n41\n"));
}

/// Which program tells how an EXTERNAL file is shared, if AUTOLOCK (HRCDRHCDIR1F), MS or LOCKING (HRLHLHDMSO01U913) differ, no
/// page says. It is refused only at an OPEN whose result depends on it, by the programs which were called before. LOCKING IS EXCLUSIVE in one of them
/// is refused at the CALL (`external_file_exclusive_in_one_program_hrlhlhpdf409_hrlhlhpdf209`).
#[test]
fn external_files_shared_in_two_ways_hrcdrhcdir1f_hrlhlhdmso01u913() {
    let relative = "ORGANIZATION RELATIVE";
    let source = |head: &str, name: &str, clauses: &str, procedure: &str| {
        let source = program(head, "'@/new'", "'@/new'", &format!("{relative} {clauses}"), procedure);
        source.replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. {name}.")).replace("FD F.", "FD F IS EXTERNAL.")
    };
    let two = |(head, clauses): (&str, &str), (other_head, other_clauses): (&str, &str), procedure: &str| {
        let main = source(head, "T", clauses, &format!("OPEN OUTPUT F CLOSE F {procedure}"));
        ran_together(&[&main, &source(other_head, "U", other_clauses, "GOBACK.")], Dialect::MicroFocus, Some("MF:VC-2.3-U2"), &[])
    };
    let opens = |first: &str, second: &str| format!("OPEN {first} PERFORM TELL OPEN {second} PERFORM TELL");
    let ms = "$SET MS\"2\"";
    let (plain, autolock) = (("", ""), ("$SET AUTOLOCK", ""));
    for (one, other) in [(autolock, plain), ((ms, ""), plain), ((ms, "LOCKING IS MANUAL"), plain), (("", "LOCK MODE IS MANUAL"), plain)] {
        // One file alone, two for INPUT, and what is 9/065 by both.
        assert_eq!(two(one, other, "CALL 'U' OPEN I-O F PERFORM TELL CLOSE F OPEN EXTEND F PERFORM TELL").out, "00\n00\n", "{one:?}");
        for (first, second, out) in [("INPUT F", "INPUT G", "00\n00\n"), ("OUTPUT F", "I-O G", "00\n9/065\n"), ("I-O G", "OUTPUT F", "00\n9/065\n"), ("EXTEND F", "INPUT G", "00\n9/065\n")] {
            let r = two(one, other, &format!("CALL 'U' {}", opens(first, second)));
            assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, out), "{one:?} {first} {second}");
        }
        for (first, second) in [("I-O F", "I-O G"), ("I-O G", "I-O F"), ("I-O F", "INPUT G"), ("INPUT G", "I-O F")] {
            let r = two(one, other, &format!("CALL 'U' {}", opens(first, second)));
            let text = r.ended.unwrap_or_else(|| panic!("ended well: {one:?} {first} {second}: {}", r.out));
            assert!(text.starts_with(&format!("not supported: OPEN {} of the file {} (", &second[..second.len() - 2], &second[second.len() - 1..])), "{text}");
            assert!(text.contains("is not the same in the programs which have the EXTERNAL file F, and no page tells which program counts"), "{text}");
            assert!(text.ends_with("(HRCDRHCDIR1F, HRLHLHDMSO01U913; HRLHLHPDFA07)") && r.out == "00\n", "{text}: {}", r.out);
        }
        // A program which was not called has no part in it.
        let r = two(one, other, &opens("I-O F", "I-O G"));
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n00\n"), "{one:?}");
    }
    // The program without AUTOLOCK has G for itself, so that it is 9/065 whatever F is.
    let r = two(plain, autolock, &format!("CALL 'U' {}", opens("I-O F", "I-O G")));
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n9/065\n"));
    // LOCKING of the OPEN tells it (HRLHLHDMSO01U914).
    let r = two((ms, ""), plain, &format!("CALL 'U' {}", opens("NO LOCKING I-O F", "I-O G")));
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n9/065\n"));
}

/// SORT opens the files of USING and GIVING, so it fails for a path which another file has open, but not where it only
/// reads what the other reads, or with AUTOLOCK what the other one extends (HRCDRHCDIR1F).
#[test]
fn sort_using_and_giving_hrlhlhcpro01u019() {
    let sorted_with = |head: &str, f: &str, using: &str, giving: &str| {
        let source = program(head, "'@/there'", "'@/there'", "", &format!("OPEN {f} F PERFORM TELL SORT W ON ASCENDING KEY RW USING {using} GIVING {giving} DISPLAY 'SORTED'"));
        let source = source.replace("DATA DIVISION.", "    SELECT W ASSIGN TO 'work'.\n    SELECT H ASSIGN TO '@/other'.\nDATA DIVISION.");
        ran(&source.replace("WORKING-STORAGE", "SD W.\n01 RW PIC X(5).\nFD H.\n01 RH PIC X(5).\nWORKING-STORAGE"))
    };
    let sorted = |f: &str, using: &str, giving: &str| sorted_with("", f, using, giving);
    assert_eq!(sorted("INPUT", "G", "H").out, "00\nSORTED\n");
    assert_eq!(sorted_with("$SET AUTOLOCK", "EXTEND", "G", "H").out, "00\nSORTED\n");
    for (f, using, giving, what) in [("EXTEND", "G", "H", "opening G for SORT"), ("INPUT", "G", "G", "opening G for SORT")] {
        let r = sorted(f, using, giving);
        assert_eq!((r.out.as_str(), r.there.as_str()), ("00\n", THERE), "{f} {giving}");
        let text = r.ended.unwrap();
        assert!(text.contains(what) && text.ends_with("failed with the status 9/065"), "{text}");
    }
}

/// AUTOLOCK, and FILESHARE, which is AUTOLOCK and WRITELOCK, share INPUT, I-O and EXTEND (HRCDRHCDIR1F, HRCDRHCDIR36), of record sequential and of line
/// sequential files (HRLHLHPDF611). OUTPUT is exclusive with them too, and so is EXTEND of a relative file (HRLHLHPDFA07).
#[test]
fn autolock_and_fileshare_hrcdrhcdir1f_hrcdrhcdir36_hrlhlhpdfa07_hrlhlhpdf611() {
    for (set, clauses) in [("$SET AUTOLOCK", ""), ("$SET FILESHARE", ""), ("$SET AUTOLOCK", "ORGANIZATION LINE SEQUENTIAL"), ("$SET FILESHARE", "ORGANIZATION LINE SEQUENTIAL")] {
        for first in MODES {
            for second in MODES {
                let r = ran(&program(set, "'@/there'", "'@/there'", clauses, &format!("OPEN {first} F PERFORM TELL OPEN {second} G PERFORM TELL")));
                let expected = if first == "OUTPUT" || second == "OUTPUT" { "00\n9/065\n" } else { "00\n00\n" };
                assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, expected), "{set} {clauses}: {second} after {first}");
                assert_eq!(r.there, if first == "OUTPUT" { "" } else { THERE }, "{set} {clauses}: {second} after {first}");
            }
        }
    }
    for set in ["$SET WRITELOCK", "$SET AUTOLOCK NOAUTOLOCK", "$SET FILESHARE NOFILESHARE"] {
        assert_eq!(ran(&both(set, "I-O", "I-O")).out, "00\n9/065\n", "{set}");
    }
    let relative = program("$SET AUTOLOCK", "'@/new'", "'@/new'", "ORGANIZATION RELATIVE", "OPEN OUTPUT F CLOSE F OPEN I-O F PERFORM TELL OPEN EXTEND G PERFORM TELL");
    assert_eq!(ran(&relative).out, "00\n9/065\n");
}

/// UFI024: COBOL 3.2, Object COBOL 4.1 and the levels up to 10 do not check such an OPEN (same_proc_excl_detection, FALSE by default:
/// p. 19 of BB243390046.15153; fhexfh of Object COBOL 4.1), and no page tells what becomes of the records. Refused by default and
/// with `measured`, with nothing done to the file; `unguaranteed` opens both. Two files for INPUT are no question.
#[test]
fn older_versions_ufi024_same_proc_excl_detection() {
    let old = |source: &str, syntax: &str, levels: &[&str]| ran_by(source, Dialect::MicroFocus, Some(syntax), levels);
    for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10", "MF:LEVEL-9"] {
        assert_eq!(old(&both("", "INPUT", "INPUT"), syntax, &[]).out, "00\n00\n", "{syntax}");
        for (levels, asked) in [(&[][..], "it with unguaranteed"), (&["UFI024=measured"][..], "measured was asked")] {
            let r = old(&both("", "INPUT", "OUTPUT"), syntax, levels);
            let text = r.ended.unwrap_or_else(|| panic!("{syntax} ended well"));
            assert!(text.starts_with("not supported: OPEN OUTPUT of the file G (") && text.contains("which the file F of the same run unit has open INPUT (UFI024 "), "{text}");
            assert!(text.contains(asked), "{text}");
            assert_eq!((r.out.as_str(), r.there.as_str()), ("00\n", THERE), "{syntax}");
        }
        let r = old(&both("", "INPUT", "I-O"), syntax, &["UFI024=unguaranteed"]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n00\n"), "{syntax}");
        assert_eq!(r.noticed, ["UFI024"], "{syntax}");
    }
}

/// REWRITE and DELETE with sequential access of a relative record which another file deleted after the READ. 43 is only for a last READ which failed, and 23
/// for a record named by a key (pp. 300-302 and 332 of SC27-8713-03; HRLHLHPDFB07, HRLHLHPDF80B), so it is the point UFI028: refused by default and with
/// `measured`; `unguaranteed` gives 23. In GnuCOBOL it is UFI030, whose measured value is 00 with nothing changed (cobc 3.2). In Micro Focus it needs a version which opens the two.
#[test]
fn change_of_a_deleted_record_ufi028_ufi030_hrlhlhpdfb07_hrlhlhpdf80b() {
    const OPENS: &str = "UFI024=unguaranteed";
    for statement in ["REWRITE RF FROM 'new'", "DELETE F"] {
        let source = deleted_record(statement);
        let verb = statement.split(' ').next().unwrap();
        let place = format!("not supported: {verb} of the record of the file F which was read last, as another file deleted it meanwhile (");
        let gnucobol = ran_by(&source, Dialect::GnuCobol, None, &["UFI030=measured"]);
        assert_eq!((gnucobol.ended.as_deref(), gnucobol.out.as_str()), (None, "00\n00\n00\ntwo  \n23\n"), "{statement}");
        assert_eq!(gnucobol.noticed, ["UFI030"], "{statement}");
        for levels in [&[][..], &["UFI030=unguaranteed"][..]] {
            let r = ran_by(&source, Dialect::GnuCobol, None, levels);
            let text = r.ended.unwrap_or_else(|| panic!("{statement} ended well: {}", r.out));
            assert!(text.starts_with(&format!("{place}UFI030 ")) && text.contains("accepts it with measured"), "{text}");
            assert_eq!(r.out, "00\n", "{statement}");
        }
        for (dialect, syntax, before) in [(Dialect::Ibm, None, &[][..]), (Dialect::Iso1985, None, &[][..]), (Dialect::MicroFocus, Some("MF:OC-4.1"), &[OPENS][..])] {
            let what = format!("{statement} in {dialect:?}");
            for (level, asked) in [(None, "accepts it with unguaranteed"), (Some("UFI028=measured"), "measured was asked")] {
                let levels: Vec<&str> = before.iter().copied().chain(level).collect();
                let r = ran_by(&source, dialect, syntax, &levels);
                let text = r.ended.unwrap_or_else(|| panic!("{what} ended well: {}", r.out));
                assert!(text.starts_with(&format!("{place}UFI028 ")), "{what}: {text}");
                assert!(text.contains(asked), "{what}: {text}");
                assert_eq!(r.out, "00\n", "{what}");
            }
            let levels: Vec<&str> = before.iter().copied().chain(["UFI028=unguaranteed"]).collect();
            let r = ran_by(&source, dialect, syntax, &levels);
            assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n23\n00\ntwo  \n23\n"), "{what}");
            assert!(r.noticed.iter().any(|code| code == "UFI028"), "{what}: {:?}", r.noticed);
        }
    }
}

/// F reads the first of three relative records in their order, G deletes it, and F has the `statement` for it. Then F reads on, and G looks for it.
fn deleted_record(statement: &str) -> String {
    let procedure = format!(
        "OPEN OUTPUT F WRITE RF FROM 'one' WRITE RF FROM 'two' WRITE RF FROM 'six' CLOSE F OPEN I-O F OPEN I-O G READ F MOVE 1 TO K DELETE G \
         PERFORM TELL {statement} PERFORM TELL READ F PERFORM TELL DISPLAY RF MOVE 1 TO K READ G PERFORM TELL CLOSE F CLOSE G"
    );
    // F is the first of the two.
    program("", "'@/there'", "'@/there'", "ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY K", &procedure)
        .replacen("ACCESS DYNAMIC RELATIVE KEY K", "ACCESS SEQUENTIAL", 1)
        .replace("X'41'", "'A'")
}

/// The rule is that of Micro Focus: a program of GnuCOBOL opens the two as before.
#[test]
fn gnucobol_is_as_before() {
    let source = program("", "'@/there'", "'@/there'", "", "OPEN INPUT F PERFORM TELL OPEN I-O G PERFORM TELL");
    assert_eq!(ran_by(&source, Dialect::GnuCobol, None, &[]).out, "00\n00\n");
}

/// A relative or sequential file by F and G at `@/there` with `clauses`, made with one record, then the OPENs `first` and `second`,
/// each with its words after OPEN.
fn opened(head: &str, clauses: &str, first: &str, second: &str) -> String {
    let made = "OPEN OUTPUT F WRITE RF FROM 'one' CLOSE F";
    program(head, "'@/there'", "'@/there'", clauses, &format!("{made} OPEN {first} PERFORM TELL OPEN {second} PERFORM TELL"))
}

/// A sequential file and a relative one at one path which both could be open (HRLHLHPDFA07): they do not have their records together, so that the second
/// OPEN is refused, and the file stays as it is.
#[test]
fn relative_beside_sequential_is_refused_hrlhlhpdfa07() {
    let source = opened("", "LOCK MODE IS AUTOMATIC", "I-O F", "I-O G").replacen("SELECT G ASSIGN TO '@/there'", "SELECT G ASSIGN TO '@/there' ORGANIZATION RELATIVE", 1);
    let r = ran(&source);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with("not supported: OPEN I-O of the file G (") && text.contains("which the file F of the same run unit has open I-O: "), "{text}");
    assert!(text.contains("with LOCK MODE IS MANUAL or AUTOMATIC, which RM sets too, or with SHARING both can have it open (HRLHLHPDF209, HRCDRHCDIR5R, HRLHLHCPRO01U019; HRLHLHPDFA07)"), "{text}");
    assert!(text.ends_with("with locks for each record, which are not done here") && r.out == "00\n" && r.there == "one  ", "{text}: {}", r.out);
}

/// Two sequential files which both can be open at one path (HRLHLHPDFA07) but do not describe its records alike, so that one does not find where those of the
/// other one start: the second OPEN is refused. Two which only read are no question, and neither is a shorter record in a line sequential file.
#[test]
fn sequential_files_described_in_two_ways_are_refused_hrlhlhpdfa07() {
    let longer = |source: String| source.replace("01 RG PIC X(5)", "01 RG PIC X(10)");
    let varying = |source: String| source.replace("FD G.", "FD G RECORDING MODE IS V.");
    let lines = |source: String| source.replacen("SELECT G ASSIGN TO '@/there'", "SELECT G ASSIGN TO '@/there' ORGANIZATION LINE SEQUENTIAL", 1);
    let automatic = |first: &str, second: &str| opened("", "LOCK MODE IS AUTOMATIC", first, second);
    for (first, second) in [("I-O", "I-O"), ("EXTEND", "EXTEND"), ("EXTEND", "INPUT")] {
        let source = || automatic(&format!("{first} F"), &format!("{second} G"));
        let by_lines = lines(opened("$SET AUTOLOCK", "", &format!("{first} F"), &format!("{second} G")));
        for source in [longer(source()), varying(source()), by_lines] {
            let r = ran(&source);
            let text = r.ended.unwrap_or_else(|| panic!("{second} after {first} ended well: {}\n{source}", r.out));
            assert!(text.starts_with(&format!("not supported: OPEN {second} of the file G (")) && text.contains("and the two do not describe its records in the same way, "), "{text}");
            assert!(text.ends_with("both can have it open (HRLHLHPDFA07), which is not done here then") && r.out == "00\n" && r.there == "one  ", "{text}: {}", r.out);
        }
    }
    assert_eq!(ran(&longer(automatic("INPUT F", "INPUT G"))).out, "00\n00\n");
    let shorter = longer(program("$SET AUTOLOCK", "'@/there'", "'@/there'", "ORGANIZATION LINE SEQUENTIAL", "OPEN EXTEND F PERFORM TELL OPEN INPUT G PERFORM TELL"));
    assert_eq!(ran(&shorter).out, "00\n00\n");
}

/// LOCK MODE and SHARING of the SELECT (HRLHLHPDF209) with each pair of modes. EXCLUSIVE, and SHARING WITH NO OTHER, keep out every
/// other one, also two for INPUT; READ ONLY lets only those go together; with MANUAL and AUTOMATIC, and ALL OTHER, both can have the
/// file unless one has it OUTPUT (HRLHLHPDFA07, BKFHFHSHAFS002).
#[test]
fn lock_mode_and_sharing_of_the_select_hrlhlhpdf209_hrlhlhpdfa07_bkfhfhshafs002() {
    let opens = |clauses: &str, first: &str, second: &str| ran(&opened("", clauses, &format!("{first} F"), &format!("{second} G")));
    for first in MODES {
        for second in MODES {
            for clauses in ["LOCK MODE IS EXCLUSIVE", "SHARING WITH NO OTHER", "SHARING NO", "LOCK MODE IS MANUAL SHARING WITH NO OTHER"] {
                let r = opens(clauses, first, second);
                assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n9/065\n"), "{clauses}: {second} after {first}");
            }
            let both_read = (first, second) == ("INPUT", "INPUT");
            let r = opens("SHARING WITH READ ONLY", first, second);
            assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, if both_read { "00\n00\n" } else { "00\n9/065\n" }), "READ ONLY: {second} after {first}");
            for clauses in ["LOCK MODE IS MANUAL", "LOCK MODE IS AUTOMATIC", "LOCK MODE MANUAL WITH LOCK ON MULTIPLE RECORDS", "LOCK MODE IS AUTOMATIC SHARING WITH ALL OTHER"] {
                let what = format!("{clauses}: {second} after {first}");
                if first == "OUTPUT" && second != "OUTPUT" && clauses.contains("SHARING") {
                    // UFI025, see below.
                    continue;
                }
                let r = opens(clauses, first, second);
                let expected = if first == "OUTPUT" || second == "OUTPUT" { "00\n9/065\n" } else { "00\n00\n" };
                assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, expected), "{what}");
            }
        }
    }
    // Relative and indexed files: EXTEND is exclusive.
    for clauses in ["LOCK MODE IS MANUAL", "LOCK MODE IS AUTOMATIC WITH ROLLBACK"] {
        let relative = format!("ORGANIZATION RELATIVE {clauses}");
        assert_eq!(ran(&opened("", &relative, "I-O F", "I-O G")).out, "00\n00\n", "{clauses}");
        assert_eq!(ran(&opened("", &relative, "EXTEND F", "I-O G")).out, "00\n9/065\n", "{clauses}");
        assert_eq!(ran(&indexed("", clauses, "INPUT", "I-O")).out, "00\n00\n", "{clauses}");
        assert_eq!(ran(&indexed("", clauses, "INPUT", "INPUT")).out, "00\n00\n", "{clauses}");
    }
    assert_eq!(ran(&indexed("", "LOCK MODE IS EXCLUSIVE", "INPUT", "INPUT")).out, "00\n9/065\n");
}

/// Which counts (HRLHLHCPRO01U019, BKFHFHSHAFS002): SHARING of the OPEN, then that of the SELECT, WITH LOCK of the OPEN, which is LOCK
/// MODE IS EXCLUSIVE (HRLHLHPDFA07), LOCK MODE, and then the directives and the mode. SHARING of an OPEN is for the files of one mode.
#[test]
fn what_tells_how_a_file_is_shared_hrlhlhcpro01u019_hrlhlhpdfa07() {
    const BOTH: &str = "00\n00\n";
    const LOCKED: &str = "00\n9/065\n";
    for (head, clauses, first, second, expected) in [
        ("", "", "INPUT F WITH LOCK", "INPUT G", LOCKED),
        ("", "", "INPUT F", "INPUT G LOCK", LOCKED),
        ("", "LOCK MODE IS MANUAL", "INPUT F WITH LOCK", "INPUT G", LOCKED),
        ("", "", "INPUT SHARING WITH NO OTHER F", "INPUT G", LOCKED),
        ("", "", "INPUT F", "INPUT SHARING NO G", LOCKED),
        ("", "LOCK MODE IS EXCLUSIVE", "INPUT SHARING WITH READ ONLY F", "INPUT SHARING WITH ALL OTHER G", BOTH),
        ("", "SHARING WITH NO OTHER", "INPUT SHARING READ ONLY F", "INPUT SHARING READ ONLY G", BOTH),
        // WITH LOCK is told after SHARING of the SELECT and of the OPEN.
        ("", "SHARING WITH READ ONLY", "INPUT F WITH LOCK", "INPUT G", BOTH),
        ("", "", "INPUT SHARING WITH READ ONLY F WITH LOCK", "INPUT G", BOTH),
        ("", "", "I-O SHARING WITH READ ONLY F", "INPUT G", LOCKED),
        ("$SET AUTOLOCK", "LOCK MODE IS EXCLUSIVE", "INPUT F", "INPUT G", LOCKED),
        ("$SET AUTOLOCK", "", "I-O F WITH LOCK", "INPUT G", LOCKED),
        ("$SET AUTOLOCK", "SHARING WITH READ ONLY", "I-O F", "I-O G", LOCKED),
        ("", "LOCK MODE IS MANUAL SHARING WITH ALL OTHER", "I-O F", "I-O G WITH LOCK", BOTH),
        ("", "LOCK MODE IS AUTOMATIC", "EXTEND F", "INPUT G", BOTH),
        // Only an OPEN I-O locks records, so nothing is left open without LOCK MODE here.
        ("", "", "EXTEND SHARING WITH READ ONLY F", "INPUT SHARING WITH ALL OTHER G", BOTH),
        ("", "SHARING WITH ALL OTHER", "EXTEND F", "EXTEND G", BOTH),
        // LOCK MODE is documentary for a line sequential file (HRLHLHPDF209).
        ("", "ORGANIZATION LINE SEQUENTIAL LOCK MODE IS EXCLUSIVE", "INPUT F", "INPUT G", BOTH),
        ("", "ORGANIZATION LINE SEQUENTIAL LOCK MODE IS AUTOMATIC", "EXTEND F", "INPUT G", LOCKED),
        ("", "ORGANIZATION LINE SEQUENTIAL", "INPUT F WITH LOCK", "INPUT G", LOCKED),
        ("", "ORGANIZATION LINE SEQUENTIAL SHARING WITH NO OTHER", "INPUT F", "INPUT G", LOCKED),
    ] {
        let r = ran(&opened(head, clauses, first, second));
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, expected), "{head} {clauses}: {first}, {second}");
    }
    // UFI033: which records it locks is not told without LOCK MODE IS MANUAL or AUTOMATIC.
    for (clauses, first, second) in [
        ("", "I-O SHARING WITH READ ONLY F", "INPUT SHARING WITH ALL OTHER G"),
        ("LOCK MODE IS EXCLUSIVE", "I-O SHARING WITH ALL F", "I-O SHARING ALL OTHER G"),
    ] {
        let source = opened("", clauses, first, second);
        let r = ran(&source);
        let text = r.ended.unwrap_or_else(|| panic!("{clauses}: {first}, {second} ended well: {}", r.out));
        assert!(text.starts_with("not supported: OPEN ") && text.contains("(UFI033 unspecified.files.shared-without-lock-mode, unknown:") && r.out == "00\n", "{text}: {}", r.out);
        let r = ran_by(&source, Dialect::MicroFocus, Some("MF:VC-2.3-U2"), &["UFI033=unguaranteed"]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, BOTH), "{clauses}: {first}, {second}");
    }
    // SHARING ALL is of F alone; for G, which has no LOCK MODE, it would be refused.
    let source = program("", "'@/there'", "'@/other'", "", "OPEN INPUT SHARING WITH ALL OTHER F OUTPUT G PERFORM TELL");
    assert_eq!(ran(&source).out, "00\n");
}

/// RM: a file without a syntax for locks is as with LOCK MODE IS AUTOMATIC (HRCDRHCDIR5R), not a line sequential one.
#[test]
fn rm_locks_automatically_hrcdrhcdir5r() {
    // OPTIONAL, as RM"ANSI" sets NOOPTIONAL-FILE.
    let opens = |clauses: &str, first: &str, second: &str| {
        let source = opened("$SET RM\"ANSI\"", clauses, first, second).replace("SELECT F", "SELECT OPTIONAL F");
        ran_by(&source, Dialect::MicroFocus, Some("MF:LEVEL-19"), &[])
    };
    for clauses in ["", "ORGANIZATION RELATIVE"] {
        assert_eq!(opens(clauses, "I-O F", "I-O G").out, "00\n00\n", "{clauses}");
        assert_eq!(opens(clauses, "INPUT F", "INPUT G").out, "00\n00\n", "{clauses}");
    }
    assert_eq!(opens("ORGANIZATION RELATIVE LOCK MODE IS EXCLUSIVE", "INPUT F", "INPUT G").out, "00\n9/065\n");
    assert_eq!(opens("ORGANIZATION LINE SEQUENTIAL", "EXTEND F", "INPUT G").out, "00\n9/065\n");
}

/// UFI025: a file open OUTPUT, or a relative one open EXTEND, is always exclusive (HRLHLHPDFA07), but Table 14-3 of the same page lets
/// others have it with SHARING WITH ALL OTHER or READ ONLY. Refused by default and with `measured`; `unguaranteed` gives 9/065.
/// An OPEN OUTPUT while another one has the file has that by both.
#[test]
fn output_and_extend_with_sharing_ufi025_hrlhlhpdfa07() {
    let run = |source: &str, levels: &[&str]| ran_by(source, Dialect::MicroFocus, Some("MF:VC-2.3-U2"), levels);
    let (sequential, relative) = ("LOCK MODE IS AUTOMATIC", "ORGANIZATION RELATIVE LOCK MODE IS AUTOMATIC");
    for (clauses, first, second) in [
        (sequential, "OUTPUT SHARING WITH ALL OTHER F", "I-O G"),
        ("", "OUTPUT SHARING WITH READ ONLY F", "INPUT SHARING WITH ALL OTHER G"),
        ("LOCK MODE IS AUTOMATIC SHARING WITH ALL OTHER", "OUTPUT F", "INPUT G"),
        (relative, "I-O F", "EXTEND SHARING WITH ALL OTHER G"),
        (relative, "EXTEND SHARING WITH ALL OTHER F", "I-O G"),
    ] {
        let source = opened("", clauses, first, second);
        let what = format!("{clauses}: {first}, {second}");
        for (levels, asked) in [(&[][..], "it with unguaranteed"), (&["UFI025=measured"][..], "measured was asked")] {
            let r = run(&source, levels);
            let text = r.ended.unwrap_or_else(|| panic!("{what} ended well: {}", r.out));
            assert!(text.starts_with("not supported: OPEN ") && text.contains("(UFI025 unspecified.files.output-with-sharing, unknown:") && text.contains(asked), "{what}: {text}");
            assert_eq!(r.out, "00\n", "{what}");
        }
        let r = run(&source, &["UFI025=unguaranteed"]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n9/065\n"), "{what}");
        assert_eq!(r.noticed, ["UFI025"], "{what}");
    }
    let r = run(&opened("", sequential, "I-O SHARING WITH ALL OTHER F", "OUTPUT SHARING WITH ALL OTHER G"), &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n9/065\n"));
}

/// The versions which do not look at the files of the run unit (same_proc_excl_detection) open two for INPUT also with LOCK MODE IS
/// EXCLUSIVE, as neither changes what the other reads.
#[test]
fn older_versions_open_two_exclusive_readers_same_proc_excl_detection() {
    for syntax in ["MF:OC-4.1", "MF:LEVEL-10"] {
        let r = ran_by(&opened("", "LOCK MODE IS EXCLUSIVE", "INPUT F", "INPUT G"), Dialect::MicroFocus, Some(syntax), &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n00\n"), "{syntax}");
    }
}

/// An EXTERNAL file which one program has for itself and another one does not: then an OPEN INPUT locks other runs out by one of them only, and no
/// page tells which counts (HRLHLHPDF409, HRLHLHPDF209). The run is refused at the CALL.
#[test]
fn external_file_exclusive_in_one_program_hrlhlhpdf409_hrlhlhpdf209() {
    let source = |head: &str, name: &str, clauses: &str, procedure: &str| {
        program(head, "'@/there'", "'@/other'", clauses, procedure).replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. {name}.")).replace("FD F.", "FD F IS EXTERNAL.")
    };
    let two = |(head, one): (&str, &str), (other_head, other): (&str, &str)| {
        let main = source(head, "T", one, "DISPLAY 'FIRST' CALL 'U' OPEN INPUT F PERFORM TELL");
        ran_together(&[&main, &source(other_head, "U", other, "GOBACK.")], Dialect::MicroFocus, Some("MF:VC-2.3-U2"), &[])
    };
    let ms = "$SET MS\"2\"";
    for (one, other) in [
        (("", "LOCK MODE IS EXCLUSIVE"), ("", "")),
        (("", "LOCK MODE IS MANUAL"), ("", "SHARING WITH NO OTHER")),
        // LOCKING IS EXCLUSIVE of MS is for this run alone too (HRLHLHPDF61F).
        ((ms, "LOCKING IS EXCLUSIVE"), (ms, "")),
        ((ms, ""), (ms, "LOCKING IS EXCLUSIVE")),
        ((ms, "LOCKING IS EXCLUSIVE"), ("", "")),
    ] {
        let r = two(one, other);
        let text = r.ended.unwrap_or_else(|| panic!("{one:?}, {other:?} ended well: {}", r.out));
        assert!(text.contains("whether it is shared with no other (LOCK MODE IS EXCLUSIVE, LOCKING IS EXCLUSIVE, SHARING WITH NO OTHER) is not the same for the EXTERNAL file F"), "{text}");
        assert!(!r.out.contains("00"), "{}", r.out);
    }
    for (one, other) in [
        (("", "LOCK MODE IS EXCLUSIVE"), ("", "SHARING WITH NO OTHER")),
        (("", "LOCK MODE IS MANUAL"), ("", "")),
        ((ms, "LOCKING IS EXCLUSIVE"), (ms, "LOCKING IS EXCLUSIVE")),
        ((ms, "LOCKING IS EXCLUSIVE"), ("", "LOCK MODE IS EXCLUSIVE")),
        // For a line sequential file the clause changes nothing (HRLHLHPDF61FU904).
        ((ms, "ORGANIZATION LINE SEQUENTIAL LOCKING IS EXCLUSIVE"), (ms, "ORGANIZATION LINE SEQUENTIAL")),
    ] {
        let r = two(one, other);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "FIRST\n00\n"), "{one:?}, {other:?}");
    }
}

/// One file with `clauses`, whose key is K for an indexed one and N for a relative one: a record is written, and read again with
/// `phrase` as `read` has it.
fn reading(head: &str, clauses: &str, read: &str, phrase: &str) -> String {
    let procedure = format!("OPEN OUTPUT F MOVE 'one' TO RF MOVE 1 TO K WRITE RF CLOSE F OPEN I-O F {read} {phrase} DISPLAY RF CLOSE F PERFORM TELL");
    let source = program(head, "'@/new'", "'@/other'", "", &procedure).replacen("'@/new'", &format!("'@/new' {clauses}"), 1);
    source.replace("01 RF PIC", "01 RF.\n 05 KF PIC")
}

/// Why it is refused before the run.
fn refused_before(source: &str) -> String {
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(Dialect::MicroFocus).with_syntax("MF:VC-2.3-U2");
    let mut rules = (*rules).clone();
    rules.platform = Some(Platform::Unix);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
    let errors = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| ()).unwrap_err();
    errors.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n")
}

const RELATIVE_FILE: &str = "ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY K";
const INDEXED_FILE: &str = "ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY KF";

/// The phrases of READ for locks (HRLHLHPDFB03, HRLHLHPDF611) for a file which is open once: the record is read, and nothing is locked, as
/// nobody else can have the file open.
#[test]
fn phrases_of_read_for_locks_hrlhlhpdfb03_hrlhlhpdf611() {
    const ONE: &str = "WITH LOCK ON RECORD";
    const MANY: &str = "WITH LOCK ON MULTIPLE RECORDS";
    for (file, reads) in [("", &["READ F"][..]), (RELATIVE_FILE, &["READ F", "READ F NEXT RECORD"][..]), (INDEXED_FILE, &["READ F", "READ F NEXT RECORD"][..])] {
        for (clause, phrases) in [
            ("".to_string(), &["WITH WAIT", "WAIT"][..]),
            ("LOCK MODE IS EXCLUSIVE".to_string(), &["", "WITH WAIT"][..]),
            (format!("LOCK MODE IS MANUAL {ONE}"), &["", "WITH LOCK", "LOCK", "WITH NO LOCK", "WITH WAIT"][..]),
            ("LOCK MODE IS MANUAL".to_string(), &["WITH LOCK", "NO LOCK"][..]),
            (format!("LOCK MODE IS MANUAL {MANY}"), &["WITH KEPT LOCK", "KEPT LOCK", "WITH LOCK", "WITH NO LOCK"][..]),
            ("LOCK MODE IS MANUAL WITH ROLLBACK".to_string(), &["WITH KEPT LOCK"][..]),
            (format!("LOCK MODE IS AUTOMATIC {ONE}"), &["", "WITH NO LOCK", "WITH WAIT"][..]),
            (format!("LOCK MODE IS AUTOMATIC {MANY}"), &["WITH NO LOCK"][..]),
        ] {
            for read in reads {
                for phrase in phrases {
                    let r = ran(&reading("", &format!("{file} {clause}"), read, phrase));
                    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "one  \n00\n"), "{file} {clause}: {read} {phrase}");
                }
            }
        }
    }
    // AUTOLOCK is LOCK MODE IS AUTOMATIC (HRCDRHCDIR1F).
    assert_eq!(ran(&reading("$SET AUTOLOCK", RELATIVE_FILE, "READ F", "WITH NO LOCK")).out, "one  \n00\n");
    // IGNORE LOCK: relative files in sequence, and indexed ones (formats 3 and 5).
    for (file, read) in [(RELATIVE_FILE, "READ F NEXT RECORD"), (INDEXED_FILE, "READ F"), (INDEXED_FILE, "READ F NEXT RECORD"), ("ORGANIZATION RELATIVE", "READ F")] {
        for clause in ["", "LOCK MODE IS MANUAL"] {
            assert_eq!(ran(&reading("", &format!("{file} {clause}"), read, "WITH IGNORE LOCK")).out, "one  \n00\n", "{file} {clause}: {read}");
        }
    }
    // MS (HRLHLHDMSO01U915): WAIT is documentary, and LOCK is for the files which it shares.
    for phrase in ["LOCK", "LOCK WAIT", "WAIT"] {
        assert_eq!(ran(&reading("$SET MS\"2\"", &format!("{INDEXED_FILE} LOCKING IS MANUAL"), "READ F", phrase)).out, "one  \n00\n", "{phrase}");
    }
}

/// What the file cannot have is refused before the run: NO LOCK where nothing is locked (COBCH0350, HRERRHSERR9V), LOCK for an
/// EXCLUSIVE file (COBCH0351, HRERRHSERR9W), KEPT LOCK with one lock (COBCH0352, HRERRHSERR9X), and what the formats of READ
/// (HRLHLHPDFB03) do not have.
#[test]
fn phrases_of_read_refused_hrerrhserr9v_hrerrhserr9w_hrerrhserr9x_hrlhlhpdfb03() {
    const LINES: &str = "ORGANIZATION LINE SEQUENTIAL LOCK MODE IS MANUAL";
    let manual = format!("{RELATIVE_FILE} LOCK MODE IS MANUAL");
    let manual = manual.as_str();
    let automatic = "LOCK MODE IS AUTOMATIC WITH LOCK ON MULTIPLE RECORDS";
    for (head, clauses, read, phrase, expected) in [
        ("", "", "READ F", "WITH NO LOCK", "F has no LOCK MODE clause, so its records are not locked and READ cannot have WITH NO LOCK (COBCH0350, HRERRHSERR9V"),
        ("", "LOCK MODE IS EXCLUSIVE", "READ F", "WITH NO LOCK", "F has LOCK MODE IS EXCLUSIVE, so its records are not locked and READ cannot have WITH NO LOCK (COBCH0350"),
        ("", "LOCK MODE IS EXCLUSIVE", "READ F", "WITH LOCK", "F has LOCK MODE IS EXCLUSIVE, so READ cannot have WITH LOCK (COBCH0351, HRERRHSERR9W"),
        ("", "LOCK MODE IS EXCLUSIVE", "READ F", "WITH KEPT LOCK", "so READ cannot have WITH KEPT LOCK (COBCH0351"),
        ("", "LOCK MODE IS MANUAL", "READ F", "WITH KEPT LOCK", "F does not lock several records, so READ cannot have WITH KEPT LOCK (COBCH0352, HRERRHSERR9X"),
        ("", "LOCK MODE IS MANUAL WITH LOCK ON RECORD", "READ F", "WITH KEPT LOCK", "(COBCH0352"),
        ("", "", "READ F", "WITH KEPT LOCK", "(COBCH0352"),
        ("", "", "READ F", "WITH LOCK", "F has no LOCK MODE clause, and READ WITH LOCK is only for LOCK MODE IS MANUAL (HRLHLHPDFB03)"),
        ("", automatic, "READ F", "WITH LOCK", "F has LOCK MODE IS AUTOMATIC, and READ WITH LOCK is only for LOCK MODE IS MANUAL"),
        ("", automatic, "READ F", "WITH KEPT LOCK", "F has LOCK MODE IS AUTOMATIC, and READ WITH KEPT LOCK is only for LOCK MODE IS MANUAL"),
        ("$SET AUTOLOCK", "", "READ F", "WITH LOCK", "F has LOCK MODE IS AUTOMATIC, and READ WITH LOCK"),
        ("", "", "READ F", "WITH IGNORE LOCK", "READ WITH IGNORE LOCK is only for relative files read in sequence and for indexed files, not for F"),
        ("", manual, "READ F", "WITH IGNORE LOCK", "READ WITH IGNORE LOCK is only for relative files read in sequence"),
        ("", LINES, "READ F", "WITH LOCK", "F is line sequential, so its READ cannot have WITH LOCK (format 2 of HRLHLHPDFB03)"),
        ("", manual, "READ F", "WITH LOCK WAIT", "not supported: READ WITH LOCK WAIT, which no format of READ has"),
        ("", manual, "READ F", "ADVANCING ON LOCK", "not supported: READ F ADVANCING ON LOCK"),
        ("", manual, "READ F", "IGNORING LOCK", "not supported: READ F IGNORING LOCK"),
        ("$SET MS\"2\"", "", "READ F", "WITH LOCK", "not supported: READ WITH LOCK for F with MS (HRLHLHDMSO01U915)"),
        ("$SET MS\"2\"", RELATIVE_FILE, "READ F", "WITH KEPT LOCK", "not supported: READ WITH KEPT LOCK for F with MS"),
        ("$SET MS\"2\"", format!("{RELATIVE_FILE} LOCKING IS MANUAL LOCK MODE IS MANUAL").as_str(), "READ F", "", "F has both LOCKING, of Microsoft COBOL, and LOCK MODE"),
    ] {
        let errors = refused_before(&reading(head, clauses, read, phrase));
        assert!(errors.contains(expected), "{head} {clauses}: {read} {phrase}: {errors}");
    }
}

/// What an OPEN cannot have (HRLHLHPDFA07): SHARING for a line sequential file, ALL OTHER without INPUT for a file without LOCK MODE, and
/// RETRY, which is in no format of Micro Focus.
#[test]
fn sharing_of_open_refused_hrlhlhpdfa07() {
    for (clauses, first, expected) in [
        ("ORGANIZATION LINE SEQUENTIAL", "INPUT SHARING WITH NO OTHER F", "F is line sequential, so its OPEN cannot have SHARING (HRLHLHPDFA07)"),
        ("", "I-O SHARING WITH ALL OTHER F", "SHARING WITH ALL OTHER without INPUT needs the LOCK MODE clause for F (HRLHLHPDFA07)"),
        ("SHARING WITH ALL OTHER", "EXTEND SHARING WITH ALL F", "SHARING WITH ALL OTHER without INPUT needs the LOCK MODE clause for F"),
        ("LOCK MODE IS MANUAL", "I-O RETRY 2 TIMES F", "not supported: OPEN I-O RETRY 2 TIMES F"),
    ] {
        let errors = refused_before(&opened("", clauses, first, "INPUT G"));
        assert!(errors.contains(expected), "{clauses}: {first}: {errors}");
    }
}

/// COMMIT and ROLLBACK free the locks on records (HRLHLHPDF808, HRLHLHPDFB06), of which there are none, and not the file: another OPEN of an exclusive
/// file still has 9/065. What was written stays.
#[test]
fn commit_and_rollback_hrlhlhpdf808_hrlhlhpdfb06() {
    let procedure = "OPEN OUTPUT F WRITE RF FROM 'one' COMMIT WRITE RF FROM 'two' ROLLBACK OPEN INPUT G PERFORM TELL CLOSE F PERFORM TELL";
    for clauses in ["", "LOCK MODE IS EXCLUSIVE", "LOCK MODE IS MANUAL WITH ROLLBACK"] {
        let r = ran(&program("", "'@/there'", "'@/there'", clauses, procedure));
        assert_eq!((r.ended.as_deref(), r.out.as_str(), r.there.as_str()), (None, "9/065\n00\n", "one  two  "), "{clauses}");
    }
}

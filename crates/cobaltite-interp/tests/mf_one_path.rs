//! Two files of a run unit of Micro Focus which are open at once on one path (T0641). An OPEN must be allowed by all other file
//! connectors of the file, also within the same run unit (Sharing Mode, HRLHLHCPRO01U019 of Visual COBOL 2.3 Update 2; lrcpro of
//! Net Express 3.0 and Server Express 1.0 on), by the modes of BKFHFHSHAFS002 and the table of OPEN, HRLHLHPDFA07; if it is not,
//! its status is 9/065 (BKFHFHSHAFS012). The run-time system looks at the files of its own process: intra_process_record_locking
//! (HRRTRHRTCF0S) and strict_file_locking (GUID-0DC41FD2) are TRUE by default. COBOL 3.2 and Object COBOL 4.1 do not
//! (same_proc_excl_detection), and what happens then is the point UFI024.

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
        std::fs::hard_link(dir.join("there"), dir.join("hard")).unwrap();
    }
    let mut rules = (*Rules::of(dialect)).clone();
    // The System Reference of COBOL 3.2 here is that of UNIX.
    let is_old = matches!(syntax, Some("MF:3.2" | "MF:10" | "MF:9"));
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
    ran_by(source, Dialect::MicroFocus, Some("MF:2.3U2"), &[])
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
    for syntax in ["MF", "MF:NE3.0", "MF:NE5.1", "MF:SX2.0", "MF:SX4.0SP1", "MF:SX4.0SP2", "MF:SX5.0", "MF:11", "MF:12", "MF:2.1", "MF:2.3U2", "MF:11.0", "MF:12.0"] {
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
    #[cfg(unix)]
    {
        assert_eq!(opened("'@/there'", "'@/link'", two), "00\n9/065\n");
        assert_eq!(opened("'@/hard'", "'@/there'", two), "00\n9/065\n");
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
/// (HRLHLHDMSO01U913), which are not done: the OPEN is refused where the table lets both have the file. EXCLUSIVE, that of
/// the SELECT or of the OPEN, which NO LOCKING is too (HRLHLHDMSO01U914), OUTPUT, and sequential files have 9/065.
#[test]
fn locking_of_ms_hrlhlhdmso01u913_hrlhlhdmso01u914() {
    let ms = "$SET MS\"2\"";
    let refused = |source: &str| {
        let r = ran(source);
        let text = r.ended.unwrap_or_else(|| panic!("ended well: {}\n{source}", r.out));
        assert!(text.starts_with("not supported: OPEN ") && text.contains("of the same run unit has open "), "{text}");
        assert!(text.contains("with MS a relative or indexed file has LOCKING IS AUTOMATIC or MANUAL unless it is EXCLUSIVE") && text.contains("(HRLHLHDMSO01U913; "), "{text}");
        assert_eq!(r.out, "00\n", "{source}");
    };
    for clauses in ["", "LOCKING IS AUTOMATIC", "LOCKING IS MANUAL"] {
        for (first, second) in [("I-O", "I-O"), ("INPUT", "I-O"), ("I-O", "INPUT")] {
            refused(&indexed(ms, clauses, first, second));
        }
        assert_eq!(ran(&indexed(ms, clauses, "INPUT", "INPUT")).out, "00\n00\n", "{clauses}");
        for (first, second) in [("I-O", "OUTPUT"), ("OUTPUT", "I-O"), ("I-O", "EXTEND")] {
            assert_eq!(ran(&indexed(ms, clauses, first, second)).out, "00\n9/065\n", "{clauses} {first} {second}");
        }
    }
    refused(&program(ms, "'@/new'", "'@/new'", "ORGANIZATION RELATIVE", "OPEN OUTPUT F CLOSE F OPEN I-O F PERFORM TELL OPEN I-O G PERFORM TELL"));
    // That of the OPEN counts for it, in place of that of the SELECT.
    refused(&indexed(ms, "LOCKING IS EXCLUSIVE", "LOCKING IS MANUAL I-O", "LOCKING IS AUTOMATIC I-O"));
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
    let r = ran_together(&[&files("T", " IS EXTERNAL", &format!("DISPLAY 'FIRST' {main}")), &shared], Dialect::MicroFocus, Some("MF:2.3U2"), &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "FIRST\n00\n41\n41\n"));
}

/// Which program tells how an EXTERNAL file is shared, if AUTOLOCK (HRCDRHCDIR1F), MS or LOCKING (HRLHLHDMSO01U913) differ, no
/// page says. It is refused only at an OPEN whose result depends on it, by the programs which were called before.
#[test]
fn external_files_shared_in_two_ways_hrcdrhcdir1f_hrlhlhdmso01u913() {
    let relative = "ORGANIZATION RELATIVE";
    let source = |head: &str, name: &str, clauses: &str, procedure: &str| {
        let source = program(head, "'@/new'", "'@/new'", &format!("{relative} {clauses}"), procedure);
        source.replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. {name}.")).replace("FD F.", "FD F IS EXTERNAL.")
    };
    let two = |(head, clauses): (&str, &str), (other_head, other_clauses): (&str, &str), procedure: &str| {
        let main = source(head, "T", clauses, &format!("OPEN OUTPUT F CLOSE F {procedure}"));
        ran_together(&[&main, &source(other_head, "U", other_clauses, "GOBACK.")], Dialect::MicroFocus, Some("MF:2.3U2"), &[])
    };
    let opens = |first: &str, second: &str| format!("OPEN {first} PERFORM TELL OPEN {second} PERFORM TELL");
    let ms = "$SET MS\"2\"";
    let (plain, autolock) = (("", ""), ("$SET AUTOLOCK", ""));
    for (one, other) in [(autolock, plain), ((ms, ""), (ms, "LOCKING IS EXCLUSIVE")), ((ms, "LOCKING IS MANUAL"), plain)] {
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
        let text = r.ended.unwrap();
        assert!(text.ends_with("with locks for each record, which are not done here") && r.out == "00\n", "{text}: {}", r.out);
    }
    // The program without AUTOLOCK has G for itself, so that it is 9/065 whatever F is.
    let r = two(plain, autolock, &format!("CALL 'U' {}", opens("I-O F", "I-O G")));
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n9/065\n"));
    // LOCKING of the OPEN tells it (HRLHLHDMSO01U914).
    let r = two((ms, ""), (ms, "LOCKING IS EXCLUSIVE"), &format!("CALL 'U' {}", opens("NO LOCKING I-O F", "I-O G")));
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n9/065\n"));
}

/// SORT opens the files of USING and GIVING, so it fails for a path which another file has open, but not where it only
/// reads what the other reads.
#[test]
fn sort_using_and_giving_hrlhlhcpro01u019() {
    let sorted = |f: &str, using: &str, giving: &str| {
        let source = program("", "'@/there'", "'@/there'", "", &format!("OPEN {f} F PERFORM TELL SORT W ON ASCENDING KEY RW USING {using} GIVING {giving} DISPLAY 'SORTED'"));
        let source = source.replace("DATA DIVISION.", "    SELECT W ASSIGN TO 'work'.\n    SELECT H ASSIGN TO '@/other'.\nDATA DIVISION.");
        ran(&source.replace("WORKING-STORAGE", "SD W.\n01 RW PIC X(5).\nFD H.\n01 RH PIC X(5).\nWORKING-STORAGE"))
    };
    assert_eq!(sorted("INPUT", "G", "H").out, "00\nSORTED\n");
    for (f, using, giving, what) in [("EXTEND", "G", "H", "opening G for SORT"), ("INPUT", "G", "G", "opening G for SORT")] {
        let r = sorted(f, using, giving);
        assert_eq!((r.out.as_str(), r.there.as_str()), ("00\n", THERE), "{f} {giving}");
        let text = r.ended.unwrap();
        assert!(text.contains(what) && text.ends_with("failed with the status 9/065"), "{text}");
    }
}

/// AUTOLOCK, and FILESHARE, which is AUTOLOCK and WRITELOCK, share INPUT, I-O and EXTEND (HRCDRHCDIR1F, HRCDRHCDIR36): where the
/// table allows both, the locks for each record are needed, which are not done, so the OPEN is refused before it does
/// anything. OUTPUT is exclusive with them too, and so is EXTEND of a relative file (HRLHLHPDFA07).
#[test]
fn autolock_and_fileshare_hrcdrhcdir1f_hrcdrhcdir36_hrlhlhpdfa07() {
    for set in ["$SET AUTOLOCK", "$SET FILESHARE"] {
        for first in MODES {
            for second in MODES {
                let r = ran(&both(set, first, second));
                let what = format!("{set}: {second} after {first}");
                if first == "OUTPUT" || second == "OUTPUT" {
                    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n9/065\n"), "{what}");
                } else if first == "INPUT" && second == "INPUT" {
                    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00\n00\n"), "{what}");
                } else {
                    let text = r.ended.unwrap_or_else(|| panic!("{what} ended well"));
                    assert!(text.starts_with(&format!("not supported: OPEN {second} of the file G (")), "{text}");
                    assert!(text.contains(&format!("which the file F of the same run unit has open {first}: with AUTOLOCK or FILESHARE")), "{text}");
                    assert_eq!((r.out.as_str(), r.there.as_str()), ("00\n", THERE), "{what}");
                }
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
    for syntax in ["MF:3.2", "MF:OC4.1", "MF:10", "MF:9"] {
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

/// The rule is that of Micro Focus: a program of GnuCOBOL opens the two as before.
#[test]
fn gnucobol_is_as_before() {
    let source = program("", "'@/there'", "'@/there'", "", "OPEN INPUT F PERFORM TELL OPEN I-O G PERFORM TELL");
    assert_eq!(ran_by(&source, Dialect::GnuCobol, None, &[]).out, "00\n00\n");
}

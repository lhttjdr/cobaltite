//! Locks for single records between two files of a run unit of Micro Focus which are open at once on one path, relative and indexed ones: who
//! locks (HRLHLHPDFB03, HRLHLHPDF209), what frees it (BKFHFHSHAFS008, BKFHFHSHAFS011), and what a statement does with a record which another
//! file has locked, 9/068 (BKFHFHSHAFS010, BKFHFHSHAFS012, HRLHLHPDFB07, HRLHLHPDF80B). The files of one run unit see that by the default of
//! RUNITLOCKDETECT (HRFLRHEXFH1W). Which files can be open together is in mf_one_path.rs. READ PREVIOUS (HRLHLHPDFB03) is here too, with and without locks.
//!
//! The same programs run here in the interpreter, and translated to Java in crates/cobaltite-java/tests/mf_record_locks.rs: `ran_in` of the file which has
//! this one as a module runs them.

use super::{ran_in, Ran};

/// A folder of its own for each.
fn folder() -> std::path::PathBuf {
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-record-locks-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A run of these sources, which are compiled on their own, in a folder of its own.
fn ran_as(sources: &[String], syntax: &str, levels: &[&str]) -> Ran {
    let dir = folder();
    let ran = ran_in(&dir, sources, syntax, levels);
    let _ = std::fs::remove_dir_all(&dir);
    ran
}

fn ran_by(source: &str, levels: &[&str]) -> Ran {
    ran_as(&[source.to_string()], "MF:2.3U2", levels)
}

/// What the program displays, which has to end well.
fn shown(source: &str) -> String {
    let r = ran_by(source, &[]);
    assert_eq!(r.ended, None, "{}\n{source}", r.out);
    r.out
}

/// Why the program ends.
fn refusal(source: &str) -> String {
    let r = ran_by(source, &[]);
    r.ended.unwrap_or_else(|| panic!("ended well: {}\n{source}", r.out))
}

#[derive(Clone, Copy, Debug)]
enum Of {
    Relative,
    Indexed,
}

const BOTH: [Of; 2] = [Of::Relative, Of::Indexed];
const MANUAL: &str = "LOCK MODE IS MANUAL";
const MANUAL_MANY: &str = "LOCK MODE IS MANUAL WITH LOCK ON MULTIPLE RECORDS";
const AUTOMATIC: &str = "LOCK MODE IS AUTOMATIC";
const AUTOMATIC_MANY: &str = "LOCK MODE IS AUTOMATIC WITH LOCK ON MULTIPLE RECORDS";

/// The records 01one, 02two and 03six.
const MADE: &str = "OPEN OUTPUT F <F1> MOVE '01one' TO FR WRITE FR <F2> MOVE '02two' TO FR WRITE FR <F3> MOVE '03six' TO FR WRITE FR CLOSE F";

/// A program with F and G on one path, with these clauses, and records of a key of 2 characters and 3 more. In `procedure` `<F2>` names the
/// second record for F, `~` displays the status, and `~F` the record area of F after it.
fn program(of: Of, head: &str, f: &str, g: &str, procedure: &str) -> String {
    let select = |file: &str, clauses: &str| {
        let kind = match of {
            Of::Relative => format!("ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY {file}N"),
            Of::Indexed => format!("ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY {file}K"),
        };
        format!("    SELECT {file} ASSIGN TO '@/there' {kind} {clauses} FILE STATUS S.\n")
    };
    let mut procedure = procedure.to_string();
    for file in ["F", "G"] {
        for n in 1..=5 {
            procedure = procedure.replace(&format!("<{file}{n}>"), &format!("MOVE '0{n}' TO {file}K MOVE {n} TO {file}N"));
        }
        procedure = procedure.replace(&format!("~{file}"), &format!("PERFORM TELL DISPLAY {file}R"));
    }
    let procedure = procedure.replace('~', "PERFORM TELL");
    format!(
        "{head}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{}{}DATA DIVISION.\nFILE SECTION.\n\
         FD F.\n01 FR.\n 05 FK PIC XX.\n 05 FT PIC X(3).\nFD G.\n01 GR.\n 05 GK PIC XX.\n 05 GT PIC X(3).\nWORKING-STORAGE SECTION.\n01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\n\
         01 FN PIC 9(4).\n01 GN PIC 9(4).\n01 W PIC X(5) VALUE 'empty'.\nPROCEDURE DIVISION.\n    {procedure}\n    STOP RUN.\nTELL.\n    \
         EVALUATE TRUE\n        WHEN S1 = '9' AND S2 = X'44' DISPLAY '9/068'\n        WHEN S1 = '9' AND S2 = X'41' DISPLAY '9/065'\n        WHEN OTHER DISPLAY S\n    END-EVALUATE.\n",
        select("F", f),
        select("G", g)
    )
}

/// After [`MADE`], F and G are open I-O.
fn opened(of: Of, f: &str, g: &str, procedure: &str) -> String {
    program(of, "", f, g, &format!("{MADE} OPEN I-O F OPEN I-O G {procedure}"))
}

/// The same with directives.
fn directed(of: Of, head: &str, f: &str, g: &str, procedure: &str) -> String {
    program(of, head, f, g, &format!("{MADE} OPEN I-O F OPEN I-O G {procedure}"))
}

/// A READ of a record which F has locked: 9/068, whether it would lock it or not, with the record in the area, and READ NEXT comes to the same
/// one again (BKFHFHSHAFS010, BKFHFHSHAFS012, HRLHLHPDFB03, HRCDRHCDIR2N). A file for INPUT finds the lock too (HRFLRHEXFH17). WITH IGNORE LOCK reads
/// it and goes on.
#[test]
fn read_of_a_locked_record_bkfhfhshafs010_hrlhlhpdfb03_hrcdrhcdir2n() {
    for of in BOTH {
        for (g, phrase) in [(MANUAL, ""), (MANUAL, "WITH NO LOCK"), (MANUAL, "WITH LOCK"), (MANUAL_MANY, "WITH KEPT LOCK"), (AUTOMATIC, ""), (AUTOMATIC, "WITH NO LOCK"), (AUTOMATIC_MANY, "")] {
            let after = format!("<F1> READ F ~F <G1> MOVE SPACES TO GT READ G {phrase} ~G MOVE SPACES TO GR READ G NEXT {phrase} ~G UNLOCK F READ G NEXT {phrase} ~G READ G NEXT {phrase} ~G");
            assert_eq!(shown(&opened(of, AUTOMATIC, g, &after)), "00 01one 9/068 01one 9/068 01one 00 01one 00 02two", "{of:?} {g} {phrase}");
        }
        let input = format!("{MADE} OPEN I-O F OPEN INPUT G <F2> READ F READ G NEXT ~G MOVE 2 TO GN READ G NEXT ~G READ G NEXT ~G CLOSE F READ G NEXT ~G");
        assert_eq!(shown(&program(of, "", AUTOMATIC, MANUAL, &input)), "00 01one 9/068 02two 9/068 02two 00 02two", "{of:?}");
        let ignoring = "<F1> READ F READ G NEXT WITH IGNORE LOCK ~G READ G NEXT WITH IGNORE LOCK ~G";
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, ignoring)), "00 01one 00 02two", "{of:?}");
        // The file which has the lock does what it likes.
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, "<F1> READ F READ F ~ MOVE 'new' TO FT REWRITE FR ~ <G1> READ G ~G")), "00 00 00 01new", "{of:?}");
    }
    let by_key = "<F1> READ F <G1> READ G WITH IGNORE LOCK ~G";
    assert_eq!(shown(&opened(Of::Indexed, AUTOMATIC, MANUAL, by_key)), "00 01one");
}

/// It is an error, neither AT END nor INVALID KEY, so that no phrase is performed (HRLHLHPDFB03): INTO moves nothing, a declarative is performed, and
/// without one and without FILE STATUS the run ends.
#[test]
fn what_9_068_is_hrlhlhpdfb03() {
    for of in BOTH {
        let phrases = "<F1> READ F <G1> READ G INTO W INVALID KEY DISPLAY 'INVALID' NOT INVALID KEY DISPLAY 'NOT INVALID' END-READ ~ DISPLAY W \
                       READ G NEXT INTO W AT END DISPLAY 'END' NOT AT END DISPLAY 'NOT END' END-READ ~ DISPLAY W DISPLAY GN";
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, phrases)), "9/068 empty 9/068 empty 0001", "{of:?}");
        let source = opened(of, AUTOMATIC, MANUAL, "<F1> READ F DISPLAY 'READ' <G1> READ G DISPLAY 'ON'");
        let declared = source.replace("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION.\nDECLARATIVES.\nDEC SECTION.\n    USE AFTER ERROR PROCEDURE ON G.\nDP.\n    DISPLAY 'D'.\nEND DECLARATIVES.\nM SECTION.\n");
        assert_eq!(shown(&declared), "READ D ON", "{of:?}");
        let at = source.find("SELECT G").unwrap();
        let bare = format!("{}{}", &source[..at], source[at..].replacen("FILE STATUS S", "", 1));
        let r = ran_by(&bare, &[]);
        let text = r.ended.unwrap();
        assert!(text.starts_with("reading G (") && text.ends_with(") failed with the status 9/068") && r.out == "READ", "{text}: {}", r.out);
    }
}

/// REWRITE and DELETE of a record which another file has locked have 9/068 and change nothing (HRLHLHPDFB07, HRLHLHPDF80B). WRITE of another record is
/// free, one which is there has 22 (HRLHLHPDFC0E), and START does not look at locks (HRLHLHPDFC05).
#[test]
fn other_statements_and_a_locked_record_hrlhlhpdfb07_hrlhlhpdf80b_hrlhlhpdfc0e_hrlhlhpdfc05() {
    for of in BOTH {
        let procedure = "<F1> READ F <G1> MOVE 'bad' TO GT REWRITE GR ~ DELETE G ~ WRITE GR ~ <G4> MOVE 'new' TO GT WRITE GR ~ <G1> START G ~ \
                         UNLOCK F <G1> READ G ~G REWRITE GR ~ DELETE G ~ <F4> READ F ~F <F1> READ F ~";
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, procedure)), "9/068 9/068 22 00 00 00 01one 00 00 00 04new 23", "{of:?}");
    }
}

/// Which READ locks, and what frees it: in a file with one lock the next operation but START (BKFHFHSHAFS008, HRLHLHPDF611), in one with several only
/// UNLOCK (HRLHLHPDFC0A), COMMIT (HRLHLHPDF808), ROLLBACK (HRLHLHPDFB06), CLOSE and DELETE of the record (BKFHFHSHAFS011, HRLHLHPDF80B).
#[test]
fn what_frees_a_lock_bkfhfhshafs008_bkfhfhshafs011_hrlhlhpdf611_hrlhlhpdf209() {
    const LOCKED: &str = "9/068";
    for of in BOTH {
        for (between, one, several) in [
            ("", LOCKED, LOCKED),
            ("<F1> START F", LOCKED, LOCKED),
            ("<F2> READ F", "00", LOCKED),
            ("READ F NEXT", "00", LOCKED),
            ("<F2> READ F WITH NO LOCK", "00", LOCKED),
            ("REWRITE FR", "00", LOCKED),
            ("<F4> WRITE FR", "00", LOCKED),
            ("<F2> DELETE F", "00", LOCKED),
            ("UNLOCK F", "00", "00"),
            ("UNLOCK F RECORDS", "00", "00"),
            ("COMMIT", "00", "00"),
            ("ROLLBACK", "00", "00"),
            ("CLOSE F", "00", "00"),
            ("DELETE F WRITE FR", "00", "00"),
        ] {
            for (f, phrase, expected) in [(AUTOMATIC, "", one), (MANUAL, "WITH LOCK", one), ("LOCK MODE IS MANUAL WITH LOCK ON RECORD", "WITH LOCK", one), (AUTOMATIC_MANY, "", several), (MANUAL_MANY, "WITH KEPT LOCK", several), (MANUAL_MANY, "WITH LOCK", several), ("LOCK MODE IS MANUAL WITH ROLLBACK", "WITH KEPT LOCK", several)] {
                let source = opened(of, f, MANUAL, &format!("<F1> READ F {phrase} {between} <G1> READ G ~G"));
                assert_eq!(shown(&source), format!("{expected} 01one"), "{of:?} {f} {phrase}: {between}");
            }
        }
        // These lock nothing (HRLHLHPDFB03).
        for (f, phrase) in [(AUTOMATIC, "WITH NO LOCK"), (AUTOMATIC_MANY, "WITH NO LOCK"), (MANUAL, ""), (MANUAL, "WITH NO LOCK"), (MANUAL_MANY, "")] {
            assert_eq!(shown(&opened(of, f, MANUAL, &format!("<F1> READ F {phrase} <G1> READ G ~"))), "00", "{of:?} {f} {phrase}");
        }
        let input = format!("{MADE} OPEN INPUT F OPEN I-O G <F1> READ F ~ <G1> READ G ~");
        assert_eq!(shown(&program(of, "", AUTOMATIC, AUTOMATIC, &input)), "00 00", "{of:?}");
        // DELETE frees only the record of its own in a file with several, and WITH WAIT locks as WITH LOCK does.
        let procedure = "<F1> READ F WITH WAIT <F2> READ F WITH WAIT DELETE F WRITE FR <G2> READ G ~ <G1> READ G ~";
        assert_eq!(shown(&opened(of, MANUAL_MANY, MANUAL, procedure)), "00 9/068", "{of:?}");
        // COMMIT frees the locks of all files.
        let two = "<F1> READ F <G2> READ G COMMIT <F2> READ F ~ <G1> READ G ~";
        assert_eq!(shown(&opened(of, AUTOMATIC, AUTOMATIC, two)), "00 00", "{of:?}");
    }
}

/// WRITELOCK, and FILESHARE with it, have WRITE and REWRITE lock the record, in a file which locks several (HRCDRHCDIR7C, HRCDRHCDIR36).
#[test]
fn writelock_hrcdrhcdir7c_hrcdrhcdir36() {
    for of in BOTH {
        for write in ["<F4> WRITE FR <G4>", "<F1> READ F WITH NO LOCK REWRITE FR <G1>"] {
            for (head, f, expected) in [
                ("", AUTOMATIC_MANY, "00"),
                ("$SET WRITELOCK", AUTOMATIC_MANY, "9/068"),
                ("$SET WRITELOCK", MANUAL_MANY, "9/068"),
                ("$SET FILESHARE", MANUAL_MANY, "9/068"),
                ("$SET AUTOLOCK", MANUAL_MANY, "00"),
                ("$SET WRITELOCK", AUTOMATIC, "00"),
                ("$SET FILESHARE", "", "00"),
                ("$SET FILESHARE NOFILESHARE", MANUAL_MANY, "00"),
            ] {
                assert_eq!(shown(&directed(of, head, f, MANUAL, &format!("{write} READ G ~"))), expected, "{of:?} {head} {f}: {write}");
            }
        }
    }
}

/// Without a clause AUTOLOCK, FILESHARE and RM are LOCK MODE IS AUTOMATIC with one lock (HRCDRHCDIR1F, HRCDRHCDIR36, HRCDRHCDIR5R).
#[test]
fn directives_which_lock_hrcdrhcdir1f_hrcdrhcdir36_hrcdrhcdir5r() {
    for of in BOTH {
        for head in ["$SET AUTOLOCK", "$SET FILESHARE", "$SET RM\"ANSI\" NORETRYLOCK"] {
            // With RM a file cannot have FILE STATUS up to level 18.
            let syntax = if head.contains("RM") { "MF:19" } else { "MF:2.3U2" };
            for (procedure, expected) in [
                ("<F1> READ F <G1> READ G ~ <G2> READ G ~", "9/068 00"),
                ("<F1> READ F WITH NO LOCK <G1> READ G ~", "00"),
                ("<F1> READ F <F2> READ F <G1> READ G ~ <G2> READ G ~", "00 9/068"),
            ] {
                let r = ran_as(&[directed(of, head, "", "", procedure)], syntax, &[]);
                assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, expected), "{of:?} {head}: {procedure}");
            }
        }
    }
}

/// NODETECTLOCK: a READ which locks nothing reads a locked record as any other; one which locks has 9/068 all the same (HRCDRHCDIR2N).
#[test]
fn nodetectlock_hrcdrhcdir2n() {
    for of in BOTH {
        for (head, g, phrase, expected) in [
            ("$SET NODETECTLOCK", MANUAL, "", "00 01one 00 02two"),
            ("$SET NODETECTLOCK", AUTOMATIC, "WITH NO LOCK", "00 01one 00 02two"),
            ("$SET NODETECTLOCK", MANUAL, "WITH LOCK", "9/068 01one 9/068 01one"),
            ("$SET NODETECTLOCK", AUTOMATIC, "", "9/068 01one 9/068 01one"),
            ("$SET NODETECTLOCK DETECTLOCK", MANUAL, "", "9/068 01one 9/068 01one"),
        ] {
            let source = directed(of, head, AUTOMATIC, g, &format!("<F1> READ F MOVE 1 TO GN READ G NEXT {phrase} ~G READ G NEXT {phrase} ~G"));
            assert_eq!(shown(&source), expected, "{of:?} {head} {g} {phrase}");
        }
    }
}

/// WITH WAIT waits until the record is free (HRLHLHPDFB03), and so does each READ with RETRYLOCK (HRCDRHCDIR5P), of the files which
/// `retrylock_by_version_hrcdrhcdir5p` has. The file which has the lock is in the same run, which could never free it: the READ is refused. A free record is
/// read.
#[test]
fn reads_which_would_wait_for_ever_hrlhlhpdfb03_hrcdrhcdir5p() {
    for of in BOTH {
        let r = ran_by(&opened(of, AUTOMATIC, MANUAL, "<F1> READ F <G2> READ G WITH WAIT ~G <G1> READ G WITH WAIT ~"), &[]);
        let text = r.ended.unwrap();
        assert!(text.starts_with("not supported: READ of a record of the file G WITH WAIT: another file of the same run unit has locked it"), "{text}");
        assert!(text.ends_with("so it would wait for ever (HRLHLHPDFB03)") && r.out == "00 02two", "{text}: {}", r.out);
        let read = "<F1> READ F <G2> READ G ~G <G1> READ G ~";
        for open in ["I-O", "INPUT"] {
            let source = program(of, "$SET RETRYLOCK", AUTOMATIC, MANUAL, &format!("{MADE} OPEN I-O F OPEN {open} G {read}"));
            let text = refusal(&source);
            assert!(text.starts_with("not supported: READ of a record of the file G: another file of the same run unit has locked it, and with RETRYLOCK"), "{text}");
            assert!(text.ends_with("(HRCDRHCDIR5P); with NORETRYLOCK its status is 9/068"), "{text}");
        }
        assert_eq!(shown(&directed(of, "$SET RETRYLOCK NORETRYLOCK", AUTOMATIC, MANUAL, read)), "00 02two 9/068", "{of:?}");
        // IGNORE LOCK does not look at the lock.
        assert_eq!(shown(&directed(of, "$SET RETRYLOCK", AUTOMATIC, MANUAL, "<F1> READ F READ G NEXT WITH IGNORE LOCK ~")), "00", "{of:?}");
    }
}

/// For which files RETRYLOCK is. From 2.3 Update 1 on it has no effect only if the file has FILE STATUS and declaratives and RM is set, all three (HRCDRHCDIR5P of
/// Enterprise Developer 2.3 Update 1 and later). Up to 2.3, and in Server Express, it is only for a file with FILE STATUS and "no declarative specifically for that
/// file" (HRCDRHCDIR5P of 2.1 to 2.3, cyadir of Server Express). A USE for a mode is not for that file. FILE STATUS with RM is refused up to level 18
/// (HRLHLHDRMF01U923), so all three are there only from level 19 on.
#[test]
fn retrylock_by_version_hrcdrhcdir5p() {
    let new = ["MF:2.3U1", "MF:2.3U2", "MF:19"];
    let old = ["MF:SX5.0", "MF:2.3"];
    // FILE STATUS of G, what a USE is for, and whether the READ waits in the new versions, there with RM, and in the old ones with and without RM.
    let cases = [
        (true, None, [true, true, true]),
        (true, Some("G"), [true, false, false]),
        (true, Some("I-O"), [true, true, true]),
        (true, Some("F"), [true, true, true]),
        (false, None, [true, true, false]),
        (false, Some("G"), [true, true, false]),
        (false, Some("I-O"), [true, true, false]),
    ];
    for (has_status, on, waits) in cases {
        for (head, is_rm) in [("$SET RETRYLOCK", false), ("$SET RM\"ANSI\"", true)] {
            let mut source = directed(Of::Indexed, head, AUTOMATIC, MANUAL, "<F1> READ F DISPLAY 'READ' <G1> READ G DISPLAY 'ON'");
            if !has_status && is_rm {
                // Of F too, as the versions up to level 18 refuse it with RM.
                source = source.replace("FILE STATUS S", "");
            } else if !has_status {
                let at = source.find("SELECT G").unwrap();
                source = format!("{}{}", &source[..at], source[at..].replacen("FILE STATUS S", "", 1));
            }
            if let Some(on) = on {
                source = source.replace("PROCEDURE DIVISION.\n", &format!("PROCEDURE DIVISION.\nDECLARATIVES.\nDEC SECTION.\n    USE AFTER ERROR PROCEDURE ON {on}.\nDP.\n    DISPLAY 'D'.\nEND DECLARATIVES.\nM SECTION.\n"));
            }
            let of_new = new.map(|v| (v, waits[usize::from(is_rm)]));
            for (syntax, waits) in of_new.into_iter().chain(old.map(|v| (v, waits[2]))) {
                // FILE STATUS with RM is refused there, which the test `rm` of micro_focus.rs checks.
                if is_rm && has_status && syntax != "MF:19" {
                    continue;
                }
                // For which files a USE for a mode is after CLOSE is a point of its own.
                let levels: &[&str] = if on == Some("I-O") { &["URR014=unguaranteed"] } else { &[] };
                let r = ran_as(&[source.clone()], syntax, levels);
                let what = format!("{syntax} {head} {has_status} {on:?}: {} {:?}", r.out, r.ended);
                let is_performed = matches!(on, Some("G" | "I-O"));
                match r.ended {
                    Some(text) if waits => assert!(text.contains("with RETRYLOCK, which RM sets too, the READ is repeated until it is free") && r.out == "READ", "{what}"),
                    // Without FILE STATUS and without a declarative the status ends the run.
                    Some(text) => assert!(!has_status && !is_performed && text.ends_with("failed with the status 9/068") && r.out == "READ", "{what}"),
                    None => assert!(!waits && r.out == if is_performed { "READ D ON" } else { "READ ON" }, "{what}"),
                }
            }
        }
    }
}

/// LOCKING with MS: AUTOMATIC, the default, locks one record at each READ, MANUAL several by WITH LOCK (HRLHLHDMSO01U913, HRLHLHDMSO01U915); LOCKING of the OPEN
/// counts before that of the SELECT (HRLHLHDMSO01U914). WAIT is documentary.
#[test]
fn locking_of_ms_hrlhlhdmso01u913_hrlhlhdmso01u914_hrlhlhdmso01u915() {
    let ms = "$SET MS\"2\"";
    for of in BOTH {
        for (f, procedure, expected) in [
            ("", "<F1> READ F <G1> READ G ~", "9/068"),
            ("LOCKING IS AUTOMATIC", "<F1> READ F <F2> READ F <G1> READ G ~ <G2> READ G WAIT ~", "00 9/068"),
            ("LOCKING IS MANUAL", "<F1> READ F <G1> READ G ~", "00"),
            ("LOCKING IS MANUAL", "<F1> READ F LOCK <F2> READ F LOCK WAIT <G1> READ G ~ <G2> READ G ~ UNLOCK F <G2> READ G ~", "9/068 9/068 00"),
        ] {
            assert_eq!(shown(&directed(of, ms, f, "", procedure)), expected, "{of:?} {f}: {procedure}");
        }
        for (locking, select, expected) in [("MANUAL", "AUTOMATIC", "00"), ("AUTOMATIC", "MANUAL", "9/068")] {
            let source = program(of, ms, &format!("LOCKING IS {select}"), "", &format!("{MADE} OPEN LOCKING IS {locking} I-O F OPEN I-O G <F1> READ F <G1> READ G ~"));
            assert_eq!(shown(&source), expected, "{of:?} {locking} {select}");
        }
    }
}

/// Each file finds at once what the other one changed (HRLHLHCPRO01U019), and after both are closed the file has all of it.
#[test]
fn changes_which_another_file_sees_hrlhlhcpro01u019() {
    for of in BOTH {
        let procedure = "<G2> READ G MOVE 'TWO' TO GT REWRITE GR <G4> MOVE 'new' TO GT WRITE GR <G1> DELETE G READ F NEXT ~F READ F NEXT ~F READ F NEXT ~F READ F NEXT ~ \
                         <F5> MOVE 'fiv' TO FT WRITE FR CLOSE F <G5> READ G ~G CLOSE G OPEN INPUT F READ F NEXT ~F READ F NEXT ~F READ F NEXT ~F READ F NEXT ~F READ F NEXT ~";
        assert_eq!(shown(&opened(of, MANUAL, MANUAL, procedure)), "00 02TWO 00 03six 00 04new 10 00 05fiv 00 02TWO 00 03six 00 04new 00 05fiv 10", "{of:?}");
    }
}

/// Another record length, or for an indexed file other keys, is a conflict of the fixed file attributes where one of the two can write: 39 (HRLHLHPDFA07,
/// HRLHLPDF613U907).
#[test]
fn other_attributes_hrlhlhpdfa07_hrlhlpdf613u907() {
    for of in BOTH {
        let source = program(of, "", AUTOMATIC, AUTOMATIC, &format!("{MADE} OPEN I-O F ~ OPEN I-O G ~ OPEN INPUT G ~ CLOSE F"));
        assert_eq!(shown(&source.replace("05 GT PIC X(3)", "05 GT PIC X(4)")), "00 39 39", "{of:?}");
        assert_eq!(shown(&source), "00 00 41", "{of:?}");
    }
    let other_key = program(Of::Indexed, "", AUTOMATIC, AUTOMATIC, &format!("{MADE} OPEN I-O F OPEN I-O G ~")).replace("05 GK PIC XX.\n 05 GT PIC X(3)", "05 GK PIC X(3).\n 05 GT PIC XX");
    assert_eq!(shown(&other_key), "39");
}

/// Two files which both can have the path open see the locks and the changes of each other only if they have their records together. Where they do not, the
/// OPEN is refused, and nothing is lost: here a relative file beside an indexed one.
#[test]
fn relative_beside_indexed_is_refused_hrlhlhpdfa07() {
    let source = program(Of::Indexed, "", AUTOMATIC, MANUAL, &format!("{MADE} OPEN I-O F ~ OPEN I-O G ~"))
        .replace("SELECT G ASSIGN TO '@/there' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY GK", "SELECT G ASSIGN TO '@/there' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY GN");
    let r = ran_by(&source, &[]);
    let text = r.ended.unwrap();
    assert!(text.starts_with("not supported: OPEN I-O of the file G (") && text.contains("has open I-O, and one of the two is relative and the other one indexed: "), "{text}");
    assert!(text.ends_with("with locks for each record, which are not done here") && r.out == "00", "{text}: {}", r.out);
}

/// `SHELL` in the source executes this command, which writes nothing, and waits for its end: by a file which is assigned to a process (BKFHFHNAMES014).
#[cfg(unix)]
fn with_shell(source: &str, command: &str) -> String {
    source
        .replace("DATA DIVISION.", &format!("    SELECT H ASSIGN TO \"<{command}; echo done\" ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION."))
        .replace("WORKING-STORAGE", "FD H.\n01 RH PIC X(5).\nWORKING-STORAGE")
        .replace("SHELL", "OPEN INPUT H READ H DISPLAY RH CLOSE H")
}

/// F and G have two names of one file, hard links (HRLHLHCPRO01U019: "regardless of the location of the file connector"). Their records are not together, so
/// that the second OPEN is refused unless both only read.
#[test]
fn two_hard_links_are_refused_hrlhlhcpro01u019_hrlhlhpdfa07() {
    for of in BOTH {
        let ran = |procedure: &str| {
            let dir = folder();
            let run = |procedure: &str| {
                let source = program(of, "", AUTOMATIC, AUTOMATIC, procedure).replace("SELECT G ASSIGN TO '@/there'", "SELECT G ASSIGN TO '@/hard'");
                ran_in(&dir, &[source], "MF:2.3U2", &[])
            };
            assert_eq!(run(MADE).ended, None);
            std::fs::hard_link(dir.join("there"), dir.join("hard")).unwrap();
            let r = run(procedure);
            let _ = std::fs::remove_dir_all(&dir);
            r
        };
        for (first, second) in [("I-O", "I-O"), ("I-O", "INPUT"), ("INPUT", "I-O")] {
            let r = ran(&format!("OPEN {first} F ~ OPEN {second} G ~"));
            let text = r.ended.unwrap_or_else(|| panic!("{of:?} {first} {second} ended well: {}", r.out));
            assert!(text.starts_with(&format!("not supported: OPEN {second} of the file G (")), "{text}");
            assert!(text.contains(&format!("which the file F of the same run unit has open {first}, by another name, a hard link")), "{text}");
            assert!(text.ends_with("with locks for each record, which are not done here") && r.out == "00", "{text}: {}", r.out);
        }
        let shown = |procedure: &str| {
            let r = ran(procedure);
            assert_eq!(r.ended, None, "{of:?} {procedure}: {}", r.out);
            r.out
        };
        assert_eq!(shown("OPEN INPUT F ~ OPEN INPUT G ~ READ F NEXT ~F READ G NEXT ~G"), "00 00 00 01one 00 01one", "{of:?}");
        // One after the other is no question.
        assert_eq!(shown("OPEN I-O F ~ CLOSE F OPEN INPUT G ~"), "00 00", "{of:?}");
    }
}

/// Something else changes the file on the disk while F has it open. An indexed file has the records then which F read before, and G would have those which are
/// there now: the second OPEN is refused unless both only read. A relative file has its records together with F all the same.
#[cfg(unix)]
#[test]
fn an_indexed_file_changed_meanwhile_is_refused_hrlhlhcpro01u019_hrlhlhpdfa07() {
    let source = |of, first: &str, second: &str, then: &str| {
        let source = program(of, "", AUTOMATIC, AUTOMATIC, &format!("{MADE} OPEN {first} F ~ SHELL OPEN {second} G ~ {then}"));
        // Its bytes stay, so that each can read it.
        with_shell(&source, "touch -t 200001010000 @/there")
    };
    let is_refused = |source: &str, start: &str, before: &str| {
        let r = ran_by(source, &[]);
        let text = r.ended.unwrap_or_else(|| panic!("ended well: {}\n{source}", r.out));
        assert!(text.starts_with(start) && text.contains("which the file F of the same run unit has open "), "{text}");
        assert!(text.contains(", and which something else changed on the disk after that, so that the two do not have the same records: "), "{text}");
        assert!(text.ends_with("with locks for each record, which are not done here") && r.out == before, "{text}: {}", r.out);
    };
    for (first, second) in [("I-O", "I-O"), ("I-O", "INPUT"), ("INPUT", "I-O")] {
        is_refused(&source(Of::Indexed, first, second, ""), &format!("not supported: OPEN {second} of the file G ("), "00 done");
        assert_eq!(shown(&source(Of::Relative, first, second, "")), "00 done 00", "{first} {second}");
    }
    assert_eq!(shown(&source(Of::Relative, "I-O", "I-O", "<F1> READ F <G1> READ G ~")), "00 done 00 9/068");
    assert_eq!(shown(&source(Of::Indexed, "INPUT", "INPUT", "READ G NEXT ~G")), "00 done 00 00 01one");
    // One which has the records together with G, but not with F, which was first.
    let third = source(Of::Indexed, "INPUT", "INPUT", "OPEN I-O J")
        .replacen("DATA DIVISION.", "    SELECT J ASSIGN TO '@/there' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY JK LOCK MODE IS MANUAL FILE STATUS S.\nDATA DIVISION.", 1)
        .replacen("WORKING-STORAGE", "FD J.\n01 JR.\n 05 JK PIC XX.\n 05 JT PIC X(3).\nWORKING-STORAGE", 1);
    is_refused(&third, "not supported: OPEN I-O of the file J (", "00 done 00");
}

/// The versions which have the files of one run unit see the locks of each other, as RUNITLOCKDETECT is ON (HRFLRHEXFH1W). It is OFF up to Server Express
/// 4.0 SP2, and of Net Express 4.0 to 5.1 no page tells it: there the OPEN is refused.
#[test]
fn versions_which_see_the_locks_hrflrhexfh1w() {
    let source = opened(Of::Indexed, AUTOMATIC, AUTOMATIC, "<F1> READ F <G1> READ G ~");
    for syntax in ["MF", "MF:SX5.0", "MF:2.1", "MF:2.3", "MF:2.3U2", "MF:3.0", "MF:12.0"] {
        let r = ran_as(&[source.clone()], syntax, &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "9/068"), "{syntax}");
    }
    for syntax in ["MF:NE3.0", "MF:NE4.0", "MF:NE5.1", "MF:SX2.0", "MF:SX4.0SP2", "MF:11", "MF:12"] {
        let r = ran_as(&[source.clone()], syntax, &[]);
        let text = r.ended.unwrap_or_else(|| panic!("{syntax} ended well: {}", r.out));
        assert!(text.starts_with("not supported: OPEN I-O of the file G (") && text.ends_with("with locks for each record, which are not done here"), "{syntax}: {text}");
    }
}

/// Two programs of a run unit (HRRTRHRTCF0S). A lock stays after the program which has it ended without CLOSE, and is gone with CANCEL. An EXTERNAL file has
/// its locks for both programs.
#[test]
fn two_programs_hrrtrhrtcf0s_hrlhlhpdf409() {
    for of in BOTH {
        let sub = |name: &str, procedure: &str| program(of, "", AUTOMATIC, AUTOMATIC, procedure).replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. {name}.")).replace("STOP RUN", "GOBACK");
        let main = program(of, "", AUTOMATIC, AUTOMATIC, &format!("{MADE} CALL 'U' OPEN I-O G <G1> READ G ~ <G2> READ G ~ CANCEL 'U' <G1> READ G ~"));
        let r = ran_as(&[main, sub("U", "OPEN I-O F <F1> READ F")], "MF:2.3U2", &[]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "9/068 00 00"), "{of:?}");
    }
    // Indexed, as the RELATIVE KEY of an EXTERNAL file has to be EXTERNAL too.
    let external = |source: String| source.replace("FD F.", "FD F IS EXTERNAL.");
    let main = external(program(Of::Indexed, "", AUTOMATIC, AUTOMATIC, &format!("{MADE} OPEN I-O F OPEN I-O G CALL 'U' <G1> READ G ~ UNLOCK F <G1> READ G ~")));
    let sub = external(program(Of::Indexed, "", AUTOMATIC, AUTOMATIC, "<F1> READ F")).replace("PROGRAM-ID. T.", "PROGRAM-ID. U.").replace("STOP RUN", "GOBACK");
    let r = ran_as(&[main, sub], "MF:2.3U2", &[]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "9/068 00"));
}

/// The programs which have an EXTERNAL file can differ in what locks its records, and no page tells which of them counts (HRLHLHPDF409, HRLHLHPDF209): refused
/// where another file has the path open too, at the OPEN, or at the CALL which brings the second program in.
#[test]
fn external_file_locked_in_two_ways_hrlhlhpdf409_hrlhlhpdf209() {
    let external = |source: String| source.replace("FD F.", "FD F IS EXTERNAL.");
    let two = |procedure: &str, other: &str| {
        let main = external(program(Of::Indexed, "", AUTOMATIC, AUTOMATIC, &format!("{MADE} {procedure}")));
        let sub = external(program(Of::Indexed, "", other, AUTOMATIC, "CONTINUE")).replace("PROGRAM-ID. T.", "PROGRAM-ID. U.").replace("STOP RUN", "GOBACK");
        ran_as(&[main, sub], "MF:2.3U2", &[])
    };
    for other in [MANUAL, AUTOMATIC_MANY] {
        for (procedure, start) in [
            ("CALL 'U' OPEN I-O F ~ OPEN I-O G ~", "not supported: OPEN I-O of the file G ("),
            ("CALL 'U' OPEN I-O G ~ OPEN I-O F ~", "not supported: OPEN I-O of the file F ("),
            ("OPEN I-O F ~ CALL 'U' OPEN I-O G ~", "not supported: OPEN I-O of the file G ("),
            ("OPEN I-O F OPEN I-O G ~ CALL 'U' ~", "not supported: the file F ("),
        ] {
            let r = two(procedure, other);
            let text = r.ended.unwrap_or_else(|| panic!("{procedure} ended well: {}", r.out));
            assert!(text.starts_with(start) && r.out == "00", "{procedure}: {text}: {}", r.out);
            assert!(text.contains("is not the same in the programs which have the EXTERNAL file F, and no page tells by which of them its records are locked (HRLHLHPDF409, HRLHLHPDF209)"), "{text}");
        }
        // Alone, or where all only read, it is no question.
        let r = two("CALL 'U' OPEN I-O F <F1> READ F ~ CLOSE F OPEN INPUT F OPEN INPUT G ~", other);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00 00"), "{other}");
    }
    let r = two("CALL 'U' OPEN I-O F OPEN I-O G <F1> READ F <G1> READ G ~", AUTOMATIC);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "9/068"));
}

/// SORT with USING over a file which another one has open I-O: no page tells what it does with a locked record, so the OPEN is refused as before
/// (docs/evidence/README.md#mf-record-locks).
#[test]
fn sort_using_with_locks_is_refused_hrlhlhpdfa07() {
    let source = opened(Of::Relative, AUTOMATIC, AUTOMATIC, "CLOSE G <F1> READ F DISPLAY 'READ' SORT WK ON ASCENDING KEY RW USING G GIVING H DISPLAY 'SORTED'");
    let source = source.replace("DATA DIVISION.", "    SELECT WK ASSIGN TO 'work'.\n    SELECT H ASSIGN TO '@/other'.\nDATA DIVISION.");
    let r = ran_by(&source.replace("WORKING-STORAGE", "SD WK.\n01 RW PIC X(5).\nFD H.\n01 RH PIC X(5).\nWORKING-STORAGE"), &[]);
    let text = r.ended.unwrap();
    assert!(text.starts_with("not supported: OPEN INPUT of the file G (") && text.ends_with("with locks for each record, which are not done here") && r.out == "READ", "{text}: {}", r.out);
}

/// The point `code`, which the program reaches after it has displayed `before`: refused by default and with `measured`, with this start of the text; with
/// `unguaranteed` the program ends well and displays `all`.
fn point(code: &str, source: &str, start: &str, before: &str, all: &str) {
    for (levels, asked) in [(None, "it with unguaranteed"), (Some("measured"), "measured was asked")] {
        let levels: Vec<String> = levels.iter().map(|l| format!("{code}={l}")).collect();
        let r = ran_by(source, &levels.iter().map(String::as_str).collect::<Vec<_>>());
        let text = r.ended.unwrap_or_else(|| panic!("{code} ended well: {}\n{source}", r.out));
        assert!(text.starts_with(start) && text.contains(&format!("({code} unspecified.files.")) && text.contains(asked), "{text}");
        assert_eq!(r.out, before, "{code}\n{source}");
    }
    let r = ran_by(source, &[&format!("{code}=unguaranteed")]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, all), "{code}\n{source}");
    assert!(r.noticed.iter().any(|n| n == code), "{code}: {:?}", r.noticed);
}

const UNKNOWN: &str = "as it is not known whether another file of the run unit still has it locked";

/// UFI033: a file open I-O which only SHARING lets others have, without LOCK MODE IS MANUAL or AUTOMATIC. What it locks is told by the clause alone (HRLHLHPDFB03,
/// HRLHLHPDF209), so the second OPEN is refused; `unguaranteed` has it lock nothing.
#[test]
fn shared_without_lock_mode_ufi033_hrlhlhpdfb03_hrlhlhpdf209() {
    for of in BOTH {
        let reads = "<F1> READ F ~ <G1> READ G ~";
        for (f, g, first, second) in [
            ("SHARING WITH READ ONLY", "SHARING WITH ALL OTHER", "I-O F", "INPUT G"),
            ("LOCK MODE IS EXCLUSIVE SHARING WITH READ ONLY", "SHARING WITH ALL OTHER", "I-O F", "INPUT G"),
            ("SHARING WITH ALL OTHER", "LOCK MODE IS MANUAL SHARING WITH ALL OTHER", "I-O F", "I-O G"),
        ] {
            let source = program(of, "", f, g, &format!("{MADE} OPEN {first} ~ OPEN {second} ~ {reads}"));
            let start = format!("not supported: OPEN {} of the file G (", second.strip_suffix(" G").unwrap());
            point("UFI033", &source, &start, "00", "00 00 00 00");
        }
        // The one which is open I-O has LOCK MODE.
        let source = program(of, "", "LOCK MODE IS AUTOMATIC SHARING WITH READ ONLY", "SHARING WITH ALL OTHER", &format!("{MADE} OPEN I-O F ~ OPEN INPUT G ~ {reads}"));
        assert_eq!(shown(&source), "00 00 00 9/068", "{of:?}");
    }
}

/// UFI034: whether READ WITH IGNORE LOCK locks the record in a file with AUTOMATIC, where each READ locks but one WITH NO LOCK (HRLHLHPDFB03). Asked when another
/// file comes to the record; with MANUAL it locks nothing.
#[test]
fn ignore_lock_with_automatic_ufi034_hrlhlhpdfb03() {
    for of in BOTH {
        let procedure = |g: &str| format!("READ F NEXT WITH IGNORE LOCK ~ <G2> READ G ~ <G1> {g} ~");
        for (g, start) in [("READ G", "READ"), ("REWRITE GR", "REWRITE"), ("DELETE G", "DELETE")] {
            point("UFI034", &opened(of, AUTOMATIC_MANY, MANUAL, &procedure(g)), &format!("not supported: {start} of a record of the file G, {UNKNOWN}"), "00 00", "00 00 00");
        }
        assert_eq!(shown(&opened(of, MANUAL, MANUAL, &procedure("READ G"))), "00 00 00", "{of:?}");
        // One which the file locked before for certain is not in doubt.
        let before = "<F1> READ F <F1> START F READ F NEXT WITH IGNORE LOCK <G1> READ G ~";
        assert_eq!(shown(&opened(of, AUTOMATIC_MANY, MANUAL, before)), "9/068", "{of:?}");
    }
}

/// UFI035: whether the lock of a file with one is still there after another operation which failed (BKFHFHSHAFS008, BKFHFHSHAFS011). With several it is.
#[test]
fn lock_after_a_failed_operation_ufi035_bkfhfhshafs008_bkfhfhshafs011() {
    for of in BOTH {
        for fails in ["<F5> READ F", "<F5> DELETE F", "<F2> WRITE FR", "<F5> REWRITE FR", "<G2> READ G WITH LOCK <F2> READ F"] {
            let procedure = |f: &str| opened(of, f, MANUAL, &format!("<F1> READ F WITH LOCK {fails} DISPLAY 'FAILED' <G1> READ G ~"));
            point("UFI035", &procedure(MANUAL), &format!("not supported: READ of a record of the file G, {UNKNOWN}"), "FAILED", "FAILED 00");
            assert_eq!(shown(&procedure(MANUAL_MANY)), "FAILED 9/068", "{of:?} {fails}");
        }
        // The file itself, and one which does not come to the record, have no question; START is no such operation (BKFHFHSHAFS008).
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, "<F1> READ F <F5> READ F ~ <F1> REWRITE FR ~ <G1> READ G ~")), "23 00 00", "{of:?}");
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, "<F1> READ F <F5> START F ~ <G1> READ G ~")), "23 9/068", "{of:?}");
    }
}

/// UFI036: UNLOCK frees "all record locks" of the run unit on the file (HRLHLHPDFC0A). Whether that is so for those of another SELECT of the same path no page tells.
#[test]
fn unlock_and_another_select_ufi036_hrlhlhpdfc0a() {
    for of in BOTH {
        let source = opened(of, AUTOMATIC, MANUAL, "<F1> READ F UNLOCK G ~ <G1> READ G ~");
        point("UFI036", &source, &format!("not supported: READ of a record of the file G, {UNKNOWN}"), "00", "00 00");
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, "<F1> READ F UNLOCK G <F1> READ F ~ <G1> READ G ~")), "00 9/068", "{of:?}");
        // READ WITH IGNORE LOCK may lock the record once more (UFI034), which does not tell whether the first lock is still there: each point is asked.
        let again = opened(of, AUTOMATIC_MANY, MANUAL, "<F1> READ F UNLOCK G <F1> START F READ F NEXT WITH IGNORE LOCK ~ <G1> READ G ~");
        for (accepted, asked) in [("UFI034=unguaranteed", "(UFI036 "), ("UFI036=unguaranteed", "(UFI034 ")] {
            let r = ran_by(&again, &[accepted]);
            let text = r.ended.unwrap_or_else(|| panic!("{of:?} {accepted} ended well: {}", r.out));
            assert!(text.contains(UNKNOWN) && text.contains(asked) && r.out == "00", "{of:?} {accepted}: {text}: {}", r.out);
        }
        let r = ran_by(&again, &["UFI034=unguaranteed", "UFI036=unguaranteed"]);
        assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "00 00"), "{of:?}");
    }
}

/// UFI037: whether the RELATIVE KEY has the number of the record after READ NEXT or PREVIOUS with 9/068. It gets that of "the record made available"
/// (HRLHLHPDFB03), and no page tells whether a locked one is. No question where it has that number already, and without a RELATIVE KEY.
#[test]
fn relative_key_after_a_locked_record_ufi037_hrlhlhpdfb03_bkfhfhshafs010() {
    let start = "not supported: READ NEXT or PREVIOUS of the file G, whose next record another file of the run unit has locked, as its RELATIVE KEY has another number";
    for (procedure, before, all) in [
        ("MOVE 77 TO GN READ G NEXT ~ DISPLAY GNX", "", "9/068 0077"),
        ("<G2> READ G ~ MOVE 77 TO GN READ G PREVIOUS ~ DISPLAY GNX", "00", "00 9/068 0077"),
        ("<G2> READ G ~ MOVE ALL '*' TO GNX READ G PREVIOUS ~ DISPLAY GNX", "00", "00 9/068 ****"),
        // What the item has need not be a number.
        ("MOVE ALL '*' TO GNX READ G NEXT ~ DISPLAY GNX", "", "9/068 ****"),
    ] {
        let source = opened(Of::Relative, AUTOMATIC, MANUAL, &format!("<F1> READ F {procedure}"));
        point("UFI037", &source.replace("01 GN PIC 9(4).\n", "01 GN PIC 9(4).\n01 GNX REDEFINES GN PIC X(4).\n"), start, before, all);
    }
    let same = "<F1> READ F MOVE 1 TO GN READ G NEXT ~G DISPLAY GN";
    assert_eq!(shown(&opened(Of::Relative, AUTOMATIC, MANUAL, same)), "9/068 01one 0001");
    let without = opened(Of::Relative, AUTOMATIC, MANUAL, "<F1> READ F READ G NEXT ~G").replace("SELECT G ASSIGN TO '@/there' ORGANIZATION RELATIVE ACCESS DYNAMIC RELATIVE KEY GN", "SELECT G ASSIGN TO '@/there' ORGANIZATION RELATIVE");
    assert_eq!(shown(&without), "9/068 01one");
    // An indexed file has none.
    assert_eq!(shown(&opened(Of::Indexed, AUTOMATIC, MANUAL, "<F1> READ F MOVE 77 TO GN READ G NEXT ~G DISPLAY GN")), "9/068 01one 0077");
}

/// READ PREVIOUS with locks (HRLHLHPDFB03): it locks as READ NEXT does, has 9/068 for a record which another file has locked, and comes to the same one again.
#[test]
fn read_previous_with_locks_hrlhlhpdfb03_bkfhfhshafs012() {
    for of in BOTH {
        let locked = "<F1> READ F <G2> READ G ~ MOVE 1 TO GN READ G PREVIOUS ~G READ G PREVIOUS ~G UNLOCK F READ G PREVIOUS ~G READ G PREVIOUS ~";
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, locked)), "00 9/068 01one 9/068 01one 00 01one 10", "{of:?}");
        // READ NEXT comes to the locked record too.
        let turned = "<F1> READ F <G2> READ G ~ MOVE 1 TO GN READ G PREVIOUS ~G UNLOCK F READ G NEXT ~G READ G NEXT ~G";
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, turned)), "00 9/068 01one 00 01one 00 02two", "{of:?}");
        assert_eq!(shown(&opened(of, AUTOMATIC, MANUAL, "<F1> READ F <G2> READ G ~ READ G PREVIOUS WITH IGNORE LOCK ~G")), "00 00 01one", "{of:?}");
        for (f, phrase, expected) in [
            (AUTOMATIC, "", "00 9/068 00"),
            (AUTOMATIC, "WITH NO LOCK", "00 00 00"),
            (MANUAL, "", "00 00 00"),
            (MANUAL, "WITH LOCK", "00 9/068 00"),
            (MANUAL_MANY, "WITH KEPT LOCK", "00 9/068 00"),
        ] {
            let locks = format!("<F2> READ F READ F PREVIOUS {phrase} ~ <G1> READ G ~ <G2> READ G ~");
            assert_eq!(shown(&opened(of, f, MANUAL, &locks)), expected, "{of:?} {f} {phrase}");
        }
    }
}

/// A program with the file F alone, whose records of a key of 2 characters and one more are 01c, 02b, 04b and 07a; the last character is an alternate key of an
/// indexed file. In `procedure` `<4>` names the record 4, `KEY-OF-F` is its key, and `[-]` and `[+]` read the record before and the next one, and display it, or
/// END, and the status.
fn back(of: Of, access: &str, procedure: &str) -> String {
    let (kind, key) = match of {
        Of::Relative => ("RELATIVE", "RELATIVE KEY FN"),
        Of::Indexed => ("INDEXED", "RECORD KEY FK ALTERNATE RECORD KEY FT WITH DUPLICATES"),
    };
    let mut procedure = procedure.replace("KEY-OF-F", if matches!(of, Of::Relative) { "FN" } else { "FK" });
    for (step, way) in [("[-]", "PREVIOUS"), ("[+]", "NEXT")] {
        procedure = procedure.replace(step, &format!("READ F {way} AT END DISPLAY 'END' NOT AT END DISPLAY FR END-READ DISPLAY S"));
    }
    for n in 1..=9 {
        procedure = procedure.replace(&format!("<{n}>"), &format!("MOVE '0{n}' TO FK MOVE {n} TO FN"));
    }
    let made: String = [(1, "c"), (2, "b"), (4, "b"), (7, "a")].iter().map(|(n, t)| format!("MOVE {n} TO MN MOVE '0{n}{t}' TO MR WRITE MR ")).collect();
    let made_key = key.replace("FN", "MN").replace("FK", "MK").replace("FT", "MT");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT M ASSIGN TO '@/back' ORGANIZATION {kind} ACCESS DYNAMIC {made_key}.\n\
         SELECT F ASSIGN TO '@/back' ORGANIZATION {kind} ACCESS {access} {key} FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
         FD M.\n01 MR.\n 05 MK PIC XX.\n 05 MT PIC X.\nFD F.\n01 FR.\n 05 FK PIC XX.\n 05 FT PIC X.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 FN PIC 9(4).\n01 MN PIC 9(4).\n\
         PROCEDURE DIVISION.\n    OPEN OUTPUT M {made}CLOSE M\n    {procedure}\n    CLOSE F\n    STOP RUN.\n"
    )
}

/// Where READ PREVIOUS begins (HRLHLHPDFB03). After OPEN there is the end; after START the record found, or the one before if it is gone; after a READ the one
/// before, also if that one is gone or was read by READ NEXT. A record found by none has status 46 (HRLHLPDF613U908).
#[test]
fn read_previous_hrlhlhpdfb03_hrlhlpdf613u908() {
    for of in BOTH {
        for (procedure, expected) in [
            ("OPEN INPUT F [-]", "END 10"),
            ("OPEN I-O F <4> START F [-] [-] [-]", "04b 00 02b 00 01c 00"),
            ("OPEN I-O F <4> START F KEY < KEY-OF-F [-]", "02b 00"),
            ("OPEN I-O F <3> START F KEY > KEY-OF-F [-]", "04b 00"),
            ("OPEN I-O F <4> START F <4> DELETE F [-]", "02b 00"),
            ("OPEN I-O F <2> READ F [-]", "01c 00"),
            ("OPEN I-O F <2> READ F [+] [-] [-] [+]", "04b 00 02b 00 01c 00 02b 00"),
            ("OPEN I-O F <4> READ F DELETE F [-] [+]", "02b 00 07a 00"),
            // Nothing was found before.
            ("OPEN I-O F <3> READ F DISPLAY S [-]", "23 46"),
            ("OPEN I-O F <9> START F DISPLAY S [-]", "23 46"),
        ] {
            assert_eq!(shown(&back(of, "DYNAMIC", procedure)), expected, "{of:?} {procedure}");
        }
        // In sequential access too, where the record read is the one which REWRITE is for.
        let sequential = "OPEN I-O F [+] [+] [-] MOVE 'z' TO FT REWRITE FR DISPLAY S [+] [-]";
        assert_eq!(shown(&back(of, "SEQUENTIAL", sequential)), "01c 00 02b 00 01c 00 00 02b 00 01z 00", "{of:?}");
    }
    // The RELATIVE KEY gets the number of the record. What it had is not looked at.
    let number = "OPEN I-O F <7> READ F MOVE ALL '*' TO FNX [-] DISPLAY FN";
    let source = back(Of::Relative, "DYNAMIC", number).replace("01 FN PIC 9(4).\n", "01 FN PIC 9(4).\n01 FNX REDEFINES FN PIC X(4).\n");
    assert_eq!(shown(&source), "04b 00 0004");
}

/// The two ends of the file (HRLHLHPDFB03): where there is no record before, AT END is performed, and only READ NEXT may follow (UFI038). After the end, and after a
/// READ with 46, neither may follow, only START, a READ by the key, or CLOSE and OPEN: 46 (HRLHLPDF613U908).
#[test]
fn read_previous_at_both_ends_hrlhlhpdfb03_hrlhlpdf613u908() {
    for of in BOTH {
        for (procedure, expected) in [
            ("OPEN INPUT F [-] [-] [+] [-]", "END 10 46 46 46"),
            ("OPEN INPUT F <1> READ F [-] [-] [+]", "END 10 46 46"),
            ("OPEN INPUT F <7> READ F [+] [+] [-]", "END 10 46 46"),
            ("OPEN INPUT F [-] <1> START F [+] [+]", "END 10 01c 00 02b 00"),
            ("OPEN INPUT F [-] <2> READ F [+]", "END 10 04b 00"),
            ("OPEN INPUT F <7> READ F [+] [-] [+] <7> START F [-] <4> READ F [-]", "END 10 46 46 07a 00 02b 00"),
            ("OPEN INPUT F <7> READ F [+] CLOSE F OPEN INPUT F [-]", "END 10 END 10"),
            // Without a record there is no next one, whatever the position.
            ("OPEN OUTPUT F CLOSE F OPEN INPUT F [-] [+] [+]", "END 10 END 10 46"),
        ] {
            assert_eq!(shown(&back(of, "DYNAMIC", procedure)), expected, "{of:?} {procedure}");
        }
        let missing = back(of, "DYNAMIC", "OPEN INPUT F DISPLAY S [-] [+] [+]").replace("SELECT F ASSIGN TO '@/back'", "SELECT OPTIONAL F ASSIGN TO '@/none'");
        assert_eq!(shown(&missing), "05 END 10 END 10 46", "{of:?}");
        // Without AT END and FILE STATUS the end is an error.
        let bare = back(of, "DYNAMIC", "OPEN INPUT F READ F PREVIOUS").replace("FILE STATUS S.", ".");
        let text = refusal(&bare);
        assert!(text.starts_with("reading F (") && text.ends_with(") failed with the status 10"), "{text}");
    }
}

/// UFI038: the page has READ NEXT follow the AT END of a READ PREVIOUS, and does not tell which record it reads (HRLHLHPDFB03). It is refused at that READ NEXT;
/// `unguaranteed` reads the first record, by the key of the last START or READ.
#[test]
fn read_next_after_read_previous_at_the_start_ufi038_hrlhlhpdfb03() {
    let start = "not supported: READ NEXT of the file F after READ PREVIOUS found no record before the first one";
    for of in BOTH {
        for (procedure, all) in [
            ("OPEN INPUT F [-] [+] [+]", "END 10 01c 00 02b 00"),
            ("OPEN I-O F <1> READ F [-] [+] [-] [+]", "END 10 01c 00 END 10 01c 00"),
        ] {
            point("UFI038", &back(of, "DYNAMIC", procedure), start, "END 10", all);
        }
        point("UFI038", &back(of, "SEQUENTIAL", "OPEN INPUT F [-] [+]"), start, "END 10", "END 10 01c 00");
    }
    let by_alternate = "OPEN I-O F MOVE 'b' TO FT START F KEY = FT [-] [-] [-] [+] [+]";
    point("UFI038", &back(Of::Indexed, "DYNAMIC", by_alternate), start, "02b 02 07a 00 END 10", "02b 02 07a 00 END 10 07a 00 02b 02");
}

/// An EXTERNAL file which one program reads backwards and another one forwards: UFI038 there too (HRLHLHPDFB03).
#[test]
fn read_previous_of_an_external_file_ufi038_hrlhlhpdfb03() {
    let external = |source: &str| source.replace("FD F.", "FD F IS EXTERNAL.");
    let first = external(&back(Of::Indexed, "DYNAMIC", "OPEN INPUT F CALL 'U' [+]"));
    let second = external(&back(Of::Indexed, "DYNAMIC", "[-]")).replace("PROGRAM-ID. T.", "PROGRAM-ID. U.").replace("    CLOSE F\n", "").replace("STOP RUN", "GOBACK");
    let made = second.find("    OPEN OUTPUT M").unwrap();
    let second = format!("{}{}", &second[..made], &second[made + second[made..].find('\n').unwrap() + 1..]);
    let start = "not supported: READ NEXT of the file F after READ PREVIOUS found no record before the first one";
    let sources = [first, second];
    let r = ran_as(&sources, "MF:2.3U2", &[]);
    let text = r.ended.unwrap_or_else(|| panic!("ended well: {}", r.out));
    assert!(text.starts_with(start) && text.contains("(UFI038 ") && r.out == "END 10", "{text}: {}", r.out);
    let r = ran_as(&sources, "MF:2.3U2", &["UFI038=unguaranteed"]);
    assert_eq!((r.ended.as_deref(), r.out.as_str()), (None, "END 10 01c 00"));
}

/// The part "Reading a file backwards" of docs/using/input/README.md: its example comes to the first record without the point UFI038, and the texts of the three
/// languages name the message and the option (HRLHLHPDFB03, HRLHLHPDFC05).
#[test]
fn the_example_of_reading_backwards_ufi038_hrlhlhpdfb03_hrlhlhpdfc05() {
    let mut examples = Vec::new();
    for folder in ["", "zh/", "ja/"] {
        let path = format!("{}/../../docs/{folder}using/input/README.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")).replace("\r\n", "\n");
        for told in ["`not supported: READ NEXT of the file CUSTOMERS after READ PREVIOUS found no record before the first one`", "`--unspecified UFI038=unguaranteed`"] {
            assert!(guide.contains(told), "{path}: {told}");
        }
        let block = guide.split("```cobol\n").find(|b| b.contains("READ CUSTOMERS PREVIOUS")).unwrap_or_else(|| panic!("{path}"));
        examples.push(block.split("```").next().unwrap().to_string());
    }
    assert!(examples.iter().all(|e| *e == examples[0]), "{examples:?}");
    let program = |procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT CUSTOMERS ASSIGN TO '@/customers.dat' ORGANIZATION INDEXED \
             ACCESS DYNAMIC RECORD KEY CUSTOMER-ID FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD CUSTOMERS.\n01 CUSTOMER-RECORD.\n 05 CUSTOMER-ID PIC XX.\nWORKING-STORAGE SECTION.\n\
             01 S PIC XX.\nPROCEDURE DIVISION.\nOPEN OUTPUT CUSTOMERS MOVE '01' TO CUSTOMER-ID WRITE CUSTOMER-RECORD MOVE '02' TO CUSTOMER-ID WRITE CUSTOMER-RECORD CLOSE CUSTOMERS\n\
             OPEN INPUT CUSTOMERS MOVE '01' TO CUSTOMER-ID READ CUSTOMERS\n{procedure}\nDISPLAY CUSTOMER-ID ' ' S CLOSE CUSTOMERS STOP RUN.\n"
        )
    };
    assert_eq!(shown(&program(&examples[0])), "01 00");
    let text = refusal(&program("READ CUSTOMERS PREVIOUS READ CUSTOMERS NEXT"));
    assert!(text.starts_with("not supported: READ NEXT of the file CUSTOMERS after READ PREVIOUS found no record before the first one"), "{text}");
}

/// READ PREVIOUS by an alternate key with duplicates, in the reverse of their order (HRLHLHPDFB03). The key of the last START or READ counts, also after the start
/// of the file. START with LESS THAN OR EQUAL finds the last of the duplicates (HRLHLHPDFC05). 02 is there if the next record by that key has the same value, for
/// READ PREVIOUS too (HRLHLPDF613U904). READ NEXT after the start of the file is in the test of UFI038.
#[test]
fn read_previous_with_duplicates_hrlhlhpdfb03_hrlhlhpdfc05_hrlhlpdf613u904() {
    for (procedure, expected) in [
        ("MOVE 'b' TO FT START F KEY = FT [-] [-] [-]", "02b 02 07a 00 END 10"),
        ("MOVE 'c' TO FT READ F KEY FT [-] [-] [-] [+]", "04b 00 02b 02 07a 00 02b 02"),
        ("MOVE 'b' TO FT START F KEY <= FT [-] [-]", "04b 00 02b 02"),
        // The alternate key of the record is another one now: the one before the place where it was.
        ("MOVE 'b' TO FT START F KEY = FT MOVE '02x' TO FR REWRITE FR [-]", "07a 00"),
    ] {
        assert_eq!(shown(&back(Of::Indexed, "DYNAMIC", &format!("OPEN I-O F {procedure}"))), expected, "{procedure}");
    }
}

/// The part "A file which one run opens twice" of docs/using/input/README.md: its example runs beside a file with LOCK MODE IS AUTOMATIC (HRLHLHPDF209), once
/// while that one has the record locked (9/068, BKFHFHSHAFS012) and once after it. The three languages have the same example, and the texts with which a run
/// ends there are those which it ends with here.
#[test]
fn the_example_of_the_guide_hrlhlhpdf209_bkfhfhshafs012() {
    let guide = |folder: &str| {
        let path = format!("{}/../../docs/{folder}using/input/README.md", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")).replace("\r\n", "\n")
    };
    let example = |text: &str| {
        let block = text.split("```cobol\n").find(|b| b.contains("\"customers.dat\"")).unwrap().split("```").next().unwrap();
        // Between the parts are lines of comment, which are translated.
        let mut parts = vec![String::new()];
        for line in block.lines() {
            match line.trim_start().starts_with("*>") {
                true => parts.push(String::new()),
                false => *parts.last_mut().unwrap() += &format!("{}\n", line.trim()),
            }
        }
        parts
    };
    let parts = example(&guide(""));
    let [select, status, procedure] = parts.as_slice() else { panic!("{parts:?}") };
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{}\
         SELECT OTHER ASSIGN TO '@/customers.dat' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY OTHER-ID LOCK MODE IS AUTOMATIC FILE STATUS IS OTHER-STATUS.\n\
         DATA DIVISION.\nFILE SECTION.\nFD CUSTOMERS.\n01 CUSTOMER-RECORD.\n 05 CUSTOMER-ID PIC XX.\n 05 CUSTOMER-STATE PIC X(4).\nFD OTHER.\n01 OTHER-RECORD.\n \
         05 OTHER-ID PIC XX.\n 05 OTHER-STATE PIC X(4).\nWORKING-STORAGE SECTION.\n{status}01 OTHER-STATUS PIC X(2).\nPROCEDURE DIVISION.\n\
         OPEN OUTPUT OTHER MOVE '01open' TO OTHER-RECORD WRITE OTHER-RECORD MOVE '02open' TO OTHER-RECORD WRITE OTHER-RECORD CLOSE OTHER\n\
         OPEN I-O OTHER OPEN I-O CUSTOMERS DISPLAY CUSTOMER-STATUS\nMOVE '01' TO OTHER-ID READ OTHER\nMOVE '01' TO CUSTOMER-ID PERFORM EXAMPLE\n\
         MOVE '02' TO OTHER-ID READ OTHER\nMOVE '01' TO CUSTOMER-ID PERFORM EXAMPLE DISPLAY CUSTOMER-STATUS\nMOVE '01' TO OTHER-ID READ OTHER DISPLAY OTHER-STATUS ' ' OTHER-STATE\n\
         STOP RUN.\nEXAMPLE.\n{procedure}.\n",
        select.replace("\"customers.dat\"", "'@/customers.dat'")
    );
    assert_eq!(shown(&source), "00 the customer is in use 00 00 paid");

    let ended = [
        refusal(&opened(Of::Indexed, AUTOMATIC, MANUAL, "<F1> READ F <G1> READ G WITH WAIT")),
        refusal(&directed(Of::Indexed, "$SET RETRYLOCK", AUTOMATIC, MANUAL, "<F1> READ F <G1> READ G")),
        refusal(&opened(Of::Indexed, AUTOMATIC, MANUAL, "<F1> READ F UNLOCK G <G1> READ G")),
        refusal(&program(Of::Indexed, "", "SHARING WITH READ ONLY", "SHARING WITH ALL OTHER", &format!("{MADE} OPEN I-O F OPEN INPUT G"))),
        refusal(&opened(Of::Relative, AUTOMATIC, MANUAL, "<F1> READ F MOVE 77 TO GN READ G NEXT")),
        ran_as(&[opened(Of::Indexed, AUTOMATIC, AUTOMATIC, "")], "MF:NE3.0", &[]).ended.unwrap(),
    ];
    for folder in ["", "zh/", "ja/"] {
        let text = guide(folder);
        assert_eq!(example(&text), parts, "{folder}");
        for (told, ended) in [
            "so it would wait for ever",
            "with NORETRYLOCK its status is 9/068",
            "as it is not known whether another file of the run unit still has it locked",
            "UFI033",
            "as its RELATIVE KEY has another number",
            "with locks for each record, which are not done here",
        ].into_iter().zip(&ended) {
            assert!(text.contains(&format!("| `{told}` |")) && ended.contains(told), "{folder} {told}: {ended}");
        }
    }
}

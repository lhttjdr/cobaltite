//! Files of Micro Focus whose name starts a process on UNIX (T0640): `>` and a command (BKFHFHNAMES013 of Visual COBOL 2.3
//! Update 2 and Enterprise Developer 11.0), `<` and a command (BKFHFHNAMES014), `|` and a command (BKFHFHNAMES015), as a
//! literal, in an item, or by an environment variable (HHFLCHNAME07, HHFLCHNAME08), for LINE SEQUENTIAL and RECORD
//! SEQUENTIAL files (BKFHFHNAMES012). A write to a process which has ended has the status 9/042 (HRERRHRERR18). What no page
//! tells are the points UFI019 to UFI022. The commands are those of the shell, so the tests need a UNIX system.
#![cfg(unix)]

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

/// A run in a folder of its own, for which `@` stands in the source.
struct Ran {
    out: String,
    /// The text with which it ended, if it did not end well.
    ended: Option<String>,
    /// The points which it reached and accepted.
    noticed: Vec<String>,
    dir: std::path::PathBuf,
}

impl Ran {
    /// What the file `name` of the folder has, if it is there.
    fn file(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.dir.join(name)).ok()
    }

    /// It ended well and displayed this.
    #[track_caller]
    fn shows(self, expected: &str) -> Ran {
        assert_eq!((self.ended.as_deref(), self.out.as_str()), (None, expected));
        self
    }

    /// It ended with a text which has all of `expected`.
    #[track_caller]
    fn refused(self, expected: &[&str]) -> Ran {
        let text = self.ended.as_deref().unwrap_or_else(|| panic!("ended well: {}", self.out));
        assert!(expected.iter().all(|e| text.contains(e)), "{expected:?}: {text}");
        self
    }
}

impl Drop for Ran {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn ran_in(source: &str, syntax: &str, platform: Option<Platform>, levels: &[&str]) -> Ran {
    ran_by(source, Dialect::MicroFocus, Some(syntax), platform, levels)
}

fn ran_by(source: &str, dialect: Dialect, syntax: Option<&str>, platform: Option<Platform>, levels: &[&str]) -> Ran {
    // Before any run, as the runs read the environment: the file IBMPIPE of IBM.
    static ENVIRONMENT: std::sync::Once = std::sync::Once::new();
    ENVIRONMENT.call_once(|| {
        std::env::set_var("DD_IBMPIPE", format!(">touch {}", started_by_ibm().display()));
    });
    static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-pipes-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = source.replace('@', &dir.display().to_string());
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(dialect)).clone();
    rules.platform = platform;
    if let Some(syntax) = syntax {
        rules.syntax = Some(syntax.to_string());
    }
    levels.iter().for_each(|level| rules.unspecified.take(level).unwrap());
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(dialect) });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap();
    let mut out = Vec::new();
    let ended = match run(&programs, &mut out, &mut Vec::new()) {
        Ok(_) => None,
        Err(Failure::Program { text, .. }) => Some(text),
        Err(other) => Some(other.to_string()),
    };
    let noticed = cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect();
    Ran { out: String::from_utf8(out).unwrap(), ended, noticed, dir }
}

/// The file which the command of DD_IBMPIPE would make.
fn started_by_ibm() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cobaltite-ibm-pipe-{}", std::process::id()))
}

fn ran(source: &str, levels: &[&str]) -> Ran {
    ran_in(source, "MF", Some(Platform::Unix), levels)
}

/// A program with the file F, assigned `to` and with these `clauses`, whose record R has 5 bytes, and with its FILE STATUS S.
fn program(to: &str, clauses: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    \
         SELECT F ASSIGN TO {to} {clauses} FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(5).\n\
         WORKING-STORAGE SECTION.\n01 S.\n 02 S1 PIC X.\n 02 S2 PIC X.\n01 N PIC 9(6) VALUE 0.\n01 I PIC X(200) VALUE '\">cat > @/item.txt\"'.\n\
         PROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n"
    )
}

const LINES: &str = "ORGANIZATION LINE SEQUENTIAL";

/// Sets an environment variable; `value` has no quotation mark.
fn sets(variable: &str, value: &str) -> String {
    format!("DISPLAY '{variable}' UPON ENVIRONMENT-NAME DISPLAY \"{value}\" UPON ENVIRONMENT-VALUE\n")
}

const WRITES: &str = "OPEN OUTPUT F DISPLAY S MOVE 'AB' TO R WRITE R DISPLAY S MOVE 'CD' TO R WRITE R DISPLAY S CLOSE F DISPLAY S";

/// BKFHFHNAMES013: a name of `>` and a command, opened for output: what is written is the standard input of the command. CLOSE
/// waits for its end, so that the file which it makes is there. The name is a literal, an item (in quotes, as it has spaces:
/// HRRTRHRTCF11), or the value of a variable, which maps a literal or ASSIGN TO EXTERNAL (HHFLCHNAME08: `evar`).
#[test]
fn an_output_pipe_gets_the_records_bkfhfhnames013_hhflchname08() {
    for (to, clauses, set, file, expected) in [
        ("\">cat > @/a.txt\"", LINES, String::new(), "a.txt", "AB\nCD\n"),
        ("\">cat > @/a.txt\"", "", String::new(), "a.txt", "AB   CD   "),
        ("I", LINES, String::new(), "item.txt", "AB\nCD\n"),
        ("\"OUT\"", LINES, sets("dd_OUT", ">cat > @/dd.txt"), "dd.txt", "AB\nCD\n"),
        ("EXTERNAL EVAR", LINES, sets("EVAR", ">cat > @/evar.txt"), "evar.txt", "AB\nCD\n"),
    ] {
        let r = ran(&program(to, clauses, &format!("{set}{WRITES}")), &[]).shows("00\n00\n00\n00\n");
        assert_eq!(r.file(file).as_deref(), Some(expected), "{to} {clauses}");
    }
}

/// The same in the versions whose fhname has "Setting Up Pipes", from Net Express 3.0 and Server Express 2.0 to 11.0, and
/// in 12.0.
#[test]
fn pipes_by_version_fhname_bkfhfhnames012() {
    for syntax in ["MF:NE-3.0", "MF:NE-4.0", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-11", "MF:LEVEL-12", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:VC-8.0", "MF:VC-11.0", "MF:VC-12.0"] {
        for (to, set) in [("\">cat > @/a.txt\"", String::new()), ("\"OUT\"", sets("dd_OUT", ">cat > @/a.txt"))] {
            let r = ran_in(&program(to, LINES, &format!("{set}{WRITES}")), syntax, Some(Platform::Unix), &[]).shows("00\n00\n00\n00\n");
            assert_eq!(r.file("a.txt").as_deref(), Some("AB\nCD\n"), "{syntax} {to}");
        }
    }
}

/// The end of a run and CANCEL close the pipe with an implicit CLOSE (HRLHLHPDFC06, HRLHLHPDF805): the command gets the end of its
/// input and is waited for, and one which failed is refused as at CLOSE (UFI020), or accepted by its level.
#[test]
fn a_pipe_left_open_is_closed_at_the_end_ufi020_bkfhfhnames013_hrlhlhpdfc06_hrlhlhpdf805() {
    let refusal = ["not supported: closing the file F, whose command cat", "exit code 3", "(UFI020 "];
    let accepts = ["UFI020=unguaranteed"];
    let left = |command: &str| program(command, LINES, "OPEN OUTPUT F MOVE 'AB' TO R WRITE R DISPLAY S");
    let fails = left("\">cat > @/a.txt; exit 3\"");
    let all = [ran(&fails, &[]).refused(&refusal), ran(&fails, &accepts).shows("00\n"), ran(&left("\">cat > @/a.txt\""), &[]).shows("00\n")];
    assert_eq!(all.each_ref().map(|r| r.file("a.txt")), [(); 3].map(|()| Some("AB\n".to_string())));
    assert_eq!(all.each_ref().map(|r| r.noticed.len()), [0, 1, 0]);
    // CANCEL waits for the command: the file is whole after it.
    let called = |command: &str| program(command, LINES, "OPEN OUTPUT F MOVE 'AB' TO R WRITE R EXIT PROGRAM").replace("PROGRAM-ID. T.", "PROGRAM-ID. SUB.").replace("    STOP RUN.\n", "    .\nEND PROGRAM SUB.\n");
    let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT G ASSIGN TO '@/b.txt' LINE SEQUENTIAL.\n\
                  DATA DIVISION.\nFILE SECTION.\nFD G.\n01 Q PIC X(5).\nPROCEDURE DIVISION.\n    CALL 'SUB' CANCEL 'SUB' OPEN INPUT G READ G DISPLAY Q CLOSE G STOP RUN.\nEND PROGRAM T.\n";
    let fails = format!("{caller}{}", called("\">cat > @/b.txt; exit 3\""));
    assert_eq!(ran(&fails, &[]).refused(&refusal).out, "");
    ran(&fails, &accepts).shows("AB   \n");
    ran(&format!("{caller}{}", called("\">cat > @/b.txt\"")), &[]).shows("AB   \n");
}

/// 2.3.6.1 of fhname (Object COBOL 4.1) and "OPEN EXTEND on a pipe" of the changes of COBOL 3.2: it is OPEN OUTPUT.
#[test]
fn open_extend_of_an_output_pipe_is_open_output_fhname() {
    let r = ran(&program("\">cat > @/a.txt\"", LINES, &WRITES.replace("OUTPUT", "EXTEND")), &[]).shows("00\n00\n00\n00\n");
    assert_eq!(r.file("a.txt").as_deref(), Some("AB\nCD\n"));
}

const READS: &str = "OPEN INPUT F DISPLAY S PERFORM UNTIL S1 = '1' READ F NOT AT END DISPLAY R '|' S END-READ END-PERFORM DISPLAY S CLOSE F DISPLAY S";

/// BKFHFHNAMES014, HHFLCHNAME07 (`dd_fname="<cmd /c dir ..."`): a name of `<` and a command, opened for input: the records are
/// the standard output of the command, until its end.
#[test]
fn an_input_pipe_gives_the_records_bkfhfhnames014_hhflchname07() {
    for (to, clauses, set) in [
        ("\"<printf 'one\\ntwo\\n'\"", LINES, String::new()),
        ("\"<printf 'one  two  '\"", "", String::new()),
        ("\"fname\"", LINES, sets("dd_fname", "<printf 'one\\ntwo\\n'")),
    ] {
        ran(&program(to, clauses, &format!("{set}{READS}")), &[]).shows("00\none  |00\ntwo  |00\n10\n00\n");
    }
}

/// CLOSE before the end of what the command writes ends it by its closed pipe, which is no failure of the command.
#[test]
fn an_input_pipe_can_be_closed_before_its_end_bkfhfhnames014() {
    ran(&program("\"<yes\"", LINES, "OPEN INPUT F READ F DISPLAY R S CLOSE F DISPLAY S"), &[]).shows("y    00\n00\n");
    ran(&program("\"<yes; exit 0\"", LINES, "OPEN INPUT F READ F DISPLAY R S CLOSE F DISPLAY S"), &[]).shows("y    00\n00\n");
}

/// BKFHFHNAMES015, and `"| cat"` of fhname, Server Express 2.2: a name of `|` and a command, opened I-O: WRITE gives the command
/// a record, and READ takes one which it writes, in any order.
#[test]
fn a_two_way_pipe_writes_and_reads_bkfhfhnames015() {
    let procedure = "OPEN I-O F DISPLAY S MOVE 'AB' TO R WRITE R DISPLAY S MOVE SPACES TO R READ F DISPLAY R S\n\
                     MOVE 'CD' TO R WRITE R MOVE 'EF' TO R WRITE R READ F DISPLAY R S READ F DISPLAY R S CLOSE F DISPLAY S";
    for clauses in [LINES, ""] {
        ran(&program("\"| cat\"", clauses, procedure), &[]).shows("00\n00\nAB   00\nCD   00\nEF   00\n00\n");
    }
}

/// A command which writes as it reads does not wait for the program while that is in a WRITE, though no pipe holds what it writes
/// before the first READ (BKFHFHNAMES015).
#[test]
fn a_two_way_pipe_holds_what_was_not_read_bkfhfhnames015() {
    let procedure = "OPEN I-O F MOVE 'ABCDE' TO R PERFORM 100000 TIMES WRITE R END-PERFORM DISPLAY S MOVE 0 TO N\n\
                     PERFORM 100000 TIMES MOVE SPACES TO R READ F IF S = '00' AND R = 'ABCDE' ADD 1 TO N END-IF END-PERFORM DISPLAY N CLOSE F DISPLAY S";
    for clauses in [LINES, ""] {
        ran(&program("\"| cat\"", clauses, procedure), &[]).shows("00\n100000\n00\n");
    }
}

/// CLOSE ends a command which writes without an end by its closed pipe, also where a thread takes what it writes.
#[test]
fn a_two_way_pipe_can_be_closed_before_its_end_bkfhfhnames015() {
    ran(&program("\"| yes\"", LINES, "OPEN I-O F READ F DISPLAY R S CLOSE F DISPLAY S"), &[]).shows("y    00\n00\n");
}

/// A READ waits as long as the command runs, which writes when it is ready (BKFHFHNAMES015). How it warns, and the time which the
/// user can set, are in apps/cobaltite-cli/tests/unspecified.rs.
#[test]
fn a_two_way_pipe_waits_for_a_slow_command_bkfhfhnames015() {
    ran(&program("\"| read a; sleep 2; echo $a\"", LINES, "OPEN I-O F WRITE R FROM 'slow' MOVE SPACES TO R READ F DISPLAY R S CLOSE F DISPLAY S"), &[]).shows("slow 00\n00\n");
}

/// Where the run keeps what is displayed, as `cobaltite run --json` does, what the command writes to the standard output and the
/// standard error is kept too, and comes at CLOSE, or at the end for a pipe which is left open (BKFHFHNAMES013).
#[test]
fn what_a_command_writes_is_kept_bkfhfhnames013() {
    let _kept = cobaltite_runtime::pipes::keep_output();
    ran(&program("\">cat; echo told >&2\"", LINES, &format!("DISPLAY 'before' {WRITES}")), &[]).shows("before\n00\n00\n00\nAB\nCD\n00\n");
    ran(&program("\">cat\"", LINES, "OPEN OUTPUT F WRITE R FROM 'AB' DISPLAY S"), &[]).shows("00\nAB\n");
}

/// The variables which the program has set are in the environment of the command, as popen() passes it on (p. 51 of
/// B2433-90044 names it for COBOL 3.2).
#[test]
fn the_command_has_the_variables_of_the_program_b2433_90044() {
    let r = ran(&program("\">printf %s $PIPED > @/a.txt; cat > /dev/null\"", LINES, &format!("{}{WRITES}", sets("PIPED", "given"))), &[]).shows("00\n00\n00\n00\n");
    assert_eq!(r.file("a.txt").as_deref(), Some("given"));
}

/// USING of a file on an input pipe and GIVING of one on an output pipe.
#[test]
fn sort_reads_and_writes_pipes_bkfhfhnames013_bkfhfhnames014() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                  SELECT A ASSIGN TO \"<printf 'b\\na\\n'\" LINE SEQUENTIAL.\nSELECT B ASSIGN TO \">cat > @/b.txt\" LINE SEQUENTIAL.\nSELECT W ASSIGN TO 'w'.\n\
                  DATA DIVISION.\nFILE SECTION.\nFD A.\n01 RA PIC X(5).\nFD B.\n01 RB PIC X(5).\nSD W.\n01 RW PIC X(5).\n\
                  PROCEDURE DIVISION.\n    SORT W ASCENDING KEY RW USING A GIVING B DISPLAY 'done' STOP RUN.\n";
    let r = ran(source, &[]).shows("done\n");
    assert_eq!(r.file("b.txt").as_deref(), Some("a\nb\n"));
    // A command which failed is refused at the CLOSE of SORT too (UFI020).
    ran(&source.replace("a\\n'", "a\\n'; exit 2"), &[]).refused(&["not supported: closing the file A, whose command", "exit code 2", "(UFI020 "]);
    let r = ran(&source.replace("b.txt", "b.txt; exit 2"), &[]).refused(&["not supported: closing the file B, whose command", "exit code 2", "(UFI020 "]);
    assert_eq!(r.out, "");
}

/// HRERRHRERR18, "Attempt to write on broken pipe": a process which has ended: the status of the WRITE is 9/042, whose second
/// byte is the number 42, and OPEN starts it again, as the page advises, without CLOSE or after it. Without a FILE STATUS the
/// run ends.
#[test]
fn a_broken_pipe_has_the_status_9_042_hrerrhrerr18() {
    let until = "PERFORM UNTIL S1 = '9' OR N > 100000 ADD 1 TO N WRITE R END-PERFORM";
    let shows = "IF S1 = '9' AND S2 = X'2A' DISPLAY 'broken' ELSE DISPLAY 'not broken' END-IF";
    let source = program("\">exit 5\"", LINES, &format!("OPEN OUTPUT F DISPLAY S MOVE 'AB' TO R {until} {shows} WRITE R {shows} OPEN OUTPUT F DISPLAY S {until} {shows} CLOSE F DISPLAY S"));
    ran(&source, &[]).shows("00\nbroken\nbroken\n00\nbroken\n00\n");
    let source = program("\">exit 0\"", LINES, "OPEN OUTPUT F PERFORM 100000 TIMES WRITE R END-PERFORM DISPLAY 'no'").replace(" FILE STATUS S", "");
    ran(&source, &[]).refused(&["writing F (>exit 0) failed with the status 9/042"]);
    // A declarative gets it.
    let source = program("\">exit 0\"", LINES, "DECLARATIVES.\nDEC SECTION. USE AFTER ERROR PROCEDURE ON F.\nPAR. DISPLAY 'declared' STOP RUN.\nEND DECLARATIVES.\nM SECTION.\nQ.\nOPEN OUTPUT F PERFORM 100000 TIMES WRITE R END-PERFORM DISPLAY 'no'");
    ran(&source, &[]).shows("declared\n");
}

/// UFI020: no page tells what CLOSE gives where the command ended with another exit code than 0 (BKFHFHNAMES012 to
/// BKFHFHNAMES015, HRERRHRERR18): refused; `measured` has no source for MF; `unguaranteed` gives the status 00.
#[test]
fn an_exit_code_is_refused_at_close_ufi020_bkfhfhnames013() {
    for (to, procedure, code) in [
        ("\">cat > @/a.txt; exit 3\"", "OPEN OUTPUT F MOVE 'AB' TO R WRITE R CLOSE F DISPLAY S", "3"),
        ("\"<printf 'one\\n'; exit 4\"", "OPEN INPUT F READ F READ F CLOSE F DISPLAY S", "4"),
        ("\"| cat; exit 5\"", "OPEN I-O F MOVE 'AB' TO R WRITE R READ F CLOSE F DISPLAY S", "5"),
        // As the shell tells the end by a signal.
        ("\">cat > @/a.txt; kill -9 $$\"", "OPEN OUTPUT F MOVE 'AB' TO R WRITE R CLOSE F DISPLAY S", "137"),
    ] {
        let source = program(to, LINES, procedure);
        for levels in [&[][..], &["UFI020=measured"][..]] {
            let r = ran(&source, levels).refused(&["not supported: closing the file F, whose command ", &format!(", which has done its work and does it again when the program is run again, ended with the exit code {code} (UFI020 unspecified.files.pipe-exit-status, unknown:"), "accepts it with unguaranteed)"]);
            assert_eq!(r.out, "", "{to}");
        }
        for level in ["UFI020=unguaranteed", "unguaranteed"] {
            assert_eq!(ran(&source, &[level]).shows("00\n").noticed, ["UFI020"], "{to}");
        }
    }
}

/// UFI019: the file has to be opened for output (BKFHFHNAMES013), for input (BKFHFHNAMES014) or for input-output (BKFHFHNAMES015),
/// and no page tells what another mode does. No level accepts it, and the command is not started.
#[test]
fn another_mode_is_refused_ufi019_bkfhfhnames013_bkfhfhnames014_bkfhfhnames015() {
    for (way, modes, needed) in [(">", &["INPUT", "I-O"][..], "OUTPUT (BKFHFHNAMES013)"), ("<", &["OUTPUT", "EXTEND", "I-O"][..], "INPUT (BKFHFHNAMES014)"), ("|", &["INPUT", "OUTPUT", "EXTEND"][..], "I-O (BKFHFHNAMES015)")] {
        for mode in modes {
            for levels in [&[][..], &["unguaranteed"][..]] {
                let r = ran(&program(&format!("\"{way}touch @/started\""), LINES, &format!("OPEN {mode} F DISPLAY S")), levels);
                let r = r.refused(&[&format!("not supported: OPEN {mode} of the file F, whose name starts the command touch"), &format!("has to be opened {needed} (UFI019 unspecified.files.pipe-open-mode, unknown:"), "; no level accepts it)"]);
                assert_eq!((r.out.as_str(), r.file("started")), ("", None), "{way} {mode}");
            }
        }
    }
}

/// UFI021: the page ends the input of the command with a record of only x"1A" (BKFHFHNAMES015, HHFLCHNAME09), for a command of
/// Windows; no page tells what it does on UNIX. Refused; with `unguaranteed` it ends the input, and the example of the page
/// gives its three records in their order. A WRITE after it finds no process to read it.
#[test]
fn the_end_marker_of_a_two_way_pipe_ufi021_bkfhfhnames015_hhflchname09() {
    let procedure = "OPEN I-O F WRITE R FROM 'Zeb' WRITE R FROM 'Ham' WRITE R FROM 'Abc' WRITE R FROM X'1A'\n\
                     PERFORM UNTIL EXIT READ F AT END EXIT PERFORM END-READ DISPLAY R END-PERFORM\n";
    let source = program("\"| sort\"", LINES, &format!("{procedure} CLOSE F DISPLAY S"));
    let r = ran(&source, &[]).refused(&["not supported: writing the end-of-file marker x\"1A\" to the file F, whose name starts the command sort (UFI021 unspecified.files.two-way-pipe-end-marker, unknown:", "accepts it with unguaranteed)"]);
    assert_eq!(r.out, "");
    assert_eq!(ran(&source, &["UFI021=unguaranteed"]).shows("Abc  \nHam  \nZeb  \n00\n").noticed, ["UFI021"]);
    let source = program("\"| sort\"", LINES, &format!("{procedure} WRITE R FROM 'x' IF S1 = '9' AND S2 = X'2A' DISPLAY 'broken' END-IF CLOSE F DISPLAY S"));
    ran(&source, &["UFI021=unguaranteed"]).shows("Abc  \nHam  \nZeb  \nbroken\n00\n");
}

/// UFI022: the page writes and reads (BKFHFHNAMES015); none tells of REWRITE. No level accepts it.
#[test]
fn rewrite_on_a_two_way_pipe_is_refused_ufi022_bkfhfhnames015() {
    for levels in [&[][..], &["unguaranteed"][..]] {
        for clauses in [LINES, ""] {
            let r = ran(&program("\"| cat\"", clauses, "OPEN I-O F MOVE 'AB' TO R WRITE R READ F DISPLAY R REWRITE R DISPLAY S"), levels);
            let r = r.refused(&["not supported: REWRITE of a record of the file F, whose name starts the command cat (UFI022 unspecified.files.two-way-pipe-rewrite, unknown:", "; no level accepts it)"]);
            assert_eq!(r.out, "AB   \n");
        }
    }
}

/// BKFHFHNAMES012: "LINE SEQUENTIAL or RECORD SEQUENTIAL", so not a relative file, nor one with a header before each record of
/// different lengths; a pipe is for a name of one element, without `$` (2.3.6.1 of fhname, Object COBOL 4.1); a name needs a
/// command. Nothing is started.
#[test]
fn what_cannot_be_a_pipe_is_refused_bkfhfhnames012_fhname() {
    let name = "\">touch @/started\"";
    let opens = "OPEN OUTPUT F DISPLAY S";
    let set = sets("dd_OUT", ">touch @/started");
    for (source, expected) in [
        (program(name, "ORGANIZATION RELATIVE", opens), "its organization has to be LINE SEQUENTIAL or RECORD SEQUENTIAL (BKFHFHNAMES012)"),
        (program(name, "", opens).replace("FD F.", "FD F RECORD VARYING FROM 1 TO 5."), "its organization has to be LINE SEQUENTIAL or RECORD SEQUENTIAL (BKFHFHNAMES012)"),
        (program("\"OUT/x\"", LINES, &format!("{set}{opens}")), "for a name of several elements or with $"),
        (program("\"$OUT\"", LINES, &format!("{set}{opens}")), "for a name of several elements or with $"),
        (program("\">\"", LINES, opens), "without a command after its first character"),
    ] {
        let r = ran(&source, &[]).refused(&["not supported: the file ", expected]);
        assert_eq!((r.out.as_str(), r.file("started")), ("", None), "{expected}");
    }
}

/// The value of an item with spaces has to be in quotes (HRRTRHRTCF11), a command as any name: without them it is refused, and
/// nothing is started; a command without spaces needs none.
#[test]
fn a_command_in_an_item_needs_quotes_hrrtrhrtcf11() {
    let r = ran(&program("I", LINES, "MOVE '>touch @/started' TO I OPEN OUTPUT F DISPLAY S"), &[]);
    let r = r.refused(&["not supported: the file ", "the value of a data item with spaces in it, not in quotes", "(HRRTRHRTCF11, "]);
    assert_eq!((r.out.as_str(), r.file("started")), ("", None));
    ran(&program("I", LINES, "MOVE '>cat>@/a.txt' TO I OPEN OUTPUT F WRITE R FROM 'AB' CLOSE F DISPLAY S"), &[]).shows("00\n");
}

/// Only the file names of Micro Focus start a process (BKFHFHNAMES012): in GnuCOBOL and IBM such a name, as a literal or by a
/// variable, is the name of a file, and nothing is started.
#[test]
fn names_of_other_dialects_start_nothing_bkfhfhnames012() {
    for way in [">", "<", "|"] {
        for opens in ["OPEN INPUT F DISPLAY S", "OPEN OUTPUT F DISPLAY S"] {
            let (literal, variable) = (format!("\"{way}touch @/started\""), format!("{}{opens}", sets("DD_OUT", &format!("{way}touch @/started"))));
            for source in [program(&literal, LINES, opens), program("\"OUT\"", LINES, &variable)] {
                let r = ran_by(&source, Dialect::GnuCobol, None, Some(Platform::Unix), &[]);
                assert_eq!((r.file("started"), r.out.is_empty(), &r.ended), (None, false, &None), "{way} {opens}");
            }
        }
    }
    for opens in ["OPEN INPUT F DISPLAY S", "OPEN OUTPUT F DISPLAY S"] {
        let source = program("IBMPIPE", "", opens).replace("01 I PIC X(200) VALUE '\">cat > @/item.txt\"'.", "");
        let r = ran_by(&source, Dialect::Ibm, None, None, &[]);
        assert!(!r.out.is_empty() && !started_by_ibm().exists(), "{opens}: {:?} {:?}", r.out, r.ended);
    }
}

/// The commands are those of UNIX: on Windows, whose commands are not run here, and where the platform is not known, a pipe is
/// refused, as it is in a level before 10. In Object COBOL 4.1 and COBOL 3.2 only a variable starts a process (2.3.6.1 of
/// fhname; p. 51 of B2433-90044), which is not done here: the pages except files with several records or RECORDING MODE.
#[test]
fn pipes_of_other_platforms_and_versions_are_refused_bkfhfhnames012_b2433_90044() {
    let (literal, by_variable) = (program("\">touch started\"", LINES, "OPEN OUTPUT F DISPLAY S"), program("\"OUT\"", LINES, &format!("{}OPEN OUTPUT F DISPLAY S", sets("dd_OUT", ">touch started"))));
    for source in [&literal, &by_variable] {
        ran_in(source, "MF", Some(Platform::Windows), &[]).refused(&["whose name starts a process, >touch started (BKFHFHNAMES012), a command of Windows, which is not run here"]);
        ran_in(source, "MF", None, &[]).refused(&["whose name starts a process, >touch started (BKFHFHNAMES012), a command of UNIX or of Windows, and the platform is not known: ", Platform::HOW_TO_SET]);
    }
    ran_in(&literal, "MF:LEVEL-9", Some(Platform::Unix), &[]).refused(&["whose name starts a process", "a level before 10"]);
    for syntax in ["MF:OC-4.1", "MF:COBOL-3.2", "MF:LEVEL-10"] {
        ran_in(&by_variable, syntax, Some(Platform::Unix), &[]).refused(&["not supported: the file OUT, ", "sets up a pipe"]);
    }
}

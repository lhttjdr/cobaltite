//! Hitachi OpenTP1: `[opentp1]` in the description of the input, with which `cobaltite run`
//! executes `CALL 'CBLDCRPC'` and the other programs of the COBOL interface of OpenTP1, and refuses
//! the others (docs/using/input/README.md, "OpenTP1"; crates/cobaltite-description/src/opentp1.rs).
//!
//! The pages are those of OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編 3000-3-D55-A0
//! (2024-04), named by their HTML pages (PCBL….HTM). The programs are run by the rules of Micro
//! Focus, whose COMP has its most significant byte first: the calls take the byte order of the
//! binary items which the program declares, as `PIC S9(9) COMP` of the pages.

mod native;

use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Place {
        let folder = std::env::temp_dir().join(format!("cobaltite-opentp1-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        Place(PathBuf::from(&*cobaltite_core::sources::canonical_name(&folder)))
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args(arguments).current_dir(&self.0).stdin(Stdio::null());
        c
    }

    /// Runs `main.cbl` with the description `in.toml`: the exit status, what is displayed, and the messages.
    fn run(&self, description: &str, procedure: &str) -> (i32, String, String) {
        self.run_with(&[], description, procedure)
    }

    /// The same with `options` after `run`.
    fn run_with(&self, options: &[&str], description: &str, procedure: &str) -> (i32, String, String) {
        self.write("in.toml", description);
        self.write("main.cbl", &program(procedure));
        let arguments: Vec<&str> = RUN[..1].iter().chain(options).chain(&RUN[1..]).copied().collect();
        shown(self.command(&arguments).output().unwrap())
    }
}

const RUN: [&str; 7] = ["run", "--preprocess", "--dialect", "MF", "--input", "in.toml", "main.cbl"];

/// The exit status, what is displayed, and the messages.
fn shown(out: Output) -> (i32, String, String) {
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
    (out.status.code().unwrap_or(-1), text(out.stdout), text(out.stderr))
}

/// Lines of the format FIXED, from column 8.
fn fixed(text: &str) -> String {
    text.lines().map(|l| format!("       {l}\n")).inspect(|l| assert!(l.trim_end().len() <= 72, "{l}")).collect()
}

/// The areas of the pages: CBLDCRPC (PCBL0114, PCBL0124), CBLDCADM (PCBL0034), CBLDCTRN (PCBL0139,
/// PCBL0142), CBLDCLCK (PCBL0069 to PCBL0071) and CBLDCLOG (PCBL0073). SHORT-OUT has room for an
/// answer of 2 bytes only. SHORT is last, so that nothing comes after its 4 bytes.
const AREAS: &str = "\
01 RPC-AREA.
   02 RPC-CODE PIC X(8) VALUE SPACES.
   02 RPC-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 RPC-C PIC S9(9) COMP VALUE ZERO.
   02 RPC-D PIC S9(9) COMP VALUE ZERO.
   02 RPC-SERVICE PIC X(32) VALUE SPACES.
   02 RPC-GROUP PIC X(32) VALUE SPACES.
01 RPC-IN.
   02 IN-LEN PIC S9(9) COMP VALUE 5.
   02 IN-DATA PIC X(20) VALUE 'WORLD'.
01 RPC-OUT.
   02 OUT-LEN PIC S9(9) COMP VALUE 10.
   02 OUT-DATA PIC X(10) VALUE SPACES.
01 ADM-AREA.
   02 ADM-CODE PIC X(8) VALUE 'COMPLETE'.
   02 ADM-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 ADM-Z PIC S9(9) COMP VALUE ZERO.
01 TRN-AREA.
   02 TRN-CODE PIC X(8) VALUE SPACES.
   02 TRN-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(1) VALUE SPACES.
   02 TRN-D PIC S9(4) COMP VALUE ZERO.
01 LCK-AREA.
   02 LCK-CODE PIC X(8) VALUE SPACES.
   02 LCK-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 LCK-Z PIC S9(9) COMP VALUE ZERO.
01 LCK-GET.
   02 LG-NAME PIC X(16) VALUE 'R1'.
   02 LG-MODE PIC X(2) VALUE 'EX'.
   02 FILLER PIC X(6) VALUE SPACES.
   02 LG-WAIT PIC X(6) VALUE 'NOWAIT'.
   02 FILLER PIC X(2) VALUE SPACES.
   02 LG-TEST PIC X(6) VALUE 'NOTEST'.
   02 FILLER PIC X(2) VALUE SPACES.
   02 LG-MIG PIC X(7) VALUE 'MIGRATE'.
   02 FILLER PIC X(1) VALUE SPACES.
01 LCK-ALL.
   02 LA-MIG PIC X(7) VALUE 'MIGRATE'.
   02 FILLER PIC X(1) VALUE SPACES.
01 LCK-NAME.
   02 LN-NAME PIC X(16) VALUE 'R1'.
   02 LN-MIG PIC X(7) VALUE 'MIGRATE'.
   02 FILLER PIC X(1) VALUE SPACES.
01 LOG-AREA.
   02 LOG-CODE PIC X(8) VALUE 'PRINT'.
   02 LOG-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 LOG-Z PIC S9(9) COMP VALUE ZERO.
   02 LOG-ID PIC X(12) VALUE 'KFCA05201-I'.
   02 LOG-PGM PIC X(3) VALUE 'S1'.
   02 FILLER PIC X(1) VALUE SPACES.
   02 LOG-COLOR PIC S9(9) COMP VALUE 1.
01 LOG-TEXT.
   02 LOG-LEN PIC S9(9) COMP VALUE 5.
   02 LOG-DATA PIC X(300) VALUE 'HELLO'.
01 LOG-H.
   02 LOG-HZ PIC S9(9) COMP VALUE ZERO.
01 SHOW-LEN PIC 9(4).
01 WS-NAME PIC X(8) VALUE SPACES.
01 SHORT-OUT.
   02 SO-LEN PIC S9(9) COMP VALUE 10.
   02 SO-DATA PIC X(2) VALUE SPACES.
01 SHORT PIC X(4) VALUE SPACES.
";

fn program(procedure: &str) -> String {
    fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{AREAS}PROCEDURE DIVISION.\n{procedure}    STOP RUN.\n"))
}

/// Statements which call CBLDCRPC with the request code `code` and display `label` and the status code.
fn rpc(code: &str, label: &str) -> String {
    format!("    MOVE '{code}' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN RPC-OUT\n    DISPLAY '{label} ' RPC-STATUS\n")
}

fn rpc1(code: &str, label: &str) -> String {
    format!("    MOVE '{code}' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA\n    DISPLAY '{label} ' RPC-STATUS\n")
}

fn trn(code: &str, label: &str) -> String {
    format!("    MOVE '{code}' TO TRN-CODE\n    CALL 'CBLDCTRN' USING TRN-AREA\n    DISPLAY '{label} ' TRN-STATUS\n")
}

fn lck(code: &str, second: &str, label: &str) -> String {
    format!("    MOVE '{code}' TO LCK-CODE\n    CALL 'CBLDCLCK' USING LCK-AREA {second}\n    DISPLAY '{label} ' LCK-STATUS\n")
}

const LOG: &str = "    CALL 'CBLDCLOG' USING LOG-AREA LOG-TEXT LOG-H\n";

const SERVICES: &str = "format = 1\n[opentp1]\n\
    [[opentp1.services]]\ngroup = \"SVGRP\"\nname = \"GREET\"\nanswer = \"HELLO\"\n\
    [[opentp1.services]]\ngroup = \"SVGRP\"\nname = \"SLOW\"\nstatus = \"00307\"\n";

/// [`SERVICES`] with the transaction attribute of the UAP.
fn with_attribute() -> String {
    SERVICES.replace("[opentp1]\n[[", "[opentp1]\natomic-update = true\n[[")
}

const TRANSACTIONS: &str = "format = 1\n[opentp1]\natomic-update = true\n";

/// CBLDCRPC('OPEN    '), ('CALL    ') and ('CLOSE   '), and CBLDCADM('COMPLETE'): the status codes
/// of their pages. CALL before OPEN gives 00302, OPEN again 00302, and OPEN with C not 0 00301
/// (PCBL0124); the answer of a service of `services` is put into data name J with its length in I
/// for synchronous (C = 0), chained (4) and, with 32 added, non-transactional RPC, and not for RPC
/// without an answer (1); an answer longer than I gives 00309, a status of the description that
/// status, C = 3, an empty service or group name, I = 0 or a request code which is none 00301
/// (PCBL0114); COMPLETE with Z not 0 gives 01831, and once the start was reported complete 01833
/// (PCBL0034); CLOSE 00000 (PCBL0115).
#[test]
fn rpc_and_complete_pcbl0114_pcbl0124_pcbl0115_pcbl0034() {
    let p = Place::new("rpc");
    let answer = "    MOVE OUT-LEN TO SHOW-LEN\n    DISPLAY 'ANSWER ' SHOW-LEN ' [' OUT-DATA ']'\n";
    let procedure = [
        rpc("CALL", "BEFORE OPEN"),
        rpc1("OPEN", "OPEN"),
        rpc1("OPEN", "OPEN AGAIN"),
        "    MOVE 1 TO RPC-C\n".into(),
        rpc1("OPEN", "OPEN WITH C 1"),
        "    MOVE 0 TO RPC-C\n    MOVE 1 TO ADM-Z\n    CALL 'CBLDCADM' USING ADM-AREA\n    DISPLAY 'COMPLETE WITH Z 1 ' ADM-STATUS\n".into(),
        "    MOVE 0 TO ADM-Z\n    CALL 'CBLDCADM' USING ADM-AREA\n    DISPLAY 'COMPLETE ' ADM-STATUS\n".into(),
        "    CALL 'CBLDCADM' USING ADM-AREA\n    DISPLAY 'COMPLETE AGAIN ' ADM-STATUS\n".into(),
        "    MOVE 'GREET' TO RPC-SERVICE\n    MOVE 'SVGRP' TO RPC-GROUP\n".into(),
        rpc("CALL", "SYNCHRONOUS"),
        answer.into(),
        "    MOVE SPACES TO OUT-DATA\n    MOVE 10 TO OUT-LEN\n    MOVE 36 TO RPC-C\n".into(),
        rpc("CALL", "CHAINED NO TRANSACTION"),
        answer.into(),
        "    MOVE SPACES TO OUT-DATA\n    MOVE 10 TO OUT-LEN\n    MOVE 1 TO RPC-C\n".into(),
        rpc("CALL", "NO ANSWER"),
        answer.into(),
        "    MOVE 0 TO RPC-C\n    MOVE 3 TO OUT-LEN\n".into(),
        rpc("CALL", "TOO LONG"),
        answer.into(),
        "    MOVE 10 TO OUT-LEN\n    MOVE 'SLOW' TO RPC-SERVICE\n".into(),
        rpc("CALL", "STATUS"),
        "    MOVE 3 TO RPC-C\n".into(),
        rpc("CALL", "C 3"),
        "    MOVE 0 TO RPC-C\n".into(),
        "    MOVE SPACES TO RPC-SERVICE\n".into(),
        rpc("CALL", "NO NAME"),
        "    MOVE 'GREET' TO RPC-SERVICE\n    MOVE SPACES TO RPC-GROUP\n".into(),
        rpc("CALL", "NO GROUP"),
        "    MOVE 'SVGRP' TO RPC-GROUP\n    MOVE 0 TO OUT-LEN\n".into(),
        rpc("CALL", "I 0"),
        "    MOVE 10 TO OUT-LEN\n".into(),
        rpc("XX", "WRONG CODE"),
        rpc1("CLOSE", "CLOSE"),
    ]
    .concat();
    let (code, out, messages) = p.run(SERVICES, &procedure);
    let expected = "BEFORE OPEN 00302\nOPEN 00000\nOPEN AGAIN 00302\nOPEN WITH C 1 00301\nCOMPLETE WITH Z 1 01831\nCOMPLETE 00000\nCOMPLETE AGAIN 01833\n\
                    SYNCHRONOUS 00000\nANSWER 0005 [HELLO     ]\nCHAINED NO TRANSACTION 00000\nANSWER 0005 [HELLO     ]\n\
                    NO ANSWER 00000\nANSWER 0010 [          ]\nTOO LONG 00309\nANSWER 0003 [          ]\nSTATUS 00307\nC 3 00301\nNO NAME 00301\nNO GROUP 00301\nI 0 00301\nWRONG CODE 00301\nCLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}

/// CBLDCRPC('OPEN    ') which failed was called too: OPEN again gives 00302 ("すでに呼び出しています",
/// once a process, PCBL0124), and CLOSE, which the page asks for also after such an OPEN, 00000
/// (PCBL0115); CLOSE with C not 0 gives 00301. CALL and CBLDCLOG, whose codes 00302 and 01901 are
/// for an OPEN which was not called, are the point UTP001 then
/// (`points_no_page_settles_are_refused_at_every_level_…`).
#[test]
fn close_after_a_failed_open_pcbl0115_pcbl0124() {
    let p = Place::new("failed-open");
    let procedure = [
        "    MOVE 1 TO RPC-C\n".into(),
        rpc1("OPEN", "OPEN WITH C 1"),
        "    MOVE 0 TO RPC-C\n".into(),
        rpc1("OPEN", "OPEN AGAIN"),
        "    MOVE 1 TO RPC-C\n".into(),
        rpc1("CLOSE", "CLOSE WITH C 1"),
        "    MOVE 0 TO RPC-C\n".into(),
        rpc1("CLOSE", "CLOSE"),
    ]
    .concat();
    let (code, out, messages) = p.run(SERVICES, &procedure);
    let expected = "OPEN WITH C 1 00301\nOPEN AGAIN 00302\nCLOSE WITH C 1 00301\nCLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}

/// 00367 (PCBL0114, "連鎖RPCを使った場合"): a transaction has a chained RPC (C = 4) open to a service
/// group, and a CALL without the transaction (32 added, whatever the form of RPC) goes to the same
/// group; also when the answer of the chained RPC was too long, 00326 in a transaction, after which
/// the commit rolls back, 00902 (PCBL0114 (8), PCBL0140). Another group is not concerned, nor a
/// chained RPC outside a transaction or itself without the transaction (36), nor a group without
/// the transaction attribute (`atomic-update = false`, PROG0061 of 3000-3-D51-A0). The
/// end of the transaction ends the chain, and so does a synchronous CALL (C = 0) to the group
/// (2.1.11 (1)(b) of プログラム作成の手引 3000-3-D51-A0, PROG0043).
#[test]
fn chained_rpc_and_a_call_without_the_transaction_pcbl0114() {
    let p = Place::new("chained");
    let call = |c: u32, label: &str| format!("    MOVE {c} TO RPC-C\n    MOVE 10 TO OUT-LEN\n{}", rpc("CALL", label));
    let description = format!("{}[[opentp1.services]]\ngroup = \"OTHER\"\nname = \"GREET\"\nanswer = \"HI\"\natomic-update = false\n", with_attribute());
    let procedure = [
        rpc1("OPEN", "OPEN"),
        "    MOVE 'GREET' TO RPC-SERVICE\n    MOVE 'SVGRP' TO RPC-GROUP\n".into(),
        call(4, "OUTSIDE 4"),
        trn("BEGIN", "BEGIN"),
        call(36, "INSIDE 36"),
        call(36, "INSIDE 36 AGAIN"),
        call(4, "INSIDE 4"),
        call(36, "THEN 36"),
        call(32, "THEN 32"),
        call(33, "THEN 33"),
        call(4, "THEN 4"),
        "    MOVE 'OTHER' TO RPC-GROUP\n".into(),
        call(36, "OTHER GROUP 36"),
        call(4, "OTHER GROUP 4"),
        call(36, "OTHER GROUP THEN 36"),
        "    MOVE 'SVGRP' TO RPC-GROUP\n".into(),
        call(0, "THEN 0"),
        call(36, "AFTER 0 36"),
        format!("    MOVE 4 TO RPC-C\n    MOVE 3 TO OUT-LEN\n{}", rpc("CALL", "TOO LONG 4")),
        call(36, "THEN 36"),
        trn("C-COMMIT", "C-COMMIT"),
        call(36, "AFTER C-COMMIT 36"),
        call(4, "INSIDE 4"),
        trn("U-ROLL", "U-ROLL"),
        call(36, "AFTER U-ROLL 36"),
    ]
    .concat();
    let (code, out, messages) = p.run(&description, &procedure);
    let expected = "OPEN 00000\nOUTSIDE 4 00000\nBEGIN 00000\nINSIDE 36 00000\nINSIDE 36 AGAIN 00000\nINSIDE 4 00000\nTHEN 36 00367\nTHEN 32 00367\n\
                    THEN 33 00367\nTHEN 4 00000\nOTHER GROUP 36 00000\nOTHER GROUP 4 00000\nOTHER GROUP THEN 36 00000\n\
                    THEN 0 00000\nAFTER 0 36 00000\nTOO LONG 4 00326\nTHEN 36 00367\nC-COMMIT 00902\nAFTER C-COMMIT 36 00000\nINSIDE 4 00000\nU-ROLL 00000\nAFTER U-ROLL 36 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}

/// The status codes of a CALL as part of the transaction after which it is always rolled back, 00311,
/// 00317, 00319 and 00326 (PCBL0114, (8)) and 00323 to 00325 by their meanings there: the commit
/// gives 00902, C-COMMIT still in a transaction (PCBL0140) and U-COMMIT outside (PCBL0144), and the
/// next transaction commits; C-ROLL and U-ROLL give 00000 (PCBL0141, PCBL0145). Not with 32 added,
/// nor outside a transaction, nor for another code (00307), nor for a service without the
/// transaction attribute (PROG0061 of 3000-3-D51-A0). A service whose answer has no byte, or
/// more than 1 MB, gives 00319, "1から…の範囲にありません"; one longer than I gives 00326 in a transaction, else 00309.
#[test]
fn transactions_which_only_roll_back_pcbl0114_pcbl0140_pcbl0144_pcbl0141_pcbl0145() {
    let p = Place::new("rollback");
    let service = |group: &str, name: &str, rest: &str| format!("[[opentp1.services]]\ngroup = \"{group}\"\nname = \"{name}\"\n{rest}\n");
    let mut description = with_attribute();
    let rolls_back = ["00311", "00317", "00319", "00323", "00324", "00325", "00326"];
    for status in rolls_back {
        description += &service("SVGRP", &format!("S{status}"), &format!("status = \"{status}\""));
    }
    description += &service("SVGRP", "EMPTY", "answer = \"\"");
    description += &service("SVGRP", "HUGE", &format!("answer = \"{}\"", "A".repeat(1024 * 1024 + 1)));
    // atomic-update of one service is that of its group.
    description += &service("PLAIN", "S00319", "status = \"00319\"\natomic-update = false");
    description += &service("PLAIN", "GREET", "answer = \"HELLO\"");
    let call = |group: &str, name: &str, c: u32, i: u32, label: &str| {
        format!("    MOVE '{group}' TO RPC-GROUP\n    MOVE '{name}' TO RPC-SERVICE\n    MOVE {c} TO RPC-C\n    MOVE {i} TO OUT-LEN\n{}", rpc("CALL", label))
    };
    let (mut procedure, mut expected) = (rpc1("OPEN", "OPEN"), String::from("OPEN 00000\n"));
    let mut step = |statements: String, lines: &str| {
        procedure += &statements;
        expected += lines;
    };
    step(trn("BEGIN", "BEGIN"), "BEGIN 00000\n");
    for status in rolls_back {
        step(call("SVGRP", &format!("S{status}"), 0, 10, "CALL"), &format!("CALL {status}\n"));
        step(trn("C-COMMIT", "C-COMMIT") + &trn("INFO", "INFO"), "C-COMMIT 00902\nINFO 00001\n");
    }
    step(trn("C-COMMIT", "NEXT"), "NEXT 00000\n");
    // One such call is enough, whatever comes after it.
    step(call("SVGRP", "GREET", 0, 3, "TOO LONG") + &call("SVGRP", "GREET", 0, 10, "GREET"), "TOO LONG 00326\nGREET 00000\n");
    step(trn("U-COMMIT", "U-COMMIT") + &trn("INFO", "INFO"), "U-COMMIT 00902\nINFO 00000\n");
    step(trn("BEGIN", "BEGIN") + &trn("C-COMMIT", "NEXT"), "BEGIN 00000\nNEXT 00000\n");
    step(call("SVGRP", "EMPTY", 4, 10, "EMPTY") + &trn("C-COMMIT", "C-COMMIT"), "EMPTY 00319\nC-COMMIT 00902\n");
    step(call("SVGRP", "EMPTY", 0, 10, "EMPTY") + &trn("C-ROLL", "C-ROLL") + &trn("C-COMMIT", "NEXT"), "EMPTY 00319\nC-ROLL 00000\nNEXT 00000\n");
    step(call("SVGRP", "HUGE", 0, 10, "HUGE") + &trn("C-COMMIT", "C-COMMIT"), "HUGE 00319\nC-COMMIT 00902\n");
    step(call("SVGRP", "S00324", 1, 10, "C 1") + &trn("U-ROLL", "U-ROLL"), "C 1 00324\nU-ROLL 00000\n");
    // Not as part of a transaction.
    step(call("SVGRP", "S00319", 0, 10, "OUTSIDE") + &trn("BEGIN", "BEGIN"), "OUTSIDE 00319\nBEGIN 00000\n");
    step(call("SVGRP", "S00319", 32, 10, "WITH 32") + &call("SVGRP", "GREET", 32, 3, "TOO LONG 32"), "WITH 32 00319\nTOO LONG 32 00309\n");
    step(call("PLAIN", "S00319", 0, 10, "PLAIN") + &call("PLAIN", "GREET", 0, 3, "PLAIN TOO LONG"), "PLAIN 00319\nPLAIN TOO LONG 00309\n");
    step(call("SVGRP", "SLOW", 0, 10, "SLOW") + &trn("C-COMMIT", "C-COMMIT"), "SLOW 00307\nC-COMMIT 00000\n");
    step(trn("U-COMMIT", "U-COMMIT"), "U-COMMIT 00000\n");
    let (code, out, messages) = p.run(&description, &procedure);
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
}

/// CBLDCTRN (PCBL0139 to PCBL0145) and CBLDCLCK (PCBL0069 to PCBL0071) in one process, which
/// contends with nobody. INFO gives 00001 in a transaction and 00000 outside (PCBL0142); BEGIN
/// in a transaction, and a commit or rollback outside one, 00905; C-COMMIT and C-ROLL stay in a
/// transaction, U-COMMIT and U-ROLL leave it; the end of a transaction releases its locks
/// (PCBL0070). GET, RELALL and RELNAME outside a transaction give 00455, a wrong value 00401 (PCBL0069); a test does
/// not lock; RELNAME of a name not locked and RELALL with nothing locked give 00456 (PCBL0070,
/// PCBL0071). A request code which is none gives 00908 for CBLDCTRN and 00401 for CBLDCLCK.
#[test]
fn transactions_and_locks_pcbl0139_pcbl0142_pcbl0069_pcbl0070() {
    let p = Place::new("transactions");
    let procedure = [
        rpc1("OPEN", "OPEN"),
        trn("INFO", "INFO OUTSIDE"),
        trn("U-COMMIT", "U-COMMIT OUTSIDE"),
        trn("C-ROLL", "C-ROLL OUTSIDE"),
        lck("GET", "LCK-GET", "GET OUTSIDE"),
        lck("RELALL", "LCK-ALL", "RELALL OUTSIDE"),
        lck("RELNAME", "LCK-NAME", "RELNAME OUTSIDE"),
        trn("BEGIN", "BEGIN"),
        trn("BEGIN", "BEGIN AGAIN"),
        trn("INFO", "INFO INSIDE"),
        lck("GET", "LCK-GET", "GET"),
        "    MOVE 'XX' TO LG-MODE\n".into(),
        lck("GET", "LCK-GET", "GET WRONG MODE"),
        "    MOVE 'EX' TO LG-MODE\n    MOVE 'R2' TO LN-NAME\n".into(),
        lck("RELNAME", "LCK-NAME", "RELNAME R2"),
        "    MOVE 'R1' TO LN-NAME\n".into(),
        lck("RELNAME", "LCK-NAME", "RELNAME R1"),
        lck("RELALL", "LCK-ALL", "RELALL NONE"),
        "    MOVE 'TEST' TO LG-TEST\n".into(),
        lck("GET", "LCK-GET", "GET TEST"),
        lck("RELALL", "LCK-ALL", "RELALL AFTER TEST"),
        "    MOVE 'NOTEST' TO LG-TEST\n".into(),
        lck("GET", "LCK-GET", "GET AGAIN"),
        trn("C-COMMIT", "C-COMMIT"),
        lck("RELALL", "LCK-ALL", "RELALL AFTER COMMIT"),
        trn("INFO", "INFO AFTER C-COMMIT"),
        trn("C-ROLL", "C-ROLL"),
        trn("U-ROLL", "U-ROLL"),
        trn("INFO", "INFO AFTER U-ROLL"),
        trn("BEGIN", "BEGIN 2"),
        trn("U-COMMIT", "U-COMMIT"),
        trn("XX", "TRN WRONG CODE"),
        lck("XX", "LCK-ALL", "LCK WRONG CODE"),
        rpc1("CLOSE", "CLOSE"),
    ]
    .concat();
    let (code, out, messages) = p.run(TRANSACTIONS, &procedure);
    let expected = "OPEN 00000\nINFO OUTSIDE 00000\nU-COMMIT OUTSIDE 00905\nC-ROLL OUTSIDE 00905\nGET OUTSIDE 00455\nRELALL OUTSIDE 00455\nRELNAME OUTSIDE 00455\nBEGIN 00000\nBEGIN AGAIN 00905\n\
                    INFO INSIDE 00001\nGET 00000\nGET WRONG MODE 00401\nRELNAME R2 00456\nRELNAME R1 00000\nRELALL NONE 00456\nGET TEST 00000\n\
                    RELALL AFTER TEST 00456\nGET AGAIN 00000\nC-COMMIT 00000\nRELALL AFTER COMMIT 00456\nINFO AFTER C-COMMIT 00001\nC-ROLL 00000\n\
                    U-ROLL 00000\nINFO AFTER U-ROLL 00000\nBEGIN 2 00000\nU-COMMIT 00000\nTRN WRONG CODE 00908\nLCK WRONG CODE 00401\nCLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}

/// CBLDCLOG('PRINT   ') (PCBL0073): 01901 before CBLDCRPC('OPEN    '); the message ID, the program
/// ID and the text up to its length or a NUL go to the messages of the run; a wrong message ID or
/// program ID, Z or H not 0, or a length F below 1 gives 01900.
#[test]
fn message_log_pcbl0073() {
    let p = Place::new("log");
    let show = "    DISPLAY 'LOG ' LOG-STATUS\n";
    let procedure = [
        LOG,
        show,
        &rpc1("OPEN", "OPEN"),
        LOG,
        show,
        "    MOVE 12 TO LOG-LEN\n    MOVE 'AB' TO LOG-DATA\n    MOVE LOW-VALUE TO LOG-DATA(3:1)\n",
        LOG,
        show,
        "    MOVE 'KFCA0520-I' TO LOG-ID\n",
        LOG,
        show,
        "    MOVE 'KFCA05201-I' TO LOG-ID\n    MOVE 1 TO LOG-Z\n",
        LOG,
        show,
        "    MOVE 0 TO LOG-Z\n    MOVE 'S!' TO LOG-PGM\n",
        LOG,
        show,
        "    MOVE 'S1' TO LOG-PGM\n    MOVE 1 TO LOG-HZ\n",
        LOG,
        show,
        "    MOVE 0 TO LOG-HZ\n    MOVE 0 TO LOG-LEN\n",
        LOG,
        show,
    ]
    .concat();
    let (code, out, messages) = p.run(TRANSACTIONS, &procedure);
    assert_eq!((code, out.as_str()), (0, "LOG 01901\nOPEN 00000\nLOG 00000\nLOG 00000\nLOG 01900\nLOG 01900\nLOG 01900\nLOG 01900\nLOG 01900\n"), "{messages}");
    assert_eq!(messages.lines().filter(|l| l.starts_with("KFCA")).collect::<Vec<_>>(), ["KFCA05201-I S1: HELLO", "KFCA05201-I S1: AB"], "{messages}");
}

/// A service whose status is one which RPC without an answer never gives (PCBL0114, (9)).
const NEVER: &str = "format = 1\n[opentp1]\n[[opentp1.services]]\ngroup = \"SVGRP\"\nname = \"GREET\"\nstatus = \"00311\"\n";

/// A CALL by a literal of a program of OpenTP1 of which nothing is executed ends the run before it
/// starts, with its page: not yet, as CBLDCMCF (PCBL0074) and TPCALL (PCBL0168), or refused, as
/// CBLDCADT (PCBL0036) and TPACALL (PCBL0166). The DISPLAY before it is not executed. A name which
/// `[[calls]]` of the description answers is no program of OpenTP1.
#[test]
fn refused_programs_stop_the_run_before_it_starts_pcbl0074_pcbl0036_pcbl0166_pcbl0168() {
    let p = Place::new("programs");
    for (name, page, text) in [
        ("CBLDCMCF", "PCBL0074", "is not executed yet with [opentp1]"),
        ("TPCALL", "PCBL0168", "is not executed yet with [opentp1]"),
        ("CBLDCADT", "PCBL0036", "the audit log is not written by a run"),
        ("TPACALL", "PCBL0166", "asynchronous RPC is not executed"),
    ] {
        let (code, out, messages) = p.run(TRANSACTIONS, &format!("    DISPLAY 'BEFORE'\n    CALL '{name}' USING RPC-AREA\n"));
        assert!(code != 0 && out.is_empty(), "{name}: {code} {out} {messages}");
        assert!(messages.contains(&format!("not supported: CALL '{name}' of OpenTP1")) && messages.contains(page) && messages.contains(text), "{name}: {messages}");
    }
    // Every other such program of the table, with its page.
    use cobaltite_description::opentp1::{Does, PROGRAMS};
    for program in PROGRAMS.iter().filter(|p| matches!(p.does, Does::NotYet | Does::Refused(_))) {
        let (code, out, messages) = p.run(TRANSACTIONS, &format!("    DISPLAY 'BEFORE'\n    CALL '{}' USING RPC-AREA\n", program.name));
        let text = format!("not supported: CALL '{}' of OpenTP1 (3000-3-D55-A0 {})", program.name, program.page);
        assert!(code != 0 && out.is_empty() && messages.contains(&text), "{}: {code} {out} {messages}", program.name);
    }
    let (code, out, messages) = p.run(&format!("{TRANSACTIONS}[[calls]]\nprogram = \"CBLDCMCF\"\nreturn-code = 0\n"), "    CALL 'CBLDCMCF' USING RPC-AREA\n    DISPLAY 'DONE'\n");
    assert_eq!((code, out.as_str()), (0, "DONE\n"), "{messages}");
}

/// Each refused request code of the programs executed in part stops the run at its call, with its
/// page, before anything of the call is done: CBLDCADM COMMAND (PCBL0033) and STATUS (PCBL0035),
/// CBLDCRPC CLTSEND (PCBL0116) to SVRETRY (PCBL0128) but CALL, CLOSE and OPEN, and CBLDCTRN
/// RMSELECT (PCBL0143).
#[test]
fn refused_request_codes_pcbl0033_pcbl0035_pcbl0116_pcbl0128_pcbl0143() {
    use cobaltite_description::opentp1::{Does, REQUESTS};
    let p = Place::new("requests");
    let refused: Vec<_> = REQUESTS.iter().filter(|r| matches!(r.does, Does::Refused(_))).collect();
    assert_eq!(refused.len(), 15);
    for r in refused {
        let procedure = format!("    MOVE '{}' TO RPC-CODE\n    DISPLAY 'BEFORE'\n    CALL '{}' USING RPC-AREA\n", r.code, r.program);
        let (code, out, messages) = p.run(TRANSACTIONS, &procedure);
        let text = format!("not supported: CALL '{}' with the request code '{}' of OpenTP1 (3000-3-D55-A0 {})", r.program, r.code, r.page);
        assert!(code != 0 && out == "BEFORE\n" && messages.contains(&text) && messages.contains("nothing of the call was executed"), "{}: {code} {out} {messages}", r.code);
    }
}

/// What is refused where the call is made, after the DISPLAY before it: a program of which nothing
/// is executed called by an identifier (CBLDCDAM, PCBL0038); a request code which is refused
/// (POLLANYR, PCBL0125); asynchronous RPC (C = 2) and a group with a domain (256), and more than
/// 1 MB (PCBL0114); a status of the description which RPC without an answer (C = 1) never gives
/// (PCBL0114, (9)); a service which `services` does not answer; CBLDCTRN with a description which
/// does not tell the transaction attribute (PCBL0139); the end of a transaction in a run with
/// EXEC SQL; a text of the message log of more than 222 bytes (PCBL0073); no binary item where the
/// page has PIC S9(9) COMP (PCBL0027).
#[test]
fn refused_at_the_call_pcbl0125_pcbl0114_pcbl0139_pcbl0073_pcbl0027() {
    let p = Place::new("calls");
    let open = rpc1("OPEN", "OPEN");
    let begin = trn("BEGIN", "BEGIN");
    let service = "    MOVE 'GREET' TO RPC-SERVICE\n    MOVE 'SVGRP' TO RPC-GROUP\n";
    let cases: Vec<(&str, String, String, &str)> = vec![
        (SERVICES, String::new(), "    MOVE 'CBLDCDAM' TO WS-NAME\n    CALL WS-NAME USING RPC-AREA\n".into(), "not supported: CALL 'CBLDCDAM' of OpenTP1 (3000-3-D55-A0 PCBL0038) is not executed yet"),
        (SERVICES, open.clone(), rpc("POLLANYR", "POLLANYR"), "not supported: CALL 'CBLDCRPC' with the request code 'POLLANYR' of OpenTP1 (3000-3-D55-A0 PCBL0125): asynchronous RPC is not executed"),
        (SERVICES, open.clone(), format!("{service}    MOVE 2 TO RPC-C\n{}", rpc("CALL", "C 2")), "with 2 in data name C, asynchronous RPC, which is not executed"),
        (SERVICES, open.clone(), format!("{service}    MOVE 256 TO RPC-C\n{}", rpc("CALL", "C 256")), "with 256 in data name C, a service group name with a domain, which is not executed"),
        (SERVICES, open.clone(), format!("{service}    MOVE 2000000 TO IN-LEN\n{}", rpc("CALL", "LONG")), "with an input or answer of more than 1 MB, DCRPC_MAX_MESSAGE_SIZE"),
        (SERVICES, open.clone(), format!("    MOVE 'NONE' TO RPC-SERVICE\n    MOVE 'SVGRP' TO RPC-GROUP\n{}", rpc("CALL", "NONE")), "has no answer of the service NONE of the group SVGRP in [[opentp1.services]]"),
        (NEVER, open.clone(), format!("{service}    MOVE 1 TO RPC-C\n{}", rpc("CALL", "C 1")), "with 1 in data name C, RPC without an answer, never gives the status 00311 which the description of the input has for the service GREET of the group SVGRP (PCBL0114, (9))"),
        (SERVICES, open.clone(), begin.clone(), "which the description of the input does not tell: atomic-update in [opentp1] (PCBL0139)"),
        (TRANSACTIONS, format!("{open}    MOVE 223 TO LOG-LEN\n"), LOG.into(), "with a text of 223 bytes, more than the 222 bytes which OpenTP1 takes on OSs other than Linux"),
        (TRANSACTIONS, String::new(), "    MOVE 'OPEN' TO LG-NAME\n    CALL 'CBLDCRPC' USING LCK-GET\n".into(), "no binary item of 4 bytes is declared at byte 16 of LCK-GET"),
    ];
    for (description, first, call, text) in cases {
        let (code, out, messages) = p.run(description, &format!("{first}    DISPLAY 'BEFORE'\n{call}    DISPLAY 'AFTER'\n"));
        assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains(text), "{text}:\n{code} {out}\n{messages}");
    }
    // EXEC SQL which is not executed makes the database a resource manager of the transaction.
    let sql = format!("{open}{begin}    DISPLAY 'BEFORE'\n{}    IF RPC-C = 9\n        EXEC SQL COMMIT END-EXEC\n    END-IF\n", trn("C-COMMIT", "C-COMMIT"));
    let (code, out, messages) = p.run(TRANSACTIONS, &sql);
    let text = "not supported: CALL 'CBLDCTRN' with the request code 'C-COMMIT' (PCBL0140) in a run with EXEC SQL, whose database would be a resource manager of the transaction";
    assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains(text), "{code} {out}\n{messages}");
}

/// Where the program breaks a rule of a page which gives no status code for that, the call is a
/// point no manual settles, refused by default and at the other levels, as no source may be
/// measured for OpenTP1 and no choice is recorded; nothing of the call is executed:
/// - UTP001: without a successful OPEN before it, BEGIN, GET, COMPLETE and CLOSE (PCBL0124); after an
///   OPEN which failed also CALL and CBLDCLOG, as it was called (PCBL0114, PCBL0073);
/// - UTP002: after CLOSE, another program, OPEN and CLOSE (PCBL0115), also with a request code which
///   is none or is refused;
/// - UTP003: CBLDCTRN with atomic-update = false (PCBL0139, PCBL0140, PCBL0142);
/// - UTP004: another number of parameters than the page has, also none, or one OMITTED, of which no
///   page tells;
/// - UTP005: a parameter shorter than the data names of its page (PCBL0027), also a data name J
///   shorter than the answer with a larger I (PCBL0114).
#[test]
fn points_no_page_settles_are_refused_at_every_level_utp001_to_utp005_pcbl0124_pcbl0115_pcbl0139_pcbl0140_pcbl0142_pcbl0027_pcbl0114() {
    let p = Place::new("points");
    let open = rpc1("OPEN", "OPEN");
    let begin = trn("BEGIN", "BEGIN");
    let complete = "    CALL 'CBLDCADM' USING ADM-AREA\n";
    let closed = format!("{open}{}", rpc1("CLOSE", "CLOSE"));
    let failed = format!("    MOVE 1 TO RPC-C\n{open}");
    let service = "    MOVE 'GREET' TO RPC-SERVICE\n    MOVE 'SVGRP' TO RPC-GROUP\n    MOVE 'CALL' TO RPC-CODE\n";
    let no_attribute = "format = 1\n[opentp1]\natomic-update = false\n";
    let without = "without a successful CBLDCRPC('OPEN    ') before it (PCBL0124)";
    let after = |program: &str, code: &str| format!("CALL '{program}' with the request code '{code}' after CBLDCRPC('CLOSE   ') (PCBL0115)");
    let from = "from a UAP without the transaction attribute, which the page asks for (atomic-update = false in [opentp1]; PCBL0139)";
    let what = |program: &str, code: &str, page: &str, text: &str| format!("CALL '{program}' with the request code '{code}' ({page}) {text}");
    let cases: Vec<(&str, &str, &str, String, String)> = vec![
        ("UTP001", TRANSACTIONS, "", begin.clone(), what("CBLDCTRN", "BEGIN", "PCBL0139", without)),
        ("UTP001", TRANSACTIONS, "", lck("GET", "LCK-GET", "GET"), what("CBLDCLCK", "GET", "PCBL0069", without)),
        ("UTP001", TRANSACTIONS, "", complete.into(), what("CBLDCADM", "COMPLETE", "PCBL0034", without)),
        ("UTP001", TRANSACTIONS, "", rpc1("CLOSE", "CLOSE"), what("CBLDCRPC", "CLOSE", "PCBL0115", without)),
        ("UTP001", TRANSACTIONS, &failed, begin.clone(), what("CBLDCTRN", "BEGIN", "PCBL0139", without)),
        ("UTP001", TRANSACTIONS, &failed, rpc("CALL", "CALL"), what("CBLDCRPC", "CALL", "PCBL0114", without)),
        ("UTP001", TRANSACTIONS, &failed, LOG.into(), what("CBLDCLOG", "PRINT", "PCBL0073", without)),
        ("UTP002", TRANSACTIONS, &closed, begin.clone(), after("CBLDCTRN", "BEGIN")),
        ("UTP002", TRANSACTIONS, &closed, open.clone(), after("CBLDCRPC", "OPEN")),
        ("UTP002", TRANSACTIONS, &closed, rpc1("CLOSE", "CLOSE"), after("CBLDCRPC", "CLOSE")),
        ("UTP002", TRANSACTIONS, &closed, rpc1("XX", "XX"), after("CBLDCRPC", "XX")),
        ("UTP002", TRANSACTIONS, &closed, rpc1("POLLANYR", "POLLANYR"), after("CBLDCRPC", "POLLANYR")),
        ("UTP003", no_attribute, &open, begin.clone(), what("CBLDCTRN", "BEGIN", "PCBL0139", from)),
        ("UTP003", no_attribute, &open, trn("C-COMMIT", "C-COMMIT"), what("CBLDCTRN", "C-COMMIT", "PCBL0140", from)),
        ("UTP003", no_attribute, &open, trn("INFO", "INFO"), what("CBLDCTRN", "INFO", "PCBL0142", from)),
        ("UTP004", TRANSACTIONS, "", "    MOVE 'OPEN' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN\n".into(), what("CBLDCRPC", "OPEN", "PCBL0124", "with 2 arguments, where its page has 1")),
        ("UTP004", TRANSACTIONS, &open, "    MOVE 'GET' TO LCK-CODE\n    CALL 'CBLDCLCK' USING LCK-AREA OMITTED\n".into(), what("CBLDCLCK", "GET", "PCBL0069", "with 1 arguments, where its page has 2")),
        ("UTP004", TRANSACTIONS, "", "    CALL 'CBLDCRPC'\n".into(), "CALL 'CBLDCRPC' without its first parameter, with the request code and the status code (3000-3-D55-A0 PCBL0027)".into()),
        ("UTP005", TRANSACTIONS, "", "    CALL 'CBLDCRPC' USING SHORT\n".into(), "SHORT has 4 bytes, but the request code and the status code of CALL 'CBLDCRPC' (PCBL0027) needs 13".into()),
        ("UTP005", TRANSACTIONS, &open, "    MOVE 'GET' TO LCK-CODE\n    CALL 'CBLDCLCK' USING LCK-AREA SHORT\n".into(), "SHORT has 4 bytes, but the layout of its page up to byte 48 needs 48".into()),
        ("UTP005", TRANSACTIONS, "", "    MOVE 'OPEN' TO TRN-CODE\n    CALL 'CBLDCRPC' USING TRN-AREA\n".into(), "TRN-AREA has 16 bytes, but the PIC S9(9) COMP at byte 16 needs 20".into()),
        ("UTP005", SERVICES, &open, format!("{service}    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN SHORT-OUT\n"), "SHORT-OUT has 6 bytes, but the answer of the service with its length (data names I and J) needs 9".into()),
    ];
    for (code, description, first, call, place) in &cases {
        let point = cobaltite_rules::unspecified::registry().point(code).unwrap();
        for (level, asked) in [("", ""), ("unguaranteed", "; unguaranteed was asked, but no choice is recorded"), ("measured", "; measured was asked, but no source may be measured for OPENTP1")] {
            let rule = format!("{code}={level}");
            let options = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
            let (exit, out, messages) = p.run_with(&options, description, &format!("{first}    DISPLAY 'BEFORE'\n{call}    DISPLAY 'AFTER'\n"));
            assert!(exit != 0 && out.ends_with("BEFORE\n"), "{place} {level}:\n{exit} {out}\n{messages}");
            assert!(messages.contains(&format!("{place} ({code} {}, {}: ", point.name, point.class)) && messages.contains(&format!("web searches){asked}; no level accepts it")), "{place} {level}:\n{messages}");
        }
    }
}

/// A run unit whose data are EBCDIC does not start with `[opentp1]`: the run takes the request and
/// status codes (PCBL0027) as ASCII only.
#[test]
fn ebcdic_is_refused_before_the_run_pcbl0027() {
    let p = Place::new("ebcdic");
    p.write("in.toml", TRANSACTIONS);
    p.write("main.cbl", &format!("      $SET CHARSET\"EBCDIC\"\n{}", program(&rpc1("OPEN", "OPEN"))));
    let (code, out, messages) = shown(p.command(&RUN).output().unwrap());
    assert!(code != 0 && out.is_empty() && messages.contains("not supported: [opentp1] in a run unit whose data are EBCDIC"), "{code} {out}\n{messages}");
}

/// What `[opentp1]` of a description can have, and what it refuses (PCBL0114: the names have at
/// most 31 characters; the status codes of CBLDCRPC('CALL    ')); atomic-update is that of the user
/// service definition, one for a service group (DEFI0138 of システム定義 3000-3-D52-D0).
#[test]
fn the_description_pcbl0114() {
    let p = Place::new("description");
    for (description, text) in [
        ("[opentp1]\nhosts = 1\n", "hosts is not something which opentp1 has"),
        ("[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nstatus = \"00000\"\n", "status 00000 is not a status code of CBLDCRPC('CALL    ') other than 00000 (PCBL0114)"),
        ("[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\n", "the service S of the group G needs answer, answer-hex or status"),
        ("[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer = \"A\"\nstatus = \"00307\"\n", "a service has one of answer, answer-hex and status"),
        ("[opentp1]\n[[opentp1.services]]\ngroup = \"G H\"\nname = \"S\"\nanswer = \"A\"\n", "group must be 1 to 31 characters of ASCII without spaces"),
        ("[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer = \"Ä\"\n", "answer can only have characters of ASCII; others can be given as answer-hex"),
        ("[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer-hex = \"0\"\n", "answer-hex must be pairs of hexadecimal digits"),
        ("[opentp1]\n[[opentp1.services]]\nname = \"S\"\nanswer = \"A\"\n", "a service of opentp1 needs group and name"),
        ("[opentp1]\natomic-update = 1\n", "atomic-update must be true or false"),
        (
            "[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer = \"A\"\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer = \"B\"\n",
            "services has the service S of the group G more than once",
        ),
        ("[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer = \"A\"\natomic-update = \"Y\"\n", "atomic-update must be true or false"),
        (
            "[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer = \"A\"\natomic-update = true\n[[opentp1.services]]\ngroup = \"G\"\nname = \"T\"\nanswer = \"B\"\natomic-update = false\n",
            "the services S and T of the group G have different atomic-update, which is one for a service group",
        ),
    ] {
        let (code, out, messages) = p.run(&format!("format = 1\n{description}"), "    DISPLAY 'BEFORE'\n");
        assert!(code != 0 && out.is_empty() && messages.contains(text), "{text}:\n{messages}");
    }
    // answer-hex: the bytes as they are.
    let description = "format = 1\n[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer-hex = \"C1C2\"\n";
    let procedure = format!("{}    MOVE 'S' TO RPC-SERVICE\n    MOVE 'G' TO RPC-GROUP\n{}    MOVE OUT-LEN TO SHOW-LEN\n    DISPLAY SHOW-LEN\n    IF OUT-DATA(1:2) = X'C1C2' DISPLAY 'BYTES' END-IF\n", rpc1("OPEN", "OPEN"), rpc("CALL", "CALL"));
    let (code, out, messages) = p.run(description, &procedure);
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\nCALL 00000\n0002\nBYTES\n"), "{messages}");
}

/// A compiled program does not execute the programs of OpenTP1 yet: with `[opentp1]` it does not
/// start, while `cobaltite run` runs the same program (PCBL0124).
#[test]
fn compiled_programs_refuse_opentp1_pcbl0124() {
    let p = Place::new("compiled");
    let (code, out, messages) = p.run(TRANSACTIONS, &rpc1("OPEN", "OPEN"));
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\n"), "{messages}");
    let options = match native::options() {
        Ok(o) => o,
        Err(why) => {
            eprintln!("Skipped: {why}.");
            return;
        }
    };
    let compiled = p.command(&["compile", "--preprocess", "--dialect", "MF"]).args(options).args(["main.cbl", "-o", "h"]).output().unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    let run = Command::new(p.0.join("h")).env("COBALTITE_INPUT", p.0.join("in.toml")).current_dir(&p.0).stdin(Stdio::null()).output().unwrap();
    let (code, out, messages) = shown(run);
    assert!(code != 0 && out.is_empty() && messages.contains("not supported: [opentp1] in the description of a compiled program"), "{code} {out}\n{messages}");
}

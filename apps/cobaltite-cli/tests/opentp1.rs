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
///   OPEN which failed also CALL, CBLDCLOG and MAINLOOP, as it was called (PCBL0114, PCBL0073,
///   PCBL0129);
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
        ("UTP001", TRANSACTIONS, &failed, MAINLOOP.into(), what("CBLDCRSV", "MAINLOOP", "PCBL0129", without)),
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
        ("[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\n", "the service S of the group G needs answer, answer-hex, status or program"),
        ("[opentp1]\n[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nanswer = \"A\"\nstatus = \"00307\"\n", "a service has one of answer, answer-hex, status and program"),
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

// -- service programs of an SPP -----------------------------------------------

/// A service program with the four data areas of PCBL0030: A, its length B, the answer C, which has
/// 20 bytes, and its length D; with the areas of [`AREAS`] and a counter.
fn service(name: &str, procedure: &str) -> String {
    service_with(name, "PROCEDURE DIVISION USING L-IN L-LEN L-OUT L-ROOM.\n", procedure)
}

fn service_with(name: &str, header: &str, procedure: &str) -> String {
    let linkage = "01 L-IN.\n   02 A PIC X(20).\n01 L-LEN.\n   02 B PIC S9(9) COMP.\n01 L-OUT.\n   02 C PIC X(20).\n01 L-ROOM.\n   02 D PIC S9(9) COMP.\n";
    fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9(4) VALUE 0.\n{AREAS}LINKAGE SECTION.\n{linkage}{header}{procedure}    EXIT PROGRAM.\n"))
}

/// Puts an answer of two bytes, so that the service ends normally.
const OK: &str = "    MOVE 'OK' TO C(1:2)\n    MOVE 2 TO D\n";

/// `[opentp1]` with services of service programs: (group, service, PROGRAM-ID).
fn programs(all: &[(&str, &str, &str)]) -> String {
    let services: String = all.iter().map(|(g, n, p)| format!("[[opentp1.services]]\ngroup = \"{g}\"\nname = \"{n}\"\nprogram = \"{p}\"\n")).collect();
    format!("{TRANSACTIONS}{services}")
}

/// CBLDCRPC('CALL    ') of a service with C and I, which displays the status code and, if it is 00000, the answer.
fn call(group: &str, name: &str, c: u32, i: u32, label: &str) -> String {
    format!(
        "    MOVE '{group}' TO RPC-GROUP\n    MOVE '{name}' TO RPC-SERVICE\n    MOVE {c} TO RPC-C\n    MOVE {i} TO OUT-LEN\n    MOVE SPACES TO OUT-DATA\n{}    MOVE OUT-LEN TO SHOW-LEN\n    DISPLAY '  ' SHOW-LEN ' [' OUT-DATA ']'\n",
        rpc("CALL", label)
    )
}

impl Place {
    /// Runs `main.cbl` with the programs of `others`, each in a file of its own.
    fn run_programs(&self, options: &[&str], description: &str, procedure: &str, others: &[String]) -> (i32, String, String) {
        let names: Vec<String> = (0..others.len()).map(|i| format!("p{i}.cbl")).collect();
        others.iter().zip(&names).for_each(|(text, name)| self.write(name, text));
        self.write("in.toml", description);
        self.write("main.cbl", &program(procedure));
        let arguments: Vec<&str> = RUN[..1].iter().chain(options).chain(&RUN[1..]).copied().chain(names.iter().map(String::as_str)).collect();
        shown(self.command(&arguments).output().unwrap())
    }
}

/// CBLDCRPC('CALL    ') of a service with `program` executes its service program (PCBL0030; the
/// service name and the entry point, PCBL0011): it gets the input, its length and the length which
/// the client gave for the answer, and its answer and length go back into data names J and I
/// (PCBL0114). D above I gives 00309, D below 1 00319, and then I and J keep their values. With
/// C = 1 (or 33) it is executed too, I is ignored, also 0 or above 1 MB (PCBL0114, (1)), and I and J
/// are not set. The chain of C = 4 goes on with 4 and ends
/// with 0. EXIT PROGRAM and GOBACK come back, and what the program gives back is not looked at.
#[test]
fn service_programs_are_called_pcbl0030_pcbl0114_pcbl0011() {
    let p = Place::new("spp");
    let show = "    MOVE B TO SHOW-LEN\n    DISPLAY 'GREET GETS ' A(1:B) ' ' SHOW-LEN\n    MOVE D TO SHOW-LEN\n    DISPLAY 'ROOM ' SHOW-LEN\n";
    let greet = service("GREETPGM", &format!("{show}    MOVE 'HELLO' TO C(1:5)\n    MOVE 5 TO D\n    MOVE 9 TO RETURN-CODE\n"));
    let long = service("LONGPGM", "    MOVE 11 TO D\n    GOBACK\n");
    let empty = service("EMPTYPGM", "    MOVE 0 TO D\n");
    let quiet = service("QUIETPGM", "    DISPLAY 'QUIET GETS ' A(1:B)\n");
    let description = programs(&[("G", "GREET", "GREETPGM"), ("G", "LONG", "LONGPGM"), ("G", "EMPTY", "EMPTYPGM"), ("G", "QUIET", "quietpgm")]);
    let procedure = [
        rpc1("OPEN", "OPEN"),
        call("G", "GREET", 0, 10, "GREET"),
        call("G", "LONG", 0, 10, "LONG"),
        call("G", "EMPTY", 0, 10, "EMPTY"),
        call("G", "QUIET", 1, 10, "QUIET"),
        call("G", "QUIET", 1, 0, "QUIET I 0"),
        call("G", "QUIET", 33, 2000000, "QUIET 33"),
        call("G", "GREET", 0, 0, "I 0"),
        call("G", "GREET", 4, 9, "CHAINED"),
        call("G", "GREET", 4, 8, "CHAINED"),
        call("G", "GREET", 0, 7, "ENDS"),
        call("G", "GREET", 32, 6, "AFTER"),
        "    MOVE RETURN-CODE TO SHOW-LEN\n    DISPLAY 'RETURN-CODE ' SHOW-LEN\n    MOVE 0 TO RPC-C\n".into(),
        rpc1("CLOSE", "CLOSE"),
    ]
    .concat();
    let (code, out, messages) = p.run_programs(&[], &description, &procedure, &[greet, long, empty, quiet]);
    let greeted = |label: &str, room: u32| format!("GREET GETS WORLD 0005\nROOM {room:04}\n{label} 00000\n  0005 [HELLO     ]\n");
    let expected = format!(
        "OPEN 00000\n{}LONG 00309\n  0010 [          ]\nEMPTY 00319\n  0010 [          ]\nQUIET GETS WORLD\nQUIET 00000\n  0010 [          ]\nQUIET GETS WORLD\nQUIET I 0 00000\n  0000 [          ]\nQUIET GETS WORLD\nQUIET 33 00000\n  0000 [          ]\nI 0 00301\n  0000 [          ]\n{}{}{}{}RETURN-CODE 0000\nCLOSE 00000\n",
        greeted("GREET", 10),
        greeted("CHAINED", 9),
        greeted("CHAINED", 8),
        greeted("ENDS", 7),
        greeted("AFTER", 6)
    );
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
}

/// A service group is a process of its own (PCBL0114, (9)): a program which the client and the
/// service program both call has storage of its own in each, and so have EXTERNAL records. In the
/// process the storage stays from one service to the next, but that of an INITIAL program does not
/// (PCBL0030); another group is another process. The lengths can be COMP-5 too, and the program can
/// use the addresses of its data areas. The main program of the group is not executed, which the
/// messages of the run say where the process starts (PCBL0029).
#[test]
fn service_groups_are_processes_of_their_own_pcbl0030_pcbl0114_pcbl0029() {
    let p = Place::new("processes");
    let count = "    ADD 1 TO N\n    DISPLAY 'COUNT ' N\n";
    let shared = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. SHARED.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 M PIC 9(4) VALUE 0.\n01 X PIC 9(4) EXTERNAL.\nPROCEDURE DIVISION.\n    IF M = 0 MOVE 0 TO X END-IF\n    ADD 1 TO M X\n    DISPLAY 'SHARED ' M ' ' X\n    EXIT PROGRAM.\n");
    let one = service("ONE", &format!("{count}    CALL 'SHARED'\n{OK}"));
    let two = service("TWO IS INITIAL", &format!("{count}    CALL 'SHARED'\n{OK}")).replace("D PIC S9(9) COMP.", "D PIC S9(9) COMP-5.").replace("B PIC S9(9) COMP.", "B PIC S9(9) COMP-5.");
    let three = service("THREE", &format!("    CALL 'SHARED'\n    IF ADDRESS OF L-IN = NULL DISPLAY 'NULL' END-IF\n    DISPLAY 'IN ' A(1:B)\n{OK}"));
    let description = programs(&[("G", "ONE", "ONE"), ("G", "TWO", "TWO"), ("H", "THREE", "THREE")]);
    let procedure = [
        rpc1("OPEN", "OPEN"),
        "    CALL 'SHARED'\n    CALL 'SHARED'\n".into(),
        call("G", "ONE", 0, 10, "ONE"),
        call("G", "ONE", 0, 10, "ONE"),
        call("G", "TWO", 0, 10, "TWO"),
        call("G", "TWO", 0, 10, "TWO"),
        call("H", "THREE", 0, 10, "THREE"),
        call("H", "THREE", 0, 10, "THREE"),
        "    CALL 'SHARED'\n".into(),
    ]
    .concat();
    let (code, out, messages) = p.run_programs(&[], &description, &procedure, &[shared, one, two, three]);
    let ok = |n: &str| format!("{n} 00000\n  0002 [OK        ]\n");
    let expected = format!(
        "OPEN 00000\nSHARED 0001 0001\nSHARED 0002 0002\nCOUNT 0001\nSHARED 0001 0001\n{}COUNT 0002\nSHARED 0002 0002\n{}COUNT 0001\nSHARED 0003 0003\n{}COUNT 0001\nSHARED 0004 0004\n{}SHARED 0001 0001\nIN WORLD\n{}SHARED 0002 0002\nIN WORLD\n{}SHARED 0003 0003\n",
        ok("ONE"),
        ok("ONE"),
        ok("TWO"),
        ok("TWO"),
        ok("THREE"),
        ok("THREE")
    );
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
    // Once for each process: its main program, which can initialize it (PCBL0029), is not executed.
    let starts = |group: &str| format!("OpenTP1: the process of the service group {group} starts without its main program: what that does before CBLDCRSV('MAINLOOP') (PCBL0029) is not executed");
    let told: Vec<&str> = messages.lines().filter(|l| l.starts_with("OpenTP1: ")).collect();
    assert_eq!(told, [starts("G"), starts("H")], "{messages}");
}

/// The process of a service group (PCBL0114, (9)) has files of its own: the service program and the
/// client both have the same program, which opens a file for each; the one of the process stays open
/// from one service to the next and is closed at the end of the run. A length above 1 MB gives 00319
/// (PCBL0114).
#[test]
fn service_groups_have_files_of_their_own_pcbl0114() {
    let p = Place::new("process-files");
    let writes = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. WRITES.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO DYNAMIC F-NAME\n        ORGANIZATION SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(8).\nWORKING-STORAGE SECTION.\n01 M PIC 9 VALUE 0.\n01 F-NAME PIC X(10).\nLINKAGE SECTION.\n01 WHO PIC X(8).\nPROCEDURE DIVISION USING WHO.\n    IF M = 0\n        MOVE WHO TO F-NAME\n        OPEN OUTPUT F\n    END-IF\n    ADD 1 TO M\n    MOVE WHO TO R\n    MOVE M TO R(8:1)\n    WRITE R\n    EXIT PROGRAM.\n");
    let uses = service("USESPGM", &format!("    CALL 'WRITES' USING BY CONTENT 'SERVER  '\n{OK}"));
    let huge = service("HUGEPGM", "    MOVE 1048577 TO D\n");
    let mine = "    CALL 'WRITES' USING BY CONTENT 'CLIENT  '\n";
    let to = call("G", "USES", 0, 10, "USES");
    let procedure = [&rpc1("OPEN", "OPEN"), mine, &to, mine, &to, &call("G", "HUGE", 0, 10, "HUGE")].concat();
    let (code, out, messages) = p.run_programs(&[], &(programs(&[("G", "USES", "USESPGM"), ("G", "HUGE", "HUGEPGM")]) + "[files]\nCLIENT = \"CLIENT\"\nSERVER = \"SERVER\"\n"), &procedure, &[writes, uses, huge]);
    let ok = "USES 00000\n  0002 [OK        ]\n";
    assert_eq!((code, out.as_str()), (0, format!("OPEN 00000\n{ok}{ok}HUGE 00319\n  0010 [          ]\n").as_str()), "{messages}");
    let had = |name: &str| std::fs::read_to_string(p.0.join(name)).unwrap().replace("\r\n", "\n");
    assert_eq!((had("CLIENT").as_str(), had("SERVER").as_str()), ("CLIENT 1CLIENT 2", "SERVER 1SERVER 2"));
}

/// A file which one process of the run has open (PCBL0114, (9)) is not opened by another unless both
/// only read it: each would have its own copy, and one would lose what the other wrote. The run is
/// refused at the OPEN, by whichever process and also for USING and GIVING of SORT. Closed files are there for
/// all, with what each wrote.
#[test]
fn processes_do_not_share_an_open_file_pcbl0114() {
    let p = Place::new("shared-file");
    let store = fixed(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. STORE.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'STORE' ORGANIZATION INDEXED\n        ACCESS DYNAMIC RECORD KEY K FILE STATUS S.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n   02 K PIC X(2).\n   02 V PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nLINKAGE SECTION.\n01 ACT.\n   02 ACT-V PIC X(4).\n   02 ACT-K PIC X(2).\n\
         PROCEDURE DIVISION USING ACT.\n    EVALUATE ACT-V\n        WHEN 'MAKE' OPEN OUTPUT F\n        WHEN 'UPDT' OPEN I-O F\n        WHEN 'LOOK' OPEN INPUT F\n        WHEN 'SHUT' CLOSE F\n        WHEN 'ADDS'\n            MOVE ACT-K TO K\n            MOVE 'DATA' TO V\n            WRITE R\n        WHEN 'FIND'\n            MOVE ACT-K TO K\n            READ F\n    END-EVALUATE\n    DISPLAY ACT-V ' ' ACT-K ' ' S\n    EXIT PROGRAM.\n",
    );
    let sorter = fixed(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. SORTER.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FROM-F ASSIGN TO 'STORE'.\n    SELECT TO-F ASSIGN TO 'SORTED'.\n    SELECT W ASSIGN TO 'WORK'.\n\
         DATA DIVISION.\nFILE SECTION.\nFD FROM-F.\n01 FROM-R PIC X(6).\nFD TO-F.\n01 TO-R PIC X(6).\nSD W.\n01 W-R PIC X(6).\nPROCEDURE DIVISION.\n    SORT W ON ASCENDING KEY W-R USING FROM-F GIVING TO-F.\n    EXIT PROGRAM.\n",
    );
    let serves = service("SERVES", &format!("    MOVE A(1:6) TO WS-NAME\n    CALL 'STORE' USING WS-NAME\n{OK}"));
    let sorts = service("SORTS", &format!("    CALL 'SORTER'\n{OK}"));
    let other_way = sorter.replace("'STORE'", "'FROM'").replace("'SORTED'", "'STORE'").replace("SORTER.", "SORTER2.").replace("'FROM'", "'SORTED'");
    let keeps = service("KEEPS", &format!("    CALL 'SORTER2'\n{OK}"));
    p.write("SORTED", "ABCDEF");
    let description = programs(&[("G", "STORE", "SERVES"), ("G", "SORT", "SORTS"), ("G", "KEEP", "KEEPS"), ("H", "STORE", "SERVES")]) + "[files]\nSTORE = \"STORE\"\nSORTED = \"SORTED\"\nWORK = \"WORK\"\n";
    let others = [store, sorter, serves, sorts, other_way, keeps];
    let mine = |act: &str| format!("    MOVE '{act}' TO WS-NAME\n    CALL 'STORE' USING WS-NAME\n");
    let theirs = |group: &str, act: &str| format!("    MOVE '{act}' TO IN-DATA\n    MOVE 6 TO IN-LEN\n{}", call(group, "STORE", 0, 10, group));
    let made = [rpc1("OPEN", "OPEN"), mine("MAKE--"), mine("ADDSA1"), mine("SHUT--")].concat();
    let start = "OPEN 00000\nMAKE -- 00\nADDS A1 00\nSHUT -- 00\n";
    // One after the other, and both reading at once.
    let steps = [("G", "UPDT--"), ("G", "ADDSB1"), ("G", "SHUT--"), ("", "UPDT--"), ("", "ADDSA2"), ("", "SHUT--"), ("G", "LOOK--"), ("", "LOOK--"), ("H", "LOOK--"), ("", "FINDB1"), ("G", "FINDA2"), ("H", "FINDA1"), ("G", "SHUT--"), ("H", "SHUT--"), ("", "SHUT--")];
    let procedure: String = steps.iter().map(|(g, act)| if g.is_empty() { mine(act) } else { theirs(g, act) }).collect();
    let expected: String = steps
        .iter()
        .map(|(g, act)| {
            let done = format!("{} {} 00\n", &act[..4], &act[4..]);
            if g.is_empty() { done } else { format!("{done}{g} 00000\n  0002 [OK        ]\n") }
        })
        .collect();
    let (code, out, messages) = p.run_programs(&[], &description, &(made.clone() + &procedure), &others);
    assert_eq!((code, out), (0, format!("{start}{expected}")), "{messages}");
    let (run, g) = ("the run itself", "the process of the service group G");
    for (first, last, file, holder) in [
        (mine("UPDT--"), theirs("G", "UPDT--"), "F", run),
        (mine("UPDT--"), theirs("G", "LOOK--"), "F", run),
        (mine("LOOK--"), theirs("G", "UPDT--"), "F", run),
        (mine("LOOK--"), theirs("G", "MAKE--"), "F", run),
        (theirs("G", "UPDT--"), mine("UPDT--"), "F", g),
        (theirs("G", "LOOK--"), mine("UPDT--"), "F", g),
        (theirs("G", "UPDT--"), theirs("H", "UPDT--"), "F", g),
        (mine("UPDT--"), call("G", "SORT", 0, 10, "SORT"), "FROM-F", run),
        (mine("LOOK--"), call("G", "KEEP", 0, 10, "KEEP"), "TO-F", run),
    ] {
        let (code, out, messages) = p.run_programs(&[], &description, &format!("{made}{first}    DISPLAY 'BEFORE'\n{last}"), &others);
        assert!(code != 0 && out.ends_with("BEFORE\n"), "{code} {out}\n{messages}");
        assert!(messages.contains(&format!("not supported: opening {file} (")) && messages.contains(&format!("a file which {holder} has open: processes of the run (PCBL0114, (9)) can have the same file open only if all of them read it")), "{holder}\n{messages}");
    }
}

/// A service program is a branch of the client's transaction (PCBL0030): INFO gives 00001, and
/// BEGIN (PCBL0139), C-COMMIT (PCBL0140), C-ROLL (PCBL0141) and U-COMMIT (PCBL0144) 00905, as it is
/// not the root branch. U-ROLL gives 00000 there, leaves it in the transaction and makes that only
/// roll back (PCBL0145), so that the client's commit gives 00902; also from a service which a
/// service calls, and for an answer which gives 00326 (PCBL0114, (8)). With 32 added, or without a
/// transaction of the client, the service is outside, and can have a transaction of its own; of a
/// group without the transaction attribute it is outside too, and CBLDCTRN is the point UTP003.
#[test]
fn service_programs_in_transactions_pcbl0030_pcbl0114_pcbl0139_pcbl0140_pcbl0141_pcbl0144_pcbl0145() {
    let p = Place::new("branches");
    let all = service("ALLPGM", &[trn("INFO", " INFO"), trn("BEGIN", " BEGIN"), trn("C-COMMIT", " C-COMMIT"), trn("C-ROLL", " C-ROLL"), trn("U-COMMIT", " U-COMMIT"), OK.into()].concat());
    let roll = service("ROLLPGM", &[trn("U-ROLL", " U-ROLL"), trn("INFO", " INFO"), OK.into()].concat());
    let nest = service("NESTPGM", &[call("H", "ROLL", 0, 10, " ROLL"), OK.into()].concat());
    let own = service("OWNPGM", &[trn("INFO", " INFO"), trn("BEGIN", " BEGIN"), trn("U-ROLL", " U-ROLL"), trn("INFO", " INFO"), OK.into()].concat());
    let long = service("LONGPGM", "    MOVE 11 TO D\n");
    let plain = service("PLAINPGM", &format!("    DISPLAY ' PLAIN'\n    MOVE 11 TO D\n"));
    let description = programs(&[("G", "ALL", "ALLPGM"), ("H", "ROLL", "ROLLPGM"), ("G", "NEST", "NESTPGM"), ("G", "OWN", "OWNPGM"), ("G", "LONG", "LONGPGM"), ("P", "PLAIN", "PLAINPGM")])
        .replace("program = \"PLAINPGM\"", "program = \"PLAINPGM\"\natomic-update = false");
    let ok = "  0002 [OK        ]\n";
    let own_transaction = " INFO 00000\n BEGIN 00000\n U-ROLL 00000\n INFO 00000\n";
    let steps = [
        (rpc1("OPEN", "OPEN"), "OPEN 00000\n".to_string()),
        (call("G", "OWN", 0, 10, "OWN"), format!("{own_transaction}OWN 00000\n{ok}")),
        (trn("BEGIN", "BEGIN"), "BEGIN 00000\n".into()),
        (call("G", "ALL", 0, 10, "ALL"), format!(" INFO 00001\n BEGIN 00905\n C-COMMIT 00905\n C-ROLL 00905\n U-COMMIT 00905\nALL 00000\n{ok}")),
        (trn("INFO", "INFO"), "INFO 00001\n".into()),
        (call("G", "OWN", 32, 10, "OWN"), format!("{own_transaction}OWN 00000\n{ok}")),
        (call("P", "PLAIN", 0, 10, "PLAIN"), " PLAIN\nPLAIN 00309\n  0010 [          ]\n".into()),
        (trn("C-COMMIT", "C-COMMIT"), "C-COMMIT 00000\n".into()),
        (call("H", "ROLL", 0, 10, "ROLL"), format!(" U-ROLL 00000\n INFO 00001\nROLL 00000\n{ok}")),
        (trn("C-COMMIT", "C-COMMIT"), "C-COMMIT 00902\n".into()),
        (call("G", "NEST", 0, 10, "NEST"), format!(" U-ROLL 00000\n INFO 00001\n ROLL 00000\n{ok}NEST 00000\n{ok}")),
        (trn("C-COMMIT", "C-COMMIT"), "C-COMMIT 00902\n".into()),
        (call("G", "LONG", 0, 10, "LONG"), "LONG 00326\n  0010 [          ]\n".into()),
        (trn("U-COMMIT", "U-COMMIT"), "U-COMMIT 00902\n".into()),
    ];
    let (procedure, expected): (String, String) = steps.iter().map(|(p, e)| (p.as_str(), e.as_str())).unzip();
    let (code, out, messages) = p.run_programs(&[], &description, &procedure, &[all, roll, nest, own, long, plain]);
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
    let without = service("PLAINPGM", &trn("BEGIN", " BEGIN"));
    let description = programs(&[("P", "PLAIN", "PLAINPGM")]).replace("program = ", "atomic-update = false\nprogram = ");
    let (code, out, messages) = p.run_programs(&[], &description, &(rpc1("OPEN", "OPEN") + &call("P", "PLAIN", 0, 10, "PLAIN")), &[without]);
    assert!(code != 0 && out == "OPEN 00000\n" && messages.contains("(UTP003 "), "{code} {out}\n{messages}");
}

/// Locks belong to the global transaction (PCBL0069): a branch has those of its client, and its
/// own stay for the client. A service outside the transaction contends with the client which called
/// it: with NOWAIT 00450, unless both only read ('PR'); with WAIT the run cannot tell when the
/// time of the lock service is over, and refuses.
#[test]
fn locks_of_service_programs_pcbl0069_pcbl0071() {
    let p = Place::new("branch-locks");
    let branch = service("BRANCHPG", &[lck("RELNAME", "LCK-NAME", " RELNAME R1"), "    MOVE 'R2' TO LG-NAME\n".into(), lck("GET", "LCK-GET", " GET R2"), OK.into()].concat());
    let other = |wait: &str| {
        let get = [trn("BEGIN", " BEGIN"), "    MOVE 'R2' TO LG-NAME\n".into(), lck("GET", "LCK-GET", " GET R2"), "    MOVE 'R3' TO LG-NAME\n    MOVE 'PR' TO LG-MODE\n".into(), lck("GET", "LCK-GET", " GET R3 PR")];
        service("OTHERPGM", &[format!("    MOVE '{wait}' TO LG-WAIT\n"), get.concat(), trn("U-COMMIT", " U-COMMIT"), OK.into()].concat())
    };
    let description = programs(&[("G", "BRANCH", "BRANCHPG"), ("H", "OTHER", "OTHERPGM")]);
    let procedure = [
        rpc1("OPEN", "OPEN"),
        trn("BEGIN", "BEGIN"),
        lck("GET", "LCK-GET", "GET R1"),
        "    MOVE 'R3' TO LG-NAME\n    MOVE 'PR' TO LG-MODE\n".into(),
        lck("GET", "LCK-GET", "GET R3 PR"),
        call("G", "BRANCH", 0, 10, "BRANCH"),
        call("H", "OTHER", 32, 10, "OTHER"),
        "    MOVE 'R2' TO LN-NAME\n".into(),
        lck("RELNAME", "LCK-NAME", "RELNAME R2"),
        trn("U-COMMIT", "U-COMMIT"),
    ]
    .concat();
    let start = "OPEN 00000\nBEGIN 00000\nGET R1 00000\nGET R3 PR 00000\n RELNAME R1 00000\n GET R2 00000\nBRANCH 00000\n  0002 [OK        ]\n BEGIN 00000\n";
    let (code, out, messages) = p.run_programs(&[], &description, &procedure, &[branch.clone(), other("NOWAIT")]);
    let expected = format!("{start} GET R2 00450\n GET R3 PR 00000\n U-COMMIT 00000\nOTHER 00000\n  0002 [OK        ]\nRELNAME R2 00000\nU-COMMIT 00000\n");
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
    let (code, out, messages) = p.run_programs(&[], &description, &procedure, &[branch, other("WAIT")]);
    assert!(code != 0 && out == start && messages.contains("waits for a resource which a transaction of a UAP that called this service program has locked"), "{code} {out}\n{messages}");
}

/// The run has one process for a service group (parallel_count = 1 where nothing sets it, DEFI0133 of
/// 3000-3-D52-C0), and refuses a CALL which needs another, before the service is executed: one from
/// the group itself (PROG0044 of 3000-3-D51-A0); one which is not part of the chained RPC which
/// keeps the process (PROG0043); one in a transaction which keeps it, after RPC without an answer
/// or after a service with two branches of its own (PROG0062, PROG0063). The end of the
/// transaction frees it.
#[test]
fn one_process_for_a_service_group_defi0133_prog0043_prog0044_prog0062() {
    let p = Place::new("occupied");
    let ok = service("OKPGM", &format!("    DISPLAY 'OK'\n    IF D > 0\n{OK}    END-IF\n"));
    let quiet = service("QUIETPGM", "    DISPLAY 'QUIET'\n");
    let again = service("AGAINPGM", &(call("G", "OK", 0, 10, " AGAIN") + OK));
    let two = service("TWOPGM", &[call("H", "OK2", 0, 10, " ONE"), call("H", "OK2", 0, 10, " TWO"), OK.into()].concat());
    let ok2 = service("OK2PGM", OK);
    let to_h = service("TOHPGM", &(call("H", "OK2", 0, 10, " TO H") + OK));
    // A chained RPC outside the transaction, which a CALL in it ends: that is a branch, and the next another.
    let mix = service("MIXPGM", &[call("H", "OK2", 36, 10, " OUTSIDE"), call("H", "OK2", 0, 10, " ONE"), call("H", "OK2", 0, 10, " TWO"), OK.into()].concat());
    let description = programs(&[("G", "OK", "OKPGM"), ("G", "QUIET", "QUIETPGM"), ("G", "AGAIN", "AGAINPGM"), ("G", "TWO", "TWOPGM"), ("H", "OK2", "OK2PGM"), ("G", "TOH", "TOHPGM"), ("G", "MIX", "MIXPGM")]);
    let others = [ok, quiet, again, two, ok2, to_h, mix];
    let open = rpc1("OPEN", "OPEN");
    let begin = trn("BEGIN", "BEGIN");
    let (executes, chain) = ("the one which it has executes a service program (PROG0044)", "a chained RPC keeps it (PROG0043)");
    let transaction = "it is part of a transaction until that ends (PROG0062)";
    for (first, last, service, why) in [
        (String::new(), call("G", "AGAIN", 0, 10, "LAST"), "OK of the group G", executes),
        (call("G", "OK", 4, 10, "CHAIN"), call("G", "OK", 32, 10, "LAST"), "OK of the group G", chain),
        (call("G", "OK", 4, 10, "CHAIN") + &begin, call("G", "OK", 4, 10, "LAST"), "OK of the group G", chain),
        (call("H", "OK2", 4, 10, "CHAIN"), call("G", "TOH", 0, 10, "LAST"), "OK2 of the group H", chain),
        (begin.clone() + &call("G", "QUIET", 1, 10, "QUIET"), call("G", "OK", 0, 10, "LAST"), "OK of the group G", transaction),
        (begin.clone() + &call("G", "TWO", 0, 10, "TWO"), call("G", "OK", 0, 10, "LAST"), "OK of the group G", transaction),
        // The CALLs of a chained RPC are one branch, which has the branches made by all of them (PROG0062, 2.3.4 (4)).
        (begin.clone() + &call("G", "TOH", 4, 10, "CHAIN") + &call("G", "TOH", 0, 10, "ENDS"), call("G", "OK", 0, 10, "LAST"), "OK of the group G", transaction),
        (begin.clone() + &call("G", "MIX", 0, 10, "MIX"), call("G", "OK", 0, 10, "LAST"), "OK of the group G", transaction),
    ] {
        let (code, out, messages) = p.run_programs(&[], &description, &format!("{open}{first}    DISPLAY 'BEFORE'\n{last}"), &others);
        let text = format!("not supported: the service {service} needs another process of its service group, as {why}: the run has one process for a service group, parallel_count = 1");
        assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains(&text), "{text}\n{code} {out}\n{messages}");
    }
    // RPC without an answer does not need another process, but the run executes it only at the CALL (PCBL0114, (1)).
    let last = call("G", "QUIET", 1, 10, "LAST");
    for (first, why) in [(call("G", "OK", 4, 10, "CHAIN"), chain), (begin.clone() + &call("G", "QUIET", 1, 10, "QUIET"), transaction)] {
        let (code, out, messages) = p.run_programs(&[], &description, &format!("{open}{first}    DISPLAY 'BEFORE'\n{last}"), &others);
        let text = format!("not supported: the service QUIET of the group G cannot be executed at the CALL, as {why}: RPC without an answer comes back at once (PCBL0114, (1))");
        assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains(&text), "{text}\n{code} {out}\n{messages}");
    }
    // Two CALLs which are no chain are two branches with one each, so that each frees the process.
    let apart = [open.clone(), begin.clone(), call("G", "TOH", 0, 10, "FIRST"), call("G", "TOH", 0, 10, "SECOND"), call("G", "OK", 0, 10, "LAST")].concat();
    let (code, out, messages) = p.run_programs(&[], &description, &apart, &others);
    let ok = "  0002 [OK        ]\n";
    let expected = format!("OPEN 00000\nBEGIN 00000\n TO H 00000\n{ok}FIRST 00000\n{ok} TO H 00000\n{ok}SECOND 00000\n{ok}OK\nLAST 00000\n{ok}");
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
    let freed = [open, begin, call("G", "QUIET", 1, 10, "QUIET"), trn("C-COMMIT", "C-COMMIT"), call("G", "OK", 36, 10, "CHAIN"), trn("U-COMMIT", "U-COMMIT"), call("G", "OK", 32, 10, "FREE")].concat();
    let (code, out, messages) = p.run_programs(&[], &description, &freed, &others);
    let ok = "  0002 [OK        ]\n";
    let expected = format!("OPEN 00000\nBEGIN 00000\nQUIET\nQUIET 00000\n  0010 [          ]\nC-COMMIT 00000\nOK\nCHAIN 00000\n{ok}U-COMMIT 00000\nOK\nFREE 00000\n{ok}");
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
}

/// The requests for the services of [`MAINLOOP`].
const REQUESTS_OF_G: &str = "[[opentp1.requests]]\ngroup = \"G\"\nname = \"GREET\"\ninput = \"SATO\"\nanswer-length = 10\n\
    [[opentp1.requests]]\ngroup = \"G\"\nname = \"GREET\"\ninput-hex = \"5355\"\nanswer-length = 4\nin-transaction = true\n\
    [[opentp1.requests]]\ngroup = \"G\"\nname = \"ROLL\"\ninput = \"X\"\nanswer-length = 10\nin-transaction = true\n\
    [[opentp1.requests]]\ngroup = \"G\"\nname = \"ROLL\"\ninput = \"X\"\nno-answer = true\n";

const MAINLOOP: &str = "    MOVE 'MAINLOOP' TO ADM-CODE\n    CALL 'CBLDCRSV' USING ADM-AREA\n    DISPLAY 'MAINLOOP ' ADM-STATUS\n";

/// CBLDCRSV('MAINLOOP') (PCBL0129) of the main program of an SPP (PCBL0029): the service programs of
/// the requests of the description are executed in their order, in the process of the main program,
/// whose storage and that of what it called they share; then it gives 00000. What each request gives
/// its client goes to the messages: 00000 with the answer, or 00326 as part of its transaction
/// (PCBL0114). 00302 before OPEN and when it is called again, 00301 for C not 0 and for a request
/// code which is none. Without requests it comes back at once.
#[test]
fn main_loop_pcbl0129_pcbl0029_pcbl0030() {
    let p = Place::new("mainloop");
    let greet = service("GREETPGM", "    ADD 1 TO N\n    MOVE B TO SHOW-LEN\n    DISPLAY 'GREET ' N ' ' A(1:B) ' ' SHOW-LEN\n    MOVE 'HELLO' TO C(1:4)\n    MOVE X'01' TO C(4:1)\n    MOVE 5 TO D\n    IF N = 1\n        MOVE 'HELLO' TO C(1:5)\n    END-IF\n    CALL 'COUNTER'\n");
    let roll = service("ROLLPGM", &[trn("INFO", " INFO"), trn("U-ROLL", " U-ROLL"), "    IF LOG-LEN = 5\n        MOVE 6 TO LOG-LEN\n        MOVE X'00FF' TO C(1:2)\n        MOVE 2 TO D\n    END-IF\n".into()].concat());
    let counter = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. COUNTER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 M PIC 9(4) VALUE 0.\nPROCEDURE DIVISION.\n    ADD 1 TO M\n    DISPLAY 'COUNTER ' M\n    EXIT PROGRAM.\n");
    let services = programs(&[("G", "GREET", "GREETPGM"), ("G", "ROLL", "ROLLPGM")]);
    let procedure = [
        MAINLOOP.to_string(),
        rpc1("OPEN", "OPEN"),
        "    MOVE 1 TO ADM-Z\n".into(),
        MAINLOOP.into(),
        "    MOVE 0 TO ADM-Z\n    MOVE 'XX' TO ADM-CODE\n    CALL 'CBLDCRSV' USING ADM-AREA\n    DISPLAY 'XX ' ADM-STATUS\n    CALL 'COUNTER'\n".into(),
        MAINLOOP.into(),
        MAINLOOP.into(),
        "    CALL 'COUNTER'\n    MOVE RETURN-CODE TO SHOW-LEN\n    DISPLAY 'RETURN-CODE ' SHOW-LEN\n".into(),
        rpc1("CLOSE", "CLOSE"),
    ]
    .concat();
    let others = [greet, roll, counter];
    let (code, out, messages) = p.run_programs(&[], &format!("{services}{REQUESTS_OF_G}"), &procedure, &others);
    let start = "MAINLOOP 00302\nOPEN 00000\nMAINLOOP 00301\nXX 00301\nCOUNTER 0001\n";
    let expected = format!(
        "{start}GREET 0001 SATO 0004\nCOUNTER 0002\nGREET 0002 SU 0002\nCOUNTER 0003\n INFO 00001\n U-ROLL 00000\n INFO 00000\n U-ROLL 00905\nMAINLOOP 00000\nMAINLOOP 00302\nCOUNTER 0004\nRETURN-CODE 0000\nCLOSE 00000\n"
    );
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
    let told: Vec<&str> = messages.lines().filter(|l| l.starts_with("OpenTP1: ")).collect();
    let expected = [
        "OpenTP1: the service GREET of the group G gives its client 00000, 5 bytes: HELLO",
        "OpenTP1: the service GREET of the group G gives its client 00326, as data name D is 5 and data name I 4; the transaction can only roll back",
        "OpenTP1: the service ROLL of the group G gives its client 00000, 2 bytes: X\"00FF\"; the transaction can only roll back",
        "OpenTP1: the service ROLL of the group G gives its client no answer",
    ];
    assert_eq!(told, expected, "{messages}");
    let none = format!("{}{}", TRANSACTIONS, "requests = []\n");
    let (code, out, messages) = p.run_programs(&[], &none, &procedure, &others);
    assert_eq!((code, out.as_str()), (0, format!("{start}MAINLOOP 00000\nMAINLOOP 00302\nCOUNTER 0002\nRETURN-CODE 0000\nCLOSE 00000\n").as_str()), "{messages}");
}

/// What the run does not have for service programs is refused at the call, before the service is
/// executed: MAINLOOP without `requests` (PCBL0129); a CALL to the group which the run itself is
/// (PROG0044). A service program which fails ends the run, with its position there, and not with a
/// status code of a server which ended abnormally (PCBL0114, (3)), and so does it for RPC without an
/// answer.
#[test]
fn service_programs_refused_at_the_call_pcbl0129_pcbl0114_prog0044() {
    let p = Place::new("spp-refused");
    let ok = service("OKPGM", &format!("    DISPLAY 'SERVED'\n{OK}"));
    let sql = service("OKPGM", &format!("    DISPLAY 'SERVED'\n    IF N = 9\n        EXEC SQL COMMIT END-EXEC\n    END-IF\n{OK}"));
    let wrong = service("OKPGM", "    MOVE 'AB' TO OUT-DATA\n    MOVE 12 TO N\n    DISPLAY OUT-DATA(N:1)\n");
    let services = programs(&[("G", "OK", "OKPGM")]);
    let request = |more: &str| format!("{services}[[opentp1.requests]]\ngroup = \"G\"\nname = \"OK\"\ninput = \"X\"\nanswer-length = 10\n{more}");
    let open = rpc1("OPEN", "OPEN");
    let to_g = call("G", "OK", 0, 10, "OK");
    for (description, last, other, text) in [
        (services.clone(), MAINLOOP.to_string(), &ok, "CALL 'CBLDCRSV' with the request code 'MAINLOOP' (PCBL0129) gets the service requests of [[opentp1.requests]], which the description of the input does not have"),
        (request(""), to_g.clone(), &ok, "needs another process of its service group, as the run itself is the one which it has, by [[opentp1.requests]]"),
        (services.clone(), to_g, &wrong, "p0.cbl:"),
        (services.clone(), call("G", "OK", 1, 10, "OK"), &wrong, "p0.cbl:"),
        (request(""), MAINLOOP.into(), &wrong, "p0.cbl:"),
    ] {
        let (code, out, messages) = p.run_programs(&[], &description, &format!("{open}    DISPLAY 'BEFORE'\n{last}"), std::slice::from_ref(other));
        assert!(code != 0 && out == "OPEN 00000\nBEFORE\n" && messages.contains(text), "{text}\n{code} {out}\n{messages}");
    }
    // With requests outside a transaction, EXEC SQL is executed in the process of the run as without OpenTP1.
    let (code, out, messages) = p.run_programs(&[], &request(""), &format!("{open}{MAINLOOP}"), std::slice::from_ref(&sql));
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\nSERVED\nMAINLOOP 00000\n"), "{messages}");
}

/// What only the process of the run itself has is refused before anything is executed: with a service
/// program of another group, which is a process of its own (PCBL0114, (9)), EXEC SQL, EXEC CICS, EXEC
/// DLI or the communication module in any program of the run; and EXEC SQL with a request in the
/// transaction of its client, of which its database would be a part.
#[test]
fn service_programs_refused_before_the_run_pcbl0114() {
    let p = Place::new("spp-one-process");
    let ok = service("OKPGM", &format!("    DISPLAY 'SERVED'\n{OK}"));
    let services = programs(&[("G", "OK", "OKPGM")]);
    let joins = format!("{services}[[opentp1.requests]]\ngroup = \"G\"\nname = \"OK\"\ninput = \"X\"\nanswer-length = 10\nin-transaction = true\n");
    let sql = "PROCEDURE DIVISION.\n    EXEC SQL COMMIT END-EXEC.\n    GOBACK.\n";
    let own = |what: &str| format!("not supported: the service OK of the group G is executed by a process of its own (PCBL0114, (9)), which a run with {what} does not have yet; nothing was executed");
    let other = |body: &str| fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. OTHER.\n{body}"));
    for (dialect, description, body, text) in [
        ("MF", services.clone(), sql, own("EXEC SQL")),
        ("MF", services.clone(), "PROCEDURE DIVISION.\n    EXEC CICS RETURN END-EXEC.\n", own("EXEC CICS")),
        ("MF", services.clone(), "PROCEDURE DIVISION.\n    EXEC DLI TERM END-EXEC.\n    GOBACK.\n", own("EXEC DLI")),
        // Micro Focus does not have the communication module, and GnuCOBOL has it.
        ("GC", services.replacen("format = 1\n", "format = 1\nnow = 2026-12-26T03:00:00Z\n", 1) + "[communication]\nconfiguration = \"mcs.toml\"\n", "DATA DIVISION.\nCOMMUNICATION SECTION.\nCD CD-IN FOR INPUT\n    SYMBOLIC QUEUE IS Q-NAME MESSAGE COUNT IS Q-COUNT.\nPROCEDURE DIVISION.\n    ACCEPT CD-IN MESSAGE COUNT.\n    GOBACK.\n", own("the communication module")),
        ("MF", joins, sql, "not supported: the service OK of the group G as part of the transaction of its client in a run with EXEC SQL".into()),
    ] {
        p.write("mcs.toml", "format = 1\n[[queues]]\nname = \"Q\"\n");
        p.write("in.toml", &description);
        p.write("main.cbl", &program("    DISPLAY 'BEFORE'\n"));
        p.write("p0.cbl", &ok);
        p.write("p1.cbl", &other(body));
        let ran = p.command(&["run", "--preprocess", "--dialect", dialect, "--input", "in.toml", "main.cbl", "p0.cbl", "p1.cbl"]).output().unwrap();
        let (code, out, messages) = shown(ran);
        assert!(code != 0 && out.is_empty() && messages.contains(&text) && messages.contains("nothing was executed"), "{text}\n{code} {out}\n{messages}");
    }
}

/// A service program of the description which is not among the programs of the run, or with which the
/// run starts, ends the run before anything is executed (PCBL0030, PCBL0011).
#[test]
fn service_programs_are_checked_before_the_run_pcbl0030_pcbl0011() {
    let p = Place::new("spp-before");
    for (name, text) in [("NONE", "[[opentp1.services]] has the program NONE, which is not among the programs of the run"), ("MAIN", "[[opentp1.services]] has the program MAIN, with which the run starts, as a service program")] {
        let (code, out, messages) = p.run_programs(&[], &programs(&[("G", "S", name)]), "    DISPLAY 'BEFORE'\n", &[service("OKPGM", OK)]);
        assert!(code != 0 && out.is_empty() && messages.contains(text) && messages.contains("nothing was executed"), "{code} {out}\n{messages}");
    }
}

/// What the pages forbid a service program, or do not tell of it, is refused by default and at the
/// other levels, as no source may be measured for OpenTP1 and no choice is recorded:
/// - UTP006: STOP RUN, also in a program which it calls, with CALL and in MAINLOOP (PCBL0030, PCBL0129);
/// - UTP007: OPEN, CLOSE, COMPLETE and MAINLOOP from it (PCBL0030);
/// - UTP008, before the run: not the four data areas, one BY VALUE, or a length which is no
///   PIC S9(9) COMP (PCBL0030);
/// - UTP009: the input beyond B, the answer beyond what the client gave, and C and D for RPC without
///   an answer (PCBL0030);
/// - UTP010: C before it is set, by the program or as part of the answer (PCBL0030);
/// - UTP011: a transaction which it began and did not end (PCBL0030), and MAINLOOP in a transaction
///   of the main program (PCBL0129).
#[test]
fn points_of_service_programs_are_refused_at_every_level_utp006_to_utp011_pcbl0030_pcbl0129() {
    let p = Place::new("spp-points");
    let one = [("G", "S", "SVPGM")];
    let services = programs(&one);
    let request = format!("{services}[[opentp1.requests]]\ngroup = \"G\"\nname = \"S\"\ninput = \"WORLD\"\nanswer-length = 10\n");
    let open = rpc1("OPEN", "OPEN");
    let normal = call("G", "S", 0, 10, "CALL");
    let quiet = call("G", "S", 1, 10, "CALL");
    let s = |body: &str| vec![service("SVPGM", &format!("    DISPLAY 'IN'\n{body}"))];
    let stops = vec![service("SVPGM", "    DISPLAY 'IN'\n    CALL 'STOPS'\n"), fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. STOPS.\nPROCEDURE DIVISION.\n    STOP RUN.\n")];
    let form = |header: &str| vec![service_with("SVPGM", header, "")];
    let ends = "ends the run unit in a service program, which such a statement must not leave (PCBL0030)";
    let from = |program: &str, code: &str, page: &str| format!("CALL '{program}' with the request code '{code}' ({page}) from a service program, which cannot call it (PCBL0030)");
    let beyond = "a service program can use data name A only up to its length B";
    let not_set = "data name C of the service S of the group G (PROGRAM-ID SVPGM), the area for its answer, which it did not set (PCBL0030)";
    // The point, the description, the call, the other programs, what it says, and whether the service starts.
    let cases: Vec<(&str, &str, &str, Vec<String>, String, bool)> = vec![
        ("UTP006", &services, &normal, s("    STOP RUN\n"), format!("SVPGM {ends}"), true),
        ("UTP006", &services, &normal, stops.clone(), format!("STOPS {ends}"), true),
        ("UTP006", &request, MAINLOOP, s("    STOP RUN\n"), format!("SVPGM {ends}"), true),
        ("UTP007", &services, &normal, s(&rpc1("OPEN", "OPEN")), from("CBLDCRPC", "OPEN", "PCBL0124"), true),
        ("UTP007", &services, &normal, s(&rpc1("CLOSE", "CLOSE")), from("CBLDCRPC", "CLOSE", "PCBL0115"), true),
        ("UTP007", &services, &normal, s("    CALL 'CBLDCADM' USING ADM-AREA\n"), from("CBLDCADM", "COMPLETE", "PCBL0034"), true),
        ("UTP007", &request, MAINLOOP, s(MAINLOOP), from("CBLDCRSV", "MAINLOOP", "PCBL0129"), true),
        ("UTP008", &services, &normal, form("PROCEDURE DIVISION USING L-IN L-LEN L-OUT.\n"), "the service program SVPGM has 3 parameters, not the four data areas of its page".into(), false),
        ("UTP008", &services, &normal, form("PROCEDURE DIVISION USING L-IN BY VALUE B\n    BY REFERENCE L-OUT L-ROOM.\n").into_iter().map(|t| t.replace("       01 L-LEN.\n          02 B PIC", "       01 B PIC")).collect(), "the service program SVPGM has a parameter BY VALUE".into(), false),
        ("UTP008", &services, &normal, form("PROCEDURE DIVISION USING L-LEN L-IN L-OUT L-ROOM.\n"), "the service program SVPGM has L-IN, which does not start with a binary item of 4 bytes".into(), false),
        ("UTP008", &services, &normal, form("PROCEDURE DIVISION USING L-IN L-LEN L-OUT L-ROOM\n    RETURNING L-RET.\n").into_iter().map(|t| t.replace("       01 L-ROOM.\n", "       01 L-RET PIC S9(9) COMP.\n       01 L-ROOM.\n")).collect(), "the service program SVPGM has RETURNING".into(), false),
        // [MF] With the call convention 1024 the item of RETURNING is the first of the four (HHMXCHMIXL19).
        ("UTP008", &services, &normal, form("PROCEDURE DIVISION USING L-IN L-LEN L-OUT\n    RETURNING L-RET.\n").into_iter().map(|t| format!("      $SET DEFAULTCALLS\"1024\"\n{}", t.replace("       01 L-ROOM.\n", "       01 L-RET PIC S9(9) COMP.\n       01 L-ROOM.\n"))).collect(), "the service program SVPGM has RETURNING".into(), false),
        ("UTP009", &services, &normal, s("    DISPLAY A\n"), beyond.into(), true),
        ("UTP009", &services, &normal, s("    MOVE 'X' TO C\n"), beyond.into(), true),
        ("UTP009", &services, &quiet, s("    MOVE 1 TO D\n"), beyond.into(), true),
        ("UTP009", &request, MAINLOOP, s("    DISPLAY A\n"), beyond.into(), true),
        // The same where the program uses the addresses of its parameters.
        ("UTP009", &services, &normal, s("    IF ADDRESS OF L-IN = NULL DISPLAY 'NULL' END-IF\n    DISPLAY A\n"), beyond.into(), true),
        ("UTP009", &services, &quiet, s("    IF ADDRESS OF L-IN = NULL DISPLAY 'NULL' END-IF\n    MOVE 1 TO D\n"), beyond.into(), true),
        ("UTP010", &services, &normal, s("    DISPLAY C(1:1)\n"), not_set.into(), true),
        ("UTP010", &services, &normal, s("    MOVE 'AB' TO C(1:2)\n    MOVE 3 TO D\n"), not_set.into(), true),
        ("UTP011", &services, &normal, s(&(trn("BEGIN", "BEGIN").replace("    DISPLAY 'BEGIN ' TRN-STATUS\n", "") + OK)), "the service program of the service S of the group G (PROGRAM-ID SVPGM) comes back with a transaction which it began".into(), true),
        ("UTP011", &request, "    MOVE 'BEGIN' TO TRN-CODE\n    CALL 'CBLDCTRN' USING TRN-AREA\n    MOVE 'MAINLOOP' TO ADM-CODE\n    CALL 'CBLDCRSV' USING ADM-AREA\n", s(OK), "CALL 'CBLDCRSV' with the request code 'MAINLOOP' (PCBL0129) in a transaction, which no page tells of".into(), false),
    ];
    for (code, description, last, others, place, starts) in &cases {
        let point = cobaltite_rules::unspecified::registry().point(code).unwrap();
        for (level, asked) in [("", ""), ("unguaranteed", "; unguaranteed was asked, but no choice is recorded"), ("measured", "; measured was asked, but no source may be measured for OPENTP1")] {
            let rule = format!("{code}={level}");
            let options = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
            let (exit, out, messages) = p.run_programs(&options, description, &format!("{open}    DISPLAY 'BEFORE'\n{last}    DISPLAY 'AFTER'\n"), others);
            let shown = if *code == "UTP008" { "" } else if *starts { "OPEN 00000\nBEFORE\nIN\n" } else { "OPEN 00000\nBEFORE\n" };
            assert!(exit != 0 && out == shown, "{place} {level}:\n{exit} {out}\n{messages}");
            assert!(messages.contains(place.as_str()) && messages.contains(&format!("({code} {}, {}: ", point.name, point.class)) && messages.contains(&format!("web searches){asked}; no level accepts it")), "{place} {level}:\n{messages}");
        }
    }
}

/// What the description refuses of service programs and requests: one entry point for each service
/// (DEFI0138 of 3000-3-D52-D0), requests only for services with a program and for one service group
/// (PCBL0029), the lengths of data names G and I (PCBL0114).
#[test]
fn the_description_of_service_programs_pcbl0114_pcbl0029() {
    let p = Place::new("spp-description");
    let service = |group: &str, name: &str, rest: &str| format!("[[opentp1.services]]\ngroup = \"{group}\"\nname = \"{name}\"\n{rest}\n");
    let request = |group: &str, name: &str, rest: &str| format!("[[opentp1.requests]]\ngroup = \"{group}\"\nname = \"{name}\"\n{rest}\n");
    let s = service("G", "S", "program = \"P\"");
    let whole = "input = \"A\"\nanswer-length = 1";
    for (description, text) in [
        (s.clone() + "[mq]\nmode = \"ibm-mq\"\n", "not supported: mq with the program of the service S of the group G, which is executed by a process of its own (PCBL0114, (9))"),
        (s.clone() + &service("G", "T", "program = \"p\""), "the services S and T of the group G have the same program p"),
        (service("G", "S", "program = \"A B\""), "program must be the PROGRAM-ID of a service program, 1 to 31 characters of ASCII without spaces"),
        (service("G", "S", "program = \"P\"\nanswer = \"A\""), "a service has one of answer, answer-hex, status and program"),
        (request("G", "S", whole), "requests has the service S of the group G, for which services has no program"),
        (service("G", "S", "answer = \"A\"") + &request("G", "S", whole), "requests has the service S of the group G, for which services has no program"),
        (s.clone() + &service("H", "S", "program = \"P\"") + &request("G", "S", whole) + &request("H", "S", whole), "requests has the service groups H and G, but an SPP is one service group (PCBL0029)"),
        (s.clone() + &request("G", "S", &format!("{whole}\nin-transaction = true")), "a request with in-transaction needs atomic-update in [opentp1]"),
        (s.clone() + &request("G", "S", "input = \"A\""), "a request of opentp1 needs either answer-length, or no-answer = true"),
        (s.clone() + &request("G", "S", &format!("{whole}\nno-answer = true")), "a request of opentp1 needs either answer-length, or no-answer = true"),
        (s.clone() + &request("G", "S", "answer-length = 1"), "a request of opentp1 needs group, name, and input or input-hex"),
        (s.clone() + &request("G", "S", "input = \"\"\nanswer-length = 1"), "the input of a request must have 1 to 1048576 bytes"),
        (s.clone() + &request("G", "S", "input-hex = \"4\"\nanswer-length = 1"), "input-hex"),
        (s.clone() + &request("G", "S", &format!("input = \"{}\"\nanswer-length = 1", "A".repeat(1048577))), "the input of a request must have 1 to 1048576 bytes"),
        (s.clone() + &request("G", "S", "input = \"A\"\nanswer-length = 1048577"), "answer-length must be 1 to 1048576"),
        (s.clone() + &request("G", "S", "input = \"A\"\ninput-hex = \"41\"\nanswer-length = 1"), "a request has one of input and input-hex"),
        (s.clone() + &request("G", "S", "input = \"Ä\"\nanswer-length = 1"), "input can only have characters of ASCII; others can be given as input-hex"),
        (s.clone() + &request("G", "S", &format!("{whole}\nkind = 1")), "kind is not something which a request of opentp1 has"),
        (format!("atomic-update = true\n{}{}", service("G", "S", "program = \"P\"\natomic-update = false"), request("G", "S", whole)), "atomic-update of [opentp1] and that of the services of the group G differ"),
    ] {
        let (code, out, messages) = p.run(&format!("format = 1\n[opentp1]\n{description}"), "    DISPLAY 'BEFORE'\n");
        assert!(code != 0 && out.is_empty() && messages.contains(text), "{text}:\n{messages}");
    }
    // The programs of the group of the requests are executed by the run itself, which can have [mq].
    let own = format!("format = 1\n[opentp1]\n{s}{}[mq]\nmode = \"ibm-mq\"\n", request("G", "S", whole));
    let (_, _, messages) = p.run(&own, "    DISPLAY 'BEFORE'\n");
    assert!(!messages.contains("mq with the program"), "{messages}");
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
    // The same with a service program and service requests (PCBL0030, PCBL0129).
    let served = format!("{}[[opentp1.requests]]\ngroup = \"G\"\nname = \"S\"\ninput = \"A\"\nanswer-length = 1\n", programs(&[("G", "S", "SVPGM")]));
    for description in [TRANSACTIONS, &served] {
        std::fs::write(p.0.join("in.toml"), description).unwrap();
        let run = Command::new(p.0.join("h")).env("COBALTITE_INPUT", p.0.join("in.toml")).current_dir(&p.0).stdin(Stdio::null()).output().unwrap();
        let (code, out, messages) = shown(run);
        assert!(code != 0 && out.is_empty() && messages.contains("not supported: [opentp1] in the description of a compiled program"), "{code} {out}\n{messages}");
    }
}

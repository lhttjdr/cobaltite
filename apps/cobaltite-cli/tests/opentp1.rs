//! Hitachi OpenTP1: `[opentp1]` in the description of the input, with which `cobaltite run`
//! executes `CALL 'CBLDCRPC'` and the other programs of the COBOL interface of OpenTP1, and refuses
//! the others (docs/using/input/README.md, "OpenTP1"; crates/cobaltite-description/src/opentp1.rs).
//!
//! The pages are those of OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編 3000-3-D55-A0
//! (2024-04), named by their HTML pages (PCBL….HTM). The programs are run by the rules of Micro
//! Focus, whose COMP has its most significant byte first: the calls take the byte order of the
//! binary items which the program declares, as `PIC S9(9) COMP` of the pages.

mod mcf;
mod native;
mod xopen;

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
/// PCBL0142), CBLDCLCK (PCBL0069 to PCBL0071), CBLDCLOG (PCBL0073), CBLDCJNL (PCBL0063), CBLDCDAM (PCBL0043; of
/// PCBL0046 the block length is DAM-E, the number of blocks DAM-H, and H, I and J are in DAM-STATE) and CBLDCTAM
/// (PCBL0134). SHORT-OUT has room for an answer of 2 bytes only. SHORT is last, so that nothing comes after its 4 bytes.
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
01 JNL-AREA.
   02 JNL-CODE PIC X(8) VALUE 'UJPUT'.
   02 JNL-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 JNL-Z PIC S9(9) COMP VALUE ZERO.
01 JNL-REC.
   02 JNL-LEN PIC 9(9) COMP VALUE 5.
   02 JNL-UJ PIC 9(9) COMP VALUE 1.
   02 JNL-DATA PIC X(40000) VALUE 'HELLO'.
01 DAM-AREA.
   02 DAM-IF PIC X(8) VALUE 'DCDAMSVC'.
   02 DAM-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 DAM-NAME PIC X(8) VALUE 'ACCOUNT'.
   02 DAM-D PIC S9(9) COMP VALUE ZERO.
   02 DAM-E PIC S9(9) COMP VALUE ZERO.
   02 DAM-H PIC S9(9) COMP VALUE ZERO.
   02 FILLER PIC X(4) VALUE SPACES.
   02 DAM-STATE PIC X(24) VALUE SPACES.
01 DAM-REQ.
   02 DAM-CODE PIC X(4) VALUE SPACES.
   02 DAM-KINDS PIC X(3) VALUE SPACES.
   02 FILLER PIC X(1) VALUE SPACES.
   02 DAM-Z PIC S9(9) COMP VALUE ZERO.
   02 DAM-RANGE OCCURS 3.
      03 DAM-I PIC S9(9) COMP.
      03 DAM-J PIC S9(9) COMP.
01 DAM-DATA.
   02 DAM-BLOCK PIC X(504) OCCURS 10.
01 DAM-PHYS PIC X(64) VALUE SPACES.
01 TAM-AREA.
   02 TAM-ID PIC X(4) VALUE 'TAM'.
   02 TAM-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 TAM-NAME PIC X(32) VALUE 'HASHED'.
   02 FILLER PIC X(68) VALUE SPACES.
   02 TAM-D PIC S9(4) COMP VALUE 10.
   02 FILLER PIC X(2) VALUE SPACES.
   02 TAM-J PIC S9(9) COMP VALUE ZERO.
   02 FILLER PIC X(392) VALUE SPACES.
01 TAM-REQ.
   02 TAM-CODE PIC X(4) VALUE SPACES.
   02 TAM-ITEMS PIC X(4) VALUE SPACES.
01 TAM-KEY PIC X(4) VALUE SPACES.
01 TAM-REC PIC X(10) VALUE SPACES.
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
fn rpc_and_complete_procedure() -> String {
    let answer = "    MOVE OUT-LEN TO SHOW-LEN\n    DISPLAY 'ANSWER ' SHOW-LEN ' [' OUT-DATA ']'\n";
    [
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
    .concat()
}

#[test]
fn rpc_and_complete_pcbl0114_pcbl0124_pcbl0115_pcbl0034() {
    let p = Place::new("rpc");
    let (code, out, messages) = p.run(SERVICES, &rpc_and_complete_procedure());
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
fn chained_rpc_case() -> (String, String) {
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
    (description, procedure)
}

#[test]
fn chained_rpc_and_a_call_without_the_transaction_pcbl0114() {
    let p = Place::new("chained");
    let (description, procedure) = chained_rpc_case();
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
fn rollback_case() -> (String, String, String) {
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
    (description, procedure, expected)
}

#[test]
fn transactions_which_only_roll_back_pcbl0114_pcbl0140_pcbl0144_pcbl0141_pcbl0145() {
    let p = Place::new("rollback");
    let (description, procedure, expected) = rollback_case();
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
fn transactions_and_locks_procedure() -> String {
    [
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
    .concat()
}

#[test]
fn transactions_and_locks_pcbl0139_pcbl0142_pcbl0069_pcbl0070() {
    let p = Place::new("transactions");
    let (code, out, messages) = p.run(TRANSACTIONS, &transactions_and_locks_procedure());
    let expected = "OPEN 00000\nINFO OUTSIDE 00000\nU-COMMIT OUTSIDE 00905\nC-ROLL OUTSIDE 00905\nGET OUTSIDE 00455\nRELALL OUTSIDE 00455\nRELNAME OUTSIDE 00455\nBEGIN 00000\nBEGIN AGAIN 00905\n\
                    INFO INSIDE 00001\nGET 00000\nGET WRONG MODE 00401\nRELNAME R2 00456\nRELNAME R1 00000\nRELALL NONE 00456\nGET TEST 00000\n\
                    RELALL AFTER TEST 00456\nGET AGAIN 00000\nC-COMMIT 00000\nRELALL AFTER COMMIT 00456\nINFO AFTER C-COMMIT 00001\nC-ROLL 00000\n\
                    U-ROLL 00000\nINFO AFTER U-ROLL 00000\nBEGIN 2 00000\nU-COMMIT 00000\nTRN WRONG CODE 00908\nLCK WRONG CODE 00401\nCLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}

/// CBLDCLOG('PRINT   ') (PCBL0073): 01901 before CBLDCRPC('OPEN    '); the message ID, the program
/// ID and the text up to its length or a NUL go to the messages of the run; a wrong message ID or
/// program ID, Z or H not 0, or a length F below 1 gives 01900.
fn message_log_procedure() -> String {
    let show = "    DISPLAY 'LOG ' LOG-STATUS\n";
    [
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
    .concat()
}

#[test]
fn message_log_pcbl0073() {
    let p = Place::new("log");
    let (code, out, messages) = p.run(TRANSACTIONS, &message_log_procedure());
    assert_eq!((code, out.as_str()), (0, "LOG 01901\nOPEN 00000\nLOG 00000\nLOG 00000\nLOG 01900\nLOG 01900\nLOG 01900\nLOG 01900\nLOG 01900\n"), "{messages}");
    assert_eq!(messages.lines().filter(|l| l.starts_with("KFCA")).collect::<Vec<_>>(), ["KFCA05201-I S1: HELLO", "KFCA05201-I S1: AB"], "{messages}");
}

const UJPUT: &str = "    CALL 'CBLDCJNL' USING JNL-AREA JNL-REC\n    DISPLAY 'UJ ' JNL-STATUS\n";

/// CBLDCJNL('UJPUT   ') (PCBL0063): 01105 before CBLDCRPC('OPEN    '). Each UJ record goes to the messages of the
/// run, with its UJ code and as many bytes as data name C says, for Z = 0 and 1, outside a transaction and in one
/// which is rolled back, which does not take it back. A request code which is none, Z = 2 or a UJ code of 256
/// gives 01101, the length 0 gives 01102, and one above `jnl_max_datasize` - 8 gives 01103: 31992 where nothing says it
/// (32000, システム定義 3000-3-D52-E0), else what `jnl-max-datasize` of the description says.
fn user_journal_procedure() -> String {
    let length = |n: u32| format!("    MOVE {n} TO JNL-LEN\n{UJPUT}");
    let uj = |n: u32| format!("    MOVE {n} TO JNL-UJ\n{UJPUT}");
    let z = |n: u32| format!("    MOVE {n} TO JNL-Z\n{UJPUT}");
    [
        UJPUT.into(),
        rpc1("OPEN", "OPEN"),
        UJPUT.into(),
        trn("BEGIN", "BEGIN"),
        uj(255),
        trn("U-ROLL", "U-ROLL"),
        "    MOVE X'00FF' TO JNL-DATA(1:2)\n    MOVE 2 TO JNL-LEN\n".into(),
        uj(0),
        z(1),
        z(2),
        "    MOVE 0 TO JNL-Z\n".into(),
        uj(256),
        "    MOVE 1 TO JNL-UJ\n    MOVE 'UJGET' TO JNL-CODE\n".into(),
        UJPUT.into(),
        "    MOVE 'UJPUT' TO JNL-CODE\n    MOVE ALL 'A' TO JNL-DATA\n".into(),
        length(0),
        length(31993),
        length(31992),
    ]
    .concat()
}

#[test]
fn user_journal_pcbl0063_pcbl0062() {
    let p = Place::new("journal");
    let (code, out, messages) = p.run(TRANSACTIONS, &user_journal_procedure());
    let expected = "UJ 01105\nOPEN 00000\nUJ 00000\nBEGIN 00000\nUJ 00000\nU-ROLL 00000\nUJ 00000\nUJ 00000\nUJ 01101\nUJ 01101\nUJ 01101\nUJ 01102\nUJ 01103\nUJ 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    let journal: Vec<&str> = messages.lines().filter_map(|l| l.strip_prefix("OpenTP1: user journal, UJ code ")).collect();
    let long = format!("1, 31992 bytes: {}", "A".repeat(31992));
    assert_eq!(journal, ["1, 5 bytes: HELLO", "255, 5 bytes: HELLO", "0, 2 bytes: X\"00FF\"", "0, 2 bytes: X\"00FF\"", long.as_str()]);

    // With --json the line is in "errors" of the document, what the program displays in "output".
    let (code, out, messages) = p.run_with(&["--json"], TRANSACTIONS, &[rpc1("OPEN", "OPEN"), UJPUT.into()].concat());
    let document: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}\n{messages}"));
    assert_eq!((code, document["output"].as_str(), document["errors"].as_str()), (0, Some("OPEN 00000\nUJ 00000\n"), Some("OpenTP1: user journal, UJ code 1, 5 bytes: HELLO\n")), "{messages}");

    let more = format!("{TRANSACTIONS}jnl-max-datasize = 32010\n");
    let length = |n: u32| format!("    MOVE {n} TO JNL-LEN\n{UJPUT}");
    let (code, out, messages) = p.run(&more, &[rpc1("OPEN", "OPEN"), length(32003), length(32002)].concat());
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\nUJ 01103\nUJ 00000\n"), "{messages}");
    for wrong in ["31999", "4000001"] {
        let (code, out, messages) = p.run(&format!("{TRANSACTIONS}jnl-max-datasize = {wrong}\n"), "    DISPLAY 'STARTED'\n");
        assert!(code != 0 && out.is_empty() && messages.contains("jnl-max-datasize must be 32000 to 4000000"), "{wrong}: {code} {out} {messages}");
    }
}

/// A service whose status is one which RPC without an answer never gives (PCBL0114, (9)).
const NEVER: &str = "format = 1\n[opentp1]\n[[opentp1.services]]\ngroup = \"SVGRP\"\nname = \"GREET\"\nstatus = \"00311\"\n";

/// A CALL by a literal of a program of OpenTP1 of which nothing is executed ends the run before it
/// starts, with its page: refused, as CBLDCADT (PCBL0036) and TPACALL (PCBL0166). The DISPLAY
/// before it is not executed. A name which `[[calls]]` of the description answers is no program of
/// OpenTP1. CBLDCMCF is executed in part (PCBL0074, TCPI0068 to TCPI0086); its refused request
/// codes and its other refusals are in the tests of `mcf`.
#[test]
fn refused_programs_stop_the_run_before_it_starts_pcbl0036_pcbl0166() {
    let p = Place::new("programs");
    for (name, page, text) in [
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

/// UCA040: the API of OpenTP1 for COBOL sets no RETURN-CODE, and its status code is in the first argument (3000-3-D55-A0,
/// p. 39), so an item after RETURNING or GIVING (HRLHLHPDF804) is refused before the call; `unguaranteed` leaves it as it is,
/// with the warning. A program which `[[calls]]` of the description answers gives what it tells.
#[test]
fn returning_of_a_call_uca040_hrlhlhpdf804_p39() {
    let p = Place::new("returning");
    let procedure = |phrase: &str| {
        let close = rpc1("CLOSE", "CLOSE");
        format!("    MOVE 7 TO SHOW-LEN\n    DISPLAY 'BEFORE'\n    MOVE 'OPEN' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA\n        {phrase}\n    DISPLAY RPC-STATUS ' ' SHOW-LEN\n{close}")
    };
    let place = "not supported: SHOW-LEN after RETURNING of CALL \"CBLDCRPC\", a routine of the run-time system, which gives no value back: the API of OpenTP1 for COBOL sets no RETURN-CODE, whose value is undefined, and gives a status code in its first argument (3000-3-D55-A0, p. 39) (UCA040 unspecified.calls.returning-from-run-time-routine-mf, undefined: ";
    for phrase in ["RETURNING SHOW-LEN", "GIVING SHOW-LEN"] {
        for level in [&[][..], &["--unspecified", "measured"], &["--unspecified", "UCA040=measured"]] {
            let (code, out, messages) = p.run_with(level, TRANSACTIONS, &procedure(phrase));
            assert!(code != 0 && out == "BEFORE\n" && messages.contains(place), "{phrase} {level:?}: {code} {out} {messages}");
            assert_eq!(messages.contains("measured was asked"), !level.is_empty(), "{messages}");
        }
        let (code, out, messages) = p.run_with(&["--unspecified", "UCA040=unguaranteed"], TRANSACTIONS, &procedure(phrase));
        assert_eq!((code, out.as_str()), (0, "BEFORE\n00000 0007\nCLOSE 00000\n"), "{phrase}: {messages}");
        assert!(messages.contains("warning: UCA040 "), "{phrase}: {messages}");
    }
    let (code, out, messages) = p.run(TRANSACTIONS, &procedure(""));
    assert_eq!((code, out.as_str()), (0, "BEFORE\n00000 0007\nCLOSE 00000\n"), "{messages}");
    let answered = format!("{TRANSACTIONS}[[calls]]\nprogram = \"CBLDCRPC\"\nreturning = 5\n");
    let (code, out, messages) = p.run(&answered, "    CALL 'CBLDCRPC' USING RPC-AREA\n        RETURNING SHOW-LEN\n    DISPLAY SHOW-LEN\n");
    assert_eq!((code, out.as_str()), (0, "0005\n"), "{messages}");
}

/// Each refused request code of the programs executed in part stops the run at its call, with its
/// page, before anything of the call is done: CBLDCADM COMMAND (PCBL0033) and STATUS (PCBL0035),
/// CBLDCMCF ADLTAP (PCBL0075) to TONLN (PCBL0105) but its executed codes, CBLDCRPC CLTSEND
/// (PCBL0116) to SVRETRY (PCBL0128) but CALL, CLOSE and OPEN, CBLDCTRN RMSELECT (PCBL0143),
/// CBLDCDAM HOLD (PCBL0041) and RLES (PCBL0045), and CBLDCTAM GST (PCBL0135) and INFO (PCBL0136),
/// whose code is in the second parameter.
#[test]
fn refused_request_codes_pcbl0033_pcbl0035_pcbl0116_pcbl0128_pcbl0143_pcbl0041_pcbl0045_pcbl0135_pcbl0136() {
    use cobaltite_description::opentp1::{Does, REQUESTS};
    let p = Place::new("requests");
    let refused: Vec<_> = REQUESTS.iter().filter(|r| matches!(r.does, Does::Refused(_))).collect();
    assert_eq!(refused.len(), 39);
    for r in refused {
        let (code, using) = match r.program {
            "CBLDCDAM" => ("DAM-CODE", "DAM-AREA DAM-REQ"),
            "CBLDCTAM" => ("TAM-CODE", "TAM-AREA TAM-REQ"),
            _ => ("RPC-CODE", "RPC-AREA"),
        };
        let procedure = format!("    MOVE '{}' TO {code}\n    DISPLAY 'BEFORE'\n    CALL '{}' USING {using}\n", r.code, r.program);
        let (code, out, messages) = p.run(TRANSACTIONS, &procedure);
        let text = format!("not supported: CALL '{}' with the request code '{}' of OpenTP1 (3000-3-D55-A0 {})", r.program, r.code, r.page);
        assert!(code != 0 && out == "BEFORE\n" && messages.contains(&text) && messages.contains("nothing of the call was executed"), "{}: {code} {out} {messages}", r.code);
    }
}

/// What is refused where the call is made, after the DISPLAY before it: a program of which nothing
/// is executed called by an identifier (CBLDCMCF with EXECAP, PCBL0074, PCBL0080); a request
/// code which is refused (POLLANYR, PCBL0125); asynchronous RPC (C = 2) and a group with a domain
/// (256), and more than 1 MB (PCBL0114); a status of the description which RPC without an answer
/// (C = 1) never gives (PCBL0114, (9)); a service which `services` does not answer; CBLDCTRN with
/// a description which does not tell the transaction attribute (PCBL0139); the end of a
/// transaction in a run with EXEC SQL; a text of the message log of more than 222 bytes
/// (PCBL0073); no binary item where the page has PIC S9(9) COMP (PCBL0027).
fn refused_at_the_call_cases() -> Vec<(&'static str, String, String, &'static str)> {
    let open = rpc1("OPEN", "OPEN");
    let begin = trn("BEGIN", "BEGIN");
    let service = "    MOVE 'GREET' TO RPC-SERVICE\n    MOVE 'SVGRP' TO RPC-GROUP\n";
    vec![
        (
            SERVICES,
            open.clone(),
            "    MOVE 'CBLDCMCF' TO WS-NAME\n    MOVE 'EXECAP' TO RPC-CODE\n    CALL WS-NAME USING RPC-AREA\n".into(),
            "not supported: CALL 'CBLDCMCF' with the request code 'EXECAP' of OpenTP1 (3000-3-D55-A0 PCBL0080)",
        ),
        (SERVICES, open.clone(), rpc("POLLANYR", "POLLANYR"), "not supported: CALL 'CBLDCRPC' with the request code 'POLLANYR' of OpenTP1 (3000-3-D55-A0 PCBL0125): asynchronous RPC is not executed"),
        (SERVICES, open.clone(), format!("{service}    MOVE 2 TO RPC-C\n{}", rpc("CALL", "C 2")), "with 2 in data name C, asynchronous RPC, which is not executed"),
        (SERVICES, open.clone(), format!("{service}    MOVE 256 TO RPC-C\n{}", rpc("CALL", "C 256")), "with 256 in data name C, a service group name with a domain, which is not executed"),
        (SERVICES, open.clone(), format!("{service}    MOVE 2000000 TO IN-LEN\n{}", rpc("CALL", "LONG")), "with an input or answer of more than 1 MB, DCRPC_MAX_MESSAGE_SIZE"),
        (SERVICES, open.clone(), format!("    MOVE 'NONE' TO RPC-SERVICE\n    MOVE 'SVGRP' TO RPC-GROUP\n{}", rpc("CALL", "NONE")), "has no answer of the service NONE of the group SVGRP in [[opentp1.services]]"),
        (NEVER, open.clone(), format!("{service}    MOVE 1 TO RPC-C\n{}", rpc("CALL", "C 1")), "with 1 in data name C, RPC without an answer, never gives the status 00311 which the description of the input has for the service GREET of the group SVGRP (PCBL0114, (9))"),
        (SERVICES, open.clone(), begin.clone(), "which the description of the input does not tell: atomic-update in [opentp1] (PCBL0139)"),
        (TRANSACTIONS, format!("{open}    MOVE 223 TO LOG-LEN\n"), LOG.into(), "with a text of 223 bytes, more than the 222 bytes which OpenTP1 takes on OSs other than Linux"),
        (TRANSACTIONS, String::new(), "    MOVE 'OPEN' TO LG-NAME\n    CALL 'CBLDCRPC' USING LCK-GET\n".into(), "no binary item of 4 bytes is declared at byte 16 of LCK-GET"),
    ]
}

#[test]
fn refused_at_the_call_pcbl0125_pcbl0114_pcbl0139_pcbl0073_pcbl0027_pcbl0080() {
    let p = Place::new("calls");
    let open = rpc1("OPEN", "OPEN");
    let begin = trn("BEGIN", "BEGIN");
    for (description, first, call, text) in refused_at_the_call_cases() {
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
///   OPEN which failed also CALL, CBLDCLOG, CBLDCJNL and MAINLOOP, as it was called (PCBL0114, PCBL0073,
///   PCBL0063, PCBL0129);
/// - UTP002: after CLOSE, another program, OPEN and CLOSE (PCBL0115), also with a request code which
///   is none or is refused;
/// - UTP003: CBLDCTRN with atomic-update = false (PCBL0139, PCBL0140, PCBL0142);
/// - UTP004: another number of parameters than the page has, also none, or one OMITTED, of which no
///   page tells;
/// - UTP005: a parameter shorter than the data names of its page (PCBL0027), also a data name J
///   shorter than the answer with a larger I (PCBL0114).
fn point_cases() -> Vec<(&'static str, String, String, String, String)> {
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
    vec![
        ("UTP001", TRANSACTIONS.to_string(), String::new(), begin.clone(), what("CBLDCTRN", "BEGIN", "PCBL0139", without)),
        ("UTP001", TRANSACTIONS.to_string(), String::new(), lck("GET", "LCK-GET", "GET"), what("CBLDCLCK", "GET", "PCBL0069", without)),
        ("UTP001", TRANSACTIONS.to_string(), String::new(), complete.into(), what("CBLDCADM", "COMPLETE", "PCBL0034", without)),
        ("UTP001", TRANSACTIONS.to_string(), String::new(), rpc1("CLOSE", "CLOSE"), what("CBLDCRPC", "CLOSE", "PCBL0115", without)),
        ("UTP001", TRANSACTIONS.to_string(), failed.clone(), begin.clone(), what("CBLDCTRN", "BEGIN", "PCBL0139", without)),
        ("UTP001", TRANSACTIONS.to_string(), failed.clone(), rpc("CALL", "CALL"), what("CBLDCRPC", "CALL", "PCBL0114", without)),
        ("UTP001", TRANSACTIONS.to_string(), failed.clone(), LOG.into(), what("CBLDCLOG", "PRINT", "PCBL0073", without)),
        ("UTP001", TRANSACTIONS.to_string(), failed.clone(), UJPUT.into(), what("CBLDCJNL", "UJPUT", "PCBL0063", without)),
        ("UTP001", TRANSACTIONS.to_string(), failed.clone(), MAINLOOP.into(), what("CBLDCRSV", "MAINLOOP", "PCBL0129", without)),
        ("UTP002", TRANSACTIONS.to_string(), closed.clone(), begin.clone(), after("CBLDCTRN", "BEGIN")),
        ("UTP002", TRANSACTIONS.to_string(), closed.clone(), open.clone(), after("CBLDCRPC", "OPEN")),
        ("UTP002", TRANSACTIONS.to_string(), closed.clone(), rpc1("CLOSE", "CLOSE"), after("CBLDCRPC", "CLOSE")),
        ("UTP002", TRANSACTIONS.to_string(), closed.clone(), rpc1("XX", "XX"), after("CBLDCRPC", "XX")),
        ("UTP002", TRANSACTIONS.to_string(), closed.clone(), rpc1("POLLANYR", "POLLANYR"), after("CBLDCRPC", "POLLANYR")),
        ("UTP002", TRANSACTIONS.to_string(), closed.clone(), UJPUT.into(), after("CBLDCJNL", "UJPUT")),
        ("UTP003", no_attribute.to_string(), open.clone(), begin.clone(), what("CBLDCTRN", "BEGIN", "PCBL0139", from)),
        ("UTP003", no_attribute.to_string(), open.clone(), trn("C-COMMIT", "C-COMMIT"), what("CBLDCTRN", "C-COMMIT", "PCBL0140", from)),
        ("UTP003", no_attribute.to_string(), open.clone(), trn("INFO", "INFO"), what("CBLDCTRN", "INFO", "PCBL0142", from)),
        ("UTP004", TRANSACTIONS.to_string(), String::new(), "    MOVE 'OPEN' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN\n".into(), what("CBLDCRPC", "OPEN", "PCBL0124", "with 2 arguments, where its page has 1")),
        ("UTP004", TRANSACTIONS.to_string(), open.clone(), "    MOVE 'GET' TO LCK-CODE\n    CALL 'CBLDCLCK' USING LCK-AREA OMITTED\n".into(), what("CBLDCLCK", "GET", "PCBL0069", "with 1 arguments, where its page has 2")),
        ("UTP004", TRANSACTIONS.to_string(), String::new(), "    CALL 'CBLDCRPC'\n".into(), "CALL 'CBLDCRPC' without its first parameter, with the request code and the status code (3000-3-D55-A0 PCBL0027)".into()),
        ("UTP005", TRANSACTIONS.to_string(), String::new(), "    CALL 'CBLDCRPC' USING SHORT\n".into(), "SHORT has 4 bytes, but the request code and the status code of CALL 'CBLDCRPC' (PCBL0027) needs 13".into()),
        ("UTP005", TRANSACTIONS.to_string(), open.clone(), "    MOVE 'GET' TO LCK-CODE\n    CALL 'CBLDCLCK' USING LCK-AREA SHORT\n".into(), "SHORT has 4 bytes, but the layout of its page up to byte 48 needs 48".into()),
        ("UTP005", TRANSACTIONS.to_string(), String::new(), "    MOVE 'OPEN' TO TRN-CODE\n    CALL 'CBLDCRPC' USING TRN-AREA\n".into(), "TRN-AREA has 16 bytes, but the PIC S9(9) COMP at byte 16 needs 20".into()),
        ("UTP005", TRANSACTIONS.to_string(), open.clone(), "    MOVE 5 TO SO-LEN\n    CALL 'CBLDCJNL' USING JNL-AREA SHORT-OUT\n".into(), "SHORT-OUT has 6 bytes, but the PIC S9(9) COMP at byte 4 needs 8".into()),
        ("UTP005", SERVICES.to_string(), open.clone(), format!("{service}    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN SHORT-OUT\n"), "SHORT-OUT has 6 bytes, but the answer of the service with its length (data names I and J) needs 9".into()),
    ]
}

#[test]
fn points_no_page_settles_are_refused_at_every_level_utp001_to_utp005_pcbl0124_pcbl0115_pcbl0139_pcbl0140_pcbl0142_pcbl0027_pcbl0114() {
    let p = Place::new("points");
    for (code, description, first, call, place) in &point_cases() {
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

    /// Compiles the programs `files` with `options` to `h`, or `None` where programs cannot be
    /// compiled here.
    fn compile_both(&self, options: &[&str], files: &[&str]) -> Option<PathBuf> {
        let args: Vec<&str> = ["compile", "--preprocess", "--dialect", "MF"].iter().copied().chain(options.iter().copied()).chain(files.iter().copied()).collect();
        self.compile_cmd(&args)
    }

    /// Compiles with the full arguments `args` (after `cobaltite`) to `h`, or `None` where programs
    /// cannot be compiled here.
    fn compile_cmd(&self, args: &[&str]) -> Option<PathBuf> {
        let native_options = match native::options() {
            Ok(o) => o,
            Err(why) => {
                eprintln!("Skipped: {why}.");
                return None;
            }
        };
        let all: Vec<&str> = args.iter().copied().chain(["-o", "h"]).collect();
        let compiled = self.command(&all).args(native_options).output().unwrap();
        assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
        Some(self.0.join("h"))
    }

    /// Runs the compiled `h` with `in.toml` and gives its exit status, output and messages.
    fn run_compiled(&self) -> (i32, String, String) {
        let mut compiled = Command::new(self.0.join("h"));
        compiled.env("COBALTITE_INPUT", self.0.join("in.toml")).current_dir(&self.0).stdin(Stdio::null());
        shown(compiled.output().unwrap())
    }

    /// The messages `m` after leaving out the line `cobaltite run` prints of the rules which are
    /// only assumed, and without the folder prefix; `file:line:column` stays.
    fn without_assumed(&self, m: &str) -> Vec<String> {
        let folder = format!("{}{}", self.0.display(), std::path::MAIN_SEPARATOR);
        m.lines().filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed")).map(|l| l.replace(&folder, "")).collect()
    }

    /// Runs `source` (in `main.cbl`) with `cobaltite run` and compiled, and checks that both do the
    /// same as [`Place::run_both_programs`] does.
    fn run_both_source(&self, options: &[&str], description: &str, source: &str) -> (i32, String, String) {
        self.write("in.toml", description);
        self.write("main.cbl", source);
        let arguments: Vec<&str> = RUN[..1].iter().chain(options).chain(&RUN[1..]).copied().collect();
        let interpreted = shown(self.command(&arguments).output().unwrap());
        let Some(program) = self.compile_both(options, &["main.cbl"]) else { return interpreted };
        let _ = program;
        let compiled = self.run_compiled();
        assert_eq!((interpreted.0, &interpreted.1), (compiled.0, &compiled.1), "run: {}\ncompiled: {}", interpreted.2, compiled.2);
        assert_eq!(self.without_assumed(&interpreted.2), self.without_assumed(&compiled.2), "run: {}\ncompiled: {}", interpreted.2, compiled.2);
        interpreted
    }

    /// [`Place::run_both_programs`] with no other program.
    fn run_both(&self, description: &str, procedure: &str) -> (i32, String, String) {
        self.run_both_with(&[], description, procedure)
    }

    /// [`Place::run_with`] and the same program compiled, as [`Place::run_both_programs`].
    fn run_both_with(&self, options: &[&str], description: &str, procedure: &str) -> (i32, String, String) {
        self.run_both_programs(options, description, procedure, &[])
    }

    /// [`Place::run_programs`] and the same programs compiled: the exit status and what is displayed
    /// are equal, and the messages equal after leaving out the line `cobaltite run` prints of the
    /// rules which are only assumed; the folder prefix is left out, `file:line:column` stays.
    fn run_both_programs(&self, options: &[&str], description: &str, procedure: &str, others: &[String]) -> (i32, String, String) {
        let interpreted = self.run_programs(options, description, procedure, others);
        let names: Vec<String> = (0..others.len()).map(|i| format!("p{i}.cbl")).collect();
        let mut files = vec!["main.cbl"];
        files.extend(names.iter().map(String::as_str));
        let Some(program) = self.compile_both(options, &files) else { return interpreted };
        let mut compiled = Command::new(program);
        compiled.env("COBALTITE_INPUT", self.0.join("in.toml")).current_dir(&self.0).stdin(Stdio::null());
        let compiled = shown(compiled.output().unwrap());
        assert_eq!((interpreted.0, &interpreted.1), (compiled.0, &compiled.1), "run: {}\ncompiled: {}", interpreted.2, compiled.2);
        assert_eq!(self.without_assumed(&interpreted.2), self.without_assumed(&compiled.2), "run: {}\ncompiled: {}", interpreted.2, compiled.2);
        interpreted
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

/// Pipes which no CLOSE ended (HRLHLHPDFC06), in the client and in the processes of two service groups (PCBL0114, (9)): the end of
/// the run refuses the exit code of each command (UFI020) and tells every one, whichever process opened it; the run ends with the
/// first. With `unguaranteed` each has a warning, and the run ends as the program does.
#[cfg(unix)]
#[test]
fn pipes_left_open_in_service_groups_ufi020_hrlhlhpdfc06_pcbl0114() {
    let p = Place::new("process-pipes");
    p.write("unix.toml", "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n");
    let pipe = |name: &str, code: u32| {
        fixed(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT {name}-F ASSIGN TO '>cat >{name}.txt; exit {code}'\n        LINE SEQUENTIAL.\n\
             DATA DIVISION.\nFILE SECTION.\nFD {name}-F.\n01 R PIC X(5).\nPROCEDURE DIVISION.\n    OPEN OUTPUT {name}-F\n    WRITE R FROM 'PIPED'\n    EXIT PROGRAM.\n"
        ))
    };
    let serves = |name: &str, pipe: &str| service(name, &format!("    CALL '{pipe}'\n{OK}"));
    let description = programs(&[("G", "ONE", "SVONE"), ("H", "TWO", "SVTWO")]).replace("format = 1\n", "format = 1\nother-files = \"environment\"\n");
    let services = [call("G", "ONE", 0, 10, "ONE"), call("H", "TWO", 0, 10, "TWO")].concat();
    let out_of_services = "ONE 00000\n  0002 [OK        ]\nTWO 00000\n  0002 [OK        ]\n";
    // Which commands fail: the client's, and those of the two service groups.
    for codes in [[3, 4, 5], [0, 4, 5], [0, 0, 5], [3, 0, 5], [0, 0, 0]] {
        let [own, one, two] = codes;
        let others = [pipe("OWN", own), pipe("ONE", one), pipe("TWO", two), serves("SVONE", "ONE"), serves("SVTWO", "TWO")];
        let procedure = [&rpc1("OPEN", "OPEN"), "    CALL 'OWN'\n", &services].concat();
        let failed: Vec<(&str, u32)> = ["OWN", "ONE", "TWO"].into_iter().zip(codes).filter(|(_, code)| *code != 0).collect();
        for level in ["refuse", "unguaranteed"] {
            let rule = format!("UFI020={level}");
            let (code, out, messages) = p.run_programs(&["--rules", "unix.toml", "--unspecified", &rule], &description, &procedure, &others);
            let is_refused = level == "refuse" && !failed.is_empty();
            assert_eq!((code, out), (if is_refused { 3 } else { 0 }, format!("OPEN 00000\n{out_of_services}")), "{codes:?} {level}: {messages}");
            for name in ["OWN", "ONE", "TWO"] {
                assert_eq!(std::fs::read_to_string(p.0.join(format!("{name}.txt"))).unwrap(), "PIPED\n", "{codes:?} {level}: {messages}");
            }
            let told: Vec<&str> = messages.lines().filter(|l| l.contains("not supported: closing the file ") && l.contains("(UFI020 ")).collect();
            assert_eq!(told.len(), if is_refused { failed.len() } else { 0 }, "{codes:?} {level}: {messages}");
            for (name, exit) in failed.iter().filter(|_| is_refused) {
                let text = format!("closing the file {name}-F, whose command cat >{name}.txt; exit {exit}, ");
                assert_eq!(told.iter().filter(|l| l.contains(&text)).count(), 1, "{codes:?} {level}: {messages}");
            }
            assert_eq!(messages.contains("warning: UFI020 "), level == "unguaranteed" && !failed.is_empty(), "{codes:?} {level}: {messages}");
            if is_refused {
                assert!(told.last().unwrap().contains(&format!("the file {}-F,", failed[0].0)), "{codes:?} {level}: {messages}");
            }
        }
    }
}

/// A file which one process of the run has open (PCBL0114, (9)) is not opened by another unless both
/// only read it: each would have its own copy, and one would lose what the other wrote. With Micro Focus the OPEN has the
/// status 9/065 (BKFHFHSHAFS012), as the file is shared with no other user (BKFHFHSHAFS002; Sharing Mode, HRLHLHCPRO01U019, and
/// the table of OPEN, HRLHLHPDFA07), also for USING and GIVING of SORT. With AUTOLOCK, FILESHARE and MS
/// they have it together, but for SORT, and in other dialects the run is refused at the OPEN, by whichever process. Closed files are there for all, with what each wrote.
#[test]
fn processes_do_not_share_an_open_file_pcbl0114_hrlhlhcpro01u019_hrlhlhpdfa07_bkfhfhshafs012() {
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
    // Micro Focus: the status 9/065, whose second byte is X"41", and the file stays as the other one has it. SORT has none to give
    // it to.
    let answer = |group: &str| format!("{group} 00000\n  0002 [OK        ]\n");
    let steps = [mine("UPDT--"), theirs("G", "UPDT--"), mine("ADDSC1"), mine("SHUT--"), theirs("G", "UPDT--"), theirs("G", "FINDC1"), mine("LOOK--"), theirs("G", "SHUT--"), theirs("G", "LOOK--"), mine("MAKE--"), theirs("H", "UPDT--")].concat();
    let expected = format!(
        "{start}UPDT -- 00\nUPDT -- 9A\n{a}ADDS C1 00\nSHUT -- 00\nUPDT -- 00\n{a}FIND C1 00\n{a}LOOK -- 9A\nSHUT -- 00\n{a}LOOK -- 00\n{a}MAKE -- 9A\nUPDT -- 9A\n{}",
        answer("H"),
        a = answer("G")
    );
    let (code, out, messages) = p.run_programs(&[], &description, &(made.clone() + &steps), &others);
    assert_eq!((code, out), (0, expected), "{messages}");
    for (first, last, file) in [(mine("UPDT--"), call("G", "SORT", 0, 10, "SORT"), "FROM-F"), (mine("LOOK--"), call("G", "KEEP", 0, 10, "KEEP"), "TO-F")] {
        let (code, out, messages) = p.run_programs(&[], &description, &format!("{made}{first}    DISPLAY 'BEFORE'\n{last}"), &others);
        assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains(&format!("opening {file} (STORE) failed with the status 9/065")), "{code} {out}\n{messages}");
    }
    // With a version or dialect whose rule is another or not told it is refused.
    for (dialect, rules) in [("MF:LEVEL-10", "MF"), ("GC", "GC")] {
        p.run_programs(&[], &description, "", &others);
        p.write("main.cbl", &program(&format!("{made}{}    DISPLAY 'BEFORE'\n{}", mine("UPDT--"), theirs("G", "UPDT--"))));
        let sources = ["p0.cbl", "p1.cbl", "p2.cbl", "p3.cbl", "p4.cbl", "p5.cbl"];
        let arguments: Vec<&str> = RUN.iter().map(|a| if *a == "MF" { dialect } else { *a }).chain(["--rules", rules]).chain(sources).collect();
        let (code, out, messages) = shown(p.command(&arguments).output().unwrap());
        assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains("not supported: opening F (") && messages.contains("a file which the run itself has open"), "{dialect}: {code} {out}\n{messages}");
    }
    // Where both can have it open by locks for each record, with AUTOLOCK (HRCDRHCDIR1F), FILESHARE (HRCDRHCDIR36) and MS (HRLHLHDMSO01U913), they have it
    // together, but OUTPUT (HRLHLHPDFA07). SORT has no locks for records, and is refused. Only STORE has the last two directives: with MS the COMP
    // items of the other programs would not be binary.
    let steps = [("", "UPDT--", "00"), ("G", "UPDT--", "00"), ("H", "LOOK--", "00"), ("", "ADDSC1", "00"), ("G", "FINDC1", "00"), ("G", "SHUT--", "00"), ("G", "MAKE--", "9A"), ("", "SHUT--", "00")];
    let procedure: String = steps.iter().map(|(g, act, _)| if g.is_empty() { mine(act) } else { theirs(g, act) }).collect();
    for (directive, options) in [("AUTOLOCK", &["--directives", "AUTOLOCK"][..]), ("FILESHARE", &[]), ("MS\"2\"", &[])] {
        let mut others = others.clone();
        if options.is_empty() {
            others[0].insert_str(0, &format!("      $SET {directive}\n"));
        }
        // With MS a file which has no other one with it, H for INPUT, shares it too.
        let (code, out, messages) = p.run_programs(options, &description, &(made.clone() + &procedure), &others);
        let expected: String = steps.iter().map(|(g, act, status)| format!("{} {} {status}\n{}", &act[..4], &act[4..], if g.is_empty() { String::new() } else { answer(g) })).collect();
        assert_eq!((code, out), (0, format!("{start}{expected}")), "{directive}: {messages}");
    }
    let sorts = [
        (mine("UPDT--"), call("G", "SORT", 0, 10, "SORT"), "OPEN INPUT of the file FROM-F (STORE), which the file F of another process of the run, a run unit of its own, has open I-O: with AUTOLOCK or FILESHARE both can have it open"),
        (mine("LOOK--"), call("G", "KEEP", 0, 10, "KEEP"), "opening TO-F (STORE) failed with the status 9/065"),
    ];
    for (first, last, text) in sorts {
        let (code, out, messages) = p.run_programs(&["--directives", "AUTOLOCK"], &description, &format!("{made}{first}    DISPLAY 'BEFORE'\n{last}"), &others);
        assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains(text), "{code} {out}\n{messages}");
    }
}

/// The program STORE, which does with the file F what its parameter tells: four letters and the key of a record. `more` has the actions which only some
/// clauses have.
fn keeper(head: &str, organization: &str, clauses: &str, more: &str) -> String {
    let (kind, reads) = match organization {
        "INDEXED" => ("INDEXED ACCESS DYNAMIC\n        RECORD KEY K", "READ F"),
        "RELATIVE" => ("RELATIVE ACCESS DYNAMIC\n        RELATIVE KEY N", "READ F"),
        _ => ("SEQUENTIAL", "READ F"),
    };
    let deletes = if organization == "SEQUENTIAL" { "" } else { "        WHEN 'DELE' DELETE F\n" };
    head.to_string()
        + &fixed(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. STORE.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'STORE'\n        ORGANIZATION {kind}\n        {clauses}\n        FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n   02 K PIC X(2).\n   02 V PIC X(3).\nWORKING-STORAGE SECTION.\n01 S.\n   02 S1 PIC X.\n   02 S2 PIC X.\n01 N PIC 9(4).\nLINKAGE SECTION.\n01 ACT.\n   02 ACT-V PIC X(4).\n   02 ACT-K PIC 9(2).\n\
             PROCEDURE DIVISION USING ACT.\n    MOVE ACT-K TO N\n    IF ACT-V = 'READ' MOVE SPACES TO R END-IF\n    IF ACT-V NOT = 'SHUT' AND 'FREE' AND 'COMM' AND 'ROLL'\n        MOVE ACT-K TO K\n        MOVE 'new' TO V\n    END-IF\n    EVALUATE ACT-V\n\
             \x20       WHEN 'MAKE'\n            OPEN OUTPUT F\n            PERFORM VARYING N FROM 1 BY 1 UNTIL N > 3\n                MOVE N(3:2) TO K\n                MOVE 'old' TO V\n                WRITE R\n            END-PERFORM\n            CLOSE F\n\
             \x20       WHEN 'UPDT' OPEN I-O F\n        WHEN 'LOOK' OPEN INPUT F\n        WHEN 'SHUT' CLOSE F\n        WHEN 'READ' {reads}\n        WHEN 'REWR' REWRITE R\n{deletes}{more}    END-EVALUATE\n\
             \x20   EVALUATE TRUE\n        WHEN S1 = '9' AND S2 = X'44' DISPLAY ACT ' 9/068'\n        WHEN S1 = '9' AND S2 = X'41' DISPLAY ACT ' 9/065'\n        WHEN ACT-V = 'READ' AND S = '00' DISPLAY ACT ' ' R\n        WHEN OTHER DISPLAY ACT ' ' S\n    END-EVALUATE\n    EXIT PROGRAM.\n"
        ))
}

const UNLOCKS: &str = "        WHEN 'FREE' UNLOCK F\n        WHEN 'COMM' COMMIT\n        WHEN 'ROLL' ROLLBACK\n";
const LOCKS: &str = "        WHEN 'KEEP' READ F WITH LOCK\n        WHEN 'WAIT' READ F WITH WAIT\n";
const ADDS: &str = "        WHEN 'ADDS' WRITE R\n";

/// Steps of [`keeper`]: the group whose process does it, none for the run itself, what, and what that displays.
type Steps<'s> = &'s [(&'s str, &'s str, &'s str)];

/// The calls of STORE for the steps, and what they display.
fn steps_of(steps: Steps) -> (String, String) {
    let act = |g: &str, act: &str| match g {
        "" => format!("    MOVE '{act}' TO WS-NAME\n    CALL 'STORE' USING WS-NAME\n"),
        _ => format!("    MOVE '{act}' TO IN-DATA\n    MOVE 6 TO IN-LEN\n{}", call(g, "STORE", 0, 10, g)),
    };
    let shown = |g: &str, act: &str, what: &str| format!("{act} {what}\n{}", if g.is_empty() { String::new() } else { format!("{g} 00000\n  0002 [OK        ]\n") });
    (steps.iter().map(|(g, a, _)| act(g, a)).collect(), steps.iter().map(|(g, a, what)| shown(g, a, what)).collect())
}

fn serves() -> String {
    service("SERVES", &format!("    MOVE A(1:6) TO WS-NAME\n    CALL 'STORE' USING WS-NAME\n{OK}"))
}

fn of_the_store() -> String {
    programs(&[("G", "STORE", "SERVES"), ("H", "STORE", "SERVES")]) + "[files]\nSTORE = \"STORE\"\n"
}

/// All steps have to go as told; with `refused` one more after them is refused with these texts.
fn locks_of_processes(name: &str, options: &[&str], store: &str, steps: Steps, refused: Option<(&str, &str, &[&str])>) {
    let p = Place::new(&format!("process-locks-{name}"));
    let (procedure, shown) = steps_of(steps);
    let last = refused.map(|(g, act, _)| steps_of(&[(g, act, "")]).0).unwrap_or_default();
    let (code, out, messages) = p.run_programs(options, &of_the_store(), &(rpc1("OPEN", "OPEN") + &procedure + &last), &[store.to_string(), serves()]);
    assert_eq!(out, format!("OPEN 00000\n{shown}"), "{name}: {code}\n{messages}");
    match refused {
        None => assert_eq!(code, 0, "{name}: {messages}"),
        Some((_, _, texts)) => assert!(code != 0 && texts.iter().all(|t| messages.contains(t)) && !messages.contains("same run unit"), "{name}: {code}\n{messages}"),
    }
}

/// The processes of the client and of the service groups are run units of their own (PCBL0114, (9)) which have a relative or indexed file together
/// (HRLHLHPDFA07, HRLHLHPDF611): a record which one has locked gives READ, REWRITE and DELETE of another one the status 9/068 (BKFHFHSHAFS010,
/// BKFHFHSHAFS012, HRLHLHPDFB07, HRLHLHPDF80B). The lock stays when the service program comes back, until the next I/O of its own process, REWRITE too
/// (BKFHFHSHAFS008), or CLOSE. COMMIT, ROLLBACK (HRLHLHPDF808, HRLHLHPDFB06) and UNLOCK (HRLHLHPDFC0A) free only what their own run unit has locked. Each finds at
/// once what another one wrote.
#[test]
fn record_locks_between_processes_pcbl0114_hrlhlhpdfa07_hrlhlhpdf611_bkfhfhshafs008_bkfhfhshafs010_bkfhfhshafs012_hrlhlhpdf808_hrlhlhpdfb06_hrlhlhpdfc0a() {
    let automatic: Steps = &[
        ("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("H", "LOOK00", "00"),
        ("", "READ01", "01old"), ("G", "READ01", "9/068"), ("G", "REWR01", "9/068"), ("G", "DELE01", "9/068"), ("H", "READ01", "9/068"),
        ("G", "READ02", "02old"), ("", "READ03", "03old"), ("G", "READ01", "01old"), ("", "READ02", "02old"), ("", "REWR02", "00"), ("G", "READ02", "02new"),
        ("H", "READ02", "9/068"), ("G", "ADDS04", "00"), ("H", "READ02", "02new"),
        ("", "READ04", "04new"), ("G", "COMM00", "00"), ("G", "ROLL00", "00"), ("G", "FREE00", "00"), ("G", "READ04", "9/068"),
        ("", "COMM00", "00"), ("G", "READ04", "04new"), ("", "FREE00", "00"), ("", "REWR04", "9/068"), ("G", "ROLL00", "00"), ("", "READ04", "04new"),
        ("", "FREE00", "00"), ("G", "READ04", "04new"), ("G", "SHUT00", "00"), ("", "DELE04", "00"), ("", "READ01", "01old"), ("", "SHUT00", "00"), ("H", "READ01", "01old"), ("H", "READ04", "23"), ("H", "SHUT00", "00"),
        ("G", "UPDT00", "00"), ("G", "REWR03", "00"),
    ];
    let manual: Steps = &[
        ("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "READ01", "01old"), ("G", "KEEP01", "00"), ("", "READ01", "9/068"), ("", "KEEP01", "9/068"), ("", "READ02", "02old"),
        ("", "FREE00", "00"), ("", "REWR01", "9/068"), ("G", "FREE00", "00"), ("", "REWR01", "00"), ("G", "READ01", "01new"),
    ];
    for organization in ["INDEXED", "RELATIVE"] {
        let of = |head: &str, clauses: &str, more: &str| keeper(head, organization, clauses, more);
        locks_of_processes(&format!("automatic-{organization}"), &[], &of("", "LOCK MODE IS AUTOMATIC", &[ADDS, UNLOCKS].concat()), automatic, None);
        locks_of_processes(&format!("autolock-{organization}"), &[], &of("      $SET AUTOLOCK\n", "", &[ADDS, UNLOCKS].concat()), automatic, None);
        locks_of_processes(&format!("manual-{organization}"), &[], &of("", "LOCK MODE IS MANUAL", &[LOCKS, UNLOCKS].concat()), manual, None);
    }
}

/// The same for a record sequential file, whose READ takes the next record and stays before one with 9/068 (HRLHLHPDFB03, HRLHLHPDF611, BKFHFHSHAFS012).
#[test]
fn record_locks_of_sequential_files_between_processes_pcbl0114_hrlhlhpdfb03_hrlhlhpdf611_bkfhfhshafs012() {
    let steps: Steps = &[
        ("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "READ00", "01old"), ("G", "READ00", "9/068"), ("", "READ00", "02old"), ("G", "READ00", "01old"), ("G", "REWR01", "00"),
        ("G", "READ00", "9/068"), ("", "SHUT00", "00"), ("G", "READ00", "02old"), ("", "LOOK00", "00"), ("", "READ00", "01new"),
    ];
    locks_of_processes("sequential", &[], &keeper("", "SEQUENTIAL", "LOCK MODE IS AUTOMATIC", UNLOCKS), steps, None);
}

/// READ WITH WAIT (HRLHLHPDFB03) and RETRYLOCK (HRCDRHCDIR5P) of a record which another process has locked are refused, as that one goes on only when
/// this one gives back control. What no page settles is asked as inside a run unit, UFI033 at the OPEN, UFI034 and UFI035 at the record, and names the
/// other process. UFI036 is not: UNLOCK frees what its own run unit has locked (HRLHLHPDFC0A).
#[test]
fn what_is_refused_of_locks_between_processes_hrlhlhpdfb03_hrcdrhcdir5p_ufi033_ufi034_ufi035_pcbl0114() {
    let manual = keeper("", "INDEXED", "LOCK MODE IS MANUAL", LOCKS);
    let both = [("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00")];
    let with = |more: Steps<'static>| [&both[..], more].concat();
    let process = "a file of another process of the run (PCBL0114, (9))";
    let waits: &[&str] = &["WITH WAIT: ", process, "has locked it, which cannot free it while the READ waits"];
    locks_of_processes("wait-service", &[], &manual, &with(&[("", "KEEP01", "00")]), Some(("G", "WAIT01", waits)));
    locks_of_processes("wait-client", &[], &manual, &with(&[("G", "KEEP01", "00"), ("", "WAIT02", "00")]), Some(("", "WAIT01", waits)));
    let retries = keeper("      $SET AUTOLOCK RETRYLOCK\n", "RELATIVE", "", "");
    locks_of_processes("retry", &[], &retries, &with(&[("", "READ01", "01old")]), Some(("G", "READ01", &["RETRYLOCK", process])));

    let sharing = keeper("", "INDEXED", "SHARING WITH ALL OTHER", "");
    let other = "which the file F of another process of the run, a run unit of its own, has open I-O";
    locks_of_processes("sharing", &[], &sharing, &both[..2], Some(("G", "UPDT00", &["UFI033", other])));
    locks_of_processes("sharing-accepted", &["--unspecified", "UFI033=unguaranteed"], &sharing, &with(&[("", "READ01", "01old"), ("G", "REWR01", "00"), ("", "READ01", "01new")]), None);
    let automatic = keeper("", "INDEXED", "LOCK MODE IS AUTOMATIC", "");
    let failed = with(&[("", "READ01", "01old"), ("", "READ09", "23")]);
    locks_of_processes("failed", &[], &automatic, &failed, Some(("G", "READ01", &["UFI035", "as it is not known whether", process])));
    let accepted = [&failed[..], &[("G", "READ01", "01old")]].concat();
    locks_of_processes("failed-accepted", &["--unspecified", "UFI035=unguaranteed"], &automatic, &accepted, None);

    let ignores = keeper("", "INDEXED", "LOCK MODE IS AUTOMATIC", "        WHEN 'IGNO' READ F WITH IGNORE LOCK\n");
    let ignored = with(&[("", "IGNO01", "00")]);
    locks_of_processes("ignored", &[], &ignores, &ignored, Some(("G", "READ01", &["UFI034", "as it is not known whether", process])));
    locks_of_processes("ignored-accepted", &["--unspecified", "UFI034=unguaranteed"], &ignores, &[&ignored[..], &[("G", "READ01", "01old")]].concat(), None);

    // In a version before the locks inside a run unit (HRFLRHEXFH1W) there are none here either.
    let p = Place::new("process-locks-early");
    p.run_programs(&[], &of_the_store(), &(rpc1("OPEN", "OPEN") + &steps_of(&both[..]).0), &[automatic, serves()]);
    let arguments: Vec<&str> = RUN.iter().map(|a| if *a == "MF" { "MF:LEVEL-12" } else { *a }).chain(["--rules", "MF", "p0.cbl", "p1.cbl"]).collect();
    let (code, out, messages) = shown(p.command(&arguments).output().unwrap());
    assert!(code != 0 && out == format!("OPEN 00000\n{}", steps_of(&both[..2]).1) && messages.contains(other) && messages.contains("which are not done here"), "{code} {out}\n{messages}");

    // Two descriptions of a sequential file which differ, in the program of the service.
    let p = Place::new("process-locks-differ");
    let store = keeper("", "SEQUENTIAL", "LOCK MODE IS AUTOMATIC", "");
    let other_store = store.replace("PROGRAM-ID. STORE", "PROGRAM-ID. STORE2").replace("V PIC X(3)", "V PIC X(4)");
    let (procedure, shown) = steps_of(&both[..2]);
    let last = steps_of(&[("G", "UPDT00", "")]).0;
    let sources = [store, serves().replace("CALL 'STORE'", "CALL 'STORE2'"), other_store];
    let (code, out, messages) = p.run_programs(&[], &of_the_store(), &(rpc1("OPEN", "OPEN") + &procedure + &last), &sources);
    assert!(code != 0 && out == format!("OPEN 00000\n{shown}") && messages.contains(other) && messages.contains("the two do not describe its records in the same way"), "{code} {out}\n{messages}");
}

/// READ NEXT of a relative file which comes to a record that another process has locked, while RELATIVE KEY has another number: 9/068, and whether the item gets that
/// number no page tells (HRLHLHPDFB03), the point UFI037. The program goes on until it uses the item. Where its uses are not followed, as another item gets its
/// address, the READ is refused, and names the other process.
#[test]
fn the_number_of_a_record_locked_by_another_process_ufi037_hrlhlhpdfb03_pcbl0114() {
    let store = |then: &str| keeper("", "RELATIVE", "LOCK MODE IS AUTOMATIC", &format!("        WHEN 'NEXT' READ F NEXT\n{then}"));
    let used = store("        WHEN 'USES' READ F NEXT MOVE N TO K\n");
    let reached = store("        WHEN 'ADDR' SET ADDRESS OF ACT TO ADDRESS OF N\n");
    let before: Steps = &[("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "READ01", "01old")];
    let nexts: Steps = &[("G", "NEXT09", "9/068"), ("G", "NEXT01", "9/068")];
    locks_of_processes("number", &[], &store(""), &[before, nexts].concat(), None);

    let texts: &[&str] = &["UFI037", "N is used, but READ NEXT or PREVIOUS of the file F came to a locked record (9/068)"];
    locks_of_processes("number-used", &[], &used, &[before, nexts].concat(), Some(("G", "USES09", texts)));
    let texts: &[&str] = &["UFI037", "READ NEXT or PREVIOUS of the file F, whose next record a file of another process of the run (PCBL0114, (9)) has locked, as its RELATIVE KEY has another number"];
    locks_of_processes("number-reached", &[], &reached, before, Some(("G", "NEXT09", texts)));

    let accept: &[&str] = &["--unspecified", "UFI037=unguaranteed"];
    locks_of_processes("number-used-accepted", accept, &used, &[before, &[("G", "USES09", "9/068")]].concat(), None);
    locks_of_processes("number-reached-accepted", accept, &reached, &[before, nexts].concat(), None);
}

/// The same where the locked record belongs to a separate run, after one of another process was found: the text names the run (UFI037, HRLHLHPDFB03).
#[test]
fn the_number_of_a_record_locked_by_another_run_ufi037_hrlhlhpdfb03_pcbl0114() {
    let p = Place::new("process-locks-number-run");
    let store = keeper("", "RELATIVE", "LOCK MODE IS AUTOMATIC", "        WHEN 'NEXT' READ F NEXT\n        WHEN 'ADDR' SET ADDRESS OF ACT TO ADDRESS OF N\n");
    let sources = [store, serves()];
    let description = of_the_store();
    let accepts = description.replacen("format = 1\n", "format = 1\naccept = \"standard-input\"\n", 1);
    let (procedure, shown_first) = steps_of(&[("", "MAKE00", "00"), ("", "UPDT00", "00"), ("", "READ01", "01old")]);
    let (first, out) = p.waiting_with(&accepts, &(procedure + WAIT), &sources);
    assert_eq!(out, shown_first);
    let (procedure, shown_second) = steps_of(&[("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "READ03", "03old"), ("G", "REWR03", "9/068")]);
    let last = steps_of(&[("G", "NEXT09", "")]).0;
    let (code, out, messages) = p.run_programs(&[], &description, &(rpc1("OPEN", "OPEN") + &procedure + &last), &sources);
    let text = "READ NEXT or PREVIOUS of the file F, whose next record another run has locked, as its RELATIVE KEY has another number (UFI037 ";
    assert!(code != 0 && out == format!("OPEN 00000\n{shown_second}") && messages.contains(text), "{code} {out}\n{messages}");
    assert_eq!(first.end().0, 0);
}

/// How long a lock stays: START frees none (HRLHLHPDF209); with LOCK ON MULTIPLE RECORDS the next I/O of the process frees none either, but COMMIT, UNLOCK and
/// CLOSE do (HRLHLHPDF209), and with WRITELOCK a REWRITE locks too (HRCDRHCDIR7C).
#[test]
fn how_long_a_process_keeps_its_locks_hrlhlhpdf209_hrcdrhcdir7c_pcbl0114() {
    let starts = "        WHEN 'STRT' START F\n";
    let single: Steps = &[
        ("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "READ01", "01old"), ("", "STRT02", "00"), ("G", "READ01", "9/068"), ("", "READ02", "02old"), ("G", "READ01", "01old"),
    ];
    let several: Steps = &[
        ("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "READ01", "01old"), ("", "READ02", "02old"), ("G", "READ01", "9/068"), ("G", "READ02", "9/068"), ("G", "READ03", "03old"),
        ("", "REWR01", "00"), ("G", "READ01", "9/068"), ("G", "READ03", "03old"), ("G", "COMM00", "00"), ("", "READ03", "03old"), ("G", "READ02", "9/068"), ("", "COMM00", "00"), ("G", "READ01", "01new"), ("G", "READ02", "02old"),
        ("", "READ02", "9/068"), ("G", "FREE00", "00"), ("", "READ02", "02old"), ("", "SHUT00", "00"), ("G", "READ02", "02old"),
    ];
    let writes: Steps = &[("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "REWR03", "00"), ("G", "READ03", "9/068"), ("", "COMM00", "00"), ("G", "READ03", "03new")];
    const MANY: &str = "LOCK MODE IS AUTOMATIC WITH LOCK ON MULTIPLE RECORDS";
    for organization in ["INDEXED", "RELATIVE"] {
        locks_of_processes(&format!("start-{organization}"), &[], &keeper("", organization, "LOCK MODE IS AUTOMATIC", starts), single, None);
        locks_of_processes(&format!("many-{organization}"), &[], &keeper("", organization, MANY, UNLOCKS), several, None);
        locks_of_processes(&format!("write-lock-{organization}"), &[], &keeper("      $SET WRITELOCK\n", organization, MANY, UNLOCKS), writes, None);
    }
}

/// What two processes have open together as two files of one run unit do: a record sequential file EXTEND and EXTEND, EXTEND and INPUT, where AUTOLOCK shares it
/// (HRLHLHPDFB02, HRLHLHPDFA07); a line sequential file I-O, which has no locks for records (HRLHLHPDF209). EXTEND of a relative or indexed file has it alone, and
/// one side without the clause keeps the other one from it: 9/065 (HRLHLHPDFA07).
#[test]
fn which_files_processes_have_together_hrlhlhpdfa07_hrlhlhpdfb02_hrlhlhpdf209_pcbl0114() {
    let more = [ADDS, "        WHEN 'EXTE' OPEN EXTEND F\n"].concat();
    let sequential = keeper("      $SET AUTOLOCK\n", "SEQUENTIAL", "", &more);
    let steps: Steps = &[
        ("", "MAKE00", "00"), ("", "EXTE00", "00"), ("G", "EXTE00", "00"), ("H", "LOOK00", "00"), ("", "ADDS04", "00"), ("G", "ADDS05", "00"), ("", "SHUT00", "00"), ("G", "SHUT00", "00"), ("H", "SHUT00", "00"),
        ("", "LOOK00", "00"), ("", "READ00", "01old"), ("", "READ00", "02old"), ("", "READ00", "03old"), ("", "READ00", "04new"), ("", "READ00", "05new"), ("", "READ00", "10"),
    ];
    locks_of_processes("extend", &[], &sequential, steps, None);
    let lines = sequential.replace("ORGANIZATION SEQUENTIAL", "ORGANIZATION LINE SEQUENTIAL");
    let steps: Steps = &[
        ("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "READ00", "01old"), ("G", "READ00", "01old"), ("G", "REWR01", "00"), ("", "READ00", "02old"), ("", "SHUT00", "00"), ("G", "SHUT00", "00"),
        ("", "LOOK00", "00"), ("", "READ00", "01new"),
    ];
    // How the lines end has to be told.
    let rules = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("opentp1-unix-{}.toml", std::process::id()));
    std::fs::write(&rules, "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
    locks_of_processes("lines", &["--rules", rules.to_str().unwrap()], &lines, steps, None);
    std::fs::remove_file(&rules).unwrap();
    for organization in ["INDEXED", "RELATIVE"] {
        let store = keeper("", organization, "LOCK MODE IS AUTOMATIC", &more).replace("ACCESS DYNAMIC", "ACCESS SEQUENTIAL");
        let steps: Steps = &[("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "EXTE00", "9/065"), ("", "SHUT00", "00"), ("G", "EXTE00", "00"), ("", "UPDT00", "9/065"), ("", "LOOK00", "9/065"), ("G", "ADDS04", "00"), ("G", "SHUT00", "00")];
        locks_of_processes(&format!("extend-{organization}"), &[], &store, steps, None);

        let p = Place::new(&format!("process-locks-one-side-{organization}"));
        let store = keeper("", organization, "LOCK MODE IS AUTOMATIC", "");
        let without = store.replace("LOCK MODE IS AUTOMATIC", "").replace("PROGRAM-ID. STORE", "PROGRAM-ID. STORE2");
        let (procedure, shown) = steps_of(&[("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "9/065"), ("", "SHUT00", "00"), ("G", "UPDT00", "00"), ("", "UPDT00", "9/065")]);
        let sources = [store, serves().replace("CALL 'STORE'", "CALL 'STORE2'"), without];
        let (code, out, messages) = p.run_programs(&[], &of_the_store(), &(rpc1("OPEN", "OPEN") + &procedure), &sources);
        assert_eq!((code, out), (0, format!("OPEN 00000\n{shown}")), "{messages}");
    }
}

/// A record which a process has read without a lock, and another one deletes before the REWRITE in sequential access: the point UFI028, as inside a run unit
/// (HRLHLHPDFB07).
#[test]
fn a_record_deleted_by_another_process_ufi028_hrlhlhpdfb07_pcbl0114() {
    let store = keeper("", "INDEXED", "LOCK MODE IS MANUAL", "").replace("ACCESS DYNAMIC", "ACCESS SEQUENTIAL");
    let before: Steps = &[("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "READ00", "01old"), ("G", "READ00", "01old"), ("G", "DELE01", "00")];
    locks_of_processes("deleted", &[], &store, before, Some(("", "REWR01", &["UFI028", "REWRITE of the record of the file F which was read last, as another file deleted it meanwhile"])));
    let accepted = [before, &[("", "REWR01", "23")]].concat();
    locks_of_processes("deleted-accepted", &["--unspecified", "UFI028=unguaranteed"], &store, &accepted, None);
}

/// Another run beside one with two processes which have the file open: it finds the locks of both (BKFHFHSHAFS012), and what they left open is written at the end of
/// the run (HRLHLHCPRO01U019).
#[test]
fn another_run_beside_two_processes_bkfhfhshafs012_hrlhlhcpro01u019() {
    let p = Place::new("process-locks-run");
    let sources = [keeper("", "INDEXED", "LOCK MODE IS AUTOMATIC", ""), serves()];
    let (procedure, shown_first) = steps_of(&[("", "MAKE00", "00"), ("", "UPDT00", "00"), ("G", "UPDT00", "00"), ("", "READ01", "01old"), ("G", "REWR03", "00"), ("G", "READ02", "02old")]);
    let description = of_the_store();
    let accepts = description.replacen("format = 1\n", "format = 1\naccept = \"standard-input\"\n", 1);
    let (first, out) = p.waiting_with(&accepts, &(rpc1("OPEN", "OPEN") + &procedure + WAIT), &sources);
    assert_eq!(out, format!("OPEN 00000\n{shown_first}"));
    let (procedure, shown_second) = steps_of(&[("", "UPDT00", "00"), ("", "READ01", "9/068"), ("", "READ02", "9/068"), ("", "READ03", "03new")]);
    let (code, out, messages) = p.run_programs(&[], &description, &procedure, &sources);
    assert_eq!((code, out), (0, shown_second), "{messages}");
    assert_eq!(first.end().0, 0);
    let (procedure, shown_last) = steps_of(&[("", "UPDT00", "00"), ("", "READ01", "01old"), ("", "READ02", "02old"), ("", "READ03", "03new")]);
    let (code, out, messages) = p.run_programs(&[], &description, &procedure, &sources);
    assert_eq!((code, out), (0, shown_last), "{messages}");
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

/// A project with one level of a point for `main.cbl` and another for `service.cbl`.
fn levels_of_two_files(code: &str, first: &str, below: &str) -> String {
    format!("[project]\nsources = [\".\"]\n[source]\ndialect = \"mf\"\n[unspecified]\nrules = {{ {code} = \"{first}\" }}\n[[override]]\nfiles = \"service.cbl\"\nunspecified = {{ rules = {{ {code} = \"{below}\" }} }}\n")
}

/// The points of a service program take the policy of its source file, not of the main program which calls it
/// (docs/unspecified-behaviour.md, "Configuration"): no level accepts them, and the refusal tells which was asked. UTP006,
/// UTP008, UTP009, UTP010 and UTP011 (PCBL0030); UTP028 is in xopen/mod.rs.
#[test]
fn points_of_a_service_program_take_the_policy_of_its_file_pcbl0030() {
    let p = Place::new("spp-policy");
    let services = programs(&[("G", "S", "SVPGM")]);
    let main = program(&format!("{}{}", rpc1("OPEN", "OPEN"), call("G", "S", 0, 10, "CALL")));
    let begins = trn("BEGIN", "BEGIN").replace("    DISPLAY 'BEGIN ' TRN-STATUS\n", "") + OK;
    let short = service_with("SVPGM", "PROCEDURE DIVISION USING L-IN L-LEN L-OUT.\n", "");
    let cases = [("UTP006", service("SVPGM", "    STOP RUN\n")), ("UTP008", short), ("UTP009", service("SVPGM", "    DISPLAY A\n")), ("UTP010", service("SVPGM", "    DISPLAY C(1:1)\n")), ("UTP011", service("SVPGM", &begins))];
    p.write("in.toml", &services);
    p.write("main.cbl", &main);
    for (code, text) in cases {
        p.write("service.cbl", &text);
        for (first, below) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
            p.write("cobaltite.toml", &levels_of_two_files(code, first, below));
            let (exit, _, messages) = shown(p.command(&["run", "--project", ".", "--input", "in.toml", "main.cbl", "service.cbl"]).output().unwrap());
            assert!(exit != 0 && messages.contains(&format!("({code} ")), "{code} {first} {below}: {messages}");
            assert_eq!(messages.contains("unguaranteed was asked"), below == "unguaranteed", "{code} {first} {below}: {messages}");
        }
    }
}

/// UTP018 in a service program takes the policy of its source file (docs/unspecified-behaviour.md, "Configuration"; the guide,
/// docs/using/input/README.md, names it): accepted there it goes on with a warning, also where the main program refuses it, and the
/// other way round the run stops at its CALL of CBLDCTAM (PCBL0134).
#[test]
fn order_of_a_hash_table_takes_the_policy_of_its_file_utp018_pcbl0134() {
    let p = Place::new("tam-hash-policy").with_files();
    let services = programs(&[("G", "S", "SVPGM")]).replace(TRANSACTIONS, "");
    p.write("in.toml", &(files() + &services));
    p.write("main.cbl", &program(&[rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN"), call("G", "S", 0, 10, "CALL")].concat()));
    p.write("service.cbl", &service("SVPGM", &[get("FTPR", "", "", "FIRST"), OK.into()].concat()));
    for (first, below) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
        p.write("cobaltite.toml", &levels_of_two_files("UTP018", first, below));
        let (exit, out, messages) = shown(p.command(&["run", "--project", ".", "--input", "in.toml", "main.cbl", "service.cbl"]).output().unwrap());
        let accepts = below == "unguaranteed";
        assert_eq!((exit == 0, out.contains("FIRST 00000 [K001AAAAAA]\n")), (accepts, accepts), "{first} {below}: {exit} {out}\n{messages}");
        assert_eq!((messages.contains("(UTP018 "), messages.contains("warning: UTP018 ")), (!accepts, accepts), "{first} {below}: {messages}");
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

/// A compiled program with an S1 `[opentp1]` description does what `cobaltite run` does (PCBL0124),
/// and one with a description outside S1 does not start; Java refuses `[opentp1]` (OTP-001, OTP-107).
#[test]
fn compiled_programs_refuse_opentp1_pcbl0124() {
    let p = Place::new("compiled");
    let procedure = rpc1("OPEN", "OPEN");
    let (code, out, messages) = p.run_both(TRANSACTIONS, &procedure);
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\n"), "{messages}");
    p.write("main.cbl", &program(&procedure));
    let Some(_binary) = p.compile_both(&[], &["main.cbl"]) else { return };
    // The same with service requests and a service program (PCBL0029, PCBL0030, PCBL0129).
    let served = format!("{}[[opentp1.requests]]\ngroup = \"G\"\nname = \"S\"\ninput = \"A\"\nanswer-length = 1\n", programs(&[("G", "S", "SVPGM")]));
    for description in [served.as_str(), "format = 1\n[opentp1]\nrequests = []\n"] {
        p.write("in.toml", description);
        let (code, out, messages) = p.run_compiled();
        assert_eq!((code, out.as_str()), (3, ""), "{code} {out}\n{messages}");
        assert_eq!(messages.trim_end(), NOT_SINGLE, "{messages}");
    }
}

/// OTP-126: CHAIN (HRLHLHPDF806) in a run with `[opentp1]` is refused before anything runs or is displayed, whichever program of
/// the run has it, in `run` and compiled programs with the same words and place, as the pages of the guide quote them; Java
/// refuses CHAIN itself. No page of OpenTP1 (PCBL0124) or of CHAIN tells what becomes of the process of OpenTP1.
#[test]
fn chain_with_opentp1_is_refused_before_the_run_hrlhlhpdf806_pcbl0124() {
    let text = "not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process";
    for (page, guide) in [
        ("calls.md", include_str!("../../../docs/using/calls.md")),
        ("zh calls.md", include_str!("../../../docs/zh/using/calls.md")),
        ("ja calls.md", include_str!("../../../docs/ja/using/calls.md")),
        ("input", include_str!("../../../docs/using/input/README.md")),
        ("zh input", include_str!("../../../docs/zh/using/input/README.md")),
        ("ja input", include_str!("../../../docs/ja/using/input/README.md")),
    ] {
        assert!(guide.contains(&format!("`{text}`")), "{page} does not quote the message");
    }
    let p = Place::new("chain");
    let target = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\n    DISPLAY 'IN S'\n    GOBACK.\n");
    let at = |source: &str, what: &str| source.lines().position(|l| l.contains(what)).unwrap() + 1;
    let open = rpc1("OPEN", "OPEN");
    // The program which calls OpenTP1 has the CHAIN, by a literal and by an item; and a CHAIN which is not reached.
    for procedure in [
        format!("{open}    CHAIN 'S'\n"),
        format!("{open}    MOVE 'S' TO WS-NAME\n    CHAIN WS-NAME\n"),
        format!("{open}    STOP RUN.\nP2.\n    CHAIN 'S'\n"),
    ] {
        let (code, out, messages) = p.run_both_programs(&[], TRANSACTIONS, &procedure, std::slice::from_ref(&target));
        assert_eq!((code, out.as_str()), (3, ""), "{messages}");
        let line = at(&program(&procedure), "CHAIN ");
        assert!(messages.contains(&format!("main.cbl:{line}:12: {text}")), "{messages}");
    }
    // Another program of the run has it, and the first one only calls OpenTP1.
    let chains = target.replace("DISPLAY 'IN S'", "CHAIN 'MAIN'");
    let (code, out, messages) = p.run_both_programs(&[], TRANSACTIONS, &open, std::slice::from_ref(&chains));
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert!(messages.contains(&format!("p0.cbl:{}:12: {text}", at(&chains, "CHAIN "))), "{messages}");
    // A refused program of OpenTP1 is told first, by both.
    let both = "    CHAIN 'S'\n    CALL 'CBLDCADT' USING RPC-AREA\n";
    let (code, out, messages) = p.run_both_programs(&[], TRANSACTIONS, both, std::slice::from_ref(&target));
    assert!((code, out.as_str()) == (3, "") && messages.contains("CALL 'CBLDCADT' of OpenTP1") && !messages.contains("CHAIN in a run"), "{code} {out} {messages}");
    // With requests, which a compiled program refuses as a whole (OTP-107).
    let (code, out, messages) = p.run_programs(&[], "format = 1\n[opentp1]\nrequests = []\n", "    CHAIN 'S'\n", std::slice::from_ref(&target));
    assert!((code, out.as_str()) == (3, "") && messages.contains(text), "{code} {out} {messages}");
    // Without `[opentp1]` the same CHAIN is executed.
    let (code, out, messages) = p.run_both_programs(&[], "format = 1\n", "    DISPLAY 'BEFORE'\n    CHAIN 'S'\n", std::slice::from_ref(&target));
    assert_eq!((code, out.as_str()), (0, "BEFORE\nIN S\n"), "{messages}");
    // Java takes no CHAIN.
    let (code, out, messages) = shown(p.command(&["java", "--preprocess", "--dialect", "MF", "main.cbl", "p0.cbl", "-o", "classes"]).output().unwrap());
    assert!(code != 0 && out.is_empty() && messages.contains("not supported in Java: CHAIN is not executed yet"), "{code} {out} {messages}");
}

/// HIT-362: a CALL of OpenTP1 is a CALL, so it is refused by name in a program of HITACHI and HITACHI64 also with `[opentp1]`
/// (3021-3-602-50, p. 352), before anything runs, by `run`, `compile` and `java`; with `--dialect MF`, which the guide names
/// (docs/using/hitachi.md), the same program runs (PCBL0124).
#[test]
fn hitachi_programs_with_opentp1_refuse_its_calls_pcbl0124() {
    for page in [include_str!("../../../docs/using/hitachi.md"), include_str!("../../../docs/zh/using/hitachi.md"), include_str!("../../../docs/ja/using/hitachi.md")] {
        let line = page.lines().find(|l| l.contains("`CBLDCRPC`")).expect("the page tells of the calls of OpenTP1");
        for word in ["`run.program-names`", "`[opentp1]`", "`--dialect MF`", "(input/README.md#opentp1)"] {
            assert!(line.contains(word), "the page does not tell {word}: {line}");
        }
    }
    let p = Place::new("hitachi");
    p.write("in.toml", TRANSACTIONS);
    p.write("main.cbl", &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 RPC-AREA.\n   02 RPC-CODE PIC X(8) VALUE 'OPEN'.\n   02 RPC-STATUS PIC X(5) VALUE SPACES.\n   02 FILLER PIC X(3) VALUE SPACES.\n   02 RPC-C PIC S9(9) COMP VALUE ZERO.\n   02 RPC-D PIC S9(9) COMP VALUE ZERO.\n   02 RPC-SERVICE PIC X(32) VALUE SPACES.\n   02 RPC-GROUP PIC X(32) VALUE SPACES.\nPROCEDURE DIVISION.\n    DISPLAY 'BEFORE'\n    CALL 'CBLDCRPC' USING RPC-AREA\n    DISPLAY 'OPEN ' RPC-STATUS\n    MOVE 'CLOSE' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA\n    DISPLAY 'CLOSE ' RPC-STATUS\n    STOP RUN.\n"));
    for dialect in ["HITACHI", "HITACHI64"] {
        for (command, more) in [("run", ["--input", "in.toml"]), ("compile", ["-o", "h"]), ("java", ["-o", "classes"])] {
            let arguments: Vec<&str> = [command, "--preprocess", "--dialect", dialect].into_iter().chain(more).chain(["main.cbl"]).collect();
            let (code, out, messages) = shown(p.command(&arguments).output().unwrap());
            assert_eq!((code, out.as_str()), (1, ""), "{dialect} {command}: {messages}");
            assert!(messages.contains("run.program-names") && messages.contains("calls of Hitachi programs are not done yet"), "{dialect} {command}: {messages}");
        }
    }
    let (code, out, messages) = shown(p.command(&RUN).output().unwrap());
    assert_eq!((code, out.as_str()), (0, "BEFORE\nOPEN 00000\nCLOSE 00000\n"), "{messages}");
}

// -- DAM files and TAM tables --------------------------------------------------

fn literal(text: &str) -> String {
    if text.is_empty() { "SPACES".into() } else { format!("'{text}'") }
}

/// CBLDCDAM with the request code `code`, the items of one byte from byte 4 of id2 on, and the ranges of blocks; displays `label`,
/// the status code and the start of the first `shown` blocks of the data.
fn dam_as(code: &str, kinds: &str, ranges: &[(u32, u32)], length: Option<u32>, shown: usize, label: &str) -> String {
    let mut s = format!("    MOVE '{code}' TO DAM-CODE\n    MOVE {} TO DAM-KINDS\n", literal(kinds));
    if !ranges.is_empty() {
        let blocks: u32 = ranges.iter().map(|&(i, j)| if j > i { j - i + 1 } else { 1 }).sum();
        s += &format!("    MOVE {} TO DAM-D\n    MOVE {} TO DAM-E\n", ranges.len(), length.unwrap_or(blocks * 504));
    }
    for (k, (i, j)) in ranges.iter().enumerate() {
        s += &format!("    MOVE {i} TO DAM-I({n})\n    MOVE {j} TO DAM-J({n})\n", n = k + 1);
    }
    let data = if matches!(code, "OPEN" | "CLOS" | "STRT" | "END") { "" } else { " DAM-DATA" };
    s += &format!("    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ{data}\n    DISPLAY '{label} ' DAM-STATUS\n");
    (1..=shown).for_each(|n| s += &format!("    DISPLAY '  ' DAM-BLOCK({n})(1:2)\n"));
    s
}

fn dam(code: &str, kinds: &str, ranges: &[(u32, u32)], label: &str) -> String {
    dam_as(code, kinds, ranges, None, 0, label)
}

/// READ for reference without a lock, and what it reads.
fn look(from: u32, to: u32, label: &str) -> String {
    dam_as("READ", "RN", &[(from, to)], None, (to.max(from) - from + 1) as usize, label)
}

fn fill(with: char) -> String {
    format!("    MOVE ALL '{with}' TO DAM-DATA\n")
}

/// CBLDCTAM with the request code `code`, the items F to I of id2 and a key; displays `label`, the status code and the record.
fn tam(code: &str, items: &str, key: &str, label: &str) -> String {
    let (items, key) = (literal(items), literal(key));
    format!("    MOVE '{code}' TO TAM-CODE\n    MOVE {items} TO TAM-ITEMS\n    MOVE {key} TO TAM-KEY\n    CALL 'CBLDCTAM' USING TAM-AREA TAM-REQ TAM-KEY\n        TAM-REC\n    DISPLAY '{label} ' TAM-STATUS ' [' TAM-REC ']'\n")
}

/// A FxxR or FxxU, after which the record is what it found, or spaces.
fn get(code: &str, items: &str, key: &str, label: &str) -> String {
    format!("    MOVE SPACES TO TAM-REC\n{}", tam(code, items, key, label))
}

/// A MFY, MFYS or STR of a record with this key.
fn put(code: &str, record: &str, label: &str) -> String {
    format!("    MOVE '{record}' TO TAM-REC\n{}", tam(code, "", &record[..4], label))
}

fn named(item: &str, name: &str) -> String {
    format!("    MOVE '{name}' TO {item}\n")
}

/// `[opentp1]` with `keys`, the recoverable DAM file ACCOUNT of 10 blocks, WORK of 4, which is not recoverable, and the TAM
/// tables HASHED, TREE, FIXED, NOKEY, LONG and ONE.
fn files_with(keys: &str) -> String {
    let dam = |name: &str, rest: &str| format!("[[opentp1.dam]]\nname = \"{name}\"\nfile = \"{name}.dam\"\nblock-length = 504\n{rest}");
    let tam = |name: &str, length: u32, most: u32, rest: &str| format!("[[opentp1.tam]]\nname = \"{name}\"\nfile = \"{name}.tam\"\nrecord-length = {length}\nkey-length = 4\nkey-offset = 0\nrecords = {most}\n{rest}");
    [
        format!("format = 1\n[opentp1]\n{keys}"),
        dam("ACCOUNT", "physical-name = \"/opentp1/dam/account\"\n"),
        dam("WORK", "recoverable = false\nphysical-name = \"/opentp1/dam/work\"\n"),
        tam("HASHED", 10, 3, "index = \"hash\"\naccess = \"write\"\n"),
        tam("TREE", 10, 5, "index = \"tree\"\naccess = \"reclck\"\n"),
        tam("FIXED", 10, 3, "index = \"tree\"\n"),
        tam("NOKEY", 10, 3, "index = \"hash\"\naccess = \"rewrite\"\nkey-in-data = false\n"),
        tam("LONG", 32768, 2, "index = \"hash\"\naccess = \"write\"\n"),
        tam("ONE", 10, 3, "index = \"hash\"\naccess = \"write\"\n"),
    ]
    .concat()
}

fn files() -> String {
    files_with("atomic-update = true\n")
}

impl Place {
    /// The files of [`files_with`] as they are before a run.
    fn with_files(self) -> Place {
        self.write("ACCOUNT.dam", &('0'..='9').map(|c| c.to_string().repeat(504)).collect::<String>());
        self.write("WORK.dam", &('a'..='d').map(|c| c.to_string().repeat(504)).collect::<String>());
        for name in ["HASHED", "TREE", "FIXED", "NOKEY"] {
            self.write(&format!("{name}.tam"), "K001AAAAAAK003CCCCCCK005EEEEEE");
        }
        self.write("LONG.tam", &format!("K001{}", "L".repeat(32764)));
        self.write("ONE.tam", "K001AAAAAA");
        self
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.join(name)).unwrap()
    }

    /// The first character of each block of a DAM file, all of whose characters are the same.
    fn blocks(&self, name: &str) -> String {
        let all = self.read(name);
        all.as_bytes().chunks(504).map(|b| if b.iter().all(|c| *c == b[0]) { b[0] as char } else { '?' }).collect()
    }
}

/// A recoverable DAM file: OPEN (PCBL0042), READ (PCBL0043), REWT (PCBL0044), WRIT (PCBL0048) and CLOS (PCBL0039). Outside a
/// transaction only READ for reference without a lock, else 01600 (table 4-5 of 3000-3-D51-A0, PROG0147). In one, by table 4-1
/// (PROG0143): REWT without READ for update, or again, and WRIT after such a READ give 01605. What it changes is seen by it at once
/// and goes to the file with the commit; a rollback leaves the file. J = 0 is the block I alone. A file opened before the
/// transaction cannot be closed in it (01600); one opened in it is closed by its end (01603 then).
#[test]
fn recoverable_dam_files_pcbl0042_pcbl0043_pcbl0044_pcbl0048_pcbl0039_prog0143() {
    let p = Place::new("dam").with_files();
    let procedure = [
        rpc1("OPEN", "OPEN"),
        dam("OPEN", "BN", &[], "DAM OPEN"),
        dam("OPEN", "BN", &[], "DAM OPEN AGAIN"),
        look(1, 3, "READ"),
        dam("READ", "RE", &[(1, 0)], "READ WITH LOCK OUTSIDE"),
        dam("READ", "M", &[(1, 0)], "READ FOR UPDATE OUTSIDE"),
        dam("WRIT", "", &[(1, 0)], "WRIT OUTSIDE"),
        dam("REWT", "U", &[(1, 0)], "REWT OUTSIDE"),
        trn("BEGIN", "BEGIN"),
        dam("REWT", "U", &[(1, 0)], "REWT WITHOUT READ"),
        dam_as("READ", "M", &[(1, 0), (4, 5)], None, 3, "READ FOR UPDATE"),
        dam("WRIT", "", &[(4, 0)], "WRIT AFTER READ"),
        fill('x'),
        dam("REWT", "U", &[(1, 0), (1, 0)], "REWT TWICE IN ONE"),
        dam("REWT", "U", &[(1, 0)], "REWT"),
        dam("REWT", "U", &[(1, 0)], "REWT AGAIN"),
        look(1, 0, "READ"),
        dam("REWT", "C", &[(4, 5)], "CANCEL"),
        dam("REWT", "C", &[(4, 0)], "CANCEL AGAIN"),
        dam("WRIT", "", &[(4, 0)], "WRIT"),
        fill('y'),
        dam("WRIT", "", &[(4, 0)], "WRIT AGAIN"),
        dam("REWT", "U", &[(4, 0)], "REWT AFTER WRIT"),
        dam("CLOS", "", &[], "CLOS INSIDE"),
        trn("C-COMMIT", "C-COMMIT"),
        fill('z'),
        dam("WRIT", "", &[(0, 0)], "WRIT"),
        trn("C-ROLL", "C-ROLL"),
        look(0, 4, "READ"),
        trn("U-COMMIT", "U-COMMIT"),
        dam("CLOS", "", &[], "CLOS"),
        dam("CLOS", "", &[], "CLOS AGAIN"),
        trn("BEGIN", "BEGIN"),
        dam("OPEN", "F", &[], "OPEN THE WHOLE FILE"),
        fill('w'),
        dam("WRIT", "", &[(9, 0)], "WRIT"),
        trn("U-COMMIT", "U-COMMIT"),
        dam("CLOS", "", &[], "CLOS AFTER THE END"),
    ]
    .concat();
    let (code, out, messages) = p.run(&files(), &procedure);
    let expected = "OPEN 00000\nDAM OPEN 00000\nDAM OPEN AGAIN 01608\nREAD 00000\n  11\n  22\n  33\nREAD WITH LOCK OUTSIDE 01600\nREAD FOR UPDATE OUTSIDE 01600\n\
                    WRIT OUTSIDE 01600\nREWT OUTSIDE 01600\nBEGIN 00000\nREWT WITHOUT READ 01605\nREAD FOR UPDATE 00000\n  11\n  44\n  55\nWRIT AFTER READ 01605\n\
                    REWT TWICE IN ONE 01605\nREWT 00000\nREWT AGAIN 01605\nREAD 00000\n  xx\nCANCEL 00000\nCANCEL AGAIN 01605\nWRIT 00000\nWRIT AGAIN 00000\nREWT AFTER WRIT 01605\n\
                    CLOS INSIDE 01600\nC-COMMIT 00000\nWRIT 00000\nC-ROLL 00000\nREAD 00000\n  00\n  xx\n  22\n  33\n  yy\nU-COMMIT 00000\nCLOS 00000\nCLOS AGAIN 01603\n\
                    BEGIN 00000\nOPEN THE WHOLE FILE 00000\nWRIT 00000\nU-COMMIT 00000\nCLOS AFTER THE END 01603\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    assert_eq!(p.blocks("ACCOUNT.dam"), "0x23y5678w");
}

/// Tables 4-1 and 4-3 of 3000-3-D51-A0 (PROG0143, PROG0147) go by the call before (前回呼び出した関数): after READ for update and then
/// READ for reference of a block, with a lock or without, REWT gives 01605 and WRIT is possible; after another READ for
/// update REWT is possible again.
#[test]
fn dam_updates_after_a_read_for_reference_prog0143_prog0147_pcbl0044_pcbl0048() {
    let p = Place::new("dam-since").with_files();
    let steps = [
        dam("READ", "M", &[(0, 0)], "READ FOR UPDATE"),
        look(0, 0, "READ"),
        fill('x'),
        dam("REWT", "U", &[(0, 0)], "REWT"),
        dam("REWT", "C", &[(0, 0)], "CANCEL"),
        dam("WRIT", "", &[(0, 0)], "WRIT"),
        dam("READ", "M", &[(1, 0)], "READ FOR UPDATE"),
        dam("READ", "RE", &[(1, 0)], "READ WITH LOCK"),
        fill('y'),
        dam("REWT", "U", &[(1, 0)], "REWT"),
        dam("WRIT", "", &[(1, 0)], "WRIT"),
        dam("READ", "M", &[(2, 0)], "READ FOR UPDATE"),
        look(2, 0, "READ"),
        dam("READ", "M", &[(2, 0)], "READ FOR UPDATE"),
        fill('z'),
        dam("REWT", "U", &[(2, 0)], "REWT"),
    ]
    .concat();
    let procedure = [
        rpc1("OPEN", "OPEN"),
        dam("OPEN", "BN", &[], "DAM OPEN"),
        trn("BEGIN", "BEGIN"),
        steps.clone(),
        trn("U-COMMIT", "U-COMMIT"),
        named("DAM-NAME", "WORK"),
        dam("STRT", "", &[], "STRT"),
        dam("OPEN", "BN", &[], "DAM OPEN"),
        steps,
    ]
    .concat();
    let (code, out, messages) = p.run(&files(), &procedure);
    let done = |first: &str, third: &str| {
        format!(
            "READ FOR UPDATE 00000\nREAD 00000\n  {first}\nREWT 01605\nCANCEL 01605\nWRIT 00000\nREAD FOR UPDATE 00000\nREAD WITH LOCK 00000\nREWT 01605\nWRIT 00000\n\
             READ FOR UPDATE 00000\nREAD 00000\n  {third}\nREAD FOR UPDATE 00000\nREWT 00000\n"
        )
    };
    let expected = format!("OPEN 00000\nDAM OPEN 00000\nBEGIN 00000\n{}U-COMMIT 00000\nSTRT 00000\nDAM OPEN 00000\n{}", done("00", "22"), done("aa", "cc"));
    assert_eq!((code, out), (0, expected), "{messages}");
    assert_eq!((p.blocks("ACCOUNT.dam"), p.blocks("WORK.dam")), ("xyz3456789".into(), "xyzd".into()));
}

/// The other status codes of CBLDCDAM: 01600 without CBLDCRPC('OPEN    ') before it, 01690 and 01691 for the interface and the
/// request code, 01610 and 01601 for a name which is none or not defined, 01611 for the items of one byte, 01609 for D below 1,
/// 01606 for blocks which are not there, 01604 and 01641 for the length E, 01603 for the descriptor (PCBL0039, PCBL0042, PCBL0043,
/// PCBL0044, PCBL0048). A lock of the whole file is only for a file opened in a transaction (01600).
#[test]
fn status_codes_of_dam_pcbl0039_pcbl0042_pcbl0043_pcbl0044_pcbl0048() {
    let p = Place::new("dam-codes").with_files();
    let wrong = |code: &str, kinds: &str, range, e, label: &str| dam_as(code, kinds, &[range], Some(e), 0, label);
    let procedure = [
        dam("OPEN", "BN", &[], "BEFORE"),
        named("DAM-IF", "DCDAMINT"),
        dam("OPEN", "BN", &[], "INTERFACE"),
        named("DAM-IF", "DCDAMSVC"),
        dam("XXXX", "BN", &[], "CODE"),
        rpc1("OPEN", "OPEN"),
        named("DAM-NAME", "1BAD"),
        dam("OPEN", "BN", &[], "NAME"),
        named("DAM-NAME", "NONE"),
        dam("OPEN", "BN", &[], "NOT DEFINED"),
        named("DAM-NAME", "ACCOUNT"),
        dam("OPEN", "XN", &[], "F X"),
        dam("OPEN", "BX", &[], "G X"),
        dam("OPEN", "F", &[], "WHOLE OUTSIDE"),
        dam("OPEN", "B", &[], "DAM OPEN"),
        dam("READ", "XN", &[(1, 0)], "READ G X"),
        dam("READ", "RX", &[(1, 0)], "READ L X"),
        dam("READ", "RN", &[(3, 2)], "J BELOW I"),
        dam("READ", "RN", &[(0, 10)], "J TOO HIGH"),
        dam("READ", "RN", &[(10, 0)], "I TOO HIGH"),
        wrong("READ", "RN", (1, 0), 503, "READ SHORT"),
        wrong("READ", "RN", (1, 0), 505, "READ LONG"),
        "    MOVE 0 TO DAM-D\n    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ DAM-DATA\n    DISPLAY 'D 0 ' DAM-STATUS\n".into(),
        trn("BEGIN", "BEGIN"),
        dam("WRIT", "X", &[(1, 0)], "WRIT G X"),
        wrong("WRIT", "", (1, 0), 503, "WRIT SHORT"),
        wrong("WRIT", "", (1, 0), 505, "WRIT LONG"),
        dam("READ", "M", &[(1, 0)], "READ FOR UPDATE"),
        dam("REWT", "X", &[(1, 0)], "REWT G X"),
        wrong("REWT", "U", (1, 0), 503, "REWT SHORT"),
        wrong("REWT", "U", (1, 0), 505, "REWT LONG"),
        trn("U-COMMIT", "U-COMMIT"),
        "    MOVE 99 TO DAM-H\n".into(),
        dam("READ", "RN", &[(1, 0)], "DESCRIPTOR"),
    ]
    .concat();
    let (code, out, messages) = p.run(&files(), &procedure);
    let expected = "BEFORE 01600\nINTERFACE 01690\nCODE 01691\nOPEN 00000\nNAME 01610\nNOT DEFINED 01601\nF X 01611\nG X 01611\nWHOLE OUTSIDE 01600\nDAM OPEN 00000\n\
                    READ G X 01611\nREAD L X 01611\nJ BELOW I 01606\nJ TOO HIGH 01606\nI TOO HIGH 01606\nREAD SHORT 01604\nREAD LONG 00000\nD 0 01609\nBEGIN 00000\n\
                    WRIT G X 01611\nWRIT SHORT 01604\nWRIT LONG 01641\nREAD FOR UPDATE 00000\nREWT G X 01611\nREWT SHORT 01604\nREWT LONG 01641\nU-COMMIT 00000\nDESCRIPTOR 01603\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    assert_eq!(p.blocks("ACCOUNT.dam"), "0123456789");
    // Without the transaction attribute (atomic-update = false): 01600 for a recoverable file, and for another one before STRT.
    let procedure = [
        rpc1("OPEN", "OPEN"),
        dam("OPEN", "BN", &[], "ACCOUNT"),
        dam_as("STAT", "", &[], None, 0, "STAT"),
        named("DAM-NAME", "WORK"),
        dam("OPEN", "BN", &[], "WORK"),
        dam("STRT", "", &[], "STRT"),
        dam("OPEN", "BN", &[], "WORK"),
    ]
    .concat();
    let (code, out, messages) = p.run(&files_with("atomic-update = false\n"), &procedure);
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\nACCOUNT 01600\nSTAT 01600\nWORK 01600\nSTRT 00000\nWORK 00000\n"), "{messages}");
}

/// A DAM file which is not recoverable: STRT (PCBL0047) comes first, else OPEN gives 01605, and again it gives 01647; END (PCBL0040)
/// closes its files, and without STRT gives 01605. Both take two or three parameters. Its blocks go to the file at once, also
/// outside a transaction and before a rollback; WRIT after READ for update is allowed, after which REWT gives 01605 (table 4-3 of
/// 3000-3-D51-A0, PROG0147).
#[test]
fn dam_files_which_are_not_recoverable_pcbl0040_pcbl0047_prog0147() {
    let p = Place::new("dam-work").with_files();
    let procedure = [
        rpc1("OPEN", "OPEN"),
        named("DAM-NAME", "WORK"),
        dam("OPEN", "BN", &[], "DAM OPEN"),
        dam("CLOS", "", &[], "CLOS"),
        dam("END", "", &[], "END"),
        "    MOVE 'STRT' TO DAM-CODE\n    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ DAM-PHYS\n    DISPLAY 'STRT ' DAM-STATUS\n".into(),
        dam("STRT", "", &[], "STRT AGAIN"),
        dam("OPEN", "FN", &[], "DAM OPEN"),
        fill('x'),
        dam("WRIT", "", &[(0, 0)], "WRIT"),
        dam("REWT", "U", &[(1, 0)], "REWT WITHOUT READ"),
        dam("READ", "M", &[(1, 0)], "READ FOR UPDATE"),
        fill('y'),
        dam("REWT", "U", &[(1, 0)], "REWT"),
        dam("REWT", "U", &[(1, 0)], "REWT AGAIN"),
        dam("READ", "M", &[(2, 0)], "READ FOR UPDATE"),
        fill('z'),
        dam("WRIT", "", &[(2, 0)], "WRIT"),
        dam("REWT", "U", &[(2, 0)], "REWT AFTER WRIT"),
        trn("BEGIN", "BEGIN"),
        fill('w'),
        dam("WRIT", "", &[(3, 0)], "WRIT"),
        trn("U-ROLL", "U-ROLL"),
        look(0, 3, "READ"),
        dam("CLOS", "", &[], "CLOS"),
        dam("OPEN", "BN", &[], "DAM OPEN"),
        dam("END", "", &[], "END"),
        dam("STRT", "", &[], "STRT"),
        look(0, 0, "READ"),
    ]
    .concat();
    let (code, out, messages) = p.run(&files(), &procedure);
    let expected = "OPEN 00000\nDAM OPEN 01605\nCLOS 01600\nEND 01605\nSTRT 00000\nSTRT AGAIN 01647\nDAM OPEN 00000\nWRIT 00000\nREWT WITHOUT READ 01605\nREAD FOR UPDATE 00000\n\
                    REWT 00000\nREWT AGAIN 01605\nREAD FOR UPDATE 00000\nWRIT 00000\nREWT AFTER WRIT 01605\nBEGIN 00000\nWRIT 00000\nU-ROLL 00000\nREAD 00000\n  xx\n  yy\n  zz\n  ww\n\
                    CLOS 00000\nDAM OPEN 00000\nEND 00000\nSTRT 00000\nREAD 01603\n  xx\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    assert_eq!(p.blocks("WORK.dam"), "xyzw");
}

/// `dam-update-block` (`dam_update_block`, DEFI0104 of 3000-3-D52-E0): 01613 for more blocks read for update or written in a
/// transaction; with `dam-update-block-over = "flush"` only those which are read for update and not rewritten count; 01648
/// for a file which is not recoverable (PCBL0043, PCBL0048). Without the key it is 8.
#[test]
fn dam_update_block_defi0104_pcbl0043_pcbl0048() {
    let p = Place::new("dam-blocks").with_files();
    let start = [rpc1("OPEN", "OPEN"), dam("OPEN", "BN", &[], "DAM OPEN"), trn("BEGIN", "BEGIN")].concat();
    let begun = "OPEN 00000\nDAM OPEN 00000\nBEGIN 00000\n";
    let limit = |rest: &str| files_with(&format!("atomic-update = true\ndam-update-block = 3\n{rest}"));
    let procedure = [
        start.clone(),
        dam("READ", "M", &[(0, 1)], "READ 2"),
        dam("WRIT", "", &[(2, 0)], "WRIT 1"),
        dam("WRIT", "", &[(3, 0)], "WRIT 1"),
        dam("REWT", "U", &[(0, 1)], "REWT 2"),
        dam("WRIT", "", &[(3, 0)], "WRIT 1"),
        trn("C-ROLL", "C-ROLL"),
        dam("WRIT", "", &[(0, 2)], "WRIT 3"),
        dam("READ", "M", &[(3, 0)], "READ 1"),
    ]
    .concat();
    let (code, out, messages) = p.run(&limit(""), &procedure);
    let expected = format!("{begun}READ 2 00000\nWRIT 1 00000\nWRIT 1 01613\nREWT 2 00000\nWRIT 1 01613\nC-ROLL 00000\nWRIT 3 00000\nREAD 1 01613\n");
    assert_eq!((code, out), (0, expected), "{messages}");
    let procedure = [
        start.clone(),
        dam("READ", "M", &[(0, 2)], "READ 3"),
        dam("READ", "M", &[(3, 0)], "READ 1"),
        dam("WRIT", "", &[(3, 0)], "WRIT 1"),
        dam("REWT", "U", &[(0, 2)], "REWT 3"),
        dam("WRIT", "", &[(3, 5)], "WRIT 3"),
        dam("WRIT", "", &[(6, 0)], "WRIT 1"),
    ]
    .concat();
    let (code, out, messages) = p.run(&limit("dam-update-block-over = \"flush\"\n"), &procedure);
    assert_eq!((code, out), (0, format!("{begun}READ 3 00000\nREAD 1 01613\nWRIT 1 01613\nREWT 3 00000\nWRIT 3 00000\nWRIT 1 00000\n")), "{messages}");
    let (code, out, messages) = p.run(&files(), &[start, dam("WRIT", "", &[(0, 7)], "WRIT 8"), dam("WRIT", "", &[(8, 0)], "WRIT 1")].concat());
    assert_eq!((code, out), (0, format!("{begun}WRIT 8 00000\nWRIT 1 01613\n")), "{messages}");
    let procedure = [
        rpc1("OPEN", "OPEN"),
        named("DAM-NAME", "WORK"),
        dam("STRT", "", &[], "STRT"),
        dam("OPEN", "BN", &[], "DAM OPEN"),
        dam("READ", "M", &[(0, 3)], "READ 4"),
        dam("READ", "M", &[(0, 1)], "READ 2"),
        dam("WRIT", "", &[(2, 3)], "WRIT 2"),
        dam("REWT", "U", &[(0, 1)], "REWT 2"),
        dam("WRIT", "", &[(0, 2)], "WRIT 3"),
        dam("WRIT", "", &[(0, 3)], "WRIT 4"),
        dam("READ", "M", &[(0, 1)], "READ 2"),
    ]
    .concat();
    let (code, out, messages) = p.run(&limit(""), &procedure);
    let expected = "OPEN 00000\nSTRT 00000\nDAM OPEN 00000\nREAD 4 01648\nREAD 2 00000\nWRIT 2 01648\nREWT 2 00000\nWRIT 3 00000\nWRIT 4 01648\nREAD 2 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}

/// CBLDCDAM('STAT') (PCBL0046), before the file is open too: the block length, the number of blocks, 'N' for a file which can be
/// used, 'Q', 'D', 'N' or 'C' for its kind (`-d`, `-n`, `-f` of damfile, DEFI0107) and 'N' for no security, and `physical-name`.
/// 01611 for E which is not 0, 01600 for a file which is not recoverable before STRT. 01612 for H, I, J or K which is not spaces before
/// the call, as after another STAT.
#[test]
fn state_of_dam_files_pcbl0046_defi0107() {
    let p = Place::new("dam-stat").with_files();
    let stat = "    MOVE SPACES TO DAM-STATE DAM-PHYS\n    MOVE 'STAT' TO DAM-CODE\n    MOVE 0 TO DAM-D\n    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ DAM-PHYS\n    MOVE DAM-H TO SHOW-LEN\n    DISPLAY DAM-STATUS ' ' SHOW-LEN ' [' DAM-STATE(1:4) '] '\n        DAM-PHYS(1:22)\n    MOVE DAM-E TO SHOW-LEN\n    DISPLAY '  ' SHOW-LEN\n";
    let again = |label: &str| format!("    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ DAM-PHYS\n    DISPLAY '{label} ' DAM-STATUS\n");
    let more = |name: &str, rest: &str| format!("[[opentp1.dam]]\nname = \"{name}\"\nfile = \"{name}.dam\"\nblock-length = 504\nphysical-name = \"/{name}\"\n{rest}");
    let description = format!("{}{}{}", files(), more("LATER", "deferred = true\n"), more("RAW", "recoverable = false\ncacheless = true\n"));
    p.write("LATER.dam", &"L".repeat(504));
    p.write("RAW.dam", &"R".repeat(1008));
    let procedure = [
        rpc1("OPEN", "OPEN"),
        stat.into(),
        again("STATE AND NAME"),
        format!("    MOVE SPACES TO DAM-STATE\n{}", again("NAME")),
        format!("    MOVE SPACES TO DAM-PHYS\n    MOVE 'N' TO DAM-STATE\n{}", again("STATE")),
        format!("    MOVE SPACES TO DAM-STATE\n{}", again("SPACES")),
        named("DAM-NAME", "LATER"),
        stat.into(),
        named("DAM-NAME", "WORK"),
        "    MOVE 0 TO DAM-E DAM-H\n".into(),
        stat.into(),
        dam("STRT", "", &[], "STRT"),
        stat.into(),
        named("DAM-NAME", "RAW"),
        stat.into(),
        "    MOVE 1 TO DAM-D\n    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ DAM-PHYS\n    DISPLAY 'E 1 ' DAM-STATUS\n".into(),
    ]
    .concat();
    let (code, out, messages) = p.run(&description, &procedure);
    let blank = " ".repeat(22);
    let expected = format!(
        "OPEN 00000\n00000 0010 [NQN ] /opentp1/dam/account  \n  0504\nSTATE AND NAME 01612\nNAME 01612\nSTATE 01612\nSPACES 00000\n00000 0001 [NDN ] /LATER{}\n  0504\n01600 0000 [    ] {blank}\n  0000\nSTRT 00000\n00000 0004 [NNN ] /opentp1/dam/work     \n  0504\n00000 0002 [NCN ] /RAW{}\n  0504\nE 1 01611\n",
        " ".repeat(16),
        " ".repeat(18)
    );
    assert_eq!((code, out), (0, expected), "{messages}");
}

/// Two branches of a transaction: a block which the client wrote gives its service 01602, unless it is read without a lock, and what
/// the service wrote the client, as DAM locks by branch (PROG0146 of 3000-3-D51-A0); both commit together. With
/// `dam-transaction-access = "global"` (DEFI0104) they are one, and a lock of the whole file is 01600 (PCBL0042). A
/// file which the client has locked as a whole gives 01602 at OPEN.
#[test]
fn dam_locks_of_branches_prog0146_pcbl0042_pcbl0043_pcbl0048_defi0104() {
    let p = Place::new("dam-branches").with_files();
    let services = programs(&[("G", "S", "SV")]).replace(TRANSACTIONS, "");
    let service_program = service(
        "SV",
        &[
            dam("OPEN", "BN", &[], " OPEN"),
            look(5, 0, " READ 5"),
            dam_as("READ", "RE", &[(0, 0)], None, 0, " READ 0"),
            fill('s'),
            dam("WRIT", "", &[(0, 0)], " WRIT 0"),
            dam("WRIT", "", &[(1, 0)], " WRIT 1"),
            OK.into(),
        ]
        .concat(),
    );
    let main = |kinds: &str| {
        [
            rpc1("OPEN", "OPEN"),
            trn("BEGIN", "BEGIN"),
            dam("OPEN", kinds, &[], "DAM OPEN"),
            fill('c'),
            dam("WRIT", "", &[(0, 0)], "WRIT 0"),
            call("G", "S", 0, 10, "CALL"),
            dam("WRIT", "", &[(1, 0)], "WRIT 1"),
            trn("U-COMMIT", "U-COMMIT"),
        ]
        .concat()
    };
    let start = "OPEN 00000\nBEGIN 00000\nDAM OPEN 00000\nWRIT 0 00000\n";
    let answer = "CALL 00000\n  0002 [OK        ]\n";
    let (code, out, messages) = p.run_programs(&[], &(files() + &services), &main("BN"), &[service_program.clone()]);
    let expected = format!("{start} OPEN 00000\n READ 5 00000\n  55\n READ 0 01602\n WRIT 0 01602\n WRIT 1 00000\n{answer}WRIT 1 01602\nU-COMMIT 00000\n");
    assert_eq!((code, out), (0, expected), "{messages}");
    assert_eq!(p.blocks("ACCOUNT.dam"), "cs23456789");
    let p = Place::new("dam-global").with_files();
    let global = files_with("atomic-update = true\ndam-transaction-access = \"global\"\n") + &services;
    let (code, out, messages) = p.run_programs(&[], &global, &main("BN"), &[service_program.clone()]);
    let expected = format!("{start} OPEN 00000\n READ 5 00000\n  55\n READ 0 00000\n WRIT 0 00000\n WRIT 1 00000\n{answer}WRIT 1 00000\nU-COMMIT 00000\n");
    assert_eq!((code, out), (0, expected), "{messages}");
    assert_eq!(p.blocks("ACCOUNT.dam"), "sc23456789");
    let whole = [rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN"), dam("OPEN", "F", &[], "WHOLE")].concat();
    let (code, out, messages) = p.run(&global.replace(&services, ""), &whole);
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\nBEGIN 00000\nWHOLE 01600\n"), "{messages}");
    // The whole file.
    let p = Place::new("dam-whole").with_files();
    let service_program = service("SV", &[dam("OPEN", "F", &[], " WHOLE"), dam("OPEN", "BN", &[], " OPEN"), dam("WRIT", "", &[(7, 0)], " WRIT 7"), OK.into()].concat());
    let (code, out, messages) = p.run_programs(&[], &(files() + &services), &main("F"), &[service_program]);
    let expected = format!("{start} WHOLE 01602\n OPEN 00000\n WRIT 7 01602\n{answer}WRIT 1 00000\nU-COMMIT 00000\n");
    assert_eq!((code, out), (0, expected), "{messages}");
    assert_eq!(p.blocks("ACCOUNT.dam"), "cc23456789");
}

/// A service whose branch used a DAM file keeps its process until the transaction ends (PROG0062 of 3000-3-D51-A0), so that a second
/// CALL in it is refused, unless its client is linked with the resource manager too: it used one itself, or `all-linked` says so
/// (2.3.5 (3), PROG0063). Outside a transaction nothing keeps it. A lock which is waited for is refused (PCBL0043, PCBL0134).
#[test]
fn files_keep_the_process_of_a_service_group_prog0062_prog0063_pcbl0043_pcbl0134() {
    let p = Place::new("dam-process").with_files();
    let services = programs(&[("G", "S", "SV")]).replace(TRANSACTIONS, "");
    let service_program = service("SV", &[dam("OPEN", "BN", &[], " OPEN"), look(5, 0, " READ 5"), OK.into()].concat());
    let twice = [rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN"), call("G", "S", 0, 10, "CALL"), call("G", "S", 0, 10, "CALL")].concat();
    let once = "OPEN 00000\nBEGIN 00000\n OPEN 00000\n READ 5 00000\n  55\nCALL 00000\n  0002 [OK        ]\n";
    let (code, out, messages) = p.run_programs(&[], &(files() + &services), &twice, &[service_program.clone()]);
    assert!(code != 0 && out == once && messages.contains("it used DAM files or TAM tables as part of a transaction, which keeps it until that ends, unless the client is linked"), "{code} {out}\n{messages}");
    let again = " OPEN 01608\n READ 5 00000\n  55\nCALL 00000\n  0002 [OK        ]\n";
    let linked = files_with("atomic-update = true\nall-linked = true\n") + &services;
    let (code, out, messages) = p.run_programs(&[], &linked, &twice, &[service_program.clone()]);
    assert_eq!((code, out), (0, format!("{once}{again}")), "{messages}");
    let used = twice.replacen("    MOVE 'G' TO RPC-GROUP\n", &format!("{}{}    MOVE 'G' TO RPC-GROUP\n", dam("OPEN", "BN", &[], "DAM OPEN"), look(6, 0, "READ 6")), 1);
    let (code, out, messages) = p.run_programs(&[], &(files() + &services), &used, &[service_program]);
    assert_eq!((code, out), (0, format!("{once}{again}").replacen(" OPEN 00000\n READ 5", "DAM OPEN 00000\nREAD 6 00000\n  66\n OPEN 00000\n READ 5", 1)), "{messages}");
    // Waiting.
    let waits = |statements: String| service("SV", &[statements, OK.into()].concat());
    let writes = [rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN"), dam("OPEN", "BN", &[], "DAM OPEN"), dam("WRIT", "", &[(0, 0)], "WRIT"), get("FCHU", "", "K001", "TAM"), call("G", "S", 32, 10, "CALL")].concat();
    for (statements, page) in [
        ([trn("BEGIN", " BEGIN"), dam("OPEN", "BN", &[], " OPEN"), dam("READ", "REW", &[(0, 0)], " READ")].concat(), "'READ' (PCBL0043)"),
        ([trn("BEGIN", " BEGIN"), dam("OPEN", "BW", &[], " OPEN"), dam("READ", "M", &[(0, 0)], " READ")].concat(), "'READ' (PCBL0043)"),
        ([trn("BEGIN", " BEGIN"), dam("OPEN", "BN", &[], " OPEN"), dam("WRIT", "W", &[(0, 0)], " WRIT")].concat(), "'WRIT' (PCBL0048)"),
        ([trn("BEGIN", " BEGIN"), get("FCHR", "", "K001", " TAM")].concat(), "'FCHR' (PCBL0134)"),
    ] {
        let (code, out, messages) = p.run_programs(&[], &(files() + &services), &writes, &[waits(statements)]);
        assert!(code != 0 && !out.contains("CALL"), "{code} {out}\n{messages}");
        assert!(messages.contains(&format!("with the request code {page} waits for what a transaction or a UAP which goes on only later in the run has locked")), "{page}\n{messages}");
    }
    assert_eq!(p.blocks("ACCOUNT.dam"), "0123456789");
}

/// The records of a TAM table (PCBL0134, PCBL0137, PCBL0133): the searches of table 2-3 in a tree, where 'キー値＜＝' finds the given
/// key or the next greater one; update, add, and delete with the record given back; 01731, 01735, 01706 and 01763. In a table
/// with locks of records (`reclck`) the place of a deleted record is free only after the commit, but for the same key (4.2.7 (3)(b)
/// of 3000-3-D51-A0, PROG0156). A commit writes the file, a rollback does not.
#[test]
fn tam_tables_pcbl0133_pcbl0134_pcbl0137_prog0156() {
    let p = Place::new("tam").with_files();
    let procedure = [
        rpc1("OPEN", "OPEN"),
        named("TAM-NAME", "TREE"),
        get("FCHR", "", "K003", "OUTSIDE"),
        trn("BEGIN", "BEGIN"),
        get("FCHR", "", "K003", "="),
        get("FCHR", "", "K002", "="),
        get("FGER", "", "K002", "GE"),
        get("FGER", "", "K003", "GE"),
        get("FGTR", "", "K003", "GT"),
        get("FLER", "", "K002", "LE"),
        get("FLTR", "", "K003", "LT"),
        get("FLTR", "", "K001", "LT"),
        get("FTPR", "", "K001", "FIRST"),
        get("FNXR", "", "K001", "NEXT"),
        put("MFY", "K003XXXXXX", "UPDATE"),
        put("MFY", "K002XXXXXX", "UPDATE"),
        "    MOVE 'K004XXXXXX' TO TAM-REC\n".into(),
        tam("MFY", "", "K003", "OTHER KEY"),
        put("STR", "K003YYYYYY", "ADD"),
        put("STR", "K004DDDDDD", "ADD"),
        put("MFYS", "K006FFFFFF", "UPDATE OR ADD"),
        put("MFYS", "K004dddddd", "UPDATE OR ADD"),
        put("STR", "K007GGGGGG", "ADD"),
        get("ERSR", "", "K001", "DELETE"),
        get("ERS", "", "K001", "DELETE"),
        get("FGER", "", "K000", "GE"),
        put("STR", "K007GGGGGG", "ADD"),
        put("STR", "K001NNNNNN", "ADD"),
        trn("C-COMMIT", "C-COMMIT"),
        get("ERS", "", "K001", "DELETE"),
        trn("C-ROLL", "C-ROLL"),
        get("FCHU", "", "K001", "="),
        get("ERS", "", "K001", "DELETE"),
        trn("U-COMMIT", "U-COMMIT"),
    ]
    .concat();
    let (code, out, messages) = p.run(&files(), &procedure);
    let none = "[          ]";
    let expected = format!(
        "OPEN 00000\nOUTSIDE 01721 {none}\nBEGIN 00000\n= 00000 [K003CCCCCC]\n= 01731 {none}\nGE 00000 [K003CCCCCC]\nGE 00000 [K003CCCCCC]\nGT 00000 [K005EEEEEE]\nLE 00000 [K001AAAAAA]\nLT 00000 [K001AAAAAA]\nLT 01731 {none}\n\
         FIRST 01729 {none}\nNEXT 01729 {none}\nUPDATE 00000 [K003XXXXXX]\nUPDATE 01731 [K002XXXXXX]\nOTHER KEY 01706 [K004XXXXXX]\nADD 01735 [K003YYYYYY]\nADD 00000 [K004DDDDDD]\nUPDATE OR ADD 00000 [K006FFFFFF]\n\
         UPDATE OR ADD 00000 [K004dddddd]\nADD 01763 [K007GGGGGG]\nDELETE 00000 [K001AAAAAA]\nDELETE 01731 {none}\nGE 00000 [K003XXXXXX]\nADD 01763 [K007GGGGGG]\nADD 00000 [K001NNNNNN]\nC-COMMIT 00000\n\
         DELETE 00000 {none}\nC-ROLL 00000\n= 00000 [K001NNNNNN]\nDELETE 00000 {none}\nU-COMMIT 00000\n"
    );
    assert_eq!((code, out), (0, expected), "{messages}");
    assert_eq!(p.read("TREE.tam"), "K003XXXXXXK005EEEEEEK004ddddddK006FFFFFF");
}

/// The other status codes of CBLDCTAM (PCBL0133, PCBL0134, PCBL0137): 01701 and 01710 for the table, 01708 for the request code and
/// the items F and I (I only with `tam-cbl-level = 2`, DEFI0108), 01705 and 01707 for the length, 01729 for the index, 01730 for
/// the access of the table (DEFI0109), 01721 without the transaction attribute. The programs get a record of a table with
/// `key-in-data = false` without its key, which is not compared then (OPER0586). A table whose records have more than
/// 32767 bytes takes the request codes V, W, Y and Z with the length J. The first record of one with one record is that.
#[test]
fn status_codes_of_tam_pcbl0133_pcbl0134_pcbl0137_defi0108_defi0109_oper0586() {
    let p = Place::new("tam-codes").with_files();
    let long = |code: &str, label: &str| format!("    MOVE '{code}' TO TAM-CODE\n    MOVE 'K001' TO TAM-KEY\n    CALL 'CBLDCTAM' USING TAM-AREA TAM-REQ TAM-KEY\n        JNL-DATA\n    DISPLAY '{label} ' TAM-STATUS ' ' JNL-DATA(1:5)\n");
    let procedure = [
        rpc1("OPEN", "OPEN"),
        trn("BEGIN", "BEGIN"),
        named("TAM-NAME", "9X"),
        get("FCHR", "", "K001", "NAME"),
        named("TAM-NAME", "NONE"),
        get("FCHR", "", "K001", "NOT DEFINED"),
        named("TAM-NAME", "HASHED"),
        get("XXXX", "", "K001", "CODE"),
        get("FCHR", "X", "K001", "F X"),
        get("FGER", "", "K001", "GE"),
        "    MOVE 9 TO TAM-D\n".into(),
        get("FCHR", "", "K001", "SHORT"),
        put("MFY", "K001XXXXXX", "SHORT"),
        "    MOVE 11 TO TAM-D\n".into(),
        get("FCHR", "", "K001", "LONG"),
        named("TAM-NAME", "FIXED"),
        get("FCHR", "D", "K001", "READ"),
        get("FCHU", "", "K001", "READ FOR UPDATE"),
        put("MFY", "K001XXXXXX", "UPDATE"),
        named("TAM-NAME", "NOKEY"),
        get("ERS", "", "K001", "DELETE"),
        put("STR", "K009XXXXXX", "ADD"),
        "    MOVE 6 TO TAM-D\n".into(),
        get("FCHR", "", "K001", "READ"),
        "    MOVE 'ZZZZZZ' TO TAM-REC\n".into(),
        tam("MFY", "", "K001", "UPDATE"),
        named("TAM-NAME", "LONG"),
        "    MOVE 32767 TO TAM-J\n    MOVE SPACES TO TAM-ITEMS JNL-DATA\n".into(),
        long("VCHR", "SHORT"),
        "    MOVE 32768 TO TAM-J\n".into(),
        long("VCHR", "READ"),
        "    MOVE 'K001M' TO JNL-DATA(1:5)\n".into(),
        long("WFY", "UPDATE"),
        long("YTR", "ADD"),
        "    MOVE SPACES TO JNL-DATA(1:5)\n".into(),
        long("ZRSR", "DELETE"),
        long("WFYS", "OTHER KEY"),
        long("ZRS", "DELETE"),
        named("TAM-NAME", "ONE"),
        "    MOVE 10 TO TAM-D\n".into(),
        get("FTPR", "", "", "FIRST"),
        get("FNXR", "", "K001", "NEXT"),
        trn("U-ROLL", "U-ROLL"),
    ]
    .concat();
    let (code, out, messages) = p.run(&files(), &procedure);
    let none = "[          ]";
    let expected = format!(
        "OPEN 00000\nBEGIN 00000\nNAME 01701 {none}\nNOT DEFINED 01710 {none}\nCODE 01708 {none}\nF X 01708 {none}\nGE 01729 {none}\nSHORT 01705 {none}\nSHORT 01707 [K001XXXXXX]\nLONG 00000 [K001AAAAAA]\n\
         READ 00000 [K001AAAAAA]\nREAD FOR UPDATE 01730 {none}\nUPDATE 01730 [K001XXXXXX]\nDELETE 01730 {none}\nADD 01730 [K009XXXXXX]\nREAD 00000 [AAAAAA    ]\nUPDATE 00000 [ZZZZZZ    ]\n\
         SHORT 01705      \nREAD 00000 K001L\nUPDATE 00000 K001M\nADD 01735 K001M\nDELETE 00000 K001M\nOTHER KEY 00000 K001M\nDELETE 00000 K001M\nFIRST 00000 [K001AAAAAA]\nNEXT 01731 {none}\nU-ROLL 00000\n"
    );
    assert_eq!((code, out), (0, expected), "{messages}");
    let level = |atomic: bool, level: i32| files_with(&format!("atomic-update = {atomic}\ntam-cbl-level = {level}\n"));
    let start = [rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN")].concat();
    let read = |items: &str| get("FCHR", items, "K001", "READ");
    let (code, out, messages) = p.run(&level(true, 2), &[start, read(""), read("   X"), read("   N"), read("   W")].concat());
    let found = "READ 00000 [K001AAAAAA]\n";
    assert_eq!((code, out), (0, format!("OPEN 00000\nBEGIN 00000\nREAD 01708 {none}\nREAD 01708 {none}\n{found}{found}")), "{messages}");
    let (code, out, messages) = p.run(&level(false, 0), &[rpc1("OPEN", "OPEN"), read("")].concat());
    assert_eq!((code, out), (0, format!("OPEN 00000\nREAD 01721 {none}\n")), "{messages}");
}

/// Locks of a TAM table (tables 4-8 to 4-10 of 3000-3-D51-A0, PROG0154 to PROG0156), which a service outside the transaction of its
/// client finds: 01736 with `tam-cbl-level = 1`, and with 2 where data name I is 'N' (DEFI0108). Reading with F = 'N' gives the
/// committed record; F = 'D' keeps no lock after the call. Adding and deleting lock the whole table, but for `reclck`.
#[test]
fn tam_locks_prog0154_prog0155_prog0156_defi0108_pcbl0134() {
    let p = Place::new("tam-locks").with_files();
    let services = programs(&[("G", "S", "SV")]).replace(TRANSACTIONS, "");
    let main = [
        rpc1("OPEN", "OPEN"),
        trn("BEGIN", "BEGIN"),
        put("MFY", "K001XXXXXX", "UPDATE"),
        get("FCHR", "D  N", "K003", "READ D"),
        get("FCHR", "   N", "K005", "READ"),
        named("TAM-NAME", "TREE"),
        put("STR", "K009XXXXXX", "ADD"),
        call("G", "S", 32, 10, "CALL"),
        trn("U-ROLL", "U-ROLL"),
    ]
    .concat()
    .replace("    MOVE SPACES TO TAM-ITEMS\n", "    MOVE '   N' TO TAM-ITEMS\n");
    let service_program = service(
        "SV",
        &[
            trn("BEGIN", " BEGIN"),
            get("FCHR", "   N", "K001", " CHANGED"),
            get("FCHR", "N  N", "K001", " CHANGED N"),
            get("FCHU", "   N", "K003", " READ D"),
            get("FCHR", "   N", "K005", " READ"),
            get("FCHU", "   N", "K005", " READ FOR UPDATE"),
            get("ERS", "   N", "K003", " DELETE"),
            named("TAM-NAME", "TREE"),
            get("FCHR", "   N", "K009", " ADDED"),
            get("FCHR", "N  N", "K009", " ADDED N"),
            get("ERS", "   N", "K001", " DELETE"),
            trn("U-ROLL", " U-ROLL"),
            OK.into(),
        ]
        .concat(),
    );
    let none = "[          ]";
    let expected = format!(
        "OPEN 00000\nBEGIN 00000\nUPDATE 00000 [K001XXXXXX]\nREAD D 00000 [K003CCCCCC]\nREAD 00000 [K005EEEEEE]\nADD 00000 [K009XXXXXX]\n BEGIN 00000\n CHANGED 01736 {none}\n CHANGED N 00000 [K001AAAAAA]\n READ D 00000 [K003CCCCCC]\n\
         \x20READ 00000 [K005EEEEEE]\n READ FOR UPDATE 01736 {none}\n DELETE 01736 {none}\n ADDED 01736 {none}\n ADDED N 01731 {none}\n DELETE 00000 {none}\n U-ROLL 00000\nCALL 00000\n  0002 [OK        ]\nU-ROLL 00000\n"
    );
    for level in [1, 2] {
        let (code, out, messages) = p.run_programs(&[], &(files_with(&format!("atomic-update = true\ntam-cbl-level = {level}\n")) + &services), &main, &[service_program.clone()]);
        assert_eq!((code, out.as_str()), (0, expected.as_str()), "{level}: {messages}");
    }
    // The other way: a client which added a record has locked the whole table.
    let main = [rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN"), get("ERS", "", "K001", "DELETE"), call("G", "S", 32, 10, "CALL"), trn("U-COMMIT", "U-COMMIT")].concat();
    let service_program = service("SV", &[trn("BEGIN", " BEGIN"), get("FCHR", "", "K003", " READ"), get("FCHR", "N", "K001", " READ N"), trn("U-ROLL", " U-ROLL"), OK.into()].concat());
    let (code, out, messages) = p.run_programs(&[], &(files_with("atomic-update = true\ntam-cbl-level = 1\n") + &services), &main, &[service_program]);
    let expected = format!("OPEN 00000\nBEGIN 00000\nDELETE 00000 {none}\n BEGIN 00000\n READ 01736 {none}\n READ N 00000 [K001AAAAAA]\n U-ROLL 00000\nCALL 00000\n  0002 [OK        ]\nU-COMMIT 00000\n");
    assert_eq!((code, out), (0, expected), "{messages}");
    assert_eq!(p.read("HASHED.tam"), "K003CCCCCCK005EEEEEE");
}

/// All branches of a transaction see the TAM records which one of them changed (PROG0155 of 3000-3-D51-A0), and a commit which can only roll
/// back (00902, PCBL0144) writes none. A transaction which is open at the end of the run is committed (2.3.2 (4), PROG0060), and
/// not written when the run fails.
#[test]
fn ends_of_transactions_with_files_prog0060_prog0155_pcbl0144_pcbl0145() {
    let services = programs(&[("G", "S", "SV")]).replace(TRANSACTIONS, "");
    let start = [rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN"), dam("OPEN", "BN", &[], "DAM OPEN"), fill('x'), dam("WRIT", "", &[(0, 0)], "WRIT"), put("MFY", "K001XXXXXX", "UPDATE")].concat();
    let begun = "OPEN 00000\nBEGIN 00000\nDAM OPEN 00000\nWRIT 00000\nUPDATE 00000 [K001XXXXXX]\n";
    let is_written = |p: &Place, written: bool| {
        assert_eq!(p.blocks("ACCOUNT.dam"), if written { "x123456789" } else { "0123456789" });
        assert_eq!(p.read("HASHED.tam").starts_with("K001XXXXXX"), written);
    };
    let p = Place::new("ends-stop").with_files();
    let (code, out, messages) = p.run(&files(), &start);
    assert_eq!((code, out.as_str()), (0, begun), "{messages}");
    is_written(&p, true);
    let p = Place::new("ends-fail").with_files();
    let (code, out, messages) = p.run(&files(), &(start.clone() + &rpc1("POLLANYR", "POLLANYR")));
    assert!(code != 0 && out == begun, "{code} {out}\n{messages}");
    is_written(&p, false);

    // The service sees the record; its U-ROLL leaves the transaction only to roll back.
    let service_program = |rolls: bool| service("SV", &[get("FCHR", "", "K001", " READ"), if rolls { trn("U-ROLL", " U-ROLL") } else { String::new() }, OK.into()].concat());
    let calls = [start, call("G", "S", 0, 10, "CALL"), trn("U-COMMIT", "U-COMMIT")].concat();
    let answer = "CALL 00000\n  0002 [OK        ]\n";
    let p = Place::new("ends-sees").with_files();
    let (code, out, messages) = p.run_programs(&[], &(files() + &services), &calls, &[service_program(false)]);
    assert_eq!((code, out), (0, format!("{begun} READ 00000 [K001XXXXXX]\n{answer}U-COMMIT 00000\n")), "{messages}");
    is_written(&p, true);
    let p = Place::new("ends-rolls").with_files();
    let (code, out, messages) = p.run_programs(&[], &(files() + &services), &calls, &[service_program(true)]);
    assert_eq!((code, out), (0, format!("{begun} READ 00000 [K001XXXXXX]\n U-ROLL 00000\n{answer}U-COMMIT 00902\n")), "{messages}");
    is_written(&p, false);
}

/// In a run with EXEC SQL the database would have to be committed with the transaction (PCBL0140), so that the first change of a
/// recoverable DAM file or a TAM table is refused at its call; what EXEC SQL did before it stays. Reading, a cancel and
/// a DAM file which is not recoverable go on, and a transaction without a change ends with the run.
#[test]
fn changes_of_files_with_exec_sql_are_refused_pcbl0044_pcbl0048_pcbl0133_pcbl0137_pcbl0140() {
    let p = Place::new("files-sql").with_files();
    let description = files().replacen("format = 1\n", "format = 1\nother-sql = { sqlcode = 0 }\n", 1);
    let start = [
        rpc1("OPEN", "OPEN"),
        trn("BEGIN", "BEGIN"),
        "    EXEC SQL INSERT INTO T VALUES (1) END-EXEC\n    EXEC SQL COMMIT END-EXEC\n    DISPLAY 'COMMITTED'\n".into(),
        dam("OPEN", "BN", &[], "DAM OPEN"),
        dam("READ", "M", &[(1, 0)], "READ FOR UPDATE"),
        get("FCHU", "", "K001", "TAM READ"),
        fill('x'),
    ]
    .concat();
    let begun = "OPEN 00000\nBEGIN 00000\nCOMMITTED\nDAM OPEN 00000\nREAD FOR UPDATE 00000\nTAM READ 00000 [K001AAAAAA]\n";
    for (last, program, code_of_call, page) in [
        (dam("WRIT", "", &[(0, 0)], "WRIT"), "CBLDCDAM", "WRIT", "PCBL0048"),
        (dam("REWT", "U", &[(1, 0)], "REWT"), "CBLDCDAM", "REWT", "PCBL0044"),
        (put("MFY", "K001XXXXXX", "UPDATE"), "CBLDCTAM", "MFY", "PCBL0137"),
        (named("TAM-NAME", "ONE") + &put("STR", "K002XXXXXX", "ADD"), "CBLDCTAM", "STR", "PCBL0137"),
        (get("ERS", "", "K001", "DELETE"), "CBLDCTAM", "ERS", "PCBL0133"),
    ] {
        let (code, out, messages) = p.run(&description, &format!("{start}{last}    DISPLAY 'AFTER'\n"));
        let text = format!("not supported: CALL '{program}' with the request code '{code_of_call}' ({page}) changes a recoverable DAM file or a TAM table in a run with EXEC SQL");
        assert!(code != 0 && out == begun && messages.contains(&text) && messages.contains("but what the run did before it stays, also what EXEC SQL committed"), "{code} {out}\n{messages}");
    }
    let unchanged = |p: &Place, work: &str| {
        assert_eq!((p.blocks("ACCOUNT.dam").as_str(), p.blocks("WORK.dam").as_str()), ("0123456789", work));
        assert_eq!((p.read("HASHED.tam").as_str(), p.read("ONE.tam").as_str()), ("K001AAAAAAK003CCCCCCK005EEEEEE", "K001AAAAAA"));
    };
    unchanged(&p, "abcd");
    let procedure = [start, dam("REWT", "C", &[(1, 0)], "CANCEL"), named("DAM-NAME", "WORK"), dam("STRT", "", &[], "STRT"), dam("OPEN", "BN", &[], "DAM OPEN"), dam("WRIT", "", &[(0, 0)], "WRIT")].concat();
    let (code, out, messages) = p.run(&description, &procedure);
    assert_eq!((code, out), (0, format!("{begun}CANCEL 00000\nSTRT 00000\nDAM OPEN 00000\nWRIT 00000\n")), "{messages}");
    unchanged(&p, "xbcd");
}

/// A commit writes all files of the transaction or none (PCBL0140, PCBL0144): with a TAM table which cannot be written, whether a record
/// of it is updated or deleted, the DAM file stays as it was too, and no file is left beside them.
#[test]
fn a_commit_changes_all_files_or_none_pcbl0144_prog0143_prog0155() {
    for (name, change) in [("update", put("MFY", "K001XXXXXX", "TAM")), ("delete", get("ERS", "", "K001", "TAM"))] {
        let p = Place::new(&format!("commit-{name}")).with_files();
        let table = p.0.join("HASHED.tam");
        let mut permissions = std::fs::metadata(&table).unwrap().permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&table, permissions).unwrap();
        if std::fs::OpenOptions::new().write(true).open(&table).is_ok() {
            eprintln!("Skipped: this user can write a file which is read-only");
            return;
        }
        let files_there = || std::fs::read_dir(&p.0).unwrap().count();
        let begun = [rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN"), dam("OPEN", "BN", &[], "DAM OPEN"), fill('x'), dam("WRIT", "", &[(0, 0)], "WRIT"), change].concat();
        p.write("in.toml", "");
        p.write("main.cbl", "");
        let before = files_there();
        let (code, out, messages) = p.run(&files(), &(begun + &trn("U-COMMIT", "U-COMMIT")));
        assert!(code != 0 && out.starts_with("OPEN 00000\nBEGIN 00000\nDAM OPEN 00000\nWRIT 00000\nTAM 00000 [") && !out.contains("U-COMMIT"), "{name}: {code} {out}\n{messages}");
        assert!(messages.contains("cannot write ") && messages.contains("HASHED.tam: ") && messages.contains("; the transaction was not committed, and no file has a change of it"), "{name}: {messages}");
        assert_eq!((p.blocks("ACCOUNT.dam").as_str(), p.read("HASHED.tam").as_str(), files_there()), ("0123456789", "K001AAAAAAK003CCCCCCK005EEEEEE", before), "{name}");
    }
}

// -- two runs on the same DAM files and TAM tables -----------------------------

/// A run which waits in its ACCEPT, as long as this is there.
struct Waiting(std::process::Child, std::io::BufReader<std::process::ChildStdout>);

impl Waiting {
    /// Until it displays WAITS. Gives what it displayed before that.
    fn waits(&mut self) -> String {
        use std::io::BufRead;
        let mut all = String::new();
        loop {
            let mut line = String::new();
            if self.1.read_line(&mut line).unwrap() == 0 {
                let mut errors = String::new();
                std::io::Read::read_to_string(self.0.stderr.as_mut().unwrap(), &mut errors).unwrap();
                panic!("it ended before its ACCEPT: {all}\n{errors}");
            }
            if line.trim_end() == "WAITS" {
                return all;
            }
            all += &line.replace("\r\n", "\n");
        }
    }

    fn go_on(&mut self) {
        use std::io::Write;
        self.0.stdin.as_mut().unwrap().write_all(b"go\n").unwrap();
    }

    /// Lets it go on to its end: the exit status, what it displays then, and its messages.
    fn end(mut self) -> (i32, String, String) {
        use std::io::Read;
        self.go_on();
        let (mut out, mut errors) = (String::new(), String::new());
        self.1.read_to_string(&mut out).unwrap();
        self.0.stderr.take().unwrap().read_to_string(&mut errors).unwrap();
        (self.0.wait().unwrap().code().unwrap_or(-1), out.replace("\r\n", "\n"), of_the_run(&errors))
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The messages but the one of every run here, that rules are only assumed.
fn of_the_run(messages: &str) -> String {
    messages.lines().filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed")).filter(|l| !l.is_empty()).map(|l| format!("{l}\n")).collect()
}

const WAIT: &str = "    DISPLAY 'WAITS'\n    ACCEPT WS-NAME\n";

impl Place {
    /// Starts a run of `procedure`, up to its first [`WAIT`], with what it displayed.
    fn waiting(&self, procedure: &str) -> (Waiting, String) {
        self.waiting_with(&files().replacen("format = 1\n", "format = 1\naccept = \"standard-input\"\n", 1), procedure, &[])
    }

    /// The same with this description, which takes ACCEPT from the standard input, and other programs.
    fn waiting_with(&self, description: &str, procedure: &str, others: &[String]) -> (Waiting, String) {
        self.write("first.toml", description);
        self.write("first.cbl", &program(procedure));
        let names: Vec<String> = (0..others.len()).map(|i| format!("f{i}.cbl")).collect();
        others.iter().zip(&names).for_each(|(text, name)| self.write(name, text));
        let arguments: Vec<&str> = RUN[..5].iter().copied().chain(["first.toml", "first.cbl"]).chain(names.iter().map(String::as_str)).collect();
        let mut child = self.command(&arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let out = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut run = Waiting(child, out);
        let shown = run.waits();
        (run, shown)
    }

    /// The files beside the data which keep other runs from it.
    fn locks(&self) -> Vec<String> {
        let names = std::fs::read_dir(&self.0).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap());
        names.filter(|n| n.contains(".cobaltite-")).collect()
    }
}

fn begun() -> String {
    rpc1("OPEN", "OPEN") + &trn("BEGIN", "BEGIN")
}

const BEGUN: &str = "OPEN 00000\nBEGIN 00000\n";

/// What the second run says at the call `code` of `name`, and that it did nothing of it.
fn refused_beside(p: &Place, before: &str, shown: &str, call: &str, what: &str, case: &str) {
    let (code, out, messages) = p.run(&files(), &(begun() + before + call));
    let is_told = messages.contains(what) && messages.contains(", which another run has: separate runs can have it together only as long as all of them read it") && messages.contains("nothing of the call was executed");
    assert!(code != 0 && out == format!("{BEGUN}{shown}") && is_told, "{case}: {code} {out}\n{messages}");
}

/// Two runs which only read have a DAM file and a TAM table together. An update of one of them beside the other one is refused at its call, and
/// a use of another file is not. PCBL0043 (READ), PCBL0048 (WRIT), PCBL0042 (OPEN 'F'), PCBL0134, PCBL0137 and PCBL0133 of the calls; two systems with
/// one file are in no page.
#[test]
fn a_run_beside_one_which_reads_dam_and_tam_files_pcbl0042_pcbl0043_pcbl0048_pcbl0133_pcbl0134_pcbl0137() {
    let p = Place::new("runs-read").with_files();
    let open = dam("OPEN", "BN", &[], "DAM OPEN");
    let reads = [open.clone(), look(1, 0, "READ"), get("FCHR", "", "K001", "TAM")].concat();
    let read = "DAM OPEN 00000\nREAD 00000\n  11\nTAM 00000 [K001AAAAAA]\n";
    let (first, shown) = p.waiting(&(begun() + &reads + WAIT));
    assert_eq!(shown, format!("{BEGUN}{read}"));
    let (code, out, messages) = p.run(&files(), &(begun() + &reads));
    assert_eq!((code, out, of_the_run(&messages)), (0, format!("{BEGUN}{read}"), String::new()));

    let opened = "DAM OPEN 00000\n";
    for (before, shown, call, what) in [
        (open.as_str(), opened, dam("READ", "M", &[(2, 0)], "READ"), "CALL 'CBLDCDAM' with the request code 'READ' (PCBL0043) uses the DAM file ACCOUNT ("),
        (&open, opened, dam("WRIT", "", &[(2, 0)], "WRIT"), "'WRIT' (PCBL0048) uses the DAM file ACCOUNT ("),
        ("", "", dam("OPEN", "F", &[], "OPEN"), "'OPEN' (PCBL0042) uses the DAM file ACCOUNT ("),
        ("", "", get("FCHU", "", "K001", "TAM"), "CALL 'CBLDCTAM' with the request code 'FCHU' (PCBL0134) uses the TAM table HASHED ("),
        ("", "", put("MFY", "K003XXXXXX", "TAM"), "'MFY' (PCBL0137) uses the TAM table HASHED ("),
        ("", "", get("ERS", "", "K003", "TAM"), "'ERS' (PCBL0133) uses the TAM table HASHED ("),
        ("", "", put("STR", "K009ZZZZZZ", "TAM"), "'STR' (PCBL0137) uses the TAM table HASHED ("),
    ] {
        refused_beside(&p, before, shown, &call, what, &call);
    }

    let others = [named("TAM-NAME", "ONE"), put("STR", "K009ZZZZZZ", "ADD"), named("DAM-NAME", "WORK"), dam("STRT", "", &[], "STRT"), dam("OPEN", "BN", &[], "OPEN"), fill('x'), dam("WRIT", "", &[(0, 0)], "WRIT")];
    let (code, out, messages) = p.run(&files(), &(begun() + &others.concat()));
    assert_eq!((code, out), (0, format!("{BEGUN}ADD 00000 [K009ZZZZZZ]\nSTRT 00000\nOPEN 00000\nWRIT 00000\n")), "{messages}");
    assert_eq!((p.read("ONE.tam").as_str(), p.blocks("WORK.dam").as_str()), ("K001AAAAAAK009ZZZZZZ", "xbcd"));

    assert_eq!(first.end(), (0, String::new(), String::new()));
    assert_eq!((p.blocks("ACCOUNT.dam").as_str(), p.read("HASHED.tam").as_str()), ("0123456789", "K001AAAAAAK003CCCCCCK005EEEEEE"));
    assert_eq!(p.locks(), [""; 0]);
}

/// A lock for updates keeps other runs from a file as a change does, though nothing is changed: READ 'M' (PCBL0043), OPEN 'F' (PCBL0042) and FCHU (PCBL0134).
#[test]
fn a_run_beside_one_which_locks_for_updates_pcbl0042_pcbl0043_pcbl0134() {
    let open = dam("OPEN", "BN", &[], "DAM OPEN");
    let read_block = open.clone() + &look(5, 0, "READ");
    for (name, locks, call, shown, what) in [
        ("read", open.clone() + &dam("READ", "M", &[(1, 0)], "READ"), read_block.clone(), "DAM OPEN 00000\n", "the DAM file ACCOUNT ("),
        ("open", dam("OPEN", "F", &[], "OPEN"), read_block, "DAM OPEN 00000\n", "the DAM file ACCOUNT ("),
        ("fchu", get("FCHU", "", "K001", "TAM"), get("FCHR", "", "K003", "TAM"), "", "the TAM table HASHED ("),
    ] {
        let p = Place::new(&format!("runs-lock-{name}")).with_files();
        let (first, _) = p.waiting(&(begun() + &locks + WAIT));
        refused_beside(&p, "", shown, &call, what, name);
        assert_eq!(first.end().0, 0, "{name}");
        let (code, _, messages) = p.run(&files(), &(begun() + &call));
        assert_eq!(code, 0, "{name}: {messages}");
    }
}

/// A DAM file which got another length after the run started has the blocks which are in it at its first use: 01606 for one behind its end (PCBL0043,
/// PCBL0044, PCBL0048), which is not made, and 00000 for one which was added. STAT tells their number (PCBL0046) without a lock.
#[test]
fn blocks_are_counted_again_at_the_first_use_pcbl0043_pcbl0046_pcbl0048() {
    let blocks = |all: &str| all.chars().map(|c| c.to_string().repeat(504)).collect::<String>();
    let open = dam("OPEN", "BN", &[], "DAM OPEN");
    let state = "    MOVE 'STAT' TO DAM-CODE\n    MOVE SPACES TO DAM-KINDS DAM-STATE DAM-PHYS\n    MOVE 0 TO DAM-D\n    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ DAM-PHYS\n    MOVE DAM-H TO SHOW-LEN\n    DISPLAY 'STAT ' DAM-STATUS ' ' SHOW-LEN\n";
    let write = |k: u32| fill('x') + &dam("WRIT", "", &[(k, 0)], "WRIT");
    let work = named("DAM-NAME", "WORK") + &dam("STRT", "", &[], "STRT") + &open;
    let opened = "DAM OPEN 00000\n";
    let started = "STRT 00000\nDAM OPEN 00000\n";
    for (name, file, now, calls, shown, after) in [
        ("write", "ACCOUNT.dam", "0123", open.clone() + &write(9) + &write(3), format!("{opened}WRIT 01606\nWRIT 00000\n"), "012x"),
        ("range", "ACCOUNT.dam", "0123", open.clone() + &fill('x') + &dam("WRIT", "", &[(2, 4)], "WRIT"), format!("{opened}WRIT 01606\n"), "0123"),
        ("read", "ACCOUNT.dam", "0123", open.clone() + &look(4, 0, "READ") + &dam("READ", "M", &[(9, 0)], "READ"), format!("{opened}READ 01606\n    \nREAD 01606\n"), "0123"),
        ("not-recoverable", "WORK.dam", "ab", work + &write(3) + &write(1), format!("{started}WRIT 01606\nWRIT 00000\n"), "ax"),
        ("longer", "ACCOUNT.dam", "0123456789ab", open.clone() + &write(11) + &write(12), format!("{opened}WRIT 00000\nWRIT 01606\n"), "0123456789ax"),
        ("state", "ACCOUNT.dam", "0123", state.to_string(), "STAT 00000 0004\n".into(), "0123"),
    ] {
        let p = Place::new(&format!("runs-length-{name}")).with_files();
        let (first, _) = p.waiting(&(begun() + WAIT + &calls));
        p.write(file, &blocks(now));
        assert_eq!(first.end(), (0, shown, String::new()), "{name}");
        assert_eq!(p.blocks(file), after, "{name}");
    }
}

/// The first lock for updates looks at the file once more, as another run can come between where the system has to give the lock back for that; here it is
/// written past the lock: a block which is gone gives 01606 (PCBL0043, PCBL0048), and an update keeps the record which came into the table (PCBL0137).
#[test]
fn files_are_looked_at_again_at_the_first_lock_for_updates_pcbl0043_pcbl0048_pcbl0137() {
    let blocks = |all: &str| all.chars().map(|c| c.to_string().repeat(504)).collect::<String>();
    let reads = begun() + &dam("OPEN", "BN", &[], "DAM OPEN") + &look(9, 0, "READ") + &get("FCHR", "", "K001", "TAM") + WAIT;
    for (name, call, shown, after) in [
        ("update", dam("READ", "M", &[(9, 0)], "READ"), "READ 01606\n", "0123"),
        ("write", fill('x') + &dam("WRIT", "", &[(9, 0)], "WRIT") + &dam("WRIT", "", &[(3, 0)], "WRIT"), "WRIT 01606\nWRIT 00000\n", "012x"),
    ] {
        let p = Place::new(&format!("runs-again-{name}")).with_files();
        let (first, _) = p.waiting(&(reads.clone() + &call + &put("MFY", "K001XXXXXX", "TAM")));
        p.write("ACCOUNT.dam", &blocks("0123"));
        p.write("HASHED.tam", "K001AAAAAAK003CCCCCCK004DDDDDD");
        assert_eq!(first.end(), (0, format!("{shown}TAM 00000 [K001XXXXXX]\n"), String::new()), "{name}");
        assert_eq!((p.blocks("ACCOUNT.dam").as_str(), p.read("HASHED.tam").as_str()), (after, "K001XXXXXXK003CCCCCCK004DDDDDD"), "{name}");
    }
}

/// A table or DAM file which cannot be right at its first use, as after a kill in the middle of a commit in place, stops the run at that call, of which
/// nothing is done (PCBL0134, PCBL0043, OPER0586).
#[test]
fn a_file_damaged_after_the_start_is_told_at_its_first_use_pcbl0043_pcbl0134_oper0586() {
    for (name, content, before, call, shown, text) in [
        ("HASHED.tam", "K001AAAAAAK003", String::new(), get("FCHR", "", "K001", "TAM"), "", "HASHED.tam has 14 bytes"),
        ("HASHED.tam", "K001AAAAAAK001BBBBBB", String::new(), put("MFY", "K001XXXXXX", "TAM"), "", "has two records with the same key"),
        ("ACCOUNT.dam", "0123", dam("OPEN", "BN", &[], "DAM OPEN"), look(0, 0, "READ"), "DAM OPEN 00000\n", "ACCOUNT.dam has 4 bytes"),
    ] {
        let p = Place::new("runs-damaged").with_files();
        let (first, _) = p.waiting(&(begun() + WAIT + &before + &call));
        p.write(name, content);
        let (code, out, messages) = first.end();
        assert!(code != 0 && out == shown && messages.contains(text) && messages.contains("nothing of the call was executed"), "{text}: {code} {out}\n{messages}");
        assert_eq!(p.read(name), content);
    }
}

/// What the lock does not see, as the guide tells: a program of another dialect which has the file as a file of COBOL (GnuCOBOL here), and one file by two hard
/// links.
#[test]
fn what_the_lock_between_runs_does_not_see_pcbl0043_pcbl0137() {
    let p = Place::new("runs-unseen").with_files();
    let updates = [begun(), put("MFY", "K001XXXXXX", "TAM"), dam("OPEN", "BN", &[], "DAM OPEN"), fill('x'), dam("WRIT", "", &[(0, 0)], "WRIT"), WAIT.into()].concat();
    let (first, _) = p.waiting(&updates);
    p.write(
        "plain.cbl",
        &fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. PLAIN.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'HASHED.tam'\n    ORGANIZATION SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(10).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n    OPEN I-O F\n    READ F\n    DISPLAY S ' ' R\n    STOP RUN.\n"),
    );
    let (code, out, messages) = shown(p.command(&["run", "--dialect", "GC", "plain.cbl"]).output().unwrap());
    assert_eq!((code, out.trim_end()), (0, "00 K001AAAAAA"), "{messages}");
    std::fs::hard_link(p.0.join("ACCOUNT.dam"), p.0.join("SAME.dam")).unwrap();
    let (code, out, messages) = p.run(&files().replace("ACCOUNT.dam", "SAME.dam"), &(begun() + &dam("OPEN", "BN", &[], "DAM OPEN") + &look(0, 0, "READ")));
    assert_eq!((code, out), (0, format!("{BEGUN}DAM OPEN 00000\nREAD 00000\n  00\n")), "{messages}");
    assert_eq!(first.end().0, 0);
}

/// Beside a run which updated a file, any use of it is refused, before the commit (PCBL0140) and after it, until that run ends, also after a
/// rollback (PCBL0145), and of a DAM file which is not recoverable (PROG0147). Then the next run has both changes in the files.
#[test]
fn a_run_beside_one_which_updates_dam_and_tam_files_pcbl0043_pcbl0048_pcbl0134_pcbl0137_pcbl0140_pcbl0145_prog0147() {
    let open = dam("OPEN", "BN", &[], "DAM OPEN");
    let work = named("DAM-NAME", "WORK") + &dam("STRT", "", &[], "STRT") + &open;
    let updates = [open.clone(), fill('x'), dam("WRIT", "", &[(0, 0)], "WRIT"), put("MFY", "K001XXXXXX", "TAM"), work.clone(), dam("WRIT", "", &[(0, 0)], "WRIT")].concat();
    for (end, rolls) in [("C-COMMIT", false), ("C-ROLL", true)] {
        let p = Place::new(&format!("runs-update-{end}")).with_files();
        let (mut first, shown) = p.waiting(&[&begun(), updates.as_str(), WAIT, &trn(end, end), WAIT].concat());
        assert_eq!(shown, format!("{BEGUN}DAM OPEN 00000\nWRIT 00000\nTAM 00000 [K001XXXXXX]\nSTRT 00000\nDAM OPEN 00000\nWRIT 00000\n"));
        let is_refused = |when: &str| {
            refused_beside(&p, &open, "DAM OPEN 00000\n", &look(5, 0, "READ"), "the DAM file ACCOUNT (", when);
            refused_beside(&p, &open, "DAM OPEN 00000\n", &dam("READ", "M", &[(5, 0)], "READ"), "the DAM file ACCOUNT (", when);
            // Also where the call would have a status code: 01604, 01641, 01605, and 01611 of WRIT.
            let wrong = |code: &str, kinds: &str, length: u32| dam_as(code, kinds, &[(5, 0)], Some(length), 0, code);
            for call in [wrong("READ", "RE", 503), wrong("WRIT", "", 503), wrong("WRIT", "", 505), wrong("REWT", "U", 504), wrong("WRIT", "X", 504)] {
                refused_beside(&p, &open, "DAM OPEN 00000\n", &call, "the DAM file ACCOUNT (", when);
            }
            // And 01600, outside a transaction.
            let (code, out, messages) = p.run(&files(), &(rpc1("OPEN", "OPEN") + &open + &dam("WRIT", "", &[(5, 0)], "WRIT")));
            assert!(code != 0 && out == "OPEN 00000\nDAM OPEN 00000\n" && messages.contains("the DAM file ACCOUNT (") && messages.contains("which another run has"), "{when}: {code} {out}\n{messages}");
            refused_beside(&p, "", "", &get("FCHR", "", "K003", "TAM"), "the TAM table HASHED (", when);
            refused_beside(&p, "", "", &put("MFY", "K003YYYYYY", "TAM"), "the TAM table HASHED (", when);
            refused_beside(&p, &work, "STRT 00000\nDAM OPEN 00000\n", &look(3, 0, "READ"), "the DAM file WORK (", when);
        };
        is_refused("before the end of the transaction");
        first.go_on();
        assert_eq!(first.waits(), format!("{end} 00000\n"));
        is_refused("after it");
        assert_eq!(first.end(), (0, String::new(), String::new()));
        let second = [open.clone(), fill('y'), dam("WRIT", "", &[(1, 0)], "WRIT"), get("FCHR", "", "K001", "TAM"), put("MFY", "K003YYYYYY", "TAM")].concat();
        let (code, out, messages) = p.run(&files(), &(begun() + &second));
        let (block, record) = if rolls { ("0", "K001AAAAAA") } else { ("x", "K001XXXXXX") };
        assert_eq!((code, out), (0, format!("{BEGUN}DAM OPEN 00000\nWRIT 00000\nTAM 00000 [{record}]\nTAM 00000 [K003YYYYYY]\n")), "{messages}");
        assert_eq!((p.blocks("ACCOUNT.dam"), p.blocks("WORK.dam").as_str()), (format!("{block}y23456789"), "xbcd"));
        assert_eq!(p.read("HASHED.tam"), format!("{record}K003YYYYYYK005EEEEEE"));
        assert_eq!(p.locks(), [""; 0]);
    }
}

/// A run which fails or is killed in a transaction leaves the files as they were (PROG0060), and keeps nobody from them.
#[test]
fn a_run_after_one_which_failed_or_was_killed_prog0060() {
    for is_killed in [false, true] {
        let p = Place::new(&format!("runs-gone-{is_killed}")).with_files();
        let updates = [begun(), dam("OPEN", "BN", &[], "DAM OPEN"), fill('x'), dam("WRIT", "", &[(0, 0)], "WRIT"), put("MFY", "K001XXXXXX", "TAM"), WAIT.into(), rpc1("POLLANYR", "POLLANYR")].concat();
        let (first, _) = p.waiting(&updates);
        if is_killed {
            drop(first);
        } else {
            let (code, _, messages) = first.end();
            assert!(code != 0 && messages.contains("POLLANYR"), "{code} {messages}");
        }
        assert_eq!((p.blocks("ACCOUNT.dam").as_str(), p.read("HASHED.tam").as_str()), ("0123456789", "K001AAAAAAK003CCCCCCK005EEEEEE"));
        let second = [dam("OPEN", "BN", &[], "DAM OPEN"), fill('y'), dam("WRIT", "", &[(1, 0)], "WRIT"), get("ERS", "", "K003", "TAM")].concat();
        let (code, _, messages) = p.run(&files(), &(begun() + &second));
        assert_eq!((code, of_the_run(&messages)), (0, String::new()));
        assert_eq!((p.blocks("ACCOUNT.dam").as_str(), p.read("HASHED.tam").as_str()), ("0y23456789", "K001AAAAAAK005EEEEEE"));
        assert_eq!(p.locks(), [""; 0]);
    }
}

/// A run which started before another one changed a table, and uses it only after that one has ended, finds what is in the file then
/// (PCBL0134), so that its commit keeps both changes (PCBL0137, PCBL0133).
#[test]
fn a_table_is_read_again_at_its_first_use_pcbl0133_pcbl0134_pcbl0137() {
    let p = Place::new("runs-before").with_files();
    let after = [get("FCHR", "", "K001", "TAM"), get("FCHR", "", "K003", "TAM"), put("STR", "K007GGGGGG", "ADD")].concat();
    let (first, _) = p.waiting(&(begun() + WAIT + &after));
    let (code, _, messages) = p.run(&files(), &[begun(), put("MFY", "K001XXXXXX", "TAM"), get("ERS", "", "K003", "TAM")].concat());
    assert_eq!(code, 0, "{messages}");
    assert_eq!(first.end(), (0, "TAM 00000 [K001XXXXXX]\nTAM 01731 [          ]\nADD 00000 [K007GGGGGG]\n".into(), String::new()));
    assert_eq!(p.read("HASHED.tam"), "K001XXXXXXK005EEEEEEK007GGGGGG");
}

/// Two runs read one record, and then both want to update it: the first which tries is refused, as the other one has the table too. Once it has
/// ended the other one can, and nothing is lost (PCBL0134, PCBL0137).
#[test]
fn of_two_runs_which_read_and_then_update_one_is_refused_pcbl0134_pcbl0137() {
    let p = Place::new("runs-both").with_files();
    let procedure = |record: &str| [begun(), get("FCHR", "", "K001", "TAM"), WAIT.into(), put("MFY", record, "UPDATE")].concat();
    let (first, _) = p.waiting(&procedure("K001XXXXXX"));
    let (second, _) = p.waiting(&procedure("K001YYYYYY"));
    let (code, out, messages) = first.end();
    assert!(code != 0 && out.is_empty() && messages.contains("the TAM table HASHED (") && messages.contains("which another run has"), "{code} {out}\n{messages}");
    assert_eq!(second.end(), (0, "UPDATE 00000 [K001YYYYYY]\n".into(), String::new()));
    assert_eq!(p.read("HASHED.tam"), "K001YYYYYYK003CCCCCCK005EEEEEE");
}

/// Changes of a relative or indexed file of Micro Focus which a killed run left beside a DAM file or TAM table are not in it: the first call which uses the file is
/// refused, as each OPEN of a file of COBOL is, and nothing of either file changes (HRLHLHPDFA07; PCBL0043, PCBL0134). So it is with those of a later version,
/// and with a file which the run may not read. What has no changes, and something else with the name, does not matter.
#[test]
fn changes_beside_a_dam_file_or_tam_table_are_told_hrlhlhpdfa07_pcbl0043_pcbl0134() {
    // As `run_records` writes it: a relative file with records of 10 bytes, the state of the data file, no second one, and a REWRITE.
    let sum = |bytes: &[u8]| bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    let pending = |data: &[u8], state: u64| {
        let mut entry = vec![2u8];
        entry.extend([1u64.to_be_bytes(), 10u64.to_be_bytes()].concat());
        entry.extend(10u32.to_be_bytes());
        entry.extend(b"K001XXXXXX");
        entry.extend(sum(&entry).to_be_bytes());
        [&b"cobrec2\n"[..], &[0; 8], &[2], &10u64.to_be_bytes(), &0u32.to_be_bytes(), &(data.len() as u64).to_be_bytes(), &state.to_be_bytes(), &[0; 16], &entry].concat()
    };
    let read = [dam("OPEN", "BN", &[], "DAM OPEN"), dam("READ", "RN", &[(1, 0)], "READ")].concat();
    for (file, what, call) in [("HASHED.tam", "the TAM table HASHED (", get("FCHR", "", "K001", "TAM")), ("ACCOUNT.dam", "the DAM file ACCOUNT (", read)] {
        let p = Place::new(&format!("changes-{}", &file[..3])).with_files();
        let side = format!("{file}.cobaltite-records");
        let data = std::fs::read(p.0.join(file)).unwrap();
        let refused = |why: &str| {
            let (code, out, messages) = p.run(&files(), &(begun() + "    DISPLAY 'BEFORE'\n" + &call));
            assert!(code != 0 && out.contains("BEFORE\n") && !out.contains(" 00000 ["), "{file} {why}: {code} {out}\n{messages}");
            assert!(messages.contains(what) && messages.contains(&format!("{side} {why}")) && messages.contains("; nothing of the call was executed"), "{file} {why}: {messages}");
            assert_eq!(std::fs::read(p.0.join(file)).unwrap(), data, "{file} {why}");
        };
        let goes_on = |of: &str| {
            let (code, _, messages) = p.run(&files(), &(begun() + &call));
            assert_eq!(code, 0, "{file} {of}: {messages}");
        };
        std::fs::write(p.0.join(&side), pending(&data, sum(&data))).unwrap();
        refused("has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them");
        std::fs::write(p.0.join(&side), pending(&data, 1)).unwrap();
        refused("were written, so they cannot be applied");
        p.write(&side, "cobrec3\n12345678changes");
        refused("is of a later version of Cobaltite");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(p.0.join(&side), std::fs::Permissions::from_mode(0)).unwrap();
            if std::fs::read(p.0.join(&side)).is_err() {
                refused("cannot be read, and it can have changes which are not in the file yet");
            }
            std::fs::set_permissions(p.0.join(&side), std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        for of in ["text", "cobrec1\n\0\0\0\0\0\0\0\x01"] {
            p.write(&side, of);
            goes_on(of);
            assert_eq!(p.read(&side), of, "{file}");
        }
    }
}

/// The lock is that of the files of COBOL: an OPEN I-O of the table in another run has the status 9/065 (HRLHLHPDFA07), and beside that OPEN the
/// table cannot be used, also where the file shares its records with other runs (LOCK MODE IS AUTOMATIC, HRLHLHPDF209).
#[test]
fn a_cobol_file_of_another_run_on_a_table_hrlhlhpdfa07_hrlhlhpdf209_pcbl0134() {
    let source = |mode: &str, open: &str, then: &str| {
        fixed(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. PLAIN.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'HASHED.tam'\n    ORGANIZATION SEQUENTIAL {mode}\n    FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(10).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 A PIC X.\n\
             PROCEDURE DIVISION.\n    OPEN {open} F\n    IF S = X'3941' DISPLAY '9/065' ELSE DISPLAY S END-IF\n{then}    STOP RUN.\n"
        ))
    };
    let p = Place::new("runs-cobol").with_files();
    let plain = |name: &str| p.command(&["run", "--dialect", "MF", name]);
    let (first, _) = p.waiting(&(begun() + &get("FCHR", "", "K001", "TAM") + WAIT));
    // OPEN INPUT goes with a run which reads, and not with one which updates.
    let is = |open: &str, status: &str| {
        p.write("plain.cbl", &source("", open, ""));
        let (code, out, messages) = shown(plain("plain.cbl").output().unwrap());
        assert_eq!((code, out.trim_end()), (0, status), "{open}: {messages}");
    };
    is("I-O", "9/065");
    is("INPUT", "00");
    assert_eq!(first.end().0, 0);
    let (first, _) = p.waiting(&(begun() + &put("MFY", "K001XXXXXX", "TAM") + WAIT));
    is("INPUT", "9/065");
    assert_eq!(first.end().0, 0);
    for mode in ["", "LOCK MODE IS AUTOMATIC"] {
        p.write("plain.cbl", &source(mode, "I-O", "    DISPLAY 'WAITS'\n    ACCEPT A\n    CLOSE F\n"));
        let mut child = plain("plain.cbl").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let out = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut first = Waiting(child, out);
        assert_eq!(first.waits(), "00\n", "{mode}");
        refused_beside(&p, "", "", &get("FCHR", "", "K001", "TAM"), "the TAM table HASHED (", mode);
        assert_eq!(first.end().0, 0, "{mode}");
    }
}

/// A run which is refused in the middle of a transaction: what it changed before in another file is as before (PROG0060), and only blocks of a DAM file which
/// is not recoverable stay (PROG0147). Two runs which take two files in opposite orders do not wait for each other: one is refused, and the other goes on.
#[test]
fn a_run_refused_in_a_transaction_prog0060_prog0147_pcbl0048_pcbl0137() {
    let p = Place::new("runs-middle").with_files();
    let block = [dam("OPEN", "BN", &[], "DAM OPEN"), fill('x'), dam("WRIT", "", &[(0, 0)], "WRIT")].concat();
    let work = [named("DAM-NAME", "WORK"), dam("STRT", "", &[], "STRT"), block.clone(), named("DAM-NAME", "ACCOUNT")].concat();
    let record = |r: &str| put("MFY", r, "TAM");
    let (first, _) = p.waiting(&(begun() + &work + &block + WAIT + &record("K001XXXXXX")));
    let (second, _) = p.waiting(&(begun() + &record("K001YYYYYY") + WAIT + &block));
    let (code, out, messages) = first.end();
    assert!(code != 0 && out.is_empty() && messages.contains("the TAM table HASHED (") && messages.contains("which another run has"), "{code} {out}\n{messages}");
    assert_eq!((p.blocks("ACCOUNT.dam").as_str(), p.blocks("WORK.dam").as_str()), ("0123456789", "xbcd"));
    assert_eq!(second.end(), (0, "DAM OPEN 00000\nWRIT 00000\n".into(), String::new()));
    assert_eq!((p.blocks("ACCOUNT.dam").as_str(), p.read("HASHED.tam").as_str()), ("x123456789", "K001YYYYYYK003CCCCCCK005EEEEEE"));
}

/// A run which starts while another one writes its commit can find a part of a record in the table: it is not refused then, and reads the table at its first
/// use (PCBL0134). The test writes that part itself, as the moment cannot be hit. Without another run such a table is refused at the start (OPER0586), and
/// what a run killed in its commit can leave beside it, an empty lock file and `.new`, is in nobody's way.
#[test]
fn a_run_starts_while_another_one_commits_pcbl0134_oper0586() {
    let p = Place::new("runs-commit").with_files();
    let whole = p.read("HASHED.tam");
    let (first, _) = p.waiting(&(begun() + &put("MFY", "K001XXXXXX", "TAM") + WAIT));
    p.write("HASHED.tam", &whole[..14]);
    let (second, _) = p.waiting(&(begun() + WAIT + &get("FCHR", "", "K001", "TAM")));
    p.write("HASHED.tam", &whole);
    assert_eq!(first.end(), (0, String::new(), String::new()));
    assert_eq!(second.end(), (0, "TAM 00000 [K001XXXXXX]\n".into(), String::new()));
    p.write("HASHED.tam", &whole[..14]);
    let (code, out, messages) = p.run(&files(), &begun());
    assert!(code != 0 && out.is_empty() && messages.contains("HASHED.tam has 14 bytes") && messages.contains("nothing was executed"), "{code} {out}\n{messages}");
    p.write("HASHED.tam", &whole);
    p.write("HASHED.tam.cobaltite-lock", "");
    p.write("HASHED.tam.999999.new", "K0");
    let (code, _, messages) = p.run(&files(), &(begun() + &get("ERS", "", "K001", "TAM")));
    assert_eq!((code, of_the_run(&messages).as_str(), p.read("HASHED.tam").as_str()), (0, "", "K003CCCCCCK005EEEEEE"));
}

/// The transaction which is still open at the normal end is committed (PROG0060) before other runs can have the files: one which comes then is
/// refused or finds the new record, and never has the old one.
#[test]
fn the_commit_at_the_end_comes_before_other_runs_prog0060() {
    for _ in 0..5 {
        let p = Place::new("runs-end").with_files();
        let (mut first, _) = p.waiting(&(begun() + &put("MFY", "K001XXXXXX", "TAM") + WAIT));
        first.go_on();
        let (code, out, messages) = p.run(&files(), &(begun() + &get("FCHR", "", "K001", "TAM")));
        let found = code == 0 && out == format!("{BEGUN}TAM 00000 [K001XXXXXX]\n");
        assert!(found || out == BEGUN && messages.contains("which another run has"), "{code} {out}\n{messages}");
        assert!(first.0.wait().unwrap().success());
    }
}

/// Calls which use no data of a DAM file go on beside a run which updates it: OPEN with locks of blocks (PCBL0042), STAT (PCBL0046), CLOS (PCBL0039), STRT and
/// END (PCBL0047, PCBL0040). One file of the host is one also under another logical name, by a link, or as a DAM file and a TAM table.
#[test]
fn one_file_by_other_names_in_two_runs_pcbl0039_pcbl0040_pcbl0042_pcbl0046_pcbl0047() {
    let p = Place::new("runs-names").with_files();
    let opens = |name: &str| named("DAM-NAME", name) + &dam("OPEN", "BN", &[], "DAM OPEN");
    let writes = fill('x') + &dam("WRIT", "", &[(0, 0)], "WRIT");
    let updates = [begun(), opens("ACCOUNT"), writes.clone(), put("MFY", "K001XXXXXX", "TAM"), dam("STRT", "", &[], "STRT"), opens("WORK"), writes, WAIT.into()].concat();
    let (first, _) = p.waiting(&updates);
    let state = "    MOVE 'STAT' TO DAM-CODE\n    MOVE SPACES TO DAM-KINDS DAM-STATE DAM-PHYS\n    MOVE 0 TO DAM-D\n    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ DAM-PHYS\n    DISPLAY 'STAT ' DAM-STATUS\n";
    let calls = [begun(), opens("ACCOUNT"), dam("CLOS", "", &[], "CLOS"), state.into(), dam("STRT", "", &[], "STRT"), opens("WORK"), dam("CLOS", "", &[], "CLOS"), dam("END", "", &[], "END")].concat();
    let (code, out, messages) = p.run(&files(), &calls);
    assert_eq!((code, out), (0, format!("{BEGUN}DAM OPEN 00000\nCLOS 00000\nSTAT 00000\nSTRT 00000\nDAM OPEN 00000\nCLOS 00000\nEND 00000\n")), "{messages}");

    let is_refused = |description: String, call: String, what: &str| {
        let (code, out, messages) = p.run(&description, &(begun() + &call));
        assert!(code != 0 && out.starts_with(BEGUN) && messages.contains(what) && messages.contains("which another run has"), "{what}: {code} {out}\n{messages}");
    };
    let read = |name: &str| opens(name) + &look(1, 0, "READ");
    is_refused(files().replace("name = \"ACCOUNT\"", "name = \"OTHER\""), read("OTHER"), "the DAM file OTHER (");
    let as_table = "format = 1\n[opentp1]\natomic-update = true\n[[opentp1.tam]]\nname = \"HASHED\"\nfile = \"ACCOUNT.dam\"\nrecord-length = 504\nkey-length = 4\nkey-offset = 0\nrecords = 10\nindex = \"hash\"\n";
    let get = get("FCHR", "", "1111", "TAM").replace("USING TAM-AREA TAM-REQ TAM-KEY\n        TAM-REC", "USING TAM-AREA TAM-REQ TAM-KEY\n        DAM-DATA");
    is_refused(as_table.into(), "    MOVE 504 TO TAM-D\n".to_string() + &get, "the TAM table HASHED (");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("ACCOUNT.dam", p.0.join("LINK.dam")).unwrap();
        is_refused(files().replace("ACCOUNT.dam", "LINK.dam"), read("ACCOUNT"), "LINK.dam), which another run has");
    }
    assert_eq!(first.end().0, 0);
}

/// In a folder where no lock can be made a run reads as ever, and an update is told once for each file: other runs are not kept from it.
#[cfg(unix)]
#[test]
fn without_a_lock_the_run_goes_on_and_an_update_is_told_pcbl0043_pcbl0044() {
    use std::os::unix::fs::PermissionsExt;
    let p = Place::new("runs-no-lock").with_files();
    let open = dam("OPEN", "BN", &[], "DAM OPEN");
    p.write("in.toml", &files());
    let allow = |mode: u32| std::fs::set_permissions(&p.0, std::fs::Permissions::from_mode(mode)).unwrap();
    p.write("reads.cbl", &program(&(begun() + &open + &look(1, 0, "READ") + &get("FCHR", "", "K001", "TAM"))));
    p.write("writes.cbl", &program(&[begun(), open, look(1, 0, "READ"), dam("READ", "M", &[(1, 0)], "READ"), fill('x'), dam("REWT", "U", &[(1, 0)], "REWT")].concat()));
    allow(0o555);
    if std::fs::write(p.0.join("x"), "").is_ok() {
        allow(0o755);
        eprintln!("Skipped: this user can write into a folder which is read-only");
        return;
    }
    let run = |name: &str| {
        let (code, out, messages) = shown(p.command(&[&RUN[..6], &[name]].concat()).output().unwrap());
        (code, out, of_the_run(&messages))
    };
    let (reads, writes) = (run("reads.cbl"), run("writes.cbl"));
    allow(0o755);
    assert_eq!(reads, (0, format!("{BEGUN}DAM OPEN 00000\nREAD 00000\n  11\nTAM 00000 [K001AAAAAA]\n"), String::new()));
    let (code, _, messages) = writes;
    let told = "warning: other runs are not kept from the DAM file ACCOUNT (";
    assert!(code == 0 && messages.matches(told).count() == 1 && messages.lines().count() == 1, "{code} {messages}");
    assert_eq!(p.blocks("ACCOUNT.dam"), "0x23456789");
}

/// Service requests with `ends`: what the client does with the transaction of which the service program is a branch decides what the
/// files have after it (PCBL0129, PCBL0030, PROG0062 of 3000-3-D51-A0); one which its branch rolled back is never committed.
#[test]
fn requests_end_their_transactions_pcbl0129_pcbl0030_prog0062() {
    let p = Place::new("ends-requests").with_files();
    let request = |name: &str, ends: &str| format!("[[opentp1.requests]]\ngroup = \"G\"\nname = \"{name}\"\ninput = \"A\"\nanswer-length = 10\nin-transaction = true\nends = \"{ends}\"\n");
    let services = programs(&[("G", "S", "SV"), ("G", "R", "RV")]).replace(TRANSACTIONS, "");
    let description = files() + &services + &request("S", "rollback") + &request("S", "commit") + &request("R", "commit");
    let store = |name: &str, with: char, block: u32, rest: String| {
        service(name, &[dam("OPEN", "BN", &[], " OPEN"), look(0, 0, " READ"), fill(with), dam("WRIT", "", &[(block, 0)], " WRIT"), rest, OK.into()].concat())
    };
    let programs = [store("SV", 's', 0, String::new()), store("RV", 'r', 1, trn("U-ROLL", " U-ROLL"))];
    let (code, out, messages) = p.run_programs(&[], &description, &[rpc1("OPEN", "OPEN"), MAINLOOP.into()].concat(), &programs);
    let one = |read: &str| format!(" OPEN 00000\n READ 00000\n  {read}\n WRIT 00000\n");
    assert!(code == 0 && out.starts_with(&format!("OPEN 00000\n{}{}{} U-ROLL 00000\n", one("00"), one("00"), one("ss"))), "{code} {out}\n{messages}");
    assert_eq!(p.blocks("ACCOUNT.dam"), "s123456789");
    let told: Vec<&str> = messages.lines().filter_map(|l| l.split_once("OK; ").map(|(_, t)| t)).collect();
    assert_eq!(told, ["its branch of the transaction ended normally, and the client rolls back", "its branch of the transaction ended normally, and the client commits", "the transaction can only roll back"], "{messages}");
}

/// What the pages of CBLDCDAM and CBLDCTAM leave open is refused at every level (docs/unspecified-behaviour.md): UTP012, UTP013,
/// UTP015, UTP017 and UTP019 to UTP023, and at their calls also UTP001, UTP002, UTP004 and UTP005.
#[test]
fn points_of_dam_and_tam_are_refused_at_every_level_utp012_to_utp023_pcbl0043_pcbl0044_pcbl0134_pcbl0137_prog0151_prog0156() {
    let p = Place::new("dam-points").with_files();
    // Keys with a byte from X"80" on.
    std::fs::write(p.0.join("FIXED.tam"), b"1000AAAAAA\x81000BBBBBB").unwrap();
    let services = programs(&[("G", "S", "SV")]).replace(TRANSACTIONS, "");
    let two = files_with("atomic-update = true\ndam-update-block = 2\n");
    let flush = files_with("atomic-update = true\ndam-update-block = 2\ndam-update-block-over = \"flush\"\n");
    let (all, with_service) = (files(), files() + &services);
    let open = rpc1("OPEN", "OPEN");
    let begun = [open.clone(), trn("BEGIN", "BEGIN"), dam("OPEN", "BN", &[], "DAM OPEN")].concat();

    let table = |name: &str| format!("{begun}{}", named("TAM-NAME", name));
    let work = [open.clone(), named("DAM-NAME", "WORK"), dam("STRT", "", &[], "STRT"), dam("OPEN", "BN", &[], "DAM OPEN")].concat();
    let failed = format!("    MOVE 1 TO RPC-C\n{open}    MOVE 0 TO RPC-C\n");
    let after_rollback = service("SV", &[trn("U-ROLL", " U-ROLL"), OK.into()].concat());
    let writes = service("SV", &[dam("OPEN", "BN", &[], " OPEN"), dam("WRIT", "", &[(0, 0)], " WRIT"), OK.into()].concat());
    // Without an answer it cannot use the area for that.
    let nothing = service("SV", "    CONTINUE\n");
    let reads = service("SV", &get("FCHR", "", "K001", " READ"));
    let searches = service("SV", &[trn("BEGIN", " BEGIN"), named("TAM-NAME", "TREE"), get("FGER", "", "K002", " READ")].concat());
    let called = |c: u32| format!("{begun}{}", call("G", "S", c, 10, "CALL"));
    let what = |program: &str, code: &str, page: &str, text: &str| format!("CALL '{program}' with the request code '{code}' ({page}) {text}");
    let dam_what = |code: &str, page: &str, text: &str| what("CBLDCDAM", code, page, text);
    let tam_what = |code: &str, page: &str, text: &str| what("CBLDCTAM", code, page, text);
    let without = "without a successful CBLDCRPC('OPEN    ') before it (PCBL0124)";
    let get1 = |code: &str| get(code, "", "K001", "TAM");
    // The point, the description, the service program, the statements before the call, the call, and the place.
    let cases: Vec<(&str, &str, Option<&String>, String, String, String)> = vec![
        ("UTP001", &all, None, String::new(), get1("FCHR"), tam_what("FCHR", "PCBL0134", without)),
        ("UTP001", &all, None, failed.clone(), dam("STRT", "", &[], "STRT"), dam_what("STRT", "PCBL0047", without)),
        ("UTP002", &all, None, format!("{open}{}", rpc1("CLOSE", "CLOSE")), dam("STRT", "", &[], "STRT"), "CALL 'CBLDCDAM' with the request code 'STRT' after CBLDCRPC('CLOSE   ') (PCBL0115)".into()),
        ("UTP004", &all, None, open.clone(), "    CALL 'CBLDCDAM' USING DAM-AREA\n".into(), "CALL 'CBLDCDAM' with 1 arguments, where the second has the request code (PCBL0042, PCBL0134)".into()),
        ("UTP004", &all, None, open.clone(), "    MOVE 'OPEN' TO DAM-CODE\n    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ DAM-DATA\n".into(), dam_what("OPEN", "PCBL0042", "with 3 arguments, where its page has 2")),
        ("UTP004", &all, None, open.clone(), "    MOVE 'ERS' TO TAM-CODE\n    CALL 'CBLDCTAM' USING TAM-AREA TAM-REQ TAM-KEY\n".into(), tam_what("ERS", "PCBL0133", "with 3 arguments, where its page has 4")),
        ("UTP005", &all, None, begun.clone(), dam("READ", "RN", &[(0, 0)], "READ").replace(" DAM-DATA\n", " SHORT\n"), "SHORT has 4 bytes, but the layout of its page up to byte 504 needs 504".into()),
        ("UTP012", &all, None, format!("{begun}{}", named("DAM-NAME", "WORK")), look(0, 0, "READ"), dam_what("READ", "PCBL0043", "with a data name C which is not the name of the file")),
        ("UTP012", &all, None, format!("{begun}{}", named("DAM-NAME", "WORK")), dam("CLOS", "", &[], "CLOS"), dam_what("CLOS", "PCBL0039", "with a data name C which is not the name of the file")),
        ("UTP013", &all, None, format!("{open}    MOVE 1 TO DAM-Z\n"), dam("OPEN", "BN", &[], "DAM OPEN"), dam_what("OPEN", "PCBL0042", "with a data name Z which is not 0")),
        ("UTP013", &all, None, begun.clone(), dam("READ", "REX", &[(0, 0)], "READ"), dam_what("READ", "PCBL0043", "with a data name M which is not 'W', 'N' or a space")),
        ("UTP013", &all, None, format!("{begun}{}", dam("READ", "M", &[(0, 0)], "READ")), dam_as("REWT", "C", &[(0, 0)], Some(0), 0, "CANCEL"), dam_what("REWT", "PCBL0044", "of a cancel ('C') with a data name E")),
        ("UTP013", &all, None, begun.clone(), get("FCHU", "D", "K001", "TAM"), tam_what("FCHU", "PCBL0134", "with a data name F which is not a space")),

        ("UTP015", &two, None, [begun.clone(), dam("READ", "M", &[(0, 0)], "READ"), dam("READ", "M", &[(0, 0)], "READ")].concat(), dam("WRIT", "", &[(1, 0)], "WRIT"), dam_what("WRIT", "PCBL0048", "where the blocks of the transaction or the UAP are 2 by one reading of dam_update_block, whose value is 2, and 3 by another (DEFI0104); the value is dam-update-block in [opentp1]")),
        ("UTP015", &two, None, work, look(0, 2, "READ"), dam_what("READ", "PCBL0043", "with 3 blocks to read for reference in one call, where dam_update_block is 2: DEFI0104 counts the blocks of one call of any kind, PCBL0043 has 01648 only for reading for update; the value is dam-update-block in [opentp1]")),
        ("UTP015", &flush, None, format!("{begun}{}", dam("READ", "M", &[(0, 0)], "READ")), dam("WRIT", "", &[(1, 2)], "WRIT"), dam_what("WRIT", "PCBL0048", "where the blocks of the transaction or the UAP are 0 by one reading")),

        ("UTP017", &with_service, Some(&writes), called(0), look(0, 0, "READ"), dam_what("READ", "PCBL0043", "without a lock of the block 0, which another branch")),
        ("UTP019", &all, None, begun.clone(), get1("VCHR"), tam_what("VCHR", "PCBL0134", "of a table whose records have 32767 bytes or less")),
        ("UTP019", &all, None, table("LONG"), get1("ERS"), tam_what("ERS", "PCBL0133", "of a table whose records have more than 32767 bytes")),
        ("UTP019", &all, None, table("NOKEY"), get1("MFYS"), tam_what("MFYS", "PCBL0137", "of a table whose records are updated, but not added or deleted")),
        ("UTP020", &all, None, format!("{begun}{}", get1("ERS")), put("STR", "K009XXXXXX", "ADD"), tam_what("STR", "PCBL0137", "of a full table, in which the transaction deleted records")),
        ("UTP021", &with_service, Some(&nothing), called(1), get1("FCHR"), tam_what("FCHR", "PCBL0134", "in a transaction with RPC without an answer")),
        ("UTP021", &with_service, Some(&nothing), format!("{begun}{}", get1("FCHR")), call("G", "S", 1, 10, "CALL"), what("CBLDCRPC", "CALL", "PCBL0114", "without an answer in a transaction which has used a TAM table")),
        ("UTP022", &with_service, Some(&after_rollback), called(0), get1("FCHR"), tam_what("FCHR", "PCBL0134", "after CBLDCTRN('U-ROLL  ') of a branch")),
        ("UTP022", &with_service, Some(&after_rollback), called(0), dam("WRIT", "", &[(0, 0)], "WRIT"), dam_what("WRIT", "PCBL0048", "after CBLDCTRN('U-ROLL  ') of a branch")),
        ("UTP023", &all, None, table("FIXED"), get("FGTR", "", "1000", "TAM"), tam_what("FGTR", "PCBL0134", "with keys which have bytes from X\"80\" on")),
    ];
    let check = |code: &str, description: &str, others: &[String], procedure: &str, place: &str, last: &str| {
        let point = cobaltite_rules::unspecified::registry().point(code).unwrap();
        for (level, asked) in [("", ""), ("unguaranteed", "; unguaranteed was asked, but no choice is recorded"), ("measured", "; measured was asked, but no source may be measured for OPENTP1")] {
            let rule = format!("{code}={level}");
            let options = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
            let (exit, out, messages) = p.run_programs(&options, description, procedure, others);
            assert!(exit != 0 && out.ends_with(last), "{place} {level}:\n{exit} {out}\n{messages}");
            assert!(messages.contains(place) && messages.contains(&format!(" ({code} {}, {}: ", point.name, point.class)) && messages.contains(&format!("web searches){asked}; no level accepts it")), "{place} {level}:\n{messages}");
        }
    };
    for (code, description, service, first, statements, place) in &cases {
        let others: Vec<String> = service.iter().map(|s| s.to_string()).collect();
        check(code, description, &others, &format!("{first}    DISPLAY 'BEFORE'\n{statements}    DISPLAY 'AFTER'\n"), place, "BEFORE\n");
    }
    // In the service program: RPC without an answer, and a search over what its client added.
    let place = tam_what("FCHR", "PCBL0134", "in a transaction with RPC without an answer");
    check("UTP021", &with_service, &[reads], &called(1), &place, "DAM OPEN 00000\n");
    let adds = [begun.clone(), named("TAM-NAME", "TREE"), put("STR", "K002XXXXXX", "ADD"), call("G", "S", 32, 10, "CALL")].concat();
    check("UTP017", &with_service, &[searches], &adds, &tam_what("FGER", "PCBL0134", "with a search over a table in which another transaction has added or deleted records"), " BEGIN 00000\n");
    assert_eq!(p.blocks("ACCOUNT.dam"), "0123456789");
}

/// The first and the next record of a hash table come in the order of the hash, of which no page tells more (PCBL0134): UTP018, refused
/// by default and at `measured`; `unguaranteed` takes the order of the keys, with a warning, by which all records are found
/// once (4.2.4 (4) of 3000-3-D51-A0, PROG0153).
#[test]
fn order_of_a_hash_table_utp018_pcbl0134_prog0153() {
    let p = Place::new("tam-hash").with_files();
    let start = [rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN")].concat();
    for code in ["FTPR", "FNXR"] {
        for level in ["refuse", "measured"] {
            let rule = format!("UTP018={level}");
            let (exit, out, messages) = p.run_with(&["--unspecified", &rule], &files(), &format!("{start}    DISPLAY 'BEFORE'\n{}", get(code, "", "K001", "TAM")));
            assert!(exit != 0 && out.ends_with("BEFORE\n") && messages.contains(&format!("CALL 'CBLDCTAM' with the request code '{code}' (PCBL0134) of a hash table with more than one record")) && messages.contains("(UTP018 "), "{exit} {out}\n{messages}");
        }
    }
    let procedure = [start, get("FTPR", "", "", "FIRST"), get("FNXR", "", "K001", "NEXT"), get("ERS", "", "K001", "DELETE"), get("FNXR", "", "K003", "NEXT"), get("FNXR", "", "K005", "NEXT"), get("FTPU", "", "", "FIRST")].concat();
    let (code, out, messages) = p.run_with(&["--unspecified", "UTP018=unguaranteed"], &files(), &procedure);
    let none = "[          ]";
    let expected = format!("OPEN 00000\nBEGIN 00000\nFIRST 00000 [K001AAAAAA]\nNEXT 00000 [K003CCCCCC]\nDELETE 00000 {none}\nNEXT 00000 [K005EEEEEE]\nNEXT 01731 {none}\nFIRST 00000 [K003CCCCCC]\n");
    assert_eq!((code, out), (0, expected), "{messages}");
    assert!(messages.contains("UTP018 unspecified.opentp1.tam-hash-order") && messages.contains("key-order is used, which no manual guarantees"), "{messages}");
}

/// Before anything is executed: what the description says of the files is checked (`damfile`, `tamtable`, `damload` and `tamcre`:
/// DEFI0107, DEFI0109, OPER0423, OPER0586), and the files of the host with it. At the call: files or tables which it does not tell,
/// STAT without `physical-name` (PCBL0046), a TAM table by CBLDCDAM (PROG0158 of 3000-3-D51-A0), no `atomic-update`. SELECT of such a
/// file is refused at its OPEN.
#[test]
fn descriptions_of_dam_and_tam_defi0107_defi0109_oper0423_oper0586_pcbl0046_prog0158() {
    let p = Place::new("dam-description").with_files();
    let one = "name = \"A\"\nfile = \"ACCOUNT.dam\"\nblock-length = 504\n";
    let table = "name = \"T\"\nfile = \"ONE.tam\"\nrecord-length = 10\nkey-length = 4\nkey-offset = 0\nrecords = 1\nindex = \"tree\"\n";
    let dam_file = |text: String| format!("[[opentp1.dam]]\n{text}");
    let tam_table = |text: String| format!("[[opentp1.tam]]\n{text}");
    p.write("TWICE.tam", "K001AAAAAAK001BBBBBB");
    for (rest, text) in [
        ("dam-update-block = 0\n".to_string(), "dam-update-block must be 1 to 32768"),
        ("dam-update-block-over = \"stop\"\n".into(), "dam-update-block-over must be"),
        ("dam-transaction-access = \"all\"\n".into(), "dam-transaction-access must be"),
        ("tam-cbl-level = 3\n".into(), "tam-cbl-level must be 0 to 2"),
        ("all-linked = 1\n".into(), "all-linked must be true or false"),
        (dam_file(one.replace("\"A\"", "\"TOOLONGAB\"")), "name must be 1 to 8 letters and digits of ASCII"),
        (dam_file(one.replace("504", "503")), "block-length must be 504 to 32760"),
        (dam_file(one.replace("504", "600")), "block-length must be a multiple of 512 less 8"),
        (dam_file("name = \"A\"\n".into()), "a DAM file of opentp1 needs name, file and block-length"),
        (dam_file(format!("{one}size = 1\n")), "size is not something which a DAM file of opentp1 has"),
        (dam_file(format!("{one}physical-name = \"a b\"\n")), "physical-name must be a path of 1 to 63 characters"),
        (dam_file(format!("{one}cacheless = true\n")), "cacheless only for one with recoverable = false"),
        (dam_file(format!("{one}deferred = true\nrecoverable = false\n")), "deferred is only for a recoverable file"),
        (dam_file(one.into()) + &dam_file(one.into()), "dam has the logical file A more than once"),
        (dam_file(one.into()) + &dam_file(one.replace("\"A\"", "\"B\"")), "have the same file"),
        (dam_file(one.replace("ACCOUNT.dam", "NONE.dam")), "the DAM file A of [[opentp1.dam]]: cannot read"),
        (dam_file(one.replace("504", "1016")), "has 5040 bytes, which are not 1 or more blocks of 1016 bytes"),
        (tam_table(table.replace("\"T\"", "\"T-1\"")), "name must be 1 to 32 letters and digits of ASCII"),
        (tam_table(table.replace("index = \"tree\"\n", "")), "a TAM table of opentp1 needs name, file, record-length, key-length, key-offset, records and index"),
        (tam_table(format!("{table}size = 1\n")), "size is not something which a TAM table of opentp1 has"),
        (tam_table(table.replace("offset = 0", "offset = 7")), "must be inside record-length"),
        (tam_table(format!("{}key-in-data = false\n", table.replace("offset = 0", "offset = 1"))), "with key-in-data = false key-offset must be 0"),
        (tam_table(format!("{table}access = \"all\"\n")), "access must be"),
        (tam_table(table.into()) + &tam_table(table.into()), "tam has the table T more than once"),
        (tam_table(table.replace("ONE.tam", "TREE.tam")), "has 30 bytes, which are not at most 1 records of 10 bytes"),
        (tam_table(table.replace("ONE.tam", "TWICE.tam").replace("records = 1", "records = 2")), "has two records with the same key"),
        ("[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nprogram = \"P\"\n[[opentp1.requests]]\ngroup = \"G\"\nname = \"S\"\ninput = \"A\"\nno-answer = true\nin-transaction = true\n".to_string() + &tam_table(table.into()), "needs ends = \"commit\" or \"rollback\""),
        ("[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nprogram = \"P\"\n[[opentp1.requests]]\ngroup = \"G\"\nname = \"S\"\ninput = \"A\"\nno-answer = true\nends = \"commit\"\n".into(), "ends is only for a request with in-transaction"),
    ] {
        let (code, out, messages) = p.run(&format!("format = 1\n[opentp1]\natomic-update = true\n{rest}"), "    DISPLAY 'BEFORE'\n");
        assert!(code != 0 && out.is_empty() && messages.contains(text), "{text}:\n{code} {out}\n{messages}");
    }
    let open = rpc1("OPEN", "OPEN");
    let stat = "    MOVE 'STAT' TO DAM-CODE\n    CALL 'CBLDCDAM' USING DAM-AREA DAM-REQ DAM-PHYS\n";
    let no_name = files().replace("physical-name = \"/opentp1/dam/account\"\n", "");
    for (description, statements, text) in [
        (TRANSACTIONS.to_string(), dam("OPEN", "BN", &[], "DAM OPEN"), "needs the DAM files of the system, which the description of the input does not tell: [[opentp1.dam]], or dam = []"),
        (TRANSACTIONS.to_string(), get("FCHR", "", "K001", "TAM"), "needs the TAM tables of the system, which the description of the input does not tell: [[opentp1.tam]], or tam = []"),
        (no_name, stat.into(), "needs the physical file name of the logical file ACCOUNT"),
        (files(), format!("{}{}", named("DAM-NAME", "TREE"), dam("OPEN", "BN", &[], "DAM OPEN")), "with the name of a TAM table, whose records the calls of DAM can use as blocks"),
        (files_with(""), dam("OPEN", "BN", &[], "DAM OPEN"), "depends on the transaction attribute of the UAP"),
    ] {
        let (code, out, messages) = p.run(&description, &format!("{open}    DISPLAY 'BEFORE'\n{statements}"));
        assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains(text), "{text}:\n{code} {out}\n{messages}");
    }
    // No files are told, but that there are none.
    let (code, out, messages) = p.run(&format!("{TRANSACTIONS}dam = []\n"), &[open, dam("OPEN", "BN", &[], "DAM OPEN")].concat());
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\nDAM OPEN 01601\n"), "{messages}");
    let selects = fixed("IDENTIFICATION DIVISION.\nPROGRAM-ID. READS.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'ONE.tam' ORGANIZATION SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(10).\nPROCEDURE DIVISION.\n    OPEN INPUT F\n    CLOSE F\n    EXIT PROGRAM.\n");
    let (code, out, messages) = p.run_programs(&[], &(files() + "[files]\n\"ONE.tam\" = \"ONE.tam\"\n"), "    DISPLAY 'BEFORE'\n    CALL 'READS'\n", &[selects]);
    assert!(code != 0 && out == "BEFORE\n" && messages.contains("not supported: opening F (") && messages.contains("which is the TAM table ONE of [[opentp1.tam]]"), "{code} {out}\n{messages}");
}

// -- compiled programs: the single-process base (S1) ---------------------------

/// A program with another PROGRAM-ID than MAIN, and the areas of [`AREAS`].
fn program_named(id: &str, procedure: &str) -> String {
    fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{AREAS}PROCEDURE DIVISION.\n{procedure}    EXIT PROGRAM.\n"))
}

/// The refusal of a description outside the single-process base (D2).
const NOT_SINGLE: &str = "not supported: [opentp1] in the description of a compiled program: it has requests, a service program of RPC or XATMI, MCF, or DAM/TAM files, which compiled programs do not execute yet; nothing was executed";

/// OTP-107, OTP-001, OTP-109, OTP-110, OTP-121: what is refused before a compiled program starts
/// (non-S1 descriptions, EBCDIC, literal CALL of refused programs, description errors).
#[test]
fn compiled_opentp1_refuses_before_the_run_pcbl0027_pcbl0036_pcbl0166() {
    compiled_non_s1_refuses_whole();
    compiled_ebcdic_file_0_0();
    compiled_refused_programs_before_the_run();
    compiled_description_errors();
}

/// OTP-107, OTP-001: a compiled program with a description outside S1 refuses whole before the start,
/// exit 3, no output; EBCDIC or a literal refused CALL gives that refusal, not the S1 pre-run check.
fn compiled_non_s1_refuses_whole() {
    let p = Place::new("compiled-non-s1");
    let open = program(&rpc1("OPEN", "OPEN"));
    p.write("main.cbl", &open);
    let Some(_binary) = p.compile_both(&[], &["main.cbl"]) else { return };
    let cases = [
        "requests = []\n",
        "mcf-messages = []\n",
        "mcf-events = []\n",
        "[[opentp1.mcf-applications]]\nname = \"APP\"\nprogram = \"P\"\ntype = \"noans\"\n",
        "[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nprogram = \"P\"\n",
        "[[opentp1.xatmi-services]]\ngroup = \"XG\"\nname = \"S\"\naccepts = [\"ALL\"]\nprogram = \"SVPGM\"\n",
        "[[opentp1.dam]]\nname = \"A\"\nfile = \"NONE.dam\"\nblock-length = 504\n",
        "[[opentp1.tam]]\nname = \"T\"\nfile = \"NONE.tam\"\nrecord-length = 10\nkey-length = 4\nkey-offset = 0\nrecords = 1\nindex = \"tree\"\n",
    ];
    for rest in cases {
        p.write("in.toml", &format!("format = 1\n[opentp1]\natomic-update = true\n{rest}"));
        let (code, out, messages) = p.run_compiled();
        assert_eq!((code, out.as_str()), (3, ""), "{rest}: {messages}");
        assert_eq!(messages.trim_end(), NOT_SINGLE, "{rest}: {messages}");
    }
    // A non-S1 description does not run the S1 checks first: EBCDIC and a literal refused CALL give D2.
    let ebcdic = format!("      $SET CHARSET\"EBCDIC\"\n{}", program(&format!("{}{}", rpc1("OPEN", "OPEN"), "    CALL 'CBLDCADT' USING RPC-AREA\n")));
    p.write("main.cbl", &ebcdic);
    let Some(_b) = p.compile_both(&[], &["main.cbl"]) else { return };
    p.write("in.toml", "format = 1\n[opentp1]\natomic-update = true\nrequests = []\n");
    let (code, out, messages) = p.run_compiled();
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert_eq!(messages.trim_end(), NOT_SINGLE, "{messages}");
    // A description with no [opentp1] is not refused: the program runs.
    p.write("main.cbl", &program("    DISPLAY 'OK'\n"));
    let Some(_b) = p.compile_both(&[], &["main.cbl"]) else { return };
    p.write("in.toml", "format = 1\n");
    let (code, out, messages) = p.run_compiled();
    assert_eq!((code, out.as_str()), (0, "OK\n"), "{messages}");
}

/// OTP-121: description read/check errors of `[opentp1]` are exit 2 on both sides, with the message
/// alone and no output.
fn compiled_description_errors() {
    let p = Place::new("compiled-description");
    p.write("main.cbl", &program(&rpc1("OPEN", "OPEN")));
    let Some(_b) = p.compile_both(&[], &["main.cbl"]) else { return };
    for (rest, text) in [
        ("hosts = 1\n", "hosts is not something which opentp1 has"),
        ("jnl-max-datasize = 31999\n", "jnl-max-datasize must be 32000 to 4000000"),
        ("atomic-update = 1\n", "atomic-update must be true or false"),
        ("[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nstatus = \"00000\"\n", "status 00000 is not a status code of CBLDCRPC('CALL    ') other than 00000 (PCBL0114)"),
        ("[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\n", "the service S of the group G needs answer, answer-hex, status or program"),
    ] {
        p.write("in.toml", &format!("format = 1\n[opentp1]\n{rest}"));
        let (code, out, messages) = p.run_compiled();
        assert_eq!((code, out.as_str()), (2, ""), "{text}: {messages}");
        assert!(messages.contains(text), "{text}: {messages}");
        let input = p.0.join("in.toml");
        let run = p.command(&["run", "--preprocess", "--dialect", "MF", "--input", input.to_str().unwrap(), "main.cbl"]).output().unwrap();
        let (r_code, r_out, r_messages) = shown(run);
        assert_eq!((r_code, &r_out, &r_messages), (code, &out, &messages), "{text} differs from run");
    }
}

/// OTP-109: S1 `[opentp1]` with EBCDIC data does not start compiled: the EBCDIC text at `file:0:0`,
/// exit 3, no output, as `run`; EBCDIC comes before a literal CALL of a refused program.
fn compiled_ebcdic_file_0_0() {
    let p = Place::new("compiled-ebcdic");
    let text = "not supported: [opentp1] in a run unit whose data are EBCDIC (CHARSET\"EBCDIC\"): the run reads and sets the request and status codes of OpenTP1 (3000-3-D55-A0 PCBL0027) as characters of ASCII only; nothing was executed";
    for (procedure, other) in [
        (rpc1("OPEN", "OPEN"), "there is no program"),
        // EBCDIC is checked before the literal refused CALL.
        ("    DISPLAY 'BEFORE'\n    CALL 'CBLDCADT' USING RPC-AREA\n".to_string(), "CBLDCADT"),
    ] {
        let source = format!("      $SET CHARSET\"EBCDIC\"\n{}", program(&procedure));
        p.write("eb.cbl", &source);
        p.write("in.toml", TRANSACTIONS);
        let run = shown(p.command(&["run", "--preprocess", "--dialect", "MF", "--input", "in.toml", "eb.cbl"]).output().unwrap());
        let Some(_binary) = p.compile_both(&[], &["eb.cbl"]) else { return };
        let mut compiled = Command::new(p.0.join("h"));
        compiled.env("COBALTITE_INPUT", p.0.join("in.toml")).current_dir(&p.0).stdin(Stdio::null());
        let compiled = shown(compiled.output().unwrap());
        assert_eq!((run.0, run.1.as_str()), (3, ""), "{}", run.2);
        assert_eq!((compiled.0, compiled.1.as_str()), (3, ""), "{}", compiled.2);
        assert!(p.without_assumed(&run.2).iter().any(|l| l == &format!("eb.cbl:0:0: {text}")), "run: {}", run.2);
        assert!(p.without_assumed(&compiled.2).iter().any(|l| l == &format!("eb.cbl:0:0: {text}")), "compiled: {}", compiled.2);
        assert!(!run.2.contains(other) && !compiled.2.contains(other), "EBCDIC first, not {other}: run {} / compiled {}", run.2, compiled.2);
        assert_eq!(p.without_assumed(&run.2), p.without_assumed(&compiled.2));
    }
}

/// OTP-110: a literal CALL of each of the 18 refused programs stops a compiled program before the
/// run, with the page's text at the CALL's `file:line:column`, exit 3, no output, as `run`.
fn compiled_refused_programs_before_the_run() {
    use cobaltite_description::opentp1::{Does, PROGRAMS};
    let p = Place::new("compiled-programs");
    for refused in PROGRAMS.iter().filter(|p| matches!(p.does, Does::NotYet | Does::Refused(_))) {
        let procedure = format!("    DISPLAY 'BEFORE'\n    CALL '{}' USING RPC-AREA\n", refused.name);
        let source = program(&procedure);
        let (code, out, messages) = p.run_both_source(&[], TRANSACTIONS, &source);
        let text = format!("not supported: CALL '{}' of OpenTP1 (3000-3-D55-A0 {})", refused.name, refused.page);
        assert_eq!((code, out.as_str()), (3, ""), "{}: {messages}", refused.name);
        let line = source.lines().position(|l| l.contains(&format!("CALL '{}'", refused.name))).unwrap() + 1;
        assert!(messages.contains(&format!("main.cbl:{line}:12: {text}")), "{}: {messages}", refused.name);
    }
    // A name which [[calls]] answers is not refused before the run, and runs.
    let source = program("    CALL 'CBLDCADT' USING RPC-AREA\n    DISPLAY 'DONE'\n");
    let description = format!("{TRANSACTIONS}[[calls]]\nprogram = \"CBLDCADT\"\nreturn-code = 0\n");
    let (code, out, messages) = p.run_both_source(&[], &description, &source);
    assert_eq!((code, out.as_str()), (0, "DONE\n"), "{messages}");
}

/// OTP-111, OTP-112: a CALL by an item of a refused program stops at the call with the refused text
/// and the CALL's position, before RETURNING is checked; without `[opentp1]` there is no program.
#[test]
fn compiled_opentp1_call_by_item_and_without_opentp1_pcbl0125_pcbl0114_pcbl0036() {
    let p = Place::new("compiled-item");
    let text = "not supported: CALL 'CBLDCADT' of OpenTP1 (3000-3-D55-A0 PCBL0036): the audit log is not written by a run; nothing was executed";
    let mut source = program("    MOVE 'CBLDCADT' TO WS-NAME\n    CALL WS-NAME USING RPC-AREA\n    DISPLAY 'AFTER'\n");
    let (code, out, messages) = p.run_both_source(&[], TRANSACTIONS, &source);
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    let line = source.lines().position(|l| l.contains("CALL WS-NAME")).unwrap() + 1;
    assert!(messages.contains(&format!("main.cbl:{line}:12: {text}")), "{messages}");
    // With RETURNING, the refused program comes before the UCA040 check of the API.
    source = program("    MOVE 'CBLDCADT' TO WS-NAME\n    CALL WS-NAME USING RPC-AREA RETURNING WS-RET\n    DISPLAY 'AFTER'\n")
        .replace("       01 WS-NAME PIC X(8) VALUE SPACES.\n", "       01 WS-NAME PIC X(8) VALUE SPACES.\n       01 WS-RET PIC X(2) VALUE SPACES.\n");
    let (code, out, messages) = p.run_both_source(&[], TRANSACTIONS, &source);
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert!(messages.contains(text) && !messages.contains("UCA040") && !messages.contains("RETURNING"), "{messages}");
    // Without [opentp1] the CALL is unknown, as today.
    let source = program("    CALL 'CBLDCRPC' USING RPC-AREA\n    DISPLAY 'AFTER'\n");
    let (code, out, messages) = p.run_both_source(&[], "format = 1\n", &source);
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert!(messages.contains("there is no program \"CBLDCRPC\"") || messages.contains("no program"), "{messages}");
}

/// OTP-113: before the run, mq refused comes first, then opentp1 refused (EBCDIC, then literals),
/// then `Files::new` (no file in S1), then the mq client open, then text checks; for non-S1 the D2
/// refusal follows the mq refusal or open and precedes the EBCDIC text check, and no file is read.
#[test]
fn compiled_opentp1_pre_run_order_mq_pcbl0027() {
    let p = Place::new("compiled-order");
    let mq = "format = 1\n[mq]\nmode = \"ibm-mq\"\n";
    let both = format!("{mq}[opentp1]\natomic-update = true\n");
    let mqsub = "    CALL 'MQSUB' USING RPC-AREA\n";
    // mq refused before opentp1 EBCDIC.
    let source = format!("      $SET CHARSET\"EBCDIC\"\n{}", program(mqsub));
    let (code, out, messages) = p.run_both_source(&[], &both, &source);
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert!(messages.contains("CALL 'MQSUB'") && !messages.contains("EBCDIC"), "{messages}");
    // mq refused before an opentp1 literal refused call.
    let source = program(&format!("{mqsub}    CALL 'CBLDCADT' USING RPC-AREA\n"));
    let (code, out, messages) = p.run_both_source(&[], &both, &source);
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert!(messages.contains("CALL 'MQSUB'") && !messages.contains("CBLDCADT"), "{messages}");
    // opentp1 EBCDIC after no mq refusal, before the mq client open.
    let source = format!("      $SET CHARSET\"EBCDIC\"\n{}", program(&rpc1("OPEN", "OPEN")));
    let (code, out, messages) = p.run_both_source(&[], &both, &source);
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert!(messages.contains("in a run unit whose data are EBCDIC"), "{messages}");
    // opentp1 literal refused after no mq refusal, before the mq client open.
    let source = program("    CALL 'CBLDCADT' USING RPC-AREA\n");
    let (code, out, messages) = p.run_both_source(&[], &both, &source);
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert!(messages.contains("CALL 'CBLDCADT' of OpenTP1"), "{messages}");
    // A non-S1 description with an mq refused call: mq refused comes before D2.
    let source = program(mqsub);
    let description = format!("{mq}[opentp1]\nrequests = []\n");
    let (code, out, messages) = p.run_both_source(&[], &description, &source);
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert!(messages.contains("CALL 'MQSUB'"), "{messages}");
    // A non-S1 description with a valid [mq]: the mq client open comes before D2 (or fails first).
    p.write("main.cbl", &program(&rpc1("OPEN", "OPEN")));
    let Some(_b) = p.compile_both(&[], &["main.cbl"]) else { return };
    p.write("in.toml", &description);
    let (code, out, messages) = p.run_compiled();
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    let is_d2 = messages.contains(NOT_SINGLE);
    let is_mq = messages.contains("the mode \"ibm-mq\" of [mq]");
    assert!(is_d2 || is_mq, "{messages}");
    assert!(!messages.contains("EBCDIC") && !messages.contains("CBLDCADT"), "{messages}");
    // A non-S1 description with a DAM or TAM file which is missing: D2, not a file error, and no read.
    for file in [
        "[[opentp1.dam]]\nname = \"A\"\nfile = \"NONE.dam\"\nblock-length = 504\n",
        "[[opentp1.tam]]\nname = \"T\"\nfile = \"NONE.tam\"\nrecord-length = 10\nkey-length = 4\nkey-offset = 0\nrecords = 1\nindex = \"tree\"\n",
    ] {
        p.write("in.toml", &format!("format = 1\n[opentp1]\natomic-update = true\n{file}"));
        let (code, out, messages) = p.run_compiled();
        assert_eq!((code, out.as_str()), (3, ""), "{messages}");
        assert!(messages.contains(NOT_SINGLE) && !messages.contains("cannot read"), "{messages}");
    }
    // D2 precedes texts_in_ebcdic: EBCDIC program, non-S1 description with a `parm` which is not ASCII.
    let source = format!("      $SET CHARSET\"EBCDIC\"\n{}", program(&rpc1("OPEN", "OPEN")));
    p.write("main.cbl", &source);
    let Some(_b) = p.compile_both(&[], &["main.cbl"]) else { return };
    p.write("in.toml", "format = 1\nparm = \"Ä\"\n[opentp1]\nrequests = []\n");
    let (code, out, messages) = p.run_compiled();
    assert_eq!((code, out.as_str()), (3, ""), "{messages}");
    assert!(messages.contains(NOT_SINGLE) && !messages.contains("only ASCII is converted"), "{messages}");
}

/// OTP-114, OTP-120, OTP-115: the single-process procedures of the run tests run both ways, with
/// equal output, messages, exit status and CALL position; the points UTP001-005 at every level.
#[test]
fn compiled_opentp1_matches_run_pcbl0114_pcbl0124_pcbl0034_pcbl0139_pcbl0069_pcbl0073_pcbl0063() {
    let p = Place::new("compiled-matches");
    let (description, procedure) = chained_rpc_case();
    let (code, out, messages) = p.run_both(&description, &procedure);
    assert_eq!(code, 0, "{messages}");
    assert!(!out.is_empty());
    let (description, procedure, expected) = rollback_case();
    let (code, out, messages) = p.run_both(&description, &procedure);
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
    for (description, procedure) in [
        (SERVICES, rpc_and_complete_procedure()),
        (TRANSACTIONS, transactions_and_locks_procedure()),
        (TRANSACTIONS, message_log_procedure()),
        (TRANSACTIONS, user_journal_procedure()),
    ] {
        let (code, out, messages) = p.run_both(description, &procedure);
        assert_eq!(code, 0, "{messages}");
        assert!(!out.is_empty());
    }
    // The message log and the user journal go to stderr in the same bytes and order as run writes them.
    let (_, _, messages) = p.run_both(TRANSACTIONS, &message_log_procedure());
    assert_eq!(messages.lines().filter(|l| l.starts_with("KFCA")).collect::<Vec<_>>(), ["KFCA05201-I S1: HELLO", "KFCA05201-I S1: AB"], "{messages}");
    let (_, _, messages) = p.run_both(TRANSACTIONS, &user_journal_procedure());
    let journal: Vec<&str> = messages.lines().filter_map(|l| l.strip_prefix("OpenTP1: user journal, UJ code ")).collect();
    assert_eq!(journal.len(), 5, "{messages}");
    // Refusals at the call, UTP001-005 at the default and at both other levels.
    for (description, first, call, text) in refused_at_the_call_cases() {
        let (code, out, messages) = p.run_both(&description, &format!("{first}    DISPLAY 'BEFORE'\n{call}    DISPLAY 'AFTER'\n"));
        assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains(text), "{text}:\n{code} {out} {messages}");
    }
    for (code_name, description, first, call, place) in point_cases() {
        let point = cobaltite_rules::unspecified::registry().point(&code_name).unwrap();
        for (level, asked) in [("", ""), ("unguaranteed", "; unguaranteed was asked, but no choice is recorded"), ("measured", "; measured was asked, but no source may be measured for OPENTP1")] {
            let rule = format!("{code_name}={level}");
            let options: Vec<&str> = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
            let (exit, out, messages) = p.run_both_with(&options, &description, &format!("{first}    DISPLAY 'BEFORE'\n{call}    DISPLAY 'AFTER'\n"));
            assert!(exit != 0 && out.ends_with("BEFORE\n"), "{place} {level}:\n{exit} {out}\n{messages}");
            assert!(messages.contains(&format!("{place} ({code_name} {}, {}: ", point.name, point.class)) && messages.contains(&format!("web searches){asked}; no level accepts it")), "{place} {level}:\n{messages}");
        }
    }
}

/// OTP-116: the policy of the points is that of the calling program's file, not program 0's, with
/// a project override of the level and `--unspecified`.
#[test]
fn compiled_opentp1_policy_is_the_callers_utp001_utp005_utp024_utp025() {
    let p = Place::new("compiled-policy");
    // The code, what the program does before the call (`open`: CBLDCRPC('OPEN    ')), and the call.
    let cases: [(&str, &str, String); 4] = [
        ("UTP001", "", trn("BEGIN", "BEGIN")),
        ("UTP005", "", "    CALL 'CBLDCRPC' USING SHORT\n".into()),
        ("UTP024", "    MOVE 'OPEN    ' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA\n", format!("{}{}", trn("INFO", "INFO"), xopen::tx("TXOPEN"))),
        ("UTP025", "    MOVE 'OPEN    ' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA\n", format!("{}{}", xopen::tx("TXBEGIN"), xopen::tx("TXOPEN"))),
    ];
    let clear = xopen::CLEAR;
    for (code, before, call) in cases {
        for (first, below) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
            for is_main in [true, false] {
                let (main_proc, sub_proc) = match is_main {
                    true => (format!("{clear}{before}{call}    DISPLAY 'AFTER'\n"), "    CONTINUE.\n".to_string()),
                    false => (format!("{clear}{before}    CALL 'SUB'\n    DISPLAY 'AFTER'\n"), format!("{clear}{call}    CONTINUE.\n")),
                };
                p.write("in.toml", TRANSACTIONS);
                p.write("main.cbl", &xopen::with_x_areas(program(&main_proc)));
                p.write("service.cbl", &xopen::with_x_areas(program_named("SUB", &sub_proc)));
                p.write("cobaltite.toml", &levels_of_two_files(code, first, below));
                let run = shown(p.command(&["run", "--project", ".", "--input", "in.toml", "main.cbl", "service.cbl"]).output().unwrap());
                let Some(_binary) = p.compile_cmd(&["compile", "--project", ".", "main.cbl", "service.cbl"]) else { return };
                let compiled = p.run_compiled();
                let what = format!("{code} {first}/{below} {}", if is_main { "main" } else { "sub" });
                assert_eq!((run.0, &run.1), (compiled.0, &compiled.1), "{what}: run {}\ncompiled {}", run.2, compiled.2);
                assert_eq!(p.without_assumed(&run.2), p.without_assumed(&compiled.2), "{what}: run {}\ncompiled {}", run.2, compiled.2);
                assert!(run.0 != 0 && run.2.contains(&format!("({code} ")), "{what}: {}", run.2);
                let caller = if is_main { first } else { below };
                assert_eq!(run.2.contains("unguaranteed was asked"), caller == "unguaranteed", "{what}: {}", run.2);
            }
        }
    }
    // UTP024 and UTP025 at the default level and at --unspecified measured/unguaranteed: no level accepts them.
    p.write("in.toml", TRANSACTIONS);
    for (code_name, call, expected) in [
        ("UTP024", format!("{}{}", trn("INFO", "INFO"), xopen::tx("TXOPEN")), "OPEN 00000\nINFO 00000\n"),
        ("UTP025", format!("{}{}", xopen::tx("TXBEGIN"), xopen::tx("TXOPEN")), "OPEN 00000\nTXBEGIN +000\n"),
    ] {
        let source = xopen::with_x_areas(program(&format!("{clear}{}{call}    DISPLAY 'AFTER'\n", rpc1("OPEN", "OPEN"))));
        let point = cobaltite_rules::unspecified::registry().point(code_name).unwrap();
        for (level, asked) in [("", ""), ("unguaranteed", "; unguaranteed was asked, but no choice is recorded"), ("measured", "; measured was asked, but no source may be measured for OPENTP1")] {
            let rule = format!("{code_name}={level}");
            let options: Vec<&str> = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
            let (exit, out, messages) = p.run_both_source(&options, TRANSACTIONS, &source);
            assert!(exit != 0 && out == expected, "{code_name} {level}: {exit} {out}\n{messages}");
            assert!(messages.contains(&format!("({code_name} {}, {}: ", point.name, point.class)) && messages.contains(&format!("web searches){asked}; no level accepts it")), "{code_name} {level}:\n{messages}");
        }
    }
}

/// OTP-118, OTP-119, OTP-125: S1 without files of the host: missing `dam`/`tam`/`mcf-messages`/
/// `requests` keys, `dam = []`/`tam = []`, CBLDCMCF OPEN/CLOSE statuses, TX without the attribute
/// and described TPCALL with TPTRAN and TPNOTRAN, equal to `run`.
#[test]
fn compiled_opentp1_no_file_calls_match_run_pcbl0039_pcbl0132_pcbl0077_pcbl0081_pcbl0129() {
    let p = Place::new("compiled-nofile");
    let area = "       01 MCF-CALL.\n       02 MC-CODE PIC X(8) VALUE SPACES.\n       02 MC-STATUS PIC X(5) VALUE SPACES.\n       02 FILLER PIC X(3) VALUE SPACES.\n       02 MC-C PIC S9(9) COMP VALUE ZERO.\n       02 MC-D PIC X(12) VALUE LOW-VALUE.\n";
    // Missing keys: refused at the call, as run.
    for (call, text) in [
        (dam("OPEN", "BN", &[], "DAM OPEN"), "needs the DAM files of the system, which the description of the input does not tell: [[opentp1.dam]], or dam = []"),
        (get("FCHR", "", "K001", "TAM"), "needs the TAM tables of the system, which the description of the input does not tell: [[opentp1.tam]], or tam = []"),
    ] {
        let (code, out, messages) = p.run_both(TRANSACTIONS, &format!("{}    DISPLAY 'BEFORE'\n{call}", rpc1("OPEN", "OPEN")));
        assert!(code != 0 && out.ends_with("OPEN 00000\nBEFORE\n"), "{text}:\n{code} {out} {messages}");
        assert!(messages.contains(text), "{text}:\n{messages}");
    }
    // CBLDCMCF('MAINLOOP') without mcf-messages, and CBLDCRSV('MAINLOOP') without requests.
    let source = program("    DISPLAY 'BEFORE'\n    MOVE 'OPEN    ' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA\n    MOVE 'OPEN    ' TO MC-CODE\n    CALL 'CBLDCMCF' USING MCF-CALL\n    MOVE 'MAINLOOP' TO MC-CODE\n    CALL 'CBLDCMCF' USING MCF-CALL\n")
        .replace("       PROCEDURE DIVISION.\n", &format!("{area}       PROCEDURE DIVISION.\n"));
    let (code, out, messages) = p.run_both_source(&[], TRANSACTIONS, &source);
    assert!(code != 0 && out == "BEFORE\n", "{code} {out}\n{messages}");
    assert!(messages.contains("CALL 'CBLDCMCF' with the request code 'MAINLOOP' (PCBL0081) gets the messages of [[opentp1.mcf-messages]]"), "{messages}");
    let (code, out, messages) = p.run_both(TRANSACTIONS, &format!("{}    DISPLAY 'BEFORE'\n{MAINLOOP}", rpc1("OPEN", "OPEN")));
    assert!(code != 0 && out == "OPEN 00000\nBEFORE\n", "{code} {out}\n{messages}");
    assert!(messages.contains("CALL 'CBLDCRSV' with the request code 'MAINLOOP' (PCBL0129) gets the service requests of [[opentp1.requests]]"), "{messages}");
    // dam = [] and tam = []: the calls run with run's statuses, no host file.
    let procedure = [rpc1("OPEN", "OPEN"), dam("OPEN", "BN", &[], "DAM OPEN"), get("FCHR", "", "K001", "TAM")].concat();
    let (code, out, messages) = p.run_both(&format!("{TRANSACTIONS}dam = []\ntam = []\n"), &procedure);
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\nDAM OPEN 01601\nTAM 01710 [          ]\n"), "{messages}");
    // The other keys which touch no file of the host leave the description single-process (OTP-108).
    let options = format!(
        "{TRANSACTIONS}dam = []\ntam = []\njnl-max-datasize = 32010\ndam-update-block = 4\ndam-update-block-over = \"flush\"\ndam-transaction-access = \"global\"\ntam-cbl-level = 1\nall-linked = false\n"
    );
    let (code, out, messages) = p.run_both(&options, &rpc1("OPEN", "OPEN"));
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\n"), "{messages}");
    // CBLDCMCF OPEN, OPEN again, data name D not LOW-VALUE, CLOSE, and CLOSE again (UTP030), without MCF keys.
    let procedure = [
        rpc1("OPEN", "OPEN"),
        "    MOVE 'OPEN    ' TO MC-CODE\n    CALL 'CBLDCMCF' USING MCF-CALL\n    DISPLAY 'MCF OPEN ' MC-STATUS\n".into(),
        "    CALL 'CBLDCMCF' USING MCF-CALL\n    DISPLAY 'MCF OPEN AGAIN ' MC-STATUS\n".into(),
        "    MOVE 1 TO MC-C\n".into(),
        "    CALL 'CBLDCMCF' USING MCF-CALL\n    DISPLAY 'MCF C ' MC-STATUS\n".into(),
        "    MOVE 0 TO MC-C\n    MOVE 'X' TO MC-D(1:1)\n".into(),
        "    CALL 'CBLDCMCF' USING MCF-CALL\n    DISPLAY 'MCF D ' MC-STATUS\n".into(),
        "    MOVE LOW-VALUE TO MC-D\n    MOVE 'XX' TO MC-CODE\n".into(),
        "    CALL 'CBLDCMCF' USING MCF-CALL\n    DISPLAY 'MCF CODE ' MC-STATUS\n".into(),
        "    MOVE 'CLOSE   ' TO MC-CODE\n".into(),
        "    CALL 'CBLDCMCF' USING MCF-CALL\n    DISPLAY 'MCF CLOSE ' MC-STATUS\n".into(),
        "    CALL 'CBLDCMCF' USING MCF-CALL\n    DISPLAY 'MCF CLOSE AGAIN ' MC-STATUS\n".into(),
    ]
    .concat();
    let source = program(&procedure).replace("       PROCEDURE DIVISION.\n", &format!("{area}       PROCEDURE DIVISION.\n"));
    let (code, out, messages) = p.run_both_source(&[], TRANSACTIONS, &source);
    assert!(code != 0 && out == "OPEN 00000\nMCF OPEN 00000\nMCF OPEN AGAIN 70901\nMCF C 70900\nMCF D 72016\nMCF CODE 72028\nMCF CLOSE 00000\n", "{code} {out}\n{messages}");
    assert!(messages.contains("UTP030"), "{messages}");
}

/// OTP-125, OTP-087, OTP-084, OTP-085: the calls of TX and the described TPCALL of the S1 base
/// run compiled as `run` does.
#[test]
fn compiled_opentp1_xatmi_tx_matches_run_pcbl0168_pcbl0179_pcbl0182_pcbl0183() {
    let p = Place::new("compiled-xatmi");
    let (code, out, messages) = p.run_x_both(&[], TRANSACTIONS, &xopen::tx_calls_procedure(), &[]);
    assert_eq!(code, 0, "{messages}");
    assert!(out.contains("TXBEGIN +000") && out.contains("TXCOMMIT +000"), "{out}\n{messages}");
    let (description, procedure) = xopen::tpcall_case();
    let (code, out, messages) = p.run_x_both(&[], &description, &procedure, &[]);
    assert_eq!(code, 0, "{messages}");
    assert!(out.contains("GREET +000 +007 +005 0 [HELLO-----]"), "{out}\n{messages}");
    // TX without the attribute, and described TPCALL with TPTRAN to a group without it, and TPNOTRAN.
    let description = "format = 1\n[opentp1]\natomic-update = false\ntrn-expiration-time = 180\n\
        [[opentp1.xatmi-services]]\ngroup = \"XG\"\nname = \"NOATTR\"\naccepts = [\"ALL\"]\nanswer = \"OK\"\natomic-update = false\n";
    let procedure = [
        xopen::tx("TXOPEN"),
        rpc1("OPEN", "OPEN"),
        xopen::tx("TXBEGIN"),
        xopen::tx("TXOPEN"),
        xopen::inform(),
        xopen::tx("TXBEGIN"),
        xopen::tx("TXCOMMIT"),
        xopen::tx("TXROLLBACK"),
        xopen::tx("TXBEGIN"),
        xopen::send("X_OCTET", "", 5),
        xopen::tpcall("NOATTR", "NOATTR"),
        "    MOVE 1 TO TPTRAN-FLAG\n".into(),
        xopen::tpcall("NOATTR", "NOATTR NOTRAN"),
        "    MOVE 0 TO TPTRAN-FLAG\n".into(),
        xopen::inform(),
        xopen::tx("TXCLOSE"),
        rpc1("CLOSE", "CLOSE"),
    ]
    .concat();
    let (code, out, messages) = p.run_x_both(&[], description, &procedure, &[]);
    assert_eq!(code, 0, "{messages}");
    assert!(out.contains("NOATTR +014"), "{out}\n{messages}");
    assert!(out.contains("NOATTR NOTRAN +000"), "{out}\n{messages}");
    assert!(out.contains("TXINFORM +000 -001 +000 +180 0"), "{out}\n{messages}");
    // EXEC SQL in the run (not executed) makes the database a resource manager of the transaction.
    let sql = format!("{}{}    DISPLAY 'BEFORE'\n{}    IF RPC-C = 9\n        EXEC SQL COMMIT END-EXEC\n    END-IF\n", rpc1("OPEN", "OPEN"), trn("BEGIN", "BEGIN"), trn("C-COMMIT", "C-COMMIT"));
    let (code, out, messages) = p.run_both(TRANSACTIONS, &sql);
    let text = "not supported: CALL 'CBLDCTRN' with the request code 'C-COMMIT' (PCBL0140) in a run with EXEC SQL, whose database would be a resource manager of the transaction";
    assert!(code != 0 && out.ends_with("BEFORE\n") && messages.contains(text), "{code} {out}\n{messages}");
}

/// ANL-065: a service program of OpenTP1 whose parameter has ANY LENGTH is refused where the service would start.
#[test]
fn any_length_service_program_refused() {
    let p = Place::new("any-length-service");
    let svc = fixed(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(4).\nLINKAGE SECTION.\n\
         01 L-IN PIC X(20).\n01 L-LEN PIC S9(9) COMP.\n01 P PIC X ANY LENGTH.\n01 L-ROOM PIC S9(9) COMP.\n\
         PROCEDURE DIVISION USING L-IN L-LEN P L-ROOM.\n    DISPLAY 'IN'\n    GOBACK.\n",
    );
    let description = programs(&[("G", "SV", "S")]);
    let procedure = format!("    MOVE 'SV' TO RPC-SERVICE\n    MOVE 'G' TO RPC-GROUP\n{}    {}", rpc1("OPEN", "OPEN"), rpc("CALL", "CALL"));
    let (code, out, messages) = p.run_programs(&[], &description, &procedure, &[svc]);
    assert!(code != 0 && !out.contains("CALL") && !out.contains("IN"), "{code} {out}\n{messages}");
    assert!(messages.contains("calls S, whose parameter P has ANY LENGTH, which is only for a CALL from COBOL (HRLHLHPDF403)"), "{messages}");
}

/// CHK-136, 137 and 148: before OPEN the CALL does not come to its second argument, whose subscript is 0. While some bytes of new memory are not known,
/// or of the storage of the argument undefined, each argument has to be there, as an argument which is filled can move another one, and nothing looks at that then.
#[test]
fn arguments_are_looked_for_only_while_some_bytes_are_not_known_pcbl0114_hrclrhcall1b() {
    let p = Place::new("arguments");
    p.write("in.toml", "format = 1\nenvironment = { \"NOPE_X\" = false }\n[opentp1]\n");
    let undefined = "    MOVE 'NOPE_X' TO VN\n    ACCEPT UB(3) FROM ENVIRONMENT VN\n";
    let not_known = "    CALL 'CBL_ALLOC_MEM' USING PT BY VALUE 100 0 RETURNING S4\n";
    for (before, expected, told) in [("", "BEFORE\n00302\nAFTER\n", ""), (not_known, "BEFORE\n", "a subscript of UB is 0"), (undefined, "BEFORE\n", "a subscript of UB is 0")] {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\n01 PT POINTER.\n01 S4 PIC 9(9) COMP-5.\n01 VN PIC X(6).\n\
             01 UA.\n   03 A1 PIC X(8) VALUE 'CALL'.\n   03 A2 PIC X(5).\n   03 FILLER PIC X(3).\n   03 A3 PIC X(200) VALUE LOW-VALUE.\n01 UBG.\n   03 UB PIC X(40) OCCURS 3.\n01 UC PIC X(40).\n\
             PROCEDURE DIVISION.\n    DISPLAY 'BEFORE'\n{before}    CALL 'CBLDCRPC' USING UA UB(K) UC\n    DISPLAY A2\n    DISPLAY 'AFTER'\n    STOP RUN.\n"
        );
        p.write("main.cbl", &fixed(&source));
        let (code, out, messages) = shown(p.command(&RUN).output().unwrap());
        assert_eq!((code == 0, out.as_str()), (told.is_empty(), expected), "{messages}");
        assert!(messages.contains(told), "{messages}");
    }
}

/// CHK-095: before a service program puts something into the area for its answer, a subscript which a statement changes is that of its turn.
#[test]
fn a_receiver_of_a_service_program_has_its_turn_pcbl0030() {
    let p = Place::new("turn");
    let table = "       01 N PIC 9(4) VALUE 0.\n       01 EG.\n          02 E PIC 9 OCCURS 3 VALUE 1.\n";
    let turn = service("TURNPGM", &format!("    ADD 1 TO N E(N)\n    DISPLAY N ' ' EG\n{OK}")).replace("       01 N PIC 9(4) VALUE 0.\n", table);
    assert!(turn.contains("OCCURS 3 VALUE 1"), "{turn}");
    let (code, out, messages) = p.run_programs(&[], &programs(&[("G", "TURN", "TURNPGM")]), &[rpc1("OPEN", "OPEN"), call("G", "TURN", 0, 10, "TURN")].concat(), &[turn]);
    assert_eq!((code, out.as_str()), (0, "OPEN 00000\n0001 211\nTURN 00000\n  0002 [OK        ]\n"), "{messages}");
}

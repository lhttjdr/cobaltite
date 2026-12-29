//! CBLDCMCF on TP1/NET/TCP/IP: the message calls of OpenTP1 which `cobaltite run` executes with
//! `[opentp1]` (CBLDCMCF OPEN, CLOSE, MAINLOOP, RECEIVE, SEND, REPLY, COMMIT, ROLLBACK, CONTEND,
//! TEMPGET, TEMPPUT), the MHP service programs, and the refusals with their pages.
//!
//! The pages are those of OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編 3000-3-D55-A0
//! (2024-04), PCBL0074 to PCBL0105, and of OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編
//! 3000-3-D70-50 (2024-04), TCPI0068 to TCPI0086.

use cobaltite_rules::unspecified::registry;

use super::xopen::{inform, send, tpcall, tx, tx_set, unchanged, with_x_areas, CLEAR};
use super::{fixed, shown, Place, RUN};

const MCF_AREAS: &str = "\
01 RPC-AREA.
   02 RPC-CODE PIC X(8) VALUE SPACES.
   02 RPC-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 RPC-C PIC S9(9) COMP VALUE ZERO.
   02 RPC-D PIC S9(9) COMP VALUE ZERO.
   02 RPC-SERVICE PIC X(32) VALUE SPACES.
   02 RPC-GROUP PIC X(32) VALUE SPACES.
01 RPC-IN.
   02 IN-LEN PIC S9(9) COMP VALUE 1.
   02 IN-DATA PIC X(10) VALUE 'A'.
01 RPC-OUT.
   02 OUT-LEN PIC S9(9) COMP VALUE 10.
   02 OUT-DATA PIC X(10) VALUE SPACES.
01 TRN-AREA.
   02 TRN-CODE PIC X(8) VALUE SPACES.
   02 TRN-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(1) VALUE SPACES.
   02 TRN-D PIC S9(4) COMP VALUE ZERO.
01 MCF-ONE.
   02 ON-CODE PIC X(8) VALUE SPACES.
   02 ON-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 ON-C PIC X(16) VALUE LOW-VALUE.
01 MCF-OPEN-CLOSE.
   02 OC-CODE PIC X(8) VALUE SPACES.
   02 OC-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 OC-C PIC S9(9) COMP VALUE ZERO.
   02 OC-D PIC X(12) VALUE LOW-VALUE.
01 MCF-ROLLBACK.
   02 RB-CODE PIC X(8) VALUE 'ROLLBACK'.
   02 RB-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 RB-C PIC X(4) VALUE 'RTN '.
   02 RB-D PIC X(12) VALUE LOW-VALUE.
01 MCF-AREA.
   02 MF-CODE PIC X(8) VALUE SPACES.
   02 MF-STATUS PIC X(5) VALUE SPACES.
   02 FILLER PIC X(3) VALUE SPACES.
   02 MF-C4 PIC X(4) VALUE 'FRST'.
   02 MF-D4 PIC X(4) VALUE SPACES.
   02 MF-DATE PIC 9(8) VALUE ZERO.
   02 MF-TIME PIC 9(8) VALUE ZERO.
   02 MF-G PIC S9(9) COMP VALUE 1024.
   02 MF-H PIC X(4) VALUE SPACES.
   02 MF-I PIC X(4) VALUE SPACES.
   02 MF-J PIC X(4) VALUE SPACES.
   02 MF-K PIC X(4) VALUE SPACES.
   02 MF-L PIC X(8) VALUE SPACES.
   02 MF-M1 PIC X(4) VALUE SPACES.
   02 MF-M2 PIC X(8) VALUE SPACES.
   02 MF-M3 PIC X(4) VALUE SPACES.
   02 MF-M4 PIC S9(9) COMP VALUE ZERO.
   02 MF-M5 PIC S9(9) COMP VALUE ZERO.
   02 MF-M6 PIC X(1) VALUE SPACE.
   02 MF-M7 PIC X(1) VALUE '1'.
   02 MF-N PIC X(14) VALUE LOW-VALUE.
01 MCF-ID2.
   02 M2-O PIC X(4) VALUE SPACES.
   02 M2-P PIC X(8) VALUE SPACES.
   02 M2-Q PIC X(8) VALUE SPACES.
   02 M2-R PIC X(8) VALUE SPACES.
   02 M2-T PIC X(28) VALUE LOW-VALUE.
01 MCF-ID3.
   02 M3-U PIC 9(9) COMP VALUE ZERO.
   02 M3-V PIC X(8) VALUE LOW-VALUE.
   02 M3-W PIC X(1016) VALUE SPACES.
01 MCF-ID3-F2.
   02 M3F-U PIC 9(4) COMP VALUE ZERO.
   02 M3F-V PIC X(2) VALUE LOW-VALUE.
   02 M3F-W PIC X(1020) VALUE SPACES.
01 MCF-ID3-F2-RAW REDEFINES MCF-ID3-F2.
   02 M3F-U-RAW PIC X(2).
   02 FILLER PIC X(1022).
01 MCF-BIG.
   02 MB-U PIC 9(9) COMP VALUE ZERO.
   02 MB-V PIC X(8) VALUE LOW-VALUE.
   02 MB-W PIC X(40000) VALUE SPACES.
01 MCF-TGET.
   02 TG-T PIC 9(9) COMP VALUE ZERO.
   02 TG-U PIC X(8) VALUE LOW-VALUE.
   02 TG-V PIC X(100) VALUE SPACES.
01 MCF-TPUT.
   02 TP-T PIC 9(9) COMP VALUE ZERO.
   02 TP-U PIC X(8) VALUE LOW-VALUE.
   02 TP-V PIC X(100) VALUE SPACES.
01 MCF-TGET-F2.
   02 TGF-T PIC 9(4) COMP VALUE ZERO.
   02 TGF-U PIC X(4) VALUE LOW-VALUE.
   02 TGF-V PIC X(100) VALUE SPACES.
01 MCF-TPUT-F2.
   02 TPF-T PIC 9(4) COMP VALUE ZERO.
   02 TPF-U PIC X(4) VALUE LOW-VALUE.
   02 TPF-V PIC X(100) VALUE SPACES.
01 SHOW-LEN PIC 9(4).
01 SHORT PIC X(4) VALUE SPACES.
01 SHORT16 PIC X(16) VALUE SPACES.
";

/// The areas of the X/Open calls are there only in a program which uses them.
fn with_x(procedure: &str, program: String) -> String {
    if procedure.contains(CLEAR) { with_x_areas(program) } else { program }
}

fn mhp_main(procedure: &str) -> String {
    with_x(procedure, fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MHPMAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{MCF_AREAS}PROCEDURE DIVISION.\n{procedure}    STOP RUN.\n")))
}

fn mhp_service(name: &str, procedure: &str) -> String {
    with_x(procedure, fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{MCF_AREAS}PROCEDURE DIVISION.\n{procedure}    EXIT PROGRAM.\n")))
}

fn mhp_service_params(name: &str, procedure: &str) -> String {
    fixed(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{MCF_AREAS}LINKAGE SECTION.\n01 P PIC X.\nPROCEDURE DIVISION USING P.\n{procedure}    EXIT PROGRAM.\n"))
}

/// Runs `main.cbl` and the service programs, each in a file of its own.
fn run_mcf(p: &Place, options: &[&str], description: &str, main: &str, services: &[(&str, String)]) -> (i32, String, String) {
    p.write("in.toml", description);
    p.write("main.cbl", &mhp_main(main));
    let names: Vec<String> = services.iter().enumerate().map(|(i, _)| format!("s{i}.cbl")).collect();
    for (file, (_, text)) in names.iter().zip(services) {
        p.write(file, text);
    }
    let arguments: Vec<&str> = RUN[..1].iter().chain(options).chain(&RUN[1..]).copied().chain(names.iter().map(String::as_str)).collect();
    shown(p.command(&arguments).output().unwrap())
}

fn run_with(p: &Place, options: &[&str], description: &str, main: &str, services: &[(&str, &str)]) -> (i32, String, String) {
    let own: Vec<(&str, String)> = services.iter().map(|(n, procedure)| (*n, mhp_service(n, procedure))).collect();
    run_mcf(p, options, description, main, &own)
}

fn desc(extra: &str) -> String {
    desc_with("", extra)
}

/// The system of these tests has no MHP for an MCF event.
fn desc_with(top: &str, extra: &str) -> String {
    format!("format = 1\n{top}[opentp1]\natomic-update = true\nmcf-events = []\n{extra}")
}

fn term(name: &str, rest: &str) -> String {
    format!("[[opentp1.mcf-terminals]]\nname = \"{name}\"\n{rest}")
}

fn app(name: &str, program: &str, kind: &str, rest: &str) -> String {
    format!("[[opentp1.mcf-applications]]\nname = \"{name}\"\nprogram = \"{program}\"\ntype = \"{kind}\"\n{rest}")
}

fn msg(application: &str, terminal: &str, data: &str, rest: &str) -> String {
    format!("[[opentp1.mcf-messages]]\napplication = \"{application}\"\nterminal = \"{terminal}\"\ndata = \"{data}\"\n{rest}")
}

const RECV: &str = "    MOVE 'RECEIVE ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
";

/// CBLDCRPC OPEN, CBLDCMCF OPEN (PCBL0082), MAINLOOP (PCBL0081), CLOSE (PCBL0077) and RPC CLOSE.
fn main_round(displays: bool) -> String {
    format!(
        "    MOVE 'OPEN    ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    MOVE 'OPEN    ' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
{d1}    MOVE 'MAINLOOP' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
{d2}    MOVE 'CLOSE   ' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    MOVE 'CLOSE   ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
{d3}",
        d1 = if displays { "    DISPLAY 'MCF OPEN ' OC-STATUS\n" } else { "" },
        d2 = if displays { "    DISPLAY 'MCF LOOP ' ON-STATUS\n" } else { "" },
        d3 = if displays { "    DISPLAY 'MCF CLOSE ' OC-STATUS\n    DISPLAY 'RPC CLOSE ' RPC-STATUS\n" } else { "" },
    )
}

const REPLY_SETUP: &str = "    MOVE 'REPLY   ' TO MF-CODE
    MOVE SPACES TO MF-C4 MF-D4
    MOVE 0 TO MF-G
    MOVE 'EMI ' TO MF-H
    MOVE SPACES TO MF-I
    MOVE SPACES TO MF-J MF-K MF-L
    MOVE SPACES TO MF-M1 MF-M2 MF-M3
    MOVE 0 TO MF-M4 MF-M5
    MOVE SPACE TO MF-M6
    MOVE '1' TO MF-M7
    MOVE LOW-VALUE TO MF-N
    MOVE SPACES TO M2-O M2-P M2-Q M2-R
    MOVE LOW-VALUE TO M2-T
";
const SEND_SETUP: &str = "    MOVE 'SEND    ' TO MF-CODE
    MOVE SPACES TO MF-C4 MF-D4
    MOVE 0 TO MF-G
    MOVE 'EMI ' TO MF-H
    MOVE SPACES TO MF-I
    MOVE SPACES TO MF-J MF-K MF-L
    MOVE SPACES TO MF-M1 MF-M2 MF-M3
    MOVE 0 TO MF-M4 MF-M5
    MOVE SPACE TO MF-M6
    MOVE '1' TO MF-M7
    MOVE LOW-VALUE TO MF-N
    MOVE SPACES TO M2-O M2-P M2-Q M2-R
    MOVE LOW-VALUE TO M2-T
    MOVE 'OUT ' TO M2-O
";
/// The MHP service programs of mcf-messages are executed for each message in order (PCBL0031,
/// PCBL0081): RECEIVE on TCP/IP (TCPI0069) gives data W, its length U, terminal P, date E and
/// time F; REPLY (TCPI0071) and SEND (TCPI0073) put their segments to the messages of the run
/// when the MHP ends without rollback; an answer-type application which does not REPLY rolls its
/// transaction back and its segments are not sent (PROG0104, PROG0107).
#[test]
fn mhp_messages_and_reply_send_pcbl0029_pcbl0031_pcbl0077_pcbl0081_pcbl0082_tcpi0069_tcpi0071_tcpi0073() {
    let p = Place::new("mcf-hello");
    let description = desc(&format!(
        "{}{}{}{}{}",
        term("TERM1", "reply = true\n"),
        app("ANSWER", "SVANS", "ans", ""),
        app("NOTIFY", "SVNOANS", "noans", ""),
        msg("ANSWER", "TERM1", "HELLO", "date = \"20261228\"\ntime = \"12345600\"\n"),
        msg("NOTIFY", "TERM1", "WORLD", "date = \"20261229\"\ntime = \"01020300\"\n"),
    ));
    let ans = format!(
        "{RECV}    MOVE M3-U TO SHOW-LEN
    DISPLAY 'ANS RECV ' MF-STATUS ' ' SHOW-LEN
    DISPLAY 'ANS DATA [' M3-W(1:5) ']'
    DISPLAY 'ANS TERM [' M2-P ']'
    DISPLAY 'ANS DATE ' MF-DATE ' ' MF-TIME
{REPLY_SETUP}    MOVE 5 TO M3-U
    MOVE 'WORLD' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'ANS REPLY ' MF-STATUS
"
    );
    let noans = format!(
        "{RECV}    DISPLAY 'NOANS RECV ' MF-STATUS
{SEND_SETUP}    MOVE 'TERM1' TO M2-P
    MOVE 3 TO M3-U
    MOVE 'ABC' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'NOANS SEND ' MF-STATUS
"
    );
    let (code, out, messages) = run_with(&p, &[], &description, &main_round(true), &[("SVANS", &ans), ("SVNOANS", &noans)]);
    let expected = "MCF OPEN 00000\nANS RECV 00000 0005\nANS DATA [HELLO]\nANS TERM [TERM1   ]\nANS DATE 20261228 12345600\nANS REPLY 00000\nNOANS RECV 00000\nNOANS SEND 00000\nMCF LOOP 00000\nMCF CLOSE 00000\nRPC CLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    let lines: Vec<&str> = messages.lines().filter(|l| l.starts_with("OpenTP1: MCF")).collect();
    assert_eq!(lines, ["OpenTP1: MCF REPLY to TERM1, 5 bytes: WORLD", "OpenTP1: MCF SEND to TERM1, 3 bytes: ABC"], "{messages}");

    // An answer-type service without REPLY rolls back, so what SEND put out is not sent.
    let no_reply = format!(
        "{RECV}{SEND_SETUP}    MOVE 'TERM1' TO M2-P
    MOVE 3 TO M3-U
    MOVE 'ABC' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'SENT ' MF-STATUS
"
    );
    let one = desc(&format!("{}{}{}", term("TERM1", "reply = true\n"), app("ANSWER", "SVANS", "ans", ""), msg("ANSWER", "TERM1", "HELLO", "date = \"20261228\"\ntime = \"12345600\"\n")));
    let (code, out, messages) = run_with(&p, &[], &one, &main_round(true), &[("SVANS", &no_reply)]);
    assert_eq!((code, out.as_str()), (0, "MCF OPEN 00000\nSENT 00000\nMCF LOOP 00000\nMCF CLOSE 00000\nRPC CLOSE 00000\n"), "{messages}");
    assert!(!messages.contains("OpenTP1: MCF SEND"), "{messages}");
}

/// RECEIVE with the TCP/IP form (PCBL0083, TCPI0069): the first segment gives status 00000,
/// 72013 when the message is longer than data name G, 72036 when G is below 9 (format 1) or 5
/// (format 2), 72016 for D, N, T or M7, 72024 for O, 72025 for C; a second FRST gives 71000, SEG
/// after the single segment 71001, and after that 72000; SEG before FRST 72000. Format 2 has U
/// at 0 as 9(4) COMP and the segment at 4, and returns its length plus 4. Where the message has
/// no date or time, `now` of the description gives them (TCPI0069). The message date and time
/// themselves are used where given.
#[test]
fn receive_of_tcp_ip_pcbl0083_tcpi0069() {
    let p = Place::new("mcf-receive");
    let description = desc_with(
        "now = 2026-12-28T03:04:05+09:00\n",
        &format!(
            "{}{}{}{}{}{}{}{}{}",
            term("TERM1", "reply = true\n"),
            app("CUT", "SVCUT", "ans", ""),
            app("ANS", "SVANS", "ans", ""),
            app("F2", "SVF2", "ans", ""),
            app("F2CUT", "SVF2CUT", "ans", ""),
            msg("CUT", "TERM1", "ABCDEFGHIJKLMNOPQRST", "date = \"20260102\"\ntime = \"03040500\"\n"),
            msg("ANS", "TERM1", "HELLO", ""),
            msg("F2", "TERM1", "ABCDE", ""),
            msg("F2CUT", "TERM1", "ABCDE", ""),
        ),
    );
    let cut = format!(
        "    MOVE 'RECEIVE ' TO MF-CODE
    MOVE 'XXXX' TO MF-C4
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'C ' MF-STATUS
    MOVE 'FRST' TO MF-C4
    MOVE 'X   ' TO MF-D4
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'D ' MF-STATUS
    MOVE SPACES TO MF-D4
    MOVE 'X' TO MF-N(1:1)
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'N ' MF-STATUS
    MOVE LOW-VALUE TO MF-N
    MOVE 'X' TO M2-T(1:1)
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'T ' MF-STATUS
    MOVE LOW-VALUE TO M2-T
    MOVE '3' TO MF-M7
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'M7 ' MF-STATUS
    MOVE '1' TO MF-M7
    MOVE 'X   ' TO M2-O
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'O ' MF-STATUS
    MOVE SPACES TO M2-O
    MOVE 8 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'G8 ' MF-STATUS
    MOVE 10 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    MOVE M3-U TO SHOW-LEN
    DISPLAY 'CUT ' MF-STATUS ' ' SHOW-LEN ' [' M3-W(1:2) ']'
    MOVE SPACES TO M2-O
    MOVE 'FRST' TO MF-C4
    MOVE 1024 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'FRST AGAIN ' MF-STATUS
    MOVE 'SEG ' TO MF-C4
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'SEG ' MF-STATUS
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'SEG AGAIN ' MF-STATUS
"
    );
    let ans = format!(
        "    MOVE 'RECEIVE ' TO MF-CODE
    MOVE 'SEG ' TO MF-C4
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'SEG FIRST ' MF-STATUS
    MOVE 'FRST' TO MF-C4
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    MOVE M3-U TO SHOW-LEN
    DISPLAY 'ANS ' MF-STATUS ' ' SHOW-LEN
    DISPLAY 'ANS DATA [' M3-W(1:5) ']'
    DISPLAY 'ANS DATE ' MF-DATE ' ' MF-TIME
"
    );
    let f2 = format!(
        "    MOVE 'RECEIVE ' TO MF-CODE
    MOVE '2' TO MF-M7
    MOVE 1024 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3-F2
    MOVE M3F-U TO SHOW-LEN
    DISPLAY 'F2 ' MF-STATUS ' ' SHOW-LEN
    DISPLAY 'F2 DATA [' M3F-W(1:5) ']'
"
    );
    let f2cut = format!(
        "    MOVE 'RECEIVE ' TO MF-CODE
    MOVE '2' TO MF-M7
    MOVE 8 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3-F2
    MOVE M3F-U TO SHOW-LEN
    DISPLAY 'F2CUT ' MF-STATUS ' ' SHOW-LEN
    DISPLAY 'F2CUT DATA [' M3F-W(1:4) ']'
"
    );
    let (code, out, messages) = run_with(&p, &[], &description, &main_round(true), &[("SVCUT", &cut), ("SVANS", &ans), ("SVF2", &f2), ("SVF2CUT", &f2cut)]);
    let expected = "MCF OPEN 00000\nC 72025\nD 72016\nN 72016\nT 72016\nM7 72016\nO 72024\nG8 72036\nCUT 72013 0002 [AB]\nFRST AGAIN 71000\nSEG 71001\nSEG AGAIN 72000\nSEG FIRST 72000\nANS 00000 0005\nANS DATA [HELLO]\nANS DATE 20261228 03040500\nF2 00000 0009\nF2 DATA [ABCDE]\nF2CUT 72013 0008\nF2CUT DATA [ABCD]\nMCF LOOP 00000\nMCF CLOSE 00000\nRPC CLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}


/// SEND with the TCP/IP form (PCBL0088, TCPI0073): 00000 with a segment of 1 to 32000 bytes,
/// or to 1048576 with M4 = 16; 72000 before RECEIVE; 72001 for an unknown terminal; 72016 for
/// N, T, J, M1, M4 or M7 (also M7 = '2' with M4 = 16); 72017 K, 72019 M6, 72020 I, 72024 O,
/// 72026 H, 71002 above the limit, 72041 U 0 or negative (format 2: 0 to 4); format 2 has U at
/// 0 as 9(4) COMP with the length plus 4. What SEND puts out goes to the messages of the run.
#[test]
fn send_of_tcp_ip_pcbl0088_tcpi0073() {
    let p = Place::new("mcf-send");
    let description = desc_with("now = 2026-12-28T03:04:05+09:00\n", &format!("{}{}{}", term("TERM1", ""), app("SENDMAP", "SVNOANS", "noans", ""), msg("SENDMAP", "TERM1", "HELLO", "")));
    let call = |label: &str| format!("    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY '{label} ' MF-STATUS\n");
    let f2 = |label: &str| format!("    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3-F2\n    DISPLAY '{label} ' MF-STATUS\n");
    let big = |label: &str| format!("    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-BIG\n    DISPLAY '{label} ' MF-STATUS\n");
    let mut s = format!(
        "{SEND_SETUP}    MOVE 'TERM1' TO M2-P
    MOVE 5 TO M3-U
    MOVE 'HELLO' TO M3-W
{call}    MOVE 'RECEIVE ' TO MF-CODE
    MOVE 'FRST' TO MF-C4
    MOVE 1024 TO MF-G
    MOVE SPACES TO MF-H
    MOVE SPACES TO M2-O
    MOVE SPACES TO M2-P
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'RECV ' MF-STATUS
{SEND_SETUP}    MOVE 'TERM1' TO M2-P
    MOVE 5 TO M3-U
    MOVE 'HELLO' TO M3-W
",
        call = call("BEFORE")
    );
    let mut add = |setup: &str, label: &str, status: &str, restore: &str| {
        s += &format!("{setup}{}{restore}", call(label));
        assert!(!status.is_empty());
    };
    add("", "OK", "00000", "");
    add("    MOVE 'BAD ' TO MF-H\n", "H", "72026", "    MOVE 'EMI ' TO MF-H\n");
    add("    MOVE 'X   ' TO MF-I\n", "I", "72020", "    MOVE SPACES TO MF-I\n");
    add("    MOVE 'NOPE' TO MF-J\n", "J", "72016", "    MOVE SPACES TO MF-J\n");
    add("    MOVE 'BAD ' TO MF-K\n", "K", "72017", "    MOVE SPACES TO MF-K\n");
    add("    MOVE 'X   ' TO MF-M1\n", "M1", "72016", "    MOVE SPACES TO MF-M1\n");
    add("    MOVE 32 TO MF-M4\n", "M4", "72016", "    MOVE 0 TO MF-M4\n");
    add("    MOVE 'X' TO MF-M6\n", "M6", "72019", "    MOVE SPACE TO MF-M6\n");
    add("    MOVE 'X' TO MF-N(1:1)\n", "N", "72016", "    MOVE LOW-VALUE TO MF-N\n");
    add("    MOVE 'X' TO M2-T(1:1)\n", "T", "72016", "    MOVE LOW-VALUE TO M2-T\n");
    add("    MOVE 'BAD ' TO M2-O\n", "O", "72024", "    MOVE 'OUT ' TO M2-O\n");
    add("    MOVE 'NOPE' TO M2-P\n", "P", "72001", "    MOVE 'TERM1' TO M2-P\n");
    add("    MOVE 0 TO M3-U\n", "U0", "72041", "    MOVE 5 TO M3-U\n");
    add("    MOVE 32001 TO M3-U\n", "U32001", "71002", "    MOVE 5 TO M3-U\n");
    add("    MOVE '2' TO MF-M7\n    MOVE 16 TO MF-M4\n", "F2 M4", "72016", "    MOVE 0 TO MF-M4\n");
    drop(add);
    s += &format!("    MOVE 9 TO M3F-U\n    MOVE 'FMT2X' TO M3F-W\n{}", f2("F2 OK"));
    s += &format!("    MOVE 4 TO M3F-U\n{}", f2("F2 U4"));
    // PIC 9(4) COMP is cut to its picture (2005), so the two bytes of U are set directly: 32005 is X"7D05".
    s += &format!("    MOVE X'7D05' TO M3F-U-RAW\n{}", f2("F2 BIG"));
    s += "    MOVE '1' TO MF-M7\n";
    s += &format!("    MOVE 16 TO MF-M4\n    MOVE 32001 TO MB-U\n    MOVE ALL 'A' TO MB-W\n{}", big("BIG"));
    let (code, out, messages) = run_with(&p, &[], &description, &main_round(true), &[("SVNOANS", &s)]);
    let expected = "MCF OPEN 00000\nBEFORE 72000\nRECV 00000\nOK 00000\nH 72026\nI 72020\nJ 72016\nK 72017\nM1 72016\nM4 72016\nM6 72019\nN 72016\nT 72016\nO 72024\nP 72001\nU0 72041\nU32001 71002\nF2 M4 72016\nF2 OK 00000\nF2 U4 72041\nF2 BIG 71002\nBIG 00000\nMCF LOOP 00000\nMCF CLOSE 00000\nRPC CLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    let lines: Vec<&str> = messages.lines().filter(|l| l.starts_with("OpenTP1: MCF SEND")).collect();
    assert_eq!(lines.len(), 3, "{messages}");
    assert_eq!(lines[0], "OpenTP1: MCF SEND to TERM1, 5 bytes: HELLO");
    assert_eq!(lines[1], "OpenTP1: MCF SEND to TERM1, 5 bytes: FMT2X");
    assert!(lines[2].starts_with("OpenTP1: MCF SEND to TERM1, 32001 bytes: AAAA"));
}

/// Continuation query response applications (type "cont"): their temporary memory (PCBL0096,
/// PCBL0097) holds tempsize zeros at the start; 72105 before TEMPGET; 72035 for a length below 1
/// (format 2: not above 6) or above tempsize; 72013 when TEMPGET truncates; 72016 for N or S and
/// for M7 not '1' or '2' (UTP031); 72036 for G below 9 (format 1) or 7 (format 2); 72101 for
/// another application type; 72106 before RECEIVE; 72107 after CONTEND. CONTEND (PCBL0079,
/// TCPI0068) gives 00000, 72107 twice or after it for TEMP calls, and 72111 after a next-start
/// application in REPLY.
#[test]
fn temporary_memory_and_contend_pcbl0079_pcbl0096_pcbl0097_tcpi0068() {
    let p = Place::new("mcf-temp");
    let description = desc_with(
        "now = 2026-12-28T03:04:05+09:00\n",
        &format!(
        "{}{}{}{}{}{}{}",
        term("TERM1", "reply = true\n"),
        app("TEMP", "SVTEMP", "cont", "tempsize = 10\n"),
        app("TEMP2", "SVTEMP2", "cont", "tempsize = 10\n"),
        app("ANS", "SVANS", "ans", ""),
        msg("TEMP", "TERM1", "HELLO", ""),
        msg("TEMP2", "TERM1", "AGAIN", ""),
        msg("ANS", "TERM1", "PLAIN", ""),
    ));
    let temp = format!(
        "{RECV}    MOVE SPACES TO MF-C4 MF-D4
    MOVE SPACES TO M2-P M2-O M2-Q M2-R
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE '1' TO MF-M7
    MOVE 5 TO TP-T
    MOVE 'HELLO' TO TP-V
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'PUT FIRST ' MF-STATUS
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE 18 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    MOVE TG-T TO SHOW-LEN
    DISPLAY 'GET INIT ' MF-STATUS ' ' SHOW-LEN
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE 5 TO TP-T
    MOVE 'HELLO' TO TP-V
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'PUT ' MF-STATUS
    MOVE 'ZZZZZZZZZZ' TO TG-V(1:10)
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE 18 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    MOVE TG-T TO SHOW-LEN
    DISPLAY 'GET ' MF-STATUS ' ' SHOW-LEN ' [' TG-V(1:10) ']'
    MOVE 'HELLOZZZZZ' TO TG-V(1:10)
    MOVE 12 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    MOVE TG-T TO SHOW-LEN
    DISPLAY 'GET CUT ' MF-STATUS ' ' SHOW-LEN ' [' TG-V(1:4) ']'
    MOVE 8 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    DISPLAY 'GET G8 ' MF-STATUS
    MOVE 18 TO MF-G
    MOVE 'X' TO MF-N(1:1)
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    DISPLAY 'GET N ' MF-STATUS
    MOVE LOW-VALUE TO MF-N
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE 11 TO TP-T
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'PUT 11 ' MF-STATUS
    MOVE 0 TO TP-T
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'PUT 0 ' MF-STATUS
    MOVE 5 TO TP-T
    MOVE 'X' TO M2-T(1:1)
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'PUT T ' MF-STATUS
    MOVE LOW-VALUE TO M2-T
{REPLY_SETUP}    MOVE 5 TO M3-U
    MOVE 'REPLY' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'REPLY ' MF-STATUS
    MOVE 'CONTEND ' TO ON-CODE
    MOVE 'X' TO ON-C(1:1)
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'CONTEND C ' ON-STATUS
    MOVE LOW-VALUE TO ON-C
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'CONTEND ' ON-STATUS
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'CONTEND AGAIN ' ON-STATUS
    MOVE SPACES TO MF-H
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE 18 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    DISPLAY 'GET AFTER ' MF-STATUS
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE 5 TO TP-T
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'PUT AFTER ' MF-STATUS
"
    );
    let temp2 = format!(
        "    MOVE SPACES TO MF-C4 MF-D4
    MOVE 'CONTEND ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'BEFORE CONTEND ' ON-STATUS
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE 18 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    DISPLAY 'BEFORE GET ' MF-STATUS
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE 5 TO TP-T
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'BEFORE PUT ' MF-STATUS
    MOVE 'FRST' TO MF-C4
    MOVE 1024 TO MF-G
{RECV}    DISPLAY 'RECV2 ' MF-STATUS
{REPLY_SETUP}    MOVE 2 TO M3-U
    MOVE 'R1' TO M3-W
    MOVE 'TEMP' TO M2-R
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'R TEMP ' MF-STATUS
    MOVE 'ANS' TO M2-R
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'R ANS ' MF-STATUS
    MOVE 'NOPE' TO M2-R
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'R NOPE ' MF-STATUS
    MOVE 'TEMP2' TO M2-R
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'R TEMP2 ' MF-STATUS
    MOVE 'CONTEND ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'CONTEND NEXT ' ON-STATUS
"
    );
    let ans = format!(
        "{RECV}    MOVE SPACES TO MF-C4 MF-D4
    MOVE SPACES TO M2-P M2-O M2-Q M2-R
    MOVE 0 TO MF-G
    DISPLAY 'ANS RECV ' MF-STATUS
    MOVE 'CONTEND ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'ANS CONTEND ' ON-STATUS
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE 18 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    DISPLAY 'ANS GET ' MF-STATUS
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE 1 TO TP-T
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'ANS PUT ' MF-STATUS
"
    );
    let (code, out, messages) = run_with(&p, &[], &description, &main_round(true), &[("SVTEMP", &temp), ("SVTEMP2", &temp2), ("SVANS", &ans)]);
    let expected = "MCF OPEN 00000\nPUT FIRST 72105\nGET INIT 00000 0010\nPUT 00000\nGET 00000 0005 [HELLOZZZZZ]\nGET CUT 72013 0005 [HELL]\nGET G8 72036\nGET N 72016\nPUT 11 72035\nPUT 0 72035\nPUT T 72016\nREPLY 00000\nCONTEND C 72016\nCONTEND 00000\nCONTEND AGAIN 72107\nGET AFTER 72107\nPUT AFTER 72107\nBEFORE CONTEND 72000\nBEFORE GET 72106\nBEFORE PUT 72106\nRECV2 00000\nR TEMP 00000\nR ANS 72045\nR NOPE 72047\nR TEMP2 72046\nCONTEND NEXT 72111\nANS RECV 00000\nANS CONTEND 72101\nANS GET 72101\nANS PUT 72101\nMCF LOOP 00000\nMCF CLOSE 00000\nRPC CLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    let lines: Vec<&str> = messages.lines().filter(|l| l.starts_with("OpenTP1: MCF REPLY")).collect();
    assert_eq!(lines, ["OpenTP1: MCF REPLY to TERM1, 5 bytes: REPLY", "OpenTP1: MCF REPLY to TERM1, 2 bytes: R1"], "{messages}");
}

/// REPLY with the TCP/IP form (PCBL0085, TCPI0071): 00000 to a terminal with reply = true; 72000
/// before RECEIVE, from a noans application, and in an SPP; 72001 when the terminal has reply =
/// false; 72045 R is not an application of type cont; 72046 R differs from the first; 72047 R is
/// not defined; 72044 R after CONTEND; and the field status codes as SEND (72016, 72017, 72019,
/// 72020, 72026, 71002, 72041).
#[test]
fn reply_of_tcp_ip_pcbl0085_tcpi0071() {
    let p = Place::new("mcf-reply");
    let description = desc_with(
        "now = 2026-12-28T03:04:05+09:00\n",
        &format!(
        "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}",
        term("TERM1", "reply = true\n"),
        term("TERM2", ""),
        app("ANS", "SVANS2", "cont", ""),
        app("PLAIN", "SVPLAIN", "ans", ""),
        app("NANS", "SVANS2", "ans", ""),
        app("CONT", "SVT", "cont", "tempsize = 10\n"),
        app("CONT2", "SVT", "cont", "tempsize = 10\n"),
        app("NOANS", "SVNOR", "noans", ""),
        app("ANS2", "SVANS3", "ans", ""),
        app("ROLL", "SVROLL", "ans", ""),
        msg("ANS", "TERM1", "HELLO", ""),
        msg("NOANS", "TERM1", "N", ""),
        msg("ANS2", "TERM2", "M", ""),
        msg("ROLL", "TERM1", "Z", ""),
        msg("PLAIN", "TERM1", "P", ""),
    ));
    let ans2 = format!(
        "{REPLY_SETUP}    MOVE 5 TO M3-U
    MOVE 'WORLD' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'BEFORE ' MF-STATUS
    MOVE 'FRST' TO MF-C4
    MOVE 1024 TO MF-G
    MOVE SPACES TO MF-H
{RECV}    DISPLAY 'RECV ' MF-STATUS
{REPLY_SETUP}    MOVE 5 TO M3-U
    MOVE 'WORLD' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'OK ' MF-STATUS
    MOVE 'BAD ' TO MF-H
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'H ' MF-STATUS
    MOVE 'EMI ' TO MF-H
    MOVE 'X   ' TO MF-I
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'I ' MF-STATUS
    MOVE SPACES TO MF-I
    MOVE 'BAD ' TO MF-K
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'K ' MF-STATUS
    MOVE SPACES TO MF-K
    MOVE 32 TO MF-M4
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'M4 ' MF-STATUS
    MOVE 0 TO MF-M4
    MOVE 'X' TO MF-M6
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'M6 ' MF-STATUS
    MOVE SPACE TO MF-M6
    MOVE 'X' TO MF-N(1:1)
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'N ' MF-STATUS
    MOVE LOW-VALUE TO MF-N
    MOVE 0 TO M3-U
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'U0 ' MF-STATUS
    MOVE 5 TO M3-U
    MOVE 16 TO MF-M4
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'M4 16 ' MF-STATUS
    MOVE 0 TO MF-M4
    MOVE '2' TO MF-M7
    MOVE 9 TO M3F-U
    MOVE 'FMT2R' TO M3F-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3-F2
    DISPLAY 'F2 ' MF-STATUS
    MOVE '1' TO MF-M7
    MOVE 5 TO M3-U
    MOVE 'NANS' TO M2-R
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'R NANS ' MF-STATUS
    MOVE 'NOPE' TO M2-R
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'R NOPE ' MF-STATUS
    MOVE 'CONT' TO M2-R
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'R CONT ' MF-STATUS
    MOVE 'CONT2' TO M2-R
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'R CONT2 ' MF-STATUS
"
    );
    let noans = format!("{RECV}{REPLY_SETUP}    MOVE 5 TO M3-U\n    MOVE 'WORLD' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'NOANS ' MF-STATUS\n");
    let ans3 = format!("{RECV}{REPLY_SETUP}    MOVE 5 TO M3-U\n    MOVE 'WORLD' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'ANS2 ' MF-STATUS\n");
    let roll = format!("{RECV}{SEND_SETUP}    MOVE 'TERM1' TO M2-P\n    MOVE 3 TO M3-U\n    MOVE 'ABC' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'SENT ' MF-STATUS\n");
    let plain = format!("{RECV}{REPLY_SETUP}    MOVE 5 TO M3-U\n    MOVE 'WORLD' TO M3-W\n    MOVE 'CONT' TO M2-R\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'ROP ' MF-STATUS\n");
    let (code, out, messages) = run_with(&p, &[], &description, &main_round(true), &[("SVANS2", &ans2), ("SVNOR", &noans), ("SVANS3", &ans3), ("SVROLL", &roll), ("SVPLAIN", &plain), ("SVT", "")]);
    let expected = "MCF OPEN 00000\nBEFORE 72000\nRECV 00000\nOK 00000\nH 72026\nI 72020\nK 72017\nM4 72016\nM6 72019\nN 72016\nU0 72041\nM4 16 00000\nF2 00000\nR NANS 72045\nR NOPE 72047\nR CONT 00000\nR CONT2 72046\nNOANS 72000\nANS2 72001\nSENT 00000\nROP 72011\nMCF LOOP 00000\nMCF CLOSE 00000\nRPC CLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    let lines: Vec<&str> = messages.lines().filter(|l| l.starts_with("OpenTP1: MCF REPLY")).collect();
    assert_eq!(lines, ["OpenTP1: MCF REPLY to TERM1, 5 bytes: WORLD", "OpenTP1: MCF REPLY to TERM1, 5 bytes: WORLD", "OpenTP1: MCF REPLY to TERM1, 5 bytes: FMT2R", "OpenTP1: MCF REPLY to TERM1, 5 bytes: WORLD"], "{messages}");
    assert!(!messages.contains("OpenTP1: MCF SEND"), "{messages}");
}

/// COMMIT (PCBL0078) and ROLLBACK (PCBL0087) in the transaction of an MHP: COMMIT only from a
/// noans application with the transaction attribute after RECEIVE, and it starts the next
/// transaction; without RECEIVE, from another type or without the attribute 72000; 70906 when
/// the transaction can only roll back. ROLLBACK RTN 00000 rolls back and starts another
/// transaction; 72027 for another C, 72016 for D, 72000 before RECEIVE or without the
/// attribute; RTRY and NRTN are refused as not executed.
#[test]
fn commit_and_rollback_pcbl0078_pcbl0087() {
    let p = Place::new("mcf-commit");
    let description = desc_with(
        "now = 2026-12-28T03:04:05+09:00\n",
        &format!(
        "{}{}{}{}{}{}{}{}{}[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nstatus = \"00311\"\n",
        term("TERM1", "reply = true\n"),
        app("C1", "SVC1", "noans", ""),
        app("C2", "SVC2", "noans", ""),
        app("ANSC", "SVANSC", "ans", ""),
        app("RBONLY", "SVRBC", "noans", ""),
        msg("C1", "TERM1", "A", ""),
        msg("C2", "TERM1", "B", ""),
        msg("ANSC", "TERM1", "C", ""),
        msg("RBONLY", "TERM1", "D", ""),
    ));
    let c1 = "    MOVE 'COMMIT  ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'BEFORE ' ON-STATUS
    MOVE 'RECEIVE ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'RECV ' MF-STATUS
    MOVE 'COMMIT  ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'COMMIT ' ON-STATUS
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'COMMIT AGAIN ' ON-STATUS
    MOVE 'RECEIVE ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'RECV AFTER ' MF-STATUS
";
    let c2 = "    MOVE 'RECEIVE ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'RECV ' MF-STATUS
    MOVE 'X' TO RB-D(1:1)
    CALL 'CBLDCMCF' USING MCF-ROLLBACK
    DISPLAY 'D ' RB-STATUS
    MOVE LOW-VALUE TO RB-D
    MOVE 'XXXX' TO RB-C
    CALL 'CBLDCMCF' USING MCF-ROLLBACK
    DISPLAY 'C ' RB-STATUS
    MOVE 'RTN ' TO RB-C
    CALL 'CBLDCMCF' USING MCF-ROLLBACK
    DISPLAY 'ROLLBACK ' RB-STATUS
    CALL 'CBLDCMCF' USING MCF-ROLLBACK
    DISPLAY 'ROLLBACK AGAIN ' RB-STATUS
    MOVE 'RECEIVE ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'RECV AFTER ' MF-STATUS
";
    let ansc = "    MOVE 'RECEIVE ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    MOVE 'COMMIT  ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'ANS COMMIT ' ON-STATUS
";
    let rb_send = format!("{SEND_SETUP}    MOVE 'TERM1' TO M2-P\n    MOVE 3 TO M3-U\n    MOVE 'ABC' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'RSENT ' MF-STATUS\n");
    let rbc = format!("{RECV}{rb_send}    MOVE 'CALL' TO RPC-CODE
    MOVE 'S' TO RPC-SERVICE
    MOVE 'G' TO RPC-GROUP
    MOVE 0 TO RPC-C
    MOVE 10 TO OUT-LEN
    MOVE SPACES TO OUT-DATA
    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN RPC-OUT
    DISPLAY 'RPC ' RPC-STATUS
    MOVE 'COMMIT  ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'COMMIT RB ' ON-STATUS
");
    let (code, out, messages) = run_with(&p, &[], &description, &main_round(true), &[("SVC1", c1), ("SVC2", c2), ("SVANSC", ansc), ("SVRBC", &rbc)]);
    let expected = "MCF OPEN 00000\nBEFORE 72000\nRECV 00000\nCOMMIT 00000\nCOMMIT AGAIN 72000\nRECV AFTER 72000\nRECV 00000\nD 72016\nC 72027\nROLLBACK 00000\nROLLBACK AGAIN 72000\nRECV AFTER 72000\nANS COMMIT 72000\nRSENT 00000\nRPC 00311\nCOMMIT RB 70906\nMCF LOOP 00000\nMCF CLOSE 00000\nRPC CLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    assert!(!messages.contains("OpenTP1: MCF SEND"), "{messages}");

    // Without the transaction attribute (atomic-update = false).
    let plain = "format = 1\nnow = 2026-12-28T03:04:05+09:00\n[opentp1]\natomic-update = false\n".to_string()
        + &format!("{}{}{}", app("C1", "SVC1P", "noans", ""), msg("C1", "TERM1", "A", ""), term("TERM1", ""));
    let proc = "    MOVE 'RECEIVE ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    MOVE 'COMMIT  ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'COMMIT ' ON-STATUS
    MOVE 'ROLLBACK' TO RB-CODE
    CALL 'CBLDCMCF' USING MCF-ROLLBACK
    DISPLAY 'ROLLBACK ' RB-STATUS
";
    let (code, out, messages) = run_with(&p, &[], &plain, &main_round(true), &[("SVC1P", proc)]);
    assert_eq!((code, out.as_str()), (0, "MCF OPEN 00000\nCOMMIT 72000\nROLLBACK 72000\nMCF LOOP 00000\nMCF CLOSE 00000\nRPC CLOSE 00000\n"), "{messages}");

    // RTRY and NRTN.
    for action in ["RTRY", "NRTN"] {
        let description = desc_with("now = 2026-12-28T03:04:05+09:00\n", &format!("{}{}{}", term("TERM1", ""), app("C1", "SVC1R", "noans", ""), msg("C1", "TERM1", "A", "")));
        let proc = format!(
            "    MOVE 'RECEIVE ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'RECV ' MF-STATUS
    MOVE '{action}' TO RB-C
    CALL 'CBLDCMCF' USING MCF-ROLLBACK
    DISPLAY 'AFTER '
"
        );
        let (code, out, messages) = run_with(&p, &[], &description, &main_round(false), &[("SVC1R", &proc)]);
        assert!(code != 0 && out.ends_with("RECV 00000\n"), "{action}: {code} {out}\n{messages}");
        assert!(
            messages.contains(&format!("not supported: CALL 'CBLDCMCF' with the request code 'ROLLBACK' (PCBL0087) with data name C '{action}': the MHP ends or is rescheduled, which the run does not execute (PCBL0087); nothing of the call was executed")),
            "{action}: {messages}"
        );
    }
}

/// A point of the registry, at the default and at both other levels, with its place and its
/// text. `out_expected` is what the program displayed before it stopped.
fn check_point(p: &Place, code: &str, description: &str, main: &str, services: &[(&str, &str)], place: &str, out_expected: &str) {
    let point = registry().point(code).unwrap();
    for (level, asked) in [
        ("", ""),
        ("unguaranteed", "; unguaranteed was asked, but no choice is recorded"),
        ("measured", "; measured was asked, but no source may be measured for OPENTP1"),
    ] {
        let rule = format!("{code}={level}");
        let options: Vec<&str> = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
        let (exit, out, messages) = run_with(p, &options, description, main, services);
        assert!(exit != 0, "{place} {level}:\n{exit} {out}\n{messages}");
        assert_eq!(out, out_expected, "{place} {level}:\n{exit} {out}\n{messages}");
        assert!(messages.contains(place), "{place} {level}: no place\n{messages}");
        assert!(messages.contains(&format!("({code} {}, {}: ", point.name, point.class)), "{place} {level}:\n{messages}");
        assert!(messages.contains(&format!("web searches){asked}; no level accepts it")), "{place} {level}:\n{messages}");
    }
}

/// A point which `unguaranteed` accepts: refused by default and at `measured`, after BEFORE is shown; else the program goes on
/// with a warning, shows `shown` and ends well.
fn check_accepted_point(p: &Place, code: &str, description: &str, main: &str, services: &[(&str, String)], place: &str, shown: &str) {
    let point = registry().point(code).unwrap();
    for (level, asked) in [("", ""), ("measured", "; measured was asked, but no source may be measured for OPENTP1")] {
        let rule = format!("{code}={level}");
        let options: Vec<&str> = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
        let (exit, out, messages) = run_mcf(p, &options, description, main, services);
        assert!(exit != 0 && out == "BEFORE\n", "{place} {level}: {exit} {out}\n{messages}");
        assert!(messages.contains(place) && messages.contains(&format!("({code} {}, {}: ", point.name, point.class)), "{place} {level}: {messages}");
        assert!(messages.contains(&format!("web searches){asked}; [unspecified] in cobaltite.toml or --unspecified {code}=<level> accepts it with unguaranteed")), "{place} {level}: {messages}");
    }
    let rule = format!("{code}=unguaranteed");
    let (exit, out, messages) = run_mcf(p, &["--unspecified", &rule], description, main, services);
    assert_eq!((exit, out), (0, format!("BEFORE\n{shown}")), "{place}: {messages}");
    assert!(messages.contains(&format!("warning: {code} {}", point.name)) && messages.contains("as-in-spp is used, which no manual guarantees"), "{place}: {messages}");
}

/// Where CBLDCMCF breaks a rule of its pages which no status code is given for: UTP001, UTP004
/// and UTP005 for CBLDCMCF (PCBL0077, PCBL0082, PCBL0027); UTP006, UTP007 and UTP008 for the
/// service program of an MHP (PCBL0031); UTP030 for the order of OPEN, MAINLOOP and CLOSE
/// (PCBL0077, PCBL0081, PCBL0082); UTP031 for data name C of CLOSE (PCBL0077), data name C of
/// COMMIT (PCBL0078), and M7 of TEMPGET and TEMPPUT (PCBL0096, PCBL0097). None is accepted at
/// any level, and nothing of the call is executed.
#[test]
fn points_of_mcf_are_refused_at_every_level_utp001_utp004_utp005_utp006_utp007_utp008_utp030_utp031_pcbl0031_pcbl0077_pcbl0078_pcbl0081_pcbl0082_pcbl0096_pcbl0097() {
    let p = Place::new("mcf-points");
    let rpc_open = "    MOVE 'OPEN    ' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA\n";
    let mcf_open = "    MOVE 'OPEN    ' TO OC-CODE\n    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE\n";
    let before = "    DISPLAY 'BEFORE'\n";
    let code_close = "    MOVE 'CLOSE   ' TO OC-CODE\n    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE\n";
    let main_loop = "    MOVE 'MAINLOOP' TO ON-CODE\n    CALL 'CBLDCMCF' USING MCF-ONE\n";
    let one = format!("{}{}", term("TERM1", ""), app("SVAPP", "SV", "noans", ""));
    let msg_one = msg("SVAPP", "TERM1", "A", "");
    let description = desc(&format!("{one}{msg_one}"));

    let utp001 = format!("CALL 'CBLDCMCF' with the request code 'CLOSE' (PCBL0077) without a successful CBLDCRPC('OPEN    ') before it (PCBL0124)");
    check_point(&p, "UTP001", &desc(""), &format!("{before}{code_close}"), &[], &utp001, "BEFORE\n");
    let utp001_open = "CALL 'CBLDCMCF' with the request code 'OPEN' (PCBL0082) without a successful CBLDCRPC('OPEN    ') before it (PCBL0124)";
    check_point(&p, "UTP001", &desc(""), &format!("    MOVE 'OPEN    ' TO RPC-CODE\n    MOVE 1 TO RPC-C\n    CALL 'CBLDCRPC' USING RPC-AREA\n{before}    MOVE 'OPEN    ' TO OC-CODE\n    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE\n"), &[], utp001_open, "BEFORE\n");
    let utp004 = "CALL 'CBLDCMCF' with the request code 'OPEN' (PCBL0082) with 2 arguments, where its page has 1";
    check_point(&p, "UTP004", &desc(""), &format!("{rpc_open}{before}    MOVE 'OPEN    ' TO OC-CODE\n    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE MCF-ONE\n"), &[], utp004, "BEFORE\n");
    let utp005 = "SHORT16 has 16 bytes, but the data names of CBLDCMCF('CLOSE   ') (PCBL0077) needs 32";
    check_point(&p, "UTP005", &desc(""), &format!("{rpc_open}{before}    MOVE 'CLOSE   ' TO SHORT16\n    CALL 'CBLDCMCF' USING SHORT16\n"), &[], utp005, "BEFORE\n");

    let utp006 = "SV ends the run unit in a service program, which such a statement must not leave (PCBL0031)";
    check_point(&p, "UTP006", &description, &format!("{rpc_open}{mcf_open}{before}{main_loop}"), &[("SV", "    STOP RUN\n")], utp006, "BEFORE\n");

    let utp007 = "CALL 'CBLDCMCF' with the request code 'OPEN' (PCBL0082) from a service program, which cannot call it (PCBL0031)";
    let sv_open = mcf_open;
    check_point(&p, "UTP007", &description, &format!("{rpc_open}{mcf_open}{before}{main_loop}"), &[("SV", sv_open)], utp007, "BEFORE\n");

    let utp007_trn = "CALL 'CBLDCTRN' with the request code 'BEGIN' (PCBL0139) from a service program, which cannot call it (PROG0112 of 3000-3-D51-A0)";
    check_point(&p, "UTP007", &description, &format!("{rpc_open}{mcf_open}{before}{main_loop}"), &[("SV", "    MOVE 'BEGIN' TO TRN-CODE\n    CALL 'CBLDCTRN' USING TRN-AREA\n")], utp007_trn, "BEFORE\n");
    let utp008 = "the service program SV of the MHP application SVAPP has 1 parameters, where an MHP service program has no data areas (PCBL0031); nothing was executed";
    let point8 = registry().point("UTP008").unwrap();
    for (level, asked) in [
        ("", ""),
        ("unguaranteed", "; unguaranteed was asked, but no choice is recorded"),
        ("measured", "; measured was asked, but no source may be measured for OPENTP1"),
    ] {
        let rule = format!("UTP008={level}");
        let options: Vec<&str> = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
        let own = [("SV", mhp_service_params("SV", ""))];
        let (exit, out, messages) = run_mcf(&p, &options, &description, &main_round(false), &own);
        assert!(exit != 0 && out.is_empty(), "{level}: {exit} {out}\n{messages}");
        assert!(messages.contains(utp008), "{level}: {messages}");
        assert!(messages.contains(&format!("(UTP008 {}, {}: ", point8.name, point8.class)), "{level}: {messages}");
        assert!(messages.contains(&format!("web searches){asked}; no level accepts it")), "{level}: {messages}");
    }

    let order_close = "CALL 'CBLDCMCF' with the request code 'CLOSE' (PCBL0077) without a successful CBLDCMCF('OPEN    ') before it, or after CBLDCMCF('CLOSE   ') already (PCBL0082, PCBL0077)";
    check_point(&p, "UTP030", &desc(""), &format!("{rpc_open}{before}{code_close}"), &[], order_close, "BEFORE\n");
    let empty = desc("mcf-messages = []\n");
    check_point(&p, "UTP030", &empty, &format!("{rpc_open}{mcf_open}{main_loop}{before}{main_loop}"), &[], "CALL 'CBLDCMCF' with the request code 'MAINLOOP' (PCBL0081) more than once in one process (PCBL0081)", "BEFORE\n");
    check_point(&p, "UTP030", &empty, &format!("{rpc_open}{mcf_open}{code_close}{before}{code_close}"), &[], order_close, "BEFORE\n");
    check_point(&p, "UTP030", &empty, &format!("{rpc_open}{mcf_open}{code_close}{before}{main_loop}"), &[], "CALL 'CBLDCMCF' with the request code 'MAINLOOP' (PCBL0081) after CBLDCMCF('CLOSE   '), where the environment is closed and no page gives a status code for it (PCBL0077)", "BEFORE\n");

    check_point(&p, "UTP030", &empty, &format!("{rpc_open}{before}{main_loop}"), &[], "CALL 'CBLDCMCF' with the request code 'MAINLOOP' (PCBL0081) without a successful CBLDCMCF('OPEN    ') before it (PCBL0082, PCBL0081)", "BEFORE\n");
    let item_close = "CALL 'CBLDCMCF' with the request code 'CLOSE' (PCBL0077) with data name C not 0, which PCBL0077 asks to be 0 and gives no status code for (PCBL0077)";
    check_point(&p, "UTP031", &empty, &format!("{rpc_open}{mcf_open}    MOVE 1 TO OC-C\n{before}{code_close}"), &[], item_close, "BEFORE\n");
    let item_commit = "CALL 'CBLDCMCF' with the request code 'COMMIT' (PCBL0078) with data name C not LOW-VALUE, which PCBL0078 asks to be LOW-VALUE and gives no status code for (PCBL0078)";
    check_point(&p, "UTP031", &description, &format!("{rpc_open}{mcf_open}{before}{main_loop}"), &[("SV", "    MOVE 'COMMIT  ' TO ON-CODE\n    MOVE 'X' TO ON-C(1:1)\n    CALL 'CBLDCMCF' USING MCF-ONE\n")], item_commit, "BEFORE\n");
    let cont_desc = desc(&format!("{}{}{}", term("TERM1", "reply = true\n"), app("SVAPP", "SV", "cont", "tempsize = 10\n"), msg("SVAPP", "TERM1", "A", "")));
    let item_get = "CALL 'CBLDCMCF' with the request code 'TEMPGET' (PCBL0096) with data name M7 not '1' or '2', which PCBL0096 asks for and gives no status code for (PCBL0096)";
    check_point(&p, "UTP031", &cont_desc, &format!("{rpc_open}{mcf_open}{before}{main_loop}"), &[("SV", "    MOVE 'TEMPGET ' TO MF-CODE\n    MOVE SPACES TO MF-C4 MF-D4\n    MOVE '3' TO MF-M7\n    MOVE 18 TO MF-G\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET\n")], item_get, "BEFORE\n");
    let item_put = "CALL 'CBLDCMCF' with the request code 'TEMPPUT' (PCBL0097) with data name M7 not '1' or '2', which PCBL0097 asks for and gives no status code for (PCBL0097)";
    check_point(&p, "UTP031", &cont_desc, &format!("{rpc_open}{mcf_open}{before}{main_loop}"), &[("SV", "    MOVE 'TEMPPUT ' TO MF-CODE\n    MOVE SPACES TO MF-C4 MF-D4\n    MOVE 0 TO MF-G\n    MOVE '3' TO MF-M7\n    MOVE 5 TO TP-T\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT\n")], item_put, "BEFORE\n");
    let send_desc = desc(&format!("{}{}{}", term("TERM1", "reply = true\n"), app("SVAPP", "SV", "ans", ""), msg("SVAPP", "TERM1", "A", "")));
    let send_main = format!("{rpc_open}{mcf_open}{before}{main_loop}");
    let item_cases: Vec<(&str, &str, String, String)> = vec![
        ("SEND", "PCBL0088", desc(&format!("{}{}{}", term("TERM1", "reply = true\n"), app("SVAPP", "SV", "noans", ""), msg("SVAPP", "TERM1", "A", ""))), format!("{SEND_SETUP}    MOVE 'X' TO MF-C4\n    MOVE 'TERM1' TO M2-P\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n")),
        ("SEND", "PCBL0088", send_desc.clone(), format!("{SEND_SETUP}    MOVE 'X' TO MF-D4\n    MOVE 'TERM1' TO M2-P\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n")),
        ("SEND", "PCBL0088", send_desc.clone(), format!("{SEND_SETUP}    MOVE 1 TO MF-G\n    MOVE 'TERM1' TO M2-P\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n")),
        ("SEND", "PCBL0088", send_desc.clone(), format!("{SEND_SETUP}    MOVE 'X' TO M2-Q\n    MOVE 'TERM1' TO M2-P\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n")),
        ("RECEIVE", "PCBL0083", send_desc.clone(), "    MOVE 'RECEIVE ' TO MF-CODE\n    MOVE 'X' TO MF-H\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n".into()),
        ("RECEIVE", "PCBL0083", send_desc.clone(), "    MOVE 'RECEIVE ' TO MF-CODE\n    MOVE 1 TO MF-M4\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n".into()),
        ("REPLY", "PCBL0085", send_desc.clone(), format!("{REPLY_SETUP}    MOVE 'X' TO MF-D4\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n")),
        ("REPLY", "PCBL0085", send_desc.clone(), format!("{REPLY_SETUP}    MOVE 1 TO MF-G\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n")),
        ("REPLY", "PCBL0085", send_desc.clone(), format!("{REPLY_SETUP}    MOVE 'X' TO MF-J\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n")),
        ("REPLY", "PCBL0085", send_desc.clone(), format!("{REPLY_SETUP}    MOVE 'X' TO M2-P\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n")),
        ("TEMPGET", "PCBL0096", cont_desc.clone(), "    MOVE 'TEMPGET ' TO MF-CODE\n    MOVE 'X' TO MF-C4\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET\n".into()),
        ("TEMPGET", "PCBL0096", cont_desc.clone(), "    MOVE 'TEMPGET ' TO MF-CODE\n    MOVE SPACES TO MF-C4\n    MOVE 'X' TO MF-D4\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET\n".into()),
        ("TEMPGET", "PCBL0096", cont_desc.clone(), "    MOVE 'TEMPGET ' TO MF-CODE\n    MOVE SPACES TO MF-C4 MF-D4\n    MOVE 40000 TO MF-G\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET\n".into()),
        ("TEMPPUT", "PCBL0097", cont_desc.clone(), "    MOVE 'TEMPPUT ' TO MF-CODE\n    MOVE SPACES TO MF-C4 MF-D4\n    MOVE 1 TO MF-G\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT\n".into()),
    ];
    let field_desc: Vec<(&str, &str, String)> = vec![
        ("SEND", "C not spaces, which TCPI0073 asks to be spaces and gives no status code for (TCPI0073)", "C".into()),
        ("SEND", "D not spaces, which TCPI0073 asks to be spaces and gives no status code for (TCPI0073)", "D".into()),
        ("SEND", "G not 0, which TCPI0073 asks to be 0 and gives no status code for (TCPI0073)", "G".into()),
        ("SEND", "Q not spaces, which TCPI0073 asks to be spaces and gives no status code for (TCPI0073)", "Q".into()),
        ("RECEIVE", "H not spaces, which TCPI0069 asks to be spaces and gives no status code for (TCPI0069)", "H".into()),
        ("RECEIVE", "M4 not 0, which TCPI0069 asks to be 0 and gives no status code for (TCPI0069)", "M4".into()),
        ("REPLY", "D not spaces, which TCPI0071 asks to be spaces and gives no status code for (TCPI0071)", "D".into()),
        ("REPLY", "G not 0, which TCPI0071 asks to be 0 and gives no status code for (TCPI0071)", "G".into()),
        ("REPLY", "J not spaces, which TCPI0071 asks to be spaces and gives no status code for (TCPI0071)", "J".into()),
        ("REPLY", "P not spaces, which TCPI0071 asks to be spaces and gives no status code for (TCPI0071)", "P".into()),
        ("TEMPGET", "C not spaces, which PCBL0096 asks to be spaces and gives no status code for (PCBL0096)", "C".into()),
        ("TEMPGET", "D not spaces, which PCBL0096 asks to be spaces and gives no status code for (PCBL0096)", "D".into()),
        ("TEMPGET", "G above 32008, which PCBL0096 asks to be 9 to 32008 and gives no status code for (PCBL0096)", "G".into()),
        ("TEMPPUT", "G not 0, which PCBL0097 asks to be 0 and gives no status code for (PCBL0097)", "G".into()),
    ];
    for ((code, page, d, proc), (_, detail, name)) in item_cases.into_iter().zip(field_desc) {
        let place = format!("CALL 'CBLDCMCF' with the request code '{code}' ({page}) with data name {detail}");
        assert!(!name.is_empty());
        check_point(&p, "UTP031", &d, &send_main, &[("SV", proc.as_str())], &place, "BEFORE\n");
    }
}

/// What `[opentp1]` refuses of the MCF tables (PCBL0031, PCBL0077, PCBL0078, PCBL0087,
/// PCBL0096, PCBL0105, PROG0106, TCPI0069, TCPI0086), before anything runs; and a message
/// without the date and time or `now` (TCPI0069); and CBLDCMCF RECEIVE in the main program.
#[test]
fn the_mcf_description_pcbl0031_pcbl0077_pcbl0078_pcbl0087_pcbl0096_pcbl0105_tcpi0069_tcpi0086() {
    let p = Place::new("mcf-description");
    let ok_term = term("TERM1", "reply = true\n");
    let ok_app = app("A", "SV", "ans", "");
    let ok_msg = msg("A", "TERM1", "X", "");
    let cases: Vec<(String, String)> = vec![
        (desc(&format!("{}{}{}{}", term("TERM1", "protocol = \"xmap3\"\n"), ok_app, ok_msg, "")), "not supported: the logical terminal has protocol xmap3, where only the message formats of TP1/NET/TCP/IP (TCPI0068 to TCPI0086) are executed".into()),
        (format!("format = 1\n[opentp1]\n{}{}{}", ok_term, ok_app, ok_msg), "mcf-applications need atomic-update in [opentp1]: whether the MHP has the transaction attribute (PCBL0078, PCBL0087)".into()),
        (desc(&format!("{}{}{}", ok_term, ok_app, msg("B", "TERM1", "X", ""))), "mcf-messages has the application B, which mcf-applications does not have (PCBL0031)".into()),
        (desc(&format!("{}{}", ok_app, msg("A", "NOPE", "X", ""))), "mcf-messages has the logical terminal NOPE, which mcf-terminals does not have (TCPI0069)".into()),
        (desc(&format!("{}{}{}", ok_term, app("A", "SV", "ans", ""), app("A", "SV", "ans", ""))), "mcf-applications has the application A more than once".into()),
        (desc(&format!("{}{}", term("TERM1", ""), term("TERM1", ""))), "mcf-terminals has the logical terminal TERM1 more than once".into()),
        (desc(&format!("{}{}", ok_term, app("A B", "SV", "ans", ""))), "name must be 1 to 8 ASCII letters and digits, as an application name is (PROG0106 of 3000-3-D51-A0)".into()),
        (desc(&format!("{}{}", ok_term, app("A", "SV", "xxx", ""))), "type xxx is not an application type of MCF: it must be \"noans\", \"ans\" or \"cont\" (type of mcfaalcap; PROG0104 of 3000-3-D51-A0)".into()),
        (desc(&format!("{}{}", ok_term, app("A", "SV", "noans", "tempsize = 10\n"))), "the application A has tempsize, which is only for a continuation query response application of type \"cont\" (PCBL0096)".into()),
        (desc(&format!("{}{}", ok_term, app("A", "SV", "cont", "tempsize = 70000\n"))), "tempsize must be 1 to 32000, as tempsize of mcfaalcap is (3000-3-D52-E0)".into()),
        (desc(&format!("{}{}", ok_term, app("A", "SV", "cont", "tempsize = 0\n"))), "tempsize must be 1 to 32000, as tempsize of mcfaalcap is (3000-3-D52-E0)".into()),
        (desc(&format!("{}{}", term("T 1", ""), ok_app)), "name must be 1 to 8 characters of ASCII without spaces, as a logical terminal name is (TCPI0069)".into()),
        (desc(&format!("{}{}{}data-hex = \"41\"\n", ok_term, ok_app, ok_msg)), "a message has one of data and data-hex".into()),
        (desc(&format!("{}{}[[opentp1.mcf-messages]]\napplication = \"A\"\nterminal = \"TERM1\"\n", ok_term, ok_app)), "a message of opentp1.mcf-messages needs application, terminal, and data or data-hex".into()),
        (desc(&format!("{}{}{}", ok_term, ok_app, msg("A", "TERM1", &"A".repeat(1_048_577), ""))), "the data of a message has 1048577 bytes, more than the 1048576 bytes of a segment of TP1/NET/TCP/IP (TCPI0069)".into()),
        (desc(&format!("{}{}{}", ok_term, ok_app, msg("A", "TERM1", "X", "date = \"2026123\"\n"))), "date must be YYYYMMDD, the day of the received message (TCPI0069)".into()),
        (desc(&format!("{}{}{}", ok_term, ok_app, msg("A", "TERM1", "X", "time = \"12345699\"\n"))), "time must be HHMMSS00, the time of the received message with 00 fixed (TCPI0069)".into()),
        (desc(&format!("requests = []\n{}{}{}", ok_term, ok_app, ok_msg)), "requests and mcf-messages both: a run is an SPP or an MHP (PCBL0029, PCBL0081)".into()),
        (desc(&format!("{}{}{}", ok_term, ok_app, msg("A", "TERM1", "X", "kind = 1\n"))), "kind is not something which a message of opentp1.mcf-messages has".into()),
    ];
    for (description, text) in cases {
        let (code, out, messages) = run_with(&p, &[], &description, &main_round(false), &[("SV", "")]);
        assert!(code != 0 && out.is_empty() && messages.contains(&text), "{text}:\n{code} {out}\n{messages}");
    }

    // Programs of mcf-applications that the run does not have or cannot call (PCBL0031).
    let missing = desc(&format!("{}{}{}", ok_term, app("A", "NOPE", "ans", ""), msg("A", "TERM1", "X", "")));
    let (code, out, messages) = run_with(&p, &[], &missing, &main_round(false), &[]);
    assert!(code != 0 && out.is_empty() && messages.contains("[[opentp1.mcf-applications]] has the program NOPE, which is not among the programs of the run; nothing was executed"), "{code} {out}\n{messages}");
    let starter = desc(&format!("{}{}{}", ok_term, app("A", "MHPMAIN", "ans", ""), msg("A", "TERM1", "X", "")));
    let (code, out, messages) = run_with(&p, &[], &starter, &main_round(false), &[]);
    assert!(code != 0 && out.is_empty() && messages.contains("[[opentp1.mcf-applications]] has the program MHPMAIN, with which the run starts, as an MHP service program; a service program is called by MCF (PCBL0031); nothing was executed"), "{code} {out}\n{messages}");

    // An MHP with the transaction attribute and a program with EXEC SQL.
    let sql_service = "    IF RPC-C = 9\n        EXEC SQL COMMIT END-EXEC\n    END-IF\n";
    let (code, out, messages) = run_with(&p, &[], &desc(&format!("{}{}{}", ok_term, app("A", "SV", "ans", ""), msg("A", "TERM1", "X", ""))), &main_round(false), &[("SV", sql_service)]);
    assert!(code != 0 && out.is_empty() && messages.contains("not supported: an MHP with the transaction attribute in a run with EXEC SQL, whose database would be a resource manager of its transactions, which the run does not commit or roll back with it; nothing was executed"), "{code} {out}\n{messages}");

    // No date or time in the message, and no `now` in the description.
    let (code, out, messages) = run_with(&p, &[], &desc(&format!("{}{}{}", ok_term, ok_app, ok_msg)), &main_round(false), &[("SV", RECV)]);
    assert!(code != 0 && out == "" && messages.contains("the program needs the date or time of a received message, but there is no `now` in the description of the input, and no date or time in the message"), "{code} {out}\n{messages}");

    // RECEIVE in the main program, not in the service function of an MHP: 72000 (TCPI0069).
    let in_main = format!("{}{}{}{}    DISPLAY 'RECV ' MF-STATUS\n", "    MOVE 'OPEN    ' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA\n", "    MOVE 'OPEN    ' TO OC-CODE\n    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE\n", "    DISPLAY 'BEFORE'\n", RECV);
    let (code, out, messages) = run_with(&p, &[], &desc(""), &in_main, &[]);
    assert_eq!((code, out.as_str()), (0, "BEFORE\nRECV 72000\n"), "{messages}");
}

/// The example of the guide (docs/using/input/README.md#opentp1, MCF on TCP/IP): a description
/// with one application and one message; the MHP replies to the message and displays the status
/// of MAINLOOP (PCBL0031, PCBL0077, PCBL0081, PCBL0082, TCPI0069, TCPI0071).
#[test]
fn the_example_of_the_guide_runs_pcbl0031_pcbl0077_pcbl0081_pcbl0082_tcpi0069_tcpi0071() {
    let p = Place::new("mcf-example");
    let description = "format = 1
[opentp1]
atomic-update = true

[[opentp1.mcf-terminals]]
name = \"TERM1\"
reply = true

[[opentp1.mcf-applications]]
name = \"GREET\"
program = \"GREETPGM\"
type = \"ans\"

[[opentp1.mcf-messages]]
application = \"GREET\"
terminal = \"TERM1\"
data = \"WORLD\"
date = \"20261228\"
time = \"12345600\"
";
    let main = fixed(
        "IDENTIFICATION DIVISION.
PROGRAM-ID. MHPMAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 RPC-AREA.
   02 RPC-CODE PIC X(8).
   02 RPC-STATUS PIC X(5).
   02 FILLER PIC X(3).
   02 RPC-C PIC S9(9) COMP VALUE 0.
01 MCF-OPEN-CLOSE.
   02 OC-CODE PIC X(8).
   02 OC-STATUS PIC X(5).
   02 FILLER PIC X(3).
   02 OC-C PIC S9(9) COMP VALUE 0.
   02 OC-D PIC X(12) VALUE LOW-VALUE.
01 MCF-MAIN.
   02 MM-CODE PIC X(8) VALUE 'MAINLOOP'.
   02 MM-STATUS PIC X(5).
   02 FILLER PIC X(3).
   02 MM-C PIC X(16) VALUE LOW-VALUE.
PROCEDURE DIVISION.
    MOVE 'OPEN    ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    MOVE 'OPEN    ' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    CALL 'CBLDCMCF' USING MCF-MAIN
    DISPLAY 'MCF ' MM-STATUS
    MOVE 'CLOSE   ' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    MOVE 'CLOSE   ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    STOP RUN.
",
    );
    let service = fixed(
        "IDENTIFICATION DIVISION.
PROGRAM-ID. GREETPGM.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 MCF-RECV.
   02 MF-CODE PIC X(8).
   02 MF-STATUS PIC X(5).
   02 FILLER PIC X(3).
   02 MF-C PIC X(4) VALUE 'FRST'.
   02 FILLER PIC X(4).
   02 FILLER PIC X(8).
   02 FILLER PIC X(8).
   02 MF-G PIC S9(9) COMP VALUE 1024.
   02 MF-H PIC X(4) VALUE SPACES.
   02 FILLER PIC X(4).
   02 FILLER PIC X(4).
   02 FILLER PIC X(4).
   02 FILLER PIC X(8).
   02 FILLER PIC X(4).
   02 FILLER PIC X(8).
   02 FILLER PIC X(4).
   02 MF-M4 PIC S9(9) COMP VALUE 0.
   02 MF-M5 PIC S9(9) COMP VALUE 0.
   02 FILLER PIC X(1).
   02 MF-M7 PIC X(1) VALUE '1'.
   02 FILLER PIC X(14) VALUE LOW-VALUE.
01 MCF-ID2.
   02 FILLER PIC X(4) VALUE SPACES.
   02 MF-TERM PIC X(8) VALUE SPACES.
   02 FILLER PIC X(8) VALUE SPACES.
   02 FILLER PIC X(8) VALUE SPACES.
   02 FILLER PIC X(28) VALUE LOW-VALUE.
01 MCF-SEG.
   02 MF-U PIC S9(9) COMP VALUE 0.
   02 FILLER PIC X(8) VALUE LOW-VALUE.
   02 MF-DATA PIC X(1024) VALUE SPACES.
PROCEDURE DIVISION.
    MOVE 'RECEIVE ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-RECV MCF-ID2 MCF-SEG
    IF MF-STATUS = '00000'
        MOVE 'REPLY   ' TO MF-CODE
        MOVE SPACES TO MF-C MF-TERM
        MOVE 0 TO MF-G
        MOVE 'EMI ' TO MF-H
        MOVE 5 TO MF-U
        MOVE 'HELLO' TO MF-DATA
        CALL 'CBLDCMCF' USING MCF-RECV MCF-ID2 MCF-SEG
    END-IF
    EXIT PROGRAM.
",
    );
    p.write("mhp.toml", description);
    p.write("MHP.cbl", &main);
    p.write("GREETPGM.cbl", &service);
    let arguments = ["run", "--preprocess", "--dialect", "MF", "--input", "mhp.toml", "MHP.cbl", "GREETPGM.cbl"];
    let (code, out, messages) = shown(p.command(&arguments).output().unwrap());
    assert_eq!((code, out.as_str()), (0, "MCF 00000\n"), "{messages}");
    assert!(messages.contains("OpenTP1: MCF REPLY to TERM1, 5 bytes: HELLO"), "{messages}");
}

/// CBLDCMCF('OPEN    ') (PCBL0082), ('MAINLOOP') (PCBL0081) and ('CLOSE   ') (PCBL0077) in the
/// main program: 70901 for OPEN before CBLDCRPC('OPEN    ') and for MAINLOOP before it; 70900 for
/// C of OPEN not 0, 72016 for D of OPEN, C of MAINLOOP or D of CLOSE, 70901 for OPEN again and
/// 72028 for a request code which is none.
#[test]
fn lifecycle_statuses_pcbl0077_pcbl0081_pcbl0082() {
    let p = Place::new("mcf-lifecycle");
    let empty = desc("mcf-messages = []\n");
    let before_rpc = "    MOVE 'OPEN    ' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'OPEN BEFORE RPC ' OC-STATUS
    MOVE 'MAINLOOP' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'LOOP BEFORE RPC ' ON-STATUS
    MOVE 'OPEN    ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    MOVE 1 TO OC-C
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'C 1 ' OC-STATUS
    MOVE 0 TO OC-C
    MOVE 'X' TO OC-D(1:1)
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'D ' OC-STATUS
    MOVE LOW-VALUE TO OC-D
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'AGAIN ' OC-STATUS
    MOVE 'CLOSE   ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
";
    let (code, out, messages) = run_with(&p, &[], &empty, before_rpc, &[]);
    let expected = "OPEN BEFORE RPC 70901\nLOOP BEFORE RPC 70901\nC 1 70900\nD 72016\nAGAIN 70901\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");

    let good = "    MOVE 'OPEN    ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    MOVE 'OPEN    ' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'OPEN ' OC-STATUS
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'OPEN AGAIN ' OC-STATUS
    MOVE 'X' TO ON-C(1:1)
    MOVE 'MAINLOOP' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'LOOP C ' ON-STATUS
    MOVE LOW-VALUE TO ON-C
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'LOOP ' ON-STATUS
    MOVE 'X' TO OC-D(1:1)
    MOVE 'CLOSE   ' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'CLOSE D ' OC-STATUS
    MOVE LOW-VALUE TO OC-D
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'CLOSE ' OC-STATUS
    MOVE 'XX' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'WRONG ' OC-STATUS
    MOVE 'CLOSE   ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
";
    let (code, out, messages) = run_with(&p, &[], &empty, good, &[]);
    let expected = "OPEN 00000\nOPEN AGAIN 70901\nLOOP C 72016\nLOOP 00000\nCLOSE D 72016\nCLOSE 00000\nWRONG 72028\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}

/// A run with `[opentp1]` and no `mcf-messages` refuses CBLDCMCF('MAINLOOP') (PCBL0081), and so
/// does one in a transaction (PROG0112 of 3000-3-D51-A0); the description of the input gives the
/// one and the run the other.
#[test]
fn mainloop_needs_messages_and_no_transaction_pcbl0081() {
    let p = Place::new("mcf-mainloop");
    let start = "    MOVE 'OPEN    ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    MOVE 'OPEN    ' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
";
    let procedure = format!("{start}    DISPLAY 'BEFORE'\n    MOVE 'MAINLOOP' TO ON-CODE\n    CALL 'CBLDCMCF' USING MCF-ONE\n");
    let (code, out, messages) = run_with(&p, &[], &desc(""), &procedure, &[]);
    assert!(code != 0 && out == "BEFORE\n", "{code} {out}\n{messages}");
    assert!(messages.contains("CALL 'CBLDCMCF' with the request code 'MAINLOOP' (PCBL0081) gets the messages of [[opentp1.mcf-messages]], which the description of the input does not have; mcf-messages = [] is for none"), "{messages}");

    let in_trn = format!(
        "{start}    MOVE 'BEGIN' TO TRN-CODE\n    CALL 'CBLDCTRN' USING TRN-AREA\n    DISPLAY 'BEFORE'\n    MOVE 'MAINLOOP' TO ON-CODE\n    CALL 'CBLDCMCF' USING MCF-ONE\n"
    );
    let (code, out, messages) = run_with(&p, &[], &desc(""), &in_trn, &[]);
    assert!(code != 0 && out.ends_with("BEFORE\n"), "{code} {out}\n{messages}");
    assert!(messages.contains("not supported: CALL 'CBLDCMCF' with the request code 'MAINLOOP' (PCBL0081) in a transaction, which the run does not execute; the MHP processes each message in a transaction of its own (PROG0112 of 3000-3-D51-A0)"), "{messages}");
}

/// TEMPGET and TEMPPUT in format 2 (PCBL0096, PCBL0097): T is 9(4) COMP at byte 0, U X(4) and
/// V at byte 6; G is below 7 gives 72036, a length not above 6 or above tempsize 72035, and
/// TEMPGET returns the length plus 6.
#[test]
fn temporary_memory_format2_pcbl0096_pcbl0097() {
    let p = Place::new("mcf-temp2");
    let description = desc_with("now = 2026-12-28T03:04:05+09:00\n", &format!("{}{}{}{}{}", term("TERM1", ""), app("TEMP", "SVTEMP", "cont", "tempsize = 5\n"), app("DEF", "SVDEF", "cont", ""), msg("TEMP", "TERM1", "HELLO", ""), msg("DEF", "TERM1", "HELLO", "")));
    let proc = format!(
        "{RECV}    MOVE SPACES TO MF-C4 MF-D4
    MOVE SPACES TO M2-P M2-O M2-Q M2-R
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE '2' TO MF-M7
    MOVE 11 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET-F2
    MOVE TGF-T TO SHOW-LEN
    DISPLAY 'GET2 ' MF-STATUS ' ' SHOW-LEN
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE '2' TO MF-M7
    MOVE 11 TO TPF-T
    MOVE 'HELLO' TO TPF-V
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT-F2
    DISPLAY 'PUT2 ' MF-STATUS
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE '2' TO MF-M7
    MOVE 11 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET-F2
    MOVE TGF-T TO SHOW-LEN
    DISPLAY 'GET2B ' MF-STATUS ' ' SHOW-LEN
    DISPLAY 'DATA2 [' TGF-V(1:5) ']'
    MOVE 6 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET-F2
    DISPLAY 'G6 ' MF-STATUS
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE '2' TO MF-M7
    MOVE 6 TO TPF-T
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT-F2
    DISPLAY 'PUT2 6 ' MF-STATUS
    MOVE 12 TO TPF-T
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT-F2
    DISPLAY 'PUT2 12 ' MF-STATUS
"
    );
    let def = format!(
        "{RECV}    MOVE SPACES TO MF-C4 MF-D4
    MOVE SPACES TO M2-P M2-O M2-Q M2-R
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE 18 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    MOVE TG-T TO SHOW-LEN
    DISPLAY 'DEF GET ' MF-STATUS ' ' SHOW-LEN
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE 50 TO TP-T
    MOVE 'X' TO TP-V
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'DEF PUT ' MF-STATUS
"
    );
    let (code, out, messages) = run_with(&p, &[], &description, &main_round(true), &[("SVTEMP", &proc), ("SVDEF", &def)]);
    let expected = "MCF OPEN 00000\nGET2 00000 0011\nPUT2 00000\nGET2B 00000 0011\nDATA2 [HELLO]\nG6 72036\nPUT2 6 72035\nPUT2 12 72035\nDEF GET 72013 4096\nDEF PUT 00000\nMCF LOOP 00000\nMCF CLOSE 00000\nRPC CLOSE 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
}

/// The names of MCF events (3.10, table 3-13, of 3000-3-D51-A0; 5.2.1, table 5-1, of 3000-3-D70-60) in mcf-applications.
/// mcfaalcap has kind=user, the default, and kind=mcf, and names are unique only within a kind (3000-3-D52-E0): with `mcf` it is an
/// MHP which MCF starts itself, refused before anything runs; without `kind` the description has to say it; with `user` it is
/// an application like any other, as UCMDEVT is, whose kind is user.
#[test]
fn an_mhp_for_an_mcf_event_is_refused_3000_3_d51_a0_3_10_3000_3_d70_60_5_2_1_3000_3_d52_e0() {
    let p = Place::new("mcf-event");
    let run = |events: &str, name: &str, kind: &str| {
        let description = desc(&format!("{}{}{}", term("TERM1", ""), app(name, "SV", "noans", kind), msg(name, "TERM1", "X", ""))).replace("mcf-events = []\n", events);
        run_with(&p, &[], &description, &format!("    DISPLAY 'STARTED'\n{}", main_round(false)), &[("SV", "    DISPLAY 'SERVED'\n")])
    };
    let refused = |events: &str, name: &str, kind: &str, text: &str| {
        let (code, out, messages) = run(events, name, kind);
        assert!(code != 0 && out.is_empty() && messages.contains(text), "{name} {kind}: {code} {out}\n{messages}");
    };
    for name in [
        "ERREVT1", "ERREVT2", "ERREVT3", "ERREVT4", "ERREVTA", "SERREVT", "SCMPEVT", "CERREVT", "VERREVT", "COPNEVT", "VOPNEVT", "CCLSEVT", "VCLSEVT", "RHLDEVT", "MDELEVT",
    ] {
        let rest = match name {
            "ERREVT2" | "ERREVT3" => "To run the other applications, take it out and do not write mcf-events: the run then stops where an MHP ends in a way which gives this event",
            "SCMPEVT" => "To run the other applications, take it out and do not write mcf-events: the run then stops where a SEND asks for this event",
            _ => "To run the other applications, take it out: the run then does not show what this MHP does",
        };
        refused("", name, "kind = \"mcf\"\n", &format!("not supported: the application {name} with kind \"mcf\" is the MHP of an MCF event (3.10 of 3000-3-D51-A0; 5.2.1 of 3000-3-D70-60), which MCF starts itself and the run does not carry out. {rest}"));
        refused("", name, "", &format!("the application {name} has the name of an MCF event (3.10 of 3000-3-D51-A0; 5.2.1 of 3000-3-D70-60) and needs kind: \"user\" for an application of your own, \"mcf\" for the MHP of the event (kind of mcfaalcap; 3000-3-D52-E0)"));
        let (code, out, messages) = run("", name, "kind = \"user\"\n");
        assert_eq!((code, out.as_str()), (0, "STARTED\nSERVED\n"), "{name}: {messages}");
    }
    for name in ["UCMDEVT", "MYEVT", "errevt3"] {
        let (code, out, messages) = run("", name, "");
        assert_eq!((code, out.as_str()), (0, "STARTED\nSERVED\n"), "{name}: {messages}");
    }
    refused("", "UCMDEVT", "kind = \"mcf\"\n", "kind \"mcf\" is for the MHP of an MCF event, and UCMDEVT is not the name of one (3.10 of 3000-3-D51-A0; 5.2.1 of 3000-3-D70-60); an application of your own has kind \"user\" or none");
    refused("", "A", "kind = \"event\"\n", "kind must be \"user\" or \"mcf\", as kind of mcfaalcap is (3000-3-D52-E0)");
    for events in ["mcf-events = [\"ERREVT3\"]\n", "mcf-events = true\n"] {
        refused(events, "A", "", "not supported: mcf-events can only be [], for a system which has no MHP for any MCF event; the run does not carry out such an MHP. Leave mcf-events out if the system has one: the run then stops where an MHP ends in a way which gives ERREVT2 or ERREVT3, or a SEND asks for SCMPEVT");
    }
}

/// An MHP which ends without REPLY, or whose transaction rolls back at its end, gives ERREVT3 once it received the first
/// segment, else ERREVT2 (3.7.1 (3)(a) and 3.10 of 3000-3-D51-A0), whatever its type, and without the transaction attribute too
/// (3.8.3 (3) there). An MHP for it could go on with a continuation query response (2.3.5 (6)(a) of 3000-3-D70-60) or send
/// messages, so the run stops there unless `mcf-events = []` says that there is none.
#[test]
fn an_end_which_gives_an_mcf_event_needs_mcf_events_3000_3_d51_a0_3_7_1_3_8_3_3_10_3000_3_d70_60_2_3_5() {
    let p = Place::new("mcf-event-end");
    let fail = "    MOVE 'CALL' TO RPC-CODE
    MOVE 'S' TO RPC-SERVICE
    MOVE 'G' TO RPC-GROUP
    MOVE 0 TO RPC-C
    MOVE 10 TO OUT-LEN
    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN RPC-OUT
    DISPLAY 'RPC ' RPC-STATUS
";
    let received = format!("{RECV}    DISPLAY 'RECV ' MF-STATUS\n");
    let replied = format!("{received}{REPLY_SETUP}    MOVE 2 TO M3-U\n    MOVE 'OK' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'REPLY ' MF-STATUS\n");
    let committed = format!("{received}    MOVE 'COMMIT  ' TO ON-CODE\n    CALL 'CBLDCMCF' USING MCF-ONE\n    DISPLAY 'COMMIT ' ON-STATUS\n{fail}");
    let (rollback, no_reply) = ("with a rollback of its transaction", "without REPLY");
    let cases = [
        ("cont", true, format!("{replied}{fail}"), "RECV 00000\nREPLY 00000\nRPC 00311\n", rollback, "ERREVT3"),
        ("cont", true, received.clone(), "RECV 00000\n", no_reply, "ERREVT3"),
        ("cont", false, received.clone(), "RECV 00000\n", no_reply, "ERREVT3"),
        ("ans", true, format!("{replied}{fail}"), "RECV 00000\nREPLY 00000\nRPC 00311\n", rollback, "ERREVT3"),
        ("ans", true, received.clone(), "RECV 00000\n", no_reply, "ERREVT3"),
        ("ans", true, "    DISPLAY 'NONE'\n".to_string(), "NONE\n", no_reply, "ERREVT2"),
        ("noans", true, format!("{received}{fail}"), "RECV 00000\nRPC 00311\n", rollback, "ERREVT3"),
        ("noans", true, committed, "RECV 00000\nCOMMIT 00000\nRPC 00311\n", rollback, "ERREVT3"),
        ("noans", true, fail.to_string(), "RPC 00311\n", rollback, "ERREVT2"),
    ];
    let main = format!("{}    DISPLAY 'LOOP ' ON-STATUS\n", main_round(false));
    for (kind, transaction, service, shown, how, event) in &cases {
        let stated = desc_with(
            "now = 2026-12-28T03:04:05+09:00\n",
            &format!("{}{}{}[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nstatus = \"00311\"\n", term("TERM1", "reply = true\n"), app("APPL", "SV", kind, ""), msg("APPL", "TERM1", "X", "")),
        )
        .replace("atomic-update = true", &format!("atomic-update = {transaction}"));
        let (code, out, messages) = run_with(&p, &[], &stated, &main, &[("SV", service)]);
        assert_eq!((code, out), (0, format!("{shown}LOOP 00000\n")), "{kind} {how}: {messages}");
        assert!(!messages.contains("OpenTP1: MCF REPLY"), "{kind} {how}: {messages}");

        let (code, out, messages) = run_with(&p, &[], &stated.replace("mcf-events = []\n", ""), &main, &[("SV", service)]);
        let text = format!(
            "not supported: the MHP of the application APPL, for the logical terminal TERM1, ended {how}, which gives the MCF event {event} (3.7.1 (3) and 3.10 of 3000-3-D51-A0), and the description does not say whether the system has an MHP for it. If the system has no MHP for any MCF event, write mcf-events = [] in [opentp1]; if it has one for {event}, the run cannot go on here, as it does not carry out that MHP"
        );
        assert!(code != 0 && out == *shown && messages.contains(&text) && !messages.contains("OpenTP1: MCF REPLY"), "{kind} {how}: {code} {out}\n{messages}");
    }
}

/// Data name V of SEND asks for SCMPEVT, the event of a message sent, whose MHP the run does not carry out: on AIX and HP-UX with
/// bit 4 of V, on Linux and Windows with bit 28 (format 1, 8 bytes) or 12 (format 2, 2 bytes), counted from the right end
/// (pp. 238 and 239 of 3000-3-D70-60, TCPI0073; 2.3.1 there). The description does not say the platform, so either stops the run
/// before the message is put out, unless `mcf-events = []` says that no MHP is defined, when the bit is without effect. LOW-VALUE,
/// spaces, the other bits of these bytes and the same bit of other bytes do not ask for it; nor does a SEND which fails.
#[test]
fn send_which_asks_for_scmpevt_needs_mcf_events_tcpi0073_3000_3_d70_60_2_3_1() {
    let p = Place::new("mcf-scmpevt");
    let stated = desc_with("now = 2026-12-28T03:04:05+09:00\n", &format!("{}{}{}", term("TERM1", ""), app("NOTE", "SV", "noans", ""), msg("NOTE", "TERM1", "X", "")));
    let unstated = stated.replace("mcf-events = []\n", "");
    let send = |fmt2: bool, terminal: &str, v: &str| {
        let (seven, area, name, length) = if fmt2 { ("2", "MCF-ID3-F2", "M3F", 9) } else { ("1", "MCF-ID3", "M3", 5) };
        format!(
            "{RECV}{SEND_SETUP}    MOVE '{seven}' TO MF-M7
    MOVE '{terminal}' TO M2-P
    MOVE {length} TO {name}-U
    MOVE 'HELLO' TO {name}-W
    MOVE {v}
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 {area}
    DISPLAY 'SEND ' MF-STATUS
"
        )
    };
    let sent = "OpenTP1: MCF SEND to TERM1, 5 bytes: HELLO";
    for (fmt2, v, byte, platforms) in [
        (false, "X'10' TO M3-V(8:1)", 8, "AIX and HP-UX"),
        (false, "X'10' TO M3-V(5:1)", 5, "Linux and Windows"),
        (true, "X'10' TO M3F-V(2:1)", 2, "AIX and HP-UX"),
        (true, "X'10' TO M3F-V(1:1)", 1, "Linux and Windows"),
        (false, "ALL X'FF' TO M3-V", 8, "AIX and HP-UX"),
    ] {
        let (code, out, messages) = run_with(&p, &[], &unstated, &main_round(false), &[("SV", &send(fmt2, "TERM1", v))]);
        let text = format!(
            "not supported: CALL 'CBLDCMCF' with the request code 'SEND' (PCBL0088) with the bit X\"10\" of byte {byte} of data name V, which asks for the MCF event SCMPEVT on {platforms} (pp. 238 and 239 of 3000-3-D70-60), and the description does not say whether the system has an MHP for it. The run does not know the platform of the system, so the bit counts on every platform. If the system has no MHP for any MCF event, write mcf-events = [] in [opentp1]; if it has one for SCMPEVT, the run cannot go on here, as it does not carry out that MHP; nothing of the call was executed"
        );
        assert!(code != 0 && out.is_empty() && messages.contains(&text) && !messages.contains("OpenTP1: MCF SEND"), "{v}: {code} {out}\n{messages}");
        let (code, out, messages) = run_with(&p, &[], &stated, &main_round(false), &[("SV", &send(fmt2, "TERM1", v))]);
        assert!(code == 0 && out == "SEND 00000\n" && messages.contains(sent), "{v}: {code} {out}\n{messages}");
        let (code, out, messages) = run_with(&p, &[], &unstated, &main_round(false), &[("SV", &send(fmt2, "NOPE", v))]);
        assert_eq!((code, out.as_str()), (0, "SEND 72001\n"), "{v}: {messages}");
    }
    for (fmt2, v) in [
        (false, "LOW-VALUE TO M3-V"),
        (false, "SPACES TO M3-V"),
        (false, "ALL X'EF' TO M3-V"),
        (false, "X'20' TO M3-V(8:1)"),
        (false, "X'08' TO M3-V(5:1)"),
        (false, "ALL X'10' TO M3-V(1:4)"),
        (false, "ALL X'10' TO M3-V(6:2)"),
        (true, "LOW-VALUE TO M3F-V"),
        (true, "SPACES TO M3F-V"),
        (true, "ALL X'EF' TO M3F-V"),
        (true, "X'20' TO M3F-V(2:1)"),
        (true, "X'08' TO M3F-V(1:1)"),
    ] {
        let (code, out, messages) = run_with(&p, &[], &unstated, &main_round(false), &[("SV", &send(fmt2, "TERM1", v))]);
        assert!(code == 0 && out == "SEND 00000\n" && messages.contains(sent), "{v}: {code} {out}\n{messages}");
    }
}

/// The end of a continuation query response deletes its temporary memory, and an MHP which ends without REPLY ends it, as an
/// abnormal end ("継続問い合わせ応答の終了", 3.6.6 (3), p. 206 of 3000-3-D51-A0): the next MHP of that logical terminal
/// gets the zeros of the initial state (3.6.6 (2)(a), p. 205). REPLY keeps it, and so does the end at another terminal.
#[test]
fn temporary_memory_ends_without_reply_3000_3_d51_a0_3_6_6() {
    let p = Place::new("mcf-temp-end");
    let messages: String = [("TERM1", "PUT"), ("TERM2", "PUT"), ("TERM1", "END"), ("TERM1", "END"), ("TERM2", "END")].iter().map(|(t, data)| msg("KEEP", t, data, "")).collect();
    let description = desc_with(
        "now = 2026-12-28T03:04:05+09:00\n",
        &format!("{}{}{}{messages}", term("TERM1", "reply = true\n"), term("TERM2", "reply = true\n"), app("KEEP", "SVKEEP", "cont", "tempsize = 10\n")),
    );
    let keep = format!(
        "    MOVE 'FRST' TO MF-C4
    MOVE 1024 TO MF-G
    MOVE SPACES TO MF-H
    MOVE SPACES TO M2-O M2-P M2-Q M2-R
{RECV}    MOVE SPACES TO MF-C4
    DISPLAY M2-P(1:5) ' ' M3-W(1:3) ' ' MF-STATUS
    MOVE SPACES TO M2-P
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE 18 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    MOVE TG-T TO SHOW-LEN
    IF TG-V(1:10) = LOW-VALUE
        DISPLAY 'GET ' MF-STATUS ' ' SHOW-LEN ' ZEROS'
    ELSE
        DISPLAY 'GET ' MF-STATUS ' ' SHOW-LEN ' ' TG-V(1:5)
    END-IF
    IF M3-W(1:3) = 'PUT'
        PERFORM PUT-AND-REPLY
    END-IF
    EXIT PROGRAM.
PUT-AND-REPLY.
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE 5 TO TP-T
    MOVE 'FIRST' TO TP-V
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'PUT ' MF-STATUS
{REPLY_SETUP}    MOVE 2 TO M3-U
    MOVE 'OK' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'REPLY ' MF-STATUS.
LAST-PARAGRAPH.
"
    );
    let (code, out, messages) = run_with(&p, &[], &description, &main_round(false), &[("SVKEEP", &keep)]);
    let put = |t: &str| format!("{t} PUT 00000\nGET 00000 0010 ZEROS\nPUT 00000\nREPLY 00000\n");
    let expected = format!(
        "{}{}TERM1 END 00000\nGET 00000 0005 FIRST\nTERM1 END 00000\nGET 00000 0010 ZEROS\nTERM2 END 00000\nGET 00000 0005 FIRST\n",
        put("TERM1"),
        put("TERM2")
    );
    assert_eq!((code, out), (0, expected), "{messages}");
}

/// A service program of type "cont" for the tests of rollback: it shows the temporary memory, and the message tells what it
/// does then: PUT updates and replies; ROLL does too, then calls COMMIT and ROLLBACK 'RTN '; CEND calls CONTEND, replies and
/// rolls back; FAIL updates, replies and calls the service S, whose status 00311 lets the transaction only roll back.
fn temp_rollback_service() -> String {
    let temp_put = "    MOVE SPACES TO MF-C4 MF-H
    MOVE SPACES TO M2-O M2-P M2-Q M2-R
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'PUT ' MF-STATUS";
    format!(
        "    MOVE 'FRST' TO MF-C4
    MOVE 1024 TO MF-G
    MOVE SPACES TO MF-H
    MOVE SPACES TO M2-O M2-P M2-Q M2-R
{RECV}    MOVE M3-W(1:4) TO SHORT
    DISPLAY M2-P(1:5) ' ' SHORT ' ' MF-STATUS
    MOVE SPACES TO MF-C4 M2-P
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE 18 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    MOVE TG-T TO SHOW-LEN
    IF TG-V(1:10) = LOW-VALUE
        DISPLAY 'GET ' MF-STATUS ' ' SHOW-LEN ' ZEROS'
    ELSE
        DISPLAY 'GET ' MF-STATUS ' ' SHOW-LEN ' ' TG-V(1:3)
    END-IF
    MOVE 3 TO TP-T
    MOVE 'NEW' TO TP-V
    EVALUATE SHORT
        WHEN 'PUT '
            MOVE 'OLD' TO TP-V
            PERFORM UPDATE-IT
            PERFORM REPLY-IT
        WHEN 'ROLL'
            PERFORM UPDATE-IT
            PERFORM REPLY-IT
            MOVE 'COMMIT  ' TO ON-CODE
            CALL 'CBLDCMCF' USING MCF-ONE
            DISPLAY 'COMMIT ' ON-STATUS
            PERFORM ROLL-BACK
        WHEN 'CEND'
            MOVE 'CONTEND ' TO ON-CODE
            CALL 'CBLDCMCF' USING MCF-ONE
            DISPLAY 'CONTEND ' ON-STATUS
            PERFORM REPLY-IT
            PERFORM ROLL-BACK
        WHEN 'FAIL'
            PERFORM UPDATE-IT
            PERFORM REPLY-IT
            MOVE 'CALL' TO RPC-CODE
            MOVE 'S' TO RPC-SERVICE
            MOVE 'G' TO RPC-GROUP
            MOVE 0 TO RPC-C
            MOVE 10 TO OUT-LEN
            CALL 'CBLDCRPC' USING RPC-AREA RPC-IN RPC-OUT
            DISPLAY 'RPC ' RPC-STATUS
    END-EVALUATE
    EXIT PROGRAM.
UPDATE-IT.
{temp_put}.
REPLY-IT.
{REPLY_SETUP}    MOVE 2 TO M3-U
    MOVE 'OK' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'REPLY ' MF-STATUS.
ROLL-BACK.
    CALL 'CBLDCMCF' USING MCF-ROLLBACK
    DISPLAY 'ROLLBACK ' RB-STATUS.
LAST-PARAGRAPH.
"
    )
}

/// Runs messages of the terminal and data given with [`temp_rollback_service`].
fn temp_rollback(name: &str, messages: &[(&str, &str)]) -> (i32, String, String) {
    let p = Place::new(name);
    let messages: String = messages.iter().map(|(t, data)| msg("KEEP", t, data, "")).collect();
    let terminals = term("TERM1", "reply = true\n") + &term("TERM2", "reply = true\n");
    let service = "[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nstatus = \"00311\"\n";
    let description = desc_with("now = 2026-12-28T03:04:05+09:00\n", &format!("{terminals}{}{messages}{service}", app("KEEP", "SVKEEP", "cont", "tempsize = 10\n")));
    run_with(&p, &[], &description, &main_round(false), &[("SVKEEP", &temp_rollback_service())])
}

/// ROLLBACK 'RTN ' cancels what the MHP did since it started (PCBL0087), TEMPPUT too: the temporary memory is again what
/// TEMPGET gave (2.3.5 (4)(d), pp. 94 and 95 of 3000-3-D70-60), or in its initial state if there was none. CONTEND is cancelled as
/// well. No ERREVT3 comes of it (3.7.1 (3) of 3000-3-D51-A0), so the response goes on. COMMIT before it gives 72000 in an
/// application of type "cont" and commits nothing (PCBL0078).
#[test]
fn rollback_cancels_tempput_pcbl0078_pcbl0087_pcbl0097_3000_3_d70_60_2_3_5() {
    let (code, out, messages) = temp_rollback(
        "mcf-temp-rollback",
        &[("TERM1", "PUT "), ("TERM1", "ROLL"), ("TERM1", "CEND"), ("TERM1", "SHOW"), ("TERM2", "ROLL"), ("TERM2", "SHOW")],
    );
    let expected = "TERM1 PUT  00000\nGET 00000 0010 ZEROS\nPUT 00000\nREPLY 00000\n\
                    TERM1 ROLL 00000\nGET 00000 0003 OLD\nPUT 00000\nREPLY 00000\nCOMMIT 72000\nROLLBACK 00000\n\
                    TERM1 CEND 00000\nGET 00000 0003 OLD\nCONTEND 00000\nREPLY 00000\nROLLBACK 00000\n\
                    TERM1 SHOW 00000\nGET 00000 0003 OLD\n\
                    TERM2 ROLL 00000\nGET 00000 0010 ZEROS\nPUT 00000\nREPLY 00000\nCOMMIT 72000\nROLLBACK 00000\n\
                    TERM2 SHOW 00000\nGET 00000 0010 ZEROS\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    assert_eq!(messages.matches("OpenTP1: MCF REPLY").count(), 1, "{messages}");
}

/// A transaction which rolls back at the end of the MHP cancels TEMPPUT (2.3.5 (4)(d) of 3000-3-D70-60) and gives ERREVT3 (3.7.1 (3)(a)
/// of 3000-3-D51-A0); without an MHP for it the continuation query response ends (3.6.6 (4) there; 2.3.5 (6)(b), p. 96 of
/// 3000-3-D70-60) and the temporary memory is deleted (3.6.6 (3)): the next MHP gets zeros, neither the new nor the old data.
#[test]
fn rollback_at_the_end_ends_the_response_3000_3_d51_a0_3_6_6_3000_3_d70_60_2_3_5() {
    let (code, out, messages) = temp_rollback("mcf-temp-fail", &[("TERM1", "PUT "), ("TERM1", "FAIL"), ("TERM1", "SHOW")]);
    let expected = "TERM1 PUT  00000\nGET 00000 0010 ZEROS\nPUT 00000\nREPLY 00000\n\
                    TERM1 FAIL 00000\nGET 00000 0003 OLD\nPUT 00000\nREPLY 00000\nRPC 00311\n\
                    TERM1 SHOW 00000\nGET 00000 0010 ZEROS\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");
    assert_eq!(messages.matches("OpenTP1: MCF REPLY").count(), 1, "{messages}");
}

fn spp_service(name: &str, procedure: &str) -> String {
    fixed(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{MCF_AREAS}LINKAGE SECTION.\n01 L-IN PIC X(20).\n01 L-LEN PIC S9(9) COMP.\n01 L-OUT PIC X(20).\n01 L-ROOM PIC S9(9) COMP.\nPROCEDURE DIVISION USING L-IN L-LEN L-OUT L-ROOM.\n{procedure}    MOVE 'OK' TO L-OUT(1:2)\n    MOVE 2 TO L-ROOM\n    EXIT PROGRAM.\n"
    ))
}

/// CBLDCMCF in a service program of an SPP (PCBL0030): RECEIVE, REPLY, COMMIT, ROLLBACK, CONTEND,
/// TEMPGET and TEMPPUT give 72000, as their pages say for SPP; SEND in a transaction of an SPP is
/// refused as not executed by this run (TCPI0073 72000 outside one).
#[test]
fn mcf_in_an_spp_service_program_pcbl0030_pcbl0078_pcbl0083_pcbl0087_pcbl0096_pcbl0097_tcpi0073() {
    let p = Place::new("mcf-spp");
    let description = desc(&format!("{}", term("TERM1", "reply = true\n") + "[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nprogram = \"SVSPP\"\n"));
    let service = format!(
        "{RECV}    DISPLAY 'RECV ' MF-STATUS
{REPLY_SETUP}    MOVE 5 TO M3-U
    MOVE 'R' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'REPLY ' MF-STATUS
    MOVE 'COMMIT  ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'COMMIT ' ON-STATUS
    CALL 'CBLDCMCF' USING MCF-ROLLBACK
    DISPLAY 'ROLLBACK ' RB-STATUS
    MOVE 'CONTEND ' TO ON-CODE
    CALL 'CBLDCMCF' USING MCF-ONE
    DISPLAY 'CONTEND ' ON-STATUS
    MOVE SPACES TO MF-H
    MOVE 'TEMPGET ' TO MF-CODE
    MOVE 18 TO MF-G
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET
    DISPLAY 'GET ' MF-STATUS
    MOVE 0 TO MF-G
    MOVE 'TEMPPUT ' TO MF-CODE
    MOVE 5 TO TP-T
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT
    DISPLAY 'PUT ' MF-STATUS
{SEND_SETUP}    MOVE 'TERM1' TO M2-P
    MOVE 3 TO M3-U
    MOVE 'ABC' TO M3-W
    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3
    DISPLAY 'SEND ' MF-STATUS
"
    );
    let call = "    MOVE 'OPEN    ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    MOVE 'CALL' TO RPC-CODE
    MOVE 'S' TO RPC-SERVICE
    MOVE 'G' TO RPC-GROUP
    MOVE 0 TO RPC-C
    MOVE 10 TO OUT-LEN
    MOVE SPACES TO OUT-DATA
    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN RPC-OUT
    DISPLAY 'RPC ' RPC-STATUS
    MOVE 'CLOSE   ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
";
    let own = [("SVSPP", spp_service("SVSPP", &service))];
    let (code, out, messages) = run_mcf(&p, &[], &description, call, &own);
    let expected = "RECV 72000\nREPLY 72000\nCOMMIT 72000\nROLLBACK 72000\nCONTEND 72000\nGET 72000\nPUT 72000\nSEND 72000\nRPC 00000\n";
    assert_eq!((code, out.as_str()), (0, expected), "{messages}");

    let main_trn = "    MOVE 'OPEN    ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    MOVE 'BEGIN' TO TRN-CODE
    CALL 'CBLDCTRN' USING TRN-AREA
    DISPLAY 'BEFORE'
    MOVE 'CALL' TO RPC-CODE
    MOVE 'S' TO RPC-SERVICE
    MOVE 'G' TO RPC-GROUP
    MOVE 0 TO RPC-C
    MOVE 10 TO OUT-LEN
    MOVE SPACES TO OUT-DATA
    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN RPC-OUT
    DISPLAY 'RPC ' RPC-STATUS
";
    let (code, out, messages) = run_mcf(&p, &[], &description, main_trn, &own);
    assert!(code != 0 && out.starts_with("BEFORE\nRECV 72000\nREPLY 72000\nCOMMIT 72000\nROLLBACK 72000\nCONTEND 72000\nGET 72000\nPUT 72000\n"), "{code} {out}\n{messages}");
    assert!(messages.contains("not supported: CALL 'CBLDCMCF' with the request code 'SEND' (PCBL0088) in a service program of an SPP, which the run does not execute; nothing of the call was executed"), "{messages}");
}

/// The message calls of CBLDCMCF in the main program, outside the service function of an MHP,
/// give 72000: RECEIVE (PCBL0083), SEND (PCBL0088), REPLY (PCBL0085), COMMIT (PCBL0078),
/// ROLLBACK (PCBL0087), CONTEND (PCBL0079), TEMPGET (PCBL0096) and TEMPPUT (PCBL0097).
#[test]
fn mcf_message_calls_outside_a_service_program_pcbl0078_pcbl0079_pcbl0083_pcbl0085_pcbl0087_pcbl0088_pcbl0096_pcbl0097_tcpi0069_tcpi0071_tcpi0073() {
    let p = Place::new("mcf-outside");
    let description = desc(&term("TERM1", "reply = true\n"));
    let head = "    MOVE 'OPEN    ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    MOVE 'OPEN    ' TO OC-CODE
    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
    DISPLAY 'BEFORE'
";
    let cases: Vec<(&str, String)> = vec![
        ("RECEIVE", "    MOVE 'RECEIVE ' TO MF-CODE\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'RECEIVE ' MF-STATUS\n".into()),
        ("SEND", format!("{SEND_SETUP}    MOVE 'TERM1' TO M2-P\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'SEND ' MF-STATUS\n")),
        ("REPLY", format!("{REPLY_SETUP}    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'REPLY ' MF-STATUS\n")),
        ("COMMIT", "    MOVE 'COMMIT  ' TO ON-CODE\n    CALL 'CBLDCMCF' USING MCF-ONE\n    DISPLAY 'COMMIT ' ON-STATUS\n".into()),
        ("ROLLBACK", "    MOVE 'ROLLBACK' TO RB-CODE\n    CALL 'CBLDCMCF' USING MCF-ROLLBACK\n    DISPLAY 'ROLLBACK ' RB-STATUS\n".into()),
        ("CONTEND", "    MOVE 'CONTEND ' TO ON-CODE\n    CALL 'CBLDCMCF' USING MCF-ONE\n    DISPLAY 'CONTEND ' ON-STATUS\n".into()),
        ("TEMPGET", "    MOVE 'TEMPGET ' TO MF-CODE\n    MOVE SPACES TO MF-C4 MF-D4\n    MOVE 18 TO MF-G\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TGET\n    DISPLAY 'TEMPGET ' MF-STATUS\n".into()),
        ("TEMPPUT", "    MOVE 'TEMPPUT ' TO MF-CODE\n    MOVE SPACES TO MF-C4 MF-D4\n    MOVE 0 TO MF-G\n    MOVE 5 TO TP-T\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-TPUT\n    DISPLAY 'TEMPPUT ' MF-STATUS\n".into()),
    ];
    for (label, procedure) in cases {
        let (code, out, messages) = run_with(&p, &[], &description, &format!("{head}{procedure}"), &[]);
        assert_eq!((code, out.as_str()), (0, format!("BEFORE\n{label} 72000\n").as_str()), "{label}:\n{messages}");
    }
}

/// CBLDCMCF('OPEN    ') (PCBL0082), ('CLOSE   ') (PCBL0077) and ('MAINLOOP') (PCBL0081) in a
/// service program of an SPP are refused as UTP007 (PCBL0030), at every level.
#[test]
fn mcf_main_programs_in_an_spp_service_program_utp007_pcbl0030_pcbl0077_pcbl0081_pcbl0082() {
    let p = Place::new("mcf-spp-utp007");
    let description = desc("[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nprogram = \"SVSPP\"\n");
    let main = "    MOVE 'OPEN    ' TO RPC-CODE
    CALL 'CBLDCRPC' USING RPC-AREA
    DISPLAY 'BEFORE'
    MOVE 'CALL' TO RPC-CODE
    MOVE 'S' TO RPC-SERVICE
    MOVE 'G' TO RPC-GROUP
    MOVE 0 TO RPC-C
    MOVE 10 TO OUT-LEN
    MOVE SPACES TO OUT-DATA
    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN RPC-OUT
";
    let cases: Vec<(&str, &str, &str)> = vec![
        ("OPEN", "PCBL0082", "    MOVE 'OPEN    ' TO OC-CODE\n    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE\n"),
        ("CLOSE", "PCBL0077", "    MOVE 'CLOSE   ' TO OC-CODE\n    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE\n"),
        ("MAINLOOP", "PCBL0081", "    MOVE 'MAINLOOP' TO ON-CODE\n    CALL 'CBLDCMCF' USING MCF-ONE\n"),
    ];
    let point = registry().point("UTP007").unwrap();
    for (code, page, proc) in cases {
        let place = format!("CALL 'CBLDCMCF' with the request code '{code}' ({page}) from a service program, which cannot call it (PCBL0030)");
        for (level, asked) in [
            ("", ""),
            ("unguaranteed", "; unguaranteed was asked, but no choice is recorded"),
            ("measured", "; measured was asked, but no source may be measured for OPENTP1"),
        ] {
            let rule = format!("UTP007={level}");
            let options: Vec<&str> = if level.is_empty() { vec![] } else { vec!["--unspecified", rule.as_str()] };
            let own = [("SVSPP", spp_service("SVSPP", proc))];
            let (exit, out, messages) = run_mcf(&p, &options, &description, main, &own);
            assert!(exit != 0 && out == "BEFORE\n", "{code} {level}: {exit} {out}\n{messages}");
            assert!(messages.contains(&place), "{code} {level}: {messages}");
            assert!(messages.contains(&format!("(UTP007 {}, {}: ", point.name, point.class)), "{code} {level}: {messages}");
            assert!(messages.contains(&format!("web searches){asked}; no level accepts it")), "{code} {level}: {messages}");
        }
    }
}

const RPC_OPEN: &str = "    MOVE 'OPEN    ' TO RPC-CODE\n    CALL 'CBLDCRPC' USING RPC-AREA\n";
const MCF_OPEN: &str = "    MOVE 'OPEN    ' TO OC-CODE\n    CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE\n";
const MAIN_LOOP: &str = "    MOVE 'MAINLOOP' TO ON-CODE\n    CALL 'CBLDCMCF' USING MCF-ONE\n";

/// The calls of TX and TPCALL in an MHP which have a status for it, the last three of TX with a wrong value too, and what they show.
fn x_calls_of_an_mhp() -> (String, String) {
    let calls = [
        CLEAR.to_string(),
        inform(),
        tx("TXCLOSE"),
        tx("TXCOMMIT"),
        tx("TXROLLBACK"),
        tx_set("TXSETCOMMITRET", "COMMIT-RETURN", 0),
        tx_set("TXSETCOMMITRET", "COMMIT-RETURN", 2),
        tx_set("TXSETTIMEOUT", "TRANSACTION-TIMEOUT", -1),
        tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 1),
        send("X_OCTET", "", 5),
        tpcall("GREET", "GREET"),
        tpcall("NONE", "NONE"),
    ];
    let shown = "TXINFORM -005 +000 +000 +000 0\nTXCLOSE -005\nTXCOMMIT -005\nTXROLLBACK -005\nTXSETCOMMITRET 0 -005\nTXSETCOMMITRET 2 -005\nTXSETTIMEOUT -1 -005\nTXSETTRANCTL 1 -005\n";
    (calls.concat(), format!("{shown}{}{}", unchanged("GREET", 9), unchanged("NONE", 9)))
}

const GREET: &str = "[[opentp1.xatmi-services]]\ngroup = \"XG\"\nname = \"GREET\"\naccepts = [\"ALL\"]\nanswer = \"HELLO\"\n";

/// Table 4-2 has no place in an MHP for the calls of TX, but TXBEGIN outside a transaction, nor for TPCALL (PCBL0163). They give
/// TX-PROTOCOL-ERROR, the status for a call in a wrong context (PCBL0180 to PCBL0188), and TPEPROTO (PCBL0168), and change
/// nothing: the transaction of the message goes on and is committed with the message which SEND puts out. It is so in the service
/// program with and without the transaction attribute and in the main program, before and after MAINLOOP. A service program of an
/// SPP which the MHP calls is no MHP: there they are what they are in every branch.
#[test]
fn tx_and_tpcall_in_an_mhp_pcbl0163_pcbl0168_pcbl0180_pcbl0181_pcbl0182_pcbl0183_pcbl0185_pcbl0186_pcbl0187_pcbl0188() {
    let p = Place::new("mcf-tx");
    const NOW: &str = "now = 2026-12-28T03:04:05+09:00\n";
    let (calls, shown) = x_calls_of_an_mhp();
    let sends = format!("{SEND_SETUP}    MOVE 'TERM1' TO M2-P\n    MOVE 5 TO M3-U\n    MOVE 'HELLO' TO M3-W\n    CALL 'CBLDCMCF' USING MCF-AREA MCF-ID2 MCF-ID3\n    DISPLAY 'SEND ' MF-STATUS\n");
    let to_spp = "    MOVE 'CALL' TO RPC-CODE\n    MOVE 'S' TO RPC-SERVICE\n    MOVE 'G' TO RPC-GROUP\n    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN RPC-OUT\n    DISPLAY 'RPC ' RPC-STATUS\n";
    let messages_of = |rest: &str| format!("{}{}{}{GREET}{rest}", term("TERM1", ""), app("SVAPP", "SV", "noans", ""), msg("SVAPP", "TERM1", "A", ""));
    let main = format!("{RPC_OPEN}{calls}{MCF_OPEN}{MAIN_LOOP}    DISPLAY 'LOOP ' ON-STATUS\n{calls}");

    let spp = with_x_areas(spp_service("SVSPP", &format!("{CLEAR}{}", inform())));
    let description = desc_with(NOW, &("trn-expiration-time = 180\n".to_string() + &messages_of("[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nprogram = \"SVSPP\"\n")));
    let service = format!("{RECV}{calls}{}{to_spp}{sends}", tx("TXBEGIN"));
    let (code, out, messages) = run_mcf(&p, &[], &description, &main, &[("SV", mhp_service("SV", &service)), ("SVSPP", spp)]);
    let expected = format!("{shown}{shown}TXBEGIN -005\nTXINFORM +001 +000 +000 +180 0\nRPC 00000\nSEND 00000\nLOOP 00000\n{shown}");
    assert_eq!((code, out.as_str()), (0, expected.as_str()), "{messages}");
    assert!(messages.contains("OpenTP1: MCF SEND to TERM1, 5 bytes: HELLO"), "{messages}");

    // Without the transaction attribute.
    let plain = desc_with(NOW, &messages_of("")).replacen("atomic-update = true", "atomic-update = false", 1);
    let (code, out, messages) = run_with(&p, &[], &plain, &main, &[("SV", &format!("{RECV}{calls}{sends}"))]);
    assert_eq!((code, out.as_str()), (0, format!("{shown}{shown}SEND 00000\nLOOP 00000\n{shown}").as_str()), "{messages}");
    assert!(messages.contains("OpenTP1: MCF SEND to TERM1, 5 bytes: HELLO"), "{messages}");
}

/// Of the calls which table 4-2 does not allow in an MHP, TXOPEN has no status for a wrong context (UTP025; PCBL0163,
/// PCBL0184). TXBEGIN outside a transaction is allowed by the table and forbidden by its page (UTP032; PCBL0163, PCBL0180, and
/// table 5-7, PROG0195). TXOPEN is refused at every level; TXBEGIN is executed as in an SPP at `unguaranteed`.
#[test]
fn txopen_and_txbegin_in_an_mhp_utp025_utp032_pcbl0163_pcbl0180_pcbl0184_prog0195() {
    let p = Place::new("mcf-tx-points");
    let description = desc_with("now = 2026-12-28T03:04:05+09:00\n", &format!("{}{}{}", term("TERM1", ""), app("SVAPP", "SV", "noans", ""), msg("SVAPP", "TERM1", "A", "")));
    let plain = description.replacen("atomic-update = true", "atomic-update = false", 1);
    let before = "    DISPLAY 'BEFORE'\n";
    let of = |name: &str| format!("{CLEAR}{before}{}", tx(name));
    let to_service = format!("{RPC_OPEN}{MCF_OPEN}{MAIN_LOOP}");
    let open = "CALL 'TXOPEN' (PCBL0184) in an MHP, where table 4-2 of the manual does not allow it (PCBL0163)";
    let begin = "CALL 'TXBEGIN' (PCBL0180) in an MHP outside a transaction";
    check_point(&p, "UTP025", &description, &format!("{RPC_OPEN}{}", of("TXOPEN")), &[("SV", "")], open, "BEFORE\n");
    check_point(&p, "UTP025", &plain, &to_service, &[("SV", &of("TXOPEN"))], open, "BEFORE\n");
    // Without the transaction attribute nothing opened TX, so that TXBEGIN has its status for that, as in an SPP.
    check_accepted_point(&p, "UTP032", &plain, &to_service, &[("SV", mhp_service("SV", &of("TXBEGIN")))], begin, "TXBEGIN -005\n");
    // In the main program, before and after MAINLOOP: the calls in the transaction are those of an SPP until it ends, also in
    // the next one of a chain; outside it they have the status of an MHP.
    let inside = |last: &str| format!("{}{}{}", tx("TXBEGIN"), inform(), tx(last));
    let chain = format!("{}{}{}{}{}", tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 1), tx("TXCOMMIT"), tx_set("TXSETTRANCTL", "TRANSACTION-CONTROL", 0), tx("TXCOMMIT"), tx("TXCOMMIT"));
    let main = format!("{RPC_OPEN}{CLEAR}{before}{}{}{MCF_OPEN}{MAIN_LOOP}{}{chain}", inside("TXCOMMIT"), tx("TXROLLBACK"), tx("TXBEGIN"));
    let timed = description.replacen("[opentp1]\n", "[opentp1]\ntrn-expiration-time = 180\n", 1);
    let shown = "TXBEGIN +000\nTXINFORM +001 +000 +000 +180 0\nTXCOMMIT +000\nTXROLLBACK -005\nTXBEGIN +000\nTXSETTRANCTL 1 +000\nTXCOMMIT +000\nTXSETTRANCTL 0 +000\nTXCOMMIT +000\nTXCOMMIT -005\n";
    check_accepted_point(&p, "UTP032", &timed, &main, &[("SV", mhp_service("SV", RECV))], begin, shown);
    check_point(&p, "UTP025", &description, &to_service, &[("SV", &of("TXOPEN"))], open, "BEFORE\n");
}

/// A service program of an SPP which the service program of an MHP called: the guide forbids it the calls of transaction control
/// (PROG0059, PROG0112), and the pages of the calls allow them in every SPP (PCBL0139, PCBL0145, PCBL0180, PCBL0185); of an SPP
/// which such an SPP called no page tells. The main program of an MHP can begin a transaction (3.7.1 (5), PROG0112). BEGIN, U-ROLL, TXBEGIN and TXROLLBACK are refused where they
/// would do something (UTP034), and executed as in every SPP at `unguaranteed`. The others have a status for it, and a call where they only tell something is executed.
#[test]
fn transaction_control_in_an_spp_below_an_mhp_utp034_pcbl0139_pcbl0145_pcbl0163_pcbl0180_pcbl0185_prog0059_prog0112() {
    let p = Place::new("mcf-below");
    let services = "[[opentp1.services]]\ngroup = \"G\"\nname = \"S\"\nprogram = \"SVSPP\"\n[[opentp1.services]]\ngroup = \"H\"\nname = \"S\"\nprogram = \"SVLOW\"\n";
    let description = desc_with("now = 2026-12-28T03:04:05+09:00\n", &format!("{}{}{}{services}", term("TERM1", ""), app("SVAPP", "SV", "noans", ""), msg("SVAPP", "TERM1", "A", "")));
    let plain = desc(services);
    let trn = |code: &str| format!("    MOVE '{code}' TO TRN-CODE\n    CALL 'CBLDCTRN' USING TRN-AREA\n    DISPLAY '{code} ' TRN-STATUS\n");
    let calls = |group: &str, c: i32| format!("    MOVE 'CALL' TO RPC-CODE\n    MOVE 'S' TO RPC-SERVICE\n    MOVE '{group}' TO RPC-GROUP\n    MOVE {c} TO RPC-C\n    CALL 'CBLDCRPC' USING RPC-AREA RPC-IN RPC-OUT\n    DISPLAY 'RPC ' RPC-STATUS\n");
    let to_loop = format!("{RPC_OPEN}{MCF_OPEN}{MAIN_LOOP}");
    let own = |mhp: &str, spp: &str, low: &str| {
        let below = |name: &str, procedure: &str| with_x_areas(spp_service(name, &format!("{CLEAR}{procedure}")));
        [("SV", mhp_service("SV", mhp)), ("SVSPP", below("SVSPP", spp)), ("SVLOW", below("SVLOW", low))]
    };
    let before = "    DISPLAY 'BEFORE'\n";
    let of_service = |c: i32| format!("{RECV}{}", calls("G", c));
    let (direct, further) = ("an SPP which the service program of an MHP called", "an SPP which was called by an SPP below an MHP, where no page tells whether it is forbidden");
    // Joined to the transaction of the MHP, outside it (C = 32), and below another SPP.
    let cases = [
        (to_loop.clone(), of_service(0), trn("U-ROLL"), String::new(), "CALL 'CBLDCTRN' with the request code 'U-ROLL' (PCBL0145)", "U-ROLL 00000\n"),
        (to_loop.clone(), of_service(0), tx("TXROLLBACK"), String::new(), "CALL 'TXROLLBACK' (PCBL0185)", "TXROLLBACK +000\n"),
        (to_loop.clone(), of_service(32), trn("BEGIN") + &trn("U-ROLL"), String::new(), "CALL 'CBLDCTRN' with the request code 'BEGIN' (PCBL0139)", "BEGIN 00000\nU-ROLL 00000\n"),
        (to_loop.clone(), of_service(32), tx("TXBEGIN") + &tx("TXCOMMIT"), String::new(), "CALL 'TXBEGIN' (PCBL0180)", "TXBEGIN +000\nTXCOMMIT +000\n"),
        (to_loop.clone(), of_service(0), calls("H", 0), trn("U-ROLL"), "CALL 'CBLDCTRN' with the request code 'U-ROLL' (PCBL0145)", "U-ROLL 00000\nRPC 00000\n"),
    ];
    for (main, mhp, spp, low, call, shown) in &cases {
        let place = format!("{call} in a service program of {}", if low.is_empty() { direct } else { further });
        let (spp, low) = if low.is_empty() { (format!("{before}{spp}"), String::new()) } else { (spp.clone(), format!("{before}{low}")) };
        check_accepted_point(&p, "UTP034", &description, main, &own(mhp, &spp, &low), &place, &format!("{shown}RPC 00000\n"));
    }

    // What the pages give a status for, or what only tells something, is as in every SPP.
    let others = [trn("INFO"), trn("BEGIN"), trn("U-COMMIT"), trn("C-COMMIT"), trn("C-ROLL")].concat();
    let shown = "INFO 00001\nBEGIN 00905\nU-COMMIT 00905\nC-COMMIT 00905\nC-ROLL 00905\nRPC 00000\n";
    let (code, out, messages) = run_mcf(&p, &[], &description, &to_loop, &own(&of_service(0), &others, ""));
    assert_eq!((code, out.as_str()), (0, shown), "{messages}");
    let (code, out, messages) = run_mcf(&p, &[], &description, &to_loop, &own(&of_service(0), &format!("{}{}", tx("TXBEGIN"), tx("TXCOMMIT")), ""));
    assert_eq!((code, out.as_str()), (0, "TXBEGIN -005\nTXCOMMIT -005\nRPC 00000\n"), "{messages}");
    let (code, out, messages) = run_mcf(&p, &[], &description, &to_loop, &own(&of_service(32), &format!("{}{}", trn("INFO"), trn("U-ROLL")), ""));
    assert_eq!((code, out.as_str()), (0, "INFO 00000\nU-ROLL 00905\nRPC 00000\n"), "{messages}");

    // The client is a SUP, or the main program of an MHP before MAINLOOP, also through another SPP: nothing of it is refused.
    let main = format!("{RPC_OPEN}{}{}{}{}", calls("G", 0), trn("BEGIN"), calls("G", 0), trn("U-ROLL"));
    let controls = format!("{}{}", trn("BEGIN"), trn("U-ROLL"));
    let (alone, joined) = ("BEGIN 00000\nU-ROLL 00000\nRPC 00000\n", "BEGIN 00905\nU-ROLL 00000\nRPC 00000\n");
    for (kind, description) in [("SUP", &plain), ("MHP", &description)] {
        let (code, out, messages) = run_mcf(&p, &[], description, &main, &own("", &controls, ""));
        assert_eq!((code, out), (0, format!("{alone}BEGIN 00000\n{joined}U-ROLL 00000\n")), "{kind}: {messages}");
        let (code, out, messages) = run_mcf(&p, &[], description, &main, &own("", &calls("H", 0), &controls));
        assert_eq!((code, out), (0, format!("{alone}RPC 00000\nBEGIN 00000\n{joined}RPC 00000\nU-ROLL 00000\n")), "{kind}, through an SPP: {messages}");
    }

    // The main program of an MHP after MAINLOOP, whose service program has ended (3.7.1 (5), PROG0112).
    let after = format!("{to_loop}{}", calls("G", 0));
    let (code, out, messages) = run_mcf(&p, &[], &description, &after, &own(RECV, &controls, ""));
    assert_eq!((code, out.as_str()), (0, alone), "{messages}");
}

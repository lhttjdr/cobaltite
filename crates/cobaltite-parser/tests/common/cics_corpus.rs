//! A made up corpus of EXEC CICS programs of several kinds, for validating the lint rules of
//! `lint.cics` (docs/using/lint.md): handling with HANDLE CONDITION and IGNORE CONDITION, RESP and
//! RESP2, NOHANDLE, a command before or after the handling, PUSH and POP HANDLE, a link with a
//! COMMAREA which fits and one which does not.
//!
//! Everything comes from the number of each program, so the same arguments give the same files.
//! Check it with `--format FREE --dialect ibm`.

use std::fmt::Write as _;
use std::path::Path;

/// Writes the corpus to `dir`: `programs` programs and the program `CICSUB` which they link to.
/// Gives the number of lines written.
pub fn write_cics(dir: &Path, programs: usize) -> usize {
    std::fs::create_dir_all(dir).unwrap();
    let text = callee();
    let mut written = text.lines().count();
    std::fs::write(dir.join("CICSUB.cbl"), text).unwrap();
    for n in 0..programs {
        let text = program(n);
        written += text.lines().count();
        std::fs::write(dir.join(format!("CIC{n:04}.cbl")), text).unwrap();
    }
    written
}

/// A line of the free format.
fn line(out: &mut String, text: &str) {
    writeln!(out, "{text}").unwrap();
}

/// The head of a program: `extra` the working-storage items after the common ones.
fn head(name: &str, extra: &str) -> String {
    let mut s = String::new();
    line(&mut s, "IDENTIFICATION DIVISION.");
    line(&mut s, &format!("PROGRAM-ID. {name}."));
    line(&mut s, "DATA DIVISION.");
    line(&mut s, "WORKING-STORAGE SECTION.");
    line(&mut s, "01 WS-A PIC X(100).");
    line(&mut s, "01 WS-A4 PIC X(4).");
    line(&mut s, "01 WS-K PIC X(4) VALUE '0000'.");
    line(&mut s, "01 WS-R PIC S9(8) COMP.");
    line(&mut s, "01 WS-R2 PIC S9(8) COMP.");
    line(&mut s, "01 WS-L PIC S9(4) COMP VALUE 100.");
    line(&mut s, "01 WS-P PIC X(8).");
    for l in extra.lines().filter(|l| !l.is_empty()) {
        line(&mut s, l);
    }
    s
}

/// The program which the callers of pattern 12 and 13 link to: its DFHCOMMAREA has 100 bytes, and it uses its first 10.
pub fn callee() -> String {
    let mut s = head("CICSUB", "");
    line(&mut s, "LINKAGE SECTION.");
    line(&mut s, "01 DFHCOMMAREA PIC X(100).");
    line(&mut s, "PROCEDURE DIVISION.");
    line(&mut s, "MAIN-PARA.");
    line(&mut s, "    DISPLAY DFHCOMMAREA(1:10).");
    line(&mut s, "    EXEC CICS RETURN END-EXEC.");
    s
}

fn read(out: &mut String, options: &str) {
    line(out, &format!("    EXEC CICS READ FILE('F') INTO(WS-A) RIDFLD(WS-K) {options} END-EXEC"));
}

fn write(out: &mut String, options: &str) {
    line(out, &format!("    EXEC CICS WRITE FILE('F') FROM(WS-A) RIDFLD(WS-K) {options} END-EXEC"));
}

fn handler(out: &mut String) {
    line(out, "ERR-PARA.");
    line(out, "    DISPLAY 'ERROR'.");
    line(out, "    EXEC CICS RETURN END-EXEC.");
}

/// The program of `n`, by the pattern `n % 14`.
pub fn program(n: usize) -> String {
    let name = format!("CIC{n:04}");
    let mut s = head(&name, "");
    line(&mut s, "PROCEDURE DIVISION.");
    line(&mut s, "MAIN-PARA.");
    match n % 14 {
        // HANDLE CONDITION first, then commands without RESP.
        0 => {
            line(&mut s, "    EXEC CICS HANDLE CONDITION NOTFND(NOT-FND) ERROR(ERR-PARA) END-EXEC");
            read(&mut s, "");
            write(&mut s, "");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
            line(&mut s, "NOT-FND.");
            line(&mut s, "    DISPLAY 'NOT FOUND'.");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
            handler(&mut s);
        }
        // IGNORE CONDITION first.
        1 => {
            line(&mut s, "    EXEC CICS IGNORE CONDITION NOTFND END-EXEC");
            read(&mut s, "");
            write(&mut s, "");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
        }
        // RESP on each command, tested.
        2 => {
            read(&mut s, "RESP(WS-R)");
            line(&mut s, "    IF WS-R NOT = 0 DISPLAY 'ERROR' END-IF");
            write(&mut s, "RESP(WS-R)");
            line(&mut s, "    IF WS-R NOT = 0 DISPLAY 'ERROR' END-IF");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
        }
        // RESP and RESP2.
        3 => {
            read(&mut s, "RESP(WS-R) RESP2(WS-R2)");
            line(&mut s, "    IF WS-R = 0 AND WS-R2 = 0 DISPLAY 'OK' END-IF");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
        }
        // RESP2 without RESP, with HANDLE CONDITION.
        4 => {
            line(&mut s, "    EXEC CICS HANDLE CONDITION ERROR(ERR-PARA) END-EXEC");
            write(&mut s, "RESP2(WS-R2)");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
            handler(&mut s);
        }
        // A command before the HANDLE CONDITION.
        5 => {
            read(&mut s, "");
            line(&mut s, "    EXEC CICS HANDLE CONDITION ERROR(ERR-PARA) END-EXEC");
            write(&mut s, "");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
            handler(&mut s);
        }
        // The HANDLE CONDITION is in a paragraph which a PERFORM runs.
        6 => {
            line(&mut s, "    PERFORM SETUP-HANDLE");
            read(&mut s, "");
            write(&mut s, "");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
            line(&mut s, "SETUP-HANDLE.");
            line(&mut s, "    EXEC CICS HANDLE CONDITION ERROR(ERR-PARA) END-EXEC");
            line(&mut s, "    EXIT.");
            handler(&mut s);
        }
        // HANDLE CONDITION without operands cancels the handling.
        7 => {
            line(&mut s, "    EXEC CICS HANDLE CONDITION ERROR(ERR-PARA) END-EXEC");
            read(&mut s, "");
            line(&mut s, "    EXEC CICS HANDLE CONDITION END-EXEC");
            write(&mut s, "");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
            handler(&mut s);
        }
        // PUSH HANDLE, IGNORE CONDITION, POP HANDLE.
        8 => {
            line(&mut s, "    EXEC CICS HANDLE CONDITION ERROR(ERR-PARA) END-EXEC");
            line(&mut s, "    EXEC CICS PUSH HANDLE END-EXEC");
            line(&mut s, "    EXEC CICS IGNORE CONDITION NOTFND END-EXEC");
            read(&mut s, "");
            line(&mut s, "    EXEC CICS POP HANDLE END-EXEC");
            write(&mut s, "");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
            handler(&mut s);
        }
        // NOHANDLE, and commands without conditions, with no HANDLE CONDITION.
        9 => {
            read(&mut s, "NOHANDLE");
            write(&mut s, "NOHANDLE");
            line(&mut s, "    EXEC CICS ASKTIME END-EXEC");
            line(&mut s, "    EXEC CICS ADDRESS EIB(WS-A) END-EXEC");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
        }
        // HANDLE AID is not HANDLE CONDITION.
        10 => {
            line(&mut s, "    EXEC CICS HANDLE AID ENTER(KEY-PARA) END-EXEC");
            line(&mut s, "    EXEC CICS SEND MAP('MAP1') MAPSET('MAPS') ERASE END-EXEC");
            read(&mut s, "");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
            line(&mut s, "KEY-PARA.");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
        }
        // The HANDLE CONDITION is on one branch only.
        11 => {
            line(&mut s, "    IF WS-K = 'X'");
            line(&mut s, "        EXEC CICS HANDLE CONDITION ERROR(ERR-PARA) END-EXEC");
            line(&mut s, "    END-IF");
            read(&mut s, "");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
            handler(&mut s);
        }
        // A link whose COMMAREA fits the callee.
        12 => {
            line(&mut s, "    EXEC CICS LINK PROGRAM('CICSUB') COMMAREA(WS-A) LENGTH(WS-L) RESP(WS-R) END-EXEC");
            line(&mut s, "    IF WS-R NOT = 0 DISPLAY 'ERROR' END-IF");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
        }
        // A link whose COMMAREA is too short for the callee.
        _ => {
            line(&mut s, "    EXEC CICS LINK PROGRAM('CICSUB') COMMAREA(WS-A4) LENGTH(4) RESP(WS-R) END-EXEC");
            line(&mut s, "    IF WS-R NOT = 0 DISPLAY 'ERROR' END-IF");
            line(&mut s, "    EXEC CICS RETURN END-EXEC.");
        }
    }
    s
}

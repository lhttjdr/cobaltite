//! Tests of the CICS rules of the linter (docs/using/lint.md).

mod common;
use common::*;
use cobaltite_lint::*;

/// The program of `body`, in free form, with the data items the commands use.
fn program(body: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 WS-A PIC X(10).\n01 WS-R PIC S9(8) COMP.\n01 WS-R2 PIC S9(8) COMP.\nPROCEDURE DIVISION.\n{body}"
    )
}

/// `lint.cics.resp-unchecked`: CICS/MVS Version 2.1.2 Application Programmer's Reference
/// (SC33-0512-1, 1991), Chapter 1.5, pp. 42-44: without RESP, NOHANDLE or an active HANDLE
/// CONDITION, the standard action of most conditions ends the task abnormally. A program with
/// HANDLE CONDITION or IGNORE CONDITION is not reported; neither are commands which have no
/// conditions, nor the commands of control.
#[test]
fn resp_unchecked() {
    let ours = |source: &str| lint(source).into_iter().filter(|f| f.1 == RESP_UNCHECKED).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    // Line 9 is the EXEC CICS READ.
    let plain = program("    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\n    STOP RUN.\n");
    assert_eq!(ours(&plain), [(9, Severity::Warning)]);
    // RESP, RESP2, NOHANDLE, and the commands which have no conditions or end the control.
    let checked = program(
        "    EXEC CICS READ FILE('F') INTO(WS-A) RESP(WS-R) END-EXEC.\n    EXEC CICS WRITE FILE('F') FROM(WS-A) RESP(WS-R) RESP2(WS-R2) END-EXEC.\n    EXEC CICS DELETE FILE('F') NOHANDLE END-EXEC.\n    EXEC CICS ASKTIME END-EXEC.\n    EXEC CICS ADDRESS EIB(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\n    EXEC CICS ABEND ABCODE('X') END-EXEC.\n    STOP RUN.\n",
    );
    assert_eq!(ours(&checked), []);
    // HANDLE CONDITION and IGNORE CONDITION in the program make it silent.
    let handled = program("    EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    STOP RUN.\nL1.\n    EXIT.\n");
    assert_eq!(ours(&handled), []);
    let ignored = program("    EXEC CICS IGNORE CONDITION NOTFND END-EXEC.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    STOP RUN.\n");
    assert_eq!(ours(&ignored), []);
    // HANDLE AID is not HANDLE CONDITION.
    let aid = program("    EXEC CICS HANDLE AID ENTER(L1) END-EXEC.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    STOP RUN.\nL1.\n    EXIT.\n");
    assert_eq!(ours(&aid), [(10, Severity::Warning)]);
    // HANDLE CONDITION without operands resets the handling: it is no handling.
    let reset = program("    EXEC CICS HANDLE CONDITION END-EXEC.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    STOP RUN.\n");
    assert_eq!(ours(&reset), [(10, Severity::Warning)]);
    // Each program has its own handling: the outer one has HANDLE CONDITION, the inner one not.
    // The inner program starts at line 14 and its READ is line 17.
    let nested = program(
        "    EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    STOP RUN.\nL1.\n    EXIT.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nPROCEDURE DIVISION.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    STOP RUN.\n",
    );
    assert_eq!(ours(&nested), [(17, Severity::Warning)]);
    // A comment turns it off, and the rule can be off.
    let comment = plain.replace("EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.", "EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC. *> cobaltite-lint: allow lint.cics.resp-unchecked");
    assert_eq!(ours(&comment), []);
    assert_eq!(lint_with(&plain, &[(RESP_UNCHECKED, "off")]).into_iter().filter(|f| f.1 == RESP_UNCHECKED).count(), 0);
}

/// `lint.cics.resp2-without-resp`: CICS TS, "RESP and RESP2 options": RESP2 can be specified
/// whenever RESP is specified, and not without it. The rule does not depend on HANDLE CONDITION.
#[test]
fn resp2_without_resp() {
    let ours = |source: &str| lint(source).into_iter().filter(|f| f.1 == RESP2_WITHOUT_RESP).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    let wrong = program("    EXEC CICS READ FILE('F') INTO(WS-A) RESP2(WS-R2) END-EXEC.\n    STOP RUN.\n");
    assert_eq!(ours(&wrong), [(9, Severity::Warning)]);
    let both = program("    EXEC CICS READ FILE('F') INTO(WS-A) RESP(WS-R) RESP2(WS-R2) END-EXEC.\n    STOP RUN.\n");
    assert_eq!(ours(&both), []);
    let handled = program("    EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC.\n    EXEC CICS READ FILE('F') INTO(WS-A) RESP2(WS-R2) END-EXEC.\n    STOP RUN.\nL1.\n    EXIT.\n");
    assert_eq!(ours(&handled), [(10, Severity::Warning)]);
    let comment = wrong.replace("RESP2(WS-R2) END-EXEC.", "RESP2(WS-R2) END-EXEC. *> cobaltite-lint: allow lint.cics.resp2-without-resp");
    assert_eq!(ours(&comment), []);
}

/// `lint.cics.handle-after-command`: CICS TS, HANDLE CONDITION applies to the commands which
/// follow it, and CICS/MVS 2.1.2 Application Programmer's Reference (SC33-0512-1, 1991), 1.5,
/// pp. 42-44: without RESP, NOHANDLE or HANDLE CONDITION the standard action of most conditions
/// ends the task. A command before the first HANDLE CONDITION with operands is reported; one after
/// it, or reached only after a PERFORM of a paragraph which does it, is not; a command with RESP,
/// RESP2 or NOHANDLE, or without conditions, is not; HANDLE CONDITION without operands cancels
/// the handling. A program with no HANDLE CONDITION at all is left to `resp-unchecked`.
#[test]
fn handle_after_command() {
    let ours = |source: &str| lint(source).into_iter().filter(|f| f.1 == HANDLE_AFTER_COMMAND).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    let before = program("    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC.\n    EXEC CICS WRITE FILE('F') FROM(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\nL1.\n    EXIT.\n");
    assert_eq!(ours(&before), [(9, Severity::Warning)]);
    let after = program("    EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\nL1.\n    EXIT.\n");
    assert_eq!(ours(&after), []);
    let ignored = program("    EXEC CICS IGNORE CONDITION NOTFND END-EXEC.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\n");
    assert_eq!(ours(&ignored), []);
    // RESP, NOHANDLE and commands without conditions.
    let checked = program("    EXEC CICS READ FILE('F') INTO(WS-A) RESP(WS-R) END-EXEC.\n    EXEC CICS DELETE FILE('F') NOHANDLE END-EXEC.\n    EXEC CICS ASKTIME END-EXEC.\n    EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC.\n    EXEC CICS WRITE FILE('F') FROM(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\nL1.\n    EXIT.\n");
    assert_eq!(ours(&checked), []);
    // The HANDLE CONDITION of a paragraph which a PERFORM runs comes before the command.
    let performed = program("    PERFORM SETUP.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\nSETUP.\n    EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC.\n    EXIT.\nL1.\n    EXIT.\n");
    assert_eq!(ours(&performed), []);
    // A HANDLE CONDITION without operands cancels the handling.
    let reset = program("    EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    EXEC CICS HANDLE CONDITION END-EXEC.\n    EXEC CICS WRITE FILE('F') FROM(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\nL1.\n    EXIT.\n");
    assert_eq!(ours(&reset), [(12, Severity::Warning)]);
    // When only one branch sets the handling, the command is reported.
    let branch = program("    IF WS-A = 'X'\n        EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC\n    END-IF.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\nL1.\n    EXIT.\n");
    assert_eq!(ours(&branch), [(12, Severity::Warning)]);
    // Without HANDLE CONDITION, the rule leaves the commands to `resp-unchecked`.
    let plain = program("    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    EXEC CICS RETURN END-EXEC.\n");
    assert_eq!(ours(&plain), []);
    // A comment turns it off, and the rule can be off.
    let quiet = before.replace("    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.", "    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC. *> cobaltite-lint: allow CIC004");
    assert_eq!(ours(&quiet), []);
    assert_eq!(lint_with(&before, &[(HANDLE_AFTER_COMMAND, "off")]).into_iter().filter(|f| f.1 == HANDLE_AFTER_COMMAND).count(), 0);
}

/// FML-080: XCTL has conditions, and RETURN with TRANSID, COMMAREA, CHANNEL or INPUTMSG or IMMEDIATE (CICS TS 5.3 Application
/// Programming Reference, SC34-7402-00, pp. 547-549, 882); RETURN without one of them only ends the program.
#[test]
fn xctl_and_return_with_options_sc34_7402() {
    let one = |command: &str| lines(&program(&format!("    EXEC CICS {command} END-EXEC.\n    STOP RUN.\n")), RESP_UNCHECKED);
    assert_eq!(one("XCTL PROGRAM('P')"), [9]);
    assert_eq!(one("RETURN TRANSID('T') COMMAREA(WS-A)"), [9]);
    for options in ["TRANSID('T')", "COMMAREA(WS-A)", "CHANNEL('C')", "INPUTMSG(WS-A)", "TRANSID('T') IMMEDIATE", "IMMEDIATE"] {
        assert_eq!(one(&format!("RETURN {options}")), [9], "{options}");
    }
    assert_eq!(one("RETURN"), [0; 0]);
    // POP HANDLE has INVREQ without a PUSH HANDLE before it only, a defect of the program and nothing to handle.
    assert_eq!(one("PUSH HANDLE"), [0; 0]);
    assert_eq!(one("POP HANDLE"), [0; 0]);
    assert_eq!(one("XCTL PROGRAM('P') RESP(WS-R)"), [0; 0]);
    assert_eq!(one("RETURN TRANSID('T') NOHANDLE"), [0; 0]);
    // The same for a command which runs before HANDLE CONDITION.
    let before = |command: &str| lines(&program(&format!("    IF WS-A = 'X' EXEC CICS {command} END-EXEC END-IF.\n    EXEC CICS HANDLE CONDITION ERROR(L1) END-EXEC.\n    STOP RUN.\nL1.\n    EXIT.\n")), HANDLE_AFTER_COMMAND);
    assert_eq!(before("XCTL PROGRAM('P')"), [9]);
    assert_eq!(before("RETURN"), [0; 0]);
}

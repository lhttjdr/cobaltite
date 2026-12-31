//! EXEC CICS, with what it gives from a description of the input.

use std::path::Path;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run, run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_as(source, cobaltite_semantics::Dialect::default())
}

fn lowered_as(source: &str, dialect: cobaltite_semantics::Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*cobaltite_semantics::Rules::of(dialect)).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    let rules: std::sync::Arc<cobaltite_semantics::Rules> = rules.into();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), cobaltite_semantics::Options { rules: rules.clone(), ..Default::default() });
    let options = cobaltite_ir::Options { utf8: true, coverage: false };
    cobaltite_ir::lower(&model, options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// A program, with `CICS{...}` for a command.
fn program(name: &str, data: &str, linkage: &str, procedure: &str) -> String {
    let procedure = procedure.replace("CICS{", "EXEC CICS ").replace('}', " END-EXEC");
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nLINKAGE SECTION.\n{linkage}\n\
        PROCEDURE DIVISION.\n{procedure}\n"
    )
}

const DATA: &str = "01 R PIC S9(8) COMP. 01 R2 PIC S9(8) COMP. 01 L PIC S9(4) COMP. 01 N PIC S9(4) COMP. 01 K PIC X(2). 01 REC PIC X(5).
01 A PIC X(4). 01 B PIC X(8). 01 T PIC X(20). 01 C PIC X(6). 01 CODES REDEFINES C. 05 X PIC X OCCURS 6.";

fn source(procedure: &str) -> String {
    program("P", DATA, "01 DFHCOMMAREA. 05 CA PIC X(4).", procedure)
}

/// What comes out, or also why it ended early.
fn outcome(toml: &str, source: &str) -> (String, Result<i32, String>, Described) {
    outcome_of(toml, &lowered(source).unwrap_or_else(|e| panic!("{e:?}\n{source}")))
}

fn outcome_of(toml: &str, programs: &[cobaltite_ir::Program]) -> (String, Result<i32, String>, Described) {
    let toml = format!("format = 1\n{toml}");
    let description = Description::parse(&toml, "in.toml", Path::new("")).unwrap_or_else(|e| panic!("{e}\n{toml}"));
    let mut d = Described::new(description);
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
    let result = run_in(programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (String::from_utf8(out).unwrap(), result, d)
}

#[track_caller]
fn check_all(toml: &str, source: &str, expected: &str) -> Described {
    let (out, result, d) = outcome(toml, source);
    assert_eq!((out.as_str(), result), (expected, Ok(0)), "{source}");
    d
}

#[track_caller]
fn check(toml: &str, procedure: &str, expected: &str) {
    let d = check_all(toml, &source(procedure), expected);
    assert_eq!(d.unused(), Vec::<String>::new());
}

#[track_caller]
fn fails(toml: &str, procedure: &str, expected: &str) -> String {
    let error = outcome(toml, &source(procedure)).1.unwrap_err();
    assert!(error.contains(expected), "{error}\n{procedure}");
    error
}

/// A refusal at a point which no manual settles (docs/unspecified-behaviour.md,
/// `crates/cobaltite-rules/unspecified/cics.toml`): the text has its code, and that no level accepts it.
#[track_caller]
fn point(error: String, code: &str) {
    assert!(error.contains(&format!(" ({code} unspecified.cics.")) && error.contains("; no level accepts it)"), "{code}: {error}");
}

#[track_caller]
fn refused(procedure: &str, expected: &str) {
    let errors = lowered(&source(procedure)).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

/// EXEC CICS ASSIGN gives "a halfword binary" (TWALENG, CICS TS 5.3 Application Programming Reference, ASSIGN), which COMP-5 takes
/// beyond its PICTURE: "USAGE COMP-5 for items where the binary value might be larger than the PICTURE clause would allow" (CICS TS
/// 5.3 Application Programming Guide, SC34-7401-00, p. 26), also with the rules of Micro Focus, whose COMP-5 goes by its bytes
/// (HRLHLHCLANU943; T0647).
#[test]
fn halfwords_beyond_the_picture_in_comp_5_sc34_7401_p26_hrlhlhclanu943() {
    let source = program("P", "01 L PIC S9(4) COMP-5. 01 SHOWN PIC -(5)9.", "", "CICS{ASSIGN TWALENG(L)}. MOVE L TO SHOWN. DISPLAY SHOWN.");
    for dialect in [cobaltite_semantics::Dialect::default(), cobaltite_semantics::Dialect::MicroFocus] {
        let programs = lowered_as(&source, dialect).unwrap_or_else(|e| panic!("{e:?}"));
        let (out, result, _) = outcome_of("[cics.assign]\nTWALENG = 32767", &programs);
        assert_eq!((out.as_str(), result), (" 32767\n", Ok(0)));
        let (out, result, _) = outcome_of("[cics.assign]\nTWALENG = 32768", &programs);
        assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.contains("32768 does not fit into L")), "{out}{result:?}");
    }
}

/// Numbers of commands in an item of more than 8 bytes, as Micro Focus has with 19 digits or more (HRLHLHCLANU943; T0660): a
/// length which fits is taken and set, and one beyond a doubleword ends the run, not a length of 0 or a cut one.
#[test]
fn numbers_in_items_of_more_than_8_bytes_hrlhlhclanu943() {
    let toml = "[cics]\nts = [{ name = 'OLD', items = ['one', 'two'] }]";
    let run = |procedure: &str| {
        let source = program("P", "01 L PIC 9(20) COMP-5. 01 REC PIC X(5) VALUE SPACES.", "", procedure);
        let (out, result, _) = outcome_of(toml, &lowered_as(&source, cobaltite_semantics::Dialect::MicroFocus).unwrap_or_else(|e| panic!("{e:?}")));
        (out, result)
    };
    let read = "CICS{READQ TS QUEUE('OLD') INTO(REC) LENGTH(L)}.";
    assert_eq!(run(&format!("MOVE 5 TO L. {read} IF L = 3 DISPLAY REC.")), ("one  \n".to_string(), Ok(0)));
    for (n, command) in [("18446744073709551616", read), ("18446744073709551617", read), ("18446744073709551616", "CICS{WRITEQ TS QUEUE('NEW') FROM(REC) LENGTH(L)}.")] {
        let (out, result) = run(&format!("MOVE {n} TO L. {command} DISPLAY 'AFTER'."));
        assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.contains(&format!("LENGTH is {n}, which does not fit into the 8 bytes of a doubleword"))), "{out}{result:?}");
    }
    let (out, result, _) = outcome_of(toml, &lowered_as(&program("P", "01 L PIC S9(20) COMP-5. 01 REC PIC X(5).", "", &format!("MOVE -9223372036854775809 TO L. {read}")), cobaltite_semantics::Dialect::MicroFocus).unwrap());
    assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.contains("LENGTH is -9223372036854775809, which does not fit into the 8 bytes")), "{out}{result:?}");
}

/// A number of literals beyond a doubleword is refused before anything runs, also in an expression, by its constant and below zero;
/// one which fits is taken (HRLHLHCLANU943: numbers of 19 to 38 digits).
#[test]
fn literals_of_more_than_8_bytes_are_refused_before_the_run_hrlhlhclanu943() {
    let lower = |length: &str| {
        let data = "01 REC PIC X(5) VALUE SPACES. 78 BIG VALUE 18446744073709551616. 78 MOST VALUE 9223372036854775807.";
        let source = program("P", data, "", &format!("DISPLAY 'BEFORE'. CICS{{WRITEQ TS QUEUE('NEW') FROM(REC) LENGTH({length})}}."));
        lowered_as(&source, cobaltite_semantics::Dialect::MicroFocus).map(|_| ())
    };
    for (length, n) in [
        ("18446744073709551616", "18446744073709551616"),
        ("9223372036854775808", "9223372036854775808"),
        ("BIG", "18446744073709551616"),
        ("9223372036854775807 + 1", "9223372036854775808"),
        ("2 * 9223372036854775807", "18446744073709551614"),
        ("-9223372036854775809", "-9223372036854775809"),
    ] {
        let errors = lower(length).unwrap_err();
        let expected = format!("LENGTH of EXEC CICS WRITEQ is {n}, which does not fit into the 8 bytes of a doubleword");
        assert!(errors.iter().any(|e| e.to_string().contains(&expected)), "{length}: {errors:?}");
    }
    for length in ["5", "MOST", "-9223372036854775807 - 1", "LENGTH OF REC"] {
        assert!(lower(length).is_ok(), "{length}");
    }
    // No quotient is taken in an option, one which fits neither.
    for length in ["18446744073709551616 / 1", "BIG / 4"] {
        let errors = lower(length).unwrap_err();
        assert!(errors.iter().any(|e| e.to_string().contains(&format!("not supported: {length}"))), "{length}: {errors:?}");
    }
}

const FILE: &str = "[cics]\n[[cics.files]]\nname = 'CUST'\nkey = { start = 1, length = 2 }\nrecord-length = 5\nrecords = ['02bbb', '01aaa', '11ccc']\n";

#[test]
fn needs_a_description() {
    let programs = lowered(&source("CICS{RETURN}.")).unwrap();
    let error = run(&programs, &mut Vec::new(), &mut Vec::new()).unwrap_err().to_string();
    assert!(error.contains("EXEC CICS is only executed with a description of the input"), "{error}");
    fails("", "CICS{RETURN}.", "the program needs CICS, but there is no `cics` in the description of the input");
}

#[test]
fn the_interface_block() {
    let toml = "now = 2024-12-31T08:30:05+01:00\n[cics]\ntransaction = 'CU01'\nterminal = 'T1'\ntask = 42\naid = 'PF3'\ncommarea = { value = 'abcd' }";
    check(toml, "DISPLAY EIBTRNID EIBTRMID '|' EIBTASKN EIBDATE EIBTIME EIBCALEN EIBAID OF DFHEIBLK CA. CICS{RETURN}.",
        "CU01T1  |+0000042+0124366+0083005+00043abcd\n");
    check("[cics]", "IF EIBCALEN = 0 DISPLAY 'first'. CICS{ASSIGN ABCODE(A)}. DISPLAY EIBRESP X'5B' A ']'. CICS{RETURN}.", "first\n+00000000[    ]\n");
    fails("[cics]", "DISPLAY EIBTRNID. CICS{RETURN}.", "P uses EIBTRNID, so the description of the input needs `cics.transaction`");
    fails("[cics]", "DISPLAY EIBDATE. CICS{RETURN}.", "needs `now`");
    fails("[cics]", "DISPLAY CA. CICS{RETURN}.", "DFHCOMMAREA is used, but the program was called without it");
    fails("[cics]", "DISPLAY EIBSIG. CICS{RETURN}.", "not supported: EIBSIG");
    // EIBFN, and the first byte of EIBRCODE.
    check(FILE, "MOVE '99' TO K. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) NOHANDLE}. MOVE EIBRCODE TO C.
        IF EIBFN = X'0602' AND X(1) = X'81' DISPLAY EIBRESP EIBRESP2 EIBRSRCE EIBDS.", "+00000013+00000080CUST    CUST    \n");
}

#[test]
fn what_dfhresp_and_dfhvalue_are() {
    check("[cics]", "MOVE DFHRESP(NOTFND) TO R. IF R = DFHRESP(NOTFND) DISPLAY R. EVALUATE R WHEN DFHRESP(NORMAL) DISPLAY 'no'
        WHEN DFHRESP(NOTFND) DISPLAY 'yes' END-EVALUATE. MOVE DFHVALUE(ENABLED) TO R. DISPLAY R. CICS{RETURN}.", "+00000013\nyes\n+00000023\n");
    let data = "01 R PIC S9(8) COMP. 88 OK VALUE DFHRESP(NORMAL). 88 GONE VALUES DFHRESP(NOTFND) DFHRESP(ENDFILE).";
    check_all("[cics]", &program("P", data, "", "MOVE 20 TO R. IF GONE DISPLAY 'gone'. CICS{SYNCPOINT RESP(R)}. IF OK DISPLAY 'ok'."),
        "gone\nEXEC CICS SYNCPOINT\nok\n");
    refused("MOVE DFHRESP(NOTHING) TO R.", "it is not known what DFHRESP(NOTHING) stands for");
}

#[test]
fn conditions() {
    let read = "CICS{READ FILE('CUST') INTO(REC) RIDFLD(K)}";
    let labels = "GOBACK. L1. DISPLAY 'L1'. GOBACK. L2. DISPLAY 'L2'.";
    let text = |before: &str, after: &str| format!("MOVE '99' TO K. {before} {read}. {after} DISPLAY 'on'. {labels}");
    fails(FILE, &text("", ""), "the task ends with the abend AEIM: NOTFND after READ FILE('CUST') INTO(REC) RIDFLD(K)");
    check(FILE, &text("CICS{HANDLE CONDITION NOTFND(L1) ERROR(L2)}.", ""), "L1\n");
    check(FILE, &text("CICS{HANDLE CONDITION ERROR(L2)}.", ""), "L2\n");
    check(FILE, &text("CICS{IGNORE CONDITION NOTFND}.", ""), "on\n");
    // Without a label it is as if CICS does what it does, whatever ERROR says.
    fails(FILE, &text("CICS{HANDLE CONDITION NOTFND ERROR(L2)}.", ""), "AEIM");
    fails(FILE, &text("CICS{HANDLE CONDITION NOTFND(L1)}. CICS{PUSH HANDLE}.", ""), "AEIM");
    check(FILE, &text("CICS{HANDLE CONDITION NOTFND(L1)}. CICS{PUSH HANDLE}. CICS{POP HANDLE}.", ""), "L1\n");
    check(FILE, &text("CICS{HANDLE CONDITION NOTFND(L1)}.", "").replace("RIDFLD(K)", "RIDFLD(K) RESP(R) RESP2(R2)").replace("'on'", "R R2"), "+00000013+00000080\n");
    fails("[cics]", "CICS{POP HANDLE}.", "AEIP");
    fails("[cics]", "CICS{ABEND ABCODE('OOPS')}.", "the task ends with the abend OOPS");
    let exit = "CICS{HANDLE ABEND LABEL(L1)}. CICS{ABEND ABCODE('OOPS')}. GOBACK. L1. CICS{ASSIGN ABCODE(A)}. DISPLAY A.";
    check("[cics]", &format!("{exit} GOBACK."), "OOPS\n");
    // It is only used once.
    fails("[cics]", &format!("{exit} CICS{{ABEND ABCODE('MORE')}}."), "the abend MORE");
    fails("[cics]", &exit.replace("ABCODE('OOPS')", "ABCODE('OOPS') CANCEL"), "the abend OOPS");
}

#[test]
fn conditions_from_the_description() {
    let toml = format!("{FILE}[[cics.conditions]]\ncommand = \"READ FILE('CUST') ...\"\ncondition = 'NOTOPEN'\nresp2 = 60\n");
    let twice = "MOVE '01' TO K. PERFORM 2 TIMES CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) RESP(R) RESP2(R2)} DISPLAY R R2 END-PERFORM.";
    check(&toml, twice, "+00000019+00000060\n+00000000+00000000\n");
    check(&format!("{toml}repeat = true"), twice, "+00000019+00000060\n+00000019+00000060\n");
    fails(&toml.replace("resp2 = 60\n", ""), twice, "the condition in line 8 of the description of the input needs `resp2`");
    let d = outcome(&toml, &source("GOBACK.")).2;
    assert_eq!(d.unused(), ["the condition in line 8"]);
}

/// DATASET is FILE: "The DATASET keyword is supported by the translator as a synonym for FILE" (SET FILE,
/// dfha8_setfile, of the system programming reference), and Enterprise Developer 11.0 fully supports
/// it (HRRHCAPIAR01 and the other pages of the commands for files).
#[test]
fn files() {
    let read = |how: &str| format!("CICS{{READ FILE('CUST') INTO(REC) RIDFLD(K) {how} RESP(R)}}. DISPLAY R REC.");
    check(FILE, &format!("MOVE '02' TO K. {}", read("")), "+0000000002bbb\n");
    check(FILE, &format!("MOVE '03' TO K. {}", read("GTEQ")), "+0000000011ccc\n");
    check(FILE, &format!("MOVE '1x' TO K. {}", read("GENERIC KEYLENGTH(1)")), "+0000000011ccc\n");
    check(FILE, &format!("MOVE SPACES TO REC MOVE 4 TO L MOVE '01' TO K. {} DISPLAY L.", read("LENGTH(L)")), "+0000002201aa \n+0005\n");
    let change = "MOVE '03new' TO REC MOVE '03' TO K. CICS{WRITE FILE('CUST') FROM(REC) RIDFLD(K)}. CICS{WRITE FILE('CUST') FROM(REC) RIDFLD(K) RESP(R)}. DISPLAY R.
        CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) UPDATE}. MOVE '03old' TO REC. CICS{REWRITE DATASET('CUST') FROM(REC)}. CICS{DELETE FILE('CUST') RIDFLD('02')}.
        CICS{DELETE FILE('CUST') RIDFLD('0') KEYLENGTH(1) GENERIC NUMREC(N)}. DISPLAY N. CICS{REWRITE FILE('CUST') FROM(REC) RESP(R) RESP2(R2)}. DISPLAY R R2.";
    check(FILE, change, "EXEC CICS WRITE FILE('CUST') FROM('03new') RIDFLD('03')\n+00000014\nEXEC CICS REWRITE FILE('CUST') FROM('03old')\n\
        EXEC CICS DELETE FILE('CUST') RIDFLD('02')\nEXEC CICS DELETE FILE('CUST') RIDFLD('0') GENERIC\n+0002\n+00000016+00000030\n");
    fails(FILE, "CICS{READ FILE('OTHER') INTO(REC) RIDFLD(K)}.", "there is no file OTHER in `cics.files`");
}

/// A relative record data set, whose records are by their numbers. GTEQ counts for a browse and not for READ: "a direct-read GTEQ command
/// specifying an RRN that does not exist will return NOTFND" (CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1, p. 80).
#[test]
fn relative_records() {
    let toml = "[cics]\n[[cics.files]]\nname = 'SLOTS'\nrelative = true\nrecord-length = 3\nrecords = ['aaa', 'bbb', { rrn = 5, record = 'eee' }]\n";
    let text = "MOVE 2 TO R. CICS{READ FILE('SLOTS') INTO(S3) RIDFLD(R) RRN}. DISPLAY S3.
        MOVE 3 TO R. CICS{READ FILE('SLOTS') INTO(S3) RIDFLD(R) RRN RESP(R2)}. DISPLAY R2.
        CICS{READ FILE('SLOTS') INTO(S3) RIDFLD(R) RRN GTEQ RESP(R2) RESP2(R3)}. DISPLAY R2 R3.
        MOVE 'ccc' TO S3. CICS{WRITE FILE('SLOTS') FROM(S3) RIDFLD(R) RRN}.
        MOVE 1 TO R. CICS{STARTBR FILE('SLOTS') RIDFLD(R) RRN}.
        PERFORM 3 TIMES CICS{READNEXT FILE('SLOTS') INTO(S3) RIDFLD(R) RRN} DISPLAY S3 R END-PERFORM.
        CICS{READNEXT FILE('SLOTS') INTO(S3) RIDFLD(R) RESP(R2) RESP2(R3)}. DISPLAY R2 R3. CICS{ENDBR FILE('SLOTS')}.
        MOVE 5 TO R. CICS{DELETE FILE('SLOTS') RIDFLD(R) RRN}. CICS{DELETE FILE('SLOTS') RIDFLD(R) RRN GENERIC RESP(R2) RESP2(R3)}. DISPLAY R2 R3.";
    let source = program("P", &format!("{DATA} 01 S3 PIC X(3). 01 R3 PIC S9(8) COMP."), "", text);
    check_all(toml, &source, "bbb\n+00000013\n+00000013+00000080\nEXEC CICS WRITE FILE('SLOTS') FROM('ccc') RIDFLD(3) RRN\naaa+00000001\nbbb+00000002\nccc+00000003\n\
        +00000016+00000037\nEXEC CICS DELETE FILE('SLOTS') RIDFLD(5) RRN\n+00000016+00000022\n");
    let (_, result, _) = outcome(toml, &program("P", &format!("{DATA} 01 S3 PIC X(3)."), "", "MOVE 1 TO R. CICS{READ FILE('SLOTS') INTO(S3) RIDFLD(R)}."));
    assert!(result.unwrap_err().contains("SLOTS has relative records, so RIDFLD needs RRN"));
    // DUPREC 150 speaks of keys, not of relative record numbers (dfhp4_write).
    let (_, result, _) = outcome(toml, &program("P", &format!("{DATA} 01 S3 PIC X(3)."), "", "MOVE 2 TO R. MOVE 'zzz' TO S3. CICS{WRITE FILE('SLOTS') FROM(S3) RIDFLD(R) RRN}."));
    let error = result.unwrap_err();
    assert!(error.contains("not supported: WRITE to a number which has a record"), "{error}");
    point(error, "UCI032");
}

#[test]
fn browses() {
    let next = |command: &str| format!("CICS{{{command} FILE('CUST') INTO(REC) RIDFLD(K) RESP(R)}}. DISPLAY R K REC. ");
    let start = "MOVE LOW-VALUES TO K. CICS{STARTBR FILE('CUST') RIDFLD(K)}. ";
    let all = format!("{start} {0}{0}{0}MOVE SPACES TO REC. {0} CICS{{ENDBR FILE('CUST')}}. {0}", next("READNEXT"));
    check(FILE, &all, "+000000000101aaa\n+000000000202bbb\n+000000001111ccc\n+0000002011     \n+0000001611     \n");
    // The other direction starts with the same record.
    let back = format!("{start}{0}{0}{1}{1}{1}{0}", next("READNEXT"), next("READPREV"));
    check(FILE, &back, "+000000000101aaa\n+000000000202bbb\n+000000000202bbb\n+000000000101aaa\n+000000200101aaa\n+000000000101aaa\n");
    check(FILE, &format!("{start}{}MOVE '10' TO K. {0}", next("READNEXT")), "+000000000101aaa\n+000000001111ccc\n");
    let end = format!("MOVE HIGH-VALUES TO K. CICS{{STARTBR FILE('CUST') RIDFLD(K)}}. {}", next("READPREV"));
    check(FILE, &end, "+000000001111ccc\n");
    check(FILE, "MOVE '99' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K) RESP(R)}. DISPLAY R.", "+00000013\n");
    check(FILE, "MOVE '03' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K) EQUAL RESP(R)}. DISPLAY R.", "+00000013\n");
    // "For VSAM, a full record id of X'FF's indicates that the browse is to be positioned at the end" (STARTBR, SC34-7402-00, p. 695), a
    // generic one does not.
    check(FILE, "MOVE HIGH-VALUES TO K. CICS{STARTBR FILE('CUST') RIDFLD(K) GENERIC KEYLENGTH(1) RESP(R) RESP2(R2)}. DISPLAY R R2.", "+00000013+00000080\n");
}

/// After a RESETBR with NOTFND no page tells which options and which key length CICS holds (`UCI056`): the RESP2 has to be the same too, 26 for
/// the full key and 24 for GENERIC, and after KEYLENGTH(0) it is that point also where the first byte of RIDFLD differs (CICS TS 5.3
/// Application Programming Reference SC34-7402-00, pp. 459-460, 474, 532). `design/cases/cics-dli.tsv` has the other cases.
#[test]
fn browses_after_resetbr_with_notfnd_sc34_7402_p532() {
    let start = "MOVE '01' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K)}. CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K)}.";
    let what = "after NOTFND in the same browse, where the next record depends on what CICS holds then, which no page says";
    let text = format!("{start} MOVE '99' TO K. CICS{{RESETBR FILE('CUST') RIDFLD(K) GENERIC KEYLENGTH(1) RESP(R)}}. CICS{{READPREV FILE('CUST') INTO(REC) RIDFLD(K) KEYLENGTH(1) RESP(R)}}.");
    point(fails(FILE, &text, &format!("not supported: READPREV {what}")), "UCI056");
    let text = format!("{start} CICS{{DELETE FILE('CUST') RIDFLD('0') KEYLENGTH(1) GENERIC}}. CICS{{DELETE FILE('CUST') RIDFLD('11')}}.
        CICS{{RESETBR FILE('CUST') RIDFLD(K) GENERIC KEYLENGTH(0) GTEQ RESP(R)}}. MOVE '05new' TO REC. CICS{{WRITE FILE('CUST') FROM(REC) RIDFLD('05')}}.
        MOVE '50' TO K. CICS{{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) RESP(R)}}.");
    point(fails(FILE, &text, &format!("not supported: READNEXT {what}")), "UCI056");
}

/// A hyphen right before a parenthesis is the minus sign in the value of an option too, as a word does not end with a hyphen (ISO/IEC FCD 1989:2001
/// 8.3.1.1, p. 68): `LENGTH(A-(B))` is what `LENGTH(A - (B))` is.
#[test]
fn a_difference_with_a_parenthesis_in_an_option_8_3_1_1() {
    let toml = "[cics]\nts = [{ name = 'OLD', items = ['one', 'two'] }]";
    let data = "01 REC PIC X(5) VALUE 'abcde'. 01 ES REDEFINES REC. 05 E PIC X OCCURS 5.
01 A PIC S9(4) COMP VALUE 5. 01 B PIC S9(4) COMP VALUE 2. 01 I PIC S9(4) COMP.";
    let options = [
        ("FROM(REC) LENGTH(A - (B))", "abc"),
        ("FROM(REC) LENGTH(A-(B))", "abc"),
        ("FROM(REC) LENGTH(A- (B))", "abc"),
        ("FROM(REC) LENGTH(A-(B + 1))", "ab"),
        ("FROM(REC) LENGTH(A-(B)-B)", "a"),
        ("FROM(E(A-(B)))", "c"),
    ];
    for (options, written) in options {
        let source = program("P", data, "", &format!("CICS{{WRITEQ TS QUEUE('NEW') {options} ITEM(I)}}."));
        check_all(toml, &source, &format!("EXEC CICS WRITEQ TS QUEUE('NEW') FROM('{written}') ITEM(1)\n"));
    }
}

#[test]
fn queues() {
    let toml = "[cics]\nts = [{ name = 'OLD', items = ['one', 'two'] }]\n[[cics.td]]\nname = 'LOGX'\nrecords = [['ab', { hex = '00' }]]";
    let read = "MOVE 5 TO L. CICS{READQ TS QUEUE('OLD') INTO(REC) LENGTH(L) NUMITEMS(N) RESP(R)}. DISPLAY R REC L N. ";
    check(toml, &format!("MOVE SPACES TO REC. {read}{read}{read}"), "+00000000one  +0003+0002\n+00000000two  +0003+0002\n+00000026two  +0005+0002\n");
    check(toml, "MOVE 'x' TO REC. CICS{WRITEQ TS QUEUE('NEW') FROM(REC) LENGTH(1) ITEM(N)}. DISPLAY N. MOVE 1 TO N. MOVE 'y' TO REC.
        CICS{WRITEQ QUEUE('NEW') FROM(REC) ITEM(N) REWRITE}. CICS{DELETEQ TS QUEUE('NEW')}. CICS{DELETEQ TS QUEUE('NEW') RESP(R)}. DISPLAY R.",
        "EXEC CICS WRITEQ TS QUEUE('NEW') FROM('x') ITEM(1)\n+0001\nEXEC CICS WRITEQ TS QUEUE('NEW') FROM('y    ') ITEM(1) REWRITE\n\
        EXEC CICS DELETEQ TS QUEUE('NEW')\n+00000044\n");
    let read = "CICS{READQ TD QUEUE('LOGX') INTO(REC) RESP(R)}. IF REC(3:1) = X'00' DISPLAY R REC(1:2) ELSE DISPLAY R REC END-IF. ";
    check(toml, &format!("{read} CICS{{WRITEQ TD QUEUE('LOGX') FROM('12345')}}. {read}{read}"), "+00000000ab\nEXEC CICS WRITEQ TD QUEUE('LOGX') FROM('12345')\n+0000000012345\n+0000002312345\n");
    fails("[cics]", "CICS{READQ TS QUEUE('OLD') INTO(REC)}.", "`cics.ts` in the description of the input has to tell which queues there are");
    fails("[cics]", "CICS{WRITEQ TD QUEUE('CSMT') FROM(REC)}.", "there is no queue CSMT in `cics.td`");
}

#[test]
fn units_of_work() {
    let change = "CICS{DELETE FILE('CUST') RIDFLD('01')}. CICS{SYNCPOINT ROLLBACK}. MOVE '01' TO K. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) RESP(R)}. DISPLAY R.";
    let told = "EXEC CICS DELETE FILE('CUST') RIDFLD('01')\nEXEC CICS SYNCPOINT ROLLBACK\n";
    check(&format!("{FILE}recoverable = true"), change, &format!("{told}+00000000\n"));
    check(&format!("{FILE}recoverable = false"), change, &format!("{told}+00000013\n"));
    fails(FILE, change, "does not tell whether the file CUST is `recoverable`");
}

#[test]
fn other_programs() {
    let sub = |procedure: &str| program("Q", "01 COUNTER PIC 9 VALUE 0. 01 A PIC X(8).", "01 DFHCOMMAREA. 05 CB PIC X(4).", procedure);
    let both = |main: &str, other: &str| format!("{}END PROGRAM P.\n{}END PROGRAM Q.\n", source(main), sub(other));
    let main = "MOVE 'in' TO A. PERFORM 2 TIMES CICS{LINK PROGRAM('Q') COMMAREA(A)} DISPLAY A EIBCALEN END-PERFORM. CICS{RETURN}.";
    // Its storage is new each time.
    check_all("[cics]", &both(main, "ADD 1 TO COUNTER. DISPLAY EIBCALEN CB COUNTER. MOVE 'out' TO CB. CICS{RETURN}."),
        "+0004in  1\nout +0000\n+0004out 1\nout +0000\n");
    check_all("[cics]", &both(main, "ADD 1 TO COUNTER. DISPLAY COUNTER. GOBACK."), "1\nin  +0000\n1\nin  +0000\n");
    check_all("[cics]", &both("MOVE 'in' TO A. CICS{XCTL PROGRAM('Q') COMMAREA(A) LENGTH(2)}. DISPLAY 'no'.",
        "DISPLAY EIBCALEN CB(1:2). CICS{ASSIGN INVOKINGPROG(A)}. DISPLAY A. CICS{RETURN TRANSID('CU02') COMMAREA(DFHCOMMAREA) LENGTH(EIBCALEN)}."),
        "+0002in\nP       \nEXEC CICS RETURN TRANSID('CU02') COMMAREA('in')\n");
    // What was not passed cannot be used.
    let (_, result, _) = outcome("[cics]", &both("CICS{LINK PROGRAM('Q')}.", "DISPLAY CB."));
    assert!(result.unwrap_err().contains("called without it"));
    // An abend goes up to the program which handles it.
    let main = "CICS{HANDLE ABEND LABEL(L1)}. MOVE 'a' TO A. CICS{LINK PROGRAM('Q') COMMAREA(A)}. DISPLAY 'no'. L1. CICS{ASSIGN ABCODE(A) PROGRAM(B)}. DISPLAY A B EIBCALEN.";
    check_all("[cics]", &both(main, "CICS{ABEND ABCODE('SUBX')}."), "SUBXP       +0000\n");
    // Those of the program before are not for this one.
    let (_, result, _) = outcome("[cics]", &both("CICS{HANDLE CONDITION ERROR(L1)}. CICS{LINK PROGRAM('Q')}. L1. DISPLAY 'L1'.", "CICS{POP HANDLE}."));
    assert!(result.unwrap_err().contains("AEIP"));
    // CALL has to pass what the translator adds.
    let called = "ADD 1 TO COUNTER. DISPLAY COUNTER CB. CICS{HANDLE CONDITION ERROR(L1)}. GOBACK. L1. DISPLAY 'no'.";
    check_all("[cics]\ncommarea = { value = 'wxyz' }", &both("CALL 'Q' USING DFHEIBLK DFHCOMMAREA. CALL 'Q' USING DFHEIBLK DFHCOMMAREA.", called), "1wxyz\n2wxyz\n");
    let (_, result, _) = outcome("[cics]", &both("CALL 'Q' USING A.", called));
    assert!(result.unwrap_err().contains("it has to be called with DFHEIBLK and DFHCOMMAREA first"));
}

/// The program which HANDLE ABEND PROGRAM names runs at the level of the program which issued it,
/// with its COMMAREA, and its RETURN goes to the level above, after the LINK; at the top level
/// the task ends normally. The exit is deactivated before it runs, so an abend in it goes to the
/// next exit above. IBM CICS TS 6.x "How it works: Abend exit code" (dfht2c00140), "Creating a
/// program-level abend program or routine" (dfhp3mh); ED HRRHCAPIAH01.
#[test]
fn abend_exit_programs() {
    let three = |main: &str, sub: &str, exit: &str| {
        format!(
            "{}END PROGRAM P.\n{}END PROGRAM Q.\n{}END PROGRAM X.\n",
            source(main),
            program("Q", "01 A PIC X(4).", "01 DFHCOMMAREA. 05 CB PIC X(4).", sub),
            program("X", "01 A PIC X(4). 01 B PIC X(8).", "01 DFHCOMMAREA. 05 CX PIC X(4).", exit)
        )
    };
    let fails_all = |source: &str, expected: &str| {
        let error = outcome("[cics]", source).1.unwrap_err();
        assert!(error.contains(expected), "{error}");
    };
    let main = "MOVE 'in' TO A. CICS{LINK PROGRAM('Q') COMMAREA(A)}. DISPLAY 'back ' A. CICS{RETURN}.";
    let sub = "CICS{HANDLE ABEND PROGRAM('X')}. MOVE 'sub' TO CB. CICS{ABEND ABCODE('OOPS')}. DISPLAY 'no'.";
    let exit = "CICS{ASSIGN ABCODE(A) PROGRAM(B)}. DISPLAY A B EIBCALEN CX. MOVE 'exit' TO CX.";
    check_all("[cics]", &three(main, sub, &format!("{exit} CICS{{RETURN}}.")), "OOPSX       +0004sub \nback exit\n");
    // At the top level, its RETURN ends the task normally.
    let top = "CICS{HANDLE ABEND PROGRAM('X')}. MOVE 'top' TO A. CICS{ABEND ABCODE('OOPS')}. DISPLAY 'no'.";
    check_all("[cics]", &three(top, "GOBACK.", "CICS{ASSIGN ABCODE(A)}. DISPLAY A. CICS{RETURN}."), "OOPS\n");
    // It is deactivated: another abend does not come back to it.
    fails_all(&three(main, sub, &format!("{exit} CICS{{ABEND ABCODE('MORE')}}.")), "the task ends with the abend MORE");
    // An abend in it goes to the exit of the level above.
    let above = "CICS{HANDLE ABEND LABEL(L1)}. MOVE 'in' TO A. CICS{LINK PROGRAM('Q') COMMAREA(A)}. DISPLAY 'no'. L1. CICS{ASSIGN ABCODE(A)}. DISPLAY 'L1 ' A. CICS{RETURN}.";
    check_all("[cics]", &three(above, sub, &format!("{exit} CICS{{ABEND ABCODE('MORE')}}.")), "OOPSX       +0004sub \nL1 MORE\n");
    // A program which is not among the sources is not run.
    fails_all(&three(main, &sub.replace("'X'", "'Y'"), "GOBACK."), "HANDLE ABEND PROGRAM('Y'), which is not among the sources");
}

/// HANDLE ABEND RESET: "an exit canceled by a HANDLE ABEND CANCEL command, or by CICS, is reactivated"; CANCEL is the default and
/// cancels the exit "at the logical level of the application program in control" (CICS TS 5.3 Application Programming Reference,
/// SC34-7402-00, p. 315; Application Programming Guide, SC34-7401-00, p. 372). Cases: design/cases/cics-handle-abend.tsv.
#[test]
fn handle_abend_reset_sc34_7402_p315() {
    let exit = |before: &str, after: &str| {
        format!(
            "MOVE 0 TO N. CICS{{HANDLE ABEND LABEL(L1)}}. {before} CICS{{ABEND ABCODE('OOPS')}}. DISPLAY 'no'. GOBACK.\n\
             L1. ADD 1 TO N. CICS{{ASSIGN ABCODE(A)}}. DISPLAY N A. {after} GOBACK."
        )
    };
    let ended = |procedure: &str, output: &str, code: &str| {
        let (out, result, _) = outcome("[cics]", &source(procedure));
        assert_eq!(out, output, "{procedure}");
        assert!(result.as_ref().is_err_and(|e| e.contains(&format!("the task ends with the abend {code}"))), "{procedure}: {result:?}");
    };
    let cancel = "CICS{HANDLE ABEND CANCEL}.";
    let reset = "CICS{HANDLE ABEND RESET}.";
    check("[cics]", &exit(&format!("{cancel} {reset}"), ""), "+0001OOPS\n");
    // CANCEL is the default, and a second one changes nothing.
    check("[cics]", &exit(&format!("CICS{{HANDLE ABEND}}. {reset}"), ""), "+0001OOPS\n");
    check("[cics]", &exit(&format!("{cancel} {cancel} {reset}"), ""), "+0001OOPS\n");
    // Without RESET it stays canceled.
    ended(&exit(cancel, ""), "", "OOPS");
    ended(&exit(&format!("{cancel} {reset} {cancel}"), ""), "", "OOPS");
    // RESET of an active exit, and without any exit.
    check("[cics]", &exit(reset, ""), "+0001OOPS\n");
    ended(&format!("{reset} CICS{{ABEND ABCODE('OOPS')}}."), "", "OOPS");
    // In the exit routine, where CICS made it inactive, also after a CANCEL there.
    let again = |handle: &str| format!("IF N < 3 {handle} CICS{{ABEND ABCODE('MORE')}} END-IF.");
    check("[cics]", &exit("", &again("CICS{HANDLE ABEND RESET}")), "+0001OOPS\n+0002MORE\n+0003MORE\n");
    check("[cics]", &exit("", &again("CICS{HANDLE ABEND CANCEL} CICS{HANDLE ABEND RESET}")), "+0001OOPS\n+0002MORE\n+0003MORE\n");
    ended(&exit("", &again("CICS{HANDLE ABEND CANCEL}")), "+0001OOPS\n", "MORE");
    // Another exit takes the place of a canceled one.
    check("[cics]", &format!("CICS{{HANDLE ABEND LABEL(L2)}}. {cancel} {} L2. DISPLAY 'L2'.", exit(reset, "")), "+0001OOPS\n");
    // PUSH HANDLE suspends it, canceled or not, and POP HANDLE has it back as it was.
    let (push, pop) = ("CICS{PUSH HANDLE}.", "CICS{POP HANDLE}.");
    check("[cics]", &exit(&format!("{cancel} {push} {pop} {reset}"), ""), "+0001OOPS\n");
    check("[cics]", &exit(&format!("{push} {cancel} {pop}"), ""), "+0001OOPS\n");
    ended(&exit(&format!("{cancel} {push} {pop}"), ""), "", "OOPS");
    ended(&exit(&format!("{push} {reset}"), ""), "", "OOPS");
}

/// CANCEL and RESET are for the exit of the program which says them, also with a program as the exit, and an exit which is canceled
/// is none for a program at a lower level or a contained one (SC34-7402-00, p. 314 and 315: "The first active abend exit found").
#[test]
fn handle_abend_reset_at_each_level_sc34_7402_p314() {
    let two = |main: &str, other: &str| format!("{}END PROGRAM P.\n{}END PROGRAM Q.\n", source(main), program("Q", "01 A PIC X(4).", "01 DFHCOMMAREA. 05 CB PIC X(4).", other));
    let ends = |source: &str, expected: &str| {
        let (out, result, _) = outcome("[cics]", source);
        assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.contains(expected)), "{out}{result:?}");
    };
    let main = |more: &str| format!("CICS{{HANDLE ABEND LABEL(L1)}}. {more} CICS{{LINK PROGRAM('Q')}}. DISPLAY 'no'. GOBACK. L1. CICS{{ASSIGN ABCODE(A)}}. DISPLAY 'L1 ' A.");
    let (cancel, reset, abend) = ("CICS{HANDLE ABEND CANCEL}.", "CICS{HANDLE ABEND RESET}.", "CICS{ABEND ABCODE('OOPS')}.");
    ends(&two(&main(cancel), abend), "the task ends with the abend OOPS");
    check_all("[cics]", &two(&main(&format!("{cancel} {reset}")), abend), "L1 OOPS\n");
    // RESET in the program below does not reactivate it, and CANCEL there does not cancel it.
    ends(&two(&main(cancel), &format!("{reset} {abend}")), "the task ends with the abend OOPS");
    check_all("[cics]", &two(&main(""), &format!("{cancel} {abend}")), "L1 OOPS\n");
    // A program as the exit.
    let exit = format!("CICS{{HANDLE ABEND PROGRAM('Q')}}. {cancel} {reset} {abend} DISPLAY 'no'.");
    check_all("[cics]", &two(&exit, "CICS{ASSIGN ABCODE(A)}. DISPLAY 'Q ' A. CICS{RETURN}."), "Q OOPS\n");
    // Around a contained program: one which is canceled is not there, an active one is refused as not supported.
    let contained = |more: &str| {
        let inner = program("N", "01 A PIC X(4).", "01 DFHCOMMAREA. 05 CN PIC X(4).", "CICS{ABEND ABCODE('OOPS')}.");
        let outer = source(&format!("CICS{{HANDLE ABEND LABEL(L1)}}. {more} CALL 'N' USING DFHEIBLK DFHCOMMAREA. GOBACK. L1. DISPLAY 'L1'."));
        format!("{outer}{inner}END PROGRAM N.\nEND PROGRAM P.\n")
    };
    ends(&contained(cancel), "the task ends with the abend OOPS");
    ends(&contained(&format!("{cancel} {reset}")), "not supported: the abend OOPS, which a program around this one handles");
}

/// "CICS deactivates the exit upon entry to the exit routine or program", and HANDLE ABEND RESET reactivates it "at the logical
/// level of the issuing program" (SC34-7401-00, p. 372): also in a program which is the exit, and which took the place of the
/// one which named it.
#[test]
fn handle_abend_reset_in_an_exit_program_sc34_7401_p372() {
    let three = |main: &str, sub: &str, exit: &str| {
        let commarea = "01 DFHCOMMAREA. 05 CB PIC X(4).";
        format!("{}END PROGRAM P.\n{}END PROGRAM Q.\n{}END PROGRAM X.\n", source(main), program("Q", "01 A PIC X(4).", commarea, sub), program("X", "01 A PIC X(4).", commarea, exit))
    };
    let ends = |source: &str, output: &str, code: &str| {
        let (out, result, _) = outcome("[cics]", source);
        assert_eq!(out, output, "{source}");
        assert!(result.as_ref().is_err_and(|e| e.contains(&format!("the task ends with the abend {code}"))), "{result:?}");
    };
    let main = "MOVE 'in' TO A. CICS{LINK PROGRAM('Q') COMMAREA(A)}. DISPLAY 'back ' A. CICS{RETURN}.";
    let sub = "CICS{HANDLE ABEND PROGRAM('X')}. CICS{ABEND ABCODE('ONE1')}. DISPLAY 'no'.";
    let exit = |handle: &str| format!("CICS{{ASSIGN ABCODE(A)}}. DISPLAY 'X ' A CB. IF A = 'ONE1' MOVE 'more' TO CB {handle} CICS{{ABEND ABCODE('TWO2')}} END-IF. MOVE 'exit' TO CB. CICS{{RETURN}}.");
    let (reset, cancel) = ("CICS{HANDLE ABEND RESET}", "CICS{HANDLE ABEND CANCEL}");
    check_all("[cics]", &three(main, sub, &exit(reset)), "X ONE1in  \nX TWO2more\nback exit\n");
    check_all("[cics]", &three(main, sub, &exit(&format!("{cancel} {reset}"))), "X ONE1in  \nX TWO2more\nback exit\n");
    // Without RESET, or with CANCEL after it, the exit stays inactive: the task ends, or the exit of the level above gets the abend.
    for handle in ["", cancel, &format!("{reset} {cancel}")] {
        ends(&three(main, sub, &exit(handle)), "X ONE1in  \n", "TWO2");
    }
    let above = "CICS{HANDLE ABEND LABEL(L1)}. MOVE 'in' TO A. CICS{LINK PROGRAM('Q') COMMAREA(A)}. DISPLAY 'no'. L1. CICS{ASSIGN ABCODE(A)}. DISPLAY 'L1 ' A.";
    check_all("[cics]", &three(above, sub, &exit("")), "X ONE1in  \nL1 TWO2\n");
    check_all("[cics]", &three(above, sub, &exit(reset)), "X ONE1in  \nX TWO2more\nno\nL1 TWO2\n");
    // At the top level.
    let top = "CICS{HANDLE ABEND PROGRAM('X')}. CICS{ABEND ABCODE('ONE1')}. DISPLAY 'no'.";
    let at_top = |handle: &str| format!("CICS{{ASSIGN ABCODE(A)}}. DISPLAY 'X ' A. IF A = 'ONE1' {handle} CICS{{ABEND ABCODE('TWO2')}} END-IF. CICS{{RETURN}}.");
    check_all("[cics]", &three(top, "GOBACK.", &at_top(reset)), "X ONE1\nX TWO2\n");
    ends(&three(top, "GOBACK.", &at_top("")), "X ONE1\n", "TWO2");
    // A program which XCTL started has not the exit of the one before it.
    let passed = "CICS{HANDLE ABEND PROGRAM('X')}. CICS{XCTL PROGRAM('Q')}.";
    ends(&three(passed, &format!("{reset}. CICS{{ABEND ABCODE('OOPS')}}."), "DISPLAY 'no'."), "", "OOPS");
}

/// The exit of a program to which an abend went is not active (SC34-7401-00, p. 372), so an abend in a contained program goes to
/// the first active exit of a level above, or ends the task (SC34-7402-00, p. 314).
#[test]
fn abend_in_a_contained_program_after_the_exit_was_used_sc34_7402_p314() {
    let inner = program("N", "01 A PIC X(4).", "01 DFHCOMMAREA. 05 CN PIC X(4).", "CICS{ABEND ABCODE('SUBX')}.");
    let uses = "CICS{HANDLE ABEND LABEL(L2)}. CICS{ABEND ABCODE('USED')}. GOBACK. L2. DISPLAY 'L2'. CALL 'N' USING DFHEIBLK DFHCOMMAREA. DISPLAY 'no'.";
    let (out, result, _) = outcome("[cics]", &format!("{}{inner}END PROGRAM N.\nEND PROGRAM P.\n", source(uses)));
    assert_eq!(out, "L2\n");
    assert!(result.as_ref().is_err_and(|e| e.contains("the task ends with the abend SUBX")), "{result:?}");
    let main = source("CICS{HANDLE ABEND LABEL(L1)}. CICS{LINK PROGRAM('Q')}. DISPLAY 'no'. L1. CICS{ASSIGN ABCODE(A)}. DISPLAY 'L1 ' A.");
    let sub = program("Q", "01 A PIC X(4).", "01 DFHCOMMAREA. 05 CB PIC X(4).", uses);
    check_all("[cics]", &format!("{main}END PROGRAM P.\n{sub}{inner}END PROGRAM N.\nEND PROGRAM Q.\n"), "L2\nL1 SUBX\n");
}

/// The examples of docs/using/input/README.md, the same in the three languages.
#[test]
fn the_guide_has_handle_abend_reset_sc34_7402_p315() {
    let examples = |page: &str| -> [String; 2] {
        let page = page.replace('\r', "");
        let found: Vec<&str> = page.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap()).filter(|b| b.contains("HANDLE ABEND RESET")).collect();
        <[&str; 2]>::try_from(found).expect("two examples").map(str::to_string)
    };
    let english = examples(include_str!("../../../docs/using/input/README.md"));
    assert_eq!(english, examples(include_str!("../../../docs/zh/using/input/README.md")));
    assert_eq!(english, examples(include_str!("../../../docs/ja/using/input/README.md")));
    let [label, exit_program] = &english;
    // What each shows, and without the RESET what it shows before the task ends with which abend.
    for (example, shows, before, code) in [(label, "exit after LATE\n", "", "LATE"), (exit_program, "cleanup after ORD1\ncleanup after CLN1\n", "cleanup after ORD1\n", "CLN1")] {
        check_all("[cics]", example, shows);
        let without = example.replace("EXEC CICS HANDLE ABEND RESET END-EXEC", "");
        assert_ne!(&without, example);
        let (out, result, _) = outcome("[cics]", &without);
        assert_eq!(out, before);
        assert!(result.as_ref().is_err_and(|e| e.contains(&format!("the task ends with the abend {code}"))), "{result:?}");
    }
}

/// The address of DFHCOMMAREA can be set, and that of the storage of a program which LINK
/// started is gone after it.
#[test]
fn addresses() {
    let linkage = "01 DFHCOMMAREA. 05 CA PIC X(4).\n01 W PIC X(4).";
    let main = program("P", "01 A PIC X(4) VALUE 'main'. 01 PTR POINTER.", linkage,
        "DISPLAY CA. SET ADDRESS OF DFHCOMMAREA TO ADDRESS OF A. DISPLAY CA. CICS{LINK PROGRAM('Q') COMMAREA(PTR)}.
         SET ADDRESS OF W TO PTR. DISPLAY W. CICS{RETURN}.");
    let sub = program("Q", "01 B PIC X(4) VALUE 'subp'.", "01 DFHCOMMAREA. 05 P1 POINTER.\n01 V PIC X(4).",
        "SET P1 TO ADDRESS OF B. SET ADDRESS OF V TO P1. DISPLAY V. CICS{RETURN}.");
    let both = format!("{main}END PROGRAM P.\n{sub}END PROGRAM Q.\n");
    let (out, result, _) = outcome("[cics]\ncommarea = { value = 'wxyz' }", &both);
    assert_eq!(out, "wxyz\nmain\nsubp\n");
    assert!(result.unwrap_err().contains("W is used, but its address is not that of any storage, or of storage which is gone"));
}

/// What GETMAIN gives stays after the program which got it, until FREEMAIN.
#[test]
fn storage_of_the_task() {
    let data = "01 I PIC X VALUE '*'. 01 PTR POINTER. 01 P2 POINTER. 01 R PIC S9(8) COMP. 01 R2 PIC S9(8) COMP. 01 A PIC X(4).";
    let linkage = "01 DFHCOMMAREA. 05 CA PIC X(4).\n01 W PIC X(20).\n01 V PIC X(4).\n01 E. 05 FILLER PIC X(8). 05 TR PIC X(4).";
    let main = program("P", data, linkage,
        "CICS{GETMAIN SET(ADDRESS OF W) FLENGTH(LENGTH OF W) INITIMG(I)}. DISPLAY W.
         CICS{GETMAIN SET(PTR) LENGTH(0) RESP(R) RESP2(R2)}. DISPLAY R R2. IF PTR = NULL DISPLAY 'null'.
         CICS{ADDRESS EIB(P2) COMMAREA(PTR)}. SET ADDRESS OF E TO P2. SET ADDRESS OF V TO PTR. DISPLAY TR V.
         CICS{LINK PROGRAM('Q') COMMAREA(PTR)}. SET ADDRESS OF V TO PTR. DISPLAY V.
         CICS{FREEMAIN DATA(A) RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{FREEMAIN DATAPOINTER(PTR)}. CICS{FREEMAIN DATA(W)}. DISPLAY 'freed'. CICS{FREEMAIN DATAPOINTER(PTR)}.");
    let sub = program("Q", "", "01 DFHCOMMAREA. 05 P1 POINTER.\n01 V PIC X(4).",
        "CICS{GETMAIN SET(P1) FLENGTH(4)}. SET ADDRESS OF V TO P1. MOVE 'kept' TO V. CICS{RETURN}.");
    let both = format!("{main}END PROGRAM P.\n{sub}END PROGRAM Q.\n");
    let (out, result, _) = outcome("[cics]\ntransaction = 'CU01'\ncommarea = { value = 'wxyz' }", &both);
    assert_eq!(out, "********************\n+00000022+00000001\nnull\nCU01wxyz\nkept\n+00000016+00000001\nfreed\n");
    let error = result.unwrap_err();
    assert!(error.contains("as what it gives back was given back before"), "{error}");
    // Without a COMMAREA its address is the null value of CICS.
    let none = program("P", "01 PTR POINTER. 01 N REDEFINES PTR PIC X(4).", "", "CICS{ADDRESS COMMAREA(PTR)}. DISPLAY FUNCTION HEX-OF(N).");
    check_all("[cics]", &none, "FF000000\n");
}

/// [MF] CBL_FREE_MEM of what GETMAIN gave (MLM-104 of design/cases/mf-library-memory.tsv): its page has "returned when the memory
/// was allocated using CBL_ALLOC_MEM" (HRCLRHCALL27), and none tells what happens else: UCA076.
#[test]
fn storage_of_the_task_is_not_of_cbl_free_mem_hrclrhcall27() {
    let source = program("P", "01 P1 POINTER.", "", "CICS{GETMAIN SET(P1) FLENGTH(4)}. DISPLAY 'start'. CALL 'CBL_FREE_MEM' USING BY VALUE P1. DISPLAY 'end'.");
    let (out, result, _) = outcome_of("[cics]", &lowered_as(&source, cobaltite_semantics::Dialect::MicroFocus).unwrap_or_else(|e| panic!("{e:?}")));
    assert_eq!(out, "start\n");
    assert!(result.as_ref().is_err_and(|e| e.contains("UCA076")), "{result:?}");
}

/// ADDRESS CWA, TCTUA and TWA ("ADDRESS" of the API reference), which Enterprise Developer
/// 11.0 fully supports (HRRHCAPIAA04). The CWA has CWALENG bytes, "initially set to binary zeros"
/// (WRKAREA of the system initialization parameters), and is there as long as CICS is; the TWA
/// has TWALENG bytes, "initialized to binary zeroes" for each task ("Transaction work area
/// (TWA)", dfhp3_concepts_twa); what the TCTUA has comes from `tctua`, as no page says it.
/// What does not exist is "the null value, X'FF000000'".
#[test]
fn cwa_tctua_and_twa() {
    let data = "01 P1 POINTER. 01 P2 POINTER. 01 N2 REDEFINES P2 PIC X(4). 01 P3 POINTER. 01 P4 POINTER.";
    let linkage = "01 CW PIC X(4).\n01 TU PIC X(3).\n01 TW PIC X(2).";
    let main = program("P", data, linkage,
        "CICS{ADDRESS CWA(P1) TCTUA(P2) TWA(P3)}. SET ADDRESS OF CW TO P1. SET ADDRESS OF TU TO P2. SET ADDRESS OF TW TO P3.
         DISPLAY FUNCTION HEX-OF(CW) TU FUNCTION HEX-OF(TW). MOVE 'cwa1' TO CW. MOVE 'tw' TO TW.
         CICS{ADDRESS CWA(P4)}. IF P4 = P1 DISPLAY 'same'. CICS{START TRANSID('CU12')}. CICS{RETURN}.");
    let started = program("T", data, linkage,
        "CICS{ADDRESS CWA(P1) TCTUA(P2) TWA(P3)}. SET ADDRESS OF CW TO P1. SET ADDRESS OF TW TO P3.
         DISPLAY CW FUNCTION HEX-OF(TW) FUNCTION HEX-OF(N2). CICS{RETURN}.");
    let toml = "[cics]\ntctua = 'abc'\n[cics.assign]\nCWALENG = 4\nTWALENG = 2\n[cics.transactions]\nCU12 = 'T'";
    check_all(toml, &format!("{main}END PROGRAM P.\n{started}END PROGRAM T.\n"),
        "00000000abc0000\nsame\nEXEC CICS START TRANSID('CU12')\ncwa10000FF000000\n");
    let none = program("P", data, "", "CICS{ADDRESS CWA(P2)}. DISPLAY FUNCTION HEX-OF(N2). CICS{ADDRESS TCTUA(P2)}. DISPLAY FUNCTION HEX-OF(N2).");
    check_all("[cics.assign]\nCWALENG = 0\nTCTUALENG = 0", &none, "FF000000\nFF000000\n");
    let fails = |toml: &str, procedure: &str, expected: &str| {
        let error = outcome(toml, &program("P", data, "", procedure)).1.unwrap_err();
        assert!(error.contains(expected), "{error}");
        error
    };
    fails("[cics]", "CICS{ADDRESS TWA(P1)}.", "needs TWALENG in `cics.assign`");
    fails("[cics]", "CICS{ADDRESS TCTUA(P1)}.", "needs `cics.tctua`, as the pages of CICS do not say what the TCTUA has at first");
    fails("[cics]\ntctua = 'abc'\n[cics.assign]\nTCTUALENG = 2", "CICS{ADDRESS TCTUA(P1)}.", "TCTUALENG in `cics.assign` is not the length of `cics.tctua`");
    let with_terminal = program("P", data, "", "CICS{START TRANSID('CU12') TERMID('T1')}. CICS{RETURN}.");
    let t = program("T", data, "", "CICS{ADDRESS TCTUA(P1)}. CICS{RETURN}.");
    let error = outcome("[cics]\ntctua = 'abc'\n[cics.transactions]\nCU12 = 'T'", &format!("{with_terminal}END PROGRAM P.\n{t}END PROGRAM T.\n")).1.unwrap_err();
    assert!(error.contains("in a task which START started with TERMID"), "{error}");
}

/// LOAD and RELEASE of what `load` of the description has ("LOAD" and "RELEASE" of the API
/// reference): the task uses its copy again, and one with HOLD "is not released at task end".
/// INVREQ with RESP2 5 when "the program tries to release itself", 6 when "the program is not
/// loaded", and LENGERR with 19 when "LENGTH was used and the loaded program is larger than
/// 32 KB". Enterprise Developer 11.0 fully supports LOAD and RELEASE (HRRHCAPIAL05, HRRHCAPIAR0C).
#[test]
fn load_and_release() {
    let data = format!("{DATA} 01 P1 POINTER. 01 P2 POINTER. 01 F PIC S9(8) COMP.");
    let main = program("P", &data, "01 TB PIC X(6).",
        "CICS{LOAD PROGRAM('TABLE1') SET(P1) LENGTH(L)}. SET ADDRESS OF TB TO P1. DISPLAY TB L. MOVE 'x' TO TB(1:1).
         CICS{LOAD PROGRAM('table1') SET(P2) FLENGTH(F)}. IF P2 = P1 DISPLAY 'same ' TB. DISPLAY F.
         CICS{RELEASE PROGRAM('TABLE1')}. CICS{RELEASE PROGRAM('TABLE1') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{LOAD PROGRAM('TABLE1') SET(P1) HOLD}. SET ADDRESS OF TB TO P1. MOVE 'held' TO TB(1:4).
         CICS{RELEASE PROGRAM('P') RESP(R) RESP2(R2)}. DISPLAY R R2. CICS{START TRANSID('CU12')}. CICS{RETURN}.");
    let started = program("T", &data, "01 TB PIC X(6).",
        "CICS{LOAD PROGRAM('TABLE1') SET(P1)}. SET ADDRESS OF TB TO P1. DISPLAY TB.
         CICS{RELEASE PROGRAM('TABLE1')}. CICS{RELEASE PROGRAM('TABLE1') RESP(R) RESP2(R2)}. DISPLAY R R2. CICS{RETURN}.");
    let toml = "[cics]\n[cics.load]\nTABLE1 = 'abcdef'\n[cics.transactions]\nCU12 = 'T'";
    check_all(toml, &format!("{main}END PROGRAM P.\n{started}END PROGRAM T.\n"),
        "abcdef+0006\nsame xbcdef\n+00000006\n+00000016+00000006\n+00000016+00000005\nEXEC CICS START TRANSID('CU12')\nheldef\n+00000016+00000006\n");
    let big = format!("[cics]\n[cics.load]\nBIG = '{}'", "x".repeat(32768));
    check(&big, "CICS{LOAD PROGRAM('BIG') LENGTH(L) RESP(R) RESP2(R2)}. DISPLAY R R2.", "+00000022+00000019\n");
    fails("[cics]", "CICS{LOAD PROGRAM('P')}.", "not supported: LOAD PROGRAM('P'), as what the load module of a program has is not known");
    fails("[cics]", "CICS{LOAD PROGRAM('NONE')}.", "the description of the input needs NONE in `cics.load`");
    refused("CICS{LOAD PROGRAM('TABLE1') ENTRY(R)}.", "not supported: the option ENTRY of EXEC CICS LOAD");
}

/// SET of READQ TS and READQ TD: the data in storage of CICS, which for READQ TS "is
/// valid until the next READQ TS command" and for READQ TD "is retained until another transient
/// data command is executed"; LENGTH "must be specified" with SET of READQ TS ("READQ TS" and
/// "READQ TD" of the API reference). Enterprise Developer 11.0 fully supports SET of both, and of
/// RETRIEVE (HRRHCAPIAR06, HRRHCAPIAR05, HRRHCAPIAR0J), which is refused: no RETRIEVE page of CICS TS
/// 3.1 to 6.x and no programming guide of 3.2 to 5.2 says until when what SET addresses stays valid.
#[test]
fn set_of_queues() {
    let data = format!("{DATA} 01 P1 POINTER. 01 P2 POINTER.");
    let linkage = "01 Q PIC X(5).\n01 Q2 PIC X(5).";
    let toml = "[cics]\nts = [{ name = 'TSQ', items = ['first', 'secnd'] }]\ntd = [{ name = 'TDQ', records = ['tdrec', 'tdtwo'] }]\n\
        retrieve = []";
    let text = "CICS{READQ TS QUEUE('TSQ') SET(P1) LENGTH(L)}. SET ADDRESS OF Q TO P1. DISPLAY Q L.
        CICS{READQ TD QUEUE('TDQ') SET(P2)}. SET ADDRESS OF Q2 TO P2. DISPLAY Q2.
        CICS{READQ TS QUEUE('TSQ') SET(P2) LENGTH(L)}. SET ADDRESS OF Q2 TO P2. DISPLAY Q2. DISPLAY Q.";
    let (out, result, _) = outcome(toml, &program("P", &data, linkage, text));
    assert_eq!(out, "first+0005\ntdrec\nsecnd\n");
    let error = result.unwrap_err();
    assert!(error.contains("Q is used, but its address is not that of any storage, or of storage which is gone"), "{error}");
    let td = "CICS{READQ TD QUEUE('TDQ') SET(P2)}. SET ADDRESS OF Q2 TO P2. CICS{DELETEQ TD QUEUE('TDQ')}. DISPLAY Q2.";
    let error = outcome(toml, &program("P", &data, linkage, td)).1.unwrap_err();
    assert!(error.contains("Q2 is used, but its address is not that of any storage, or of storage which is gone"), "{error}");
    let refused = |text: &str, expected: &str| {
        let errors = lowered(&program("P", &data, "", text)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("CICS{READQ TS QUEUE('TSQ') SET(P1)}.", "EXEC CICS READQ TS needs LENGTH with SET");
    refused("CICS{RETRIEVE SET(P1) LENGTH(L)}.", "not supported: EXEC CICS RETRIEVE with SET, as no version of the API reference");
    refused("CICS{READQ TS QUEUE('TSQ') SET(P1) LENGTH(5)}.", "LENGTH of EXEC CICS READQ TS with SET needs an item");
    refused("CICS{READQ TD QUEUE('TDQ') SET(P1) LENGTH(L)}.", "not supported: EXEC CICS READQ TD with SET and LENGTH");
    refused("CICS{READQ TD QUEUE('TDQ')}.", "EXEC CICS READQ TD needs INTO or SET");
}

/// SET of READ, READNEXT and READPREV: of READ "valid until the next READ command for the same
/// file or until completion of a corresponding REWRITE, DELETE, or UNLOCK command or a SYNCPOINT in
/// the case of READ UPDATE SET", of a browse "until the next READNEXT or READPREV command that
/// specifies SET for the same browse", and "no longer valid after an ENDBR or SYNCPOINT command"
/// ("READ", dfhp4_read, and "READPREV", dfhp4_readprev, of the API reference). Enterprise
/// Developer 11.0 fully supports SET of the three (HRRHCAPIAR01, HRRHCAPIAR02, HRRHCAPIAR03).
#[test]
fn set_of_files() {
    let data = format!("{DATA} 01 P1 POINTER. 01 P2 POINTER.");
    let linkage = "01 Q PIC X(5).\n01 Q2 PIC X(5).";
    let text = "MOVE '01' TO K. CICS{READ FILE('CUST') SET(P1) RIDFLD(K) LENGTH(L)}. SET ADDRESS OF Q TO P1. DISPLAY Q L.
        CICS{STARTBR FILE('CUST') RIDFLD(K)}. CICS{READNEXT FILE('CUST') SET(P2) RIDFLD(K)}. SET ADDRESS OF Q2 TO P2. DISPLAY Q2.
        CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K)}. DISPLAY Q2 REC.
        CICS{READPREV FILE('CUST') SET(P2) RIDFLD(K)}. DISPLAY Q. SET ADDRESS OF Q2 TO P2. DISPLAY Q2. CICS{ENDBR FILE('CUST')}.
        MOVE '11' TO K. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K)}. DISPLAY Q.";
    let (out, result, _) = outcome(FILE, &program("P", &data, linkage, text));
    assert_eq!(out, "01aaa+0005\n01aaa\n01aaa02bbb\n01aaa\n02bbb\n");
    let error = result.unwrap_err();
    assert!(error.contains("Q is used, but its address is not that of any storage, or of storage which is gone"), "{error}");
    let gone = |text: &str, item: &str| {
        let error = outcome(FILE, &program("P", &data, linkage, text)).1.unwrap_err();
        assert!(error.contains(&format!("{item} is used, but its address is not that of any storage, or of storage which is gone")), "{error}");
    };
    gone("MOVE '01' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K)}. CICS{READNEXT FILE('CUST') SET(P2) RIDFLD(K)}. SET ADDRESS OF Q2 TO P2.
        CICS{ENDBR FILE('CUST')}. DISPLAY Q2.", "Q2");
    gone("MOVE '01' TO K. CICS{READ FILE('CUST') SET(P1) RIDFLD(K)}. SET ADDRESS OF Q TO P1. CICS{SYNCPOINT}. DISPLAY Q.
        CICS{READ FILE('CUST') SET(P2) RIDFLD(K) UPDATE}. SET ADDRESS OF Q2 TO P2. CICS{SYNCPOINT}. DISPLAY Q2.", "Q2");
    gone("MOVE '01' TO K. CICS{READ FILE('CUST') SET(P2) RIDFLD(K) UPDATE}. SET ADDRESS OF Q2 TO P2.
        CICS{REWRITE FILE('CUST') FROM(Q2)}. DISPLAY Q2.", "Q2");
    refused("CICS{READ FILE('CUST') RIDFLD(K)}.", "EXEC CICS READ needs INTO or SET");
}

/// READ UPDATE with TOKEN can hold more than one record of a file, and REWRITE, DELETE and UNLOCK
/// with the TOKEN are for that record: "a unique identifier for this READ UPDATE request", "If you
/// specify TOKEN it implies update"; INVREQ 47 for "a token whose value cannot be matched against
/// any token", INVREQ 30 for "A REWRITE command is issued without a token and no previous READ for
/// UPDATE (also without a token) can be found" (READ dfhp4_read, REWRITE dfhp4_rewrite, DELETE
/// dfhp4_delete, UNLOCK dfhp4_unlock of the API reference). READNEXT and READPREV have UPDATE and
/// TOKEN for RLS only (dfhp4_readnext). Enterprise Developer 11.0 fully supports TOKEN of READ,
/// READNEXT, READPREV, REWRITE, DELETE and UNLOCK (HRRHCAPIAR01, AR02, AR03, AR0P, AD09, AU01), and only checks
/// the syntax of DELETE with RIDFLD and TOKEN (HRRHCAPIAD0F).
#[test]
fn tokens() {
    let data = format!("{DATA} 01 T1 PIC S9(8) COMP. 01 T2 PIC S9(8) COMP.");
    let text = "MOVE '01' TO K. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T1)}. MOVE '02' TO K. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) UPDATE TOKEN(T2)}.
        IF T1 NOT = T2 DISPLAY 'two' END-IF. MOVE '02new' TO REC. CICS{REWRITE FILE('CUST') FROM(REC) TOKEN(T2)}.
        MOVE '01new' TO REC. CICS{REWRITE FILE('CUST') FROM(REC) TOKEN(T1)}. CICS{REWRITE FILE('CUST') FROM(REC) TOKEN(T1) RESP(R) RESP2(R2)}. DISPLAY R R2.
        MOVE '11' TO K. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T1)}. CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') UPDATE}.
        CICS{REWRITE FILE('CUST') FROM(REC)}. CICS{REWRITE FILE('CUST') FROM(REC) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{DELETE FILE('CUST') TOKEN(T1)}. CICS{UNLOCK FILE('CUST') TOKEN(T1) RESP(R) RESP2(R2)}. DISPLAY R R2. CICS{UNLOCK FILE('CUST')}.
        CICS{READ FILE('CUST') INTO(REC) RIDFLD('11') RESP(R)}. DISPLAY R.";
    let (out, result, _) = outcome(FILE, &program("P", &data, "", text));
    // What TOKEN holds is not said beyond "unique"; here it counts.
    let expected = "two\nEXEC CICS REWRITE FILE('CUST') FROM('02new') TOKEN(2)\nEXEC CICS REWRITE FILE('CUST') FROM('01new') TOKEN(1)\n+00000016+00000047\n\
        EXEC CICS REWRITE FILE('CUST') FROM('01new')\n+00000016+00000030\nEXEC CICS DELETE FILE('CUST') TOKEN(3)\n    the key is '11'\n+00000016+00000047\n+00000013\n";
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    let fails = |text: &str, expected: &str| {
        let error = outcome(FILE, &program("P", &data, "", text)).1.unwrap_err();
        assert!(error.contains(expected), "{error}");
        error
    };
    point(fails("CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') TOKEN(T1)}. CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') TOKEN(T2)}.",
        "not supported: READ UPDATE of a record which the task has read for update already"), "UCI031");
    // TOKEN of a record of another file (dfhp4_rewrite: INVREQ 47 only for a token which matches none in use).
    let two = format!("{FILE}[[cics.files]]\nname = 'ORD'\nkey = {{ start = 1, length = 2 }}\nrecord-length = 5\nrecords = ['01xxx']\n");
    let text = "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') UPDATE TOKEN(T1)}. CICS{REWRITE FILE('ORD') FROM(REC) TOKEN(T1)}.";
    let error = outcome(&two, &program("P", &data, "", text)).1.unwrap_err();
    assert!(error.contains("not supported: TOKEN of a record of another file"), "{error}");
    point(error, "UCI029");
    refused("CICS{DELETE FILE('CUST') RIDFLD(K) TOKEN(R)}.", "not supported: EXEC CICS DELETE with both TOKEN and RIDFLD");
}

/// UPDATE and TOKEN of READNEXT and READPREV are for files accessed in RLS mode only: "If you
/// specify UPDATE for a file accessed in non-RLS mode, CICS returns INVREQ", RESP2 54, "UPDATE is
/// not allowed because the file is not a VSAM file that is accessed in RLS mode", and "TOKEN
/// without the UPDATE keyword implies UPDATE" (READNEXT dfhp4_readnext, READPREV dfhp4_readprev of
/// the API reference 5.3). A file is not, unless the description says `rls = true`: "If you specify
/// RLSACCESS(NO) or allow it to default, CICS opens the file in LSR or NSR access mode" (FILE
/// attributes, dfha4_attributes, 5.5). Enterprise Developer 11.0 fully supports TOKEN of READNEXT
/// and READPREV (HRRHCAPIAR02, HRRHCAPIAR03).
#[test]
fn tokens_of_browses_without_rls() {
    let data = format!("{DATA} 01 T1 PIC S9(8) COMP.");
    let text = "MOVE '01' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K)}.
        CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T1) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) UPDATE TOKEN(T1) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{READPREV FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T1) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K)}. DISPLAY REC.";
    let (out, result, _) = outcome(FILE, &program("P", &data, "", text));
    let invreq = "+00000016+00000054\n";
    assert_eq!((out.as_str(), result), (format!("{}01aaa\n", invreq.repeat(3)).as_str(), Ok(0)));
    // "If you specify UPDATE, you must also specify TOKEN" (dfhp4_readnext, dfhp4_readprev, 5.3
    // p. 462), whether the file is accessed in RLS mode or not: nothing runs.
    refused("MOVE '01' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K)}. CICS{READPREV FILE('CUST') INTO(REC) RIDFLD(K) UPDATE RESP(R)}.",
        "EXEC CICS READPREV with UPDATE needs TOKEN");
    refused("CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) UPDATE}.", "EXEC CICS READNEXT with UPDATE needs TOKEN");
}

/// With `rls = true` READNEXT and READPREV with TOKEN read for update: "CICS supports only one
/// active TOKEN at a time for a given REQID. Thus, a TOKEN value remains valid only until the
/// following READNEXT, READPREV, RESETBR, or ENDBR command for this browse, or until a REWRITE,
/// DELETE, or UNLOCK command (whichever is first)"; "You must specify the returned TOKEN on a
/// subsequent REWRITE or DELETE command", and on UNLOCK "to identify the token that is being
/// invalidated" (READNEXT dfhp4_readnext, READPREV dfhp4_readprev, 5.3 pp. 457-462).
/// Inferred, as no page says it in so many words:
/// - RESETBR ends a TOKEN of READPREV too, whose page of 5.3 does not list RESETBR, from "only one
///   active TOKEN at a time for a given REQID" and "CICS supports only one TOKEN in a browse
///   sequence" (READNEXT, p. 457);
/// - a TOKEN which is no longer valid is INVREQ 47, whose texts speak of a READ for UPDATE
///   (REWRITE dfhp4_rewrite, DELETE dfhp4_delete, UNLOCK dfhp4_unlock), from UNLOCK "invalidates
///   the TOKEN value so that it cannot be used to complete an update" (dfhp4_unlock, pp. 721-722).
/// Refused: REWRITE, DELETE or UNLOCK of the file while a TOKEN of a browse which it does not name
/// is valid. "An UNLOCK in a browse invalidates the TOKEN returned by the last request" (READNEXT),
/// and UNLOCK and DELETE speak only of the TOKEN they name (dfhp4_unlock; DELETE TOKEN "returned on
/// a previous READ UPDATE or BROWSE for UPDATE request", dfhp4_delete, p. 150).
/// Enterprise Developer 11.0: HRRHCAPIAR02, HRRHCAPIAR03.
#[test]
fn tokens_of_browses_with_rls() {
    let rls = format!("{FILE}rls = true\n");
    let data = format!("{DATA} 01 T1 PIC S9(8) COMP. 01 T2 PIC S9(8) COMP.");
    let text = "MOVE '01' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K)}.
        CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T1)}. DISPLAY T1.
        MOVE '01new' TO REC. CICS{REWRITE FILE('CUST') FROM(REC) TOKEN(T1)}.
        CICS{REWRITE FILE('CUST') FROM(REC) TOKEN(T1) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) UPDATE TOKEN(T1)}. DISPLAY REC.
        CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K)}. DISPLAY REC.
        CICS{DELETE FILE('CUST') TOKEN(T1) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{READPREV FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T2)}.
        CICS{DELETE FILE('CUST') TOKEN(T2)}.
        CICS{READPREV FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T2)}. DISPLAY REC.
        CICS{UNLOCK FILE('CUST') TOKEN(T2)}.
        CICS{UNLOCK FILE('CUST') TOKEN(T2) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{READPREV FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T2)}. DISPLAY REC.
        CICS{RESETBR FILE('CUST') RIDFLD(K)}.
        CICS{REWRITE FILE('CUST') FROM(REC) TOKEN(T2) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T2)}.
        CICS{ENDBR FILE('CUST')}.
        CICS{UNLOCK FILE('CUST') TOKEN(T2) RESP(R) RESP2(R2)}. DISPLAY R R2 T2.
        CICS{READ FILE('CUST') INTO(REC) RIDFLD('11') RESP(R)}. DISPLAY R.";
    let (out, result, _) = outcome(&rls, &program("P", &data, "", text));
    // What TOKEN holds is not said beyond "the request identifier"; here it counts on from those of READ.
    let gone = "+00000016+00000047\n";
    let expected = format!(
        "+00000001\nEXEC CICS REWRITE FILE('CUST') FROM('01new') TOKEN(1)\n{gone}02bbb\n11ccc\n{gone}\
        EXEC CICS DELETE FILE('CUST') TOKEN(3)\n    the key is '11'\n02bbb\n{gone}01new\n{gone}+00000016+00000047+00000006\n+00000013\n"
    );
    assert_eq!((out.as_str(), result), (expected.as_str(), Ok(0)));
    let fails = |text: &str, expected: &str| {
        let error = outcome(&rls, &program("P", &data, "", text)).1.unwrap_err();
        assert!(error.contains(expected), "{error}");
        error
    };
    let browse = "MOVE '01' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K)}.";
    point(fails(
        &format!("CICS{{READ FILE('CUST') INTO(REC) RIDFLD('02') UPDATE}}. {browse} CICS{{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T1)}}. CICS{{REWRITE FILE('CUST') FROM(REC)}}."),
        "not supported: EXEC CICS REWRITE of CUST while TOKEN(1) of READNEXT or READPREV, which it does not name, is valid",
    ), "UCI030");
    point(fails(
        &format!("{browse} CICS{{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T1)}}. CICS{{UNLOCK FILE('CUST')}}."),
        "not supported: EXEC CICS UNLOCK of CUST while TOKEN(1) of READNEXT or READPREV",
    ), "UCI030");
    // Each TOKEN of another browse which the command does not name, whichever was given first.
    let two = "MOVE '01' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K) REQID(1)}. CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) REQID(1) TOKEN(T1)}.
        MOVE '02' TO K. CICS{STARTBR FILE('CUST') RIDFLD(K) REQID(2)}. CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) REQID(2) TOKEN(T2)}.";
    point(fails(
        &format!("{two} CICS{{REWRITE FILE('CUST') FROM(REC) TOKEN(T2)}}."),
        "not supported: EXEC CICS REWRITE of CUST while TOKEN(1) of READNEXT or READPREV, which it does not name, is valid",
    ), "UCI030");
    point(fails(
        &format!("{two} CICS{{DELETE FILE('CUST') TOKEN(T1)}}."),
        "not supported: EXEC CICS DELETE of CUST while TOKEN(2) of READNEXT or READPREV, which it does not name, is valid",
    ), "UCI030");
    point(fails(
        &format!("{two} CICS{{UNLOCK FILE('CUST')}}."),
        "not supported: EXEC CICS UNLOCK of CUST while TOKEN(1) and TOKEN(2) of READNEXT or READPREV",
    ), "UCI030");
    point(fails(
        &format!("CICS{{READ FILE('CUST') INTO(REC) RIDFLD('01') UPDATE}}. {browse} CICS{{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) TOKEN(T1)}}."),
        "not supported: READNEXT UPDATE of a record which the task has read for update already",
    ), "UCI034");
}

/// SYSID which names the local system, which ASSIGN SYSID gives, is for this system: "the resource
/// to be accessed is assumed to be on the local system" (ASSIGN, dfhp4_assign), "unless the SYSID
/// option names the local system" (function shipping, dfht124), "CICS ignores the name" (LINK,
/// dfhp4_link). The description can have SYSIDERR for a command.
/// Enterprise Developer 11.0 fully supports SYSID of the commands for files, queues, LINK, START
/// and CANCEL (HRRHCAPIAR01, AW13, AL01, AS2C, AC01 and the others in cics-support.tsv).
#[test]
fn the_local_system() {
    let toml = format!("{FILE}[cics.assign]\nSYSID = 'CICA'\n");
    check(&toml, "CICS{ASSIGN SYSID(A)}. MOVE '01' TO K. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) SYSID(A)}. DISPLAY A REC.", "CICA01aaa\n");
    fails(&toml, "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') LENGTH(L) KEYLENGTH(2) SYSID('CICB')}.", "the task ends with the abend AEYQ: SYSIDERR");
    fails(FILE, "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') SYSID('CICA')}.", "the description of the input needs the name of the local system");
    let other = format!("{toml}[[cics.conditions]]\ncommand = \"READ FILE('CUST') ... SYSID('CICB') ...\"\ncondition = 'SYSIDERR'\nresp2 = 130\n");
    check(&other, "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') SYSID('CICB') RESP(R) RESP2(R2)}. DISPLAY R R2.", "+00000053+00000130\n");
}

/// SYSID of a name which is "neither the local system nor a remote system that is defined by a
/// CONNECTION or IPCONN definition" is SYSIDERR (READ dfhp4_read, WRITE dfhp4_write, of CICS TS
/// 5.3 SC34-7402-00 and 6.x), with RESP2 130 for the commands for files (dfhp4_read,
/// dfhp4_startbr), 4 for READQ TS and WRITEQ TS (dfhp4_readqts, dfhp4_writeqts), 18 for LINK, "The
/// SYSID specified cannot be found in the intersystem table" (dfhp4_link), and none for DELETEQ TS,
/// the queues of transient data and CANCEL (dfhp4_deleteqts, dfhp4_writeqtd, dfhp4_cancel); RESP2
/// 1 and 2 of START are for routing and CHANNEL (dfhp4_start). Bytes 1 and 2 of EIBRCODE are
/// X'0C00', "name not that of TCTSE" (EIB fields, EIBRCODE, note 1 and figure 5); LINK has no row
/// for SYSIDERR there, so its byte 3 is EIBRESP (the note of EIBRCODE). A system which
/// `cics.systems` describes would have the command shipped to
/// it, which is refused; so is a command for a file without the LENGTH or KEYLENGTH that "cannot be
/// found in the resource definition" then (dfhp4_read, dfhp4_readnext, dfhp4_readprev, dfhp4_rewrite,
/// dfhp4_write, dfhp4_delete, dfhp4_startbr, dfhp4_resetbr). Enterprise Developer 11.0 fully
/// supports SYSID (HRRHCAPIAR01, AR02, AR03, AW0X, AR06, AW13, AL01, AS2C, AS2F).
#[test]
fn systems_which_are_not_defined() {
    let toml = format!("{FILE}[cics.assign]\nSYSID = 'CICA'\n[[cics.systems]]\nname = 'CICB'\n");
    check(&toml,
        "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') LENGTH(L) KEYLENGTH(2) SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.
         MOVE EIBRCODE TO C. IF C = X'D00C00000000' DISPLAY 'D00C'.
         CICS{WRITE FILE('CUST') FROM(REC) RIDFLD(K) LENGTH(5) KEYLENGTH(2) SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{STARTBR FILE('CUST') RIDFLD(K) KEYLENGTH(2) SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{ENDBR FILE('CUST') SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{WRITEQ TS QUEUE('Q') FROM(REC) SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.
         MOVE EIBRCODE TO C. IF C = X'D00C00000000' DISPLAY 'D00C'.
         CICS{READQ TS QUEUE('Q') INTO(REC) SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{DELETEQ TS QUEUE('Q') SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{WRITEQ TD QUEUE('TDQ') FROM(REC) SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{START TRANSID('T1') SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.
         MOVE EIBRCODE TO C. IF C = X'D00C00000000' DISPLAY 'D00C'.
         CICS{CANCEL REQID('R1') SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.",
        "+00000053+00000130\nD00C\n+00000053+00000130\n+00000053+00000130\n+00000053+00000130\n+00000053+00000004\nD00C\n\
         +00000053+00000004\n+00000053+00000000\n+00000053+00000000\n+00000053+00000000\nD00C\n+00000053+00000000\n");
    check(&toml, "CICS{LINK PROGRAM('Q') SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.", "+00000053+00000018\n");
    // LINK has no row for SYSIDERR in the table of EIBRCODE, so byte 3 is EIBRESP, X'35', as the
    // note of EIBRCODE has it for a condition without one.
    check(&toml, "CICS{LINK PROGRAM('Q') SYSID('CICZ') RESP(R)}. MOVE EIBRCODE TO C. IF C = X'000000350000' DISPLAY 'byte 3'.", "byte 3\n");
    // A SYSIDERR of the description for another cause, such as a link out of service, has bytes 1
    // and 2 which figure 5 gives by the cause, and the description does not.
    let forced = format!("{toml}[[cics.conditions]]\ncommand = \"READ FILE('CUST') ... SYSID('CICB') ...\"\ncondition = 'SYSIDERR'\nresp2 = 130\n");
    fails(&forced, "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') SYSID('CICB') RESP(R) RESP2(R2)}. MOVE EIBRCODE TO C.",
        "not supported: SYSIDERR of the description of the input in a program which uses EIBRCODE, as its bytes 1 and 2 tell the cause");
    check(&forced, "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') SYSID('CICB') RESP(R) RESP2(R2)}. DISPLAY R R2.", "+00000053+00000130\n");
    fails(&toml, "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') LENGTH(L) KEYLENGTH(2) SYSID('CICB')}.",
        "there is no file CUST in `files` of the system CICB in `cics.systems` of the description of the input");
    fails(&toml, "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') KEYLENGTH(2) SYSID('CICZ')}.",
        "not supported: EXEC CICS READ with SYSID of another system and without LENGTH, which CICS cannot find in the resource definition then");
    fails(&toml, "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') LENGTH(L) SYSID('CICZ')}.", "EXEC CICS READ with SYSID of another system and without KEYLENGTH");
    fails(&toml, "CICS{WRITE FILE('CUST') FROM(REC) RIDFLD(K) LENGTH(5) SYSID('CICB')}.", "EXEC CICS WRITE with SYSID of another system and without KEYLENGTH");
    fails(&toml, "CICS{STARTBR FILE('CUST') RIDFLD(K) SYSID('CICZ')}.", "EXEC CICS STARTBR with SYSID of another system and without KEYLENGTH");
    fails(&toml, "CICS{DELETE FILE('CUST') RIDFLD(K) SYSID('CICZ')}.", "EXEC CICS DELETE with SYSID of another system and without KEYLENGTH");
    // With RBA or RRN KEYLENGTH is not needed, but LENGTH always is.
    check(&toml, "CICS{WRITE FILE('CUST') FROM(REC) RIDFLD(R) LENGTH(5) RRN SYSID('CICZ') RESP(R)}. DISPLAY R.", "+00000053\n");
    fails(&toml, "CICS{WRITE FILE('CUST') FROM(REC) RIDFLD(R) RRN SYSID('CICZ')}.", "EXEC CICS WRITE with SYSID of another system and without LENGTH");
    fails(&toml, "CICS{READ FILE('CUST') INTO(REC) RIDFLD(R) RRN SYSID('CICZ')}.", "EXEC CICS READ with SYSID of another system and without LENGTH");
    fails(&toml, "CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(R) RBA SYSID('CICZ')}.", "EXEC CICS READNEXT with SYSID of another system and without LENGTH");
    fails(&toml, "CICS{REWRITE FILE('CUST') FROM(REC) SYSID('CICZ')}.", "EXEC CICS REWRITE with SYSID of another system and without LENGTH");
    check(&toml, "CICS{REWRITE FILE('CUST') FROM(REC) LENGTH(5) SYSID('CICZ') RESP(R) RESP2(R2)}. DISPLAY R R2.", "+00000053+00000130\n");
    let wrong = |toml: &str, expected: &str| {
        let error = Description::parse(&format!("format = 1\n{toml}"), "in.toml", Path::new("")).err().expect("it is wrong").to_string();
        assert!(error.contains(expected), "{error}");
    };
    wrong("[cics]\n[[cics.systems]]\nname = 'CICB'\n[[cics.systems]]\nname = 'CICB'\n", "the system CICB is in `cics.systems` twice");
    wrong("[cics]\nassign = { SYSID = 'CICA' }\n[[cics.systems]]\nname = 'CICA'\n", "the system CICA is the local one");
    wrong("[cics]\n[[cics.systems]]\nname = 'CICSB'\n", "name has 4 bytes at most in the encoding of the source");
    wrong("[cics]\n[[cics.systems]]\nnetname = 'X'\n", "netname");
}

/// The local system CICA, and the remote systems CICB, with its own files and queues, and CICC,
/// whose link is out of service.
const SHIPPED: &str = "[cics.assign]\nSYSID = 'CICA'\n\
    [[cics.systems]]\nname = 'CICB'\n\
    [[cics.systems.files]]\nname = 'CUST'\nkey = { start = 1, length = 2 }\nrecord-length = 5\nrecords = ['01rem', '05far']\nrecoverable = true\n\
    [[cics.systems.ts]]\nname = 'Q'\nitems = ['rq1']\n\
    [[cics.systems.td]]\nname = 'TDQ'\nrecords = ['rtd']\n\
    [[cics.systems]]\nname = 'CICC'\nout-of-service = true\n";

/// Function shipping: SYSID of a remote system which `cics.systems` describes runs the commands for
/// files and queues against its own, "just as though" they were local: "the resource definitions
/// on the local system are not referenced, unless the SYSID option names the local system", and
/// "The mirror transaction executes the request on your behalf" (Intercommunication Guide of CICS
/// TS 5.3, SC34-7415-00, "Introduction to programming for function shipping", p. 251). "Requests
/// that are shipped to a remote system can raise any of the exception conditions for the command
/// that can occur if the resource is local" ("Function shipping exception conditions", p. 253):
/// here INVREQ 26 of KEYLENGTH and NOTFND 80 (dfhp4_read), and INVREQ 35 of ENDBR, as a browse of
/// the remote file is none of the local one (dfhp4_endbr). A sync point is that of the mirror
/// transactions too ("CICS function shipping", p. 45), with rollback ("Synchronization levels",
/// p. 28). The SET of READ is "valid until the next READ command for the same file" (dfhp4_read),
/// and the file of another system is another file. Enterprise Developer 11.0 fully supports SYSID
/// (HRRHCAPIAR01, AR02, AR03, AW0X, AR06, AW13).
#[test]
fn function_shipping() {
    let toml = format!("{FILE}{SHIPPED}");
    let remote = "MOVE 5 TO L. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) LENGTH(L) KEYLENGTH(2) SYSID('CICB') RESP(R)}. DISPLAY R REC.";
    let local = "CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) RESP(R)}. DISPLAY R REC.";
    check(&toml, &format!("MOVE '01' TO K. {remote} {local}"), "+0000000001rem\n+0000000001aaa\n");
    check(&toml,
        &format!("MOVE '07new' TO REC. MOVE '07' TO K. CICS{{WRITE FILE('CUST') FROM(REC) RIDFLD(K) LENGTH(5) KEYLENGTH(2) SYSID('CICB')}}. {local} {remote}"),
        "EXEC CICS WRITE FILE('CUST') FROM('07new') RIDFLD('07') SYSID('CICB')\n+0000001307new\n+0000000007new\n");
    check(&toml,
        "MOVE '01' TO K. MOVE 5 TO L. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) LENGTH(L) KEYLENGTH(3) SYSID('CICB') RESP(R) RESP2(R2)}. DISPLAY R R2.
         MOVE '99' TO K. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) LENGTH(L) KEYLENGTH(2) SYSID('CICB') RESP(R) RESP2(R2)}. DISPLAY R R2.",
        "+00000016+00000026\n+00000013+00000080\n");
    check(&toml,
        "MOVE LOW-VALUES TO K. CICS{STARTBR FILE('CUST') RIDFLD(K) KEYLENGTH(2) SYSID('CICB')}.
         MOVE 5 TO L. CICS{READNEXT FILE('CUST') INTO(REC) RIDFLD(K) LENGTH(L) KEYLENGTH(2) SYSID('CICB')}. DISPLAY K REC.
         CICS{ENDBR FILE('CUST') RESP(R) RESP2(R2)}. DISPLAY R R2. CICS{ENDBR FILE('CUST') SYSID('CICB') RESP(R)}. DISPLAY R.",
        "0101rem\n+00000016+00000035\n+00000000\n");
    // The remote file is recoverable, and SYNCPOINT ROLLBACK gives its record back.
    check(&toml,
        &format!("MOVE SPACES TO REC. MOVE '05' TO K. CICS{{DELETE FILE('CUST') RIDFLD(K) KEYLENGTH(2) SYSID('CICB')}}. {remote} CICS{{SYNCPOINT ROLLBACK}}. {remote}"),
        "EXEC CICS DELETE FILE('CUST') RIDFLD('05') SYSID('CICB')\n+00000013     \nEXEC CICS SYNCPOINT ROLLBACK\n+0000000005far\n");
    let unknown = toml.replace("recoverable = true\n", "");
    fails(&unknown, "CICS{DELETE FILE('CUST') RIDFLD('05') KEYLENGTH(2) SYSID('CICB')}. CICS{SYNCPOINT ROLLBACK}.",
        "does not tell whether the file CUST of the system CICB is `recoverable`");
    // Queues of temporary storage and transient data.
    check(&toml,
        "MOVE SPACES TO REC. CICS{READQ TS QUEUE('Q') INTO(REC) SYSID('CICB')}. DISPLAY REC. MOVE 'two' TO REC. CICS{WRITEQ TS QUEUE('Q') FROM(REC) SYSID('CICB') NUMITEMS(N)}. DISPLAY N.
         CICS{READQ TD QUEUE('TDQ') INTO(REC) SYSID('CICB')}. DISPLAY REC. CICS{READQ TD QUEUE('TDQ') INTO(REC) SYSID('CICB') RESP(R)}. DISPLAY R.",
        "rq1  \nEXEC CICS WRITEQ TS QUEUE('Q') FROM('two  ') SYSID('CICB')\n+0002\nrtd  \n+00000023\n");
    fails(&toml, "CICS{READQ TS QUEUE('Q') INTO(REC)}.", "`cics.ts` in the description of the input has to tell which queues there are");
    fails(&toml, "CICS{READQ TD QUEUE('NONE') INTO(REC) SYSID('CICB')}.", "there is no queue NONE in `td` of the system CICB in `cics.systems`");
    fails(&format!("{FILE}[cics.assign]\nSYSID = 'CICA'\n[[cics.systems]]\nname = 'CICB'\n"), "CICS{READQ TS QUEUE('Q') INTO(REC) SYSID('CICB')}.",
        "`ts` of the system CICB in `cics.systems` in the description of the input has to tell which queues there are");
    // SET of a remote file stays after a READ of the local one of the same name.
    let data = format!("{DATA} 01 P1 POINTER.");
    let text = format!("MOVE '01' TO K. CICS{{READ FILE('CUST') SET(P1) RIDFLD(K) LENGTH(L) KEYLENGTH(2) SYSID('CICB')}}. SET ADDRESS OF Q TO P1. {local} DISPLAY Q.
        CICS{{READ FILE('CUST') INTO(REC) RIDFLD(K) LENGTH(L) KEYLENGTH(2) SYSID('CICB')}}. DISPLAY Q.");
    let (out, result, _) = outcome(&toml, &program("P", &data, "01 Q PIC X(5).", &text));
    assert_eq!(out, "+0000000001aaa\n01rem\n");
    let error = result.unwrap_err();
    assert!(error.contains("Q is used, but its address is not that of any storage, or of storage which is gone"), "{error}");
}

/// START with SYSID of a described remote system starts the transaction there: "You can, however,
/// name a remote system explicitly in the SYSID option. This use of the START command is thus
/// essentially a special case of CICS function shipping" (Intercommunication Guide 5.3,
/// SC34-7415-00, "Starting a transaction on a remote system", p. 259). It is only written, and no
/// task is started here, even for a transaction which `cics.transactions` has. Enterprise
/// Developer 11.0 fully supports SYSID of START (HRRHCAPIAS2C, AS2F).
#[test]
fn start_on_a_remote_system() {
    let toml = format!("[cics]\ntransactions = {{ T1 = 'P' }}\n{SHIPPED}");
    check(&toml, "MOVE 'data' TO REC. CICS{START TRANSID('T1') SYSID('CICB') FROM(REC) REQID('R1') RESP(R)}. DISPLAY R EIBREQID.",
        "EXEC CICS START TRANSID('T1') SYSID('CICB') FROM('data ') REQID('R1')\n+00000000R1      \n");
    // CANCEL there would need what that system has of START requests.
    fails(&toml, "CICS{CANCEL REQID('R1') SYSID('CICB')}.", "not supported: CANCEL with SYSID('CICB'), a remote system which `cics.systems` describes");
    // LINK there would be a distributed program link.
    fails(&toml, "CICS{LINK PROGRAM('Q') SYSID('CICB')}.", "not supported: LINK with SYSID('CICB'), a remote system which `cics.systems` describes");
}

/// A link which is out of service is SYSIDERR: "The link to the remote system is out of service"
/// (Intercommunication Guide 5.3, SC34-7415-00, "Function shipping exception conditions", p. 253).
/// RESP2 is that of an undefined name for files, 130, "SYSIDERR also occurs when the link to the
/// remote system is closed" (dfhp4_read, dfhp4_delete), and 4 of READQ TS and WRITEQ TS, of which
/// "The link to the remote system is closed" is a case (dfhp4_readqts, dfhp4_writeqts); none for
/// DELETEQ TS, transient data, START and CANCEL (dfhp4_deleteqts, dfhp4_writeqtd, dfhp4_start,
/// dfhp4_cancel); 28 for LINK, "The remote system specified by SYSID is not in service"
/// (dfhp4_link). Bytes 1 and 2 of EIBRCODE are X'0800', "no session available, all sessions are
/// out of service, or released, or being quiesced" under X'08', "sysid is not available" (EIB
/// fields, EIBRCODE, figure 5 of the API reference 5.3, SC34-7402-00, p. 899). START NOCHECK could
/// be queued locally instead, which the description does not tell ("Local queuing of START
/// commands", p. 59 of the Intercommunication Guide).
#[test]
fn links_out_of_service() {
    let toml = format!("{FILE}{SHIPPED}");
    check(&toml,
        "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') LENGTH(L) KEYLENGTH(2) SYSID('CICC') RESP(R) RESP2(R2)}. DISPLAY R R2.
         MOVE EIBRCODE TO C. IF C = X'D00800000000' DISPLAY 'D008'.
         CICS{WRITEQ TS QUEUE('Q') FROM(REC) SYSID('CICC') RESP(R) RESP2(R2)}. DISPLAY R R2.
         MOVE EIBRCODE TO C. IF C = X'D00800000000' DISPLAY 'D008'.
         CICS{DELETEQ TS QUEUE('Q') SYSID('CICC') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{WRITEQ TD QUEUE('TDQ') FROM(REC) SYSID('CICC') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{START TRANSID('T1') SYSID('CICC') RESP(R) RESP2(R2)}. DISPLAY R R2.
         MOVE EIBRCODE TO C. IF C = X'D00800000000' DISPLAY 'D008'.
         CICS{CANCEL REQID('R1') SYSID('CICC') RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{LINK PROGRAM('Q') SYSID('CICC') RESP(R) RESP2(R2)}. DISPLAY R R2.
         MOVE EIBRCODE TO C. IF C = X'000000350000' DISPLAY 'byte 3'.",
        "+00000053+00000130\nD008\n+00000053+00000004\nD008\n+00000053+00000000\n+00000053+00000000\n+00000053+00000000\nD008\n\
         +00000053+00000000\n+00000053+00000028\nbyte 3\n");
    fails(&toml, "CICS{READ FILE('CUST') INTO(REC) RIDFLD('01') LENGTH(L) KEYLENGTH(2) SYSID('CICC')}.", "the task ends with the abend AEYQ: SYSIDERR");
    fails(&toml, "CICS{START TRANSID('T1') SYSID('CICC') NOCHECK}.", "not supported: START NOCHECK to SYSID('CICC'), whose link is out of service");
    let wrong = |toml: &str, expected: &str| {
        let error = Description::parse(&format!("format = 1\n{toml}"), "in.toml", Path::new("")).err().expect("it is wrong").to_string();
        assert!(error.contains(expected), "{error}");
    };
    wrong("[cics]\n[[cics.systems]]\nname = 'CICB'\nout-of-service = 'yes'\n", "out-of-service");
    wrong("[cics]\n[[cics.systems]]\nname = 'CICB'\n[[cics.systems.files]]\nname = 'F'\n", "the file F must have a key");
}

/// The records of an entry-sequenced file are by their addresses, which the description has, as
/// no page tells how CICS counts them: "An entry-sequenced data set is one in which each record is
/// identified by its relative byte address (RBA)", "After a record has been stored in an ESDS, its
/// RBA remains constant", "You cannot delete records or alter their lengths" (dfhp3mk); "All file
/// control commands that refer to an ESDS base, and specify the RIDFLD option, must also specify
/// the RBA option" (dfhp3a8). XRBA is for an extended one, and INVREQ 59 for another (READ
/// dfhp4_read, STARTBR dfhp4_startbr); DELETE is INVREQ 21 (dfhp4_delete). Enterprise Developer
/// 11.0 fully supports RBA and XRBA of READ, READNEXT, READPREV, RESETBR, STARTBR and WRITE
/// (HRRHCAPIAR01, AR02, AR03, AR0G, AS2G, AW0X), and only checks the syntax of RBA of DELETE (HRRHCAPIAD09).
///
/// An address without a record is ILLOGIC, for READ and for a browse, also with GTEQ: "If no record is found matching the RBA specified in the
/// STARTBR command, the ILLOGIC condition is raised" (CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1, p. 80).
#[test]
fn entry_sequenced_files() {
    let toml = "[cics]\n[[cics.files]]\nname = 'LOG'\nentry-sequenced = true\nrecord-length = 5\n\
        records = [{ rba = 0, record = 'one  ' }, { rba = 100, record = 'two  ' }, { rba = 250, record = 'three' }]\n\
        [[cics.files]]\nname = 'BIG'\nentry-sequenced = true\nextended = true\nrecord-length = 5\nrecords = [{ rba = 5000000000, record = 'far  ' }]\n\
        [[cics.files]]\nname = 'CUST'\nkey = { start = 1, length = 2 }\nrecord-length = 5\nrecords = ['01aaa']\n";
    let data = format!("{DATA} 01 RB PIC S9(8) COMP. 01 XB PIC S9(18) COMP.");
    let run = |text: &str| outcome(toml, &program("P", &data, "", text));
    let (out, result, _) = run("MOVE 100 TO RB. CICS{READ FILE('LOG') INTO(REC) RIDFLD(RB) RBA}. DISPLAY REC.
        MOVE 50 TO RB. CICS{STARTBR FILE('LOG') RIDFLD(RB) RBA RESP(R) RESP2(R2)}. DISPLAY R R2.
        MOVE 100 TO RB. CICS{STARTBR FILE('LOG') RIDFLD(RB) RBA}. PERFORM 3 TIMES CICS{READNEXT FILE('LOG') INTO(REC) RIDFLD(RB) RBA RESP(R)} DISPLAY R REC RB END-PERFORM.
        CICS{READPREV FILE('LOG') INTO(REC) RIDFLD(RB) RBA}. DISPLAY REC RB. CICS{ENDBR FILE('LOG')}.
        MOVE 0 TO RB. CICS{READ FILE('LOG') INTO(REC) RIDFLD(RB) RBA UPDATE}. MOVE 'ONE' TO REC. CICS{REWRITE FILE('LOG') FROM(REC)}.
        CICS{READ FILE('LOG') INTO(REC) RIDFLD(RB) RBA}. DISPLAY REC.
        MOVE 5000000000 TO XB. CICS{READ FILE('BIG') INTO(REC) RIDFLD(XB) XRBA}. DISPLAY REC.
        CICS{READ FILE('LOG') INTO(REC) RIDFLD(XB) XRBA RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{DELETE FILE('LOG') RIDFLD(RB) RBA RESP(R) RESP2(R2)}. DISPLAY R R2.
        MOVE 7 TO RB. CICS{READ FILE('LOG') INTO(REC) RIDFLD(RB) RBA RESP(R) RESP2(R2)}. DISPLAY R R2.");
    let expected = "two  \n+00000021+00000110\n+00000000two  +00000100\n+00000000three+00000250\n+00000020three+00000250\nthree+00000250\n\
        EXEC CICS REWRITE FILE('LOG') FROM('ONE  ')\nONE  \nfar  \n+00000016+00000059\n+00000016+00000021\n+00000021+00000110\n";
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    let fails = |text: &str, expected: &str| {
        let error = run(text).1.unwrap_err();
        assert!(error.contains(expected), "{error}");
        error
    };
    fails("CICS{READ FILE('LOG') INTO(REC) RIDFLD(RB)}.", "LOG is entry-sequenced, so RIDFLD needs RBA");
    fails("CICS{READ FILE('CUST') INTO(REC) RIDFLD(RB) RBA}.", "not supported: RBA for CUST, which is key-sequenced");
    fails("CICS{READ FILE('BIG') INTO(REC) RIDFLD(RB) RBA}.", "not supported: RBA for BIG, which is an extended entry-sequenced file");
    // X'FF' put into RIDFLD during a browse is NOTFND, as before, and the browse stays: no page has the condition (CDL-175). SC34-7402-00
    // speaks of READNEXT right after STARTBR (p. 466) and RESETBR (p. 457).
    let (out, result, _) = run("MOVE 0 TO RB. CICS{STARTBR FILE('LOG') RIDFLD(RB) RBA}. CICS{READNEXT FILE('LOG') INTO(REC) RIDFLD(RB) RBA}.
        MOVE -1 TO RB. CICS{READNEXT FILE('LOG') INTO(REC) RIDFLD(RB) RBA RESP(R) RESP2(R2)}. DISPLAY R R2. CICS{ENDBR FILE('LOG') RESP(R)}. DISPLAY R.
        MOVE 100 TO RB. CICS{READ FILE('LOG') INTO(REC) RIDFLD(RB) RBA GTEQ}. DISPLAY REC.");
    assert_eq!((out.as_str(), result), ("+00000013+00000080\n+00000000\ntwo  \n", Ok(0)));
    // A browse which RESETBR left with ILLOGIC ends at the sync point as every other.
    let (out, result, _) = run("MOVE 0 TO RB. CICS{STARTBR FILE('LOG') RIDFLD(RB) RBA}. MOVE 7 TO RB. CICS{RESETBR FILE('LOG') RIDFLD(RB) RBA RESP(R)}. DISPLAY R.
        CICS{SYNCPOINT}. MOVE 0 TO RB. CICS{STARTBR FILE('LOG') RIDFLD(RB) RBA}. CICS{READNEXT FILE('LOG') INTO(REC) RIDFLD(RB) RBA}. DISPLAY REC.");
    assert_eq!((out.as_str(), result), ("+00000021\nEXEC CICS SYNCPOINT\none  \n", Ok(0)));
    fails("CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(RB) RBA}.", "not supported: WRITE to LOG, which is entry-sequenced, beyond `new-rbas` of the description of the input");
    let variable = toml.replacen("record-length = 5\n", "record-length = 5\nvariable = true\n", 1);
    let text = "MOVE 0 TO RB. CICS{READ FILE('LOG') INTO(REC) RIDFLD(RB) RBA UPDATE}. CICS{REWRITE FILE('LOG') FROM('ab') LENGTH(2)}.";
    let error = outcome(&variable, &program("P", &data, "", text)).1.unwrap_err();
    assert!(error.contains("not supported: REWRITE with another length of a record of an entry-sequenced file"), "{error}");
    point(error, "UCI033");
    let wrong = |toml: &str, expected: &str| {
        let error = Description::parse(&format!("format = 1\n{toml}"), "in.toml", Path::new("")).err().expect("it is wrong").to_string();
        assert!(error.contains(expected), "{error}");
    };
    wrong("[cics]\n[[cics.files]]\nname = 'LOG'\nentry-sequenced = true\nrecord-length = 5\nrecords = ['one  ']", "each record of LOG, which is entry-sequenced, needs its rba");
    wrong("[cics]\n[[cics.files]]\nname = 'LOG'\nrelative = true\nrecord-length = 5\nrecords = [{ rba = 0, record = 'one  ' }]", "only an entry-sequenced file has rba");
}

/// WRITE to an entry-sequenced file adds the record at the end, at the address which `new-rbas`
/// of the description gives, as "CICS does not use the identification field specified in RIDFLD
/// when calculating the relative byte address", "the new RBA or XRBA is returned to the
/// application in the record identification field specified in the RIDFLD option", and no page
/// tells how VSAM counts it (dfhp4_write, CICS TS 5.3 SC34-7402-00 and 6.x). XRBA for a file which
/// is not extended is INVREQ 59; RBA for a key-sequenced file is refused, as the page says only
/// what it does in RLS mode (INVREQ 51). SYNCPOINT ROLLBACK of such a record is refused: "CICS
/// cannot remove new records added by the unit of work"; the global user exit XFCLDEL of the site
/// may flag it as deleted, and without one "CICS handles the unit of work as backout-failed"
/// (Recovery and Restart Guide 5.3, SC34-7424-00, "BDAM files and VSAM ESDS files", p.18), neither
/// of which a description tells. Enterprise Developer 11.0 fully supports RBA and XRBA of WRITE
/// (HRRHCAPIAW0X).
#[test]
fn write_to_entry_sequenced_files() {
    let toml = "[cics]\n[[cics.files]]\nname = 'LOG'\nentry-sequenced = true\nrecord-length = 5\n\
        records = [{ rba = 0, record = 'one  ' }, { rba = 100, record = 'two  ' }]\nnew-rbas = [200, 305]\n\
        [[cics.files]]\nname = 'BIG'\nentry-sequenced = true\nextended = true\nrecord-length = 5\nnew-rbas = [6000000000]\n\
        [[cics.files]]\nname = 'CUST'\nkey = { start = 1, length = 2 }\nrecord-length = 5\nrecords = ['01aaa']\n";
    let data = format!("{DATA} 01 RB PIC S9(8) COMP. 01 XB PIC S9(18) COMP.");
    let run = |toml: &str, text: &str| outcome(toml, &program("P", &data, "", text));
    let (out, result, _) = run(toml, "MOVE 7 TO RB. MOVE 'four ' TO REC. CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(RB) RBA}. DISPLAY RB.
        MOVE 'five ' TO REC. CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(RB) RBA}. DISPLAY RB.
        MOVE 200 TO RB. CICS{READ FILE('LOG') INTO(REC) RIDFLD(RB) RBA}. DISPLAY REC.
        MOVE 0 TO RB. CICS{STARTBR FILE('LOG') RIDFLD(RB) RBA}. PERFORM 4 TIMES CICS{READNEXT FILE('LOG') INTO(REC) RIDFLD(RB) RBA} DISPLAY REC RB END-PERFORM.
        CICS{ENDBR FILE('LOG')}. MOVE 0 TO XB. CICS{WRITE FILE('BIG') FROM(REC) RIDFLD(XB) XRBA}. DISPLAY XB.
        CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(XB) XRBA RESP(R) RESP2(R2)}. DISPLAY R R2.");
    let expected = "EXEC CICS WRITE FILE('LOG') FROM('four ') RIDFLD(200) RBA\n+00000200\nEXEC CICS WRITE FILE('LOG') FROM('five ') RIDFLD(305) RBA\n+00000305\n\
        four \none  +00000000\ntwo  +00000100\nfour +00000200\nfive +00000305\n\
        EXEC CICS WRITE FILE('BIG') FROM('five ') RIDFLD(6000000000) XRBA\n+000000006000000000\n+00000016+00000059\n";
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    let fails = |toml: &str, text: &str, expected: &str| {
        let error = run(toml, text).1.unwrap_err();
        assert!(error.contains(expected), "{error}");
        error
    };
    let three = "MOVE 0 TO RB. MOVE 'x' TO REC. CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(RB) RBA}. CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(RB) RBA}. CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(RB) RBA}.";
    fails(toml, three, "not supported: WRITE to LOG, which is entry-sequenced, beyond `new-rbas` of the description of the input, which tells the address of each new record");
    fails(toml, "CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(RB)}.", "LOG is entry-sequenced, so RIDFLD needs RBA");
    fails(toml, "CICS{WRITE FILE('CUST') FROM(REC) RIDFLD(RB) RBA}.", "not supported: RBA for CUST, which is key-sequenced");
    fails(toml, "CICS{WRITE FILE('BIG') FROM(REC) RIDFLD(RB) RBA}.", "not supported: RBA for BIG, which is an extended entry-sequenced file");
    let recoverable = toml.replacen("new-rbas = [200, 305]\n", "new-rbas = [200, 305]\nrecoverable = true\n", 1);
    fails(&recoverable, "MOVE 0 TO RB. MOVE 'x' TO REC. CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(RB) RBA}. CICS{SYNCPOINT ROLLBACK}.",
        "not supported: SYNCPOINT ROLLBACK of WRITE to LOG, which is entry-sequenced, as CICS cannot remove the new record, and what then happens depends on the XFCLDEL exit of the site");
    let (out, result, _) = run(&recoverable, "MOVE 0 TO RB. MOVE 'six' TO REC. CICS{WRITE FILE('LOG') FROM(REC) RIDFLD(RB) RBA}. CICS{SYNCPOINT}. CICS{SYNCPOINT ROLLBACK}. DISPLAY RB.");
    assert_eq!((out.as_str(), result), ("EXEC CICS WRITE FILE('LOG') FROM('six  ') RIDFLD(200) RBA\nEXEC CICS SYNCPOINT\nEXEC CICS SYNCPOINT ROLLBACK\n+00000200\n", Ok(0)));
    let wrong = |toml: &str, expected: &str| {
        let error = Description::parse(&format!("format = 1\n{toml}"), "in.toml", Path::new("")).err().expect("it is wrong").to_string();
        assert!(error.contains(expected), "{error}");
    };
    let log = "[cics]\n[[cics.files]]\nname = 'LOG'\nentry-sequenced = true\nrecord-length = 5\nrecords = [{ rba = 100, record = 'one  ' }]\n";
    wrong(&format!("{log}new-rbas = [100]"), "each of new-rbas of LOG must be beyond the records and the new-rbas before it, as WRITE adds a record at the end");
    wrong(&format!("{log}new-rbas = [200, 150]"), "each of new-rbas of LOG must be beyond");
    wrong(&format!("{log}new-rbas = [5000000000]"), "a new rba of LOG, which is not extended, must be less than 4294967295");
    wrong(&format!("{log}new-rbas = ['x']"), "new-rbas must be a list of numbers from 0 on");
    wrong("[cics]\n[[cics.files]]\nname = 'CUST'\nkey = { start = 1, length = 2 }\nrecord-length = 5\nnew-rbas = [0]", "only an entry-sequenced file has new-rbas: CUST");
}

/// SPOOLOPEN OUTPUT, SPOOLWRITE and SPOOLCLOSE (dfhp4_spoolopenoutput, dfhp4_spoolwrite,
/// dfhp4_spoolclose of the API reference): what SPOOLCLOSE keeps goes to the standard output, and
/// "In all other cases, the default disposition is KEEP"; LENGERR has "the difference between
/// FLENGTH and RECORDLENGTH", NOTOPEN 8 is a report which is not open, INVREQ 16 is no USERID.
/// An open report at SYNCPOINT, RETURN or the end of the task is refused, as SPOOLOPEN OUTPUT
/// says CICS deletes it and SPOOLCLOSE that it keeps it. Enterprise Developer 11.0 supports
/// SPOOLOPEN OUTPUT, SPOOLWRITE and SPOOLCLOSE (HRRHCAPIAS20, AS29, AS1V), and not SPOOLOPEN
/// INPUT or SPOOLREAD (HRRHCAPIAS1Y, AS28).
#[test]
fn spool_reports() {
    let data = format!("{DATA} 01 TK PIC X(8). 01 PTR POINTER.");
    let run = |text: &str| outcome("[cics]", &program("P", &data, "", text));
    let (out, result, _) = run("MOVE 'abcde' TO REC. CICS{SPOOLOPEN OUTPUT TOKEN(TK) USERID('PRT1') NODE('*')}.
        CICS{SPOOLWRITE TOKEN(TK) FROM('first line')}. CICS{SPOOLWRITE TOKEN(TK) FROM(REC) FLENGTH(3)}. CICS{SPOOLCLOSE TOKEN(TK)}.
        CICS{SPOOLOPEN OUTPUT TOKEN(TK) USERID('PRT1') NODE('*') CLASS('B') RECORDLENGTH(4)}.
        CICS{SPOOLWRITE TOKEN(TK) FROM('12345') RESP(R) RESP2(R2)}. DISPLAY R R2. CICS{SPOOLCLOSE TOKEN(TK) DELETE}.
        CICS{SPOOLWRITE TOKEN(TK) FROM('x') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{SPOOLOPEN OUTPUT TOKEN(TK) NODE('*') RESP(R) RESP2(R2)}. DISPLAY R R2.");
    // What TOKEN holds is not said; here it counts.
    let expected = "EXEC CICS SPOOLCLOSE TOKEN('SPOOL001')\n    to NODE('*') USERID('PRT1') CLASS('A')\n    'first line'\n    'abc'\n+00000022+00000001\n\
        EXEC CICS SPOOLCLOSE TOKEN('SPOOL002') DELETE\n+00000019+00000008\n+00000016+00000016\n";
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    let fails = |text: &str, expected: &str| {
        let error = run(text).1.unwrap_err();
        assert!(error.contains(expected), "{error}");
        error
    };
    let open = "CICS{SPOOLOPEN OUTPUT TOKEN(TK) USERID('PRT1') NODE('*')}.";
    fails(&format!("{open} CICS{{SYNCPOINT}}."), "not supported: SYNCPOINT while the spool report 'SPOOL001' is open");
    fails(&format!("{open} CICS{{RETURN}}."), "not supported: RETURN while the spool report 'SPOOL001' is open");
    fails(&format!("{open} GOBACK."), "not supported: the end of the task while the spool report 'SPOOL001' is open");
    point(fails(&format!("{open} {open}"), "not supported: a second report while 'SPOOL001' is open"), "UCI023");
    point(fails("CICS{SPOOLOPEN OUTPUT TOKEN(TK) USERID('PRT1') NODE('*') CLASS('+')}.", "not supported: CLASS('+')"), "UCI022");
    fails("CICS{SPOOLOPEN OUTPUT TOKEN(TK) USERID('PRT1') NODE('*') OUTDESCR(PTR)}.", "not supported: OUTDESCR");
    refused("CICS{SPOOLOPEN INPUT TOKEN(TK) USERID('PRT1')}.", "not supported: EXEC CICS SPOOLOPEN");
    refused("CICS{SPOOLREAD TOKEN(TK) INTO(REC)}.", "not supported: EXEC CICS SPOOLREAD");
}

/// A container of characters has the CCSID of its first PUT, FROMCCSID or "the CCSID of the
/// region", and GET gives it in INTOCCSID or that of the region (PUT CONTAINER
/// dfhp4_putcontainerchannel, GET CONTAINER dfhp4_getcontainerchannel). Which CCSIDs CICS converts
/// between are those of "the z/OS conversion services" (dfhp3_dcprep), which the description does
/// not have, so a conversion is refused. FROMCCSID implies CHAR, and with BIT is INVREQ 34;
/// INTOCCSID of a BIT container is CCSIDERR 3, and CCSID of one is 0. Enterprise Developer 11.0
/// fully supports FROMCCSID, INTOCCSID, CCSID and CONVERTST (HRRHCAPIAP0H, HRRHCAPIAG0F).
#[test]
fn ccsids_of_containers() {
    let toml = "[cics]\nccsid = 37";
    check(toml, "MOVE SPACES TO REC. CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc') FROMCCSID(37)}. CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC) CCSID(R) INTOCCSID(37)}.
        DISPLAY REC R. CICS{PUT CONTAINER('D') CHANNEL('X') FROM('xy') DATATYPE(DFHVALUE(CHAR))}. MOVE SPACES TO REC. CICS{GET CONTAINER('D') CHANNEL('X') INTO(REC) CCSID(R)}.
        DISPLAY REC R. CICS{PUT CONTAINER('B') CHANNEL('X') FROM('z')}. CICS{GET CONTAINER('B') CHANNEL('X') INTO(REC) CCSID(R)}. DISPLAY R.
        CICS{GET CONTAINER('B') CHANNEL('X') INTO(REC) INTOCCSID(37) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{PUT CONTAINER('E') CHANNEL('X') FROM('z') DATATYPE(DFHVALUE(BIT)) FROMCCSID(37) RESP(R) RESP2(R2)}. DISPLAY R R2.",
        "abc  +00000037\nxy   +00000037\n+00000000\n+00000123+00000003\n+00000016+00000034\n");
    fails(toml, "CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc') FROMCCSID(1208)}. CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC)}.",
        "not supported: GET CONTAINER which converts from CCSID 1208 to 37");
    fails(toml, "CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc') FROMCCSID(37)}. CICS{PUT CONTAINER('C') CHANNEL('X') FROM('d') FROMCCSID(1208) APPEND}.",
        "not supported: PUT CONTAINER which converts from CCSID 1208 to 37");
    fails("[cics]", "CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc') FROMCCSID(37)}. CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC)}.",
        "the description of the input needs `ccsid` in `cics`, the CCSID of the region");
}

/// FROMCODEPAGE and INTOCODEPAGE take "an IANA-registered alphanumeric charset name or a Coded
/// Character Set Identifier (CCSID)", and "CICS converts the IANA name into a CCSID" (PUT CONTAINER
/// dfhp4_putcontainerchannel, GET CONTAINER dfhp4_getcontainerchannel). The names are those of
/// "CICS-supported conversions" (dfht8kn, Intercommunication Guide 5.3, SC34-7415-00, chapter 35),
/// in either case, as "no distinction is made between use of upper and lower case letters" (the
/// IANA registry "Character Sets"); one not there is CODEPAGEERR 1, and with BIT it is INVREQ 34.
/// A BIT container with INTOCODEPAGE is CODEPAGEERR 3, with INTOCCSID CCSIDERR 3, and "The data
/// was returned without any code page conversion". INTOCCSID or FROMCCSID without a channel is
/// INVREQ 2.
#[test]
fn code_pages_of_containers() {
    let toml = "[cics]\nccsid = 37";
    check(toml, "
        CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc') FROMCODEPAGE('IBM037')}. MOVE SPACES TO REC.
        CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC) CCSID(R) INTOCODEPAGE('ibm037')}. DISPLAY REC R.
        CICS{PUT CONTAINER('C') CHANNEL('X') FROM('d') FROMCODEPAGE('00037') APPEND}. MOVE SPACES TO REC.
        CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC) INTOCCSID(37)}. DISPLAY REC.
        CICS{PUT CONTAINER('U') CHANNEL('X') FROM('xyz') FROMCODEPAGE('utf-8')}. MOVE SPACES TO REC.
        CICS{GET CONTAINER('U') CHANNEL('X') INTO(REC) CCSID(R) INTOCODEPAGE('1208')}. DISPLAY REC R.
        CICS{PUT CONTAINER('B') CHANNEL('X') FROM('bit') DATATYPE(DFHVALUE(BIT))}. MOVE SPACES TO REC.
        CICS{GET CONTAINER('B') CHANNEL('X') INTO(REC) INTOCODEPAGE('ibm037') RESP(R) RESP2(R2)}. DISPLAY REC R R2.
        MOVE SPACES TO REC. CICS{GET CONTAINER('B') CHANNEL('X') INTO(REC) INTOCCSID(37) RESP(R) RESP2(R2)}. DISPLAY REC R R2.
        CICS{PUT CONTAINER('K') CHANNEL('X') FROM('k') FROMCODEPAGE('koi8-r') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC) INTOCODEPAGE('ebcdic') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{PUT CONTAINER('E') CHANNEL('X') FROM('e') DATATYPE(DFHVALUE(BIT)) FROMCODEPAGE('ibm037') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{GET CONTAINER('C') INTO(REC) INTOCCSID(37) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{PUT CONTAINER('C') FROM('a') FROMCCSID(37) RESP(R) RESP2(R2)}. DISPLAY R R2.",
        "abc  +00000037\nabcd \nxyz  +00001208\nbit  +00000125+00000003\nbit  +00000123+00000003\n+00000125+00000001\n\
         +00000125+00000001\n+00000016+00000034\n+00000016+00000002\n+00000016+00000002\n");
    fails(toml, "CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc') DATATYPE(DFHVALUE(CHAR))}. CICS{PUT CONTAINER('C') CHANNEL('X') FROM('d') FROMCODEPAGE('utf-8') APPEND}.",
        "not supported: PUT CONTAINER which converts from CCSID 1208 to 37");
    fails(toml, "CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc') DATATYPE(DFHVALUE(CHAR))}. CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC) INTOCODEPAGE('iso-8859-1')}.",
        "not supported: GET CONTAINER which converts from CCSID 37 to 819");
    point(fails(toml, "CICS{PUT CONTAINER('B') CHANNEL('X') FROM('abcd') DATATYPE(DFHVALUE(BIT))}. CICS{GET CONTAINER('B') CHANNEL('X') INTO(K) INTOCCSID(37)}.",
        "which condition comes first, this or CCSIDERR 3"), "UCI007");
}

/// Without a channel, when the program has no current channel, INVREQ 1 is for DATATYPE, 2 for
/// FROMCCSID or INTOCCSID, and 4 for the rest, which "the command was issued outside the scope of
/// a currently-active BTS activity" covers: FROMCODEPAGE, INTOCODEPAGE and CONVERTST have no RESP2
/// of their own (PUT CONTAINER, API reference 5.3, SC34-7402-00, pages 428 to 431; GET CONTAINER,
/// pages 284 to 288). A CCSID "outside the range of valid CCSID values" is CCSIDERR 1, and such a
/// code page CODEPAGEERR 1; the range is 1 to 65535, which CICS "accepts ... as a code page name"
/// (HOSTCODEPAGE of DOCUMENT CREATE, page 174; WEB OPEN, page 780).
#[test]
fn containers_without_a_channel_and_ccsids_out_of_range() {
    let toml = "[cics]\nccsid = 37";
    check(toml, "
        CICS{PUT CONTAINER('C') FROM('a') FROMCODEPAGE('ibm037') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{PUT CONTAINER('C') FROM('a') DATATYPE(DFHVALUE(CHAR)) FROMCODEPAGE('ibm037') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{GET CONTAINER('C') INTO(REC) INTOCODEPAGE('ibm037') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{GET CONTAINER('C') INTO(REC) CONVERTST(DFHVALUE(NOCONVERT)) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{PUT CONTAINER('C') CHANNEL('X') FROM('a') FROMCCSID(99999) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{PUT CONTAINER('C') CHANNEL('X') FROM('a') FROMCCSID(0) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{PUT CONTAINER('C') CHANNEL('X') FROM('a') FROMCODEPAGE('99999') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{PUT CONTAINER('C') CHANNEL('X') FROM('a') FROMCODEPAGE('0') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc') FROMCCSID(65535)}.
        CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC) INTOCCSID(65536) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC) INTOCODEPAGE('65536') RESP(R) RESP2(R2)}. DISPLAY R R2.",
        "+00000016+00000004\n+00000016+00000001\n+00000016+00000004\n+00000016+00000004\n+00000123+00000001\n+00000123+00000001\n\
         +00000125+00000001\n+00000125+00000001\n+00000123+00000001\n+00000125+00000001\n");
    point(fails(toml, "CICS{PUT CONTAINER('C') FROM('a') DATATYPE(DFHVALUE(CHAR)) FROMCCSID(37)}.", "whether that is INVREQ 1 or 2"), "UCI005");
}

/// CONVERTST(NOCONVERT): "The container data is retrieved without being converted", and CCSID
/// "Returns ... the CCSID ... of the data returned by the CONVERTST(NOCONVERT) option"; another
/// value is INVREQ 5, "The CONVERTST cvda value is invalid" (GET CONTAINER,
/// dfhp4_getcontainerchannel). It needs no CCSID of the region.
#[test]
fn containers_not_converted() {
    check("[cics]", "CICS{PUT CONTAINER('U') CHANNEL('X') FROM('xyz') FROMCCSID(1208)}. MOVE SPACES TO REC.
        CICS{GET CONTAINER('U') CHANNEL('X') INTO(REC) CCSID(R) CONVERTST(DFHVALUE(NOCONVERT))}. DISPLAY REC R.
        MOVE 1 TO R2. CICS{GET CONTAINER('U') CHANNEL('X') INTO(REC) CONVERTST(R2) RESP(R) RESP2(R2)}. DISPLAY R R2.",
        "xyz  +00001208\n+00000016+00000005\n");
    let toml = "[cics]\nccsid = 37";
    point(fails(toml, "CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc')}. CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC) INTOCCSID(37) CONVERTST(DFHVALUE(NOCONVERT))}.",
        "the API reference does not say what CONVERTST(NOCONVERT) does with a CCSID to convert into"), "UCI006");
}

/// CICS converts between the CCSIDs of UTF-16 1200, 1201 and 1202 itself, "without calling the
/// z/OS conversion services" ("Handling CCSID 1200", Application Programming Guide 5.3,
/// dfhp3_dcprep, page 296). 1201 is "Unicode UTF-16 big-endian" and 1202 "Unicode UTF-16
/// little-endian" (CICS TS 5.3 Internet Guide SC34-7416-00, Appendix A, Table 27, page 396; 5.6
/// dfhtldy), and 1200 is big-endian too, with the same bytes as 1201 (IBM's CCSID documents). So
/// 1200 data without a byte order mark and 1201 keep the bytes, and to or from 1202 each 16-bit
/// unit is swapped.
///
/// Data which starts with a byte order mark is refused. For 1200, "CICS respects the byte order
/// marker for inbound conversions" (dfhp3_dcprep) gives the byte order of the rest but not
/// whether the mark is given on; the Unicode Standard 15.0 (chapter 3) drops it in the UTF-16
/// encoding scheme (D98) and keeps it as U+FEFF in UTF-16BE (D96), and IBM's CCSID 1200 document
/// puts 1200 in encoding scheme 7200, "Big Endian order", not 720F, "determined by byte order
/// mark". For 1201 and 1202 no page says anything. An odd number of bytes is on no page either.
#[test]
fn containers_of_utf16() {
    let toml = "[cics]\nccsid = 37";
    let get = |name: &str, ccsid: u32| format!("MOVE SPACES TO A. CICS{{GET CONTAINER('{name}') CHANNEL('X') INTO(A) INTOCCSID({ccsid})}}. DISPLAY A.");
    let text = [
        "CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abcd') FROMCCSID(1200)}.".to_string(),
        get("C", 1201), get("C", 1202),
        "CICS{PUT CONTAINER('D') CHANNEL('X') FROM('abcd') FROMCCSID(1202)}.".into(),
        get("D", 1200), get("D", 1201),
        // PUT ... APPEND converts into the CCSID of the container.
        "CICS{PUT CONTAINER('E') CHANNEL('X') FROM('ab') FROMCODEPAGE('utf-16')}. CICS{PUT CONTAINER('E') CHANNEL('X') FROM('cd') FROMCCSID(1202) APPEND}.".into(),
        get("E", 1201),
    ]
    .concat();
    check(toml, &text, "abcd\nbadc\nbadc\nbadc\nabdc\n");
    point(fails(toml, "CICS{PUT CONTAINER('C') CHANNEL('X') FROM('abc') FROMCCSID(1200)}. CICS{GET CONTAINER('C') CHANNEL('X') INTO(REC) INTOCCSID(1202)}.",
        "not supported: GET CONTAINER which converts from CCSID 1200 to 1202, as the pages of CICS do not say what it does with UTF-16 data of an odd number of bytes"), "UCI003");
    let marked = |mark: &str, from: u32, into: u32| format!("MOVE {mark} TO A(1:2). MOVE 'ab' TO A(3:2). CICS{{PUT CONTAINER('C') CHANNEL('X') FROM(A) FROMCCSID({from})}}. CICS{{GET CONTAINER('C') CHANNEL('X') INTO(A) INTOCCSID({into})}}.");
    for (mark, into) in [("X'FEFF'", 1201), ("X'FFFE'", 1201), ("X'FEFF'", 1202), ("X'FFFE'", 1202)] {
        point(fails(toml, &marked(mark, 1200, into),
            &format!("not supported: GET CONTAINER which converts from CCSID 1200 to {into}, as the pages of CICS do not say whether it gives on a byte order mark at the start of data of CCSID 1200, and IBM's CCSID 1200 (encoding scheme 7200) and the Unicode Standard (D96, D98) do not settle it")), "UCI004");
    }
    for (mark, from) in [("X'FEFF'", 1201), ("X'FFFE'", 1202), ("X'FFFE'", 1201)] {
        point(fails(toml, &marked(mark, from, 1200),
            &format!("not supported: GET CONTAINER which converts from CCSID {from} to 1200, as the pages of CICS say nothing of a byte order mark in data of CCSID 1201 or 1202")), "UCI004");
    }
}

/// Documents, symbols and templates: DOCUMENT CREATE, INSERT, SET, RETRIEVE and DELETE of the API
/// reference (dfhp4_documentcreate, dfhp4_documentinsert, dfhp4_documentset,
/// dfhp4_documentretrieve, dfhp4_documentdelete), and "Embedded template commands", "Using
/// symbols in document templates", "Symbols in HTML comments" and "Rules for specifying symbols
/// and symbol lists" of the Application Programming Guide of CICS TS 5.3 (SC34-7403, chapters 40
/// to 42). Enterprise Developer 11.0 fully supports the five (HRRHCAPIAD1C, AD1D, AD1E, AD1F, AD1G).
#[test]
fn documents() {
    let toml = "[cics]\n[cics.templates]\n\
        GREET = \"<!--#set var=WHO value='world'-->Hello, &WHO;! <!-- &WHO; --> <!--#echo var=WHO--> &NONE; <!--#echo var=NONE--><!--#include template=TAIL-->\"\n\
        TAIL = ' (&WHO;)'\nLOOP = '<!--#include template=LOOP-->'\nODD = '<!--#exec cmd=x-->'\n";
    let data = format!("{DATA} 01 DT PIC X(16). 01 D2 PIC X(16). 01 BUF PIC X(80).");
    let show = "CICS{DOCUMENT RETRIEVE DOCTOKEN(DT) INTO(BUF) LENGTH(R) DATAONLY}. DISPLAY BUF(1:R).";
    let run = |text: &str| outcome(toml, &program("P", &data, "", text));
    let (out, result, _) = run(&format!(
        "CICS{{DOCUMENT CREATE DOCTOKEN(DT) TEMPLATE('GREET')}}. {show}
        CICS{{DOCUMENT CREATE DOCTOKEN(DT)}}. CICS{{DOCUMENT SET DOCTOKEN(DT) SYMBOL('WHO') VALUE('you+all%21') LENGTH(10)}}.
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) TEMPLATE('GREET')}}. {show}
        CICS{{DOCUMENT CREATE DOCTOKEN(DT) DELIMITER('!') SYMBOLLIST('COMPANY=BLOGGS & SON!ORDER=NUTS+BOLTS') LISTLENGTH(37) UNESCAPED}}.
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) SYMBOL('ORDER')}}. CICS{{DOCUMENT INSERT DOCTOKEN(DT) SYMBOL('COMPANY')}}. {show}
        CICS{{DOCUMENT CREATE DOCTOKEN(DT) TEXT('ab') LENGTH(2)}}. CICS{{DOCUMENT INSERT DOCTOKEN(DT) BOOKMARK('M1')}}.
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) TEXT('yz') LENGTH(2)}}. CICS{{DOCUMENT INSERT DOCTOKEN(DT) TEXT('1') LENGTH(1) AT('M1')}}.
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) TEXT('0') LENGTH(1) AT('TOP')}}. {show}
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) BOOKMARK('M2')}}. CICS{{DOCUMENT INSERT DOCTOKEN(DT) TEXT('-') LENGTH(1) AT('M1') TO('M2')}}. {show}
        CICS{{DOCUMENT CREATE DOCTOKEN(D2) FROMDOC(DT)}}. CICS{{DOCUMENT INSERT DOCTOKEN(D2) TEXT('!') LENGTH(1) AT('M1')}}.
        MOVE D2 TO DT. {show}
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) BOOKMARK('M1') RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) TEXT('x') LENGTH(1) AT('M2') TO('M1') RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) TEXT('x') LENGTH(1) AT('NO') RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) BOOKMARK('A B') RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT RETRIEVE DOCTOKEN(DT) INTO(BUF) LENGTH(R) MAXLENGTH(3) DATAONLY RESP(R2)}}. DISPLAY R2 R BUF(1:3).
        CICS{{DOCUMENT SET DOCTOKEN(DT) SYMBOL('A B') VALUE('x') LENGTH(1) RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT SET DOCTOKEN(DT) SYMBOLLIST('A=1') LENGTH(3) DELIMITER(' ') RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT CREATE DOCTOKEN(D2) SYMBOLLIST('A=1') LISTLENGTH(3) DELIMITER(' ') RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT CREATE DOCTOKEN(D2) TEMPLATE('LOOP') RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT CREATE DOCTOKEN(D2) TEMPLATE('NONE') RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT DELETE DOCTOKEN(DT)}}. CICS{{DOCUMENT INSERT DOCTOKEN(DT) TEXT('x') LENGTH(1) RESP(R) RESP2(R2)}}. DISPLAY R R2."
    ));
    let expected = "Hello, world! <!-- &WHO; --> world &NONE; <!--#echo var=NONE--> (world)\n\
        Hello, you all!! <!-- &WHO; --> you all! &NONE; <!--#echo var=NONE--> (you all!)\nNUTS+BOLTSBLOGGS & SON\n0ab1yz\n0ab-\n0ab!-\n\
        +00000014+00000000\n+00000016+00000000\n+00000013+00000005\n+00000016+00000002\n+00000022+000000050ab\n+00000116+00000000\n\
        +00000016+00000008\n+00000013+00000008\n+00000117+00000000\n+00000013+00000003\n+00000013+00000001\n";
    assert_eq!((out.as_str(), result), (expected, Ok(0)));
    let fails = |text: &str, expected: &str| {
        let error = run(text).1.unwrap_err();
        assert!(error.contains(expected), "{error}");
        error
    };
    fails("CICS{DOCUMENT CREATE DOCTOKEN(DT) TEXT('ab') LENGTH(2)}. CICS{DOCUMENT RETRIEVE DOCTOKEN(DT) INTO(BUF) LENGTH(R)}.",
        "not supported: DOCUMENT RETRIEVE without DATAONLY, as no page shows the tags");
    fails("CICS{DOCUMENT CREATE DOCTOKEN(DT) TEXT('ab') LENGTH(2) DOCSIZE(R)}.", "not supported: DOCSIZE");
    fails("CICS{DOCUMENT CREATE DOCTOKEN(DT) TEXT('ab') LENGTH(2) HOSTCODEPAGE('037')}.", "not supported: HOSTCODEPAGE");
    point(fails("CICS{DOCUMENT CREATE DOCTOKEN(DT) SYMBOLLIST('A=1&B C=2') LISTLENGTH(9)}.", "not supported: the symbol \"B C\" which is not valid in a symbol list"), "UCI019");
    point(fails("CICS{DOCUMENT CREATE DOCTOKEN(DT) TEMPLATE('ODD')}.", "not supported: the template command <!--#exec cmd=x-->"), "UCI017");
    point(fails("CICS{DOCUMENT CREATE DOCTOKEN(DT)}. CICS{DOCUMENT INSERT DOCTOKEN(DT) SYMBOL('NONE')}.", "not supported: SYMBOL('NONE') which has no value"), "UCI013");
    point(fails("CICS{DOCUMENT CREATE DOCTOKEN(DT)}. CICS{DOCUMENT INSERT DOCTOKEN(DT) BOOKMARK('TOP')}.", "not supported: BOOKMARK('TOP')"), "UCI014");
    point(fails("CICS{DOCUMENT CREATE DOCTOKEN(DT) SYMBOLLIST('A=1&B') LISTLENGTH(5)}.", "which has no equals sign"), "UCI018");
    point(fails("CICS{DOCUMENT CREATE DOCTOKEN(DT) TEXT('ab') LENGTH(2)}. CICS{DOCUMENT INSERT DOCTOKEN(DT) BOOKMARK('M1')}.
        CICS{DOCUMENT INSERT DOCTOKEN(DT) TEXT('cd') LENGTH(2)}. CICS{DOCUMENT INSERT DOCTOKEN(DT) BOOKMARK('M2')}.
        CICS{DOCUMENT INSERT DOCTOKEN(DT) TEXT('x') LENGTH(1) AT('TOP') TO('M2')}.", "not supported: an overlay of bookmarks"), "UCI016");
    // A bookmark which the document has already, inserted with what FROMDOC copies (dfhp4_documentinsert says DUPREC only for BOOKMARK).
    point(fails("CICS{DOCUMENT CREATE DOCTOKEN(DT)}. CICS{DOCUMENT INSERT DOCTOKEN(DT) BOOKMARK('M1')}. CICS{DOCUMENT CREATE DOCTOKEN(D2) FROMDOC(DT)}.
        CICS{DOCUMENT INSERT DOCTOKEN(DT) FROMDOC(D2)}.", "not supported: inserting the bookmark M1 which the document has already"), "UCI015");
}

/// CICS web support, for CICS as an HTTP server, with the request in `cics.web`: WEB EXTRACT, READ,
/// STARTBROWSE, READNEXT and ENDBROWSE of FORMFIELD, HTTPHEADER and QUERYPARM, RECEIVE, SEND,
/// WRITE HTTPHEADER, RETRIEVE and PARSE URL of the Application Programming Reference of CICS TS 5.3
/// (SC34-7402-00), and "IANA media types and character sets" of CICS TS 5.4 for the text media
/// types. Enterprise Developer 11.0 fully supports all of their options (HRRHCAPIAW0A to AW0W, and HRRHCAPISE0I of EXTRACT WEB).
#[test]
fn web_support() {
    let data = format!("{DATA} 01 V PIC X(20). 01 NM PIC X(20). 01 BUF PIC X(60). 01 MT PIC X(56). 01 CS PIC X(40). 01 SN PIC X(16).
        01 DT PIC X(16). 01 D2 PIC X(16). 01 P POINTER. 01 HL PIC S9(8) COMP. 01 ML PIC S9(8) COMP. 01 PL PIC S9(8) COMP.
        01 QL PIC S9(8) COMP. 01 VL PIC S9(8) COMP. 01 NL PIC S9(8) COMP. 01 PN PIC S9(8) COMP. 01 RT PIC S9(8) COMP.");
    let run = |toml: &str, text: &str| {
        let (out, result, _) = outcome(toml, &program("P", &data, "01 LV PIC X(20).", text));
        (out, result)
    };
    let next = |what: &str, value: &str, n: usize| {
        format!("PERFORM {n} TIMES MOVE 20 TO NL MOVE 40 TO VL CICS{{WEB READNEXT {what}(NM) NAMELENGTH(NL) VALUE({value}) VALUELENGTH(VL) RESP(R)}}
            IF R = 20 DISPLAY R ELSE DISPLAY R ' ' NM(1:NL) '=' {value}(1:VL) END-IF END-PERFORM.")
    };
    let post = r#"[cics]
[cics.web]
method = "POST"
path = "/app/order"
query = "id=7&Name=J+Smith%21"
version = "HTTP/1.1"
scheme = "https"
host = "shop.example.com"
headers = [{ name = "Content-Type", value = "application/x-www-form-urlencoded; charset=ISO-8859-1" }, { name = "Accept", value = "text/html" }]
body = "qty=2&item=nuts+%26+bolts"
"#;
    let text = format!(
        "MOVE 20 TO HL. CICS{{WEB EXTRACT SCHEME(R) HOST(V) HOSTLENGTH(HL) HOSTTYPE(R2) PORTNUMBER(PN) REQUESTTYPE(RT)}}. DISPLAY R R2 PN RT ' ' V(1:HL).
        MOVE 4 TO ML. MOVE 20 TO PL. MOVE 8 TO VL. MOVE 60 TO QL.
        CICS{{EXTRACT WEB HTTPMETHOD(A) METHODLENGTH(ML) PATH(T) PATHLENGTH(PL) HTTPVERSION(B) VERSIONLEN(VL) QUERYSTRING(BUF) QUERYSTRLEN(QL)}}.
        DISPLAY A ' ' T(1:PL) ' ' B(1:VL) ' ' BUF(1:QL).
        MOVE 4 TO HL. MOVE 0 TO PL. CICS{{WEB EXTRACT HOST(V) HOSTLENGTH(HL) PATH(T) PATHLENGTH(PL) RESP(R) RESP2(R2)}}. DISPLAY R R2 HL ' ' V(1:HL).
        MOVE 20 TO VL. CICS{{WEB READ FORMFIELD('ITEM') NAMELENGTH(4) VALUE(V) VALUELENGTH(VL)}}. DISPLAY V(1:VL).
        MOVE 4 TO VL. CICS{{WEB READ FORMFIELD('item') NAMELENGTH(4) VALUE(V) VALUELENGTH(VL) RESP(R) RESP2(R2)}}. DISPLAY R R2 VL ' ' V(1:4).
        CICS{{WEB READ FORMFIELD('none') NAMELENGTH(4) VALUE(V) VALUELENGTH(VL) RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{WEB READ FORMFIELD('qty') NAMELENGTH(3) SET(P) VALUELENGTH(VL)}}. SET ADDRESS OF LV TO P. DISPLAY LV(1:VL).
        CICS{{WEB STARTBROWSE FORMFIELD('ITEM') NAMELENGTH(4)}}. {}
        CICS{{WEB STARTBROWSE FORMFIELD RESP(R) RESP2(R2)}}. DISPLAY R R2. CICS{{WEB ENDBROWSE FORMFIELD}}.
        CICS{{WEB ENDBROWSE FORMFIELD RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{WEB STARTBROWSE FORMFIELD}}. {} CICS{{WEB ENDBROWSE FORMFIELD}}.
        MOVE 20 TO VL. CICS{{WEB READ QUERYPARM('name') NAMELENGTH(4) VALUE(V) VALUELENGTH(VL)}}. DISPLAY V(1:VL).
        CICS{{WEB STARTBROWSE QUERYPARM}}. {} CICS{{WEB ENDBROWSE QUERYPARM}}.
        MOVE 60 TO VL. CICS{{WEB READ HTTPHEADER('accept') NAMELENGTH(6) VALUE(BUF) VALUELENGTH(VL)}}. DISPLAY BUF(1:VL).
        MOVE 4 TO VL. CICS{{WEB READ HTTPHEADER('Accept') NAMELENGTH(6) VALUE(BUF) VALUELENGTH(VL) RESP(R) RESP2(R2)}}. DISPLAY R R2 VL ' ' BUF(1:VL).
        CICS{{WEB STARTBROWSE HTTPHEADER}}. {} CICS{{WEB ENDBROWSE HTTPHEADER}}.
        CICS{{WEB RECEIVE INTO(BUF) LENGTH(L) MAXLENGTH(10) NOTRUNCATE TYPE(R2) MEDIATYPE(MT) BODYCHARSET(CS) RESP(R)}}.
        DISPLAY R R2 ' ' BUF(1:L) '|' MT(1:33) '|' CS(1:10) '|'.
        CICS{{WEB RECEIVE SET(P) LENGTH(L)}}. SET ADDRESS OF LV TO P. DISPLAY L ' ' LV(1:L).
        CICS{{WEB RECEIVE INTO(BUF) LENGTH(L) MAXLENGTH(0) RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{WEB RECEIVE TOCONTAINER('C') RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{WEB WRITE HTTPHEADER('X-Order') NAMELENGTH(7) VALUE('42') VALUELENGTH(2)}}.
        CICS{{WEB WRITE HTTPHEADER('X-Bad') NAMELENGTH(0) VALUE('42') VALUELENGTH(2) RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{WEB RETRIEVE DOCTOKEN(DT) RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{WEB SEND FROM('<p>ok</p>') FROMLENGTH(9) MEDIATYPE('text/html') STATUSCODE(201) STATUSTEXT('Created') STATUSLEN(7) CLOSE}}.
        CICS{{WEB RETRIEVE DOCTOKEN(DT) RESP(R) RESP2(R2)}}. DISPLAY R R2. CICS{{RETURN}}.",
        next("FORMFIELD", "V", 1), next("FORMFIELD", "V", 3), next("QUERYPARM", "V", 3), next("HTTPHEADER", "BUF", 3)
    );
    let expected = "+00001029+00000302+00000443+00001033 shop.example.com\nPOST /app/order HTTP/1.1 id=7&Name=J+Smith%21\n\
        +00000022+00000029+00000004 shop\nnuts & bolts\n+00000022+00000005+00000012 nuts\n+00000013+00000001\n2\n\
        +00000000 item=nuts & bolts\n+00000021+00000005\n+00000016+00000004\n+00000000 qty=2\n+00000000 item=nuts & bolts\n+00000020\n\
        J Smith!\n+00000000 id=7\n+00000000 Name=J Smith!\n+00000020\ntext/html\n+00000022+00000002+00000004 text\n\
        +00000022 Content-Type=application/x-www-form-urlencoded; chars\n+00000000 Accept=text/html\n+00000020\n\
        +00000022+00001033 qty=2&item|application/x-www-form-urlencoded|ISO-8859-1|\n+0015 =nuts+%26+bolts\n+00000022+00000016\n\
        +00000016+00000149\n+00000022+00000035\n+00000016+00000002\n+00000013+00000001\n\
        WEB response 201 'Created'\n    'X-Order: 42'\n    'Content-Type: text/html'\n    'Connection: close'\n    '<p>ok</p>'\n";
    assert_eq!(run(post, &text), (expected.to_string(), Ok(0)));

    // HTTP/1.0, no headers, and a query string which is not all pairs.
    let get = "[cics]\n[cics.web]\nmethod = 'GET'\npath = '/'\nquery = 'a=1&b'\nversion = 'HTTP/1.0'\nscheme = 'http'\nhost = '10.0.0.1'\nport = 8080\n";
    let sends = [
        "CHUNKYES FROM('a') FROMLENGTH(1)", "FROM('x') FROMLENGTH(0)", "FROM('x') FROMLENGTH(N)", "FROM('x')", "FROM('x') CHUNKNO",
        "FROMLENGTH(1)", "", "FROM('x') FROMLENGTH(1) STATUSCODE(204)", "FROM('x') FROMLENGTH(1) MEDIATYPE('text html')",
        "FROM('x') FROMLENGTH(1) ACTION(9)", "FROM('x') FROMLENGTH(1) CLOSESTATUS(9)", "FROM('x') FROMLENGTH(1) CHUNKING(9)",
        "FROM('x') FROMLENGTH(1) NOSRVCONVERT CHARACTERSET('utf-8')", "FROM('x') FROMLENGTH(1) SERVERCONV(5)",
        "DOCTOKEN('nonenonenonenone')", "CONTAINER('NONE')", "CONTAINER('NONE') CHANNEL('NOCH')", "CONTAINER('NONE') CHANNEL('CH')",
    ];
    let sends: String = sends.iter().map(|s| format!("CICS{{WEB SEND {s} RESP(R) RESP2(R2)}}. DISPLAY R R2.\n")).collect();
    let text = format!(
        "CICS{{WEB EXTRACT SCHEME(R) HOSTTYPE(R2) PORTNUMBER(PN)}}. DISPLAY R R2 PN.
        MOVE 20 TO VL. CICS{{WEB READ QUERYPARM('a') NAMELENGTH(1) VALUE(V) VALUELENGTH(VL) RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{WEB READ FORMFIELD('a') NAMELENGTH(1) VALUE(V) VALUELENGTH(VL) RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{WEB STARTBROWSE HTTPHEADER RESP(R) RESP2(R2)}}. DISPLAY R R2.
        CICS{{DOCUMENT CREATE DOCTOKEN(DT) TEXT('doc') LENGTH(3)}}. CICS{{WEB SEND DOCTOKEN(DT)}}.
        CICS{{DOCUMENT INSERT DOCTOKEN(DT) TEXT('+more') LENGTH(5)}}. CICS{{WEB RETRIEVE DOCTOKEN(D2)}}.
        CICS{{DOCUMENT RETRIEVE DOCTOKEN(D2) INTO(BUF) LENGTH(R) DATAONLY}}. DISPLAY BUF(1:R). IF D2 = DT DISPLAY 'same' END-IF.
        MOVE -1 TO N. CICS{{PUT CONTAINER('BODY') CHANNEL('CH') FROM('from a container')}}.
        {sends}CICS{{WEB SEND CONTAINER('BODY') CHANNEL('CH') IMMEDIATE}}.
        CICS{{WEB RETRIEVE DOCTOKEN(D2) RESP(R) RESP2(R2)}}. DISPLAY R R2. CICS{{RETURN}}."
    );
    let expected = "+00001096+00000300+00008080\n+00000016+00000017\n+00000016+00000017\n+00000016+00000043\ndoc\nsame\n\
        +00000016+00000086\n+00000016+00000131\n+00000022+00000050\n+00000016+00000124\n+00000016+00000126\n+00000016+00000122\n\
        +00000016+00000123\n+00000016+00000072\n+00000016+00000032\n+00000016+00000011\n+00000016+00000013\n+00000016+00000120\n\
        +00000016+00000080\n+00000016+00000046\n+00000013+00000001\n+00000016+00000145\n+00000122+00000002\n+00000110+00000002\n\
        WEB response 200\n    'from a container'\n+00000013+00000001\n";
    assert_eq!(run(get, &text), (expected.to_string(), Ok(0)));

    // A chunked response.
    let plain = "[cics]\n[cics.web]\nmethod = 'GET'\npath = '/'\nversion = 'HTTP/1.1'\nscheme = 'http'\nhost = 'h'\n";
    let text = "CICS{WEB SEND CHUNKYES FROM('ab') FROMLENGTH(2) STATUSTEXT('OK') STATUSLEN(2)}.
        CICS{WEB SEND CHUNKYES FROM('cd') FROMLENGTH(2) MEDIATYPE('text/plain') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{WEB SEND CHUNKYES FROMLENGTH(2) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{WEB SEND CHUNKYES FROM('cd') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{WEB SEND CHUNKEND FROM('x') RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{WEB SEND CHUNKYES FROM('cd') FROMLENGTH(2)}. CICS{WEB SEND CHUNKEND}. CICS{RETURN}.";
    let expected = "WEB response 200 'OK'\nWEB response chunk\n    'ab'\n+00000016+00000093\n+00000016+00000127\n+00000016+00000128\n\
        +00000016+00000129\nWEB response chunk\n    'cd'\nWEB response end of chunks\n";
    assert_eq!(run(plain, text), (expected.to_string(), Ok(0)));

    // A message of the USER protocol.
    let user = "[cics]\n[cics.web]\nuser = true\nbody = 'PING'\n";
    let text = "CICS{WEB RECEIVE INTO(BUF) LENGTH(L) MAXLENGTH(10) TYPE(R2)}. DISPLAY R2 ' ' BUF(1:L).
        CICS{WEB EXTRACT REQUESTTYPE(RT)}. DISPLAY RT.
        MOVE 20 TO PL. CICS{WEB EXTRACT PATH(T) PATHLENGTH(PL) RESP(R) RESP2(R2)}. DISPLAY R R2.
        MOVE 20 TO VL. CICS{WEB READ HTTPHEADER('A') NAMELENGTH(1) VALUE(V) VALUELENGTH(VL) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{WEB SEND CHUNKYES FROM('x') FROMLENGTH(1) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{WEB SEND FROM('PONG') FROMLENGTH(4)}. CICS{RETURN}.";
    let expected = "+00001034 PING\n+00001034\n+00000016+00000003\n+00000016+00000003\n+00000016+00000085\nWEB message\n    'PONG'\n";
    assert_eq!(run(user, text), (expected.to_string(), Ok(0)));

    // The body in a container: BIT for a media type which is not text, CHAR of ISO-8859-1 without one.
    let json = "[cics]\nccsid = 819\n[cics.web]\nmethod = 'POST'\npath = '/'\nversion = 'HTTP/1.1'\nscheme = 'http'\nhost = 'h'\n\
        headers = [{ name = 'Content-Type', value = 'application/json' }]\nbody = '{\"a\":1}'\n";
    let text = "CICS{WEB RECEIVE TOCONTAINER('BODY') TOCHANNEL('WEB') BODYCHARSET(CS) MEDIATYPE(MT)}. MOVE 60 TO R.
        CICS{GET CONTAINER('BODY') CHANNEL('WEB') INTO(BUF) FLENGTH(R) CCSID(R2)}. DISPLAY R R2 ' ' BUF(1:R) '|' CS(1:1) '|' MT(1:16) '|'.
        CICS{WEB RECEIVE TOCONTAINER('BODY') RESP(R) RESP2(R2)}. DISPLAY R R2. CICS{RETURN}.";
    assert_eq!(run(json, text), ("+00000007+00000000 {\"a\":1}| |application/json|\n+00000016+00000149\n".to_string(), Ok(0)));
    let bare = "[cics]\nccsid = 819\n[cics.web]\nmethod = 'POST'\npath = '/'\nversion = 'HTTP/1.1'\nscheme = 'http'\nhost = 'h'\nbody = 'text'\n";
    let text = "CICS{WEB RECEIVE TOCONTAINER('BODY') TOCHANNEL('WEB') BODYCHARSET(CS)}. MOVE 60 TO R.
        CICS{GET CONTAINER('BODY') CHANNEL('WEB') INTO(BUF) FLENGTH(R) CCSID(R2)}. DISPLAY R R2 ' ' BUF(1:R) '|' CS(1:10) '|'. CICS{RETURN}.";
    assert_eq!(run(bare, text), ("+00000004+00000819 text|ISO-8859-1|\n".to_string(), Ok(0)));

    // A form of a type which is not known: LENGERR for READ, INVREQ for STARTBROWSE.
    let other = "[cics]\n[cics.web]\nmethod = 'POST'\npath = '/'\nversion = 'HTTP/1.1'\nscheme = 'http'\nhost = 'h'\n\
        headers = [{ name = 'Content-Type', value = 'text/plain' }, { name = 'Accept', value = 'a' }, { name = 'accept', value = 'b' }]\nbody = 'a=1'\n";
    let text = "MOVE 20 TO VL. CICS{WEB READ FORMFIELD('a') NAMELENGTH(1) VALUE(V) VALUELENGTH(VL) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{WEB STARTBROWSE FORMFIELD RESP(R) RESP2(R2)}. DISPLAY R R2. CICS{RETURN}.";
    assert_eq!(run(other, text), ("+00000022+00000153\n+00000016+00000153\n".to_string(), Ok(0)));

    // WEB PARSE URL needs no request; the other commands do.
    let text = "MOVE 20 TO HL PL QL.
        CICS{WEB PARSE URL('https://[::a:b]:8443/x/y?q=%41') URLLENGTH(30) SCHEMENAME(SN) HOST(V) HOSTLENGTH(HL) HOSTTYPE(R) PORTNUMBER(PN)
            PATH(T) PATHLENGTH(PL) QUERYSTRING(BUF) QUERYSTRLEN(QL)}. DISPLAY SN '|' V(1:HL) '|' R PN '|' T(1:PL) '|' BUF(1:QL).
        MOVE 3 TO HL. MOVE 20 TO PL. CICS{WEB PARSE URL('http://1.2.3.4/') URLLENGTH(15) HOST(V) HOSTLENGTH(HL) HOSTTYPE(R2) PORTNUMBER(PN)
            PATH(T) PATHLENGTH(PL) RESP(R)}. DISPLAY R R2 PN HL ' ' V(1:HL) ' ' T(1:PL).
        CICS{WEB PARSE URL('example.com/') URLLENGTH(12) RESP(R) RESP2(R2)}. DISPLAY R R2.
        CICS{WEB PARSE URL('http://h/%4G') URLLENGTH(12) RESP(R) RESP2(R2)}. DISPLAY R R2.
        MOVE 20 TO HL. CICS{WEB PARSE URL('http://www.example.com:81/') URLLENGTH(26) HOST(V) HOSTLENGTH(HL) HOSTTYPE(R2) PORTNUMBER(PN)}.
        DISPLAY R2 PN ' ' V(1:HL).
        CICS{WEB EXTRACT REQUESTTYPE(RT) RESP(R) RESP2(R2)}. DISPLAY R R2.";
    let expected = "HTTPS           |::a:b|+00000301+00008443|/x/y|q=%41\n+00000022+00000300+00000080+00000003 1.2 /\n\
        +00000016+00000028\n+00000016+00000065\n+00000302+00000081 www.example.com\n+00000016+00000001\n";
    assert_eq!(run("[cics]", text), (expected.to_string(), Ok(0)));

    let fails = |toml: &str, text: &str, expected: &str| {
        let error = run(toml, text).1.unwrap_err();
        assert!(error.contains(expected), "{error}\n{text}");
        error
    };
    fails(post, "MOVE 20 TO VL. CICS{WEB READ HTTPHEADER('A') NAMELENGTH(1) VALUE(V) VALUELENGTH(VL) SESSTOKEN(DT)}.",
        "not supported: SESSTOKEN, which is of CICS as an HTTP client");
    fails(post, "CICS{WEB SEND FROM('x') FROMLENGTH(1) DOCSTATUS(1)}.", "not supported: DOCSTATUS, as the values of DOCDELETE and NODOCDELETE");
    fails(post, "CICS{WEB SEND FROM('x') FROMLENGTH(1) SRVCONVERT}.", "not supported: SRVCONVERT, as the conversions of code pages");
    fails(post, "MOVE 20 TO VL. CICS{WEB READ FORMFIELD('a') NAMELENGTH(1) VALUE(V) VALUELENGTH(VL) HOSTCODEPAGE('037')}.", "not supported: HOSTCODEPAGE");
    fails(post, "CICS{WEB RECEIVE INTO(BUF) LENGTH(L)}.", "not supported: INTO without MAXLENGTH");
    fails(post, "CICS{WEB SEND FROM('x') FROMLENGTH(1) IMMEDIATE}. CICS{WEB SEND FROM('y') FROMLENGTH(1)}.",
        "not supported: a second response after one with IMMEDIATE");
    point(fails(post, "CICS{WEB SEND FROM('x') FROMLENGTH(1)}. CICS{WEB WRITE HTTPHEADER('A') VALUE('b')}.", "after WEB SEND ACTION(EVENTUAL)"), "UCI050");
    point(fails(plain, "CICS{WEB SEND CHUNKYES FROM('x') FROMLENGTH(1)}. CICS{WEB WRITE HTTPHEADER('A') VALUE('b')}.", "which would be a trailing header"), "UCI049");
    fails(plain, "CICS{WEB SEND CHUNKYES FROM('x') FROMLENGTH(1)}. CICS{RETURN}.", "the task ends with the abend AWBP");
    point(fails(plain, "CICS{WEB SEND CHUNKEND}.", "not supported: CHUNKEND without a chunk before it"), "UCI047");
    point(fails(plain, "CICS{WEB SEND CHUNKYES FROM('x') FROMLENGTH(1)}. CICS{WEB SEND FROM('y') FROMLENGTH(1)}.", "not supported: WEB SEND without CHUNKING during a chunked response"), "UCI046");
    point(fails(user, "CICS{WEB SEND FROM('x') FROMLENGTH(1) STATUSTEXT('OK') STATUSLEN(2)}.", "not supported: STATUSTEXT of a message of the USER protocol"), "UCI045");
    point(fails("[cics]", "CICS{WEB PARSE URL('http://h/\u{e9}') URLLENGTH(11)}.", "which are not ASCII, as a URL has only ASCII characters"), "UCI041");
    fails(plain, "CICS{DOCUMENT CREATE DOCTOKEN(DT) TEXT('d') LENGTH(1)}. CICS{WEB SEND CHUNKYES DOCTOKEN(DT)}.", "not supported: a chunked response from a document");
    point(fails(plain, "CICS{WEB RECEIVE SET(P) LENGTH(L) MEDIATYPE(MT)}.", "not supported: MEDIATYPE of a request without a Content-Type header"), "UCI044");
    point(fails(other, "MOVE 20 TO VL. CICS{WEB READ HTTPHEADER('ACCEPT') NAMELENGTH(6) VALUE(V) VALUELENGTH(VL)}.", "which the request has 2 times"), "UCI039");
    fails(other, "MOVE 20 TO VL. CICS{WEB READ HTTPHEADER('ACCEPT') NAMELENGTH(0) VALUE(V) VALUELENGTH(VL)}.", "NAMELENGTH which is not more than zero");
    fails(post, "MOVE 0 TO ML. CICS{WEB EXTRACT HTTPMETHOD(A) METHODLENGTH(ML)}.", "METHODLENGTH which is not more than zero");
    point(fails(user, "MOVE 20 TO HL. CICS{WEB EXTRACT HOST(V) HOSTLENGTH(HL)}.", "not supported: HOST of a message of the USER protocol"), "UCI040");
    point(fails(&post.replace("application/x-www-form-urlencoded; charset=ISO-8859-1", "multipart/form-data; boundary=x"),
        "MOVE 20 TO VL. CICS{WEB READ FORMFIELD('a') NAMELENGTH(1) VALUE(V) VALUELENGTH(VL)}.", "not supported: forms of multipart/form-data"), "UCI037");
    fails(&post.replace("\"POST\"", "\"PUT\""), "CICS{WEB STARTBROWSE FORMFIELD}.", "the form fields of a request with the method PUT");
    fails(&post.replace("application/x-www-form-urlencoded; charset=ISO-8859-1", "text/xml; charset=utf-8"),
        "CICS{WEB RECEIVE TOCONTAINER('BODY') TOCHANNEL('WEB')}.", "not supported: the charset utf-8 of a CHAR container");
    point(fails("[cics]", "CICS{WEB PARSE URL('http://h/x#y') URLLENGTH(12)}.", "not supported: a URL with a fragment"), "UCI042");
    point(fails("[cics]", "CICS{WEB PARSE URL('http://h') URLLENGTH(8)}.", "not supported: a URL without a path"), "UCI043");
    fails("[cics]", "CICS{WEB PARSE URL('ftp://h/') URLLENGTH(8)}.", "not supported: a URL of the scheme FTP without a port");
    refused("CICS{WEB OPEN HOST('h') HOSTLENGTH(1)}.", "not supported: EXEC CICS WEB OPEN, which is of CICS as an HTTP client");
    refused("CICS{WEB CONVERSE FROM('x') FROMLENGTH(1)}.", "not supported: EXEC CICS WEB CONVERSE, which is of CICS as an HTTP client");
}

/// LINK passes the channel itself, and those which a link level made are gone after it.
#[test]
fn channels_and_containers() {
    let data = "01 A PIC X(4) VALUE 'abcd'. 01 R PIC S9(8) COMP. 01 R2 PIC S9(8) COMP. 01 R3 PIC S9(8) COMP.
        01 REC PIC X(5) VALUE SPACES. 01 K PIC X(2). 01 V PIC X(4). 01 T PIC X(16).";
    let main = program("P", data, "01 W PIC X(4).",
        "CICS{ASSIGN CHANNEL(T)}. DISPLAY '[' T ']'.
         CICS{GET CONTAINER('A1') INTO(V) RESP(R) RESP2(R2)}. DISPLAY R R2.
         CICS{PUT CONTAINER('ONE') CHANNEL('X') FROM(A)}. CICS{PUT CONTAINER('TWO') CHANNEL('X') FROM('hello')}.
         CICS{LINK PROGRAM('Q') CHANNEL('X')}.
         CICS{GET CONTAINER('THREE') CHANNEL('X') INTO(REC) FLENGTH(R)}. DISPLAY REC R.
         CICS{GET CONTAINER('TWO') CHANNEL('X') NODATA FLENGTH(R) RESP(R2)}. DISPLAY R2.
         CICS{GET CONTAINER('MINE') CHANNEL('Y') NODATA FLENGTH(R) RESP(R2) RESP2(R3)}. DISPLAY R2 R3.
         MOVE 2 TO R. CICS{GET CONTAINER('ONE') CHANNEL('X') INTO(K) FLENGTH(R) RESP(R2) RESP2(R3)}. DISPLAY K R R2 R3.
         MOVE 2 TO R. CICS{GET CONTAINER('ONE') CHANNEL('X') INTO(K) FLENGTH(R) BYTEOFFSET(2)}. DISPLAY K R.
         CICS{GET CONTAINER('ONE') CHANNEL('X') SET(ADDRESS OF W) FLENGTH(R)}. DISPLAY W R.
         CICS{MOVE CONTAINER('ONE') AS('UNO') CHANNEL('X') TOCHANNEL('Z')}. CICS{GET CONTAINER('UNO') CHANNEL('Z') INTO(V)}. DISPLAY V.
         CICS{PUT CONTAINER('C1') CHANNEL('Z') FROM('x') DATATYPE(DFHVALUE(CHAR))}.
         CICS{PUT CONTAINER('C1') CHANNEL('Z') FROM('y') DATATYPE(DFHVALUE(BIT)) RESP(R2) RESP2(R3)}. DISPLAY R2 R3.
         CICS{PUT CONTAINER('C1') CHANNEL('Z') FROM('z') APPEND}.
         CICS{PUT CONTAINER('D') CHANNEL('S') FROM('d')}. CICS{START TRANSID('CU09') CHANNEL('S')}.
         CICS{RETURN TRANSID('CU02') CHANNEL('Z')}.");
    let sub = program("Q", "01 N16 PIC X(16). 01 V PIC X(4).", "",
        "CICS{ASSIGN CHANNEL(N16)}. DISPLAY N16 '|'. CICS{GET CONTAINER('ONE') INTO(V)}. DISPLAY V.
         CICS{PUT CONTAINER('THREE') FROM('new')}. CICS{DELETE CONTAINER('TWO')}. CICS{PUT CONTAINER('MINE') CHANNEL('Y') FROM('y')}.
         CICS{RETURN}.");
    let both = format!("{main}END PROGRAM P.\n{sub}END PROGRAM Q.\n");
    check_all("[cics]", &both, "[                ]\n+00000016+00000004\nX               |\nabcd\nnew  +00000003\n+00000110\n+00000122+00000002\n\
        ab+00000004+00000022+00000011\ncd+00000002\nabcd+00000004\nabcd\n+00000016+00000033\n\
        EXEC CICS START TRANSID('CU09') CHANNEL('S')\n    D = 'd'\n\
        EXEC CICS RETURN TRANSID('CU02') CHANNEL('Z')\n    C1 = 'xz'\n    UNO = 'abcd'\n");
}

#[test]
fn the_length_of_the_commarea_and_the_end_of_the_run() {
    let linkage = "01 DFHCOMMAREA. 05 CHARS PIC X OCCURS 1 TO 32767 DEPENDING ON EIBCALEN.";
    let text = "IF EIBCALEN > 0 DISPLAY DFHCOMMAREA '|' CHARS(EIBCALEN). CICS{RETURN TRANSID(EIBTRNID) COMMAREA(DFHCOMMAREA)}.";
    let toml = "[cics]\ntransaction = 'CU01'\ncommarea = { value = 'abc' }";
    check_all(toml, &program("P", "", linkage, text), "abc|c\nEXEC CICS RETURN TRANSID('CU01') COMMAREA('abc')\n");
    let two = |end: &str| format!("{}END PROGRAM P.\n{}END PROGRAM Q.\n", source("CICS{LINK PROGRAM('Q')}. DISPLAY 'back'."), program("Q", "", "", &format!("DISPLAY EIBCALEN. {end}. CICS{{RETURN}}.")));
    check_all("[cics]", &two("STOP RUN"), "+0000\n");
    check_all("[cics]", &two("CONTINUE"), "+0000\nback\n");
}

/// The numbers of `values` of a COMMAREA keep their digits (T0653), which an f64 does not (123456789.12345679).
#[test]
fn numbers_of_the_commarea_keep_their_digits_t0653() {
    let linkage = "01 DFHCOMMAREA. 05 N PIC S9(9)V9(9) SIGN LEADING SEPARATE.";
    let toml = "[cics]\ncommarea = { values = { N = 123456789.123456789 } }";
    check_all(toml, &program("P", "", linkage, "DISPLAY DFHCOMMAREA. CICS{RETURN}."), "+123456789123456789\n");
}

#[test]
fn programs_which_are_not_there() {
    let toml = "[cics]\n[[calls]]\nprogram = 'SUBR'\n[calls.sets]\nA = 'set'\n[[calls]]\nprogram = 'GONE'\nmissing = true";
    check(toml, "CICS{LINK PROGRAM('SUBR') COMMAREA(A)}. DISPLAY A. CICS{LINK PROGRAM('GONE') RESP(R) RESP2(R2)}. DISPLAY R R2.", "set \n+00000027+00000001\n");
    fails("[cics]", "CICS{LINK PROGRAM('SUBR')}.", "there is no program \"SUBR\", and nothing about it in the description of the input");
}

#[test]
fn the_terminal() {
    let map = "01 M1I. 02 FILLER PIC X(12). 02 NAMEL PIC S9(4) COMP. 02 NAMEF PIC X. 02 FILLER REDEFINES NAMEF. 03 NAMEA PIC X. 02 NAMEI PIC X(5).
        02 TOWNL PIC S9(4) COMP. 02 TOWNF PIC X. 02 FILLER REDEFINES TOWNF. 03 TOWNA PIC X. 02 TOWNI PIC X(5).
        01 M1O REDEFINES M1I. 02 FILLER PIC X(12). 02 FILLER PIC X(3). 02 NAMEO PIC X(5). 02 FILLER PIC X(3). 02 TOWNO PIC X(5).";
    let with_map = |procedure: &str| program("P", &format!("{DATA} {map}"), "01 DFHCOMMAREA PIC X.", procedure);
    let toml = "[cics]\n[[cics.input]]\naid = 'ENTER'\nvalues = { NAMEI = 'Bob' }\n[[cics.input]]\naid = 'CLEAR'\n";
    let text = "IF EIBAID = '''' DISPLAY 'enter'. MOVE LOW-VALUES TO M1O. MOVE 'who' TO NAMEO. MOVE 'A' TO TOWNA. MOVE -1 TO NAMEL.
        CICS{SEND MAP('M1') MAPSET('S') CURSOR ERASE}. CICS{RECEIVE MAP('M1') MAPSET('S')}. DISPLAY NAMEI NAMEL TOWNL.
        CICS{RECEIVE MAP('M1') MAPSET('S') RESP(R)}. DISPLAY R EIBAID.";
    let d = check_all(toml, &with_map(text), "enter\nEXEC CICS SEND MAP('M1') MAPSET('S') CURSOR ERASE\n    NAMEL = -0001\n    NAMEO = 'who  '\n    TOWNF = 'A'\nBob  +0003+0000\n+00000036_\n");
    assert_eq!(d.unused(), Vec::<String>::new());
    let aid = "CICS{HANDLE AID CLEAR(L1) ANYKEY(L2)}. CICS{RECEIVE INTO(REC) LENGTH(L)}. DISPLAY REC L. CICS{RECEIVE INTO(REC)}. DISPLAY 'no'. GOBACK. L1. DISPLAY 'clear'. GOBACK. L2. DISPLAY 'any'.";
    let input = |aid: &str| format!("[cics]\n[[cics.input]]\naid = 'ENTER'\ntext = 'CU1 7'\n[[cics.input]]\naid = '{aid}'");
    let aid = format!("MOVE 5 TO L. {aid}");
    check(&input("CLEAR"), &aid, "CU1 7+0005\nclear\n");
    check(&input("PF3"), &aid, "CU1 7+0005\nany\n");
    check("[cics]", "CICS{SEND TEXT FROM('it''s') ERASE FREEKB}. CICS{SEND CONTROL FREEKB}.", "EXEC CICS SEND TEXT FROM('it''s') ERASE FREEKB\nEXEC CICS SEND CONTROL FREEKB\n");
    fails("[cics]", "CICS{RECEIVE INTO(REC)}.", "there is no `cics.input`");
}

/// [MF] The list of the fields of a map has a number as DISPLAY shows it: COMP-3 and SIGN LEADING with the sign in front, COMP-X without one
/// (HRLHLHPDF80D, gwe1742953112886, HRLHLHCLANU943). MDN-032.
#[test]
fn numbers_in_the_list_of_send_map_hrlhlhpdf80d() {
    let map = "01 M1I. 02 A PIC S9(3) COMP-3. 02 B PIC S9(3) SIGN LEADING. 02 C PIC X COMP-X. 01 M1O REDEFINES M1I. 02 D PIC S9(3) COMP-3. 02 E PIC S9(3) SIGN LEADING. 02 F PIC X COMP-X.";
    let source = program("P", map, "01 DFHCOMMAREA PIC X.", "MOVE -5 TO D E. MOVE 13 TO F. CICS{SEND MAP('M1') MAPSET('S')}. CICS{RETURN}.");
    let (out, result, _) = outcome_of("[cics]", &lowered_as(&source, cobaltite_semantics::Dialect::MicroFocus).unwrap_or_else(|e| panic!("{e:?}")));
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(out, "EXEC CICS SEND MAP('M1') MAPSET('S')\n    D = -005\n    E = -005\n    F = 013\n");
}

#[test]
fn other_tasks() {
    let toml = "[cics]\n[[cics.retrieve]]\ndata = 'hello'\nrtermid = 'T9'";
    let read = "CICS{RETRIEVE INTO(REC) RESP(R)}. DISPLAY R REC. ";
    check(toml, &format!("{read}{read}"), "+00000000hello\n+00000029hello\n");
    check(toml, "CICS{RETRIEVE INTO(REC) RTRANSID(A) RESP(R)}. DISPLAY R.", "+00000056\n");
    check("[cics]", "MOVE 'x' TO REC. CICS{START TRANSID('CU09') FROM(REC) LENGTH(1) INTERVAL(130) TERMID('T1')}. CICS{START TRANSID('CU09') AFTER MINUTES(70) SECONDS(1) RESP(R) RESP2(R2)}. DISPLAY R R2.",
        "EXEC CICS START TRANSID('CU09') FROM('x') INTERVAL(130) TERMID('T1')\n+00000016+00000005\n");
    check("[cics.assign]\nAPPLID = 'PROD'", "CICS{ASSIGN APPLID(B)}. DISPLAY B.", "PROD    \n");
    fails("[cics]", "CICS{ASSIGN USERID(B)}.", "the description of the input needs USERID in `cics.assign`");
    check("[cics]", "CICS{ENQ RESOURCE(A)}. CICS{DEQ RESOURCE(A)}. CICS{ENQ RESOURCE(A) LENGTH(256) RESP(R)}. DISPLAY R.", "+00000022\n");
}

/// Those of `cics.transactions` come after the task which started them: the one which
/// is due first, and of those at the same time the one started first.
#[test]
fn started_tasks() {
    let main = program("P", DATA, "",
        "MOVE 'x' TO REC. CICS{START TRANSID('CU09') FROM(REC) LENGTH(1) INTERVAL(130) TERMID('T1')}.
         CICS{START TRANSID('CU10') AFTER SECONDS(5)}. CICS{START TRANSID('CU10') INTERVAL(0) PROTECT}. CICS{SYNCPOINT ROLLBACK}.
         CICS{PUT CONTAINER('D') CHANNEL('S') FROM('d')}. CICS{START TRANSID('CU11') CHANNEL('S')}.
         CICS{PUT CONTAINER('D') CHANNEL('S') FROM('changed')}. CICS{START TRANSID('NONE')}. DISPLAY 'first'. CICS{RETURN}.");
    let q = program("Q", DATA, "",
        "MOVE SPACES TO REC. MOVE 5 TO L. CICS{RETRIEVE INTO(REC) LENGTH(L)}. CICS{ASSIGN STARTCODE(K)}. DISPLAY REC L K EIBTRMID EIBTIME.
         MOVE SPACES TO REC. CICS{RECEIVE INTO(REC)}. DISPLAY REC. CICS{RETURN}.");
    let r = program("RR", DATA, "",
        "CICS{RETRIEVE INTO(REC) RESP(R)}. CICS{ASSIGN STARTCODE(K)}. DISPLAY R K EIBTRNID EIBTIME. CICS{SEND TEXT FROM('no') RESP(R)}.");
    let s = program("S", "01 V PIC X(4) VALUE SPACES. 01 T PIC X(16).", "",
        "CICS{GET CONTAINER('D') INTO(V)}. CICS{ASSIGN CHANNEL(T)}. DISPLAY V '|' T '|' EIBTRNID. CICS{RETURN}.");
    let all = format!("{main}END PROGRAM P.\n{q}END PROGRAM Q.\n{r}END PROGRAM RR.\n{s}END PROGRAM S.\n");
    let toml = "now = 2024-12-31T08:30:05+01:00\n[cics]\n[[cics.input]]\naid = 'ENTER'\ntext = 'hi'\n\
        [cics.transactions]\nCU09 = 'Q'\ncu10 = 'rr'\nCU11 = 'S'";
    let (out, result, d) = outcome(toml, &all);
    assert_eq!(out, "EXEC CICS START TRANSID('CU09') FROM('x') INTERVAL(130) TERMID('T1')\nEXEC CICS START TRANSID('CU10') AFTER SECONDS(5)\n\
        EXEC CICS START TRANSID('CU10') INTERVAL(0) PROTECT\nEXEC CICS SYNCPOINT ROLLBACK\nEXEC CICS START TRANSID('CU11') CHANNEL('S')\n    D = 'd'\n\
        EXEC CICS START TRANSID('NONE')\nfirst\nd   |S               |CU11\n+00000029S CU10+0083010\n");
    let error = result.unwrap_err();
    assert!(error.contains("in a task which START started without TERMID"), "{error}");
    assert!(matches!(&d.unused()[..], [one] if one.starts_with("the input in line")), "{:?}", d.unused());
    let r = program("RR", DATA, "", "CICS{RETRIEVE INTO(REC) RESP(R)}. CICS{ASSIGN STARTCODE(K)}. DISPLAY R K EIBTRNID EIBTIME. CICS{RETURN}.");
    let all = format!("{main}END PROGRAM P.\n{q}END PROGRAM Q.\n{r}END PROGRAM RR.\n{s}END PROGRAM S.\n");
    let d = check_all(toml, &all, "EXEC CICS START TRANSID('CU09') FROM('x') INTERVAL(130) TERMID('T1')\nEXEC CICS START TRANSID('CU10') AFTER SECONDS(5)\n\
        EXEC CICS START TRANSID('CU10') INTERVAL(0) PROTECT\nEXEC CICS SYNCPOINT ROLLBACK\nEXEC CICS START TRANSID('CU11') CHANNEL('S')\n    D = 'd'\n\
        EXEC CICS START TRANSID('NONE')\nfirst\nd   |S               |CU11\n+00000029S CU10+0083010\nx    +0001SDT1  +0083135\nhi   \n");
    assert_eq!(d.unused(), Vec::<String>::new());
    // Without `now` a time of day is not known.
    let late = program("P", DATA, "", "CICS{START TRANSID('CU09') TIME(090000)}.");
    let error = outcome("[cics]\n[cics.transactions]\nCU09 = 'Q'", &format!("{late}END PROGRAM P.\n{q}END PROGRAM Q.\n")).1.unwrap_err();
    assert!(error.contains("needs `now` for the time of"), "{error}");
}

/// Points which no manual settles in a task which START started and in the EIB (docs/unspecified-behaviour.md):
/// RETRIEVE (dfhp4_retrieve, UCI035) and ASSIGN STARTCODE (dfhp4_assign, UCI036) in a task which START started with a
/// channel, a field of the EIB which the description does not give in such a task (dfhp4_eib, UCI020), and a field
/// of the EIB for conversations and sessions anywhere (dfhp4_eib, UCI021). No level accepts them.
#[test]
fn points_of_started_tasks_and_the_eib_dfhp4_retrieve_dfhp4_assign_dfhp4_eib() {
    let main = program("P", DATA, "", "CICS{PUT CONTAINER('D') CHANNEL('S') FROM('d')}. CICS{START TRANSID('CU11') CHANNEL('S')}. CICS{RETURN}.");
    let started = |procedure: &str| {
        let s = program("S", DATA, "", procedure);
        outcome("[cics]\n[cics.transactions]\nCU11 = 'S'", &format!("{main}END PROGRAM P.\n{s}END PROGRAM S.\n")).1.unwrap_err()
    };
    let error = started("CICS{RETRIEVE INTO(REC)}. CICS{RETURN}.");
    assert!(error.contains("in a task which START started with a channel, as the API reference does not say what it gets"), "{error}");
    point(error, "UCI035");
    let error = started("CICS{ASSIGN STARTCODE(K)}. CICS{RETURN}.");
    assert!(error.contains("as the API reference does not say what STARTCODE has then"), "{error}");
    point(error, "UCI036");
    let error = started("DISPLAY EIBSYNC. CICS{RETURN}.");
    assert!(error.contains("not supported: S uses EIBSYNC, which is not known in a task which START started"), "{error}");
    point(error, "UCI020");
    point(fails("[cics]", "DISPLAY EIBSYNC. CICS{RETURN}.", "not supported: EIBSYNC, as it is not known what it has here"), "UCI021");
}

/// CANCEL of a START by its REQID, "as if the START was never issued", and NOTFND when "the
/// REQID does not match an unexpired interval control command" ("CANCEL" of the API reference).
/// Enterprise Developer 11.0 fully supports REQID, SYSID and TRANSID of CANCEL (HRRHCAPIAC01).
#[test]
fn cancel() {
    let main = program("P", DATA, "",
        "CICS{START TRANSID('CU12') REQID('R1')}. CICS{START TRANSID('CU12') REQID('R2') INTERVAL(10)}.
         CICS{START TRANSID('NONE') REQID('R3')}. CICS{CANCEL REQID('R1')}. CICS{CANCEL REQID('R3') TRANSID('NONE')}.
         CICS{CANCEL REQID('R1') RESP(R)}. DISPLAY R. CICS{RETURN}.");
    let t = program("T", DATA, "", "DISPLAY 'started ' EIBTIME. CICS{RETURN}.");
    let toml = "now = 2024-12-31T08:30:05+01:00\n[cics]\n[cics.transactions]\nCU12 = 'T'";
    check_all(toml, &format!("{main}END PROGRAM P.\n{t}END PROGRAM T.\n"),
        "EXEC CICS START TRANSID('CU12') REQID('R1')\nEXEC CICS START TRANSID('CU12') REQID('R2') INTERVAL(10)\nEXEC CICS START TRANSID('NONE') REQID('R3')\n\
         EXEC CICS CANCEL REQID('R3') TRANSID('NONE')\n+00000013\nstarted +0083015\n");
    let fails = |procedure: &str, expected: &str| {
        let error = outcome(toml, &format!("{}END PROGRAM P.\n{t}END PROGRAM T.\n", program("P", DATA, "", procedure))).1.unwrap_err();
        assert!(error.contains(expected), "{error}");
        error
    };
    fails("CICS{START TRANSID('CU12') REQID('R1') PROTECT}. CICS{CANCEL REQID('R1')}.", "as its START has PROTECT and is not committed yet");
    fails("CICS{START TRANSID('CU12') REQID('R1')}. CICS{START TRANSID('NONE') REQID('R1')}. CICS{CANCEL REQID('R1')}.", "as more than one START has this REQID");
    refused("CICS{CANCEL}.", "not supported: EXEC CICS CANCEL without REQID");
    fails("CICS{CANCEL REQID('R1') SYSID('B')}.", "the description of the input needs the name of the local system");
}

/// TIME and UNTIL of DELAY, and TIME and AT of START, as "Expiration times" of the
/// programming guide of CICS (dfhp3mq) has them: a time within the six hours before now,
/// even before midnight, is due at once, and one before that is the next day. DELAY then
/// raises EXPIRED, which is ignored without RESP ("DELAY" of the API reference). Enterprise
/// Developer 11.0 fully supports TIME and UNTIL of DELAY (HRRHCAPIAD08).
#[test]
fn delay_and_start_by_the_time_of_day() {
    let now = "now = 2024-12-31T08:30:05+01:00\n[cics]\n";
    let delay = "CICS{DELAY UNTIL HOURS(8) RESP(R)}. CICS{ASKTIME}. DISPLAY R EIBTIME.
        CICS{DELAY TIME(090000)}. CICS{ASKTIME}. DISPLAY EIBTIME.
        CICS{DELAY UNTIL MINUTES(120) RESP(R)}. CICS{ASKTIME}. DISPLAY R EIBTIME EIBDATE.
        CICS{DELAY TIME(230000) RESP(R)}. DISPLAY R. CICS{DELAY TIME(010000)}. CICS{ASKTIME}. DISPLAY EIBTIME.";
    check(now, delay, "+00000031+0083005\n+0090000\n+00000000+0020000+0125001\n+00000031\n+0020000\n");
    // Not said: just six hours before now.
    let error = outcome(now, &program("P", DATA, "", "CICS{DELAY TIME(023005)}.")).1.unwrap_err();
    assert!(error.contains("as the time is just six hours before now"), "{error}");
    let start = program("P", DATA, "", "CICS{START TRANSID('CU12') TIME(020000)}. CICS{START TRANSID('CU12') AT HOURS(8)}. DISPLAY 'first'. CICS{RETURN}.");
    let t = program("T", DATA, "", "DISPLAY EIBTIME EIBDATE. CICS{RETURN}.");
    let toml = format!("{now}[cics.transactions]\nCU12 = 'T'");
    check_all(&toml, &format!("{start}END PROGRAM P.\n{t}END PROGRAM T.\n"),
        "EXEC CICS START TRANSID('CU12') TIME(20000)\nEXEC CICS START TRANSID('CU12') AT HOURS(8)\nfirst\n+0083005+0124366\n+0020000+0125001\n");
    let late = program("P", DATA, "", "CICS{START TRANSID('CU12') AT HOURS(2) MINUTES(30) SECONDS(5)}.");
    let error = outcome(&toml, &format!("{late}END PROGRAM P.\n{t}END PROGRAM T.\n")).1.unwrap_err();
    assert!(error.contains("as the time is just six hours before now"), "{error}");
}

#[test]
fn time() {
    let data = format!("{DATA} 01 ABS PIC S9(15) COMP-3. 01 D10 PIC X(10). 01 D8 PIC X(8). 01 F PIC S9(8) COMP.");
    let now = "now = 2024-12-31T08:30:05.25+01:00\n";
    let text = "CICS{ASKTIME ABSTIME(ABS)}. CICS{FORMATTIME ABSTIME(ABS) YYYYMMDD(D10) DATESEP TIME(D8) TIMESEP DAYOFWEEK(F) MILLISECONDS(R)}. DISPLAY D10 D8 F R.
        CICS{FORMATTIME ABSTIME(ABS) MMDDYYYY(D10) YYDDD(C) DATESEP('-')}. DISPLAY D10 C. CICS{FORMATTIME ABSTIME(ABS) DDMMYY(D8)}. DISPLAY D8 '|'.
        CICS{DELAY INTERVAL(10)}. CICS{ASKTIME}. DISPLAY EIBTIME.";
    check_all(&format!("{now}[cics]"), &program("P", &data, "", text), "2024/12/3108:30:05+00000002+00000250\n12-31-202424-366\n311224  |\n+0083015\n");
    let date = "CICS{ASKTIME ABSTIME(ABS)}. CICS{FORMATTIME ABSTIME(ABS) DATE(D8) DATESEP}. DISPLAY D8.";
    check_all(&format!("{now}[cics]\ndate-format = 'DDMMYY'"), &program("P", &data, "", date), "31/12/24\n");
    let error = outcome(&format!("{now}[cics]"), &program("P", &data, "", date)).1.unwrap_err();
    assert!(error.contains("needs `cics.date-format`"), "{error}");
    // The example of the documentation gives 05-31-13 and 08:05:40 for this, which
    // is neither DDMMYY nor so many milliseconds after the start of 1900.
    let example = "MOVE 003578979940458 TO ABS. CICS{FORMATTIME ABSTIME(ABS) DATESEP('-') DDMMYY(D8) TIME(D10) TIMESEP(':')}. DISPLAY D8 D10(1:8).";
    check_all("[cics]", &program("P", &data, "", example), "31-05-1309:05:40\n");
}

/// [MF] A parameter can be in the WORKING-STORAGE SECTION (HRLHLHDPF602), but CICS gives a program its own two.
#[test]
fn a_parameter_in_working_storage_for_cics_hrlhlhdpf602() {
    let header = |header: &str, procedure: &str| program("P", "01 W PIC X(4).", "01 A PIC X(4).", procedure).replace("PROCEDURE DIVISION.", header);
    let errors = |header_line: &str, procedure: &str| lowered_as(&header(header_line, procedure), cobaltite_semantics::Dialect::MicroFocus).map(|_| ()).err().unwrap_or_default();
    let told = errors("PROCEDURE DIVISION USING W.", "CICS{RETURN}.");
    let expected = "not supported: the parameter W, which is not in the LINKAGE SECTION, in a program for CICS, which gives it DFHEIBLK and DFHCOMMAREA";
    assert!(told.iter().any(|e| e == expected), "{told:?}");
    assert_eq!(errors("PROCEDURE DIVISION USING W.", "GOBACK."), [] as [&str; 0]);
}

#[test]
fn refusals() {
    refused("CICS{GETMAIN SET(R) LENGTH(5)}.", "R has to be a pointer to data, or ADDRESS OF a record");
    refused("CICS{GETMAIN SET(ADDRESS OF A) FLENGTH(5)}.", "the address of A cannot be set");
    refused("CICS{FREEMAIN}.", "EXEC CICS FREEMAIN needs DATA or DATAPOINTER");
    refused("CICS{ADDRESS ACEE(R)}.", "not supported: the option ACEE of EXEC CICS ADDRESS");
    refused("CICS{INQUIRE FILE('CUST')}.", "not supported: EXEC CICS INQUIRE");
    refused("CICS{LINK PROGRAM('Q') COMMAREA(A) CHANNEL('C')}.", "not supported: EXEC CICS LINK with both COMMAREA and CHANNEL, as the API reference does not say what the program gets then (UCI051 unspecified.cics.commarea-and-channel, unknown: ");
    refused("CICS{START TRANSID('T1') CHANNEL('C') INTERVAL(10)}.", "EXEC CICS START with CHANNEL cannot have INTERVAL");
    refused("CICS{GET CONTAINER('A') FLENGTH(R)}.", "EXEC CICS GET CONTAINER needs INTO, SET or NODATA");
    refused("CICS{GET CONTAINER('A') NODATA FLENGTH(4)}.", "FLENGTH of EXEC CICS GET CONTAINER needs an item");
    refused("CICS{FORMATTIME ABSTIME(R) DAYCOUNT(R)}.", "not supported: the option DAYCOUNT of EXEC CICS FORMATTIME");
    refused("CICS{READ INTO(REC) RIDFLD(K)}.", "EXEC CICS READ needs FILE");
    refused("CICS{READ FILE('CUST') INTO(REC) RIDFLD(K) EQUAL GTEQ}.", "EXEC CICS READ cannot have both EQUAL and GTEQ");
    refused("CICS{SEND MAP('M9')}.", "there is no record M9O for the map");
    refused("CICS{HANDLE CONDITION NOTHING(L1)}. L1.", "not supported: the option NOTHING of EXEC CICS HANDLE CONDITION");
    // No page says whether they count from 0 or 1: "the origin of the map (the position of the
    // upper left corner)" (dfhp333 of 5.3 and 6.x; ASSIGN of 6.x, of 3.2 (SC34-6819-03) and of
    // CICS TX 11.1; dfhp4_assign; dfhp332 of 5.4; HRRHCAPIAA08). SET gives the pages as a 3270 data
    // stream (dfhp32q, HCOMCMDEVES023), whose orders are described (dfhp3az to dfhp3b4,
    // GA23-0059-07), but not which of them BMS writes for a page of maps.
    for option in ["MAPLINE", "MAPCOLUMN", "MAPHEIGHT", "MAPWIDTH"] {
        refused(&format!("CICS{{ASSIGN {option}(L)}}."), &format!("not supported: the option {option} of EXEC CICS ASSIGN"));
    }
    // SET of SEND MAP gives a page list of data streams which BMS built for the device, "This list
    // consists of one or more 4-byte entries" (Application Programming Guide 5.3, SC34-7401-00,
    // "Using SET", tables 51 and 52), but no page gives that stream byte for byte: not dfhp4_sendmap,
    // not "The output datastream" of that guide, and "the format of the data stream is not
    // guaranteed" (CICS/MVS 2.1.2 Application Programmer's Reference, SC33-0512-1, 1991, "Full
    // function BMS", p.189). Enterprise Developer 11.0 fully supports it (HRRHCAPIAS03).
    refused("CICS{SEND MAP('M1') MAPONLY ACCUM SET(R)}.", "not supported: the option SET of EXEC CICS SEND");
    refused("CICS{SEND MAP('M1') MAPSET('S') SET(R)}.", "not supported: the option SET of EXEC CICS SEND");
    // With MAPPINGDEV, Enterprise Developer takes SET only as syntax ("構文許容", HRRHCAPIAS04).
    refused("CICS{SEND MAP('M1') MAPPINGDEV(D) SET(R)}.", "MAPPINGDEV");
    // ROUTE: "ROUTE コマンドはサポートされていません" (HRRHCAPIAR0Q of Enterprise Developer 11.0);
    // CICS TS delivers its messages to other terminals, and one for the terminal alone raises
    // RTEFAIL (dfhp4_route), after which no page says what becomes of the message.
    refused("CICS{ROUTE}.", "not supported: EXEC CICS ROUTE");
    let errors = lowered(&program("P", "01 DFHBMSCA. 02 DFHBMBRY PIC X. 01 A PIC X.", "", "MOVE DFHBMBRY TO A. CICS{RETURN}.")).map(|p| p[0].to_string()).unwrap_err();
    assert_eq!(errors, ["the value of DFHBMBRY is not known: the copybook of IBM is needed for it"]);
}

/// The SQL which a program puts together with what CICS gives it.
#[test]
fn with_sql() {
    let toml = "[cics]\ncommarea = { value = 'T123' }\n[[sql]]\nstatement = \"DELETE FROM T123\"\nsqlcode = 0";
    let data = "01 SQLCA. 05 SQLCODE PIC S9(9) COMP-5. 01 Q PIC X(40) VALUE SPACES.";
    let text = "STRING 'DELETE FROM ' CA DELIMITED BY SIZE INTO Q. EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC. CICS{SYNCPOINT}. CICS{RETURN}.";
    let description = Description::parse(&format!("format = 1\n{toml}"), "in.toml", Path::new("")).unwrap();
    let mut d = Described::recording(description);
    let programs = lowered(&program("P", data, "01 DFHCOMMAREA. 05 CA PIC X(4).", text)).unwrap_or_else(|e| panic!("{e:?}"));
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut Vec::new(), errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
    run_in(&programs, world).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(d.statements()[0].dynamic.as_deref(), Some("DELETE FROM T123"));
}

/// A mapset, as its macros are written (dfhp3cf), for the tests of SEND MAP.
const MAPSET: &str = "[cics.mapsets.S]
source = '''
* Lower case is upper case outside quotes (CASXB0032)
S        DFHMSD TYPE=&&SYSPARM,MODE=INOUT,LANG=COBOL,TIOAPFX=YES
M1       DFHMDI SIZE=(24,80)
         DFHMDF POS=(1,1),LENGTH=5,INITIAL='Name:'
NAME     DFHMDF POS=(1,7),LENGTH=5,ATTRB=(UNPROT,IC)
         DFHMDF POS=(1,13),LENGTH=0
TOWN     dfhmdf pos=(2,7),length=5,initial='here'
PW       DFHMDF POS=(3,7),LENGTH=4,ATTRB=(UNPROT,DRK),INITIAL='hide'
E        DFHMDI SIZE=(1,10),LINE=24,COLUMN=71
         DFHMDF POS=(1,1),LENGTH=9,INITIAL='the end'
W        DFHMDI SIZE=(1,81)
H        DFHMDI SIZE=(1,20),JUSTIFY=FIRST,HEADER=YES
         DFHMDF POS=(1,1),LENGTH=6,INITIAL='Header'
DET      DFHMDI SIZE=(1,10),LINE=NEXT
ITEM     DFHMDF POS=(1,1),LENGTH=8
T        DFHMDI SIZE=(1,20),JUSTIFY=LAST,TRAILER=YES
         DFHMDF POS=(1,1),LENGTH=7,INITIAL='more...'
R        DFHMDI SIZE=(2,20),CURSLOC=YES
QTY      DFHMDF POS=(1,1),LENGTH=4,ATTRB=(UNPROT,NUM)
KEEP     DFHMDF POS=(1,7),LENGTH=3,ATTRB=(UNPROT,FSET),INITIAL='ab'
NOTE     DFHMDF POS=(2,1),LENGTH=5,ATTRB=UNPROT,JUSTIFY=(RIGHT,BLANK)
S        DFHMSD TYPE=FINAL
         END
'''
";

/// The symbolic map of M1, as BMS makes it: the prefix of 12 bytes, then of each field with a
/// label its length, its flag or attribute byte, and its data (dfhp473, CASXB0035).
const SYMBOLIC: &str = "01 M1I. 02 FILLER PIC X(12).
    02 NAMEL PIC S9(4) COMP. 02 NAMEF PIC X. 02 NAMEI PIC X(5). 02 TOWNL PIC S9(4) COMP. 02 TOWNF PIC X. 02 TOWNI PIC X(5).
    02 PWL PIC S9(4) COMP. 02 PWF PIC X. 02 PWI PIC X(4).
    01 M1O REDEFINES M1I. 02 FILLER PIC X(12). 02 FILLER PIC X(2). 02 NAMEA PIC X. 02 NAMEO PIC X(5).
    02 FILLER PIC X(2). 02 TOWNA PIC X. 02 TOWNO PIC X(5). 02 FILLER PIC X(2). 02 PWA PIC X. 02 PWO PIC X(4).
    01 EO PIC X(12). 01 WO PIC X(12).
    01 RI. 02 FILLER PIC X(12). 02 QTYL PIC S9(4) COMP. 02 QTYF PIC X. 02 QTYI PIC X(4).
    02 KEEPL PIC S9(4) COMP. 02 KEEPF PIC X. 02 KEEPI PIC X(3). 02 NOTEL PIC S9(4) COMP. 02 NOTEF PIC X. 02 NOTEI PIC X(5).
    01 RO REDEFINES RI PIC X(33).
    01 DETI. 02 FILLER PIC X(12). 02 ITEML PIC S9(4) COMP. 02 ITEMF PIC X. 02 ITEMI PIC X(8).
    01 DETO REDEFINES DETI. 02 FILLER PIC X(14). 02 ITEMA PIC X. 02 ITEMO PIC X(8).
    01 ITEM-TEXT. 02 FILLER PIC X(5) VALUE 'item '. 02 ITEM-N PIC 9.";

#[track_caller]
fn check_map(procedure: &str, expected: &str) {
    check_input("", procedure, expected);
}

#[track_caller]
fn check_input(input: &str, procedure: &str, expected: &str) {
    let d = check_all(&format!("[cics]\n{MAPSET}{input}"), &program("P", &format!("{DATA} {SYMBOLIC}"), "01 DFHCOMMAREA PIC X.", procedure), expected);
    assert_eq!(d.unused(), Vec::<String>::new());
}

#[track_caller]
fn check_page(procedure: &str, expected: &str) {
    let d = check_all(&format!("[cics]\n{PAGE}{MAPSET}"), &program("P", &format!("{DATA} {SYMBOLIC}"), "01 DFHCOMMAREA PIC X.", procedure), expected);
    assert_eq!(d.unused(), Vec::<String>::new());
}

#[track_caller]
fn map_fails(toml: &str, procedure: &str, expected: &str) {
    let source = program("P", &format!("{DATA} {SYMBOLIC}"), "01 DFHCOMMAREA PIC X.", procedure);
    let error = outcome(&format!("[cics]\n{toml}"), &source).1.unwrap_err();
    assert!(error.contains(expected), "{error}\n{procedure}");
}

#[test]
fn send_map_with_the_macros_of_the_mapset() {
    // The data of the program where its first byte is not null, else INITIAL; attribute bytes
    // as blanks, DRK hidden; the cursor at the field with IC (dfhp3c3, dfhp473).
    check_map(
        "MOVE LOW-VALUES TO M1O. MOVE 'Bob' TO NAMEO. MOVE 'secr' TO PWO. CICS{SEND MAP('M1') MAPSET('S') ERASE}.",
        "EXEC CICS SEND MAP('M1') MAPSET('S') ERASE\n    01| Name: Bob\n    02|       here\n    cursor 01,08\n",
    );
    // DATAONLY sends only what the program has; CURSOR with a number from 0 on (dfhp4_sendmap).
    check_map(
        "MOVE LOW-VALUES TO M1O. CICS{SEND MAP('M1') MAPSET('S') MAPONLY ERASE}. MOVE 'Ann' TO TOWNO. CICS{SEND MAP('M1') MAPSET('S') DATAONLY CURSOR(85)}.",
        "EXEC CICS SEND MAP('M1') MAPSET('S') MAPONLY ERASE\n    01| Name:\n    02|       here\n    cursor 01,08\n\
        EXEC CICS SEND MAP('M1') MAPSET('S') DATAONLY CURSOR(85)\n    01| Name:\n    02|       Ann\n    cursor 02,06\n",
    );
    // CURSOR without a number: the first field whose length is -1 (dfhp326). An attribute byte
    // of the program, here Z (protected, bright, modified), replaces ATTRB.
    check_map(
        "MOVE LOW-VALUES TO M1I. MOVE -1 TO TOWNL. MOVE 'Z' TO PWA. CICS{SEND MAP('M1') MAPSET('S') ERASE CURSOR}.",
        "EXEC CICS SEND MAP('M1') MAPSET('S') ERASE CURSOR\n    01| Name:\n    02|       here\n    03|       hide\n    cursor 02,08\n",
    );
    // Without ERASE the screen keeps what was on it; LINE and COLUMN place the map.
    let end = format!("{}the end", " ".repeat(71));
    check_map(
        "MOVE LOW-VALUES TO M1O. CICS{SEND MAP('M1') MAPSET('S') MAPONLY ERASE}. CICS{SEND MAP('E') MAPSET('S') MAPONLY}.",
        &format!("EXEC CICS SEND MAP('M1') MAPSET('S') MAPONLY ERASE\n    01| Name:\n    02|       here\n    cursor 01,08\n\
        EXEC CICS SEND MAP('E') MAPSET('S') MAPONLY\n    01| Name:\n    02|       here\n    24|{end}\n    cursor 01,01\n"),
    );
    // "INVMPSZ occurs if the specified map is too wide for the terminal" (dfhp4_sendmap).
    check_map("CICS{SEND MAP('W') MAPSET('S') MAPONLY RESP(R)}. DISPLAY R.", "+00000038\n");
}

#[test]
fn what_send_map_needs_of_the_mapset() {
    map_fails(MAPSET, "CICS{SEND MAP('M9') MAPSET('S') MAPONLY}.", "the mapset S has no map M9");
    map_fails(MAPSET, "CICS{SEND MAP('M1') MAPSET('T') MAPONLY}.", "the description of the input has no mapset T");
    map_fails(MAPSET, "CICS{SEND MAP('M1') MAPSET('S') FROM(EO)}.", "the record of FROM has 12 bytes, but the symbolic map of M1 in the mapset S has 35");
    map_fails(MAPSET, "CICS{SEND MAP('M1') MAPSET('S') MAPONLY PRINT}.", "not supported: PRINT");
    map_fails(MAPSET, "CICS{SEND MAP('M1') MAPSET('S') MAPONLY ALTERNATE}.", "not supported: ALTERNATE");
    map_fails(MAPSET, "MOVE LOW-VALUES TO M1O. MOVE X'01' TO NAMEA. CICS{SEND MAP('M1') MAPSET('S')}.", "NAMEA has X'01', which is not an attribute byte");
    let wrong = "[cics.mapsets.S]\nsource = '''\nS        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(24,80)\nA        DFHMDF POS=(1,1)\nS        DFHMSD TYPE=FINAL\n'''";
    let toml = format!("format = 1\n[cics]\n{wrong}");
    let e = Description::parse(&toml, "in.toml", Path::new("")).unwrap_err().to_string();
    assert!(e.contains("the mapset S, its source, line 3: a field with a label needs LENGTH"), "{e}");
}

#[test]
fn receive_map_with_the_macros_of_the_mapset() {
    // What is typed, by JUSTIFY: a field with NUM to the right with zeros, else to the left with
    // blanks (dfhp473); a field with FSET comes as well, without its nulls (dfhp31g); the length
    // is that of what came (dfhp31k).
    let input = "[[cics.input]]\naid = 'ENTER'\nvalues = { QTYI = '12', NOTEI = 'ab' }\n";
    check_input(
        input,
        "CICS{SEND MAP('R') MAPSET('S') MAPONLY ERASE}. CICS{RECEIVE MAP('R') MAPSET('S')}. DISPLAY QTYI '|' QTYL '|' KEEPI '|' KEEPL '|' NOTEI '|' NOTEL.",
        "EXEC CICS SEND MAP('R') MAPSET('S') MAPONLY ERASE\n    01|       ab\n    cursor 01,01\n0012|+0002|ab |+0002|   ab|+0002\n",
    );
    // An empty value is a field which was erased: DFHBMEOF, X'80' (dfhp31j).
    let input = "[[cics.input]]\naid = 'ENTER'\nvalues = { NAMEI = '' }\n";
    check_input(input, "CICS{RECEIVE MAP('M1') MAPSET('S')}. IF NAMEF = X'80' DISPLAY NAMEL.", "+0000\n");
    // CURSLOC=YES: the field with the cursor comes, with DFHBMCUR, X'02', even with nothing in
    // it (dfhp47g); the cursor is in the data of NOTE, on the second line.
    let input = "[[cics.input]]\naid = 'ENTER'\ncursor = 82\n";
    check_input(input, "CICS{RECEIVE MAP('R') MAPSET('S')}. IF NOTEF = X'02' DISPLAY NOTEL.", "+0000\n");
    // MAPFAIL for CLEAR, and for ENTER without anything modified (dfhp31o); the record stays.
    let mapfail = "MOVE 'x' TO NAMEI. CICS{RECEIVE MAP('M1') MAPSET('S') RESP(R)}. DISPLAY R NAMEI.";
    check_input("[[cics.input]]\naid = 'CLEAR'\n", mapfail, "+00000036x    \n");
    check_input("[[cics.input]]\naid = 'ENTER'\n", mapfail, "+00000036x    \n");
}

#[test]
fn what_receive_map_needs_of_the_input() {
    let input = |values: &str| format!("{MAPSET}[[cics.input]]\naid = 'ENTER'\nvalues = {{ {values} }}\n");
    let receive = "CICS{RECEIVE MAP('M1') MAPSET('S')}.";
    map_fails(&input("TOWNI = 'x'"), receive, "TOWNI is protected, so nothing can be typed into it");
    map_fails(&input("NAMEI = 'abcdefg'"), receive, "NAMEI has 7 characters, but the field has 5");
    map_fails(&input("NAMEX = 'a'"), receive, "NAMEX is not the data of a field of the map M1");
}

/// A page of 6 lines and 20 columns, for ACCUM.
const PAGE: &str = "page = [6, 20]\nscreen = [6, 20]\n";

#[test]
fn send_map_accum_builds_pages() {
    // Without OVERFLOW intercepted, a map which does not fit sends the page to the terminal and
    // goes onto a new one (dfhp331); LINE=NEXT is the first line below the maps (dfhp332); SEND
    // PAGE sends the last page (dfhp37j). ERASE of any command is for all (APG 5.3, "BMS logical
    // messages").
    let send = "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE}.
        PERFORM VARYING N FROM 1 BY 1 UNTIL N > 7 MOVE N TO ITEM-N MOVE ITEM-TEXT TO ITEMO CICS{SEND MAP('DET') MAPSET('S') ACCUM} END-PERFORM.
        CICS{SEND PAGE}.";
    let item = "EXEC CICS SEND MAP('DET') MAPSET('S') ACCUM\n";
    let first = "    page 1\n    01| Header\n    02| item 1\n    03| item 2\n    04| item 3\n    05| item 4\n    06| item 5\n    cursor 01,01\n";
    let expected = format!(
        "EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE\n{}{item}{first}{item}EXEC CICS SEND PAGE\n    page 2\n    01| item 6\n    02| item 7\n    cursor 01,01\n",
        item.repeat(5)
    );
    check_page(send, &expected);
    // With NOFLUSH and RESP the map which does not fit above the room kept for the largest
    // trailer raises OVERFLOW and is not sent; the trailer goes into that room at the bottom,
    // and the header with JUSTIFY=FIRST begins the next page (dfhp331, dfhp332).
    let send = "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE}.
        PERFORM VARYING N FROM 1 BY 1 UNTIL N > 6 MOVE N TO ITEM-N MOVE ITEM-TEXT TO ITEMO
            CICS{SEND MAP('DET') MAPSET('S') ACCUM NOFLUSH RESP(R)}
            IF R = 40 DISPLAY 'overflow'
                CICS{SEND MAP('T') MAPSET('S') MAPONLY ACCUM}
                CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM}
                CICS{SEND MAP('DET') MAPSET('S') ACCUM NOFLUSH RESP(R)}
            END-IF
        END-PERFORM. CICS{SEND PAGE}.";
    let item = "EXEC CICS SEND MAP('DET') MAPSET('S') ACCUM NOFLUSH\n";
    let expected = format!(
        "EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE\n{}overflow\nEXEC CICS SEND MAP('T') MAPSET('S') MAPONLY ACCUM\n\
        EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM\n    page 1\n    01| Header\n    02| item 1\n    03| item 2\n    04| item 3\n    05| item 4\n    06| more...\n    cursor 01,01\n\
        {item}{item}EXEC CICS SEND PAGE\n    page 2\n    01| Header\n    02| item 5\n    03| item 6\n    cursor 01,01\n",
        item.repeat(4)
    );
    check_page(send, &expected);
    // SYNCPOINT ends the logical message, and its last page is lost (dfhp37j).
    check_page("CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM}. CICS{SYNCPOINT}. CICS{SEND PAGE}.",
        "EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM\nEXEC CICS SYNCPOINT\nEXEC CICS SEND PAGE\n");
    // The commands of a logical message all have ACCUM, else INVREQ (APG 5.3, "BMS logical messages").
    check_page("CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM}. CICS{SEND MAP('H') MAPSET('S') MAPONLY RESP(R)}. DISPLAY R.",
        "EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM\n+00000016\n");
    // REQID is that of the first command, `**` without it, else IGREQID (dfhp4_sendmap).
    check_page("CICS{SEND MAP('DET') MAPSET('S') MAPONLY ACCUM REQID('AB')}. CICS{SEND MAP('DET') MAPSET('S') MAPONLY ACCUM REQID('AB')}.
        CICS{SEND MAP('DET') MAPSET('S') MAPONLY ACCUM RESP(R)}. DISPLAY R.",
        "EXEC CICS SEND MAP('DET') MAPSET('S') MAPONLY ACCUM REQID('AB')\nEXEC CICS SEND MAP('DET') MAPSET('S') MAPONLY ACCUM REQID('AB')\n+00000039\n");
    check_page("CICS{SEND MAP('DET') MAPSET('S') MAPONLY ACCUM}. CICS{SEND MAP('DET') MAPSET('S') MAPONLY ACCUM REQID('**')}. CICS{SEND MAP('DET') MAPSET('S') MAPONLY ACCUM REQID('X1') RESP(R)}. DISPLAY R.",
        "EXEC CICS SEND MAP('DET') MAPSET('S') MAPONLY ACCUM\nEXEC CICS SEND MAP('DET') MAPSET('S') MAPONLY ACCUM REQID('**')\n+00000039\n");
}

#[test]
fn what_accum_needs() {
    map_fails(&format!("{PAGE}{MAPSET}"), "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM}. CICS{SEND TEXT FROM('x') ACCUM}.", "not supported: SEND TEXT in a logical message of SEND MAP ACCUM");
    map_fails("", "CICS{SEND MAP('M1') MAPSET('S') ACCUM}.", "not supported: ACCUM without the macros of the mapset");
    // dfhp320 describes RETAIN and RELEASE for PAGING.
    map_fails(&format!("{PAGE}{MAPSET}"), "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM}. CICS{SEND PAGE RETAIN}.", "not supported: RETAIN for a logical message of TERMINAL");
}

/// The codes of CSPG, which the SIT has without a default (dfha2_sitparm_descriptions), and
/// ATI, by which CSPG starts at the end of the task (dfhp320).
const CSPG: &str = "[cics.paging]\nretrieve = 'P/'\npurge = 'T/'\nati = true\n";

/// What the operator types, after ENTER.
fn typed(all: &[&str]) -> String {
    all.iter().map(|t| format!("[[cics.input]]\naid = 'ENTER'\ntext = '{t}'\n")).collect()
}

/// A logical message of PAGING with two pages: a header and seven items.
const PAGED: &str = "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING}.
    PERFORM VARYING N FROM 1 BY 1 UNTIL N > 7 MOVE N TO ITEM-N MOVE ITEM-TEXT TO ITEMO CICS{SEND MAP('DET') MAPSET('S') ACCUM PAGING} END-PERFORM.";

/// What PAGED says, as the pages go into temporary storage, not to the terminal.
fn paged() -> String {
    format!("EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING\n{}", "EXEC CICS SEND MAP('DET') MAPSET('S') ACCUM PAGING\n".repeat(7))
}

const PAGE_1: &str = "page 1\n    01| Header\n    02| item 1\n    03| item 2\n    04| item 3\n    05| item 4\n    06| item 5\n    cursor 01,01";
const PAGE_2: &str = "page 2\n    01| item 6\n    02| item 7\n    cursor 01,01";

/// The keys of `[cics]` at the start of a description, and the tables after them.
fn head_and_tables(toml: &str) -> (&str, &str) {
    let at = toml.match_indices('[').find(|&(i, _)| i == 0 || toml.as_bytes()[i - 1] == b'\n').map_or(toml.len(), |(i, _)| i);
    toml.split_at(at)
}

#[track_caller]
fn check_paging(toml: &str, procedure: &str, expected: &str) {
    let (head, tables) = head_and_tables(toml);
    let d = check_all(&format!("[cics]\n{head}{PAGE}{MAPSET}{tables}"), &program("P", &format!("{DATA} {SYMBOLIC}"), "01 DFHCOMMAREA PIC X.", procedure), expected);
    assert_eq!(d.unused(), Vec::<String>::new());
}

#[test]
fn send_map_paging_and_cspg() {
    // Neither RETAIN nor RELEASE: the pages wait in temporary storage, control comes back, and
    // CSPG shows them when the task has ended, by ATI first the first page (dfhp320, dfha724);
    // P/N, P/n, P/L, P/C retrieve pages, T/B purges the message (dfha72e, dfha72c), and after
    // that a request finds no pages, DFHTP4104 (dfha7p5).
    let inputs = typed(&["P/N", "P/1", "P/L", "P/-1", "P/C", "T/B", "P/1"]);
    check_paging(
        &format!("{CSPG}{inputs}"),
        &format!("{PAGED} CICS{{SEND PAGE}}. DISPLAY 'after'."),
        &format!(
            "{}EXEC CICS SEND PAGE\n    2 pages for CSPG\nafter\nCSPG\n    {PAGE_1}\n    ENTER P/N\n    {PAGE_2}\n    ENTER P/1\n    {PAGE_1}\n\
            \x20   ENTER P/L\n    {PAGE_2}\n    ENTER P/-1\n    {PAGE_1}\n    ENTER P/C\n    {PAGE_1}\n    ENTER T/B\n    purged\n    ENTER P/1\n    DFHTP4104\n",
            paged()
        ),
    );
    // Without ATI CSPG starts with the request of the operator (dfhp320); T/A gives DFHTP4122
    // (dfha72c).
    let cspg = CSPG.replace("ati = true", "ati = false");
    check_paging(
        &format!("{cspg}{}", typed(&["P/2", "T/A"])),
        &format!("{PAGED} CICS{{SEND PAGE}}."),
        &format!("{}EXEC CICS SEND PAGE\n    2 pages for CSPG\nCSPG\n    ENTER P/2\n    {PAGE_2}\n    ENTER T/A\n    purged\n    DFHTP4122\n", paged()),
    );
    // Input which is no request of CSPG deletes the message, without OPERPURGE (dfhp322).
    check_paging(
        &format!("{CSPG}{}", typed(&["hello"])),
        &format!("{PAGED} CICS{{SEND PAGE}}."),
        &format!("{}EXEC CICS SEND PAGE\n    2 pages for CSPG\nCSPG\n    {PAGE_1}\n    ENTER hello\n    purged\n", paged()),
    );
    // RETAIN: the first page goes to the terminal at once, CSPG's requests are done within the
    // task, and the input which is none of them is for the program, which RECEIVE gets (dfhp320,
    // dfhp322).
    check_paging(
        &format!("{CSPG}{}", typed(&["P/2", "next"])),
        &format!("{PAGED} CICS{{SEND PAGE RETAIN}}. MOVE 4 TO L. CICS{{RECEIVE INTO(A) LENGTH(L)}}. DISPLAY A."),
        &format!("{}EXEC CICS SEND PAGE RETAIN\n    {PAGE_1}\n    ENTER P/2\n    {PAGE_2}\n    ENTER next\nnext\n", paged()),
    );
    // With OPERPURGE only the request to purge ends it (dfhp4_sendpage): other input gives
    // DFHTP4115, "Before the operator can continue with the transaction, the message must be
    // purged" (CICS TS 6.x; SC33-0514-2 (1991) p. 129).
    check_paging(
        &format!("{CSPG}{}", typed(&["hello", "T/C"])),
        &format!("{PAGED} CICS{{SEND PAGE RETAIN OPERPURGE}}. DISPLAY 'back'."),
        &format!("{}EXEC CICS SEND PAGE RETAIN OPERPURGE\n    {PAGE_1}\n    ENTER hello\n    DFHTP4115\n    ENTER T/C\n    purged\nback\n", paged()),
    );
    // RELEASE: the first page goes to the terminal, the task ends as by RETURN, and CSPG shows
    // the others (dfhp320); AUTOPAGE is not for 3270 displays (dfhp4_sendpage).
    check_paging(
        &format!("{CSPG}{}", typed(&["P/2"])),
        &format!("{PAGED} CICS{{SEND PAGE RELEASE TRANSID('NEXT') AUTOPAGE}}. DISPLAY 'not here'."),
        &format!("{}EXEC CICS SEND PAGE RELEASE TRANSID('NEXT') AUTOPAGE\n    {PAGE_1}\nCSPG\n    ENTER P/2\n    {PAGE_2}\n", paged()),
    );
    // PURGE MESSAGE: the logical message is gone, with its pages (dfhp4_purgemessage).
    check_paging(
        CSPG,
        "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM PAGING}. CICS{PURGE MESSAGE}. CICS{SEND MAP('H') MAPSET('S') MAPONLY ERASE}.",
        "EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM PAGING\nEXEC CICS PURGE MESSAGE\nEXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ERASE\n    01| Header\n    cursor 01,01\n",
    );
    // INVREQ: the disposition changed in the message, or TRAILER with a message of SEND MAP only
    // (dfhp4_sendpage).
    check_paging(
        CSPG,
        "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM PAGING}. CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM}. CICS{SEND PAGE RESP(R)}. DISPLAY R.",
        "EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM PAGING\nEXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM\n+00000016\n",
    );
    check_paging(
        CSPG,
        "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM PAGING}. CICS{SEND PAGE TRAILER(EO) RESP(R)}. DISPLAY R.",
        "EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM PAGING\n+00000016\n",
    );
}

#[test]
fn cspg_messages() {
    // The messages of CSPG, of the pages of CICS TS 6.x: a page which is not there, DFHTP4108,
    // "The last valid page displayed is still the current page"; a retrieve function which is
    // none of "A, C, L, N, P, Q, or a number", DFHTP4110; "nnnn must be a number", DFHTP4127; a
    // purge function which is none of "A, B, C, H, or R", DFHTP4111; a copy to a terminal which
    // "does not exist", DFHTP4112, as the description has one; and after the message was purged,
    // "Attempting to PURGE, COPY or CHAIN, but no pages are currently connected to this terminal",
    // DFHTP4103, and for a request to retrieve DFHTP4104.
    let cspg = format!("terminal = 'T001'\n{}chain = 'C/'\ncopy = 'K/'\n", CSPG);
    let inputs = typed(&["P/3", "P/N", "P/N", "P/C", "P/Z", "P/+x", "P/0", "T/Z", "K/T999", "T/B", "T/B", "K/T999", "P/1"]);
    check_paging(
        &format!("{cspg}{inputs}"),
        &format!("{PAGED} CICS{{SEND PAGE}}."),
        &format!(
            "{}EXEC CICS SEND PAGE\n    2 pages for CSPG\nCSPG\n    {PAGE_1}\n    ENTER P/3\n    DFHTP4108\n    ENTER P/N\n    {PAGE_2}\n    ENTER P/N\n    DFHTP4108\n\
            \x20   ENTER P/C\n    {PAGE_2}\n    ENTER P/Z\n    DFHTP4110\n    ENTER P/+x\n    DFHTP4127\n    ENTER P/0\n    DFHTP4108\n    ENTER T/Z\n    DFHTP4111\n\
            \x20   ENTER K/T999\n    DFHTP4112\n    ENTER T/B\n    purged\n    ENTER T/B\n    DFHTP4103\n    ENTER K/T999\n    DFHTP4103\n    ENTER P/1\n    DFHTP4104\n",
            paged()
        ),
    );
}

/// The codes of CSPG with that of the chain request, and the terminal, at which the transaction
/// is started.
const CHAINED: &str = "terminal = 'T001'\n[cics.paging]\nretrieve = 'P/'\npurge = 'T/'\nchain = 'C/'\nati = true\n";

/// P, with PROCEDURE, and the programs of the transactions which the chain request starts.
fn chained_source(procedure: &str, others: &[(&str, &str)]) -> String {
    let mut all = program("P", &format!("{DATA} {SYMBOLIC}"), "01 DFHCOMMAREA PIC X.", procedure) + "END PROGRAM P.\n";
    for (name, p) in others {
        all += &format!("{}END PROGRAM {name}.\n", program(name, DATA, "", p));
    }
    all
}

/// The description: CHAINED, the transactions, and what the operator types.
fn chained_toml(transactions: &str, inputs: &[&str]) -> String {
    let (head, tables) = head_and_tables(CHAINED);
    format!("[cics]\n{head}{PAGE}{MAPSET}{tables}[cics.transactions]\n{transactions}{}", typed(inputs))
}

#[track_caller]
fn check_chain(transactions: &str, inputs: &[&str], procedure: &str, others: &[(&str, &str)], expected: &str) {
    let d = check_all(&chained_toml(transactions, inputs), &chained_source(procedure, others), expected);
    assert_eq!(d.unused(), Vec::<String>::new());
}

#[track_caller]
fn chain_fails(transactions: &str, inputs: &[&str], procedure: &str, others: &[(&str, &str)], expected: &str) {
    let error = outcome(&chained_toml(transactions, inputs), &chained_source(procedure, others)).1.unwrap_err();
    assert!(error.contains(expected), "{error}\n{procedure}");
}

/// A message of PAGING with one page, which RELEASE ends.
const RELEASED: &str = "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING}. CICS{SEND PAGE RELEASE}.";
const HEADER: &str = "page 1\n    01| Header\n    cursor 01,01";

fn released() -> String {
    format!("EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING\nEXEC CICS SEND PAGE RELEASE\n    {HEADER}\n")
}

#[test]
fn cspg_chains_transactions() {
    // "messchnyyyy [parameters]": "If the new transaction uses terminal control, or BMS in
    // TERMINAL mode, its output will be displayed immediately. When the new transaction
    // terminates, anything else you enter will be interpreted as a paging command for the first
    // message", as in the example of P/2, C/CEMT INQ TIM, P/2 (SC33-0511-1 (1991) p. 127).
    check_chain(
        "TRM = 'R'\n",
        &["P/2", "C/TRM INQ TIM", "P/2"],
        &format!("{PAGED} CICS{{SEND PAGE}}."),
        &[("R", "CICS{SEND MAP('H') MAPSET('S') MAPONLY ERASE}.")],
        &format!(
            "{}EXEC CICS SEND PAGE\n    2 pages for CSPG\nCSPG\n    {PAGE_1}\n    ENTER P/2\n    {PAGE_2}\n    ENTER C/TRM INQ TIM\n\
            EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ERASE\n    01| Header\n    cursor 01,01\nCSPG\n    ENTER P/2\n    {PAGE_2}\n",
            paged()
        ),
    );
    // With RELEASE the output "will be chained to existing output, and a new level of chaining
    // will be created" (p. 127). The level of P/: n, +n, -n, P, C, N, L (p. 124), as P/(2)1 and
    // P/(L)1 (p. 129); one which is not there, DFHTP4107 ("Chain value chain is less than 1 or
    // greater than the level of chaining allowed", CICS TS 6.x), and "a decimal value (for a
    // page or chain number)", DFHTP4127. T/H: "Terminate all logical messages chained to the base
    // logical message ... The page of the base message that was most recently displayed will be
    // redisplayed" (p. 130). A chain request at a lower level: "messages at levels higher than
    // the current level are automatically purged" (p. 127), and "the new transaction will become
    // level 2" (p. 129). T/C terminates the current level, and "After an erase, the last message
    // still in the chain is displayed" (p. 129), as T/C goes "back to the list of names"
    // (p. 128). T/R: no message is routed, as ROUTE is refused, and "The page that was being
    // displayed at the terminal will be redisplayed" (p. 130).
    let q = released();
    check_chain(
        "PREC = 'Q'\n",
        &[
            "P/2", "C/PREC 1043", "C/PREC 7121", "P/(1)C", "P/(5)1", "P/(0)1", "P/(+x)1", "P/(N)1", "P/(L)1", "P/(-2)1", "P/(1)3", "T/H", "T/H",
            "C/PREC 3642", "P/(1)2", "C/PREC 8143", "T/C", "T/R", "T/C", "P/1",
        ],
        &format!("{PAGED} CICS{{SEND PAGE}}."),
        &[("Q", RELEASED)],
        &format!(
            "{}EXEC CICS SEND PAGE\n    2 pages for CSPG\nCSPG\n    {PAGE_1}\n    ENTER P/2\n    {PAGE_2}\n    ENTER C/PREC 1043\n{q}CSPG\n    ENTER C/PREC 7121\n{q}\
            CSPG\n    ENTER P/(1)C\n    {PAGE_2}\n    ENTER P/(5)1\n    DFHTP4107\n    ENTER P/(0)1\n    DFHTP4107\n    ENTER P/(+x)1\n    DFHTP4127\n\
            \x20   ENTER P/(N)1\n    {HEADER}\n    ENTER P/(L)1\n    {HEADER}\n    ENTER P/(-2)1\n    {PAGE_1}\n    ENTER P/(1)3\n    DFHTP4108\n\
            \x20   ENTER T/H\n    purged\n    {PAGE_1}\n    ENTER T/H\n    {PAGE_1}\n    ENTER C/PREC 3642\n{q}CSPG\n    ENTER P/(1)2\n    {PAGE_2}\n\
            \x20   ENTER C/PREC 8143\n{q}CSPG\n    ENTER T/C\n    purged\n    {PAGE_2}\n    ENTER T/R\n    {PAGE_2}\n    ENTER T/C\n    purged\n\
            \x20   ENTER P/1\n    DFHTP4104\n",
            paged()
        ),
    );
}

#[test]
fn cspg_queues_and_retains() {
    // OPERPURGE, and input which is no request of CSPG: "at least one of the messages on the
    // terminal is marked that the operator must specifically purge it", DFHTP4114; P/Q or a
    // message by its number while a message is displayed, DFHTP4116 (CICS TS 6.x; SC33-0514-2
    // (1991) pp. 129-130). "If neither RETAIN nor RELEASE is specified, the output from the
    // second transaction is queued as a new message for the terminal, and is not received until
    // all earlier messages have been terminated" (SC33-0511-1 (1991) p. 128). RETAIN makes a new
    // level within the task (p. 127), the levels below can be retrieved, OPERPURGE gives
    // DFHTP4115, "Before the operator can continue with the transaction, the message must be
    // purged", and T/C at its level ends it, and the task goes on.
    let w = "EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING\nEXEC CICS SEND PAGE\n    1 pages for CSPG\n";
    check_chain(
        "PLN = 'W'\nRTN = 'V'\n",
        &["hello", "P/Q", "P/1,0000A1", "C/PLN", "C/RTN", "P/(1)2", "hello", "P/(2)1", "T/C", "T/B", "P/1", "T/A"],
        &format!("{PAGED} CICS{{SEND PAGE OPERPURGE}}."),
        &[
            ("W", "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING}. CICS{SEND PAGE}."),
            ("V", "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING}. CICS{SEND PAGE RETAIN OPERPURGE}. DISPLAY 'back'."),
        ],
        &format!(
            "{}EXEC CICS SEND PAGE OPERPURGE\n    2 pages for CSPG\nCSPG\n    {PAGE_1}\n    ENTER hello\n    DFHTP4114\n    ENTER P/Q\n    DFHTP4116\n\
            \x20   ENTER P/1,0000A1\n    DFHTP4116\n    ENTER C/PLN\n{w}CSPG\n    ENTER C/RTN\n\
            EXEC CICS SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING\nEXEC CICS SEND PAGE RETAIN OPERPURGE\n    {HEADER}\n    ENTER P/(1)2\n    {PAGE_2}\n\
            \x20   ENTER hello\n    DFHTP4115\n    ENTER P/(2)1\n    {HEADER}\n    ENTER T/C\n    purged\n    {PAGE_2}\nback\n\
            CSPG\n    ENTER T/B\n    purged\n    {HEADER}\n    ENTER P/1\n    {HEADER}\n    ENTER T/A\n    purged\n    DFHTP4122\n",
            paged()
        ),
    );
}

#[test]
fn what_chaining_needs() {
    let send = format!("{PAGED} CICS{{SEND PAGE}}.");
    let q = [("Q", RELEASED)];
    // "Further chaining requests are rejected" after RETAIN (SC33-0511-1 (1991) p. 127), with a
    // message which no page names.
    chain_fails("RTN = 'V'\n", &["C/RTN", "C/RTN"], &send,
        &[("V", "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING}. CICS{SEND PAGE RETAIN}.")], "\"further chaining requests are rejected\"");
    // Higher levels of OPERPURGE: "you will be asked to purge them" (p. 127), in a way which no
    // page shows.
    chain_fails("OPQ = 'Q'\n", &["C/OPQ", "P/(1)1", "C/OPQ"], &send,
        &[("Q", "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING}. CICS{SEND PAGE RELEASE OPERPURGE}.")], "below a level of OPERPURGE");
    // Input which is no request of CSPG with levels: "all pages on levels higher than the
    // current level are deleted" (p. 128), and no page says what becomes of the others.
    chain_fails("PREC = 'Q'\n", &["C/PREC 1", "hello"], &send, &q, "while the chain has levels");
    chain_fails("PLN = 'W'\n", &["C/PLN", "hello"], &send,
        &[("W", "CICS{SEND MAP('H') MAPSET('S') MAPONLY ACCUM ERASE PAGING}. CICS{SEND PAGE}.")], "while a message is queued");
    // What the transaction gets: only "parameters required by transaction yyyy" (p. 127).
    for p in ["MOVE 4 TO L. CICS{RECEIVE INTO(A) LENGTH(L)}.", "CICS{RETRIEVE INTO(REC)}.", "CICS{ASSIGN STARTCODE(K)}."] {
        chain_fails("TRM = 'R'\n", &["C/TRM X"], &send, &[("R", p)], "in a transaction which the chain request of CSPG started");
    }
    chain_fails("", &["C/NONE"], &send, &q, "as `transactions` of the description gives no program");
    chain_fails("PREC = 'Q'\n", &["C/"], &send, &q, "which names no transaction");
    chain_fails("PREC = 'Q'\n", &["C/PREC 1", "P/(X)1"], &send, &q, "whose level is none of n, +n, -n, P, C, N and L");
}

#[test]
fn what_paging_needs() {
    let toml = |cspg: &str, inputs: &[&str]| {
        let (head, tables) = head_and_tables(cspg);
        format!("{head}{PAGE}{MAPSET}{tables}{}", typed(inputs))
    };
    let send = format!("{PAGED} CICS{{SEND PAGE}}.");
    map_fails(&format!("{PAGE}{MAPSET}"), &send, "PAGING needs `cics.paging` in the description");
    map_fails(&toml(&CSPG.replace("ati = true\n", ""), &[]), &send, "the description needs `ati` in `cics.paging`");
    map_fails(&toml(CSPG, &[]), "CICS{SEND MAP('H') MAPSET('S') MAPONLY PAGING}.", "not supported: PAGING without ACCUM");
    // No page says what CSPG does with these.
    let later = CSPG.replace("ati = true", "ati = false");
    map_fails(&toml(&later, &["P/N"]), &send, "before a page is shown");
    map_fails(&toml(CSPG, &["P/A"]), &send, "which is for printers");
    map_fails(&toml(CSPG, &["P/(N"]), &send, "whose level has no `)`");
    // Before a page is shown: a message by the number which CICS gives it, which only the display
    // of P/Q tells; that display, whose pages no page shows (SC33-0511-1 (1991) p. 126,
    // DFHTP4117); T/R, which shows again "the page that was being displayed" (p. 130); and the
    // chain request, made "while you are viewing" a level (p. 129).
    map_fails(&toml(&later, &["P/1,0000A1"]), &send, "which names a message by the number which CICS gives it");
    map_fails(&toml(&later, &["T/A,0000A1"]), &send, "which names a message by the number which CICS gives it");
    map_fails(&toml(&later, &["P/Q"]), &send, "which lists the messages for the terminal, in pages which no page shows");
    map_fails(&toml(&later, &["T/R"]), &send, "before a page is shown, when no page is being displayed");
    map_fails(&toml(&format!("terminal = 'T001'\n{later}chain = 'C/'\n"), &["C/CEMT"]), &send, "before a page is shown, as one chains");
    // After the message was purged, P/Q finds none, in pages which no page shows.
    map_fails(&toml(CSPG, &["T/B", "P/Q"]), &send, "which lists the messages for the terminal, in pages which no page shows");
    // The chain request needs the terminal, at which the transaction is started; a copy to the
    // terminal itself.
    map_fails(&toml(&format!("{CSPG}chain = 'C/'\n"), &["C/CEMT"]), &send, "as the description has no `terminal`, at which the transaction is started");
    let codes = format!("terminal = 'T001'\n{CSPG}chain = 'C/'\ncopy = 'K/'\n");
    map_fails(&toml(&codes, &["K/T001"]), &send, "which copies the page to the terminal itself");
    map_fails(&toml(&CSPG.replace("ati = true", "ati = true\ncopy = 'K/'"), &["K/T001"]), &send, "as the description has no `terminal`");
    map_fails(&toml(CSPG, &["P/2"]), &format!("{PAGED} CICS{{SEND PAGE RETAIN}}."), "SEND PAGE RETAIN waits for the operator");
    map_fails(&toml(CSPG, &[]), "CICS{PURGE MESSAGE}.", "not supported: PURGE MESSAGE without a logical message");
    map_fails(&toml(CSPG, &[]), &format!("{PAGED} CICS{{SEND PAGE RETAIN RELEASE}}."), "SEND PAGE has either RETAIN or RELEASE");
    map_fails(&toml(CSPG, &[]), &format!("{PAGED} CICS{{SEND PAGE TRANSID('NEXT')}}."), "TRANSID of SEND PAGE is for RELEASE");
    map_fails("", "CICS{SEND MAP('M1') MAPSET('S') PAGING}.", "not supported: PAGING without the macros of the mapset");
    // The codes, as the SIT has them (dfha2_pgret).
    for (cspg, e) in [
        ("[cics.paging]\nretrieve = 'P /'\npurge = 'T/'\n", "retrieve of `cics.paging` has 1 to 7 characters"),
        ("[cics.paging]\nretrieve = 'P/'\npurge = 'P/X'\n", "must not begin alike"),
        ("[cics.paging]\nretrieve = 'P/'\npurge = 'T/'\nchain = 'P/C'\n", "must not begin alike"),
        ("[cics.paging]\nretrieve = 'P/'\n", "`cics.paging` has `retrieve` and `purge`"),
    ] {
        let toml = format!("format = 1\n[cics]\n{cspg}");
        let error = Description::parse(&toml, "in.toml", Path::new("")).unwrap_err().to_string();
        assert!(error.contains(e), "{error}");
    }
}

/// LINK and XCTL with COMMAREA: "the data area is passed, and you must give it the name DFHCOMMAREA
/// in the receiving program" (LINK, COMMAREA option, p. 391 of the CICS TS 5.3 Application
/// Programming Reference, SC34-7402), as CALL BY REFERENCE passes an item ("CALL statement", p. 320
/// of the Enterprise COBOL 6.4 Language Reference). So passing bytes which a shorter record left
/// undefined ("READ statement notes") is the error, and after LINK only the marks of the COMMAREA
/// are forgotten.
#[test]
fn undefined_bytes_passed_by_link() {
    let folder = std::env::temp_dir().join(format!("cobaltite-cics-{}-undefined", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let main = |procedure: &str| {
        let procedure = procedure.replace("CICS{", "EXEC CICS ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO '{}/f' FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.\n01 R PIC X(6).\n\
             WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(4) VALUE 'four'.\nLINKAGE SECTION.\n01 DFHCOMMAREA. 05 CA PIC X(4).\n\
             PROCEDURE DIVISION.\nOPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F OPEN INPUT F READ F.\n{procedure}\nEND PROGRAM P.\n",
            folder.display()
        )
    };
    let sub = program("Q", "", "01 DFHCOMMAREA. 05 CB PIC X(4).", "DISPLAY CB. CICS{RETURN}.") + "END PROGRAM Q.\n";
    let undefined = cobaltite_ir::undefined::message("R", "F");
    for (procedure, shown) in [
        ("CICS{LINK PROGRAM('Q') COMMAREA(R)}. DISPLAY 'no'.", ""),
        ("CICS{XCTL PROGRAM('Q') COMMAREA(R)}.", ""),
        ("CICS{LINK PROGRAM('Q') COMMAREA(W)}. DISPLAY R(1:3) '|'. DISPLAY R.", "four\nABC|\n"),
    ] {
        let (out, result, _) = outcome("other-files = 'environment'\n[cics]", &(main(procedure) + &sub));
        assert_eq!((out.as_str(), result), (shown, Err(undefined.clone())), "{procedure}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Commands which do not call hand over the data of FROM, COMMAREA and their other data areas: FROM of
/// WRITEQ TS "Specifies the data to be written to temporary storage" (p. 864 of the CICS TS 5.3
/// Application Programming Reference, SC34-7402-00), and so FROM of WRITEQ TD, START, PUT CONTAINER,
/// and COMMAREA of RETURN. So passing bytes which a shorter record left undefined ("READ statement
/// notes" of the Enterprise COBOL 6.4 Language Reference) is the error where the command takes them;
/// with LENGTH exactly that many bytes are sent, and checked. The command forgets no marks in
/// advance: INTO gets only as many bytes as the item read has, and nothing at all after QIDERR,
/// ITEMERR or NOTFND, so the rest keeps its marks; SET and LENGTH define what they get.
#[test]
fn undefined_bytes_sent_by_cics_commands() {
    let folder = std::env::temp_dir().join(format!("cobaltite-cics-{}-undefined-sent", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let main = |procedure: &str| {
        let procedure = procedure.replace("CICS{", "EXEC CICS ").replace('}', " END-EXEC");
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO '{}/f' FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F RECORD VARYING FROM 1 TO 8 DEPENDING ON L.\n01 R PIC X(6).\n01 FR. 05 FR-A PIC X(3). 05 FR-B PIC X(3).\n01 T. 05 E PIC XX OCCURS 3.\n01 PR. 05 PP POINTER.\n\
             WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 9.\n01 W PIC X(4) VALUE 'four'.\n01 X6 PIC X(6) VALUE 'sixsix'.\n01 N PIC S9(4) COMP.\n01 RC PIC S9(8) COMP.\n01 K PIC XX.\n01 MAPO. 05 FLD PIC X(6).\n01 MAPF. 05 FILLER PIC X(3). 05 FO PIC X(3).\nLINKAGE SECTION.\n01 LV PIC X(4).\n\
             PROCEDURE DIVISION.\nOPEN OUTPUT F MOVE 'ABC' TO R MOVE 3 TO L WRITE R CLOSE F OPEN INPUT F READ F.\n{procedure}\nEND PROGRAM P.\n",
            folder.display()
        )
    };
    let toml = "other-files = 'environment'\n[cics]\nts = []\ntd = [{ name = 'CSSL', records = [] }]";
    let undefined = cobaltite_ir::undefined::message("R", "F");
    for (procedure, shown) in [
        ("CICS{WRITEQ TS QUEUE('Q') FROM(R)}. DISPLAY 'no'.", ""),
        ("CICS{WRITEQ TD QUEUE('CSSL') FROM(R)}. DISPLAY 'no'.", ""),
        ("CICS{START TRANSID('T') FROM(R)}. DISPLAY 'no'.", ""),
        ("CICS{PUT CONTAINER('C') CHANNEL('H') FROM(R)}. DISPLAY 'no'.", ""),
        ("CICS{RETURN TRANSID('T') COMMAREA(R)}.", ""),
        ("CICS{WRITEQ TS QUEUE('Q') FROM(W)}. DISPLAY R(1:3) '|'. DISPLAY R.", "EXEC CICS WRITEQ TS QUEUE('Q') FROM('four')\nABC|\n"),
    ] {
        let (out, result, _) = outcome(toml, &main(procedure));
        assert_eq!((out.as_str(), result), (shown, Err(undefined.clone())), "{procedure}");
    }
    // INTO is received, not checked; READQ puts the 4 bytes of the item there, and the rest of R keeps its marks.
    let read = "CICS{WRITEQ TS QUEUE('Q') FROM(W)}. MOVE 6 TO N. CICS{READQ TS QUEUE('Q') INTO(R) LENGTH(N) ITEM(1)}.";
    let (out, result, _) = outcome(toml, &main(&format!("{read} DISPLAY R(1:4) '|'. DISPLAY R.")));
    assert!(out.ends_with("four|\n") && result == Err(undefined.clone()), "{out}{result:?}");
    // An item as long as R defines all of it.
    let read = "CICS{WRITEQ TS QUEUE('Q') FROM(X6)}. MOVE 6 TO N. CICS{READQ TS QUEUE('Q') INTO(R) LENGTH(N) ITEM(1)}.";
    let (out, result, _) = outcome(toml, &main(&format!("{read} DISPLAY R '|'. CICS{{RETURN}}.")));
    assert!(out.ends_with("sixsix|\n") && result.is_ok(), "{out}{result:?}");
    // QIDERR puts nothing into INTO.
    let read = "MOVE 6 TO N. CICS{READQ TS QUEUE('NONE') INTO(R) LENGTH(N) ITEM(1) RESP(RC)}.";
    let (out, result, _) = outcome(toml, &main(&format!("{read} DISPLAY 'rc'. DISPLAY R.")));
    assert!(out.ends_with("rc\n") && result == Err(undefined.clone()), "{out}{result:?}");
    // LENGTH 3 sends the 3 bytes which the record has; LENGTH 4 one which READ left undefined.
    let (out, result, _) = outcome(toml, &main("MOVE 3 TO N. CICS{WRITEQ TS QUEUE('Q') FROM(R) LENGTH(N)}. DISPLAY 'ok'. CICS{RETURN}."));
    assert!(out.ends_with("ok\n") && result.is_ok(), "{out}{result:?}");
    let (out, result, _) = outcome(toml, &main("MOVE 4 TO N. CICS{WRITEQ TS QUEUE('Q') FROM(R) LENGTH(N)}. DISPLAY 'ok'."));
    assert!(!out.contains("ok") && result == Err(undefined.clone()), "{out}{result:?}");
    // Exactly the bytes sent are checked, where CICS takes them: LENGTH and FROMLENGTH can go on
    // past the item to the end of its record (FROM of WRITEQ TS, "the data to be written to
    // temporary storage", p. 864), and a subscript or reference modification moves them.
    let of = |name: &str| cobaltite_ir::undefined::message(name, "F");
    for (procedure, refused) in [
        ("MOVE 6 TO N. CICS{WRITEQ TS QUEUE('Q') FROM(FR-A) LENGTH(N)}. DISPLAY 'ok'.", Some("FR-A")),
        ("MOVE 3 TO N. CICS{WRITEQ TS QUEUE('Q') FROM(FR-A) LENGTH(N)}. DISPLAY 'ok'.", None),
        ("MOVE 4 TO N. CICS{WRITEQ TS QUEUE('Q') FROM(R(1:2)) LENGTH(N)}. DISPLAY 'ok'.", Some("R")),
        ("MOVE 2 TO N. CICS{WRITEQ TS QUEUE('Q') FROM(R(2:1)) LENGTH(N)}. DISPLAY 'ok'.", None),
        ("MOVE 2 TO N. CICS{WRITEQ TS QUEUE('Q') FROM(E(2)) LENGTH(N)}. DISPLAY 'ok'.", Some("E")),
        ("MOVE 3 TO N. CICS{WRITEQ TS QUEUE('Q') FROM(E(1)) LENGTH(N)}. DISPLAY 'ok'.", None),
        ("CICS{WRITEQ TS QUEUE('Q') FROM(E(2))}. DISPLAY 'ok'.", Some("E")),
    ] {
        let (out, result, _) = outcome(toml, &main(&format!("{procedure} CICS{{RETURN}}.")));
        match refused {
            Some(name) => assert!(!out.contains("ok") && result == Err(of(name)), "{procedure}\n{out}{result:?}"),
            None => assert!(out.ends_with("ok\n") && result.is_ok(), "{procedure}\n{out}{result:?}"),
        }
    }
    let web = "other-files = 'environment'\n[cics]\nts = []\n[cics.web]\nmethod = 'GET'\npath = '/'\nversion = 'HTTP/1.0'\nscheme = 'http'\nhost = '10.0.0.1'\nport = 8080\n";
    let (out, result, _) = outcome(web, &main("CICS{WEB SEND FROM(FR-A) FROMLENGTH(6) MEDIATYPE('text/plain')}. DISPLAY 'ok'."));
    assert!(!out.contains("ok") && result == Err(of("FR-A")), "{out}{result:?}");
    let (out, result, _) = outcome(web, &main("CICS{WEB SEND FROM(FR-A) FROMLENGTH(3) MEDIATYPE('text/plain')}. DISPLAY 'ok'. CICS{RETURN}."));
    assert!(out.contains("ok\n") && result.is_ok(), "{out}{result:?}");
    // ITEMERR puts nothing into INTO: "The item number that is specified is invalid" (READQ TS,
    // p. 483).
    let read = "CICS{WRITEQ TS QUEUE('Q') FROM(W)}. MOVE 6 TO N. CICS{READQ TS QUEUE('Q') INTO(R) LENGTH(N) ITEM(2) RESP(RC)}.";
    let (out, result, _) = outcome(toml, &main(&format!("{read} DISPLAY RC. DISPLAY R.")));
    assert!(out.ends_with("+00000026\n") && result == Err(undefined.clone()), "{out}{result:?}");
    // NOTFND puts nothing into INTO either: "An attempt to retrieve a record based on the search
    // argument provided is unsuccessful" (READ, p. 454). A record which is found fills all of it.
    let file = "other-files = 'environment'\n[cics]\nts = []\n[[cics.files]]\nname = 'CUST'\nkey = { start = 1, length = 2 }\nrecord-length = 6\nrecords = ['01aaaa']\n";
    let read = |key: &str| format!("MOVE '{key}' TO K. CICS{{READ FILE('CUST') INTO(R) RIDFLD(K) RESP(RC)}}. DISPLAY RC.");
    let (out, result, _) = outcome(file, &main(&format!("{} DISPLAY R.", read("99"))));
    assert!(out.ends_with("+00000013\n") && result == Err(undefined.clone()), "{out}{result:?}");
    let (out, result, _) = outcome(file, &main(&format!("{} DISPLAY R '|'. CICS{{RETURN}}.", read("01"))));
    assert!(out.ends_with("+00000000\n01aaaa|\n") && result.is_ok(), "{out}{result:?}");
    // SEND MAP sends the fields of its symbolic map, which a MOVE of R filled with undefined bytes.
    let (out, result, _) = outcome(toml, &main("MOVE R TO MAPO. CICS{SEND MAP('M') FROM(MAPO)}. DISPLAY 'no'."));
    assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.starts_with("MAPO") && e.contains("READ left it undefined")), "{out}{result:?}");
    let (out, result, _) = outcome(toml, &main("MOVE R(1:3) TO MAPO. CICS{SEND MAP('M') FROM(MAPO)}. DISPLAY 'ok'. CICS{RETURN}."));
    assert!(out.ends_with("ok\n") && result.is_ok(), "{out}{result:?}");
    // Only the named fields of the symbolic map are sent, not FILLER (FROM "specifies the data area
    // containing the data to be processed", dfhp4_sendmap; fields with LOW-VALUES are not sent
    // either, `cics.md` "What is written"): a FILLER prefix with bytes which READ left undefined
    // is not sent, so not refused. WRITEQ TS sends all of the record and is refused, which shows
    // that the prefix is undefined.
    let filler = "MOVE R(4:3) TO MAPF(1:3). MOVE 'xyz' TO FO.";
    let (out, result, _) = outcome(toml, &main(&format!("{filler} CICS{{WRITEQ TS QUEUE('Q') FROM(MAPF)}}. DISPLAY 'no'.")));
    assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.starts_with("MAPF") && e.contains("READ left it undefined")), "{out}{result:?}");
    let (out, result, _) = outcome(toml, &main(&format!("{filler} CICS{{SEND MAP('M') FROM(MAPF)}}. DISPLAY 'ok'. CICS{{RETURN}}.")));
    assert!(out.contains("\n    FO = 'xyz'\n") && out.ends_with("ok\n") && result.is_ok(), "{out}{result:?}");
    // A named field with undefined bytes after a defined FILLER is still refused.
    let (out, result, _) = outcome(toml, &main("MOVE 'abc' TO MAPF(1:3). MOVE R(4:3) TO FO. CICS{SEND MAP('M') FROM(MAPF)}. DISPLAY 'no'."));
    assert!(out.is_empty() && result.as_ref().is_err_and(|e| e.starts_with("MAPF") && e.contains("READ left it undefined")), "{out}{result:?}");
    // SET puts an address into the pointer, which is then defined, as the bytes which INTO gets.
    let read = "CICS{WRITEQ TS QUEUE('Q') FROM(W)}. CICS{READQ TS QUEUE('Q') SET(PP) LENGTH(N) ITEM(1)}.";
    let (out, result, _) = outcome(toml, &main(&format!("{read} SET ADDRESS OF LV TO PP. DISPLAY LV '|'. CICS{{RETURN}}.")));
    assert!(out.ends_with("four|\n") && result.is_ok(), "{out}{result:?}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The default action of a condition which nothing handles, where the pages give it: "ignore the
/// condition" for OVERFLOW, SIGNAL, SESSBUSY and SYSBUSY, and "return control to the application program"
/// for RTEFAIL and RTESOME (API reference of CICS TS 5.3, SC34-7402-00; CICS/MVS 2.1.2 SC33-0512-1, 1991,
/// pp. 218 and 262); the abends AEIH of ENDINPT and AEYY of NOTALLOC (CICS/MVS 2.1.2 Messages and Codes,
/// SC33-0514-2, 1991, p. 232). A condition whose default no page gives is the point UCI010.
#[test]
fn default_actions_of_conditions_sc33_0514_2() {
    let forced = |condition: &str| format!("{FILE}[[cics.conditions]]\ncommand = \"READ FILE('CUST') ...\"\ncondition = '{condition}'\nresp2 = 0\n");
    let read = "MOVE '01' TO K. CICS{READ FILE('CUST') INTO(REC) RIDFLD(K)}. DISPLAY 'on'.";
    for condition in ["OVERFLOW", "SIGNAL", "SESSBUSY", "SYSBUSY", "RTEFAIL", "RTESOME"] {
        check(&forced(condition), read, "on\n");
    }
    fails(&forced("ENDINPT"), read, "the task ends with the abend AEIH");
    fails(&forced("NOTALLOC"), read, "the task ends with the abend AEYY");
    point(fails(&forced("NOSTG"), read, "not supported: NOSTG after"), "UCI010");
}

/// Points of CICS which no manual settles, which the other tests do not reach (docs/unspecified-behaviour.md,
/// `crates/cobaltite-rules/unspecified/cics.toml`): GET CONTAINER with BYTEOFFSET and too little room
/// (dfhp4_getcontainer, UCI009), and two of the macros of a mapset (DFHMDF, dfhp473; BMSCH1083W of
/// Enterprise Developer): a character in columns 71 and 72 (UCI001), INITIAL cut by LENGTH (UCI002).
#[test]
fn points_no_manual_settles_dfhp473() {
    point(fails("[cics]", "CICS{PUT CONTAINER('B') CHANNEL('X') FROM('abcd') DATATYPE(DFHVALUE(BIT))}. MOVE 2 TO R.
        CICS{GET CONTAINER('B') CHANNEL('X') INTO(K) BYTEOFFSET(1) FLENGTH(R)}.", "BYTEOFFSET leaves more than there is room for"), "UCI009");
    let mapset = |field: &str| format!("format = 1\n[cics.mapsets.S]\nsource = '''\nS        DFHMSD TYPE=MAP\nM1       DFHMDI SIZE=(2,80)\n{field}\nS        DFHMSD TYPE=FINAL\n'''\n");
    let parsed = |toml: String| Description::parse(&toml, "in.toml", Path::new("")).map(|_| ()).unwrap_err().to_string();
    let error = parsed(mapset("A        DFHMDF POS=(1,1),LENGTH=4,INITIAL='日本'"));
    assert!(error.contains("LENGTH=4 cuts a character of INITIAL in two"), "{error}");
    point(error, "UCI002");
    let line = format!("{:<70}é", "A        DFHMDF POS=(1,1),LENGTH=6,INITIAL='abcdef'");
    let error = parsed(mapset(&format!("{line}\n               X")));
    assert!(error.contains("is in columns 71 and 72"), "{error}");
    point(error, "UCI001");
    // A mapset in ISO-2022-JP, whose kanji are bytes of ASCII after ESC $ B (WHATWG Encoding Standard 12.2.1): ESC ( B
    // after 11 kanji is in columns 72 to 74 (UCI001); LENGTH=5 keeps ESC $ B and 日 of '日本' without the ESC ( B
    // which ends them (UCI002).
    let iso = |field: &str| mapset(field).replace("\n'''\n", "\n'''\nencoding = 'ISO-2022-JP'\n");
    let error = parsed(iso(&format!("A        DFHMDF POS=(1,1),LENGTH=40,INITIAL='a{}'", "日".repeat(11))));
    assert!(error.contains("the escape sequence X'1B2842' is in column 72"), "{error}");
    point(error, "UCI001");
    let error = parsed(iso("A        DFHMDF POS=(1,1),LENGTH=5,INITIAL='日本'"));
    assert!(error.contains("LENGTH=5 cuts INITIAL after the escape sequence X'1B2442', before the ESC ( B"), "{error}");
    point(error, "UCI002");
}

/// FROM, INTO and COMMAREA without LENGTH: the length is that of the LENGTH special register (CICS/MVS 2.1.2 Application Programmer's
/// Reference, SC33-0512-1, p. 26; "the present length", HRLHLHCLANU020), so a group with OCCURS DEPENDING ON has the bytes by the number of
/// before the command, also as a receiver.
#[test]
fn groups_with_occurs_depending_on_without_length_sc33_0512_1_p_26_hrlhlhclanu020() {
    let data = "01 R PIC S9(8) COMP. 01 L PIC S9(4) COMP. 01 REC PIC X(8).\n01 G. 05 N PIC 9. 05 E PIC X OCCURS 1 TO 7 DEPENDING ON N.";
    let main = "MOVE '7zzzzzzz' TO G. MOVE 2 TO N. CICS{WRITEQ TS QUEUE('NEW') FROM(G)}.
        MOVE 8 TO L. CICS{READQ TS QUEUE('NEW') INTO(REC) LENGTH(L)}. DISPLAY L REC(1:3).
        CICS{READQ TS QUEUE('OLD') INTO(G) RESP(R)}. IF R = 22 DISPLAY 'LENGERR' END-IF. MOVE 7 TO N. DISPLAY G.
        MOVE 2 TO N. CICS{LINK PROGRAM('Q') COMMAREA(G)}. MOVE 7 TO N. DISPLAY G. CICS{RETURN}.";
    let sub = program("Q", "01 X PIC X.", "01 DFHCOMMAREA. 05 CB PIC X(3).", "DISPLAY EIBCALEN CB. CICS{RETURN}.");
    let source = format!("{}END PROGRAM P.\n{sub}END PROGRAM Q.\n", program("P", data, "", main));
    check_all("[cics]\nts = [{ name = 'OLD', items = ['5ABCDE'] }]", &source, "EXEC CICS WRITEQ TS QUEUE('NEW') FROM('2zz')\n+00032zz\nLENGERR\n7ABzzzzz\n+00032AB\n7ABzzzzz\n");
}

/// [MF] DFHCOMMAREA described with one byte: `DFHCOMMAREA(1:EIBCALEN)` is the COMMAREA which the program got, and what is behind that
/// ends the run (HRLHLHEXAM04, HRLHLHCLANU045F005).
#[test]
fn dfhcommarea_with_the_length_of_eibcalen_hrlhlhexam04() {
    let toml = "[cics]\ncommarea = { value = 'abcdefgh' }";
    let run = |procedure: &str| {
        let source = program("P", "01 N PIC S9(4) COMP-5.", "01 DFHCOMMAREA PIC X.", procedure);
        let (out, result, _) = outcome_of(toml, &lowered_as(&source, cobaltite_semantics::Dialect::MicroFocus).unwrap_or_else(|e| panic!("{e:?}")));
        (out, result)
    };
    let all = "DISPLAY DFHCOMMAREA(1:EIBCALEN).";
    assert_eq!(run(&format!("{all} CICS{{RETURN}}.")), ("abcdefgh\n".to_string(), Ok(0)));
    let (out, result) = run(&format!("{all} COMPUTE N = EIBCALEN + 1. DISPLAY DFHCOMMAREA(1:N). CICS{{RETURN}}."));
    assert_eq!(out, "abcdefgh\n");
    assert!(result.as_ref().is_err_and(|e| e.contains("DFHCOMMAREA goes up to byte 9, but the program was called with something of 8 bytes")), "{result:?}");
}

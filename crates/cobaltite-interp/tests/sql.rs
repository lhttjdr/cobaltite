//! EXEC SQL in the interpreter. The tests are in `sql/cases.rs`, which the translation to Java
//! runs as well (crates/cobaltite-java/tests/sql.rs).

/// Every program of `sql/cases.rs` is run by it: here only with the interpreter.
fn ran(models: &[cobaltite_semantics::Model], utf8: bool, description: Option<&str>) -> (String, Result<i32, String>, Option<cobaltite_interp::Described>) {
    interpreted(models, utf8, description)
}

include!("sql/cases.rs");

/// UCA040 with `unguaranteed`: the routine of SQLLIB does its work, and the item after RETURNING keeps its value, with the
/// warning (HRLHLHPDF804; Pro*COBOL Programmer's Guide 10.2, A-2). That of Java is in sql.rs of cobaltite-java.
#[test]
fn returning_of_a_call_of_sqllib_accepted_uca040_hrlhlhpdf804_a_2() {
    let source = sqllib_returning("\"SQLPRC\" USING LEN PRECISION SCALE RETURNING R");
    let (out, result, _) = with_unspecified("UCA040=unguaranteed", || outcome_with("", &source, Some(OracleOptions::default())));
    assert_eq!((out.as_str(), result), ("start\n+000000007 0007\n", Ok(0)));
    let reached: Vec<(String, u64)> = cobaltite_interp::reached().reached.into_iter().map(|r| (r.notice.code, r.count)).collect();
    assert_eq!(reached, [("UCA040".to_string(), 1)]);
}

/// What a program of [`connected`] does, whose SQLERRD(5) is not known, with more of the description of the input. The
/// statements of these tests are not translated to Java, so they are here and not in `sql/cases.rs`.
fn after_connect(toml: &str, source: &str, micro_focus: bool) -> (String, Result<i32, String>) {
    MICRO_FOCUS.with(|m| m.set(micro_focus));
    let (out, result, _) = outcome_for(&format!("other-sql = {{ sqlcode = 0 }}\n{toml}"), source, true);
    MICRO_FOCUS.with(|m| m.set(false));
    (out, result)
}

/// The program ends at a statement which reads `name`, in which SQLERRD(5) is, before the statement does anything.
#[track_caller]
fn ends_at(ran: (String, Result<i32, String>), before: &str, name: &str, statement: &str) {
    let (out, result) = ran;
    let e = result.expect_err(statement);
    assert_eq!(out, before, "{statement}: {e}");
    assert!(e.starts_with(&format!("{name} is used, but what is in it is not known")) && e.contains(&unspecified_text("USQ076", None)), "{statement}: {e}");
}

/// DISPLAY and ACCEPT on the screen (HRLHLHPDF801 and HRLHLHPDF80D of Micro Focus), and the environment, after a statement
/// which leaves SQLERRD(5) not known (USQ076, Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7): only an item which they show
/// or read ends the program.
#[test]
fn screens_after_sqlerrd5_not_known_8_3_3_4_usq076() {
    let data = "01 F PIC X(3) VALUE 'abc'. 01 LN PIC 99 VALUE 2.";
    let program = |procedure: &str| connected("", data, procedure);
    let toml = "keys = ['xyz{Enter}']\nenvironment = { EV = 'value' }";
    let shown = "DISPLAY 'NAME' AT 0101 F AT LINE LN COLUMN 1. ACCEPT F AT 0201. DISPLAY F UPON CONSOLE.
        DISPLAY 'EV' UPON ENVIRONMENT-NAME. ACCEPT F FROM ENVIRONMENT-VALUE. DISPLAY F UPON CONSOLE.";
    let (out, result) = after_connect(toml, &program(shown), true);
    assert_eq!(result, Ok(0), "{out}");
    assert!(out.contains("xyz") && out.contains("val"), "{out}");
    for statement in ["DISPLAY SAVED-ALL AT 0101.", "ACCEPT SAVED-ALL AT 0101."] {
        let (_, result) = after_connect(toml, &program(statement), true);
        let e = result.expect_err(statement);
        assert!(e.starts_with("SAVED-ALL is used, but what is in it is not known") && e.contains(&unspecified_text("USQ076", None)), "{statement}: {e}");
    }
    let name = "DISPLAY SAVED-ALL UPON ENVIRONMENT-NAME. DISPLAY 'NO'.";
    ends_at(after_connect(toml, &program(name), true), "B\n", "SAVED-ALL", name);
    // ACCEPT ended by Enter puts all of CRT STATUS (HRLHLHPDF205), so it is not read.
    let status = connected(
        "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\nCRT STATUS IS KS.\n",
        "01 F PIC X(3) VALUE 'abc'. 01 KS. 05 K1 PIC 9. 05 K2 PIC 99 COMP-X. 05 K3 PIC 99 COMP-X.",
        "MOVE SAVED(93:3) TO KS. ACCEPT F AT 0201. DISPLAY 'K' K1 UPON CONSOLE.",
    );
    let (out, result) = after_connect(toml, &status, true);
    assert_eq!(result, Ok(0), "{out}");
    assert!(out.contains("K0\n"), "{out}");
}

/// EXEC CICS after a statement which leaves SQLERRD(5) not known (USQ076, Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7):
/// FROM of SEND TEXT and WRITEQ TS and COMMAREA of RETURN send the bytes of their item (CICS TS 5.3 Application Programming
/// Reference, SC34-7402-00), so only that item counts. A program which LINK or XCTL starts gets the COMMAREA with what is not
/// known of it, and ends where it looks at that; for one which the description gives, the bytes which LENGTH passes have to be
/// known. So do the fields of a map, and what the CWA and LOAD with HOLD have for the next task.
#[test]
fn exec_cics_after_sqlerrd5_not_known_8_3_3_4_usq076() {
    let cics = |procedure: &str| procedure.replace("CICS{", "EXEC CICS ").replace('}', " END-EXEC");
    let data = "01 F PIC X(3) VALUE 'abc'. 01 P1 POINTER.";
    let linkage = |source: String| source.replacen("PROCEDURE DIVISION.", "LINKAGE SECTION.\n01 CW PIC X(4).\nPROCEDURE DIVISION.", 1);
    let program = |procedure: &str| linkage(connected("", data, &cics(procedure)));
    let toml = "[cics]\nts = []\n[cics.assign]\nCWALENG = 4\n[cics.load]\nTABLE1 = 'abcdef'\n[cics.transactions]\nCU12 = 'Q'";
    let run = |procedure: &str| after_connect(toml, &program(procedure), false);
    let goes_on = "CICS{SEND TEXT FROM(F)}. CICS{WRITEQ TS QUEUE('A') FROM(F)}. CICS{READQ TS QUEUE('A') INTO(SAVED-ALL) ITEM(1)}. DISPLAY SAVED-ALL(1:3).
        CICS{RETURN TRANSID('CU02') COMMAREA(F)}.";
    let (out, result) = run(goes_on);
    assert_eq!((out.as_str(), result), ("B\nEXEC CICS SEND TEXT FROM('abc')\nEXEC CICS WRITEQ TS QUEUE('A') FROM('abc')\nabc\nEXEC CICS RETURN TRANSID('CU02') COMMAREA('abc')\n", Ok(0)));
    for statement in ["CICS{SEND TEXT FROM(SAVED)}.", "CICS{WRITEQ TS QUEUE('A') FROM(SAVED)}.", "CICS{RETURN TRANSID('CU02') COMMAREA(SAVED)}."] {
        ends_at(run(statement), "B\n", "SAVED", statement);
    }
    ends_at(run("CICS{RETURN TRANSID('CU02') COMMAREA(SQLCA)}."), "B\n", "SQLCA", "RETURN COMMAREA(SQLCA)");
    // The program which gets the COMMAREA.
    let two = |main: &str, look: &str| {
        let other = cics(&format!("DISPLAY {look}. CICS{{RETURN}}."));
        format!(
            "{}END PROGRAM P.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nDATA DIVISION.\nLINKAGE SECTION.\n01 DFHCOMMAREA. 05 CB PIC X(92). 05 CR PIC X(4).\nPROCEDURE DIVISION.\nDISPLAY 'Q'. {other}\nEND PROGRAM Q.\n",
            program(main)
        )
    };
    for main in ["CICS{LINK PROGRAM('Q') COMMAREA(SAVED)}. CICS{RETURN}.", "CICS{XCTL PROGRAM('Q') COMMAREA(SAVED)}."] {
        assert_eq!(after_connect(toml, &two(main, "EIBCALEN"), false), ("B\nQ\n+0106\n".to_string(), Ok(0)), "{main}");
        ends_at(after_connect(toml, &two(main, "CR"), false), "B\nQ\n", "CR", main);
    }
    let kept = "CICS{ADDRESS CWA(P1)}. SET ADDRESS OF CW TO P1. MOVE SAVED(93:4) TO CW. CICS{START TRANSID('CU12')}. CICS{RETURN}.";
    ends_at(after_connect(toml, &two(kept, "'NO'"), false), "B\nEXEC CICS START TRANSID('CU12')\n", "the CWA", kept);
    let held = "CICS{LOAD PROGRAM('TABLE1') SET(P1) HOLD}. SET ADDRESS OF CW TO P1. MOVE SAVED(93:4) TO CW. CICS{START TRANSID('CU12')}. CICS{RETURN}.";
    ends_at(after_connect(toml, &two(held, "'NO'"), false), "B\nEXEC CICS START TRANSID('CU12')\n", "what LOAD loaded of TABLE1", held);
    // Without HOLD, and without a next task, nothing is kept.
    let gone = held.replace(" HOLD}", "}");
    assert_eq!(after_connect(toml, &two(&gone, "'Q'"), false), ("B\nEXEC CICS START TRANSID('CU12')\nQ\nQ\n".to_string(), Ok(0)));
    let last = held.replace("CICS{START TRANSID('CU12')}. ", "");
    assert_eq!(after_connect(toml, &two(&last, "'NO'"), false), ("B\n".to_string(), Ok(0)));
    // A program which the description gives.
    let described = |link: &str| {
        let data = "01 CG. 05 CF PIC X(3) VALUE 'abc'. 05 CN PIC X(4).";
        let procedure = cics(&format!("MOVE SAVED(93:4) TO CN. CICS{{LINK PROGRAM('SUBR') COMMAREA(CG){link}}}. DISPLAY CF. CICS{{RETURN}}."));
        after_connect("[cics]\n[[calls]]\nprogram = 'SUBR'\n[calls.sets]\nCF = 'set'", &connected("", data, &procedure), false)
    };
    assert_eq!(described(" LENGTH(3)"), ("B\nset\n".to_string(), Ok(0)));
    ends_at(described(""), "B\n", "CG", "LINK COMMAREA(CG)");
    // The fields of a map.
    let map = |field: &str| {
        let data = "01 M1O. 02 FILLER PIC X(15). 02 NAMEO PIC X(5). 02 FILLER PIC X(3). 02 TOWNO PIC X(4).";
        let procedure = cics(&format!("MOVE LOW-VALUES TO M1O. MOVE 'who' TO NAMEO. {field} CICS{{SEND MAP('M1') MAPSET('S')}}. CICS{{RETURN}}."));
        after_connect("[cics]", &connected("", data, &procedure), false)
    };
    assert_eq!(map(""), ("B\nEXEC CICS SEND MAP('M1') MAPSET('S')\n    NAMEO = 'who  '\n".to_string(), Ok(0)));
    ends_at(map("MOVE SAVED(93:4) TO TOWNO."), "B\n", "TOWNO", "SEND MAP");
}

/// EXEC DLI after a statement which leaves SQLERRD(5) not known (USQ076, Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7):
/// FROM of LOG is sent and INTO is received, the length of a segment of variable length is in the first two bytes of FROM of
/// ISRT and REPL, and XRST reads ID ("EXEC DLI commands" of IMS Application Programming APIs).
#[test]
fn exec_dli_after_sqlerrd5_not_known_8_3_3_4_usq076() {
    let toml = "[ims]\n[[ims.pcbs]]\ntype = 'io'\n[[ims.pcbs]]\ntype = 'db'\nname = 'SHOP'\ndatabase = 'SHOPDB'\nprocopt = 'AP'\n[[ims.databases]]\nname = 'SHOPDB'\n\
        organization = 'HIDAM'\nsegments = [{ name = 'CUST', length = 10, key = { name = 'CUSTNO', start = 1, length = 3 } }]\nrecords = [['CUST', '001ALICE  ']]";
    let run = |procedure: &str| {
        let procedure = procedure.replace("DLI{", "EXEC DLI ").replace('}', " END-EXEC");
        after_connect(toml, &connected("", "01 F PIC X(3) VALUE 'abc'.", &procedure), false)
    };
    let (out, result) = run("DLI{LOG FROM(F)}. DLI{GU USING PCB(2) SEGMENT(CUST) WHERE(CUSTNO = '001') INTO(SAVED-ALL)}. DISPLAY SAVED-ALL(1:8). GOBACK.");
    assert_eq!((out.as_str(), result), ("B\nDL/I LOG 'abc'\n001ALICE\n", Ok(0)));
    ends_at(run("DLI{LOG FROM(SAVED)}. GOBACK."), "B\n", "SAVED", "LOG FROM(SAVED)");
    // SV has the length of the segment NOTE, with what is not known, in which the number 0 is.
    let toml = "[ims]\n[[ims.pcbs]]\ntype = 'io'\n[[ims.pcbs]]\ntype = 'db'\nname = 'SHOP'\ndatabase = 'SHOPDB'\nprocopt = 'AP'\n[[ims.databases]]\nname = 'SHOPDB'\n\
        organization = 'HIDAM'\nsegments = [{ name = 'NOTE', length = [4, 20], key = { name = 'NO', start = 3, length = 2 } }]\nrecords = []";
    let run = |first: &str, procedure: &str| {
        let procedure = format!("{first} TO SV-L. {procedure} DISPLAY 'NEXT'. GOBACK.").replace("DLI{", "EXEC DLI ").replace('}', " END-EXEC");
        after_connect(toml, &connected("", "01 SV. 05 SV-L PIC X(4). 05 SV-D PIC X(16) VALUE 'text'.", &procedure), false)
    };
    let insert = "DLI{ISRT USING PCB(2) SEGMENT(NOTE) FROM(SV)}.";
    let (out, result) = run("MOVE X'00083031'", insert);
    assert!(out.starts_with("B\nNEXT\n") && result == Ok(0), "{out} {result:?}");
    for statement in [insert, "DLI{REPL USING PCB(2) SEGMENT(NOTE) FROM(SV)}.", "DLI{XRST ID(SV)}."] {
        ends_at(run("MOVE SAVED(93:4)", statement), "B\n", "SV", statement);
    }
    assert_eq!(run("MOVE SPACES", "MOVE SPACES TO SV-D. DLI{XRST ID(SV)}."), ("B\nNEXT\n".to_string(), Ok(0)));
}

/// "copy" of an object written in COBOL, "Return a shallow copy of the receiver" (clbase03 of the class library of Micro
/// Focus): what a statement left not known in its data (USQ076, Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7) is not known
/// of the copy. Java refuses the copy of an object with a group.
#[test]
fn copy_of_an_object_after_sqlerrd5_not_known_8_3_3_4_usq076() {
    let method = |name: &str, statements: &str| format!("METHOD-ID. \"{name}\".\nPROCEDURE DIVISION.\n{statements}\n    EXIT METHOD.\nEND METHOD \"{name}\".\n");
    let class = format!(
        "CLASS-ID. Account INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\"\n    Base IS CLASS \"base\".\n\
         OBJECT.\nOBJECT-STORAGE SECTION.\n01 OWN. 05 OWN-A PIC X VALUE \"a\". 05 OWN-N PIC X(4).\n{}{}{}END OBJECT.\nEND CLASS Account.\n",
        method("take", "CALL \"GIVE\" USING OWN-N"),
        method("first", "DISPLAY OWN-A"),
        method("show", "DISPLAY OWN-N"),
    );
    let give = connected("", "", "MOVE SAVED(93:4) TO L. EXIT PROGRAM.")
        .replacen("PROGRAM-ID. P.", "PROGRAM-ID. GIVE.", 1)
        .replacen("PROCEDURE DIVISION.", "LINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION USING L.", 1);
    let run = |last: &str| {
        let main = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Account IS CLASS \"account\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A OBJECT REFERENCE.\n01 C OBJECT REFERENCE.\nPROCEDURE DIVISION.\n\
             INVOKE Account \"new\" RETURNING A\nINVOKE A \"take\"\nINVOKE A \"copy\" RETURNING C\nINVOKE C \"{last}\"\nSTOP RUN.\n"
        );
        MICRO_FOCUS.with(|m| m.set(true));
        let models = [&main, &class, &give].map(|s| model_with(s, Some(OracleOptions::default())));
        let (out, result, _) = ran(&models, true, Some(&description("other-sql = { sqlcode = 0 }")));
        MICRO_FOCUS.with(|m| m.set(false));
        (out, result)
    };
    assert_eq!(run("first"), ("B\na\n".to_string(), Ok(0)));
    ends_at(run("show"), "B\n", "OWN-N", "DISPLAY of the copy");
}

/// XML PARSE ("XML PARSE statement" of the Language Reference of Enterprise COBOL 6.4) and SORT with an INPUT PROCEDURE
/// after a statement which leaves SQLERRD(5) not known (USQ076, Pro*COBOL Programmer's Guide 19, 8.3.3.4, p. 8-7): the
/// document counts, and nothing of the program else.
#[test]
fn xml_parse_and_sort_after_sqlerrd5_not_known_8_3_3_4_usq076() {
    let parse = |document: &str| {
        let procedure = format!("M. XML PARSE {document} PROCESSING PROCEDURE X. DISPLAY 'END'. GOBACK.\nX. IF XML-EVENT = 'CONTENT-CHARACTERS' DISPLAY XML-TEXT.");
        after_connect("", &connected("", "01 D PIC X(8) VALUE '<A>b</A>'.", &procedure), false)
    };
    assert_eq!(parse("D"), ("B\nb\nEND\n".to_string(), Ok(0)));
    ends_at(parse("SAVED-ALL"), "B\n", "SAVED-ALL", "XML PARSE SAVED-ALL");
    let environment = "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT W ASSIGN TO 'W'.\n";
    let sort = "M. SORT W ASCENDING KEY WR INPUT PROCEDURE I1 OUTPUT PROCEDURE O1. DISPLAY 'END'. GOBACK.
        I1. MOVE 'b' TO WR. RELEASE WR. MOVE 'a' TO WR. RELEASE WR.
        O1. RETURN W AT END DISPLAY 'NONE' NOT AT END DISPLAY WR END-RETURN.";
    let source = connected(environment, "", sort).replacen("WORKING-STORAGE SECTION.", "FILE SECTION.\nSD W.\n01 WR PIC X.\nWORKING-STORAGE SECTION.", 1);
    assert_eq!(after_connect("other-files = 'environment'", &source, false), ("B\na\nEND\n".to_string(), Ok(0)));
}

/// [MF] What the SQL of a program uses of the rules which are only assumed, though no item of it is COMP-5 or a pointer: the letters of the name
/// which WHENEVER ... DO CALL calls (HRCDRHCDIR1R), and the order of the machine in the length field of EXEC SQL VAR (GUID-5EBBE48C), in a
/// descriptor of ANSI dynamic SQL, in the SQL TYPE items of OpenESQL with a length, and in the SQLCA of GEN-SQLCA (GUID-F3AFCCF2).
#[test]
fn unsettled_parts_of_the_run_rules_in_sql_guid_5ebbe48c_guid_f3afccf2() {
    const ORDER: &str = "run.byte-order";
    const NAMES: &str = "run.program-names";
    let used = |is_oracle: bool, data: &str, procedure: &str| -> Result<Vec<&str>, Vec<String>> {
        let (line, data) = if data.starts_with('$') { data.split_once('\n').unwrap() } else { ("", data) };
        let source = format!("{line}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n");
        let lower = || lowered_with(&source, is_oracle.then(|| OracleOptions { dynamic_ansi: procedure.contains("DESCRIPTOR"), ..Default::default() }));
        MICRO_FOCUS.with(|m| m.set(true));
        let programs = if is_oracle { lower() } else { open_esql(lower) };
        MICRO_FOCUS.with(|m| m.set(false));
        programs.map(|p| p[0].unsettled.iter().copied().collect())
    };
    let code = SQLCA.replace("COMP-5", "COMP");
    let mut wrong = Vec::new();
    let delete = "EXEC SQL DELETE FROM T END-EXEC.";
    for (is_oracle, data, procedure, expected) in [
        (true, code.clone(), delete.to_string(), &[][..]),
        (true, code.clone(), format!("EXEC SQL WHENEVER SQLERROR DO CALL \"SHOW\" END-EXEC. {delete}"), &[NAMES]),
        (true, format!("{code} 01 V PIC X(22). EXEC SQL VAR V IS VARCHAR(20) END-EXEC."), delete.into(), &[ORDER]),
        (true, format!("{code} 01 V PIC X(22). EXEC SQL VAR V IS STRING(22) END-EXEC."), delete.into(), &[]),
        (true, code.clone(), "EXEC SQL ALLOCATE DESCRIPTOR 'D' END-EXEC.".into(), &[ORDER]),
        (false, OPEN_ESQL_SQLCA.replace("COMP-5", "COMP"), delete.into(), &[]),
        (false, format!("{} 01 V SQL TYPE IS CHAR-VARYING(20).", OPEN_ESQL_SQLCA.replace("COMP-5", "COMP")), "EXEC SQL DELETE FROM T WHERE A = :V END-EXEC.".into(), &[ORDER]),
        (false, format!("{} 01 V SQL TYPE IS DATE.", OPEN_ESQL_SQLCA.replace("COMP-5", "COMP")), "EXEC SQL DELETE FROM T WHERE A = :V END-EXEC.".into(), &[]),
        (false, "$SET SQL(GEN-SQLCA)\n01 N PIC X.".into(), delete.into(), &[ORDER]),
    ] {
        let found = used(is_oracle, &data, &procedure);
        if found.as_deref() != Ok(expected) {
            wrong.push(format!("{data} {procedure}: {found:?}, not {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

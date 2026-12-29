/// Programs in which REF of SET DESCRIPTOR keeps the address of a host variable: "Reference semantics uses the addresses of your
/// host variables" (Pro*COBOL Developer's Guide 26, 10.4.1; Programmer's Guide 10.2, 10-6). The name of the row in
/// design/cases/procobol-statements.tsv, the source in fixed format, the description of the input after its format, what is
/// displayed, and part of the message with which the run ends, if it does. The tests of run and of Java (`cases.rs`) and of
/// compiled programs (apps/cobaltite-cli/tests/compile.rs) run them.
fn ref_data_programs() -> Vec<(&'static str, String, String, &'static str, Option<&'static str>)> {
    let sql = |text: &str| text.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC").replace("; ", "\n");
    // `lines` are separated by "; ".
    let program = |name: &str, data: &str, using: &str, body: &str| {
        let head = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 SQLCA.\n   05 SQLCODE PIC S9(9) COMP-5.\n\
            01 T1 PIC S9(9) COMP VALUE 1.\n01 L5 PIC S9(9) COMP VALUE 5.\n01 TWO PIC S9(9) COMP VALUE 2.\n01 E1 PIC -9(4).\n01 E2 PIC -9(4).\n{}", sql(data));
        let text = format!("{head}\nPROCEDURE DIVISION{using}.\n{}\nEND PROGRAM {name}.\n", sql(body));
        text.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let other = "other-sql = { sqlcode = 0 }\n";
    let one = format!("{other}[[sql]]\nstatement = \"SELECT X FROM T\"\nrows = [[\"new\"]]\n");
    let two = format!("{other}[[sql]]\nstatement = \"SELECT X FROM T\"\nrows = [[\"new\"], [\"next\"]]\n");
    let open = "SQL{ALLOCATE DESCRIPTOR 'O'}.; SQL{PREPARE S1 FROM 'SELECT X FROM T'}.; SQL{DECLARE C CURSOR FOR S1}.; SQL{OPEN C}.; SQL{SET DESCRIPTOR 'O' COUNT = 1}.";
    let typed = "SQL{SET DESCRIPTOR 'O' VALUE 1 TYPE = :T1,;   LENGTH = :L5}.";
    let by_ref = "SQL{SET DESCRIPTOR 'O' VALUE 1 REF DATA = :A,;   REF INDICATOR = :N}.";
    let fetch = "SQL{FETCH C INTO DESCRIPTOR 'O'}.";
    let items = "01 X PIC X(5) VALUE 'old'.; 01 I PIC S9(4) COMP VALUE 5.";
    let others = "01 Y PIC X(5) VALUE 'other'.; 01 J PIC S9(4) COMP VALUE 6.";
    let linkage = "LINKAGE SECTION.; 01 A PIC X(5).; 01 N PIC S9(4) COMP.";
    let gone = Some("whose storage is gone (CANCEL, or the end of the call which it was of)");
    // Numbers are displayed edited, which is the same with the rules of each dialect.
    let both = "MOVE I TO E1.; MOVE J TO E2.; DISPLAY X E1 ' ' Y E2.";
    let mut all = Vec::new();

    // The first CALL has the SET, the second one the FETCH, with other arguments.
    let main = program("M", &format!("{items}; {others}"), "", &format!("CALL 'B' USING X I.; CALL 'B' USING Y J.; {both}; STOP RUN."));
    let called = |second: &str| {
        program("B", &format!("01 CALLS PIC 9 VALUE 0.; {linkage}"), " USING A N",
            &format!("ADD 1 TO CALLS.; IF CALLS = 2 GO TO SECOND-CALL.; {open}; {typed}; {by_ref}; GOBACK.; SECOND-CALL.; {second} {fetch}; GOBACK."))
    };
    all.push(("PST-380", format!("{main}{}", called("")), one.clone(), "new   0000 other 0006\n", None));
    // The last SET counts.
    all.push(("PST-389", format!("{main}{}", called(&format!("{by_ref};"))), one.clone(), "old   0005 new   0000\n", None));

    // The called program has the SET, the caller the FETCH.
    let caller = |data: &str, call: &str, show: &str| program("M", data, "", &format!("{open}; {typed}; {call}; {fetch}; {show}; STOP RUN."));
    let sets = |set: &str| program("B", linkage, " USING A N", &format!("{set}; GOBACK."));
    all.push(("PST-381", caller(items, "CALL 'B' USING X I.", "MOVE I TO E1.; MOVE SQLCODE TO E2.; DISPLAY X E1 E2.") + &sets(by_ref), one.clone(), "new   0000 0000\n", None));
    let length = "SQL{SET DESCRIPTOR 'O' VALUE 1 REF DATA = :A,;   REF RETURNED_LENGTH = :N}.";
    all.push(("PST-382", caller(items, "CALL 'B' USING X I.", "MOVE I TO E1.; DISPLAY X E1.") + &sets(length), one.clone(), "new   0003\n", None));

    // What is sent is what the item has at the EXECUTE; DATA and INDICATOR without REF were copied at the SET.
    let insert = |set: &str| {
        program("M", &items.replace("'old'", "'first'"), "", "SQL{ALLOCATE DESCRIPTOR 'O'}.; SQL{PREPARE S1 FROM 'INSERT INTO T VALUES (:V)'}.; SQL{SET DESCRIPTOR 'O' COUNT = 1}.; SQL{SET DESCRIPTOR 'O' VALUE 1 TYPE = :T1,;   LENGTH = :L5}.;\
             MOVE 0 TO I.; CALL 'B' USING X I.; MOVE 'later' TO X.; SQL{EXECUTE S1 USING DESCRIPTOR 'O'}.; MOVE SQLCODE TO E1.; DISPLAY E1.; STOP RUN.")
            + &sets(set)
    };
    // Each value has an answer of its own, so that the display tells which was sent.
    let sent = format!("{other}[[sql]]\nstatement = \"INSERT INTO T VALUES (:V)\"\nwith = {{ V = \"later\" }}\nsqlcode = -1\n[[sql]]\nstatement = \"INSERT INTO T VALUES (:V)\"\nwith = {{ V = \"first\" }}\nsqlcode = -2\n");
    all.push(("PST-383", insert(by_ref), sent.clone(), "-0001\n", None));
    all.push(("PST-385", insert("SQL{SET DESCRIPTOR 'O' VALUE 1 DATA = :A,;   INDICATOR = :N}."), sent, "-0002\n", None));

    // SET ADDRESS OF does not move it.
    let moved = program("M", &format!("{items}; {others}; LINKAGE SECTION.; 01 A PIC X(5).; 01 N PIC S9(4) COMP."), "",
        &format!("SET ADDRESS OF A TO ADDRESS OF X.; SET ADDRESS OF N TO ADDRESS OF I.; {open}; {typed}; {by_ref}; SET ADDRESS OF A TO ADDRESS OF Y.; SET ADDRESS OF N TO ADDRESS OF J.; {fetch}; {both}; STOP RUN."));
    all.push(("PST-384", moved, one.clone(), "new   0000 other 0006\n", None));

    // Storage which is gone at the FETCH: the Local-Storage of a call which has ended, a program after CANCEL, a copy BY CONTENT.
    let own = |section: &str| {
        let data = if section.is_empty() { "01 A PIC X(5).; 01 N PIC S9(4) COMP.".to_string() } else { format!("{section}; 01 A PIC X(5).; 01 N PIC S9(4) COMP.") };
        program("B", &data, "", &format!("DISPLAY 'B'.; {by_ref}; GOBACK."))
    };
    all.push(("PST-386 local", caller(items, "CALL 'B'.", "DISPLAY 'NOT REFUSED'.") + &own("LOCAL-STORAGE SECTION."), one.clone(), "B\n", gone));
    all.push(("PST-386 cancel", caller(&format!("{items}; 01 PN PIC X VALUE 'B'."), "CALL PN.; CANCEL PN.", "DISPLAY 'NOT REFUSED'.") + &own(""), one.clone(), "B\n", gone));
    // CANCEL does nothing with the rules of IBM for a program which was only called statically (Enterprise COBOL 6.4 Language Reference, CANCEL).
    all.push(("PST-386 static", caller(items, "CALL 'B'.; CANCEL 'B'.", "MOVE SQLCODE TO E1.; DISPLAY E1.") + &own(""), one.clone(), "B\n 0000\n", None));
    all.push(("PST-386 content", caller(items, "CALL 'B' USING BY CONTENT X I.", "DISPLAY 'NOT REFUSED'.") + &sets(&format!("DISPLAY 'B'.; {by_ref}")), one.clone(), "B\n", gone));
    // The Working-Storage of the program called stays without a CANCEL, and what was copied at the SET is there after one.
    all.push(("PST-386 working", caller(items, "CALL 'B'.", "MOVE SQLCODE TO E1.; DISPLAY E1.") + &own(""), one.clone(), "B\n 0000\n", None));

    // Tables: a row in each element of those of the CALL.
    let tables = "01 XS.; 05 X PIC X(5) OCCURS 2 VALUE 'old'.; 01 IS2.; 05 I PIC S9(4) COMP OCCURS 2 VALUE 5.";
    let main = program("M", tables, "", &format!("{}; CALL 'B' USING XS IS2.; SQL{{FOR :TWO FETCH C INTO DESCRIPTOR 'O'}}.; MOVE I (1) TO E1.; MOVE I (2) TO E2.; DISPLAY X (1) E1 ' ' X (2) E2.; STOP RUN.",
        open.replace("SQL{ALLOCATE", "SQL{FOR :TWO ALLOCATE") + "; " + typed));
    let table_sets = program("B", "LINKAGE SECTION.; 01 AS1.; 05 A PIC X(5) OCCURS 2.; 01 NS.; 05 N PIC S9(4) COMP OCCURS 2.", " USING AS1 NS",
        "SQL{FOR :TWO SET DESCRIPTOR 'O' VALUE 1 REF DATA = :A,;   REF INDICATOR = :N}.; GOBACK.");
    all.push(("PST-387", main + &table_sets, two, "new   0000 next  0000\n", None));
    all
}

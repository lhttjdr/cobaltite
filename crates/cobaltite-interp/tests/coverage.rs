//! What coverage counts, and what it needs of the intermediate representation: the place in the
//! source of every statement and procedure, also in copybooks, with the COPY statements which
//! brought them in (docs/execution/coverage.md).

use cobaltite_ir::{Position, Probe, Program};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

/// The programs of a source in FREE format, with these copybooks in a folder of their own.
fn lowered(name: &str, source: &str, copybooks: &[(&str, &str)]) -> Vec<Program> {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for (file, text) in copybooks {
        std::fs::write(folder.join(file), text).unwrap();
    }
    let config = ParserConfig { format: SourceFormat::FREE, preprocessing: true, copybook_paths: vec![folder.clone()], ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Default::default());
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>()).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    programs
}

/// A position as `file:line:column`, the file by its name alone ("-" for the source itself), and
/// after `<` each COPY statement which brought it in.
fn shown(p: &Position) -> String {
    let file = p.file.as_deref().map_or("-".to_string(), |f| std::path::Path::new(f).file_name().unwrap().to_string_lossy().into_owned());
    let at = format!("{file}:{}:{}", p.line, p.column);
    match &p.copied_at {
        Some(c) => format!("{at} < {}", shown(c)),
        None => at,
    }
}

/// Every statement, also those which execute nothing, and every procedure header have their
/// place, and so have the operations of statements in copybooks, with the COPY statements which
/// brought them in: OUTER in the program, INNER in OUTER.
#[test]
fn places_of_statements_and_procedures() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN SECTION.\nP1.\n    CONTINUE\n    COPY OUTER.\n    DISPLAY 'm'.\nP2.\n    STOP RUN.\n";
    let copybooks = [("OUTER.cpy", "DISPLAY 'o'\nCOPY INNER.\nCONTINUE\n"), ("INNER.cpy", "DISPLAY 'i'\n")];
    let programs = lowered("places", source, &copybooks);
    let p = &programs[0];
    let statements: Vec<String> = p.statements.iter().map(|s| format!("{} {} {:?}", s.kind, shown(&s.position), s.procedure.map(|i| &p.procedures[i]))).collect();
    assert_eq!(
        statements,
        [
            format!("continueStatement -:6:5 Some(\"P1\")"),
            format!("displayStatement OUTER.cpy:1:1 < -:7:5 Some(\"P1\")"),
            format!("displayStatement INNER.cpy:1:1 < OUTER.cpy:2:1 < -:7:5 Some(\"P1\")"),
            format!("continueStatement OUTER.cpy:3:1 < -:7:5 Some(\"P1\")"),
            format!("displayStatement -:8:5 Some(\"P1\")"),
            format!("stopStatement -:10:5 Some(\"P2\")"),
        ]
    );
    let headers: Vec<String> = p.procedure_positions.iter().map(shown).collect();
    assert_eq!(headers, ["-:4:1".to_string(), "-:5:1".to_string(), "-:9:1".to_string()]);
    // The operations of the DISPLAY of INNER carry the same place.
    let inner: Vec<String> = p.blocks.iter().flat_map(|b| &b.operations).map(|(_, at)| shown(at)).filter(|s| s.starts_with("INNER")).collect();
    assert!(!inner.is_empty() && inner.iter().all(|s| s == &"INNER.cpy:1:1 < OUTER.cpy:2:1 < -:7:5".to_string()), "{inner:?}");
}

/// What a program counts with coverage: what it displayed, and for each probe a line, in the order
/// of the probes: `<procedure> <count>`, `<statement>@<line> <count>` or
/// `<statement>@<line> <case> <count>`.
fn counted(source: &str) -> (String, Vec<String>) {
    counted_with(source, Default::default())
}

/// The same for a program of Micro Focus, which CHAIN is.
fn counted_mf(source: &str) -> (String, Vec<String>) {
    let options = cobaltite_semantics::Options { rules: cobaltite_semantics::Rules::of(cobaltite_semantics::Dialect::MicroFocus), ..cobaltite_semantics::Options::of(cobaltite_semantics::Dialect::MicroFocus) };
    counted_with(source, options)
}

fn counted_with(source: &str, options: cobaltite_semantics::Options) -> (String, Vec<String>) {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: true }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>()).unwrap();
    let mut out = Vec::new();
    let mut coverage = cobaltite_interp::Coverage::default();
    let world = cobaltite_interp::World {
        input: &mut &b""[..],
        out: &mut out,
        errors: &mut Vec::new(),
        now: &cobaltite_interp::now,
        switches: Vec::new(),
        arguments: Vec::new(),
        debugging: false,
        mcs: None,
        described: None,
        terminal: None,
    };
    let result = cobaltite_interp::run_counted(&programs, world, &mut coverage);
    if let Err(e) = result {
        out.extend(format!("{e}").bytes());
    }
    let p = &programs[0];
    let lines = p
        .probes
        .iter()
        .zip(&coverage.counts[0])
        .map(|(probe, n)| match probe {
            Probe::Procedure(i) => format!("{} {n}", p.procedures[*i]),
            Probe::Statement(i) => format!("{}@{} {n}", p.statements[*i].kind, p.statements[*i].position.line),
            Probe::Branch { statement, case, .. } => format!("{}@{} {case} {n}", p.statements[*statement].kind, p.statements[*statement].position.line),
        })
        .collect();
    (String::from_utf8(out).unwrap(), lines)
}

/// The lines of `counted` which are of branches.
fn branches(lines: &[String]) -> Vec<&str> {
    lines.iter().filter(|l| l.split(' ').count() == 3).map(String::as_str).collect()
}

/// C1: each edge of each kind of branch is counted as often as control takes it, named as the CFG
/// export names its cases (docs/ai/graph-export/README.md, "Control flow"): IF `true` and `false`, also without
/// ELSE; EVALUATE `when:<n>` and `when:other`, also without WHEN OTHER, where nothing matched; the
/// conditions of PERFORM VARYING, UNTIL and TIMES, `loop` and `loop-exit`; ON SIZE ERROR `size-error`
/// and `not-size-error`, also without NOT ON SIZE ERROR; GO TO DEPENDING ON `go-to:<n>` and
/// `go-to:other`; CALL ON EXCEPTION `exception` and `not-exception`. C0: each statement and each
/// procedure, also those never reached, as P1.
#[test]
fn branches_and_statements() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. B.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 I PIC 9.\n01 X PIC 99.\n01 K PIC 9.\n\
                  PROCEDURE DIVISION.\nMAIN.\n\
                  PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3\n\
                  IF I < 3 DISPLAY 'small' END-IF\n\
                  EVALUATE I WHEN 1 CONTINUE WHEN 2 CONTINUE WHEN OTHER CONTINUE END-EVALUATE\n\
                  EVALUATE I WHEN 9 CONTINUE END-EVALUATE\n\
                  END-PERFORM\n\
                  MOVE 0 TO K\n\
                  PERFORM 2 TIMES ADD 1 TO K END-PERFORM\n\
                  PERFORM UNTIL K = 0 SUBTRACT 1 FROM K END-PERFORM\n\
                  MOVE 98 TO X\n\
                  ADD 1 TO X ON SIZE ERROR CONTINUE NOT ON SIZE ERROR CONTINUE END-ADD\n\
                  ADD 1 TO X ON SIZE ERROR CONTINUE END-ADD\n\
                  MOVE 2 TO K\n\
                  GO TO P1 P2 DEPENDING ON K.\n\
                  P1.\nDISPLAY 'p1'.\n\
                  P2.\nCALL 'NOSUCHPROGRAM' ON EXCEPTION DISPLAY 'none' END-CALL\nSTOP RUN.\n";
    let (out, lines) = counted(source);
    assert_eq!(out, "small\nsmall\nnone\n");
    let mut found = branches(&lines);
    found.sort();
    let mut expected = vec![
        "performStatement@10 loop 3",
        "performStatement@10 loop-exit 1",
        "ifStatement@11 true 2",
        "ifStatement@11 false 1",
        "evaluateStatement@12 when:1 1",
        "evaluateStatement@12 when:2 1",
        "evaluateStatement@12 when:other 1",
        "evaluateStatement@13 when:1 0",
        "evaluateStatement@13 when:other 3",
        "performStatement@16 loop 2",
        "performStatement@16 loop-exit 1",
        "performStatement@17 loop 2",
        "performStatement@17 loop-exit 1",
        "addStatement@19 size-error 0",
        "addStatement@19 not-size-error 1",
        "addStatement@20 size-error 1",
        "addStatement@20 not-size-error 0",
        "goToStatement@22 go-to:1 0",
        "goToStatement@22 go-to:2 1",
        "goToStatement@22 go-to:other 0",
        "callStatement@26 exception 1",
        "callStatement@26 not-exception 0",
    ];
    expected.sort();
    assert_eq!(found, expected);
    let others: Vec<&str> = lines.iter().map(String::as_str).filter(|l| l.split(' ').count() == 2).collect();
    assert_eq!(
        others,
        [
            "MAIN 1",
            "performStatement@10 1",
            "ifStatement@11 3",
            "displayStatement@11 2",
            "evaluateStatement@12 3",
            "continueStatement@12 1",
            "continueStatement@12 1",
            "continueStatement@12 1",
            "evaluateStatement@13 3",
            "continueStatement@13 0",
            "moveStatement@15 1",
            "performStatement@16 1",
            "addStatement@16 2",
            "performStatement@17 1",
            "subtractStatement@17 2",
            "moveStatement@18 1",
            "addStatement@19 1",
            "continueStatement@19 0",
            "continueStatement@19 1",
            "addStatement@20 1",
            "continueStatement@20 1",
            "moveStatement@21 1",
            "goToStatement@22 1",
            "P1 0",
            "displayStatement@24 0",
            "P2 1",
            "callStatement@26 1",
            "displayStatement@26 1",
            "stopStatement@27 1",
        ]
    );
}

/// C1 of files: READ `at-end` and `not-at-end`, WRITE of an indexed file `invalid-key` and
/// `not-invalid-key`.
#[test]
fn branches_of_files() {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-files-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("l"), "ab\ncd\n").unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                  SELECT L ASSIGN TO '@/l' ORGANIZATION IS LINE SEQUENTIAL.\n\
                  SELECT X ASSIGN TO '@/x' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY XK.\n\
                  DATA DIVISION.\nFILE SECTION.\nFD L.\n01 LR PIC XX.\nFD X.\n01 XR.\n 02 XK PIC X.\n\
                  WORKING-STORAGE SECTION.\n01 E PIC 9 VALUE 0.\n\
                  PROCEDURE DIVISION.\nMAIN.\n\
                  OPEN INPUT L\n\
                  PERFORM UNTIL E = 1 READ L AT END MOVE 1 TO E NOT AT END DISPLAY LR END-READ END-PERFORM\n\
                  CLOSE L\n\
                  OPEN OUTPUT X\nMOVE 'A' TO XK\n\
                  WRITE XR INVALID KEY DISPLAY 'dup' END-WRITE\n\
                  WRITE XR INVALID KEY DISPLAY 'dup' END-WRITE\n\
                  CLOSE X\nSTOP RUN.\n"
        .replace('@', folder.to_str().unwrap());
    let (out, lines) = counted(&source);
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(out, "ab\ncd\ndup\n");
    let mut found = branches(&lines);
    found.sort();
    let mut expected = vec![
        "performStatement@20 loop 3",
        "performStatement@20 loop-exit 1",
        "readStatement@20 at-end 1",
        "readStatement@20 not-at-end 2",
        "writeStatement@24 invalid-key 0",
        "writeStatement@24 not-invalid-key 1",
        "writeStatement@25 invalid-key 1",
        "writeStatement@25 not-invalid-key 0",
    ];
    expected.sort();
    assert_eq!(found, expected);
}

/// [MF] CHAIN with ON EXCEPTION counts the `exception` edge of its phrase, and a CHAIN without a phrase has none.
#[test]
fn chain_has_the_exception_case_only_with_a_phrase() {
    let (_, lines) = counted_mf("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CHAIN 'NOPE' ON EXCEPTION DISPLAY 'e' END-CHAIN\n    STOP RUN.\n");
    assert_eq!(branches(&lines), vec!["chainStatement@4 exception 1"], "{lines:?}");
    let (_, lines) = counted_mf("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CHAIN 'NOPE'\n    STOP RUN.\n");
    assert_eq!(branches(&lines), Vec::<&str>::new(), "{lines:?}");
}

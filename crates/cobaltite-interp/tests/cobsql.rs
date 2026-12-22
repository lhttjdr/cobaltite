//! Programs with `PREPROCESS(cobsql)` of Micro Focus (qfm1742952511753). The directive is read and its options
//! are checked (cobaltite-rules/tests/cobsql.rs), and it chooses Pro*COBOL before the source is parsed
//! (cobaltite-cli tests/input.rs, cobaltite-project), but such a program is refused until COMP items become COMP-5
//! as COBSQL makes them (fcx1742952535182) and the programs which COBSQL does not take are refused: see docs/todo.md.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options};

fn errors(source: &str, format: SourceFormat, pro_cobol: bool) -> Vec<String> {
    let parser = CobolParser::new(ParserConfig { format, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { pro_cobol, ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| Vec::new()).unwrap_or_else(|e| e.into_iter().map(|e| e.text).collect())
}

const PROGRAM: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY 'A'\n    STOP RUN.";

/// In fixed format (the `$SET` in column 7) and in free format, with and without ENDP and with options for
/// Pro*COBOL; also with Pro*COBOL chosen from outside, as `--sql oracle` does. Without the directive the same
/// program runs.
#[test]
fn cobsql_programs_are_refused_yet() {
    for set in ["P(cobsql) CSQLT=ORA MAKESYN END-C XREF=YES MODE=ANSI ENDP LIST()", "PREPROCESS(cobsql) END-C", "P\"cobsql\" ENDP"] {
        let fixed = format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let free = format!("$SET {set}\n{PROGRAM}\n");
        for (source, format) in [(fixed, SourceFormat::FIXED), (free, SourceFormat::FREE)] {
            let errors = errors(&source, format, true);
            assert!(errors.iter().any(|e| e.contains("a program with PREPROCESS(cobsql)")), "{set}: {errors:?}");
        }
    }
    let plain = PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
    assert_eq!(errors(&plain, SourceFormat::FIXED, false), [""; 0]);
}

/// `NAME=value` in a `$SET` is read, so that what is wrong in it is told and not left out: a COBSQLTYPE of another
/// precompiler (pbg1742952534367), and `NAME=value` where no PREPROCESS(cobsql) is, which is no directive of the
/// compiler.
#[test]
fn cobsql_options_with_values_are_read() {
    let fixed = |set: &str| format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let sybase = errors(&fixed("P(cobsql) CSQLT=SYBASE END-C ENDP"), SourceFormat::FIXED, true);
    assert!(sybase.iter().any(|e| e.contains("COBSQLTYPE=SYBASE")), "{sybase:?}");
    let alone = errors(&fixed("CSQLT=ORA"), SourceFormat::FIXED, false);
    assert!(alone.iter().any(|e| e.contains("not understood as options")), "{alone:?}");
}

/// Values and names of more than one token reach the directive and do not drop the line: COBSQLTYPE=ORACLE8 and
/// ORA8 (pbg1742952534367), Pro*COBOL options with `_` such as DECLARE_SECTION and HOLD_CURSOR between END-C and
/// ENDP (qfm1742952511753), and XAID=XAR1 (rsu1742952535713), which is refused.
#[test]
fn cobsql_values_of_more_tokens() {
    let fixed = |set: &str| format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
    for set in [
        "P(cobsql) CSQLT=ORACLE8 END-C ENDP",
        "P(cobsql) CSQLT=ORA8 END-C ENDP",
        "P(cobsql) END-C DECLARE_SECTION=YES HOLD_CURSOR=YES ENDP",
        "P(cobsql) XAID=XAR1 END-C ENDP",
        "P(cobsql) END-C MODE=ANSI END_OF_FETCH=100 ENDP NOSEG",
    ] {
        let found = errors(&fixed(set), SourceFormat::FIXED, true);
        assert!(found.iter().any(|e| e.contains("a program with PREPROCESS(cobsql)")), "{set}: {found:?}");
    }
    let xaid = errors(&fixed("P(cobsql) XAID=XAR1 END-C ENDP"), SourceFormat::FIXED, true);
    assert!(xaid.iter().any(|e| e.contains("XAID=XAR1") && e.contains("Enterprise Server")), "{xaid:?}");
}

/// A `$SET` which the grammar cannot read is refused, not left out: what is after `$SET` goes to the options of
/// Micro Focus as text, which refuse what they do not understand (HHBUCHCOMP08 of Visual COBOL 11.0 for `$SET`).
#[test]
fn unreadable_set_is_refused() {
    for set in ["NOSEG ) X", "NOSEG =", "= X"] {
        let source = format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let found = errors(&source, SourceFormat::FIXED, false);
        assert!(found.iter().any(|e| e.contains("not understood as options")), "{set}: {found:?}");
    }
}

/// GnuCOBOL: cobc 3.2 rejects `$SET X=1` and `$SET CSQLT=ORA NOSEG` with "syntax error, unexpected =", with
/// -std=default and -std=mf alike (measured 2026-12-22, docs/evidence.md), so such a program is refused.
#[test]
fn name_equals_value_in_set_of_gnucobol() {
    for set in ["X=1", "CSQLT=ORA NOSEG"] {
        let source = format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(&source);
        assert!(results.valid, "{:?}", results.errors);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::GnuCobol));
        let found = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| Vec::new()).unwrap_or_else(|e| e.into_iter().map(|e| e.text).collect());
        assert!(found.iter().any(|e| e.contains("not understood as options")), "{set}: {found:?}");
    }
}

fn fixed(lines: &str) -> String {
    lines.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect()
}

const LATE: &str = "PREPROCESS(cobsql) in a copybook, after $IF or >>, after the first line of the program, or with its $ elsewhere than in column 7";
const NOT_CHOSEN: &str = "PREPROCESS(cobsql) where the SQL is not read for Pro*COBOL";
const NOT_YET: &str = "a program with PREPROCESS(cobsql)";

/// COBSQL is set by a `$SET` on the first line of the program or outside it (Setting the COBSQL Preprocessor and
/// Compiler Directive Options, vpw1742952351254), and Pro*COBOL is chosen from there before the source is read
/// (qfm1742952511753). A PREPROCESS(cobsql) after `$IF`, or after the first line which is not a directive, is refused
/// with its own reason in place of the general one, also with Pro*COBOL chosen (`--sql oracle`); in a copybook see
/// cobaltite-cli tests/input.rs `cobsql_chooses_pro_cobol`. One at the start where Pro*COBOL was not chosen is
/// refused too. Blank lines, comments and `$DISPLAY` before it keep it at the start, in fixed and free format.
#[test]
fn cobsql_found_late() {
    let late = [
        fixed(&format!("$IF X NOT DEFINED\n$SET P(cobsql) END-C ENDP\n$END\n{PROGRAM}")),
        fixed(&format!("IDENTIFICATION DIVISION.\n$SET P(cobsql) END-C ENDP\n{}", PROGRAM.lines().skip(1).collect::<Vec<_>>().join("\n"))),
        fixed(&format!("{PROGRAM}\n$SET P(cobsql) END-C ENDP")),
    ];
    for source in &late {
        for pro_cobol in [false, true] {
            let found = errors(source, SourceFormat::FIXED, pro_cobol);
            // Inside the program, PREPROCESS is already refused as a directive only allowed before it (HRCDRHCDIR56).
            let refused = |e: &String| e.contains(LATE) || e.contains("P(cobsql), which is only allowed before the program (HRCDRHCDIR56)");
            assert!(found.iter().any(refused) && !found.iter().any(|e| e.contains(NOT_YET)), "{pro_cobol}\n{source}{found:?}");
        }
    }
    let start = fixed(&format!("$DISPLAY HELLO\n$SET NOSEG\n$SET P(cobsql) END-C ENDP\n{PROGRAM}"));
    let start = format!("      * comment\n\n{start}");
    let free = format!("*> comment\n$SET P(cobsql) END-C ENDP\n{PROGRAM}\n");
    for (source, format) in [(start, SourceFormat::FIXED), (free, SourceFormat::FREE)] {
        let chosen = errors(&source, format, true);
        assert!(chosen.iter().any(|e| e.contains(NOT_YET)) && !chosen.iter().any(|e| e.contains(LATE)), "{source}{chosen:?}");
        let not_chosen = errors(&source, format, false);
        assert!(not_chosen.iter().any(|e| e.contains(NOT_CHOSEN)) && !not_chosen.iter().any(|e| e.contains(LATE) || e.contains(NOT_YET)), "{source}{not_chosen:?}");
    }
    // Plain Pro*COBOL, without the directive, is not changed.
    assert_eq!(errors(&fixed(PROGRAM), SourceFormat::FIXED, true), [""; 0]);
}

/// COBSQL does not take nested programs (COBSQL (Known Issues), qzy1742952329320; Database Access Preprocessors,
/// pda1742952467598). The same program without the directive runs with Pro*COBOL.
#[test]
fn cobsql_refused_programs() {
    let nested = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL 'U'\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\nEND PROGRAM U.\nEND PROGRAM T.";
    let found = errors(&fixed(&format!("$SET P(cobsql) END-C ENDP\n{nested}")), SourceFormat::FIXED, true);
    assert!(found.iter().any(|e| e.contains("a nested program, class or method with PREPROCESS(cobsql)")), "{found:?}");
    assert_eq!(errors(&fixed(nested), SourceFormat::FIXED, true), [""; 0]);
}

/// CSQL-I-003 "COBSQLTYPE is incorrect defaulting to Oracle" for a wrong value of the last COBSQLTYPE
/// (xqe1742952536056): the remark of lint SQL007. ORA and ORA8 are not on the page of COBSQLTYPE
/// (pbg1742952534367), so they get it; ORACLE and ORACLE8 do not, nor a wrong one which a later one replaces.
#[test]
fn cobsql_wrong_type_remark() {
    let remarks = |sets: &str| {
        let source = fixed(&format!("{sets}\n{PROGRAM}"));
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(&source);
        assert!(results.valid, "{:?}", results.errors);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { pro_cobol: true, ..Options::of(Dialect::MicroFocus) });
        model.programs.iter().flat_map(|p| &p.issues).filter(|i| i.id == cobaltite_semantics::remarks::COBSQL_TYPE).map(|i| (i.certainty.is_remark(), i.text.clone())).collect::<Vec<_>>()
    };
    for wrong in ["ORA", "ORA8", "DB2"] {
        let found = remarks(&format!("$SET P(cobsql) CSQLT={wrong} END-C ENDP"));
        assert!(found.len() == 1 && found[0].0 && found[0].1.contains(&format!("COBSQLTYPE={wrong}")) && found[0].1.contains("CSQL-I-003"), "{wrong}: {found:?}");
    }
    for right in ["$SET P(cobsql) CSQLT=ORACLE END-C ENDP", "$SET P(cobsql) CSQLT=ORACLE8 END-C ENDP", "$SET P(cobsql) END-C ENDP", "$SET P(cobsql) CSQLT=ORA END-C ENDP\n$SET P(cobsql) CSQLT=ORACLE8 END-C ENDP"] {
        assert_eq!(remarks(right), [], "{right}");
    }
}

/// "The $ character must be in column 7" ($SET statements in source code, HHBUCHCOMP08 of Visual COBOL 11.0); the
/// reader also takes a `$` further right, but such a line does not set COBSQL at the start, by the same rule
/// (`cobaltite_rules::cobsql::dollar_column`) as the look before parsing: in fixed format in column 8, in free format
/// indented. At the start, with the `$` in its column, the directive as parsed is the one read before parsing.
#[test]
fn cobsql_dollar_column() {
    let fixed8 = format!("       $SET P(cobsql) END-C MODE=ANSI ENDP\n{}", fixed(PROGRAM));
    // In free format an indented `$SET` is not a directive for the parser either (it gives no node), so neither side
    // takes it as PREPROCESS(cobsql): nothing chooses COBSQL. The reader refuses the line (a warning here, where
    // nothing is executed; test `mf_dollar_column` of cobaltite-parser).
    let free = format!("  $SET P(cobsql) END-C MODE=ANSI ENDP\n{PROGRAM}\n");
    let found = errors(&free, SourceFormat::FREE, true);
    assert!(!found.iter().any(|e| e.contains("PREPROCESS(cobsql)")), "{found:?}");
    for (source, format) in [(fixed8, SourceFormat::FIXED)] {
        for pro_cobol in [false, true] {
            let found = errors(&source, format, pro_cobol);
            assert!(found.iter().any(|e| e.contains(LATE)) && !found.iter().any(|e| e.contains(NOT_YET)), "{pro_cobol}\n{source}{found:?}");
        }
    }
    let fixed7 = format!("      $SET P(cobsql) CSQLT=ORA KEEPCOMP END-C MODE=ANSI ENDP\n{}", fixed(PROGRAM));
    let free1 = format!("$SET P(cobsql) END-C MODE=ANSI ENDP\n{PROGRAM}\n");
    for (source, format) in [(fixed7, SourceFormat::FIXED), (free1, SourceFormat::FREE)] {
        let found = errors(&source, format, true);
        assert!(found.iter().any(|e| e.contains(NOT_YET)) && !found.iter().any(|e| e.contains(LATE) || e.contains("is not what was read before parsing")), "{source}{found:?}");
    }
}

/// COBSQL does not take object-oriented programs (COBSQL (Known Issues), qzy1742952329320): a class with a method.
#[test]
fn cobsql_refuses_classes() {
    let class = "IDENTIFICATION DIVISION.\nCLASS-ID. C.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    CLASS C AS \"c\".\n\
        IDENTIFICATION DIVISION.\nOBJECT.\nPROCEDURE DIVISION.\nIDENTIFICATION DIVISION.\nMETHOD-ID. \"M\".\nPROCEDURE DIVISION.\n    DISPLAY 'A'.\n\
        END METHOD \"M\".\nEND OBJECT.\nEND CLASS C.\n";
    let found = errors(&format!("$SET P(cobsql) END-C ENDP\n{class}"), SourceFormat::FREE, true);
    assert!(found.iter().any(|e| e.contains("a nested program, class or method with PREPROCESS(cobsql)")), "{found:?}");
    let plain = errors(class, SourceFormat::FREE, true);
    assert!(!plain.iter().any(|e| e.contains("PREPROCESS(cobsql)")), "{plain:?}");
}

/// The lines of a program in fixed format with `$SET P(cobsql) END-C ENDP` on its first line (when `cobsql`),
/// `data` in Working-Storage and `procedure` as its statements: each line as it is, in columns 1 and on.
fn cobsql_program(cobsql: bool, data: &[&str], procedure: &[&str]) -> String {
    let mut out = String::new();
    if cobsql {
        out.push_str("      $SET P(cobsql) END-C ENDP\n");
    }
    out.push_str("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n");
    data.iter().chain(&["       PROCEDURE DIVISION."]).chain(procedure).chain(&["           STOP RUN."]).for_each(|l| out.push_str(&format!("{l}\n")));
    out
}

/// Text in columns 73-80 of a line.
fn with_comment(line: &str) -> String {
    format!("{line:<72}COMMENT1")
}

/// What COBSQL with Pro*COBOL does not take, each refused with its page (Visual COBOL 12.0 for Visual Studio), and
/// taken by Pro*COBOL without the directive:
/// - Pro*COBOL 8 and later reject pointers, level-88 items, external-form items and the Local-Storage Section outside
///   copybooks (Oracle 8 and Rocket COBOL, usv1742952511467);
/// - in the Data Division, comments starting with `*>` in any column (Migration and Development, wsr1742952511382);
/// - an embedded SQL statement with a comment in columns 73-80 and no period, as Pro*COBOL then comments out the
///   next line (COBSQL (Known Issues), qzy1742952329320; CSQL-W-040). With a period after it, it is not refused for
///   that. Pro*COBOL alone ignores columns 73-80 ("columns 73 through 80 are ignored", Pro*COBOL Programmer's Guide
///   8.0.5, 3-2), so this is a rule of COBSQL only;
/// - the format FREE (CSQL-F-047, zak1742952538582).
#[test]
fn cobsql_refused_items_and_lines() {
    let cases: Vec<(Vec<String>, Vec<String>, &str)> = vec![
        (vec!["       01 P USAGE POINTER.".into()], vec![], "a pointer item outside a copybook"),
        (vec!["       01 P USAGE PROCEDURE-POINTER.".into()], vec![], "a pointer item outside a copybook"),
        (vec!["       01 E PIC X(10) IS EXTERNAL-FORM.".into()], vec![], "an external-form item outside a copybook"),
        (vec!["       01 W PIC X.".into(), "       THREAD-LOCAL-STORAGE SECTION.".into(), "       01 L PIC X.".into()], vec![], "the Thread-Local-Storage Section outside a copybook"),
        (vec!["           EXEC SQL INCLUDE SQLCA END-EXEC".into(), "       01 X PIC X.".into()], vec![], "an SQL statement without a period after it in the Data Division"),
        (vec!["       LOCAL-STORAGE SECTION.".into(), "       01 L PIC X.".into()], vec![], "the Local-Storage Section outside a copybook"),
        (vec!["       01 X PIC X.".into(), "           88 Y VALUE 'A'.".into()], vec![], "a level-88 item outside a copybook"),
        (vec!["       01 X PIC X. *> note".into()], vec![], "a comment which starts with *> in the Data Division"),
        (vec!["      *> note".into(), "       01 X PIC X.".into()], vec![], "a comment which starts with *> in the Data Division"),
        (vec![], vec![with_comment("           EXEC SQL COMMIT END-EXEC"), "           DISPLAY 'A'.".into()], "with text in columns 73-80 and no period after it"),
    ];
    for (data, procedure, why) in &cases {
        let data: Vec<&str> = data.iter().map(String::as_str).collect();
        let procedure: Vec<&str> = procedure.iter().map(String::as_str).collect();
        let source = cobsql_program(true, &data, &procedure);
        let found = errors(&source, SourceFormat::FIXED, true);
        assert!(found.iter().any(|e| e.contains(why) && e.contains("not supported with PREPROCESS(cobsql)")), "{why}\n{source}{found:?}");
        // Plain Pro*COBOL is not changed.
        let plain = errors(&cobsql_program(false, &data, &procedure), SourceFormat::FIXED, true);
        assert!(!plain.iter().any(|e| e.contains("PREPROCESS(cobsql)")), "{why}: {plain:?}");
    }
    // A period after the statement: not refused for columns 73-80.
    for procedure in [vec![with_comment("           EXEC SQL COMMIT END-EXEC.")], vec![with_comment("           EXEC SQL COMMIT"), "           END-EXEC.".to_string()]] {
        let mut procedure = procedure;
        procedure.push("           DISPLAY 'A'.".into());
        let procedure: Vec<&str> = procedure.iter().map(String::as_str).collect();
        let found = errors(&cobsql_program(true, &[], &procedure), SourceFormat::FIXED, true);
        assert!(!found.iter().any(|e| e.contains("columns 73-80")), "{found:?}");
    }
    // The format FREE.
    let found = errors(&format!("$SET P(cobsql) END-C ENDP\n{PROGRAM}\n"), SourceFormat::FREE, true);
    assert!(found.iter().any(|e| e.contains("the format FREE")), "{found:?}");
    let found = errors(&format!("{PROGRAM}\n"), SourceFormat::FREE, true);
    assert!(!found.iter().any(|e| e.contains("the format FREE")), "{found:?}");
}

/// `cobsql.dir`, which COBSQL reads from the current folder and then along COBDIR (Setting the COBSQL Preprocessor
/// and Compiler Directive Options, vpw1742952351254), is not read here: a program with PREPROCESS(cobsql) is refused
/// where the folders of the directives (the current one, then that of the COBOL system) have one.
#[test]
fn cobsql_dir() {
    let folder = std::env::temp_dir().join(format!("cobaltite-cobsql-dir-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    // Removed also when an assertion fails.
    struct Gone(std::path::PathBuf);
    impl Drop for Gone {
        fn drop(&mut self) {
            _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _gone = Gone(folder.clone());
    let analyze = |with_file: bool| {
        let file = folder.join("cobsql.dir");
        if with_file {
            std::fs::write(&file, "CSQLT=ORACLE8\n").unwrap()
        } else {
            _ = std::fs::remove_file(&file)
        }
        let source = fixed(&format!("$SET P(cobsql) END-C ENDP\n{PROGRAM}"));
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(&source);
        let directives = std::sync::Arc::new(cobaltite_rules::directives::Directives { outside: Vec::new(), folders: vec![folder.clone()] });
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { pro_cobol: true, directives, ..Options::of(Dialect::MicroFocus) });
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| Vec::new()).unwrap_or_else(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
    };
    let found = analyze(true);
    assert!(found.iter().any(|e| e.contains("cobsql.dir, which COBSQL reads")), "{found:?}");
    let found = analyze(false);
    assert!(!found.iter().any(|e| e.contains("cobsql.dir")), "{found:?}");
}

/// After `>>` the start ends too, as after `$IF`: the look before parsing does not work out directives of ISO 2002
/// (cobaltite_rules::cobsql::leading_sets), so a PREPROCESS(cobsql) after one is refused as found late
/// (vpw1742952351254).
#[test]
fn cobsql_after_iso_directive() {
    let source = format!(">>DEFINE X AS 1\n$SET P(cobsql) END-C ENDP\n{PROGRAM}\n");
    let found = errors(&source, SourceFormat::FREE, true);
    assert!(found.iter().any(|e| e.contains(LATE)) && !found.iter().any(|e| e.contains(NOT_YET)), "{found:?}");
}

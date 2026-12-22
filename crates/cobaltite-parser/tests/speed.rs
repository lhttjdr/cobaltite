//! How the work of parsing grows with the source, where it once grew with its square, and the
//! remark on an END-EXEC which fixed format cuts at column 72, which was how that came about.

#[allow(dead_code)]
#[path = "common/made_up_sql.rs"]
mod made_up_sql;

use std::sync::Arc;

use cobaltite_core::grammar::Grammars;
use cobaltite_parser::{CobolParser, Dialect, Directives, ParseResults, ParserConfig, SourceFormat};
use made_up_sql::generate_unterminated;

fn parse(grammars: &Arc<Grammars>, text: &str) -> ParseResults {
    CobolParser::with_grammars(ParserConfig::default(), grammars.clone()).unwrap().parse_text(None, text)
}

/// `EXEC SQL` statements without their `END-EXEC`, as when it is past column 72: each was read
/// up to the end of the source, so four times as many took sixteen times as long (100 and 400
/// paragraphs: 4.7 and 79.4 s in this test). Now one which no `END-EXEC` follows fails at once,
/// as it would at the end, and the trees are the same. It counts what the parser reads, which
/// does not depend on how busy the machine is: four times as many paragraphs, four times as
/// much to read, where it was sixteen.
#[test]
fn statements_without_end_exec_take_linear_time() {
    let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
    let small = parse(&grammars, &generate_unterminated(500)).reads;
    let large = parse(&grammars, &generate_unterminated(2_000)).reads;
    assert!(large < 6 * small, "{small} reads for 500 paragraphs, {large} for 2,000");
}

/// An END-EXEC past column 72 in fixed format, cut after `EN` or all in the identification area:
/// one remark, which names the first line, how many there are and how many lines have text past
/// column 72. A word which ends in column 72 before the sequence number, as in the COBOL 85 test
/// suite (`TIME-RECEIVEDCM1034.2`, CM103M), and an END-EXEC before column 73, are none.
#[test]
fn remark_on_end_exec_cut_at_column_72() {
    let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
    let program = |lines: &[&str]| {
        let mut s = String::from(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CUT.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC 9.\n       PROCEDURE DIVISION.\n",
        );
        for line in lines {
            s.push_str(line);
            s.push('\n');
        }
        s.push_str("           STOP RUN.\n");
        s
    };
    let remarks = |lines: &[&str]| -> Vec<String> {
        let r = parse(&grammars, &program(lines));
        r.warnings.iter().map(|w| w.to_string()).filter(|w| w.contains("column 72")).collect()
    };
    let id = format!("{:<72}CUT00010", "           MOVE 1 TO A.");
    let word = format!("{:>72}CUT00020", "MOVE 1 TO A DISPLAY 'X' UPON CONSOLE WITH NO ADVANCING");
    let whole = format!("{:<72}CUT00030", "           EXEC SQL DELETE FROM CUSTOMER WHERE ID = 1 END-EXEC");
    assert_eq!((id.len(), word.len(), whole.len(), &word[63..72]), (80, 80, 80, "ADVANCING"));
    assert!(remarks(&[&id, &word, &whole]).is_empty());
    let cut = format!("{:<70}END-EXEC", "           EXEC SQL DELETE FROM CUSTOMER WHERE ID = 1");
    let past = format!("{:<72}END-EXEC", "           EXEC SQL DELETE FROM CUSTOMER WHERE ID = 2");
    assert_eq!((&cut[70..72], &past[72..]), ("EN", "END-EXEC"));
    let said = remarks(&[&cut, &id, &past]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("line 7: END-EXEC goes on past column 72 (on 2 lines in all)"), "{said:?}");
    assert!(said[0].contains("so the statement has no end; 3 lines of program text have text past column 72."), "{said:?}");
    assert!(said[0].ends_with("tell Cobaltite so: --format VARIABLE, format = \"variable\" in [source] of a cobaltite.toml, or SOURCEFORMAT\"VARIABLE\" as a directive of Micro Focus: $SET at the start of the source, --directives, directives in [source] of a cobaltite.toml, or cobol.dir."), "{said:?}");

    // Two of the ways it names work here: the statements end, and there is no remark. `format` of a
    // project is in the tests of the command line, the directives from outside the source in
    // `source_format_from_outside_the_source`.
    let text = program(&[&cut, &id, &past]);
    let variable = ParserConfig { format: SourceFormat::VARIABLE, ..ParserConfig::default() };
    let set = format!("      $SET SOURCEFORMAT\"VARIABLE\"\n{text}");
    for r in [
        CobolParser::with_grammars(variable, grammars.clone()).unwrap().parse_text(None, &text),
        parse(&grammars, &set),
    ] {
        assert!(r.valid, "{:?}", r.errors);
        assert!(!r.warnings.iter().any(|w| w.to_string().contains("column 72")), "{:?}", r.warnings);
    }
    assert!(!parse(&grammars, &text).valid);
}

/// Where a statement without its END-EXEC leaves a program not understood, the error is at the
/// end, as before, but no longer after the last token: the SQL rules are not tried, so the place
/// is the last word which the rules around the statement could take, `RUN` of `STOP RUN` in line
/// 13 (before at the period after it, in the rules of the `WHERE` of the `DELETE`). The statement
/// without its END-EXEC is in line 8.
#[test]
fn place_of_a_statement_without_end_exec() {
    let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. BROKEN.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 WS-ID PIC 9(4).\n       PROCEDURE DIVISION.\n       P1.\n           EXEC SQL DELETE FROM T WHERE ID = 1\n       P2.\n           MOVE 2 TO WS-ID.\n       P3.\n           DISPLAY WS-ID.\n           STOP RUN.\n";
    let r = parse(&grammars, program);
    assert!(!r.valid);
    let place = |p: &cobaltite_core::data::Position| (p.linenumber, p.position_in_line);
    assert_eq!(place(&r.final_position), (13, 17));
    assert_eq!(r.final_rule_stack.first().map(String::as_str), Some("execSQLStatement"));
    let error = r.errors.iter().find(|e| e.text.starts_with("Incomplete parse.")).expect("an error");
    assert_eq!(error.token.as_ref().map(|t| (place(t.start()), t.text().to_string())), Some(((13, 17), "RUN".to_string())));
    assert!(error.text.contains("Last successful match: execSQLStatement < execStatement < statement < sentence < paragraph <"), "{}", error.text);
}

/// SOURCEFORMAT in the directives of Micro Focus from outside the source sets the format it is read
/// in (HRCDRHCDIR63: the directive can be given anywhere), in their order (GUID-BC811861 of Visual
/// COBOL 8.0): `cobol.dir`, then `-C` of `$COBDIR/etc/cobopt` on UNIX (the platform of the rules here,
/// whichever machine runs the test), then the command line or a `cobaltite.toml`, then `$SET`.
/// DIALECT"ENTCOBOL" sets FIXED (HRCDRHCDIR63).
#[test]
fn source_format_from_outside_the_source() {
    let grammars = Arc::new(cobaltite_grammars::build_grammars().0);
    let folder = std::env::temp_dir().join(format!("cobaltite-sourceformat-{}", std::process::id()));
    let (current, cobdir) = (folder.join("current"), folder.join("cobdir"));
    std::fs::create_dir_all(&current).unwrap();
    std::fs::create_dir_all(cobdir.join("etc")).unwrap();
    let cut = format!("{:<70}END-EXEC", "           EXEC SQL DELETE FROM CUSTOMER WHERE ID = 1");
    let text = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CUT.\n       PROCEDURE DIVISION.\n{cut}\n           STOP RUN.\n");
    // Whether the END-EXEC was cut, and so the program not understood.
    let is_cut = |cobol_dir: Option<&str>, cobopt: Option<&str>, lines: &[&str], set: &str| -> bool {
        let file = |path: std::path::PathBuf, text: Option<&str>| match text {
            Some(text) => std::fs::write(path, text).unwrap(),
            None => drop(std::fs::remove_file(path)),
        };
        file(current.join("cobol.dir"), cobol_dir);
        file(cobdir.join("etc").join("cobopt"), cobopt);
        let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        let directives = Directives::gather(&current, Some(&cobdir), Some(cobaltite_grammars::dialects::Platform::Unix), &lines).unwrap();
        let dialect = Some(Dialect::from_name("MF").unwrap().with_outside(&directives).unwrap());
        let config = ParserConfig { dialect, ..ParserConfig::default() };
        let r = CobolParser::with_grammars(config, grammars.clone()).unwrap().parse_text(None, &format!("{set}{text}"));
        let remark = r.warnings.iter().any(|w| w.to_string().contains("END-EXEC goes on past column 72"));
        assert_eq!(remark, !r.valid, "{:?} {:?}", r.errors, r.warnings);
        remark
    };
    let variable = "SOURCEFORMAT\"VARIABLE\"";
    assert!(is_cut(None, None, &[], ""));
    assert!(!is_cut(None, None, &[variable], ""));
    assert!(!is_cut(None, None, &["SOURCEFORMAT(variable)"], ""));
    assert!(!is_cut(Some("SOURCEFORMAT\"VARIABLE\"\n"), None, &[], ""));
    // The command line comes after cobol.dir.
    assert!(is_cut(Some("SOURCEFORMAT\"VARIABLE\"\n"), None, &["SOURCEFORMAT\"FIXED\""], ""));
    assert!(!is_cut(Some("SOURCEFORMAT\"FIXED\"\n"), None, &[variable], ""));
    // DIALECT"ENTCOBOL" sets FIXED, where it is.
    assert!(is_cut(None, None, &[&format!("{variable} DIALECT\"ENTCOBOL\"")], ""));
    assert!(!is_cut(None, None, &[&format!("DIALECT\"ENTCOBOL\" {variable}")], ""));
    // $SET comes after them all.
    assert!(!is_cut(None, None, &["SOURCEFORMAT\"FIXED\""], "      $SET SOURCEFORMAT\"VARIABLE\"\n"));
    // DIALECT in $SET too, where it is allowed, before the first line of COBOL code ("$SET:
    // Initial", HRCDRHCDIR2P): that of ANS85 sets FIXED (HRCDRHCDIRB0), in its order with
    // SOURCEFORMAT; that of ACU sets no format (GUID-04C1CFF2). Later the options refuse it.
    assert!(is_cut(None, None, &[variable], "      $SET DIALECT\"ANS85\"\n"));
    assert!(is_cut(None, None, &[variable], "      $SET SOURCEFORMAT\"VARIABLE\" DIALECT\"ANS85\"\n"));
    assert!(!is_cut(None, None, &[variable], "      $SET DIALECT\"ANS85\" SOURCEFORMAT\"VARIABLE\"\n"));
    assert!(!is_cut(None, None, &[], "      $SET DIALECT\"ANS85\" SOURCEFORMAT(VARIABLE)\n"));
    assert!(!is_cut(None, None, &[variable], "      $SET DIALECT\"ACU\"\n"));
    assert!(!is_cut(None, Some("-C SOURCEFORMAT\"VARIABLE\"\n"), &[], ""));
    // cobopt comes after cobol.dir, and before the command line.
    assert!(!is_cut(Some("SOURCEFORMAT\"FIXED\"\n"), Some("-C SOURCEFORMAT\"VARIABLE\"\n"), &[], ""));
    assert!(is_cut(None, Some("-C SOURCEFORMAT\"VARIABLE\"\n"), &["SOURCEFORMAT\"FIXED\""], ""));
    let _ = std::fs::remove_dir_all(&folder);
}

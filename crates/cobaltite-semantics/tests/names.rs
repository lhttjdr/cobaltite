//! Names which nobody declares with an entry of its own. What GnuCOBOL does with them is
//! what cobc 3.2 says, see the example compare_cobc.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

/// What is reported for a whole source. Remarks are left out.
fn issues_of(source: &str, dialect: Dialect) -> Vec<String> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let m = analyze(&results.tree.unwrap(), Options::of(dialect));
    let wrong = m.programs.iter().flat_map(|p| &p.issues).filter(|i| !i.certainty.is_remark());
    wrong.map(|i| i.text.clone()).collect()
}

/// With divisions and sections from the outside: only the headers which are needed.
fn source(environment: &str, data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\n{environment}\n\
         DATA DIVISION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n"
    )
}

#[track_caller]
fn check(dialect: Dialect, environment: &str, data: &str, procedure: &str, expected: &[&str]) {
    assert_eq!(issues_of(&source(environment, data, procedure), dialect), expected, "{environment}\n{data}\n{procedure}");
}

const FILE: &str = "INPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO ";
const RECORD: &str = "FILE SECTION.\nFD F.\n01 R. 05 K1 PIC X. 05 K2 PIC X.\nWORKING-STORAGE SECTION.\n01 X PIC X(9).\n";

#[test]
fn names_of_gnucobol_itself() {
    use Dialect::{GnuCobol, Ibm};
    let own = |statement: &str, missing: &str| {
        let f = format!("{FILE}'f'.");
        check(GnuCobol, &f, RECORD, statement, &[]);
        check(Ibm, &f, RECORD, statement, &[missing]);
    };
    own("DISPLAY COB-CRT-STATUS.", "COB-CRT-STATUS is not defined");
    own("DISPLAY NUMBER-OF-CALL-PARAMETERS.", "NUMBER-OF-CALL-PARAMETERS is not defined");
    own("SET ADDRESS OF X TO ADDRESS OF FH--FCD OF F.", "FH--FCD OF F is not defined");
    own("DISPLAY X UPON STDERR.", "STDERR is not defined");
    own("ACCEPT X FROM STDIN.", "STDIN is not defined");
    own("CALL STATIC 'S'.", "STATIC is not defined");
    // Only there, and only of a file.
    check(GnuCobol, "", "", "DISPLAY STDERR.", &["STDERR is not defined"]);
    check(GnuCobol, "", "", "DISPLAY FH--FCD.", &["FH--FCD is not defined"]);
    check(GnuCobol, "", "WORKING-STORAGE SECTION.\n01 X PIC X.", "DISPLAY FH--FCD OF X.", &["FH--FCD OF X is not defined"]);
    check(GnuCobol, "", "WORKING-STORAGE SECTION.\n01 X PIC X.", "DISPLAY X UPON NOWHERE.", &["NOWHERE is not defined"]);
}

/// PROGRAM-STATUS of NetCOBOL is another name of RETURN-CODE (V11.1 Language Reference, 2.3.12, p. 67); the others do not have it.
#[test]
fn program_status_of_netcobol_2_3_12() {
    for dialect in [Dialect::Fujitsu, Dialect::Fujitsu64] {
        check(dialect, "", "", "MOVE 4 TO PROGRAM-STATUS. DISPLAY PROGRAM-STATUS.", &[]);
    }
    for dialect in [Dialect::GnuCobol, Dialect::Ibm, Dialect::MicroFocus] {
        check(dialect, "", "", "DISPLAY PROGRAM-STATUS.", &["PROGRAM-STATUS is not defined"]);
    }
}

#[test]
fn names_after_assign() {
    let gc = |assign: &str, statement: &str, expected: &[&str]| {
        check(Dialect::GnuCobol, &format!("{FILE}{assign}."), RECORD, statement, expected)
    };
    gc("NAME", "MOVE 'f' TO NAME.", &[]);
    gc("DISK NAME", "MOVE 'f' TO NAME.", &[]);
    gc("EXTERNAL NAME", "CONTINUE.", &[]);
    gc("EXTERNAL NAME", "MOVE 'f' TO NAME.", &["NAME is not defined"]);
    gc("DYNAMIC NAME", "MOVE 'f' TO NAME.", &["NAME is not defined"]);
    check(Dialect::Ibm, &format!("{FILE}NAME."), RECORD, "MOVE 'f' TO NAME.", &["NAME is not defined"]);
    // They are not global.
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nPROCEDURE DIVISION.\nDISPLAY NAME.\nEND PROGRAM N.\nEND PROGRAM T.\n";
    let outer = source(&format!("{FILE}NAME."), RECORD, "MOVE 'f' TO NAME.");
    assert_eq!(issues_of(&format!("{outer}{inner}"), Dialect::GnuCobol), ["NAME is not defined"]);
}

#[test]
fn keys_of_several_items() {
    let f = format!("{FILE}'f' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY IS BOTH = K1 OF R K2.");
    let gc = |statement: &str, expected: &[&str]| check(Dialect::GnuCobol, &f, RECORD, statement, expected);
    gc("START F KEY = BOTH.", &[]);
    gc("READ F KEY IS BOTH.", &[]);
    gc("READ F KEY IS OTHER.", &["OTHER is not defined"]);
    let wrong = f.replace("K1 OF R", "K1 OF X");
    check(Dialect::GnuCobol, &wrong, RECORD, "CONTINUE.", &["K1 OF X is not defined"]);
}

#[test]
fn counters_of_varying() {
    let data = "WORKING-STORAGE SECTION.\n01 T. 05 A PIC 99 OCCURS 5 VARYING I FROM 1 BY 1. 05 B PIC 99 OCCURS 5 VARYING I FROM 2.";
    check(Dialect::GnuCobol, "", data, "CONTINUE.", &[]);
}

#[test]
fn constants_of_directives() {
    let data = "WORKING-STORAGE SECTION.\n01 A PIC X(LEN).\n01 B PIC 9(2).";
    for directive in ["$SET CONSTANT LEN 5", "$SET CONSTANT LEN (5)", ">>DEFINE CONSTANT LEN 5"] {
        let before = format!("{directive}\n{}", source("", data, "MOVE LEN TO B."));
        let within = source("", &format!("{directive}\n{data}"), "MOVE LEN TO B.");
        for s in [before, within] {
            assert_eq!(issues_of(&s, Dialect::GnuCobol), Vec::<String>::new(), "{s}");
        }
    }
    let twice = format!("$SET CONSTANT LEN 5\n$SET CONSTANT LEN 6\n{}", source("", data, "MOVE LEN TO B."));
    assert_eq!(issues_of(&twice, Dialect::GnuCobol), Vec::<String>::new());
}

/// The name of a constant of `$SET CONSTANT` is any data-name, with an underscore too, and may be in parentheses with its
/// value, after a slash too (HRCDRHCDIR24 of Visual COBOL 11.0, whose example is EXP_DATE).
#[test]
fn constants_of_micro_focus_directives_hrcdrhcdir24() {
    for name in ["EXP_DATE", "EXP-DATE", "A", "N", "LEN2"] {
        for directive in [format!("CONSTANT {name} (2024)"), format!("/CONSTANT {name}(2024)"), format!("CONSTANT({name}(2024))")] {
            let data = "WORKING-STORAGE SECTION.\n01 B PIC 9(4).";
            let s = format!("$SET {directive}\n{}", source("", data, &format!("MOVE {name} TO B.")));
            assert_eq!(issues_of(&s, Dialect::MicroFocus), Vec::<String>::new(), "{s}");
            let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&s);
            let model = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
            let constants: Vec<_> = model.programs[0].constants.iter().map(|c| (c.name.as_str(), c.value.as_str())).collect();
            assert_eq!(constants, [(name, "2024")], "{s}");
        }
    }
}

/// The special registers of the directive MS of Micro Focus (HRLHLHDMSO01U902).
#[test]
fn lin_and_col_of_ms() {
    let data = "WORKING-STORAGE SECTION.\n01 A PIC X.";
    let statements = "MOVE 3 TO LIN. ADD 1 TO COL. DISPLAY A AT LINE LIN COLUMN COL.";
    let with = |directive: &str| format!("{directive}\n{}", source("", data, statements));
    assert_eq!(issues_of(&with("$SET MS"), Dialect::MicroFocus), Vec::<String>::new());
    let missing = ["LIN is not defined", "COL is not defined"];
    assert_eq!(issues_of(&with("$SET MS NOMS"), Dialect::MicroFocus), missing);
    assert_eq!(issues_of(&with(""), Dialect::MicroFocus), missing);
    // Declared, they are items.
    let own = "WORKING-STORAGE SECTION.\n01 A PIC X.\n01 LIN PIC 99.\n01 COL PIC 99.";
    assert_eq!(issues_of(&source("", own, statements), Dialect::MicroFocus), Vec::<String>::new());
}

#[test]
fn constants_in_pictures() {
    let data = "WORKING-STORAGE SECTION.\n01 LEN CONSTANT AS 7.\n01 A PIC X(LEN)9(2)X(LEN).";
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() })
        .unwrap()
        .parse_string(&source("", data, "CONTINUE."));
    let m = analyze(&results.tree.unwrap(), Options::of(Dialect::GnuCobol));
    assert_eq!(m.programs[0].items[0].layout.unwrap().size, 16);
}

#[test]
fn renames_of_a_whole_record() {
    let data = "WORKING-STORAGE SECTION.\n01 R. 05 A PIC X. 05 B PIC X.\n66 Q RENAMES R.";
    let uncertain = "R is a whole record, which not all compilers can rename";
    check(Dialect::GnuCobol, "", data, "DISPLAY Q.", &[]);
    check(Dialect::MicroFocus, "", data, "DISPLAY Q.", &[uncertain]);
    let ibm = issues_of(&source("", data, "DISPLAY Q."), Dialect::Ibm);
    assert!(!ibm.is_empty() && !ibm.contains(&uncertain.to_string()), "{ibm:?}");
}

#[test]
fn programs_in_the_repository() {
    let repository = "CONFIGURATION SECTION.\nREPOSITORY.\nPROGRAM OTHER.";
    check(Dialect::GnuCobol, repository, "", "CALL OTHER.", &[]);
    check(Dialect::GnuCobol, "", "", "CALL OTHER.", &["OTHER is not defined"]);
}

#[test]
fn settings_of_the_containing_program() {
    let outer = source("CONFIGURATION SECTION.\nSPECIAL-NAMES.\nCURRENCY SIGN IS 'U'.", "", "CALL 'N'.");
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC UUU9.\n\
                 PROCEDURE DIVISION.\nDISPLAY A.\nEND PROGRAM N.\nEND PROGRAM T.\n";
    assert_eq!(issues_of(&format!("{outer}{inner}"), Dialect::GnuCobol), Vec::<String>::new());
}

/// They are no keywords where a name is wanted.
#[test]
fn names_which_are_words_of_other_dialects() {
    for name in ["FORMAT", "COLUMNS", "SCREEN", "DEFAULT", "PUBLIC", "PRIVATE", "PROTECTED", "FLOAT", "DOUBLE", "STATIC"] {
        let data = format!("WORKING-STORAGE SECTION.\n01 G. 05 {name} PIC 9(4).\n05 R REDEFINES {name} PIC X(4).");
        let procedure = format!(
            "MOVE 1 TO {name}. ADD 1 TO {name}. COMPUTE {name} = {name} + 1. IF {name} = 2 DISPLAY {name} {name} OF G.\n\
             ACCEPT {name}. PERFORM UNTIL {name} > 5 SUBTRACT 1 FROM {name} OF G END-PERFORM."
        );
        check(Dialect::Ibm, "", &data, &procedure, &[]);
    }
    for name in ["FORMAT", "COLUMNS", "SCREEN", "DEFAULT"] {
        let data = format!("WORKING-STORAGE SECTION.\n01 {name}.\n05 A PIC X(4).\n01 R REDEFINES {name}.\n05 B PIC 9(4).");
        // Not yet: parsed without a dialect, as here, a MOVE of a name qualified by SCREEN has no uses, so nothing is told of it.
        let told = ["MOVE with A and B, which share storage: the manual calls the result undefined, and the run stops here by default (URR061)"];
        check(Dialect::Ibm, "", &data, &format!("MOVE A OF {name} TO B."), if name == "SCREEN" { &[] } else { &told });
    }
}

#[test]
fn names_in_statements_which_are_never_executed() {
    // Measured with cobc 3.2: it only warns about names after a condition on integers,
    // literals of characters and constants, see never.rs.
    let data = "WORKING-STORAGE SECTION.\n01 V PIC X(20).\n01 N PIC 9.\n01 T. 05 E PIC X OCCURS 5 INDEXED BY I.\n\
                78 K VALUE 115.\n78 KA VALUE 'A'.\n01 L CONSTANT 3.";
    let gc = |statement: &str, expected: &[&str]| check(Dialect::GnuCobol, "", data, statement, expected);
    for never in [
        "IF K < 16 MOVE NODEF TO V END-IF.",
        "IF 1 = 2 MOVE NODEF TO V END-IF.",
        "IF K = 115 CONTINUE ELSE MOVE NODEF TO V END-IF.",
        "IF L > 5 PERFORM NODEF END-IF.",
        "IF K < 16 IF NODEF = 1 CONTINUE END-IF END-IF.",
        "IF K < 16 MOVE 1 TO V MOVE NODEF TO V END-IF.",
        "IF 'A' = 'B' MOVE NODEF TO V END-IF.",
        "IF KA = 'B' MOVE NODEF TO V END-IF.",
        "IF K < 16 OR 1 = 2 MOVE NODEF TO V END-IF.",
        "IF K > 16 AND 1 = 2 MOVE NODEF TO V END-IF.",
        "IF NOT K < 16 CONTINUE ELSE MOVE NODEF TO V END-IF.",
        "IF K NOT < 16 CONTINUE ELSE MOVE NODEF TO V END-IF.",
        "IF 16 > K MOVE NODEF TO V END-IF.",
        "IF (K < 16) MOVE NODEF TO V END-IF.",
        "IF 1 = 2 PERFORM UNTIL NODEF = 1 CONTINUE END-PERFORM END-IF.",
        "IF K < 16 COMPUTE N = NODEF + 1 END-IF.",
        "EVALUATE TRUE WHEN K < 16 MOVE NODEF TO V END-EVALUATE.",
        "EVALUATE FALSE WHEN K > 16 MOVE NODEF TO V END-EVALUATE.",
    ] {
        gc(never, &[]);
    }
    let error = ["NODEF is not defined"];
    for executed in [
        "IF K = 115 MOVE NODEF TO V ELSE CONTINUE END-IF.",
        "IF K < 16 CONTINUE ELSE MOVE NODEF TO V END-IF.",
        "IF V = 'A' MOVE NODEF TO V END-IF.",
        "IF K < 16 AND V = 'A' MOVE NODEF TO V END-IF.",
        "IF K < 16 IF V = 'B' MOVE NODEF TO V END-IF END-IF.",
        "IF 1.5 > 2 MOVE NODEF TO V END-IF.",
        "EVALUATE K WHEN 16 MOVE NODEF TO V END-EVALUATE.",
        "EVALUATE TRUE ALSO TRUE WHEN K < 16 ALSO 1 = 1 MOVE NODEF TO V END-EVALUATE.",
        "EVALUATE TRUE WHEN 1 = 1 MOVE NODEF TO V END-EVALUATE.",
    ] {
        gc(executed, &error);
    }
    gc("IF K < 16 PERFORM NODEF END-IF. PERFORM NODEF.", &[]);

    // Also after the statement with the condition, as cobc keeps track of it in a sentence.
    // The names which cobc 3.2 has errors for, the others it only warns about.
    let ev = "EVALUATE TRUE WHEN K < 16 CONTINUE END-EVALUATE";
    for (statements, errors) in [
        ("IF K < 16 CONTINUE END-IF MOVE N1 TO V MOVE N2 TO V.".to_string(), &["N1", "N2"][..]),
        ("EVALUATE TRUE WHEN K < 16 MOVE N1 TO V WHEN OTHER MOVE N2 TO V END-EVALUATE MOVE N3 TO V.".into(), &[]),
        ("IF K < 16 MOVE N1 TO V ELSE MOVE N2 TO V END-IF MOVE N3 TO V.".into(), &["N2", "N3"]),
        ("IF K = 115 MOVE N1 TO V ELSE MOVE N2 TO V END-IF MOVE N3 TO V.".into(), &["N1", "N3"]),
        (format!("{ev} MOVE N1 TO V. MOVE N2 TO V."), &["N2"]),
        (format!("{ev} IF K < 16 CONTINUE END-IF MOVE N1 TO V."), &[]),
        (format!("{ev} IF K < 16 CONTINUE ELSE MOVE N1 TO V END-IF MOVE N2 TO V."), &["N1", "N2"]),
        ("EVALUATE V WHEN 'A' CONTINUE END-EVALUATE IF K < 16 CONTINUE END-IF MOVE N1 TO V.".into(), &[]),
        ("IF V = 'A' IF K < 16 CONTINUE END-IF MOVE N1 TO V END-IF MOVE N2 TO V.".into(), &["N2"]),
        ("IF V = 'A' EVALUATE TRUE WHEN K < 16 CONTINUE END-EVALUATE END-IF MOVE N1 TO V.".into(), &[]),
        ("PERFORM 2 TIMES IF K < 16 CONTINUE END-IF MOVE N1 TO V END-PERFORM MOVE N2 TO V.".into(), &["N1", "N2"]),
        ("IF V = 'A' PERFORM 2 TIMES IF K < 16 CONTINUE END-IF MOVE N1 TO V END-PERFORM MOVE N2 TO V END-IF MOVE N3 TO V.".into(), &["N3"]),
        ("EVALUATE TRUE WHEN K < 16 WHEN V = 'A' MOVE N1 TO V END-EVALUATE.".into(), &["N1"]),
        ("EVALUATE TRUE WHEN V = 'A' WHEN K < 16 MOVE N1 TO V END-EVALUATE.".into(), &[]),
        ("EVALUATE TRUE ALSO TRUE WHEN 1 = 1 ALSO K < 16 MOVE N1 TO V END-EVALUATE.".into(), &[]),
        ("EVALUATE TRUE WHEN K < 16 CONTINUE WHEN ANY MOVE N1 TO V END-EVALUATE.".into(), &[]),
        (format!("{ev} EVALUATE N1 WHEN ANY MOVE N2 TO V END-EVALUATE."), &["N1", "N2"]),
        ("IF V = 'A' CONTINUE END-IF PERFORM UNTIL K = 115 MOVE N1 TO V END-PERFORM MOVE N2 TO V.".into(), &["N2"]),
        ("PERFORM UNTIL K = 115 IF K < 16 CONTINUE END-IF MOVE N1 TO V END-PERFORM.".into(), &[]),
        ("PERFORM UNTIL V = 'A' CONTINUE END-PERFORM IF K < 16 CONTINUE END-IF MOVE N1 TO V.".into(), &["N1"]),
        ("PERFORM P9 UNTIL V = 'A' IF K < 16 CONTINUE END-IF MOVE N1 TO V. P9. EXIT.".into(), &[]),
        ("PERFORM P9 UNTIL K = 115 MOVE N1 TO V. P9. EXIT.".into(), &[]),
        ("PERFORM P9 WITH TEST AFTER UNTIL K = 115 MOVE N1 TO V. P9. EXIT.".into(), &["N1"]),
        ("PERFORM VARYING N FROM 1 BY 1 UNTIL K = 115 MOVE N1 TO V END-PERFORM MOVE N2 TO V.".into(), &["N2"]),
        (format!("{ev} SEARCH E WHEN E(I) = 'A' CONTINUE END-SEARCH MOVE N1 TO V."), &[]),
        ("SEARCH E WHEN K < 16 MOVE N1 TO V END-SEARCH.".into(), &["N1"]),
        (format!("{ev} IF N = 1 AND N1 = 1 MOVE N2 TO V END-IF."), &["N2"]),
    ] {
        let expected: Vec<String> = errors.iter().map(|n| format!("{n} is not defined")).collect();
        let expected: Vec<&str> = expected.iter().map(String::as_str).collect();
        gc(&statements, &expected);
    }
    // Only cobc does so.
    check(Dialect::Ibm, "", "WORKING-STORAGE SECTION.\n01 V PIC X(20).", "IF 1 = 2 MOVE N1 TO V END-IF.", &["N1 is not defined"]);
}

#[test]
fn intrinsic_functions_without_the_word_function() {
    // As with -fintrinsics of cobc 3.2: also where an item has the name.
    let with = |intrinsics: &str, data: &str, procedure: &str| {
        let folder = std::env::temp_dir().join(format!("cobaltite-intrinsics-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("x.toml"), format!("format = 1\nname = 'x'\n[names]\nintrinsics = {intrinsics}\n")).unwrap();
        let rules = cobaltite_rules::Rules::load(&["GC".into(), "x.toml".into()], &folder).map(std::sync::Arc::new);
        let _ = std::fs::remove_dir_all(&folder);
        let rules = rules.map_err(|e| e.to_string())?;
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let results = parser.parse_string(&source("", data, procedure));
        let m = analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::GnuCobol) });
        let model = &m.programs[0];
        let wrong = model.issues.iter().filter(|i| !i.certainty.is_remark()).map(|i| i.text.clone()).collect::<Vec<_>>();
        Ok::<_, String>((wrong, model.references.iter().filter(|r| r.name == "E").map(|r| r.outcome == Outcome::BuiltIn).collect::<Vec<_>>()))
    };
    let z = "WORKING-STORAGE SECTION.\n01 Z PIC 99V99.";
    let both = "MOVE PI TO Z. MOVE E TO Z. COMPUTE Z = SQRT(4).";
    assert_eq!(with("['ALL']", z, both).unwrap().0, Vec::<String>::new());
    assert_eq!(with("['pi', 'e']", z, both).unwrap().0, ["SQRT is not defined"]);
    assert_eq!(with("['PI']", z, both).unwrap().0, ["E is not defined", "SQRT is not defined"]);
    assert_eq!(with("[]", z, both).unwrap().0, ["PI is not defined", "E is not defined", "SQRT is not defined"]);
    let item_e = "WORKING-STORAGE SECTION.\n01 Z PIC 99V99.\n01 E PIC 9 VALUE 7.";
    assert_eq!(with("['E']", item_e, "MOVE E TO Z.").unwrap().1, [true]);
    assert_eq!(with("[]", item_e, "MOVE E TO Z.").unwrap().1, [false]);
    assert!(with("['NOSUCH']", z, both).unwrap_err().contains("NOSUCH is not an intrinsic function"));
}

/// The header of a parameterized section declares its parameters and the item which it
/// gives back, for the section alone (GUID-5F718DAC and GUID-B798A606 of Visual COBOL 9.0).
#[test]
fn parameterized_sections() {
    let data = "WORKING-STORAGE SECTION.\n01 I1 BINARY-LONG VALUE 3.\n01 I3 BINARY-LONG.";
    let procedure = "MAIN SECTION.\nPERFORM ADDVARS (I1, 4) RETURNING I3. PERFORM SHOW(REFERENCE I1). PERFORM NONE(). GOBACK.\n\
                     ADDVARS SECTION (P1 AS BINARY-LONG, BY VALUE P2 AS BINARY-LONG = 9) RETURNING RES AS BINARY-LONG.\n\
                     ADD P1 P2 GIVING RES.\n\
                     SHOW SECTION (REFERENCE Q AS BINARY-LONG).\nMOVE 1 TO Q.\n\
                     NONE SECTION ().\nMOVE 2 TO I3.\n\
                     OTHER-ONE SECTION.\nMOVE 1 TO Q.\n";
    let s = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION.\n{procedure}");
    assert_eq!(issues_of(&s, Dialect::MicroFocus), ["Q is not defined"]);
}

/// A section which gives back a value can be used as a function (GUID-5F718DAC and
/// GUID-7241BE36 of Enterprise Developer 9.0), and what DECLARE declares is known up to the
/// end of the paragraph or section it is in (GUID-E7356F19).
#[test]
fn sections_as_functions_and_declared_names() {
    let data = "WORKING-STORAGE SECTION.\n01 I1 BINARY-LONG VALUE 3.\n01 I2 BINARY-LONG VALUE 4.";
    let procedure = "MAIN SECTION.\nFIRST-ONE.\nDISPLAY ADDVARS(I1, I2)\n\
                     DECLARE L1 AS BINARY-LONG = ADDVARS(I1, 2)\nDISPLAY L1 ADDVARS(L1, 2).\n\
                     SECOND-ONE.\nDISPLAY L1\nDISPLAY SHOWIT(I1)\nGOBACK.\n\
                     ADDVARS SECTION (P1 AS BINARY-LONG, P2 AS BINARY-LONG) RETURNING RES AS BINARY-LONG.\n\
                     DECLARE L2 AS BINARY-LONG = 1\nADD P1 P2 L2 GIVING RES.\n\
                     SHOWIT SECTION (P1 AS BINARY-LONG).\nDISPLAY P1 L2.\n";
    let s = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\n{data}\nPROCEDURE DIVISION.\n{procedure}");
    assert_eq!(issues_of(&s, Dialect::MicroFocus), ["L1 is not defined", "SHOWIT is not defined", "L2 is not defined"]);
}

/// Parameters must have their defaults last and be BY VALUE, as HRLHLHPDF601 of Visual COBOL
/// 9.0 has it (GUID-5F718DAC).
#[test]
fn parameterized_section_headers() {
    let procedure = "BAD SECTION (REFERENCE P1 AS BINARY-LONG = 1).\nDISPLAY P1.\n\
                     BAD2 SECTION (P1 AS BINARY-LONG = 1, P2 AS BINARY-LONG).\nDISPLAY P1 P2.\n";
    check(
        Dialect::MicroFocus,
        "",
        "",
        procedure,
        &[
            "P1 has a default value, so it must be BY VALUE",
            "P2 has no default value, so it cannot come after P1, which has one",
        ],
    );
}

/// A parameter and a DECLARE local have their type in the section (HRLHLHPDF601 of Visual
/// COBOL 9.0, GUID-E7356F19).
#[test]
fn parameterized_section_parameter_types() {
    let data = "WORKING-STORAGE SECTION.\n01 A1 PIC A(4) VALUE \"ABCD\".\n01 X1 PIC X(4) VALUE \"ABCD\".";
    let procedure = "TYPES SECTION (P1 AS BINARY-LONG).\n\
                     MOVE A1 TO P1.\nMOVE X1 TO P1.\n\
                     DECLARE L1 AS BINARY-LONG.\nMOVE A1 TO L1.\n";
    check(
        Dialect::MicroFocus,
        "",
        data,
        procedure,
        &[
            "A1 is alphabetic, so it cannot be moved to P1, which is numeric",
            "A1 is alphabetic, so it cannot be moved to L1, which is numeric",
        ],
    );
}

/// PERFORM gives a parameterized section its arguments and receives its value; either has to
/// fit the type of the other (GUID-FF194F09 and GUID-7241BE36 of Visual COBOL 9.0).
#[test]
fn parameterized_section_arguments() {
    let data = "WORKING-STORAGE SECTION.\n01 I1 BINARY-LONG VALUE 3.\n01 I2 BINARY-LONG VALUE 4.\n\
                01 A1 PIC A(4) VALUE \"ABCD\".\n01 X1 PIC X(4) VALUE \"ABCD\".";
    let one = "ONE SECTION (P1 AS BINARY-LONG, P2 AS BINARY-LONG).\nDISPLAY P1 P2.\n";
    let addvars = "ADDVARS SECTION (P1 AS BINARY-LONG, P2 AS BINARY-LONG = 9) RETURNING RES AS BINARY-LONG.\nADD P1 P2 GIVING RES.\n";
    let byref = "BYREF SECTION (REFERENCE P1 AS BINARY-LONG).\nDISPLAY P1.\n";
    let ret = "RET SECTION (P1 AS BINARY-LONG) RETURNING RES AS BINARY-LONG.\nADD P1 1 GIVING RES.\n";
    check(
        Dialect::MicroFocus,
        "",
        data,
        &format!(
            "MAIN SECTION.\nPERFORM ONE (I1).\nPERFORM ONE (I1, I2, I1).\nPERFORM ADDVARS (I1).\n\
             PERFORM ONE (A1, I2).\nPERFORM BYREF (X1).\nPERFORM RET (I1) RETURNING A1.\n\
             DISPLAY ADDVARS(A1, I2).\nGOBACK.\n{one}{addvars}{byref}{ret}"
        ),
        &[
            "ONE needs an argument for P2",
            "ONE has 2 parameters, but 3 arguments are given",
            "A1 is alphabetic, so it cannot be moved to P1, which is numeric",
            "X1 does not have the same definition as P1, which is passed BY REFERENCE by BYREF",
            "RES of RET is numeric, so it cannot be moved to A1, which is alphabetic",
            "A1 is alphabetic, so it cannot be moved to P1, which is numeric",
        ],
    );
}

/// BY CONTENT needs a BY REFERENCE parameter, and what is passed BY REFERENCE has to have the
/// TYPEDEF of the parameter, except for one byte of PIC X (GUID-7241BE36 of Visual COBOL 9.0).
#[test]
fn parameterized_section_by_reference_and_content() {
    let data = "WORKING-STORAGE SECTION.\n01 I1 BINARY-LONG VALUE 3.\n01 I2 BINARY-LONG VALUE 4.\n\
                01 TD TYPEDEF.\n 05 A PIC 9(4).\n01 TD2 TYPEDEF.\n 05 B PIC 9(4).\n\
                01 TX TYPEDEF PIC X.\n01 G1 TD.\n01 H1 TD2.\n01 G2 PIC X(4).\n01 C1 PIC X.\n01 C2 PIC X(2).";
    let one = "ONE SECTION (P1 AS BINARY-LONG, P2 AS BINARY-LONG).\nDISPLAY P1 P2.\n";
    let byref_t = "BYREF-T SECTION (REFERENCE P1 AS TD).\nDISPLAY P1.\n";
    let byref_x = "BYREF-X SECTION (REFERENCE P1 AS TX).\nDISPLAY P1.\n";
    check(
        Dialect::MicroFocus,
        "",
        data,
        &format!(
            "MAIN SECTION.\nPERFORM ONE (BY CONTENT I1, I2).\n\
             PERFORM BYREF-T (REFERENCE G1).\nPERFORM BYREF-T (REFERENCE H1).\nPERFORM BYREF-T (REFERENCE G2).\n\
             PERFORM BYREF-X (REFERENCE C1).\nPERFORM BYREF-X (REFERENCE C2).\nGOBACK.\n{one}{byref_t}{byref_x}"
        ),
        &[
            "I1 is passed BY CONTENT, but P1 of ONE is not BY REFERENCE",
            "H1 is of the TYPEDEF TD2, but P1 of BYREF-T is of the TYPEDEF TD and is passed BY REFERENCE",
            "G2 does not have the same definition as P1, which is passed BY REFERENCE by BYREF-T",
            "C2 does not have the same definition as P1, which is passed BY REFERENCE by BYREF-X",
        ],
    );
}

/// A parameterized section can be PERFORMed without arguments only where they are optional.
#[test]
fn parameterized_section_needs_arguments() {
    let data = "WORKING-STORAGE SECTION.\n01 I1 BINARY-LONG VALUE 3.";
    let one = "ONE SECTION (P1 AS BINARY-LONG, P2 AS BINARY-LONG).\nDISPLAY P1 P2.\n\
               TWO SECTION (P1 AS BINARY-LONG = 1).\nDISPLAY P1.\n";
    check(
        Dialect::MicroFocus,
        "",
        data,
        &format!("MAIN SECTION.\nPERFORM ONE.\nPERFORM TWO.\nGOBACK.\n{one}"),
        &["ONE needs an argument for P1", "ONE needs an argument for P2"],
    );
    // A paragraph in a parameterized section is only for GO TO in it (GUID-4987D1E4).
    let para = "MAIN SECTION.\nPERFORM SUBPARA.\nGOBACK.\nSEC SECTION (P1 AS BINARY-LONG).\nSUBPARA.\nDISPLAY P1.\n";
    check(
        Dialect::MicroFocus,
        "",
        "",
        para,
        &["SUBPARA cannot be PERFORMed, as it is a paragraph in the parameterized section SEC"],
    );
}

/// A local declared with DECLARE cannot have a group TYPEDEF (GUID-A509BE56 of Visual COBOL
/// 9.0 to 11.0).
#[test]
fn declared_local_types() {
    let data = "WORKING-STORAGE SECTION.\n01 TD TYPEDEF.\n 05 A PIC 9(4).\n01 TE TYPEDEF PIC X(4).";
    let procedure = "MAIN SECTION.\nDECLARE L1 AS TD.\nDECLARE L2 AS TE.\nDISPLAY L1 L2.\n";
    check(
        Dialect::MicroFocus,
        "",
        data,
        procedure,
        &["TD is a group TYPEDEF, so it cannot be the type of a local item"],
    );
}

/// [MF] In a class its own name can be written without a paragraph which has it (HRLHLHCLANU911), and `C::N` and `N OF C`
/// (GUID-CF8F85BD) are its STATIC item (HRLHLHCPRO01U992) or its constant of level 78 (GUID-AD6B1202); an item without STATIC
/// is one of an object and not named so, and neither is one of another class.
#[test]
fn static_items_by_the_name_of_the_class_hrlhlhclanu911_guid_cf8f85bd() {
    let class = |data: &str, statements: &str| {
        format!(
            "CLASS-ID. BANK.\nWORKING-STORAGE SECTION.\n{data}\nMETHOD-ID. SHOW STATIC.\nLOCAL-STORAGE SECTION.\n01 K PIC 9.\n\
             PROCEDURE DIVISION.\n{statements}\nEND METHOD.\nEND CLASS.\n"
        )
    };
    let data = "01 N PIC 9 STATIC.\n01 G STATIC.\n03 X PIC 9.\n78 M VALUE 5.\n01 Q PIC 9.";
    let all = "MOVE BANK::N TO K. MOVE N OF BANK TO K. MOVE K TO BANK::G::X. MOVE BANK::M TO K. MOVE TYPE BANK::N TO K. INVOKE BANK \"SHOW\".";
    assert_eq!(issues_of(&class(data, all), Dialect::MicroFocus), Vec::<String>::new());
    for (statement, told) in [
        ("MOVE BANK::Q TO K.", "Q OF BANK is not defined"),
        ("MOVE BANK::Z TO K.", "Z OF BANK is not defined"),
        ("MOVE BANKS::N TO K.", "N OF BANKS is not defined"),
    ] {
        assert_eq!(issues_of(&class(data, statement), Dialect::MicroFocus), [told], "{statement}");
    }
    // Micro Focus only.
    assert_eq!(issues_of(&class(data, "MOVE N OF BANK TO K."), Dialect::GnuCobol), ["N OF BANK is not defined"]);
}

/// [MF] `C::M` without parentheses is not told as not defined where M is a method or a property of the class C, also from a
/// property, which is beside its methods (GUID-DC9A6B61), and from a method of its OBJECT paragraph; nor where C inherits,
/// as M can be a member of the other class (GUID-1DFADC8F).
#[test]
fn members_by_the_name_of_the_class_guid_cf8f85bd() {
    let property = |statement: &str, heading: &str| {
        format!(
            "CLASS-ID. BANK{heading}.\nWORKING-STORAGE SECTION.\n01 K PIC 9.\nPROPERTY-ID. P BINARY-LONG.\nGETTER.\n{statement}\nEND PROPERTY.\n\
             METHOD-ID. M STATIC.\nPROCEDURE DIVISION.\nMOVE BANK::P TO K.\nEND METHOD.\nEND CLASS.\n"
        )
    };
    assert_eq!(issues_of(&property("MOVE BANK::M TO K.", ""), Dialect::MicroFocus), Vec::<String>::new());
    assert_eq!(issues_of(&property("MOVE BANK::Z TO K.", ""), Dialect::MicroFocus), ["Z OF BANK is not defined"]);
    assert_eq!(issues_of(&property("MOVE BANK::Z TO K. MOVE Z OF BANK TO K.", " INHERITS OTHER"), Dialect::MicroFocus), Vec::<String>::new());
    let object = "CLASS-ID. BANK.\nWORKING-STORAGE SECTION.\n01 RATE PIC 9 STATIC.\nCLASS-OBJECT.\nMETHOD-ID. \"m\".\nPROCEDURE DIVISION.\nEXIT METHOD.\n\
                  END METHOD \"m\".\nEND CLASS-OBJECT.\nOBJECT.\nMETHOD-ID. \"s\".\nLOCAL-STORAGE SECTION.\n01 K PIC 9.\nPROCEDURE DIVISION.\n\
                  MOVE BANK::M TO K\nMOVE BANK::S TO K\nMOVE BANK::RATE TO K\nEXIT METHOD.\nEND METHOD \"s\".\nEND OBJECT.\nEND CLASS BANK.\n";
    assert_eq!(issues_of(object, Dialect::MicroFocus), Vec::<String>::new());
}
